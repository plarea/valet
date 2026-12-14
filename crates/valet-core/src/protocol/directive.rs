//! Protocol version 1 directives: `notify`, `set-query`, `stay` and `reload`.

use serde_json::Value;

use crate::jsonl::{Directive, ErrorKind, LineError, Warning, WarningKind};

/// A directive understood by this protocol version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedDirective {
    /// Show a message (sources and actions).
    Notify {
        /// The message to show.
        message: String,
    },
    /// Replace the launcher's query (actions only).
    SetQuery {
        /// The new query.
        query: String,
    },
    /// Keep the launcher open instead of closing (actions only).
    Stay,
    /// Keep the launcher open and re-run the current list's source (actions
    /// only).
    Reload,
}

/// Which kind of run a directive came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunKind {
    /// A source run.
    Source,
    /// An action run.
    Action,
}

/// Why a directive was not applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// The directive is malformed (an error on its line).
    Error(LineError),
    /// The directive is unknown or not allowed here (a warning; ignored).
    Warning(Warning),
}

/// Interprets a directive line from a run of `kind`.
///
/// # Errors
///
/// Returns [`Problem::Error`] when a known directive has missing or invalid
/// fields, and [`Problem::Warning`] when the directive is unknown or not
/// allowed in this kind of run.
pub fn parse_directive(
    line: usize,
    directive: &Directive,
    kind: RunKind,
) -> Result<ParsedDirective, Problem> {
    let parsed = match directive.name.as_str() {
        "notify" => ParsedDirective::Notify {
            message: string_field(line, directive, "message", true)?,
        },
        "set-query" => ParsedDirective::SetQuery {
            query: string_field(line, directive, "query", false)?,
        },
        "stay" => ParsedDirective::Stay,
        "reload" => ParsedDirective::Reload,
        other => {
            return Err(Problem::Warning(Warning {
                line,
                kind: WarningKind::UnknownDirective,
                field: Some("$valet".to_owned()),
                message: format!("unknown directive `{other}` is ignored"),
                hint: Some(
                    "protocol version 1 defines `notify`, `set-query`, `stay` and `reload`"
                        .to_owned(),
                ),
            }));
        }
    };
    if kind == RunKind::Source && !matches!(parsed, ParsedDirective::Notify { .. }) {
        return Err(Problem::Warning(Warning {
            line,
            kind: WarningKind::DirectiveNotAllowed,
            field: Some("$valet".to_owned()),
            message: format!(
                "directive `{}` is only allowed in actions and is ignored",
                directive.name
            ),
            hint: None,
        }));
    }
    Ok(parsed)
}

fn string_field(
    line: usize,
    directive: &Directive,
    field: &str,
    non_empty: bool,
) -> Result<String, Problem> {
    match directive.body.get(field) {
        Some(Value::String(text)) if !non_empty || !text.trim().is_empty() => Ok(text.clone()),
        _ => {
            let expected = if non_empty {
                "a non-empty string"
            } else {
                "a string"
            };
            Err(Problem::Error(LineError {
                line,
                kind: ErrorKind::InvalidDirective,
                field: Some(field.to_owned()),
                message: format!(
                    "`{field}` must be {expected} in a `{}` directive",
                    directive.name
                ),
                hint: None,
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn directive(value: &Value) -> Directive {
        let body = value.as_object().unwrap().clone();
        Directive {
            name: body["$valet"].as_str().unwrap().to_owned(),
            body,
        }
    }

    #[test]
    fn notify() {
        let d = directive(&json!({"$valet": "notify", "message": "Copied"}));
        assert_eq!(
            parse_directive(1, &d, RunKind::Source),
            Ok(ParsedDirective::Notify {
                message: "Copied".into()
            })
        );
    }

    #[test]
    fn notify_without_message() {
        let d = directive(&json!({"$valet": "notify"}));
        let Err(Problem::Error(err)) = parse_directive(3, &d, RunKind::Action) else {
            panic!("expected an error");
        };
        assert_eq!(err.line, 3);
        assert_eq!(
            err.message,
            "`message` must be a non-empty string in a `notify` directive"
        );
    }

    #[test]
    fn set_query_allows_empty_string() {
        let d = directive(&json!({"$valet": "set-query", "query": ""}));
        assert_eq!(
            parse_directive(1, &d, RunKind::Action),
            Ok(ParsedDirective::SetQuery {
                query: String::new()
            })
        );
    }

    #[test]
    fn unknown_directive() {
        let d = directive(&json!({"$valet": "confetti"}));
        let Err(Problem::Warning(warning)) = parse_directive(1, &d, RunKind::Source) else {
            panic!("expected a warning");
        };
        assert_eq!(warning.kind, WarningKind::UnknownDirective);
        assert!(warning.message.contains("`confetti`"));
    }

    #[test]
    fn stay_is_action_only() {
        let d = directive(&json!({"$valet": "stay"}));
        assert_eq!(
            parse_directive(1, &d, RunKind::Action),
            Ok(ParsedDirective::Stay)
        );
        let Err(Problem::Warning(warning)) = parse_directive(1, &d, RunKind::Source) else {
            panic!("expected a warning");
        };
        assert_eq!(warning.kind, WarningKind::DirectiveNotAllowed);
    }

    #[test]
    fn reload_is_action_only() {
        let d = directive(&json!({"$valet": "reload"}));
        assert_eq!(
            parse_directive(1, &d, RunKind::Action),
            Ok(ParsedDirective::Reload)
        );
        let Err(Problem::Warning(warning)) = parse_directive(1, &d, RunKind::Source) else {
            panic!("expected a warning");
        };
        assert_eq!(warning.kind, WarningKind::DirectiveNotAllowed);
        assert!(warning.message.contains("`reload`"));
    }
}
