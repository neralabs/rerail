//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a578f77745bcaec(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = (l64(a3)[first(&v2)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 216);
				v24 = fla(cx.fp as u64 + 14336, 216);
				v25 = any(&v15);
				if v25 {
					i7021436d777a9890(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 52736, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
					break 'b6;
				} else {
					i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 52736, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
				v40 = fla(cx.fp as u64 + 21248, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7636, 216);
				v45 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v46 = fla(cx.fp as u64 + 23296, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35840, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35840, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25600, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32768, 64);
				cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
				v70 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v2);
				v73 = fla(cx.fp as u64 + 28928, 104);
				v74 = (l64(v67)[first(&v2)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = (l64(v23)[first(&v2)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v2, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 58880, 104);
					cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
					break 'b12;
				} else {
					i5eacafd75abd4e11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 58880, 104);
					cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
					break 'b12;
				}
			}
			cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v2, 104);
			cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
			v95 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v2);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v2, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla(cx.fp as u64 + 25700, 104);
				v104 = ld_u32(((cx.fp as u64 + 25700)) as *const u8, iota(0), 104);
				v106 = cne_r(v104, splat(0u32 as u32));
				v107 = and_r(v100, v106);
				v108 = bic_r(v100, v106);
				v109 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 104);
				v110 = fla(cx.fp as u64 + 25660, 104);
				v111 = ld_u32(((cx.fp as u64 + 25660)) as *const u8, iota(0), 104);
				v115 = lda_u32(add64(v109, cat_w(add_r(v111, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v107);
				v117 = bsl_r(v100, bsl_r(v108, splat(0u32 as u32), v115), splat(0u32 as u32));
				v29 = v117;
				break 'b5;
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = i0a62550084e551e9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `clif_f17_side`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ae579d8d2ad615c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v12: R<1>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	v1 = k;
	v9 = 0u32;
	v12 = R([vdupq_n_u32(0); 1]);
	v18 = (((a1.wrapping_add((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = v18.wrapping_add(8u32.wrapping_mul(a3));
	v21 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v20, 0u32, 4u32);
	v22 = (v21 as u32);
	v23 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v20, 4u32, 4u32);
	v24 = (v23 as u32);
	v26 = mul_r(splat(4u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-10)))));
	v27 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, v26, 4u32);
	v28 = lo::<1, 2>(v27);
	v30 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, add_r(v26, splat(4u32 as u32)), 4u32);
	v31 = lo::<1, 2>(v30);
	(v33, v34, v35) = (v1, v28, v31);
	'l1: loop {
		'b6: {
			v36 = any(&v33);
			if v36 {
				v44 = clt_r(v34, v35);
				v45 = and_r(v33, v44);
				v46 = any(&v45);
				if v46 {
					v50 = R(core::array::from_fn(|r| vshlq_u32(add_r(v34, v35).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
					v52 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v45, splat64(a0 as u64), splat(v24 as u32), mul_r(splat(8u32 as u32), v50), 4u32);
					v55 = clt_r((lo::<1, 2>(v52)), a4);
					v56 = and_r(v45, v55);
					v57 = bic_r(v45, v55);
					v59 = bsl_r(v56, add_r(v50, splat(1u32 as u32)), v34);
					v60 = bsl_r(v57, v50, v35);
					(v33, v34, v35) = (v45, v59, v60);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v38 = clt_r(v34, v31);
			v39 = v38;
			v40 = and_r(v1, v39);
			v41 = any(&v40);
			if v41 {
				v64 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v40, a0, v24, mul_r(splat(8u32 as u32), v34), 4u32);
				v67 = bsl_r(v40, ceq_r((lo::<1, 2>(v64)), a4), v38);
				v70 = v67;
				break 'b9;
			} else {
				v70 = v38;
				break 'b9;
			}
		}
		'b12: {
			v71 = v70;
			v72 = and_r(v1, v71);
			v73 = any(&v72);
			if v73 {
				v77 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v72, a0, v24, add_r(mul_r(splat(8u32 as u32), v34), splat(4u32 as u32)), 4u32);
				v78 = lo::<1, 2>(v77);
				(v81, v82) = (v72, v78);
				break 'b12;
			} else {
				(v81, v82) = (v12, splat(v9 as u32));
				break 'b12;
			}
		}
		v83 = bic_r(v1, v81);
		return bsl_r(v83, splat(0u32 as u32), v82);
	}
}

/// `merge_encplan_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b4a4b87e4da94ca(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = (l64(a3)[first(&v2)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 216);
				v24 = fla(cx.fp as u64 + 14336, 216);
				v25 = any(&v15);
				if v25 {
					i7021436d777a9890(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 52736, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
					break 'b6;
				} else {
					i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 52736, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
				v40 = fla(cx.fp as u64 + 21248, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7636, 216);
				v45 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v46 = fla(cx.fp as u64 + 23296, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35840, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35840, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25600, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32768, 64);
				cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
				v70 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v2);
				v73 = fla(cx.fp as u64 + 28928, 104);
				v74 = (l64(v67)[first(&v2)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = (l64(v23)[first(&v2)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v2, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 58880, 104);
					cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
					break 'b12;
				} else {
					i5eacafd75abd4e11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 58880, 104);
					cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
					break 'b12;
				}
			}
			cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v2, 104);
			cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
			v95 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v2);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v2, v99);
			v101 = fla(cx.fp as u64 + 25700, 104);
			v102 = ld_u32(((cx.fp as u64 + 25700)) as *const u8, iota(0), 104);
			v104 = cne_r(v102, splat(0u32 as u32));
			v105 = bic_r(v100, v104);
			v107 = bsl_r(v100, bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v29 = v107;
			break 'b5;
		} else {
			v27 = ib51cc2a72fe138f7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `wv_settled`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b8c61b26ca48fb5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v35: R<1>;
	let mut v42: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v74: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v105: R<1>;
	'b5: {
		v0 = k;
		v11 = 0u32;
		v18 = (l64(a0)[first(&v0)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = (l64(a1)[first(&v0)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v0, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = mul_r(splat(8u32 as u32), a2);
			v35 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v29, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
			v42 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v35), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
			v48 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v29, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
			v49 = ceq_r(v42, splat(4294967295u32 as u32));
			v50 = v49;
			v51 = bic_r(v0, v50);
			v55 = orr_r(v49, cne_r(R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32(-3)))), splat(a3 as u32)));
			v56 = and_r(v0, v55);
			v57 = bic_r(v0, v56);
			v58 = any(&v57);
			if v58 {
				'b8: {
					if ((a4 == 4u32)) {
						v67 = ceq_r(v48, splat(5u32 as u32));
						v69 = orr_r(v67, ceq_r(v48, splat(6u32 as u32)));
						v72 = and_r(orr_r(v69, ceq_r(v48, splat(7u32 as u32))), splat(1));
						v76 = v72;
						break 'b8;
					} else {
						'b13: {
							v74 = (a4 == 3u32);
							if v74 {
								v84 = bsl_r(v57, ceq_r(v48, splat(0u32 as u32)), splat(if v74 { u32::MAX } else { 0 }));
								v87 = v84;
								break 'b13;
							} else {
								v87 = splat(if v74 { u32::MAX } else { 0 });
								break 'b13;
							}
						}
						v88 = v87;
						v89 = and_r(v57, v88);
						v95 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v29, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v89);
						v98 = and_r(and_r(v87, ceq_r(v95, splat(0u32 as u32))), splat(1));
						v76 = v98;
						break 'b8;
					}
				}
				'b14: {
					v78 = cne_r(v76, R([vdupq_n_u32(0); 1]));
					v79 = and_r(v57, v78);
					v80 = bic_r(v57, v78);
					v81 = any(&v79);
					if v81 {
						v100 = and_r(v42, splat(7));
						v103 = v100;
						break 'b14;
					} else {
						v103 = splat(v11 as u32);
						break 'b14;
					}
				}
				v105 = bsl_r(v57, bsl_r(v80, splat(4294967295u32 as u32), v103), splat(4294967295u32 as u32));
				v62 = v105;
				break 'b5;
			} else {
				v62 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v60 = i313befeb1b354f06(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v18, v22, a2, a3, a4);
			v62 = v60;
			break 'b5;
		}
	}
	return v62;
}

