//! Durations such as `500ms`, `10s` or `1h30m`.

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;
use std::time::Duration;

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer};

/// A duration written as one or more `<number><unit>` parts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HumanDuration(pub Duration);

/// Why a duration could not be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurationError(String);

impl fmt::Display for DurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for DurationError {}

impl FromStr for HumanDuration {
    type Err = DurationError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let error = || {
            DurationError(format!(
                "invalid duration `{text}`: use a number and a unit (ms, s, m, h, d), e.g. `10s` or `1h30m`"
            ))
        };
        let mut rest = text.trim();
        if rest.is_empty() {
            return Err(error());
        }
        let mut total = Duration::ZERO;
        while !rest.is_empty() {
            let digits = rest.find(|c: char| !c.is_ascii_digit()).ok_or_else(error)?;
            if digits == 0 {
                return Err(error());
            }
            let number: u64 = rest[..digits].parse().map_err(|_| error())?;
            rest = &rest[digits..];
            let unit_len = rest
                .find(|c: char| c.is_ascii_digit())
                .unwrap_or(rest.len());
            let part = match &rest[..unit_len] {
                "ms" => Duration::from_millis(number),
                "s" => Duration::from_secs(number),
                "m" => Duration::from_secs(number.checked_mul(60).ok_or_else(error)?),
                "h" => Duration::from_secs(number.checked_mul(3600).ok_or_else(error)?),
                "d" => Duration::from_secs(number.checked_mul(86_400).ok_or_else(error)?),
                _ => return Err(error()),
            };
            total = total.checked_add(part).ok_or_else(error)?;
            rest = &rest[unit_len..];
        }
        Ok(Self(total))
    }
}

impl<'de> Deserialize<'de> for HumanDuration {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

impl JsonSchema for HumanDuration {
    fn schema_name() -> Cow<'static, str> {
        "Duration".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "pattern": "^([0-9]+(ms|s|m|h|d))+$",
            "description": "A duration such as `500ms`, `10s` or `1h30m`.",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<Duration, DurationError> {
        text.parse::<HumanDuration>().map(|d| d.0)
    }

    #[test]
    fn valid_durations() {
        assert_eq!(parse("1h30m").unwrap(), Duration::from_mins(90));
        assert_eq!(parse("500ms").unwrap(), Duration::from_millis(500));
        assert_eq!(parse("10s").unwrap(), Duration::from_secs(10));
        assert_eq!(parse("2d").unwrap(), Duration::from_hours(48));
        assert_eq!(parse("0s").unwrap(), Duration::ZERO);
    }

    #[test]
    fn invalid_durations() {
        for bad in ["", "10", "s", "1x", "1.5h", "h1", "1h 30m", "-1s"] {
            assert!(parse(bad).is_err(), "{bad} should be rejected");
        }
    }
}
