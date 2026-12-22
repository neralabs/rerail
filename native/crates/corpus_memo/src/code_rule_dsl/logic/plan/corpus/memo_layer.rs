//! Corpus-level persistent memo layer backed by canonical `blocks::layer::Layer` `.blk` files (Option A, decision 0736).
//!
//! Instead of reading and decoding ~30k per-file `RRIM` blobs on every small edit (`found_outputs_all` +
//! `projected_outputs_if_complete`), a memoised run keeps one corpus-level snapshot per `(root, memo_program, phase)`
//! composed of frozen `.blk` `Layer` files beside the store (`<store>.layers/`):
//! - `docs.blk`: sorted on col 0 (`doc_key`): `[doc_key, content_tag, w0, w1, w2, w3, nodes, own_docs, path_atom, probes_digest, own_settings_hash, source_id]`
//! - `out-<rel>.blk`: sorted on col 0 (`doc_key`): `[doc_key, c0, ...]` (for `width > 0`) or `[doc_key, count]` (for `width == 0`),
//!   with `col::TEXT` stored as store atom `i64`s and `col::PATH`/`col::NODE`/`col::INT` stored verbatim
//! - `probe-<probe>.blk`: sorted on `(k0, ..., k_{m-1}, doc_key, key_rows_digest)` so `Layer::prefix_range` finds every `doc_key`
//!   affected by a stage export delta in O(log N), and multi-round / non-delta changes validate exact per-key row digests
//!
//! Safety invariants:
//! 1. Store-scoped atoms guard (decision 0456 / 0736): `atoms.reads_in_place(i64::from(atoms_max)) == Ok(true)`.
//!    On a concurrently forked store (decision 0170), open cleanly returns `None` and falls back to per-file `Found`.
//! 2. Exact metadata match: `table_tag` (folding `memo_whole` + `settings.all()`) and `memo_ids_digest` must match.
//! 3. Exact stage-export delta validation:
//!    - Whole exports must match `(row_count, state_digest)` exactly, else open returns `None`.
//!    - Probed exports with identical `(row_count, state_digest)` incur 0 invalidations.
//!    - Probed exports with maintained `delta_rows = Some((gone, added))` must pass the algebraic proof
//!      `prev_count - gone_n + added_n == now_count` and
//!      `prev_digest.wrapping_sub(digest(gone)).wrapping_add(digest(added)) == now_digest`;
//!      only `doc_key`s matching changed keys in `probe-<probe>.blk` are invalidated.
//!    - Otherwise open returns `None` and falls back to per-file `Found`.
//! 4. Unchanged `.blk` files (`out-*.blk`, `probe-*.blk`) are reused on disk with zero writes across small edits.

use super::memo::{self, BlockExport, BlockFacts, Content, Entry, ProbeSpec, StageDigests};
use crate::code_rule_dsl::logic::profile::CarriedExt;
use super::own::OWN_DOCS;
use crate::code_rule_dsl::facts::layer_source::LayerBlock;
use crate::code_rule_dsl::logic::front::Value;
use crate::code_rule_dsl::logic::plan::kept_entry::Entries;
use crate::code_rule_dsl::logic::plan::lower::Domain;
use crate::code_rule_dsl::logic::plan::output::{self, Cell, Rows, col};
use crate::code_rule_dsl::logic::program_facts::Facts;
use crate::content_store::atoms::Atoms;
use crate::content_store::{ContentStore, HashKey, SourceId};
use rerail_blocks::layer::{ColType, Layer, MAX_COLS, Placement, Shape};
use rerail_blocks::vector::Vector;
use rustc_hash::{FxHashMap, FxHashSet};
use sha2::{Digest as _, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const ENTRIES: Entries = Entries::new("rerail.memo_layer");
const SCHEMA_VERSION: &str = "v6";
const DOCS_COLS: usize = 12;
/// Maximum payload columns stored in one horizontally-striped `.blk` layer (`[doc_key, row_seq, c0..c13]` = `MAX_COLS`).
const STRIPE_PAYLOAD_COLS: usize = MAX_COLS - 2;

/// Metadata relations stored via `kept_entry::Entries` (tiny summary tables pointing at `.blk` files).
const META: &str = "ml_meta";
const OUT: &str = "ml_out";
const ROW: &str = "ml_row";
const ID: &str = "ml_id";
const PROBE: &str = "ml_probe";
const EXPORT: &str = "ml_export";

const CONTENT_STORED: i64 = 1;
const CONTENT_UNSTORED: i64 = 2;
const CONTENT_BOTH: i64 = 3;

/// Directory holding frozen `blocks::layer::Layer` `.blk` files beside `store` (mode `0700`, decision 0574).
pub fn layers_dir(store: &ContentStore) -> PathBuf {
    let db = store.database_path();
    let stem = db.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "store".to_owned());
    db.with_file_name(format!("{stem}.layers"))
}

/// Partition key for one `(canonical_root, plan_digest, phase)` corpus memo layer, where `plan` is
/// `memo::plan_digest(&memo_program)` (the key `corpus_runs` records).
pub fn layer_key_for_plan(canonical_root: &str, plan: &[u8; 32], phase: Option<&str>) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"rerail.memo-layer-key/");
    h.update(SCHEMA_VERSION.as_bytes());
    h.update([0]);
    h.update(canonical_root.as_bytes());
    h.update([0]);
    h.update(plan);
    h.update([0]);
    if let Some(p) = phase {
        h.update(p.as_bytes());
    }
    h.update([0]);
    h.update(crate::code_rule_dsl::build_ids::engine().as_bytes());
    h.finalize().into()
}

/// Partition key for one `(canonical_root, memo_program, phase)` corpus memo layer.
pub fn layer_key(canonical_root: &str, memo_program: &[u8; 32], phase: Option<&str>) -> [u8; 32] {
    layer_key_for_plan(canonical_root, &memo::plan_digest(memo_program), phase)
}

/// Compact 64-bit hash of a document's `OwnFile` settings digest (`0` when no `OwnFile` settings are read).
#[inline]
pub fn own_settings_hash(digest: Option<[u8; 32]>) -> i64 {
    digest.map_or(0, |d| i64::from_le_bytes(d[..8].try_into().expect("8 bytes")))
}

/// Stable 256-bit digest of `All`-scoped settings (separate from `memo_whole` so `open_partial` can validate settings
/// across rule-body edits).
pub fn settings_tag(settings_all: Option<[u8; 32]>) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"rerail.memo-layer-settings/v1\0");
    if let Some(s) = settings_all {
        h.update([1]);
        h.update(s);
    } else {
        h.update([0]);
    }
    h.finalize().into()
}

/// Stable 256-bit tag folding `memo_whole` and optional `settings.all()` digest.
pub fn tag_digest(memo_whole: &[u8; 32], settings_all: Option<[u8; 32]>) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"rerail.memo-layer-tag/v1\0");
    h.update(memo_whole);
    if let Some(s) = settings_all {
        h.update([1]);
        h.update(s);
    } else {
        h.update([0]);
    }
    h.finalize().into()
}

/// Stable digest of `memo_ids` (`BTreeMap<String, [u8; 32]>`).
pub fn memo_ids_digest(memo_ids: &BTreeMap<String, [u8; 32]>) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"rerail.memo-layer-ids/v1\0");
    for (rel, id) in memo_ids {
        h.update((rel.len() as u64).to_le_bytes());
        h.update(rel.as_bytes());
        h.update(id);
    }
    h.finalize().into()
}

fn source_text(key: &[u8; 32]) -> String {
    format!("rerail/memo_layer\0{}", crate::content_store::observe::hex(key))
}

fn plan() -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"rerail.memo-layer-plan/");
    h.update(SCHEMA_VERSION.as_bytes());
    h.update([0]);
    h.update(crate::code_rule_dsl::build_ids::engine().as_bytes());
    h.finalize().into()
}

/// Small source and plan naming a memo layer entry for manifest retention.
pub fn named(key: &[u8; 32]) -> (String, [u8; 32]) {
    (source_text(key), plan())
}

fn hex_bytes(bytes: &[u8]) -> String {
    rerail_prof::code_rule_dsl::prof::lower_hex(bytes)
}

fn hex_prefix(bytes: &[u8], n: usize) -> String {
    hex_bytes(&bytes[..n.min(bytes.len())])
}

fn name_hash8(name: &str) -> String {
    let d: [u8; 32] = Sha256::digest(name.as_bytes()).into();
    hex_prefix(&d, 8)
}

fn encode_content(c: Content) -> (i64, [i64; 4]) {
    match c {
        Content::Stored(SourceId(id)) => (CONTENT_STORED, [id, 0, 0, 0]),
        Content::Unstored(sha) => {
            let mut w = [0i64; 4];
            for (i, chunk) in sha.as_chunks::<8>().0.iter().enumerate() {
                w[i] = i64::from_le_bytes(*chunk);
            }
            (CONTENT_UNSTORED, w)
        }
    }
}

fn encode_u8s_hex(bytes: &[u8]) -> String {
    hex_bytes(bytes)
}

fn decode_u8s_hex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    for chunk in s.as_bytes().as_chunks::<2>().0 {
        let hi = (chunk[0] as char).to_digit(16)?;
        let lo = (chunk[1] as char).to_digit(16)?;
        out.push(((hi << 4) | lo) as u8);
    }
    Some(out)
}

fn encode_usizes(cols: &[usize]) -> String {
    cols.iter().map(usize::to_string).collect::<Vec<_>>().join(",")
}

fn decode_usizes(s: &str) -> Option<Vec<usize>> {
    if s.is_empty() {
        return Some(Vec::new());
    }
    s.split(',').map(|p| p.parse::<usize>().ok()).collect()
}

fn decode_hex32(s: &str) -> Option<[u8; 32]> {
    let bytes = decode_u8s_hex(s)?;
    bytes.try_into().ok()
}

/// Encodes stripe 0's filename plus any extra `(file, state_digest)` stripes for wide relations (`1 + width > MAX_COLS`).
/// Single-stripe relations (`extras.is_empty()`) encode as the bare filename with zero overhead.
fn encode_stripe_files(first: &str, extras: &[(String, u64)]) -> String {
    if extras.is_empty() {
        return first.to_owned();
    }
    let mut out = String::from(first);
    for (f, d) in extras {
        out.push('|');
        out.push_str(f);
        out.push(':');
        out.push_str(&format!("{d:016x}"));
    }
    out
}

fn decode_stripe_files(s: &str) -> Option<(String, Vec<(String, u64)>)> {
    let mut parts = s.split('|');
    let first = parts.next()?.to_owned();
    let mut extras = Vec::new();
    for p in parts {
        let (f, hex) = p.rsplit_once(':')?;
        let dig = u64::from_str_radix(hex, 16).ok()?;
        extras.push((f.to_owned(), dig));
    }
    Some((first, extras))
}

/// Borrowed view over a single-block or horizontally-striped relation (`[doc_key, c0..]` when `1 + width <= MAX_COLS`,
/// else stripes of `[doc_key, row_seq, c_{s*14}..]`).
struct StripeLayers<'a> {
    first: Layer<'a>,
    extra: Vec<Layer<'a>>,
}

impl<'a> StripeLayers<'a> {
    #[inline]
    fn new(first: &'a LayerBlock, extra: &'a [LayerBlock]) -> Self {
        Self {
            first: first.layer(),
            extra: extra.iter().map(LayerBlock::layer).collect(),
        }
    }

    #[inline]
    fn n(&self) -> usize {
        self.first.n()
    }

    #[inline]
    fn doc_key(&self, r: u32) -> i64 {
        self.first.get(r, 0)
    }

    #[inline]
    fn prefix_range(&self, doc_key: i64) -> Option<std::ops::Range<u32>> {
        self.first.prefix_range(&[0u16], &[doc_key])
    }

    /// Reads logical column `col` (`0` = `doc_key`, `1..` = payload column `col - 1`).
    #[inline]
    fn cell(&self, r: u32, col: usize) -> i64 {
        if col == 0 {
            return self.first.get(r, 0);
        }
        if self.extra.is_empty() {
            self.first.get(r, col)
        } else {
            let p = col - 1;
            let s = p / STRIPE_PAYLOAD_COLS;
            let off = 2 + (p % STRIPE_PAYLOAD_COLS);
            if s == 0 {
                self.first.get(r, off)
            } else {
                self.extra[s - 1].get(r, off)
            }
        }
    }
}

/// Opens a single-block or horizontally-striped relation and validates arities, row counts, and state digests.
fn open_striped_blocks(
    dir: &std::path::Path,
    width: usize,
    first_file: &str,
    first_digest: u64,
    extras: &[(String, u64)],
) -> Option<(LayerBlock, Vec<LayerBlock>)> {
    let arity = if width == 0 { 2 } else { 1 + width };
    if arity <= MAX_COLS {
        if !extras.is_empty() {
            return None;
        }
        let lb = LayerBlock::open(&dir.join(first_file)).ok()?;
        if lb.arity() != arity || lb.state_digest() != first_digest {
            return None;
        }
        return Some((lb, Vec::new()));
    }
    let n_stripes = width.div_ceil(STRIPE_PAYLOAD_COLS);
    if extras.len() + 1 != n_stripes {
        return None;
    }
    let first_end = STRIPE_PAYLOAD_COLS.min(width);
    let first = LayerBlock::open(&dir.join(first_file)).ok()?;
    if first.arity() != 2 + first_end || first.state_digest() != first_digest {
        return None;
    }
    let n_rows = first.len();
    let mut extra_blocks = Vec::with_capacity(extras.len());
    for (i, (f, dig)) in extras.iter().enumerate() {
        let s = i + 1;
        let c_start = s * STRIPE_PAYLOAD_COLS;
        let c_end = (c_start + STRIPE_PAYLOAD_COLS).min(width);
        let lb = LayerBlock::open(&dir.join(f)).ok()?;
        if lb.arity() != 2 + (c_end - c_start) || lb.len() != n_rows || lb.state_digest() != *dig {
            return None;
        }
        extra_blocks.push(lb);
    }
    Some((first, extra_blocks))
}

/// Writes sorted flat rows (`[doc_key, c0, ...]`) into one `LayerBlock` when `arity <= MAX_COLS`, or into
/// `ceil(width / 14)` horizontally-striped `LayerBlock`s (`[doc_key, row_seq, c_{s*14}..]`) when `arity > MAX_COLS`.
fn write_striped_blocks(
    dir: Option<&std::path::Path>,
    base_file: &str,
    merged: &[i64],
    width: usize,
) -> Result<(LayerBlock, Vec<(String, u64)>, Vec<LayerBlock>), String> {
    let arity = if width == 0 { 2 } else { 1 + width };
    let n_rows = merged.len() / arity;
    if arity <= MAX_COLS {
        let mut shape = Shape::run(vec![ColType::I64; arity], (0..arity as u16).collect(), None);
        shape.placement = Placement::KeptFile;
        let path = dir.map(|d| d.join(base_file));
        let lb = LayerBlock::write(path.as_deref(), &shape, n_rows, true, false, &|r, c| merged[r * arity + c])?;
        return Ok((lb, Vec::new(), Vec::new()));
    }
    let mut row_seq: Vec<i64> = Vec::with_capacity(n_rows);
    let mut prev_dk = i64::MIN;
    let mut seq = 0i64;
    for r in 0..n_rows {
        let dk = merged[r * arity];
        if r > 0 && dk == prev_dk {
            seq += 1;
        } else {
            prev_dk = dk;
            seq = 0;
        }
        row_seq.push(seq);
    }
    let stem = base_file.strip_suffix(".blk").unwrap_or(base_file);
    let n_stripes = width.div_ceil(STRIPE_PAYLOAD_COLS);
    let mut first_lb: Option<LayerBlock> = None;
    let mut extra_meta: Vec<(String, u64)> = Vec::with_capacity(n_stripes - 1);
    let mut extra_blocks: Vec<LayerBlock> = Vec::with_capacity(n_stripes - 1);
    for s in 0..n_stripes {
        let c_start = s * STRIPE_PAYLOAD_COLS;
        let c_end = (c_start + STRIPE_PAYLOAD_COLS).min(width);
        let stripe_arity = 2 + (c_end - c_start);
        let file = if s == 0 { base_file.to_owned() } else { format!("{stem}.s{s}.blk") };
        let mut shape = Shape::run(vec![ColType::I64; stripe_arity], (0..stripe_arity as u16).collect(), None);
        shape.placement = Placement::KeptFile;
        let path = dir.map(|d| d.join(&file));
        let lb = LayerBlock::write(path.as_deref(), &shape, n_rows, true, false, &|r, c| match c {
            0 => merged[r * arity],
            1 => row_seq[r],
            _ => merged[r * arity + 1 + c_start + (c - 2)],
        })?;
        if s == 0 {
            first_lb = Some(lb);
        } else {
            extra_meta.push((file, lb.state_digest()));
            extra_blocks.push(lb);
        }
    }
    Ok((first_lb.expect("at least one stripe"), extra_meta, extra_blocks))
}

fn flush_striped_blocks(
    dir: &std::path::Path,
    first_file: &str,
    first: &LayerBlock,
    extra_files: &[(String, u64)],
    extra_blocks: &[LayerBlock],
) -> Result<(LayerBlock, Vec<(String, u64)>, Vec<LayerBlock>), String> {
    let lb = flush_layer_block(&dir.join(first_file), first)?;
    let mut out_meta = Vec::with_capacity(extra_files.len());
    let mut out_blocks = Vec::with_capacity(extra_blocks.len());
    for ((f, _), eb) in extra_files.iter().zip(extra_blocks.iter()) {
        let fl = flush_layer_block(&dir.join(f), eb)?;
        out_meta.push((f.clone(), fl.state_digest()));
        out_blocks.push(fl);
    }
    Ok((lb, out_meta, out_blocks))
}

#[derive(Clone, Debug)]
pub struct OutLayerMeta {
    pub rel: String,
    pub file: String,
    pub types: Vec<u8>,
    pub node_cols: Vec<usize>,
    pub state_digest: u64,
    /// Extra `(file, state_digest)` stripes when `1 + types.len() > MAX_COLS` (empty for ordinary relations).
    pub extra_files: Vec<(String, u64)>,
}

#[derive(Clone, Debug)]
pub struct RowLayerMeta {
    pub rel: String,
    pub file: String,
    pub width: usize,
    pub state_digest: u64,
    /// Extra `(file, state_digest)` stripes when `1 + width > MAX_COLS` (empty for ordinary relations).
    pub extra_files: Vec<(String, u64)>,
}

