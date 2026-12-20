//! A run's frame kept across processes (t33 K4): the leaves the run read, each with its digest (`Report::consulted`),
//! its plans, its program's summary (what `changes_of` reads of it) and the output image it wrote, under its
//! identity. A later process whose run of the same identity finds every leaf as it was (`leaves::still`) takes the
//! image as the run's and evaluates nothing: the empty leaf delta stops before the program is prepared.
//!
//! One mechanism for every run kept this way (decision 0659): the whole run's (`reuse`), phase 1's
//! (`phases::phase_one`), the constants' (`constants`) and a command's (`reuse::command`). Kept facts
//! of the store (`plan::kept_entry`), a partition a frame, held by a small source and the frames' plan, which the
//! run's manifest names (`named`), so collection keeps a frame while it keeps the run.
//!
//! The image is a derived fact, written once where the run computed it (decision 0353: not a copy): phase 1's
//! exports are read off it as its run read them (`phases::read_exports`), and the whole run writes it as its output.

use crate::code_rule_dsl::logic::front::Value;
use crate::code_rule_dsl::logic::plan::kept_entry::Entries;
use crate::code_rule_dsl::logic::program_facts::Facts;
use crate::content_store::{ContentStore, HashKey};
use sha2::{Digest as _, Sha256};

const ENTRIES: Entries = Entries::new("rerail.frame");
/// `(kind, path, digest)`: a leaf the run read.
const READ: &str = "frame_read";
/// The run's plans, in hex: a run that takes the frame names them as its own.
const PLAN: &str = "frame_plan";
/// The program's parts `changes_of` reads (`Summary`), as their bytes.
const SUMMARY: &str = "frame_summary";
/// The output image's length in bytes, one row.
const SIZE: &str = "frame_size";
/// The output image, a word a row (eight bytes, little-endian), in order.
const IMAGE: &str = "frame_image";
/// The frame this one leads to, in hex: a command's frame names its run's (`reuse::command`).
const THEN: &str = "frame_then";
/// A phase export persisted as a canonical `blocks::layer::Layer` `.blk` file (Option A):
/// `(export_name, blk_filename, domains_codes, atoms_max_i64, state_digest_i64)`.
const LAYER: &str = "frame_layer";

/// Reference to one phase export persisted as a committed `blocks::layer::Layer` `.blk` file beside the store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayerRef {
    pub export: String,
    pub file: String,
    pub domains: String,
    pub atoms_max: u32,
    pub state_digest: u64,
}

/// Directory holding frozen `blocks::layer::Layer` `.blk` files beside `store` (mode `0700`, decision 0574).
pub fn layers_dir(store: &ContentStore) -> std::path::PathBuf {
    let db = store.database_path();
    let stem = db.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "store".to_owned());
    db.with_file_name(format!("{stem}.layers"))
}

/// Compact encoding of `BlockExport` column domains (`Name`/`Path`/`Int`).
pub fn encode_domains(domains: &[crate::code_rule_dsl::logic::plan::lower::Domain]) -> String {
    use crate::code_rule_dsl::logic::plan::lower::Domain;
    domains
        .iter()
        .map(|d| match d {
            Domain::Name => 'n',
            Domain::Path => 'p',
            _ => 'i',
        })
        .collect()
}

/// Decodes a domain string produced by [`encode_domains`].
pub fn decode_domains(s: &str) -> Option<Vec<crate::code_rule_dsl::logic::plan::lower::Domain>> {
    use crate::code_rule_dsl::logic::plan::lower::Domain;
    if s.is_empty() {
        return None;
    }
    s.chars()
        .map(|c| match c {
            'n' => Some(Domain::Name),
            'p' => Some(Domain::Path),
            'i' => Some(Domain::Int),
            _ => None,
        })
        .collect()
}

fn source_text(key: &[u8; 32]) -> String {
    format!("rerail/frame\0{}", crate::content_store::observe::hex(key))
}

/// The frames' plan: the build and the schema.
fn plan() -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"rerail.frame/v1\0");
    hash.update(crate::code_rule_dsl::build_ids::engine().as_bytes());
    hash.finalize().into()
}

/// The small source and the plan the frame `key` is held by: the run's manifest names both.
pub fn named(key: &[u8; 32]) -> (String, [u8; 32]) {
    (source_text(key), plan())
}

