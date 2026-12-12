//! The floor's formats, written and read back in place, in a block on the stack: no allocator anywhere.

use crate::block::{BODY_AT, REFS_AT, REFS_MAGIC, Ref, refs};
use crate::pod::{set_word, word};
use crate::runs::{IndexW, MAX_COLS, MAX_IX, MAX_KEY, NONE, Runs, ShapeW, init_runs, runs_bytes, runs_claim_in, runs_set_in};

/// A block's bytes, aligned as a block's are.
#[repr(C, align(64))]
struct Bytes([u8; 4096]);

/// Three columns: 64, 32 and 64 bits wide, in their own order.
fn shape() -> ShapeW {
    let mut types = [0u8; MAX_COLS];
    let mut order = [0u8; MAX_COLS];
    types[0] = 1;
    types[2] = 1;
    for (c, o) in order.iter_mut().enumerate().take(3) {
        *o = c as u8;
    }
    let ix = IndexW { kind: 0, ncols: 0, cols: [0; MAX_KEY] };
    ShapeW { arity: 3, partition: NONE, levels: 0, encoding: 0, placement: 0, retention: 0, nidx: 0, pad: 0, types, order, indexes: [ix; MAX_IX] }
}

#[test]
fn a_runs_block_written_and_read_in_place() {
    let mut b = Bytes([0; 4096]);
    let s = shape();
    assert!(BODY_AT + runs_bytes(&s, 4) <= b.0.len());
    init_runs(&mut b.0, &s, 4);
    let rows: [([i64; 3], i32); 3] = [([7, -2, 1 << 40], 1), ([3, 9, -5], -1), ([0, 0, 0], 1)];
    let first = runs_claim_in(&mut b.0, rows.len() as u32).expect("room for three");
    for (k, (r, d)) in rows.iter().enumerate() {
        runs_set_in(&mut b.0, first + k as u32, r, *d);
    }
    let runs = Runs::new(&b.0);
    assert_eq!((runs.len(), runs.needed()), (3, 0));
    for (i, (r, d)) in rows.iter().enumerate() {
        for (c, &v) in r.iter().enumerate() {
            assert_eq!(runs.get(i, c), v, "row {i}, column {c}");
        }
        assert_eq!(runs.diff(i), *d);
    }
    // Past the capacity: no place, and the claims past it counted for the rerun.
    assert_eq!(runs_claim_in(&mut b.0, 3), None);
    let runs = Runs::new(&b.0);
    assert_eq!((runs.len(), runs.needed()), (4, 2));
}

#[test]
fn a_reference_table_read_in_place() {
    let mut b = Bytes([0; 4096]);
    assert!(refs(&b.0).is_none(), "a block its writer wrote no table into has none: nothing is read from zeros");
    set_word::<u32>(&mut b.0, REFS_AT, REFS_MAGIC);
    set_word::<u32>(&mut b.0, REFS_AT + 4, 2);
    set_word(&mut b.0, REFS_AT + 8, Ref { id: 5, at: 320 });
    set_word(&mut b.0, REFS_AT + 16, Ref { id: 9, at: 1024 });
    assert_eq!(refs(&b.0), Some(&[Ref { id: 5, at: 320 }, Ref { id: 9, at: 1024 }][..]));
    assert_eq!(word::<u32>(&b.0, REFS_AT + 4), 2);
}

crate::structure! {
    /// A structure in a block, for its UKL text.
    pub struct Pair {
        pub id: u32,
        pub at: u32,
        pub cells: crate::flat::RelSpan<i64>,
        pub key: [u16; 4],
    }
}

