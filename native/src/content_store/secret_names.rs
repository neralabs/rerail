//! Paths named like ones holding secrets: the content store never holds a copy of one, and a `.rerail` run never
//! reads one.
//!
//! The host owns the names (`SENSITIVE_FILE_NAMES` and `SENSITIVE_FOLDER_NAMES` in `src/engine/path-boundary.ts`)
//! and passes them with each attach or run; this module only reads them the way `sensitiveByName` there does, so the
//! list has one source.

use regex::Regex;
use std::path::{Path, PathBuf};

/// The names a host judges secret-like, compiled. File names are matched against a path's last segment,
/// case-insensitively, `*` standing for any run of characters and `{a,b}` for either word; folder names against every
/// segment, compared lowercased.
#[derive(Debug, Default)]
pub struct SecretNames {
    file: Option<Regex>,
    /// Lowercased.
    folders: Vec<String>,
}

impl SecretNames {
    /// `files` and `folders` as the host names them; an error names a file glob that does not compile.
    pub fn compile(files: &[String], folders: &[String]) -> Result<Self, String> {
        let file = if files.is_empty() {
            None
        } else {
            let alternatives = files.iter().map(|glob| glob_source(glob)).collect::<Vec<_>>().join("|");
            Some(
                Regex::new(&format!("(?i)^(?:{alternatives})$"))
                    .map_err(|error| format!("invalid secret file name: {error}"))?,
            )
        };
        Ok(Self { file, folders: folders.iter().map(|folder| folder.to_lowercase()).collect() })
    }

    /// Whether the `/`-separated `path` under `prefix` (a path prefix, `""` or `dir/`) is named
    /// like one holding secrets: a folder on the way, in `prefix` or `path`, or its file.
    pub fn matches(&self, prefix: &str, path: &str) -> bool {
        let mut segments = prefix.split('/').chain(path.split('/')).filter(|segment| !segment.is_empty());
        if segments.any(|segment| self.is_folder(segment)) {
            return true;
        }
        let name = path.rsplit('/').find(|segment| !segment.is_empty());
        match (&self.file, name) {
            (Some(file), Some(name)) => file.is_match(name),
            _ => false,
        }
    }

    /// The names as a run under `root` judges its files (`SecretRoot::withholds`).
    pub fn at(&self, root: &Path) -> SecretRoot<'_> {
        SecretRoot { names: self, root: root.to_path_buf(), real_root: dunce::canonicalize(root).ok(), folders: Default::default() }
    }

    fn is_folder(&self, segment: &str) -> bool {
        if segment.is_ascii() {
            self.folders.iter().any(|folder| folder.eq_ignore_ascii_case(segment))
        } else {
            self.folders.contains(&segment.to_lowercase())
        }
    }
}

/// The names a host judges secret-like, as a run under `root` reads its files: each folder's real path found once.
pub struct SecretRoot<'n> {
    names: &'n SecretNames,
    root: PathBuf,
    /// `root`'s real path; none where it cannot be read, so the run reads nothing under it.
    real_root: Option<PathBuf>,
    /// Each folder's real path, by its path as spelled under `root`; none where it cannot be read.
    folders: std::cell::RefCell<std::collections::HashMap<PathBuf, Option<PathBuf>>>,
}

impl SecretRoot<'_> {
    /// Whether the run leaves out the root-relative, `/`-separated `path`: it is named like one holding secrets, or
    /// where it really is (every link on the way followed, a folder's as a file's) is outside `root` or named so, as
    /// `checkoutPathBoundary` judges a link. A file is read through its links, so the name it is spelled by would let a
    /// rule read a secret under an innocent one, or a file outside the checkout (Rerail's own state among them).
    pub fn withholds(&self, path: &str) -> bool {
        if self.names.matches("", path) {
            return true;
        }
        let Some(real_root) = &self.real_root else { return true };
        let spelled = self.root.join(path);
        let Some(real) = self.real(&spelled) else { return false };
        let Ok(inside) = real.strip_prefix(real_root) else { return true };
        let slashed = inside.components().map(|part| part.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
        self.names.matches("", &slashed)
    }

    /// Where `spelled` really is: its folder's real path (found once a folder) and its name, or, for a link, where the
    /// link leads. None where it does not exist, which a read then finds missing.
    fn real(&self, spelled: &Path) -> Option<PathBuf> {
        let meta = std::fs::symlink_metadata(spelled).ok()?;
        if meta.file_type().is_symlink() {
            return dunce::canonicalize(spelled).ok();
        }
        let (folder, name) = (spelled.parent()?, spelled.file_name()?);
        let mut folders = self.folders.borrow_mut();
        let real_folder = folders.entry(folder.to_path_buf()).or_insert_with(|| dunce::canonicalize(folder).ok()).clone()?;
        Some(real_folder.join(name))
    }
}

