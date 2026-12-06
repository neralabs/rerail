//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `order_fences_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c429d0a622b1b06(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: R<1>;
	let mut v125: R<2>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	v4 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v4, v100);
			v102 = bic_r(v4, v101);
			v103 = any(&v102);
			if v103 {
				v105 = fla((cx.fp as u64).wrapping_add(19968), 144);
				v106 = fla((cx.fp as u64).wrapping_add(24576), 144);
				ic38b902d6f53baaf(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v102, v53, v67, v70);
				v108 = fla((cx.fp as u64).wrapping_add(44544), 144);
				cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v102, 144);
				v110 = add64(v105, splat64(0u64 as u64));
				cpy(at((cx.fp as u64).wrapping_add(19968).wrapping_add(0u64), iota(0), 144), at((cx.fp as u64).wrapping_add(24576).wrapping_add(0u64), iota(0), 144), &v102, 80);
				v114 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(80u64)) as *const u8, iota(0), 144);
				v116 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(120u64)) as *const u8, iota(0), 144);
				v118 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(124u64)) as *const u8, iota(0), 144);
				v120 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v102, v53, v120);
				v123 = add_r(v118, mul_r(splat(8u32 as u32), v93));
				v125 = add64(splat64(v121 as u64), cat_w(v123, R([vdupq_n_u32(0); 1])));
				v128 = add_r(v116, mul_r(mul_r(splat(4u32 as u32), v93), splat(64u32 as u32)));
				v131 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v102, v128), 1);
				v132 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v102, v105, v131, v114);
				stg_u64_o((0u64.wrapping_add((v121 as u64))) as *mut u8, v123, 1, v102, v132);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `k0_pass_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c8aa0c00f1462e5(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i0034ef07abcc3fd0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7caa12d1a3f24fa3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v26 = and_r(v23, splat(((!a3.wrapping_sub(1u32))) as u32));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 1]));
			v30 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v27, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 16]; let xs = words1(v18); let ys = words1(add_r(v26, a2)); let b = bits(&v36); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `member_kills_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7caafe405fdaeaf0(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v1 = k;
		v8 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
		v9 = v8;
		v10 = and_r(v1, v9);
		v11 = bic_r(v1, v9);
		v13 = lda_u32(add64(a0, splat64(48u64 as u64)), v10);
		v15 = lda_u32(add64(a0, splat64(44u64 as u64)), v10);
		v16 = sub_r(v13, v15);
		v17 = any(&v11);
		if v17 {
			v19 = add64(a0, splat64(16u64 as u64));
			v20 = lda_u64(v19, v11);
			v21 = i2b8b5ca8e39c3831(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, v20);
			v22 = lda_u64(v19, v11);
			v24 = lda_u32_o(add64(v22, splat64(8u64 as u64)), v11);
			v26 = bsl_r(v11, sub_r(v21, v24), v16);
			v29 = v26;
			break 'b3;
		} else {
			v29 = v16;
			break 'b3;
		}
	}
	return v29;
}

/// `wv_claimant`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d0f8edc0925a78a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v29: u32;
	let mut v66: R<1>;
	let mut v34: u32;
	let mut v38: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	'b3: {
		v1 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v29 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_mul(a8).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v29.wrapping_shr(28u32 as u32) != 6u32)) {
			v66 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v34 = i33abf43379733c2c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a1, a4, a6, a8, a9);
			if ((v34 == 4294967295u32)) {
				v66 = splat(4294967295u32 as u32);
				break 'b3;
			} else {
				v38 = (((v21 as u64)) as *const u32).read_unaligned();
				v45 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v38.wrapping_mul(a8).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v46 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a1, v45, a9);
				v47 = ic7ee98a967cc9d39(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a1, a4, a6, a8, a9, a10);
				v48 = ib60465aa45942f4b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v46, v47, a9, a10);
				v49 = cne_r(v48, splat(4294967295u32 as u32));
				v50 = v49;
				v51 = and_r(v1, v50);
				v55 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v48), splat(0u32 as u32))));
				v58 = ldg_u32_o(base_on(&v51, 0u64.wrapping_add((a7 as u64))), ix_on(v51, v55), 1);
				v62 = and_r(v49, ceq_r(v58, splat(a8.wrapping_add(1u32) as u32)));
				v63 = bic_r(v1, v62);
				v64 = bsl_r(v63, splat(4294967295u32 as u32), v48);
				v66 = v64;
				break 'b3;
			}
		}
	}
	return v66;
}

