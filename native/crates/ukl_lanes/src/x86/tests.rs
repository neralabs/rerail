//! Each x86 operation held to its lanes' meaning (NEON's, `rerail_ukl_vec::rs`'s vocabulary), lane by lane, on
//! values that cross every edge (0, 1, the top bit, all ones, counts past 31 and negative ones); at each width the
//! processor has.

extern crate std;

use crate::each::vocabulary;

vocabulary!(avx2_operations_are_neons_at_8_lanes, avx2, 8, super::avx2);
vocabulary!(avx512_operations_are_neons_at_16_lanes, avx512, 16, super::avx512);

#[test]
fn p3_avx2_hardware_gather_and_masked_ops_match_scalar() {
    if !super::avx2() {
        return;
    }
    #[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
    unsafe fn run() {
        use super::avx2::*;
        unsafe {
            let src = [10u32, 20, 30, 40, 50, 60, 70, 80];
            let mask = [u32::MAX, 0, u32::MAX, u32::MAX, 0, 0, u32::MAX, 0];
            assert_eq!(arr(load_masked_u32(src.as_ptr(), reg(mask))), [10, 0, 30, 40, 0, 0, 70, 0]);
            let mut dst = [99u32; 8];
            store_masked_u32(dst.as_mut_ptr(), reg([1, 2, 3, 4, 5, 6, 7, 8]), reg(mask));
            assert_eq!(dst, [1, 99, 3, 4, 99, 99, 7, 99]);

            let table: [u32; 32] = core::array::from_fn(|i| (i as u32) * 13 + 7);
            let idx = [31u32, 0x7FFF_FFFF, 4, 19, 0x7FFF_FFFF, 0x7FFF_FFFF, 0, 0x7FFF_FFFF];
            assert_eq!(arr(gather_u32(table.as_ptr(), reg(idx), reg(mask))), [table[31], 0, table[4], table[19], 0, 0, table[0], 0]);

            let vals = [0u32, 1, 0xFFFF_FFFF, 0xA5A5_5A5A, 0x8000_0001, 0x1234_5678, 7, 0xF0F0_F0F0];
            assert_eq!(arr(vpopcntq_u32(reg(vals))), vals.map(u32::count_ones));
        }
    }
    unsafe { run() };
}