#[derive(Clone, Debug)]
pub struct ProbeLayerMeta {
    pub probe: String,
    pub export: String,
    pub key_cols: Vec<usize>,
    pub is_twin: bool,
    pub file: String,
    pub state_digest: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportDigestMeta {
    pub export: String,
    pub state_digest: u64,
    pub row_count: usize,
    pub is_whole: bool,
}

#[derive(Clone, Debug)]
struct StoredMeta {
    table_tag: [u8; 32],
    settings_tag: [u8; 32],
    memo_ids_digest: [u8; 32],
    atoms_max: u32,
    docs_file: String,
    docs_digest: u64,
    outputs: Vec<OutLayerMeta>,
    rows: Vec<RowLayerMeta>,
    memo_ids: BTreeMap<String, [u8; 32]>,
    probes: Vec<ProbeLayerMeta>,
    exports: Vec<ExportDigestMeta>,
}

/// One loaded output `.blk` layer with its schema metadata.
#[derive(Clone)]
pub struct LoadedOutLayer {
    pub meta: OutLayerMeta,
    pub block: LayerBlock,
    pub extra_blocks: Vec<LayerBlock>,
}

/// One loaded exported-row `.blk` layer with its schema metadata.
#[derive(Clone)]
pub struct LoadedRowLayer {
    pub meta: RowLayerMeta,
    pub block: LayerBlock,
    pub extra_blocks: Vec<LayerBlock>,
}

/// One loaded probe `.blk` layer with its schema metadata.
#[derive(Clone)]
pub struct LoadedProbeLayer {
    pub meta: ProbeLayerMeta,
    pub block: LayerBlock,
}

/// An opened, validated, and delta-invalidated corpus memo layer ready for O(log N) hit checks, bulk output decode,
/// and canonical `.blk` partial-hit / export-row replay.
#[derive(Clone)]
pub struct LoadedMemoLayer {
    pub key: [u8; 32],
    pub table_tag: [u8; 32],
    pub settings_tag: [u8; 32],
    pub memo_ids_digest: [u8; 32],
    /// True when this layer was built in anonymous memory (e.g. an intermediate asked-phase round) and its `.blk`
    /// files have not yet been written to disk.
    pub in_memory: bool,
    pub atoms_max: u32,
    pub docs_file: String,
    pub docs: LayerBlock,
    pub outputs: Vec<LoadedOutLayer>,
    pub rows: Vec<LoadedRowLayer>,
    pub memo_ids: BTreeMap<String, [u8; 32]>,
    pub probes: Vec<LoadedProbeLayer>,
    pub exports: Vec<ExportDigestMeta>,
    /// `doc_key`s invalidated by a non-zero stage export delta (via `probe-*.blk` `prefix_range`).
    pub invalidated_docs: FxHashSet<i64>,
    /// Stage exports whose rows changed since this layer was written (used to filter relations on partial hits).
    pub changed_exports: FxHashSet<String>,
    /// Summary of how stage exports matched (for `profile::decision`).
    pub invalidation_note: String,
}

fn read_meta(store: &ContentStore, key: &[u8; 32]) -> Option<StoredMeta> {
    let mut header: Option<([u8; 32], [u8; 32], [u8; 32], u32, String, u64)> = None;
    let mut outputs = Vec::new();
    let mut rows = Vec::new();
    let mut memo_ids = BTreeMap::new();
    let mut probes = Vec::new();
    let mut exports = Vec::new();
    let mut ok = true;
    let (found, bad) = ENTRIES.visit(store, Some(&[Entries::part(key)]), &|_| true, &mut |_, rel, row| {
        match rel {
            META => match (row.text(0), row.text(1), row.int(2), row.text(3), row.int(4), row.text(5)) {
                (Some(tt), Some(mid), Some(amax), Some(dfile), Some(ddig), Some(stag)) => {
                    if let (Some(tt), Some(mid), Some(stag), Ok(amax)) =
                        (decode_hex32(&tt), decode_hex32(&mid), decode_hex32(&stag), u32::try_from(amax))
                    {
                        header = Some((tt, stag, mid, amax, dfile.to_string(), ddig as u64));
                    } else {
                        ok = false;
                    }
                }
                _ => ok = false,
            },
            OUT => match (row.text(0), row.text(1), row.text(2), row.text(3), row.int(4)) {
                (Some(r), Some(f), Some(ty), Some(nc), Some(dig)) => {
                    if let (Some((file, extra_files)), Some(types), Some(node_cols)) =
                        (decode_stripe_files(&f), decode_u8s_hex(&ty), decode_usizes(&nc))
                    {
                        outputs.push(OutLayerMeta {
                            rel: r.to_string(),
                            file,
                            types,
                            node_cols,
                            state_digest: dig as u64,
                            extra_files,
                        });
                    } else {
                        ok = false;
                    }
                }
                _ => ok = false,
            },
            ROW => match (row.text(0), row.text(1), row.int(2), row.int(3)) {
                (Some(r), Some(f), Some(w), Some(dig)) => {
                    if let (Some((file, extra_files)), Ok(width)) = (decode_stripe_files(&f), usize::try_from(w)) {
                        rows.push(RowLayerMeta {
                            rel: r.to_string(),
                            file,
                            width,
                            state_digest: dig as u64,
                            extra_files,
                        });
                    } else {
                        ok = false;
                    }
                }
                _ => ok = false,
            },
            ID => match (row.text(0), row.text(1)) {
                (Some(r), Some(id_hex)) => {
                    if let Some(id) = decode_hex32(&id_hex) {
                        memo_ids.insert(r.to_string(), id);
                    } else {
                        ok = false;
                    }
                }
                _ => ok = false,
            },
            PROBE => match (row.text(0), row.text(1), row.text(2), row.int(3), row.text(4), row.int(5)) {
                (Some(p), Some(e), Some(kc), Some(tw), Some(f), Some(dig)) => {
                    if let Some(key_cols) = decode_usizes(&kc) {
                        probes.push(ProbeLayerMeta {
                            probe: p.to_string(),
                            export: e.to_string(),
                            key_cols,
                            is_twin: tw != 0,
                            file: f.to_string(),
                            state_digest: dig as u64,
                        });
                    } else {
                        ok = false;
                    }
                }
                _ => ok = false,
            },
            EXPORT => match (row.text(0), row.int(1), row.int(2), row.int(3)) {
                (Some(e), Some(dig), Some(rc), Some(wh)) => {
                    if let Ok(row_count) = usize::try_from(rc) {
                        exports.push(ExportDigestMeta {
                            export: e.to_string(),
                            state_digest: dig as u64,
                            row_count,
                            is_whole: wh != 0,
                        });
                    } else {
                        ok = false;
                    }
                }
                _ => ok = false,
            },
            _ => {}
        }
        true
    });
    if found.is_empty() || !bad.is_empty() || !ok {
        return None;
    }
    let (table_tag, settings_tag, memo_ids_digest, atoms_max, docs_file, docs_digest) = header?;
    Some(StoredMeta {
        table_tag,
        settings_tag,
        memo_ids_digest,
        atoms_max,
        docs_file,
        docs_digest,
        outputs,
        rows,
        memo_ids,
        probes,
        exports,
    })
}

fn write_meta(store: &ContentStore, key: &[u8; 32], meta: &StoredMeta) {
    let s = |x: &str| Value::Str(x.to_owned().into());
    let mut facts = Facts::new();
    facts.insert(
        META.to_owned(),
        vec![
            vec![
                s(&crate::content_store::observe::hex(&meta.table_tag)),
                s(&crate::content_store::observe::hex(&meta.memo_ids_digest)),
                Value::Int(i64::from(meta.atoms_max)),
                s(&meta.docs_file),
                Value::Int(meta.docs_digest as i64),
                s(&crate::content_store::observe::hex(&meta.settings_tag)),
            ]
            .into(),
        ],
    );
    if !meta.outputs.is_empty() {
        facts.insert(
            OUT.to_owned(),
            meta.outputs
                .iter()
                .map(|o| {
                    vec![
                        s(&o.rel),
                        s(&encode_stripe_files(&o.file, &o.extra_files)),
                        s(&encode_u8s_hex(&o.types)),
                        s(&encode_usizes(&o.node_cols)),
                        Value::Int(o.state_digest as i64),
                    ]
                    .into()
                })
                .collect(),
        );
    }
    if !meta.rows.is_empty() {
        facts.insert(
            ROW.to_owned(),
            meta.rows
                .iter()
                .map(|r| {
                    vec![
                        s(&r.rel),
                        s(&encode_stripe_files(&r.file, &r.extra_files)),
                        Value::Int(r.width as i64),
                        Value::Int(r.state_digest as i64),
                    ]
                    .into()
                })
                .collect(),
        );
    }
    if !meta.memo_ids.is_empty() {
        facts.insert(
            ID.to_owned(),
            meta.memo_ids
                .iter()
                .map(|(r, id)| vec![s(r), s(&crate::content_store::observe::hex(id))].into())
                .collect(),
        );
    }
    if !meta.probes.is_empty() {
        facts.insert(
            PROBE.to_owned(),
            meta.probes
                .iter()
                .map(|p| {
                    vec![
                        s(&p.probe),
                        s(&p.export),
                        s(&encode_usizes(&p.key_cols)),
                        Value::Int(i64::from(p.is_twin)),
                        s(&p.file),
                        Value::Int(p.state_digest as i64),
                    ]
                    .into()
                })
                .collect(),
        );
    }
    if !meta.exports.is_empty() {
        facts.insert(
            EXPORT.to_owned(),
            meta.exports
                .iter()
                .map(|e| {
                    vec![
                        s(&e.export),
                        Value::Int(e.state_digest as i64),
                        Value::Int(e.row_count as i64),
                        Value::Int(i64::from(e.is_whole)),
                    ]
                    .into()
                })
                .collect(),
        );
    }
    let holder = HashKey::sha256(source_text(key).as_bytes()).sha256_bytes().expect("sha256");
    ENTRIES.put_with(store, Entries::part(key), holder, Some(plan()), &facts, &[]);
}

fn hash_value_row_u64(row: &[Value]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let mix = |h: &mut u64, v: u64| {
        *h ^= v;
        *h = h.wrapping_mul(0x100000001b3);
    };
    mix(&mut h, row.len() as u64);
    for v in row {
        match v {
            Value::Int(i) => {
                mix(&mut h, 1);
                mix(&mut h, *i as u64);
            }
            Value::Str(s) => {
                mix(&mut h, 2);
                mix(&mut h, s.len() as u64);
                for &b in s.as_bytes() {
                    mix(&mut h, u64::from(b));
                }
            }
            other => {
                let s = format!("{other:?}");
                mix(&mut h, 3);
                for &b in s.as_bytes() {
                    mix(&mut h, u64::from(b));
                }
            }
        }
    }
    h
}

/// Computes the exact per-key additive row digest `key -> (sum_hash ^ count * GOLDEN)` for one stage export
/// (`phased_blocks` or `phased`). Absent keys implicitly have digest `0`.
/// Hashes a legacy `Value` row using `rerail_blocks::layer::row_digest` over store atom IDs whenever all string cells
/// are already interned, matching `BlockExport::state_digest()` bit-for-bit across processes without interning or writing.
fn value_row_digest(row: &[Value], atoms: &Atoms) -> u64 {
    let mut vals: Vec<i64> = Vec::with_capacity(row.len());
    for v in row {
        match v {
            Value::Int(i) => vals.push(*i),
            Value::Str(s) => {
                // Pure in-memory lookup (matching `export_key_digests` below): never triggers an SQL `catch_up` read.
                let Some(id) = atoms.with_interner(|interner| interner.get(s.as_ref())) else {
                    return hash_value_row_u64(row);
                };
                vals.push(i64::from(id));
            }
            _ => return hash_value_row_u64(row),
        }
    }
    rerail_blocks::layer::row_digest(vals)
}

fn export_key_digests(
    export: &str,
    key_cols: &[usize],
    phased: &BTreeMap<String, Vec<Vec<Value>>>,
    phased_blocks: &BlockFacts,
    atoms: &Atoms,
) -> Option<FxHashMap<Vec<i64>, i64>> {
    let mut acc: FxHashMap<Vec<i64>, (u64, u64)> = FxHashMap::default();
    let mut kbuf = Vec::with_capacity(key_cols.len());
    if let Some(block) = phased_blocks.get(export) {
        let width = block.arity();
        let live = block.live_ids();
        let mut row = vec![0i64; width];
        for id in live {
            block.row_into(id, &mut row);
            if extract_delta_probe_key(&row, key_cols, &block.domains, atoms, &mut kbuf).is_none() {
                continue;
            }
            let rh = rerail_blocks::layer::row_digest(row.iter().copied());
            let e = acc.entry(kbuf.clone()).or_insert((0, 0));
            e.0 = e.0.wrapping_add(1);
            e.1 = e.1.wrapping_add(rh);
        }
    } else if let Some(rows) = phased.get(export) {
        for row in rows {
            kbuf.clear();
            let mut present = true;
            for &c in key_cols {
                match row.get(c) {
                    Some(Value::Int(i)) => kbuf.push(*i),
                    Some(Value::Str(s)) => {
                        if let Some(id) = atoms.with_interner(|interner| interner.get(s.as_ref())) {
                            kbuf.push(i64::from(id));
                        } else {
                            present = false;
                            break;
                        }
                    }
                    _ => return None,
                }
            }
            if !present {
                continue;
            }
            let rh = value_row_digest(row, atoms);
            let e = acc.entry(kbuf.clone()).or_insert((0, 0));
            e.0 = e.0.wrapping_add(1);
            e.1 = e.1.wrapping_add(rh);
        }
    }
    let out = acc
        .into_iter()
        .map(|(k, (cnt, sum))| (k, (sum ^ cnt.wrapping_mul(0x9e3779b97f4a7c15)) as i64))
        .collect();
    Some(out)
}

/// Computes per-probe key-row digests for all probes whose export changed or needs writing (called right before
/// `persist_async` while `phased` / `phased_blocks` are in scope).
pub fn compute_probe_key_digests(
    probe_specs: &[ProbeSpec],
    prior: Option<&LoadedMemoLayer>,
    now_exports: &[ExportDigestMeta],
    collector_has_docs: bool,
    phased: &BTreeMap<String, Vec<Vec<Value>>>,
    phased_blocks: &BlockFacts,
    atoms: &Atoms,
) -> FxHashMap<String, FxHashMap<Vec<i64>, i64>> {
    let mut out: FxHashMap<String, FxHashMap<Vec<i64>, i64>> = FxHashMap::default();
    if probe_specs.is_empty() {
        return out;
    }
    let prev_by_export: FxHashMap<&str, &ExportDigestMeta> = prior
        .map(|p| p.exports.iter().map(|e| (e.export.as_str(), e)).collect())
        .unwrap_or_default();
    let now_by_export: FxHashMap<&str, &ExportDigestMeta> = now_exports.iter().map(|e| (e.export.as_str(), e)).collect();
    let mut cache: FxHashMap<(String, Vec<usize>), FxHashMap<Vec<i64>, i64>> = FxHashMap::default();
    for spec in probe_specs {
        let same_export = prior.is_some()
            && prev_by_export.get(spec.export.as_str()).is_some_and(|pe| {
                now_by_export.get(spec.export.as_str()).is_some_and(|ne| {
                    pe.row_count == ne.row_count && pe.state_digest == ne.state_digest && pe.is_whole == ne.is_whole
                })
            });
        if same_export && !collector_has_docs {
            continue;
        }
        let cache_key = (spec.export.clone(), spec.cols.clone());
        let map = cache.entry(cache_key).or_insert_with(|| {
            export_key_digests(&spec.export, &spec.cols, phased, phased_blocks, atoms).unwrap_or_default()
        });
        out.insert(spec.probe.clone(), map.clone());
    }
    out
}

/// Computes the current export digest table for all exports referenced by `stage_digests`.
/// Returns `None` if any referenced export is non-empty and not backed by `phased_blocks` (legacy `Vec<Vec<Value>>`).
pub fn current_export_metas(
    phased: &BTreeMap<String, Vec<Vec<Value>>>,
    phased_blocks: &BlockFacts,
    stage_digests: &StageDigests,
    atoms: &Atoms,
) -> Option<Vec<ExportDigestMeta>> {
    let mut exports: BTreeMap<String, bool> = BTreeMap::new();
    for e in stage_digests.whole_exports() {
        exports.insert(e.clone(), true);
    }
    for spec in stage_digests.probe_specs() {
        exports.entry(spec.export.clone()).or_insert(false);
    }
    let mut out = Vec::with_capacity(exports.len());
    for (export, is_whole) in exports {
        if let Some(block) = phased_blocks.get(&export) {
            out.push(ExportDigestMeta {
                export,
                state_digest: block.state_digest(),
                row_count: block.row_count(),
                is_whole,
            });
        } else if let Some(rows) = phased.get(&export) {
            // Non-block legacy export (e.g. `py_names` warm Round 1 loading `asks` from `run_record`): hash with
            // `value_row_digest` so unchanged exports match `BlockExport::state_digest()` bit-for-bit.
            let mut dig = 0u64;
            for row in rows {
                dig = dig.wrapping_add(value_row_digest(row, atoms));
            }
            out.push(ExportDigestMeta {
                export,
                state_digest: dig,
                row_count: rows.len(),
                is_whole,
            });
        } else {
            out.push(ExportDigestMeta {
                export,
                state_digest: 0,
                row_count: 0,
                is_whole,
            });
        }
    }
    Some(out)
}

/// Extracts a probe key in canonical atom-`i64` space from one flat row of `BlockExport`.
fn extract_delta_probe_key(
    row: &[i64],
    cols: &[usize],
    domains: &[Domain],
    atoms: &Atoms,
    out: &mut Vec<i64>,
) -> Option<()> {
    out.clear();
    for &c in cols {
        let &v = row.get(c)?;
        match domains.get(c) {
            Some(Domain::Name | Domain::Int) => out.push(v),
            Some(Domain::Path) => {
                // Match `probe-*.blk` encoding for Path columns: formatted path text's atom ID.
                let atom_id = atoms.with_interner(|interner| {
                    let base = rerail_blocks::located::path_atom(v);
                    let s = interner.str(base).unwrap_or("");
                    let p = rerail_lang::code_rule_dsl::path_tables::path_text(s, v);
                    interner.get(&p).map(i64::from)
                })?;
                out.push(atom_id);
            }
            _ => return None,
        }
    }
    Some(())
}

impl LoadedMemoLayer {
    /// Opens the persisted `CorpusMemoLayer` for `key`, validates `table_tag`, `memo_ids_digest`, `atoms_max`,
    /// `.blk` file integrity (`state_digest`), and stage export deltas. Returns `None` on any mismatch or fallback.
    #[allow(clippy::too_many_arguments)]
    pub fn open_and_invalidate(
        store: &ContentStore,
        key: [u8; 32],
        table_tag: &[u8; 32],
        memo_ids_dig: &[u8; 32],
        phased: &BTreeMap<String, Vec<Vec<Value>>>,
        phased_blocks: &BlockFacts,
        stage_digests: &StageDigests,
    ) -> Option<Self> {
        wait_pending();
        let _ = store.written();
        let meta = read_meta(store, &key)?;
        if meta.table_tag != *table_tag || meta.memo_ids_digest != *memo_ids_dig {
            return None;
        }
        let atoms = store.atoms_handle();
        if meta.atoms_max > 0 && atoms.reads_in_place(i64::from(meta.atoms_max)).ok() != Some(true) {
            return None;
        }

        // Verify the probe specification matches the stored probe `.blk` schema.
        let now_specs = stage_digests.probe_specs();
        if meta.probes.len() != now_specs.len() {
            return None;
        }
        for spec in now_specs {
            let found = meta.probes.iter().find(|p| {
                p.probe == spec.probe && p.export == spec.export && p.key_cols == spec.cols && p.is_twin == spec.is_twin
            });
            found?;
        }

        let dir = layers_dir(store);
        let docs = LayerBlock::open(&dir.join(&meta.docs_file)).ok()?;
        if docs.arity() != DOCS_COLS || docs.state_digest() != meta.docs_digest {
            return None;
        }

        let mut loaded_outputs = Vec::with_capacity(meta.outputs.len());
        for om in &meta.outputs {
            let (lb, extra_blocks) = open_striped_blocks(&dir, om.types.len(), &om.file, om.state_digest, &om.extra_files)?;
            loaded_outputs.push(LoadedOutLayer { meta: om.clone(), block: lb, extra_blocks });
        }

        let mut loaded_rows = Vec::with_capacity(meta.rows.len());
        for rm in &meta.rows {
            let (lb, extra_blocks) = open_striped_blocks(&dir, rm.width, &rm.file, rm.state_digest, &rm.extra_files)?;
            loaded_rows.push(LoadedRowLayer { meta: rm.clone(), block: lb, extra_blocks });
        }

        let mut loaded_probes = Vec::with_capacity(meta.probes.len());
        for pm in &meta.probes {
            let lb = LayerBlock::open(&dir.join(&pm.file)).ok()?;
            if lb.arity() != pm.key_cols.len() + 2 || lb.state_digest() != pm.state_digest {
                return None;
            }
            loaded_probes.push(LoadedProbeLayer { meta: pm.clone(), block: lb });
        }

        let base = Self {
            key,
            table_tag: meta.table_tag,
            settings_tag: meta.settings_tag,
            memo_ids_digest: meta.memo_ids_digest,
            in_memory: false,
            atoms_max: meta.atoms_max,
            docs_file: meta.docs_file,
            docs,
            outputs: loaded_outputs,
            rows: loaded_rows,
            memo_ids: meta.memo_ids,
            probes: loaded_probes,
            exports: meta.exports,
            invalidated_docs: FxHashSet::default(),
            changed_exports: FxHashSet::default(),
            invalidation_note: String::new(),
        };
        base.validate_and_invalidate(&atoms, table_tag, memo_ids_dig, phased, phased_blocks, stage_digests)
    }

    /// Validates and delta-invalidates an already-loaded (e.g. in-memory) `LoadedMemoLayer` with zero disk I/O.
    #[allow(clippy::too_many_arguments)]
    pub fn from_in_memory(
        layer: Self,
        store: &ContentStore,
        key: [u8; 32],
        table_tag: &[u8; 32],
        memo_ids_dig: &[u8; 32],
        phased: &BTreeMap<String, Vec<Vec<Value>>>,
        phased_blocks: &BlockFacts,
        stage_digests: &StageDigests,
    ) -> Option<Self> {
        if layer.key != key || layer.table_tag != *table_tag || layer.memo_ids_digest != *memo_ids_dig {
            return None;
        }
        let atoms = store.atoms_handle();
        if layer.atoms_max > 0 && atoms.reads_in_place(i64::from(layer.atoms_max)).ok() != Some(true) {
            return None;
        }
        let now_specs = stage_digests.probe_specs();
        if layer.probes.len() != now_specs.len() {
            return None;
        }
        for spec in now_specs {
            let found = layer.probes.iter().find(|p| {
                p.meta.probe == spec.probe
                    && p.meta.export == spec.export
                    && p.meta.key_cols == spec.cols
                    && p.meta.is_twin == spec.is_twin
            });
            found?;
        }
        layer.validate_and_invalidate(&atoms, table_tag, memo_ids_dig, phased, phased_blocks, stage_digests)
    }

