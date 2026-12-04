//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_retract_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib72fd280115b3614(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v10: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: u64;
	let mut v38: u32;
	let mut v43: u32;
	let mut v45: R<1>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: u32;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: u32;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v158: u32;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v180: u32;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: u32;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	'b5: {
		v10 = k;
		v26 = (l64(a0)[first(&v10)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v10, v28);
		v30 = (l64(a3)[first(&v10)] as u64);
		v32 = eq64(a3, splat64(v30 as u64));
		v33 = bic_r(v10, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = a2.wrapping_add(20u64);
				v38 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v38.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v48 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v49 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v48 as u32));
					v51 = lda_u32(add64(v49, splat64(320u64 as u64)), v10);
					v52 = add_r(splat(320u32 as u32), v51);
					v54 = lda_u32(add64(v49, splat64(616u64 as u64)), v10);
					v56 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v52, v54).0[r], vdupq_n_s32(-2))));
					v59 = v56;
					break 'b6;
				} else {
					v59 = splat(0u32 as u32);
					break 'b6;
				}
			}
			'b9: {
				v61 = cgt_r(v59, splat(0u32 as u32));
				v62 = and_r(v10, v61);
				v63 = bsl_r(v62, v59, splat(0u32 as u32));
				v64 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v64.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v70 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v71 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v70 as u32));
					v73 = lda_u32(add64(v71, splat64(320u64 as u64)), v10);
					v74 = add_r(splat(320u32 as u32), v73);
					v76 = lda_u32(add64(v71, splat64(616u64 as u64)), v10);
					v78 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v74, v76).0[r], vdupq_n_s32(-2))));
					v81 = v78;
					break 'b9;
				} else {
					v81 = splat(0u32 as u32);
					break 'b9;
				}
			}
			'b12: {
				v83 = cgt_r(v81, v63);
				v84 = and_r(v10, v83);
				v85 = bsl_r(v84, v81, v63);
				v86 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v86.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v92 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v93 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v92 as u32));
					v95 = lda_u32(add64(v93, splat64(320u64 as u64)), v10);
					v96 = add_r(splat(320u32 as u32), v95);
					v98 = lda_u32(add64(v93, splat64(616u64 as u64)), v10);
					v100 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v96, v98).0[r], vdupq_n_s32(-2))));
					v103 = v100;
					break 'b12;
				} else {
					v103 = splat(0u32 as u32);
					break 'b12;
				}
			}
			'b15: {
				v105 = cgt_r(v103, v85);
				v106 = and_r(v10, v105);
				v107 = bsl_r(v106, v103, v85);
				v108 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v108.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v114 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v115 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v114 as u32));
					v117 = lda_u32(add64(v115, splat64(320u64 as u64)), v10);
					v118 = add_r(splat(320u32 as u32), v117);
					v120 = lda_u32(add64(v115, splat64(616u64 as u64)), v10);
					v122 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v118, v120).0[r], vdupq_n_s32(-2))));
					v125 = v122;
					break 'b15;
				} else {
					v125 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b18: {
				v127 = cgt_r(v125, v107);
				v128 = and_r(v10, v127);
				v129 = bsl_r(v128, v125, v107);
				v130 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v130.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v136 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v137 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v136 as u32));
					v139 = lda_u32(add64(v137, splat64(320u64 as u64)), v10);
					v140 = add_r(splat(320u32 as u32), v139);
					v142 = lda_u32(add64(v137, splat64(616u64 as u64)), v10);
					v144 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v140, v142).0[r], vdupq_n_s32(-2))));
					v147 = v144;
					break 'b18;
				} else {
					v147 = splat(0u32 as u32);
					break 'b18;
				}
			}
			'b21: {
				v149 = cgt_r(v147, v129);
				v150 = and_r(v10, v149);
				v151 = bsl_r(v150, v147, v129);
				v152 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v152.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v158 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v159 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v158 as u32));
					v161 = lda_u32(add64(v159, splat64(320u64 as u64)), v10);
					v162 = add_r(splat(320u32 as u32), v161);
					v164 = lda_u32(add64(v159, splat64(616u64 as u64)), v10);
					v166 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v162, v164).0[r], vdupq_n_s32(-2))));
					v169 = v166;
					break 'b21;
				} else {
					v169 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				v171 = cgt_r(v169, v151);
				v172 = and_r(v10, v171);
				v173 = bsl_r(v172, v169, v151);
				v174 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v174.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v180 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v181 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v180 as u32));
					v183 = lda_u32(add64(v181, splat64(320u64 as u64)), v10);
					v184 = add_r(splat(320u32 as u32), v183);
					v186 = lda_u32(add64(v181, splat64(616u64 as u64)), v10);
					v188 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v184, v186).0[r], vdupq_n_s32(-2))));
					v191 = v188;
					break 'b24;
				} else {
					v191 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				v193 = cgt_r(v191, v173);
				v194 = and_r(v10, v193);
				v195 = bsl_r(v194, v191, v173);
				v196 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v196.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v202 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v203 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v202 as u32));
					v205 = lda_u32(add64(v203, splat64(320u64 as u64)), v10);
					v206 = add_r(splat(320u32 as u32), v205);
					v208 = lda_u32(add64(v203, splat64(616u64 as u64)), v10);
					v210 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v206, v208).0[r], vdupq_n_s32(-2))));
					v213 = v210;
					break 'b27;
				} else {
					v213 = splat(0u32 as u32);
					break 'b27;
				}
			}
			v215 = cgt_r(v213, v195);
			v216 = and_r(v10, v215);
			v217 = bsl_r(v216, v213, v195);
			v45 = v217;
			break 'b5;
		} else {
			v43 = i34917731a81d1bdd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, v26, a1, a2, v30, a4, a5);
			v45 = splat(v43 as u32);
			break 'b5;
		}
	}
	return v45;
}

/// `merge_passes_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib74fd71194b56e79(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
		v13 = fla(cx.fp as u64 + 45056, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
			break 'b3;
		} else {
			i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v37);
		v39 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
		v40 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v41 = add64(v39, splat64(12u64 as u64));
		v42 = lda_u32(v41, v3);
		v44 = cge_r(v42, v40);
		v45 = and_r(v3, v44);
		v46 = bic_r(v3, v45);
		v47 = any(&v46);
		if v47 {
			v49 = mul_r(splat(16u32 as u32), v42);
			sta_u32(v41, v46, v49);
			v51 = add64(v39, splat64(16u64 as u64));
			v52 = lda_u32(v51, v46);
			sta_u32(v51, v46, eor_r(v52, splat(1u32 as u32)));
			v56 = bsl_r(v46, clt_r(v49, v40), splat(if false { u32::MAX } else { 0 }));
			v59 = v56;
			break 'b6;
		} else {
			v59 = splat(if false { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	return v59;
}

/// `wv_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib795225bbc4c4452(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v14 = ceq_r(a1, splat(2u32 as u32));
		v15 = and_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = i707e2f7b116201c0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v15, a0, a2, a3);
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
					v37 = (((a0.wrapping_add(32u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v39 = clt_r(v34, splat(v37 as u32));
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

/// `state_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7a3d9e88b6ed40a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = ib3a3ad45f879f80f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 18432), &v0, 80);
	v10 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, a3);
	return v10;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7a6d2737873d915(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v41: u64;
	let mut v47: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	'b3: {
		v0 = k;
		v13 = 8u32.wrapping_mul(a3);
		v19 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v21 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v19 as u32)));
		v27 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v33 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v35 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v33 as u32)));
		v41 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v47 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v53 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v55 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v53 as u32)));
		v56 = fla(cx.fp as u64 + 6400, 168);
		v58 = splat(if ((v21 == v21)) { u32::MAX } else { 0 });
		v59 = bic_r(v0, v58);
		v61 = splat(if ((v35 == v35)) { u32::MAX } else { 0 });
		v62 = bic_r(v0, v61);
		v63 = orr_r(v59, v62);
		v65 = splat(if ((v55 == v55)) { u32::MAX } else { 0 });
		v66 = bic_r(v0, v65);
		v67 = orr_r(v63, v66);
		v68 = any(&v67);
		if v68 {
			i6bdfb9320d63db4e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, splat64(v21 as u64), splat64(v27 as u64), splat64(v35 as u64), splat64(v41 as u64), splat64(v47 as u64), splat64(v55 as u64), splat64(a2 as u64));
			v71 = fla(cx.fp as u64 + 24576, 168);
			cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 24576), &v0, 168);
			break 'b3;
		} else {
			i5e1883d36c60c08b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v21, v27, v35, v41, v47, v55, a2);
			v75 = fla(cx.fp as u64 + 24576, 168);
			cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 24576), &v0, 168);
			break 'b3;
		}
	}
	v78 = fla(cx.fp as u64 + 11776, 168);
	cpyb((cx.fp as u64 + 11776), (cx.fp as u64 + 6400), &v0, 168);
	return ;
}