#[test]
fn p3_p10_avx512_hardware_gather_scatter_compress_popcnt_and_bench() {
    if !super::avx512() {
        return;
    }
    let has_vpopcnt = std::is_x86_feature_detected!("avx512vpopcntdq");
    #[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
    unsafe fn run(has_vpopcnt: bool) {
        use super::avx512::*;
        use core::hint::black_box;
        use std::time::Instant;
        unsafe {
            let src: [u32; 16] = core::array::from_fn(|i| (i as u32 + 1) * 10);
            let mask: [u32; 16] = core::array::from_fn(|i| if i % 3 != 1 { u32::MAX } else { 0 });
            let loaded = arr(load_masked_u32(src.as_ptr(), reg(mask)));
            for i in 0..16 {
                assert_eq!(loaded[i], if mask[i] != 0 { src[i] } else { 0 });
            }
            let mut dst = [77u32; 16];
            store_masked_u32(dst.as_mut_ptr(), reg(src), reg(mask));
            for i in 0..16 {
                assert_eq!(dst[i], if mask[i] != 0 { src[i] } else { 77 });
            }

            let table: [u32; 64] = core::array::from_fn(|i| (i as u32) * 19 + 3);
            let idx: [u32; 16] = core::array::from_fn(|i| if mask[i] != 0 { ((i * 5) % 64) as u32 } else { 0x7FFF_FFFF });
            let g = arr(gather_u32(table.as_ptr(), reg(idx), reg(mask)));
            for i in 0..16 {
                assert_eq!(g[i], if mask[i] != 0 { table[idx[i] as usize] } else { 0 });
            }

            let mut out_tbl = [0u32; 64];
            scatter_u32(out_tbl.as_mut_ptr(), reg(idx), reg(src), reg(mask));
            for i in 0..16 {
                if mask[i] != 0 {
                    assert_eq!(out_tbl[idx[i] as usize], src[i]);
                }
            }

            // Hardware stream compaction (vpcompressd)
            let (packed, cnt) = compact_u32(reg(src), reg(mask));
            let expected: std::vec::Vec<u32> = (0..16).filter(|&i| mask[i] != 0).map(|i| src[i]).collect();
            assert_eq!(cnt as usize, expected.len());
            assert_eq!(&arr(packed)[..cnt as usize], &expected[..]);

            // P10 native k-mask blend / any / all
            let b = [5u32; 16];
            let blended = arr(vblendm_u32(reg(mask), reg(src), reg(b)));
            for i in 0..16 {
                assert_eq!(blended[i], if mask[i] != 0 { src[i] } else { 5 });
            }
            assert!(vanyq_u32(reg(mask)));
            assert!(!vanyq_u32(reg([0; 16])));
            assert!(vallq_u32(reg([u32::MAX; 16])));
            assert!(!vallq_u32(reg(mask)));

            // Benchmarks: AVX-512 gather, vpcompressd, and vpopcntd vs scalar
            let n = 65_536usize;
            let iters = 200usize;
            let big_tbl: std::vec::Vec<u32> = (0..4096u32).map(|i| i.wrapping_mul(0x9E37_79B9)).collect();
            let big_idx: std::vec::Vec<u32> = (0..n).map(|i| ((i * 37 + 13) & 4095) as u32).collect();
            let big_mask: std::vec::Vec<u32> = (0..n).map(|i| if (i * 7 + 1) % 3 != 0 { u32::MAX } else { 0 }).collect();
            let mut big_out = std::vec![0u32; n];

            let t0 = Instant::now();
            for _ in 0..iters {
                for j in 0..n {
                    big_out[j] = if big_mask[j] != 0 { big_tbl[big_idx[j] as usize] } else { 0 };
                }
                black_box(&big_out);
            }
            let sc_g = t0.elapsed().as_secs_f64();
            let t1 = Instant::now();
            for _ in 0..iters {
                let mut j = 0;
                while j + 16 <= n {
                    let v = gather_u32(big_tbl.as_ptr(), vld1q_u32(big_idx.as_ptr().add(j)), vld1q_u32(big_mask.as_ptr().add(j)));
                    vst1q_u32(big_out.as_mut_ptr().add(j), v);
                    j += 16;
                }
                black_box(&big_out);
            }
            let hw_g = t1.elapsed().as_secs_f64();
            let gb = (n * 4 * iters) as f64 / 1e9;
            std::eprintln!("BENCH [AVX-512] P3 vpgatherdd (256KB x {iters}): scalar={:.2} GB/s  hw={:.2} GB/s  speedup={:.2}x", gb / sc_g, gb / hw_g, sc_g / hw_g);

            let t0 = Instant::now();
            let mut sc_c = 0usize;
            for _ in 0..iters {
                let mut w = 0;
                for j in 0..n {
                    if big_mask[j] != 0 {
                        big_out[w] = big_idx[j];
                        w += 1;
                    }
                }
                sc_c += w;
                black_box(&big_out);
            }
            let sc_cmp = t0.elapsed().as_secs_f64();
            let t1 = Instant::now();
            let mut hw_c = 0usize;
            for _ in 0..iters {
                let mut w = 0usize;
                let mut j = 0;
                while j + 16 <= n {
                    let (p, c) = compact_u32(vld1q_u32(big_idx.as_ptr().add(j)), vld1q_u32(big_mask.as_ptr().add(j)));
                    vst1q_u32(big_out.as_mut_ptr().add(w), p);
                    w += c as usize;
                    j += 16;
                }
                hw_c += w;
                black_box(&big_out);
            }
            let hw_cmp = t1.elapsed().as_secs_f64();
            assert_eq!(sc_c, hw_c);
            std::eprintln!("BENCH [AVX-512] P3 vpcompressd (256KB x {iters}): scalar={:.2} GB/s  hw={:.2} GB/s  speedup={:.2}x", gb / sc_cmp, gb / hw_cmp, sc_cmp / hw_cmp);

            if has_vpopcnt {
                run_vpopcnt(&big_idx, &mut big_out, iters);
            }
        }
    }
    #[target_feature(enable = "avx512f,avx512vpopcntdq")]
    unsafe fn run_vpopcnt(src: &[u32], dst: &mut [u32], iters: usize) {
        use super::avx512::*;
        use core::hint::black_box;
        use std::time::Instant;
        let n = src.len();
        unsafe {
            let v0 = vld1q_u32(src.as_ptr());
            assert_eq!(arr(vpopcntdq_u32(v0)), arr(v0).map(u32::count_ones));
            let t0 = Instant::now();
            for _ in 0..iters {
                let mut j = 0;
                while j + 16 <= n {
                    let v = vld1q_u32(src.as_ptr().add(j));
                    vst1q_u32(dst.as_mut_ptr().add(j), vpaddlq_u16(vpaddlq_u8(vcntq_u8(v))));
                    j += 16;
                }
                black_box(&dst);
            }
            let lut_t = t0.elapsed().as_secs_f64();
            let t1 = Instant::now();
            for _ in 0..iters {
                let mut j = 0;
                while j + 16 <= n {
                    let v = vld1q_u32(src.as_ptr().add(j));
                    vst1q_u32(dst.as_mut_ptr().add(j), vpopcntdq_u32(v));
                    j += 16;
                }
                black_box(&dst);
            }
            let hw_t = t1.elapsed().as_secs_f64();
            let gb = (n * 8 * iters) as f64 / 1e9;
            std::eprintln!("BENCH [AVX-512] P3 vpopcntd vs vpshufb-LUT (512KB x {iters}): lut={:.2} GB/s  vpopcntd={:.2} GB/s  speedup={:.2}x", gb / lut_t, gb / hw_t, lut_t / hw_t);
        }
    }
    unsafe { run(has_vpopcnt) };
}
