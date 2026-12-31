//! Compatibility with installs from before the project was renamed from 9AIHub
//! to 9Hub (ADR-021). Existing files stay where they are; nothing is moved.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

const OLD_ENV_PREFIX: &str = "NINEAIHUB_";
const ENV_PREFIX: &str = "NINEHUB_";

/// `<base>/9hub`, or `<base>/9aihub` when only that one exists.
pub(crate) fn dir(base: &Path) -> PathBuf {
    prefer_existing(base.join("9hub"), base.join("9aihub"))
}

/// `<dir>/9hub.db`, or `<dir>/9aihub.db` when only that one exists.
pub(crate) fn db_file(dir: &Path) -> PathBuf {
    prefer_existing(dir.join("9hub.db"), dir.join("9aihub.db"))
}

fn prefer_existing(new: PathBuf, old: PathBuf) -> PathBuf {
    if !new.exists() && old.exists() {
        old
    } else {
        new
    }
}

/// Make `NINEAIHUB_*` variables work under their new `NINEHUB_*` names. A new
/// name that is already set wins. Call first thing in `main`, before any
/// thread starts and before arguments are parsed.
pub fn adopt_legacy_env() {
    for (key, value) in renamed(std::env::vars_os()) {
        if std::env::var_os(&key).is_none() {
            std::env::set_var(key, value);
        }
    }
}

fn renamed(vars: impl Iterator<Item = (OsString, OsString)>) -> Vec<(String, OsString)> {
    vars.filter_map(|(k, v)| {
        let rest = k.to_str()?.strip_prefix(OLD_ENV_PREFIX)?;
        Some((format!("{ENV_PREFIX}{rest}"), v))
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_locations_are_used_only_when_alone() {
        let t = tempfile::tempdir().unwrap();
        let base = t.path();
        assert_eq!(dir(base), base.join("9hub"));
        assert_eq!(db_file(base), base.join("9hub.db"));

        std::fs::create_dir(base.join("9aihub")).unwrap();
        std::fs::write(base.join("9aihub.db"), "").unwrap();
        assert_eq!(dir(base), base.join("9aihub"));
        assert_eq!(crate::Paths::under(base).db_file, base.join("9aihub.db"));

        std::fs::create_dir(base.join("9hub")).unwrap();
        std::fs::write(base.join("9hub.db"), "").unwrap();
        assert_eq!(dir(base), base.join("9hub"));
        assert_eq!(db_file(base), base.join("9hub.db"));
    }

    #[test]
    fn old_env_names_are_translated() {
        let vars = [
            ("NINEAIHUB_PORT", "1"),
            ("NINEHUB_HOST", "h"),
            ("PATH", "p"),
        ];
        let got = renamed(vars.iter().map(|(k, v)| (k.into(), v.into())));
        assert_eq!(got, vec![("NINEHUB_PORT".to_string(), OsString::from("1"))]);
    }
}
