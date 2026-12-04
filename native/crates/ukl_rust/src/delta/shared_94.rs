//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_pass_clear_items_n`, called.
pub(super) unsafe fn id09695ea99d17813(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v11: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: u64;
	let mut v40: u32;
	let mut v45: u32;
	let mut v47: R<2>;
	let mut v50: u32;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v72: u32;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: u32;
	let mut v94: u32;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: u32;
	let mut v116: u32;
	let mut v117: R<4>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v138: u32;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: u32;
	let mut v160: u32;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: u32;
	let mut v182: u32;
	let mut v183: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: u32;
	let mut v204: u32;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: u32;
	let mut v226: u32;
	let mut v227: R<4>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	'b5: {
		v11 = k;
		v28 = (l64(a0)[first(&v11)] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v11, v30);
		v32 = (l64(a3)[first(&v11)] as u64);
		v34 = eq64(a3, splat64(v32 as u64));
		v35 = bic_r(v11, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = a2.wrapping_add(20u64);
				v40 = (((v39 as u64)) as *const u32).read_unaligned();
				if ((((v40.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v50 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v51 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, splat(v50 as u32));
					v53 = lda_u32(add64(v51, splat64(320u64 as u64)), v11);
					v54 = add_r(splat(320u32 as u32), v53);
					v56 = lda_u32(add64(v51, splat64(616u64 as u64)), v11);
					v58 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v54, v56).0[r], vdupq_n_s32(-2))));
					v61 = v58;
					break 'b6;
				} else {
					v61 = splat(0u32 as u32);
					break 'b6;
				}
			}
			'b9: {
				v63 = cgt_r(v61, splat(0u32 as u32));
				v64 = and_r(v11, v63);
				v65 = bsl_r(v64, v61, splat(0u32 as u32));
				v66 = (((v39 as u64)) as *const u32).read_unaligned();
				if ((((v66.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v72 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v73 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, splat(v72 as u32));
					v75 = lda_u32(add64(v73, splat64(320u64 as u64)), v11);
					v76 = add_r(splat(320u32 as u32), v75);
					v78 = lda_u32(add64(v73, splat64(616u64 as u64)), v11);
					v80 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v76, v78).0[r], vdupq_n_s32(-2))));
					v83 = v80;
					break 'b9;
				} else {
					v83 = splat(0u32 as u32);
					break 'b9;
				}
			}
			'b12: {
				v85 = cgt_r(v83, v65);
				v86 = and_r(v11, v85);
				v87 = bsl_r(v86, v83, v65);
				v88 = (((v39 as u64)) as *const u32).read_unaligned();
				if ((((v88.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v94 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v95 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, splat(v94 as u32));
					v97 = lda_u32(add64(v95, splat64(320u64 as u64)), v11);
					v98 = add_r(splat(320u32 as u32), v97);
					v100 = lda_u32(add64(v95, splat64(616u64 as u64)), v11);
					v102 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v98, v100).0[r], vdupq_n_s32(-2))));
					v105 = v102;
					break 'b12;
				} else {
					v105 = splat(0u32 as u32);
					break 'b12;
				}
			}
			'b15: {
				v107 = cgt_r(v105, v87);
				v108 = and_r(v11, v107);
				v109 = bsl_r(v108, v105, v87);
				v110 = (((v39 as u64)) as *const u32).read_unaligned();
				if ((((v110.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v116 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v117 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, splat(v116 as u32));
					v119 = lda_u32(add64(v117, splat64(320u64 as u64)), v11);
					v120 = add_r(splat(320u32 as u32), v119);
					v122 = lda_u32(add64(v117, splat64(616u64 as u64)), v11);
					v124 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v120, v122).0[r], vdupq_n_s32(-2))));
					v127 = v124;
					break 'b15;
				} else {
					v127 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b18: {
				v129 = cgt_r(v127, v109);
				v130 = and_r(v11, v129);
				v131 = bsl_r(v130, v127, v109);
				v132 = (((v39 as u64)) as *const u32).read_unaligned();
				if ((((v132.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v138 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v139 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, splat(v138 as u32));
					v141 = lda_u32(add64(v139, splat64(320u64 as u64)), v11);
					v142 = add_r(splat(320u32 as u32), v141);
					v144 = lda_u32(add64(v139, splat64(616u64 as u64)), v11);
					v146 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v142, v144).0[r], vdupq_n_s32(-2))));
					v149 = v146;
					break 'b18;
				} else {
					v149 = splat(0u32 as u32);
					break 'b18;
				}
			}
			'b21: {
				v151 = cgt_r(v149, v131);
				v152 = and_r(v11, v151);
				v153 = bsl_r(v152, v149, v131);
				v154 = (((v39 as u64)) as *const u32).read_unaligned();
				if ((((v154.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v160 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v161 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, splat(v160 as u32));
					v163 = lda_u32(add64(v161, splat64(320u64 as u64)), v11);
					v164 = add_r(splat(320u32 as u32), v163);
					v166 = lda_u32(add64(v161, splat64(616u64 as u64)), v11);
					v168 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v164, v166).0[r], vdupq_n_s32(-2))));
					v171 = v168;
					break 'b21;
				} else {
					v171 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				v173 = cgt_r(v171, v153);
				v174 = and_r(v11, v173);
				v175 = bsl_r(v174, v171, v153);
				v176 = (((v39 as u64)) as *const u32).read_unaligned();
				if ((((v176.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v182 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v183 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, splat(v182 as u32));
					v185 = lda_u32(add64(v183, splat64(320u64 as u64)), v11);
					v186 = add_r(splat(320u32 as u32), v185);
					v188 = lda_u32(add64(v183, splat64(616u64 as u64)), v11);
					v190 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v186, v188).0[r], vdupq_n_s32(-2))));
					v193 = v190;
					break 'b24;
				} else {
					v193 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				v195 = cgt_r(v193, v175);
				v196 = and_r(v11, v195);
				v197 = bsl_r(v196, v193, v175);
				v198 = (((v39 as u64)) as *const u32).read_unaligned();
				if ((((v198.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v204 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v205 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, splat(v204 as u32));
					v207 = lda_u32(add64(v205, splat64(320u64 as u64)), v11);
					v208 = add_r(splat(320u32 as u32), v207);
					v210 = lda_u32(add64(v205, splat64(616u64 as u64)), v11);
					v212 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v208, v210).0[r], vdupq_n_s32(-2))));
					v215 = v212;
					break 'b27;
				} else {
					v215 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				v217 = cgt_r(v215, v197);
				v218 = and_r(v11, v217);
				v219 = bsl_r(v218, v215, v197);
				v220 = (((v39 as u64)) as *const u32).read_unaligned();
				if ((((v220.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
					v226 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v227 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, splat(v226 as u32));
					v229 = lda_u32(add64(v227, splat64(320u64 as u64)), v11);
					v230 = add_r(splat(320u32 as u32), v229);
					v232 = lda_u32(add64(v227, splat64(616u64 as u64)), v11);
					v234 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v230, v232).0[r], vdupq_n_s32(-2))));
					v237 = v234;
					break 'b30;
				} else {
					v237 = splat(0u32 as u32);
					break 'b30;
				}
			}
			v239 = cgt_r(v237, v219);
			v240 = and_r(v11, v239);
			v241 = bsl_r(v240, v237, v219);
			v47 = v241;
			break 'b5;
		} else {
			v45 = ib7a655649a6d2460(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v11, v28, a1, a2, v32, a4, a5);
			v47 = splat(v45 as u32);
			break 'b5;
		}
	}
	return v47;
}

