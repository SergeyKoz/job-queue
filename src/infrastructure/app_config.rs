use crate::infrastructure::errors::ConfigError;
use std::env;
use std::fmt::{Display, Formatter};
use std::str::FromStr;

#[derive(Debug)]
pub enum OutputFormat {
    Text,
    Json,
}

impl FromStr for OutputFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "text" => Ok(Self::Text),
            "json" => Ok(Self::Json),
            other => Err(format!("expected 'text' or 'json', got '{other}'")),
        }
    }
}

impl Display for OutputFormat {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Text => write!(f, "text"),
            Self::Json => write!(f, "json"),
        }
    }
}

#[derive(Debug)]
pub struct AppConfig {
    pub workers: usize,
    pub max_attempts: u8,
    pub output_format: OutputFormat,
}

impl AppConfig {
    pub fn from_env() -> Result<AppConfig, ConfigError> {
        Self::from_source(|var| env::var(var).ok())
    }

    fn from_source(source: impl Fn(&str) -> Option<String>) -> Result<AppConfig, ConfigError> {
        let workers = parse_or_default::<usize>(&source, "JOBQ_WORKERS", 4)?;
        if !(1..=64).contains(&workers) {
            return Err(ConfigError::OutOfRange {
                var: "JOBQ_WORKERS",
                value: workers,
                min: 1,
                max: 64,
            });
        }

        let max_attempts = parse_or_default::<u8>(&source, "JOBQ_MAX_ATTEMPTS", 3)?;

        if !(1..=10).contains(&max_attempts) {
            return Err(ConfigError::OutOfRange {
                var: "JOBQ_MAX_ATTEMPTS",
                value: max_attempts as usize,
                min: 1,
                max: 10,
            });
        }

        let output_format =
            parse_or_default::<OutputFormat>(&source, "JOBQ_OUTPUT", OutputFormat::Text)?;

        Ok(Self {
            workers,
            max_attempts,
            output_format,
        })
    }
}

fn parse_or_default<T>(
    source: impl Fn(&str) -> Option<String>,
    var: &'static str,
    default: T,
) -> Result<T, ConfigError>
where
    T: FromStr,
    T::Err: ToString,
{
    match source(var) {
        Some(raw) if !raw.trim().is_empty() => {
            raw.trim().parse::<T>().map_err(|e| ConfigError::Invalid {
                var,
                reason: e.to_string(),
            })
        }
        _ => Ok(default),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config_from(vars: &[(&str, &str)]) -> Result<AppConfig, ConfigError> {
        AppConfig::from_source(|key| {
            vars.iter()
                .find(|(var, _)| *var == key)
                .map(|(_, value)| value.to_string())
        })
    }

    #[test]
    fn uses_defaults_when_vars_are_missing() {
        let config = config_from(&[]).unwrap();

        assert_eq!(config.workers, 4);
        assert_eq!(config.max_attempts, 3);
        assert!(matches!(config.output_format, OutputFormat::Text));
    }

    #[test]
    fn uses_defaults_when_vars_are_blank() {
        let config = config_from(&[
            ("JOBQ_WORKERS", ""),
            ("JOBQ_MAX_ATTEMPTS", "  "),
            ("JOBQ_OUTPUT", ""),
        ])
        .unwrap();

        assert_eq!(config.workers, 4);
        assert_eq!(config.max_attempts, 3);
        assert!(matches!(config.output_format, OutputFormat::Text));
    }

    #[test]
    fn reads_values_from_vars() {
        let config = config_from(&[
            ("JOBQ_WORKERS", " 8 "),
            ("JOBQ_MAX_ATTEMPTS", "5"),
            ("JOBQ_OUTPUT", "JSON"),
        ])
        .unwrap();

        assert_eq!(config.workers, 8);
        assert_eq!(config.max_attempts, 5);
        assert!(matches!(config.output_format, OutputFormat::Json));
    }

    #[test]
    fn accepts_range_boundaries() {
        for (workers, max_attempts) in [("1", "1"), ("64", "10")] {
            let config = config_from(&[
                ("JOBQ_WORKERS", workers),
                ("JOBQ_MAX_ATTEMPTS", max_attempts),
            ])
            .unwrap();

            assert_eq!(config.workers.to_string(), workers);
            assert_eq!(config.max_attempts.to_string(), max_attempts);
        }
    }

    #[test]
    fn rejects_out_of_range_values() {
        for (var, value, max) in [
            ("JOBQ_WORKERS", "0", 64),
            ("JOBQ_WORKERS", "65", 64),
            ("JOBQ_MAX_ATTEMPTS", "0", 10),
            ("JOBQ_MAX_ATTEMPTS", "11", 10),
        ] {
            let error = config_from(&[(var, value)]).unwrap_err();

            assert!(matches!(error, ConfigError::OutOfRange { .. }));
            assert_eq!(
                error.to_string(),
                format!("{var}={value} is out of range 1..={max}")
            );
        }
    }

    #[test]
    fn rejects_unparsable_values() {
        for (name, value) in [
            ("JOBQ_WORKERS", "many"),
            ("JOBQ_WORKERS", "-1"),
            ("JOBQ_MAX_ATTEMPTS", "many"),
            ("JOBQ_OUTPUT", "xml"),
        ] {
            let error = config_from(&[(name, value)]).unwrap_err();

            assert!(
                matches!(error, ConfigError::Invalid { var, .. } if var == name),
                "{name}={value}: {error:?}"
            );
        }
    }

    #[test]
    fn invalid_output_error_contains_var_and_value() {
        let message = config_from(&[("JOBQ_OUTPUT", "xml")])
            .unwrap_err()
            .to_string();

        assert!(message.contains("JOBQ_OUTPUT"), "{message}");
        assert!(message.contains("xml"), "{message}");
    }
}
