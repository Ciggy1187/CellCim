//! Constants with a record of where each one came from.
//!
//! Constants are read from a TOML file. Each is in exactly one of three states:
//!
//! - **published**: has a value taken from a listed source, at a stated place in it.
//! - **assumed**: has a value with no published source, and a stated reason for it.
//! - **unparameterized**: has no value. Asking for it is an error, never a default.
//!
//! ```toml
//! format_version = 1
//!
//! [sources.example-source]
//! citation = "Author et al. (year), title, journal"
//! version = "published version"
//! license = "CC BY 4.0"
//! url = "https://example.org/article"
//!
//! [constants.example-published]
//! unit = "1/s"
//! value = 0.5
//! source = "example-source"
//! location = "Table 2"
//! verification = "checked"
//!
//! [constants.example-assumed]
//! unit = "s"
//! value = 10.0
//! assumed = "Why this value was chosen"
//!
//! [constants.example-missing]
//! unit = "1/s"
//! unparameterized = "No published measurement found"
//! ```

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// The constants format this version reads.
pub const FORMAT_VERSION: u32 = 1;

/// Where published values come from. Every field is required.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub citation: String,
    /// Release, edition or publication version of the source.
    pub version: String,
    pub license: String,
    pub url: String,
}

/// How well a published value was checked against its source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Verification {
    /// Read in the paper or database itself.
    Checked,
    /// Taken from a search summary, not the full source.
    SearchOnly,
    /// Not checked against the source.
    Unverified,
}

/// What is known about a constant's value.
#[derive(Debug, Clone, PartialEq)]
pub enum Provenance {
    Published {
        value: f64,
        /// Key of the entry in [`Constants::sources`].
        source: String,
        /// Where in the source the value is found, such as a table or record.
        location: String,
        verification: Verification,
    },
    Assumed {
        value: f64,
        reason: String,
    },
    Unparameterized {
        reason: String,
    },
}

/// One constant.
#[derive(Debug, Clone, PartialEq)]
pub struct Constant {
    pub unit: String,
    pub provenance: Provenance,
}

/// A validated set of constants and their sources, in name order.
#[derive(Debug, Clone, PartialEq)]
pub struct Constants {
    sources: BTreeMap<String, Source>,
    constants: BTreeMap<String, Constant>,
}