/// A writer into a fixed buffer, and each name declared once: `Decls` with no allocator.
struct Fixed {
    buf: [u8; 1024],
    len: usize,
    names: [&'static str; 8],
    n: usize,
}

impl core::fmt::Write for Fixed {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let end = self.len + s.len();
        self.buf.get_mut(self.len..end).ok_or(core::fmt::Error)?.copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

impl crate::kernel::Decls for Fixed {
    fn declare(&mut self, name: &'static str, text: &dyn Fn(&mut dyn core::fmt::Write) -> core::fmt::Result) -> core::fmt::Result {
        if self.names[..self.n].contains(&name) {
            return Ok(());
        }
        self.names[self.n] = name;
        self.n += 1;
        text(self)
    }
}

#[test]
fn a_structures_ukl_text_written_with_no_allocator() {
    use crate::kernel::KernelField;
    let mut out = Fixed { buf: [0; 1024], len: 0, names: [""; 8], n: 0 };
    Pair::deps(&mut out).expect("room");
    // Declared twice, written once.
    Pair::deps(&mut out).expect("room");
    let text = core::str::from_utf8(&out.buf[..out.len]).expect("text");
    assert_eq!(
        text,
        "typedef struct RelSpan_i32_u32 {\n    int32_t at;\n    uint32_t len;\n} RelSpan_i32_u32;\n\
         UKL_STATIC_ASSERT(sizeof(RelSpan_i32_u32) == 8, \"RelSpan_i32_u32: size\");\n\
         UKL_STATIC_ASSERT(UKL_OFFSETOF(RelSpan_i32_u32, len) == 4, \"RelSpan_i32_u32.len\");\n\
         typedef struct Pair {\n    uint32_t id;\n    uint32_t at;\n    RelSpan_i32_u32 cells;\n    uint16_t key[4];\n} Pair;\n\
         UKL_STATIC_ASSERT(sizeof(Pair) == 24, \"Pair: size\");\n\
         UKL_STATIC_ASSERT(UKL_OFFSETOF(Pair, id) == 0, \"Pair.id\");\n\
         UKL_STATIC_ASSERT(UKL_OFFSETOF(Pair, at) == 4, \"Pair.at\");\n\
         UKL_STATIC_ASSERT(UKL_OFFSETOF(Pair, cells) == 8, \"Pair.cells\");\n\
         UKL_STATIC_ASSERT(UKL_OFFSETOF(Pair, key) == 16, \"Pair.key\");\n"
    );
}

#[cfg(not(feature = "trust-mapped"))]
mod hardening_tests {
    use super::*;
    use crate::bloom::Bloom;
    use crate::layer::{COMMITTED, LAYER_MAGIC, Layer, LayerHead};
    use crate::relation::{Index, NodeGroup, NodeIndex, ORDER_ROWS, Relation, node_place};
    use crate::runs::{RunsHead, index_probe, key_next_at};
    use crate::table::Reach;
    use crate::trace::State;

    /// A shape with column 0 indexed by a key index so `kix_at[0] != 0`.
    fn keyed_shape() -> ShapeW {
        let mut s = shape();
        s.nidx = 1;
        s.indexes[0] = IndexW { kind: 1, ncols: 1, cols: [0; MAX_KEY] };
        s
    }

    #[test]
    fn runs_full_hash_table_index_probe_terminates() {
        // Every slot is occupied by a non-matching entry (key != 0, eq == false).
        // Previously `index_probe` spun forever; now it caps at `mask + 1` steps.
        let mask = 7u32;
        let steps = core::cell::Cell::new(0usize);
        let (_s, found) = index_probe(
            mask,
            0xdead_beef_cafe_babe,
            |_| {
                steps.set(steps.get() + 1);
                1
            },
            |_| false,
        );
        assert_eq!(found, None);
        assert_eq!(steps.get(), (mask + 1) as usize);
    }