/// `consolidate_ranges_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d109e2e14fc270c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v63: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v60: u32;
	'b3: {
		v2 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14080);
		if948a0a311911c3c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, true);
		v14 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		v18 = (((v12.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v19 = (cx.fp as u64).wrapping_add(20736);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v21);
		v23 = (cx.fp as u64).wrapping_add(22784);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v22, v18);
		v25 = (cx.fp as u64).wrapping_add(42496);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v28 = (((v20 as u64)) as *const u32).read_unaligned();
		v29 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v28);
		v30 = (cx.fp as u64).wrapping_add(39424);
		core::ptr::copy((v19 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0u32)) {
			v63 = 0u32;
			break 'b3;
		} else {
			v38 = (cx.fp as u64).wrapping_add(39424);
			core::ptr::copy((v11 as u64) as *const u8, (v38 as u64) as *mut u8, 208);
			v40 = (cx.fp as u64).wrapping_add(39608);
			v41 = (((v40 as u64)) as *const u64).read_unaligned();
			v43 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v43.wrapping_add(8u32);
			v45 = (cx.fp as u64).wrapping_add(25088);
			i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v11);
			v47 = (cx.fp as u64).wrapping_add(54784);
			core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 216);
			v49 = (((v45 as u64)) as *const u32).read_unaligned();
			v50 = (cx.fp as u64).wrapping_add(32000);
			i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v11);
			core::ptr::copy((v47 as u64) as *const u8, (v50 as u64) as *mut u8, 216);
			v54 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v55 = v49.wrapping_add(v54);
			core::ptr::copy((v19 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
			v57 = (((v30 as u64)) as *const u64).read_unaligned();
			v59 = (((v57.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v60 = v55.wrapping_mul(v59);
			if ((v44 > v60)) {
				v63 = v44;
				break 'b3;
			} else {
				v63 = v60;
				break 'b3;
			}
		}
	}
	return v63;
}

/// `replaced_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d6fc71013f236f5(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v17: i64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v76: R<1>;
	let mut v160: R<1>;
	let mut v202: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v162: u32;
	let mut v167: u64;
	let mut v168: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v163: R<2>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v181: u32;
	let mut v224: R<1>;
	let mut v123: R<2>;
	let mut v106: R<1>;
	let mut v149: R<1>;
	let mut v230: R<2>;
	let mut v234: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v236: u32;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v128: R<1>;
	let mut v245: bool;
	let mut v238: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v318: u32;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v141: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v262: R<1>;
	let mut v263: R<2>;
	let mut v334: R<1>;
	let mut v335: R<2>;
	let mut v396: R<1>;
	let mut v269: R<1>;
	let mut v270: R<2>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v398: u32;
	let mut v403: R<1>;
	let mut v405: u64;
	let mut v406: R<1>;
	let mut v289: R<2>;
	let mut v272: R<1>;
	let mut v315: R<1>;
	let mut v359: R<2>;
	let mut v342: R<1>;
	let mut v385: u32;
	let mut v399: R<1>;
	let mut v400: R<2>;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v276: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v293: u64;
	let mut v294: R<1>;
	let mut v344: R<1>;
	let mut v345: u32;
	let mut v346: R<2>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: u64;
	let mut v364: R<1>;
	let mut v419: u32;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v307: u32;
	let mut v377: u32;
	'b5: {
		v2 = k;
		v17 = 0i64;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v21 = mul_r(splat(4u32 as u32), a3);
		v22 = cat_w(v21, R([vdupq_n_u32(0); 1]));
		v26 = ld_u32((0u64.wrapping_add((v20 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v21), 1);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = ld_u32((0u64.wrapping_add((v33 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v30, v21), 1);
				v39 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v40 = and_r(v30, v39);
				v41 = any(&v40);
				if v41 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v41 {
									v61 = fla((cx.fp as u64).wrapping_add(7680), 352);
									v62 = fla((cx.fp as u64).wrapping_add(18944), 352);
									i9efba2ecf4d6cba3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v40, a0, a1, a2, a3, a5);
									v64 = fla((cx.fp as u64).wrapping_add(60928), 352);
									cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(60928), &v40, 352);
									cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(18944), &v40, 352);
									v67 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v40, v61);
									(v70, v71, v72, v73) = (v40, v67, splat(0u32 as u32), splat64(v17 as u64));
									'l18: loop {
										'b31: {
											v74 = any(&v70);
											if v74 {
												v82 = cne_r(v71, splat(4294967295u32 as u32));
												v83 = and_r(v70, v82);
												v84 = any(&v83);
												if v84 {
													'b45: {
														v87 = i449912b6ee87634f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v83, a0, a1, v71, a2, a3, a5);
														v88 = v87;
														v89 = and_r(v83, v88);
														v90 = any(&v89);
														if v90 {
															'b54: {
																if ((a6 != 0u64)) {
																	'b63: {
																		if v90 {
																			if ((0u32 < a4)) {
																				(v108, v109, v110) = (v89, 0u32, v73);
																				'l69: loop {
																					v111 = add_r(a7, v72);
																					v112 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v108, splat64(a0 as u64), splat(a1 as u32), v71);
																					v113 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i041c58e0c8e8c4e3(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v108, splat64(a0 as u64), v112);
																					v115 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v108, 80);
																					v117 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v108, v113, v71, splat(v109 as u32));
																					v118 = bsl_w(v108, v117, v110);
																					i4f95ddbc5201ccce(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v108, a6, v111, v109, v118);
																					v120 = bic_r(v108, v29);
																					v121 = any(&v120);
																					if v121 {
																						v141 = v109.wrapping_add(1u32);
																						if v121 {
																							if ((v141 < a4)) {
																								(v108, v109, v110) = (v120, v141, v118);
																								continue 'l69;
																							} else {
																								v123 = v118;
																								break 'b63;
																							}
																						} else {
																							v123 = v118;
																							break 'b63;
																						}
																					} else {
																						v123 = v118;
																						break 'b63;
																					}
																				}
																			} else {
																				v123 = v73;
																				break 'b63;
																			}
																		} else {
																			v123 = v73;
																			break 'b63;
																		}
																	}
																	v124 = bic_r(v89, v29);
																	v125 = add_r(a7, v72);
																	v127 = (((base_on(&v124, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v128 = mul_r(splat(4u32 as u32), v125);
																	{ let i = words1(v128); stj_u32(v124, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v127 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	iafe25a05c1adb01b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v124, a6, v125, (-1i64 as i32));
																	(v103, v104) = (v124, v123);
																	break 'b54;
																} else {
																	(v103, v104) = (v89, v73);
																	break 'b54;
																}
															}
															v106 = bsl_r(v103, add_r(v72, splat(1u32 as u32)), v72);
															(v96, v97) = (v106, v104);
															break 'b45;
														} else {
															(v96, v97) = (v72, v73);
															break 'b45;
														}
													}
													v98 = bic_r(v83, v29);
													v99 = any(&v98);
													if v99 {
														v149 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v98, v61);
														(v70, v71, v72, v73) = (v98, v149, v96, v97);
														continue 'l18;
													} else {
														v76 = v96;
														break 'b31;
													}
												} else {
													v76 = v72;
													break 'b31;
												}
											} else {
												v76 = v72;
												break 'b31;
											}
										}
										v77 = bic_r(v40, v29);
										v78 = bsl_r(v77, v76, splat(0u32 as u32));
										v79 = orr_r(v29, v77);
										(v49, v50) = (v79, v78);
										break 'b8;
									}
								} else {
									(v49, v50) = (v29, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v54 = orr_r(v29, v40);
					(v49, v50) = (v54, splat(0u32 as u32));
					break 'b8;
				} else {
					(v49, v50) = (v29, splat(0u32 as u32));
					break 'b8;
				}
			}
			v51 = bic_r(v30, v49);
			v52 = any(&v51);
			if v52 {
				if ((a1 == 4294967295u32)) {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v162 = 0u32;
										'l39: loop {
											v163 = i7e1163f124135628(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a2, a3, v162);
											i4f95ddbc5201ccce(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a6, a7, v162, v163);
											if v52 {
												v181 = v162.wrapping_add(1u32);
												if v52 {
													if ((v181 < a4)) {
														v162 = v181;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v167 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v168 = mul_r(splat(4u32 as u32), a7);
							stg_u32_o((0u64.wrapping_add((v167 as u64)).wrapping_add((a6 as u64))) as *mut u8, v168, 1, v51, splat((1i64 as i32) as u32));
							iafe25a05c1adb01b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v160 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v160;
					break 'b5;
				} else {
					if v52 {
						v189 = fla((cx.fp as u64).wrapping_add(7424), 352);
						v190 = fla((cx.fp as u64).wrapping_add(18688), 352);
						i9efba2ecf4d6cba3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a0, a1, a2, a3, a5);
						v192 = fla((cx.fp as u64).wrapping_add(60928), 352);
						cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(60928), &v51, 352);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(18688), &v51, 352);
						v195 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, v189);
						(v198, v199, v200, v201) = (v51, v195, v50, v49);
						'l28: loop {
							'b42: {
								v202 = any(&v198);
								if v202 {
									v210 = cne_r(v199, splat(4294967295u32 as u32));
									v211 = and_r(v198, v210);
									v212 = any(&v211);
									if v212 {
										v215 = i449912b6ee87634f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v211, a0, a1, v199, a2, a3, a4);
										v216 = v215;
										v217 = and_r(v211, v216);
										v218 = bsl_r(v217, splat(0u32 as u32), v200);
										v219 = orr_r(v201, v217);
										v220 = bic_r(v211, v219);
										v221 = any(&v220);
										if v221 {
											v224 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v220, v189);
											(v198, v199, v200, v201) = (v220, v224, v218, v219);
											continue 'l28;
										} else {
											(v204, v205) = (v219, v218);
											break 'b42;
										}
									} else {
										(v204, v205) = (v201, v200);
										break 'b42;
									}
								} else {
									(v204, v205) = (v201, v200);
									break 'b42;
								}
							}
							v206 = bic_r(v51, v204);
							v207 = any(&v206);
							if v207 {
								'b74: {
									if ((a5 > 0u32)) {
										v230 = fla((cx.fp as u64).wrapping_add(30208), 352);
										i9efba2ecf4d6cba3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v206, a0, a1, a2, a3, a5);
										cpyb((cx.fp as u64).wrapping_add(30208), (cx.fp as u64).wrapping_add(60928), &v206, 352);
										cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(30208), &v206, 352);
										v234 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v206, v189);
										(v241, v242, v243, v244) = (v206, v234, splat(0u32 as u32), splat64(v17 as u64));
										'l66: loop {
											v245 = any(&v241);
											if v245 {
												v248 = cne_r(v242, splat(4294967295u32 as u32));
												v249 = and_r(v241, v248);
												v250 = any(&v249);
												if v250 {
													'b95: {
														v253 = i449912b6ee87634f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v249, a0, a1, v242, a2, a3, a5);
														v254 = v253;
														v255 = and_r(v249, v254);
														v256 = any(&v255);
														if v256 {
															'b104: {
																if ((a6 != 0u64)) {
																	'b115: {
																		if v256 {
																			if ((0u32 < a4)) {
																				(v274, v275, v276) = (v255, 0u32, v244);
																				'l123: loop {
																					v277 = add_r(a7, v243);
																					v278 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v274, splat64(a0 as u64), splat(a1 as u32), v242);
																					v279 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i041c58e0c8e8c4e3(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v274, splat64(a0 as u64), v278);
																					v281 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v274, 80);
																					v283 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v274, v279, v242, splat(v275 as u32));
																					v284 = bsl_w(v274, v283, v276);
																					i4f95ddbc5201ccce(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v274, a6, v277, v275, v284);
																					v286 = bic_r(v274, v204);
																					v287 = any(&v286);
																					if v287 {
																						v307 = v275.wrapping_add(1u32);
																						if v287 {
																							if ((v307 < a4)) {
																								(v274, v275, v276) = (v286, v307, v284);
																								continue 'l123;
																							} else {
																								v289 = v284;
																								break 'b115;
																							}
																						} else {
																							v289 = v284;
																							break 'b115;
																						}
																					} else {
																						v289 = v284;
																						break 'b115;
																					}
																				}
																			} else {
																				v289 = v244;
																				break 'b115;
																			}
																		} else {
																			v289 = v244;
																			break 'b115;
																		}
																	}
																	v290 = bic_r(v255, v204);
																	v291 = add_r(a7, v243);
																	v293 = (((base_on(&v290, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v294 = mul_r(splat(4u32 as u32), v291);
																	{ let i = words1(v294); stj_u32(v290, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v293 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	iafe25a05c1adb01b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v290, a6, v291, (-1i64 as i32));
																	(v269, v270) = (v290, v289);
																	break 'b104;
																} else {
																	(v269, v270) = (v255, v244);
																	break 'b104;
																}
															}
															v272 = bsl_r(v269, add_r(v243, splat(1u32 as u32)), v243);
															(v262, v263) = (v272, v270);
															break 'b95;
														} else {
															(v262, v263) = (v243, v244);
															break 'b95;
														}
													}
													v264 = bic_r(v249, v204);
													v265 = any(&v264);
													if v265 {
														v315 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v264, v189);
														(v241, v242, v243, v244) = (v264, v315, v262, v263);
														continue 'l66;
													} else {
														v238 = v262;
														break 'b74;
													}
												} else {
													v238 = v243;
													break 'b74;
												}
											} else {
												v238 = v243;
												break 'b74;
											}
										}
									} else {
										v236 = if969266e142d9e14(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v206, a0, a1);
										if v207 {
											if ((0u32 < v236)) {
												(v318, v319, v320) = (0u32, splat(0u32 as u32), splat64(v17 as u64));
												'l79: loop {
													'b98: {
														v321 = i0b6ea3be19ae9ba0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v206, a0, a1, v318);
														v322 = v321;
														v323 = and_r(v206, v322);
														v324 = any(&v323);
														if v324 {
															'b109: {
																if ((a6 != 0u64)) {
																	'b118: {
																		if v324 {
																			if ((0u32 < a4)) {
																				(v344, v345, v346) = (v323, 0u32, v320);
																				'l124: loop {
																					v347 = add_r(a7, v319);
																					v348 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v344, splat64(a0 as u64), splat(a1 as u32), splat(v318 as u32));
																					v349 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i041c58e0c8e8c4e3(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v344, splat64(a0 as u64), v348);
																					v351 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v344, 80);
																					v353 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v344, v349, splat(v318 as u32), splat(v345 as u32));
																					v354 = bsl_w(v344, v353, v346);
																					i4f95ddbc5201ccce(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v344, a6, v347, v345, v354);
																					v356 = bic_r(v344, v204);
																					v357 = any(&v356);
																					if v357 {
																						v377 = v345.wrapping_add(1u32);
																						if v357 {
																							if ((v377 < a4)) {
																								(v344, v345, v346) = (v356, v377, v354);
																								continue 'l124;
																							} else {
																								v359 = v354;
																								break 'b118;
																							}
																						} else {
																							v359 = v354;
																							break 'b118;
																						}
																					} else {
																						v359 = v354;
																						break 'b118;
																					}
																				}
																			} else {
																				v359 = v320;
																				break 'b118;
																			}
																		} else {
																			v359 = v320;
																			break 'b118;
																		}
																	}
																	v360 = bic_r(v323, v204);
																	v361 = add_r(a7, v319);
																	v363 = (((base_on(&v360, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v364 = mul_r(splat(4u32 as u32), v361);
																	{ let i = words1(v364); stj_u32(v360, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v363 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	iafe25a05c1adb01b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v360, a6, v361, (-1i64 as i32));
																	(v339, v340) = (v360, v359);
																	break 'b109;
																} else {
																	(v339, v340) = (v323, v320);
																	break 'b109;
																}
															}
															v342 = bsl_r(v339, add_r(v319, splat(1u32 as u32)), v319);
															(v334, v335) = (v342, v340);
															break 'b98;
														} else {
															(v334, v335) = (v319, v320);
															break 'b98;
														}
													}
													if v207 {
														v385 = v318.wrapping_add(1u32);
														if v207 {
															if ((v385 < v236)) {
																(v318, v319, v320) = (v385, v334, v335);
																continue 'l79;
															} else {
																v238 = v334;
																break 'b74;
															}
														} else {
															v238 = v334;
															break 'b74;
														}
													} else {
														v238 = v334;
														break 'b74;
													}
												}
											} else {
												v238 = splat(0u32 as u32);
												break 'b74;
											}
										} else {
											v238 = splat(0u32 as u32);
											break 'b74;
										}
									}
								}
								'b90: {
									if ((a6 != 0u64)) {
										'b101: {
											if v207 {
												if ((0u32 < a4)) {
													v398 = 0u32;
													'l112: loop {
														v399 = add_r(a7, v238);
														v400 = i7e1163f124135628(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v206, a2, a3, v398);
														i4f95ddbc5201ccce(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v206, a6, v399, v398, v400);
														if v207 {
															v419 = v398.wrapping_add(1u32);
															if v207 {
																if ((v419 < a4)) {
																	v398 = v419;
																	continue 'l112;
																} else {
																	break 'b101;
																}
															} else {
																break 'b101;
															}
														} else {
															break 'b101;
														}
													}
												} else {
													break 'b101;
												}
											} else {
												break 'b101;
											}
										}
										v403 = add_r(a7, v238);
										v405 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v406 = mul_r(splat(4u32 as u32), v403);
										stg_u32_o((0u64.wrapping_add((v405 as u64)).wrapping_add((a6 as u64))) as *mut u8, v406, 1, v206, splat((1i64 as i32) as u32));
										iafe25a05c1adb01b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v206, a6, v403, (1i64 as i32));
										break 'b90;
									} else {
										break 'b90;
									}
								}
								v396 = bsl_r(v206, add_r(v238, splat(1u32 as u32)), v205);
								v44 = v396;
								break 'b5;
							} else {
								v44 = v205;
								break 'b5;
							}
						}
					} else {
						v44 = v50;
						break 'b5;
					}
				}
			} else {
				v44 = v50;
				break 'b5;
			}
		} else {
			v44 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v44;
}