/// A run's frame: the leaves it read, its plans, its program's summary and its output image; or a command's: the
/// leaves it read before its run (its rule files), and the run's frame (`then`).
/// Its image is borrowed where the caller holds it (the run's outputs as written, the constants' rows), owned as
/// read back (`get`): a put writes its words from where it lies.
#[derive(Clone, Default)]
pub struct Frame<'a> {
    pub reads: Vec<(String, String, String)>,
    pub plans: rerail_blocks::vector::Vector<[u8; 32]>,
    pub summary: Vec<u8>,
    pub image: std::borrow::Cow<'a, [u8]>,
    pub layers: Vec<LayerRef>,
    pub then: Option<[u8; 32]>,
}

impl Frame<'_> {
    /// The frame's facts, as kept.
    fn facts(&self) -> Facts {
        let s = |x: &str| Value::Str(x.to_owned().into());
        let mut facts = Facts::new();
        facts.insert(READ.to_owned(), self.reads.iter().map(|(k, p, d)| vec![s(k), s(p), s(d)].into()).collect());
        facts.insert(PLAN.to_owned(), self.plans.iter().map(|p| vec![s(&crate::content_store::observe::hex(p))].into()).collect());
        facts.insert(SUMMARY.to_owned(), vec![vec![s(&String::from_utf8_lossy(&self.summary))].into()]);
        if let Some(then) = &self.then {
            facts.insert(THEN.to_owned(), vec![vec![s(&crate::content_store::observe::hex(then))].into()]);
        }
        if !self.layers.is_empty() {
            facts.insert(
                LAYER.to_owned(),
                self.layers
                    .iter()
                    .map(|l| {
                        vec![
                            s(&l.export),
                            s(&l.file),
                            s(&l.domains),
                            Value::Int(i64::from(l.atoms_max)),
                            Value::Int(l.state_digest as i64),
                        ]
                        .into()
                    })
                    .collect(),
            );
        }
        facts.insert(SIZE.to_owned(), vec![vec![Value::Int(self.image.len() as i64)].into()]);
        facts
    }

    /// The image's words (`IMAGE`), each 8 bytes little-endian, the last padded with zeros: written into its block
    /// from here (`Entries::put_with`), not a row made of each.
    fn image_words(&self) -> Vec<i64> {
        self.image.chunks(8).map(|w| {
            let mut b = [0u8; 8];
            b[..w.len()].copy_from_slice(w);
            i64::from_le_bytes(b)
        }).collect()
    }
}

/// Keeps `frame` as the frame `key`, behind the run.
pub fn put(store: &ContentStore, key: &[u8; 32], frame: &Frame<'_>) {
    let holder = HashKey::sha256(source_text(key).as_bytes()).sha256_bytes().expect("a sha256 key");
    let words = frame.image_words();
    ENTRIES.put_with(store, Entries::part(key), holder, Some(plan()), &frame.facts(), &[(IMAGE, &words)]);
}

#[derive(Default)]
struct PendingPutState {
    next_seq: u64,
    running: std::collections::BTreeSet<u64>,
    handles: Vec<(u64, std::thread::JoinHandle<()>)>,
}

/// Background `put_async` handles, per shared caller object (decision 0442), tracked by sequence number so concurrent
/// `wait_pending` callers never return early after another caller takes a handle to join.
#[derive(Default)]
struct PendingPuts {
    state: std::sync::Mutex<PendingPutState>,
    done: std::sync::Condvar,
}

impl PendingPuts {
    fn begin(&self) -> u64 {
        let mut guard = self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let seq = guard.next_seq;
        guard.next_seq += 1;
        guard.running.insert(seq);
        seq
    }

    fn finish(&self, seq: u64) {
        let mut guard = self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.running.remove(&seq);
        self.done.notify_all();
    }

    fn push(&self, seq: u64, handle: std::thread::JoinHandle<()>) {
        self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).handles.push((seq, handle));
    }

    fn wait(&self) {
        let mut guard = self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let target = guard.next_seq;
        loop {
            let mut due = Vec::new();
            let mut later = Vec::new();
            for (seq, handle) in std::mem::take(&mut guard.handles) {
                if seq < target {
                    due.push(handle);
                } else {
                    later.push((seq, handle));
                }
            }
            guard.handles = later;
            if !due.is_empty() {
                drop(guard);
                for h in due {
                    let _ = h.join();
                }
                guard = self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                continue;
            }
            if guard.running.first().is_none_or(|&oldest| oldest >= target) {
                break;
            }
            guard = self.done.wait(guard).unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }
}

struct PendingPutGuard {
    pending: std::sync::Arc<PendingPuts>,
    seq: u64,
}

impl Drop for PendingPutGuard {
    fn drop(&mut self) {
        self.pending.finish(self.seq);
    }
}

