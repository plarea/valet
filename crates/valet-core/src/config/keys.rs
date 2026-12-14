//! Key chords such as `cmd+shift+v`.

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Modifier keys held in a chord.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[allow(clippy::struct_excessive_bools, reason = "one flag per modifier key")]
pub struct Modifiers {
    /// Command (⌘) on macOS; Super on Linux.
    pub cmd: bool,
    /// Control.
    pub ctrl: bool,
    /// Option (⌥) on macOS; Alt elsewhere.
    pub alt: bool,
    /// Shift.
    pub shift: bool,
}

/// A key with optional modifiers, e.g. `cmd+shift+v` or `enter`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeyChord {
    /// Held modifiers.
    pub modifiers: Modifiers,
    /// The key, lowercase: a single character or a name such as `enter`.
    pub key: String,
}

const NAMED_KEYS: &[&str] = &[
    "enter",
    "tab",
    "space",
    "escape",
    "backspace",
    "delete",
    "up",
    "down",
    "left",
    "right",
    "home",
    "end",
    "pageup",
    "pagedown",
];

const PUNCTUATION: &str = ",./;'[]-=`\\";

/// Why a key chord could not be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyChordError(String);

impl fmt::Display for KeyChordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for KeyChordError {}

impl KeyChord {
    /// The chord as macOS key symbols, one per key cap: `cmd+shift+v` is
    /// `["⌘", "⇧", "V"]`, `enter` is `["↵"]`.
    #[must_use]
    pub fn symbols(&self) -> Vec<String> {
        let Modifiers {
            cmd,
            ctrl,
            alt,
            shift,
        } = self.modifiers;
        let mut symbols: Vec<String> = [(cmd, "⌘"), (ctrl, "⌃"), (alt, "⌥"), (shift, "⇧")]
            .into_iter()
            .filter(|(held, _)| *held)
            .map(|(_, symbol)| symbol.to_owned())
            .collect();
        let key = match self.key.as_str() {
            "enter" => "↵".to_owned(),
            "tab" => "⇥".to_owned(),
            "space" => "Space".to_owned(),
            "escape" => "esc".to_owned(),
            "backspace" => "⌫".to_owned(),
            "delete" => "⌦".to_owned(),
            "up" => "↑".to_owned(),
            "down" => "↓".to_owned(),
            "left" => "←".to_owned(),
            "right" => "→".to_owned(),
            "home" => "Home".to_owned(),
            "end" => "End".to_owned(),
            "pageup" => "PgUp".to_owned(),
            "pagedown" => "PgDn".to_owned(),
            other => other.to_uppercase(),
        };
        symbols.push(key);
        symbols
    }

    /// `enter` with no modifiers.
    #[must_use]
    pub fn enter() -> Self {
        Self {
            modifiers: Modifiers::default(),
            key: "enter".to_owned(),
        }
    }
}

fn normalize_key(key: &str) -> Option<String> {
    let key = match key {
        "return" => "enter",
        "esc" => "escape",
        other => other,
    };
    let mut chars = key.chars();
    let single = matches!((chars.next(), chars.next()), (Some(c), None)
        if c.is_ascii_alphanumeric() || PUNCTUATION.contains(c));
    let function = key
        .strip_prefix('f')
        .and_then(|n| n.parse::<u8>().ok())
        .is_some_and(|n| (1..=20).contains(&n));
    (single || function || NAMED_KEYS.contains(&key)).then(|| key.to_owned())
}

impl FromStr for KeyChord {
    type Err = KeyChordError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let lower = text.trim().to_lowercase();
        let mut modifiers = Modifiers::default();
        let mut key = None;
        for part in lower.split('+') {
            let flag = match part {
                "cmd" | "command" | "super" => &mut modifiers.cmd,
                "ctrl" | "control" => &mut modifiers.ctrl,
                "alt" | "opt" | "option" => &mut modifiers.alt,
                "shift" => &mut modifiers.shift,
                "" => {
                    return Err(KeyChordError(format!(
                        "invalid key chord `{text}`: empty part; join keys with `+`, e.g. `cmd+shift+v`"
                    )));
                }
                other => {
                    let normalized = normalize_key(other).ok_or_else(|| {
                        KeyChordError(format!(
                            "invalid key chord `{text}`: unknown key `{other}`; use a letter, digit, punctuation, f1–f20 or one of {}",
                            NAMED_KEYS.join(", ")
                        ))
                    })?;
                    if key.replace(normalized).is_some() {
                        return Err(KeyChordError(format!(
                            "invalid key chord `{text}`: it has more than one key"
                        )));
                    }
                    continue;
                }
            };
            *flag = true;
        }
        let key = key.ok_or_else(|| {
            KeyChordError(format!(
                "invalid key chord `{text}`: the key chord has no key, only modifiers"
            ))
        })?;
        Ok(Self { modifiers, key })
    }
}

impl fmt::Display for KeyChord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Modifiers {
            cmd,
            ctrl,
            alt,
            shift,
        } = self.modifiers;
        for (held, name) in [(cmd, "cmd"), (ctrl, "ctrl"), (alt, "alt"), (shift, "shift")] {
            if held {
                write!(f, "{name}+")?;
            }
        }
        f.write_str(&self.key)
    }
}

impl Serialize for KeyChord {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for KeyChord {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

impl JsonSchema for KeyChord {
    fn schema_name() -> Cow<'static, str> {
        "KeyChord".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "description": "Modifiers (`cmd`, `ctrl`, `alt`/`opt`, `shift`) and one key, joined with `+`, e.g. `cmd+shift+v` or `enter`.",
            "examples": ["alt+space", "cmd+enter", "cmd+c"],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_values() {
        let chord: KeyChord = "Cmd+Shift+C".parse().unwrap();
        assert!(chord.modifiers.cmd && chord.modifiers.shift);
        assert!(!chord.modifiers.alt && !chord.modifiers.ctrl);
        assert_eq!(chord.key, "c");
        assert_eq!(chord.to_string(), "cmd+shift+c");
        assert_eq!(
            "shift+opt+space".parse::<KeyChord>().unwrap().to_string(),
            "alt+shift+space"
        );
        assert_eq!("return".parse::<KeyChord>().unwrap(), KeyChord::enter());
        assert_eq!("f12".parse::<KeyChord>().unwrap().key, "f12");
        assert_eq!("cmd+,".parse::<KeyChord>().unwrap().key, ",");
    }

    #[test]
    fn symbols() {
        let symbols = |text: &str| text.parse::<KeyChord>().unwrap().symbols();
        assert_eq!(symbols("shift+cmd+v"), ["⌘", "⇧", "V"]);
        assert_eq!(symbols("enter"), ["↵"]);
        assert_eq!(symbols("cmd+k"), ["⌘", "K"]);
        assert_eq!(symbols("alt+space"), ["⌥", "Space"]);
        assert_eq!(symbols("f5"), ["F5"]);
    }

    #[test]
    fn invalid_key_chord() {
        let err = "cmd+shift".parse::<KeyChord>().unwrap_err();
        assert!(err.to_string().contains("has no key"), "{err}");
        for bad in ["", "cmd++v", "cmd+a+b", "hyper+v", "f21", "cmd+enterr"] {
            assert!(bad.parse::<KeyChord>().is_err(), "{bad} should be rejected");
        }
    }
}
