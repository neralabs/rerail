//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_rhead`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia821853bdae32bb1(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v12: u32;
	let mut v17: u64;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = (cx.fp as u64).wrapping_add(10752);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 56);
				v46 = (cx.fp as u64).wrapping_add(10792);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (cx.fp as u64).wrapping_add(10796);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			if ((!v58)) {
				v63 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
				v66 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v40, v63), 1);
				v67 = bsl_r(v40, v66, v39);
				v51 = v67;
				break 'b8;
			} else {
				if v41 {
					v70 = i6aa8135b45d5cabe(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v40, v17, a1, a2, a3);
					v71 = bsl_r(v40, v70, v39);
					v51 = v71;
					break 'b8;
				} else {
					v51 = v39;
					break 'b8;
				}
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `order_seal`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia859e9c23281d7c3(cx: Cx) {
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
	i8bc0a86ad3f0f3b6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `seq_b`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia87caa339fd1ec17(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	v0 = k;
	v26 = ceq_r(a2, splat(0u32 as u32));
	v27 = bic_r(v0, v26);
	v28 = bsl_r(v27, splat(4u32 as u32), splat(3u32 as u32));
	v29 = lda_u64(a0, v0);
	v31 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v32 = add_r(v31, a1);
	v34 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v36 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v46 = lda_u32(add64(v29, cat_w(add_r(add_r(v34, mul_r(add_r(mul_r(add_r(mul_r(v32, v36), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
	v47 = add_r(v46, a2);
	v49 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v51 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v53 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	v57 = add_r(v49, mul_r(add_r(mul_r(v51, v53), splat(0u32 as u32)), splat(64u32 as u32)));
	v58 = fla((cx.fp as u64).wrapping_add(5120), 32);
	{ let i = words1(iota(0)); stj_u32(v0, v28, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, v47, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, v57, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	return ;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia89810df6425ae11(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	'b5: {
		v3 = k;
		v18 = (l64(a0)[first(&v3) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lo::<1, 2>(a3);
			v25 = a1.wrapping_add(112u32);
			v28 = lda_u32(add64(a0, splat64(((v25 as u64)) as u64)), v3);
			v30 = v28;
			v32 = (v25 & ((18446744073709551608u64 as u32)));
			v34 = add_r(splat(v32 as u32), mul_r(v30, splat(8u32 as u32)));
			v36 = add_r(v34, splat(a2.wrapping_mul(120u32) as u32));
			v40 = lda_u32(add64(a0, cat_w(add_r(v36, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v45 = cne_r(and_r(eq64(cat_w(v40, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v46 = bic_r(v3, v45);
			v47 = any(&v46);
			if v47 {
				v56 = lda_u32(add64(a0, cat_w(add_r(v36, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v57 = and_r(v24, v56);
				v58 = add_r(v36, splat(32u32 as u32));
				v61 = lda_u32(add64(a0, cat_w(v58, R([vdupq_n_u32(0); 1]))), v46);
				v63 = v61;
				v65 = and_r(v58, splat(((18446744073709551612u64 as u32)) as u32));
				v67 = add_r(v65, mul_r(v63, splat(4u32 as u32)));
				v69 = add_r(v67, R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
				v72 = lda_u32(add64(a0, cat_w(v69, R([vdupq_n_u32(0); 1]))), v46);
				v76 = lda_u32(add64(a0, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v77 = sub_r(v76, v72);
				v79 = shl64(cat_w(v72, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
				v82 = bsl_w(v46, orr_r(v79, cat_w(v77, R([vdupq_n_u32(0); 1]))), splat64(0u64 as u64));
				v51 = v82;
				break 'b5;
			} else {
				v51 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v49 = i2c82f6b30e64313d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `enc_cost`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia89b205fa986b57c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `rr_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8b665b84caa8778(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v37: u32;
	let mut v70: bool;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u64;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: bool;
	let mut v74: u8;
	let mut v76: bool;
	let mut v79: bool;
	let mut v84: u64;
	let mut v85: u8;
	let mut v97: u32;
	let mut v91: u8;
	let mut v81: u32;
	let mut v104: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v118: R<1>;
	let mut v119: u64;
	let mut v120: bool;
	let mut v113: u8;
	let mut v115: u32;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v129: u64;
	let mut v126: R<1>;
	let mut v138: R<1>;
	let mut v139: u64;
	let mut v140: bool;
	let mut v136: u64;
	let mut v156: i64;
	let mut v160: i64;
	let mut v158: i64;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v162: bool;
	let mut v145: u32;
	'b3: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v25 = false;
		v27 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v28 = a0.wrapping_add(8u64);
		v29 = (((v28 as u64)) as *const u64).read_unaligned();
		v30 = a0.wrapping_add(40u64);
		v31 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = i87072c3013ae9e4c(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v5, v29, v30, v31, a1);
		v37 = (((v27.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((v37 & 65535u32)) != 44u32)) {
			v70 = false;
			break 'b3;
		} else {
			'b6: {
				v42 = (cx.fp as u64).wrapping_add(4608);
				core::ptr::write_bytes((v42 as u64) as *mut u8, 0, 24);
				v44 = (((a0 as u64)) as *const u64).read_unaligned();
				(((v42 as u64)) as *mut u64).write_unaligned(v44);
				v46 = (cx.fp as u64).wrapping_add(4616);
				v47 = (((v28 as u64)) as *const u64).read_unaligned();
				v48 = (((v28 as u64)) as *const u64).read_unaligned();
				v49 = i7b5a54bc7e4eb9cb(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v5, v47, v30, v48, a1);
				(((v46 as u64)) as *mut u32).write_unaligned(v49);
				v51 = (cx.fp as u64).wrapping_add(4620);
				v52 = (((v28 as u64)) as *const u64).read_unaligned();
				v53 = (((v28 as u64)) as *const u64).read_unaligned();
				v54 = i804147ea67094f23(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v5, v52, v30, v53, a1);
				(((v51 as u64)) as *mut u32).write_unaligned(v54);
				v56 = (cx.fp as u64).wrapping_add(4624);
				(((v56 as u64)) as *mut u8).write_unaligned((false as u8));
				v58 = (cx.fp as u64).wrapping_add(5632);
				core::ptr::copy((v42 as u64) as *const u8, (v58 as u64) as *mut u8, 24);
				v60 = (cx.fp as u64).wrapping_add(1536);
				core::ptr::copy((v58 as u64) as *const u8, (v60 as u64) as *mut u8, 24);
				v63 = (((v60.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v65 = (((v60.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = (((v60.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v68 = (v65 < v67);
				if v68 {
					v74 = (((v63.wrapping_add(((v65 as u64))) as u64)) as *const u8).read_unaligned();
					v76 = (((v74 as i32)) == (45i64 as i32));
					v79 = v76;
					break 'b6;
				} else {
					v79 = v68;
					break 'b6;
				}
			}
			'b11: {
				if v68 {
					'b12: {
						v84 = v63.wrapping_add(((v65 as u64)));
						v85 = (((v84 as u64)) as *const u8).read_unaligned();
						if ((((v85 as i32)) == (45i64 as i32))) {
							break 'b12;
						} else {
							v91 = (((v84 as u64)) as *const u8).read_unaligned();
							if ((((v91 as i32)) == (43i64 as i32))) {
								break 'b12;
							} else {
								v97 = v65;
								break 'b11;
							}
						}
					}
					v81 = v65.wrapping_add(1u32);
					v97 = v81;
					break 'b11;
				} else {
					v97 = v65;
					break 'b11;
				}
			}
			if ((v97 == v67)) {
				v70 = false;
				break 'b3;
			} else {
				'b19: {
					if v79 {
						v104 = 9223372036854775808u64;
						break 'b19;
					} else {
						v104 = 9223372036854775807u64;
						break 'b19;
					}
				}
				'b23: {
					if ((v97 < v67)) {
						(v107, v108, v109, v110) = (v97, 0u64, v9, v25);
						'l22: loop {
							'b33: {
								'b28: {
									v113 = (((v63.wrapping_add(((v107 as u64))) as u64)) as *const u8).read_unaligned();
									v115 = ((v113 as u32)).wrapping_sub(48u32);
									if ((v115 > 9u32)) {
										break 'b28;
									} else {
										v129 = (v115 as u64);
										if ((v108 > v104.wrapping_sub(v129).checked_div(10u64).unwrap_or(0))) {
											break 'b28;
										} else {
											v136 = v108.wrapping_mul(10u64).wrapping_add(v129);
											(v138, v139, v140) = (v109, v136, v110);
											break 'b33;
										}
									}
								}
								v126 = orr_r(v109, v5);
								(v138, v139, v140) = (v126, v108, false);
								break 'b33;
							}
							v141 = bic_r(v5, v138);
							v142 = any(&v141);
							if v142 {
								v145 = if any(&v141) { v107.wrapping_add(1u32) } else { v107 };
								if v142 {
									if ((v145 < v67)) {
										(v107, v108, v109, v110) = (v145, v139, v138, v140);
										continue 'l22;
									} else {
										(v118, v119, v120) = (v138, v139, v140);
										break 'b23;
									}
								} else {
									(v118, v119, v120) = (v138, v139, v140);
									break 'b23;
								}
							} else {
								(v118, v119, v120) = (v138, v139, v140);
								break 'b23;
							}
						}
					} else {
						(v118, v119, v120) = (v9, 0u64, v25);
						break 'b23;
					}
				}
				v121 = bic_r(v5, v118);
				v122 = any(&v121);
				if v122 {
					'b34: {
						if v79 {
							v156 = (0u64.wrapping_sub(v119) as i64);
							v160 = v156;
							break 'b34;
						} else {
							v158 = (v119 as i64);
							v160 = v158;
							break 'b34;
						}
					}
					(((a2 as u64)) as *mut i64).write_unaligned(v160);
					v162 = if any(&v121) { true } else { v120 };
					v70 = v162;
					break 'b3;
				} else {
					v70 = v120;
					break 'b3;
				}
			}
		}
	}
	return v70;
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8bf18abf6b022eb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v144: R<1>;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v162: u32;
	let mut v169: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v202: u32;
	let mut v190: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v213: u32;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v198: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: u32;
	let mut v219: u32;
	let mut v224: u64;
	let mut v225: bool;
	let mut v234: u64;
	let mut v235: bool;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: R<1>;
	let mut v256: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v270: u64;
	let mut v271: u32;
	let mut v278: u32;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v288: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v333: u64;
	let mut v334: R<2>;
	let mut v335: u64;
	let mut v296: u32;
	let mut v302: u64;
	let mut v307: R<1>;
	let mut v309: u32;
	let mut v315: u64;
	let mut v320: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v322: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v131);
				v134 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v135 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v134);
				v137 = (((v135.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v139 = (((v132.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v140 = 4u32.wrapping_add(v139);
				v141 = (((v80 as u64)) as *const u32).read_unaligned();
				(v144, v145, v146, v147, v148) = (v126, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v149 = any(&v144);
						if v149 {
							v156 = splat(if ((v145 < v137)) { u32::MAX } else { 0 });
							v157 = and_r(v144, v156);
							v158 = any(&v157);
							if v158 {
								'b25: {
									v162 = (((v135.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v169 = (((v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v162.wrapping_mul(v145).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v172 = splat(if ((v169.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
									v173 = and_r(v157, v172);
									v174 = bic_r(v157, v173);
									v175 = bic_r(v174, v125);
									v176 = any(&v175);
									if v176 {
										v179 = ibca6ea9c43aae223(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v175, v132, v135, v145, v141);
										if v179 {
											v190 = bsl_r(v175, add_r(v146, splat(((v169 & 268435455u32)) as u32)), v146);
											(v182, v183, v184) = (v190, v147, v148);
											break 'b25;
										} else {
											v194 = bsl_r(v175, add_r(v147, splat(((v169 & 268435455u32)) as u32)), v147);
											v196 = bsl_r(v175, add_r(v148, splat(1u32 as u32)), v148);
											(v182, v183, v184) = (v146, v194, v196);
											break 'b25;
										}
									} else {
										(v182, v183, v184) = (v146, v147, v148);
										break 'b25;
									}
								}
								v185 = bic_r(v157, v125);
								v186 = any(&v185);
								if v186 {
									v198 = v145.wrapping_add(1u32);
									(v144, v145, v146, v147, v148) = (v185, v198, v182, v183, v184);
									continue 'l13;
								} else {
									(v151, v152, v153) = (v183, v182, v184);
									break 'b18;
								}
							} else {
								(v151, v152, v153) = (v147, v146, v148);
								break 'b18;
							}
						} else {
							(v151, v152, v153) = (v147, v146, v148);
							break 'b18;
						}
					}
					if v127 {
						'b30: {
							v202 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v202 != 0u32)) {
								v213 = 0u32;
								break 'b30;
							} else {
								v208 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v209 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v208);
								v211 = (((v209.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v213 = v211;
								break 'b30;
							}
						}
						v214 = v77.wrapping_add(28u64);
						v215 = (((v214 as u64)) as *const u32).read_unaligned();
						v216 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v215);
						v218 = (((v216.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v219 = 4u32.wrapping_mul(v140);
						v224 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v213 as u32), v151))), R([vdupq_n_u32(0); 1])))[first(&v126) & 7] as u64);
						v225 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v88, 4u32, v224);
						if ((!v225)) {
							return ;
						} else {
							if v127 {
								v234 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v218 as u32), v152))), R([vdupq_n_u32(0); 1])))[first(&v126) & 7] as u64);
								v235 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v88, 7u32, v234);
								if ((!v235)) {
									return ;
								} else {
									if v127 {
										v242 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v243 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v242);
										i56169acd4ba64dbb(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v132, v135, v243, v137, v141, 2u32);
										v246 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v247 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v246);
										v248 = (((v214 as u64)) as *const u32).read_unaligned();
										v249 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v248);
										v251 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v252 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v126, v63, v251);
										(v255, v256, v257, v258) = (v126, 0u32, splat(v218 as u32), splat(v213 as u32));
										'l39: loop {
											'b44: {
												v259 = any(&v255);
												if v259 {
													v265 = splat(if ((v256 < v137)) { u32::MAX } else { 0 });
													v266 = and_r(v255, v265);
													v267 = any(&v266);
													if v267 {
														'b51: {
															v270 = v135.wrapping_add(324u64);
															v271 = (((v270 as u64)) as *const u32).read_unaligned();
															v278 = (((v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v271.wrapping_mul(v256).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v281 = splat(if ((v278.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
															v282 = and_r(v266, v281);
															v283 = bic_r(v266, v282);
															v284 = bic_r(v283, v125);
															v285 = any(&v284);
															if v285 {
																v288 = ibca6ea9c43aae223(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v284, v132, v135, v256, v141);
																if v288 {
																	v296 = (((v270 as u64)) as *const u32).read_unaligned();
																	v302 = v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v296.wrapping_mul(v256).wrapping_add(3u32))) as u64)));
																	(((v302 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(536870912u32 as u32), v257))[last(&v284)] as u32));
																	v307 = bsl_r(v284, add_r(v257, splat(((v278 & 268435455u32)) as u32)), v257);
																	(v291, v292) = (v307, v258);
																	break 'b51;
																} else {
																	v309 = (((v270 as u64)) as *const u32).read_unaligned();
																	v315 = v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v309.wrapping_mul(v256).wrapping_add(3u32))) as u64)));
																	(((v315 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(536870912u32 as u32), v258))[last(&v284)] as u32));
																	v320 = bsl_r(v284, add_r(v258, splat(((v278 & 268435455u32)) as u32)), v258);
																	(v291, v292) = (v257, v320);
																	break 'b51;
																}
															} else {
																(v291, v292) = (v257, v258);
																break 'b51;
															}
														}
														v293 = bic_r(v266, v125);
														v294 = any(&v293);
														if v294 {
															v322 = v256.wrapping_add(1u32);
															(v255, v256, v257, v258) = (v293, v322, v291, v292);
															continue 'l39;
														} else {
															(v261, v262) = (v292, v291);
															break 'b44;
														}
													} else {
														(v261, v262) = (v258, v257);
														break 'b44;
													}
												} else {
													(v261, v262) = (v258, v257);
													break 'b44;
												}
											}
											if v127 {
												(((v247.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v261)[last(&v126)] as u32));
												(((v247.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
												(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v262)[last(&v126)] as u32));
												(((v249.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v140);
												v333 = v252.wrapping_add(336u64);
												v334 = cat_w(v153, R([vdupq_n_u32(0); 1]));
												v335 = (((v333 as u64)) as *const u64).read_unaligned();
												(((v333 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v335 as u64), v334))[last(&v126)] as u64));
												return ;
											} else {
												return ;
											}
										}
									} else {
										return ;
									}
								}
							} else {
								return ;
							}
						}
					} else {
						return ;
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_semi_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8c69a7156e06abd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v54: u64;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u64;
	let mut v173: u64;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v184: u32;
	let mut v185: u64;
	let mut v188: u64;
	let mut v189: bool;
	let mut v192: u32;
	let mut v193: u64;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: R<1>;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v237: R<1>;
	v11 = k;
	v54 = 0u64;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (cx.fp as u64).wrapping_add(7936);
	v62 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v64 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v64 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	core::ptr::copy((v62 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v67 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, a27);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v89 = add_r(splat(a27.wrapping_sub(v71).wrapping_mul(8u32) as u32), a28);
			v94 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v89, splat(v94 as u32));
			v96 = v95;
			v97 = bic_r(v11, v96);
			v98 = any(&v97);
			if v98 {
				'b8: {
					v101 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v102 = (v101 != 0u32);
					if v102 {
						v117 = splat(if v102 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v115 = bsl_r(v97, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
						v117 = v115;
						break 'b8;
					}
				}
				v118 = bsl_r(v97, v117, v95);
				v105 = v118;
				break 'b7;
			} else {
				v105 = v95;
				break 'b7;
			}
		}
		v106 = v105;
		v107 = and_r(v11, v106);
		v108 = bic_r(v11, v107);
		v109 = any(&v108);
		if v109 {
			v121 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v122 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v108, v61, v121);
			v124 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v108, v61, v124);
			v127 = (((v125.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v131 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v127 as u32), v89), splat(3u32 as u32))));
			v134 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v108, v131), 1);
			v135 = (((v78 as u64)) as *const u32).read_unaligned();
			v138 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
			v139 = and_r(v108, v138);
			v140 = orr_r(v107, v139);
			v141 = bic_r(v108, v140);
			v142 = any(&v141);
			if v142 {
				v145 = v75.wrapping_add(20u64);
				v146 = (((v145 as u64)) as *const u32).read_unaligned();
				v147 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v141, v61, v146);
				v148 = i5fb876f8ac967a10(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v141, v122, v147, v125, v89, v135, 3u32);
				v150 = ceq_r(v148, splat(4294967295u32 as u32));
				v151 = and_r(v141, v150);
				v152 = orr_r(v140, v151);
				v153 = bic_r(v141, v152);
				v154 = any(&v153);
				if v154 {
					'b17: {
						v157 = (cx.fp as u64).wrapping_add(21248);
						v158 = v75.wrapping_add(24u64);
						v159 = (((v158 as u64)) as *const u32).read_unaligned();
						v160 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v159);
						v162 = (((v75.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v163 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v162);
						v165 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v167 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v169 = (((v75.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v170 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v169);
						v171 = (cx.fp as u64).wrapping_add(23040);
						i0ec8fdd2d15a0caa(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v75, v160, v163, 8u32, v165, v167, v170);
						v173 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v173 as u64) as *const u8, (v171 as u64) as *mut u8, 56);
						core::ptr::copy((v171 as u64) as *const u8, (v157 as u64) as *mut u8, 56);
						v176 = i472e3da6c54709c7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v122, v125, v89, v135);
						v177 = v176;
						v178 = and_r(v153, v177);
						v179 = bic_r(v153, v177);
						v180 = any(&v178);
						if v180 {
							v184 = (((v75.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v185 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v178, v61, v184);
							v188 = v185;
							break 'b17;
						} else {
							v188 = v54;
							break 'b17;
						}
					}
					'b20: {
						v189 = any(&v179);
						if v189 {
							v192 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v193 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v179, v61, v192);
							v194 = bsl_w(v179, splat64(v193 as u64), splat64(v188 as u64));
							v197 = v194;
							break 'b20;
						} else {
							v197 = splat64(v188 as u64);
							break 'b20;
						}
					}
					v198 = and_r(v134, splat(268435455u32 as u32));
					v199 = v75.wrapping_add(8u64);
					v200 = (((v199 as u64)) as *const u32).read_unaligned();
					v201 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v200);
					v202 = v75.wrapping_add(12u64);
					v203 = (((v202 as u64)) as *const u32).read_unaligned();
					v204 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v203);
					v205 = (((v145 as u64)) as *const u32).read_unaligned();
					v206 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v205);
					v207 = (((v158 as u64)) as *const u32).read_unaligned();
					v208 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v207);
					v209 = ib671044bae05fb13(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v122, v201, v204, v206, v208, v157, v125, v89, v148, 3u32);
					v210 = (((v199 as u64)) as *const u32).read_unaligned();
					v211 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v210);
					v212 = (((v202 as u64)) as *const u32).read_unaligned();
					v213 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v212);
					v214 = (((v145 as u64)) as *const u32).read_unaligned();
					v215 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v214);
					v216 = (((v158 as u64)) as *const u32).read_unaligned();
					v217 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v216);
					v218 = i45f394b31ef66c5b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, splat64(v61 as u64), splat64(v122 as u64), splat64(v211 as u64), splat64(v213 as u64), splat64(v215 as u64), splat64(v217 as u64), splat64(v157 as u64), splat64(v125 as u64), v89, v148, 3u32, v197, v198);
					v219 = add_r(v198, v218);
					(v221, v222) = (v153, v219);
					'l21: loop {
						v223 = any(&v221);
						if v223 {
							v227 = clt_r(v222, add_r(v198, v209));
							v228 = and_r(v221, v227);
							v229 = any(&v228);
							if v229 {
								ib4244bc04bf21cc1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v228, v197, v222);
								v233 = bic_r(v228, v152);
								v234 = any(&v233);
								if v234 {
									v237 = add_r(v222, splat(1u32 as u32));
									(v221, v222) = (v233, v237);
									continue 'l21;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8d2c7c9e0aade73(cx: Cx) {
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
	ibd78ce0a65e05301(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8e896c71dad6dc3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v4: R<1>;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v29: u64;
	let mut v36: u64;
	let mut v34: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v47: u64;
	'b3: {
		v4 = k;
		v20 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = (v20.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v24 = 1u32.wrapping_add(a3);
		v26 = i414b4f81fd53c055(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v24, a4.wrapping_shr(10u32 as u32));
		if ((v23 >= 8u32)) {
			v29 = (!0u64);
			v36 = v29;
			break 'b3;
		} else {
			v34 = 1u64.wrapping_shl(((v23.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v36 = v34;
			break 'b3;
		}
	}
	'b6: {
		v39 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v26, (((a4 & 1023u32)).wrapping_mul(v23)), 8u32);
		v40 = (v39 & v36);
		if ((v40 == v36)) {
			v44 = i34f41e073d7fbb5f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v40;
			break 'b6;
		}
	}
	return v47;
}

/// `atoms_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia917e833fc19f4fd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v17 = 0u32;
	v18 = lda_u64(a0, v3);
	v19 = add64(a0, splat64(8u64 as u64));
	v20 = lda_u32(v19, v3);
	v24 = lda_u32(add64(v18, cat_w(add_r(v20, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v25 = lda_u64(a0, v3);
	v26 = lda_u32(v19, v3);
	v30 = lda_u32(add64(v25, cat_w(add_r(v26, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v31 = add_r(v24, v30);
	v32 = lda_u64(a0, v3);
	v33 = lda_u32(v19, v3);
	v37 = lda_u32(add64(v32, cat_w(add_r(v33, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v38 = lda_u32(v19, v3);
	v39 = add_r(v38, splat(80u32 as u32));
	v42 = and_r(v39, splat(((!7u32)) as u32));
	v43 = lda_u64(a0, v3);
	v46 = lda_u32(add64(v43, cat_w(v39, R([vdupq_n_u32(0); 1]))), v3);
	v49 = add_r(v42, mul_r(v46, splat((8i64 as i32) as u32)));
	v51 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v53 = and_r((lo::<1, 2>(a2)), v37);
	(v55, v56, v57, v58) = (v3, v53, splat(v17 as u32), v8);
	'l1: loop {
		'b6: {
			v59 = lda_u64(a0, v55);
			v61 = add_r(v49, mul_r(splat(8u32 as u32), v56));
			v64 = lda_u32(add64(v59, cat_w(v61, R([vdupq_n_u32(0); 1]))), v55);
			v66 = ceq_r(v64, splat(0u32 as u32));
			v67 = and_r(v55, v66);
			v68 = bsl_r(v67, splat(4294967295u32 as u32), v57);
			v69 = orr_r(v58, v67);
			v70 = bic_r(v55, v69);
			v71 = any(&v70);
			if v71 {
				'b7: {
					v73 = sub_r(v64, splat(1u32 as u32));
					v74 = lda_u64(a0, v70);
					v78 = lda_u32(add64(v74, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
					v79 = ceq_r(v78, v51);
					v81 = and_r(v79, cge_r(v73, v24));
					v83 = and_r(v81, clt_r(v73, v31));
					v84 = v83;
					v85 = and_r(v70, v84);
					v86 = any(&v85);
					if v86 {
						v95 = if4cced72440cf8e1(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v85, a0, sub_r(v73, v24), a1);
						v96 = bsl_r(v85, v95, v83);
						v99 = v96;
						break 'b7;
					} else {
						v99 = v83;
						break 'b7;
					}
				}
				v100 = v99;
				v101 = and_r(v70, v100);
				v102 = bsl_r(v101, v73, v68);
				v103 = orr_r(v69, v101);
				(v89, v90) = (v103, v102);
				break 'b6;
			} else {
				(v89, v90) = (v69, v68);
				break 'b6;
			}
		}
		v91 = bic_r(v55, v89);
		v92 = any(&v91);
		if v92 {
			v106 = and_r(add_r(v56, splat(1u32 as u32)), v37);
			if v92 {
				(v55, v56, v57, v58) = (v91, v106, v90, v89);
				continue 'l1;
			} else {
				return v90;
			}
		} else {
			return v90;
		}
	}
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia935cbc36832cd5e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) -> u64 {
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	v8 = (a2 ^ a3);
	v9 = (v8 as u32);
	v11 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = v11.wrapping_shl(16u32 as u32);
	v14 = (v12 | v11.wrapping_shr(16u32 as u32));
	v15 = v9.wrapping_shl(16u32 as u32);
	v17 = (v15 | v9.wrapping_shr(16u32 as u32));
	v18 = (v9 ^ v14);
	v20 = v18.wrapping_mul(((18446744072069020081u64 as u32)));
	v21 = (v11 ^ v17);
	v23 = v21.wrapping_mul(((18446744071661406839u64 as u32)));
	v25 = (v20 ^ v20.wrapping_shr(15u32 as u32));
	v27 = (v23 ^ v23.wrapping_shr(13u32 as u32));
	v29 = (v25 ^ v27.wrapping_shr(16u32 as u32));
	v31 = (v27 ^ v25.wrapping_shr(16u32 as u32));
	v32 = (v29 as u64);
	return (((((v31 as u64)).wrapping_shl(32u64 as u32)) | v32));
}

/// `wave_join_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9453437b8732f03(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_order`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia94a34031388a9b1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v96: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v168: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v125: bool;
	let mut v175: bool;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v177: R<2>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v120: R<1>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v180: R<2>;
	let mut v183: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v331: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v204: u32;
	let mut v211: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v163: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v213: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<2>;
	let mut v343: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v362: bool;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v377: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v265: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v252: R<1>;
	let mut v273: bool;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v281: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v291: R<1>;
	let mut v296: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v304: R<1>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v323: R<1>;
	'b4: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v28 = add64(a0, splat64(184u64 as u64));
		v29 = lda_u64(v28, v6);
		v30 = a1;
		v32 = sub64(v30, v29);
		v34 = lo::<1, 2>(({ let w0 = l64(v32); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }));
		v35 = add_r(v34, splat(40u32 as u32));
		v39 = lda_u32(add64(v29, cat_w(add_r(v35, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v40 = add_r(v34, splat(56u32 as u32));
		v44 = lda_u32(add64(v29, cat_w(add_r(v40, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v45 = add64(a0, splat64(340u64 as u64));
		v48 = cat_w(and_r(v35, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
		v51 = lda_u32(add64(v29, cat_w(v35, R([vdupq_n_u32(0); 1]))), v6);
		sta_u32(v45, v6, (lo::<1, 2>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))))));
		v58 = cne_r(v44, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			v64 = cat_w(and_r(v40, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v67 = lda_u32(add64(v29, cat_w(v40, R([vdupq_n_u32(0); 1]))), v59);
			v71 = lo::<1, 2>(add64(v64, mul64(sx64(v67), splat64((8i64 as i64) as u64))));
			(v94, v95) = (v59, splat(0u32 as u32));
			'l3: loop {
				'b11: {
					v96 = any(&v94);
					if v96 {
						'b14: {
							v98 = clt_r(v95, v44);
							v99 = v98;
							v100 = and_r(v94, v99);
							v101 = any(&v100);
							if v101 {
								v108 = lda_u64(add64(v29, cat_w(add_r(v71, mul_r(splat(8u32 as u32), v95)), R([vdupq_n_u32(0); 1]))), v100);
								v109 = i64b6e3dc4727f8fc(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v100, a0, 0u32);
								v111 = bsl_r(v100, lt64s(v108, v109), v98);
								v114 = v111;
								break 'b14;
							} else {
								v114 = v98;
								break 'b14;
							}
						}
						v115 = v114;
						v116 = and_r(v94, v115);
						v117 = any(&v116);
						if v117 {
							v120 = bsl_r(v116, add_r(v95, splat(1u32 as u32)), v95);
							(v94, v95) = (v116, v120);
							continue 'l3;
						} else {
							(v123, v124) = (v59, v95);
							break 'b11;
						}
					} else {
						(v123, v124) = (v59, v95);
						break 'b11;
					}
				}
				'l11: loop {
					'b25: {
						v125 = any(&v123);
						if v125 {
							'b30: {
								v141 = clt_r(v124, v44);
								v142 = v141;
								v143 = and_r(v123, v142);
								v144 = any(&v143);
								if v144 {
									v151 = lda_u64(add64(v29, cat_w(add_r(v71, mul_r(splat(8u32 as u32), v124)), R([vdupq_n_u32(0); 1]))), v143);
									v152 = i64b6e3dc4727f8fc(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v143, a0, 0u32);
									v154 = bsl_r(v143, eq64(v151, v152), v141);
									v157 = v154;
									break 'b30;
								} else {
									v157 = v141;
									break 'b30;
								}
							}
							v158 = v157;
							v159 = and_r(v123, v158);
							v160 = any(&v159);
							if v160 {
								v163 = bsl_r(v159, add_r(v124, splat(1u32 as u32)), v124);
								(v123, v124) = (v159, v163);
								continue 'l11;
							} else {
								break 'b25;
							}
						} else {
							break 'b25;
						}
					}
					v128 = cgt_r(v95, splat(0u32 as u32));
					v129 = bic_r(v59, v128);
					v133 = bsl_r(v59, mul_r(bsl_r(v129, splat(0u32 as u32), sub_r(v95, splat(1u32 as u32))), splat(64u32 as u32)), splat(0u32 as u32));
					v134 = mul_r(v124, splat(64u32 as u32));
					v136 = clt_r(v134, v39);
					v137 = bic_r(v59, v136);
					v139 = bsl_r(v59, bsl_r(v137, v39, v134), v39);
					(v74, v75) = (v139, v133);
					break 'b4;
				}
			}
		} else {
			(v74, v75) = (v39, splat(0u32 as u32));
			break 'b4;
		}
	}
	'b13: {
		v77 = lda_u32(add64(a1, splat64(0u64 as u64)), v6);
		v78 = add_r(v34, splat(72u32 as u32));
		v82 = lda_u32(add64(v29, cat_w(add_r(v78, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v83 = cne_r(v82, splat(0u32 as u32));
		v84 = v83;
		v85 = and_r(v6, v84);
		v86 = add64(a0, splat64(304u64 as u64));
		v87 = lda_u32(v86, v85);
		v90 = and_r(v83, cge_r(v87, v77));
		v91 = and_r(v6, v90);
		v92 = any(&v91);
		if v92 {
			(v172, v173, v174) = (v91, 0u32, splat64(2685821657736338717u64 as u64));
			'l12: loop {
				'b28: {
					v175 = any(&v172);
					if v175 {
						v192 = clt_r(splat(v173 as u32), v77);
						v193 = and_r(v172, v192);
						v194 = any(&v193);
						if v194 {
							v197 = i64b6e3dc4727f8fc(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v193, a0, v173);
							v201 = bsl_w(v193, mul64(eor_r(v174, v197), splat64(15485907386658061715u64 as u64)), v174);
							if v194 {
								v204 = v173.wrapping_add(1u32);
								(v172, v173, v174) = (v193, v204, v201);
								continue 'l12;
							} else {
								v177 = v201;
								break 'b28;
							}
						} else {
							v177 = v174;
							break 'b28;
						}
					} else {
						v177 = v174;
						break 'b28;
					}
				}
				v180 = cat_w(and_r(v78, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
				v183 = lda_u32(add64(v29, cat_w(v78, R([vdupq_n_u32(0); 1]))), v91);
				v187 = lo::<1, 2>(add64(v180, mul64(sx64(v183), splat64((1i64 as i64) as u64))));
				v189 = lo::<1, 2>(shr64(v177, (56u64 as u32) % 64));
				(v207, v208, v209, v210) = (v91, v75, v74, v12);
				'l33: loop {
					'b45: {
						v211 = any(&v207);
						if v211 {
							v216 = clt_r(v208, v74);
							v217 = and_r(v207, v216);
							v218 = any(&v217);
							if v218 {
								'b55: {
									v224 = lda_u8(add64(v29, cat_w(add_r(v187, v208), R([vdupq_n_u32(0); 1]))), v217);
									v226 = ceq_r(v224, v189);
									v227 = v226;
									v228 = and_r(v217, v227);
									v229 = any(&v228);
									if v229 {
										v232 = lda_u64(v28, v228);
										v233 = lda_u32(v45, v228);
										v238 = lda_u32(add64(v232, cat_w(add_r(v233, mul_r(splat(4u32 as u32), v208)), R([vdupq_n_u32(0); 1]))), v228);
										v239 = i3031fc445fba51e1(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v228, a0, v28, v238, v77);
										v241 = bsl_r(v228, ceq_r(v239, splat((0i64 as i32) as u32)), v226);
										v244 = v241;
										break 'b55;
									} else {
										v244 = v226;
										break 'b55;
									}
								}
								v245 = v244;
								v246 = and_r(v217, v245);
								v247 = bsl_r(v246, v208, v209);
								v248 = orr_r(v210, v246);
								v249 = bic_r(v217, v248);
								v250 = any(&v249);
								if v250 {
									v252 = add_r(v208, splat(1u32 as u32));
									(v207, v208, v209, v210) = (v249, v252, v247, v248);
									continue 'l33;
								} else {
									v213 = v247;
									break 'b45;
								}
							} else {
								v213 = v209;
								break 'b45;
							}
						} else {
							v213 = v209;
							break 'b45;
						}
					}
					if v92 {
						'b62: {
							v256 = clt_r(v213, v74);
							v257 = and_r(v91, v256);
							v258 = any(&v257);
							if v258 {
								v261 = add_r(v213, splat(1u32 as u32));
								v262 = bsl_r(v257, v261, v213);
								(v271, v272) = (v257, v262);
								'l61: loop {
									'b69: {
										v273 = any(&v271);
										if v273 {
											v275 = clt_r(v272, v74);
											v276 = v275;
											v277 = and_r(v271, v276);
											v281 = lda_u8(add64(v29, cat_w(add_r(v187, v272), R([vdupq_n_u32(0); 1]))), v277);
											v285 = and_r(v275, ceq_r(v281, v189));
											v286 = and_r(v271, v285);
											v287 = any(&v286);
											if v287 {
												v291 = bsl_r(v286, add_r(v272, splat(1u32 as u32)), v272);
												(v271, v272) = (v286, v291);
												continue 'l61;
											} else {
												(v294, v295) = (v257, v272);
												break 'b69;
											}
										} else {
											(v294, v295) = (v257, v272);
											break 'b69;
										}
									}
									'l69: loop {
										v296 = any(&v294);
										if v296 {
											'b74: {
												v298 = cgt_r(v295, v261);
												v299 = v298;
												v300 = and_r(v294, v299);
												v301 = any(&v300);
												if v301 {
													v304 = sub_r(v295, splat(1u32 as u32));
													v305 = lda_u64(v28, v300);
													v306 = lda_u32(v45, v300);
													v311 = lda_u32(add64(v305, cat_w(add_r(v306, mul_r(splat(4u32 as u32), v304)), R([vdupq_n_u32(0); 1]))), v300);
													v312 = i3031fc445fba51e1(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v300, a0, v28, v311, v77);
													v314 = bsl_r(v300, cne_r(v312, splat((0i64 as i32) as u32)), v298);
													v317 = v314;
													break 'b74;
												} else {
													v317 = v298;
													break 'b74;
												}
											}
											v318 = v317;
											v319 = and_r(v294, v318);
											v320 = any(&v319);
											if v320 {
												v323 = bsl_r(v319, sub_r(v295, splat(1u32 as u32)), v295);
												(v294, v295) = (v319, v323);
												continue 'l69;
											} else {
												v265 = v295;
												break 'b62;
											}
										} else {
											v265 = v295;
											break 'b62;
										}
									}
								}
							} else {
								v265 = v213;
								break 'b62;
							}
						}
						sta_u32(add64(a0, splat64(328u64 as u64)), v91, v213);
						sta_u32(add64(a0, splat64(332u64 as u64)), v91, v265);
						v168 = v91;
						break 'b13;
					} else {
						v168 = v12;
						break 'b13;
					}
				}
			}
		} else {
			v168 = v12;
			break 'b13;
		}
	}
	v169 = bic_r(v6, v168);
	v170 = any(&v169);
	if v170 {
		(v328, v329, v330) = (v169, v75, v74);
		'l29: loop {
			'b42: {
				v331 = any(&v328);
				if v331 {
					v334 = clt_r(v329, v330);
					v335 = and_r(v328, v334);
					v336 = any(&v335);
					if v336 {
						v340 = R(core::array::from_fn(|r| vshlq_u32(add_r(v329, v330).0[r], vdupq_n_s32(-1))));
						v341 = lda_u32(v86, v335);
						v342 = lda_u64(v28, v335);
						v343 = lda_u32(v45, v335);
						v348 = lda_u32(add64(v342, cat_w(add_r(v343, mul_r(splat(4u32 as u32), v340)), R([vdupq_n_u32(0); 1]))), v335);
						v349 = i3031fc445fba51e1(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v335, a0, v28, v348, v341);
						v351 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v349.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v352 = and_r(v335, v351);
						v353 = bic_r(v335, v351);
						v355 = bsl_r(v352, add_r(v340, splat(1u32 as u32)), v329);
						v356 = bsl_r(v353, v340, v330);
						v357 = bic_r(v335, v168);
						(v328, v329, v330) = (v357, v355, v356);
						continue 'l29;
					} else {
						(v360, v361) = (v169, v329);
						break 'b42;
					}
				} else {
					(v360, v361) = (v169, v329);
					break 'b42;
				}
			}
			'l42: loop {
				'b54: {
					v362 = any(&v360);
					if v362 {
						'b58: {
							v369 = clt_r(v361, v39);
							v370 = v369;
							v371 = and_r(v360, v370);
							v372 = any(&v371);
							if v372 {
								v375 = lda_u32(v86, v371);
								v376 = lda_u64(v28, v371);
								v377 = lda_u32(v45, v371);
								v382 = lda_u32(add64(v376, cat_w(add_r(v377, mul_r(splat(4u32 as u32), v361)), R([vdupq_n_u32(0); 1]))), v371);
								v383 = i3031fc445fba51e1(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v371, a0, v28, v382, v375);
								v385 = bsl_r(v371, ceq_r(v383, splat((0i64 as i32) as u32)), v369);
								v388 = v385;
								break 'b58;
							} else {
								v388 = v369;
								break 'b58;
							}
						}
						v389 = v388;
						v390 = and_r(v360, v389);
						v391 = any(&v390);
						if v391 {
							v394 = bsl_r(v390, add_r(v361, splat(1u32 as u32)), v361);
							v395 = bic_r(v390, v168);
							(v360, v361) = (v395, v394);
							continue 'l42;
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				sta_u32(add64(a0, splat64(328u64 as u64)), v169, v329);
				sta_u32(add64(a0, splat64(332u64 as u64)), v169, v361);
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `ord_a1`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia95872cbe7f64455(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v25: R<1>;
	let mut v19: u32;
	let mut v21: R<1>;
	let mut v26: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v28: R<1>;
	let mut v48: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v51: u64;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
			(v23, v24, v25) = (v2, 64u64, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v26 = any(&v23);
					if v26 {
						v42 = lt64(splat64(v24 as u64), cat_w(v17, R([vdupq_n_u32(0); 1])));
						v43 = and_r(v23, v42);
						v44 = any(&v43);
						if v44 {
							v48 = bsl_r(v43, add_r(v25, splat(1u32 as u32)), v25);
							if v44 {
								v51 = v24.wrapping_mul(16u64);
								(v23, v24, v25) = (v43, v51, v48);
								continue 'l3;
							} else {
								v28 = v48;
								break 'b9;
							}
						} else {
							v28 = v25;
							break 'b9;
						}
					} else {
						v28 = v25;
						break 'b9;
					}
				}
				v31 = ceq_r(and_r(v28, splat(1)), splat(0u32 as u32));
				v32 = and_r(v2, v31);
				v33 = bic_r(v2, v31);
				v35 = lda_u32(add64(a0, splat64(132u64 as u64)), v32);
				v37 = lda_u32(add64(a0, splat64(120u64 as u64)), v33);
				v38 = bsl_r(v33, v37, v35);
				v21 = v38;
				break 'b4;
			}
		} else {
			v19 = iee30798a87ecade1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v21 = splat(v19 as u32);
			break 'b4;
		}
	}
	return v21;
}

/// `merge_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia97f999ea8e7f6a8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v8: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v108: R<1>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: u32;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v122: R<1>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: u32;
	let mut v170: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: bool;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v186: R<2>;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: bool;
	let mut v211: bool;
	let mut v208: u32;
	let mut v209: bool;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v221: u32;
	let mut v222: bool;
	let mut v229: bool;
	let mut v226: u32;
	let mut v227: bool;
	let mut v232: R<2>;
	let mut v234: R<2>;
	v8 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(8704);
	v57 = (cx.fp as u64).wrapping_add(14336);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(94208);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v8, a5, a3, a29);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v8, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = a29.wrapping_sub(v66);
			v84 = ceq_r(a30, splat(0u32 as u32));
			v85 = and_r(v8, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v88 = a27.wrapping_add(0u64);
					v93 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v94 = (v82 >= v93);
					if v94 {
						v108 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v105 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v106 = (v105 != 0u32);
							if v106 {
								v121 = splat(if v106 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v117 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v119 = bsl_r(v85, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
								v121 = v119;
								break 'b13;
							}
						}
						v122 = bsl_r(v85, v121, splat(if v94 { u32::MAX } else { 0 }));
						v108 = v122;
						break 'b8;
					}
				}
				v109 = v108;
				v110 = bic_r(v85, v109);
				v112 = (words1(bsl_r(v110, splat(0u32 as u32), splat(1u32 as u32)))[first(&v85) & 7] as u32);
				(((v88 as u64)) as *mut u32).write_unaligned(v112);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v99 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v100 = (v99 != 0u32);
		if v100 {
			return ;
		} else {
			'b16: {
				v125 = fla((cx.fp as u64).wrapping_add(20992), 216);
				v126 = fla((cx.fp as u64).wrapping_add(27904), 216);
				i4a385651ab7ef82e(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v8, v56, v70, v73, false);
				v128 = fla((cx.fp as u64).wrapping_add(97280), 216);
				cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(97280), &v8, 216);
				cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v8, 216);
				v132 = ld_u64(((cx.fp as u64).wrapping_add(27904).wrapping_add(192u64)) as *const u8, iota(0), 216);
				v134 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v135 = fla((cx.fp as u64).wrapping_add(34816), 64);
				v136 = v70.wrapping_add(4u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v8, v56, v137);
				v139 = fla((cx.fp as u64).wrapping_add(36864), 64);
				icf65332207aff7f6(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v8, v138, v134);
				v141 = fla((cx.fp as u64).wrapping_add(80384), 64);
				cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(80384), &v8, 64);
				cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v8, 64);
				v144 = (((v136 as u64)) as *const u32).read_unaligned();
				v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v8, v56, v144);
				i8afacc50d01d9cb4(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v8, v135, a30, a31, a27);
				v147 = cne_r(a30, splat(0u32 as u32));
				v148 = v147;
				v149 = bic_r(v8, v148);
				v150 = any(&v149);
				if v150 {
					v152 = fla((cx.fp as u64).wrapping_add(77312), 64);
					cpyb((cx.fp as u64).wrapping_add(77312), (cx.fp as u64).wrapping_add(34816), &v149, 64);
					v154 = ld_u64(((cx.fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
					v155 = (((cx.fp as u64).wrapping_add(77312).wrapping_add(first(&v149) as u64 * 64)) as *const u64).read_unaligned();
					v157 = (((v155.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v159 = bsl_r(v149, splat(if ((v157 != 0u32)) { u32::MAX } else { 0 }), v147);
					v162 = v159;
					break 'b16;
				} else {
					v162 = v147;
					break 'b16;
				}
			}
			v163 = v162;
			v164 = and_r(v8, v163);
			v165 = bic_r(v8, v164);
			v166 = any(&v165);
			if v166 {
				v169 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v170 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v165, v56, v169);
				v172 = (((v73.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v173 = v145.wrapping_add(432u64);
				v174 = (((cx.fp as u64).wrapping_add(27904).wrapping_add(192u64).wrapping_add(first(&v165) as u64 * 216)) as *const u64).read_unaligned();
				v175 = id96895c0de72612a(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v165, v174, v170, v172, v173);
				if ((!v175)) {
					v179 = fla((cx.fp as u64).wrapping_add(77312), 64);
					cpyb((cx.fp as u64).wrapping_add(77312), (cx.fp as u64).wrapping_add(34816), &v165, 64);
					v181 = ld_u64(((cx.fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
					{ let a = l64(add64(v181, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); let b = bits(&v165); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					return ;
				} else {
					if v166 {
						'b25: {
							v186 = fla((cx.fp as u64).wrapping_add(39168), 104);
							v188 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v189 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v165, v56, v188);
							v190 = fla((cx.fp as u64).wrapping_add(77312), 64);
							cpyb((cx.fp as u64).wrapping_add(77312), (cx.fp as u64).wrapping_add(34816), &v165, 64);
							v192 = ld_u64(((cx.fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
							v194 = lda_u32(add64(v192, splat64(4u64 as u64)), v165);
							v195 = fla((cx.fp as u64).wrapping_add(42496), 104);
							ic37377137f88882b(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v165, splat64(v189 as u64), v125, v194);
							v197 = fla((cx.fp as u64).wrapping_add(103424), 104);
							cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(103424), &v165, 104);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v165, 104);
							ib7be69337b33d8dc(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v165, v125, v135, v145, v186, 2u32, v81);
							v201 = v81.wrapping_add(360u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = (v202 != 0u32);
							if v203 {
								v211 = v203;
								break 'b25;
							} else {
								v208 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v209 = (v208 != 0u32);
								v211 = v209;
								break 'b25;
							}
						}
						'b28: {
							if ((!v211)) {
								v214 = fla((cx.fp as u64).wrapping_add(45824), 480);
								i42baf06f12b75d9e(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v165, v125, splat64(v145 as u64));
								v216 = fla((cx.fp as u64).wrapping_add(114688), 480);
								cpyb((cx.fp as u64).wrapping_add(45824), (cx.fp as u64).wrapping_add(114688), &v165, 480);
								id2c111f31a76eb0a(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v165, v145, v214, v81);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						'b31: {
							v221 = (((v201 as u64)) as *const u32).read_unaligned();
							v222 = (v221 != 0u32);
							if v222 {
								v229 = v222;
								break 'b31;
							} else {
								v226 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v227 = (v226 != 0u32);
								v229 = v227;
								break 'b31;
							}
						}
						if ((!v229)) {
							v232 = fla((cx.fp as u64).wrapping_add(61184), 480);
							i42baf06f12b75d9e(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v165, v125, splat64(v145 as u64));
							v234 = fla((cx.fp as u64).wrapping_add(114688), 480);
							cpyb((cx.fp as u64).wrapping_add(61184), (cx.fp as u64).wrapping_add(114688), &v165, 480);
							i8d3b1561b499fdf4(Cx { fp: cx.fp.wrapping_add(77312), ..cx }, v165, v125, v145, v232, v81);
							return ;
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
	}
}

/// `merge_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia982d0a41c41a44d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rl_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia986ccd32fc62201(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v41: R<2>;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v46: u64;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v77: u32;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v92: R<1>;
	let mut v94: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = i3f9fc8ac75cf5e29(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i6fdfa56572fd0147(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, a3, a4);
			v27 = fla((cx.fp as u64).wrapping_add(15616), 80);
			ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, v26);
			v29 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v23, 80);
			v31 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, v27, splat(a4 as u32), v20);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b10: {
				if v37 {
					v43 = 0u32;
					'l9: loop {
						v44 = fla((cx.fp as u64).wrapping_add(7168), 32);
						v46 = ((v43 as u64)).wrapping_mul(8u64);
						v47 = add64(v44, splat64(v46 as u64));
						v48 = 11u32.wrapping_add(v43);
						v49 = i6fdfa56572fd0147(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, a3, a4);
						v50 = fla((cx.fp as u64).wrapping_add(15616), 80);
						ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, v49);
						v52 = fla((cx.fp as u64).wrapping_add(27648), 80);
						cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v36, 80);
						v54 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, v50, splat(a4 as u32), splat(v48 as u32));
						{ let i = words1(iota(0)); stj_u64(v36, v54, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v37 {
							v77 = v43.wrapping_add(1u32);
							if v37 {
								if ((v77 < 4u32)) {
									v43 = v77;
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v60 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v63 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v36, v60), 1);
			v64 = fla((cx.fp as u64).wrapping_add(7168), 32);
			v65 = fla((cx.fp as u64).wrapping_add(8192), 12);
			v66 = idda9e51145b02091(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v36, splat64(a0 as u64), v63, v64, v65);
			v68 = ceq_r(v66, R([vdupq_n_u32(0); 1]));
			v69 = and_r(v36, v68);
			v70 = bsl_w(v69, splat64((0i64 as i64) as u64), v35);
			v71 = orr_r(v34, v69);
			v72 = bic_r(v36, v71);
			v73 = any(&v72);
			if v73 {
				v85 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v86 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v72, a0, v85);
				v87 = fla((cx.fp as u64).wrapping_add(8196), 12);
				v88 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v92 = lda_u32(add64(v86, cat_w(add_r(v88, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v72);
				v94 = bsl_w(v72, cat_w(v92, R([vdupq_n_u32(0); 1])), v70);
				v41 = v94;
				break 'b8;
			} else {
				v41 = v70;
				break 'b8;
			}
		} else {
			v41 = v35;
			break 'b8;
		}
	}
	return v41;
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia988f8dd03439f2b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) {
	let mut v2: R<1>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: R<1>;
	let mut v77: R<2>;
	'b3: {
		v2 = k;
		v29 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = clt_r(a1, splat(v29 as u32));
		v42 = bic_r(v2, v41);
		v45 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
		v46 = bic_r(v42, v45);
		v48 = bsl_r(v42, bsl_r(v46, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v49 = any(&v42);
		if v49 {
			v51 = sub_r(a1, splat(v29 as u32));
			v54 = bsl_r(v42, bsl_r(v46, sub_r(v51, splat(v31 as u32)), v51), splat(0u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = (v33 == 2u32);
		if v58 {
			v60 = a3.wrapping_shl(12u32 as u32);
			v63 = v60;
			break 'b6;
		} else {
			v63 = 0u32;
			break 'b6;
		}
	}
	'b11: {
		if v58 {
			v65 = v35.wrapping_sub(v63);
			if ((4096u32 < v65)) {
				v69 = 4096u32;
				break 'b11;
			} else {
				v69 = v65;
				break 'b11;
			}
		} else {
			v69 = v35;
			break 'b11;
		}
	}
	v70 = v63.checked_div(128u32).unwrap_or(0);
	v76 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), splat(v70 as u32)), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v77 = fla((cx.fp as u64).wrapping_add(5120), 32);
	{ let i = words1(iota(0)); stj_u32(v2, v48, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, a2, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, v57, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(v63 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(v69 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	return ;
}

/// `ch_reaches`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9b765af6eb8a2e9(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v2: R<1>;
	let mut v15: bool;
	let mut v16: bool;
	let mut v18: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v28: bool;
	let mut v32: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v52: bool;
	let mut v45: u32;
	let mut v49: u32;
	let mut v50: bool;
	let mut v53: bool;
	let mut v63: u32;
	let mut v64: bool;
	let mut v67: bool;
	let mut v57: bool;
	let mut v73: u64;
	let mut v74: u32;
	let mut v170: bool;
	let mut v58: bool;
	let mut v81: u32;
	let mut v86: u32;
	let mut v90: u32;
	let mut v156: u32;
	let mut v92: u32;
	let mut v172: u32;
	let mut v173: bool;
	let mut v94: u32;
	let mut v98: u32;
	let mut v99: bool;
	let mut v175: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: bool;
	let mut v189: u32;
	let mut v194: u32;
	let mut v198: u32;
	let mut v204: bool;
	let mut v205: u32;
	let mut v121: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v210: u32;
	let mut v103: bool;
	let mut v136: u32;
	let mut v148: u32;
	let mut v105: bool;
	let mut v144: u32;
	'b4: {
		v2 = k;
		v15 = false;
		v16 = (0u32 < a1);
		if v16 {
			v18 = 0u32;
			'l3: loop {
				v23 = a0.wrapping_add(((2784u32.wrapping_add(16u32.wrapping_mul(v18)).wrapping_add(8u32) as u64)));
				v24 = (((v23 as u64)) as *const u32).read_unaligned();
				(((v23 as u64)) as *mut u32).write_unaligned(((v24 & ((!4u32)))));
				v28 = any(&v2);
				if v28 {
					v32 = v18.wrapping_add(1u32);
					if v28 {
						if ((v32 < a1)) {
							v18 = v32;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	'l4: loop {
		'b12: {
			if v16 {
				(v42, v43) = (0u32, false);
				'l11: loop {
					'b19: {
						v45 = 2784u32.wrapping_add(16u32.wrapping_mul(v42));
						v49 = (((a0.wrapping_add(((v45.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						v50 = (v49 == 0u32);
						if v50 {
							v63 = (((a0.wrapping_add(((v45.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v64 = (v63 > 0u32);
							v67 = v64;
							break 'b19;
						} else {
							v67 = v50;
							break 'b19;
						}
					}
					'b27: {
						if ((!v67)) {
							v57 = v43;
							break 'b27;
						} else {
							v73 = a0.wrapping_add(((v45.wrapping_add(8u32) as u64)));
							v74 = (((v73 as u64)) as *const u32).read_unaligned();
							if ((((v74 & 4u32)) != 0u32)) {
								v57 = v43;
								break 'b27;
							} else {
								v81 = (((a0.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
								v86 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v81)) as u64))) as u64)) as *const u32).read_unaligned();
								v90 = (((a0.wrapping_add(((v86.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if v16 {
									v92 = 0u32;
									'l41: loop {
										'b49: {
											v94 = 2784u32.wrapping_add(16u32.wrapping_mul(v92));
											v98 = (((a0.wrapping_add(((v94.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v99 = (v98 == 0u32);
											if v99 {
												v111 = (((a0.wrapping_add(((v94.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												v112 = (v111 > 0u32);
												v115 = v112;
												break 'b49;
											} else {
												v115 = v99;
												break 'b49;
											}
										}
										'b57: {
											if ((!v115)) {
												break 'b57;
											} else {
												'b66: {
													v121 = (((a0.wrapping_add(((v94 as u64))) as u64)) as *const u32).read_unaligned();
													v126 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v121)) as u64))) as u64)) as *const u32).read_unaligned();
													v130 = (((a0.wrapping_add(((v126.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v130 != a3)) {
														v136 = (((a0.wrapping_add(((v94.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((((v136 & 4u32)) == 0u32)) {
															break 'b57;
														} else {
															break 'b66;
														}
													} else {
														break 'b66;
													}
												}
												v105 = i6d0c2e31820cfab9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2, v92, v90);
												if ((!v105)) {
													break 'b57;
												} else {
													v144 = (((v73 as u64)) as *const u32).read_unaligned();
													(((v73 as u64)) as *mut u32).write_unaligned(((v144 | 4u32)));
													v57 = true;
													break 'b27;
												}
											}
										}
										v103 = any(&v2);
										if v103 {
											v148 = v92.wrapping_add(1u32);
											if v103 {
												if ((v148 < a1)) {
													v92 = v148;
													continue 'l41;
												} else {
													v57 = v43;
													break 'b27;
												}
											} else {
												v57 = v43;
												break 'b27;
											}
										} else {
											v57 = v43;
											break 'b27;
										}
									}
								} else {
									v57 = v43;
									break 'b27;
								}
							}
						}
					}
					v58 = any(&v2);
					if v58 {
						v156 = v42.wrapping_add(1u32);
						if v58 {
							if ((v156 < a1)) {
								(v42, v43) = (v156, v57);
								continue 'l11;
							} else {
								v52 = v57;
								break 'b12;
							}
						} else {
							v52 = v57;
							break 'b12;
						}
					} else {
						v52 = v57;
						break 'b12;
					}
				}
			} else {
				v52 = false;
				break 'b12;
			}
		}
		'b22: {
			v53 = any(&v2);
			if v53 {
				if v52 {
					continue 'l4;
				} else {
					break 'b22;
				}
			} else {
				break 'b22;
			}
		}
		'b32: {
			if v53 {
				if v53 {
					if v16 {
						(v172, v173) = (0u32, false);
						'l42: loop {
							'b52: {
								v175 = 2784u32.wrapping_add(16u32.wrapping_mul(v172));
								v178 = a0.wrapping_add(((v175.wrapping_add(8u32) as u64)));
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								if ((((v179 & 4u32)) != 0u32)) {
									v189 = (((a0.wrapping_add(((v175 as u64))) as u64)) as *const u32).read_unaligned();
									v194 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v189)) as u64))) as u64)) as *const u32).read_unaligned();
									v198 = (((a0.wrapping_add(((v194.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v198 == a4)) {
										v204 = true;
										break 'b52;
									} else {
										v204 = v173;
										break 'b52;
									}
								} else {
									v204 = v173;
									break 'b52;
								}
							}
							v205 = (((v178 as u64)) as *const u32).read_unaligned();
							(((v178 as u64)) as *mut u32).write_unaligned(((v205 & ((!4u32)))));
							if v53 {
								v210 = v172.wrapping_add(1u32);
								if v53 {
									if ((v210 < a1)) {
										(v172, v173) = (v210, v204);
										continue 'l42;
									} else {
										v170 = v204;
										break 'b32;
									}
								} else {
									v170 = v204;
									break 'b32;
								}
							} else {
								v170 = v204;
								break 'b32;
							}
						}
					} else {
						v170 = false;
						break 'b32;
					}
				} else {
					v170 = false;
					break 'b32;
				}
			} else {
				v170 = v15;
				break 'b32;
			}
		}
		return v170;
	}
}

/// `wv_own_set_chain`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9b9dc1bc445c4e9(cx: Cx, k: R<1>, a0: u64) -> bool {
	let mut v3: R<1>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v73: bool;
	let mut v61: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v79: u32;
	let mut v77: u32;
	let mut v80: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v91: u32;
	let mut v92: bool;
	'b3: {
		v3 = k;
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(244u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v22.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v39 = (((v22.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v32.wrapping_mul(v24).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = (((v26.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v26.wrapping_add(((v41.wrapping_add(4u32.wrapping_mul(v39)) as u64))) as u64)) as *const u32).read_unaligned();
		v50 = (((v26.wrapping_add(((v46.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v51 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v26, v39, v50);
		v54 = (((v26.wrapping_add(((v51 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v54 != 6u32)) {
			v73 = false;
			break 'b3;
		} else {
			v61 = (((v26.wrapping_add(((v51.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((((v61 & 16777216u32)) != 0u32)) {
				v73 = false;
				break 'b3;
			} else {
				'b8: {
					v69 = (((v26.wrapping_add(((v51.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v70 = ie1467d4ba78b96b0(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, v69);
					if ((v70 == 4294967295u32)) {
						v79 = 4294967295u32;
						break 'b8;
					} else {
						v77 = ib1a0a8a1cff596ed(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, a0.wrapping_add(208u64), v70);
						v79 = v77;
						break 'b8;
					}
				}
				v80 = (v79 != 4294967295u32);
				if v80 {
					v83 = v30.wrapping_mul(8u32).wrapping_add(v79);
					v85 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v91 = (((v28.wrapping_add(((v85.wrapping_add(128u32.wrapping_mul(v83)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					v73 = v92;
					break 'b3;
				} else {
					v73 = v80;
					break 'b3;
				}
			}
		}
	}
	return v73;
}