    #[test]
    fn runs_of_rejects_corrupt_header_fields() {
        let mut b = Bytes([0; 4096]);
        let s = keyed_shape();
        init_runs(&mut b.0, &s, 4);
        assert!(Runs::of(&b.0).is_some(), "valid runs block accepted");

        // 1. Unaligned slice rejected cleanly (no panic).
        assert!(Runs::of(&b.0[1..]).is_none());

        // 2. Arity > MAX_COLS rejected.
        let mut bad = Bytes(b.0);
        let mut h: RunsHead = word(&bad.0, BODY_AT);
        h.shape.arity = (MAX_COLS + 1) as u32;
        set_word(&mut bad.0, BODY_AT, h);
        assert!(Runs::of(&bad.0).is_none());

        // 3. Non-power-of-two mask rejected (mask = 2 => slots = 3).
        let mut bad = Bytes(b.0);
        let mut h: RunsHead = word(&bad.0, BODY_AT);
        h.mask = 2;
        set_word(&mut bad.0, BODY_AT, h);
        assert!(Runs::of(&bad.0).is_none());

        // 4. col_at past block end rejected.
        let mut bad = Bytes(b.0);
        let mut h: RunsHead = word(&bad.0, BODY_AT);
        h.col_at[0] = 8192;
        set_word(&mut bad.0, BODY_AT, h);
        assert!(Runs::of(&bad.0).is_none());

        // 5. kix_at overflowing past block end rejected.
        let mut bad = Bytes(b.0);
        let mut h: RunsHead = word(&bad.0, BODY_AT);
        h.kix_at[0] = u64::MAX - 16;
        set_word(&mut bad.0, BODY_AT, h);
        assert!(Runs::of(&bad.0).is_none());

        // 6. Misaligned col_at rejected.
        let mut bad = Bytes(b.0);
        let mut h: RunsHead = word(&bad.0, BODY_AT);
        h.col_at[0] += 1;
        set_word(&mut bad.0, BODY_AT, h);
        assert!(Runs::of(&bad.0).is_none());
    }

    #[test]
    fn runs_toctou_header_corruption_does_not_oob() {
        let mut b = Bytes([0; 4096]);
        let s = keyed_shape();
        init_runs(&mut b.0, &s, 4);
        let first = runs_claim_in(&mut b.0, 1).unwrap();
        runs_set_in(&mut b.0, first, &[7, -2, 11], 1);

        // Simulate post-load TOCTOU overwrite of header offsets & shape while reader holds `Runs`.
        let ptr = b.0.as_mut_ptr();
        let runs = Runs::of(&b.0).expect("valid before TOCTOU");
        // SAFETY: single-threaded test simulating concurrent mmap header mutation.
        unsafe {
            let slice = core::slice::from_raw_parts_mut(ptr, 4096);
            let mut h: RunsHead = word(slice, BODY_AT);
            h.col_at[0] = u64::MAX - 3;
            h.diff_at = 99999;
            h.slot_at = u64::MAX;
            h.keys_at = u64::MAX;
            h.nets_at = 99997; // misaligned + OOB
            h.kix_at[0] = u64::MAX - 7;
            h.shape.arity = 99;
            set_word(slice, BODY_AT, h);
        }
        assert_eq!(runs.get(0, 0), 0);
        assert_eq!(runs.get(0, 20), 0);
        assert_eq!(runs.diff(0), 0);
        assert_eq!(runs.key(0), 0);
        assert_eq!(runs.slot(0), 0);
        assert_eq!(runs.net_at(0), 0);
        assert_eq!(runs.key_first(0, 7), Some(0));
        assert_eq!(runs.key_next(0, 0), 0);
        assert_eq!(runs.bounds(20), None);
    }

    #[test]
    fn trace_key_next_cycle_terminates() {
        let mut b = Bytes([0; 4096]);
        let s = keyed_shape();
        init_runs(&mut b.0, &s, 4);
        let first = runs_claim_in(&mut b.0, 2).unwrap();
        runs_set_in(&mut b.0, first, &[42, 1, 10], 1);
        runs_set_in(&mut b.0, first + 1, &[42, 2, 20], 1);

        // Corrupt `key_next` on column 0 into a 2-cycle: 0 -> 1 -> 0 (stored as place + 1).
        let h: RunsHead = word(&b.0, BODY_AT);
        let kix = h.kix_at[0];
        assert_ne!(kix, 0, "column 0 must have a key index");
        let next_base = key_next_at(kix, h.mask) as usize;
        set_word::<u32>(&mut b.0, next_base, 2);
        set_word::<u32>(&mut b.0, next_base + 4, 1);

        struct One<'a>(&'a [u8]);
        impl Reach for One<'_> {
            fn block(&self, id: crate::block::Id) -> Option<&[u8]> {
                (id == 1).then_some(self.0)
            }
        }
        let reach = One(&b.0);
        let state = State::chain(&reach, Some(1), 3).expect("valid delta chain");
        // Both `probe_price` and `matching` walk `key_next`; neither may hang on the cycle.
        let price = state.probe_price(&[0]);
        assert!(price <= u64::from(h.cap) + 1, "probe_price must be bounded by cap: {price}");
        let mut count = 0usize;
        for _id in state.matching(&[crate::ids::ColumnIndex::new(0)], &[42]) {
            count += 1;
            assert!(count <= h.cap as usize + 1, "matching exceeded cap bound");
        }
    }