/// `item_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7f8c8bad6f92f90(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v27: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v29: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v30: R<2>;
	let mut v45: R<1>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u64(add64(a0, splat64(184u64 as u64)), v2);
			v18 = lda_u32(add64(v16, splat64(0u64 as u64)), v2);
			(v24, v25, v26) = (v2, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v27 = any(&v24);
					if v27 {
						v33 = clt_r(v25, v18);
						v34 = and_r(v24, v33);
						v35 = any(&v34);
						if v35 {
							v38 = id4f5cbf748b75740(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v34, a0, a1, v25);
							v40 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v34, 0u64, 0u32, v26, v38);
							v41 = bsl_w(v34, v40, v26);
							if v35 {
								v45 = bsl_r(v34, add_r(v25, splat(1u32 as u32)), v25);
								(v24, v25, v26) = (v34, v45, v41);
								continue 'l3;
							} else {
								v29 = v41;
								break 'b9;
							}
						} else {
							v29 = v26;
							break 'b9;
						}
					} else {
						v29 = v26;
						break 'b9;
					}
				}
				v30 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, 0u64, 0u32, v29, 24301u64);
				v22 = v30;
				break 'b4;
			}
		} else {
			v20 = ie97a1e965f7df451(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `house_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8096eec25de353f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v38: u32;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v84: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	v8 = k;
	v38 = 0u32;
	v49 = (l64(a3)[first(&v8)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v8, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 37376);
		{ let f = [(v58 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v8, v63);
		v65 = bic_r(v8, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words1(v61)[first(&v65)] as u32);
				v71 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(16u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v65);
				v104 = cge_r(v97, v103);
				v105 = v104;
				v106 = bic_r(v65, v105);
				v107 = any(&v106);
				if v107 {
					v111 = lda_u32(add64(v94, splat64(360u64 as u64)), v106);
					v112 = cne_r(v111, splat(0u32 as u32));
					v113 = v112;
					v114 = bic_r(v106, v113);
					v116 = lda_u32(add64(v94, splat64(364u64 as u64)), v114);
					v119 = bsl_r(v106, orr_r(v112, cne_r(v116, splat(0u32 as u32))), v104);
					v122 = v119;
					break 'b7;
				} else {
					v122 = v104;
					break 'b7;
				}
			}
			v123 = v122;
			v124 = and_r(v65, v123);
			v125 = orr_r(v64, v124);
			v126 = bic_r(v65, v125);
			v127 = any(&v126);
			if v127 {
				'b12: {
					v130 = lda_u32(add64(v84, splat64(148u64 as u64)), v126);
					v134 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v135 = and_r(v126, v134);
					v136 = bic_r(v126, v134);
					v137 = any(&v135);
					if v137 {
						v141 = lda_u32(add64(v78, splat64(8u64 as u64)), v135);
						v142 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v55, v141);
						v144 = lda_u32(add64(v142, splat64(320u64 as u64)), v135);
						v145 = add_r(splat(320u32 as u32), v144);
						v147 = lda_u32(add64(v142, splat64(616u64 as u64)), v135);
						v149 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v145, v147).0[r], vdupq_n_s32(-2))));
						v152 = v149;
						break 'b12;
					} else {
						v152 = splat(v38 as u32);
						break 'b12;
					}
				}
				v155 = clt_r(v97, bsl_r(v136, splat(0u32 as u32), v152));
				v156 = and_r(v126, v155);
				v157 = any(&v156);
				if v157 {
					v159 = add64(v78, splat64(8u64 as u64));
					v160 = lda_u32(v159, v156);
					v161 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v160);
					v162 = lda_u32(v159, v156);
					v163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v162);
					v165 = lda_u32(add64(v163, splat64(616u64 as u64)), v156);
					sta_u32(add64(v161, cat_w(add_r(v165, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 1]))), v156, splat(0u32 as u32));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i243dfeeb10677ba9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_rowsout_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8309295cbdee099(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v110: R<1>;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<2>;
	let mut v137: R<2>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<2>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v189: R<2>;
	let mut v193: u64;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v204: u64;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<2>;
	let mut v221: u64;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v244: R<2>;
	let mut v248: u64;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v270: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v273: R<2>;
	let mut v274: u64;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v286: R<2>;
	let mut v290: u64;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64 + 7936);
	v55 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64 + 105984);
	{ let f = [(v57 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v55 as u64) as *mut u8, 176); }
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v54 as u64) as *mut u8, 176); }
	v60 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(16u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v6, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v6, v99);
		v101 = bic_r(v6, v100);
		v102 = any(&v101);
		if v102 {
			'b13: {
				v113 = fla(cx.fp as u64 + 19968, 208);
				v114 = fla(cx.fp as u64 + 26624, 208);
				i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v68, v71, false);
				v116 = fla(cx.fp as u64 + 108544, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 108544), &v101, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v101, 208);
				v119 = fla(cx.fp as u64 + 33280, 64);
				v120 = v68.wrapping_add(4u64);
				v121 = (((v120 as u64)) as *const u32).read_unaligned();
				v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v121);
				v123 = fla(cx.fp as u64 + 20172, 208);
				v124 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v125 = fla(cx.fp as u64 + 35328, 64);
				v127 = splat(if ((v122 == v122)) { u32::MAX } else { 0 });
				v128 = bic_r(v101, v127);
				v129 = any(&v128);
				if v129 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, splat64(v122 as u64), v124);
					v133 = fla(cx.fp as u64 + 92160, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 92160), &v101, 64);
					break 'b13;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v122, v124);
					v137 = fla(cx.fp as u64 + 92160, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 92160), &v101, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v101, 64);
				v141 = (((v120 as u64)) as *const u32).read_unaligned();
				v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v141);
				v143 = fla(cx.fp as u64 + 37632, 104);
				v145 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v145);
				v147 = fla(cx.fp as u64 + 89088, 64);
				cpyb((cx.fp as u64 + 89088), (cx.fp as u64 + 33280), &v101, 64);
				v149 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
				v151 = lda_u32(add64(v149, splat64(4u64 as u64)), v101);
				v152 = fla(cx.fp as u64 + 40960, 104);
				v154 = splat(if ((v146 == v146)) { u32::MAX } else { 0 });
				v155 = bic_r(v101, v154);
				v156 = (l64(v113)[first(&v101)] as u64);
				v158 = eq64(v113, splat64(v156 as u64));
				v159 = bic_r(v101, v158);
				v160 = orr_r(v155, v159);
				v161 = any(&v160);
				if v161 {
					ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, splat64(v146 as u64), v113, v151);
					v164 = fla(cx.fp as u64 + 114688, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 114688), &v101, 104);
					break 'b16;
				} else {
					i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v146, v156, v151);
					v168 = fla(cx.fp as u64 + 114688, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 114688), &v101, 104);
					break 'b16;
				}
			}
			'b19: {
				cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v101, 104);
				cpyb((cx.fp as u64 + 89088), (cx.fp as u64 + 33280), &v101, 64);
				v173 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
				v175 = lda_u32(add64(v173, splat64(0u64 as u64)), v101);
				v177 = clt_r(v82, v175);
				v178 = and_r(v101, v177);
				v179 = any(&v178);
				if v179 {
					i38eb1883d4adea67(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v178, v113, v119, v82);
					i8fece59721db7832(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v178, v113, v119, v82);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v185 = fla(cx.fp as u64 + 44288, 216);
				v186 = any(&v159);
				if v186 {
					i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v113);
					v189 = fla(cx.fp as u64 + 104448, 216);
					cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 104448), &v101, 216);
					break 'b22;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v156);
					v193 = (cx.fp as u64 + 104448);
					cpy(at((cx.fp as u64 + 44288), iota(0), 216), [(v193 as u64); 16], &v101, 216);
					break 'b22;
				}
			}
			'b25: {
				v196 = ld_u32(((cx.fp as u64 + 44288)) as *const u8, iota(0), 216);
				v197 = fla(cx.fp as u64 + 51200, 216);
				if v186 {
					i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v113);
					v200 = fla(cx.fp as u64 + 104448, 216);
					cpyb((cx.fp as u64 + 51200), (cx.fp as u64 + 104448), &v101, 216);
					break 'b25;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v156);
					v204 = (cx.fp as u64 + 104448);
					cpy(at((cx.fp as u64 + 51200), iota(0), 216), [(v204 as u64); 16], &v101, 216);
					break 'b25;
				}
			}
			'b30: {
				v208 = ld_u32(((cx.fp as u64 + 51200).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v209 = add_r(v196, v208);
				cpyb((cx.fp as u64 + 89088), (cx.fp as u64 + 33280), &v101, 64);
				v211 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
				v213 = lda_u32(add64(v211, splat64(4u64 as u64)), v101);
				v216 = clt_r(v82, mul_r(v209, v213));
				v217 = and_r(v101, v216);
				v218 = any(&v217);
				if v218 {
					'b31: {
						v220 = fla(cx.fp as u64 + 58112, 472);
						v221 = (l64(v113)[first(&v217)] as u64);
						v223 = eq64(v113, splat64(v221 as u64));
						v224 = bic_r(v217, v223);
						v226 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
						v227 = bic_r(v217, v226);
						v228 = orr_r(v224, v227);
						v229 = any(&v228);
						if v229 {
							i13561de56cdddcbe(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v217, v113, splat64(v142 as u64));
							v244 = fla(cx.fp as u64 + 125952, 472);
							cpyb((cx.fp as u64 + 58112), (cx.fp as u64 + 125952), &v217, 472);
							break 'b31;
						} else {
							ie83039d828d11e2a(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v217, v221, v142);
							v248 = (cx.fp as u64 + 125952);
							cpy(at((cx.fp as u64 + 58112), iota(0), 472), [(v248 as u64); 16], &v217, 472);
							break 'b31;
						}
					}
					ibf493e0d977955f9(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v217, splat64(v142 as u64), v143, v220, v82);
					break 'b30;
				} else {
					break 'b30;
				}
			}
			v232 = fla(cx.fp as u64 + 20152, 208);
			v233 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 208);
			v234 = i03152cf326a982eb(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v233);
			cpyb((cx.fp as u64 + 89088), (cx.fp as u64 + 33280), &v101, 64);
			v236 = ld_u64(((cx.fp as u64 + 89088)) as *const u8, iota(0), 64);
			v238 = lda_u32(add64(v236, splat64(4u64 as u64)), v101);
			v241 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v238, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v253, v254) = (v101, splat(1u32 as u32));
			'l32: loop {
				'b37: {
					v255 = any(&v253);
					if v255 {
						v264 = clt_r(v254, v241);
						v265 = and_r(v253, v264);
						v266 = any(&v265);
						if v266 {
							v270 = bsl_r(v265, mul_r(v254, splat(2u32 as u32)), v254);
							(v253, v254) = (v265, v270);
							continue 'l32;
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				v259 = clt_r(v82, mul_r(v234, v254));
				v260 = and_r(v101, v259);
				v261 = any(&v260);
				if v261 {
					'b42: {
						v273 = fla(cx.fp as u64 + 73216, 472);
						v274 = (l64(v113)[first(&v260)] as u64);
						v276 = eq64(v113, splat64(v274 as u64));
						v277 = bic_r(v260, v276);
						v279 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
						v280 = bic_r(v260, v279);
						v281 = orr_r(v277, v280);
						v282 = any(&v281);
						if v282 {
							i13561de56cdddcbe(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v260, v113, splat64(v142 as u64));
							v286 = fla(cx.fp as u64 + 125952, 472);
							cpyb((cx.fp as u64 + 73216), (cx.fp as u64 + 125952), &v260, 472);
							break 'b42;
						} else {
							ie83039d828d11e2a(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v260, v274, v142);
							v290 = (cx.fp as u64 + 125952);
							cpy(at((cx.fp as u64 + 73216), iota(0), 472), [(v290 as u64); 16], &v260, 472);
							break 'b42;
						}
					}
					id74848c6f3d0447d(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v260, v113, splat64(v142 as u64), v273, v82);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

/// `semi_change_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8354e89d2936221(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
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
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
		i67e4f029bb15c4b4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8595db465a092c5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v23: R<1>;
	let mut v28: R<2>;
	let mut v26: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	'b5: {
		v3 = k;
		v12 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v13 = id51bdd7ac8ed395a(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 1]));
		v16 = and_r(v3, v15);
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				if ((v12 == 4294967295u32)) {
					v28 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v26 = i82ebf66fbd34da23(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v17, a3, a4, v12);
					v28 = v26;
					break 'b6;
				}
			}
			(v30, v31, v32, v33) = (v17, a1, splat(if false { u32::MAX } else { 0 }), v16);
			'l7: loop {
				'b12: {
					v34 = any(&v30);
					if v34 {
						v40 = cne_r(v31, a2);
						v41 = and_r(v30, v40);
						v42 = any(&v41);
						if v42 {
							v45 = fla(cx.fp as u64 + 9472, 80);
							v46 = fla(cx.fp as u64 + 12032, 80);
							i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v41, a0, v31);
							v48 = fla(cx.fp as u64 + 24064, 80);
							cpyb((cx.fp as u64 + 12032), (cx.fp as u64 + 24064), &v41, 80);
							cpyb((cx.fp as u64 + 9472), (cx.fp as u64 + 12032), &v41, 80);
							v51 = ie444a3e06210c729(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v41, v45, splat64(a3 as u64), v28, a4);
							v52 = v51;
							v53 = and_r(v41, v52);
							v54 = bsl_r(v53, splat(if false { u32::MAX } else { 0 }), v32);
							v55 = orr_r(v33, v53);
							v56 = bic_r(v41, v55);
							v57 = fla(cx.fp as u64 + 9524, 80);
							v58 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 80);
							v59 = bsl_r(v56, v58, v31);
							(v30, v31, v32, v33) = (v56, v59, v54, v55);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v36 = bic_r(v17, v33);
				v37 = bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v32);
				v23 = v37;
				break 'b5;
			}
		} else {
			v23 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v23;
}