    /// Validates an already-loaded (e.g. in-memory) `LoadedMemoLayer` for partial-hit replay with zero disk I/O.
    pub fn from_in_memory_partial(
        mut layer: Self,
        store: &ContentStore,
        key: [u8; 32],
        settings_tag_now: &[u8; 32],
        phased: &BTreeMap<String, Vec<Vec<Value>>>,
        phased_blocks: &BlockFacts,
        stage_digests: &StageDigests,
    ) -> Option<Self> {
        if layer.key != key || layer.settings_tag != *settings_tag_now {
            return None;
        }
        let atoms = store.atoms_handle();
        if layer.atoms_max > 0 && atoms.reads_in_place(i64::from(layer.atoms_max)).ok() != Some(true) {
            return None;
        }
        let now_exports = current_export_metas(phased, phased_blocks, stage_digests, &atoms).unwrap_or_default();
        let prev_by_export: FxHashMap<&str, &ExportDigestMeta> = layer.exports.iter().map(|e| (e.export.as_str(), e)).collect();
        let mut changed_exports: FxHashSet<String> = FxHashSet::default();
        for now_e in &now_exports {
            let same = prev_by_export
                .get(now_e.export.as_str())
                .is_some_and(|p| p.row_count == now_e.row_count && p.state_digest == now_e.state_digest && p.is_whole == now_e.is_whole);
            if !same {
                changed_exports.insert(now_e.export.clone());
            }
        }
        for prev_e in &layer.exports {
            if !now_exports.iter().any(|n| n.export == prev_e.export) {
                changed_exports.insert(prev_e.export.clone());
            }
        }
        layer.invalidated_docs.clear();
        layer.changed_exports = changed_exports;
        layer.invalidation_note = "partial-only layer (in-memory)".to_owned();
        Some(layer)
    }

    fn validate_and_invalidate(
        mut self,
        atoms: &Atoms,
        _table_tag: &[u8; 32],
        _memo_ids_dig: &[u8; 32],
        phased: &BTreeMap<String, Vec<Vec<Value>>>,
        phased_blocks: &BlockFacts,
        stage_digests: &StageDigests,
    ) -> Option<Self> {
        let loaded_probes = &self.probes;
        // Validate every stage export and compute exact delta-invalidated `doc_key`s.
        let now_exports = current_export_metas(phased, phased_blocks, stage_digests, atoms)?;
        let prev_by_export: FxHashMap<&str, &ExportDigestMeta> = self.exports.iter().map(|e| (e.export.as_str(), e)).collect();
        if prev_by_export.len() != now_exports.len() {
            return None;
        }

        let mut invalidated_docs: FxHashSet<i64> = FxHashSet::default();
        let mut changed_exports_set: FxHashSet<String> = FxHashSet::default();
        let mut changed_exports = 0usize;
        let mut total_changed_keys = 0usize;
        for now_e in &now_exports {
            let prev_e = prev_by_export.get(now_e.export.as_str())?;
            if prev_e.is_whole != now_e.is_whole {
                return None;
            }
            if prev_e.row_count == now_e.row_count && prev_e.state_digest == now_e.state_digest {
                continue;
            }
            // Changed export!
            if now_e.is_whole {
                return None;
            }
            changed_exports += 1;
            changed_exports_set.insert(now_e.export.clone());
            let mut exact_delta_done = false;
            if let Some(block) = phased_blocks.get(&now_e.export)
                && let Some((gone_flat, added_flat)) = block.delta_rows.as_ref()
            {
                let width = block.arity();
                if let Some(gone_n) = gone_flat.len().checked_div(width)
                    && let Some(added_n) = added_flat.len().checked_div(width)
                {
                    let expected_count = prev_e.row_count.checked_sub(gone_n).and_then(|c| c.checked_add(added_n));
                    let expected_digest = prev_e
                        .state_digest
                        .wrapping_sub(BlockExport::rows_digest_u64(gone_flat, width))
                        .wrapping_add(BlockExport::rows_digest_u64(added_flat, width));
                    if expected_count == Some(now_e.row_count) && expected_digest == now_e.state_digest {
                        // Algebraic delta proof succeeded! Invalidate ONLY the `doc_key`s probing a changed key.
                        let mut ok = true;
                        for lp in loaded_probes.iter().filter(|p| p.meta.export == now_e.export) {
                            let klen = lp.meta.key_cols.len();
                            let mut changed_keys: FxHashSet<Vec<i64>> = FxHashSet::default();
                            let mut kbuf = Vec::with_capacity(klen);
                            for row in gone_flat.chunks_exact(width).chain(added_flat.chunks_exact(width)) {
                                if extract_delta_probe_key(row, &lp.meta.key_cols, &block.domains, atoms, &mut kbuf).is_some() {
                                    changed_keys.insert(kbuf.clone());
                                } else if lp.meta.key_cols.iter().any(|&c| !matches!(block.domains.get(c), Some(Domain::Path))) {
                                    ok = false;
                                    break;
                                }
                            }
                            if !ok {
                                break;
                            }
                            total_changed_keys += changed_keys.len();
                            let layer = lp.block.layer();
                            let prefix_cols: Vec<u16> = (0..klen as u16).collect();
                            for ck in &changed_keys {
                                let Some(range) = layer.prefix_range(&prefix_cols, ck) else {
                                    ok = false;
                                    break;
                                };
                                for r in range {
                                    invalidated_docs.insert(layer.get(r, klen));
                                }
                            }
                            if !ok {
                                break;
                            }
                        }
                        if ok {
                            exact_delta_done = true;
                        }
                    }
                }
            }
            if exact_delta_done {
                continue;
            }
            if prev_e.row_count == 0
                && let Some(rows) = phased.get(&now_e.export)
            {
                // 0 -> N growth of a non-block round export (e.g. `py_names` Round 1 -> Round 2 `py_names__ask_in`):
                // every row in `rows` is an added key; look up matching `doc_key`s in `probe-*.blk`.
                for lp in loaded_probes.iter().filter(|p| p.meta.export == now_e.export) {
                    let klen = lp.meta.key_cols.len();
                    let mut changed_keys: FxHashSet<Vec<i64>> = FxHashSet::default();
                    let mut kbuf = Vec::with_capacity(klen);
                    for row in rows {
                        kbuf.clear();
                        let mut present = true;
                        for &c in &lp.meta.key_cols {
                            match row.get(c) {
                                Some(Value::Int(i)) => kbuf.push(*i),
                                Some(Value::Str(s)) => {
                                    if let Some(id) = atoms.with_interner(|interner| interner.get(s.as_ref())) {
                                        kbuf.push(i64::from(id));
                                    } else {
                                        // String not in store atoms yet -> no prior probe row can match it.
                                        present = false;
                                        break;
                                    }
                                }
                                _ => return None,
                            }
                        }
                        if present {
                            changed_keys.insert(kbuf.clone());
                        }
                    }
                    total_changed_keys += changed_keys.len();
                    let layer = lp.block.layer();
                    let prefix_cols: Vec<u16> = (0..klen as u16).collect();
                    for ck in &changed_keys {
                        let range = layer.prefix_range(&prefix_cols, ck)?;
                        for r in range {
                            invalidated_docs.insert(layer.get(r, klen));
                        }
                    }
                }
            } else if !now_e.is_whole {
                // Non-whole probed export changed without an algebraic `delta_rows` proof (e.g. a multi-round
                // asked phase whose `delta_rows` is relative to an earlier round, or a non-block export):
                // compare each probed key's current row digest against the stored `key_rows_digest` (col `klen + 1`)
                // so ONLY documents whose probed key actually changed are invalidated!
                for lp in loaded_probes.iter().filter(|p| p.meta.export == now_e.export) {
                    let klen = lp.meta.key_cols.len();
                    let layer = lp.block.layer();
                    if let Some(now_digests) = export_key_digests(&now_e.export, &lp.meta.key_cols, phased, phased_blocks, atoms) {
                        let mut kbuf = vec![0i64; klen];
                        for r in 0..layer.n() as u32 {
                            for (c, slot) in kbuf.iter_mut().enumerate() {
                                *slot = layer.get(r, c);
                            }
                            let now_d = now_digests.get(&kbuf).copied().unwrap_or(0);
                            if now_d != layer.get(r, klen + 1) {
                                invalidated_docs.insert(layer.get(r, klen));
                            }
                        }
                    } else {
                        for r in 0..layer.n() as u32 {
                            invalidated_docs.insert(layer.get(r, klen));
                        }
                    }
                }
            } else {
                return None;
            }
        }

        let invalidation_note = if changed_exports == 0 {
            format!("0 of {} stage exports changed", now_exports.len())
        } else {
            format!(
                "{changed_exports} of {} stage exports changed ({total_changed_keys} keys -> {} docs invalidated)",
                now_exports.len(),
                invalidated_docs.len()
            )
        };

        self.invalidated_docs = invalidated_docs;
        self.changed_exports = changed_exports_set;
        self.invalidation_note = invalidation_note;
        Some(self)
    }

    /// Opens a prior `CorpusMemoLayer` for partial-hit replay even when `table_tag` or `memo_ids_digest` changed
    /// (e.g., rule-body edits or multi-round phase runs when `open_and_invalidate` returned `None`).
    pub fn open_partial(
        store: &ContentStore,
        key: [u8; 32],
        settings_tag_now: &[u8; 32],
        phased: &BTreeMap<String, Vec<Vec<Value>>>,
        phased_blocks: &BlockFacts,
        stage_digests: &StageDigests,
    ) -> Option<Self> {
        wait_pending();
        let _ = store.written();
        let meta = read_meta(store, &key)?;
        if meta.settings_tag != *settings_tag_now {
            return None;
        }
        let atoms = store.atoms_handle();
        if meta.atoms_max > 0 && atoms.reads_in_place(i64::from(meta.atoms_max)).ok() != Some(true) {
            return None;
        }
        let dir = layers_dir(store);
        let docs = LayerBlock::open(&dir.join(&meta.docs_file)).ok()?;
        if docs.arity() != DOCS_COLS || docs.state_digest() != meta.docs_digest {
            return None;
        }
        let mut loaded_outputs = Vec::with_capacity(meta.outputs.len());
        for om in &meta.outputs {
            let (lb, extra_blocks) = open_striped_blocks(&dir, om.types.len(), &om.file, om.state_digest, &om.extra_files)?;
            loaded_outputs.push(LoadedOutLayer { meta: om.clone(), block: lb, extra_blocks });
        }
        let mut loaded_rows = Vec::with_capacity(meta.rows.len());
        for rm in &meta.rows {
            let (lb, extra_blocks) = open_striped_blocks(&dir, rm.width, &rm.file, rm.state_digest, &rm.extra_files)?;
            loaded_rows.push(LoadedRowLayer { meta: rm.clone(), block: lb, extra_blocks });
        }
        let now_exports = current_export_metas(phased, phased_blocks, stage_digests, &atoms).unwrap_or_default();
        let prev_by_export: FxHashMap<&str, &ExportDigestMeta> = meta.exports.iter().map(|e| (e.export.as_str(), e)).collect();
        let mut changed_exports: FxHashSet<String> = FxHashSet::default();
        for now_e in &now_exports {
            let same = prev_by_export
                .get(now_e.export.as_str())
                .is_some_and(|p| p.row_count == now_e.row_count && p.state_digest == now_e.state_digest && p.is_whole == now_e.is_whole);
            if !same {
                changed_exports.insert(now_e.export.clone());
            }
        }
        for prev_e in &meta.exports {
            if !now_exports.iter().any(|n| n.export == prev_e.export) {
                changed_exports.insert(prev_e.export.clone());
            }
        }
        Some(Self {
            key,
            table_tag: meta.table_tag,
            settings_tag: meta.settings_tag,
            memo_ids_digest: meta.memo_ids_digest,
            in_memory: false,
            atoms_max: meta.atoms_max,
            docs_file: meta.docs_file,
            docs,
            outputs: loaded_outputs,
            rows: loaded_rows,
            memo_ids: meta.memo_ids,
            probes: Vec::new(),
            exports: meta.exports,
            invalidated_docs: FxHashSet::default(),
            changed_exports,
            invalidation_note: "partial-only layer".to_owned(),
        })
    }

    /// Opens a persisted `CorpusMemoLayer` snapshot for read-only inspection (e.g. `memo::read_run` / `bindCorpus`),
    /// without running stage-export invalidation.
    pub fn open_raw(store: &ContentStore, key: [u8; 32]) -> Option<Self> {
        wait_pending();
        let _ = store.written();
        let meta = read_meta(store, &key)?;
        let atoms = store.atoms_handle();
        if meta.atoms_max > 0 && atoms.reads_in_place(i64::from(meta.atoms_max)).ok() != Some(true) {
            return None;
        }
        let dir = layers_dir(store);
        let docs = LayerBlock::open(&dir.join(&meta.docs_file)).ok()?;
        if docs.arity() != DOCS_COLS || docs.state_digest() != meta.docs_digest {
            return None;
        }
        let mut loaded_outputs = Vec::with_capacity(meta.outputs.len());
        for om in &meta.outputs {
            let (lb, extra_blocks) = open_striped_blocks(&dir, om.types.len(), &om.file, om.state_digest, &om.extra_files)?;
            loaded_outputs.push(LoadedOutLayer { meta: om.clone(), block: lb, extra_blocks });
        }
        let mut loaded_rows = Vec::with_capacity(meta.rows.len());
        for rm in &meta.rows {
            let (lb, extra_blocks) = open_striped_blocks(&dir, rm.width, &rm.file, rm.state_digest, &rm.extra_files)?;
            loaded_rows.push(LoadedRowLayer { meta: rm.clone(), block: lb, extra_blocks });
        }
        Some(Self {
            key,
            table_tag: meta.table_tag,
            settings_tag: meta.settings_tag,
            memo_ids_digest: meta.memo_ids_digest,
            in_memory: false,
            atoms_max: meta.atoms_max,
            docs_file: meta.docs_file,
            docs,
            outputs: loaded_outputs,
            rows: loaded_rows,
            memo_ids: meta.memo_ids,
            probes: Vec::new(),
            exports: meta.exports,
            invalidated_docs: FxHashSet::default(),
            changed_exports: FxHashSet::default(),
            invalidation_note: "raw read".to_owned(),
        })
    }

    /// Lists every document stored in `docs.blk`: `(doc_key, path, path_atom, stored_source_id, sha256_digest)`.
    pub fn doc_entries(&self, atoms: &Atoms) -> Vec<(i64, String, i64, Option<i64>, Option<[u8; 32]>)> {
        let n = self.docs.len();
        let mut out = Vec::with_capacity(n);
        atoms.with_interner(|interner| {
            for r in 0..n {
                let r = r as u32;
                let doc_key = self.docs.get(r, 0);
                let tag = self.docs.get(r, 1);
                let path_atom = self.docs.get(r, 8);
                let Some(path) = interner.str(path_atom as u32) else { continue };
                let sid = (tag == CONTENT_STORED || tag == CONTENT_BOTH).then(|| self.docs.get(r, 11));
                let digest = (tag == CONTENT_UNSTORED || tag == CONTENT_BOTH).then(|| {
                    let mut sha = [0u8; 32];
                    for i in 0..4 {
                        sha[i * 8..(i + 1) * 8].copy_from_slice(&self.docs.get(r, 2 + i).to_le_bytes());
                    }
                    sha
                });
                out.push((doc_key, path.to_owned(), path_atom, sid, digest));
            }
        });
        out
    }

    /// Checks whether `doc_key` is present in `docs.blk` (used when `kept_hits` rebuilds rows for an unchanged doc).
    #[inline]
    pub fn has_doc_key(&self, doc_key: i64) -> bool {
        self.docs.layer().prefix_range(&[0u16], &[doc_key]).is_some_and(|r| !r.is_empty())
    }

    /// Checks whether `doc_key` matches `(content, digest, path_atom)` in `docs.blk` (ignoring `invalidated_docs` and `own_settings_hash`).
    #[inline]
    pub fn has_doc(&self, doc_key: i64, content: Content, digest: Option<[u8; 32]>, path_atom: i64) -> bool {
        self.match_doc(doc_key, content, digest, path_atom, None).is_some()
    }

    /// Reads saved matcher roots (`syntax::matcher_roots::ROOTS`) for `doc_key` directly from `row-*.blk`.
    pub fn matcher_roots_for_doc(
        &self,
        doc_key: i64,
        content: Content,
        digest: Option<[u8; 32]>,
        path_atom: i64,
        rel: &str,
    ) -> Option<Vector<i64>> {
        self.match_doc(doc_key, content, digest, path_atom, None)?;
        let lr = self.rows.iter().find(|r| r.meta.rel == rel && r.meta.width == 1)?;
        let layer = lr.block.layer();
        let range = layer.prefix_range(&[0u16], &[doc_key])?;
        if range.is_empty() {
            return None;
        }
        let mut vals = Vector::with_capacity(range.len());
        for r in range {
            vals.push(layer.get(r, 1));
        }
        Some(vals)
    }

    /// Reconstructs only the `rows` portion of `memo::Entry` for `doc_key` (all `row-*.blk` relations plus `OWN_DOCS`,
    /// skipping `out-*.blk` decoding and string interner lookups). Used by `counted_before` / `keptstats` and `the kept
    /// inputs`, which read only `entry.rows`.
    pub fn rows_entry_for_doc(&self, doc_key: i64, path_atom: i64) -> Option<Entry> {
        let layer = self.docs.layer();
        let range = layer.prefix_range(&[0u16], &[doc_key])?;
        let mut matched: Option<(u64, i64)> = None;
        for r in range {
            if layer.get(r, 8) == path_atom {
                matched = Some((layer.get(r, 6) as u64, layer.get(r, 7)));
                break;
            }
        }
        let (nodes, own_docs) = matched?;
        let mut entry = Entry { key: doc_key, nodes, ..Default::default() };
        entry.rows.insert(OWN_DOCS.to_owned(), (1, rerail_blocks::vector![own_docs]));
        for lr in &self.rows {
            let l = StripeLayers::new(&lr.block, &lr.extra_blocks);
            let Some(rng) = l.prefix_range(doc_key) else { continue };
            if rng.is_empty() {
                continue;
            }
            let width = lr.meta.width;
            if width == 0 {
                entry.rows.insert(lr.meta.rel.clone(), (0, Vector::new()));
            } else {
                let mut vals = Vector::with_capacity(rng.len() * width);
                for r in rng {
                    for c in 0..width {
                        vals.push(l.cell(r, c + 1));
                    }
                }
                entry.rows.insert(lr.meta.rel.clone(), (width, vals));
            }
        }
        Some(entry)
    }

    /// Reconstructs the stored `memo::Entry` for `doc_key` (all `row-*.blk` and `out-*.blk` relations, plus `OWN_DOCS`)
    /// when `(doc_key, path_atom)` exists in `docs.blk`. Used by `counted_before` / `keptstats` when `CorpusMemoLayer`
    /// is canonical and per-file `RRIM` was not written.
    pub fn full_entry_for_doc(&self, doc_key: i64, path_atom: i64, atoms: &Atoms) -> Option<Entry> {
        let layer = self.docs.layer();
        let range = layer.prefix_range(&[0u16], &[doc_key])?;
        let mut matched: Option<(u64, i64)> = None;
        for r in range {
            if layer.get(r, 8) == path_atom {
                matched = Some((layer.get(r, 6) as u64, layer.get(r, 7)));
                break;
            }
        }
        let (nodes, own_docs) = matched?;
        let mut entry = Entry { key: doc_key, nodes, ..Default::default() };
        entry.rows.insert(OWN_DOCS.to_owned(), (1, rerail_blocks::vector![own_docs]));
        for lr in &self.rows {
            let l = StripeLayers::new(&lr.block, &lr.extra_blocks);
            let Some(rng) = l.prefix_range(doc_key) else { continue };
            if rng.is_empty() {
                continue;
            }
            let width = lr.meta.width;
            if width == 0 {
                entry.rows.insert(lr.meta.rel.clone(), (0, Vector::new()));
            } else {
                let mut vals = Vector::with_capacity(rng.len() * width);
                for r in rng {
                    for c in 0..width {
                        vals.push(l.cell(r, c + 1));
                    }
                }
                entry.rows.insert(lr.meta.rel.clone(), (width, vals));
            }
        }
        for lo in &self.outputs {
            let l = StripeLayers::new(&lo.block, &lo.extra_blocks);
            let Some(rng) = l.prefix_range(doc_key) else { continue };
            if rng.is_empty() {
                continue;
            }
            let types = &lo.meta.types;
            let width = types.len();
            let mut rows = Rows::new(types.clone());
            if width == 0 {
                let mut total = 0usize;
                for r in rng {
                    total += l.cell(r, 1).max(0) as usize;
                }
                for _ in 0..total {
                    rows.push(&[]);
                }
            } else if types.contains(&col::TEXT) {
                let ok = atoms.with_interner(|interner| {
                    let mut cells: Vec<Cell<'_>> = Vec::with_capacity(width);
                    for r in rng {
                        cells.clear();
                        for (c, &ty) in types.iter().enumerate() {
                            let v = l.cell(r, c + 1);
                            if ty == col::TEXT {
                                let Some(s) = interner.str(v as u32) else { return false };
                                cells.push(Cell::Text(s));
                            } else {
                                cells.push(Cell::Int(v));
                            }
                        }
                        rows.push(&cells);
                    }
                    true
                });
                if !ok {
                    return None;
                }
            } else {
                let mut cells: Vec<Cell<'_>> = Vec::with_capacity(width);
                for r in rng {
                    cells.clear();
                    for c in 0..width {
                        cells.push(Cell::Int(l.cell(r, c + 1)));
                    }
                    rows.push(&cells);
                }
            }
            if !rows.is_empty() {
                let nc: Vector<usize> = lo.meta.node_cols.iter().copied().collect();
                entry.outputs.insert(lo.meta.rel.clone(), (nc, rows));
            }
        }
        Some(entry)
    }

