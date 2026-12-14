//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `ch_pv_agg`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7cda2b8f6a508163(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = ceq_r(a3, splat(4294967294u32 as u32));
				v29 = orr_r(v27, ceq_r(a3, splat(4294967295u32 as u32)));
				v30 = v29;
				v31 = bic_r(v0, v30);
				v32 = any(&v31);
				if v32 {
					v38 = i4f9dc65114ef73c6(cx, fp.wrapping_add(9728), v31, a0, a1, a3);
					v40 = bsl_r(v31, ceq_r(v38, R([vdupq_n_u32(0); 2])), v29);
					v43 = v40;
					break 'b6;
				} else {
					v43 = v29;
					break 'b6;
				}
			}
			v44 = v43;
			v45 = and_r(v0, v44);
			v46 = bic_r(v0, v45);
			v47 = any(&v46);
			if v47 {
				v50 = lda_u32(add64(a2, splat64(36u64 as u64)), v46);
				v52 = lda_u32(add64(a2, splat64(40u64 as u64)), v46);
				v54 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v46);
				v55 = i623357a786526f15(cx, fp.wrapping_add(17408), v46, a0, v54, a3, splat(2u32 as u32));
				v56 = i5db6944c46ba66d0(cx, fp.wrapping_add(9728), v46, a1, v50, v52, v55);
				v57 = bsl_r(v46, v56, splat(4294967295u32 as u32));
				v36 = v57;
				break 'b5;
			} else {
				v36 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v34 = i41f3ec820a7151b8(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `own_len`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7cea3fe42cf01dcb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v18: u32;
	let mut v26: u32;
	let mut v24: u32;
	'b3: {
		v1 = k;
		v9 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u32)) {
			v18 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v26 = v18;
			break 'b3;
		} else {
			v24 = (((v12.wrapping_add(((v14.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `layer_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7cfd740552a3f27f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u64) {
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	'b3: {
		v16 = k;
		v20 = R([vdupq_n_u32(0); 2]);
		v39 = i3156f28262064e8b(cx, fp.wrapping_add(11264), v16, a0, a1);
		v40 = i28bff93f3d188b52(cx, fp.wrapping_add(11264), v16, a0);
		v42 = lda_u32(add64(v39, splat64(328u64 as u64)), v16);
		v44 = ceq_r(v42, splat(810440018u32 as u32));
		v45 = and_r(v16, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u32(add64(v39, splat64(64u64 as u64)), v45);
			v50 = ceq_r(v49, splat(809911634u32 as u32));
			v51 = v50;
			v52 = and_r(v45, v51);
			v54 = lda_u32(add64(v39, splat64(68u64 as u64)), v52);
			v57 = and_r(v50, cgt_r(v54, splat(0u32 as u32)));
			v58 = and_r(v45, v57);
			v59 = bic_r(v45, v57);
			v61 = lda_u32(add64(v39, splat64(72u64 as u64)), v58);
			v62 = bsl_r(v59, splat(4294967295u32 as u32), v61);
			v63 = i7f0c8f877cf568ad(cx, fp.wrapping_add(11264), v45, a0, v62);
			v65 = lda_u32(add64(v39, splat64(336u64 as u64)), v45);
			v67 = lda_u32(add64(v39, splat64(332u64 as u64)), v45);
			v69 = clt_r(v65, v67);
			v70 = bic_r(v45, v69);
			v72 = add_r(v63, bsl_r(v70, v67, v65));
			v73 = add64(v39, splat64(344u64 as u64));
			v74 = lda_u32(v73, v45);
			v76 = lda_u32(add64(v39, splat64(348u64 as u64)), v45);
			v77 = add64(v73, splat64(48u64 as u64));
			v78 = fla((fp as u64).wrapping_add(8704), 80);
			v79 = add64(splat64(a2 as u64), v78);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v77, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v63, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v72, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v62, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v74, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v76, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u8(v45, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v40, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			v108 = v45;
			break 'b3;
		} else {
			v108 = v20;
			break 'b3;
		}
	}
	v109 = bic_r(v16, v108);
	v110 = any(&v109);
	if v110 {
		v113 = lda_u64(add64(v39, splat64(336u64 as u64)), v109);
		v115 = add64(v39, v113);
		v117 = lda_u64(add64(v39, splat64(344u64 as u64)), v109);
		v119 = add64(v39, v117);
		v121 = lda_u64(add64(v39, splat64(352u64 as u64)), v109);
		v123 = add64(v39, v121);
		v125 = lda_u32(add64(v115, splat64(8u64 as u64)), v109);
		v127 = lda_u32(add64(v39, splat64(444u64 as u64)), v109);
		v128 = cne_r(v127, splat(0u32 as u32));
		v129 = v128;
		v130 = and_r(v109, v129);
		v131 = add64(v39, splat64(392u64 as u64));
		v132 = lda_u64(v131, v130);
		v135 = and_r(v128, ne64(v132, splat64(0u64 as u64)));
		v136 = and_r(v109, v135);
		v137 = bic_r(v109, v135);
		v138 = lda_u64(v131, v136);
		v141 = bsl_w(v137, splat64(0u64 as u64), add64(v39, v138));
		v142 = i879118aea908581e(cx, fp.wrapping_add(11264), v109, v39);
		v144 = lda_u32(add64(v115, splat64(4u64 as u64)), v109);
		v147 = cne_r(and_r(v144, splat(64u32 as u32)), splat(0u32 as u32));
		v148 = and_r(v109, v147);
		v149 = bic_r(v109, v147);
		v151 = lda_u32(add64(v115, splat64(208u64 as u64)), v148);
		v152 = bsl_r(v149, splat(4294967295u32 as u32), v151);
		v153 = add64(v39, splat64(432u64 as u64));
		v154 = lda_u32(v153, v109);
		v156 = lda_u32(add64(v39, splat64(436u64 as u64)), v109);
		v157 = add64(v153, splat64(48u64 as u64));
		v158 = fla((fp as u64).wrapping_add(8704), 80);
		v159 = add64(splat64(a2 as u64), v158);
		stj_u64(v109, v115, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v119, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v123, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v157, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v141, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v127, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v125, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v142, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v152, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v154, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v156, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v109, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v40, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	} else {
		return ;
	}
}

/// `ord_place_pass`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7d083a4fd6aaebe4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = a4;
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = a4;
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = i6f056e9f0287d1a7(cx, fp.wrapping_add(6144), v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 2])));
	v35 = add_r(splat(v19 as u32), mul_r(splat(4u32 as u32), a7));
	v38 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v31, 1, v0, v38);
	return ;
}

/// `wv_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7d11dc8610abc48b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v14 = ceq_r(a1, splat(2u32 as u32));
		v15 = and_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = ic2e5e6f008fb052b(cx, fp.wrapping_add(1536), v15, a0, a2, a3);
			(v21, v22) = (v15, v18);
			break 'b3;
		} else {
			(v21, v22) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v23 = bic_r(v0, v21);
		v24 = any(&v23);
		if v24 {
			'b9: {
				v27 = ceq_r(a1, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v34 = add_r(a3, splat(1u32 as u32));
					v37 = lda_u32_o(add64(add64(a0, splat64(40u64 as u64)), splat64(4u64 as u64)), v28);
					v39 = clt_r(v34, v37);
					v40 = bic_r(v28, v39);
					v42 = bsl_r(v28, bsl_r(v40, splat(4294967295u32 as u32), v34), v22);
					v43 = orr_r(v21, v28);
					(v46, v47) = (v43, v42);
					break 'b9;
				} else {
					(v46, v47) = (v21, v22);
					break 'b9;
				}
			}
			v48 = bic_r(v23, v46);
			v49 = bsl_r(v48, splat(4294967295u32 as u32), v47);
			v32 = v49;
			break 'b8;
		} else {
			v32 = v22;
			break 'b8;
		}
	}
	return v32;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7d1b1da7f474d6dc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 2]));
		v12 = i8a47f6294bee93ed(cx, fp.wrapping_add(2048), v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `k0_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7d347b99e863f5fa(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>) {
	let mut v1: R<2>;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v36: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v57: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u64;
	let mut v77: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v89: u64;
	let mut v90: u32;
	let mut v94: u64;
	let mut v95: u32;
	let mut v97: i32;
	let mut v99: u64;
	let mut v107: u32;
	'b5: {
		v1 = k;
		v26 = ((((a0.wrapping_add(144u64) as u64)) as *const u8).read_unaligned() != 0);
		if v26 {
			v28 = a0.wrapping_add(36u64);
			v29 = (a1 as u64);
			v30 = v29.wrapping_mul(4u64);
			v31 = v28.wrapping_add(v30);
			v32 = (((v31 as u64)) as *const u32).read_unaligned();
			if ((v32 != 4294967295u32)) {
				'b8: {
					v36 = (fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 36);
					(((v36 as u64)) as *mut u32).write_unaligned(3u32);
					v39 = (fp as u64).wrapping_add(3332);
					(((v39 as u64)) as *mut u32).write_unaligned(6u32);
					v41 = (fp as u64).wrapping_add(3336);
					(((v41 as u64)) as *mut u32).write_unaligned(6u32);
					v43 = (fp as u64).wrapping_add(3340);
					(((v43 as u64)) as *mut u32).write_unaligned(3u32);
					v45 = (fp as u64).wrapping_add(3344);
					(((v45 as u64)) as *mut u32).write_unaligned(3u32);
					v47 = (fp as u64).wrapping_add(3348);
					(((v47 as u64)) as *mut u32).write_unaligned(3u32);
					v49 = (fp as u64).wrapping_add(3352);
					(((v49 as u64)) as *mut u32).write_unaligned(2u32);
					v51 = (fp as u64).wrapping_add(3356);
					(((v51 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (fp as u64).wrapping_add(3360);
					(((v53 as u64)) as *mut u32).write_unaligned(6u32);
					v56 = (((v36.wrapping_add(v30) as u64)) as *const u32).read_unaligned();
					v57 = a0.wrapping_add(72u64);
					v59 = v57.wrapping_add(v29.wrapping_mul(8u64));
					v60 = (((v59 as u64)) as *const u64).read_unaligned();
					v61 = (((v31 as u64)) as *const u32).read_unaligned();
					i91225793c7ae9338(cx, fp.wrapping_add(3072), v1, v60, v61, 0u32, a2);
					v63 = (((v59 as u64)) as *const u64).read_unaligned();
					v64 = (((v31 as u64)) as *const u32).read_unaligned();
					i91225793c7ae9338(cx, fp.wrapping_add(3072), v1, v63, v64, 1u32, a3);
					if ((v56 > 2u32)) {
						v76 = (((v59 as u64)) as *const u64).read_unaligned();
						v77 = (((v31 as u64)) as *const u32).read_unaligned();
						i91225793c7ae9338(cx, fp.wrapping_add(3072), v1, v76, v77, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v56 > 3u32)) {
						v83 = (((v59 as u64)) as *const u64).read_unaligned();
						v84 = (((v31 as u64)) as *const u32).read_unaligned();
						i91225793c7ae9338(cx, fp.wrapping_add(3072), v1, v83, v84, 3u32, a5);
						v86 = (((v59 as u64)) as *const u64).read_unaligned();
						v87 = (((v31 as u64)) as *const u32).read_unaligned();
						i91225793c7ae9338(cx, fp.wrapping_add(3072), v1, v86, v87, 4u32, a6);
						v89 = (((v59 as u64)) as *const u64).read_unaligned();
						v90 = (((v31 as u64)) as *const u32).read_unaligned();
						i91225793c7ae9338(cx, fp.wrapping_add(3072), v1, v89, v90, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v94 = (((v59 as u64)) as *const u64).read_unaligned();
				v95 = (((v31 as u64)) as *const u32).read_unaligned();
				v97 = (((a0.wrapping_add(148u64) as u64)) as *const i32).read_unaligned();
				v99 = (((v94.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v94.wrapping_add(((v99.wrapping_add(4u64.wrapping_mul(((v95 as u64)))) as u64))) as u64)) as *mut i32).write_unaligned(v97);
				i70abfe8d9069e430(cx, fp.wrapping_add(4608), v1, v94, v95, v97);
				v107 = (((v31 as u64)) as *const u32).read_unaligned();
				(((v31 as u64)) as *mut u32).write_unaligned(v107.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v71 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v72 = (((v71 as u64)) as *const u32).read_unaligned();
	(((v71 as u64)) as *mut u32).write_unaligned(v72.wrapping_add(1u32));
	return ;
}

/// `k0_relation`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7db496e4482377b8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v10 = i28f0ce22c5a4b85b(cx, fp.wrapping_add(2048), v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(((a3 as u64)) as *mut u32).write_unaligned(a1);
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = ic1a7e98e2bbd7970(cx, fp.wrapping_add(2048), v21, a0, v10);
			(((a2 as u64)) as *mut i64).write_unaligned((l64(v24)[last(&v21)] as i64));
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `replace_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7dba5c48898c5330(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i13a0ed22d43ed204(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `refs_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7dbed099c2a9dbef(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i47f55735b746b132(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_sort_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7de46ac9e5b68bda(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v5: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: R<4>;
	let mut v104: u64;
	let mut v105: u64;
	let mut v109: R<2>;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u64;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: R<2>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(55808);
	ifda0216f638d56dc(cx, fp.wrapping_add(38912), v5, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7936), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = ic2c17aa8155b9af3(cx, fp.wrapping_add(38912), v5, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = ib9bd12cf59c960a7(cx, fp.wrapping_add(38912), v5, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v48) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla((fp as u64).wrapping_add(19968), 216);
				v104 = (fp as u64).wrapping_add(19968);
				v105 = (fp as u64).wrapping_add(58880);
				i0e2e9fe770bd96dc(cx, fp.wrapping_add(38912), v100, v50, v65, v68, true, v104.wrapping_sub(v105));
				v109 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v110 = v65.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = if4efe24dd03617c6(cx, fp.wrapping_add(38912), v100, v50, v111);
				v113 = fla((fp as u64).wrapping_add(35840), 64);
				v114 = (fp as u64).wrapping_add(35840);
				v115 = (fp as u64).wrapping_add(41984);
				i7c01ab7a53887ba9(cx, fp.wrapping_add(38912), v100, v112, v109, v114.wrapping_sub(v115));
				v119 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v121 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v122 = (((v110 as u64)) as *const u32).read_unaligned();
				v123 = if4efe24dd03617c6(cx, fp.wrapping_add(38912), v100, v50, v122);
				v124 = i843f5316e58df363(cx, fp.wrapping_add(38912), v100, v103, v109, v91);
				sta_u32_o(add64(v119, cat_w(add_r(v121, mul_r(splat(4u32 as u32), v124)), R([vdupq_n_u32(0); 2]))), v100, v91);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `sw_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7e06558401bb4de0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) {
	let mut v7: R<2>;
	let mut v53: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v89: u32;
	let mut v93: u32;
	let mut v94: u32;
	let mut v97: u32;
	let mut v100: u32;
	let mut v102: u32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v108: u32;
	let mut v109: bool;
	let mut v113: u32;
	let mut v116: u32;
	let mut v123: u32;
	let mut v121: u32;
	let mut v126: u32;
	let mut v132: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v137: u32;
	let mut v142: u32;
	let mut v147: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v157: u32;
	let mut v162: u32;
	let mut v163: u32;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u64;
	'b3: {
		v7 = k;
		v53 = (((a1.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a1.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v56 = (fp as u64).wrapping_add(11520);
		v57 = (fp as u64).wrapping_add(27136);
		i2fcce086e193c7fe(cx, fp.wrapping_add(17408), v7, a1, v56.wrapping_sub(v57));
		v61 = (((v56.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v56.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v56.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v67 = v61.wrapping_add(v63).wrapping_mul(a2);
		v68 = (!63u32);
		v70 = ((383u32 & v68)).wrapping_add(4194304u32);
		v73 = v53.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
		v77 = (v70.wrapping_add(8u32.wrapping_mul(v53)).wrapping_add(63u32) & v68);
		v82 = (v77.wrapping_add(8u32.wrapping_mul(v73.wrapping_add(1u32))).wrapping_add(63u32) & v68);
		v89 = (v82.wrapping_add(16u32.wrapping_mul(24u32.wrapping_mul(v53.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32)))).wrapping_add(63u32) & v68);
		v93 = (v89.wrapping_add(8u32.wrapping_mul(v67)).wrapping_add(63u32) & v68);
		v94 = 4u32.wrapping_mul(v67);
		v97 = (v93.wrapping_add(v94).wrapping_add(63u32) & v68);
		v100 = (v97.wrapping_add(v94).wrapping_add(63u32) & v68);
		v102 = (((v55.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v104 = (((v55.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v105 = a2.wrapping_add(128u32);
		v107 = v105.wrapping_sub(1u32).checked_div(128u32).unwrap_or(0);
		v108 = v105.checked_div(128u32).unwrap_or(0);
		v109 = (v104 == 2u32);
		if v109 {
			v113 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
			v116 = v113;
			break 'b3;
		} else {
			v116 = 1u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v104 == 0u32)) {
			v123 = 0u32;
			break 'b6;
		} else {
			v121 = v102.wrapping_add(2u32.wrapping_mul(v63));
			v123 = v121;
			break 'b6;
		}
	}
	'b9: {
		if v109 {
			v126 = 2u32.wrapping_mul(v102).wrapping_mul(v116);
			v132 = v126;
			break 'b9;
		} else {
			v128 = 4u32.wrapping_mul(v102);
			v130 = v128.wrapping_add(6u32.wrapping_mul(v65));
			v132 = v130;
			break 'b9;
		}
	}
	v137 = (v100.wrapping_add(384u32.wrapping_mul(v123).wrapping_mul(v107)).wrapping_add(63u32) & v68);
	v142 = (v137.wrapping_add(768u32.wrapping_mul(v123).wrapping_mul(v116)).wrapping_add(63u32) & v68);
	v147 = (v142.wrapping_add(128u32.wrapping_mul(v65).wrapping_mul(v108)).wrapping_add(63u32) & v68);
	v151 = (v147.wrapping_add(256u32.wrapping_mul(v65)).wrapping_add(63u32) & v68);
	v152 = 4u32.wrapping_mul(v63);
	v157 = (v151.wrapping_add(v152.wrapping_mul(a2.wrapping_add(1u32))).wrapping_add(63u32) & v68);
	v162 = (v157.wrapping_add(8u32.wrapping_mul(v63).wrapping_mul(a2)).wrapping_add(63u32) & v68);
	v163 = v162.wrapping_add(64u32);
	v167 = (v163.wrapping_add(32u32.wrapping_mul(v132)).wrapping_add(63u32) & v68);
	v168 = (fp as u64).wrapping_add(13824);
	v169 = a3.wrapping_add(v168);
	(((v169.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v169.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v70);
	(((v169.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v77);
	(((v169.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v82);
	(((v169.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v89);
	(((v169.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v93);
	(((v169.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(v97);
	(((v169.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v167);
	(((v169.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(v100);
	(((v169.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v137);
	(((v169.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v142);
	(((v169.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v147);
	(((v169.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v151);
	(((v169.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v157);
	(((v169.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v162);
	(((v169.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(a2);
	(((v169.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v102);
	(((v169.wrapping_add(72u64) as u64)) as *mut u32).write_unaligned(v104);
	(((v169.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(v65);
	(((v169.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(v63);
	(((v169.wrapping_add(84u64) as u64)) as *mut u32).write_unaligned(v61);
	(((v169.wrapping_add(88u64) as u64)) as *mut u32).write_unaligned(v107);
	(((v169.wrapping_add(92u64) as u64)) as *mut u32).write_unaligned(v108);
	(((v169.wrapping_add(96u64) as u64)) as *mut u32).write_unaligned(v116);
	(((v169.wrapping_add(100u64) as u64)) as *mut u32).write_unaligned(v123);
	return ;
}

/// `wv_rwalk`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7e2484d79217df50(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: bool, a4: R<4>, a5: R<2>, a6: bool) -> R<2> {
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v357: R<4>;
	let mut v358: R<4>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v366: R<4>;
	let mut v368: R<4>;
	let mut v369: R<4>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v391: R<4>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v395: R<2>;
	let mut v400: R<2>;
	let mut v401: R<4>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v176: R<2>;
	let mut v409: bool;
	let mut v468: R<4>;
	let mut v470: R<4>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<4>;
	let mut v476: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v190: R<4>;
	let mut v191: u64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v177: R<2>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v488: R<4>;
	let mut v489: R<2>;
	let mut v495: R<2>;
	let mut v496: R<4>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v198: u64;
	let mut v199: u64;
	let mut v203: u64;
	let mut v204: u64;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v215: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v424: R<4>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v509: R<4>;
	let mut v510: u64;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v517: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v231: u64;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v432: R<2>;
	let mut v538: u64;
	let mut v539: u64;
	let mut v543: u64;
	let mut v544: u64;
	let mut v518: R<4>;
	let mut v520: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v237: u64;
	let mut v238: u64;
	let mut v242: u64;
	let mut v243: u64;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v444: R<4>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v568: R<4>;
	let mut v569: R<4>;
	let mut v570: u64;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: bool;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v256: bool;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v458: R<2>;
	let mut v459: bool;
	let mut v577: u64;
	let mut v578: u64;
	let mut v582: u64;
	let mut v583: u64;
	let mut v652: R<4>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v465: R<2>;
	let mut v588: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v659: R<2>;
	let mut v660: bool;
	let mut v663: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v595: bool;
	let mut v666: R<4>;
	let mut v667: u64;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: bool;
	let mut v664: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v280: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v674: u64;
	let mut v675: u64;
	let mut v679: u64;
	let mut v680: u64;
	let mut v693: bool;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v349: R<2>;
	let mut v352: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: bool;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: bool;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v617: R<2>;
	let mut v619: R<2>;
	let mut v622: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: bool;
	let mut v698: R<2>;
	let mut v699: bool;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: bool;
	let mut v714: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: bool;
	let mut v317: R<4>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v339: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: bool;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v640: R<2>;
	let mut v643: R<2>;
	let mut v636: R<2>;
	let mut v637: bool;
	let mut v723: R<2>;
	let mut v725: R<2>;
	let mut v728: R<2>;
	let mut v782: bool;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: bool;
	let mut v789: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: bool;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v733: R<2>;
	let mut v735: R<2>;
	let mut v738: R<2>;
	let mut v797: R<4>;
	let mut v798: u64;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: bool;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: bool;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: bool;
	let mut v805: u64;
	let mut v806: u64;
	let mut v810: u64;
	let mut v811: u64;
	let mut v820: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v835: bool;
	let mut v826: R<2>;
	let mut v827: bool;
	let mut v756: R<2>;
	let mut v759: R<2>;
	let mut v752: R<2>;
	let mut v753: bool;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: bool;
	let mut v966: R<2>;
	let mut v967: u32;
	let mut v968: R<2>;
	let mut v969: R<2>;
	let mut v970: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v765: R<2>;
	let mut v847: R<4>;
	let mut v848: R<4>;
	let mut v849: u64;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: bool;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v971: bool;
	let mut v856: u64;
	let mut v857: u64;
	let mut v861: u64;
	let mut v862: u64;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v982: bool;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v975: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v872: R<2>;
	let mut v873: u32;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v986: R<2>;
	let mut v987: R<2>;
	let mut v988: bool;
	let mut v976: R<2>;
	let mut v977: R<2>;
	let mut v877: bool;
	let mut v992: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: bool;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v995: R<2>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: bool;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: bool;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1005: R<2>;
	let mut v898: R<2>;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1008: bool;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: bool;
	let mut v1010: R<2>;
	let mut v1012: R<2>;
	let mut v1015: R<2>;
	let mut v909: R<2>;
	let mut v911: R<2>;
	let mut v914: R<2>;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1018: bool;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: bool;
	let mut v1020: R<2>;
	let mut v1022: R<2>;
	let mut v1025: R<2>;
	let mut v919: R<2>;
	let mut v921: R<2>;
	let mut v924: R<2>;
	let mut v1026: R<2>;
	let mut v1027: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: bool;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: bool;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v929: R<2>;
	let mut v931: R<2>;
	let mut v934: R<2>;
	let mut v1043: R<2>;
	let mut v1046: R<2>;
	let mut v1039: R<2>;
	let mut v1040: bool;
	let mut v935: R<2>;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: bool;
	let mut v1047: R<2>;
	let mut v1048: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<2>;
	let mut v1052: u32;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v945: R<2>;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v952: R<2>;
	let mut v955: R<2>;
	let mut v948: R<2>;
	let mut v949: bool;
	let mut v956: R<2>;
	let mut v957: R<2>;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v961: u32;
	'b5: {
		v3 = k;
		v18 = 0u32;
		v34 = (l64(a0)[first(&v3) & 7] as u64);
		v36 = eq64(a0, splat64(v34 as u64));
		v37 = bic_r(v3, v36);
		v38 = (l64(a4)[first(&v3) & 7] as u64);
		v40 = eq64(a4, splat64(v38 as u64));
		v41 = bic_r(v3, v40);
		v42 = orr_r(v37, v41);
		v43 = any(&v42);
		if v43 {
			'b6: {
				v45 = add64(a0, splat64(184u64 as u64));
				v46 = lda_u64(v45, v3);
				v47 = add64(a0, splat64(176u64 as u64));
				v48 = lda_u64(v47, v3);
				v52 = lda_u32_o(add64(v48, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v53 = i8096fd2ab1584026(cx, fp.wrapping_add(39424), v3, v46, v52);
				if a6 {
					v59 = lda_u64(v47, v3);
					v63 = lda_u32_o(add64(v59, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
					v64 = sub_r(v63, splat(1u32 as u32));
					v67 = v64;
					break 'b6;
				} else {
					v67 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v69 = ceq_r(v53, splat(4294967295u32 as u32));
			v70 = and_r(v3, v69);
			v71 = bic_r(v3, v70);
			v72 = any(&v71);
			if v72 {
				'b13: {
					v74 = lda_u64(v47, v71);
					v76 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
					v78 = lda_u32_o(add64(v74, v76), v71);
					v82 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v78.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
					v83 = and_r(v71, v82);
					v84 = any(&v83);
					if v84 {
						'b16: {
							v87 = lda_u64(v47, v83);
							v89 = lda_u32_o(add64(v87, v76), v83);
							v91 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v89.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
							v92 = add64(a0, splat64(192u64 as u64));
							v93 = lda_u64(v92, v83);
							v94 = lda_u64(v92, v83);
							v96 = lda_u32_o(add64(v94, splat64(324u64 as u64)), v83);
							v103 = lda_u32_o(add64(v93, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v96, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v83);
							v105 = ib91e065a4ecd65cb(cx, fp.wrapping_add(39424), v83, a0, a1, v53, v91, v103);
							v106 = lda_u64(v45, v83);
							v107 = add64(a0, splat64(200u64 as u64));
							v108 = i38e8d9c44228eb5b(cx, fp.wrapping_add(39424), v83, v106, v107, v53);
							v110 = ceq_r(v105, splat(4294967295u32 as u32));
							v111 = and_r(v83, v110);
							v112 = any(&v111);
							if v112 {
								'b19: {
									v122 = cne_r(v108, splat(4294967295u32 as u32));
									v123 = and_r(v111, v122);
									v124 = bic_r(v111, v122);
									v125 = any(&v123);
									if v125 {
										v133 = icfb37af4e841bcd9(cx, fp.wrapping_add(39424), v123, a0, a1, a2, v108, a3, a4, a5, splat(0u32 as u32));
										v136 = v133;
										break 'b19;
									} else {
										v136 = splat(v18 as u32);
										break 'b19;
									}
								}
								v138 = bsl_r(v111, bsl_r(v124, splat(0u32 as u32), v136), splat(0u32 as u32));
								v139 = orr_r(v70, v111);
								(v128, v129) = (v139, v138);
								break 'b16;
							} else {
								(v128, v129) = (v70, splat(0u32 as u32));
								break 'b16;
							}
						}
						v130 = bic_r(v83, v128);
						v131 = any(&v130);
						if v131 {
							v141 = lda_u64(v47, v130);
							v143 = lda_u32_o(add64(v141, v76), v130);
							v146 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v143.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32));
							v147 = lda_u64(v45, v130);
							v154 = lda_u32_o(add64(v147, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v53), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v130);
							v155 = ceq_r(v154, splat(4294967295u32 as u32));
							v157 = and_r(v146, v155);
							v158 = and_r(v130, v157);
							v159 = bsl_r(v158, splat(0u32 as u32), v129);
							v160 = orr_r(v128, v158);
							v161 = bic_r(v130, v160);
							v162 = any(&v161);
							if v162 {
								'b36: {
									v165 = v146;
									v166 = and_r(v161, v165);
									v167 = bic_r(v161, v165);
									v168 = any(&v166);
									if v168 {
										v171 = v155;
										v172 = bic_r(v166, v171);
										v173 = any(&v172);
										if v173 {
											'b50: {
												v190 = fla((fp as u64).wrapping_add(45312), 80);
												v191 = (l64(a0)[first(&v172) & 7] as u64);
												v193 = eq64(a0, splat64(v191 as u64));
												v194 = bic_r(v172, v193);
												v195 = any(&v194);
												if v195 {
													v198 = (fp as u64).wrapping_add(45312);
													v199 = (fp as u64).wrapping_add(57344);
													i7cfd740552a3f27f(cx, fp.wrapping_add(48640), v172, a0, v154, v198.wrapping_sub(v199));
													break 'b50;
												} else {
													v203 = (fp as u64).wrapping_add(45312);
													v204 = (fp as u64).wrapping_add(57344);
													i24fd5690fc2e3f96(cx, fp.wrapping_add(48640), v172, v191, v154, v203.wrapping_sub(v204));
													break 'b50;
												}
											}
											v209 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v210 = bsl_r(v172, v209, splat(0u32 as u32));
											v176 = v210;
											break 'b36;
										} else {
											v176 = splat(0u32 as u32);
											break 'b36;
										}
									} else {
										v176 = splat(v18 as u32);
										break 'b36;
									}
								}
								'b51: {
									v177 = bsl_r(v167, splat(0u32 as u32), v176);
									v178 = lda_u64(v45, v161);
									v179 = i38e8d9c44228eb5b(cx, fp.wrapping_add(39424), v161, v178, v107, v53);
									v180 = lda_u64(v47, v161);
									v182 = lda_u32_o(add64(v180, v76), v161);
									v185 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v182.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(3u32 as u32));
									v186 = v185;
									v187 = and_r(v161, v186);
									v188 = any(&v187);
									if v188 {
										v212 = lda_u64(v92, v187);
										v213 = lda_u64(v92, v187);
										v215 = lda_u32_o(add64(v213, splat64(324u64 as u64)), v187);
										v222 = lda_u32_o(add64(v212, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v215, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v187);
										v225 = bsl_r(v187, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v222.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v185);
										v228 = v225;
										break 'b51;
									} else {
										v228 = v185;
										break 'b51;
									}
								}
								'b63: {
									v229 = fla((fp as u64).wrapping_add(13568), 384);
									v230 = fla((fp as u64).wrapping_add(25856), 384);
									v231 = (l64(a0)[first(&v161) & 7] as u64);
									v233 = eq64(a0, splat64(v231 as u64));
									v234 = bic_r(v161, v233);
									v235 = any(&v234);
									if v235 {
										v237 = (fp as u64).wrapping_add(25856);
										v238 = (fp as u64).wrapping_add(75776);
										if9b2d7705001c8e0(cx, fp.wrapping_add(39424), v161, a0, a1, a2, v53, v105, v237.wrapping_sub(v238));
										break 'b63;
									} else {
										v242 = (fp as u64).wrapping_add(25856);
										v243 = (fp as u64).wrapping_add(75776);
										i2a9d60733cd8a800(cx, fp.wrapping_add(39424), v161, v231, a1, a2, v53, v105, v242.wrapping_sub(v243));
										break 'b63;
									}
								}
								cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(25856), &v161, 384);
								i3319521662b89231(cx, fp.wrapping_add(39424), v161, a0, a1, v229, a2, v53, v179);
								v249 = ib12153af08d061e4(cx, fp.wrapping_add(39424), v161, v229);
								(v251, v252, v253, v254, v255) = (v161, v249, v160, splat(0u32 as u32), v159);
								'l69: loop {
									'b86: {
										v256 = any(&v251);
										if v256 {
											v265 = cne_r(v252, splat(4294967295u32 as u32));
											v266 = and_r(v251, v265);
											v267 = any(&v266);
											if v267 {
												'b102: {
													v270 = and_r(v266, v165);
													v271 = any(&v270);
													if v271 {
														'b111: {
															v274 = cge_r(v252, v177);
															v275 = v274;
															v276 = bic_r(v270, v275);
															v277 = any(&v276);
															if v277 {
																v287 = i74b3fbd29f66d2c6(cx, fp.wrapping_add(39424), v276, a0, v154, v252);
																v289 = bsl_r(v276, ceq_r(v287, R([vdupq_n_u32(0); 2])), v274);
																v292 = v289;
																break 'b111;
															} else {
																v292 = v274;
																break 'b111;
															}
														}
														v293 = bsl_r(v270, v292, v146);
														v280 = v293;
														break 'b102;
													} else {
														v280 = v146;
														break 'b102;
													}
												}
												'b122: {
													v281 = v280;
													v282 = and_r(v266, v281);
													v283 = bic_r(v266, v282);
													v284 = bic_r(v283, v253);
													v285 = any(&v284);
													if v285 {
														v295 = i209cb857711985b2(cx, fp.wrapping_add(50688), v284, a0, a1, a2, v53, v105, v252, splat(4294967295u32 as u32));
														v297 = ceq_r(v295, R([vdupq_n_u32(0); 2]));
														v298 = and_r(v284, v297);
														v299 = orr_r(v282, v298);
														v300 = bic_r(v284, v299);
														v301 = bic_r(v300, v253);
														v302 = any(&v301);
														if v302 {
															'b137: {
																v311 = cne_r(v179, splat(4294967295u32 as u32));
																v312 = v311;
																v313 = and_r(v301, v312);
																v314 = any(&v313);
																if v314 {
																	v317 = lda_u64(v45, v313);
																	v318 = i538ba7a29f7b7a5f(cx, fp.wrapping_add(39424), v313, a0, v317, v107, v53, v179, v105, v252, v228);
																	v320 = bsl_r(v313, ceq_r(v318, R([vdupq_n_u32(0); 2])), v311);
																	v323 = v320;
																	break 'b137;
																} else {
																	v323 = v311;
																	break 'b137;
																}
															}
															v324 = v323;
															v325 = and_r(v301, v324);
															v326 = orr_r(v299, v325);
															v327 = bic_r(v301, v326);
															v328 = bic_r(v327, v253);
															v329 = any(&v328);
															if v329 {
																v331 = i9ddefa759e3480f2(cx, fp.wrapping_add(39424), v328, a0, a1, a2, v252, splat((1i64 as i32) as u32), a4, a5, v254);
																v332 = bsl_r(v328, v331, v254);
																if a3 {
																	v335 = bsl_r(v328, v331, v255);
																	v336 = orr_r(v253, v328);
																	(v305, v306, v307) = (v336, v332, v335);
																	break 'b122;
																} else {
																	(v305, v306, v307) = (v253, v332, v255);
																	break 'b122;
																}
															} else {
																(v305, v306, v307) = (v253, v254, v255);
																break 'b122;
															}
														} else {
															(v305, v306, v307) = (v253, v254, v255);
															break 'b122;
														}
													} else {
														(v305, v306, v307) = (v253, v254, v255);
														break 'b122;
													}
												}
												v308 = bic_r(v266, v305);
												v309 = any(&v308);
												if v309 {
													v339 = ib12153af08d061e4(cx, fp.wrapping_add(39424), v308, v229);
													(v251, v252, v253, v254, v255) = (v308, v339, v305, v306, v307);
													continue 'l69;
												} else {
													(v258, v259, v260) = (v305, v306, v307);
													break 'b86;
												}
											} else {
												(v258, v259, v260) = (v253, v254, v255);
												break 'b86;
											}
										} else {
											(v258, v259, v260) = (v253, v254, v255);
											break 'b86;
										}
									}
									v261 = bic_r(v161, v258);
									v262 = any(&v261);
									if v262 {
										'b114: {
											v343 = cne_r(v179, splat(4294967295u32 as u32));
											v344 = and_r(v261, v343);
											v345 = bic_r(v261, v343);
											v346 = any(&v344);
											if v346 {
												v349 = icfb37af4e841bcd9(cx, fp.wrapping_add(39424), v344, a0, a1, a2, v179, a3, a4, a5, v259);
												v352 = v349;
												break 'b114;
											} else {
												v352 = splat(v18 as u32);
												break 'b114;
											}
										}
										v354 = bsl_r(v261, bsl_r(v345, v259, v352), v260);
										v355 = orr_r(v258, v261);
										(v115, v116, v117) = (v355, v354, v259);
										break 'b13;
									} else {
										(v115, v116, v117) = (v258, v260, v259);
										break 'b13;
									}
								}
							} else {
								(v115, v116, v117) = (v160, v159, splat(0u32 as u32));
								break 'b13;
							}
						} else {
							(v115, v116, v117) = (v128, v129, splat(0u32 as u32));
							break 'b13;
						}
					} else {
						(v115, v116, v117) = (v70, splat(0u32 as u32), splat(0u32 as u32));
						break 'b13;
					}
				}
				v118 = bic_r(v71, v115);
				v119 = any(&v118);
				if v119 {
					'b28: {
						v357 = lda_u64(v45, v118);
						v358 = add64(a0, splat64(200u64 as u64));
						v359 = i270af7355fdaf75b(cx, fp.wrapping_add(39424), v118, v357, v358, v53);
						v361 = cne_r(v359, splat(4294967295u32 as u32));
						v362 = and_r(v118, v361);
						v363 = any(&v362);
						if v363 {
							v366 = fla((fp as u64).wrapping_add(39424), 56);
							cpy(at((fp as u64).wrapping_add(39424), iota(0), 56), l64(v358), &v362, 56);
							v368 = fla((fp as u64).wrapping_add(39432), 56);
							v369 = ld_u64(((fp as u64).wrapping_add(39432)) as *const u8, iota(0), 56);
							v374 = lda_u32_o(add64(v369, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v359)), R([vdupq_n_u32(0); 2]))), v362);
							v375 = i4cb14c9d25cc4c7d(cx, fp.wrapping_add(39424), v362, v358, v359);
							v377 = cge_r(v374, v375);
							v378 = and_r(v362, v377);
							v379 = bsl_r(v378, splat(0u32 as u32), v116);
							v380 = orr_r(v115, v378);
							v381 = bic_r(v362, v380);
							v382 = any(&v381);
							if v382 {
								v391 = fla((fp as u64).wrapping_add(45056), 56);
								cpy(at((fp as u64).wrapping_add(45056), iota(0), 56), l64(v358), &v381, 56);
								v393 = ld_u64(((fp as u64).wrapping_add(45056)) as *const u8, iota(0), 56);
								v394 = fla((fp as u64).wrapping_add(45088), 56);
								v395 = ld_u32(((fp as u64).wrapping_add(45088)) as *const u8, iota(0), 56);
								v400 = lda_u32_o(add64(v393, mul64(cat_w(add_r(v395, v359), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v381);
								v401 = i3156f28262064e8b(cx, fp.wrapping_add(47616), v381, a0, v400);
								(v404, v405, v406, v407, v408) = (v381, v374, v380, v117, v379);
								'l31: loop {
									'b47: {
										v409 = any(&v404);
										if v409 {
											v419 = clt_r(v405, v375);
											v420 = and_r(v404, v419);
											v421 = any(&v420);
											if v421 {
												'b59: {
													v424 = i28bff93f3d188b52(cx, fp.wrapping_add(39424), v420, a0);
													v426 = ne64(v424, splat64(0u64 as u64));
													v427 = and_r(v420, v426);
													v428 = any(&v427);
													if v428 {
														{ let mut b = bits(&v427); if b != 0 { let a = l64(add64(v424, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
														break 'b59;
													} else {
														break 'b59;
													}
												}
												'b72: {
													v435 = i080583d0a6723c00(cx, fp.wrapping_add(39424), v420, a0, a1, a2, v401, v405);
													v437 = ceq_r(v435, R([vdupq_n_u32(0); 2]));
													v438 = and_r(v420, v437);
													v439 = bic_r(v420, v438);
													v440 = bic_r(v439, v406);
													v441 = any(&v440);
													if v441 {
														v444 = lda_u64(add64(v401, splat64(600u64 as u64)), v440);
														v450 = lda_u32(add64(v401, add64(v444, mul64(splat64(4u64 as u64), cat_w(v405, R([vdupq_n_u32(0); 2]))))), v440);
														v451 = i9ddefa759e3480f2(cx, fp.wrapping_add(39424), v440, a0, a1, a2, v405, v450, a4, a5, v407);
														v452 = bsl_r(v440, v451, v407);
														if a3 {
															v461 = bsl_r(v440, v451, v408);
															v462 = orr_r(v406, v440);
															(v455, v456, v457) = (v462, v452, v461);
															break 'b72;
														} else {
															(v455, v456, v457) = (v406, v452, v408);
															break 'b72;
														}
													} else {
														(v455, v456, v457) = (v406, v407, v408);
														break 'b72;
													}
												}
												v458 = bic_r(v420, v455);
												v459 = any(&v458);
												if v459 {
													v465 = add_r(v405, splat(1u32 as u32));
													(v404, v405, v406, v407, v408) = (v458, v465, v455, v456, v457);
													continue 'l31;
												} else {
													(v411, v412, v413) = (v455, v456, v457);
													break 'b47;
												}
											} else {
												(v411, v412, v413) = (v406, v407, v408);
												break 'b47;
											}
										} else {
											(v411, v412, v413) = (v406, v407, v408);
											break 'b47;
										}
									}
									v414 = bic_r(v381, v411);
									v415 = bsl_r(v414, v412, v413);
									v416 = orr_r(v411, v414);
									(v385, v386, v387) = (v416, v415, v412);
									break 'b28;
								}
							} else {
								(v385, v386, v387) = (v380, v379, v117);
								break 'b28;
							}
						} else {
							(v385, v386, v387) = (v115, v116, v117);
							break 'b28;
						}
					}
					v388 = bic_r(v118, v385);
					v389 = any(&v388);
					if v389 {
						v468 = fla((fp as u64).wrapping_add(39424), 56);
						cpy(at((fp as u64).wrapping_add(39424), iota(0), 56), l64(v358), &v388, 56);
						v470 = fla((fp as u64).wrapping_add(39464), 56);
						v471 = ld_u32(((fp as u64).wrapping_add(39464)) as *const u8, iota(0), 56);
						v472 = cle_r(v471, splat(1u32 as u32));
						v473 = v472;
						v474 = bic_r(v388, v473);
						v475 = fla((fp as u64).wrapping_add(39468), 56);
						v476 = ld_u32(((fp as u64).wrapping_add(39468)) as *const u8, iota(0), 56);
						v480 = ceq_r(orr_r(v472, ceq_r(v476, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
						v481 = and_r(v388, v480);
						v482 = bsl_r(v481, splat(0u32 as u32), v386);
						v483 = orr_r(v385, v481);
						v484 = bic_r(v388, v483);
						v485 = any(&v484);
						if v485 {
							'b56: {
								v488 = lda_u64(v45, v484);
								v489 = mul_r(splat(8u32 as u32), v53);
								v495 = lda_u32_o(add64(v488, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v489, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v484);
								v496 = lda_u64(v45, v484);
								v502 = lda_u32_o(add64(v496, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v489, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v484);
								v503 = ceq_r(v495, splat(4294967295u32 as u32));
								v504 = v503;
								v505 = bic_r(v484, v504);
								v506 = any(&v505);
								if v506 {
									'b60: {
										v509 = fla((fp as u64).wrapping_add(45312), 80);
										v510 = (l64(a0)[first(&v505) & 7] as u64);
										v512 = eq64(a0, splat64(v510 as u64));
										v513 = bic_r(v505, v512);
										v514 = any(&v513);
										if v514 {
											v538 = (fp as u64).wrapping_add(45312);
											v539 = (fp as u64).wrapping_add(57344);
											i7cfd740552a3f27f(cx, fp.wrapping_add(48640), v505, a0, v495, v538.wrapping_sub(v539));
											break 'b60;
										} else {
											v543 = (fp as u64).wrapping_add(45312);
											v544 = (fp as u64).wrapping_add(57344);
											i24fd5690fc2e3f96(cx, fp.wrapping_add(48640), v505, v510, v495, v543.wrapping_sub(v544));
											break 'b60;
										}
									}
									v549 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v550 = bsl_r(v505, v549, splat(0u32 as u32));
									v517 = v550;
									break 'b56;
								} else {
									v517 = splat(0u32 as u32);
									break 'b56;
								}
							}
							'b68: {
								v518 = lda_u64(v47, v484);
								v520 = lda_u32_o(add64(v518, v76), v484);
								v524 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v520.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
								v525 = bic_r(v484, v524);
								v527 = bsl_r(v525, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v528 = i4425687727303a09(cx, fp.wrapping_add(39424), v484, a0, a1);
								v529 = v527;
								v530 = i216ad11fa5c64bc9(cx, fp.wrapping_add(39424), v484, v358, v529, v528);
								v531 = sub_r(R([vdupq_n_u32(0); 2]), v529);
								v532 = i216ad11fa5c64bc9(cx, fp.wrapping_add(39424), v484, v358, v531, v528);
								v534 = ceq_r(v502, splat(4294967295u32 as u32));
								v535 = and_r(v484, v534);
								v536 = any(&v535);
								if v536 {
									v554 = orr_r(v503, ceq_r(v532, R([vdupq_n_u32(0); 2])));
									v555 = and_r(v535, v554);
									v556 = bsl_r(v555, splat(0u32 as u32), v482);
									v557 = orr_r(v483, v555);
									v558 = bic_r(v535, v557);
									v559 = any(&v558);
									if v559 {
										'b81: {
											v568 = fla((fp as u64).wrapping_add(13824), 384);
											v569 = fla((fp as u64).wrapping_add(26112), 384);
											v570 = (l64(a0)[first(&v558) & 7] as u64);
											v572 = eq64(a0, splat64(v570 as u64));
											v573 = bic_r(v558, v572);
											v574 = any(&v573);
											if v574 {
												v577 = (fp as u64).wrapping_add(26112);
												v578 = (fp as u64).wrapping_add(57856);
												id7b50c863012d2a2(cx, fp.wrapping_add(39424), v558, a0, v495, v577.wrapping_sub(v578));
												break 'b81;
											} else {
												v582 = (fp as u64).wrapping_add(26112);
												v583 = (fp as u64).wrapping_add(57856);
												i5e56dafe18d4ec34(cx, fp.wrapping_add(39424), v558, v570, v495, v582.wrapping_sub(v583));
												break 'b81;
											}
										}
										cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(26112), &v558, 384);
										v588 = ib12153af08d061e4(cx, fp.wrapping_add(39424), v558, v568);
										(v590, v591, v592, v593, v594) = (v558, v588, v557, v387, v556);
										'l87: loop {
											'b107: {
												v595 = any(&v590);
												if v595 {
													v605 = cne_r(v591, splat(4294967295u32 as u32));
													v606 = and_r(v590, v605);
													v607 = any(&v606);
													if v607 {
														'b123: {
															v610 = i209cb857711985b2(cx, fp.wrapping_add(39424), v606, a0, a1, a2, v53, v495, v591, v67);
															v611 = ceq_r(v610, R([vdupq_n_u32(0); 2]));
															v612 = v611;
															v613 = bic_r(v606, v612);
															v614 = any(&v613);
															if v614 {
																v617 = i8d1061a09ce7c5d6(cx, fp.wrapping_add(39424), v613, a0, a1, a2, v53, v591, (-1i64 as i32));
																v619 = bsl_r(v613, ceq_r(v617, R([vdupq_n_u32(0); 2])), v611);
																v622 = v619;
																break 'b123;
															} else {
																v622 = v611;
																break 'b123;
															}
														}
														'b140: {
															v623 = v622;
															v624 = and_r(v606, v623);
															v625 = bic_r(v606, v624);
															v626 = bic_r(v625, v592);
															v627 = any(&v626);
															if v627 {
																'b146: {
																	v629 = i253f398ad5bc8997(cx, fp.wrapping_add(39424), v626, a0, a1, a2, v53, a6, v591, v531, v495, a4, a5, v593);
																	v630 = bsl_r(v626, v629, v593);
																	if a3 {
																		v640 = bsl_r(v626, cgt_r(v630, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																		v643 = v640;
																		break 'b146;
																	} else {
																		v643 = splat(if a3 { u32::MAX } else { 0 });
																		break 'b146;
																	}
																}
																v644 = v643;
																v645 = and_r(v626, v644);
																v646 = bsl_r(v645, v630, v594);
																v647 = orr_r(v592, v645);
																(v633, v634, v635) = (v647, v630, v646);
																break 'b140;
															} else {
																(v633, v634, v635) = (v592, v593, v594);
																break 'b140;
															}
														}
														v636 = bic_r(v606, v633);
														v637 = any(&v636);
														if v637 {
															v649 = ib12153af08d061e4(cx, fp.wrapping_add(39424), v636, v568);
															(v590, v591, v592, v593, v594) = (v636, v649, v633, v634, v635);
															continue 'l87;
														} else {
															(v597, v598, v599) = (v633, v634, v635);
															break 'b107;
														}
													} else {
														(v597, v598, v599) = (v592, v593, v594);
														break 'b107;
													}
												} else {
													(v597, v598, v599) = (v592, v593, v594);
													break 'b107;
												}
											}
											v600 = bic_r(v558, v597);
											v601 = bsl_r(v600, v598, v599);
											v602 = orr_r(v597, v600);
											(v562, v563, v564) = (v602, v598, v601);
											break 'b68;
										}
									} else {
										(v562, v563, v564) = (v557, v387, v556);
										break 'b68;
									}
								} else {
									(v562, v563, v564) = (v483, v387, v482);
									break 'b68;
								}
							}
							v565 = bic_r(v484, v562);
							v566 = any(&v565);
							if v566 {
								'b90: {
									v652 = i28bff93f3d188b52(cx, fp.wrapping_add(39424), v565, a0);
									v653 = v530;
									v654 = and_r(v565, v653);
									v655 = bic_r(v565, v653);
									v656 = any(&v654);
									if v656 {
										v659 = bic_r(v654, v534);
										v660 = any(&v659);
										if v660 {
											'b108: {
												v666 = fla((fp as u64).wrapping_add(45312), 80);
												v667 = (l64(a0)[first(&v659) & 7] as u64);
												v669 = eq64(a0, splat64(v667 as u64));
												v670 = bic_r(v659, v669);
												v671 = any(&v670);
												if v671 {
													v674 = (fp as u64).wrapping_add(45312);
													v675 = (fp as u64).wrapping_add(57344);
													i7cfd740552a3f27f(cx, fp.wrapping_add(48640), v659, a0, v502, v674.wrapping_sub(v675));
													break 'b108;
												} else {
													v679 = (fp as u64).wrapping_add(45312);
													v680 = (fp as u64).wrapping_add(57344);
													i24fd5690fc2e3f96(cx, fp.wrapping_add(48640), v659, v667, v502, v679.wrapping_sub(v680));
													break 'b108;
												}
											}
											v685 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v686 = bsl_r(v659, v685, splat(0u32 as u32));
											v663 = v686;
											break 'b90;
										} else {
											v663 = splat(0u32 as u32);
											break 'b90;
										}
									} else {
										v663 = splat(v18 as u32);
										break 'b90;
									}
								}
								v664 = bsl_r(v655, v517, v663);
								(v688, v689, v690, v691, v692) = (v565, v517, v562, v563, v564);
								'l99: loop {
									'b119: {
										v693 = any(&v688);
										if v693 {
											v702 = clt_r(v689, v664);
											v703 = and_r(v688, v702);
											v704 = any(&v703);
											if v704 {
												'b134: {
													v708 = ne64(v652, splat64(0u64 as u64));
													v709 = and_r(v703, v708);
													v710 = any(&v709);
													if v710 {
														{ let mut b = bits(&v709); if b != 0 { let a = l64(add64(v652, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
														break 'b134;
													} else {
														break 'b134;
													}
												}
												'b149: {
													v717 = i74b3fbd29f66d2c6(cx, fp.wrapping_add(39424), v703, a0, v502, v689);
													v718 = ceq_r(v717, R([vdupq_n_u32(0); 2]));
													v719 = v718;
													v720 = bic_r(v703, v719);
													v721 = any(&v720);
													if v721 {
														v723 = i209cb857711985b2(cx, fp.wrapping_add(39424), v720, a0, a1, a2, v53, v502, v689, v67);
														v725 = bsl_r(v720, ceq_r(v723, R([vdupq_n_u32(0); 2])), v718);
														v728 = v725;
														break 'b149;
													} else {
														v728 = v718;
														break 'b149;
													}
												}
												'b159: {
													v729 = v728;
													v730 = bic_r(v703, v729);
													v731 = any(&v730);
													if v731 {
														v733 = i8d1061a09ce7c5d6(cx, fp.wrapping_add(39424), v730, a0, a1, a2, v53, v689, (1i64 as i32));
														v735 = bsl_r(v730, ceq_r(v733, R([vdupq_n_u32(0); 2])), v728);
														v738 = v735;
														break 'b159;
													} else {
														v738 = v728;
														break 'b159;
													}
												}
												'b171: {
													v739 = v738;
													v740 = and_r(v703, v739);
													v741 = bic_r(v703, v740);
													v742 = bic_r(v741, v690);
													v743 = any(&v742);
													if v743 {
														'b176: {
															v745 = i253f398ad5bc8997(cx, fp.wrapping_add(39424), v742, a0, a1, a2, v53, a6, v689, v529, v502, a4, a5, v691);
															v746 = bsl_r(v742, v745, v691);
															if a3 {
																v756 = bsl_r(v742, cgt_r(v746, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																v759 = v756;
																break 'b176;
															} else {
																v759 = splat(if a3 { u32::MAX } else { 0 });
																break 'b176;
															}
														}
														v760 = v759;
														v761 = and_r(v742, v760);
														v762 = bsl_r(v761, v746, v692);
														v763 = orr_r(v690, v761);
														(v749, v750, v751) = (v763, v746, v762);
														break 'b171;
													} else {
														(v749, v750, v751) = (v690, v691, v692);
														break 'b171;
													}
												}
												v752 = bic_r(v703, v749);
												v753 = any(&v752);
												if v753 {
													v765 = add_r(v689, splat(1u32 as u32));
													(v688, v689, v690, v691, v692) = (v752, v765, v749, v750, v751);
													continue 'l99;
												} else {
													(v695, v696, v697) = (v749, v750, v751);
													break 'b119;
												}
											} else {
												(v695, v696, v697) = (v690, v691, v692);
												break 'b119;
											}
										} else {
											(v695, v696, v697) = (v690, v691, v692);
											break 'b119;
										}
									}
									v698 = bic_r(v565, v695);
									v699 = any(&v698);
									if v699 {
										v770 = orr_r(v503, ceq_r(v532, R([vdupq_n_u32(0); 2])));
										v771 = and_r(v698, v770);
										v772 = bsl_r(v771, v696, v697);
										v773 = orr_r(v695, v771);
										v774 = bic_r(v698, v773);
										v775 = any(&v774);
										if v775 {
											(v780, v781) = (v774, v502);
											'l143: loop {
												'b158: {
													v782 = any(&v780);
													if v782 {
														v789 = cne_r(v781, splat(4294967295u32 as u32));
														v792 = and_r(v789, cne_r(v781, v495));
														v793 = and_r(v780, v792);
														v794 = any(&v793);
														if v794 {
															'b166: {
																v797 = fla((fp as u64).wrapping_add(14336), 80);
																v798 = (l64(a0)[first(&v793) & 7] as u64);
																v800 = eq64(a0, splat64(v798 as u64));
																v801 = bic_r(v793, v800);
																v802 = any(&v801);
																if v802 {
																	v805 = (fp as u64).wrapping_add(14336);
																	v806 = (fp as u64).wrapping_add(48128);
																	i7cfd740552a3f27f(cx, fp.wrapping_add(39424), v793, a0, v781, v805.wrapping_sub(v806));
																	break 'b166;
																} else {
																	v810 = (fp as u64).wrapping_add(14336);
																	v811 = (fp as u64).wrapping_add(48128);
																	i24fd5690fc2e3f96(cx, fp.wrapping_add(39424), v793, v798, v781, v810.wrapping_sub(v811));
																	break 'b166;
																}
															}
															v816 = ld_u32(((fp as u64).wrapping_add(14336).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v817 = bsl_r(v793, v816, v781);
															v818 = bic_r(v793, v773);
															(v780, v781) = (v818, v817);
															continue 'l143;
														} else {
															break 'b158;
														}
													} else {
														break 'b158;
													}
												}
												'b168: {
													v785 = ceq_r(v781, v495);
													v786 = and_r(v774, v785);
													v787 = any(&v786);
													if v787 {
														v820 = bsl_r(v786, v502, v781);
														(v829, v830, v831, v832, v833, v834) = (v786, v820, splat(v18 as u32), v773, v696, v772);
														'l167: loop {
															'b181: {
																v835 = any(&v829);
																if v835 {
																	v842 = cne_r(v830, v495);
																	v843 = and_r(v829, v842);
																	v844 = any(&v843);
																	if v844 {
																		'b187: {
																			v847 = fla((fp as u64).wrapping_add(14336), 80);
																			v848 = fla((fp as u64).wrapping_add(16896), 80);
																			v849 = (l64(a0)[first(&v843) & 7] as u64);
																			v851 = eq64(a0, splat64(v849 as u64));
																			v852 = bic_r(v843, v851);
																			v853 = any(&v852);
																			if v853 {
																				v856 = (fp as u64).wrapping_add(16896);
																				v857 = (fp as u64).wrapping_add(48128);
																				i7cfd740552a3f27f(cx, fp.wrapping_add(39424), v843, a0, v830, v856.wrapping_sub(v857));
																				break 'b187;
																			} else {
																				v861 = (fp as u64).wrapping_add(16896);
																				v862 = (fp as u64).wrapping_add(48128);
																				i24fd5690fc2e3f96(cx, fp.wrapping_add(39424), v843, v849, v830, v861.wrapping_sub(v862));
																				break 'b187;
																			}
																		}
																		cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(16896), &v843, 80);
																		v868 = ld_u32(((fp as u64).wrapping_add(16896).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v869 = bsl_r(v843, v868, v831);
																		v870 = i19b045b2055f7c62(cx, fp.wrapping_add(39424), v843, v847);
																		(v872, v873, v874, v875, v876) = (v843, 0u32, v832, v833, v834);
																		'l191: loop {
																			'b199: {
																				v877 = any(&v872);
																				if v877 {
																					v886 = clt_r(splat(v873 as u32), v870);
																					v887 = and_r(v872, v886);
																					v888 = any(&v887);
																					if v888 {
																						'b205: {
																							v892 = ne64(v652, splat64(0u64 as u64));
																							v893 = and_r(v887, v892);
																							v894 = any(&v893);
																							if v894 {
																								{ let mut b = bits(&v893); if b != 0 { let a = l64(add64(v652, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																								break 'b205;
																							} else {
																								break 'b205;
																							}
																						}
																						'b211: {
																							v901 = i30e9219355adec9f(cx, fp.wrapping_add(39424), v887, a0, v847, splat(v873 as u32));
																							v902 = ceq_r(v901, splat(4294967295u32 as u32));
																							v904 = orr_r(v902, cge_r(v901, v517));
																							v905 = v904;
																							v906 = bic_r(v887, v905);
																							v907 = any(&v906);
																							if v907 {
																								v909 = i74b3fbd29f66d2c6(cx, fp.wrapping_add(39424), v906, a0, v869, v901);
																								v911 = bsl_r(v906, ceq_r(v909, R([vdupq_n_u32(0); 2])), v904);
																								v914 = v911;
																								break 'b211;
																							} else {
																								v914 = v904;
																								break 'b211;
																							}
																						}
																						'b217: {
																							v915 = v914;
																							v916 = bic_r(v887, v915);
																							v917 = any(&v916);
																							if v917 {
																								v919 = i209cb857711985b2(cx, fp.wrapping_add(39424), v916, a0, a1, a2, v53, v495, v901, v67);
																								v921 = bsl_r(v916, ceq_r(v919, R([vdupq_n_u32(0); 2])), v914);
																								v924 = v921;
																								break 'b217;
																							} else {
																								v924 = v914;
																								break 'b217;
																							}
																						}
																						'b225: {
																							v925 = v924;
																							v926 = bic_r(v887, v925);
																							v927 = any(&v926);
																							if v927 {
																								v929 = i8d1061a09ce7c5d6(cx, fp.wrapping_add(39424), v926, a0, a1, a2, v53, v901, (-1i64 as i32));
																								v931 = bsl_r(v926, ceq_r(v929, R([vdupq_n_u32(0); 2])), v924);
																								v934 = v931;
																								break 'b225;
																							} else {
																								v934 = v924;
																								break 'b225;
																							}
																						}
																						'b233: {
																							v935 = v934;
																							v936 = and_r(v887, v935);
																							v937 = bic_r(v887, v936);
																							v938 = bic_r(v937, v874);
																							v939 = any(&v938);
																							if v939 {
																								'b234: {
																									v941 = i253f398ad5bc8997(cx, fp.wrapping_add(39424), v938, a0, a1, a2, v53, a6, v901, v531, v495, a4, a5, v875);
																									v942 = bsl_r(v938, v941, v875);
																									if a3 {
																										v952 = bsl_r(v938, cgt_r(v942, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																										v955 = v952;
																										break 'b234;
																									} else {
																										v955 = splat(if a3 { u32::MAX } else { 0 });
																										break 'b234;
																									}
																								}
																								v956 = v955;
																								v957 = and_r(v938, v956);
																								v958 = bsl_r(v957, v942, v876);
																								v959 = orr_r(v874, v957);
																								(v945, v946, v947) = (v959, v942, v958);
																								break 'b233;
																							} else {
																								(v945, v946, v947) = (v874, v875, v876);
																								break 'b233;
																							}
																						}
																						v948 = bic_r(v887, v945);
																						v949 = any(&v948);
																						if v949 {
																							v961 = v873.wrapping_add(1u32);
																							(v872, v873, v874, v875, v876) = (v948, v961, v945, v946, v947);
																							continue 'l191;
																						} else {
																							(v879, v880, v881) = (v945, v946, v947);
																							break 'b199;
																						}
																					} else {
																						(v879, v880, v881) = (v874, v875, v876);
																						break 'b199;
																					}
																				} else {
																					(v879, v880, v881) = (v874, v875, v876);
																					break 'b199;
																				}
																			}
																			v882 = bic_r(v843, v879);
																			v883 = bsl_r(v882, v869, v830);
																			(v829, v830, v831, v832, v833, v834) = (v882, v883, v869, v879, v880, v881);
																			continue 'l167;
																		}
																	} else {
																		break 'b181;
																	}
																} else {
																	break 'b181;
																}
															}
															v837 = bic_r(v786, v832);
															v838 = bsl_r(v837, v833, v834);
															v839 = orr_r(v832, v837);
															(v823, v824, v825) = (v839, v833, v838);
															break 'b168;
														}
													} else {
														(v823, v824, v825) = (v773, v696, v772);
														break 'b168;
													}
												}
												v826 = bic_r(v774, v823);
												v827 = any(&v826);
												if v827 {
													(v966, v967, v968, v969, v970) = (v826, 0u32, v823, v824, v825);
													'l182: loop {
														'b190: {
															v971 = any(&v966);
															if v971 {
																v980 = clt_r(splat(v967 as u32), v517);
																v981 = and_r(v966, v980);
																v982 = any(&v981);
																if v982 {
																	'b196: {
																		v986 = ne64(v652, splat64(0u64 as u64));
																		v987 = and_r(v981, v986);
																		v988 = any(&v987);
																		if v988 {
																			{ let mut b = bits(&v987); if b != 0 { let a = l64(add64(v652, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																			break 'b196;
																		} else {
																			break 'b196;
																		}
																	}
																	'b204: {
																		v995 = i74b3fbd29f66d2c6(cx, fp.wrapping_add(39424), v981, a0, v495, splat(v967 as u32));
																		v996 = ceq_r(v995, R([vdupq_n_u32(0); 2]));
																		v997 = v996;
																		v998 = bic_r(v981, v997);
																		v999 = any(&v998);
																		if v999 {
																			v1001 = i74b3fbd29f66d2c6(cx, fp.wrapping_add(39424), v998, a0, v502, splat(v967 as u32));
																			v1002 = bsl_r(v998, v1001, v996);
																			v1005 = v1002;
																			break 'b204;
																		} else {
																			v1005 = v996;
																			break 'b204;
																		}
																	}
																	'b210: {
																		v1006 = v1005;
																		v1007 = bic_r(v981, v1006);
																		v1008 = any(&v1007);
																		if v1008 {
																			v1010 = i209cb857711985b2(cx, fp.wrapping_add(39424), v1007, a0, a1, a2, v53, v495, splat(v967 as u32), v67);
																			v1012 = bsl_r(v1007, ceq_r(v1010, R([vdupq_n_u32(0); 2])), v1005);
																			v1015 = v1012;
																			break 'b210;
																		} else {
																			v1015 = v1005;
																			break 'b210;
																		}
																	}
																	'b216: {
																		v1016 = v1015;
																		v1017 = bic_r(v981, v1016);
																		v1018 = any(&v1017);
																		if v1018 {
																			v1020 = i8d1061a09ce7c5d6(cx, fp.wrapping_add(39424), v1017, a0, a1, a2, v53, splat(v967 as u32), (-1i64 as i32));
																			v1022 = bsl_r(v1017, ceq_r(v1020, R([vdupq_n_u32(0); 2])), v1015);
																			v1025 = v1022;
																			break 'b216;
																		} else {
																			v1025 = v1015;
																			break 'b216;
																		}
																	}
																	'b224: {
																		v1026 = v1025;
																		v1027 = and_r(v981, v1026);
																		v1028 = bic_r(v981, v1027);
																		v1029 = bic_r(v1028, v968);
																		v1030 = any(&v1029);
																		if v1030 {
																			'b226: {
																				v1032 = i253f398ad5bc8997(cx, fp.wrapping_add(39424), v1029, a0, a1, a2, v53, a6, splat(v967 as u32), v531, v495, a4, a5, v969);
																				v1033 = bsl_r(v1029, v1032, v969);
																				if a3 {
																					v1043 = bsl_r(v1029, cgt_r(v1033, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																					v1046 = v1043;
																					break 'b226;
																				} else {
																					v1046 = splat(if a3 { u32::MAX } else { 0 });
																					break 'b226;
																				}
																			}
																			v1047 = v1046;
																			v1048 = and_r(v1029, v1047);
																			v1049 = bsl_r(v1048, v1033, v970);
																			v1050 = orr_r(v968, v1048);
																			(v1036, v1037, v1038) = (v1050, v1033, v1049);
																			break 'b224;
																		} else {
																			(v1036, v1037, v1038) = (v968, v969, v970);
																			break 'b224;
																		}
																	}
																	v1039 = bic_r(v981, v1036);
																	v1040 = any(&v1039);
																	if v1040 {
																		v1052 = v967.wrapping_add(1u32);
																		(v966, v967, v968, v969, v970) = (v1039, v1052, v1036, v1037, v1038);
																		continue 'l182;
																	} else {
																		(v973, v974, v975) = (v1036, v1037, v1038);
																		break 'b190;
																	}
																} else {
																	(v973, v974, v975) = (v968, v969, v970);
																	break 'b190;
																}
															} else {
																(v973, v974, v975) = (v968, v969, v970);
																break 'b190;
															}
														}
														v976 = bic_r(v826, v973);
														v977 = bsl_r(v976, v974, v975);
														v57 = v977;
														break 'b5;
													}
												} else {
													v57 = v825;
													break 'b5;
												}
											}
										} else {
											v57 = v772;
											break 'b5;
										}
									} else {
										v57 = v697;
										break 'b5;
									}
								}
							} else {
								v57 = v564;
								break 'b5;
							}
						} else {
							v57 = v482;
							break 'b5;
						}
					} else {
						v57 = v386;
						break 'b5;
					}
				} else {
					v57 = v116;
					break 'b5;
				}
			} else {
				v57 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v55 = iddce23a347a7147b(cx, fp.wrapping_add(0), v3, v34, a1, a2, a3, v38, a5, a6);
			v57 = v55;
			break 'b5;
		}
	}
	return v57;
}

/// `wv_xoutputs`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7e2bd6139efe4ba2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: u32, a5: u64, a6: R<2>) -> R<2> {
	let mut v5: R<2>;
	let mut v14: R<2>;
	let mut v18: u32;
	let mut v31: u64;
	let mut v33: u64;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v66: R<4>;
	let mut v225: u64;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v160: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v200: bool;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	'b3: {
		v5 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v18 = 0u32;
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v36 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v5, a3), 1);
		v37 = fla((fp as u64).wrapping_add(11520), 4);
		{ let p = ((fp as u64).wrapping_add(11520)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v5.0[r], v.0[r], o)); } }
		v39 = (a4 == 3u32);
		if v39 {
			v41 = ceq_r(v36, splat(10u32 as u32));
			v44 = v41;
			break 'b3;
		} else {
			v44 = splat(if v39 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = and_r(v5, v45);
		v47 = any(&v46);
		if v47 {
			v49 = ib9c27ea18528ee0a(cx, fp.wrapping_add(12800), v46, a0, a1, a3, a5, a6);
			(v52, v53) = (v46, v49);
			break 'b6;
		} else {
			(v52, v53) = (v14, splat(v18 as u32));
			break 'b6;
		}
	}
	'b11: {
		v54 = bic_r(v5, v52);
		v55 = any(&v54);
		if v55 {
			'b12: {
				v57 = ceq_r(v36, splat(2u32 as u32));
				v58 = v57;
				v59 = and_r(v54, v58);
				v60 = bic_r(v54, v58);
				v61 = any(&v59);
				if v61 {
					v66 = fla((fp as u64).wrapping_add(11264), 4);
					v225 = (fp as u64).wrapping_add(11264);
					v67 = i45ae8ed7a3c6ddc4(cx, fp.wrapping_add(12800), v59, splat64(a0 as u64), a1, a3, v225, v37);
					v70 = v67;
					break 'b12;
				} else {
					v70 = splat(v18 as u32);
					break 'b12;
				}
			}
			'b15: {
				v71 = bsl_r(v60, splat(4294967295u32 as u32), v70);
				v73 = cne_r(v71, splat(4294967295u32 as u32));
				v74 = and_r(v54, v73);
				v75 = any(&v74);
				if v75 {
					v77 = icf189180fd5feb11(cx, fp.wrapping_add(12800), v74, a0, a1, a3, v71, a5, a6);
					v78 = bsl_r(v74, v77, v53);
					v79 = orr_r(v52, v74);
					(v82, v83) = (v79, v78);
					break 'b15;
				} else {
					(v82, v83) = (v52, v53);
					break 'b15;
				}
			}
			v84 = bic_r(v54, v82);
			v85 = any(&v84);
			if v85 {
				'b20: {
					v89 = orr_r(ceq_r(v36, splat(1u32 as u32)), v57);
					v90 = and_r(v84, v89);
					v91 = any(&v90);
					if v91 {
						v94 = i1e830da3377cde13(cx, fp.wrapping_add(12800), v90, a0, a1, a3, false, a5, a6);
						v95 = bsl_r(v90, v94, v83);
						v96 = orr_r(v82, v90);
						(v99, v100) = (v96, v95);
						break 'b20;
					} else {
						(v99, v100) = (v82, v83);
						break 'b20;
					}
				}
				v101 = bic_r(v84, v99);
				v102 = any(&v101);
				if v102 {
					'b25: {
						v105 = ceq_r(v36, splat(7u32 as u32));
						v106 = and_r(v101, v105);
						v107 = bic_r(v101, v105);
						v108 = any(&v106);
						if v108 {
							v111 = fla((fp as u64).wrapping_add(11264), 4);
							v112 = i0be87a82f9c2f954(cx, fp.wrapping_add(12800), v106, a0, a1, a2, a3);
							v113 = v112;
							v114 = bic_r(v106, v113);
							{ let v = bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v106, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							break 'b25;
						} else {
							break 'b25;
						}
					}
					'b30: {
						v119 = any(&v107);
						if v119 {
							'b31: {
								v121 = ceq_r(v36, splat(4u32 as u32));
								v122 = v121;
								v123 = and_r(v107, v122);
								v124 = any(&v123);
								if v124 {
									v136 = add_r(a3, splat(12u32 as u32));
									v139 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v123, v136), 1);
									v143 = bsl_r(v123, ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v139.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32)), v121);
									v146 = v143;
									break 'b31;
								} else {
									v146 = v121;
									break 'b31;
								}
							}
							'b39: {
								v147 = v146;
								v148 = and_r(v107, v147);
								v149 = bic_r(v107, v147);
								v150 = any(&v148);
								if v150 {
									'b40: {
										v152 = fla((fp as u64).wrapping_add(11264), 4);
										v153 = ib0b2f78ac459fb93(cx, fp.wrapping_add(12800), v148, a0, a1, a3, 0u32);
										v154 = ceq_r(v153, R([vdupq_n_u32(0); 2]));
										v155 = v154;
										v156 = and_r(v148, v155);
										v157 = any(&v156);
										if v157 {
											v162 = ib0b2f78ac459fb93(cx, fp.wrapping_add(12800), v156, a0, a1, a3, 1u32);
											v164 = bsl_r(v156, ceq_r(v162, R([vdupq_n_u32(0); 2])), v154);
											v167 = v164;
											break 'b40;
										} else {
											v167 = v154;
											break 'b40;
										}
									}
									v168 = v167;
									v169 = bic_r(v148, v168);
									{ let v = bsl_r(v169, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v148, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									break 'b39;
								} else {
									break 'b39;
								}
							}
							v160 = any(&v149);
							if v160 {
								'b45: {
									v175 = orr_r(ceq_r(v36, splat(3u32 as u32)), v121);
									v176 = and_r(v149, v175);
									v177 = bic_r(v149, v175);
									v178 = any(&v176);
									if v178 {
										v181 = fla((fp as u64).wrapping_add(11264), 4);
										v182 = i904f597b07447941(cx, fp.wrapping_add(12800), v176, a0, a1, a3, true, 0u64, 0u32);
										v183 = cgt_r(v182, splat(0u32 as u32));
										v184 = add_r(a3, splat(12u32 as u32));
										v187 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v176, v184), 1);
										v191 = and_r(cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v187.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
										v194 = cne_r(and_r(v183, splat(1)), v191);
										v195 = bic_r(v176, v194);
										{ let v = bsl_r(v195, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v176, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										break 'b45;
									} else {
										break 'b45;
									}
								}
								v200 = any(&v177);
								if v200 {
									v202 = fla((fp as u64).wrapping_add(11264), 4);
									v203 = add_r(a3, splat(12u32 as u32));
									v206 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v177, v203), 1);
									v207 = and_r(v206, splat(255u32 as u32));
									v209 = i5b495d46a1ab6206(cx, fp.wrapping_add(12800), v177, a0, a1, add_r(a3, splat(32u32 as u32)));
									v211 = i5b495d46a1ab6206(cx, fp.wrapping_add(12800), v177, a0, a1, add_r(a3, splat(48u32 as u32)));
									v212 = i4292231496b0f4cf(cx, fp.wrapping_add(12800), v177, v207, v209, v211);
									v213 = v212;
									v214 = bic_r(v177, v213);
									{ let v = bsl_r(v214, splat(0u32 as u32), splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v177, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									break 'b30;
								} else {
									break 'b30;
								}
							} else {
								break 'b30;
							}
						} else {
							break 'b30;
						}
					}
					'b36: {
						v127 = fla((fp as u64).wrapping_add(11264), 4);
						v128 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v129 = ceq_r(v128, splat(1u32 as u32));
						v132 = and_r(v129, splat(if ((a5 != 0u64)) { u32::MAX } else { 0 }));
						v133 = and_r(v101, v132);
						v134 = any(&v133);
						if v134 {
							i1a6d6c11aec563ac(cx, fp.wrapping_add(12800), v133, v33, a1, a5, a6, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
							break 'b36;
						} else {
							break 'b36;
						}
					}
					v222 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v223 = bsl_r(v101, v222, v100);
					v64 = v223;
					break 'b11;
				} else {
					v64 = v100;
					break 'b11;
				}
			} else {
				v64 = v83;
				break 'b11;
			}
		} else {
			v64 = v53;
			break 'b11;
		}
	}
	return v64;
}

