//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `probe_of_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib60c2dadc35b5125(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	'b3: {
		v0 = k;
		v7 = fla(cx.fp as u64 + 6912, 352);
		v8 = fla(cx.fp as u64 + 18176, 352);
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			i2f1e6dac8d2a6c50(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, a0, a1);
			v16 = fla(cx.fp as u64 + 58368, 352);
			cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 58368), &v0, 352);
			break 'b3;
		} else {
			id7558402f8d5fcf2(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, v9, a1);
			v20 = fla(cx.fp as u64 + 58368, 352);
			cpyb((cx.fp as u64 + 18176), (cx.fp as u64 + 58368), &v0, 352);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 6912), (cx.fp as u64 + 18176), &v0, 352);
	v24 = fla(cx.fp as u64 + 7212, 352);
	{ let i = words1(iota(0)); stj_u32(v0, a5, |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v26 = fla(cx.fp as u64 + 7088, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64 + 7088)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 7208, 352);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v30 = fla(cx.fp as u64 + 7192, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 7200, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 29696, 352);
	cpyb((cx.fp as u64 + 29696), (cx.fp as u64 + 6912), &v0, 352);
	return ;
}

/// `wave_head_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib612d81647f5f2ba(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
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
					v48 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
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
					v70 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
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
					v92 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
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
					v114 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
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
					v136 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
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
					v158 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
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
					v180 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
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
					v202 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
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
			v43 = i3b6d8cb8aa8ef176(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, v26, a1, a2, v30, a4, a5);
			v45 = splat(v43 as u32);
			break 'b5;
		}
	}
	return v45;
}