    /// Checks whether `doc_key` matches `(content, digest, path_atom)` (and optional `own_settings`) in `docs.blk`.
    /// Returns `(nodes, own_docs, stored_own_settings)` on match.
    #[inline]
    fn match_doc(
        &self,
        doc_key: i64,
        content: Content,
        digest: Option<[u8; 32]>,
        path_atom: i64,
        own_settings: Option<i64>,
    ) -> Option<(u64, i64, i64)> {
        let query_sid = match content {
            Content::Stored(SourceId(id)) => Some(id),
            Content::Unstored(_) => None,
        };
        let query_sha = match content {
            Content::Unstored(sha) => Some(encode_content(Content::Unstored(sha)).1),
            Content::Stored(_) => digest.map(|d| encode_content(Content::Unstored(d)).1),
        };
        let layer = self.docs.layer();
        let range = layer.prefix_range(&[0u16], &[doc_key])?;
        for r in range {
            if layer.get(r, 8) != path_atom {
                continue;
            }
            let stored_own = layer.get(r, 10);
            if let Some(expected_own) = own_settings
                && stored_own != expected_own
            {
                continue;
            }
            let rtag = layer.get(r, 1);
            let matched = if let Some(sid) = query_sid
                && (rtag == CONTENT_STORED || rtag == CONTENT_BOTH)
                && layer.get(r, 11) == sid
            {
                true
            } else if let Some(sw) = query_sha
                && (rtag == CONTENT_UNSTORED || rtag == CONTENT_BOTH)
            {
                layer.get(r, 2) == sw[0]
                    && layer.get(r, 3) == sw[1]
                    && layer.get(r, 4) == sw[2]
                    && layer.get(r, 5) == sw[3]
            } else {
                false
            };
            if matched {
                return Some((layer.get(r, 6) as u64, layer.get(r, 7), stored_own));
            }
        }
        None
    }

    /// Reads exported rows (`wanted`) for `doc_key` directly from `row-*.blk` (used on rare `kept_hits` fallback).
    pub fn export_rows_for_doc(&self, doc_key: i64, wanted: &BTreeSet<String>) -> Vec<(String, usize, Vector<i64>)> {
        let mut out = Vec::new();
        for lr in &self.rows {
            if !wanted.contains(&lr.meta.rel) {
                continue;
            }
            let layer = StripeLayers::new(&lr.block, &lr.extra_blocks);
            let Some(range) = layer.prefix_range(doc_key) else { continue };
            if range.is_empty() {
                continue;
            }
            let width = lr.meta.width;
            if width == 0 {
                out.push((lr.meta.rel.clone(), 0, Vector::new()));
            } else {
                let mut vals = Vector::with_capacity(range.len() * width);
                for r in range {
                    for c in 0..width {
                        vals.push(layer.cell(r, c + 1));
                    }
                }
                out.push((lr.meta.rel.clone(), width, vals));
            }
        }
        out
    }

    /// Reconstructs a partial (or complete) `memo::Entry` for `doc_key` directly from canonical `.blk` layers
    /// (`docs.blk`, `row-*.blk`, `out-*.blk`) for all non-probe relations whose `memo_id` matches, whose `OwnFile`
    /// settings (if any) still match, and which do not read any changed stage export.
    #[allow(clippy::too_many_arguments)]
    pub fn partial_entry(
        &self,
        doc_key: i64,
        content: Content,
        digest: Option<[u8; 32]>,
        path_atom: i64,
        own_settings: i64,
        base_memo_ids: &BTreeMap<String, [u8; 32]>,
        effective_memo_ids: &BTreeMap<String, [u8; 32]>,
        own_file_rels: &BTreeSet<String>,
        is_probe_rel: &dyn Fn(&str) -> bool,
        stage_digests: &StageDigests,
        atoms: &Atoms,
    ) -> Option<Entry> {
        let (nodes, own_docs, stored_own) = self.match_doc(doc_key, content, digest, path_atom, None)?;
        let own_ok = stored_own == own_settings;
        // Relations whose stored base `memo_id` matches, whose `OwnFile` settings still match, and which do not
        // depend on any changed stage export. Never mark probe relations valid: `out-*.blk` / `row-*.blk` omit
        // probe outputs so the chunk must re-emit probes for the next snapshot.
        let mut valid: BTreeSet<&str> = BTreeSet::new();
        for (rel, id) in base_memo_ids {
            if is_probe_rel(rel) || self.memo_ids.get(rel) != Some(id) {
                continue;
            }
            if !own_ok && own_file_rels.contains(rel.as_str()) {
                continue;
            }
            let reads_changed = stage_digests
                .reach()
                .get(rel)
                .is_some_and(|exps| exps.iter().any(|e| self.changed_exports.contains(e)));
            if !reads_changed {
                valid.insert(rel.as_str());
            }
        }
        if valid.is_empty() {
            return None;
        }
        let mut entry = Entry { key: doc_key, nodes, ..Default::default() };
        entry.rows.insert(OWN_DOCS.to_owned(), (1, rerail_blocks::vector![own_docs]));
        // Populate valid `row-*.blk` relations, plus any asked-phase held relations (`asked_held_rels`) not in
        // `base_memo_ids` that do not read a changed stage export or invalidated `OwnFile` setting.
        for lr in &self.rows {
            let rel = lr.meta.rel.as_str();
            if base_memo_ids.contains_key(rel) {
                if !valid.contains(rel) {
                    continue;
                }
            } else {
                if rel == OWN_DOCS || rel == memo::COVERED || rel == memo::GUESTS || is_probe_rel(rel) {
                    continue;
                }
                if !own_ok && own_file_rels.contains(rel) {
                    continue;
                }
                let reads_changed = stage_digests
                    .reach()
                    .get(rel)
                    .is_some_and(|exps| exps.iter().any(|e| self.changed_exports.contains(e)));
                if reads_changed {
                    continue;
                }
            }
            let layer = StripeLayers::new(&lr.block, &lr.extra_blocks);
            let Some(range) = layer.prefix_range(doc_key) else { continue };
            if range.is_empty() {
                continue;
            }
            let width = lr.meta.width;
            if width == 0 {
                entry.rows.insert(lr.meta.rel.clone(), (0, Vector::new()));
            } else {
                let mut vals = Vector::with_capacity(range.len() * width);
                for r in range {
                    for c in 0..width {
                        vals.push(layer.cell(r, c + 1));
                    }
                }
                entry.rows.insert(lr.meta.rel.clone(), (width, vals));
            }
        }
        // Populate valid `out-*.blk` relations (plus entry metadata like `memo::VALUES` / `memo::SOURCE_GAP`).
        for lo in &self.outputs {
            if !memo::is_meta_output(&lo.meta.rel) && !valid.contains(lo.meta.rel.as_str()) {
                continue;
            }
            let layer = StripeLayers::new(&lo.block, &lo.extra_blocks);
            let Some(range) = layer.prefix_range(doc_key) else { continue };
            if range.is_empty() {
                continue;
            }
            let types = &lo.meta.types;
            let width = types.len();
            let mut rows = Rows::new(types.clone());
            if width == 0 {
                let mut total = 0usize;
                for r in range {
                    total += layer.cell(r, 1).max(0) as usize;
                }
                for _ in 0..total {
                    rows.push(&[]);
                }
            } else if types.contains(&col::TEXT) {
                let ok = atoms.with_interner(|interner| {
                    let mut cells: Vec<Cell<'_>> = Vec::with_capacity(width);
                    for r in range {
                        cells.clear();
                        for (c, &ty) in types.iter().enumerate() {
                            let v = layer.cell(r, c + 1);
                            if ty == col::TEXT {
                                let Some(s) = interner.str(v as u32) else { return false };
                                cells.push(Cell::Text(s));
                            } else {
                                cells.push(Cell::Int(v));
                            }
                        }
                        rows.push(&cells);
                    }
                    true
                });
                if !ok {
                    return None;
                }
            } else {
                let mut cells: Vec<Cell<'_>> = Vec::with_capacity(width);
                for r in range {
                    cells.clear();
                    for c in 0..width {
                        cells.push(Cell::Int(layer.cell(r, c + 1)));
                    }
                    rows.push(&cells);
                }
            }
            if !rows.is_empty() {
                let nc: Vector<usize> = lo.meta.node_cols.iter().copied().collect();
                entry.outputs.insert(lo.meta.rel.clone(), (nc, rows));
            }
        }
        // Mark every valid relation as covered under the current run's effective identities (`ids_of_atom` +
        // `stage_digests.identities`) so `missing_of` and `is_complete_atom` recognize the exact valid set.
        let expected = if stage_digests.is_empty() {
            effective_memo_ids.clone()
        } else {
            stage_digests.identities(effective_memo_ids, &entry)
        };
        memo::cover(&mut entry, valid.iter().filter_map(|r| expected.get(*r)));
        Some(entry)
    }

    /// O(log N) check whether `doc_key` is a valid hit in `docs.blk` under `(content, digest, path_atom, own_settings)`.
    /// Returns `Some((nodes, own_docs))` on hit, `None` on miss or delta-invalidation.
    #[inline]
    pub fn check_doc(
        &self,
        doc_key: i64,
        content: Content,
        digest: Option<[u8; 32]>,
        path_atom: i64,
        own_settings: i64,
    ) -> Option<(u64, i64)> {
        if self.invalidated_docs.contains(&doc_key) {
            return None;
        }
        self.match_doc(doc_key, content, digest, path_atom, Some(own_settings))
            .map(|(n, od, _)| (n, od))
    }

    /// Decodes all non-probe local outputs for `hit_keys` from `out-*.blk` into ONE merged `output::Rows` per relation.
    pub fn collect_outputs(
        &self,
        hit_keys: &FxHashSet<i64>,
        atoms: &Atoms,
    ) -> Result<BTreeMap<String, (Vector<usize>, Arc<Rows>)>, String> {
        let mut result = BTreeMap::new();
        if hit_keys.is_empty() || self.outputs.is_empty() {
            return Ok(result);
        }
        for lo in &self.outputs {
            let layer = StripeLayers::new(&lo.block, &lo.extra_blocks);
            let n = layer.n();
            if n == 0 {
                continue;
            }
            let types = &lo.meta.types;
            let width = types.len();
            let mut rows = Rows::new(types.clone());
            if width == 0 {
                let mut total = 0usize;
                for r in 0..n as u32 {
                    let dk = layer.doc_key(r);
                    if hit_keys.contains(&dk) {
                        total += layer.cell(r, 1).max(0) as usize;
                    }
                }
                for _ in 0..total {
                    rows.push(&[]);
                }
            } else {
                let has_text = types.contains(&col::TEXT);
                if has_text {
                    atoms.with_interner(|interner| -> Result<(), String> {
                        let mut cells: Vec<Cell<'_>> = Vec::with_capacity(width);
                        for r in 0..n as u32 {
                            let dk = layer.doc_key(r);
                            if !hit_keys.contains(&dk) {
                                continue;
                            }
                            cells.clear();
                            for (c, &ty) in types.iter().enumerate() {
                                let v = layer.cell(r, c + 1);
                                if ty == col::TEXT {
                                    let s = interner
                                        .str(v as u32)
                                        .ok_or_else(|| format!("memo layer {}: missing atom {v}", lo.meta.rel))?;
                                    cells.push(Cell::Text(s));
                                } else {
                                    cells.push(Cell::Int(v));
                                }
                            }
                            rows.push(&cells);
                        }
                        Ok(())
                    })?;
                } else {
                    let mut cells: Vec<Cell<'_>> = Vec::with_capacity(width);
                    for r in 0..n as u32 {
                        let dk = layer.doc_key(r);
                        if !hit_keys.contains(&dk) {
                            continue;
                        }
                        cells.clear();
                        for c in 0..width {
                            cells.push(Cell::Int(layer.cell(r, c + 1)));
                        }
                        rows.push(&cells);
                    }
                }
            }
            if !rows.is_empty() {
                let nc: Vector<usize> = lo.meta.node_cols.iter().copied().collect();
                result.insert(lo.meta.rel.clone(), (nc, Arc::new(rows)));
            }
        }
        Ok(result)
    }

    /// Bulk columnar scan of all exported `row-*.blk` relations for `hit_keys` (in parallel across relations),
    /// replacing per-document binary searches and transposes in the `kept_hits` fallback path.
    pub fn collect_export_columns(
        &self,
        hit_keys: &FxHashSet<i64>,
        wanted: &BTreeSet<String>,
    ) -> Vec<(String, usize, Vec<Option<Vector<i64>>>)> {
        if hit_keys.is_empty() || wanted.is_empty() {
            return Vec::new();
        }
        let matching: Vec<&LoadedRowLayer> = self.rows.iter().filter(|lr| wanted.contains(&lr.meta.rel)).collect();
        let scan_one = |lr: &&LoadedRowLayer| -> Option<(String, usize, Vec<Option<Vector<i64>>>)> {
            let width = lr.meta.width;
            let layer = StripeLayers::new(&lr.block, &lr.extra_blocks);
            let n = layer.n();
            if n == 0 {
                return None;
            }
            if width == 0 {
                for r in 0..n as u32 {
                    if hit_keys.contains(&layer.doc_key(r)) {
                        return Some((lr.meta.rel.clone(), 0, Vec::new()));
                    }
                }
                return None;
            }
            let mut cols: Vec<Vector<i64>> = (0..width).map(|_| Vector::new()).collect();
            let mut count = 0usize;
            for r in 0..n as u32 {
                let dk = layer.doc_key(r);
                if !hit_keys.contains(&dk) {
                    continue;
                }
                for (c, col) in cols.iter_mut().enumerate() {
                    col.push(layer.cell(r, c + 1));
                }
                count += 1;
            }
            if count == 0 {
                return None;
            }
            Some((lr.meta.rel.clone(), width, cols.into_iter().map(Some).collect()))
        };
        if matching.len() >= 2 {
            use rayon::prelude::*;
            crate::code_rule_dsl::logic::profile::on_cores(|| {
                matching.par_iter().carried().filter_map(scan_one).collect()
            })
        } else {
            matching.iter().filter_map(scan_one).collect()
        }
    }
}

/// Compact buffer of `i64` values that stays uncompressed while small (`< COMPACT_MIN_I64S`) and compresses
/// completed worker batches with fast zstd (`level = 1`) outside the shared collector lock.
///
/// Merging compressed collectors is O(1) pointer moves (no 200+ MB `Vec` doubling reallocations under the lock),
/// and `build_snapshot` consumes one relation at a time so peak RAM stays small.
#[derive(Default)]
struct CompactI64s {
    raw: Vec<i64>,
    /// Compressed chunks: `(element_count, zstd_bytes)` where `zstd_bytes` compresses `element_count` little-endian `i64`s.
    compressed: Vec<(usize, Box<[u8]>)>,
}

const COMPACT_MIN_I64S: usize = 512;

impl CompactI64s {
    fn len(&self) -> usize {
        self.raw.len() + self.compressed.iter().map(|(n, _)| *n).sum::<usize>()
    }

    fn is_empty(&self) -> bool {
        self.raw.is_empty() && self.compressed.is_empty()
    }

    fn push(&mut self, v: i64) {
        self.raw.push(v);
    }

    fn reserve(&mut self, additional: usize) {
        self.raw.reserve(additional);
    }

    fn compact(&mut self) {
        if self.raw.len() < COMPACT_MIN_I64S {
            return;
        }
        let n = self.raw.len();
        let byte_len = n * std::mem::size_of::<i64>();
        #[cfg(target_endian = "little")]
        let compressed = {
            // SAFETY: `self.raw` holds `n` initialized `i64` values; `u8` has alignment 1 and no invalid bit patterns.
            let bytes = unsafe { std::slice::from_raw_parts(self.raw.as_ptr().cast::<u8>(), byte_len) };
            zstd::bulk::compress(bytes, 1)
        };
        #[cfg(not(target_endian = "little"))]
        let compressed = {
            let mut bytes = Vec::with_capacity(byte_len);
            for &v in &self.raw {
                bytes.extend_from_slice(&v.to_le_bytes());
            }
            zstd::bulk::compress(&bytes, 1)
        };
        if let Ok(packed) = compressed
            && packed.len() < byte_len
        {
            self.compressed.push((n, packed.into_boxed_slice()));
            self.raw = Vec::new();
        }
    }

    fn extend_from(&mut self, other: CompactI64s) {
        if self.is_empty() {
            *self = other;
            return;
        }
        self.compressed.extend(other.compressed);
        if !other.raw.is_empty() {
            self.raw.extend_from_slice(&other.raw);
            if self.raw.len() >= COMPACT_MIN_I64S * 4 {
                self.compact();
            }
        }
    }

    fn to_vec(&self) -> Vec<i64> {
        let total = self.len();
        if total == 0 {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(total);
        for (n, packed) in &self.compressed {
            let byte_len = n * std::mem::size_of::<i64>();
            #[cfg(target_endian = "little")]
            {
                let start = out.len();
                out.resize(start + *n, 0);
                // SAFETY: `out[start..start + *n]` is initialized `i64` storage of `byte_len` bytes, writable as `&mut [u8]`.
                let dst = unsafe { std::slice::from_raw_parts_mut(out.as_mut_ptr().add(start).cast::<u8>(), byte_len) };
                let written = zstd::bulk::decompress_to_buffer(packed, dst).expect("decompress CompactI64s");
                debug_assert_eq!(written, byte_len);
            }
            #[cfg(not(target_endian = "little"))]
            {
                let bytes = zstd::bulk::decompress(packed, byte_len).expect("decompress CompactI64s");
                for ch in bytes.chunks_exact(8) {
                    out.push(i64::from_le_bytes(ch.try_into().unwrap()));
                }
            }
        }
        out.extend_from_slice(&self.raw);
        out
    }

    fn into_vec(self) -> Vec<i64> {
        if self.compressed.is_empty() {
            return self.raw;
        }
        self.to_vec()
    }
}

/// Compact per-file summary captured during a run (for newly evaluated files or non-layer fallback hits) so the
/// updated `CorpusMemoLayer` snapshot can be written asynchronously at the end of the run without retaining full
/// `memo::Entry` buffers.
#[derive(Default)]
pub struct MemoLayerCollector {
    /// Updated/new doc rows: `doc_key -> [doc_key, content_tag, w0, w1, w2, w3, nodes, own_docs, path_atom, probes_digest]`.
    docs: FxHashMap<i64, [i64; DOCS_COLS]>,
    /// `doc_key`s encountered during evaluation/fallback that are NOT eligible for `docs.blk` (e.g. have `GUESTS` or
    /// `VALUES` or lack `OWN_DOCS`): must be excluded from prior `docs.blk` if previously present.
    excluded_docs: FxHashSet<i64>,
    /// Per non-probe output relation: `(types, node_cols, arity, flat_rows)` where each row is `[doc_key, c0, ...]`
    /// (or `[doc_key, count]` for 0-ary) laid out flat in compressed chunks.
    outputs: BTreeMap<String, (Vec<u8>, Vec<usize>, usize, CompactI64s)>,
    /// Per non-probe exported/held row relation: `(width, arity, flat_rows)` where each row is `[doc_key, c0, ...]`
    /// (or `[doc_key, 1]` for 0-ary) laid out flat in compressed chunks.
    rows: BTreeMap<String, (usize, usize, CompactI64s)>,
    /// Per probe name: `(arity, flat_rows)` where each row is `[k0, ..., k_{m-1}, doc_key]` laid out flat in compressed chunks.
    probes: BTreeMap<String, (usize, CompactI64s)>,
    /// Greatest store atom ID referenced in any collected row.
    atoms_max: u32,
}

impl MemoLayerCollector {
    pub fn is_empty(&self) -> bool {
        self.docs.is_empty() && self.excluded_docs.is_empty()
    }

    /// Compresses non-trivial raw row buffers in place (intended to run on a worker thread before acquiring the
    /// shared collector lock for [`Self::merge_from`]).
    pub fn compact(&mut self) {
        for (_, _, _, buf) in self.outputs.values_mut() {
            buf.compact();
        }
        for (_, _, buf) in self.rows.values_mut() {
            buf.compact();
        }
        for (_, buf) in self.probes.values_mut() {
            buf.compact();
        }
    }

