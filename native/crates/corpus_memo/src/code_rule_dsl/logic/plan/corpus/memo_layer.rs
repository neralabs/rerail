//! Corpus-level persistent memo layer backed by canonical `blocks::layer::Layer` `.blk` files (Option A, decision 0736).
//!
//! Instead of reading and decoding ~30k per-file `RRIM` blobs on every small edit (`found_outputs_all` +
//! `projected_outputs_if_complete`), a memoised run keeps one corpus-level snapshot per `(root, memo_program, phase)`
//! composed of frozen `.blk` `Layer` files beside the store (`<store>.layers/`):
//! - `docs.blk`: sorted on col 0 (`doc_key`): `[doc_key, content_tag, w0, w1, w2, w3, nodes, own_docs, path_atom, probes_digest]`
//! - `out-<rel>.blk`: sorted on col 0 (`doc_key`): `[doc_key, c0, ...]` (for `width > 0`) or `[doc_key, count]` (for `width == 0`),
//!   with `col::TEXT` stored as store atom `i64`s and `col::PATH`/`col::NODE`/`col::INT` stored verbatim
//! - `probe-<probe>.blk`: sorted on `(k0, ..., k_{m-1}, doc_key)` so `Layer::prefix_range` finds every `doc_key`
//!   affected by a stage export delta in O(log N)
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
use super::own::OWN_DOCS;
use crate::code_rule_dsl::facts::layer_source::LayerBlock;
use crate::code_rule_dsl::logic::front::Value;
use crate::code_rule_dsl::logic::plan::kept_entry::Entries;
use crate::code_rule_dsl::logic::plan::lower::Domain;
use crate::code_rule_dsl::logic::plan::output::{self, Cell, Rows, col};
use crate::code_rule_dsl::logic::program_facts::Facts;
use crate::content_store::atoms::Atoms;
use crate::content_store::{ContentStore, HashKey, SourceId};
use rerail_blocks::layer::{ColType, Placement, Shape};
use rerail_blocks::vector::Vector;
use rustc_hash::{FxHashMap, FxHashSet};
use sha2::{Digest as _, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const ENTRIES: Entries = Entries::new("rerail.memo_layer");
const SCHEMA_VERSION: &str = "v2";
const DOCS_COLS: usize = 10;

/// Metadata relations stored via `kept_entry::Entries` (tiny summary tables pointing at `.blk` files).
const META: &str = "ml_meta";
const OUT: &str = "ml_out";
const PROBE: &str = "ml_probe";
const EXPORT: &str = "ml_export";

const CONTENT_STORED: i64 = 1;
const CONTENT_UNSTORED: i64 = 2;

/// Directory holding frozen `blocks::layer::Layer` `.blk` files beside `store` (mode `0700`, decision 0574).
pub fn layers_dir(store: &ContentStore) -> PathBuf {
    let db = store.database_path();
    let stem = db.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "store".to_owned());
    db.with_file_name(format!("{stem}.layers"))
}