/// Why a constants file could not be used.
#[derive(Debug, thiserror::Error)]
pub enum ConstantsError {
    #[error("cannot read constants file {}: {source}", path.display())]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("invalid constants: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("constants format_version {0} is not supported; this version reads {FORMAT_VERSION}")]
    UnsupportedVersion(i64),
    #[error("source '{name}': {field} must not be empty")]
    EmptySourceField { name: String, field: &'static str },
    #[error("constant '{name}': {problem}")]
    InvalidConstant { name: String, problem: String },
}

/// Why a value could not be looked up.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LookupError {
    #[error("constant '{0}' is not defined")]
    Unknown(String),
    #[error("constant '{name}' is in '{actual}', but was requested in '{requested}'")]
    WrongUnit {
        name: String,
        actual: String,
        requested: String,
    },
    #[error("constant '{name}' has no value: {reason}")]
    Unparameterized { name: String, reason: String },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConstants {
    #[serde(rename = "format_version")]
    _format_version: u32,
    #[serde(default)]
    sources: BTreeMap<String, Source>,
    #[serde(default)]
    constants: BTreeMap<String, RawConstant>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConstant {
    unit: String,
    value: Option<f64>,
    source: Option<String>,
    location: Option<String>,
    verification: Option<Verification>,
    assumed: Option<String>,
    unparameterized: Option<String>,
}

impl Constants {
    /// Reads constants from TOML text.
    pub fn from_toml(text: &str) -> Result<Self, ConstantsError> {
        let version = crate::toml_format_version(text)?;
        if version != i64::from(FORMAT_VERSION) {
            return Err(ConstantsError::UnsupportedVersion(version));
        }
        let raw: RawConstants = toml::from_str(text)?;
        for (name, source) in &raw.sources {
            for (field, content) in [
                ("citation", &source.citation),
                ("version", &source.version),
                ("license", &source.license),
                ("url", &source.url),
            ] {
                if content.trim().is_empty() {
                    return Err(ConstantsError::EmptySourceField {
                        name: name.clone(),
                        field,
                    });
                }
            }
        }
        let mut constants = BTreeMap::new();
        for (name, constant) in raw.constants {
            match constant.validate(&raw.sources) {
                Ok(constant) => constants.insert(name, constant),
                Err(problem) => return Err(ConstantsError::InvalidConstant { name, problem }),
            };
        }
        Ok(Self {
            sources: raw.sources,
            constants,
        })
    }

    /// Reads constants from a TOML file.
    pub fn load(path: &Path) -> Result<Self, ConstantsError> {
        let text = std::fs::read_to_string(path).map_err(|source| ConstantsError::Read {
            path: path.to_owned(),
            source,
        })?;
        Self::from_toml(&text)
    }

    /// Looks up a value. The caller states the unit it expects, which must match the recorded one
    /// exactly; values are never converted.
    pub fn value(&self, name: &str, unit: &str) -> Result<f64, LookupError> {
        let constant = self
            .constants
            .get(name)
            .ok_or_else(|| LookupError::Unknown(name.to_owned()))?;
        if constant.unit != unit {
            return Err(LookupError::WrongUnit {
                name: name.to_owned(),
                actual: constant.unit.clone(),
                requested: unit.to_owned(),
            });
        }
        match &constant.provenance {
            Provenance::Published { value, .. } | Provenance::Assumed { value, .. } => Ok(*value),
            Provenance::Unparameterized { reason } => Err(LookupError::Unparameterized {
                name: name.to_owned(),
                reason: reason.clone(),
            }),
        }
    }

    /// Every source, by key.
    pub fn sources(&self) -> &BTreeMap<String, Source> {
        &self.sources
    }

    /// Every constant, by name.
    pub fn constants(&self) -> &BTreeMap<String, Constant> {
        &self.constants
    }

    /// A summary for people that names every constant needing caution.
    pub fn report(&self) -> Report<'_> {
        Report(self)
    }
}

impl RawConstant {
    fn validate(self, sources: &BTreeMap<String, Source>) -> Result<Constant, String> {
        if self.unit.trim().is_empty() {
            return Err("unit must not be empty; use \"1\" for a plain number".to_owned());
        }
        if self.value.is_some_and(|value| !value.is_finite()) {
            return Err("value must be a finite number".to_owned());
        }
        let provenance = match self {
            Self {
                value: Some(value),
                source: Some(source),
                location: Some(location),
                verification: Some(verification),
                assumed: None,
                unparameterized: None,
                ..
            } => {
                if !sources.contains_key(&source) {
                    return Err(format!("source '{source}' is not listed under sources"));
                }
                Provenance::Published {
                    value,
                    source,
                    location: not_empty("location", location)?,
                    verification,
                }
            }
            Self {
                value: Some(value),
                source: None,
                location: None,
                verification: None,
                assumed: Some(reason),
                unparameterized: None,
                ..
            } => Provenance::Assumed {
                value,
                reason: not_empty("assumed", reason)?,
            },
            Self {
                value: None,
                source: None,
                location: None,
                verification: None,
                assumed: None,
                unparameterized: Some(reason),
                ..
            } => Provenance::Unparameterized {
                reason: not_empty("unparameterized", reason)?,
            },
            _ => {
                return Err("must have exactly one of these sets of fields: \
                     value, source, location and verification; \
                     value and assumed; or unparameterized"
                    .to_owned());
            }
        };
        Ok(Constant {
            unit: self.unit,
            provenance,
        })
    }
}

fn not_empty(field: &str, text: String) -> Result<String, String> {
    if text.trim().is_empty() {
        return Err(format!("{field} must not be empty"));
    }
    Ok(text)
}

/// Displays the summary made by [`Constants::report`].
#[derive(Debug, Clone, Copy)]
pub struct Report<'a>(&'a Constants);