/// `chains_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib85b7b6ec7992587(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
	let mut v42: bool;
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
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: u32;
	let mut v148: u32;
	v6 = k;
	v35 = 0u32;
	v42 = false;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7680);
	v49 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(v65, v68, splat(0u32 as u32));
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
					(v76, v77, v78) = (0u32, splat(if v42 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v84 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v118 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, v118, v77);
								v121 = bsl_r(v57, ceq_r(v119, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								(v106, v107) = (v121, v119);
								break 'b18;
							} else {
								(v106, v107) = (splat(if v92 { u32::MAX } else { 0 }), v77);
								break 'b18;
							}
						}
						'b22: {
							v108 = v106;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v126 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v57, v108);
							if v110 {
								v136 = a2.wrapping_add(((v76.wrapping_mul(v47) as u64)));
								v137 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 16], &v109, 176);
								v139 = i4b0d18586a6da961(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v137, splat64(v136 as u64));
								v140 = bsl_r(v109, v139, v78);
								v143 = v140;
								break 'b25;
							} else {
								v143 = v78;
								break 'b25;
							}
						}
						v144 = bsl_r(v132, splat(0u32 as u32), v143);
						v145 = (words1(v144)[first(&v57)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v85, a3, v145);
						if v58 {
							v148 = v76.wrapping_add(1u32);
							if v58 {
								if ((v148 < v45)) {
									(v76, v77, v78) = (v148, v107, v144);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_stats`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib88e1fc176afb52f(cx: Cx) {
	let mut v9: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v55: i64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v67: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v104: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v108: u32;
	let mut v112: u64;
	let mut v115: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: u64;
	let mut v134: u32;
	let mut v135: bool;
	let mut v149: R<1>;
	let mut v146: u32;
	let mut v147: bool;
	let mut v140: u32;
	let mut v141: bool;
	let mut v150: bool;
	let mut v158: R<1>;
	let mut v154: u32;
	let mut v156: R<1>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v166: u32;
	let mut v160: i32;
	let mut v162: R<1>;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v197: u32;
	let mut v198: u64;
	let mut v199: R<2>;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: u64;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v236: R<2>;
	let mut v240: u64;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: i64;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: u32;
	let mut v381: R<2>;
	let mut v382: u32;
	let mut v383: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v350: R<2>;
	let mut v384: R<1>;
	let mut v385: u32;
	let mut v386: R<1>;
	let mut v389: R<1>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v400: R<2>;
	let mut v401: u32;
	let mut v351: bool;
	let mut v405: bool;
	let mut v354: R<1>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v412: R<2>;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v475: R<2>;
	let mut v476: u32;
	let mut v477: R<2>;
	let mut v416: R<1>;
	let mut v419: R<2>;
	let mut v422: R<1>;
	let mut v425: R<2>;
	let mut v378: R<1>;
	let mut v478: R<1>;
	let mut v479: u32;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v485: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v494: R<2>;
	let mut v495: u32;
	let mut v433: u32;
	let mut v435: u64;
	let mut v437: u32;
	let mut v439: u64;
	let mut v442: u64;
	let mut v443: u32;
	let mut v462: u64;
	let mut v505: R<2>;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v444: u32;
	let mut v449: u32;
	let mut v451: u64;
	let mut v455: u32;
	let mut v457: u64;
	let mut v458: i64;
	let mut v506: R<2>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v512: R<1>;
	let mut v515: R<2>;
	let mut v518: R<1>;
	let mut v521: R<2>;
	let mut v467: u64;
	let mut v571: R<2>;
	let mut v572: u64;
	let mut v573: R<2>;
	let mut v574: R<1>;
	let mut v575: u32;
	let mut v576: u32;
	let mut v581: R<2>;
	let mut v582: u64;
	let mut v583: R<1>;
	let mut v584: u32;
	let mut v529: u32;
	let mut v531: u64;
	let mut v533: u32;
	let mut v535: u64;
	let mut v468: u32;
	let mut v538: u64;
	let mut v539: u32;
	let mut v558: u64;
	let mut v540: u32;
	let mut v545: u32;
	let mut v547: u64;
	let mut v551: u32;
	let mut v553: u64;
	let mut v554: i64;
	let mut v563: u64;
	let mut v564: u32;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 1]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = (cx.tg as u64 + 272);
		v44 = 0u32;
		v55 = 0i64;
		v58 = 0u64;
		v61 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v67 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v71 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v67 >= v71)) {
				return;
			} else {
				v76 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v81 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v76 >= v81)) {
					return;
				} else {
					v85 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v90 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v85 >= v90)) {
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
	v95 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v96 = iota(cx.lid0);
	v97 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v98 = (cx.fp as u64 + 16896);
	v99 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v101 = (cx.fp as u64 + 79872);
	{ let f = [(v101 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v99 as u64) as *mut u8, 176); }
	{ let f = [(v99 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v98 as u64) as *mut u8, 176); }
	v104 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v15, v13, v95);
	if ((v104 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v108 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v15, v13, v104);
			v112 = v11.wrapping_add((((v104.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v115 = v12.wrapping_add(((v104.wrapping_mul(v63) as u64)));
			v121 = ((v104.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v122 = v14.wrapping_add(v121);
			v123 = v15.wrapping_add(v121);
			v124 = v95.wrapping_sub(v108);
			v126 = ceq_r(v96, splat(0u32 as u32));
			v127 = any(&v126);
			if v127 {
				'b17: {
					v129 = v42.wrapping_add(0u64);
					v134 = (((v122.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v135 = (v124 >= v134);
					if v135 {
						v149 = splat(if v135 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v146 = (((v123.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v147 = (v146 != 0u32);
							if v147 {
								v158 = splat(if v147 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v154 = (((v123.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v156 = bsl_r(v126, splat(if ((v154 != 0u32)) { u32::MAX } else { 0 }), splat(if v147 { u32::MAX } else { 0 }));
								v158 = v156;
								break 'b24;
							}
						}
						v160 = (words1(and_r(v158, splat(1)))[first(&v126)] as i32);
						v162 = bsl_r(v126, splat(if ((v160 != 0)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v149 = v162;
						break 'b17;
					}
				}
				'b27: {
					v150 = (words1(v149)[first(&v126)] != 0);
					if v150 {
						v166 = 1u32;
						break 'b27;
					} else {
						v166 = 0u32;
						break 'b27;
					}
				}
				(((v129 as u64)) as *mut u32).write_unaligned(v166);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v140 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v141 = (v140 != 0u32);
		if v141 {
			return;
		} else {
			'b28: {
				v170 = fla(cx.fp as u64 + 29184, 208);
				v171 = fla(cx.fp as u64 + 35840, 208);
				i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v98, v112, v115, false);
				v173 = fla(cx.fp as u64 + 82432, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 82432), &v9, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v9, 208);
				v176 = fla(cx.fp as u64 + 42496, 64);
				v177 = v112.wrapping_add(4u64);
				v178 = (((v177 as u64)) as *const u32).read_unaligned();
				v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v98, v178);
				v180 = fla(cx.fp as u64 + 29388, 208);
				v181 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v182 = fla(cx.fp as u64 + 44544, 64);
				v184 = splat(if ((v179 == v179)) { u32::MAX } else { 0 });
				v185 = bic_r(v9, v184);
				v186 = any(&v185);
				if v186 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, splat64(v179 as u64), v181);
					v189 = fla(cx.fp as u64 + 66048, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 66048), &v9, 64);
					break 'b28;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v179, v181);
					v193 = fla(cx.fp as u64 + 66048, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 66048), &v9, 64);
					break 'b28;
				}
			}
			'b31: {
				cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v9, 64);
				v197 = (((v177 as u64)) as *const u32).read_unaligned();
				v198 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v98, v197);
				v199 = fla(cx.fp as u64 + 46848, 104);
				v201 = (((v112.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v202 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v98, v201);
				v203 = fla(cx.fp as u64 + 62976, 64);
				cpyb((cx.fp as u64 + 62976), (cx.fp as u64 + 42496), &v9, 64);
				v205 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 64);
				v207 = lda_u32(add64(v205, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
				v208 = fla(cx.fp as u64 + 50176, 104);
				v210 = splat(if ((v202 == v202)) { u32::MAX } else { 0 });
				v211 = bic_r(v9, v210);
				v212 = (l64(v170)[first(&v9)] as u64);
				v214 = eq64(v170, splat64(v212 as u64));
				v215 = bic_r(v9, v214);
				v216 = orr_r(v211, v215);
				v217 = any(&v216);
				if v217 {
					ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, splat64(v202 as u64), v170, v207);
					v220 = fla(cx.fp as u64 + 88576, 104);
					cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 88576), &v9, 104);
					break 'b31;
				} else {
					i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v202, v212, v207);
					v224 = fla(cx.fp as u64 + 88576, 104);
					cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 88576), &v9, 104);
					break 'b31;
				}
			}
			'b34: {
				cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 50176), &v9, 104);
				v228 = fla(cx.fp as u64 + 53504, 280);
				v230 = splat(if ((v198 == v198)) { u32::MAX } else { 0 });
				v231 = bic_r(v9, v230);
				v232 = orr_r(v215, v231);
				v233 = any(&v232);
				if v233 {
					i6a10327cd2d1e2e0(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v170, splat64(v198 as u64));
					v236 = fla(cx.fp as u64 + 87040, 280);
					cpyb((cx.fp as u64 + 53504), (cx.fp as u64 + 87040), &v9, 280);
					break 'b34;
				} else {
					i58e2c3bfe44824bb(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v9, v212, v198);
					v240 = (cx.fp as u64 + 87040);
					cpy(at((cx.fp as u64 + 53504), iota(0), 280), [(v240 as u64); 16], &v9, 280);
					break 'b34;
				}
			}
			v243 = fla(cx.fp as u64 + 63232, 104);
			cpyb((cx.fp as u64 + 63232), (cx.fp as u64 + 46848), &v9, 104);
			v245 = fla(cx.fp as u64 + 66560, 280);
			cpyb((cx.fp as u64 + 66560), (cx.fp as u64 + 53504), &v9, 280);
			(v248, v249, v250) = (v9, splat(v124 as u32), splat(0u32 as u32));
			'l35: loop {
				'b40: {
					v251 = any(&v248);
					if v251 {
						v266 = add64(v245, splat64(12u64 as u64));
						v268 = mul64(cat_w(v250, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v269 = add64(v266, v268);
						v270 = lda_u32(v269, v248);
						v272 = add64(add64(v245, splat64(24u64 as u64)), v268);
						v273 = lda_u32(v272, v248);
						v276 = cge_r(v249, mul_r(v270, v273));
						v277 = and_r(v248, v276);
						v278 = any(&v277);
						if v278 {
							v281 = lda_u32(v269, v277);
							v282 = lda_u32(v272, v277);
							v285 = bsl_r(v277, sub_r(v249, mul_r(v281, v282)), v249);
							v287 = bsl_r(v277, add_r(v250, splat(1u32 as u32)), v250);
							(v248, v249, v250) = (v277, v285, v287);
							continue 'l35;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b43: {
					v253 = add64(v245, splat64(24u64 as u64));
					v255 = mul64(cat_w(v250, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
					v256 = add64(v253, v255);
					v257 = lda_u32(v256, R([vdupq_n_u32(u32::MAX); 1]));
					v258 = { let w0 = words1(v249); let w1 = words1(v257); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v259 = lda_u32(v256, R([vdupq_n_u32(u32::MAX); 1]));
					v260 = { let w0 = words1(v249); let w1 = words1(v259); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v262 = ceq_r(v250, splat(0u32 as u32));
					v263 = bic_r(v9, v262);
					v264 = any(&v262);
					if v264 {
						v291 = ie726af1051036fdd(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v262, add64(v245, splat64(40u64 as u64)));
						v294 = v291;
						break 'b43;
					} else {
						v294 = splat(v44 as u32);
						break 'b43;
					}
				}
				'b46: {
					v295 = any(&v263);
					if v295 {
						v298 = lda_u32(add64(v245, v255), v263);
						v300 = add_r(add_r(v298, splat(40u32 as u32)), splat(0u32 as u32));
						v303 = ld_u32((0u64.wrapping_add((v198 as u64))) as *const u8, ix_on(v263, v300), 1);
						v304 = bsl_r(v263, v303, v294);
						v307 = v304;
						break 'b46;
					} else {
						v307 = v294;
						break 'b46;
					}
				}
				v309 = mul_r(add_r(v260, splat(1u32 as u32)), splat(1024u32 as u32));
				v311 = clt_r(v309, v307);
				v312 = bic_r(v9, v311);
				v313 = bsl_r(v312, v307, v309);
				v314 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v316 = add_r(mul_r(v260, splat(1024u32 as u32)), v96);
				(v318, v319, v320, v321, v322, v323, v324) = (v9, v316, splat64(v55 as u64), splat64((9223372036854775807i64 as i64) as u64), splat64(v55 as u64), splat64(v314 as u64), splat64(v55 as u64));
				'l47: loop {
					'b52: {
						v325 = any(&v318);
						if v325 {
							v335 = clt_r(v319, v313);
							v336 = and_r(v318, v335);
							v337 = any(&v336);
							if v337 {
								'b56: {
									v340 = and_r(v336, v262);
									v341 = bic_r(v336, v262);
									v342 = any(&v340);
									if v342 {
										v346 = i8c1f9041eaaa06fc(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v340, add64(v245, splat64(40u64 as u64)), v319, v258);
										v347 = bsl_w(v340, v346, v320);
										v350 = v347;
										break 'b56;
									} else {
										v350 = v320;
										break 'b56;
									}
								}
								'b63: {
									v351 = any(&v341);
									if v351 {
										v354 = lda_u32(add64(v245, v255), v341);
										v356 = i12f46a0b3b36863d(Cx { fp: cx.fp.wrapping_add(81408), ..cx }, v341, splat64(v198 as u64), add_r(v354, splat(40u32 as u32)), v319, v258);
										v358 = bsl_w(v341, v356, v350);
										v361 = v358;
										break 'b63;
									} else {
										v361 = v350;
										break 'b63;
									}
								}
								v363 = lt64s(v361, v321);
								v364 = and_r(v336, v363);
								v365 = bic_r(v336, v363);
								v367 = bsl_w(v365, v321, bsl_w(v364, v361, v322));
								v368 = bsl_w(v336, v367, v321);
								v370 = lt64s(v323, v361);
								v371 = and_r(v336, v370);
								v372 = bic_r(v336, v370);
								v374 = bsl_w(v372, v323, bsl_w(v371, v361, v324));
								v375 = bsl_w(v336, v374, v323);
								if v337 {
									v378 = bsl_r(v336, add_r(v319, splat(v97 as u32)), v319);
									(v318, v319, v320, v321, v322, v323, v324) = (v336, v378, v361, v368, v367, v375, v374);
									continue 'l47;
								} else {
									(v327, v328) = (v368, v375);
									break 'b52;
								}
							} else {
								(v327, v328) = (v321, v323);
								break 'b52;
							}
						} else {
							(v327, v328) = (v321, v323);
							break 'b52;
						}
					}
					v329 = v327;
					v330 = and_r(v96, splat(15));
					v331 = R(core::array::from_fn(|r| vshlq_u32(v96.0[r], vdupq_n_s32(-4))));
					v332 = v97.checked_div(16u32).unwrap_or(0);
					(v381, v382, v383) = (v329, 1u32, splat64(v58 as u64));
					'l55: loop {
						v384 = lo::<1, 2>(v381);
						v385 = (v382 & 15u32);
						v386 = { let v = words1(v384); let l = words1(splat(v385 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v389 = { let v = words1((lo::<1, 2>(shr64(v381, (32u64 as u32) % 64)))); let l = words1(splat(v385 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v391 = shl64(cat_w(v389, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
						v393 = orr_r(v391, cat_w(v386, R([vdupq_n_u32(0); 1])));
						v394 = v381;
						v397 = lt64s(v394, v393);
						v398 = bic_r(v9, v397);
						v400 = bsl_w(v398, v393, bsl_w(v397, v381, v383));
						v401 = v382.wrapping_shl(1u32 as u32);
						if ((v401 < 16u32)) {
							(v381, v382, v383) = (v400, v401, v400);
							continue 'l55;
						} else {
							'b64: {
								v405 = (v332 <= 1u32);
								if v405 {
									v412 = v400;
									break 'b64;
								} else {
									'b70: {
										v409 = ceq_r(v330, splat(0u32 as u32));
										v410 = any(&v409);
										if v410 {
											v416 = mul_r(splat(2u32 as u32), v331);
											v419 = add64(splat64(v43 as u64), mul64(cat_w(v416, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v416); stj_u32(v409, (lo::<1, 2>(v400)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v422 = add_r(v416, splat(1u32 as u32));
											v425 = add64(splat64(v43 as u64), mul64(cat_w(v422, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v422); stj_u32(v409, (lo::<1, 2>(shr64(v400, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b70;
										} else {
											break 'b70;
										}
									}
									'b78: {
										v433 = (((v43.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v435 = ((v433 as u64)).wrapping_shl(32u64 as u32);
										v437 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
										v439 = (v435 | ((v437 as u64)));
										if ((1u32 < v332)) {
											(v442, v443) = (v439, 1u32);
											'l77: loop {
												'b87: {
													v444 = 2u32.wrapping_mul(v443);
													v449 = (((v43.wrapping_add((((v444.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v451 = ((v449 as u64)).wrapping_shl(32u64 as u32);
													v455 = (((v43.wrapping_add((((v444 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v457 = (v451 | ((v455 as u64)));
													v458 = (v442 as i64);
													if ((v458 < ((v457 as i64)))) {
														v467 = v442;
														break 'b87;
													} else {
														v467 = v457;
														break 'b87;
													}
												}
												v468 = v443.wrapping_add(1u32);
												if ((v468 < v332)) {
													(v442, v443) = (v467, v468);
													continue 'l77;
												} else {
													v462 = v467;
													break 'b78;
												}
											}
										} else {
											v462 = v439;
											break 'b78;
										}
									}
									v412 = splat64(v462 as u64);
									break 'b64;
								}
							}
							v413 = v412;
							v414 = v328;
							(v475, v476, v477) = (v414, 1u32, splat64(v58 as u64));
							'l69: loop {
								v478 = lo::<1, 2>(v475);
								v479 = (v476 & 15u32);
								v480 = { let v = words1(v478); let l = words1(splat(v479 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v483 = { let v = words1((lo::<1, 2>(shr64(v475, (32u64 as u32) % 64)))); let l = words1(splat(v479 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v485 = shl64(cat_w(v483, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
								v487 = orr_r(v485, cat_w(v480, R([vdupq_n_u32(0); 1])));
								v488 = v475;
								v491 = lt64s(v488, v487);
								v492 = bic_r(v9, v491);
								v494 = bsl_w(v492, v475, bsl_w(v491, v487, v477));
								v495 = v476.wrapping_shl(1u32 as u32);
								if ((v495 < 16u32)) {
									(v475, v476, v477) = (v494, v495, v494);
									continue 'l69;
								} else {
									'b79: {
										if v405 {
											v505 = v494;
											break 'b79;
										} else {
											'b86: {
												v502 = ceq_r(v330, splat(0u32 as u32));
												v503 = any(&v502);
												if v503 {
													v512 = mul_r(splat(2u32 as u32), v331);
													v515 = add64(splat64(v43 as u64), mul64(cat_w(v512, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v512); stj_u32(v502, (lo::<1, 2>(v494)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v518 = add_r(v512, splat(1u32 as u32));
													v521 = add64(splat64(v43 as u64), mul64(cat_w(v518, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v518); stj_u32(v502, (lo::<1, 2>(shr64(v494, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b86;
												} else {
													break 'b86;
												}
											}
											'b93: {
												v529 = (((v43.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v531 = ((v529 as u64)).wrapping_shl(32u64 as u32);
												v533 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v535 = (v531 | ((v533 as u64)));
												if ((1u32 < v332)) {
													(v538, v539) = (v535, 1u32);
													'l92: loop {
														'b96: {
															v540 = 2u32.wrapping_mul(v539);
															v545 = (((v43.wrapping_add((((v540.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v547 = ((v545 as u64)).wrapping_shl(32u64 as u32);
															v551 = (((v43.wrapping_add((((v540 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v553 = (v547 | ((v551 as u64)));
															v554 = (v538 as i64);
															if ((v554 < ((v553 as i64)))) {
																v563 = v553;
																break 'b96;
															} else {
																v563 = v538;
																break 'b96;
															}
														}
														v564 = v539.wrapping_add(1u32);
														if ((v564 < v332)) {
															(v538, v539) = (v563, v564);
															continue 'l92;
														} else {
															v558 = v563;
															break 'b93;
														}
													}
												} else {
													v558 = v535;
													break 'b93;
												}
											}
											v505 = splat64(v558 as u64);
											break 'b79;
										}
									}
									v506 = v505;
									v508 = cne_r(v96, splat(0u32 as u32));
									v509 = bic_r(v9, v508);
									v510 = any(&v509);
									if v510 {
										v571 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v572 = (((cx.fp as u64 + 63232).wrapping_add(first(&v509) as u64 * 104)) as *const u64).read_unaligned();
										v573 = fla(cx.fp as u64 + 63248, 104);
										v574 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										v575 = (((cx.fp as u64 + 63248).wrapping_add(first(&v509) as u64 * 104)) as *const u32).read_unaligned();
										v576 = 16u32.wrapping_mul(v124);
										(((v572.wrapping_add(((v575.wrapping_add(v576) as u64))) as u64)) as *mut i64).write_unaligned((l64(v413)[last(&v509)] as i64));
										v581 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v582 = (((cx.fp as u64 + 63232).wrapping_add(first(&v509) as u64 * 104)) as *const u64).read_unaligned();
										v583 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										v584 = (((cx.fp as u64 + 63248).wrapping_add(first(&v509) as u64 * 104)) as *const u32).read_unaligned();
										(((v582.wrapping_add(((v584.wrapping_add(v576).wrapping_add(8u32) as u64))) as u64)) as *mut i64).write_unaligned((l64(v506)[last(&v509)] as i64));
										return;
									} else {
										return;
									}
								}
							}
						}
					}
				}
			}
		}
	}
}

/// `house_probe_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8ba3c0d1a0bffe0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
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
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
		i8b1cc80831ae645c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib901185dec0f0b94(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v26: u64;
	let mut v27: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v70: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v107: bool;
	let mut v191: R<1>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v157: R<1>;
	let mut v188: R<1>;
	v4 = k;
	v11 = 0u32;
	v15 = R([vdupq_n_u32(0); 1]);
	v26 = 0u64;
	v27 = false;
	v28 = add_r(a3, splat(40u32 as u32));
	v29 = add_r(v28, splat(8u32 as u32));
	v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v29), 1);
	v33 = add_r(v28, splat(20u32 as u32));
	v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v33), 1);
	v37 = add_r(v28, splat(24u32 as u32));
	v40 = cat_w(and_r(v37, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v43 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v37), 1);
	v47 = lo::<1, 2>(add64(v40, mul64(sx64(v43), splat64((8i64 as i64) as u64))));
	v48 = add_r(v28, splat(12u32 as u32));
	v50 = add64(splat64(a0 as u64), cat_w(v48, R([vdupq_n_u32(0); 1])));
	v51 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v48), 1);
	(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v4, v51, splat64(v26 as u64), splat64(v26 as u64), splat64(v26 as u64), splat(v11 as u32), splat(if v27 { u32::MAX } else { 0 }), v15, splat64(v26 as u64), splat64(v26 as u64));
	'l1: loop {
		'b6: {
			v63 = any(&v53);
			if v63 {
				v70 = R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-2))));
				v73 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v70, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64));
				v74 = cat_w(v32, R([vdupq_n_u32(0); 1]));
				v75 = shlv64(v73, and_r(lo::<1, 2>(v74), splat(63)));
				v77 = cat_w(and_r(v54, splat(3)), R([vdupq_n_u32(0); 1]));
				v82 = bsl_w(v53, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v32, v70), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), v55);
				v85 = bsl_w(v53, add64(v75, mul64(v77, v82)), v56);
				v88 = lt64(v85, splat64(((a4 as u64)) as u64));
				v89 = and_r(v53, v88);
				v90 = any(&v89);
				if v90 {
					v98 = bsl_w(v89, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v32, R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-2))))), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), v57);
					v99 = lo::<1, 2>(v98);
					(v102, v103, v104, v105, v106) = (v89, splat(0u32 as u32), v58, v59, v60);
					'l7: loop {
						'b15: {
							v107 = any(&v102);
							if v107 {
								v116 = clt_r(v103, v36);
								v117 = and_r(v102, v116);
								v118 = any(&v117);
								if v118 {
									'b20: {
										v122 = add_r(v47, mul_r(v103, splat(776u32 as u32)));
										v123 = add_r(v122, splat(0u32 as u32));
										v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v117, v123), 1);
										v127 = mul_r(v99, v126);
										v129 = cge_r(v127, splat(16384u32 as u32));
										v130 = and_r(v117, v129);
										v131 = bic_r(v117, v129);
										v133 = bsl_r(v131, splat(64u32 as u32), bsl_r(v130, splat(16384u32 as u32), v104));
										v134 = i51d8653eda2a1eff(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v117, a1, a2, v127, v133);
										v136 = ceq_r(v134, splat(4294967295u32 as u32));
										v137 = and_r(v117, v136);
										v138 = bsl_r(v137, splat(if false { u32::MAX } else { 0 }), v105);
										v139 = orr_r(v106, v137);
										v140 = bic_r(v117, v139);
										v141 = any(&v140);
										if v141 {
											v144 = add_r(v122, splat(8u32 as u32));
											v146 = add_r(v144, mul_r(splat(8u32 as u32), v54));
											v148 = add64(splat64(a0 as u64), cat_w(v146, R([vdupq_n_u32(0); 1])));
											v149 = cat_w(v134, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v146); stj_u64(v140, sub64(v149, cat_w(v122, R([vdupq_n_u32(0); 1]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b20;
										} else {
											break 'b20;
										}
									}
									if v141 {
										v157 = bsl_r(v140, add_r(v103, splat(1u32 as u32)), v103);
										(v102, v103, v104, v105, v106) = (v140, v157, v133, v138, v139);
										continue 'l7;
									} else {
										(v109, v110, v111) = (v139, v133, v138);
										break 'b15;
									}
								} else {
									(v109, v110, v111) = (v106, v104, v105);
									break 'b15;
								}
							} else {
								(v109, v110, v111) = (v106, v104, v105);
								break 'b15;
							}
						}
						'b21: {
							v112 = bic_r(v89, v109);
							v113 = any(&v112);
							if v113 {
								v160 = add_r(v54, splat(1u32 as u32));
								{ let i = words1(v48); stj_u32(v112, v160, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v162 = add_r(v28, splat(4u32 as u32));
								v164 = add64(splat64(a0 as u64), cat_w(v162, R([vdupq_n_u32(0); 1])));
								v165 = R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-2))));
								v169 = shlv64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v165, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), and_r(lo::<1, 2>(v74), splat(63)));
								v171 = cat_w(and_r(v160, splat(3)), R([vdupq_n_u32(0); 1]));
								v176 = bsl_w(v112, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v32, v165), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), v61);
								v179 = bsl_w(v112, add64(v169, mul64(v171, v176)), v62);
								{ let i = words1(v162); stj_u32(v112, (lo::<1, 2>(v179)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v184, v185) = (v176, v179);
								break 'b21;
							} else {
								(v184, v185) = (v61, v62);
								break 'b21;
							}
						}
						if v113 {
							v188 = bsl_r(v112, add_r(v54, splat(1u32 as u32)), v54);
							(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v112, v188, v82, v85, v98, v110, v111, v109, v184, v185);
							continue 'l1;
						} else {
							(v65, v66) = (v109, v111);
							break 'b6;
						}
					}
				} else {
					(v65, v66) = (v60, v59);
					break 'b6;
				}
			} else {
				(v65, v66) = (v60, v59);
				break 'b6;
			}
		}
		'b12: {
			v67 = bic_r(v4, v65);
			v68 = any(&v67);
			if v68 {
				v191 = add_r(v28, splat(0u32 as u32));
				v193 = add64(splat64(a0 as u64), cat_w(v191, R([vdupq_n_u32(0); 1])));
				v194 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v191), 1);
				{ let i = words1(v191); stj_u32(v67, add_r(v194, splat(a4 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v197 = bsl_r(v67, splat(if true { u32::MAX } else { 0 }), v66);
				v200 = v197;
				break 'b12;
			} else {
				v200 = v66;
				break 'b12;
			}
		}
		return v200;
	}
}

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib932c819933aba60(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: i64, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v120: R<1>;
	v1 = k;
	v24 = (l64(a0)[first(&v1)] as u64);
	v26 = eq64(a0, splat64(v24 as u64));
	v27 = bic_r(v1, v26);
	v28 = any(&v27);
	if v28 {
		'b7: {
			v31 = cne_r(lda_u8(add64(a0, splat64(128u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v32 = v31;
			v33 = and_r(v1, v32);
			v34 = add64(a0, splat64(32u64 as u64));
			v35 = (a1 as u64);
			v36 = v35.wrapping_mul(4u64);
			v37 = add64(v34, splat64(v36 as u64));
			v38 = lda_u32(v37, v33);
			v41 = and_r(v31, cne_r(v38, splat(4294967295u32 as u32)));
			v42 = and_r(v1, v41);
			v43 = any(&v42);
			if v43 {
				'b8: {
					v47 = fla(cx.fp as u64 + 3328, 32);
					zrob((cx.fp as u64 + 3328), &v42, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3328)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v50 = fla(cx.fp as u64 + 3332, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(6u32 as u32), |j| (((cx.fp as u64 + 3332)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v52 = fla(cx.fp as u64 + 3336, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(6u32 as u32), |j| (((cx.fp as u64 + 3336)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v54 = fla(cx.fp as u64 + 3340, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3340)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v56 = fla(cx.fp as u64 + 3344, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3344)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v58 = fla(cx.fp as u64 + 3348, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3348)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v60 = fla(cx.fp as u64 + 3352, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(2u32 as u32), |j| (((cx.fp as u64 + 3352)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v62 = fla(cx.fp as u64 + 3356, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(2u32 as u32), |j| (((cx.fp as u64 + 3356)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v65 = ld_u32(((cx.fp as u64 + 3328).wrapping_add((v36 as u64))) as *const u8, iota(0), 32);
					v66 = add64(a0, splat64(64u64 as u64));
					v68 = add64(v66, splat64(v35.wrapping_mul(8u64) as u64));
					v69 = lda_u64(v68, v42);
					v70 = lda_u32(v37, v42);
					i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v42, v69, v70, splat(0u32 as u32), a2);
					v72 = lda_u64(v68, v42);
					v73 = lda_u32(v37, v42);
					i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v42, v72, v73, splat(1u32 as u32), a3);
					v76 = cgt_r(v65, splat(2u32 as u32));
					v77 = and_r(v42, v76);
					v78 = any(&v77);
					if v78 {
						v86 = lda_u64(v68, v77);
						v87 = lda_u32(v37, v77);
						i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v77, v86, v87, splat(2u32 as u32), a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					v92 = cgt_r(v65, splat(3u32 as u32));
					v93 = and_r(v42, v92);
					v94 = any(&v93);
					if v94 {
						v96 = lda_u64(v68, v93);
						v97 = lda_u32(v37, v93);
						i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v93, v96, v97, splat(3u32 as u32), splat64(a5 as u64));
						v99 = lda_u64(v68, v93);
						v100 = lda_u32(v37, v93);
						i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v93, v99, v100, splat(4u32 as u32), a6);
						v102 = lda_u64(v68, v93);
						v103 = lda_u32(v37, v93);
						i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v93, v102, v103, splat(5u32 as u32), a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v107 = lda_u64(v68, v42);
				v108 = lda_u32(v37, v42);
				v110 = lda_u32(add64(a0, splat64(132u64 as u64)), v42);
				v112 = lda_u64(add64(v107, splat64(600u64 as u64)), v42);
				sta_u32(add64(v107, add64(v112, cat_w(mul_r(splat(4u32 as u32), v108), R([vdupq_n_u32(0); 1])))), v42, v110);
				ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v42, v107, v108, v110);
				v120 = lda_u32(v37, v42);
				sta_u32(v37, v42, add_r(v120, splat(1u32 as u32)));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v81 = add64(a0, splat64(v36 as u64));
		v82 = lda_u32(v81, v1);
		sta_u32(v81, v1, add_r(v82, splat(1u32 as u32)));
		return ;
	} else {
		i6680ee9b546f16a0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `k0_relation`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib960de01780819e2(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v6 = 0u32;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = i82e5974530b66cce(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(((a3 as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v13)] as u32));
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v8, v6);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v21, a0, v10);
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

/// `probe_of_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib986c8192331e61b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<2>, a5: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 6912, 352);
	v8 = fla(cx.fp as u64 + 18176, 352);
	id7558402f8d5fcf2(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, a0, a1);
	v10 = fla(cx.fp as u64 + 58368, 352);
	cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 58368), &v0, 352);
	cpyb((cx.fp as u64 + 6912), (cx.fp as u64 + 18176), &v0, 352);
	v13 = fla(cx.fp as u64 + 7212, 352);
	{ let i = words1(iota(0)); stj_u32(v0, a5, |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 7088, 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 7088)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7208, 352);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 7192, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 7200, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 29696, 352);
	cpyb((cx.fp as u64 + 29696), (cx.fp as u64 + 6912), &v0, 352);
	return ;
}

/// `enc_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib98cd0dd727bba00(cx: Cx, k: R<1>, a0: u32, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = sar64(a1, ((18i64 as i64) as u32) % 64);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = and_r(a1, splat64((262143i64 as i64) as u64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = a1;
						v29 = sub64(v26, a2);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = sar64(a1, ((18i64 as i64) as u32) % 64);
							v38 = sub64(v34, sar64(a2, ((18i64 as i64) as u32) % 64));
							v16 = v38;
							break 'b3;
						} else {
							v40 = and_r(a1, splat64((262143i64 as i64) as u64));
							v42 = sub64(v40, and_r(a2, splat64((262143i64 as i64) as u64)));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `order_fences_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib99e5254f8c8e2b9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	v0 = k;
	v6 = fla(cx.fp as u64 + 7424, 144);
	v7 = fla(cx.fp as u64 + 12032, 144);
	ife52b3ec5c8f1f91(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
	v9 = fla(cx.fp as u64 + 31744, 144);
	cpyb((cx.fp as u64 + 12032), (cx.fp as u64 + 31744), &v0, 144);
	cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 12032), &v0, 144);
	v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v14 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
	v15 = fla(cx.fp as u64 + 7560, 144);
	v16 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
	v17 = v16;
	v18 = bic_r(v0, v17);
	v19 = fla(cx.fp as u64 + 7536, 144);
	v20 = ld_u32(((cx.fp as u64 + 7536)) as *const u8, iota(0), 144);
	return bsl_r(v18, v20, splat(0u32 as u32));
}

/// `sk_labels_begin`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9eb7e5df3c8910b(cx: Cx, k: R<1>, a0: u64) {
	let mut v5: R<1>;
	let mut v22: u32;
	let mut v23: u64;
	let mut v26: u64;
	let mut v31: bool;
	let mut v44: u32;
	let mut v33: u64;
	let mut v34: u64;
	v5 = k;
	(((a0.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(128u64);
	v22 = 0u32;
	'l1: loop {
		'b6: {
			v23 = a0.wrapping_add(18768u64);
			v26 = v23.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
			(((v26.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
			(((v26.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v31 = any(&v5);
			if v31 {
				v44 = v22.wrapping_add(1u32);
				if v31 {
					if ((v44 < 128u32)) {
						v22 = v44;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v33 = a0.wrapping_add(56u64);
		v34 = a0.wrapping_add(64u64);
		(((a0.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v34 as u64)) as *mut u64).write_unaligned(0u64);
		(((v33 as u64)) as *mut u64).write_unaligned(0u64);
		(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(2u64);
		(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
		return ;
	}
}

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba5ed152979fbb8e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i64, a3: R<2>, a4: R<2>, a5: i64, a6: i64, a7: i64) {
	let mut v1: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64 + 3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64 + 3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64 + 3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64 + 3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64 + 3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64 + 3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64 + 3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64 + 3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, v58, 0u32, a2);
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v60, v61, 1u32, a3);
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v73, v74, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v80, v81, 3u32, a5);
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, v84, 4u32, a6);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, v87, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				id2c4ef9403624ad4(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}