/// A file name glob as a regular expression's source, as `globSource` in `path-boundary.ts` reads
/// it: `*` is any run of characters, `{a,b}` either word, anything else itself.
fn glob_source(glob: &str) -> String {
    let mut source = String::new();
    let mut rest = glob;
    while let Some(first) = rest.chars().next() {
        if first == '*' {
            source.push_str(".*");
            rest = &rest[1..];
        } else if first == '{'
            && let Some(close) = rest[1..].find(['{', '}'])
            && rest.as_bytes()[1 + close] == b'}'
        {
            let choices = rest[1..1 + close].split(',').map(regex::escape).collect::<Vec<_>>().join("|");
            source.push_str(&format!("(?:{choices})"));
            rest = &rest[close + 2..];
        } else {
            let end = rest[1..].find(['*', '{']).map_or(rest.len(), |index| index + 1);
            source.push_str(&regex::escape(&rest[..end]));
            rest = &rest[end..];
        }
    }
    source
}

#[cfg(test)]
pub mod tests {
    use super::SecretNames;

    /// The shapes `SENSITIVE_FILE_NAMES` uses; `path-boundary.test.ts` judges the same paths.
    pub fn names() -> SecretNames {
        let data = "{json,yaml,yml,xml,ini,toml,conf,cfg,properties,txt,csv,env}";
        let files = [
            ".env",
            ".env.*",
            "id_rsa*",
            "*.pem",
            "credentials",
            &format!("credentials{{-,_}}*.{data}"),
            "secrets.*",
            &format!("*secret*.{data}"),
            ".*_history",
            "service-account*.json",
            "*-key.json",
            "kubeconfig.{json,yaml,yml}",
        ]
        .map(str::to_owned);
        SecretNames::compile(&files, &[".ssh", ".aws"].map(str::to_owned)).unwrap()
    }

    #[test]
    fn judges_paths_as_sensitive_by_name_does() {
        let names = names();
        for path in [
            ".env",
            "app/.env.local",
            "deploy/secrets.yaml",
            "SECRETS.YML",
            "keys/id_rsa.pub",
            "tls/server.pem",
            "credentials",
            "config/credentials-prod.json",
            "config/app-secrets.yaml",
            "config/client_secret.json",
            ".zsh_history",
            "ops/service-account-ci.json",
            "gcp-key.json",
            "kubeconfig.yaml",
            "home/.ssh/config",
            "home/.AWS/notes.txt",
        ] {
            assert!(names.matches("", path), "{path}");
        }
        for path in [
            "src/a.ts",
            "src/secret-manager.ts",
            "src/credentials-helper.ts",
            "keyboard.json",
            "kubeconfig.ts",
            "docs/env.md",
            ".github/workflows/ci.yml",
            "secrets",
        ] {
            assert!(!names.matches("", path), "{path}");
        }
    }

    #[test]
    fn a_folder_above_the_workspace_root_counts() {
        let names = names();
        assert!(names.matches("ops/.ssh/", "notes.txt"));
        assert!(!names.matches("ops/", "notes.txt"));
    }

    #[test]
    fn literal_glob_characters_stay_literal_and_no_names_match_nothing() {
        let literal = SecretNames::compile(&["a.b", "{x", "c+d"].map(str::to_owned), &[]).unwrap();
        assert!(literal.matches("", "a.b") && !literal.matches("", "axb"));
        assert!(literal.matches("", "{x") && literal.matches("", "c+d"));
        assert!(!SecretNames::default().matches("", "secrets.yaml"));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_is_judged_by_where_it_leads_too() {
        let base = std::env::temp_dir().join(format!("rerail-secret-names-link-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (root, outside) = (base.join("checkout"), base.join("home"));
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::create_dir_all(outside.join(".kube")).unwrap();
        std::fs::write(root.join("config/service-account.json"), "{}").unwrap();
        std::fs::write(root.join("config/app.json"), "{}").unwrap();
        std::fs::write(outside.join(".kube/config"), "token").unwrap();
        std::fs::write(outside.join("daemon.json"), "{}").unwrap();
        std::os::unix::fs::symlink("../config/service-account.json", root.join("config/innocent.json")).unwrap();
        std::os::unix::fs::symlink("app.json", root.join("config/plain.json")).unwrap();
        // A folder on the way that links to a secret folder, and a file that links out of the checkout.
        std::os::unix::fs::symlink(outside.join(".kube"), root.join("k")).unwrap();
        std::os::unix::fs::symlink(outside.join("daemon.json"), root.join("state.json")).unwrap();
        // A folder that links within the checkout leads to what it holds there.
        std::os::unix::fs::symlink("config", root.join("settings")).unwrap();
        let names = names();
        let at = names.at(&root);
        let judged = [
            "config/service-account.json", "config/innocent.json", "config/app.json", "config/plain.json",
            "k/config", "state.json", "settings/app.json", "settings/service-account.json", "config/missing.json",
        ]
        .map(|path| at.withholds(path));
        let _ = std::fs::remove_dir_all(&base);
        assert_eq!(judged, [true, true, false, false, true, true, false, true, false]);
    }
}