/// `scan_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib627eaa2fdffd9b1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v4: R<1>;
	let mut v11: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: u64;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v194: R<2>;
	let mut v198: R<2>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v22 = fla(cx.fp as u64 + 1304, 32);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v24 = fla(cx.fp as u64 + 1305, 32);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v26 = fla(cx.fp as u64 + 1308, 32);
		{ let i = words1(iota(0)); stj_u32(v4, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v29 = clt_r(a4, a3);
		v30 = and_r(v4, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 1280, 32);
			v35 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
			v36 = fla(cx.fp as u64 + 2304, 24);
			i9d416cb6ba80dd3a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v30, v35, a4);
			v38 = fla(cx.fp as u64 + 11264, 24);
			cpyb((cx.fp as u64 + 2304), (cx.fp as u64 + 11264), &v30, 24);
			cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2304), iota(0), 24), &v30, 24);
			v41 = fla(cx.fp as u64 + 7680, 32);
			cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 1280), &v30, 32);
			v45 = v30;
			break 'b3;
		} else {
			v45 = v11;
			break 'b3;
		}
	}
	v46 = bic_r(v4, v45);
	v47 = any(&v46);
	if v47 {
		'b8: {
			v50 = bsl_r(v46, sub_r(a4, a3), a4);
			v52 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v54 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v56 = ceq_r(v50, splat(0u32 as u32));
			v57 = and_r(v46, v56);
			v58 = any(&v57);
			if v58 {
				v61 = fla(cx.fp as u64 + 1280, 32);
				v62 = 328u32.wrapping_add(v52);
				v63 = fla(cx.fp as u64 + 9472, 24);
				zrob((cx.fp as u64 + 9472), &v57, 24);
				{ let i = words1(iota(0)); stj_u64(v57, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v66 = fla(cx.fp as u64 + 9480, 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(328u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v68 = fla(cx.fp as u64 + 9484, 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(v62 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v70 = fla(cx.fp as u64 + 9488, 24);
				{ let i = words1(iota(0)); stj_u8(v57, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v72 = fla(cx.fp as u64 + 10240, 24);
				cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 9472), &v57, 24);
				v74 = fla(cx.fp as u64 + 2816, 24);
				cpyb((cx.fp as u64 + 2816), (cx.fp as u64 + 10240), &v57, 24);
				cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v57, 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(320u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v78 = fla(cx.fp as u64 + 7680, 32);
				cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 1280), &v57, 32);
				v80 = orr_r(v45, v57);
				v83 = v80;
				break 'b8;
			} else {
				v83 = v45;
				break 'b8;
			}
		}
		v84 = bic_r(v46, v83);
		v85 = any(&v84);
		if v85 {
			'b13: {
				v88 = ceq_r(v50, splat(1u32 as u32));
				v89 = and_r(v84, v88);
				v90 = any(&v89);
				if v90 {
					v93 = fla(cx.fp as u64 + 1280, 32);
					v94 = 328u32.wrapping_add(v52);
					v95 = v94.wrapping_add(v54);
					v96 = fla(cx.fp as u64 + 9472, 24);
					zrob((cx.fp as u64 + 9472), &v89, 24);
					{ let i = words1(iota(0)); stj_u64(v89, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v99 = fla(cx.fp as u64 + 9480, 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(v94 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v101 = fla(cx.fp as u64 + 9484, 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(v95 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v103 = fla(cx.fp as u64 + 9488, 24);
					{ let i = words1(iota(0)); stj_u8(v89, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v105 = fla(cx.fp as u64 + 10240, 24);
					cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 9472), &v89, 24);
					v107 = fla(cx.fp as u64 + 2816, 24);
					cpyb((cx.fp as u64 + 2816), (cx.fp as u64 + 10240), &v89, 24);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v89, 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(324u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v111 = fla(cx.fp as u64 + 7680, 32);
					cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 1280), &v89, 32);
					v113 = orr_r(v83, v89);
					v116 = v113;
					break 'b13;
				} else {
					v116 = v83;
					break 'b13;
				}
			}
			v117 = bic_r(v84, v116);
			v118 = any(&v117);
			if v118 {
				'b18: {
					v120 = sub_r(v50, splat(2u32 as u32));
					v121 = R(core::array::from_fn(|r| vshlq_u32(v120.0[r], vdupq_n_s32(-1))));
					v123 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v121));
					v124 = and_r(v120, splat(1));
					v126 = add_r(v123, mul_r(splat(4u32 as u32), v124));
					v129 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v117, v126), 1);
					v130 = ceq_r(v124, splat(1u32 as u32));
					v131 = v130;
					v132 = bic_r(v117, v131);
					{ let i = words1(iota(0)); stj_u32(v117, add_r(v123, bsl_r(v132, splat(0u32 as u32), splat(4u32 as u32))), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v136 = ceq_r(v129, splat(4294967295u32 as u32));
					v137 = and_r(v136, splat(1));
					{ let i = words1(iota(0)); stj_u8(v117, and_r(cne_r(bsl_r(v132, and_r(orr_r(v136, ceq_r(v129, splat(4294967294u32 as u32))), splat(1)), v137), R([vdupq_n_u32(0); 1])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v144 = cne_r(ld_u8(((cx.fp as u64 + 1304)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
					v146 = ceq_r(v144, R([vdupq_n_u32(0); 1]));
					v147 = and_r(v117, v146);
					v148 = any(&v147);
					if v148 {
						v151 = fla(cx.fp as u64 + 1280, 32);
						v152 = fla(cx.fp as u64 + 9472, 24);
						zrob((cx.fp as u64 + 9472), &v147, 24);
						{ let i = words1(iota(0)); stj_u64(v147, splat64(a1 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v155 = fla(cx.fp as u64 + 9480, 24);
						{ let i = words1(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v157 = fla(cx.fp as u64 + 9484, 24);
						{ let i = words1(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v159 = fla(cx.fp as u64 + 9488, 24);
						{ let i = words1(iota(0)); stj_u8(v147, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v161 = fla(cx.fp as u64 + 10240, 24);
						cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 9472), &v147, 24);
						v163 = fla(cx.fp as u64 + 3840, 24);
						cpyb((cx.fp as u64 + 3840), (cx.fp as u64 + 10240), &v147, 24);
						cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 3840), iota(0), 24), &v147, 24);
						v166 = fla(cx.fp as u64 + 7680, 32);
						cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 1280), &v147, 32);
						v168 = orr_r(v116, v147);
						v171 = v168;
						break 'b18;
					} else {
						v171 = v116;
						break 'b18;
					}
				}
				v172 = bic_r(v117, v171);
				v173 = any(&v172);
				if v173 {
					v175 = fla(cx.fp as u64 + 3840, 56);
					v176 = fla(cx.fp as u64 + 5632, 56);
					icc51a8471759097c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, a0, v121);
					v178 = fla(cx.fp as u64 + 12288, 56);
					cpyb((cx.fp as u64 + 5632), (cx.fp as u64 + 12288), &v172, 56);
					cpyb((cx.fp as u64 + 3840), (cx.fp as u64 + 5632), &v172, 56);
					v181 = and_r(v172, v131);
					v182 = bic_r(v172, v131);
					v183 = fla(cx.fp as u64 + 3890, 56);
					v184 = cne_r(ld_u8(((cx.fp as u64 + 3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v185 = and_r(v184, splat(1));
					v186 = fla(cx.fp as u64 + 3888, 56);
					v187 = cne_r(ld_u8(((cx.fp as u64 + 3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					{ let i = words1(iota(0)); stj_u8(v172, and_r(cne_r(bsl_r(v182, and_r(v187, splat(1)), v185), R([vdupq_n_u32(0); 1])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u8(v172, and_r(orr_r(v130, v136), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v194 = fla(cx.fp as u64 + 1280, 32);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), l64(bsl_w(v182, v175, add64(v175, splat64(24u64 as u64)))), &v172, 24);
					v198 = fla(cx.fp as u64 + 7680, 32);
					cpyb((cx.fp as u64 + 7680), (cx.fp as u64 + 1280), &v172, 32);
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
		return ;
	}
}

/// `wave_head_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib660e14e16977048(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: u32;
	let mut v155: u32;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<2>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: u64;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: u64;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v202: u64;
	let mut v203: u32;
	let mut v205: R<2>;
	let mut v208: u64;
	let mut v209: u32;
	let mut v211: u64;
	let mut v200: bool;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v223: R<1>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v248: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v257: R<1>;
	let mut v258: R<2>;
	v11 = k;
	v59 = (l64(a3)[first(&v11)] as u64);
	v61 = eq64(a3, splat64(v59 as u64));
	v62 = bic_r(v11, v61);
	v63 = any(&v62);
	if v63 {
		v65 = (cx.fp as u64 + 7936);
		v66 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v68 = (cx.fp as u64 + 42496);
		{ let f = [(v68 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v66 as u64) as *mut u8, 176); }
		{ let f = [(v66 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v65 as u64) as *mut u8, 176); }
		v71 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a5, a3, a27);
		v73 = ceq_r(v71, splat(4294967295u32 as u32));
		v74 = and_r(v11, v73);
		v75 = bic_r(v11, v74);
		v76 = any(&v75);
		if v76 {
			'b7: {
				v80 = (words1(v71)[first(&v75)] as u32);
				v81 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v75, a5, a3, v80);
				v83 = lda_u32(add64(a3, splat64(12u64 as u64)), v75);
				v88 = bsl_w(v75, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v71, v83), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v90 = lda_u32(add64(a3, splat64(16u64 as u64)), v75);
				v94 = bsl_w(v75, add64(splat64(a2 as u64), cat_w(mul_r(v71, v90), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v100 = mul64(cat_w(mul_r(v71, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v102 = bsl_w(v75, add64(splat64(a4 as u64), v100), splat64(a4 as u64));
				v104 = bsl_w(v75, add64(splat64(a5 as u64), v100), splat64(a5 as u64));
				v107 = add_r(mul_r(sub_r(splat(a27 as u32), v81), splat(16u32 as u32)), a28);
				v108 = lda_u32(a3, v75);
				v113 = lda_u32(add64(v102, mul64(cat_w(add_r(splat(0u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v75);
				v114 = cge_r(v107, v113);
				v115 = v114;
				v116 = bic_r(v75, v115);
				v117 = any(&v116);
				if v117 {
					v121 = lda_u32(add64(v104, splat64(360u64 as u64)), v116);
					v122 = cne_r(v121, splat(0u32 as u32));
					v123 = v122;
					v124 = bic_r(v116, v123);
					v126 = lda_u32(add64(v104, splat64(364u64 as u64)), v124);
					v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v114);
					v132 = v129;
					break 'b7;
				} else {
					v132 = v114;
					break 'b7;
				}
			}
			v133 = v132;
			v134 = and_r(v75, v133);
			v135 = orr_r(v74, v134);
			v136 = bic_r(v75, v135);
			v137 = any(&v136);
			if v137 {
				'b14: {
					v140 = lda_u32(add64(v88, splat64(4u64 as u64)), v136);
					v141 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v136, v65, v140);
					v143 = lda_u32(add64(v88, splat64(56u64 as u64)), v136);
					v144 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v136, v65, v143);
					v146 = lda_u32(add64(v88, splat64(0u64 as u64)), v136);
					v147 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v136, v65, v146);
					v149 = lda_u32(add64(v88, splat64(52u64 as u64)), v136);
					v150 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v136, v65, v149);
					v152 = lda_u32(add64(v94, splat64(12u64 as u64)), v136);
					v153 = lda_u32(v94, v136);
					v154 = (words1(v153)[first(&v136)] as u32);
					v155 = (words1(v152)[first(&v136)] as u32);
					v156 = ie094f5493c6b5387(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v136, v147, v150, v141, v107, v154, v155);
					v157 = add64(v141, splat64(324u64 as u64));
					v158 = lda_u32(v157, v136);
					v164 = add64(v141, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v158, v107), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
					v165 = cne_r(v156, splat(4294967295u32 as u32));
					v167 = and_r(v165, cne_r(v156, splat(4294967294u32 as u32)));
					v169 = and_r(v167, cne_r(v156, splat(4294967293u32 as u32)));
					v172 = and_r(v169, cne_r(v156, splat(4294967292u32 as u32)));
					v173 = bic_r(v136, v172);
					sta_u32(v164, v136, bsl_r(v173, splat(0u32 as u32), splat(1610612737u32 as u32)));
					v177 = ceq_r(v156, splat(4294967294u32 as u32));
					v178 = and_r(v136, v177);
					v179 = bic_r(v136, v177);
					v180 = any(&v178);
					if v180 {
						'b15: {
							v183 = fla(cx.fp as u64 + 21504, 48);
							v185 = lda_u32(add64(v88, splat64(60u64 as u64)), v178);
							v186 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v178, v65, v185);
							v187 = fla(cx.fp as u64 + 23040, 48);
							v188 = (l64(v144)[first(&v178)] as u64);
							v190 = eq64(v144, splat64(v188 as u64));
							v191 = bic_r(v178, v190);
							v192 = (l64(v186)[first(&v178)] as u64);
							v194 = eq64(v186, splat64(v192 as u64));
							v195 = bic_r(v178, v194);
							v196 = orr_r(v191, v195);
							v197 = any(&v196);
							if v197 {
								v202 = (l64(v88)[first(&v178)] as u64);
								v203 = (words1(v152)[first(&v178)] as u32);
								ieaa6e73336e506e3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v178, v202, v144, v186, 5u32, v203, 2u32);
								v205 = fla(cx.fp as u64 + 28672, 48);
								cpyb((cx.fp as u64 + 23040), (cx.fp as u64 + 28672), &v178, 48);
								break 'b15;
							} else {
								v208 = (l64(v88)[first(&v178)] as u64);
								v209 = (words1(v152)[first(&v178)] as u32);
								i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v178, v208, v188, v192, 5u32, v209, 2u32);
								v211 = (cx.fp as u64 + 28672);
								cpy(at((cx.fp as u64 + 23040), iota(0), 48), [(v211 as u64); 16], &v178, 48);
								break 'b15;
							}
						}
						cpyb((cx.fp as u64 + 21504), (cx.fp as u64 + 23040), &v178, 48);
						v215 = add64(v144, splat64(448u64 as u64));
						v216 = lda_u32(v157, v178);
						v223 = lda_u32(add64(v141, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v216, v107), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v178);
						v228 = add64(v215, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v223), splat(2u32 as u32))), R([vdupq_n_u32(0); 1])));
						v229 = i2fa30ab67d3014e6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v178, splat64(v65 as u64), v147, v150, v183, v141, v107);
						{ let a = l64(v228); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v229)))); let ys = [0; 16]; let b = bits(&v178); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b14;
					} else {
						break 'b14;
					}
				}
				v200 = any(&v179);
				if v200 {
					'b20: {
						v235 = ceq_r(v156, splat(4294967293u32 as u32));
						v236 = and_r(v179, v235);
						v237 = bic_r(v179, v235);
						v238 = any(&v236);
						if v238 {
							{ let a = l64(add64(v144, splat64(324u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); let b = bits(&v236); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
							v243 = add64(v104, splat64(360u64 as u64));
							sta_u32(v243, v236, splat(((2147483648u32 | 1u32)) as u32));
							break 'b20;
						} else {
							break 'b20;
						}
					}
					v248 = any(&v237);
					if v248 {
						v251 = ceq_r(v156, splat(4294967292u32 as u32));
						v252 = and_r(v237, v251);
						v253 = any(&v252);
						if v253 {
							{ let a = l64(add64(v144, splat64(324u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v252); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
							v258 = add64(v104, splat64(360u64 as u64));
							sta_u32(v258, v252, splat(((2147483648u32 | 4u32)) as u32));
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
				return ;
			}
		} else {
			return ;
		}
	} else {
		ia7408e97d74fa619(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v11, a0, a1, a2, v59, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `enc_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib66c0eb8ffeb53d5(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v46: u64;
	let mut v47: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v67: u32;
	let mut v69: u64;
	let mut v71: R<1>;
	let mut v79: u64;
	let mut v81: R<2>;
	let mut v85: u64;
	let mut v87: R<2>;
	let mut v91: u64;
	let mut v93: R<2>;
	let mut v95: u32;
	let mut v97: u32;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v129: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v143: u32;
	let mut v145: R<1>;
	'b5: {
		v2 = k;
		v33 = (l64(a1)[first(&v2)] as u64);
		v35 = eq64(a1, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = (l64(a3)[first(&v2)] as u64);
		v39 = eq64(a3, splat64(v37 as u64));
		v40 = bic_r(v2, v39);
		v41 = orr_r(v36, v40);
		v42 = any(&v41);
		if v42 {
			v46 = a0.wrapping_add(((a2.wrapping_add(0u32) as u64)));
			v47 = lda_u32(a3, v2);
			(((v46 as u64)) as *mut u32).write_unaligned((words1(v47)[last(&v2)] as u32));
			v51 = a0.wrapping_add(((a2.wrapping_add(4u32) as u64)));
			v53 = lda_u32(add64(a3, splat64(4u64 as u64)), v2);
			(((v51 as u64)) as *mut u32).write_unaligned((words1(v53)[last(&v2)] as u32));
			v57 = a0.wrapping_add(((a2.wrapping_add(8u32) as u64)));
			v59 = lda_u32(add64(a3, splat64(16u64 as u64)), v2);
			(((v57 as u64)) as *mut u32).write_unaligned((words1(v59)[last(&v2)] as u32));
			v63 = a0.wrapping_add(((a2.wrapping_add(12u32) as u64)));
			v65 = lda_u32(add64(a3, splat64(8u64 as u64)), v2);
			(((v63 as u64)) as *mut u32).write_unaligned((words1(v65)[last(&v2)] as u32));
			v67 = a2.wrapping_add(16u32);
			v69 = a0.wrapping_add(((v67 as u64)));
			v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v2);
			(((v69 as u64)) as *mut u32).write_unaligned((words1(v71)[last(&v2)] as u32));
			(((a0.wrapping_add(((v67.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v79 = a0.wrapping_add(((a2.wrapping_add(24u32) as u64)));
			v81 = lda_u64(add64(a3, splat64(24u64 as u64)), v2);
			(((v79 as u64)) as *mut i64).write_unaligned((l64(v81)[last(&v2)] as i64));
			v85 = a0.wrapping_add(((a2.wrapping_add(32u32) as u64)));
			v87 = lda_u64(add64(a3, splat64(32u64 as u64)), v2);
			(((v85 as u64)) as *mut i64).write_unaligned((l64(v87)[last(&v2)] as i64));
			v91 = a0.wrapping_add(((a2.wrapping_add(40u32) as u64)));
			v93 = lda_u64(add64(a3, splat64(40u64 as u64)), v2);
			(((v91 as u64)) as *mut i64).write_unaligned((l64(v93)[last(&v2)] as i64));
			v95 = a2.wrapping_add(48u32);
			ia08e8d4b64d6d2d5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v95, 0u32, 0u32, 8u32);
			v97 = a2.wrapping_add(56u32);
			ia08e8d4b64d6d2d5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v97, 0u32, 0u32, 8u32);
			v99 = lda_u32(a3, v2);
			v101 = ceq_r(v99, splat(0u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				v111 = lda_u64(add64(a3, splat64(48u64 as u64)), v103);
				v112 = lo::<1, 2>(v111);
				v114 = lda_u64(add64(a3, splat64(56u64 as u64)), v103);
				v115 = lo::<1, 2>(v114);
				v118 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a8, 1u32, mul_r(splat(8u32 as u32), add_r(v112, v115)), 8u32);
				v120 = ceq_r(v118, splat(4294967295u32 as u32));
				v121 = and_r(v103, v120);
				v122 = bsl_r(v121, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
				v123 = orr_r(v102, v121);
				v124 = bic_r(v103, v123);
				v125 = any(&v124);
				if v125 {
					ifb0a6959cda1b3bd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v124, a0, v95, v118, v112, 8u32);
					v129 = (words1(v112)[first(&v124)] as u32);
					ic26e976d970a92a0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v124, a1, a2, v129, 0u32, a4, a5, a6, a7);
					v132 = ceq_r(v115, splat(0u32 as u32));
					v133 = and_r(v124, v132);
					v134 = bsl_r(v133, splat(if true { u32::MAX } else { 0 }), v122);
					v135 = orr_r(v123, v133);
					v136 = bic_r(v124, v135);
					v137 = any(&v136);
					if v137 {
						ifb0a6959cda1b3bd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v136, a0, v97, add_r(v118, mul_r(splat(8u32 as u32), v112)), v115, 8u32);
						v143 = (words1(v115)[first(&v136)] as u32);
						ic26e976d970a92a0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v136, a1, a2, v143, 1u32, a4, a5, a6, a7);
						v145 = bsl_r(v136, splat(if true { u32::MAX } else { 0 }), v134);
						v108 = v145;
						break 'b5;
					} else {
						v108 = v134;
						break 'b5;
					}
				} else {
					v108 = v122;
					break 'b5;
				}
			} else {
				v108 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v106 = i85af66020427900b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, a0, v33, a2, v37, a4, a5, a6, a7, a8);
			v108 = v106;
			break 'b5;
		}
	}
	return v108;
}

/// `consolidate_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib69e03c398be43ce(cx: Cx) {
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
	i376cf9f333a16833(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6b7579ffc8d6022(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v13: R<1>;
	let mut v23: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<2>;
	let mut v139: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v171: R<1>;
	let mut v153: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v221: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 1]);
		v23 = cat_w(a3, R([vdupq_n_u32(0); 1]));
		v25 = (((a2 & 63u32)) as u64);
		v27 = add64(shr64(v23, (v25 as u32) % 64), splat64(1u64 as u64));
		v28 = { let w0 = l64(v27); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v30 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v28)));
		v36 = sub64(v23, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v30, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v25 as u32) % 64));
		v37 = add_r(splat(a2 as u32), v30);
		v38 = (18446744073709551614u64 as u32);
		v39 = add_r(v37, splat(v38 as u32));
		v40 = and_r(v39, splat(63u32 as u32));
		v43 = lo::<1, 2>(shrv64(v36, and_r(lo::<1, 2>(cat_w(v40, R([vdupq_n_u32(0); 1]))), splat(63))));
		v45 = add_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v43);
		v47 = clt_r(v40, splat(32u32 as u32));
		v48 = bic_r(v4, v47);
		v51 = bsl_r(v48, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v39, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v53 = add_r(v51, splat(((18446744073709551615u64 as u32)) as u32));
		v55 = and_r((lo::<1, 2>(v36)), v53);
		v58 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v61 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v58), 1);
		v66 = cne_r(and_r(ne64(and_r(v61, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v67 = and_r(v4, v66);
		v68 = bic_r(v4, v66);
		v69 = any(&v67);
		if v69 {
			v74 = i0cea48b05781b5c0(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, add_r(a1, and_r((lo::<1, 2>(v61)), splat(v38 as u32))), v55);
			v75 = bsl_w(v67, v74, splat64(0u64 as u64));
			v78 = v75;
			break 'b3;
		} else {
			v78 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v79 = any(&v68);
		if v79 {
			'b11: {
				v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v68, a1), 1);
				v84 = i9f20bb6eb9bc9fb3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v68, a0, a1, a2, a3);
				v85 = bsl_r(v68, v84, splat(0u32 as u32));
				v89 = cne_r(and_r(ceq_r(v83, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v90 = and_r(v68, v89);
				v91 = bic_r(v68, v89);
				v92 = any(&v90);
				if v92 {
					'b14: {
						v99 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v90, v85), 1);
						v100 = bsl_r(v90, v99, splat(0u32 as u32));
						v102 = bsl_w(v90, cat_w(v100, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
						v103 = add_r(a1, splat(4u32 as u32));
						v106 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v90, v103), 1);
						v107 = bsl_r(v90, v106, splat(0u32 as u32));
						v111 = cne_r(and_r(ceq_r(v107, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v112 = and_r(v90, v111);
						v113 = bic_r(v90, v111);
						v114 = bsl_w(v112, v102, splat64(0u64 as u64));
						v115 = any(&v113);
						if v115 {
							'b17: {
								v129 = cne_r(and_r(ceq_r(v107, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v130 = and_r(v113, v129);
								v131 = bic_r(v113, v129);
								v134 = bsl_w(v130, sx64(v100), splat64(0u64 as u64));
								v135 = any(&v131);
								if v135 {
									'b19: {
										v145 = bsl_r(v131, add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v107.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v148 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v131, v145), 1);
										v149 = bsl_r(v131, v148, splat(0u32 as u32));
										if v135 {
											(v155, v156, v157, v158, v159, v160, v161, v162) = (v131, splat(0u32 as u32), v149, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), v13);
											'l18: loop {
												'b24: {
													v166 = cne_r(and_r(clt_r(v156, v157), splat(1)), splat((0i64 as i32) as u32));
													v167 = and_r(v155, v166);
													v168 = bic_r(v155, v166);
													v169 = any(&v167);
													if v169 {
														v177 = add_r(v156, R(core::array::from_fn(|r| vshlq_u32(sub_r(v157, v156).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v179 = bsl_r(v167, R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v158);
														v181 = add_r(add_r(v145, v179), splat(8u32 as u32));
														v184 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v167, v181), 1);
														v186 = and_r(cle_r(v184, a3), splat(1));
														v187 = add_r(v177, splat(1u32 as u32));
														v189 = cne_r(v186, splat((0i64 as i32) as u32));
														v190 = and_r(v167, v189);
														v191 = bic_r(v167, v189);
														v193 = bsl_r(v191, v156, bsl_r(v190, v187, v159));
														v195 = bsl_r(v191, v177, bsl_r(v190, v157, v160));
														v196 = bsl_r(v167, v193, v156);
														v197 = bsl_r(v167, v195, v157);
														(v200, v201, v202, v203, v204) = (v196, v197, v179, v193, v195);
														break 'b24;
													} else {
														(v200, v201, v202, v203, v204) = (v156, v157, v158, v159, v160);
														break 'b24;
													}
												}
												v205 = bsl_r(v168, v200, v161);
												v206 = orr_r(v162, v168);
												v207 = bic_r(v155, v206);
												v208 = any(&v207);
												if v208 {
													(v155, v156, v157, v158, v159, v160, v161, v162) = (v207, v200, v201, v202, v203, v204, v205, v206);
													continue 'l18;
												} else {
													v171 = v205;
													break 'b19;
												}
											}
										} else {
											v171 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v135 {
										v214 = add_r(add_r(v145, R(core::array::from_fn(|r| vshlq_u32(v171.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v217 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v131, v214), 1);
										v221 = bsl_w(v131, orr_r(shl64(cat_w(v217, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v102), v134);
										v152 = v221;
										break 'b17;
									} else {
										v152 = v134;
										break 'b17;
									}
								} else {
									v152 = v134;
									break 'b17;
								}
							}
							v153 = bsl_w(v113, v152, v114);
							v138 = v153;
							break 'b14;
						} else {
							v138 = v114;
							break 'b14;
						}
					}
					v139 = bsl_w(v90, v138, splat64(0u64 as u64));
					v118 = v139;
					break 'b11;
				} else {
					v118 = splat64(0u64 as u64);
					break 'b11;
				}
			}
			v121 = ld_u64(base_on(&v91, 0u64.wrapping_add((a0 as u64))), ix_on(v91, v85), 1);
			v123 = bsl_w(v68, bsl_w(v91, v121, v118), v78);
			v95 = v123;
			break 'b8;
		} else {
			v95 = v78;
			break 'b8;
		}
	}
	return v95;
}

/// `wv_head_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6f24230e7253e04(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v79: R<2>;
	let mut v84: R<1>;
	'b4: {
		v0 = k;
		v15 = (l64(a0)[first(&v0)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = (l64(a1)[first(&v0)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v0)] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a3)[first(&v0)] as u64);
		v31 = eq64(a3, splat64(v29 as u64));
		v32 = bic_r(v0, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a4)[first(&v0)] as u64);
		v36 = eq64(a4, splat64(v34 as u64));
		v37 = bic_r(v0, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a5)[first(&v0)] as u64);
		v41 = eq64(a5, splat64(v39 as u64));
		v42 = bic_r(v0, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a6)[first(&v0)] as u64);
		v46 = eq64(a6, splat64(v44 as u64));
		v47 = bic_r(v0, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a9)[first(&v0)] as u64);
		v51 = eq64(a9, splat64(v49 as u64));
		v52 = bic_r(v0, v51);
		v53 = orr_r(v48, v52);
		v54 = any(&v53);
		if v54 {
			v59 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			(v65, v66) = (v0, splat(0u32 as u32));
			'l3: loop {
				v67 = any(&v65);
				if v67 {
					v70 = clt_r(v66, v59);
					v71 = and_r(v65, v70);
					v72 = any(&v71);
					if v72 {
						v77 = add64(a9, mul64(cat_w(v66, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
						v78 = (words1(v66)[first(&v71)] as u32);
						v79 = i9b064ec1156aaa11(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v71, a0, a1, a2, a3, a4, a5, a6, a7, a8, v78);
						sta_u64(v77, v71, v79);
						if v72 {
							v84 = bsl_r(v71, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66) = (v71, v84);
							continue 'l3;
						} else {
							v63 = v59;
							break 'b4;
						}
					} else {
						v63 = v59;
						break 'b4;
					}
				} else {
					v63 = v59;
					break 'b4;
				}
			}
		} else {
			v61 = i0c1ecba1f8524bb8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, v19, v24, v29, v34, v39, v44, a7, a8, v49);
			v63 = v61;
			break 'b4;
		}
	}
	return v63;
}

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

