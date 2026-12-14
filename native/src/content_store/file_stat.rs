//! Whether a file still holds what Rerail read, from its metadata alone: the one rule the file
//! observer (`observe`) and the corpus stat index (`corpus_runs`) share.
//!
//! A file holds what was read while its stat equals the stat taken before the read, once that stat
//! was recorded over [`RACY_NS`] after the file last changed (git's racy rule: a write in the same
//! tick as the recording can keep the stat). The stat carries the change time where the system
//! keeps one that every write moves: Unix's ctime, and on Windows NTFS's or ReFS's change time on a
//! volume of this machine. A write that keeps the size and puts the modification time back
//! (`touch -r`, a copy or an extraction that keeps times) still moves it. Where Windows keeps no
//! change time to trust (FAT and exFAT, a network share, a cloud placeholder or offline file, a
//! file that refuses the attributes handle), the change time reads 0 and the size and modification
//! time decide, as they do for Git and for the Git workspace (`git_workspace/worktree_stat.rs`).

use std::path::Path;

/// How long before its recording a file must have last changed for its stat to be trusted (git's
/// racy rule, with margin for file systems whose times are coarse).
pub const RACY_NS: i64 = 2_000_000_000;

/// A file's stat as Rerail compares it: device, inode, size, and the modification and change times
/// in nanoseconds since 1970. Windows gives no device or inode here: both are 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FileStat {
    pub dev: i64,
    pub ino: i64,
    pub size: i64,
    pub mtime_ns: i64,
    pub ctime_ns: i64,
}

impl FileStat {
    /// The metadata of what `path` names, links followed, and its stat.
    pub fn read(path: &Path) -> Option<(std::fs::Metadata, FileStat)> {
        platform::read(path)
    }

    /// The stat of what `path` names, links followed.
    pub fn at(path: &Path) -> Option<FileStat> {
        Self::read(path).map(|(_, stat)| stat)
    }

    /// Whether a file whose stat is `now` still holds what was read when this stat was taken,
    /// recorded at `recorded_ns`.
    pub fn holds(&self, recorded_ns: i64, now: &FileStat) -> bool {
        self == now && !self.racy(recorded_ns)
    }

    /// Whether the file last changed less than [`RACY_NS`] before `recorded_ns`, by its
    /// modification or its change time: a later write in the same tick may have kept this stat.
    pub fn racy(&self, recorded_ns: i64) -> bool {
        self.mtime_ns.max(self.ctime_ns) >= recorded_ns - RACY_NS
    }
}

/// `time` in nanoseconds since 1970, 0 where there is none.
#[cfg(not(unix))]
fn ns_since_1970(time: std::io::Result<std::time::SystemTime>) -> i64 {
    time.ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos() as i64)
}

#[cfg(unix)]
mod platform {
    use super::FileStat;
    use std::os::unix::fs::MetadataExt as _;
    use std::path::Path;

    pub(super) fn read(path: &Path) -> Option<(std::fs::Metadata, FileStat)> {
        let m = std::fs::metadata(path).ok()?;
        let ns = |s: i64, n: i64| s.saturating_mul(1_000_000_000).saturating_add(n);
        let stat = FileStat {
            dev: m.dev() as i64,
            ino: m.ino() as i64,
            size: m.len() as i64,
            mtime_ns: ns(m.mtime(), m.mtime_nsec()),
            ctime_ns: ns(m.ctime(), m.ctime_nsec()),
        };
        Some((m, stat))
    }
}

#[cfg(windows)]
mod platform {
    use super::FileStat;
    use crate::git_workspace::VolumeAnswers;
    use std::path::Path;
    use std::sync::LazyLock;

    /// Each volume's answer to whether it keeps a change time to trust, for the process.
    static VOLUMES: LazyLock<VolumeAnswers> = LazyLock::new(VolumeAnswers::default);

    pub(super) fn read(path: &Path) -> Option<(std::fs::Metadata, FileStat)> {
        read_with(path, &VOLUMES)
    }

    /// One attributes handle answers the metadata and the change time, opened as `metadata` opens
    /// a path: links followed, a directory too. A file that refuses the handle gives its metadata
    /// alone.
    pub(super) fn read_with(
        path: &Path,
        volumes: &VolumeAnswers,
    ) -> Option<(std::fs::Metadata, FileStat)> {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_BACKUP_SEMANTICS, FILE_READ_ATTRIBUTES,
        };
        let opened = std::fs::File::options()
            .access_mode(FILE_READ_ATTRIBUTES)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(path);
        let Ok(file) = opened else {
            let m = std::fs::metadata(path).ok()?;
            let stat = of(&m, 0);
            return Some((m, stat));
        };
        let m = file.metadata().ok()?;
        // Windows counts 100 ns ticks since 1601.
        let ticks = crate::git_workspace::trusted_change_time(file, volumes);
        let changed = ticks.map_or(0, |t| (t - 116_444_736_000_000_000).saturating_mul(100));
        let stat = of(&m, changed);
        Some((m, stat))
    }

    fn of(m: &std::fs::Metadata, ctime_ns: i64) -> FileStat {
        FileStat {
            size: m.len() as i64,
            mtime_ns: super::ns_since_1970(m.modified()),
            ctime_ns,
            ..FileStat::default()
        }
    }
}

#[cfg(not(any(unix, windows)))]
mod platform {
    use super::FileStat;
    use std::path::Path;

    /// No change time and no inode here (wasm32): the size and modification time decide.
    pub(super) fn read(path: &Path) -> Option<(std::fs::Metadata, FileStat)> {
        let m = std::fs::metadata(path).ok()?;
        let stat = FileStat {
            size: m.len() as i64,
            mtime_ns: super::ns_since_1970(m.modified()),
            ..FileStat::default()
        };
        Some((m, stat))
    }
}

#[cfg(all(test, windows))]
mod tests {
    /// The rule the Git workspace applies (docs/windows.md): a network share's change time is kept
    /// by the server's file system, so the stat reads none there and the size and modification
    /// time decide.
    #[test]
    fn a_network_shares_change_time_is_not_read() {
        use crate::git_workspace::{VolumeAnswers, files_are_on_a_share};
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.py");
        std::fs::write(&file, "x = 1\n").unwrap();
        let ctime = |share| {
            files_are_on_a_share(share);
            let read = super::platform::read_with(&file, &VolumeAnswers::default());
            files_are_on_a_share(false);
            read.unwrap().1.ctime_ns
        };
        assert_ne!(ctime(false), 0);
        assert_eq!(ctime(true), 0);
    }
}