    #[test]
    fn bloom_in_bounds_and_non_power_of_two() {
        let mut buf = [0u64; 8];
        let bytes = unsafe { core::slice::from_raw_parts_mut(buf.as_mut_ptr().cast::<u8>(), 64) };
        // Place Bloom at offset 0 pointing to 3 words (non-power-of-two) at offset 16 (`R32<Aligned<u64>>`: 2 * 8 = 16).
        set_word::<i32>(bytes, 0, 2);
        set_word::<u32>(bytes, 4, 3);
        let bloom = unsafe { &*(bytes.as_ptr().cast::<Bloom>()) };
        assert_eq!(bloom.words_in(bytes).len(), 3);
        // Non-power-of-two length safely returns `true` (never masks with non-pow2 `len - 1`).
        assert!(bloom.may_hold_hashed_in(bytes, 0x1234_5678_9abc_def0));

        // Now set power-of-two length = 4 words (all zero => definitely absent).
        set_word::<i32>(bytes, 0, 2);
        set_word::<u32>(bytes, 4, 4);
        assert!(!bloom.may_hold_hashed_in(bytes, 0x1234_5678_9abc_def0));
    }

    #[test]
    #[should_panic]
    fn bloom_oob_span_panics() {
        let mut buf = [0u64; 4];
        let bytes = unsafe { core::slice::from_raw_parts_mut(buf.as_mut_ptr().cast::<u8>(), 32) };
        set_word::<i32>(bytes, 0, 16);
        set_word::<u32>(bytes, 4, 1024);
        let bloom = unsafe { &*(bytes.as_ptr().cast::<Bloom>()) };
        let _ = bloom.may_hold_hashed_in(bytes, 42);
    }

    #[test]
    fn node_index_clamps_corrupt_group_start() {
        // Two groups where group[1].start > words: `node_place` must clamp `end` to `words`
        // so it never returns a word index `>= words`.
        let groups = [
            NodeGroup { key: 0, base: 0, start: 0 },
            NodeGroup { key: 1, base: 0, start: u32::MAX },
        ];
        let mut hint = 0u32;
        assert_eq!(node_place(&groups, 2, 1024, &mut hint), None);
        // Valid hit within `words == 2`.
        assert_eq!(node_place(&groups, 2, 65, &mut hint), Some((1, 1)));
    }

    #[test]
    #[should_panic]
    fn node_index_in_slice_rejects_4byte_misalignment() {
        let buf = [0u64; 8];
        let bytes = unsafe { core::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), 64) };
        // Offset 4 is 4-aligned (NodeHead) but NOT 8-aligned (NodeGroup / u64).
        let _ = NodeIndex::in_slice(&bytes[4..], None);
    }

    #[test]
    fn relation_order_rows_underflow_and_layer_corrupt_head() {
        // ORDER_ROWS with lo > hi must saturate to 0 rather than underflowing.
        let mut ix = unsafe { core::mem::zeroed::<Index>() };
        ix.ordered = ORDER_ROWS;
        ix.mask = (100u64 << 32) | 5u64;
        assert_eq!(Relation::order_rows(&ix), 0);

        // Layer::new must return Err (never panic) on unaligned bytes, bad arity, bad nidx, or bad enc.
        let mut b = Bytes([0; 4096]);
        assert!(Layer::new(&b.0[1..]).is_err());

        let mut head = unsafe { core::mem::zeroed::<LayerHead>() };
        head.magic = LAYER_MAGIC;
        head.state = COMMITTED;
        head.shape.arity = (MAX_COLS + 1) as u32;
        set_word(&mut b.0, BODY_AT, head);
        assert!(Layer::new(&b.0).is_err());

        head.shape.arity = 2;
        head.shape.nidx = (MAX_IX + 1) as u32;
        set_word(&mut b.0, BODY_AT, head);
        assert!(Layer::new(&b.0).is_err());
    }
}
