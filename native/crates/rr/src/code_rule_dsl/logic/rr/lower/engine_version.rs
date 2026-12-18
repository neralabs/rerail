//! The optional `.engine "<semver>"` header on `.rerail` files: declares the Rerail engine version a rule or
//! library file was written for.
//!
//! - Syntax: `.engine "0.3.0"` (one quoted valid SemVer 2.0 version without leading `v`, at most once per file).
//! - Forward compatibility: a rule requiring a newer engine than [`CURRENT`] is refused so an older engine never
//!   silently mis-evaluates newer semantics.
//! - Backwards compatibility: a rule written for an older engine than [`CURRENT`] is allowed to run for now, with
//!   a warning surfaced through `describeRr` and the catalog.

use rerail_rr_syntax::syntax::{tokens, Tok};
use std::cmp::Ordering;
use std::fmt;

/// The `.rerail` engine version implemented by this build.
pub const CURRENT: &str = "0.3.2";

/// A parsed SemVer 2.0 version (`MAJOR.MINOR.PATCH[-PRERELEASE]`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Option<String>,
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if let Some(pre) = &self.pre {
            write!(f, "-{pre}")?;
        }
        Ok(())
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| compare_pre(self.pre.as_deref(), other.pre.as_deref()))
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// SemVer 2.0 §11 prerelease precedence: a release (`None`) has higher precedence than any prerelease (`Some`).
fn compare_pre(a: Option<&str>, b: Option<&str>) -> Ordering {
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => {
            let mut ai = a.split('.');
            let mut bi = b.split('.');
            loop {
                match (ai.next(), bi.next()) {
                    (None, None) => return Ordering::Equal,
                    (None, Some(_)) => return Ordering::Less,
                    (Some(_), None) => return Ordering::Greater,
                    (Some(x), Some(y)) if x == y => continue,
                    (Some(x), Some(y)) => {
                        let xn = x.parse::<u64>().ok();
                        let yn = y.parse::<u64>().ok();
                        return match (xn, yn) {
                            (Some(xn), Some(yn)) => xn.cmp(&yn),
                            (Some(_), None) => Ordering::Less,
                            (None, Some(_)) => Ordering::Greater,
                            (None, None) => x.cmp(y),
                        };
                    }
                }
            }
        }
    }
}

/// Parse a SemVer 2.0 version string without a leading `v` or build metadata (`MAJOR.MINOR.PATCH[-pre]`).
pub fn parse_version(raw: &str) -> Result<Version, String> {
    if raw.starts_with('v') || raw.starts_with('V') {
        return Err(format!("`.engine \"{raw}\"`: write the version without a leading `v` (e.g. `.engine \"{CURRENT}\"`)"));
    }
    let (core, pre) = match raw.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (raw, None),
    };
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() != 3 {
        return Err(format!("`.engine \"{raw}\"`: expected a semver version `MAJOR.MINOR.PATCH` (e.g. `.engine \"{CURRENT}\"`)"));
    }
    let parse_num = |s: &str| -> Result<u64, String> {
        if s.is_empty()
            || (s.len() > 1 && s.starts_with('0'))
            || !s.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(format!(
                "`.engine \"{raw}\"`: `{s}` is not a valid semver version number"
            ));
        }
        s.parse::<u64>()
            .map_err(|_| format!("`.engine \"{raw}\"`: `{s}` is out of range"))
    };
    let major = parse_num(parts[0])?;
    let minor = parse_num(parts[1])?;
    let patch = parse_num(parts[2])?;
    let pre = match pre {
        None => None,
        Some(p) => {
            if p.is_empty()
                || p.split('.').any(|id| {
                    id.is_empty()
                        || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                        || (id.bytes().all(|b| b.is_ascii_digit())
                            && id.len() > 1
                            && id.starts_with('0'))
                })
            {
                return Err(format!(
                    "`.engine \"{raw}\"`: invalid prerelease identifier `-{p}`"
                ));
            }
            Some(p.to_owned())
        }
    };
    Ok(Version {
        major,
        minor,
        patch,
        pre,
    })
}

