//! SVE2 vocabulary tests against NEON semantics (`crate::each::vocabulary`) plus dedicated tests
//! for SVE/SVE2 predicated gather/scatter, fault-free masked loads/stores, `compact`, `umulh`,
//! `smulh`, `cnt`, and `eor3`.
//!
//! Runs on any AArch64 Linux CPU with SVE2 (`available()`); skips cleanly on NEON-only / Apple
//! Silicon CPUs (where Apple's matrix unit is SME2, tested in `crate::matrix::sme2`).

extern crate std;

use crate::each::vocabulary;

vocabulary!(sve2_operations_are_neons_at_4_lanes, sve2, 4, super::available);

#[test]
fn sve2_native_instructions_match_scalar() {
    if !super::available() {
        return;
    }
    #[target_feature(enable = "sve,sve2")]
    unsafe fn run() {
        use super::sve2::*;
        unsafe {
            // umulh / smulh
            let a = [0xFFFF_FFFFu32, 0x8000_0001, 123_456_789, 0];
            let b = [0xFFFF_FFFFu32, 0x8000_0003, 987_654_321, 42];
            let uh = arr(vmulhiq_u32(reg(a), reg(b)));
            for j in 0..4 {
                assert_eq!(uh[j], ((u64::from(a[j]) * u64::from(b[j])) >> 32) as u32);
            }
            let sh = arr(vreinterpretq_u32_s32(vmulhiq_s32(vreinterpretq_s32_u32(reg(a)), vreinterpretq_s32_u32(reg(b)))));
            for j in 0..4 {
                assert_eq!(sh[j], (((i64::from(a[j] as i32) * i64::from(b[j] as i32)) >> 32) as i32) as u32);
            }

            // vpopcntq_u32 (`cnt z.s`)
            let pc = arr(vpopcntq_u32(reg(a)));
            for j in 0..4 {
                assert_eq!(pc[j], a[j].count_ones());
            }

            // veor3q_u32 (`eor3`)
            let c = [0x1234_5678u32, 0x9ABC_DEF0, 0xDEAD_BEEF, 0xCAFE_BABE];
            let e3 = arr(veor3q_u32(reg(a), reg(b), reg(c)));
            for j in 0..4 {
                assert_eq!(e3[j], a[j] ^ b[j] ^ c[j]);
            }

            // Predicated load_masked_u32 / store_masked_u32
            let src = [10u32, 20, 30, 40];
            let mask = [u32::MAX, 0, u32::MAX, 0];
            assert_eq!(arr(load_masked_u32(src.as_ptr(), reg(mask))), [10, 0, 30, 0]);
            let mut dst = [99u32; 4];
            store_masked_u32(dst.as_mut_ptr(), reg([1, 2, 3, 4]), reg(mask));
            assert_eq!(dst, [1, 99, 3, 99]);

            // Predicated gather_u32 / scatter_u32 (inactive lanes hold out-of-bounds indices!)
            let table: [u32; 16] = core::array::from_fn(|i| (i as u32) * 11 + 5);
            let idx = [15u32, 0x7FFF_FFFF, 3, 0x7FFF_FFFF];
            let g = arr(gather_u32(table.as_ptr(), reg(idx), reg(mask)));
            assert_eq!(g, [table[15], 0, table[3], 0]);

            let mut out_tbl = [0u32; 16];
            scatter_u32(out_tbl.as_mut_ptr(), reg(idx), reg([111, 222, 333, 444]), reg(mask));
            assert_eq!(out_tbl[15], 111);
            assert_eq!(out_tbl[3], 333);
            assert_eq!(out_tbl.iter().filter(|&&x| x != 0).count(), 2);

            // Hardware stream compaction (`compact` + `cntp`)
            let vals = [100u32, 200, 300, 400];
            let (packed, cnt) = compact_u32(reg(vals), reg([0, u32::MAX, 0, u32::MAX]));
            assert_eq!(cnt, 2);
            assert_eq!(&arr(packed)[..2], &[200, 400]);
        }
    }
    // SAFETY: guarded by `super::available()`.
    unsafe { run() };
}