/// `wave_filter_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b97d7ccc00e5484(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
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
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<1>;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v7 = k;
	v37 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v58, 176);
				v66 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(add64(v66, splat64(0u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(4u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(8u64 as u64)), v69, splat(0u32 as u32));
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
					(v82, v83, v84) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v90 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v124 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v58, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v125 = bsl_r(v58, v124, v83);
								v127 = bsl_r(v58, ceq_r(v125, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								(v112, v113) = (v127, v125);
								break 'b18;
							} else {
								(v112, v113) = (splat(if v98 { u32::MAX } else { 0 }), v83);
								break 'b18;
							}
						}
						'b22: {
							v114 = v112;
							v115 = and_r(v58, v114);
							v116 = any(&v115);
							if v116 {
								v132 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v138 = bic_r(v58, v114);
							if v116 {
								v143 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v144 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v115, 176);
								v147 = (((v143.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v148 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v144, splat(v147 as u32));
								v150 = lda_u32(add64(v148, splat64(320u64 as u64)), v115);
								v151 = bsl_r(v115, v150, v84);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v84;
								break 'b25;
							}
						}
						v155 = bsl_r(v138, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v58)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v91, a3, v156);
						if v59 {
							v159 = v82.wrapping_add(1u32);
							if v59 {
								if ((v159 < v46)) {
									(v82, v83, v84) = (v159, v113, v155);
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

/// `k0_pass_stmts`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2baa3dd345137e67(cx: Cx) {
	let mut v11: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: u64;
	let mut v127: u32;
	let mut v128: bool;
	let mut v142: R<1>;
	let mut v139: u32;
	let mut v140: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v143: bool;
	let mut v151: R<1>;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v170: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v184: u32;
	let mut v159: u32;
	let mut v153: i32;
	let mut v155: R<1>;
	let mut v189: u32;
	let mut v193: bool;
	let mut v199: u32;
	let mut v200: u32;
	let mut v210: u32;
	let mut v205: u32;
	let mut v206: u32;
	let mut v207: u32;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v217: u32;
	let mut v224: u32;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: u32;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: u32;
	let mut v257: R<2>;
	let mut v262: R<1>;
	let mut v263: u32;
	let mut v264: R<1>;
	let mut v260: R<2>;
	let mut v302: R<1>;
	let mut v303: u32;
	let mut v304: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v276: u32;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v316: u32;
	let mut v280: R<1>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v287: u32;
	let mut v289: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v300: bool;
	let mut v327: R<2>;
	let mut v328: R<1>;
	let mut v429: R<1>;
	let mut v430: u32;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v439: R<1>;
	let mut v443: R<1>;
	let mut v444: u32;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v453: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v465: u32;
	let mut v466: u32;
	let mut v467: u32;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v353: R<1>;
	let mut v354: u32;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: u32;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v378: R<2>;
	let mut v379: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v410: u32;
	let mut v385: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v394: R<2>;
	let mut v398: u32;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v401: u32;
	let mut v402: u32;
	let mut v405: u64;
	let mut v406: u32;
	let mut v408: u32;
	let mut v421: u32;
	'b5: {
		v11 = R([vdupq_n_u32(u32::MAX); 1]);
		v12 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(3) as u64);
		v16 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v44 = (cx.tg as u64 + 0);
		v45 = 0u32;
		v54 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v15.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v15 as u64)) as *const u32).read_unaligned();
		if ((v39 != 0)) {
			v60 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v64 = (((v39.wrapping_add((((v40 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v60 >= v64)) {
				return;
			} else {
				v69 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v74 = (((v39.wrapping_add((((v40.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v69 >= v74)) {
					return;
				} else {
					v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v83 = (((v39.wrapping_add((((v40.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v78 >= v83)) {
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
	v88 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v89 = iota(cx.lid0);
	v90 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v91 = (cx.fp as u64 + 16896);
	v92 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v12, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38);
	v94 = (cx.fp as u64 + 60416);
	{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v92 as u64) as *mut u8, 176); }
	{ let f = [(v92 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v91 as u64) as *mut u8, 176); }
	v97 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v17, v15, v88);
	if ((v97 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v101 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v17, v15, v97);
			v105 = v13.wrapping_add((((v97.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v108 = v14.wrapping_add(((v97.wrapping_mul(v56) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = v16.wrapping_add(v114);
			v116 = v17.wrapping_add(v114);
			v117 = v88.wrapping_sub(v101);
			v119 = ceq_r(v89, splat(0u32 as u32));
			v120 = any(&v119);
			if v120 {
				'b17: {
					v122 = v44.wrapping_add(0u64);
					v127 = (((v115.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v128 = (v117 >= v127);
					if v128 {
						v142 = splat(if v128 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v139 = (((v116.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v140 = (v139 != 0u32);
							if v140 {
								v151 = splat(if v140 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v147 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v149 = bsl_r(v119, splat(if ((v147 != 0u32)) { u32::MAX } else { 0 }), splat(if v140 { u32::MAX } else { 0 }));
								v151 = v149;
								break 'b24;
							}
						}
						v153 = (words1(and_r(v151, splat(1)))[first(&v119)] as i32);
						v155 = bsl_r(v119, splat(if ((v153 != 0)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v142 = v155;
						break 'b17;
					}
				}
				'b27: {
					v143 = (words1(v142)[first(&v119)] != 0);
					if v143 {
						v159 = 1u32;
						break 'b27;
					} else {
						v159 = 0u32;
						break 'b27;
					}
				}
				(((v122 as u64)) as *mut u32).write_unaligned(v159);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v133 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v134 = (v133 != 0u32);
		if v134 {
			return;
		} else {
			'b28: {
				v164 = (((v105.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v165 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v91, v164);
				v166 = (cx.fp as u64 + 43520);
				{ let f = [(v91 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v166 as u64) as *mut u8, 176); }
				v168 = (((v108 as u64)) as *const u64).read_unaligned();
				v170 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v11, v166, ((v168 as u32)));
				v172 = (((v105.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v173 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v91, v172);
				v175 = (((v170.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v176 = (v175 as u32);
				v180 = v165.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v176)) as u64)));
				v181 = (((v180 as u64)) as *const u32).read_unaligned();
				v184 = 420u32.wrapping_add(4u32.wrapping_mul(v176.wrapping_add(1u32)));
				if ((v181 > 0u32)) {
					v189 = v181;
					break 'b28;
				} else {
					v189 = 1u32;
					break 'b28;
				}
			}
			v193 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v116, 2u32, ((v184.wrapping_add(44u32.wrapping_mul(v189)) as u64)));
			if ((!v193)) {
				return;
			} else {
				'b34: {
					if ((0u32 < v117)) {
						(v199, v200) = (0u32, 0u32);
						'l33: loop {
							v205 = (((v165.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v199)) as u64))) as u64)) as *const u32).read_unaligned();
							v206 = v200.wrapping_add(v205);
							v207 = v199.wrapping_add(1u32);
							if ((v207 < v117)) {
								(v199, v200) = (v207, v206);
								continue 'l33;
							} else {
								v210 = v206;
								break 'b34;
							}
						}
					} else {
						v210 = 0u32;
						break 'b34;
					}
				}
				v211 = fla(cx.fp as u64 + 30720, 168);
				v212 = fla(cx.fp as u64 + 36096, 168);
				ibc6384be06b8104f(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v91, v170, v173, v117);
				v214 = fla(cx.fp as u64 + 55296, 168);
				cpy(at((cx.fp as u64 + 36096), iota(0), 168), at((cx.fp as u64 + 55296), iota(0), 168), &v11, 168);
				cpy(at((cx.fp as u64 + 30720), iota(0), 168), at((cx.fp as u64 + 36096), iota(0), 168), &v11, 168);
				v217 = ibd84c6eacd6b073d(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v91, v170, v117);
				if ((0u32 < v217)) {
					(v224, v225, v226, v227, v228, v229, v230, v231, v232, v233, v234) = (0u32, splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), v210, splat(v45 as u32), splat(v45 as u32));
					'l39: loop {
						'b42: {
							v235 = add_r(splat(v224 as u32), v89);
							v236 = clt_r(v235, splat(v217 as u32));
							v237 = v236;
							v238 = any(&v237);
							if v238 {
								v242 = iec00f003658494c8(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v237, v211, v235);
								v243 = bsl_r(v237, v242, v236);
								v246 = v243;
								break 'b42;
							} else {
								v246 = v236;
								break 'b42;
							}
						}
						'b51: {
							v247 = fla(cx.fp as u64 + 42496, 8);
							v248 = v246;
							v249 = bic_r(v11, v248);
							v251 = bsl_r(v249, splat(0u32 as u32), bsl_r(v248, splat(1u32 as u32), v225));
							v252 = and_r(v89, splat(15));
							v253 = R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32(-4))));
							v254 = v90.checked_div(16u32).unwrap_or(0);
							if ((v254 <= 1u32)) {
								v257 = fla(cx.fp as u64 + 45568, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
								(v262, v263, v264) = (v251, 1u32, v226);
								'l45: loop {
									v265 = { let v = words1(v262); let l = words1(splat(v263 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v266 = iota(cx.lid0 % 32);
									v268 = cge_r(v266, splat(v263 as u32));
									v269 = bic_r(v11, v268);
									v271 = bsl_r(v269, v262, bsl_r(v268, v265, v264));
									v273 = cge_r(v252, splat(v263 as u32));
									v275 = bsl_r(v273, add_r(v262, v271), v262);
									v276 = v263.wrapping_shl(1u32 as u32);
									if ((v276 < 16u32)) {
										(v262, v263, v264) = (v275, v276, v271);
										continue 'l45;
									} else {
										v280 = { let v = words1(v275); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v280; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
										v282 = fla(cx.fp as u64 + 45312, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v275, v251), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v285 = fla(cx.fp as u64 + 45316, 8);
										v286 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v287 = (((cx.fp as u64 + 45568).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v287 as u32), |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v289 = fla(cx.fp as u64 + 46592, 8);
										cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 45312), iota(0), 8), &v11, 8);
										(v292, v293, v294, v295) = (v271, v227, v228, v229);
										break 'b51;
									}
								}
							} else {
								v260 = fla(cx.fp as u64 + 45568, 4);
								(v302, v303, v304) = (v251, 1u32, v227);
								'l46: loop {
									v305 = { let v = words1(v302); let l = words1(splat(v303 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v306 = iota(cx.lid0 % 32);
									v308 = cge_r(v306, splat(v303 as u32));
									v309 = bic_r(v11, v308);
									v311 = bsl_r(v309, v302, bsl_r(v308, v305, v304));
									v313 = cge_r(v252, splat(v303 as u32));
									v315 = bsl_r(v313, add_r(v302, v311), v302);
									v316 = v303.wrapping_shl(1u32 as u32);
									if ((v316 < 16u32)) {
										(v302, v303, v304) = (v315, v316, v311);
										continue 'l46;
									} else {
										'b56: {
											{ let v: R<1> = v315; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
											v322 = ceq_r(v252, splat(15u32 as u32));
											v323 = any(&v322);
											if v323 {
												v327 = add64(splat64(v44 as u64), mul64(cat_w(v253, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v328 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
												{ let i = words1(v253); stj_u32(v322, v328, |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b56;
											} else {
												break 'b56;
											}
										}
										'b70: {
											if ((v254 <= 16u32)) {
												v336 = clt_r(v252, splat(v254 as u32));
												v337 = bic_r(v11, v336);
												v341 = ld_u32(base_on(&v336, 0u64.wrapping_add((v44 as u64))), ix_on(v336, v252), 4);
												v343 = bsl_r(v337, splat(0u32 as u32), bsl_r(v336, v341, v228));
												(v353, v354, v355) = (v343, 1u32, v229);
												'l62: loop {
													v356 = { let v = words1(v353); let l = words1(splat(v354 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v358 = cge_r(v306, splat(v354 as u32));
													v359 = bic_r(v11, v358);
													v361 = bsl_r(v359, v353, bsl_r(v358, v356, v355));
													v363 = cge_r(v252, splat(v354 as u32));
													v365 = bsl_r(v363, add_r(v353, v361), v353);
													v366 = v354.wrapping_shl(1u32 as u32);
													if ((v366 < 16u32)) {
														(v353, v354, v355) = (v365, v366, v361);
														continue 'l62;
													} else {
														v370 = fla(cx.fp as u64 + 45312, 8);
														v371 = sub_r(v365, v343);
														v373 = { let v = words1(v371); let l = words1(and_r(v253, splat(15u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v374 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v373, v374), v251), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v378 = fla(cx.fp as u64 + 45316, 8);
														v379 = { let v = words1(v365); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v379, |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v346, v347) = (v343, v361);
														break 'b70;
													}
												}
											} else {
												'b69: {
													if v120 {
														'b73: {
															if v120 {
																if ((0u32 < v254)) {
																	(v401, v402) = (0u32, 0u32);
																	'l74: loop {
																		v405 = v44.wrapping_add((((v401 as u64)).wrapping_mul(4u64)));
																		v406 = (((v405 as u64)) as *const u32).read_unaligned();
																		(((v405 as u64)) as *mut u32).write_unaligned(v402);
																		v408 = v402.wrapping_add(v406);
																		if v120 {
																			v421 = v401.wrapping_add(1u32);
																			if v120 {
																				if ((v421 < v254)) {
																					(v401, v402) = (v421, v408);
																					continue 'l74;
																				} else {
																					v410 = v408;
																					break 'b73;
																				}
																			} else {
																				v410 = v408;
																				break 'b73;
																			}
																		} else {
																			v410 = v408;
																			break 'b73;
																		}
																	}
																} else {
																	v410 = 0u32;
																	break 'b73;
																}
															} else {
																v410 = 0u32;
																break 'b73;
															}
														}
														(((v44.wrapping_add((((v254 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v410);
														break 'b69;
													} else {
														break 'b69;
													}
												}
												v385 = fla(cx.fp as u64 + 45312, 8);
												v389 = ld_u32((0u64.wrapping_add((v44 as u64))) as *const u8, v253, 4);
												v390 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v389, v390), v251), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v394 = fla(cx.fp as u64 + 45316, 8);
												v398 = (((v44.wrapping_add((((v254 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v398 as u32), |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v346, v347) = (v228, v229);
												break 'b70;
											}
										}
										v349 = fla(cx.fp as u64 + 45312, 8);
										v350 = fla(cx.fp as u64 + 46592, 8);
										cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 45312), iota(0), 8), &v11, 8);
										(v292, v293, v294, v295) = (v226, v311, v346, v347);
										break 'b51;
									}
								}
							}
						}
						'b57: {
							v296 = fla(cx.fp as u64 + 46592, 8);
							v297 = fla(cx.fp as u64 + 42752, 8);
							cpy(at((cx.fp as u64 + 42752), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v11, 8);
							cpy(at((cx.fp as u64 + 42496), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v11, 8);
							v300 = any(&v248);
							if v300 {
								v429 = bsl_r(v248, splat(v184 as u32), v230);
								v430 = (((v180 as u64)) as *const u32).read_unaligned();
								v431 = bsl_r(v248, splat(v430 as u32), v231);
								v433 = add_r(v429, mul_r(splat(36u32 as u32), v431));
								v434 = ld_u32(((cx.fp as u64 + 42496)) as *const u8, iota(0), 8);
								v439 = add_r(v433, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(splat(v232 as u32), v434)), splat(0u32 as u32))));
								{ let i = words1(v439); stj_u32(v248, splat(v117 as u32), |j| ((0u64.wrapping_add((v165 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v443 = bsl_r(v248, splat(v184 as u32), v233);
								v444 = (((v180 as u64)) as *const u32).read_unaligned();
								v445 = bsl_r(v248, splat(v444 as u32), v234);
								v447 = add_r(v443, mul_r(splat(36u32 as u32), v445));
								v448 = ld_u32(((cx.fp as u64 + 42496)) as *const u8, iota(0), 8);
								v453 = add_r(v447, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(splat(v232 as u32), v448)), splat(1u32 as u32))));
								{ let i = words1(v453); stj_u32(v248, v235, |j| ((0u64.wrapping_add((v165 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v459, v460, v461, v462) = (v429, v431, v443, v445);
								break 'b57;
							} else {
								(v459, v460, v461, v462) = (v230, v231, v233, v234);
								break 'b57;
							}
						}
						v463 = fla(cx.fp as u64 + 42500, 8);
						v464 = ld_u32(((cx.fp as u64 + 42500)) as *const u8, iota(0), 8);
						v465 = (((cx.fp as u64 + 42500).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
						v466 = v232.wrapping_add(v465);
						v467 = v224.wrapping_add(v90);
						if ((v467 < v217)) {
							(v224, v225, v226, v227, v228, v229, v230, v231, v232, v233, v234) = (v467, v251, v292, v293, v294, v295, v459, v460, v466, v461, v462);
							continue 'l39;
						} else {
							return;
						}
					}
				} else {
					return;
				}
			}
		}
	}
}

/// `pl_fold`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bb4ff86d67a4e75(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>) {
	let mut v10: R<1>;
	let mut v29: u64;
	let mut v41: i64;
	let mut v47: u32;
	let mut v49: R<1>;
	let mut v51: u32;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v126: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v300: bool;
	let mut v208: bool;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v295: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v321: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v330: R<1>;
	let mut v333: R<1>;
	let mut v337: R<1>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v249: R<2>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v286: R<2>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v359: R<1>;
	let mut v257: R<1>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v360: bool;
	let mut v381: R<2>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v445: R<1>;
	let mut v386: bool;
	let mut v447: R<1>;
	let mut v450: R<2>;
	let mut v451: R<1>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v459: R<1>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v466: R<2>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<2>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<1>;
	let mut v394: R<1>;
	let mut v395: R<2>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v388: R<1>;
	let mut v478: bool;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: bool;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v485: R<2>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v480: R<2>;
	let mut v481: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v482: R<1>;
	let mut v483: bool;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v502: R<1>;
	let mut v504: R<1>;
	let mut v507: R<1>;
	let mut v508: R<2>;
	let mut v509: u32;
	let mut v510: R<2>;
	let mut v511: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v561: R<1>;
	let mut v562: bool;
	let mut v422: R<1>;
	let mut v423: u32;
	let mut v424: R<2>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v525: R<2>;
	let mut v527: R<2>;
	let mut v530: R<2>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v565: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v573: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v549: R<2>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v558: R<1>;
	let mut v584: R<2>;
	let mut v586: R<1>;
	let mut v589: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v434: R<1>;
	let mut v590: R<1>;
	v10 = k;
	v29 = 0u64;
	v41 = 0i64;
	v47 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v49 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v51 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v53 = add_r(splat(v51 as u32), mul_r(splat(4u32 as u32), a4));
	v56 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v53), 1);
	v57 = add_r(v49, splat(416u32 as u32));
	v59 = add64(splat64(a3 as u64), cat_w(v57, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v57); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v61 = add_r(v56, splat(16u32 as u32));
	v64 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v61), 1);
	v65 = add_r(v56, splat(20u32 as u32));
	v68 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v65), 1);
	v69 = add_r(v56, splat(36u32 as u32));
	v72 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v69), 1);
	v73 = add_r(v56, splat(24u32 as u32));
	v76 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v73), 1);
	v77 = ceq_r(v68, splat(0u32 as u32));
	v78 = v77;
	v79 = bic_r(v10, v78);
	v82 = add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v72)), splat(12u32 as u32));
	v85 = ld_u32(base_on(&v79, 0u64.wrapping_add((a1 as u64))), ix_on(v79, v82), 1);
	v88 = orr_r(v77, cne_r(v85, splat(0u32 as u32)));
	v89 = and_r(v10, v88);
	v90 = bic_r(v10, v89);
	v91 = any(&v90);
	if v91 {
		v93 = fla(cx.fp as u64 + 9472, 64);
		v94 = fla(cx.fp as u64 + 11520, 64);
		ie09d4ea81236fe89(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v90, a0, a1, a2, a3, a4, v56);
		v96 = fla(cx.fp as u64 + 28672, 64);
		cpy(at((cx.fp as u64 + 11520), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v90, 64);
		cpy(at((cx.fp as u64 + 9472), iota(0), 64), at((cx.fp as u64 + 11520), iota(0), 64), &v90, 64);
		v99 = add_r(v49, splat(424u32 as u32));
		v100 = add_r(v99, splat(0u32 as u32));
		v103 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v90, v100), 1);
		v105 = ne64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
		v106 = add_r(v99, splat(4u32 as u32));
		v109 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v90, v106), 1);
		v110 = add_r(v56, splat(48u32 as u32));
		(v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123) = (v90, splat(0u32 as u32), splat64(v29 as u64), splat64(v29 as u64), splat64(0u64 as u64), splat64(v29 as u64), v110, splat64(v41 as u64), splat64(v41 as u64), splat64(v29 as u64), splat64(v29 as u64));
		'l3: loop {
			'b8: {
				v124 = any(&v113);
				if v124 {
					v128 = clt_r(v114, v76);
					v129 = clt_r(v114, splat(64u32 as u32));
					v131 = and_r(v128, v129);
					v132 = and_r(v113, v131);
					v133 = any(&v132);
					if v133 {
						'b13: {
							v136 = v129;
							v137 = and_r(v132, v136);
							v138 = bic_r(v132, v136);
							v139 = mul_r(splat(4u32 as u32), v114);
							v140 = add_r(v99, v139);
							v143 = ld_u32(base_on(&v137, 0u64.wrapping_add((a3 as u64))), ix_on(v137, v140), 1);
							v146 = bsl_w(v138, splat64(0u64 as u64), bsl_w(v137, cat_w(v143, R([vdupq_n_u32(0); 1])), v115));
							v147 = bsl_w(v132, v146, v116);
							v149 = add_r(add_r(v49, splat(680u32 as u32)), v139);
							v152 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v132, v149), 1);
							v153 = cat_w(v152, R([vdupq_n_u32(0); 1]));
							v155 = lt64(splat64(0u64 as u64), v147);
							v156 = and_r(v132, v155);
							v157 = any(&v156);
							if v157 {
								v160 = add64(v147, v153);
								v162 = v117;
								v163 = add64(v162, v160);
								v165 = lt64(v163, v162);
								v166 = and_r(v156, v165);
								v167 = bic_r(v156, v165);
								v169 = bsl_w(v167, v163, bsl_w(v166, splat64(18446744073709551615u64 as u64), v118));
								v170 = bsl_w(v156, v169, v117);
								v171 = add_r(v119, splat(16u32 as u32));
								v174 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v156, v171), 1);
								v176 = sx64(v174);
								v177 = add_r(v119, splat(20u32 as u32));
								v180 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v156, v177), 1);
								v182 = sx64(v180);
								(v203, v204, v205, v206, v207) = (v156, splat(0u32 as u32), splat(4294967295u32 as u32), v120, v121);
								'l12: loop {
									'b25: {
										v208 = any(&v203);
										if v208 {
											v219 = fla(cx.fp as u64 + 9524, 64);
											v220 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
											v221 = clt_r(v204, v220);
											v224 = and_r(v221, ceq_r(v205, splat(4294967295u32 as u32)));
											v225 = and_r(v203, v224);
											v226 = any(&v225);
											if v226 {
												'b35: {
													v229 = fla(cx.fp as u64 + 9496, 64);
													v230 = ld_u64(((cx.fp as u64 + 9496)) as *const u8, iota(0), 64);
													v231 = fla(cx.fp as u64 + 9504, 64);
													v232 = ld_u64(((cx.fp as u64 + 9504)) as *const u8, iota(0), 64);
													v233 = id9e67ecd67e752f9(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v225, a0, v230, v232, v204);
													v234 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v225, a0, v47, v233, 2u32);
													v235 = bsl_w(v225, v234, v206);
													v236 = eq64(v235, v176);
													v237 = v236;
													v238 = and_r(v225, v237);
													v239 = any(&v238);
													if v239 {
														v242 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v238, a0, v47, v233, 3u32);
														v243 = bsl_w(v238, v242, v207);
														v245 = bsl_r(v238, eq64(v243, v182), v236);
														(v248, v249) = (v245, v243);
														break 'b35;
													} else {
														(v248, v249) = (v236, v207);
														break 'b35;
													}
												}
												v250 = v248;
												v251 = and_r(v225, v250);
												v252 = bsl_r(v251, v204, v205);
												v253 = bic_r(v225, v89);
												v254 = any(&v253);
												if v254 {
													v257 = bsl_r(v253, add_r(v204, splat(1u32 as u32)), v204);
													(v203, v204, v205, v206, v207) = (v253, v257, v252, v235, v249);
													continue 'l12;
												} else {
													(v210, v211, v212) = (v252, v235, v249);
													break 'b25;
												}
											} else {
												(v210, v211, v212) = (v205, v206, v207);
												break 'b25;
											}
										} else {
											(v210, v211, v212) = (v205, v206, v207);
											break 'b25;
										}
									}
									v213 = bic_r(v156, v89);
									v215 = cne_r(v210, splat(4294967295u32 as u32));
									v216 = and_r(v213, v215);
									v217 = any(&v216);
									if v217 {
										v260 = add_r(v49, splat(936u32 as u32));
										v262 = add_r(v260, mul_r(splat(8u32 as u32), v210));
										v264 = add64(splat64(a3 as u64), cat_w(v262, R([vdupq_n_u32(0); 1])));
										v265 = add_r(v114, splat(1u32 as u32));
										v267 = clt_r(v265, splat(64u32 as u32));
										v268 = and_r(v216, v267);
										v269 = bic_r(v216, v267);
										v271 = add_r(v99, mul_r(splat(4u32 as u32), v265));
										v274 = ld_u32(base_on(&v268, 0u64.wrapping_add((a3 as u64))), ix_on(v268, v271), 1);
										v277 = bsl_w(v269, splat64(0u64 as u64), bsl_w(v268, cat_w(v274, R([vdupq_n_u32(0); 1])), v122));
										v278 = bsl_w(v216, v277, v123);
										v279 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v216, v278, 65536u64);
										{ let i = words1(v262); stj_u64(v216, bsl_w(v216, { let w0 = l64(v279); let w1 = l64(v147); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v282 = add_r(v49, splat(1448u32 as u32));
										v284 = add_r(v282, mul_r(splat(4u32 as u32), v210));
										v286 = add64(splat64(a3 as u64), cat_w(v284, R([vdupq_n_u32(0); 1])));
										v287 = add_r(v119, splat(28u32 as u32));
										v290 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v216, v287), 1);
										{ let i = words1(v284); stj_u32(v216, v290, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										(v185, v186, v187, v188, v189, v190) = (v170, v169, v211, v212, v277, v278);
										break 'b13;
									} else {
										(v185, v186, v187, v188, v189, v190) = (v170, v169, v211, v212, v122, v123);
										break 'b13;
									}
								}
							} else {
								(v185, v186, v187, v188, v189, v190) = (v117, v118, v120, v121, v122, v123);
								break 'b13;
							}
						}
						v191 = add_r(v119, splat(8u32 as u32));
						v194 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v132, v191), 1);
						v199 = bsl_r(v132, add_r(v119, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v194)))), v119);
						v200 = bic_r(v132, v89);
						v201 = any(&v200);
						if v201 {
							v295 = bsl_r(v200, add_r(v114, splat(1u32 as u32)), v114);
							(v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123) = (v200, v295, v146, v147, v185, v186, v199, v187, v188, v189, v190);
							continue 'l3;
						} else {
							v126 = v185;
							break 'b8;
						}
					} else {
						v126 = v117;
						break 'b8;
					}
				} else {
					v126 = v117;
					break 'b8;
				}
			}
			(v298, v299) = (v90, splat(0u32 as u32));
			'l11: loop {
				'b22: {
					v300 = any(&v298);
					if v300 {
						v307 = clt_r(v299, add_r(v76, splat(1u32 as u32)));
						v310 = and_r(v307, clt_r(v299, splat(64u32 as u32)));
						v311 = and_r(v298, v310);
						v312 = any(&v311);
						if v312 {
							v315 = mul_r(splat(4u32 as u32), v299);
							v316 = add_r(v99, v315);
							{ let i = words1(v316); stj_u32(v311, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v321 = add_r(add_r(v49, splat(680u32 as u32)), v315);
							{ let i = words1(v321); stj_u32(v311, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v325 = bic_r(v311, v89);
							v326 = any(&v325);
							if v326 {
								v330 = bsl_r(v325, add_r(v299, splat(1u32 as u32)), v299);
								(v298, v299) = (v325, v330);
								continue 'l11;
							} else {
								break 'b22;
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b34: {
					v302 = v105;
					v303 = and_r(v90, v302);
					v304 = any(&v303);
					if v304 {
						v333 = add_r(v49, splat(420u32 as u32));
						{ let i = words1(v333); stj_u32(v303, v109, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v337 = add_r(v49, splat(408u32 as u32));
						{ let i = words1(v337); stj_u64(v303, v126, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b34;
					} else {
						break 'b34;
					}
				}
				'b42: {
					v343 = add_r(v49, splat(16u32 as u32));
					v346 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v90, v343), 1);
					v348 = ceq_r(v346, splat(0u32 as u32));
					v349 = and_r(v90, v348);
					v350 = bic_r(v90, v348);
					v351 = any(&v349);
					if v351 {
						'b43: {
							v354 = cne_r(v64, splat(4294967295u32 as u32));
							v355 = and_r(v349, v354);
							v356 = any(&v355);
							if v356 {
								v362 = fla(cx.fp as u64 + 15360, 4);
								v363 = fla(cx.fp as u64 + 15616, 4);
								v364 = i28df8bc5e952ae6b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v355, splat64(a0 as u64), v93, v64, v362, v363);
								v365 = cne_r(v364, splat(4294967295u32 as u32));
								v366 = v365;
								v367 = and_r(v355, v366);
								v368 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15616)) as *const u32).add(16 * r))));
								v370 = and_r(v365, cne_r(v368, splat(4294967295u32 as u32)));
								v371 = v370;
								v372 = and_r(v355, v371);
								v373 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15616)) as *const u32).add(16 * r))));
								v374 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(16 * r))));
								v377 = bsl_r(v355, and_r(v370, cne_r(v373, v374)), splat(if false { u32::MAX } else { 0 }));
								v380 = v377;
								break 'b43;
							} else {
								v380 = splat(if false { u32::MAX } else { 0 });
								break 'b43;
							}
						}
						v381 = fla(cx.fp as u64 + 15360, 4);
						{ let i = words1(iota(0)); stj_u32(v349, splat(0u32 as u32), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						(v384, v385) = (v349, v380);
						'l46: loop {
							'b57: {
								v386 = any(&v384);
								if v386 {
									v394 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(16 * r))));
									v395 = fla(cx.fp as u64 + 9524, 64);
									v396 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
									v397 = clt_r(v394, v396);
									v400 = and_r(v397, ceq_r(v385, R([vdupq_n_u32(0); 1])));
									v401 = and_r(v384, v400);
									v402 = any(&v401);
									if v402 {
										'b65: {
											v405 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(16 * r))));
											v406 = cne_r(v405, v64);
											v407 = v406;
											v408 = and_r(v401, v407);
											v409 = any(&v408);
											if v409 {
												v412 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(16 * r))));
												v413 = i0bf2f15f21f64387(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v408, splat64(a0 as u64), v93, v412);
												v414 = bsl_r(v408, v413, v406);
												v417 = v414;
												break 'b65;
											} else {
												v417 = v406;
												break 'b65;
											}
										}
										'b77: {
											v418 = v417;
											v419 = and_r(v401, v418);
											v420 = any(&v419);
											if v420 {
												v422 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(16 * r))));
												v423 = (((cx.fp as u64 + 15360).wrapping_add(first(&v419) as u64 * 4)) as *const u32).read_unaligned();
												v424 = i6bdd5c49bcf0abac(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v419, splat64(a0 as u64), v93, v423);
												v426 = bsl_r(v419, lt64(splat64(0u64 as u64), v424), v417);
												v429 = v426;
												break 'b77;
											} else {
												v429 = v417;
												break 'b77;
											}
										}
										v430 = bsl_r(v401, v429, v385);
										v431 = bic_r(v401, v89);
										v432 = any(&v431);
										if v432 {
											v434 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(16 * r))));
											{ let i = words1(iota(0)); stj_u32(v431, add_r(v434, splat(1u32 as u32)), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											(v384, v385) = (v431, v430);
											continue 'l46;
										} else {
											v388 = v430;
											break 'b57;
										}
									} else {
										v388 = v385;
										break 'b57;
									}
								} else {
									v388 = v385;
									break 'b57;
								}
							}
							v389 = bic_r(v349, v89);
							v390 = v388;
							v391 = and_r(v389, v390);
							v392 = bsl_r(v391, splat(1u32 as u32), splat(0u32 as u32));
							v359 = v392;
							break 'b42;
						}
					} else {
						v359 = splat(0u32 as u32);
						break 'b42;
					}
				}
				'b49: {
					v360 = any(&v350);
					if v360 {
						v440 = cne_r(v346, splat(4u32 as u32));
						v441 = and_r(v350, v440);
						v442 = any(&v441);
						if v442 {
							v447 = add_r(v49, splat(408u32 as u32));
							v450 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v441, v447), 1);
							v451 = add_r(v49, splat(0u32 as u32));
							v454 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v441, v451), 1);
							v455 = v454;
							v456 = add_r(v49, splat(420u32 as u32));
							v459 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v441, v456), 1);
							v460 = cat_w(v459, R([vdupq_n_u32(0); 1]));
							v461 = v455;
							v463 = lt64(splat64(1u64 as u64), v460);
							v464 = bic_r(v441, v463);
							v466 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v441, v461, bsl_w(v464, splat64(1u64 as u64), v460));
							v468 = lt64(splat64(1u64 as u64), v450);
							v469 = bic_r(v441, v468);
							v470 = bsl_w(v469, splat64(1u64 as u64), v450);
							(v473, v474, v475, v476, v477) = (v441, splat(0u32 as u32), v470, splat64(v29 as u64), splat(if false { u32::MAX } else { 0 }));
							'l52: loop {
								'b64: {
									v478 = any(&v473);
									if v478 {
										v485 = fla(cx.fp as u64 + 9524, 64);
										v486 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
										v488 = clt_r(v474, v486);
										v489 = and_r(v473, v488);
										v490 = any(&v489);
										if v490 {
											'b74: {
												v493 = i0bf2f15f21f64387(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v489, splat64(a0 as u64), v93, v474);
												v495 = ceq_r(v493, R([vdupq_n_u32(0); 1]));
												v496 = and_r(v489, v495);
												v497 = bic_r(v489, v496);
												v498 = bic_r(v497, v89);
												v499 = any(&v498);
												if v499 {
													'b78: {
														v502 = add_r(v49, splat(152u32 as u32));
														v504 = add_r(v502, mul_r(splat(4u32 as u32), v474));
														v507 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v498, v504), 1);
														v508 = cat_w(v507, R([vdupq_n_u32(0); 1]));
														v509 = (words1(v474)[first(&v498)] as u32);
														v510 = i6bdd5c49bcf0abac(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v498, splat64(a0 as u64), v93, v509);
														v511 = lt64(splat64(0u64 as u64), v508);
														v514 = and_r(v511, lt64(v508, v510));
														v515 = and_r(v498, v514);
														v516 = any(&v515);
														if v516 {
															v525 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v515, v475, v510);
															v527 = bsl_w(v515, bsl_w(v515, { let w0 = l64(v525); let w1 = l64(v508); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v475);
															v530 = v527;
															break 'b78;
														} else {
															v530 = v475;
															break 'b78;
														}
													}
													v531 = eq64(v450, splat64(0u64 as u64));
													v532 = v531;
													v533 = and_r(v498, v532);
													v535 = add_r(add_r(v49, splat(88u32 as u32)), v474);
													v538 = ld_u8(base_on(&v533, 0u64.wrapping_add((a3 as u64))), ix_on(v533, v535), 1);
													v541 = and_r(v531, cne_r(v538, splat(0u32 as u32)));
													v542 = v541;
													v543 = and_r(v498, v542);
													v545 = lt64(splat64(1u64 as u64), v508);
													v546 = and_r(v543, v545);
													v547 = bic_r(v543, v545);
													v549 = bsl_w(v547, splat64(1u64 as u64), bsl_w(v546, v508, v476));
													v553 = and_r(v541, ge64(v510, mul64(splat64(2u64 as u64), v549)));
													v554 = and_r(v498, v553);
													v555 = bsl_r(v554, splat(if true { u32::MAX } else { 0 }), v477);
													(v519, v520, v521) = (v530, v549, v555);
													break 'b74;
												} else {
													(v519, v520, v521) = (v475, v476, v477);
													break 'b74;
												}
											}
											v522 = bic_r(v489, v89);
											v523 = any(&v522);
											if v523 {
												v558 = bsl_r(v522, add_r(v474, splat(1u32 as u32)), v474);
												(v473, v474, v475, v476, v477) = (v522, v558, v519, v520, v521);
												continue 'l52;
											} else {
												(v480, v481) = (v519, v521);
												break 'b64;
											}
										} else {
											(v480, v481) = (v475, v477);
											break 'b64;
										}
									} else {
										(v480, v481) = (v475, v477);
										break 'b64;
									}
								}
								v482 = bic_r(v441, v89);
								v483 = any(&v482);
								if v483 {
									'b83: {
										v561 = and_r(v482, v302);
										v562 = any(&v561);
										if v562 {
											'b86: {
												v565 = lt64(v466, splat64(250u64 as u64));
												v567 = and_r(v565, ge64(v450, splat64(250u64 as u64)));
												v568 = v567;
												v569 = bic_r(v561, v568);
												v570 = any(&v569);
												if v570 {
													v584 = i4cc07dd432118dc9(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v569, 8u64, v466);
													v586 = bsl_r(v569, lt64(v584, v450), v567);
													v589 = v586;
													break 'b86;
												} else {
													v589 = v567;
													break 'b86;
												}
											}
											v590 = bsl_r(v561, v589, v105);
											v573 = v590;
											break 'b83;
										} else {
											v573 = v105;
											break 'b83;
										}
									}
									v574 = v573;
									v575 = and_r(v482, v574);
									v576 = bic_r(v482, v574);
									v577 = bsl_r(v575, splat(2u32 as u32), v359);
									v580 = orr_r(ge64(v480, splat64(250u64 as u64)), v481);
									v581 = and_r(v576, v580);
									v582 = bsl_r(v581, splat(1u32 as u32), v577);
									v445 = v582;
									break 'b49;
								} else {
									v445 = v359;
									break 'b49;
								}
							}
						} else {
							v445 = v359;
							break 'b49;
						}
					} else {
						v445 = v359;
						break 'b49;
					}
				}
				if v91 {
					{ let i = words1(v57); stj_u32(v90, v445, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
				} else {
					return ;
				}
			}
		}
	} else {
		return ;
	}
}