    /// Merges a batch of chunk-local collectors into one collector without decompressing compressed chunks.
    pub fn merge_all(mut base: MemoLayerCollector, chunks: Vec<MemoLayerCollector>) -> MemoLayerCollector {
        if chunks.is_empty() {
            return base;
        }
        let extra_docs: usize = chunks.iter().map(|ch| ch.docs.len()).sum();
        base.docs.reserve(extra_docs);
        for ch in chunks {
            base.merge_from(ch);
        }
        base
    }

    /// Merges a worker-local collector into `self`.
    pub fn merge_from(&mut self, other: MemoLayerCollector) {
        if other.is_empty() {
            return;
        }
        self.atoms_max = self.atoms_max.max(other.atoms_max);
        for dk in other.excluded_docs {
            self.docs.remove(&dk);
            self.excluded_docs.insert(dk);
        }
        for (dk, row) in other.docs {
            self.excluded_docs.remove(&dk);
            self.docs.insert(dk, row);
        }
        for (rel, (types, node_cols, arity, flat)) in other.outputs {
            match self.outputs.get_mut(&rel) {
                Some(dst) => dst.3.extend_from(flat),
                None => {
                    self.outputs.insert(rel, (types, node_cols, arity, flat));
                }
            }
        }
        for (rel, (width, arity, flat)) in other.rows {
            match self.rows.get_mut(&rel) {
                Some(dst) => dst.2.extend_from(flat),
                None => {
                    self.rows.insert(rel, (width, arity, flat));
                }
            }
        }
        for (probe, (arity, flat)) in other.probes {
            match self.probes.get_mut(&probe) {
                Some(dst) => dst.1.extend_from(flat),
                None => {
                    self.probes.insert(probe, (arity, flat));
                }
            }
        }
    }

    fn note_atom(&mut self, id: u32) {
        if id > self.atoms_max {
            self.atoms_max = id;
        }
    }