/// `atom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d966e44fdb39bd9(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v2: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: bool;
	let mut v32: bool;
	let mut v35: bool;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v89: u64;
	let mut v92: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u64;
	let mut v58: bool;
	let mut v94: u64;
	let mut v62: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v67: bool;
	let mut v82: bool;
	let mut v85: bool;
	let mut v69: u32;
	let mut v70: u32;
	'b3: {
		v2 = k;
		v13 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = (cx.fp as u64).wrapping_add(1280);
		(((v14 as u64)) as *mut u32).write_unaligned(v13);
		v16 = (cx.fp as u64).wrapping_add(1536);
		v17 = i2a740780a5f8552e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v14, v16);
		v18 = (v17 != 0u32);
		if v18 {
			v32 = (v17 != 4294967295u32);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v18;
			break 'b3;
		}
	}
	'b7: {
		if v35 {
			(v20, v21, v22, v23) = (v17, 0u32, 0u64, 2611923443488327891u64);
			'l6: loop {
				'b13: {
					if ((0u32 < v20)) {
						(v39, v40, v41, v42) = (0u32, v21, v22, v23);
						'l12: loop {
							'b19: {
								v43 = (((v16 as u64)) as *const u32).read_unaligned();
								v47 = (((v43.wrapping_shr(8u32.wrapping_mul(v39) as u32) & 255u32)) as u64);
								v48 = v40.checked_rem(8u32).unwrap_or(0);
								v52 = (v41 | v47.wrapping_shl(((8u32.wrapping_mul(v48) as u64)) as u32));
								if ((v48 == 7u32)) {
									v62 = idb39f4477f1b0bde(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v42, v52);
									(v65, v66) = (0u64, v62);
									break 'b19;
								} else {
									(v65, v66) = (v52, v42);
									break 'b19;
								}
							}
							v67 = any(&v2);
							if v67 {
								v69 = v39.wrapping_add(1u32);
								v70 = v40.wrapping_add(1u32);
								if v67 {
									if ((v69 < v20)) {
										(v39, v40, v41, v42) = (v69, v70, v65, v66);
										continue 'l12;
									} else {
										(v55, v56, v57) = (v70, v65, v66);
										break 'b13;
									}
								} else {
									(v55, v56, v57) = (v70, v65, v66);
									break 'b13;
								}
							} else {
								(v55, v56, v57) = (v40, v65, v66);
								break 'b13;
							}
						}
					} else {
						(v55, v56, v57) = (v21, v22, v23);
						break 'b13;
					}
				}
				v58 = any(&v2);
				if v58 {
					'b24: {
						v78 = i2a740780a5f8552e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v14, v16);
						v79 = (v78 != 0u32);
						if v79 {
							v82 = (v78 != 4294967295u32);
							v85 = v82;
							break 'b24;
						} else {
							v85 = v79;
							break 'b24;
						}
					}
					if v85 {
						(v20, v21, v22, v23) = (v78, v55, v56, v57);
						continue 'l6;
					} else {
						(v26, v27, v28) = (v55, v57, v56);
						break 'b7;
					}
				} else {
					(v26, v27, v28) = (v55, v57, v56);
					break 'b7;
				}
			}
		} else {
			(v26, v27, v28) = (0u32, 2611923443488327891u64, 0u64);
			break 'b7;
		}
	}
	'b14: {
		if ((v26.checked_rem(8u32).unwrap_or(0) != 0u32)) {
			v89 = idb39f4477f1b0bde(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v27, v28);
			v92 = v89;
			break 'b14;
		} else {
			v92 = v27;
			break 'b14;
		}
	}
	v94 = idb39f4477f1b0bde(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v92, ((v26 as u64)));
	return v94;
}

