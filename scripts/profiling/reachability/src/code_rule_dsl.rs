//! The engine's `code_rule_dsl` paths the SQL tracer names, around the production source.
// The engine's source keeps its own layout.
#[rustfmt::skip]
#[allow(dead_code, unused_imports)]
#[path = "../../../../native/crates/prof/src/code_rule_dsl/sql_frame.rs"]
pub(crate) mod sql_frame;

#[rustfmt::skip]
#[allow(dead_code, unused_imports)]
#[path = "../../../../native/crates/sql_profile/src/code_rule_dsl/sql_profile.rs"]
mod sql;

/// The engine's run profile, as when it is off: the tracer writes only its own capture.
pub(crate) mod logic {
    pub(crate) mod profile {
        pub(crate) fn on() -> bool {
            false
        }
        pub(crate) fn directory() -> Option<std::path::PathBuf> {
            None
        }
        pub(crate) fn setting<T>(read: impl FnOnce() -> T) -> T {
            read()
        }
        pub(crate) fn note(_key: String, _text: impl FnOnce() -> String) {}
        pub(crate) fn normal(sql: &str) -> String {
            sql.split_whitespace().collect::<Vec<_>>().join(" ")
        }
        pub(crate) fn sql(
            _text: String,
            _ns: u64,
            _vm: u64,
            _scan: u64,
            _sort: u64,
            _autoindex: u64,
        ) {
        }
    }
}

/// The engine's admission ledger, as when no run admits statements: nothing observes the tracer's.
mod sql_admission {
    pub(in crate::code_rule_dsl) mod observer {
        use rusqlite::ffi::sqlite3_stmt;

        pub enum Observed {}

        impl Observed {
            pub(crate) unsafe fn start(&self, _statement: *mut sqlite3_stmt) {
                match *self {}
            }
            pub(crate) unsafe fn end(&self, _statement: *mut sqlite3_stmt) {
                match *self {}
            }
        }
    }
}