/// `fx_wants`, called.
pub(super) unsafe fn id09839cecc425d95(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				v22 = ceq_r(a2, R([vdupq_n_u32(0); 2]));
				v24 = orr_r(v22, splat(if ((v14 != 1u32)) { u32::MAX } else { 0 }));
				v26 = orr_r(v24, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v26;
				break 'b3;
			} else {
				v29 = and_r(a2, splat(if ((v14 == 2u32)) { u32::MAX } else { 0 }));
				v31 = and_r(v29, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v31;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `scan_item`, called.
pub(super) unsafe fn id0a988a7cbb02c41(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32) {
	let mut v4: R<2>;
	let mut v11: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v35: u64;
	let mut v36: R<4>;
	let mut v38: u64;
	let mut v41: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<4>;
	let mut v62: u32;
	let mut v63: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<4>;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v178: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v187: R<2>;
	let mut v194: R<4>;
	let mut v198: R<4>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v22 = fla(cx.fp as u64 + 1304, 32);
		{ let i = words2(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v24 = fla(cx.fp as u64 + 1305, 32);
		{ let i = words2(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v26 = fla(cx.fp as u64 + 1308, 32);
		{ let i = words2(iota(0)); stj_u32(v4, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v29 = clt_r(splat(a4 as u32), a3);
		v30 = and_r(v4, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 1280, 32);
			v35 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
			v36 = fla(cx.fp as u64 + 2304, 24);
			ic55b694ab6f8e8f0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v30, v35, a4);
			v38 = (cx.fp as u64 + 11264);
			cpy(at((cx.fp as u64 + 2304), iota(0), 24), [(v38 as u64); 8], &v30, 24);
			cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2304), iota(0), 24), &v30, 24);
			v41 = fla(cx.fp as u64 + 7680, 32);
			cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v30, 32);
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
			v50 = bsl_r(v46, sub_r(splat(a4 as u32), a3), splat(a4 as u32));
			v52 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v54 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v56 = ceq_r(v50, splat(0u32 as u32));
			v57 = and_r(v46, v56);
			v58 = any(&v57);
			if v58 {
				v61 = fla(cx.fp as u64 + 1280, 32);
				v62 = 328u32.wrapping_add(v52);
				v63 = fla(cx.fp as u64 + 9472, 24);
				zro(at((cx.fp as u64 + 9472), iota(0), 24), &v57, 24);
				{ let i = words2(iota(0)); stj_u64(v57, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v66 = fla(cx.fp as u64 + 9480, 24);
				{ let i = words2(iota(0)); stj_u32(v57, splat(328u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v68 = fla(cx.fp as u64 + 9484, 24);
				{ let i = words2(iota(0)); stj_u32(v57, splat(v62 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v70 = fla(cx.fp as u64 + 9488, 24);
				{ let i = words2(iota(0)); stj_u8(v57, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v72 = fla(cx.fp as u64 + 10240, 24);
				cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v57, 24);
				v74 = fla(cx.fp as u64 + 2816, 24);
				cpy(at((cx.fp as u64 + 2816), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v57, 24);
				cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v57, 24);
				{ let i = words2(iota(0)); stj_u32(v57, splat(320u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v78 = fla(cx.fp as u64 + 7680, 32);
				cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v57, 32);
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
					zro(at((cx.fp as u64 + 9472), iota(0), 24), &v89, 24);
					{ let i = words2(iota(0)); stj_u64(v89, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v99 = fla(cx.fp as u64 + 9480, 24);
					{ let i = words2(iota(0)); stj_u32(v89, splat(v94 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v101 = fla(cx.fp as u64 + 9484, 24);
					{ let i = words2(iota(0)); stj_u32(v89, splat(v95 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v103 = fla(cx.fp as u64 + 9488, 24);
					{ let i = words2(iota(0)); stj_u8(v89, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v105 = fla(cx.fp as u64 + 10240, 24);
					cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v89, 24);
					v107 = fla(cx.fp as u64 + 2816, 24);
					cpy(at((cx.fp as u64 + 2816), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v89, 24);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v89, 24);
					{ let i = words2(iota(0)); stj_u32(v89, splat(324u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v111 = fla(cx.fp as u64 + 7680, 32);
					cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v89, 32);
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
					{ let i = words2(iota(0)); stj_u32(v117, add_r(v123, bsl_r(v132, splat(0u32 as u32), splat(4u32 as u32))), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v136 = ceq_r(v129, splat(4294967295u32 as u32));
					v137 = and_r(v136, splat(1));
					{ let i = words2(iota(0)); stj_u8(v117, and_r(cne_r(bsl_r(v132, and_r(orr_r(v136, ceq_r(v129, splat(4294967294u32 as u32))), splat(1)), v137), R([vdupq_n_u32(0); 2])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v144 = cne_r(ld_u8(((cx.fp as u64 + 1304)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
					v146 = ceq_r(v144, R([vdupq_n_u32(0); 2]));
					v147 = and_r(v117, v146);
					v148 = any(&v147);
					if v148 {
						v151 = fla(cx.fp as u64 + 1280, 32);
						v152 = fla(cx.fp as u64 + 9472, 24);
						zro(at((cx.fp as u64 + 9472), iota(0), 24), &v147, 24);
						{ let i = words2(iota(0)); stj_u64(v147, splat64(a1 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v155 = fla(cx.fp as u64 + 9480, 24);
						{ let i = words2(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v157 = fla(cx.fp as u64 + 9484, 24);
						{ let i = words2(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v159 = fla(cx.fp as u64 + 9488, 24);
						{ let i = words2(iota(0)); stj_u8(v147, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v161 = fla(cx.fp as u64 + 10240, 24);
						cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v147, 24);
						v163 = fla(cx.fp as u64 + 3840, 24);
						cpy(at((cx.fp as u64 + 3840), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v147, 24);
						cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 3840), iota(0), 24), &v147, 24);
						v166 = fla(cx.fp as u64 + 7680, 32);
						cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v147, 32);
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
					i0badb52197f4731e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, a0, v121);
					v178 = fla(cx.fp as u64 + 12288, 56);
					cpy(at((cx.fp as u64 + 5632), iota(0), 56), at((cx.fp as u64 + 12288), iota(0), 56), &v172, 56);
					cpy(at((cx.fp as u64 + 3840), iota(0), 56), at((cx.fp as u64 + 5632), iota(0), 56), &v172, 56);
					v181 = and_r(v172, v131);
					v182 = bic_r(v172, v131);
					v183 = fla(cx.fp as u64 + 3890, 56);
					v184 = cne_r(ld_u8(((cx.fp as u64 + 3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v185 = and_r(v184, splat(1));
					v186 = fla(cx.fp as u64 + 3888, 56);
					v187 = cne_r(ld_u8(((cx.fp as u64 + 3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					{ let i = words2(iota(0)); stj_u8(v172, and_r(cne_r(bsl_r(v182, and_r(v187, splat(1)), v185), R([vdupq_n_u32(0); 2])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u8(v172, and_r(orr_r(v130, v136), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v194 = fla(cx.fp as u64 + 1280, 32);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), l64(bsl_w(v182, v175, add64(v175, splat64(24u64 as u64)))), &v172, 24);
					v198 = fla(cx.fp as u64 + 7680, 32);
					cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v172, 32);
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

/// `wv_xoutputs`, called.
pub(super) unsafe fn id0bdbee2dd797ca9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<2>) -> R<2> {
	let mut v5: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v139: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v179: bool;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	'b3: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v36 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v5, a2), 1);
		v37 = fla(cx.fp as u64 + 10496, 4);
		{ let i = words2(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v39 = ceq_r(v36, splat(2u32 as u32));
		v40 = v39;
		v41 = and_r(v5, v40);
		v42 = bic_r(v5, v40);
		v43 = any(&v41);
		if v43 {
			v45 = fla(cx.fp as u64 + 10240, 4);
			v46 = ic7ffdb9295980b50(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v41, splat64(a0 as u64), a2, v45, v37);
			v49 = v46;
			break 'b3;
		} else {
			v49 = splat(v13 as u32);
			break 'b3;
		}
	}
	'b6: {
		v50 = bsl_r(v42, splat(4294967295u32 as u32), v49);
		v52 = cne_r(v50, splat(4294967295u32 as u32));
		v53 = and_r(v5, v52);
		v54 = any(&v53);
		if v54 {
			v56 = i20ca76dced9e1c10(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v53, a0, a2, v50, a3, a4);
			(v59, v60) = (v53, v56);
			break 'b6;
		} else {
			(v59, v60) = (v12, splat(v13 as u32));
			break 'b6;
		}
	}
	'b11: {
		v61 = bic_r(v5, v59);
		v62 = any(&v61);
		if v62 {
			'b12: {
				v66 = orr_r(ceq_r(v36, splat(1u32 as u32)), v39);
				v67 = and_r(v61, v66);
				v68 = any(&v67);
				if v68 {
					v73 = i5c300372f7c3cb64(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v67, a0, a2, false, a3, a4);
					v74 = bsl_r(v67, v73, v60);
					v75 = orr_r(v59, v67);
					(v78, v79) = (v75, v74);
					break 'b12;
				} else {
					(v78, v79) = (v59, v60);
					break 'b12;
				}
			}
			v80 = bic_r(v61, v78);
			v81 = any(&v80);
			if v81 {
				'b17: {
					v84 = ceq_r(v36, splat(7u32 as u32));
					v85 = and_r(v80, v84);
					v86 = bic_r(v80, v84);
					v87 = any(&v85);
					if v87 {
						v90 = fla(cx.fp as u64 + 10240, 4);
						v91 = i414d34abd17282df(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v85, a0, a1, a2);
						v92 = v91;
						v93 = bic_r(v85, v92);
						{ let i = words2(iota(0)); stj_u32(v85, bsl_r(v93, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b17;
					} else {
						break 'b17;
					}
				}
				'b22: {
					v98 = any(&v86);
					if v98 {
						'b23: {
							v100 = ceq_r(v36, splat(4u32 as u32));
							v101 = v100;
							v102 = and_r(v86, v101);
							v103 = any(&v102);
							if v103 {
								v115 = add_r(a2, splat(12u32 as u32));
								v118 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v102, v115), 1);
								v122 = bsl_r(v102, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v118.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32)), v100);
								v125 = v122;
								break 'b23;
							} else {
								v125 = v100;
								break 'b23;
							}
						}
						'b31: {
							v126 = v125;
							v127 = and_r(v86, v126);
							v128 = bic_r(v86, v126);
							v129 = any(&v127);
							if v129 {
								'b32: {
									v131 = fla(cx.fp as u64 + 10240, 4);
									v132 = id22ef8b6d7483954(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v127, a0, a2, 0u32);
									v133 = ceq_r(v132, R([vdupq_n_u32(0); 2]));
									v134 = v133;
									v135 = and_r(v127, v134);
									v136 = any(&v135);
									if v136 {
										v141 = id22ef8b6d7483954(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v135, a0, a2, 1u32);
										v143 = bsl_r(v135, ceq_r(v141, R([vdupq_n_u32(0); 2])), v133);
										v146 = v143;
										break 'b32;
									} else {
										v146 = v133;
										break 'b32;
									}
								}
								v147 = v146;
								v148 = bic_r(v127, v147);
								{ let i = words2(iota(0)); stj_u32(v127, bsl_r(v148, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b31;
							} else {
								break 'b31;
							}
						}
						v139 = any(&v128);
						if v139 {
							'b37: {
								v154 = orr_r(ceq_r(v36, splat(3u32 as u32)), v100);
								v155 = and_r(v128, v154);
								v156 = bic_r(v128, v154);
								v157 = any(&v155);
								if v157 {
									v160 = fla(cx.fp as u64 + 10240, 4);
									v161 = icee211eeedd8206b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v155, a0, a2, true, 0u64, 0u32);
									v162 = cgt_r(v161, splat(0u32 as u32));
									v163 = add_r(a2, splat(12u32 as u32));
									v166 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v155, v163), 1);
									v170 = and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v166.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
									v173 = cne_r(and_r(v162, splat(1)), v170);
									v174 = bic_r(v155, v173);
									{ let i = words2(iota(0)); stj_u32(v155, bsl_r(v174, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b37;
								} else {
									break 'b37;
								}
							}
							v179 = any(&v156);
							if v179 {
								v181 = fla(cx.fp as u64 + 10240, 4);
								v182 = add_r(a2, splat(12u32 as u32));
								v185 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v156, v182), 1);
								v186 = and_r(v185, splat(255u32 as u32));
								v188 = i781d347bb7a82a36(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v156, a0, add_r(a2, splat(32u32 as u32)));
								v190 = i781d347bb7a82a36(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v156, a0, add_r(a2, splat(48u32 as u32)));
								v191 = i666126ce3a9f4857(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v156, v186, v188, v190);
								v192 = v191;
								v193 = bic_r(v156, v192);
								{ let i = words2(iota(0)); stj_u32(v156, bsl_r(v193, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b22;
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
				'b28: {
					v106 = fla(cx.fp as u64 + 10240, 4);
					v107 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 10240)) as *const u32).add(4 * r))));
					v108 = ceq_r(v107, splat(1u32 as u32));
					v111 = and_r(v108, splat(if ((a3 != 0u64)) { u32::MAX } else { 0 }));
					v112 = and_r(v80, v111);
					v113 = any(&v112);
					if v113 {
						icb3dd2494a239100(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v112, v31, v33, a3, a4, (1i64 as i32), 4294967295u32, 0u32);
						break 'b28;
					} else {
						break 'b28;
					}
				}
				v201 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 10240)) as *const u32).add(4 * r))));
				v202 = bsl_r(v80, v201, v79);
				v71 = v202;
				break 'b11;
			} else {
				v71 = v79;
				break 'b11;
			}
		} else {
			v71 = v60;
			break 'b11;
		}
	}
	return v71;
}

/// `src_rank`, called.
pub(super) unsafe fn id0c17b83022b9db6(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v24: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	v1 = k;
	v7 = 0u32;
	v11 = and_r(a2, splat(((!63u32)) as u32));
	v12 = add_r(v11, splat(64u32 as u32));
	v14 = clt_r(v12, a1);
	v15 = bic_r(v1, v14);
	v16 = bsl_r(v15, a1, v12);
	(v18, v19, v20, v21) = (v1, v11, splat(v7 as u32), v11);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v27 = clt_r(v19, v16);
				v28 = and_r(v18, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v19, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i0317f395219360b0(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v34, a0, v19, a2);
							v39 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v38.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v40 = ceq_r(v38, splat((0i64 as i32) as u32));
							v44 = bsl_r(v34, orr_r(v39, and_r(v40, clt_r(v19, a2))), v32);
							v47 = v44;
							break 'b9;
						} else {
							v47 = v32;
							break 'b9;
						}
					}
					v48 = v47;
					v49 = and_r(v28, v48);
					v50 = bic_r(v28, v48);
					v52 = bsl_r(v50, splat(0u32 as u32), bsl_r(v49, splat(1u32 as u32), v20));
					v54 = bsl_r(v28, add_r(v21, v52), v21);
					if v29 {
						v57 = bsl_r(v28, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21) = (v28, v57, v52, v54);
						continue 'l1;
					} else {
						v24 = v54;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `order_open`'s chunk of every lane.
pub(super) unsafe fn id0d102c47171be72(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	ia2456140a9593e57(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_end_stated`, called.
pub(super) unsafe fn id0f2bbc5b3ce46f7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0)] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = (l64(a2)[first(&v0)] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i942fc3050127847e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = id7c7493e0227625b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
			v25 = add_r(v22, (lo::<2, 4>(v23)));
			v29 = v25;
			break 'b3;
		} else {
			v27 = ib73fa2c466717aa0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10, v15, a3);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `delta_net_of`, called.
pub(super) unsafe fn id0fd7c0fd1185a36(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: R<2>;
	let mut v17: i32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v23: R<4>;
	let mut v24: u32;
	let mut v30: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v28: bool;
	let mut v31: R<4>;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v43: u32;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v79: bool;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v81: R<2>;
	let mut v113: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	'b4: {
		v4 = k;
		v10 = 0u32;
		v11 = R([vdupq_n_u32(0); 2]);
		v17 = 0i32;
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((0u32 < v19)) {
			(v23, v24) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v25 = ib5ea112a79597d87(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, a1, a2, v24);
				v27 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v23, v25);
				v28 = any(&v4);
				if v28 {
					v43 = v24.wrapping_add(1u32);
					if v28 {
						if ((v43 < v19)) {
							(v23, v24) = (v27, v43);
							continue 'l3;
						} else {
							v30 = v27;
							break 'b4;
						}
					} else {
						v30 = v27;
						break 'b4;
					}
				} else {
					v30 = v27;
					break 'b4;
				}
			}
		} else {
			v30 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v31 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v30, 24301u64);
	v33 = (((v20.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v35 = v20.wrapping_add(((v33 as u64)));
	v37 = (((v20.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v39 = and_r((lo::<2, 4>(v31)), splat(v37 as u32));
	(v51, v52, v53, v54, v55) = (v4, v39, splat(v10 as u32), splat(v17 as u32), v11);
	'l7: loop {
		'b15: {
			v59 = { let a = at(0u64.wrapping_add((v35 as u64)), v52, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v51); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v60 = bsl_r(v51, v59, v53);
			v62 = ceq_r(v60, splat(0u32 as u32));
			v63 = and_r(v51, v62);
			v64 = bsl_r(v63, splat((0i64 as i32) as u32), v54);
			v65 = orr_r(v55, v63);
			v66 = bic_r(v51, v65);
			v67 = any(&v66);
			if v67 {
				(v76, v77, v78) = (v66, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
				'l14: loop {
					'b22: {
						v79 = any(&v76);
						if v79 {
							v88 = and_r(clt_r(v77, splat(v19 as u32)), v78);
							v89 = and_r(v76, v88);
							v90 = any(&v89);
							if v90 {
								v94 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v89, v20, sub_r(v60, splat(1u32 as u32)), v77);
								v95 = i981c8ff89e08eace(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v89, a1, a2, v77);
								v97 = bsl_r(v89, eq64(v94, v95), v78);
								v98 = bic_r(v89, v65);
								v99 = any(&v98);
								if v99 {
									v103 = bsl_r(v98, add_r(v77, splat(1u32 as u32)), v77);
									(v76, v77, v78) = (v98, v103, v97);
									continue 'l14;
								} else {
									v81 = v97;
									break 'b22;
								}
							} else {
								v81 = v78;
								break 'b22;
							}
						} else {
							v81 = v78;
							break 'b22;
						}
					}
					v82 = v81;
					v83 = and_r(v66, v82);
					v84 = any(&v83);
					if v84 {
						v106 = i608a6bcb7616946d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v83, v20, v52);
						v107 = bsl_r(v83, v106, v64);
						v108 = orr_r(v65, v83);
						(v71, v72) = (v108, v107);
						break 'b15;
					} else {
						(v71, v72) = (v65, v64);
						break 'b15;
					}
				}
			} else {
				(v71, v72) = (v65, v64);
				break 'b15;
			}
		}
		v73 = bic_r(v51, v71);
		v74 = any(&v73);
		if v74 {
			v113 = bsl_r(v73, and_r(add_r(v52, splat(1u32 as u32)), splat(v37 as u32)), v52);
			if v74 {
				(v51, v52, v53, v54, v55) = (v73, v113, v60, v72, v71);
				continue 'l7;
			} else {
				return v72;
			}
		} else {
			return v72;
		}
	}
}

/// `wave_retract_header_inner`, called.
pub(super) unsafe fn id11698bc3074914e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	let mut v94: R<4>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v215: R<4>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v225: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v178: u64;
	let mut v179: R<2>;
	let mut v180: R<4>;
	let mut v182: R<4>;
	let mut v183: u64;
	let mut v184: u64;
	let mut v238: bool;
	let mut v228: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v212: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v283: R<4>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v291: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v260: R<2>;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v265: R<4>;
	let mut v266: R<2>;
	let mut v267: R<4>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v244: u64;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v248: R<4>;
	let mut v249: u64;
	let mut v250: u64;
	let mut v304: bool;
	let mut v294: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v278: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v347: R<4>;
	let mut v348: R<2>;
	let mut v349: R<4>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v357: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v326: R<2>;
	let mut v327: R<4>;
	let mut v328: R<2>;
	let mut v331: R<4>;
	let mut v332: R<2>;
	let mut v333: R<4>;
	let mut v337: R<2>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v306: R<2>;
	let mut v307: R<4>;
	let mut v308: R<2>;
	let mut v309: R<4>;
	let mut v310: u64;
	let mut v311: R<2>;
	let mut v312: R<4>;
	let mut v314: R<4>;
	let mut v315: u64;
	let mut v316: u64;
	let mut v370: bool;
	let mut v360: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v344: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: bool;
	let mut v413: R<4>;
	let mut v414: R<2>;
	let mut v415: R<4>;
	let mut v417: R<2>;
	let mut v419: R<2>;
	let mut v423: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v392: R<2>;
	let mut v393: R<4>;
	let mut v394: R<2>;
	let mut v397: R<4>;
	let mut v398: R<2>;
	let mut v399: R<4>;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v372: R<2>;
	let mut v373: R<4>;
	let mut v374: R<2>;
	let mut v375: R<4>;
	let mut v376: u64;
	let mut v377: R<2>;
	let mut v378: R<4>;
	let mut v380: R<4>;
	let mut v381: u64;
	let mut v382: u64;
	let mut v436: bool;
	let mut v426: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v410: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v479: R<4>;
	let mut v480: R<2>;
	let mut v481: R<4>;
	let mut v483: R<2>;
	let mut v485: R<2>;
	let mut v489: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v458: R<2>;
	let mut v459: R<4>;
	let mut v460: R<2>;
	let mut v463: R<4>;
	let mut v464: R<2>;
	let mut v465: R<4>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v438: R<2>;
	let mut v439: R<4>;
	let mut v440: R<2>;
	let mut v441: R<4>;
	let mut v442: u64;
	let mut v443: R<2>;
	let mut v444: R<4>;
	let mut v446: R<4>;
	let mut v447: u64;
	let mut v448: u64;
	let mut v502: bool;
	let mut v492: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v476: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v545: R<4>;
	let mut v546: R<2>;
	let mut v547: R<4>;
	let mut v549: R<2>;
	let mut v551: R<2>;
	let mut v555: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v524: R<2>;
	let mut v525: R<4>;
	let mut v526: R<2>;
	let mut v529: R<4>;
	let mut v530: R<2>;
	let mut v531: R<4>;
	let mut v535: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v504: R<2>;
	let mut v505: R<4>;
	let mut v506: R<2>;
	let mut v507: R<4>;
	let mut v508: u64;
	let mut v509: R<2>;
	let mut v510: R<4>;
	let mut v512: R<4>;
	let mut v513: u64;
	let mut v514: u64;
	let mut v568: bool;
	let mut v558: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v542: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: bool;
	let mut v611: R<4>;
	let mut v612: R<2>;
	let mut v613: R<4>;
	let mut v615: R<2>;
	let mut v617: R<2>;
	let mut v621: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v590: R<2>;
	let mut v591: R<4>;
	let mut v592: R<2>;
	let mut v595: R<4>;
	let mut v596: R<2>;
	let mut v597: R<4>;
	let mut v601: R<2>;
	let mut v603: R<2>;
	let mut v604: bool;
	let mut v570: R<2>;
	let mut v571: R<4>;
	let mut v572: R<2>;
	let mut v573: R<4>;
	let mut v574: u64;
	let mut v575: R<2>;
	let mut v576: R<4>;
	let mut v578: R<4>;
	let mut v579: u64;
	let mut v580: u64;
	let mut v626: bool;
	let mut v608: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v648: R<2>;
	let mut v649: R<4>;
	let mut v650: R<2>;
	let mut v653: R<4>;
	let mut v654: R<2>;
	let mut v655: R<4>;
	let mut v659: R<2>;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v628: R<2>;
	let mut v629: R<4>;
	let mut v630: R<2>;
	let mut v631: R<4>;
	let mut v632: u64;
	let mut v633: R<2>;
	let mut v634: R<4>;
	let mut v636: R<4>;
	let mut v637: u64;
	let mut v638: u64;
	let mut v666: R<2>;
	v11 = k;
	v59 = (l64(a3)[first(&v11)] as u64);
	v61 = eq64(a3, splat64(v59 as u64));
	v62 = bic_r(v11, v61);
	v63 = any(&v62);
	if v63 {
		v65 = (cx.fp as u64 + 7936);
		v66 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v68 = (cx.fp as u64 + 37888);
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v66 as u64) as *mut u8, 176); }
		{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v65 as u64) as *mut u8, 176); }
		v71 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, a27);
		v73 = ceq_r(v71, splat(4294967295u32 as u32));
		v74 = and_r(v11, v73);
		v75 = bic_r(v11, v74);
		v76 = any(&v75);
		if v76 {
			'b7: {
				v80 = (words2(v71)[first(&v75)] as u32);
				v81 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v75, a5, a3, v80);
				v83 = lda_u32(add64(a3, splat64(12u64 as u64)), v75);
				v88 = bsl_w(v75, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v71, v83), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v90 = lda_u32(add64(a3, splat64(16u64 as u64)), v75);
				v94 = bsl_w(v75, add64(splat64(a2 as u64), cat_w(mul_r(v71, v90), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v100 = mul64(cat_w(mul_r(v71, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v102 = bsl_w(v75, add64(splat64(a4 as u64), v100), splat64(a4 as u64));
				v104 = bsl_w(v75, add64(splat64(a5 as u64), v100), splat64(a5 as u64));
				v107 = add_r(mul_r(sub_r(splat(a27 as u32), v81), splat(8u32 as u32)), a28);
				v108 = lda_u32(a3, v75);
				v113 = lda_u32(add64(v102, mul64(cat_w(add_r(splat(0u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v75);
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
				'b13: {
					v139 = add64(v94, splat64(16u64 as u64));
					v140 = lda_u32(v139, v136);
					v144 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v140.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v145 = and_r(v136, v144);
					v146 = any(&v145);
					if v146 {
						v149 = add64(v88, splat64(0u64 as u64));
						v150 = lda_u32(v149, v145);
						v151 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v145, v65, v150);
						v153 = lda_u32(add64(v151, splat64(324u64 as u64)), v145);
						v155 = lda_u32(add64(v94, splat64(12u64 as u64)), v145);
						v159 = add_r(v153, mul_r(splat(128u32 as u32), add_r(mul_r(v155, splat(8u32 as u32)), splat(0u32 as u32))));
						(v170, v171) = (v145, splat(0u32 as u32));
						'l12: loop {
							'b20: {
								v172 = any(&v170);
								if v172 {
									v188 = clt_r(v171, splat(32u32 as u32));
									v189 = and_r(v170, v188);
									v190 = any(&v189);
									if v190 {
										v194 = lda_u32(add64(v88, splat64(8u64 as u64)), v189);
										v195 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v189, v65, v194);
										v196 = mul_r(splat(4u32 as u32), v171);
										v199 = add64(v195, cat_w(add_r(splat(344u32 as u32), v196), R([vdupq_n_u32(0); 2])));
										v200 = lda_u32(v149, v189);
										v201 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v189, v65, v200);
										v205 = lda_u32(add64(v201, cat_w(add_r(v159, v196), R([vdupq_n_u32(0); 2]))), v189);
										sta_u32(v199, v189, v205);
										v207 = bic_r(v189, v135);
										v208 = any(&v207);
										if v208 {
											v212 = bsl_r(v207, add_r(v171, splat(1u32 as u32)), v171);
											(v170, v171) = (v207, v212);
											continue 'l12;
										} else {
											break 'b20;
										}
									} else {
										break 'b20;
									}
								} else {
									break 'b20;
								}
							}
							v174 = bic_r(v145, v135);
							v175 = add64(v88, splat64(8u64 as u64));
							v176 = lda_u32(v175, v174);
							v177 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v174, v65, v176);
							v178 = (((base_on(&v174, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v179 = lda_u32(v175, v174);
							v180 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v174, v178, v179);
							v182 = lda_u64(add64(v180, splat64(24u64 as u64)), v174);
							v183 = (l64(v177)[first(&v174)] as u64);
							v184 = (l64(v182)[first(&v174)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v174, v183, v184);
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b22: {
					v162 = lda_u32(v139, v136);
					v166 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v162.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v167 = and_r(v136, v166);
					v168 = any(&v167);
					if v168 {
						v215 = add64(v88, splat64(0u64 as u64));
						v216 = lda_u32(v215, v167);
						v217 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v167, v65, v216);
						v219 = lda_u32(add64(v217, splat64(324u64 as u64)), v167);
						v221 = lda_u32(add64(v94, splat64(12u64 as u64)), v167);
						v225 = add_r(v219, mul_r(splat(128u32 as u32), add_r(mul_r(v221, splat(8u32 as u32)), splat(1u32 as u32))));
						(v236, v237) = (v167, splat(0u32 as u32));
						'l21: loop {
							'b31: {
								v238 = any(&v236);
								if v238 {
									v254 = clt_r(v237, splat(32u32 as u32));
									v255 = and_r(v236, v254);
									v256 = any(&v255);
									if v256 {
										v260 = lda_u32(add64(v88, splat64(12u64 as u64)), v255);
										v261 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v255, v65, v260);
										v262 = mul_r(splat(4u32 as u32), v237);
										v265 = add64(v261, cat_w(add_r(splat(344u32 as u32), v262), R([vdupq_n_u32(0); 2])));
										v266 = lda_u32(v215, v255);
										v267 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v255, v65, v266);
										v271 = lda_u32(add64(v267, cat_w(add_r(v225, v262), R([vdupq_n_u32(0); 2]))), v255);
										sta_u32(v265, v255, v271);
										v273 = bic_r(v255, v135);
										v274 = any(&v273);
										if v274 {
											v278 = bsl_r(v273, add_r(v237, splat(1u32 as u32)), v237);
											(v236, v237) = (v273, v278);
											continue 'l21;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							v240 = bic_r(v167, v135);
							v241 = add64(v88, splat64(12u64 as u64));
							v242 = lda_u32(v241, v240);
							v243 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v240, v65, v242);
							v244 = (((base_on(&v240, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v245 = lda_u32(v241, v240);
							v246 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v240, v244, v245);
							v248 = lda_u64(add64(v246, splat64(24u64 as u64)), v240);
							v249 = (l64(v243)[first(&v240)] as u64);
							v250 = (l64(v248)[first(&v240)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v240, v249, v250);
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b33: {
					v228 = lda_u32(v139, v136);
					v232 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v228.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v233 = and_r(v136, v232);
					v234 = any(&v233);
					if v234 {
						v281 = add64(v88, splat64(0u64 as u64));
						v282 = lda_u32(v281, v233);
						v283 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v233, v65, v282);
						v285 = lda_u32(add64(v283, splat64(324u64 as u64)), v233);
						v287 = lda_u32(add64(v94, splat64(12u64 as u64)), v233);
						v291 = add_r(v285, mul_r(splat(128u32 as u32), add_r(mul_r(v287, splat(8u32 as u32)), splat(2u32 as u32))));
						(v302, v303) = (v233, splat(0u32 as u32));
						'l32: loop {
							'b42: {
								v304 = any(&v302);
								if v304 {
									v320 = clt_r(v303, splat(32u32 as u32));
									v321 = and_r(v302, v320);
									v322 = any(&v321);
									if v322 {
										v326 = lda_u32(add64(v88, splat64(16u64 as u64)), v321);
										v327 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v321, v65, v326);
										v328 = mul_r(splat(4u32 as u32), v303);
										v331 = add64(v327, cat_w(add_r(splat(344u32 as u32), v328), R([vdupq_n_u32(0); 2])));
										v332 = lda_u32(v281, v321);
										v333 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v321, v65, v332);
										v337 = lda_u32(add64(v333, cat_w(add_r(v291, v328), R([vdupq_n_u32(0); 2]))), v321);
										sta_u32(v331, v321, v337);
										v339 = bic_r(v321, v135);
										v340 = any(&v339);
										if v340 {
											v344 = bsl_r(v339, add_r(v303, splat(1u32 as u32)), v303);
											(v302, v303) = (v339, v344);
											continue 'l32;
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								} else {
									break 'b42;
								}
							}
							v306 = bic_r(v233, v135);
							v307 = add64(v88, splat64(16u64 as u64));
							v308 = lda_u32(v307, v306);
							v309 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v306, v65, v308);
							v310 = (((base_on(&v306, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v311 = lda_u32(v307, v306);
							v312 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v306, v310, v311);
							v314 = lda_u64(add64(v312, splat64(24u64 as u64)), v306);
							v315 = (l64(v309)[first(&v306)] as u64);
							v316 = (l64(v314)[first(&v306)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v306, v315, v316);
							break 'b33;
						}
					} else {
						break 'b33;
					}
				}
				'b44: {
					v294 = lda_u32(v139, v136);
					v298 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v294.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v299 = and_r(v136, v298);
					v300 = any(&v299);
					if v300 {
						v347 = add64(v88, splat64(0u64 as u64));
						v348 = lda_u32(v347, v299);
						v349 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v299, v65, v348);
						v351 = lda_u32(add64(v349, splat64(324u64 as u64)), v299);
						v353 = lda_u32(add64(v94, splat64(12u64 as u64)), v299);
						v357 = add_r(v351, mul_r(splat(128u32 as u32), add_r(mul_r(v353, splat(8u32 as u32)), splat(3u32 as u32))));
						(v368, v369) = (v299, splat(0u32 as u32));
						'l43: loop {
							'b53: {
								v370 = any(&v368);
								if v370 {
									v386 = clt_r(v369, splat(32u32 as u32));
									v387 = and_r(v368, v386);
									v388 = any(&v387);
									if v388 {
										v392 = lda_u32(add64(v88, splat64(20u64 as u64)), v387);
										v393 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v387, v65, v392);
										v394 = mul_r(splat(4u32 as u32), v369);
										v397 = add64(v393, cat_w(add_r(splat(344u32 as u32), v394), R([vdupq_n_u32(0); 2])));
										v398 = lda_u32(v347, v387);
										v399 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v387, v65, v398);
										v403 = lda_u32(add64(v399, cat_w(add_r(v357, v394), R([vdupq_n_u32(0); 2]))), v387);
										sta_u32(v397, v387, v403);
										v405 = bic_r(v387, v135);
										v406 = any(&v405);
										if v406 {
											v410 = bsl_r(v405, add_r(v369, splat(1u32 as u32)), v369);
											(v368, v369) = (v405, v410);
											continue 'l43;
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								} else {
									break 'b53;
								}
							}
							v372 = bic_r(v299, v135);
							v373 = add64(v88, splat64(20u64 as u64));
							v374 = lda_u32(v373, v372);
							v375 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v372, v65, v374);
							v376 = (((base_on(&v372, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v377 = lda_u32(v373, v372);
							v378 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v372, v376, v377);
							v380 = lda_u64(add64(v378, splat64(24u64 as u64)), v372);
							v381 = (l64(v375)[first(&v372)] as u64);
							v382 = (l64(v380)[first(&v372)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v372, v381, v382);
							break 'b44;
						}
					} else {
						break 'b44;
					}
				}
				'b55: {
					v360 = lda_u32(v139, v136);
					v364 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v360.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v365 = and_r(v136, v364);
					v366 = any(&v365);
					if v366 {
						v413 = add64(v88, splat64(0u64 as u64));
						v414 = lda_u32(v413, v365);
						v415 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v365, v65, v414);
						v417 = lda_u32(add64(v415, splat64(324u64 as u64)), v365);
						v419 = lda_u32(add64(v94, splat64(12u64 as u64)), v365);
						v423 = add_r(v417, mul_r(splat(128u32 as u32), add_r(mul_r(v419, splat(8u32 as u32)), splat(4u32 as u32))));
						(v434, v435) = (v365, splat(0u32 as u32));
						'l54: loop {
							'b64: {
								v436 = any(&v434);
								if v436 {
									v452 = clt_r(v435, splat(32u32 as u32));
									v453 = and_r(v434, v452);
									v454 = any(&v453);
									if v454 {
										v458 = lda_u32(add64(v88, splat64(24u64 as u64)), v453);
										v459 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v453, v65, v458);
										v460 = mul_r(splat(4u32 as u32), v435);
										v463 = add64(v459, cat_w(add_r(splat(344u32 as u32), v460), R([vdupq_n_u32(0); 2])));
										v464 = lda_u32(v413, v453);
										v465 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v453, v65, v464);
										v469 = lda_u32(add64(v465, cat_w(add_r(v423, v460), R([vdupq_n_u32(0); 2]))), v453);
										sta_u32(v463, v453, v469);
										v471 = bic_r(v453, v135);
										v472 = any(&v471);
										if v472 {
											v476 = bsl_r(v471, add_r(v435, splat(1u32 as u32)), v435);
											(v434, v435) = (v471, v476);
											continue 'l54;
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
							v438 = bic_r(v365, v135);
							v439 = add64(v88, splat64(24u64 as u64));
							v440 = lda_u32(v439, v438);
							v441 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v438, v65, v440);
							v442 = (((base_on(&v438, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v443 = lda_u32(v439, v438);
							v444 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v438, v442, v443);
							v446 = lda_u64(add64(v444, splat64(24u64 as u64)), v438);
							v447 = (l64(v441)[first(&v438)] as u64);
							v448 = (l64(v446)[first(&v438)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v438, v447, v448);
							break 'b55;
						}
					} else {
						break 'b55;
					}
				}
				'b66: {
					v426 = lda_u32(v139, v136);
					v430 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v426.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v431 = and_r(v136, v430);
					v432 = any(&v431);
					if v432 {
						v479 = add64(v88, splat64(0u64 as u64));
						v480 = lda_u32(v479, v431);
						v481 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v431, v65, v480);
						v483 = lda_u32(add64(v481, splat64(324u64 as u64)), v431);
						v485 = lda_u32(add64(v94, splat64(12u64 as u64)), v431);
						v489 = add_r(v483, mul_r(splat(128u32 as u32), add_r(mul_r(v485, splat(8u32 as u32)), splat(5u32 as u32))));
						(v500, v501) = (v431, splat(0u32 as u32));
						'l65: loop {
							'b75: {
								v502 = any(&v500);
								if v502 {
									v518 = clt_r(v501, splat(32u32 as u32));
									v519 = and_r(v500, v518);
									v520 = any(&v519);
									if v520 {
										v524 = lda_u32(add64(v88, splat64(28u64 as u64)), v519);
										v525 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v519, v65, v524);
										v526 = mul_r(splat(4u32 as u32), v501);
										v529 = add64(v525, cat_w(add_r(splat(344u32 as u32), v526), R([vdupq_n_u32(0); 2])));
										v530 = lda_u32(v479, v519);
										v531 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v519, v65, v530);
										v535 = lda_u32(add64(v531, cat_w(add_r(v489, v526), R([vdupq_n_u32(0); 2]))), v519);
										sta_u32(v529, v519, v535);
										v537 = bic_r(v519, v135);
										v538 = any(&v537);
										if v538 {
											v542 = bsl_r(v537, add_r(v501, splat(1u32 as u32)), v501);
											(v500, v501) = (v537, v542);
											continue 'l65;
										} else {
											break 'b75;
										}
									} else {
										break 'b75;
									}
								} else {
									break 'b75;
								}
							}
							v504 = bic_r(v431, v135);
							v505 = add64(v88, splat64(28u64 as u64));
							v506 = lda_u32(v505, v504);
							v507 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v504, v65, v506);
							v508 = (((base_on(&v504, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v509 = lda_u32(v505, v504);
							v510 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v504, v508, v509);
							v512 = lda_u64(add64(v510, splat64(24u64 as u64)), v504);
							v513 = (l64(v507)[first(&v504)] as u64);
							v514 = (l64(v512)[first(&v504)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v504, v513, v514);
							break 'b66;
						}
					} else {
						break 'b66;
					}
				}
				'b77: {
					v492 = lda_u32(v139, v136);
					v496 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v492.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v497 = and_r(v136, v496);
					v498 = any(&v497);
					if v498 {
						v545 = add64(v88, splat64(0u64 as u64));
						v546 = lda_u32(v545, v497);
						v547 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v497, v65, v546);
						v549 = lda_u32(add64(v547, splat64(324u64 as u64)), v497);
						v551 = lda_u32(add64(v94, splat64(12u64 as u64)), v497);
						v555 = add_r(v549, mul_r(splat(128u32 as u32), add_r(mul_r(v551, splat(8u32 as u32)), splat(6u32 as u32))));
						(v566, v567) = (v497, splat(0u32 as u32));
						'l76: loop {
							'b86: {
								v568 = any(&v566);
								if v568 {
									v584 = clt_r(v567, splat(32u32 as u32));
									v585 = and_r(v566, v584);
									v586 = any(&v585);
									if v586 {
										v590 = lda_u32(add64(v88, splat64(32u64 as u64)), v585);
										v591 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v585, v65, v590);
										v592 = mul_r(splat(4u32 as u32), v567);
										v595 = add64(v591, cat_w(add_r(splat(344u32 as u32), v592), R([vdupq_n_u32(0); 2])));
										v596 = lda_u32(v545, v585);
										v597 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v585, v65, v596);
										v601 = lda_u32(add64(v597, cat_w(add_r(v555, v592), R([vdupq_n_u32(0); 2]))), v585);
										sta_u32(v595, v585, v601);
										v603 = bic_r(v585, v135);
										v604 = any(&v603);
										if v604 {
											v608 = bsl_r(v603, add_r(v567, splat(1u32 as u32)), v567);
											(v566, v567) = (v603, v608);
											continue 'l76;
										} else {
											break 'b86;
										}
									} else {
										break 'b86;
									}
								} else {
									break 'b86;
								}
							}
							v570 = bic_r(v497, v135);
							v571 = add64(v88, splat64(32u64 as u64));
							v572 = lda_u32(v571, v570);
							v573 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v570, v65, v572);
							v574 = (((base_on(&v570, (v65 as u64)) as u64)) as *const u64).read_unaligned();
							v575 = lda_u32(v571, v570);
							v576 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v570, v574, v575);
							v578 = lda_u64(add64(v576, splat64(24u64 as u64)), v570);
							v579 = (l64(v573)[first(&v570)] as u64);
							v580 = (l64(v578)[first(&v570)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v570, v579, v580);
							break 'b77;
						}
					} else {
						break 'b77;
					}
				}
				v558 = lda_u32(v139, v136);
				v562 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v558.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
				v563 = and_r(v136, v562);
				v564 = any(&v563);
				if v564 {
					v611 = add64(v88, splat64(0u64 as u64));
					v612 = lda_u32(v611, v563);
					v613 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v563, v65, v612);
					v615 = lda_u32(add64(v613, splat64(324u64 as u64)), v563);
					v617 = lda_u32(add64(v94, splat64(12u64 as u64)), v563);
					v621 = add_r(v615, mul_r(splat(128u32 as u32), add_r(mul_r(v617, splat(8u32 as u32)), splat(7u32 as u32))));
					(v624, v625) = (v563, splat(0u32 as u32));
					'l87: loop {
						'b94: {
							v626 = any(&v624);
							if v626 {
								v642 = clt_r(v625, splat(32u32 as u32));
								v643 = and_r(v624, v642);
								v644 = any(&v643);
								if v644 {
									v648 = lda_u32(add64(v88, splat64(36u64 as u64)), v643);
									v649 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v643, v65, v648);
									v650 = mul_r(splat(4u32 as u32), v625);
									v653 = add64(v649, cat_w(add_r(splat(344u32 as u32), v650), R([vdupq_n_u32(0); 2])));
									v654 = lda_u32(v611, v643);
									v655 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v643, v65, v654);
									v659 = lda_u32(add64(v655, cat_w(add_r(v621, v650), R([vdupq_n_u32(0); 2]))), v643);
									sta_u32(v653, v643, v659);
									v661 = bic_r(v643, v135);
									v662 = any(&v661);
									if v662 {
										v666 = bsl_r(v661, add_r(v625, splat(1u32 as u32)), v625);
										(v624, v625) = (v661, v666);
										continue 'l87;
									} else {
										break 'b94;
									}
								} else {
									break 'b94;
								}
							} else {
								break 'b94;
							}
						}
						v628 = bic_r(v563, v135);
						v629 = add64(v88, splat64(36u64 as u64));
						v630 = lda_u32(v629, v628);
						v631 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v628, v65, v630);
						v632 = (((base_on(&v628, (v65 as u64)) as u64)) as *const u64).read_unaligned();
						v633 = lda_u32(v629, v628);
						v634 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v628, v632, v633);
						v636 = lda_u64(add64(v634, splat64(24u64 as u64)), v628);
						v637 = (l64(v631)[first(&v628)] as u64);
						v638 = (l64(v636)[first(&v628)] as u64);
						i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v628, v637, v638);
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
		ic146203bdd58b31e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v11, a0, a1, a2, v59, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `sk_register`, called.
pub(super) unsafe fn id14e11fdca2fcf95(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u8;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v29: u64;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v20: R<2>;
	let mut v48: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u8;
	(v12, v13, v14, v15) = (v1, splat(32u32 as u32), splat(v10 as u32), v5);
	'l1: loop {
		'b6: {
			v16 = any(&v12);
			if v16 {
				v24 = cgt_r(v13, splat(0u32 as u32));
				v25 = and_r(v12, v24);
				v26 = any(&v25);
				if v26 {
					v29 = a0.wrapping_add(51536u64);
					v32 = sub_r(add_r(mul_r(a1, splat(32u32 as u32)), v13), splat(1u32 as u32));
					v36 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v25, v32), 4);
					v38 = cgt_r(v36, splat(0u32 as u32));
					v39 = and_r(v25, v38);
					v41 = bsl_r(v39, and_r(v13, splat(0xff)), v14);
					v42 = orr_r(v15, v39);
					v43 = bic_r(v25, v42);
					v44 = any(&v43);
					if v44 {
						v48 = bsl_r(v43, sub_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14, v15) = (v43, v48, v41, v42);
						continue 'l1;
					} else {
						(v18, v19) = (v42, v41);
						break 'b6;
					}
				} else {
					(v18, v19) = (v15, v14);
					break 'b6;
				}
			} else {
				(v18, v19) = (v15, v14);
				break 'b6;
			}
		}
		v20 = bic_r(v1, v18);
		return bsl_r(v20, splat(0u8 as u32), v19);
	}
}

/// `digest_before`, called.
pub(super) unsafe fn id15449ab32951132(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v32: u64;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v13 = (((a1 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v19 = (((v12.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v21 = ceq_r(a2, splat(v19 as u32));
		v22 = and_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			v32 = (((v13.wrapping_add(((v15.wrapping_add(8u32.wrapping_mul(v19.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0))) as u64))) as u64)) as *const u64).read_unaligned();
			(v35, v36) = (v22, v32);
			break 'b3;
		} else {
			(v35, v36) = (v5, v10);
			break 'b3;
		}
	}
	'b6: {
		v37 = bic_r(v1, v35);
		v38 = any(&v37);
		if v38 {
			v42 = add_r(splat(v15 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-6))))));
			v45 = ld_u64((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v37, v42), 1);
			v47 = add_r(splat(v17 as u32), mul_r(splat(8u32 as u32), a2));
			v50 = ld_u64((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v37, v47), 1);
			v52 = bsl_w(v37, add64(v45, v50), splat64(v36 as u64));
			v55 = v52;
			break 'b6;
		} else {
			v55 = splat64(v36 as u64);
			break 'b6;
		}
	}
	return v55;
}

/// `drop_parts_header_inner`, called.
pub(super) unsafe fn id17058ccbd205fba(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v110: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u64;
	v6 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 37376);
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v6, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v6, v95);
		v97 = bic_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((((v110.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v116 = v64.wrapping_add(8u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v117);
				v120 = (((v67.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v122 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, ((v120 as u32)));
				ifc2f35ed6fb87714(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v118, v122);
				v124 = (((v116 as u64)) as *const u32).read_unaligned();
				v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v124);
				v126 = (((v50 as u64)) as *const u64).read_unaligned();
				v127 = (((v116 as u64)) as *const u32).read_unaligned();
				v128 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v126, v127);
				v130 = (((v128.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v125, v130);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_retract_header_items_inner`, called.
pub(super) unsafe fn id1a4e74f0e528186(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<2>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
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
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v99);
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
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 2])), v117);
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
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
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
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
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
							v163 = (words2(v161)[first(&v99)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i7de55ac974dd861f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `k0_pass_docs`'s chunk of every lane.
pub(super) unsafe fn id1abcf344ad5f3fb(cx: Cx) {
	let mut v11: R<2>;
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
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v63: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v77: u32;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v125: u64;
	let mut v130: u32;
	let mut v131: bool;
	let mut v145: R<2>;
	let mut v142: u32;
	let mut v143: bool;
	let mut v136: u32;
	let mut v137: bool;
	let mut v146: bool;
	let mut v154: R<2>;
	let mut v150: u32;
	let mut v152: R<2>;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u64;
	let mut v184: bool;
	let mut v162: u32;
	let mut v156: i32;
	let mut v158: R<2>;
	let mut v188: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v196: R<4>;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: R<4>;
	let mut v203: R<4>;
	let mut v205: u32;
	let mut v207: R<4>;
	let mut v209: R<4>;
	let mut v222: R<2>;
	let mut v223: u32;
	let mut v224: R<2>;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v217: R<4>;
	let mut v220: u32;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v225: R<4>;
	let mut v227: u32;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<4>;
	let mut v233: R<4>;
	let mut v236: R<4>;
	let mut v237: R<2>;
	let mut v243: u64;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v266: bool;
	let mut v254: u32;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v268: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: u32;
	let mut v291: R<2>;
	let mut v294: u32;
	let mut v301: u32;
	let mut v296: u32;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v316: R<2>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v317: u32;
	let mut v335: R<2>;
	'b5: {
		v11 = R([vdupq_n_u32(u32::MAX); 2]);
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
		v57 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v59 = (((v15.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v15 as u64)) as *const u32).read_unaligned();
		if ((v39 != 0)) {
			v63 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v67 = (((v39.wrapping_add((((v40 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v63 >= v67)) {
				return;
			} else {
				v72 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v77 = (((v39.wrapping_add((((v40.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v72 >= v77)) {
					return;
				} else {
					v81 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v86 = (((v39.wrapping_add((((v40.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v81 >= v86)) {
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
	v91 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v92 = iota(cx.lid0);
	v93 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v94 = (cx.fp as u64 + 16896);
	v95 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v11, v12, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38);
	v97 = (cx.fp as u64 + 59392);
	{ let f = [(v97 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v95 as u64) as *mut u8, 176); }
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v94 as u64) as *mut u8, 176); }
	v100 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v11, v17, v15, v91);
	if ((v100 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v104 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v11, v17, v15, v100);
			v108 = v13.wrapping_add((((v100.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v111 = v14.wrapping_add(((v100.wrapping_mul(v59) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = v16.wrapping_add(v117);
			v119 = v17.wrapping_add(v117);
			v120 = v91.wrapping_sub(v104);
			v121 = ceq_r(v92, splat(0u32 as u32));
			v122 = v121;
			v123 = any(&v122);
			if v123 {
				'b17: {
					v125 = v44.wrapping_add(0u64);
					v130 = (((v118.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v131 = (v120 >= v130);
					if v131 {
						v145 = splat(if v131 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v142 = (((v119.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v143 = (v142 != 0u32);
							if v143 {
								v154 = splat(if v143 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v150 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v152 = bsl_r(v122, splat(if ((v150 != 0u32)) { u32::MAX } else { 0 }), splat(if v143 { u32::MAX } else { 0 }));
								v154 = v152;
								break 'b24;
							}
						}
						v156 = (words2(and_r(v154, splat(1)))[first(&v122)] as i32);
						v158 = bsl_r(v122, splat(if ((v156 != 0)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
						v145 = v158;
						break 'b17;
					}
				}
				'b27: {
					v146 = (words2(v145)[first(&v122)] != 0);
					if v146 {
						v162 = 1u32;
						break 'b27;
					} else {
						v162 = 0u32;
						break 'b27;
					}
				}
				(((v125 as u64)) as *mut u32).write_unaligned(v162);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v136 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v137 = (v136 != 0u32);
		if v137 {
			return;
		} else {
			v167 = (((v108.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v168 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v11, v94, v167);
			v169 = (cx.fp as u64 + 42496);
			{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v169 as u64) as *mut u8, 176); }
			v171 = (((v111 as u64)) as *const u64).read_unaligned();
			v173 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v11, v169, ((v171 as u32)));
			v175 = (((v108.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v176 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v11, v94, v175);
			v178 = (((v173.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v184 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v11, v119, 2u32, ((420u32.wrapping_add(4u32.wrapping_mul((((v178 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v184)) {
				return;
			} else {
				'b30: {
					v188 = (v120 == 0u32);
					if v188 {
						v192 = v121;
						break 'b30;
					} else {
						v192 = splat(if v188 { u32::MAX } else { 0 });
						break 'b30;
					}
				}
				'b35: {
					v193 = v192;
					v194 = any(&v193);
					if v194 {
						v196 = fla(cx.fp as u64 + 30208, 16);
						v198 = (((v108.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v193, v94, v198);
						v200 = fla(cx.fp as u64 + 42752, 16);
						zro(at((cx.fp as u64 + 42752), iota(0), 16), &v193, 16);
						{ let i = words2(iota(0)); stj_u64(v193, splat64(v199 as u64), |j| (((cx.fp as u64 + 42752)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v203 = fla(cx.fp as u64 + 42760, 16);
						v205 = (((v199.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						{ let i = words2(iota(0)); stj_u32(v193, splat(v205 as u32), |j| (((cx.fp as u64 + 42760)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v207 = fla(cx.fp as u64 + 43520, 16);
						cpy(at((cx.fp as u64 + 43520), iota(0), 16), at((cx.fp as u64 + 42752), iota(0), 16), &v193, 16);
						v209 = fla(cx.fp as u64 + 30720, 16);
						cpy(at((cx.fp as u64 + 30720), iota(0), 16), at((cx.fp as u64 + 43520), iota(0), 16), &v193, 16);
						cpy(at((cx.fp as u64 + 30208), iota(0), 16), at((cx.fp as u64 + 30720), iota(0), 16), &v193, 16);
						if v194 {
							(v222, v223, v224) = (splat(v45 as u32), 0u32, splat(v45 as u32));
							'l36: loop {
								v225 = fla(cx.fp as u64 + 31488, 24);
								v227 = (((v176.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
								v228 = bsl_r(v193, splat(v227 as u32), v222);
								v230 = add_r(sub_r(v228, splat(6u32 as u32)), splat(v223 as u32));
								v231 = fla(cx.fp as u64 + 32256, 24);
								i30b7d711c1d566ff(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v193, v176, v230);
								v233 = fla(cx.fp as u64 + 45056, 24);
								cpy(at((cx.fp as u64 + 32256), iota(0), 24), at((cx.fp as u64 + 45056), iota(0), 24), &v193, 24);
								cpy(at((cx.fp as u64 + 31488), iota(0), 24), at((cx.fp as u64 + 32256), iota(0), 24), &v193, 24);
								v236 = i1ff7276abcbc2205(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v193, v225);
								v237 = i04868e713e2e76f2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v193, v196, v225, v236);
								v243 = v168.wrapping_add(((388u32.wrapping_add(4u32.wrapping_mul(v223.wrapping_add(3u32).checked_rem(6u32).unwrap_or(0))) as u64)));
								v245 = ceq_r(v237, splat(4294967295u32 as u32));
								v246 = and_r(v193, v245);
								v247 = bic_r(v193, v245);
								v249 = bsl_r(v247, v237, bsl_r(v246, splat(0u32 as u32), v224));
								(((v243 as u64)) as *mut u32).write_unaligned((words2(v249)[last(&v193)] as u32));
								if v194 {
									v254 = v223.wrapping_add(1u32);
									if v194 {
										if ((v254 < 6u32)) {
											(v222, v223, v224) = (v228, v254, v249);
											continue 'l36;
										} else {
											break 'b35;
										}
									} else {
										break 'b35;
									}
								} else {
									break 'b35;
								}
							}
						} else {
							break 'b35;
						}
					} else {
						break 'b35;
					}
				}
				v214 = fla(cx.fp as u64 + 30208, 168);
				v215 = fla(cx.fp as u64 + 35584, 168);
				i66f303ba4375c33f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v11, v94, v173, v176, v120);
				v217 = fla(cx.fp as u64 + 54272, 168);
				cpy(at((cx.fp as u64 + 35584), iota(0), 168), at((cx.fp as u64 + 54272), iota(0), 168), &v11, 168);
				cpy(at((cx.fp as u64 + 30208), iota(0), 168), at((cx.fp as u64 + 35584), iota(0), 168), &v11, 168);
				v220 = i9cb1736a1eabcfef(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v11, v94, v173, v120);
				(v262, v263, v264, v265) = (v11, v92, splat(v45 as u32), splat(0u32 as u32));
				'l37: loop {
					'b46: {
						v266 = any(&v262);
						if v266 {
							v275 = clt_r(v263, splat(v220 as u32));
							v276 = and_r(v262, v275);
							v277 = any(&v276);
							if v277 {
								v280 = if5138b3532a3aadd(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v276, v214, v263);
								v281 = v280;
								v282 = and_r(v276, v281);
								v283 = bic_r(v276, v281);
								v285 = bsl_r(v283, splat(0u32 as u32), bsl_r(v282, splat(1u32 as u32), v264));
								v287 = bsl_r(v276, add_r(v265, v285), v265);
								if v277 {
									v291 = bsl_r(v276, add_r(v263, splat(v93 as u32)), v263);
									(v262, v263, v264, v265) = (v276, v291, v285, v287);
									continue 'l37;
								} else {
									v268 = v287;
									break 'b46;
								}
							} else {
								v268 = v265;
								break 'b46;
							}
						} else {
							v268 = v265;
							break 'b46;
						}
					}
					'b53: {
						v269 = and_r(v92, splat(7));
						v270 = R(core::array::from_fn(|r| vshlq_u32(v92.0[r], vdupq_n_s32(-3))));
						v271 = v93.checked_div(8u32).unwrap_or(0);
						if ((v271 <= 1u32)) {
							v294 = { let v = words2(v268); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v301 = v294;
							break 'b53;
						} else {
							'b58: {
								v296 = { let v = words2(v268); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v298 = ceq_r(v269, splat(0u32 as u32));
								v299 = any(&v298);
								if v299 {
									{ let i = words2(v270); stj_u32(v298, splat(v296 as u32), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b58;
								} else {
									break 'b58;
								}
							}
							(v311, v312, v313) = (v11, v269, splat(0u32 as u32));
							'l59: loop {
								'b64: {
									v314 = any(&v311);
									if v314 {
										v321 = clt_r(v312, splat(v271 as u32));
										v322 = and_r(v311, v321);
										v323 = any(&v322);
										if v323 {
											v329 = ld_u32((0u64.wrapping_add((v44 as u64))) as *const u8, ix_on(v322, v312), 4);
											v331 = bsl_r(v322, add_r(v313, v329), v313);
											if v323 {
												v335 = bsl_r(v322, add_r(v312, splat(8u32 as u32)), v312);
												(v311, v312, v313) = (v322, v335, v331);
												continue 'l59;
											} else {
												v316 = v331;
												break 'b64;
											}
										} else {
											v316 = v313;
											break 'b64;
										}
									} else {
										v316 = v313;
										break 'b64;
									}
								}
								v317 = { let v = words2(v316); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v301 = v317;
								break 'b53;
							}
						}
					}
					if v123 {
						(((v168.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v120)) as u64))) as u64)) as *mut u32).write_unaligned(v301);
						return;
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `wv_key_hash`, called.
pub(super) unsafe fn id1f16bec8ad0d84e(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v27: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v47: R<2>;
	let mut v52: R<2>;
	let mut v31: R<2>;
	let mut v56: R<2>;
	'b4: {
		v1 = k;
		v12 = (l64(a1)[first(&v1)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v18 = eor_r(splat(2654435769u32 as u32), a0);
			(v24, v25, v26) = (v1, splat(0u32 as u32), v18);
			'l3: loop {
				'b9: {
					v27 = any(&v24);
					if v27 {
						v34 = clt_r(v25, a2);
						v35 = and_r(v24, v34);
						v36 = any(&v35);
						if v36 {
							v42 = lda_u64(add64(a1, mul64(cat_w(v25, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v35);
							v43 = v42;
							v47 = bsl_r(v35, mul_r(eor_r(v26, (lo::<2, 4>(v43))), splat(2246822519u32 as u32)), v26);
							v52 = bsl_r(v35, mul_r(eor_r(v47, (lo::<2, 4>(shr64(v43, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v26);
							if v36 {
								v56 = bsl_r(v35, add_r(v25, splat(1u32 as u32)), v25);
								(v24, v25, v26) = (v35, v56, v52);
								continue 'l3;
							} else {
								v29 = v52;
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
				v31 = eor_r(v29, R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v22 = v31;
				break 'b4;
			}
		} else {
			v20 = i6cfb881123c68b45(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, v12, a2);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `wv_put`, called.
pub(super) unsafe fn id224f8a7cf1374fe(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v57: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v104: R<2>;
	v2 = k;
	v10 = 0u32;
	v18 = (l64(a0)[first(&v2)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = (l64(a2)[first(&v2)] as u64);
	v24 = eq64(a2, splat64(v22 as u64));
	v25 = bic_r(v2, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		v29 = add64(a0, splat64(324u64 as u64));
		v30 = lda_u32(v29, v2);
		v32 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
		v36 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v32, a3), splat(0u32 as u32))));
		(v40, v41, v42, v43, v44) = (v2, splat(0u32 as u32), splat(v10 as u32), splat(v10 as u32), splat(v10 as u32));
		'l3: loop {
			'b8: {
				v45 = any(&v40);
				if v45 {
					v68 = clt_r(v41, v30);
					v69 = and_r(v40, v68);
					v70 = any(&v69);
					if v70 {
						'b13: {
							v76 = add64(a2, cat_w(add_r(v36, mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 2])));
							v78 = ceq_r(v41, splat(3u32 as u32));
							v79 = and_r(v69, v78);
							v80 = bic_r(v69, v78);
							v81 = bsl_r(v79, splat(0u32 as u32), v42);
							v82 = any(&v80);
							if v82 {
								v85 = lda_u32(v29, v80);
								v86 = bsl_r(v80, v85, v43);
								v91 = bsl_r(v80, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, a1), v41))), v44);
								v94 = lda_u32(add64(a0, cat_w(v91, R([vdupq_n_u32(0); 2]))), v80);
								v95 = bsl_r(v80, v94, v81);
								(v98, v99, v100) = (v95, v86, v91);
								break 'b13;
							} else {
								(v98, v99, v100) = (v81, v43, v44);
								break 'b13;
							}
						}
						sta_u32(v76, v69, v98);
						if v70 {
							v104 = bsl_r(v69, add_r(v41, splat(1u32 as u32)), v41);
							(v40, v41, v42, v43, v44) = (v69, v104, v98, v99, v100);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v49 = add64(a2, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
			v50 = lda_u32(v29, v2);
			v57 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v50, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			sta_u32(v49, v2, mul_r(v57, a4));
			v63 = cne_r(a5, splat(4294967295u32 as u32));
			v64 = and_r(v2, v63);
			v65 = any(&v64);
			if v65 {
				sta_u32(add64(a2, cat_w(add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5))), R([vdupq_n_u32(0); 2]))), v64, a6);
				return ;
			} else {
				return ;
			}
		}
	} else {
		i6e527249f8034f58(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, v22, a3, a4, a5, a6);
		return ;
	}
}

/// `clif_bloom_hash`, called.
pub(super) unsafe fn id2275f79c83e4f82(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<4> {
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	v9 = lo::<2, 4>(a2);
	v11 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v14 = eor_r(v9, mul_r(v11, splat(((18446744072069020081u64 as u32)) as u32)));
	v16 = eor_r(v14, R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = mul_r(v16, splat(((18446744071661406827u64 as u32)) as u32));
	v20 = eor_r(v18, R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v22 = mul_r(v20, splat(((18446744072681074229u64 as u32)) as u32));
	v24 = eor_r(v22, R(core::array::from_fn(|r| vshlq_u32(v22.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v25 = mul_r(v24, splat(668265263u32 as u32));
	v27 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v28 = cat_w(v24, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v27, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v28);
}

/// `wv_xany`, called.
pub(super) unsafe fn id22ef8b6d7483954(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: u32;
	let mut v42: u32;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	'b5: {
		v3 = k;
		v16 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v23 = add_r(a1, splat(4u32 as u32));
		v26 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v3, v23), 1);
		v27 = i78fd414b0a711999(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v3, v16, v26);
		v29 = ceq_r(v27, splat(4294967295u32 as u32));
		v30 = and_r(v3, v29);
		v31 = bic_r(v3, v30);
		v32 = any(&v31);
		if v32 {
			v35 = (((v20.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v42 = (((v20.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v35.wrapping_mul(v22).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v44 = id6dd871ee9ff61cb(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v31, a0, v27, a2, ((v42 as i32)));
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = and_r(v31, v46);
			v48 = orr_r(v30, v47);
			v49 = bic_r(v31, v48);
			v50 = any(&v49);
			if v50 {
				v55 = fla(cx.fp as u64 + 9984, 368);
				v56 = fla(cx.fp as u64 + 21760, 368);
				if591bf01b5c3752d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v49, a0, a1, v27, v44);
				v58 = fla(cx.fp as u64 + 69120, 368);
				cpy(at((cx.fp as u64 + 21760), iota(0), 368), at((cx.fp as u64 + 69120), iota(0), 368), &v49, 368);
				cpy(at((cx.fp as u64 + 9984), iota(0), 368), at((cx.fp as u64 + 21760), iota(0), 368), &v49, 368);
				v61 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v49, v55);
				(v64, v65, v66, v67) = (v49, v61, splat(if false { u32::MAX } else { 0 }), v48);
				'l6: loop {
					'b11: {
						v68 = any(&v64);
						if v68 {
							v76 = cne_r(v65, splat(4294967295u32 as u32));
							v77 = and_r(v64, v76);
							v78 = any(&v77);
							if v78 {
								v81 = i827be7d53dc42ba1(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v77, a0, a1, v27, v44, v65);
								v82 = v81;
								v83 = and_r(v77, v82);
								v84 = bsl_r(v83, splat(if true { u32::MAX } else { 0 }), v66);
								v85 = orr_r(v67, v83);
								v86 = bic_r(v77, v85);
								v87 = any(&v86);
								if v87 {
									v90 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v86, v55);
									v91 = bsl_r(v86, v90, v65);
									(v64, v65, v66, v67) = (v86, v91, v84, v85);
									continue 'l6;
								} else {
									(v70, v71) = (v85, v84);
									break 'b11;
								}
							} else {
								(v70, v71) = (v67, v66);
								break 'b11;
							}
						} else {
							(v70, v71) = (v67, v66);
							break 'b11;
						}
					}
					v72 = bic_r(v49, v70);
					v73 = bsl_r(v72, splat(if false { u32::MAX } else { 0 }), v71);
					v53 = v73;
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v53;
}