/// Partition key for one `(canonical_root, memo_program, phase)` corpus memo layer.
pub fn layer_key(canonical_root: &str, memo_program: &[u8; 32], phase: Option<&str>) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"rerail.memo-layer-key/");
    h.update(SCHEMA_VERSION.as_bytes());
    h.update([0]);
    h.update(canonical_root.as_bytes());
    h.update([0]);
    h.update(memo_program);
    h.update([0]);
    if let Some(p) = phase {
        h.update(p.as_bytes());
    }
    h.update([0]);
    h.update(crate::code_rule_dsl::build_ids::engine().as_bytes());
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
            for (i, chunk) in sha.chunks_exact(8).enumerate() {
                w[i] = i64::from_le_bytes(chunk.try_into().expect("8 bytes"));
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
    for chunk in s.as_bytes().chunks_exact(2) {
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

#[derive(Clone, Debug)]
pub struct OutLayerMeta {
    pub rel: String,
    pub file: String,
    pub types: Vec<u8>,
    pub node_cols: Vec<usize>,
    pub state_digest: u64,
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
    memo_ids_digest: [u8; 32],
    atoms_max: u32,
    docs_file: String,
    docs_digest: u64,
    outputs: Vec<OutLayerMeta>,
    probes: Vec<ProbeLayerMeta>,
    exports: Vec<ExportDigestMeta>,
}

/// One loaded output `.blk` layer with its schema metadata.
#[derive(Clone)]
pub struct LoadedOutLayer {
    pub meta: OutLayerMeta,
    pub block: LayerBlock,
}

/// One loaded probe `.blk` layer with its schema metadata.
#[derive(Clone)]
pub struct LoadedProbeLayer {
    pub meta: ProbeLayerMeta,
    pub block: LayerBlock,
}

/// An opened, validated, and delta-invalidated corpus memo layer ready for O(log N) hit checks and bulk output decode.
#[derive(Clone)]
pub struct LoadedMemoLayer {
    pub key: [u8; 32],
    pub atoms_max: u32,
    pub docs_file: String,
    pub docs: LayerBlock,
    pub outputs: Vec<LoadedOutLayer>,
    pub probes: Vec<LoadedProbeLayer>,
    pub exports: Vec<ExportDigestMeta>,
    /// `doc_key`s invalidated by a non-zero stage export delta (via `probe-*.blk` `prefix_range`).
    pub invalidated_docs: FxHashSet<i64>,
    /// Summary of how stage exports matched (for `profile::decision`).
    pub invalidation_note: String,
}

fn read_meta(store: &ContentStore, key: &[u8; 32]) -> Option<StoredMeta> {
    let mut header: Option<([u8; 32], [u8; 32], u32, String, u64)> = None;
    let mut outputs = Vec::new();
    let mut probes = Vec::new();
    let mut exports = Vec::new();
    let mut ok = true;
    let (found, bad) = ENTRIES.visit(store, Some(&[Entries::part(key)]), &|_| true, &mut |_, rel, row| {
        match rel {
            META => match (row.text(0), row.text(1), row.int(2), row.text(3), row.int(4)) {
                (Some(tt), Some(mid), Some(amax), Some(dfile), Some(ddig)) => {
                    if let (Some(tt), Some(mid), Ok(amax)) = (decode_hex32(&tt), decode_hex32(&mid), u32::try_from(amax)) {
                        header = Some((tt, mid, amax, dfile.to_string(), ddig as u64));
                    } else {
                        ok = false;
                    }
                }
                _ => ok = false,
            },
            OUT => match (row.text(0), row.text(1), row.text(2), row.text(3), row.int(4)) {
                (Some(r), Some(f), Some(ty), Some(nc), Some(dig)) => {
                    if let (Some(types), Some(node_cols)) = (decode_u8s_hex(&ty), decode_usizes(&nc)) {
                        outputs.push(OutLayerMeta {
                            rel: r.to_string(),
                            file: f.to_string(),
                            types,
                            node_cols,
                            state_digest: dig as u64,
                        });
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
    let (table_tag, memo_ids_digest, atoms_max, docs_file, docs_digest) = header?;
    Some(StoredMeta {
        table_tag,
        memo_ids_digest,
        atoms_max,
        docs_file,
        docs_digest,
        outputs,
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
                        s(&o.file),
                        s(&encode_u8s_hex(&o.types)),
                        s(&encode_usizes(&o.node_cols)),
                        Value::Int(o.state_digest as i64),
                    ]
                    .into()
                })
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

/// Computes the current export digest table for all exports referenced by `stage_digests`.
/// Returns `None` if any referenced export is non-empty and not backed by `phased_blocks` (legacy `Vec<Vec<Value>>`).
pub fn current_export_metas(
    phased: &BTreeMap<String, Vec<Vec<Value>>>,
    phased_blocks: &BlockFacts,
    stage_digests: &StageDigests,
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
            // Non-block legacy export: hash whole so unchanged exports still allow CorpusMemoLayer hits.
            let mut dig = 0u64;
            for row in rows {
                let mut h = Sha256::new();
                for v in row {
                    match v {
                        Value::Str(t) => {
                            h.update([b's']);
                            h.update((t.len() as u64).to_le_bytes());
                            h.update(t.as_bytes());
                        }
                        Value::Int(i) => {
                            h.update([b'i']);
                            h.update(i.to_le_bytes());
                        }
                        other => {
                            let s = format!("{other:?}");
                            h.update([b's']);
                            h.update((s.len() as u64).to_le_bytes());
                            h.update(s.as_bytes());
                        }
                    }
                }
                let d: [u8; 32] = h.finalize().into();
                dig = dig.wrapping_add(u64::from_le_bytes(d[..8].try_into().expect("8 bytes")));
            }
            out.push(ExportDigestMeta {
                export,
                state_digest: dig,
                row_count: rows.len(),
                is_whole: true,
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
            let lb = LayerBlock::open(&dir.join(&om.file)).ok()?;
            let expected_arity = if om.types.is_empty() { 2 } else { 1 + om.types.len() };
            if lb.arity() != expected_arity || lb.state_digest() != om.state_digest {
                return None;
            }
            loaded_outputs.push(LoadedOutLayer { meta: om.clone(), block: lb });
        }

        let mut loaded_probes = Vec::with_capacity(meta.probes.len());
        for pm in &meta.probes {
            let lb = LayerBlock::open(&dir.join(&pm.file)).ok()?;
            if lb.arity() != pm.key_cols.len() + 1 || lb.state_digest() != pm.state_digest {
                return None;
            }
            loaded_probes.push(LoadedProbeLayer { meta: pm.clone(), block: lb });
        }

        // Validate every stage export and compute exact delta-invalidated `doc_key`s.
        let now_exports = current_export_metas(phased, phased_blocks, stage_digests)?;
        let prev_by_export: FxHashMap<&str, &ExportDigestMeta> = meta.exports.iter().map(|e| (e.export.as_str(), e)).collect();
        if prev_by_export.len() != now_exports.len() {
            return None;
        }

        let mut invalidated_docs: FxHashSet<i64> = FxHashSet::default();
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
            let block = phased_blocks.get(&now_e.export)?;
            let (gone_flat, added_flat) = block.delta_rows.as_ref()?;
            let width = block.arity();
            if width == 0 {
                return None;
            }
            let gone_n = gone_flat.len() / width;
            let added_n = added_flat.len() / width;
            let expected_count = prev_e.row_count.checked_sub(gone_n)?.checked_add(added_n)?;
            let expected_digest = prev_e
                .state_digest
                .wrapping_sub(BlockExport::rows_digest_u64(gone_flat, width))
                .wrapping_add(BlockExport::rows_digest_u64(added_flat, width));
            if expected_count != now_e.row_count || expected_digest != now_e.state_digest {
                return None;
            }
            changed_exports += 1;
            // Algebraic delta proof succeeded! Invalidate ONLY the `doc_key`s probing a changed key.
            for lp in loaded_probes.iter().filter(|p| p.meta.export == now_e.export) {
                let klen = lp.meta.key_cols.len();
                let mut changed_keys: FxHashSet<Vec<i64>> = FxHashSet::default();
                let mut kbuf = Vec::with_capacity(klen);
                for row in gone_flat.chunks_exact(width).chain(added_flat.chunks_exact(width)) {
                    if extract_delta_probe_key(row, &lp.meta.key_cols, &block.domains, &atoms, &mut kbuf).is_some() {
                        changed_keys.insert(kbuf.clone());
                    } else {
                        // Unmapped key (e.g. Path not interned): conservative fallback only if we can't check.
                        // If a string isn't in `atoms` at all, no previously-written probe can hold it either!
                        if lp.meta.key_cols.iter().any(|&c| !matches!(block.domains.get(c), Some(Domain::Path))) {
                            return None;
                        }
                    }
                }
                total_changed_keys += changed_keys.len();
                let layer = lp.block.layer();
                let prefix_cols: Vec<u16> = (0..klen as u16).collect();
                for ck in &changed_keys {
                    let Some(range) = layer.prefix_range(&prefix_cols, ck) else {
                        return None;
                    };
                    for r in range {
                        invalidated_docs.insert(layer.get(r, klen));
                    }
                }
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

        Some(Self {
            key,
            atoms_max: meta.atoms_max,
            docs_file: meta.docs_file,
            docs,
            outputs: loaded_outputs,
            probes: loaded_probes,
            exports: now_exports,
            invalidated_docs,
            invalidation_note,
        })
    }

    /// O(log N) check whether `doc_key` is a valid hit in `docs.blk` under `content` and `path_atom`.
    /// Returns `Some((nodes, own_docs))` on hit, `None` on miss or delta-invalidation.
    #[inline]
    pub fn check_doc(&self, doc_key: i64, content: Content, path_atom: i64) -> Option<(u64, i64)> {
        if self.invalidated_docs.contains(&doc_key) {
            return None;
        }
        let (tag, w) = encode_content(content);
        let layer = self.docs.layer();
        let range = layer.prefix_range(&[0u16], &[doc_key])?;
        for r in range {
            if layer.get(r, 1) == tag
                && layer.get(r, 2) == w[0]
                && layer.get(r, 3) == w[1]
                && layer.get(r, 4) == w[2]
                && layer.get(r, 5) == w[3]
                && layer.get(r, 8) == path_atom
            {
                return Some((layer.get(r, 6) as u64, layer.get(r, 7)));
            }
        }
        None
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
            let layer = lo.block.layer();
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
                    let dk = layer.get(r, 0);
                    if hit_keys.contains(&dk) {
                        total += layer.get(r, 1).max(0) as usize;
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
                            let dk = layer.get(r, 0);
                            if !hit_keys.contains(&dk) {
                                continue;
                            }
                            cells.clear();
                            for (c, &ty) in types.iter().enumerate() {
                                let v = layer.get(r, c + 1);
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
                        let dk = layer.get(r, 0);
                        if !hit_keys.contains(&dk) {
                            continue;
                        }
                        cells.clear();
                        for c in 0..width {
                            cells.push(Cell::Int(layer.get(r, c + 1)));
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
    /// (or `[doc_key, count]` for 0-ary) laid out flat in one contiguous `Vec<i64>`.
    outputs: BTreeMap<String, (Vec<u8>, Vec<usize>, usize, Vec<i64>)>,
    /// Per probe name: `(arity, flat_rows)` where each row is `[k0, ..., k_{m-1}, doc_key]` laid out flat.
    probes: BTreeMap<String, (usize, Vec<i64>)>,
    /// Greatest store atom ID referenced in any collected row.
    atoms_max: u32,
}

impl MemoLayerCollector {
    pub fn is_empty(&self) -> bool {
        self.docs.is_empty() && self.excluded_docs.is_empty()
    }

    fn note_atom(&mut self, id: u32) {
        if id > self.atoms_max {
            self.atoms_max = id;
        }
    }

    /// Records one evaluated or fallback-hit `Entry` into the collector (interning text cells into `store`).
    pub fn record_entry(
        &mut self,
        store: &ContentStore,
        doc_key: i64,
        content: Content,
        path: &str,
        entry: &Entry,
        probe_specs: &[ProbeSpec],
        is_probe_rel: &dyn Fn(&str) -> bool,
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

        let Ok(path_atoms) = store.intern_atoms(&[path]) else {
            self.excluded_docs.insert(doc_key);
            return;
        };
        let path_atom_u32 = path_atoms[0];
        self.note_atom(path_atom_u32);
        let (tag, w) = encode_content(content);
        self.docs.insert(
            doc_key,
            [doc_key, tag, w[0], w[1], w[2], w[3], entry.nodes as i64, own_docs, i64::from(path_atom_u32), 0],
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
                continue;
            }
            let Some((_, rows)) = entry.outputs.get(&spec.probe) else { continue };
            let types = rows.types();
            for i in 0..rows.len() {
                for c in 1..rows.width() {
                    if types[c] == col::TEXT {
                        if let Cell::Text(t) = rows.cell(i, c) {
                            texts.push(t);
                        }
                    } else if types[c] == col::PATH {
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
                .or_insert_with(|| (types.clone(), node_cols.iter().copied().collect(), arity, Vec::new()));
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

        // Populate probe rows `[k0, ..., k_{m-1}, doc_key]` flat in one contiguous `Vec<i64>` per probe,
        // and fold a deduplicated per-doc `probes_digest` into `docs.blk` col 9 so edits that leave a doc's
        // probe set unchanged reuse all `probe-*.blk` files with zero disk writes.
        let mut probes_digest = 0u64;
        let mut seen_probe_hashes: FxHashSet<u64> = FxHashSet::default();
        for (spec_idx, spec) in probe_specs.iter().enumerate() {
            let klen = spec.cols.len();
            let arity = klen + 1;
            if spec.is_twin {
                let Some((w, rows)) = entry.rows.get(&spec.probe) else { continue };
                if *w < arity {
                    continue;
                }
                let dst = self.probes.entry(spec.probe.clone()).or_insert_with(|| (arity, Vec::new()));
                dst.1.reserve((rows.len() / *w) * arity);
                for r in rows.chunks_exact(*w) {
                    let start = dst.1.len();
                    for &v in &r[1..arity] {
                        dst.1.push(v);
                        if v > 0 && v <= i64::from(u32::MAX) {
                            let u = v as u32;
                            if u > self.atoms_max {
                                self.atoms_max = u;
                            }
                        }
                    }
                    dst.1.push(doc_key);
                    let h = rerail_blocks::layer::row_digest(
                        std::iter::once(spec_idx as i64).chain(dst.1[start..start + arity].iter().copied()),
                    );
                    if seen_probe_hashes.insert(h) {
                        probes_digest = probes_digest.wrapping_add(h);
                    }
                }
            } else {
                let Some((_, rows)) = entry.outputs.get(&spec.probe) else { continue };
                if rows.width() < arity {
                    continue;
                }
                let types = rows.types();
                let dst = self.probes.entry(spec.probe.clone()).or_insert_with(|| (arity, Vec::new()));
                dst.1.reserve(rows.len() * arity);
                for i in 0..rows.len() {
                    let start = dst.1.len();
                    for c in 1..arity {
                        if types[c] == col::TEXT {
                            let id = interned_texts.next().expect("interned probe text");
                            if id > self.atoms_max {
                                self.atoms_max = id;
                            }
                            dst.1.push(i64::from(id));
                        } else if types[c] == col::PATH {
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
                    let h = rerail_blocks::layer::row_digest(
                        std::iter::once(spec_idx as i64).chain(dst.1[start..start + arity].iter().copied()),
                    );
                    if seen_probe_hashes.insert(h) {
                        probes_digest = probes_digest.wrapping_add(h);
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
    pub memo_ids_digest: [u8; 32],
    pub prior: Option<LoadedMemoLayer>,
    /// All live `doc_key`s in this run's initial corpus (used to prune deleted files from `prior`).
    pub live_doc_keys: FxHashSet<i64>,
    pub collector: MemoLayerCollector,
    pub probe_specs: Vec<ProbeSpec>,
    pub now_exports: Vec<ExportDigestMeta>,
}

/// Persists the updated `CorpusMemoLayer` `.blk` files and metadata, skipping unchanged `.blk` files completely.
pub fn persist_snapshot(store: &ContentStore, args: PersistArgs) -> Result<bool, String> {
    let PersistArgs {
        key,
        table_tag,
        memo_ids_digest,
        prior,
        live_doc_keys,
        collector,
        probe_specs,
        now_exports,
    } = args;

    // Fast no-op check: if we had a valid prior snapshot, 0 docs were updated/excluded, no docs were removed,
    // and every stage export has identical `(row_count, state_digest)`, do ZERO disk writes!
    if let Some(ref p) = prior {
        let same_doc_count = p.docs.len() == live_doc_keys.len() && {
            let l = p.docs.layer();
            (0..l.n() as u32).all(|r| live_doc_keys.contains(&l.get(r, 0)))
        };
        if collector.is_empty() && same_doc_count && p.exports == now_exports {
            return Ok(false);
        }
    }

    let dir = layers_dir(store);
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
    let docs_lb = LayerBlock::write(
        Some(&dir.join(&docs_file)),
        &docs_shape,
        doc_rows.len(),
        true,
        false,
        &|r, c| doc_rows[r][c],
    )?;

    // 2. Build or reuse `out-<rel>.blk` for every non-probe local output relation.
    let mut all_out_rels: BTreeSet<String> = collector.outputs.keys().cloned().collect();
    if let Some(ref p) = prior {
        for o in &p.outputs {
            all_out_rels.insert(o.meta.rel.clone());
        }
    }
    let mut out_metas: Vec<OutLayerMeta> = Vec::with_capacity(all_out_rels.len());
    for rel in all_out_rels {
        let prior_o = prior.as_ref().and_then(|p| p.outputs.iter().find(|o| o.meta.rel == rel));
        let new_o = collector.outputs.get(&rel);

        // Zero-write reuse check when no new rows for `rel` AND no replaced/removed doc had rows in `prior_o`.
        if new_o.is_none()
            && let Some(po) = prior_o
        {
            let l = po.block.layer();
            let touched = replaced_or_removed.iter().any(|&dk| l.prefix_range(&[0u16], &[dk]).is_none_or(|r| !r.is_empty()));
            if !touched {
                out_metas.push(po.meta.clone());
                continue;
            }
        }

        let (types, node_cols) = match (new_o, prior_o) {
            (Some((t, nc, _, _)), _) => (t.clone(), nc.clone()),
            (None, Some(po)) => (po.meta.types.clone(), po.meta.node_cols.clone()),
            (None, None) => continue,
        };
        let arity = if types.is_empty() { 2 } else { 1 + types.len() };
        let new_flat = new_o.map_or(&[][..], |(_, _, _, flat)| flat.as_slice());
        let new_sorted = sort_dedup_flat(new_flat, arity);

        // Zero-write reuse check when a small set of docs were updated and their rows for `rel` are byte-identical
        // to `prior_o` (e.g., comment edits or body edits that don't change findings).
        if let Some(po) = prior_o
            && replaced_or_removed.len() <= 64
            && out_rows_unchanged(&po.block, &replaced_or_removed, new_flat, &new_sorted, arity)
        {
            out_metas.push(po.meta.clone());
            continue;
        }

        let merged = merge_sorted_rows(prior_o.map(|po| &po.block), 0, &replaced_or_removed, new_flat, &new_sorted, arity);
        let n_rows = merged.len() / arity;
        if n_rows == 0 {
            continue;
        }
        let file = format!("ml-{key_hex}-out-{}.blk", name_hash8(&rel));
        let mut shape = Shape::run(vec![ColType::I64; arity], (0..arity as u16).collect(), None);
        shape.placement = Placement::KeptFile;
        let lb = LayerBlock::write(Some(&dir.join(&file)), &shape, n_rows, true, false, &|r, c| merged[r * arity + c])?;
        out_metas.push(OutLayerMeta {
            rel,
            file,
            types,
            node_cols,
            state_digest: lb.state_digest(),
        });
    }

    // 3. Build or reuse `probe-<probe>.blk` for every probe spec.
    let mut probe_metas: Vec<ProbeLayerMeta> = Vec::with_capacity(probe_specs.len());
    for spec in &probe_specs {
        let klen = spec.cols.len();
        let arity = klen + 1;
        let prior_p = prior.as_ref().and_then(|p| {
            p.probes
                .iter()
                .find(|lp| lp.meta.probe == spec.probe && lp.meta.export == spec.export && lp.meta.key_cols == spec.cols && lp.meta.is_twin == spec.is_twin)
        });
        let new_flat = collector.probes.get(&spec.probe).map_or(&[][..], |(_, flat)| flat.as_slice());

        // Zero-write reuse check: if every replaced doc has the exact same `probes_digest` as in `prior.docs` (or no
        // docs were replaced/removed and no new probe rows exist), reuse `probe-*.blk` untouched!
        if (probes_unchanged || (replaced_or_removed.is_empty() && new_flat.is_empty()))
            && let Some(pp) = prior_p
        {
            probe_metas.push(pp.meta.clone());
            continue;
        }

        let new_sorted = sort_dedup_flat(new_flat, arity);
        let merged = merge_sorted_rows(prior_p.map(|pp| &pp.block), klen, &replaced_or_removed, new_flat, &new_sorted, arity);
        let n_rows = merged.len() / arity;
        let file = format!("ml-{key_hex}-probe-{}.blk", name_hash8(&spec.probe));
        let mut shape = Shape::run(vec![ColType::I64; arity], (0..arity as u16).collect(), None);
        shape.placement = Placement::KeptFile;
        let lb = LayerBlock::write(Some(&dir.join(&file)), &shape, n_rows, true, false, &|r, c| merged[r * arity + c])?;
        probe_metas.push(ProbeLayerMeta {
            probe: spec.probe.clone(),
            export: spec.export.clone(),
            key_cols: spec.cols.clone(),
            is_twin: spec.is_twin,
            file,
            state_digest: lb.state_digest(),
        });
    }

    let meta = StoredMeta {
        table_tag,
        memo_ids_digest,
        atoms_max,
        docs_file,
        docs_digest: docs_lb.state_digest(),
        outputs: out_metas,
        probes: probe_metas,
        exports: now_exports,
    };
    write_meta(store, &key, &meta);
    Ok(true)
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
    prior: &LayerBlock,
    replaced_or_removed: &FxHashSet<i64>,
    new_flat: &[i64],
    new_sorted: &[usize],
    arity: usize,
) -> bool {
    // Every new row must belong to a `doc_key` in `replaced_or_removed`.
    if new_sorted.iter().any(|&i| !replaced_or_removed.contains(&new_flat[i * arity])) {
        return false;
    }
    let l = prior.layer();
    for &dk in replaced_or_removed {
        let Some(pr) = l.prefix_range(&[0u16], &[dk]) else {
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
                if l.get(r, c) != v {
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
    prior: Option<&LayerBlock>,
    skip_col: usize,
    skip_keys: &FxHashSet<i64>,
    new_flat: &[i64],
    new_sorted: &[usize],
    arity: usize,
) -> Vec<i64> {
    let prior_n = prior.map_or(0, LayerBlock::len);
    let mut out = Vec::with_capacity((prior_n + new_sorted.len()) * arity);
    let Some(prior) = prior else {
        for &ni in new_sorted {
            out.extend_from_slice(&new_flat[ni * arity..(ni + 1) * arity]);
        }
        return out;
    };
    let l = prior.layer();
    let pn = l.n() as u32;
    let mut pi = 0u32;
    let mut ni = 0usize;
    let advance_prior = |pi: &mut u32| {
        while *pi < pn && skip_keys.contains(&l.get(*pi, skip_col)) {
            *pi += 1;
        }
    };
    advance_prior(&mut pi);
    while pi < pn && ni < new_sorted.len() {
        let n_row = &new_flat[new_sorted[ni] * arity..(new_sorted[ni] + 1) * arity];
        let mut ord = std::cmp::Ordering::Equal;
        for (c, &nv) in n_row.iter().enumerate() {
            ord = l.get(pi, c).cmp(&nv);
            if ord != std::cmp::Ordering::Equal {
                break;
            }
        }
        match ord {
            std::cmp::Ordering::Less => {
                for c in 0..arity {
                    out.push(l.get(pi, c));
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
            out.push(l.get(pi, c));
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

static PENDING_WRITES: Mutex<Vec<std::thread::JoinHandle<()>>> = Mutex::new(Vec::new());

/// Persists an updated `CorpusMemoLayer` snapshot on a background thread (always joined by [`wait_pending`] before
/// the store drains write-back).
pub fn persist_async(store: Arc<ContentStore>, args: PersistArgs) {
    let builder = std::thread::Builder::new().name("rerail-memo-layer".into());
    match builder.spawn(move || {
        let _ = persist_snapshot(&store, args);
    }) {
        Ok(handle) => {
            PENDING_WRITES.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(handle);
        }
        Err(_) => {}
    }
}

/// Joins all background `CorpusMemoLayer` writes so every `.blk` file and metadata write is queued before store drain.
pub fn wait_pending() {
    let handles: Vec<_> = {
        let mut guard = PENDING_WRITES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        std::mem::take(&mut *guard)
    };
    for h in handles {
        let _ = h.join();
    }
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
        let ids_dig = [22u8; 32];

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

        // Build 2 file entries: doc 1 probes ("pkg.a", "foo"), doc 2 probes ("pkg.b", "bar"), each emitting 1 finding.
        let mut entry1 = Entry { key: 1, nodes: 100, ..Default::default() };
        entry1.rows.insert(OWN_DOCS.to_owned(), (1, rerail_blocks::vector![1]));
        let mut p1 = Rows::new(vec![col::NODE, col::TEXT, col::TEXT]);
        p1.push(&[Cell::Int(1 << 32), Cell::Text("pkg.a"), Cell::Text("foo")]);
        entry1.outputs.insert("rr_probe_reads".to_owned(), (rerail_blocks::vector![0], p1));
        let mut f1 = Rows::new(vec![col::NODE, col::TEXT, col::INT]);
        f1.push(&[Cell::Int((1 << 32) | 5), Cell::Text("msg-a"), Cell::Int(10)]);
        entry1.outputs.insert("finding".to_owned(), (rerail_blocks::vector![0], f1));

        let mut entry2 = Entry { key: 2, nodes: 200, ..Default::default() };
        entry2.rows.insert(OWN_DOCS.to_owned(), (1, rerail_blocks::vector![1]));
        let mut p2 = Rows::new(vec![col::NODE, col::TEXT, col::TEXT]);
        p2.push(&[Cell::Int(2 << 32), Cell::Text("pkg.b"), Cell::Text("bar")]);
        entry2.outputs.insert("rr_probe_reads".to_owned(), (rerail_blocks::vector![0], p2));
        let mut f2 = Rows::new(vec![col::NODE, col::TEXT, col::INT]);
        f2.push(&[Cell::Int((2 << 32) | 9), Cell::Text("msg-b"), Cell::Int(20)]);
        entry2.outputs.insert("finding".to_owned(), (rerail_blocks::vector![0], f2));

        let mut collector = MemoLayerCollector::default();
        collector.record_entry(&store, 1, Content::Stored(SourceId(101)), "a.py", &entry1, sd1.probe_specs(), &|r| r.starts_with("rr_probe_"));
        collector.record_entry(&store, 2, Content::Stored(SourceId(102)), "b.py", &entry2, sd1.probe_specs(), &|r| r.starts_with("rr_probe_"));

        let now_exports = current_export_metas(&BTreeMap::new(), &blocks1, &sd1).expect("export metas");
        let wrote = persist_snapshot(
            &store,
            PersistArgs {
                key,
                table_tag,
                memo_ids_digest: ids_dig,
                prior: None,
                live_doc_keys: [1, 2].into_iter().collect(),
                collector,
                probe_specs: sd1.probe_specs().to_vec(),
                now_exports,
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
        assert_eq!(loaded.check_doc(1, Content::Stored(SourceId(101)), i64::from(p_atoms[0])), Some((100, 1)));
        assert_eq!(loaded.check_doc(2, Content::Stored(SourceId(102)), i64::from(p_atoms[1])), Some((200, 1)));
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
        assert_eq!(loaded2.check_doc(1, Content::Stored(SourceId(101)), i64::from(p_atoms[0])), None);
        assert_eq!(loaded2.check_doc(2, Content::Stored(SourceId(102)), i64::from(p_atoms[1])), Some((200, 1)));

        // 3. Bad algebraic delta proof (wrong gone row) -> clean None fallback.
        let bad_gone = rerail_blocks::vector![i64::from(a_ids[0]), i64::from(a_ids[1]), 999];
        let bad_added = rerail_blocks::vector![i64::from(a_ids[0]), i64::from(a_ids[1]), 11];
        let exp_bad = make_block_layer(&store, &[("pkg.a", "foo", 11), ("pkg.b", "bar", 20)], Some((bad_gone, bad_added)));
        let mut blocks_bad = BlockFacts::new();
        blocks_bad.insert("py_names__reads_at".to_owned(), exp_bad);
        assert!(LoadedMemoLayer::open_and_invalidate(&store, key, &table_tag, &ids_dig, &BTreeMap::new(), &blocks_bad, &sd2).is_none());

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
        collector_body.record_entry(&store, 1, Content::Stored(SourceId(999)), "a.py", &entry1, sd1.probe_specs(), &|r| r.starts_with("rr_probe_"));
        let now_exports_body = current_export_metas(&BTreeMap::new(), &blocks1, &sd1).expect("export metas");
        let wrote_body = persist_snapshot(
            &store,
            PersistArgs {
                key,
                table_tag,
                memo_ids_digest: ids_dig,
                prior: Some(loaded),
                live_doc_keys: [1, 2].into_iter().collect(),
                collector: collector_body,
                probe_specs: sd1.probe_specs().to_vec(),
                now_exports: now_exports_body,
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
        assert_eq!(loaded_body.check_doc(1, Content::Stored(SourceId(999)), i64::from(p_atoms[0])), Some((100, 1)));
        assert_eq!(loaded_body.check_doc(2, Content::Stored(SourceId(102)), i64::from(p_atoms[1])), Some((200, 1)));
    }
}