    /// Records one evaluated or fallback-hit `Entry` into the collector (interning text cells into `store`).
    #[allow(clippy::too_many_arguments)]
    pub fn record_entry(
        &mut self,
        store: &ContentStore,
        doc_key: i64,
        content: Content,
        digest: Option<[u8; 32]>,
        path: &str,
        path_atom: Option<u32>,
        own_settings: i64,
        entry: &Entry,
        probe_specs: &[ProbeSpec],
        is_probe_rel: &dyn Fn(&str) -> bool,
        syms: Option<&memo::Syms>,
    ) {
        // Eligibility: must have `OWN_DOCS` and no `GUESTS`. (`memo::VALUES` is stored in `out-*.blk` and replayed
        // through `guest_parses.name_kept` just like any other output relation.)
        let has_guests = entry.rows.get(memo::GUESTS).is_some_and(|(_, v)| !v.is_empty());
        let own_docs = match entry.rows.get(OWN_DOCS).and_then(|(_, v)| v.first().copied()) {
            Some(v) if !has_guests => v,
            _ => {
                self.excluded_docs.insert(doc_key);
                self.docs.remove(&doc_key);
                return;
            }
        };

        let path_atom_u32 = match path_atom {
            Some(a) => a,
            None => match store.intern_atoms(&[path]) {
                Ok(v) => v[0],
                Err(_) => {
                    self.excluded_docs.insert(doc_key);
                    return;
                }
            },
        };
        self.note_atom(path_atom_u32);
        let (tag, w, sid) = match (content, digest) {
            (Content::Stored(SourceId(id)), Some(sha)) => (CONTENT_BOTH, encode_content(Content::Unstored(sha)).1, id),
            (Content::Stored(SourceId(id)), None) => (CONTENT_STORED, [id, 0, 0, 0], id),
            (Content::Unstored(sha), _) => (CONTENT_UNSTORED, encode_content(Content::Unstored(sha)).1, 0),
        };
        self.docs.insert(
            doc_key,
            [doc_key, tag, w[0], w[1], w[2], w[3], entry.nodes as i64, own_docs, i64::from(path_atom_u32), 0, own_settings, sid],
        );

        // Collect all strings that need interning across non-probe outputs (including `memo::VALUES`) and non-twin probes.
        let mut texts: Vec<&str> = Vec::new();
        for (rel, (_, rows)) in &entry.outputs {
            if is_probe_rel(rel) || rows.is_empty() {
                continue;
            }
            let types = rows.types();
            for i in 0..rows.len() {
                for (c, &ty) in types.iter().enumerate() {
                    if ty == col::TEXT
                        && let Cell::Text(t) = rows.cell(i, c)
                    {
                        texts.push(t);
                    }
                }
            }
        }
        let mut probe_path_texts: Vec<String> = Vec::new();
        for spec in probe_specs {
            if spec.is_twin {
                let Some((w, rows)) = entry.rows.get(&spec.probe) else { continue };
                let arity = spec.cols.len() + 1;
                if *w < arity {
                    continue;
                }
                let sym_flags = syms.and_then(|s| s.columns(&spec.probe, *w));
                for r in rows.chunks_exact(*w) {
                    for (c_off, &v) in r[1..arity].iter().enumerate() {
                        let col_idx = c_off + 1;
                        let is_sym = sym_flags.as_ref().is_some_and(|f| f.get(col_idx).copied().unwrap_or(false));
                        if is_sym && (v < 0 || v > i64::from(u32::MAX)) {
                            let s = store.atoms_handle().with_interner(|interner| {
                                let base = rerail_blocks::located::path_atom(v);
                                let b = interner.str(base).unwrap_or("");
                                rerail_lang::code_rule_dsl::path_tables::path_text(b, v)
                            });
                            probe_path_texts.push(s);
                        }
                    }
                }
                continue;
            }
            let Some((_, rows)) = entry.outputs.get(&spec.probe) else { continue };
            let types = rows.types();
            for i in 0..rows.len() {
                for (c, &ty) in types.iter().enumerate().take(rows.width()).skip(1) {
                    if ty == col::TEXT {
                        if let Cell::Text(t) = rows.cell(i, c) {
                            texts.push(t);
                        }
                    } else if ty == col::PATH {
                        let v = rows.row(i)[c];
                        let s = store.atoms_handle().with_interner(|interner| {
                            let base = rerail_blocks::located::path_atom(v);
                            let b = interner.str(base).unwrap_or("");
                            rerail_lang::code_rule_dsl::path_tables::path_text(b, v)
                        });
                        probe_path_texts.push(s);
                    }
                }
            }
        }
        let mut interned_texts = if texts.is_empty() {
            Vector::new()
        } else {
            match store.intern_atoms(&texts) {
                Ok(v) => v,
                Err(_) => {
                    self.docs.remove(&doc_key);
                    self.excluded_docs.insert(doc_key);
                    return;
                }
            }
        }
        .into_iter();
        let mut interned_paths = if probe_path_texts.is_empty() {
            Vector::new()
        } else {
            let refs: Vec<&str> = probe_path_texts.iter().map(String::as_str).collect();
            match store.intern_atoms(&refs) {
                Ok(v) => v,
                Err(_) => {
                    self.docs.remove(&doc_key);
                    self.excluded_docs.insert(doc_key);
                    return;
                }
            }
        }
        .into_iter();

        // Populate non-probe outputs (including `memo::VALUES`) flat in one contiguous `Vec<i64>` per relation.
        for (rel, (node_cols, rows)) in &entry.outputs {
            if is_probe_rel(rel) || rows.is_empty() {
                continue;
            }
            let types = rows.types().to_vec();
            let width = types.len();
            let arity = if width == 0 { 2 } else { width + 1 };
            let entry_out = self
                .outputs
                .entry(rel.clone())
                .or_insert_with(|| (types.clone(), node_cols.iter().copied().collect(), arity, CompactI64s::default()));
            if width == 0 {
                entry_out.3.push(doc_key);
                entry_out.3.push(rows.len() as i64);
            } else {
                entry_out.3.reserve(rows.len() * arity);
                for i in 0..rows.len() {
                    entry_out.3.push(doc_key);
                    for (c, &ty) in types.iter().enumerate() {
                        if ty == col::TEXT {
                            let id = interned_texts.next().expect("interned text");
                            if id > self.atoms_max {
                                self.atoms_max = id;
                            }
                            entry_out.3.push(i64::from(id));
                        } else {
                            let v = rows.row(i)[c];
                            if ty == col::PATH {
                                let base = rerail_blocks::located::path_atom(v);
                                if base > self.atoms_max {
                                    self.atoms_max = base;
                                }
                            }
                            entry_out.3.push(v);
                        }
                    }
                }
            }
        }

        // Populate exported/held relations (`entry.rows`) flat in one contiguous `Vec<i64>` per relation.
        for (rel, (width, vals)) in &entry.rows {
            if rel == OWN_DOCS || rel == memo::COVERED || rel == memo::GUESTS || is_probe_rel(rel) {
                continue;
            }
            let w = *width;
            if w > 0 && vals.is_empty() {
                continue;
            }
            let arity = if w == 0 { 2 } else { w + 1 };
            let sym_flags = syms.and_then(|s| s.columns(rel, w));
            let dst = self.rows.entry(rel.clone()).or_insert_with(|| (w, arity, CompactI64s::default()));
            if let Some(n) = vals.len().checked_div(w) {
                dst.2.reserve(n * arity);
                for row in vals.chunks_exact(w) {
                    dst.2.push(doc_key);
                    for (c, &v) in row.iter().enumerate() {
                        if sym_flags.as_ref().is_some_and(|f| f.get(c).copied().unwrap_or(false)) {
                            if v > 0 && v <= i64::from(u32::MAX) {
                                let u = v as u32;
                                if u > self.atoms_max {
                                    self.atoms_max = u;
                                }
                            } else if v != 0 {
                                let b = rerail_blocks::located::path_atom(v);
                                if b > self.atoms_max {
                                    self.atoms_max = b;
                                }
                            }
                        }
                        dst.2.push(v);
                    }
                }
            } else {
                dst.2.push(doc_key);
                dst.2.push(1);
            }
        }

        // Populate deduplicated per-doc probe rows `[k0, ..., k_{m-1}, doc_key]` flat in `CompactI64s` per probe,
        // and fold a deduplicated per-doc `probes_digest` into `docs.blk` col 9 so edits that leave a doc's
        // probe set unchanged reuse all `probe-*.blk` files with zero disk writes.
        let mut probes_digest = 0u64;
        let mut seen_probe_hashes: FxHashSet<u64> = FxHashSet::default();
        let mut seen_k1: FxHashSet<i64> = FxHashSet::default();
        let mut seen_k2: FxHashSet<(i64, i64)> = FxHashSet::default();
        let mut seen_kn: FxHashSet<Vec<i64>> = FxHashSet::default();
        for (spec_idx, spec) in probe_specs.iter().enumerate() {
            let klen = spec.cols.len();
            let arity = klen + 1;
            match klen {
                1 => seen_k1.clear(),
                2 => seen_k2.clear(),
                _ => seen_kn.clear(),
            }
            if spec.is_twin {
                let Some((w, rows)) = entry.rows.get(&spec.probe) else { continue };
                if *w < arity {
                    continue;
                }
                let sym_flags = syms.and_then(|s| s.columns(&spec.probe, *w));
                let dst = self.probes.entry(spec.probe.clone()).or_insert_with(|| (arity, CompactI64s::default()));
                dst.1.reserve((rows.len() / *w).min(256) * arity);
                for r in rows.chunks_exact(*w) {
                    let start = dst.1.raw.len();
                    for (c_off, &v) in r[1..arity].iter().enumerate() {
                        let col_idx = c_off + 1;
                        let is_sym = sym_flags.as_ref().is_some_and(|f| f.get(col_idx).copied().unwrap_or(false));
                        if is_sym && (v < 0 || v > i64::from(u32::MAX)) {
                            let id = interned_paths.next().expect("interned twin probe path");
                            if id > self.atoms_max {
                                self.atoms_max = id;
                            }
                            dst.1.push(i64::from(id));
                        } else {
                            dst.1.push(v);
                            if v > 0 && v <= i64::from(u32::MAX) {
                                let u = v as u32;
                                if u > self.atoms_max {
                                    self.atoms_max = u;
                                }
                            }
                        }
                    }
                    dst.1.push(doc_key);
                    let is_new = match klen {
                        1 => seen_k1.insert(dst.1.raw[start]),
                        2 => seen_k2.insert((dst.1.raw[start], dst.1.raw[start + 1])),
                        _ => seen_kn.insert(dst.1.raw[start..start + klen].to_vec()),
                    };
                    if is_new {
                        let h = rerail_blocks::layer::row_digest(
                            std::iter::once(spec_idx as i64).chain(dst.1.raw[start..start + arity].iter().copied()),
                        );
                        if seen_probe_hashes.insert(h) {
                            probes_digest = probes_digest.wrapping_add(h);
                        }
                    } else {
                        dst.1.raw.truncate(start);
                    }
                }
            } else {
                let Some((_, rows)) = entry.outputs.get(&spec.probe) else { continue };
                if rows.width() < arity {
                    continue;
                }
                let types = rows.types();
                let dst = self.probes.entry(spec.probe.clone()).or_insert_with(|| (arity, CompactI64s::default()));
                dst.1.reserve(rows.len().min(256) * arity);
                for i in 0..rows.len() {
                    let start = dst.1.raw.len();
                    for (c, &ty) in types.iter().enumerate().take(arity).skip(1) {
                        if ty == col::TEXT {
                            let id = interned_texts.next().expect("interned probe text");
                            if id > self.atoms_max {
                                self.atoms_max = id;
                            }
                            dst.1.push(i64::from(id));
                        } else if ty == col::PATH {
                            let id = interned_paths.next().expect("interned probe path");
                            if id > self.atoms_max {
                                self.atoms_max = id;
                            }
                            dst.1.push(i64::from(id));
                        } else {
                            dst.1.push(rows.row(i)[c]);
                        }
                    }
                    dst.1.push(doc_key);
                    let is_new = match klen {
                        1 => seen_k1.insert(dst.1.raw[start]),
                        2 => seen_k2.insert((dst.1.raw[start], dst.1.raw[start + 1])),
                        _ => seen_kn.insert(dst.1.raw[start..start + klen].to_vec()),
                    };
                    if is_new {
                        let h = rerail_blocks::layer::row_digest(
                            std::iter::once(spec_idx as i64).chain(dst.1.raw[start..start + arity].iter().copied()),
                        );
                        if seen_probe_hashes.insert(h) {
                            probes_digest = probes_digest.wrapping_add(h);
                        }
                    } else {
                        dst.1.raw.truncate(start);
                    }
                }
            }
        }
        if let Some(doc_row) = self.docs.get_mut(&doc_key) {
            doc_row[9] = probes_digest as i64;
        }
    }
}

/// Parameters for persisting an updated `CorpusMemoLayer` snapshot (synchronously or asynchronously).
pub struct PersistArgs {
    pub key: [u8; 32],
    pub table_tag: [u8; 32],
    pub settings_tag: [u8; 32],
    pub memo_ids_digest: [u8; 32],
    pub memo_ids: BTreeMap<String, [u8; 32]>,
    pub prior: Option<LoadedMemoLayer>,
    /// All live `doc_key`s in this run's initial corpus (used to prune deleted files from `prior`).
    pub live_doc_keys: FxHashSet<i64>,
    pub collector: MemoLayerCollector,
    /// Worker-local chunk collectors merged with exact up-front reservation on the persist thread.
    pub chunk_collectors: Vec<MemoLayerCollector>,
    pub probe_specs: Vec<ProbeSpec>,
    pub now_exports: Vec<ExportDigestMeta>,
    /// Legacy non-block exports referenced by `probe_specs` (empty when exports are block-backed).
    pub probe_phased: BTreeMap<String, Vec<Vec<Value>>>,
    /// Block-backed exports referenced by `probe_specs` (cheap `Arc` clones), digested lazily on the persist thread
    /// only for probes that cannot be reused zero-write.
    pub probe_blocks: BlockFacts,
}

/// Flushes an already-sorted in-memory `LayerBlock` to a disk-backed `.blk` file without re-sorting.
fn flush_layer_block(path: &std::path::Path, lb: &LayerBlock) -> Result<LayerBlock, String> {
    let arity = lb.arity();
    let n = lb.len();
    let mut shape = Shape::run(vec![ColType::I64; arity], (0..arity as u16).collect(), None);
    shape.placement = Placement::KeptFile;
    let layer = lb.layer();
    LayerBlock::write(Some(path), &shape, n, true, false, &|r, c| layer.get(r as u32, c))
}

/// Flushes an in-memory `LoadedMemoLayer` (e.g. a cold asked-phase Round 1 that unexpectedly converged in 1 round)
/// to disk `.blk` files and metadata.
pub fn flush_in_memory(store: &ContentStore, layer: &LoadedMemoLayer) -> Result<(), String> {
    if !layer.in_memory {
        return Ok(());
    }
    let dir = layers_dir(store);
    let docs_lb = flush_layer_block(&dir.join(&layer.docs_file), &layer.docs)?;
    let mut out_metas = Vec::with_capacity(layer.outputs.len());
    for o in &layer.outputs {
        let (lb, extra_files, _) = flush_striped_blocks(&dir, &o.meta.file, &o.block, &o.meta.extra_files, &o.extra_blocks)?;
        let mut m = o.meta.clone();
        m.state_digest = lb.state_digest();
        m.extra_files = extra_files;
        out_metas.push(m);
    }
    let mut row_metas = Vec::with_capacity(layer.rows.len());
    for r in &layer.rows {
        let (lb, extra_files, _) = flush_striped_blocks(&dir, &r.meta.file, &r.block, &r.meta.extra_files, &r.extra_blocks)?;
        let mut m = r.meta.clone();
        m.state_digest = lb.state_digest();
        m.extra_files = extra_files;
        row_metas.push(m);
    }
    let mut probe_metas = Vec::with_capacity(layer.probes.len());
    for p in &layer.probes {
        let lb = flush_layer_block(&dir.join(&p.meta.file), &p.block)?;
        let mut m = p.meta.clone();
        m.state_digest = lb.state_digest();
        probe_metas.push(m);
    }
    let meta = StoredMeta {
        table_tag: layer.table_tag,
        settings_tag: layer.settings_tag,
        memo_ids_digest: layer.memo_ids_digest,
        atoms_max: layer.atoms_max,
        docs_file: layer.docs_file.clone(),
        docs_digest: docs_lb.state_digest(),
        outputs: out_metas,
        rows: row_metas,
        memo_ids: layer.memo_ids.clone(),
        probes: probe_metas,
        exports: layer.exports.clone(),
    };
    write_meta(store, &layer.key, &meta);
    Ok(())
}

/// Builds a `CorpusMemoLayer` snapshot entirely in anonymous memory (zero disk or SQLite writes), for handing
/// directly from Round 1 to Round 2 of an asked phase.
pub fn build_in_memory(store: &ContentStore, args: PersistArgs) -> Result<LoadedMemoLayer, String> {
    build_snapshot(store, args, false).map(|opt| opt.expect("in-memory snapshot always returns layer"))
}

/// Persists the updated `CorpusMemoLayer` `.blk` files and metadata, skipping unchanged `.blk` files completely.
pub fn persist_snapshot(store: &ContentStore, args: PersistArgs) -> Result<bool, String> {
    build_snapshot(store, args, true).map(|opt| opt.is_some())
}

fn build_snapshot(store: &ContentStore, args: PersistArgs, write_disk: bool) -> Result<Option<LoadedMemoLayer>, String> {
    let PersistArgs {
        key,
        table_tag,
        settings_tag,
        memo_ids_digest,
        memo_ids,
        prior,
        live_doc_keys,
        collector,
        chunk_collectors,
        probe_specs,
        now_exports,
        probe_phased,
        probe_blocks,
    } = args;

    let mut collector = MemoLayerCollector::merge_all(collector, chunk_collectors);

    let prior_in_memory = prior.as_ref().is_some_and(|p| p.in_memory);

    // Fast no-op check: if we had a valid on-disk prior snapshot, 0 docs were updated/excluded, no docs were removed,
    // and every stage export has identical `(row_count, state_digest)`, do ZERO disk writes! For `build_in_memory`
    // (`!write_disk`), reuse the on-disk `prior` (`in_memory == false`) so `flush_in_memory` is also a no-op.
    if !prior_in_memory && let Some(ref p) = prior {
        let same_doc_count = p.docs.len() == live_doc_keys.len() && {
            let l = p.docs.layer();
            (0..l.n() as u32).all(|r| live_doc_keys.contains(&l.get(r, 0)))
        };
        if collector.is_empty() && same_doc_count && p.exports == now_exports {
            return Ok(if write_disk { None } else { Some(p.clone()) });
        }
    }

    let dir = if write_disk { Some(layers_dir(store)) } else { None };
    let key_hex = hex_prefix(&key, 8);
    let mut atoms_max = collector.atoms_max;
    if let Some(ref p) = prior {
        atoms_max = atoms_max.max(p.atoms_max);
    }

    // Track which `doc_key`s from `prior` are replaced or removed.
    let mut replaced_or_removed: FxHashSet<i64> = collector.docs.keys().copied().collect();
    replaced_or_removed.extend(collector.excluded_docs.iter().copied());
    if let Some(ref p) = prior {
        let l = p.docs.layer();
        for r in 0..l.n() as u32 {
            let dk = l.get(r, 0);
            if !live_doc_keys.contains(&dk) {
                replaced_or_removed.insert(dk);
            }
        }
    }

    // Check whether every replaced/removed `doc_key` is still live in `collector.docs` with identical `probes_digest`
    // (col 9) to `prior.docs`: true for body/comment/append edits, allowing zero-write reuse of ALL `probe-*.blk` files!
    let probes_unchanged = prior.as_ref().is_some_and(|p| {
        let l = p.docs.layer();
        replaced_or_removed.iter().all(|&dk| {
            let Some(new_row) = collector.docs.get(&dk) else { return false };
            let Some(range) = l.prefix_range(&[0u16], &[dk]) else { return false };
            range.len() == 1 && l.get(range.start, 9) == new_row[9]
        })
    });

    // 1. Build `docs.blk` (10 cols, sorted on col 0 = `doc_key`).
    let mut doc_rows: Vec<[i64; DOCS_COLS]> = Vec::new();
    if let Some(ref p) = prior {
        let l = p.docs.layer();
        doc_rows.reserve(l.n() + collector.docs.len());
        for r in 0..l.n() as u32 {
            let dk = l.get(r, 0);
            if !replaced_or_removed.contains(&dk) {
                let mut row = [0i64; DOCS_COLS];
                for (c, slot) in row.iter_mut().enumerate() {
                    *slot = l.get(r, c);
                }
                doc_rows.push(row);
            }
        }
    } else {
        doc_rows.reserve(collector.docs.len());
    }
    doc_rows.extend(collector.docs.values().copied());
    doc_rows.sort_unstable_by_key(|r| r[0]);

    let docs_file = format!("ml-{key_hex}-docs.blk");
    let docs_shape = {
        let mut s = Shape::run(vec![ColType::I64; DOCS_COLS], (0..DOCS_COLS as u16).collect(), None);
        s.placement = Placement::KeptFile;
        s
    };
    let docs_path = dir.as_ref().map(|d| d.join(&docs_file));
    let docs_lb = LayerBlock::write(
        docs_path.as_deref(),
        &docs_shape,
        doc_rows.len(),
        true,
        false,
        &|r, c| doc_rows[r][c],
    )?;

    // 2. Build or reuse `out-<rel>.blk` for every non-probe local output relation, consuming one relation at a time
    // so compressed collector chunks are freed as each `.blk` is written.
    let mut all_out_rels: BTreeSet<String> = collector.outputs.keys().cloned().collect();
    if let Some(ref p) = prior {
        for o in &p.outputs {
            all_out_rels.insert(o.meta.rel.clone());
        }
    }
    let mut out_layers: Vec<LoadedOutLayer> = Vec::with_capacity(all_out_rels.len());
    for rel in all_out_rels {
        let prior_o = prior.as_ref().and_then(|p| p.outputs.iter().find(|o| o.meta.rel == rel));
        let new_o = collector.outputs.remove(&rel);

        // Zero-write reuse check when no new rows for `rel` AND no replaced/removed doc had rows in `prior_o`.
        if new_o.is_none()
            && let Some(po) = prior_o
        {
            let l = po.block.layer();
            let touched = replaced_or_removed.iter().any(|&dk| l.prefix_range(&[0u16], &[dk]).is_none_or(|r| !r.is_empty()));
            if !touched {
                let (meta, lb, extra_blocks) = if let Some(d) = dir.as_ref().filter(|_| prior_in_memory) {
                    let (lb, ef, eb) = flush_striped_blocks(d, &po.meta.file, &po.block, &po.meta.extra_files, &po.extra_blocks)?;
                    let mut m = po.meta.clone();
                    m.state_digest = lb.state_digest();
                    m.extra_files = ef;
                    (m, lb, eb)
                } else {
                    (po.meta.clone(), po.block.clone(), po.extra_blocks.clone())
                };
                out_layers.push(LoadedOutLayer { meta, block: lb, extra_blocks });
                continue;
            }
        }

        let (types, node_cols, new_flat_vec) = match (new_o, prior_o) {
            (Some((t, nc, _, flat)), _) => (t, nc, flat.into_vec()),
            (None, Some(po)) => (po.meta.types.clone(), po.meta.node_cols.clone(), Vec::new()),
            (None, None) => continue,
        };
        let width = types.len();
        let arity = if width == 0 { 2 } else { 1 + width };
        let new_flat = new_flat_vec.as_slice();
        let new_sorted = sort_dedup_flat(new_flat, arity);

        // Zero-write reuse check when a small set of docs were updated and their rows for `rel` are byte-identical
        // to `prior_o` (e.g., comment edits or body edits that don't change findings).
        if let Some(po) = prior_o
            && replaced_or_removed.len() <= 64
            && out_rows_unchanged(&StripeLayers::new(&po.block, &po.extra_blocks), &replaced_or_removed, new_flat, &new_sorted, arity)
        {
            let (meta, lb, extra_blocks) = if let Some(d) = dir.as_ref().filter(|_| prior_in_memory) {
                let (lb, ef, eb) = flush_striped_blocks(d, &po.meta.file, &po.block, &po.meta.extra_files, &po.extra_blocks)?;
                let mut m = po.meta.clone();
                m.state_digest = lb.state_digest();
                m.extra_files = ef;
                (m, lb, eb)
            } else {
                (po.meta.clone(), po.block.clone(), po.extra_blocks.clone())
            };
            out_layers.push(LoadedOutLayer { meta, block: lb, extra_blocks });
            continue;
        }

        let prior_view = prior_o.map(|po| StripeLayers::new(&po.block, &po.extra_blocks));
        let merged = merge_sorted_rows(prior_view.as_ref(), 0, &replaced_or_removed, new_flat, &new_sorted, arity);
        drop(new_sorted);
        drop(new_flat_vec);
        let n_rows = merged.len() / arity;
        if n_rows == 0 {
            continue;
        }
        let file = format!("ml-{key_hex}-out-{}.blk", name_hash8(&rel));
        let (lb, extra_files, extra_blocks) = write_striped_blocks(dir.as_deref(), &file, &merged, width)?;
        let state_digest = lb.state_digest();
        out_layers.push(LoadedOutLayer {
            meta: OutLayerMeta { rel, file, types, node_cols, state_digest, extra_files },
            block: lb,
            extra_blocks,
        });
    }

    // 2b. Build or reuse `row-<rel>.blk` for every non-probe exported/held relation (in parallel when >= 2),
    // transferring each relation's `CompactI64s` directly to its worker so it is freed as soon as its `.blk` is written.
    let mut all_row_rels: BTreeSet<String> = collector.rows.keys().cloned().collect();
    if let Some(ref p) = prior {
        for r in &p.rows {
            all_row_rels.insert(r.meta.rel.clone());
        }
    }
    let mut row_entries = std::mem::take(&mut collector.rows);
    let all_row_work: Vec<(String, Option<(usize, usize, CompactI64s)>)> = all_row_rels
        .into_iter()
        .map(|rel| {
            let entry = row_entries.remove(&rel);
            (rel, entry)
        })
        .collect();
    let build_row_layer = |(rel, new_r): (String, Option<(usize, usize, CompactI64s)>)| -> Result<Option<LoadedRowLayer>, String> {
        let prior_r = prior.as_ref().and_then(|p| p.rows.iter().find(|r| r.meta.rel == rel));

        if new_r.is_none()
            && let Some(pr) = prior_r
        {
            let l = pr.block.layer();
            let touched = replaced_or_removed.iter().any(|&dk| l.prefix_range(&[0u16], &[dk]).is_none_or(|r| !r.is_empty()));
            if !touched {
                let (meta, lb, extra_blocks) = if let Some(d) = dir.as_ref().filter(|_| prior_in_memory) {
                    let (lb, ef, eb) = flush_striped_blocks(d, &pr.meta.file, &pr.block, &pr.meta.extra_files, &pr.extra_blocks)?;
                    let mut m = pr.meta.clone();
                    m.state_digest = lb.state_digest();
                    m.extra_files = ef;
                    (m, lb, eb)
                } else {
                    (pr.meta.clone(), pr.block.clone(), pr.extra_blocks.clone())
                };
                return Ok(Some(LoadedRowLayer { meta, block: lb, extra_blocks }));
            }
        }

        let (width, new_flat_vec) = match (new_r, prior_r) {
            (Some((w, _, flat)), _) => (w, flat.into_vec()),
            (None, Some(pr)) => (pr.meta.width, Vec::new()),
            (None, None) => return Ok(None),
        };
        let arity = if width == 0 { 2 } else { 1 + width };
        let new_flat = new_flat_vec.as_slice();
        let new_sorted = sort_dedup_flat(new_flat, arity);

        if let Some(pr) = prior_r
            && replaced_or_removed.len() <= 64
            && out_rows_unchanged(&StripeLayers::new(&pr.block, &pr.extra_blocks), &replaced_or_removed, new_flat, &new_sorted, arity)
        {
            let (meta, lb, extra_blocks) = if let Some(d) = dir.as_ref().filter(|_| prior_in_memory) {
                let (lb, ef, eb) = flush_striped_blocks(d, &pr.meta.file, &pr.block, &pr.meta.extra_files, &pr.extra_blocks)?;
                let mut m = pr.meta.clone();
                m.state_digest = lb.state_digest();
                m.extra_files = ef;
                (m, lb, eb)
            } else {
                (pr.meta.clone(), pr.block.clone(), pr.extra_blocks.clone())
            };
            return Ok(Some(LoadedRowLayer { meta, block: lb, extra_blocks }));
        }

        let prior_view = prior_r.map(|pr| StripeLayers::new(&pr.block, &pr.extra_blocks));
        let merged = merge_sorted_rows(prior_view.as_ref(), 0, &replaced_or_removed, new_flat, &new_sorted, arity);
        drop(new_sorted);
        drop(new_flat_vec);
        let n_rows = merged.len() / arity;
        if n_rows == 0 {
            return Ok(None);
        }
        let file = format!("ml-{key_hex}-row-{}.blk", name_hash8(&rel));
        let (lb, extra_files, extra_blocks) = write_striped_blocks(dir.as_deref(), &file, &merged, width)?;
        let state_digest = lb.state_digest();
        Ok(Some(LoadedRowLayer {
            meta: RowLayerMeta { rel, file, width, state_digest, extra_files },
            block: lb,
            extra_blocks,
        }))
    };
    let row_layers: Vec<LoadedRowLayer> = if all_row_work.len() >= 2 && replaced_or_removed.len() > 64 {
        use rayon::prelude::*;
        let built: Vec<Result<Option<LoadedRowLayer>, String>> = crate::code_rule_dsl::logic::profile::on_cores(|| {
            all_row_work.into_par_iter().carried().map(build_row_layer).collect()
        });
        let mut out = Vec::with_capacity(built.len());
        for item in built {
            if let Some(m) = item? {
                out.push(m);
            }
        }
        out
    } else {
        let mut out = Vec::with_capacity(all_row_work.len());
        for item in all_row_work {
            if let Some(m) = build_row_layer(item)? {
                out.push(m);
            }
        }
        out
    };

    // 3. Build or reuse `probe-<probe>.blk` for every probe spec (`[k0, ..., k_{m-1}, doc_key, key_rows_digest]`).
    let prev_exports_by_name: FxHashMap<&str, &ExportDigestMeta> = prior
        .as_ref()
        .map(|p| p.exports.iter().map(|e| (e.export.as_str(), e)).collect())
        .unwrap_or_default();
    let now_exports_by_name: FxHashMap<&str, &ExportDigestMeta> = now_exports.iter().map(|e| (e.export.as_str(), e)).collect();
    let mut probe_layers: Vec<Option<LoadedProbeLayer>> = vec![None; probe_specs.len()];
    let mut to_rewrite: Vec<(usize, bool)> = Vec::new();
    for (idx, spec) in probe_specs.iter().enumerate() {
        let prior_p = prior.as_ref().and_then(|p| {
            p.probes
                .iter()
                .find(|lp| lp.meta.probe == spec.probe && lp.meta.export == spec.export && lp.meta.key_cols == spec.cols && lp.meta.is_twin == spec.is_twin)
        });
        let export_unchanged = prev_exports_by_name.get(spec.export.as_str()).is_some_and(|pe| {
            now_exports_by_name.get(spec.export.as_str()).is_some_and(|ne| {
                pe.row_count == ne.row_count && pe.state_digest == ne.state_digest && pe.is_whole == ne.is_whole
            })
        });
        let new_empty = collector.probes.get(&spec.probe).is_none_or(|(_, flat)| flat.is_empty());

        // Zero-write reuse check: if every replaced doc has the exact same `probes_digest` as in `prior.docs` (or no
        // docs were replaced/removed and no new probe rows exist) AND the probed export itself is unchanged, reuse
        // `probe-*.blk` untouched without even computing `export_key_digests`!
        if export_unchanged
            && (probes_unchanged || (replaced_or_removed.is_empty() && new_empty))
            && let Some(pp) = prior_p
        {
            let lb = if let Some(d) = dir.as_ref().filter(|_| prior_in_memory) {
                flush_layer_block(&d.join(&pp.meta.file), &pp.block)?
            } else {
                pp.block.clone()
            };
            probe_layers[idx] = Some(LoadedProbeLayer { meta: pp.meta.clone(), block: lb });
            continue;
        }
        to_rewrite.push((idx, export_unchanged));
    }

    if !to_rewrite.is_empty() {
        // Compute `export_key_digests` once per unique `(export, cols)` needed by rewritten probes, in parallel.
        let mut unique_keys: Vec<(String, Vec<usize>)> = Vec::new();
        {
            let mut seen: FxHashSet<(String, Vec<usize>)> = FxHashSet::default();
            for &(idx, _) in &to_rewrite {
                let spec = &probe_specs[idx];
                let k = (spec.export.clone(), spec.cols.clone());
                if seen.insert(k.clone()) {
                    unique_keys.push(k);
                }
            }
        }
        let atoms = store.atoms_handle();
        let digest_maps: FxHashMap<(String, Vec<usize>), Arc<FxHashMap<Vec<i64>, i64>>> = if unique_keys.len() >= 2 {
            use rayon::prelude::*;
            crate::code_rule_dsl::logic::profile::on_cores(|| {
                unique_keys
                    .into_par_iter()
                    .carried()
                    .map(|(exp, cols)| {
                        let m = export_key_digests(&exp, &cols, &probe_phased, &probe_blocks, &atoms).unwrap_or_default();
                        ((exp, cols), Arc::new(m))
                    })
                    .collect()
            })
        } else {
            unique_keys
                .into_iter()
                .map(|(exp, cols)| {
                    let m = export_key_digests(&exp, &cols, &probe_phased, &probe_blocks, &atoms).unwrap_or_default();
                    ((exp, cols), Arc::new(m))
                })
                .collect()
        };

        // Transfer only needed probe buffers into `Arc<CompactI64s>` (dropping any reused probes immediately).
        let mut probe_bufs: FxHashMap<String, Arc<CompactI64s>> = FxHashMap::default();
        for &(idx, _) in &to_rewrite {
            let name = &probe_specs[idx].probe;
            if !probe_bufs.contains_key(name)
                && let Some((_, buf)) = collector.probes.remove(name)
            {
                probe_bufs.insert(name.clone(), Arc::new(buf));
            }
        }
        collector.probes.clear();
        let probe_work: Vec<(usize, bool, Option<Arc<CompactI64s>>)> = to_rewrite
            .into_iter()
            .map(|(idx, export_unchanged)| {
                let buf = probe_bufs.get(&probe_specs[idx].probe).cloned();
                (idx, export_unchanged, buf)
            })
            .collect();
        drop(probe_bufs);

        let build_probe_layer = |(idx, export_unchanged, new_buf): (usize, bool, Option<Arc<CompactI64s>>)| -> Result<(usize, LoadedProbeLayer), String> {
            let spec = &probe_specs[idx];
            let klen = spec.cols.len();
            let key_doc_arity = klen + 1;
            let full_arity = klen + 2;
            let prior_p = prior.as_ref().and_then(|p| {
                p.probes
                    .iter()
                    .find(|lp| lp.meta.probe == spec.probe && lp.meta.export == spec.export && lp.meta.key_cols == spec.cols && lp.meta.is_twin == spec.is_twin)
            });
            let new_flat_vec = match new_buf {
                Some(arc) => match Arc::try_unwrap(arc) {
                    Ok(owned) => owned.into_vec(),
                    Err(shared) => shared.to_vec(),
                },
                None => Vec::new(),
            };
            let new_flat = new_flat_vec.as_slice();
            let key_digests = digest_maps.get(&(spec.export.clone(), spec.cols.clone())).map(Arc::as_ref);
            let new_sorted = sort_dedup_flat(new_flat, key_doc_arity);
            let merged = merge_sorted_probe_rows(
                prior_p.map(|pp| &pp.block),
                klen,
                export_unchanged,
                key_digests,
                &replaced_or_removed,
                new_flat,
                &new_sorted,
            );
            drop(new_sorted);
            drop(new_flat_vec);
            let n_rows = merged.len() / full_arity;
            let file = format!("ml-{key_hex}-probe-{}.blk", name_hash8(&spec.probe));
            let mut shape = Shape::run(vec![ColType::I64; full_arity], (0..full_arity as u16).collect(), None);
            shape.placement = Placement::KeptFile;
            let probe_path = dir.as_ref().map(|d| d.join(&file));
            let lb = LayerBlock::write(probe_path.as_deref(), &shape, n_rows, true, false, &|r, c| merged[r * full_arity + c])?;
            let state_digest = lb.state_digest();
            Ok((
                idx,
                LoadedProbeLayer {
                    meta: ProbeLayerMeta {
                        probe: spec.probe.clone(),
                        export: spec.export.clone(),
                        key_cols: spec.cols.clone(),
                        is_twin: spec.is_twin,
                        file,
                        state_digest,
                    },
                    block: lb,
                },
            ))
        };

        let built_probes: Vec<Result<(usize, LoadedProbeLayer), String>> = if probe_work.len() >= 2 {
            use rayon::prelude::*;
            crate::code_rule_dsl::logic::profile::on_cores(|| {
                probe_work.into_par_iter().carried().map(build_probe_layer).collect()
            })
        } else {
            probe_work.into_iter().map(build_probe_layer).collect()
        };
        for item in built_probes {
            let (idx, layer) = item?;
            probe_layers[idx] = Some(layer);
        }
    }
    let probe_layers: Vec<LoadedProbeLayer> = probe_layers.into_iter().flatten().collect();

    if write_disk {
        let meta = StoredMeta {
            table_tag,
            settings_tag,
            memo_ids_digest,
            atoms_max,
            docs_file: docs_file.clone(),
            docs_digest: docs_lb.state_digest(),
            outputs: out_layers.iter().map(|o| o.meta.clone()).collect(),
            rows: row_layers.iter().map(|r| r.meta.clone()).collect(),
            memo_ids: memo_ids.clone(),
            probes: probe_layers.iter().map(|p| p.meta.clone()).collect(),
            exports: now_exports.clone(),
        };
        write_meta(store, &key, &meta);
    }

    Ok(Some(LoadedMemoLayer {
        key,
        table_tag,
        settings_tag,
        memo_ids_digest,
        in_memory: !write_disk,
        atoms_max,
        docs_file,
        docs: docs_lb,
        outputs: out_layers,
        rows: row_layers,
        memo_ids,
        probes: probe_layers,
        exports: now_exports,
        invalidated_docs: FxHashSet::default(),
        changed_exports: FxHashSet::default(),
        invalidation_note: String::new(),
    }))
}

/// Merges sorted probe rows from `prior` (`[k0.., doc_key, old_digest]`, width `klen + 2`) with sorted `new_flat`
/// (`[k0.., doc_key]`, width `klen + 1`), refreshing `key_rows_digest` from `key_digests` whenever `export_unchanged`
/// is false or the row is new.
fn merge_sorted_probe_rows(
    prior: Option<&LayerBlock>,
    klen: usize,
    export_unchanged: bool,
    key_digests: Option<&FxHashMap<Vec<i64>, i64>>,
    replaced: &FxHashSet<i64>,
    new_flat: &[i64],
    new_sorted: &[usize],
) -> Vec<i64> {
    let kd_arity = klen + 1;
    let full_arity = klen + 2;
    let prior_n = prior.map_or(0, LayerBlock::len);
    let mut out = Vec::with_capacity((prior_n + new_sorted.len()) * full_arity);
    let mut kbuf = vec![0i64; klen];
    let lookup_digest = |k: &[i64]| -> i64 {
        key_digests.and_then(|m| m.get(k).copied()).unwrap_or(0)
    };
    let push_new = |out: &mut Vec<i64>, row: &[i64], kbuf: &mut [i64]| {
        kbuf.copy_from_slice(&row[..klen]);
        out.extend_from_slice(row);
        out.push(lookup_digest(kbuf));
    };
    let Some(pb) = prior else {
        for &idx in new_sorted {
            let s = idx * kd_arity;
            push_new(&mut out, &new_flat[s..s + kd_arity], &mut kbuf);
        }
        return out;
    };
    let l = pb.layer();
    let mut pi = 0u32;
    let pn = l.n() as u32;
    let mut ni = 0usize;
    let nn = new_sorted.len();
    let push_prior = |out: &mut Vec<i64>, r: u32, kbuf: &mut [i64]| {
        for (c, slot) in kbuf.iter_mut().enumerate() {
            let v = l.get(r, c);
            *slot = v;
            out.push(v);
        }
        out.push(l.get(r, klen));
        if export_unchanged {
            out.push(l.get(r, klen + 1));
        } else {
            out.push(lookup_digest(kbuf));
        }
    };
    while pi < pn || ni < nn {
        while pi < pn && replaced.contains(&l.get(pi, klen)) {
            pi += 1;
        }
        match (pi < pn, ni < nn) {
            (true, true) => {
                let ns = new_sorted[ni] * kd_arity;
                let nrow = &new_flat[ns..ns + kd_arity];
                let mut ord = std::cmp::Ordering::Equal;
                for (c, &nv) in nrow.iter().enumerate() {
                    ord = l.get(pi, c).cmp(&nv);
                    if ord != std::cmp::Ordering::Equal {
                        break;
                    }
                }
                match ord {
                    std::cmp::Ordering::Less => {
                        push_prior(&mut out, pi, &mut kbuf);
                        pi += 1;
                    }
                    std::cmp::Ordering::Greater => {
                        push_new(&mut out, nrow, &mut kbuf);
                        ni += 1;
                    }
                    std::cmp::Ordering::Equal => {
                        push_new(&mut out, nrow, &mut kbuf);
                        pi += 1;
                        ni += 1;
                    }
                }
            }
            (true, false) => {
                push_prior(&mut out, pi, &mut kbuf);
                pi += 1;
            }
            (false, true) => {
                let ns = new_sorted[ni] * kd_arity;
                push_new(&mut out, &new_flat[ns..ns + kd_arity], &mut kbuf);
                ni += 1;
            }
            (false, false) => break,
        }
    }
    out
}

/// Sorts and deduplicates row indices into `flat` (width `arity`) in lexicographic column order.
fn sort_dedup_flat(flat: &[i64], arity: usize) -> Vec<usize> {
    if arity == 0 || flat.is_empty() {
        return Vec::new();
    }
    let n = flat.len() / arity;
    let mut idx: Vec<usize> = (0..n).collect();
    idx.sort_unstable_by(|&a, &b| flat[a * arity..(a + 1) * arity].cmp(&flat[b * arity..(b + 1) * arity]));
    idx.dedup_by(|a, b| flat[*a * arity..(*a + 1) * arity] == flat[*b * arity..(*b + 1) * arity]);
    idx
}

/// Checks in O(k log N) whether `new_flat[new_sorted]` has identical rows to `prior` for every `doc_key` in
/// `replaced_or_removed` (and introduces no rows for other `doc_key`s).
fn out_rows_unchanged(
    prior: &StripeLayers<'_>,
    replaced_or_removed: &FxHashSet<i64>,
    new_flat: &[i64],
    new_sorted: &[usize],
    arity: usize,
) -> bool {
    // Every new row must belong to a `doc_key` in `replaced_or_removed`.
    if new_sorted.iter().any(|&i| !replaced_or_removed.contains(&new_flat[i * arity])) {
        return false;
    }
    for &dk in replaced_or_removed {
        let Some(pr) = prior.prefix_range(dk) else {
            return false;
        };
        let lo = new_sorted.partition_point(|&i| new_flat[i * arity] < dk);
        let hi = lo + new_sorted[lo..].partition_point(|&i| new_flat[i * arity] == dk);
        if pr.len() != hi - lo {
            return false;
        }
        for (offset, &ni) in new_sorted[lo..hi].iter().enumerate() {
            let r = pr.start + offset as u32;
            let row = &new_flat[ni * arity..(ni + 1) * arity];
            for (c, &v) in row.iter().enumerate() {
                if prior.cell(r, c) != v {
                    return false;
                }
            }
        }
    }
    true
}

/// O(N) sorted, deduplicated two-pointer merge of already-sorted `prior` (skipping rows whose `skip_col` is in
/// `skip_keys`) with already-sorted `new_flat[new_sorted]`.
fn merge_sorted_rows(
    prior: Option<&StripeLayers<'_>>,
    skip_col: usize,
    skip_keys: &FxHashSet<i64>,
    new_flat: &[i64],
    new_sorted: &[usize],
    arity: usize,
) -> Vec<i64> {
    let prior_n = prior.map_or(0, StripeLayers::n);
    let mut out = Vec::with_capacity((prior_n + new_sorted.len()) * arity);
    let Some(l) = prior else {
        for &ni in new_sorted {
            out.extend_from_slice(&new_flat[ni * arity..(ni + 1) * arity]);
        }
        return out;
    };
    let pn = l.n() as u32;
    let mut pi = 0u32;
    let mut ni = 0usize;
    let advance_prior = |pi: &mut u32| {
        while *pi < pn && skip_keys.contains(&l.cell(*pi, skip_col)) {
            *pi += 1;
        }
    };
    advance_prior(&mut pi);
    while pi < pn && ni < new_sorted.len() {
        let n_row = &new_flat[new_sorted[ni] * arity..(new_sorted[ni] + 1) * arity];
        let mut ord = std::cmp::Ordering::Equal;
        for (c, &nv) in n_row.iter().enumerate() {
            ord = l.cell(pi, c).cmp(&nv);
            if ord != std::cmp::Ordering::Equal {
                break;
            }
        }
        match ord {
            std::cmp::Ordering::Less => {
                for c in 0..arity {
                    out.push(l.cell(pi, c));
                }
                pi += 1;
                advance_prior(&mut pi);
            }
            std::cmp::Ordering::Greater => {
                out.extend_from_slice(n_row);
                ni += 1;
            }
            std::cmp::Ordering::Equal => {
                out.extend_from_slice(n_row);
                pi += 1;
                advance_prior(&mut pi);
                ni += 1;
            }
        }
    }
    while pi < pn {
        for c in 0..arity {
            out.push(l.cell(pi, c));
        }
        pi += 1;
        advance_prior(&mut pi);
    }
    while ni < new_sorted.len() {
        let n_row = &new_flat[new_sorted[ni] * arity..(new_sorted[ni] + 1) * arity];
        out.extend_from_slice(n_row);
        ni += 1;
    }
    out
}

struct PendingState {
    next_seq: u64,
    running: std::collections::BTreeSet<u64>,
    handles: Vec<(u64, std::thread::JoinHandle<()>)>,
}

/// Tracks in-flight background `CorpusMemoLayer` writes so concurrent `wait` callers never return early after another
/// caller takes a handle to join.
struct PendingWrites {
    state: Mutex<PendingState>,
    done: std::sync::Condvar,
}

impl PendingWrites {
    const fn new() -> Self {
        Self {
            state: Mutex::new(PendingState {
                next_seq: 0,
                running: std::collections::BTreeSet::new(),
                handles: Vec::new(),
            }),
            done: std::sync::Condvar::new(),
        }
    }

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

struct PendingWriteGuard(u64);

impl Drop for PendingWriteGuard {
    fn drop(&mut self) {
        PENDING_WRITES.finish(self.0);
    }
}

static PENDING_WRITES: std::sync::LazyLock<PendingWrites> = std::sync::LazyLock::new(PendingWrites::new);

/// Persists an updated `CorpusMemoLayer` snapshot on a background thread (always joined by [`wait_pending`] before
/// the store drains write-back).
pub fn persist_async(store: Arc<ContentStore>, args: PersistArgs) {
    let carry = crate::code_rule_dsl::logic::profile::carry();
    let seq = PENDING_WRITES.begin();
    let builder = std::thread::Builder::new().name("rerail-memo-layer".into());
    match builder.spawn(move || {
        // Declared first so it drops last, notifying waiters only after `persist_snapshot` and `Arc<ContentStore>` finish.
        let _finish = PendingWriteGuard(seq);
        crate::code_rule_dsl::logic::profile::engine_thread();
        // Persistence runs behind the run (decision 0104) while `carry` still carries the parent wave's `Stage`.
        crate::code_rule_dsl::logic::profile::behind_the_run();
        let _in = carry.enter("memo_layer::persist_async");
        // Bind moved captures after `_in` so `Arc<ContentStore>` drops inside the carried run (decision 0442).
        let (store, args) = (store, args);
        // Bind an independent write-back wave scope (dropped before `store` and `_finish`) so `write_meta` is always
        // sealed even if the spawning phase's `Waves` guard already dropped before this background thread ran.
        let _waves = crate::content_store::write_back::run_waves();
        if let Err(e) = persist_snapshot(&store, args) {
            eprintln!("rerail: memo layer async persist failed: {e}");
        }
    }) {
        Ok(handle) => PENDING_WRITES.push(seq, handle),
        Err(_) => PENDING_WRITES.finish(seq),
    }
}

/// Waits for all background `CorpusMemoLayer` writes started before this call so every `.blk` file and metadata write
/// is queued before store drain, even when another thread is concurrently calling `wait_pending`.
pub fn wait_pending() {
    PENDING_WRITES.wait();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code_rule_dsl::logic::plan::corpus::memo::Strata;

    fn make_store() -> (tempfile::TempDir, Arc<ContentStore>) {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = Arc::new(ContentStore::open(&dir.path().join("store.db")).expect("open store"));
        (dir, store)
    }

    fn make_block_layer(store: &ContentStore, rows: &[(&str, &str, i64)], delta_rows: Option<(Vector<i64>, Vector<i64>)>) -> BlockExport {
        let mut texts = Vec::new();
        for (a, b, _) in rows {
            texts.push(*a);
            texts.push(*b);
        }
        let ids = store.intern_atoms(&texts).expect("intern");
        let mut flat: Vec<[i64; 3]> = Vec::with_capacity(rows.len());
        for (i, (_, _, line)) in rows.iter().enumerate() {
            flat.push([i64::from(ids[i * 2]), i64::from(ids[i * 2 + 1]), *line]);
        }
        let shape = Shape::run(vec![ColType::I64; 3], vec![0, 1, 2], None);
        let lb = LayerBlock::write(None, &shape, flat.len(), false, false, &|r, c| flat[r][c]).expect("layer");
        BlockExport::from_layer(lb, vec![Domain::Name, Domain::Name, Domain::Int], delta_rows.is_none(), None).with_delta_rows(delta_rows)
    }

    #[test]
    fn memo_layer_roundtrip_delta_invalidation_and_atoms_guard() {
        let (_dir, store) = make_store();
        let key = layer_key("/repo", &[7u8; 32], Some("main"));
        let table_tag = [11u8; 32];
        let s_tag = settings_tag(None);
        let ids_dig = [22u8; 32];
        let memo_ids = BTreeMap::from([("finding".to_owned(), [33u8; 32]), ("exported_sym".to_owned(), [44u8; 32])]);

        // Build initial stage export `py_names__reads_at(mod, name, line)` with 2 keys.
        let exp1 = make_block_layer(&store, &[("pkg.a", "foo", 10), ("pkg.b", "bar", 20)], None);
        let mut blocks1 = BlockFacts::new();
        blocks1.insert("py_names__reads_at".to_owned(), exp1);

        let strata = Strata {
            by_rel: BTreeMap::from([("finding".to_owned(), ([0u8; 32], Arc::from(["py_names__reads_at".to_owned()])))]),
        };
        let probes = vec![("rr_probe_reads".to_owned(), "py_names__reads_at".to_owned(), vec![0, 1])];
        let sd1 = StageDigests::of_with_blocks(
            &BTreeMap::new(),
            &blocks1,
            Some(&store.atoms_handle()),
            &probes,
            &BTreeSet::new(),
            &strata,
            &|p| p == "rr_probe_reads",
            &BTreeSet::new(),
            &|_| None,
        );

        // Build 2 file entries: doc 1 probes ("pkg.a", "foo"), doc 2 probes ("pkg.b", "bar"), each emitting 1 finding + 1 export row.
        let mut entry1 = Entry { key: 1, nodes: 100, ..Default::default() };
        entry1.rows.insert(OWN_DOCS.to_owned(), (1, rerail_blocks::vector![1]));
        entry1.rows.insert("exported_sym".to_owned(), (2, rerail_blocks::vector![1, 42]));
        let mut p1 = Rows::new(vec![col::NODE, col::TEXT, col::TEXT]);
        p1.push(&[Cell::Int(1 << 32), Cell::Text("pkg.a"), Cell::Text("foo")]);
        entry1.outputs.insert("rr_probe_reads".to_owned(), (rerail_blocks::vector![0], p1));
        let mut f1 = Rows::new(vec![col::NODE, col::TEXT, col::INT]);
        f1.push(&[Cell::Int((1 << 32) | 5), Cell::Text("msg-a"), Cell::Int(10)]);
        entry1.outputs.insert("finding".to_owned(), (rerail_blocks::vector![0], f1));

        let mut entry2 = Entry { key: 2, nodes: 200, ..Default::default() };
        entry2.rows.insert(OWN_DOCS.to_owned(), (1, rerail_blocks::vector![1]));
        entry2.rows.insert("exported_sym".to_owned(), (2, rerail_blocks::vector![2, 99]));
        let mut p2 = Rows::new(vec![col::NODE, col::TEXT, col::TEXT]);
        p2.push(&[Cell::Int(2 << 32), Cell::Text("pkg.b"), Cell::Text("bar")]);
        entry2.outputs.insert("rr_probe_reads".to_owned(), (rerail_blocks::vector![0], p2));
        let mut f2 = Rows::new(vec![col::NODE, col::TEXT, col::INT]);
        f2.push(&[Cell::Int((2 << 32) | 9), Cell::Text("msg-b"), Cell::Int(20)]);
        entry2.outputs.insert("finding".to_owned(), (rerail_blocks::vector![0], f2));

        let mut collector = MemoLayerCollector::default();
        collector.record_entry(&store, 1, Content::Stored(SourceId(101)), None, "a.py", None, 11, &entry1, sd1.probe_specs(), &|r| r.starts_with("rr_probe_"), None);
        collector.record_entry(&store, 2, Content::Stored(SourceId(102)), None, "b.py", None, 22, &entry2, sd1.probe_specs(), &|r| r.starts_with("rr_probe_"), None);

        let now_exports = current_export_metas(&BTreeMap::new(), &blocks1, &sd1, &store.atoms_handle()).expect("export metas");
        let wrote = persist_snapshot(
            &store,
            PersistArgs {
                key,
                table_tag,
                settings_tag: s_tag,
                memo_ids_digest: ids_dig,
                memo_ids: memo_ids.clone(),
                prior: None,
                live_doc_keys: [1, 2].into_iter().collect(),
                collector,
                chunk_collectors: Vec::new(),
                probe_specs: sd1.probe_specs().to_vec(),
                now_exports,
                probe_phased: BTreeMap::new(),
                probe_blocks: blocks1.clone(),
            },
        )
        .expect("persist");
        assert!(wrote);
        store.written().expect("drain");

        // 1. Zero-delta reopen: both docs hit and output decodes cleanly!
        let loaded = LoadedMemoLayer::open_and_invalidate(&store, key, &table_tag, &ids_dig, &BTreeMap::new(), &blocks1, &sd1)
            .expect("zero-delta open");
        assert!(loaded.invalidated_docs.is_empty());
        let p_atoms = store.intern_atoms(&["a.py", "b.py"]).expect("atoms");
        assert_eq!(loaded.check_doc(1, Content::Stored(SourceId(101)), None, i64::from(p_atoms[0]), 11), Some((100, 1)));
        assert_eq!(loaded.check_doc(1, Content::Stored(SourceId(101)), None, i64::from(p_atoms[0]), 99), None, "own_settings mismatch must miss");
        assert_eq!(loaded.check_doc(2, Content::Stored(SourceId(102)), None, i64::from(p_atoms[1]), 22), Some((200, 1)));
        let outs = loaded.collect_outputs(&[1, 2].into_iter().collect(), &store.atoms_handle()).expect("outputs");
        let (nc, rows) = &outs["finding"];
        assert_eq!(nc.as_slice(), &[0]);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows.cell(0, 1), Cell::Text("msg-a"));
        assert_eq!(rows.cell(1, 1), Cell::Text("msg-b"));

        // 2. Non-zero maintained delta on ("pkg.a", "foo", 10) -> ("pkg.a", "foo", 11):
        // ONLY doc 1 is invalidated; doc 2 STILL hits!
        let a_ids = store.intern_atoms(&["pkg.a", "foo"]).expect("a_ids");
        let gone = rerail_blocks::vector![i64::from(a_ids[0]), i64::from(a_ids[1]), 10];
        let added = rerail_blocks::vector![i64::from(a_ids[0]), i64::from(a_ids[1]), 11];
        let exp2 = make_block_layer(&store, &[("pkg.a", "foo", 11), ("pkg.b", "bar", 20)], Some((gone, added)));
        let mut blocks2 = BlockFacts::new();
        blocks2.insert("py_names__reads_at".to_owned(), exp2);
        let sd2 = StageDigests::of_with_blocks(
            &BTreeMap::new(),
            &blocks2,
            Some(&store.atoms_handle()),
            &probes,
            &BTreeSet::new(),
            &strata,
            &|p| p == "rr_probe_reads",
            &BTreeSet::new(),
            &|_| None,
        );
        let loaded2 = LoadedMemoLayer::open_and_invalidate(&store, key, &table_tag, &ids_dig, &BTreeMap::new(), &blocks2, &sd2)
            .expect("delta open");
        assert!(loaded2.invalidated_docs.contains(&1), "doc 1 probed changed key");
        assert!(!loaded2.invalidated_docs.contains(&2), "doc 2 must remain valid");
        assert_eq!(loaded2.check_doc(1, Content::Stored(SourceId(101)), None, i64::from(p_atoms[0]), 11), None);
        assert_eq!(loaded2.check_doc(2, Content::Stored(SourceId(102)), None, i64::from(p_atoms[1]), 22), Some((200, 1)));

        // 3. Bad algebraic delta proof (wrong gone row) -> falls back to exact `key_rows_digest` comparison:
        // ONLY doc 1 (`pkg.a`/`foo`, whose row changed 10 -> 11) is invalidated; doc 2 (`pkg.b`/`bar`, unchanged) still hits!
        let bad_gone = rerail_blocks::vector![i64::from(a_ids[0]), i64::from(a_ids[1]), 999];
        let bad_added = rerail_blocks::vector![i64::from(a_ids[0]), i64::from(a_ids[1]), 11];
        let exp_bad = make_block_layer(&store, &[("pkg.a", "foo", 11), ("pkg.b", "bar", 20)], Some((bad_gone, bad_added)));
        let mut blocks_bad = BlockFacts::new();
        blocks_bad.insert("py_names__reads_at".to_owned(), exp_bad);
        let loaded_bad = LoadedMemoLayer::open_and_invalidate(&store, key, &table_tag, &ids_dig, &BTreeMap::new(), &blocks_bad, &sd2)
            .expect("bad delta falls back to exact key_rows_digest comparison");
        assert!(loaded_bad.invalidated_docs.contains(&1), "changed key must be invalidated");
        assert!(!loaded_bad.invalidated_docs.contains(&2), "unchanged key must remain valid");
        assert_eq!(loaded_bad.check_doc(1, Content::Stored(SourceId(101)), None, i64::from(p_atoms[0]), 11), None);
        assert_eq!(loaded_bad.check_doc(2, Content::Stored(SourceId(102)), None, i64::from(p_atoms[1]), 22), Some((200, 1)));

        // 4. Table tag mismatch -> clean None fallback.
        assert!(LoadedMemoLayer::open_and_invalidate(&store, key, &[99u8; 32], &ids_dig, &BTreeMap::new(), &blocks1, &sd1).is_none());

        // 5. Lazy StageDigests: direct atom-space scan (calls 1..=16) produces bit-for-bit identical identities to
        // materialized FxHashMap index (calls 17..=20).
        let base_ids = BTreeMap::from([("finding".to_owned(), [33u8; 32])]);
        let first_id = sd1.identities(&base_ids, &entry1);
        for _ in 0..20 {
            assert_eq!(sd1.identities(&base_ids, &entry1), first_id);
        }

        // 6. Content edit on doc 1 that preserves its probe set + findings: `probe-*.blk` and `out-*.blk` are reused
        // with ZERO disk writes (verified via file mtime / inode preservation) while `docs.blk` updates content!
        let probe_path = layers_dir(&store).join(&loaded.probes[0].meta.file);
        let out_path = layers_dir(&store).join(&loaded.outputs[0].meta.file);
        #[cfg(unix)]
        let (probe_ino_before, out_ino_before) = {
            use std::os::unix::fs::MetadataExt as _;
            (
                std::fs::metadata(&probe_path).expect("probe meta").ino(),
                std::fs::metadata(&out_path).expect("out meta").ino(),
            )
        };
        let mut collector_body = MemoLayerCollector::default();
        collector_body.record_entry(&store, 1, Content::Stored(SourceId(999)), None, "a.py", None, 11, &entry1, sd1.probe_specs(), &|r| r.starts_with("rr_probe_"), None);
        let now_exports_body = current_export_metas(&BTreeMap::new(), &blocks1, &sd1, &store.atoms_handle()).expect("export metas");
        let wrote_body = persist_snapshot(
            &store,
            PersistArgs {
                key,
                table_tag,
                settings_tag: s_tag,
                memo_ids_digest: ids_dig,
                memo_ids: memo_ids.clone(),
                prior: Some(loaded),
                live_doc_keys: [1, 2].into_iter().collect(),
                collector: collector_body,
                chunk_collectors: Vec::new(),
                probe_specs: sd1.probe_specs().to_vec(),
                now_exports: now_exports_body,
                probe_phased: BTreeMap::new(),
                probe_blocks: blocks1.clone(),
            },
        )
        .expect("persist body edit");
        assert!(wrote_body);
        store.written().expect("drain");
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt as _;
            assert_eq!(
                std::fs::metadata(&probe_path).expect("probe meta after").ino(),
                probe_ino_before,
                "probe-*.blk must be reused with zero disk write when probes_digest is unchanged"
            );
            assert_eq!(
                std::fs::metadata(&out_path).expect("out meta after").ino(),
                out_ino_before,
                "out-*.blk must be reused with zero disk write when doc output rows are unchanged"
            );
        }
        let loaded_body = LoadedMemoLayer::open_and_invalidate(&store, key, &table_tag, &ids_dig, &BTreeMap::new(), &blocks1, &sd1)
            .expect("reopen after body edit");
        assert_eq!(loaded_body.check_doc(1, Content::Stored(SourceId(999)), None, i64::from(p_atoms[0]), 11), Some((100, 1)));
        assert_eq!(loaded_body.check_doc(2, Content::Stored(SourceId(102)), None, i64::from(p_atoms[1]), 22), Some((200, 1)));
        // 7. Export row fallback (`export_rows_for_doc`) and partial-hit replay (`open_partial` + `partial_entry`).
        let exp_rows = loaded_body.export_rows_for_doc(1, &["exported_sym".to_owned()].into_iter().collect());
        assert_eq!(exp_rows.len(), 1);
        assert_eq!(exp_rows[0].2.as_slice(), &[1, 42]);
        let edited_ids = BTreeMap::from([("finding".to_owned(), [99u8; 32]), ("exported_sym".to_owned(), [44u8; 32])]);
        let partial_layer = LoadedMemoLayer::open_partial(&store, key, &s_tag, &BTreeMap::new(), &blocks1, &sd1)
            .expect("open partial");
        let pe = partial_layer
            .partial_entry(2, Content::Stored(SourceId(102)), None, i64::from(p_atoms[1]), 22, &edited_ids, &edited_ids, &BTreeSet::new(), &|r| r.starts_with("rr_probe_"), &sd1, &store.atoms_handle())
            .expect("partial entry for doc 2");
        assert_eq!(pe.rows.get("exported_sym").map(|(w, v)| (*w, v.as_slice())), Some((2, &[2, 99][..])));
        assert!(!pe.outputs.contains_key("finding"), "edited relation must not be replayed");
        // OwnFile settings mismatch selectively invalidates only OwnFile-scoped relations.
        let own_rels = ["finding".to_owned()].into_iter().collect();
        let pe_own = partial_layer
            .partial_entry(2, Content::Stored(SourceId(102)), None, i64::from(p_atoms[1]), 777, &memo_ids, &memo_ids, &own_rels, &|r| r.starts_with("rr_probe_"), &sd1, &store.atoms_handle())
            .expect("partial entry on OwnFile mismatch");
        assert!(pe_own.rows.contains_key("exported_sym"), "non-OwnFile relation must be reused");
        assert!(!pe_own.outputs.contains_key("finding"), "OwnFile relation must be invalidated");
    }