/// Parse the argument text of a `.engine` setting directive: must be one quoted semver string.
pub fn parse_setting(text: &str) -> Result<(String, Version), String> {
    let toks = tokens(text).map_err(|e| {
        format!(
            "`.engine {text}`: {}",
            crate::code_rule_dsl::logic::front::Error::from(e)
        )
    })?;
    match toks.as_slice() {
        [(Tok::Str(raw), _, _)] => {
            let ver = parse_version(raw)?;
            Ok((raw.to_string(), ver))
        }
        _ => Err(format!(
            "`.engine {text}`: expected one quoted semver version (e.g. `.engine \"{CURRENT}\"`)"
        )),
    }
}

/// The parsed [`CURRENT`] engine version.
pub fn current() -> Version {
    parse_version(CURRENT).expect("CURRENT is a valid semver version")
}

/// Check `version` (as written `raw`) against `engine_current`.
///
/// - `version > engine_current`: returns `Err` (refuse to run).
/// - `version < engine_current`: returns `Ok(Some(warning))` (warn, still allow).
/// - `version == engine_current`: returns `Ok(None)`.
pub fn check_against(
    raw: &str,
    version: &Version,
    engine_current: &Version,
) -> Result<Option<String>, String> {
    match version.cmp(engine_current) {
        Ordering::Greater => Err(format!(
            ".engine \"{raw}\" requires Rerail engine {raw}, but this engine is {engine_current}; upgrade Rerail to run this rule"
        )),
        Ordering::Less => Ok(Some(format!(
            ".engine \"{raw}\" was written for an older Rerail engine (current is {engine_current}); consider updating the rule for {engine_current}"
        ))),
        Ordering::Equal => Ok(None),
    }
}

/// Check `version` against [`CURRENT`].
pub fn check(raw: &str, version: &Version) -> Result<Option<String>, String> {
    check_against(raw, version, &current())
}

/// Given all `("engine", text)` settings collected across a policy and its `#include`d files, return the highest
/// declared engine version and any older-engine warning.
pub fn summarize_settings(
    settings: &[(String, String)],
) -> Result<(Option<String>, Option<String>), String> {
    let mut highest: Option<(String, Version)> = None;
    for (key, text) in settings {
        if key != "engine" {
            continue;
        }
        let (raw, ver) = parse_setting(text)?;
        if highest.as_ref().is_none_or(|(_, best)| ver > *best) {
            highest = Some((raw, ver));
        }
    }
    match highest {
        None => Ok((None, None)),
        Some((raw, ver)) => {
            let warning = check(&raw, &ver)?;
            Ok((Some(raw), warning))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_semver_and_rejects_bad_forms() {
        assert_eq!(
            parse_version("0.3.0").unwrap(),
            Version {
                major: 0,
                minor: 3,
                patch: 0,
                pre: None
            }
        );
        assert_eq!(
            parse_version("0.3.0-next.1").unwrap(),
            Version {
                major: 0,
                minor: 3,
                patch: 0,
                pre: Some("next.1".to_owned())
            }
        );
        assert!(parse_version("v0.3.0").is_err());
        assert!(parse_version("0.3").is_err());
        assert!(parse_version("0.03.0").is_err());
        assert!(parse_version("0.3.0-").is_err());
        assert!(parse_setting("0.3.0").is_err());
        assert!(parse_setting("\"0.3.0\" extra").is_err());
        assert_eq!(parse_setting("\"0.3.0\"").unwrap().0, "0.3.0");
    }

    #[test]
    fn enforces_newer_and_warns_on_older() {
        let cur = parse_version("0.3.0").unwrap();
        assert_eq!(
            check_against("0.3.0", &parse_version("0.3.0").unwrap(), &cur).unwrap(),
            None
        );
        assert!(
            check_against("0.2.4", &parse_version("0.2.4").unwrap(), &cur)
                .unwrap()
                .is_some()
        );
        assert!(check_against(
            "0.3.0-next.1",
            &parse_version("0.3.0-next.1").unwrap(),
            &cur
        )
        .unwrap()
        .is_some());
        assert!(check_against("0.3.1", &parse_version("0.3.1").unwrap(), &cur).is_err());
        assert!(check_against("0.4.0", &parse_version("0.4.0").unwrap(), &cur).is_err());
    }

    #[test]
    fn summarize_picks_highest_across_includes() {
        let settings = vec![
            ("engine".to_owned(), "\"0.2.4\"".to_owned()),
            ("engine".to_owned(), format!("\"{CURRENT}\"")),
        ];
        assert_eq!(
            summarize_settings(&settings).unwrap(),
            (Some(CURRENT.to_owned()), None)
        );
    }
}