/// `atoms_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c6838cc8d1f8db0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v37: i32;
	let mut v40: i32;
	let mut v42: i32;
	let mut v43: u32;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v18.wrapping_add(((v20.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	v28 = (((v18.wrapping_add(((v20.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
	v29 = v24.wrapping_add(v28);
	v33 = (((v18.wrapping_add(((v20.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = v20.wrapping_add(80u32);
	v37 = (((v34 & ((!7u32)))) as i32);
	v40 = (((v18.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
	v42 = v37.wrapping_add(v40.wrapping_mul((8i64 as i32)));
	v43 = (v42 as u32);
	v45 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v47 = and_r((lo::<1, 2>(a2)), splat(v33 as u32));
	(v49, v50, v51, v52) = (v3, v47, splat(v10 as u32), v8);
	'l1: loop {
		'b6: {
			v54 = add_r(splat(v43 as u32), mul_r(splat(8u32 as u32), v50));
			v57 = ld_u32(base_on(&v49, 0u64.wrapping_add((v18 as u64))), ix_on(v49, v54), 1);
			v59 = ceq_r(v57, splat(0u32 as u32));
			v60 = and_r(v49, v59);
			v61 = bsl_r(v60, splat(4294967295u32 as u32), v51);
			v62 = orr_r(v52, v60);
			v63 = bic_r(v49, v62);
			v64 = any(&v63);
			if v64 {
				'b7: {
					v66 = sub_r(v57, splat(1u32 as u32));
					v67 = add_r(v54, splat(4u32 as u32));
					v70 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v63, v67), 1);
					v71 = ceq_r(v70, v45);
					v73 = and_r(v71, cge_r(v66, splat(v24 as u32)));
					v75 = and_r(v73, clt_r(v66, splat(v29 as u32)));
					v76 = v75;
					v77 = and_r(v63, v76);
					v78 = any(&v77);
					if v78 {
						v87 = ied184c97da272a4b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v77, a0, sub_r(v66, splat(v24 as u32)), a1);
						v88 = bsl_r(v77, v87, v75);
						v91 = v88;
						break 'b7;
					} else {
						v91 = v75;
						break 'b7;
					}
				}
				v92 = v91;
				v93 = and_r(v63, v92);
				v94 = bsl_r(v93, v66, v61);
				v95 = orr_r(v62, v93);
				(v81, v82) = (v95, v94);
				break 'b6;
			} else {
				(v81, v82) = (v62, v61);
				break 'b6;
			}
		}
		v83 = bic_r(v49, v81);
		v84 = any(&v83);
		if v84 {
			v99 = bsl_r(v83, and_r(add_r(v50, splat(1u32 as u32)), splat(v33 as u32)), v50);
			if v84 {
				(v49, v50, v51, v52) = (v83, v99, v82, v81);
				continue 'l1;
			} else {
				return v82;
			}
		} else {
			return v82;
		}
	}
}

/// `docs_of_docs_of_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c7f0d37c10deb6a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	v6 = k;
	v37 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 1])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words1(v161)[first(&v99)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i5df49d1dd0d77a30(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `state_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c8bc243f77ffad6(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v11: R<1>;
	v0 = k;
	v5 = fla(cx.fp as u64 + 6400, 368);
	v6 = (cx.fp as u64 + 18176);
	i432547caa0c9ffb2(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, a0, a1, a2, a3);
	v8 = (cx.fp as u64 + 60928);
	{ let f = [(v8 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v6 as u64) as *mut u8, 368); }
	cpy(at((cx.fp as u64 + 6400), iota(0), 368), [(v6 as u64); 16], &v0, 368);
	v11 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v5);
	return v11;
}

/// `seq_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c9c1b01c7db8c9a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) {
	let mut v2: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	'b3: {
		v2 = k;
		v21 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v32 = fla(cx.fp as u64 + 4096, 32);
		v34 = clt_r(a1, splat(v21 as u32));
		v35 = bic_r(v2, v34);
		v38 = clt_r(a1, splat(v21.wrapping_add(v23) as u32));
		v39 = bic_r(v35, v38);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v35, bsl_r(v39, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v43 = fla(cx.fp as u64 + 4100, 32);
		{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64 + 4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v45 = fla(cx.fp as u64 + 4104, 32);
		{ let i = words1(iota(0)); stj_u32(v2, splat(a2 as u32), |j| (((cx.fp as u64 + 4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v47 = fla(cx.fp as u64 + 4108, 32);
		v48 = any(&v35);
		if v48 {
			v50 = sub_r(a1, splat(v21 as u32));
			v53 = bsl_r(v35, bsl_r(v39, sub_r(v50, splat(v23 as u32)), v50), splat(0u32 as u32));
			v56 = v53;
			break 'b3;
		} else {
			v56 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words1(iota(0)); stj_u32(v2, v56, |j| (((cx.fp as u64 + 4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v58 = fla(cx.fp as u64 + 4112, 32);
		v59 = (v25 == 2u32);
		if v59 {
			v61 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		{ let i = words1(iota(0)); stj_u32(v2, v64, |j| (((cx.fp as u64 + 4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v66 = fla(cx.fp as u64 + 4116, 32);
		if v59 {
			v68 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
			v69 = sub_r(splat(v27 as u32), v68);
			v71 = clt_r(splat(4096u32 as u32), v69);
			v72 = bic_r(v2, v71);
			v73 = bsl_r(v72, v69, splat(4096u32 as u32));
			v76 = v73;
			break 'b9;
		} else {
			v76 = splat(v27 as u32);
			break 'b9;
		}
	}
	{ let i = words1(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64 + 4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v78 = fla(cx.fp as u64 + 4120, 32);
	v79 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
	v80 = R(core::array::from_fn(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-7))));
	{ let i = words1(iota(0)); stj_u32(v2, add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v31 as u32)), v80), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64 + 4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v88 = fla(cx.fp as u64 + 4124, 32);
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64 + 4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v90 = fla(cx.fp as u64 + 5120, 32);
	cpy(at((cx.fp as u64 + 5120), iota(0), 32), at((cx.fp as u64 + 4096), iota(0), 32), &v2, 32);
	return ;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ca807deafb03f91(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v41: R<2>;
	'b3: {
		v4 = k;
		v12 = 0u64;
		v13 = i658c0d836a1addb8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3);
		v14 = 1u32.wrapping_add(a3);
		v16 = i41270c76119fd6b6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v14, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		if ((v13 >= 8u32)) {
			v19 = (!0u64);
			v26 = v19;
			break 'b3;
		} else {
			v24 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		v29 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v16, mul_r(and_r(a4, splat(1023u32 as u32)), splat(v13 as u32)), 8u32);
		v30 = and_r(v29, splat64(v26 as u64));
		v32 = eq64(v30, splat64(v26 as u64));
		v33 = and_r(v4, v32);
		v34 = bic_r(v4, v32);
		v35 = any(&v33);
		if v35 {
			v38 = i08a62e1f2fd945ef(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v33, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v41 = v38;
			break 'b6;
		} else {
			v41 = splat64(v12 as u64);
			break 'b6;
		}
	}
	return bsl_w(v34, v30, v41);
}

/// `enc_sampled`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cc292765c83d8a3(cx: Cx, k: R<1>, a0: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a0)) {
			(v7, v8) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v9 = v7.wrapping_add(256u32);
					if ((v9 < a0)) {
						v18 = v9;
						break 'b7;
					} else {
						v18 = a0;
						break 'b7;
					}
				}
				v20 = add_r(v8, splat(v18.wrapping_sub(v7) as u32));
				v21 = any(&v0);
				if v21 {
					v23 = v7.wrapping_add(2048u32);
					if v21 {
						if ((v23 < a0)) {
							(v7, v8) = (v23, v20);
							continue 'l3;
						} else {
							v12 = v20;
							break 'b4;
						}
					} else {
						v12 = v20;
						break 'b4;
					}
				} else {
					v12 = v20;
					break 'b4;
				}
			}
		} else {
			v12 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v12;
}

/// `sk_varint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cd14cb68ea2a79e(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v6: u64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v60: R<1>;
	let mut v65: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v6 = 0u64;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v2, splat(0u32 as u32), splat64(0u64 as u64), splat64(v6 as u64), v4);
			'l3: loop {
				'b9: {
					v28 = any(&v23);
					if v28 {
						v36 = clt_r(v24, splat(64u32 as u32));
						v37 = and_r(v23, v36);
						v38 = any(&v37);
						if v38 {
							v41 = i0780e4356237e18f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v37, a0);
							v42 = v41;
							v44 = cat_w(and_r(v42, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
							v48 = bsl_w(v37, orr_r(v25, shlv64(v44, and_r(lo::<1, 2>(cat_w(v24, R([vdupq_n_u32(0); 1]))), splat(63)))), v25);
							v51 = ceq_r(and_r(v42, splat(128u32 as u32)), splat(0u32 as u32));
							v52 = and_r(v37, v51);
							v53 = bsl_w(v52, v48, v26);
							v54 = orr_r(v27, v52);
							v55 = bic_r(v37, v54);
							v56 = any(&v55);
							if v56 {
								v60 = bsl_r(v55, add_r(v24, splat(7u32 as u32)), v24);
								(v23, v24, v25, v26, v27) = (v55, v60, v48, v53, v54);
								continue 'l3;
							} else {
								(v30, v31) = (v54, v53);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v2, v30);
				v33 = any(&v32);
				if v33 {
					sta_u8(add64(a0, splat64(16u64 as u64)), v32, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					v65 = bsl_w(v32, splat64(0u64 as u64), v31);
					v21 = v65;
					break 'b4;
				} else {
					v21 = v31;
					break 'b4;
				}
			}
		} else {
			v19 = ib4dc6438f37c9185(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `pl_init`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cdb5af35c9e1034(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v2: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v52: u32;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v87: R<1>;
	let mut v91: bool;
	let mut v93: u32;
	v2 = k;
	v23 = add_r(a1, splat(0u32 as u32));
	{ let i = words1(v23); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v27 = add_r(a1, splat(8u32 as u32));
	{ let i = words1(v27); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v31 = add_r(a1, splat(408u32 as u32));
	{ let i = words1(v31); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v35 = add_r(a1, splat(16u32 as u32));
	{ let i = words1(v35); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v39 = add_r(a1, splat(20u32 as u32));
	{ let i = words1(v39); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v43 = add_r(a1, splat(416u32 as u32));
	{ let i = words1(v43); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v47 = add_r(a1, splat(420u32 as u32));
	{ let i = words1(v47); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v52 = 0u32;
	'l1: loop {
		v54 = add_r(add_r(a1, splat(24u32 as u32)), splat(v52 as u32));
		v56 = add64(splat64(a0 as u64), cat_w(v54, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v54); stj_u8(v2, splat(((v52 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v60 = add_r(add_r(a1, splat(88u32 as u32)), splat(v52 as u32));
		{ let i = words1(v60); stj_u8(v2, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v64 = add_r(a1, splat(152u32 as u32));
		v65 = 4u32.wrapping_mul(v52);
		v66 = add_r(v64, splat(v65 as u32));
		{ let i = words1(v66); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v71 = add_r(add_r(a1, splat(424u32 as u32)), splat(v65 as u32));
		{ let i = words1(v71); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v76 = add_r(add_r(a1, splat(680u32 as u32)), splat(v65 as u32));
		{ let i = words1(v76); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v80 = add_r(a1, splat(936u32 as u32));
		v81 = 8u32.wrapping_mul(v52);
		v82 = add_r(v80, splat(v81 as u32));
		{ let i = words1(v82); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v87 = add_r(add_r(a1, splat(1448u32 as u32)), splat(v65 as u32));
		{ let i = words1(v87); stj_u32(v2, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v91 = any(&v2);
		if v91 {
			v93 = v52.wrapping_add(1u32);
			if v91 {
				if ((v93 < 64u32)) {
					v52 = v93;
					continue 'l1;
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

/// `merge_xpasses_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cdf562b811529de(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i1dfb350156000b4d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ia4b690ff85069dbb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_source_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ce6eb4c5e841029(cx: Cx) {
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
	i7a6d67ba0c4f2031(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