impl fmt::Display for Report<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut missing = Vec::new();
        let mut assumed = Vec::new();
        let mut not_checked = Vec::new();
        let mut checked = 0;
        for (name, constant) in &self.0.constants {
            match &constant.provenance {
                Provenance::Unparameterized { reason } => missing.push((name, reason.as_str())),
                Provenance::Assumed { reason, .. } => assumed.push((name, reason.as_str())),
                Provenance::Published { verification, .. } => match verification {
                    Verification::Checked => checked += 1,
                    Verification::SearchOnly => not_checked.push((name, "search summary only")),
                    Verification::Unverified => not_checked.push((name, "unverified")),
                },
            }
        }
        writeln!(f, "Constants: {}", self.0.constants.len())?;
        writeln!(f, "Published and checked: {checked}")?;
        for (heading, entries) in [
            ("Published but not checked", not_checked),
            ("Assumed", assumed),
            ("Unparameterized (no value)", missing),
        ] {
            writeln!(f, "{heading}: {}", entries.len())?;
            for (name, detail) in entries {
                writeln!(f, "  {name}: {detail}")?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Made-up entries for testing. They describe nothing real.
    const VALID: &str = r#"
format_version = 1

[sources.test-source]
citation = "Test citation"
version = "1"
license = "Test license"
url = "https://example.org"

[constants.a-checked]
unit = "1/s"
value = 0.5
source = "test-source"
location = "Table 1"
verification = "checked"

[constants.b-search]
unit = "s"
value = 2
source = "test-source"
location = "Table 2"
verification = "search-only"

[constants.c-assumed]
unit = "1"
value = 3.0
assumed = "test reason"

[constants.d-missing]
unit = "1/s"
unparameterized = "nothing found"
"#;

    fn error(from: &str, to: &str) -> String {
        assert!(VALID.contains(from), "{from}");
        Constants::from_toml(&VALID.replacen(from, to, 1))
            .unwrap_err()
            .to_string()
    }

    #[test]
    fn looks_up_values_that_exist() {
        let constants = Constants::from_toml(VALID).unwrap();
        assert_eq!(constants.value("a-checked", "1/s"), Ok(0.5));
        assert_eq!(constants.value("b-search", "s"), Ok(2.0));
        assert_eq!(constants.value("c-assumed", "1"), Ok(3.0));
    }

    #[test]
    fn missing_values_and_wrong_units_are_errors() {
        let constants = Constants::from_toml(VALID).unwrap();
        let message = |name, unit| constants.value(name, unit).unwrap_err().to_string();
        assert!(message("d-missing", "1/s").contains("has no value: nothing found"));
        assert!(message("a-checked", "1/min").contains("is in '1/s'"));
        assert!(message("typo", "1").contains("not defined"));
    }

    #[test]
    fn report_names_everything_that_needs_caution() {
        let report = Constants::from_toml(VALID).unwrap().report().to_string();
        assert_eq!(
            report,
            "Constants: 4\n\
             Published and checked: 1\n\
             Published but not checked: 1\n  b-search: search summary only\n\
             Assumed: 1\n  c-assumed: test reason\n\
             Unparameterized (no value): 1\n  d-missing: nothing found\n"
        );
    }

    #[test]
    fn incomplete_or_contradictory_records_are_rejected() {
        for removed in [
            "source = \"test-source\"\n",
            "location = \"Table 1\"\n",
            "verification = \"checked\"\n",
            "value = 0.5\n",
            "assumed = \"test reason\"\n",
            "unparameterized = \"nothing found\"\n",
        ] {
            assert!(error(removed, "").contains("exactly one"), "{removed}");
        }
        for (from, to) in [
            ("unparameterized =", "value = 1.0\nunparameterized ="),
            ("assumed =", "unparameterized = \"x\"\nassumed ="),
            ("assumed =", "source = \"test-source\"\nassumed ="),
        ] {
            assert!(error(from, to).contains("exactly one"), "{to}");
        }
    }

    #[test]
    fn invalid_fields_are_rejected() {
        for (from, to, expected) in [
            (
                "source = \"test-source\"",
                "source = \"other\"",
                "not listed",
            ),
            ("value = 0.5", "value = nan", "finite"),
            ("value = 0.5", "value = inf", "finite"),
            ("unit = \"1/s\"", "unit = \" \"", "unit must not be empty"),
            ("unit = \"1/s\"\n", "", "unit"),
            ("\"Table 1\"", "\"\"", "location must not be empty"),
            ("\"test reason\"", "\"\"", "assumed must not be empty"),
            ("\"Test license\"", "\"\"", "license must not be empty"),
            ("version = \"1\"\n", "", "version"),
            ("\"checked\"", "\"probably\"", "probably"),
            ("value = 0.5", "valeu = 0.5", "valeu"),
            (
                "format_version = 1",
                "format_version = 2",
                "2 is not supported",
            ),
            ("format_version = 1", "", "format_version"),
            ("[constants.b-search]", "[constants.a-checked]", "duplicate"),
        ] {
            let message = error(from, to);
            assert!(message.contains(expected), "{expected}: {message}");
        }
    }

    #[test]
    fn documented_example_is_valid() {
        let example: String = include_str!("constants.rs")
            .lines()
            .skip_while(|line| *line != "//! ```toml")
            .skip(1)
            .take_while(|line| *line != "//! ```")
            .map(|line| line.trim_start_matches("//!").trim_start().to_owned() + "\n")
            .collect();
        assert_eq!(Constants::from_toml(&example).unwrap().constants().len(), 3);
    }
}