    #[test]
    fn memo_layer_wide_relations_exceeding_max_cols_roundtrip_and_merge() {
        let (_dir, store) = make_store();
        let key = layer_key("/repo", &[17u8; 32], Some("main"));
        let table_tag = [19u8; 32];
        let s_tag = settings_tag(None);
        let memo_ids = BTreeMap::from([("wide_diag".to_owned(), [23u8; 32]), ("wide_row".to_owned(), [29u8; 32])]);
        let ids_dig = memo_ids_digest(&memo_ids);
        let p_atoms = store.intern_atoms(&["a.py", "b.py"]).expect("paths");
        let empty_sd = StageDigests::default();

        // 20-column output relation (exceeds `MAX_COLS = 16` -> 2 horizontal stripes) and 18-column row relation.
        let mut out_types = vec![col::INT; 20];
        out_types[0] = col::TEXT;
        out_types[15] = col::TEXT;
        out_types[19] = col::TEXT;

        let make_entry = |doc_key: i64, tag: &str, base: i64| -> Entry {
            let mut e = Entry { key: doc_key, nodes: 50, ..Default::default() };
            e.rows.insert(OWN_DOCS.to_owned(), (1, rerail_blocks::vector![1]));
            let mut row_vals = Vector::new();
            for c in 0..18 {
                row_vals.push(base + c);
            }
            e.rows.insert("wide_row".to_owned(), (18, row_vals));
            let mut rows = Rows::new(out_types.clone());
            let s0 = format!("{tag}_head");
            let s15 = format!("{tag}_mid");
            let s19 = format!("{tag}_tail");
            let mut cells = Vec::with_capacity(20);
            for c in 0..20 {
                match c {
                    0 => cells.push(Cell::Text(&s0)),
                    15 => cells.push(Cell::Text(&s15)),
                    19 => cells.push(Cell::Text(&s19)),
                    _ => cells.push(Cell::Int(base + c as i64)),
                }
            }
            rows.push(&cells);
            e.outputs.insert("wide_diag".to_owned(), (Vector::new(), rows));
            e
        };

        let mut col1 = MemoLayerCollector::default();
        col1.record_entry(&store, 1, Content::Stored(SourceId(1)), None, "a.py", Some(p_atoms[0]), 0, &make_entry(1, "d1", 100), &[], &|_| false, None);
        col1.record_entry(&store, 2, Content::Stored(SourceId(2)), None, "b.py", Some(p_atoms[1]), 0, &make_entry(2, "d2", 200), &[], &|_| false, None);
        assert!(persist_snapshot(
            &store,
            PersistArgs {
                key,
                table_tag,
                settings_tag: s_tag,
                memo_ids_digest: ids_dig,
                memo_ids: memo_ids.clone(),
                prior: None,
                live_doc_keys: [1, 2].into_iter().collect(),
                collector: col1,
                chunk_collectors: Vec::new(),
                probe_specs: Vec::new(),
                now_exports: Vec::new(),
                probe_phased: BTreeMap::new(),
                probe_blocks: BTreeMap::new(),
            },
        )
        .expect("persist wide snapshot"));
        store.written().expect("drain");

        let loaded = LoadedMemoLayer::open_and_invalidate(&store, key, &table_tag, &ids_dig, &BTreeMap::new(), &BTreeMap::new(), &empty_sd)
            .expect("open wide layer");
        assert_eq!(loaded.outputs.len(), 1);
        assert_eq!(loaded.outputs[0].extra_blocks.len(), 1, "20-col output must split into 2 stripes");
        assert_eq!(loaded.rows.len(), 1);
        assert_eq!(loaded.rows[0].extra_blocks.len(), 1, "18-col row must split into 2 stripes");

        let hit_keys: FxHashSet<i64> = [1, 2].into_iter().collect();
        let decoded = loaded.collect_outputs(&hit_keys, &store.atoms_handle()).expect("collect wide outputs");
        let (_, d_rows) = decoded.get("wide_diag").expect("wide_diag decoded");
        assert_eq!(d_rows.len(), 2);
        assert_eq!(d_rows.cell(0, 0), Cell::Text("d1_head"));
        assert_eq!(d_rows.cell(0, 15), Cell::Text("d1_mid"));
        assert_eq!(d_rows.cell(0, 19), Cell::Text("d1_tail"));
        assert_eq!(d_rows.cell(1, 14), Cell::Int(214));
        assert_eq!(d_rows.cell(1, 19), Cell::Text("d2_tail"));

        let exp_cols = loaded.collect_export_columns(&hit_keys, &["wide_row".to_owned()].into_iter().collect());
        assert_eq!(exp_cols.len(), 1);
        assert_eq!(exp_cols[0].1, 18);
        assert_eq!(exp_cols[0].2[17].as_ref().unwrap().as_slice(), &[117, 217]);

        // Incremental merge updating doc 1 while preserving doc 2 across stripes.
        let mut col2 = MemoLayerCollector::default();
        col2.record_entry(&store, 1, Content::Stored(SourceId(11)), None, "a.py", Some(p_atoms[0]), 0, &make_entry(1, "d1_new", 300), &[], &|_| false, None);
        assert!(persist_snapshot(
            &store,
            PersistArgs {
                key,
                table_tag,
                settings_tag: s_tag,
                memo_ids_digest: ids_dig,
                memo_ids: memo_ids.clone(),
                prior: Some(loaded),
                live_doc_keys: [1, 2].into_iter().collect(),
                collector: col2,
                chunk_collectors: Vec::new(),
                probe_specs: Vec::new(),
                now_exports: Vec::new(),
                probe_phased: BTreeMap::new(),
                probe_blocks: BTreeMap::new(),
            },
        )
        .expect("persist wide update"));
        store.written().expect("drain");

        let reopened = LoadedMemoLayer::open_and_invalidate(&store, key, &table_tag, &ids_dig, &BTreeMap::new(), &BTreeMap::new(), &empty_sd)
            .expect("reopen wide layer after merge");
        let full1 = reopened.full_entry_for_doc(1, i64::from(p_atoms[0]), &store.atoms_handle()).expect("full doc 1");
        let (_, r1) = full1.outputs.get("wide_diag").expect("wide_diag doc 1");
        assert_eq!(r1.cell(0, 0), Cell::Text("d1_new_head"));
        assert_eq!(r1.cell(0, 19), Cell::Text("d1_new_tail"));
        let full2 = reopened.full_entry_for_doc(2, i64::from(p_atoms[1]), &store.atoms_handle()).expect("full doc 2");
        let (_, r2) = full2.outputs.get("wide_diag").expect("wide_diag doc 2");
        assert_eq!(r2.cell(0, 0), Cell::Text("d2_head"));
        assert_eq!(r2.cell(0, 19), Cell::Text("d2_tail"));
    }

