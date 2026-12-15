//! The names a host judges secret-like, as it passes them: with the storage attach (the content store never holds a
//! copy of such a file) and with a `.rerail` run (which never reads one). `content_store::secret_names` reads them.

use crate::code_rule_dsl::json::invalid;
use crate::content_store::secret_names::SecretNames;
use napi::Result;
use napi_derive::napi;
use serde::Deserialize;

/// The names a host judges secret-like (`SENSITIVE_FILE_NAMES` and `SENSITIVE_FOLDER_NAMES` in
/// `src/engine/path-boundary.ts`). `files` are matched against a path's last segment, case-insensitively, `*` standing
/// for any run of characters and `{a,b}` for either word; `folders` against every segment, compared lowercased.
#[napi(object)]
#[derive(Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SecretNamePatterns {
    pub files: Vec<String>,
    pub folders: Vec<String>,
}

impl SecretNamePatterns {
    /// The names, compiled.
    pub fn compiled(&self) -> Result<SecretNames> {
        SecretNames::compile(&self.files, &self.folders).map_err(invalid)
    }
}
