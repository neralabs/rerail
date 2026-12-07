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

            // P7: HISTCNT conflict counts (duplicates, all-same, masked lanes)
            assert_eq!(arr(histcnt_u32(reg([5, 5, 2, 5]), reg([u32::MAX; 4]))), [1, 2, 1, 3]);
            assert_eq!(arr(histcnt_u32(reg([7, 7, 7, 7]), reg([u32::MAX, 0, u32::MAX, u32::MAX]))), [1, 0, 2, 3]);

            // P7: HISTCNT-accelerated histogram over skewed + uniform keys
            let keys: std::vec::Vec<u32> = (0..4099usize).map(|i| if i % 3 == 0 { 7 } else { ((i * 13 + 5) % 64) as u32 }).collect();
            let mut got_bins = std::vec![0u32; 64];
            let mut want_bins = std::vec![0u32; 64];
            histogram_u32_sve2(&mut got_bins, &keys);
            for &k in &keys {
                want_bins[k as usize] += 1;
            }
            assert_eq!(got_bins, want_bins, "SVE2 HISTCNT histogram mismatch");

            // P7: MATCH 16-byte x 16-delimiter hardware scanner
            let needles = *b"{}[]:,\"\n\r\t \\;()=";
            let sample = b"{\"k\": [1, 2], x}";
            let got_m = match_u8(core::arch::aarch64::vld1q_u8(sample.as_ptr()), core::arch::aarch64::vld1q_u8(needles.as_ptr()));
            let mut want_m = 0u16;
            for (j, &b) in sample.iter().enumerate() {
                if needles.contains(&b) {
                    want_m |= 1u16 << j;
                }
            }
            assert_eq!(got_m, want_m, "SVE2 MATCH mask mismatch");

            let text: std::vec::Vec<u8> = (0..16387usize).map(|i| b"{\"key\": [123, 456], \"val\": true}\n"[i % 33]).collect();
            let mut got_pos = std::vec![0u32; text.len()];
            let mut want_pos = std::vec::Vec::new();
            let n_got = scan_delimiters_u8_sve2(&text, &needles, &mut got_pos);
            for (idx, &b) in text.iter().enumerate() {
                if needles.contains(&b) {
                    want_pos.push(idx as u32);
                }
            }
            assert_eq!(&got_pos[..n_got], &want_pos[..], "SVE2 MATCH scanner positions mismatch");

            // P7: LDFF1B first-faulting load
            let buf: [u8; 32] = core::array::from_fn(|i| (i * 7 + 1) as u8);
            let (loaded, valid) = load_first_fault_u8(buf.as_ptr());
            assert_eq!(valid, 16);
            let loaded_arr: [u8; 16] = core::mem::transmute(loaded);
            assert_eq!(loaded_arr, &buf[..16]);

            // P7: CLASTB carry propagation (some active, none active)
            assert_eq!(clastb_u32(999, reg([10, 20, 30, 40]), reg([u32::MAX, 0, u32::MAX, 0])), 30);
            assert_eq!(clastb_u32(999, reg([10, 20, 30, 40]), reg([0, 0, 0, 0])), 999);
            assert_eq!(clastb_u32(999, reg([10, 20, 30, 40]), reg([0, 0, 0, u32::MAX])), 40);

            // Benchmarks for P7 on real SVE2 silicon
            use core::hint::black_box;
            use std::time::Instant;
            let iters = 200usize;
            let n_hist = 65_536usize;
            let hkeys: std::vec::Vec<u32> = (0..n_hist).map(|i| ((i * 2654435761) >> 24) as u32 & 255).collect();
            let mut hbins = std::vec![0u32; 256];
            let t0 = Instant::now();
            for _ in 0..iters {
                hbins.fill(0);
                for &k in black_box(&hkeys) {
                    hbins[k as usize] = hbins[k as usize].wrapping_add(1);
                }
                black_box(&hbins);
            }
            let sc_h = t0.elapsed().as_secs_f64();
            let t1 = Instant::now();
            for _ in 0..iters {
                hbins.fill(0);
                histogram_u32_sve2(black_box(&mut hbins), black_box(&hkeys));
            }
            let hw_h = t1.elapsed().as_secs_f64();
            let mb_h = (n_hist * 4 * iters) as f64 / 1e9;
            std::eprintln!("BENCH [SVE2] P7 HISTCNT histogram (256KB x {iters}): scalar={:.2} GB/s  hw={:.2} GB/s  speedup={:.2}x", mb_h / sc_h, mb_h / hw_h, sc_h / hw_h);

            let n_txt = 256 * 1024usize;
            let big_txt: std::vec::Vec<u8> = (0..n_txt).map(|i| b"{\"name\":\"rerail\",\"count\":42,\"ok\":true}\n"[i % 39]).collect();
            let mut pos_out = std::vec![0u32; n_txt];
            let t0 = Instant::now();
            let mut sc_cnt = 0usize;
            for _ in 0..iters {
                let mut w = 0usize;
                for (idx, &b) in black_box(&big_txt).iter().enumerate() {
                    if needles.contains(&b) {
                        pos_out[w] = idx as u32;
                        w += 1;
                    }
                }
                sc_cnt += w;
                black_box(&pos_out);
            }
            let sc_m = t0.elapsed().as_secs_f64();
            let t1 = Instant::now();
            let mut hw_cnt = 0usize;
            for _ in 0..iters {
                hw_cnt += scan_delimiters_u8_sve2(black_box(&big_txt), &needles, black_box(&mut pos_out));
            }
            let hw_m = t1.elapsed().as_secs_f64();
            assert_eq!(sc_cnt, hw_cnt);
            let gb_m = (n_txt * iters) as f64 / 1e9;
            std::eprintln!("BENCH [SVE2] P7 MATCH 16-delim scan (256KB x {iters}): scalar={:.2} GB/s  hw={:.2} GB/s  speedup={:.2}x", gb_m / sc_m, gb_m / hw_m, sc_m / hw_m);
        }
    }
    // SAFETY: guarded by `super::available()`.
    unsafe { run() };
}