    #[test]
    fn block_rows_digest_matches_rel_rows_digest() {
        let (_dir, store) = make_store();
        let blk = make_block_layer(&store, &[("m_b", "sym_2", 20), ("m_a", "sym_1", 10)], None);
        let atoms = store.atoms_handle();
        let vals = blk.to_values(&atoms);
        assert_eq!(memo::block_rows_digest(&blk, &atoms), memo::rel_rows_digest(&vals));
    }

    #[test]
    fn compact_collector_compresses_dedups_probes_and_merges_roundtrip() {
        let (_dir, store) = make_store();
        let exp = make_block_layer(&store, &[("pkg.a", "foo", 10), ("pkg.b", "bar", 20)], None);
        let mut blocks = BlockFacts::new();
        blocks.insert("py_names__reads_at".to_owned(), exp);
        let strata = Strata {
            by_rel: BTreeMap::from([("finding".to_owned(), ([0u8; 32], Arc::from(["py_names__reads_at".to_owned()])))]),
        };
        let probes = vec![("rr_probe_reads".to_owned(), "py_names__reads_at".to_owned(), vec![0, 1])];
        let sd = StageDigests::of_with_blocks(
            &BTreeMap::new(),
            &blocks,
            Some(&store.atoms_handle()),
            &probes,
            &BTreeSet::new(),
            &strata,
            &|p| p == "rr_probe_reads",
            &BTreeSet::new(),
            &|_| None,
        );

        let make_doc = |doc_key: i64, sym: &str| {
            let mut e = Entry { key: doc_key, nodes: 100, ..Default::default() };
            e.rows.insert(OWN_DOCS.to_owned(), (1, rerail_blocks::vector![1]));
            let mut exp_rows = Vector::new();
            for i in 0..400 {
                exp_rows.push(doc_key);
                exp_rows.push(i);
            }
            e.rows.insert("many_rows".to_owned(), (2, exp_rows));
            let mut p = Rows::new(vec![col::NODE, col::TEXT, col::TEXT]);
            // Emit 30 identical probe rows for the same doc to verify exact per-doc dedup.
            for _ in 0..30 {
                p.push(&[Cell::Int(doc_key << 32), Cell::Text("pkg.a"), Cell::Text(sym)]);
            }
            e.outputs.insert("rr_probe_reads".to_owned(), (rerail_blocks::vector![0], p));
            e
        };

        let mut c1 = MemoLayerCollector::default();
        c1.record_entry(&store, 1, Content::Stored(SourceId(1)), None, "a.py", None, 0, &make_doc(1, "foo"), sd.probe_specs(), &|r| r.starts_with("rr_probe_"), None);
        // Probe rows were deduplicated per doc (30 identical rows -> 1 row of arity 3).
        assert_eq!(c1.probes["rr_probe_reads"].1.len(), 3);
        c1.compact();
        assert!(!c1.rows["many_rows"].2.compressed.is_empty(), "large row buffer should compress");
        assert!(c1.rows["many_rows"].2.raw.is_empty());

        let mut c2 = MemoLayerCollector::default();
        c2.record_entry(&store, 2, Content::Stored(SourceId(2)), None, "b.py", None, 0, &make_doc(2, "bar"), sd.probe_specs(), &|r| r.starts_with("rr_probe_"), None);
        c2.compact();

        let mut merged = MemoLayerCollector::default();
        merged.merge_from(c1);
        merged.merge_from(c2);
        assert_eq!(merged.rows["many_rows"].2.compressed.len(), 2);
        assert_eq!(merged.rows["many_rows"].2.len(), 2 * 400 * 3);
        let flat = merged.rows.remove("many_rows").unwrap().2.into_vec();
        assert_eq!(flat.len(), 2 * 400 * 3);
        assert_eq!(&flat[0..3], &[1, 1, 0]);
        assert_eq!(&flat[400 * 3..400 * 3 + 3], &[2, 2, 0]);
        assert_eq!(merged.probes["rr_probe_reads"].1.len(), 6);
    }

    #[test]
    fn partial_entry_retains_source_gap() {
        let (_dir, store) = make_store();
        let key = layer_key("/repo", &[31u8; 32], Some("main"));
        let table_tag = [37u8; 32];
        let s_tag = settings_tag(None);
        let memo_ids = BTreeMap::from([("finding".to_owned(), [41u8; 32])]);
        let ids_dig = memo_ids_digest(&memo_ids);
        let p_atoms = store.intern_atoms(&["broken.js"]).expect("path atom");
        let empty_sd = StageDigests::default();

        let mut e = Entry { key: 1, nodes: 12, ..Default::default() };
        e.rows.insert(OWN_DOCS.to_owned(), (1, rerail_blocks::vector![1]));
        memo::put_source_gap(&mut e, "broken.js", "source-incomplete", "file did not parse: error regions cover 100%");
        let mut collector = MemoLayerCollector::default();
        collector.record_entry(&store, 1, Content::Stored(SourceId(1)), None, "broken.js", Some(p_atoms[0]), 0, &e, &[], &|_| false, None);

        let _ = store.written();
        assert!(persist_snapshot(
            &store,
            PersistArgs {
                key,
                table_tag,
                settings_tag: s_tag,
                memo_ids: memo_ids.clone(),
                memo_ids_digest: ids_dig,
                prior: None,
                live_doc_keys: [1].into_iter().collect(),
                collector,
                chunk_collectors: Vec::new(),
                probe_specs: Vec::new(),
                now_exports: Vec::new(),
                probe_phased: BTreeMap::new(),
                probe_blocks: BTreeMap::new(),
            },
        )
        .expect("persist layer"));
        store.written().expect("drain");

        let partial = LoadedMemoLayer::open_partial(&store, key, &s_tag, &BTreeMap::new(), &BTreeMap::new(), &empty_sd)
            .expect("open partial");
        let pe = partial
            .partial_entry(1, Content::Stored(SourceId(1)), None, i64::from(p_atoms[0]), 0, &memo_ids, &memo_ids, &BTreeSet::new(), &|_| false, &empty_sd, &store.atoms_handle())
            .expect("partial entry");
        assert_eq!(
            memo::source_gap(&pe),
            Some(("source-incomplete".to_owned(), "file did not parse: error regions cover 100%".to_owned())),
            "partial_entry must retain memo::SOURCE_GAP even though base_memo_ids only names policy relations"
        );
    }

    #[test]
    fn wait_pending_waits_when_another_waiter_took_the_handle() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let pending = Arc::new(PendingWrites::new());
        let gate = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
        let finished = Arc::new(AtomicBool::new(false));

        let seq = pending.begin();
        let worker_pending = Arc::clone(&pending);
        let worker_gate = Arc::clone(&gate);
        let worker_finished = Arc::clone(&finished);
        let handle = std::thread::spawn(move || {
            let (lock, cv) = &*worker_gate;
            let mut open = lock.lock().unwrap();
            while !*open {
                open = cv.wait(open).unwrap();
            }
            worker_finished.store(true, Ordering::Release);
            worker_pending.finish(seq);
        });
        pending.push(seq, handle);

        // Waiter 1 drains the JoinHandle and blocks in `join()`, leaving `handles` empty while `seq` is still running.
        let w1_pending = Arc::clone(&pending);
        let w1 = std::thread::spawn(move || w1_pending.wait());
        // Wait until Waiter 1 has taken the handle so Waiter 2 hits the empty-handles, still-running path.
        while !pending.state.lock().unwrap().handles.is_empty() {
            std::thread::yield_now();
        }

        // Waiter 2 must not return until the worker has actually finished.
        let w2_pending = Arc::clone(&pending);
        let w2_finished = Arc::clone(&finished);
        let w2 = std::thread::spawn(move || {
            w2_pending.wait();
            assert!(w2_finished.load(Ordering::Acquire), "wait returned before the in-flight write finished");
        });

        // Release the worker and confirm both waiters complete cleanly after `finished` is true.
        {
            let (lock, cv) = &*gate;
            *lock.lock().unwrap() = true;
            cv.notify_all();
        }
        w1.join().unwrap();
        w2.join().unwrap();
    }

    #[test]
    fn persist_async_seals_write_meta_after_parent_waves_drop() {
        let (_dir, store) = make_store();
        let key = layer_key("/repo", &[9u8; 32], Some("phase"));
        let table_tag = [12u8; 32];
        let s_tag = settings_tag(None);
        let ids_dig = [23u8; 32];

        for iter in 0u64..5 {
            let doc_key = (iter + 1) as i64;
            let mut entry = Entry { key: doc_key, nodes: 10 + iter, ..Default::default() };
            entry.rows.insert(OWN_DOCS.to_owned(), (1, rerail_blocks::vector![1]));
            let mut collector = MemoLayerCollector::default();
            collector.record_entry(
                &store,
                doc_key,
                Content::Stored(SourceId(200 + doc_key)),
                None,
                "a.py",
                None,
                0,
                &entry,
                &[],
                &|_| false,
                None,
            );
            let args = PersistArgs {
                key,
                table_tag,
                settings_tag: s_tag,
                memo_ids_digest: ids_dig,
                memo_ids: BTreeMap::new(),
                prior: None,
                live_doc_keys: [doc_key].into_iter().collect(),
                collector,
                chunk_collectors: Vec::new(),
                probe_specs: Vec::new(),
                now_exports: Vec::new(),
                probe_phased: BTreeMap::new(),
                probe_blocks: BlockFacts::new(),
            };
            {
                let _parent_waves = crate::content_store::write_back::run_waves();
                persist_async(Arc::clone(&store), args);
            }
            // Subsequent run opens under a distinct wave; `open_raw` must see the updated meta + `.blk` digest.
            let _next_waves = crate::content_store::write_back::run_waves();
            let loaded = LoadedMemoLayer::open_raw(&store, key)
                .expect("persist_async must seal write_meta even after its spawning wave guard drops");
            assert_eq!(loaded.docs.len(), 1);
            assert_eq!(loaded.docs.layer().get(0, 0), doc_key);
        }
    }
}