/// Queues `frame::put` on a background thread so a nested phase can hand its exports to the main run immediately
/// without blocking the main thread while encoding `frame_read` + `frame_image`. Always drained via [`wait_pending`]
/// before the outermost run drains write-back and flushes observations.
pub fn put_async(store: std::sync::Arc<ContentStore>, key: [u8; 32], frame: Frame<'static>) {
    let layers = frame.layers;
    let image = frame.image.into_owned();
    put_async_with(store, key, frame.reads, frame.plans, frame.summary, Box::new(move || (image, layers)));
}

/// Like [`put_async`], computing the frame's output image bytes and `LayerRef` handles on the background thread so
/// a nested phase hands its exports directly to the caller on the critical path while persisting any changed `.blk`
/// `Layer` files asynchronously.
pub fn put_async_with(
    store: std::sync::Arc<ContentStore>,
    key: [u8; 32],
    reads: Vec<(String, String, String)>,
    plans: rerail_blocks::vector::Vector<[u8; 32]>,
    summary: Vec<u8>,
    make_payload: Box<dyn FnOnce() -> (Vec<u8>, Vec<LayerRef>) + Send>,
) {
    let (carry, state_here) = (
        crate::code_rule_dsl::logic::profile::carry(),
        crate::code_rule_dsl::logic::run_state::Carry::here(),
    );
    let pending = crate::code_rule_dsl::logic::profile::shared::<PendingPuts>();
    let seq = pending.begin();
    let worker_pending = std::sync::Arc::clone(&pending);
    let builder = std::thread::Builder::new().name("rerail-frame-put".into());
    match builder.spawn(move || {
        // Declared first so it drops last, notifying waiters only after `put` and `Arc<ContentStore>` finish.
        let _finish = PendingPutGuard { pending: worker_pending, seq };
        crate::code_rule_dsl::logic::profile::engine_thread();
        // Frame persistence runs behind the run (decision 0104) while `carry` still carries the parent wave's `Stage`.
        crate::code_rule_dsl::logic::profile::behind_the_run();
        let _in = carry.enter("frame::put_async");
        let _state = state_here.enter();
        // Bind moved captures as locals after `_in` so they drop while still inside the carried run
        // (`ContentStore::drop` queues atoms through `write_back`, which reads `Budgets`, decision 0442).
        let (store, make_payload, reads, plans, summary) = (store, make_payload, reads, plans, summary);
        // Bind an independent write-back wave scope (dropped before `store` and `_finish`) so `frame::put` is always
        // sealed even if the spawning phase's `Waves` guard already dropped before this background thread ran.
        let _waves = crate::content_store::write_back::run_waves();
        let (image, layers) = make_payload();
        put(&store, &key, &Frame { reads, plans, summary, image: image.into(), layers, then: None });
    }) {
        Ok(handle) => pending.push(seq, handle),
        Err(_) => {
            pending.finish(seq);
            // Fallback only if OS refuses thread spawn (cannot recover moved `run`, so nothing queued).
        }
    }
}

/// Waits for all background `put_async` threads (and any background `CorpusMemoLayer` writes) started before this call
/// so every write is queued before the outermost run drains the store.
pub fn wait_pending() {
    crate::code_rule_dsl::logic::plan::corpus::memo_layer::wait_pending();
    crate::code_rule_dsl::logic::profile::shared::<PendingPuts>().wait();
}

/// A run's frame without its output image: checked first (`get_meta`), so an edit that misses never reads the image
/// from the store (`get_image`).
#[derive(Clone, Default)]
pub struct FrameMeta {
    pub reads: Vec<(String, String, String)>,
    pub plans: rerail_blocks::vector::Vector<[u8; 32]>,
    pub summary: Vec<u8>,
    pub size: usize,
    pub layers: Vec<LayerRef>,
    pub then: Option<[u8; 32]>,
}

