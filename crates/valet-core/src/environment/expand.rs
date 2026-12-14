//! `$NAME`, `${NAME}`, `$$` and `~` expansion for `[env]` values.

use crate::protocol::Env;

/// Expands `value` against `env`.
///
/// `$NAME` and `${NAME}` become the variable's value (nothing when unset);
/// `$$` becomes `$`; a `$` not followed by a name stays as is. A `~` at the
/// start of the value or after a `:`, alone or followed by `/`, becomes
/// `HOME` (when set).
#[must_use]
pub fn expand(value: &str, env: &Env) -> String {
    let home = env.get("HOME").map(String::as_str);
    value
        .split(':')
        .map(|part| expand_part(part, env, home))
        .collect::<Vec<_>>()
        .join(":")
}

fn expand_part(part: &str, env: &Env, home: Option<&str>) -> String {
    let part = match (part.strip_prefix('~'), home) {
        (Some(rest), Some(home)) if rest.is_empty() || rest.starts_with('/') => {
            format!("{home}{rest}")
        }
        _ => part.to_owned(),
    };
    let mut out = String::with_capacity(part.len());
    let mut rest = part.as_str();
    while let Some(index) = rest.find('$') {
        out.push_str(&rest[..index]);
        rest = &rest[index + 1..];
        if let Some(after) = rest.strip_prefix('$') {
            out.push('$');
            rest = after;
        } else if let Some(braced) = rest.strip_prefix('{')
            && let Some(end) = braced.find('}')
            && is_name(&braced[..end])
        {
            out.push_str(env.get(&braced[..end]).map_or("", String::as_str));
            rest = &braced[end + 1..];
        } else {
            let len = name_len(rest);
            if len == 0 {
                out.push('$');
            } else {
                out.push_str(env.get(&rest[..len]).map_or("", String::as_str));
                rest = &rest[len..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn name_len(text: &str) -> usize {
    let mut chars = text.char_indices();
    match chars.next() {
        Some((_, c)) if c == '_' || c.is_ascii_alphabetic() => {}
        _ => return 0,
    }
    chars
        .find(|(_, c)| !(*c == '_' || c.is_ascii_alphanumeric()))
        .map_or(text.len(), |(index, _)| index)
}

fn is_name(text: &str) -> bool {
    !text.is_empty() && name_len(text) == text.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env() -> Env {
        [
            ("HOME", "/Users/ada"),
            ("PATH", "/usr/bin:/bin"),
            ("A_1", "x"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect()
    }

    #[test]
    fn variables() {
        let env = env();
        assert_eq!(expand("$A_1-${A_1}", &env), "x-x");
        assert_eq!(expand("$MISSING|${MISSING}", &env), "|");
        assert_eq!(expand("cost $$5", &env), "cost $5");
        assert_eq!(expand("a$", &env), "a$");
        assert_eq!(expand("$1 ${not-a-name}", &env), "$1 ${not-a-name}");
    }

    #[test]
    fn tilde() {
        let env = env();
        assert_eq!(
            expand("~/.local/bin:$PATH", &env),
            "/Users/ada/.local/bin:/usr/bin:/bin"
        );
        assert_eq!(expand("~", &env), "/Users/ada");
        assert_eq!(expand("/a:~/b", &env), "/a:/Users/ada/b");
        assert_eq!(expand("~ada/x", &env), "~ada/x");
        assert_eq!(expand("a~/b", &env), "a~/b");
    }
}