/// `phase_encruns`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dad945969ccebfc(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v19: i64;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v97: u64;
	let mut v98: u32;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v163: R<1>;
	'b3: {
		v1 = k;
		v19 = 0i64;
		v21 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(292u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v30 = a0.wrapping_add(240u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		if ((v21 > 1u32)) {
			v36 = v21;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	'b6: {
		v37 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(splat(v36 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v38 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(splat(v36 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v39 = fla((cx.fp as u64).wrapping_add(12288), 32);
		v40 = add_r(splat(v23 as u32), v37);
		v41 = fla((cx.fp as u64).wrapping_add(13312), 32);
		i3deb48645ceba592(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v30, v40, 0u32, 0u32);
		v43 = fla((cx.fp as u64).wrapping_add(22016), 32);
		cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(22016), &v1, 32);
		cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v1, 32);
		v46 = mul_r(splat(4u32 as u32), v37);
		v49 = add_r(splat(v25 as u32), mul_r(v46, splat(v27.wrapping_add(1u32) as u32)));
		v52 = add_r(splat(v29 as u32), mul_r(mul_r(splat(8u32 as u32), v37), splat(v27 as u32)));
		v54 = ceq_r(v38, splat(0u32 as u32));
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			v58 = (cx.fp as u64).wrapping_add(16896);
			core::ptr::copy((v30 as u64) as *const u8, (v58 as u64) as *mut u8, 104);
			v60 = (cx.fp as u64).wrapping_add(16936);
			v61 = (((v60 as u64)) as *const u32).read_unaligned();
			v62 = (cx.fp as u64).wrapping_add(16992);
			v63 = (((v62 as u64)) as *const u32).read_unaligned();
			v70 = add_r(add_r(splat(v61 as u32), mul_r(add_r(mul_r(add_r(mul_r(v40, splat(v63 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
			v73 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v55, v70), 1);
			v75 = add_r(v49, mul_r(splat(4u32 as u32), v73));
			stg_u32_o((0u64.wrapping_add((v31 as u64))) as *mut u8, v75, 1, v55, splat(v27 as u32));
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v81 = mul_r(v38, splat(128u32 as u32));
	v82 = add_r(v81, splat(128u32 as u32));
	v84 = clt_r(splat(v27 as u32), v82);
	v85 = bic_r(v1, v84);
	v86 = bsl_r(v85, v82, splat(v27 as u32));
	v88 = cge_r(v81, v86);
	v89 = and_r(v1, v88);
	v90 = bic_r(v1, v89);
	v91 = any(&v90);
	if v91 {
		'b11: {
			v93 = (cx.fp as u64).wrapping_add(16896);
			core::ptr::copy((v30 as u64) as *const u8, (v93 as u64) as *mut u8, 104);
			v95 = (cx.fp as u64).wrapping_add(16932);
			v96 = (((v95 as u64)) as *const u32).read_unaligned();
			v97 = (cx.fp as u64).wrapping_add(16984);
			v98 = (((v97 as u64)) as *const u32).read_unaligned();
			v105 = add_r(add_r(splat(v96 as u32), mul_r(add_r(mul_r(add_r(mul_r(v40, splat(v98 as u32)), v38), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32));
			v108 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v90, v105), 1);
			v110 = cgt_r(v81, splat(0u32 as u32));
			v111 = and_r(v90, v110);
			v112 = bic_r(v90, v110);
			v113 = any(&v111);
			if v113 {
				v117 = i122b7739e3fcb6a5(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v111, splat64(a0 as u64), v39, sub_r(v81, splat(1u32 as u32)));
				v120 = v117;
				break 'b11;
			} else {
				v120 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v121 = bsl_w(v112, splat64((0i64 as i64) as u64), v120);
		(v123, v124, v125, v126) = (v90, v81, v121, v108);
		'l12: loop {
			v127 = any(&v123);
			if v127 {
				v130 = clt_r(v124, v86);
				v131 = and_r(v123, v130);
				v132 = any(&v131);
				if v132 {
					'b19: {
						v135 = ieb740741009d0e85(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v131, a0, v39, v124);
						v136 = ceq_r(v124, splat(0u32 as u32));
						v139 = orr_r(v136, ne64(v135, v125));
						v140 = and_r(v131, v139);
						v141 = any(&v140);
						if v141 {
							v145 = add_r(v49, mul_r(splat(4u32 as u32), v126));
							{ let i = words1(v145); stj_u32(v140, v124, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v150 = add_r(v52, mul_r(splat(8u32 as u32), v126));
							{ let i = words1(v150); stj_u64(v140, v135, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v155 = bsl_r(v140, add_r(v126, splat(1u32 as u32)), v126);
							v158 = v155;
							break 'b19;
						} else {
							v158 = v126;
							break 'b19;
						}
					}
					v159 = bsl_w(v131, v135, v125);
					v160 = bic_r(v131, v89);
					v161 = any(&v160);
					if v161 {
						v163 = add_r(v124, splat(1u32 as u32));
						(v123, v124, v125, v126) = (v160, v163, v159, v158);
						continue 'l12;
					} else {
						return ;
					}
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `wv_held_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dbbf985774c4242(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v18: i64;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v92: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v125: u32;
	let mut v128: R<1>;
	'b5: {
		v2 = k;
		v18 = 0i64;
		v19 = add_r(a8, splat(8u32 as u32));
		v22 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v19), 1);
		v24 = ceq_r(a9, splat(4294967295u32 as u32));
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = fla((cx.fp as u64).wrapping_add(9472), 352);
				v30 = fla((cx.fp as u64).wrapping_add(20736), 352);
				id0dfe39264247164(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v26, a0, a9);
				v32 = fla((cx.fp as u64).wrapping_add(50688), 352);
				cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(50688), &v26, 352);
				cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(20736), &v26, 352);
				v35 = fla((cx.fp as u64).wrapping_add(9772), 352);
				v37 = clt_r(v22, splat(2u32 as u32));
				v38 = bic_r(v26, v37);
				stj_u32(v26, bsl_r(v38, splat(2u32 as u32), v22), |j| (((cx.fp as u64).wrapping_add(9772)).wrapping_add(j as u64 * 352)) as *mut u8);
				v41 = fla((cx.fp as u64).wrapping_add(9752), 352);
				stj_u64(v26, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(9752)).wrapping_add(j as u64 * 352)) as *mut u8);
				v44 = cgt_r(v22, splat(0u32 as u32));
				v45 = and_r(v26, v44);
				v46 = any(&v45);
				if v46 {
					v51 = fla((cx.fp as u64).wrapping_add(9736), 352);
					v52 = i00cd9dbff522c59a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v45, a0, a1, a2, a3, a4, a5, a6, a7, a8, 0u32);
					stj_u64(v45, v52, |j| (((cx.fp as u64).wrapping_add(9736)).wrapping_add(j as u64 * 352)) as *mut u8);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v57 = cgt_r(v22, splat(1u32 as u32));
				v58 = and_r(v26, v57);
				v59 = any(&v58);
				if v59 {
					v61 = fla((cx.fp as u64).wrapping_add(9744), 352);
					v62 = i00cd9dbff522c59a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v58, a0, a1, a2, a3, a4, a5, a6, a7, a8, 1u32);
					stj_u64(v58, v62, |j| (((cx.fp as u64).wrapping_add(9744)).wrapping_add(j as u64 * 352)) as *mut u8);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			v66 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v26, v29);
			(v68, v69, v70, v71, v72) = (v26, v66, splat64(v18 as u64), v25, splat(4294967295u32 as u32));
			'l10: loop {
				'b15: {
					v73 = any(&v68);
					if v73 {
						v81 = cne_r(v69, splat(4294967295u32 as u32));
						v82 = and_r(v68, v81);
						v83 = any(&v82);
						if v83 {
							(v88, v89, v90, v91) = (v82, 2u32, splat(if true { u32::MAX } else { 0 }), v70);
							'l16: loop {
								'b21: {
									v92 = any(&v88);
									if v92 {
										v106 = and_r(clt_r(splat(v89 as u32), v22), v90);
										v107 = and_r(v88, v106);
										v108 = any(&v107);
										if v108 {
											v111 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v107, splat64(a0 as u64), a9, v69);
											v112 = fla((cx.fp as u64).wrapping_add(39680), 80);
											i14696d64ed205058(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v107, a0, v111);
											v114 = fla((cx.fp as u64).wrapping_add(51712), 80);
											cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51712), &v107, 80);
											v116 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v107, v112, v69, splat(v89 as u32));
											v117 = bsl_w(v107, v116, v91);
											v118 = i00cd9dbff522c59a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v107, a0, a1, a2, a3, a4, a5, a6, a7, a8, v89);
											v120 = bsl_r(v107, eq64(v117, v118), v90);
											v121 = bic_r(v107, v71);
											v122 = any(&v121);
											if v122 {
												v125 = v89.wrapping_add(1u32);
												(v88, v89, v90, v91) = (v121, v125, v120, v117);
												continue 'l16;
											} else {
												(v94, v95) = (v120, v117);
												break 'b21;
											}
										} else {
											(v94, v95) = (v90, v91);
											break 'b21;
										}
									} else {
										(v94, v95) = (v90, v91);
										break 'b21;
									}
								}
								v96 = bic_r(v82, v71);
								v97 = v94;
								v98 = and_r(v96, v97);
								v99 = bsl_r(v98, v69, v72);
								v100 = orr_r(v71, v98);
								v101 = bic_r(v82, v100);
								v102 = any(&v101);
								if v102 {
									v128 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v101, v29);
									(v68, v69, v70, v71, v72) = (v101, v128, v95, v100, v99);
									continue 'l10;
								} else {
									(v75, v76) = (v100, v99);
									break 'b15;
								}
							}
						} else {
							(v75, v76) = (v71, v72);
							break 'b15;
						}
					} else {
						(v75, v76) = (v71, v72);
						break 'b15;
					}
				}
				v77 = bic_r(v26, v75);
				v78 = bsl_r(v77, splat(4294967295u32 as u32), v76);
				v49 = v78;
				break 'b5;
			}
		} else {
			v49 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v49;
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e04307194b12901(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v5: R<1>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v66: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v79: u32;
	let mut v74: u64;
	let mut v75: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v89: u32;
	let mut v90: u32;
	let mut v94: u32;
	let mut v91: u32;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: u32;
	let mut v113: u32;
	let mut v155: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: u32;
	let mut v137: u64;
	let mut v135: u64;
	let mut v165: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: bool;
	let mut v166: u64;
	let mut v145: u32;
	let mut v169: u64;
	let mut v176: u64;
	let mut v174: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = a4.wrapping_shr(10u32 as u32).wrapping_mul(4u32);
		v38 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v35, v37, 4u32);
		v39 = (v38 as u32);
		v41 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v35, v37.wrapping_add(4u32), 4u32);
		v42 = (v41 as u32);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = v47.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v37);
		if ((4u32 < v50)) {
			v55 = 4u32;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		v57 = (a4.wrapping_shr(8u32 as u32) & 3u32);
		if ((v57 == 0u32)) {
			v66 = 0u32;
			break 'b6;
		} else {
			'b11: {
				v63 = v39.wrapping_add(2u32.wrapping_mul(v57.wrapping_sub(1u32)));
				if ((v63 < v42)) {
					v73 = v63;
					break 'b11;
				} else {
					v73 = v42;
					break 'b11;
				}
			}
			v74 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, v73, 2u32);
			v75 = (v74 as u32);
			v66 = v75;
			break 'b6;
		}
	}
	'b12: {
		v68 = v39.wrapping_add(2u32.wrapping_mul(v57));
		if ((v68 < v42)) {
			v79 = v68;
			break 'b12;
		} else {
			v79 = v42;
			break 'b12;
		}
	}
	'b16: {
		v80 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, v79, 2u32);
		v81 = (v80 as u32);
		v83 = v39.wrapping_add(2u32.wrapping_mul(v55));
		v86 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
		if ((v66 < v81)) {
			(v89, v90) = (v66, v66);
			'l15: loop {
				'b21: {
					v91 = v83.wrapping_add(v89);
					if ((v91 < v42)) {
						v113 = v91;
						break 'b21;
					} else {
						v113 = v42;
						break 'b21;
					}
				}
				'b27: {
					v114 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, v113, 8u32);
					v115 = (v114 | 9259542123273814144u64);
					v118 = v115.wrapping_sub(((v86 & ((!9259542123273814144u64)))));
					v120 = (((!v114)) & v86);
					v122 = (!((v114 ^ v86)));
					v126 = (9259542123273814144u64 & ((v120 | ((v122 & ((!v118)))))));
					v127 = v81.wrapping_sub(v89);
					if ((v127 >= 8u32)) {
						v137 = v126;
						break 'b27;
					} else {
						v135 = (v126 & 1u64.wrapping_shl(((8u32.wrapping_mul(v127) as u64)) as u32).wrapping_sub(1u64));
						v137 = v135;
						break 'b27;
					}
				}
				v140 = (((((v137 as u64)) as u64)).count_ones() as u64);
				v142 = v90.wrapping_add(((v140 as u32)));
				v143 = any(&v5);
				if v143 {
					v145 = v89.wrapping_add(8u32);
					if v143 {
						if ((v145 < v81)) {
							(v89, v90) = (v145, v142);
							continue 'l15;
						} else {
							v94 = v142;
							break 'b16;
						}
					} else {
						v94 = v142;
						break 'b16;
					}
				} else {
					v94 = v142;
					break 'b16;
				}
			}
		} else {
			v94 = v66;
			break 'b16;
		}
	}
	'b22: {
		v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
		v106 = v39.wrapping_add(2u32.wrapping_mul(v55.wrapping_sub(1u32)));
		if ((v106 < v42)) {
			v155 = v106;
			break 'b22;
		} else {
			v155 = v42;
			break 'b22;
		}
	}
	'b28: {
		v156 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, v155, 2u32);
		v158 = v83.wrapping_add(((v156 as u32)));
		v160 = v158.wrapping_add(v94.wrapping_mul(v103));
		if ((v160 < v42)) {
			v165 = v160;
			break 'b28;
		} else {
			v165 = v42;
			break 'b28;
		}
	}
	'b35: {
		v166 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, v165, 8u32);
		if ((v103 >= 8u32)) {
			v169 = (!0u64);
			v176 = v169;
			break 'b35;
		} else {
			v174 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v176 = v174;
			break 'b35;
		}
	}
	return ((v166 & v176));
}

/// `runs_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e1163f124135628(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<1>;
	let mut v26: R<2>;
	let mut v36: R<2>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ldg_u64_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ldg_u32_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `merge_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e1c60c4a49116cf(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ic3b1dfa0af90de32(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `replace_rows_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e2b23d287155a0a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v8, v100);
			v102 = bic_r(v8, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v106 = (((v70.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v113 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v114 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v102, v53, v113);
						v116 = (((v114.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v117 = 320u32.wrapping_add(v116);
						v119 = (((v114.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v121 = v117.wrapping_sub(v119).checked_div(4u32).unwrap_or(0);
						v124 = v121;
						break 'b12;
					} else {
						v124 = 0u32;
						break 'b12;
					}
				}
				v126 = clt_r(v93, splat(v124 as u32));
				v127 = and_r(v102, v126);
				v128 = any(&v127);
				if v128 {
					v130 = v67.wrapping_add(8u64);
					v131 = (((v130 as u64)) as *const u32).read_unaligned();
					v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v53, v131);
					v133 = (((v130 as u64)) as *const u32).read_unaligned();
					v134 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v53, v133);
					v136 = (((v134.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v138 = add_r(splat(v136 as u32), mul_r(splat(4u32 as u32), v93));
					stg_u32_o((0u64.wrapping_add((v132 as u64))) as *mut u8, v138, 1, v127, splat(0u32 as u32));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e2efd326ba8a0cd(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v6: u32;
	let mut v7: R<1>;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v31: u32;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v52: u32;
	let mut v53: u32;
	'b3: {
		v1 = k;
		v6 = 0u32;
		v7 = R([vdupq_n_u32(0); 1]);
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23, v24) = (0u32, v6, v7, v6);
					'l6: loop {
						'b10: {
							v31 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v31 == a1)) {
								v41 = orr_r(v23, v1);
								(v44, v45) = (v41, v21);
								break 'b10;
							} else {
								(v44, v45) = (v23, v22);
								break 'b10;
							}
						}
						v46 = bic_r(v1, v44);
						v47 = any(&v46);
						if v47 {
							v49 = v21.wrapping_add(1u32);
							if v47 {
								v52 = (((v15 as u64)) as *const u32).read_unaligned();
								v53 = if any(&v46) { v52 } else { v24 };
								if ((v49 < v53)) {
									(v21, v22, v23, v24) = (v49, v45, v44, v53);
									continue 'l6;
								} else {
									(v34, v35) = (v44, v45);
									break 'b7;
								}
							} else {
								(v34, v35) = (v44, v45);
								break 'b7;
							}
						} else {
							(v34, v35) = (v44, v45);
							break 'b7;
						}
					}
				} else {
					(v34, v35) = (v7, v6);
					break 'b7;
				}
			}
			v36 = bic_r(v1, v34);
			v37 = if any(&v36) { 4294967295u32 } else { v35 };
			v19 = v37;
			break 'b3;
		}
	}
	return v19;
}

/// `layer_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e5a419dbe55a06e(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: i64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v42: R<1>;
	let mut v48: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v66: R<1>;
	let mut v82: R<2>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v90: R<1>;
	'b4: {
		v3 = k;
		v12 = 0i64;
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v23 = i1d01cc93032b23ef(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v3, v25);
		v27 = bic_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			v31 = (((v18.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v32 = i0625fa66106a08ce(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v27, v20, 0u32, v23, splat(5u32 as u32), 0u64);
			v35 = add_r(splat(v31 as u32), (lo::<1, 2>(v32)));
			v36 = i0625fa66106a08ce(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v27, v20, 0u32, v23, splat(3u32 as u32), 0u64);
			v39 = add_r(v35, (lo::<1, 2>(v36)));
			(v44, v45, v46, v47) = (v27, v35, v39, splat64(v12 as u64));
			'l3: loop {
				'b9: {
					v48 = any(&v44);
					if v48 {
						v56 = clt_r(v45, v46);
						v57 = and_r(v44, v56);
						v58 = any(&v57);
						if v58 {
							'b14: {
								v62 = R(core::array::from_fn(|r| vshlq_u32(add_r(v45, v46).0[r], vdupq_n_s32(-1))));
								if ((v22 != 0u64)) {
									{ let b = bits(&v57); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v22 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v69 = i0625fa66106a08ce(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v57, v18, 0u32, v62, splat(1u32 as u32), 0u64);
							v71 = bsl_w(v57, v69, v47);
							v74 = clt_r((lo::<1, 2>(v71)), a2);
							v75 = and_r(v57, v74);
							v76 = bic_r(v57, v74);
							v78 = bsl_r(v75, add_r(v62, splat(1u32 as u32)), v45);
							v79 = bsl_r(v76, v62, v46);
							v80 = bic_r(v57, v26);
							(v44, v45, v46, v47) = (v80, v78, v79, v71);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b15: {
					v50 = clt_r(v45, v39);
					v51 = v50;
					v52 = and_r(v27, v51);
					v53 = any(&v52);
					if v53 {
						v82 = i0625fa66106a08ce(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v52, v18, 0u32, v45, splat(1u32 as u32), 0u64);
						v86 = bsl_r(v52, ceq_r((lo::<1, 2>(v82)), a2), v50);
						v89 = v86;
						break 'b15;
					} else {
						v89 = v50;
						break 'b15;
					}
				}
				v90 = bsl_r(v27, v89, splat(if false { u32::MAX } else { 0 }));
				v42 = v90;
				break 'b4;
			}
		} else {
			v42 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v42;
}

/// `delta_wide_grid`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e9a1fe775a52a1f(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `wave_head_settle_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ebd255616ab7263(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v156: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				if ((v66 != 0u64)) {
					(((v66 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v74, v75, v76, v77) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v83 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v117 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v58, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v118 = bsl_r(v58, v117, v75);
								v119 = (words1(v118)[first(&v58) & 15] != 0);
								v121 = bsl_r(v58, splat(if ((!v119)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
								(v105, v106) = (v121, v118);
								break 'b18;
							} else {
								(v105, v106) = (splat(if v91 { u32::MAX } else { 0 }), v75);
								break 'b18;
							}
						}
						'b22: {
							v107 = v105;
							v108 = and_r(v58, v107);
							v109 = any(&v108);
							if v109 {
								v126 = v84.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v58, v107);
							if v109 {
								v137 = a1.wrapping_add((((v74.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (cx.fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v141 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v108, v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = bsl_r(v108, splat(v144 as u32), v76);
								v146 = v144;
								v147 = bsl_r(v108, splat(v146 as u32), v77);
								(v150, v151) = (v147, v145);
								break 'b25;
							} else {
								(v150, v151) = (v77, v76);
								break 'b25;
							}
						}
						v152 = bsl_r(v132, splat(0u32 as u32), v150);
						v153 = (words1(v152)[first(&v58) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v84, a3, v153);
						if v59 {
							v156 = v74.wrapping_add(1u32);
							if v59 {
								if ((v156 < v46)) {
									(v74, v75, v76, v77) = (v156, v106, v151, v152);
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ec4aa3c6238fcf2(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i6c640d3e74886227(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_gate_lowest`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ed664025dfa22d0(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	id33c4b944b6f97bb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_rowsout_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ef0e5af47825dff(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i8af5709e0911acae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f0ee2ef54f0ba29(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v36: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = false;
		v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				v19 = i7e1163f124135628(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, a1, v16);
				v20 = i7e1163f124135628(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, a2, v16);
				v22 = ne64(v19, v20);
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < v12)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v8, splat(if v10 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v3, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `fx_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f1ab3da0f26af1b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v7 = 0u32;
		v16 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v17 = cne_r(v16, splat(4294967295u32 as u32));
		v18 = v17;
		v19 = and_r(v0, v18);
		v20 = R(core::array::from_fn(|r| vshlq_u32(v16.0[r], vdupq_n_s32(-3))));
		v22 = lda_u32_o(add64(a1, splat64(28u64 as u64)), v19);
		v25 = and_r(v17, ceq_r(v20, v22));
		v26 = and_r(v0, v25);
		v27 = bic_r(v0, v25);
		v28 = any(&v26);
		if v28 {
			v30 = and_r(v16, splat(7));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(v7 as u32);
			break 'b3;
		}
	}
	return bsl_r(v27, splat(4294967295u32 as u32), v33);
}

/// `wv_run_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f5d7fdf8aab16d8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v11 as u32), a2);
	v16 = ldg_u32_o((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v12), 4);
	v17 = ie525f026fe025aab(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v16);
	v19 = ia8104062cda64820(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v17, and_r(a3, splat(268435455u32 as u32)), a4);
	return v19;
}

/// `house_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f7cab56413352e6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `keys_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fb044739737f25a(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v31: bool;
	let mut v39: bool;
	let mut v36: u32;
	let mut v40: bool;
	let mut v44: bool;
	let mut v48: u64;
	let mut v49: u32;
	let mut v53: u32;
	let mut v54: bool;
	let mut v55: bool;
	let mut v45: bool;
	let mut v73: bool;
	let mut v108: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v57: u32;
	let mut v69: bool;
	let mut v58: u32;
	let mut v61: u64;
	let mut v65: u32;
	let mut v66: bool;
	let mut v67: bool;
	let mut v128: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v145: u64;
	let mut v146: u32;
	let mut v167: u32;
	let mut v168: u32;
	let mut v77: u32;
	let mut v92: bool;
	let mut v129: u64;
	let mut v130: u32;
	let mut v133: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v217: u64;
	let mut v80: bool;
	let mut v93: u64;
	let mut v94: u32;
	let mut v99: u64;
	let mut v100: u32;
	let mut v159: u32;
	let mut v83: bool;
	let mut v86: bool;
	let mut v186: u64;
	let mut v187: u32;
	let mut v192: u64;
	let mut v193: u32;
	let mut v196: u64;
	let mut v197: u64;
	let mut v198: u32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v221: u32;
	let mut v222: u32;
	let mut v223: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v231: u32;
	let mut v209: u32;
	let mut v225: u32;
	let mut v226: bool;
	let mut v270: u32;
	let mut v242: u32;
	let mut v243: u32;
	let mut v245: bool;
	let mut v248: bool;
	let mut v249: u32;
	let mut v273: u64;
	let mut v251: u32;
	let mut v255: u32;
	let mut v253: u32;
	let mut v256: u32;
	let mut v260: u32;
	'b4: {
		v4 = k;
		v8 = 0u32;
		v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(6656);
		(((v22 as u64)) as *mut u32).write_unaligned(0u32);
		v25 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v21.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v28 = (0u32 < v27);
		if v28 {
			(v30, v31) = (0u32, false);
			'l3: loop {
				'b9: {
					v36 = (((v21.wrapping_add(((64u32.wrapping_add(v30.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v36 != 8u32)) {
						v44 = v31;
						break 'b9;
					} else {
						'b16: {
							v48 = v22.wrapping_add(56u64);
							v49 = (((v22 as u64)) as *const u32).read_unaligned();
							v53 = i6175dc28ff3981b6(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v21, v30, v48.wrapping_add((((v49 as u64)).wrapping_mul(32u64))));
							v54 = (v53 == v25);
							v55 = (0u32 < v53);
							if v55 {
								v73 = v54;
								break 'b16;
							} else {
								v73 = v55;
								break 'b16;
							}
						}
						'b31: {
							if v73 {
								v57 = 0u32;
								'l30: loop {
									v58 = (((v22 as u64)) as *const u32).read_unaligned();
									v61 = v48.wrapping_add((((v58 as u64)).wrapping_mul(32u64)));
									v65 = (((v61.wrapping_add((((v57 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v66 = (v65 == v57);
									v67 = any(&v4);
									if v67 {
										v77 = v57.wrapping_add(1u32);
										if v67 {
											'b65: {
												v80 = (v77 < v53);
												if v80 {
													v83 = if any(&v4) { v66 } else { v80 };
													v86 = v83;
													break 'b65;
												} else {
													v86 = v80;
													break 'b65;
												}
											}
											if v86 {
												v57 = v77;
												continue 'l30;
											} else {
												v69 = v66;
												break 'b31;
											}
										} else {
											v69 = v66;
											break 'b31;
										}
									} else {
										v69 = v66;
										break 'b31;
									}
								}
							} else {
								v69 = v54;
								break 'b31;
							}
						}
						'b48: {
							if v31 {
								v92 = v31;
								break 'b48;
							} else {
								v92 = v69;
								break 'b48;
							}
						}
						v93 = v22.wrapping_add(36u64);
						v94 = (((v22 as u64)) as *const u32).read_unaligned();
						(((v93.wrapping_add((((v94 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
						v99 = v22.wrapping_add(16u64);
						v100 = (((v22 as u64)) as *const u32).read_unaligned();
						(((v22 as u64)) as *mut u32).write_unaligned(v100.wrapping_add(1u32));
						(((v99.wrapping_add((((v100 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v53);
						v44 = v92;
						break 'b9;
					}
				}
				v45 = any(&v4);
				if v45 {
					v108 = v30.wrapping_add(1u32);
					if v45 {
						if ((v108 < v27)) {
							(v30, v31) = (v108, v44);
							continue 'l3;
						} else {
							v39 = v44;
							break 'b4;
						}
					} else {
						v39 = v44;
						break 'b4;
					}
				} else {
					v39 = v44;
					break 'b4;
				}
			}
		} else {
			v39 = false;
			break 'b4;
		}
	}
	v40 = any(&v4);
	if v40 {
		'b19: {
			if ((v25 <= 8u32)) {
				if ((!v39)) {
					'b34: {
						if v40 {
							if ((0u32 < v25)) {
								v128 = 0u32;
								'l42: loop {
									v129 = v22.wrapping_add(56u64);
									v130 = (((v22 as u64)) as *const u32).read_unaligned();
									v133 = v129.wrapping_add((((v130 as u64)).wrapping_mul(32u64)));
									(((v133.wrapping_add((((v128 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v128);
									if v40 {
										v159 = v128.wrapping_add(1u32);
										if v40 {
											if ((v159 < v25)) {
												v128 = v159;
												continue 'l42;
											} else {
												break 'b34;
											}
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								}
							} else {
								break 'b34;
							}
						} else {
							break 'b34;
						}
					}
					v139 = v22.wrapping_add(36u64);
					v140 = (((v22 as u64)) as *const u32).read_unaligned();
					(((v139.wrapping_add((((v140 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
					v145 = v22.wrapping_add(16u64);
					v146 = (((v22 as u64)) as *const u32).read_unaligned();
					(((v22 as u64)) as *mut u32).write_unaligned(v146.wrapping_add(1u32));
					(((v145.wrapping_add((((v146 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v25);
					break 'b19;
				} else {
					break 'b19;
				}
			} else {
				break 'b19;
			}
		}
		'b37: {
			v124 = (cx.fp as u64).wrapping_add(6660);
			v125 = (((v22 as u64)) as *const u32).read_unaligned();
			(((v124 as u64)) as *mut u32).write_unaligned(v125);
			if v40 {
				if v28 {
					(v167, v168) = (0u32, v8);
					'l43: loop {
						'b59: {
							v173 = (((v21.wrapping_add(((64u32.wrapping_add(v167.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							v174 = if any(&v4) { v173 } else { v168 };
							if ((((v174 & 1u32)) == 0u32)) {
								break 'b59;
							} else {
								if v40 {
									v186 = v22.wrapping_add(36u64);
									v187 = (((v22 as u64)) as *const u32).read_unaligned();
									(((v186.wrapping_add((((v187 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v174);
									v192 = v22.wrapping_add(16u64);
									v193 = (((v22 as u64)) as *const u32).read_unaligned();
									v196 = v192.wrapping_add((((v193 as u64)).wrapping_mul(4u64)));
									v197 = v22.wrapping_add(56u64);
									v198 = (((v22 as u64)) as *const u32).read_unaligned();
									v202 = i6175dc28ff3981b6(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v21, v167, v197.wrapping_add((((v198 as u64)).wrapping_mul(32u64))));
									(((v196 as u64)) as *mut u32).write_unaligned(v202);
									v204 = (((v22 as u64)) as *const u32).read_unaligned();
									(((v22 as u64)) as *mut u32).write_unaligned(v204.wrapping_add(1u32));
									break 'b59;
								} else {
									break 'b59;
								}
							}
						}
						if v40 {
							v209 = v167.wrapping_add(1u32);
							if v40 {
								if ((v209 < v27)) {
									(v167, v168) = (v209, v174);
									continue 'l43;
								} else {
									break 'b37;
								}
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
				} else {
					break 'b37;
				}
			} else {
				break 'b37;
			}
		}
		if v40 {
			'b64: {
				v217 = (cx.fp as u64).wrapping_add(6668);
				(((v217 as u64)) as *mut u32).write_unaligned(0u32);
				if v40 {
					if v28 {
						(v221, v222, v223) = (0u32, v8, v8);
						'l70: loop {
							'b82: {
								v225 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v226 = (v225 != 0u32);
								if v226 {
									v242 = (((v21.wrapping_add(((64u32.wrapping_add(v221.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v243 = if any(&v4) { v242 } else { v222 };
									v245 = if any(&v4) { ((v243 == 32u32)) } else { v226 };
									(v248, v249) = (v245, v243);
									break 'b82;
								} else {
									(v248, v249) = (v226, v222);
									break 'b82;
								}
							}
							'b85: {
								if v248 {
									v251 = if any(&v4) { 1u32 } else { v223 };
									v255 = v251;
									break 'b85;
								} else {
									v253 = if any(&v4) { 0u32 } else { v223 };
									v255 = v253;
									break 'b85;
								}
							}
							v256 = (((v217 as u64)) as *const u32).read_unaligned();
							(((v217 as u64)) as *mut u32).write_unaligned(v256.wrapping_add(v255));
							if v40 {
								v260 = v221.wrapping_add(1u32);
								if v40 {
									if ((v260 < v27)) {
										(v221, v222, v223) = (v260, v249, v255);
										continue 'l70;
									} else {
										break 'b64;
									}
								} else {
									break 'b64;
								}
							} else {
								break 'b64;
							}
						}
					} else {
						break 'b64;
					}
				} else {
					break 'b64;
				}
			}
			'b79: {
				v228 = (cx.fp as u64).wrapping_add(6664);
				v229 = (((v217 as u64)) as *const u32).read_unaligned();
				v231 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v231 == 3u32)) {
					v270 = v25;
					break 'b79;
				} else {
					v270 = 0u32;
					break 'b79;
				}
			}
			(((v228 as u64)) as *mut u32).write_unaligned(v229.wrapping_add(v270));
			v273 = (cx.fp as u64).wrapping_add(15360);
			core::ptr::copy((v22 as u64) as *const u8, (v273 as u64) as *mut u8, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