/// The metadata of frame `key` (everything except `IMAGE`), read where the store keeps it.
pub fn get_meta(store: &ContentStore, key: &[u8; 32]) -> Option<FrameMeta> {
    let (mut reads, mut plans, mut layers) = (Vec::new(), Vec::new(), Vec::new());
    let (mut summary, mut size, mut then) = (None, None, None);
    let mut whole = true;
    let (found, bad) = ENTRIES.visit(store, Some(&[Entries::part(key)]), &|rel| rel != IMAGE, &mut |_, rel, row| {
        match rel {
            READ => match (row.text(0), row.text(1), row.text(2)) {
                (Some(k), Some(p), Some(d)) => reads.push((row.at, (k.to_string(), p.to_string(), d.to_string()))),
                _ => whole = false,
            },
            PLAN => match row.text(0).and_then(|h| crate::content_store::observe::unhex(&h)) {
                Some(p) => plans.push((row.at, p)),
                None => whole = false,
            },
            LAYER => match (row.text(0), row.text(1), row.text(2), row.int(3), row.int(4)) {
                (Some(export), Some(file), Some(domains), Some(atoms_max), Some(state_digest)) => {
                    if let Ok(atoms_max) = u32::try_from(atoms_max) {
                        layers.push((
                            row.at,
                            LayerRef {
                                export: export.to_string(),
                                file: file.to_string(),
                                domains: domains.to_string(),
                                atoms_max,
                                state_digest: state_digest as u64,
                            },
                        ));
                    } else {
                        whole = false;
                    }
                }
                _ => whole = false,
            },
            SUMMARY => summary = row.text(0).map(|t| t.to_string().into_bytes()),
            SIZE => size = row.int(0),
            THEN => then = row.text(0).and_then(|h| crate::content_store::observe::unhex(&h)),
            _ => {}
        }
        true
    });
    if found.is_empty() || !bad.is_empty() || !whole {
        return None;
    }
    let size = usize::try_from(size?).ok()?;
    Some(FrameMeta {
        reads: ordered(reads),
        plans: ordered(plans).into_iter().collect(),
        summary: summary?,
        size,
        layers: ordered(layers),
        then,
    })
}

/// The output image of frame `key`, of expected byte length `size` (`FrameMeta::size`).
pub fn get_image(store: &ContentStore, key: &[u8; 32], size: usize) -> Option<Vec<u8>> {
    if size == 0 {
        return Some(Vec::new());
    }
    let mut words = Vec::with_capacity(size.div_ceil(8));
    let mut whole = true;
    let (found, bad) = ENTRIES.visit(store, Some(&[Entries::part(key)]), &|rel| rel == IMAGE, &mut |_, rel, row| {
        if rel == IMAGE {
            match row.int(0) {
                Some(w) => words.push((row.at, w)),
                None => whole = false,
            }
        }
        true
    });
    if found.is_empty() || !bad.is_empty() || !whole {
        return None;
    }
    let ordered_words = ordered(words);
    let mut image = Vec::with_capacity(ordered_words.len() * 8);
    for w in ordered_words {
        image.extend_from_slice(&w.to_le_bytes());
    }
    if image.len() < size || image.len() > size + 7 {
        return None;
    }
    image.truncate(size);
    Some(image)
}

/// The frame `key`, read where the store keeps it; `None` where it keeps none, or one that does not read.
pub fn get(store: &ContentStore, key: &[u8; 32]) -> Option<Frame<'static>> {
    let meta = get_meta(store, key)?;
    let image = get_image(store, key, meta.size)?;
    Some(Frame { reads: meta.reads, plans: meta.plans, summary: meta.summary, image: image.into(), layers: meta.layers, then: meta.then })
}

/// Rows read with their places, in their relation's order.
fn ordered<T>(mut rows: Vec<(i64, T)>) -> Vec<T> {
    rows.sort_by_key(|(at, _)| *at);
    rows.into_iter().map(|(_, x)| x).collect()
}

#[cfg(test)]
mod tests {
    /// A frame put is read back whole: its image's words written into their block from where they lie
    /// (`Entries::put_with`) read as the rows of one integer each did, the last word's padding cut.
    #[test]
    fn a_frame_reads_back_as_it_was_put() {
        let dir = tempfile::tempdir().unwrap();
        let store = crate::content_store::ContentStore::open(&dir.path().join("facts.sqlite")).unwrap();
        let frame = super::Frame {
            reads: vec![("k".into(), "p".into(), "d".into()), ("k2".into(), "p2".into(), "d2".into())],
            plans: rerail_blocks::vector![[3u8; 32], [4u8; 32]],
            summary: b"the summary".to_vec(),
            image: (0..1003u32).map(|i| (i * 7 + 1) as u8).collect::<Vec<u8>>().into(),
            layers: vec![super::LayerRef {
                export: "reads_at".into(),
                file: "abc-reads_at.blk".into(),
                domains: "nn".into(),
                atoms_max: 42,
                state_digest: 0x1234_5678_9abc_def0,
            }],
            then: Some([5; 32]),
        };
        let key = [9u8; 32];
        super::put(&store, &key, &frame);
        let back = super::get(&store, &key).expect("the frame read back");
        assert_eq!(back.image, frame.image);
        assert_eq!(back.reads, frame.reads);
        assert_eq!(back.plans.as_slice(), frame.plans.as_slice());
        assert_eq!(back.summary, frame.summary);
        assert_eq!(back.layers, frame.layers);
        assert_eq!(back.then, frame.then);
    }
}
