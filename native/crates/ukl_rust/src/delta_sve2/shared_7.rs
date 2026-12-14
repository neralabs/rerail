//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `probe_price`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i121134ae857bf41b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u32) -> R<4> {
	let mut v3: R<2>;
	let mut v19: i32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v35: R<4>;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v47: u64;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v77: bool;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v104: R<4>;
	let mut v106: u32;
	v3 = k;
	v19 = 0i32;
	v20 = 0u64;
	v21 = 0u32;
	v22 = false;
	(v24, v25, v26, v27, v28, v29, v30, v31, v32) = (v3, a1, 0u32, splat64(v20 as u64), splat(v21 as u32), splat(v21 as u32), splat(v21 as u32), splat(if v22 { u32::MAX } else { 0 }), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v33 = any(&v24);
			if v33 {
				v37 = cne_r(v25, splat(4294967295u32 as u32));
				v40 = and_r(v37, splat(if ((v26 < 65u32)) { u32::MAX } else { 0 }));
				v41 = and_r(v24, v40);
				v42 = any(&v41);
				if v42 {
					'b11: {
						v45 = fla((fp as u64).wrapping_add(7168), 80);
						v46 = (fp as u64).wrapping_add(7168);
						v47 = (fp as u64).wrapping_add(22016);
						ib96f4408062a99c9(cx, fp.wrapping_add(13312), v41, a0, v25, v46.wrapping_sub(v47));
						v51 = ld_u64(((fp as u64).wrapping_add(7168).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v53 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(44u64)) as *const u8, iota(0), 80);
						v55 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v57 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v59 = cne_r(ld_u8(((fp as u64).wrapping_add(7168).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
						v60 = bsl_w(v41, v51, v27);
						v61 = bsl_r(v41, v53, v28);
						v62 = bsl_r(v41, v55, v29);
						v63 = bsl_r(v41, v57, v30);
						v64 = bsl_r(v41, v59, v31);
						v66 = (((a2 as u32)) & 15u32);
						v67 = v64;
						v68 = and_r(v41, v67);
						v69 = bic_r(v41, v67);
						v70 = any(&v68);
						if v70 {
							'b12: {
								v73 = (a3 > 0u32);
								if v73 {
									v83 = lda_u64(add64(v60, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v66)) as u64)) as u64)), v68);
									v85 = bsl_r(v68, ne64(v83, splat64(0u64 as u64)), splat(if v73 { u32::MAX } else { 0 }));
									v88 = v85;
									break 'b12;
								} else {
									v88 = splat(if v73 { u32::MAX } else { 0 });
									break 'b12;
								}
							}
							v89 = and_r(v88, splat(1));
							v76 = v89;
							break 'b11;
						} else {
							v76 = splat(v19 as u32);
							break 'b11;
						}
					}
					'b15: {
						v77 = any(&v69);
						if v77 {
							v91 = i93eae3c0eb9d9b26(cx, fp.wrapping_add(13312), v69, v45, splat64(a2 as u64), splat(a3 as u32));
							v93 = bsl_r(v69, and_r(v91, splat(1)), v76);
							v96 = v93;
							break 'b15;
						} else {
							v96 = v76;
							break 'b15;
						}
					}
					v98 = cne_r(v96, R([vdupq_n_u32(0); 2]));
					v99 = bic_r(v41, v98);
					v104 = bsl_w(v41, add64(v32, bsl_w(v99, cat_w(sub_r(v62, v61), R([vdupq_n_u32(0); 2])), splat64(1u64 as u64))), v32);
					if v42 {
						v106 = v26.wrapping_add(1u32);
						(v24, v25, v26, v27, v28, v29, v30, v31, v32) = (v41, v63, v106, v60, v61, v62, v63, v64, v104);
						continue 'l1;
					} else {
						v35 = v104;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `wv_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i122cf8c6e4b9b30c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v15: u32;
	let mut v28: u32;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v161: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v305: R<2>;
	'b5: {
		v2 = k;
		v15 = 0u32;
		v28 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v28 as u32), a3), splat(0u32 as u32))));
		v35 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v32), 1);
		v36 = i15e3c223888abed2(cx, fp.wrapping_add(3584), v2, a0, v35, a4);
		v38 = add64(splat64(a0 as u64), cat_w(v36, R([vdupq_n_u32(0); 2])));
		v39 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v36), 1);
		v40 = ceq_r(v39, splat(6u32 as u32));
		v44 = ceq_r(orr_r(v40, ceq_r(v39, splat(8u32 as u32))), R([vdupq_n_u32(0); 2]));
		v45 = and_r(v2, v44);
		v46 = bic_r(v2, v45);
		v47 = any(&v46);
		if v47 {
			v49 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v46, v36), 1);
			v51 = ceq_r(v49, splat(8u32 as u32));
			v52 = and_r(v46, v51);
			v53 = bsl_r(v52, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
			v54 = orr_r(v45, v52);
			v55 = bic_r(v46, v54);
			v56 = any(&v55);
			if v56 {
				'b8: {
					v61 = id6147b2fc718d4f0(cx, fp.wrapping_add(3584), v55, a0, v36);
					v62 = v61;
					v63 = and_r(v55, v62);
					v64 = any(&v63);
					if v64 {
						v67 = icf7b1dc75a19af66(cx, fp.wrapping_add(3584), v63, a0, v35);
						v69 = bsl_r(v63, cne_r(v67, splat(0u32 as u32)), v61);
						v72 = v69;
						break 'b8;
					} else {
						v72 = v61;
						break 'b8;
					}
				}
				'b13: {
					v73 = v72;
					v74 = and_r(v55, v73);
					v75 = any(&v74);
					if v75 {
						'b14: {
							v77 = add_r(v36, splat(4u32 as u32));
							v80 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v74, v77), 1);
							v83 = i99181a855574700e(cx, fp.wrapping_add(3584), v74, a1, add_r(sub_r(v80, splat(1u32 as u32)), splat(0u32 as u32)));
							v84 = ceq_r(v83, splat(4294967295u32 as u32));
							v85 = v84;
							v86 = bic_r(v74, v85);
							v87 = any(&v86);
							if v87 {
								v99 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v83), splat(4u32 as u32))));
								v102 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v86, v99), 1);
								v104 = bsl_r(v86, ceq_r(v102, splat(4294967295u32 as u32)), v84);
								v107 = v104;
								break 'b14;
							} else {
								v107 = v84;
								break 'b14;
							}
						}
						v108 = v107;
						v109 = and_r(v74, v108);
						v110 = bsl_r(v109, splat(4294967293u32 as u32), v53);
						v111 = orr_r(v54, v109);
						v112 = bic_r(v74, v111);
						v113 = any(&v112);
						if v113 {
							'b24: {
								v118 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v83), splat(4u32 as u32))));
								v121 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v112, v118), 1);
								v124 = ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v121.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) }), splat(a5 as u32));
								v125 = and_r(v112, v124);
								v126 = bic_r(v112, v124);
								v127 = any(&v125);
								if v127 {
									v130 = and_r(v121, splat(7));
									v133 = v130;
									break 'b24;
								} else {
									v133 = splat(v15 as u32);
									break 'b24;
								}
							}
							v135 = bsl_r(v112, bsl_r(v126, splat(4294967295u32 as u32), v133), v110);
							v136 = orr_r(v111, v112);
							(v90, v91, v92) = (v136, v121, v135);
							break 'b13;
						} else {
							(v90, v91, v92) = (v111, splat(v15 as u32), v110);
							break 'b13;
						}
					} else {
						(v90, v91, v92) = (v54, splat(v15 as u32), v53);
						break 'b13;
					}
				}
				v93 = bic_r(v55, v90);
				v94 = any(&v93);
				if v94 {
					'b23: {
						v138 = icf7b1dc75a19af66(cx, fp.wrapping_add(3584), v93, a0, v35);
						v140 = ceq_r(v138, splat(0u32 as u32));
						v141 = and_r(v93, v140);
						v142 = bic_r(v93, v140);
						v143 = any(&v141);
						if v143 {
							v147 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
							v149 = add_r(splat(v147 as u32), mul_r(splat(4u32 as u32), v35));
							v152 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v141, v149), 1);
							v153 = add_r(v152, splat(44u32 as u32));
							v156 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v141, v153), 1);
							v157 = bsl_r(v141, v156, v91);
							v160 = v157;
							break 'b23;
						} else {
							v160 = v91;
							break 'b23;
						}
					}
					'b29: {
						v161 = any(&v142);
						if v161 {
							'b30: {
								v163 = add_r(v36, splat(4u32 as u32));
								v166 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v142, v163), 1);
								v167 = i99181a855574700e(cx, fp.wrapping_add(3584), v142, a1, v166);
								v168 = bsl_r(v142, v167, splat(4294967295u32 as u32));
								v169 = ceq_r(v168, splat(4294967295u32 as u32));
								v170 = v169;
								v171 = bic_r(v142, v170);
								v172 = any(&v171);
								if v172 {
									v185 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v168), splat(4u32 as u32))));
									v188 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v171, v185), 1);
									v190 = bsl_r(v171, ceq_r(v188, splat(4294967295u32 as u32)), v169);
									v193 = v190;
									break 'b30;
								} else {
									v193 = v169;
									break 'b30;
								}
							}
							v194 = v193;
							v195 = and_r(v142, v194);
							v196 = bsl_r(v195, splat(4294967293u32 as u32), v92);
							v197 = orr_r(v90, v195);
							v198 = bic_r(v142, v197);
							v199 = any(&v198);
							if v199 {
								v204 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v168), splat(4u32 as u32))));
								v207 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v198, v204), 1);
								v208 = bsl_r(v198, v207, v160);
								(v175, v176, v177, v178) = (v197, v208, v196, v168);
								break 'b29;
							} else {
								(v175, v176, v177, v178) = (v197, v160, v196, v168);
								break 'b29;
							}
						} else {
							(v175, v176, v177, v178) = (v90, v160, v92, splat(4294967295u32 as u32));
							break 'b29;
						}
					}
					v179 = bic_r(v93, v175);
					v180 = any(&v179);
					if v180 {
						v211 = ceq_r(v176, splat(4294967295u32 as u32));
						v212 = v211;
						v213 = bic_r(v179, v212);
						v217 = orr_r(v211, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v176.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) }), splat(a5 as u32)));
						v218 = and_r(v179, v217);
						v219 = bsl_r(v218, splat(4294967295u32 as u32), v177);
						v220 = orr_r(v175, v218);
						v221 = bic_r(v179, v220);
						v222 = any(&v221);
						if v222 {
							'b39: {
								v225 = cne_r(v178, splat(4294967295u32 as u32));
								v226 = v225;
								v227 = and_r(v221, v226);
								v228 = any(&v227);
								if v228 {
									v231 = add_r(v36, splat(12u32 as u32));
									v234 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v227, v231), 1);
									v237 = bsl_r(v227, cne_r(and_r(v234, splat(16777216u32 as u32)), splat(0u32 as u32)), v225);
									v240 = v237;
									break 'b39;
								} else {
									v240 = v225;
									break 'b39;
								}
							}
							'b42: {
								v241 = v240;
								v242 = and_r(v221, v241);
								v243 = any(&v242);
								if v243 {
									v245 = icf7b1dc75a19af66(cx, fp.wrapping_add(5120), v242, a0, v35);
									v246 = ceq_r(v245, splat(0u32 as u32));
									v248 = orr_r(v246, ceq_r(v245, splat(5u32 as u32)));
									v250 = orr_r(v248, ceq_r(v245, splat(6u32 as u32)));
									v252 = orr_r(v250, ceq_r(v245, splat(10u32 as u32)));
									v256 = bsl_r(v242, ceq_r(orr_r(v252, ceq_r(v245, splat(11u32 as u32))), R([vdupq_n_u32(0); 2])), v240);
									v259 = v256;
									break 'b42;
								} else {
									v259 = v240;
									break 'b42;
								}
							}
							'b47: {
								v260 = v259;
								v261 = and_r(v221, v260);
								v262 = any(&v261);
								if v262 {
									'b48: {
										v267 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v178), splat(7u32 as u32))));
										v270 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v261, v267), 1);
										v272 = ceq_r(v270, splat(4294967295u32 as u32));
										v273 = bic_r(v261, v272);
										v274 = any(&v273);
										if v274 {
											v285 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v270), splat(4u32 as u32))));
											v288 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v273, v285), 1);
											v289 = bsl_r(v273, v288, splat(4294967295u32 as u32));
											v292 = v289;
											break 'b48;
										} else {
											v292 = splat(4294967295u32 as u32);
											break 'b48;
										}
									}
									v293 = ceq_r(v292, splat(4294967295u32 as u32));
									v294 = v293;
									v295 = bic_r(v261, v294);
									v299 = orr_r(v293, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v292.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) }), splat(a5 as u32)));
									v300 = and_r(v261, v299);
									v301 = bsl_r(v300, splat(4294967292u32 as u32), v219);
									v302 = orr_r(v220, v300);
									(v277, v278) = (v302, v301);
									break 'b47;
								} else {
									(v277, v278) = (v220, v219);
									break 'b47;
								}
							}
							v279 = bic_r(v221, v277);
							v280 = any(&v279);
							if v280 {
								v305 = bsl_r(v279, and_r(v176, splat(7)), v278);
								v59 = v305;
								break 'b5;
							} else {
								v59 = v278;
								break 'b5;
							}
						} else {
							v59 = v219;
							break 'b5;
						}
					} else {
						v59 = v177;
						break 'b5;
					}
				} else {
					v59 = v92;
					break 'b5;
				}
			} else {
				v59 = v53;
				break 'b5;
			}
		} else {
			v59 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v59;
}

/// `merge_stats`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i125e22a154cf401a(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i07bc2ac7424578e0(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `sk_reading`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i127d4b346f251c2a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64) -> R<2> {
	let mut v8: R<2>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v71: u32;
	let mut v79: R<4>;
	let mut v80: u32;
	let mut v103: R<4>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v115: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v145: R<2>;
	let mut v146: u64;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v141: bool;
	let mut v149: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v197: R<4>;
	let mut v206: R<2>;
	let mut v207: u64;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<4>;
	let mut v172: R<4>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v212: bool;
	let mut v204: bool;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v180: u64;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<4>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v430: u64;
	let mut v435: R<2>;
	let mut v231: R<4>;
	let mut v232: bool;
	let mut v217: R<2>;
	let mut v219: R<4>;
	let mut v279: R<2>;
	let mut v280: u64;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v285: bool;
	let mut v277: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<4>;
	let mut v290: R<4>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v255: R<4>;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v308: R<4>;
	let mut v309: R<4>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v322: R<4>;
	let mut v325: R<4>;
	let mut v326: bool;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v348: R<2>;
	let mut v349: u64;
	let mut v350: R<4>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<4>;
	let mut v344: R<4>;
	let mut v329: u64;
	let mut v353: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v261: u64;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v370: R<4>;
	let mut v371: bool;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v399: R<4>;
	let mut v401: R<4>;
	let mut v402: R<4>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v411: R<4>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v394: R<4>;
	let mut v396: u64;
	'b5: {
		v8 = k;
		v24 = fla((fp as u64).wrapping_add(1024), 24);
		stj_u64(v8, splat64(a0 as u64), |j| (((fp as u64).wrapping_add(1024)).wrapping_add(j as u64 * 24)) as *mut u8);
		v26 = fla((fp as u64).wrapping_add(1032), 24);
		stj_u32(v8, a1, |j| (((fp as u64).wrapping_add(1032)).wrapping_add(j as u64 * 24)) as *mut u8);
		v28 = fla((fp as u64).wrapping_add(1036), 24);
		stj_u32(v8, a2, |j| (((fp as u64).wrapping_add(1036)).wrapping_add(j as u64 * 24)) as *mut u8);
		v30 = fla((fp as u64).wrapping_add(1040), 24);
		stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1040)).wrapping_add(j as u64 * 24)) as *mut u8);
		v32 = i27fd87be1b1503fc(cx, fp.wrapping_add(5632), v8, v24);
		v35 = cne_r(v32, splat(1u32 as u32));
		v36 = and_r(v8, v35);
		v37 = bic_r(v8, v36);
		v38 = any(&v37);
		if v38 {
			'b7: {
				v40 = i27fd87be1b1503fc(cx, fp.wrapping_add(5632), v37, v24);
				v41 = v40;
				v42 = i5740f8d3392670c0(cx, fp.wrapping_add(5632), v37, v24);
				if v38 {
					(v47, v48, v49) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
					'l6: loop {
						v50 = i27fd87be1b1503fc(cx, fp.wrapping_add(5632), v37, v24);
						v51 = v50;
						v53 = cgt_r(v51, splat(40u32 as u32));
						v54 = bic_r(v37, v53);
						v59 = add64(v47, bsl_w(v54, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(splat(40u32 as u32), v51), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64)));
						v61 = ceq_r(v51, splat(0u32 as u32));
						v62 = bic_r(v37, v61);
						v64 = add_r(v48, bsl_r(v62, splat(0u32 as u32), splat(1u32 as u32)));
						if v38 {
							v71 = v49.wrapping_add(1u32);
							if v38 {
								if ((v71 < 256u32)) {
									(v47, v48, v49) = (v59, v64, v71);
									continue 'l6;
								} else {
									(v66, v67) = (v59, v64);
									break 'b7;
								}
							} else {
								(v66, v67) = (v59, v64);
								break 'b7;
							}
						} else {
							(v66, v67) = (v59, v64);
							break 'b7;
						}
					}
				} else {
					(v66, v67) = (splat64(0u64 as u64), splat(0u32 as u32));
					break 'b7;
				}
			}
			'b15: {
				if v38 {
					(v79, v80) = (splat64(0u64 as u64), 0u32);
					'l14: loop {
						v81 = i5740f8d3392670c0(cx, fp.wrapping_add(5632), v37, v24);
						v83 = shr64(v81, (1u64 as u32) % 64);
						v89 = sx64((lo::<2, 4>(eor_r(v83, sub64(R([vdupq_n_u32(0); 4]), and_r(v81, splat64(1u64 as u64)))))));
						v91 = lt64s(v89, splat64((0i64 as i64) as u64));
						v92 = bic_r(v37, v91);
						v95 = bsl_w(v92, v89, sub64(R([vdupq_n_u32(0); 4]), v89));
						v97 = add64(v79, mul64(v95, v95));
						v99 = lt64(v97, v79);
						v100 = bic_r(v37, v99);
						v101 = bsl_w(v100, v97, splat64(18446744073709551615u64 as u64));
						if v38 {
							v115 = v80.wrapping_add(1u32);
							if v38 {
								if ((v115 < 256u32)) {
									(v79, v80) = (v101, v115);
									continue 'l14;
								} else {
									v103 = v101;
									break 'b15;
								}
							} else {
								v103 = v101;
								break 'b15;
							}
						} else {
							v103 = v101;
							break 'b15;
						}
					}
				} else {
					v103 = splat64(0u64 as u64);
					break 'b15;
				}
			}
			v104 = i5740f8d3392670c0(cx, fp.wrapping_add(5632), v37, v24);
			v105 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
			v107 = ceq_r(v105, R([vdupq_n_u32(0); 2]));
			v108 = and_r(v37, v107);
			v109 = orr_r(v36, v108);
			v110 = bic_r(v37, v109);
			v111 = any(&v110);
			if v111 {
				'b30: {
					v124 = ceq_r(v41, splat(0u32 as u32));
					v125 = and_r(v110, v124);
					v126 = bic_r(v110, v124);
					v127 = any(&v125);
					if v127 {
						v131 = lt64(splat64(64u64 as u64), v104);
						v132 = and_r(v125, v131);
						v133 = orr_r(v109, v132);
						v134 = bic_r(v125, v133);
						v135 = any(&v134);
						if v135 {
							(v145, v146, v147, v148) = (v134, 0u64, splat64((0i64 as i64) as u64), splat64(0u64 as u64));
							'l31: loop {
								v149 = any(&v145);
								if v149 {
									v151 = lt64(splat64(v146 as u64), v104);
									v152 = v151;
									v153 = and_r(v145, v152);
									v154 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
									v156 = and_r(v151, v154);
									v157 = and_r(v145, v156);
									v158 = any(&v157);
									if v158 {
										v161 = i5740f8d3392670c0(cx, fp.wrapping_add(5632), v157, v24);
										v162 = i5740f8d3392670c0(cx, fp.wrapping_add(5632), v157, v24);
										v165 = lt64s(splat64((0i64 as i64) as u64), v162);
										v166 = bic_r(v157, v165);
										v168 = cat_w(bsl_r(v166, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
										v172 = bsl_w(v157, add64(v147, v168), v147);
										v175 = bsl_w(v157, add64(v148, mul64(v162, v162)), v148);
										v176 = bic_r(v157, v133);
										v177 = any(&v176);
										if v177 {
											v180 = v146.wrapping_add(1u64);
											(v145, v146, v147, v148) = (v176, v180, v172, v175);
											continue 'l31;
										} else {
											(v138, v139, v140) = (v133, v175, v172);
											break 'b30;
										}
									} else {
										(v138, v139, v140) = (v133, v148, v147);
										break 'b30;
									}
								} else {
									(v138, v139, v140) = (v133, v148, v147);
									break 'b30;
								}
							}
						} else {
							(v138, v139, v140) = (v133, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b30;
						}
					} else {
						(v138, v139, v140) = (v109, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
						break 'b30;
					}
				}
				'b38: {
					v141 = any(&v126);
					if v141 {
						'b42: {
							v184 = ceq_r(v41, splat(1u32 as u32));
							v185 = and_r(v126, v184);
							v186 = bic_r(v126, v184);
							v187 = any(&v185);
							if v187 {
								v197 = i5740f8d3392670c0(cx, fp.wrapping_add(5632), v185, v24);
								(v206, v207, v208, v209, v210, v211) = (v185, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v138, v139);
								'l41: loop {
									'b55: {
										v212 = any(&v206);
										if v212 {
											v221 = lt64(splat64(v207 as u64), v104);
											v222 = v221;
											v223 = and_r(v206, v222);
											v224 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
											v226 = and_r(v221, v224);
											v227 = and_r(v206, v226);
											v228 = any(&v227);
											if v228 {
												'b62: {
													v231 = i5740f8d3392670c0(cx, fp.wrapping_add(5632), v227, v24);
													v232 = (v207 > 0u64);
													if v232 {
														v236 = bsl_r(v227, eq64(v231, splat64(0u64 as u64)), splat(if v232 { u32::MAX } else { 0 }));
														v239 = v236;
														break 'b62;
													} else {
														v239 = splat(if v232 { u32::MAX } else { 0 });
														break 'b62;
													}
												}
												'b74: {
													v243 = orr_r(v239, ge64(v231, sub64(splat64(4096u64 as u64), v208)));
													v244 = and_r(v227, v243);
													v245 = bsl_r(v244, splat(if false { u32::MAX } else { 0 }), v209);
													v246 = orr_r(v210, v244);
													v247 = bic_r(v227, v246);
													v248 = any(&v247);
													if v248 {
														v251 = bsl_w(v247, add64(v208, v231), v208);
														v252 = i5740f8d3392670c0(cx, fp.wrapping_add(5632), v247, v24);
														v255 = bsl_w(v247, add64(v211, mul64(v252, v252)), v211);
														(v258, v259) = (v251, v255);
														break 'b74;
													} else {
														(v258, v259) = (v208, v211);
														break 'b74;
													}
												}
												if v248 {
													v261 = v207.wrapping_add(1u64);
													(v206, v207, v208, v209, v210, v211) = (v247, v261, v258, v245, v246, v259);
													continue 'l41;
												} else {
													(v214, v215, v216) = (v246, v245, v259);
													break 'b55;
												}
											} else {
												(v214, v215, v216) = (v210, v209, v211);
												break 'b55;
											}
										} else {
											(v214, v215, v216) = (v210, v209, v211);
											break 'b55;
										}
									}
									v217 = bic_r(v185, v214);
									v219 = bsl_w(v217, v104, v140);
									(v200, v201, v202, v203) = (v215, v214, v219, v216);
									break 'b42;
								}
							} else {
								(v200, v201, v202, v203) = (splat(if false { u32::MAX } else { 0 }), v138, v140, v139);
								break 'b42;
							}
						}
						v204 = any(&v186);
						if v204 {
							'b61: {
								v265 = ceq_r(v41, splat(2u32 as u32));
								v266 = and_r(v186, v265);
								v267 = bic_r(v186, v265);
								v268 = any(&v266);
								if v268 {
									(v279, v280, v281, v282, v283, v284) = (v266, 0u64, v200, v201, v202, v203);
									'l60: loop {
										'b71: {
											v285 = any(&v279);
											if v285 {
												v298 = lt64(splat64(v280 as u64), v104);
												v299 = v298;
												v300 = and_r(v279, v299);
												v301 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
												v303 = and_r(v298, v301);
												v304 = and_r(v279, v303);
												v305 = any(&v304);
												if v305 {
													v308 = i5740f8d3392670c0(cx, fp.wrapping_add(5632), v304, v24);
													v309 = i5740f8d3392670c0(cx, fp.wrapping_add(5632), v304, v24);
													v311 = ge64(v308, splat64(4294967296u64 as u64));
													v312 = and_r(v304, v311);
													v313 = bsl_r(v312, splat(if false { u32::MAX } else { 0 }), v281);
													v314 = orr_r(v282, v312);
													v315 = bic_r(v304, v314);
													v317 = lt64(splat64(0u64 as u64), v309);
													v318 = and_r(v315, v317);
													v322 = bsl_w(v318, add64(v283, splat64(1u64 as u64)), v283);
													v325 = bsl_w(v318, add64(v284, mul64(v309, v309)), v284);
													v326 = any(&v315);
													if v326 {
														v329 = v280.wrapping_add(1u64);
														(v279, v280, v281, v282, v283, v284) = (v315, v329, v313, v314, v322, v325);
														continue 'l60;
													} else {
														(v287, v288, v289, v290) = (v314, v313, v322, v325);
														break 'b71;
													}
												} else {
													(v287, v288, v289, v290) = (v282, v281, v283, v284);
													break 'b71;
												}
											} else {
												(v287, v288, v289, v290) = (v282, v281, v283, v284);
												break 'b71;
											}
										}
										v291 = bic_r(v266, v287);
										v293 = lt64(splat64(1024u64 as u64), v104);
										v294 = and_r(v291, v293);
										v295 = bsl_r(v294, splat(if false { u32::MAX } else { 0 }), v288);
										v296 = orr_r(v287, v294);
										(v273, v274, v275, v276) = (v295, v296, v289, v290);
										break 'b61;
									}
								} else {
									(v273, v274, v275, v276) = (v200, v201, v202, v203);
									break 'b61;
								}
							}
							v277 = any(&v267);
							if v277 {
								'b78: {
									v333 = ceq_r(v41, splat(3u32 as u32));
									v334 = and_r(v267, v333);
									v335 = bic_r(v267, v333);
									v336 = any(&v334);
									if v336 {
										(v348, v349, v350, v351, v352) = (v334, 0u64, splat64(0u64 as u64), v273, v274);
										'l77: loop {
											'b85: {
												v353 = any(&v348);
												if v353 {
													v360 = lt64(splat64(v349 as u64), v104);
													v361 = v360;
													v362 = and_r(v348, v361);
													v363 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
													v365 = and_r(v360, v363);
													v366 = and_r(v348, v365);
													v367 = any(&v366);
													if v367 {
														'b90: {
															v370 = i5740f8d3392670c0(cx, fp.wrapping_add(5632), v366, v24);
															v371 = (v349 > 0u64);
															if v371 {
																v375 = bsl_r(v366, eq64(v370, splat64(0u64 as u64)), splat(if v371 { u32::MAX } else { 0 }));
																v378 = v375;
																break 'b90;
															} else {
																v378 = splat(if v371 { u32::MAX } else { 0 });
																break 'b90;
															}
														}
														'b93: {
															v382 = orr_r(v378, ge64(v370, sub64(splat64(8192u64 as u64), v350)));
															v383 = and_r(v366, v382);
															v384 = bsl_r(v383, splat(if false { u32::MAX } else { 0 }), v351);
															v385 = orr_r(v352, v383);
															v386 = bic_r(v366, v385);
															v387 = any(&v386);
															if v387 {
																v390 = bsl_w(v386, add64(v350, v370), v350);
																v391 = i5740f8d3392670c0(cx, fp.wrapping_add(5632), v386, v24);
																v394 = v390;
																break 'b93;
															} else {
																v394 = v350;
																break 'b93;
															}
														}
														if v387 {
															v396 = v349.wrapping_add(1u64);
															(v348, v349, v350, v351, v352) = (v386, v396, v394, v384, v385);
															continue 'l77;
														} else {
															(v355, v356) = (v385, v384);
															break 'b85;
														}
													} else {
														(v355, v356) = (v352, v351);
														break 'b85;
													}
												} else {
													(v355, v356) = (v352, v351);
													break 'b85;
												}
											}
											v357 = bic_r(v334, v355);
											v358 = any(&v357);
											if v358 {
												v399 = i3fc053ab91f73da1(cx, fp.wrapping_add(5632), v357, v66, v67, v42);
												v401 = bsl_w(v357, v399, v275);
												v402 = i8f91b9a45f00b2c2(cx, fp.wrapping_add(5632), v357, v42, v42);
												v404 = lt64(v103, v42);
												v405 = bic_r(v357, v404);
												v407 = lt64(v402, v103);
												v408 = bic_r(v405, v407);
												v411 = bsl_w(v357, bsl_w(v405, bsl_w(v408, v103, v402), v42), v276);
												(v341, v342, v343, v344) = (v356, v355, v401, v411);
												break 'b78;
											} else {
												(v341, v342, v343, v344) = (v356, v355, v275, v276);
												break 'b78;
											}
										}
									} else {
										(v341, v342, v343, v344) = (v273, v274, v275, v276);
										break 'b78;
									}
								}
								v345 = bsl_r(v335, splat(if false { u32::MAX } else { 0 }), v341);
								v346 = orr_r(v342, v335);
								(v190, v191, v192, v193) = (v346, v345, v343, v344);
								break 'b38;
							} else {
								(v190, v191, v192, v193) = (v274, v273, v275, v276);
								break 'b38;
							}
						} else {
							(v190, v191, v192, v193) = (v201, v200, v202, v203);
							break 'b38;
						}
					} else {
						(v190, v191, v192, v193) = (v138, splat(if false { u32::MAX } else { 0 }), v140, v139);
						break 'b38;
					}
				}
				v194 = bic_r(v110, v190);
				v195 = any(&v194);
				if v195 {
					v414 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
					v415 = ceq_r(v414, R([vdupq_n_u32(0); 2]));
					v416 = v415;
					v417 = bic_r(v194, v416);
					v418 = ld_u32(((fp as u64).wrapping_add(1032)) as *const u8, iota(0), 24);
					v421 = orr_r(v415, cne_r(v418, a2));
					v422 = and_r(v194, v421);
					v423 = bsl_r(v422, splat(if false { u32::MAX } else { 0 }), v191);
					v424 = orr_r(v190, v422);
					v425 = bic_r(v194, v424);
					v426 = any(&v425);
					if v426 {
						(((a3 as u64)) as *mut u64).write_unaligned((l64(v42)[last(&v425)] as u64));
						v430 = a3.wrapping_add(8u64);
						(((v430 as u64)) as *mut u64).write_unaligned((l64(v192)[last(&v425)] as u64));
						(((a3.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned((l64(v193)[last(&v425)] as u64));
						v435 = bsl_r(v425, splat(if true { u32::MAX } else { 0 }), v423);
						v45 = v435;
						break 'b5;
					} else {
						v45 = v423;
						break 'b5;
					}
				} else {
					v45 = v191;
					break 'b5;
				}
			} else {
				v45 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v45 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v45;
}

/// `killed_above`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i12c2322e574665c0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v22: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v53: u32;
	'b4: {
		v2 = k;
		v12 = add64(a0, mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
		v13 = id75bf4a99f3e4f4e(cx, fp.wrapping_add(2048), v2, v12, a3);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 2]));
		v16 = and_r(v2, v15);
		v17 = bic_r(v2, v16);
		v18 = any(&v17);
		if v18 {
			(v24, v25, v26, v27) = (v17, 0u32, splat(if true { u32::MAX } else { 0 }), v16);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(splat(v25 as u32), a1);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v44 = i72e3ce5804823b7a(cx, fp.wrapping_add(2048), v37, add64(a0, splat64((((v25 as u64)).wrapping_mul(80u64)) as u64)), v12, a2, a3);
							v45 = v44;
							v46 = and_r(v37, v45);
							v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v26);
							v48 = orr_r(v27, v46);
							v49 = bic_r(v37, v48);
							v50 = any(&v49);
							if v50 {
								v53 = v25.wrapping_add(1u32);
								(v24, v25, v26, v27) = (v49, v53, v47, v48);
								continue 'l3;
							} else {
								(v30, v31) = (v48, v47);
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
				v32 = bic_r(v17, v30);
				v33 = bsl_r(v32, splat(if false { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v22 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v22;
}

/// `state_first`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i12e449bc9ba066fb(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			'b6: {
				v12 = fla((fp as u64).wrapping_add(6400), 384);
				if v10 {
					v18 = (fp as u64).wrapping_add(38144);
					v19 = (fp as u64).wrapping_add(93696);
					i03a8f3bba63350a2(cx, fp.wrapping_add(75264), v0, a0, splat(a1 as u32), v18.wrapping_sub(v19));
					break 'b6;
				} else {
					v23 = (fp as u64).wrapping_add(38144);
					v24 = (fp as u64).wrapping_add(93696);
					icdbe312720d96d66(cx, fp.wrapping_add(75264), v0, v6, a1, v23.wrapping_sub(v24));
					break 'b6;
				}
			}
			v28 = fla((fp as u64).wrapping_add(38448), 384);
			stj_u32(v0, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 384)) as *mut u8);
			v30 = fla((fp as u64).wrapping_add(38424), 384);
			stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 384)) as *mut u8);
			v33 = fla((fp as u64).wrapping_add(38408), 384);
			stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(38408)).wrapping_add(j as u64 * 384)) as *mut u8);
			v35 = fla((fp as u64).wrapping_add(38144), 384);
			v36 = fla((fp as u64).wrapping_add(62976), 4);
			v38 = fla((fp as u64).wrapping_add(18688), 4);
			cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(38144), &v0, 384);
			v41 = i94256fa14f289fee(cx, fp.wrapping_add(31744), v0, v12);
			v16 = v41;
			break 'b5;
		} else {
			v14 = i3c2404affb08d098(cx, fp.wrapping_add(0), v0, v6, a1, a2, a3);
			v16 = v14;
			break 'b5;
		}
	}
	return v16;
}

/// `wave_seed_seed`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i12ed3ff66ef71135(cx: Cx) {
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
	icd5aeadafcfd96d4(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_retract_clear_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i12f2d1e5734122fa(cx: Cx) {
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
	i051118a460070260(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_xemit`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i134ae681ec56a513(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a5)[first(&v1) & 7] as u64);
		v20 = eq64(a5, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v26 = ne64(a5, splat64(0u64 as u64));
				v27 = and_r(v1, v26);
				v28 = any(&v27);
				if v28 {
					v35 = lda_u64(add64(a0, splat64(192u64 as u64)), v27);
					v36 = add_r(a6, a7);
					v38 = lda_u64(add64(a0, splat64(176u64 as u64)), v27);
					v42 = lda_u32_o(add64(v38, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v27);
					id4286dacb726849c(cx, fp.wrapping_add(11776), v27, v35, a1, a5, v36, a4, v42, a3);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v46 = add_r(a7, splat(1u32 as u32));
			v32 = v46;
			break 'b5;
		} else {
			v30 = i0453f3373f3d64a4(cx, fp.wrapping_add(0), v1, v14, a1, a2, a3, a4, v18, a6, a7);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `house_probe_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i13754726ef300e89(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v9: R<2>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v115: R<2>;
	let mut v112: u32;
	let mut v113: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: u32;
	let mut v128: R<2>;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v132: u64;
	let mut v134: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v151: u32;
	let mut v129: R<2>;
	let mut v156: u32;
	let mut v158: u32;
	let mut v160: u32;
	let mut v165: u32;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v172: R<2>;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v173: u32;
	let mut v191: R<2>;
	let mut v194: u64;
	let mut v195: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: u64;
	let mut v225: u64;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v235: R<2>;
	let mut v236: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v242: u32;
	let mut v244: R<2>;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v249: R<4>;
	let mut v291: R<2>;
	let mut v293: R<4>;
	let mut v294: R<2>;
	let mut v256: u32;
	let mut v264: u32;
	let mut v299: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v265: u32;
	let mut v266: R<4>;
	let mut v270: u64;
	let mut v304: u32;
	let mut v281: u32;
	v9 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(8704);
	v63 = (fp as u64).wrapping_add(47104);
	i9c8e94a77e689ade(cx, fp.wrapping_add(30208), v9, v62.wrapping_sub(v63));
	v66 = fla((fp as u64).wrapping_add(8704), 176);
	v67 = (l64(v66)[first(&v9) & 7] as u64);
	core::ptr::copy((v67 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v69 = ia215259217eebe44(cx, fp.wrapping_add(30208), v9, a29);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i6506bd37c82c5674(cx, fp.wrapping_add(30208), v9, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v60) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v89 = a29.wrapping_sub(v73);
			v91 = ceq_r(a30, splat(0u32 as u32));
			v92 = and_r(v9, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v95 = a27.wrapping_add(0u64);
					v100 = (((v87.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v101 = (v89 >= v100);
					if v101 {
						v115 = splat(if v101 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v112 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v113 = (v112 != 0u32);
							if v113 {
								v128 = splat(if v113 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v124 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v126 = bsl_r(v92, splat(if ((v124 != 0u32)) { u32::MAX } else { 0 }), splat(if v113 { u32::MAX } else { 0 }));
								v128 = v126;
								break 'b13;
							}
						}
						v129 = bsl_r(v92, v128, splat(if v101 { u32::MAX } else { 0 }));
						v115 = v129;
						break 'b8;
					}
				}
				v116 = v115;
				v117 = bic_r(v92, v116);
				v119 = (words2(bsl_r(v117, splat(0u32 as u32), splat(1u32 as u32)))[first(&v92) & 7] as u32);
				(((v95 as u64)) as *mut u32).write_unaligned(v119);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v106 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v107 = (v106 != 0u32);
		if v107 {
			return ;
		} else {
			'b16: {
				v132 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v80 as u64) as *const u8, (v132 as u64) as *mut u8, 144);
				v134 = (fp as u64).wrapping_add(30464);
				core::ptr::copy((v62 as u64) as *const u8, (v134 as u64) as *mut u8, 176);
				v137 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v138 = if4d177b29973b08b(cx, fp.wrapping_add(36864), v9, v134, v137);
				v139 = (((v80 as u64)) as *const u64).read_unaligned();
				v141 = v138.wrapping_add(((v139 as u64)));
				v143 = (((v77.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v144 = if4d177b29973b08b(cx, fp.wrapping_add(30208), v9, v62, v143);
				v146 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v147 = if4d177b29973b08b(cx, fp.wrapping_add(30208), v9, v62, v146);
				v149 = (((v141.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v151 = (((v141.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v149 < v151)) {
					v156 = v149;
					break 'b16;
				} else {
					v156 = v151;
					break 'b16;
				}
			}
			'b19: {
				v158 = (((v147.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v160 = (((v147.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v158 < v160)) {
					v165 = v158;
					break 'b19;
				} else {
					v165 = v160;
					break 'b19;
				}
			}
			(v167, v168, v169) = (v9, a30, splat(0u32 as u32));
			'l20: loop {
				'b25: {
					v170 = any(&v167);
					if v170 {
						v176 = clt_r(v168, splat(v156 as u32));
						v177 = and_r(v167, v176);
						v178 = any(&v177);
						if v178 {
							v181 = (fp as u64).wrapping_add(21000);
							v182 = (((v181 as u64)) as *const u32).read_unaligned();
							v183 = ic95d69e7ff0d1e8e(cx, fp.wrapping_add(30208), v177, v62, v144, v147, splat(v165 as u32), v182, v168);
							v184 = v183;
							v185 = bic_r(v177, v184);
							v188 = bsl_r(v177, add_r(v169, bsl_r(v185, splat(0u32 as u32), splat(1u32 as u32))), v169);
							if v178 {
								v191 = add_r(v168, splat(a31 as u32));
								(v167, v168, v169) = (v177, v191, v188);
								continue 'l20;
							} else {
								v172 = v188;
								break 'b25;
							}
						} else {
							v172 = v169;
							break 'b25;
						}
					} else {
						v172 = v169;
						break 'b25;
					}
				}
				'b30: {
					v173 = i461b9ce87551112e(cx, fp.wrapping_add(30208), v9, v172, a30, a31, a27);
					if v93 {
						v194 = a28.wrapping_add(0u64);
						v195 = i075a25dbdeafcd1e(cx, fp.wrapping_add(30208), v92, v147, v173);
						(((v194 as u64)) as *mut u32).write_unaligned(v195);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v201 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v156)) {
					(v204, v205) = (0u32, splat(0u32 as u32));
					'l33: loop {
						'b36: {
							v206 = add_r(splat(v204 as u32), a30);
							v207 = clt_r(v206, splat(v156 as u32));
							v208 = v207;
							v209 = and_r(v9, v208);
							v210 = any(&v209);
							if v210 {
								v214 = (fp as u64).wrapping_add(21000);
								v215 = (((v214 as u64)) as *const u32).read_unaligned();
								v216 = ieb7d527eab15903e(cx, fp.wrapping_add(30208), v209, v62, v144, v147, v165, v215, v206);
								v217 = bsl_r(v209, v216, v207);
								v220 = v217;
								break 'b36;
							} else {
								v220 = v207;
								break 'b36;
							}
						}
						'b41: {
							v221 = v220;
							v222 = bic_r(v9, v221);
							v223 = bsl_r(v222, splat(0u32 as u32), splat(1u32 as u32));
							v224 = (fp as u64).wrapping_add(28416);
							v225 = (fp as u64).wrapping_add(33280);
							i3781a9c4516f6cdc(cx, fp.wrapping_add(30208), v9, v223, a30, a31, a27, v224.wrapping_sub(v225));
							v228 = cne_r(v223, splat(0u32 as u32));
							v231 = and_r(v228, splat(if ((v201 != 4294967295u32)) { u32::MAX } else { 0 }));
							v232 = and_r(v9, v231);
							v233 = any(&v232);
							if v233 {
								'b43: {
									v235 = add_r(splat(v201 as u32), v205);
									v236 = fla((fp as u64).wrapping_add(28416), 8);
									v237 = ld_u32(((fp as u64).wrapping_add(28416)) as *const u8, iota(0), 8);
									v238 = add_r(v235, v237);
									if v233 {
										v242 = 0u32;
										'l42: loop {
											v244 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v206));
											v245 = 8u32.wrapping_mul(v242);
											v246 = add_r(v244, splat(v245 as u32));
											v249 = ld_u64((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v232, v246), 1);
											i35894cdc66be6697(cx, fp.wrapping_add(30208), v232, v147, v238, splat(v242 as u32), v249);
											if v233 {
												v256 = v242.wrapping_add(1u32);
												if v233 {
													if ((v256 < 4u32)) {
														v242 = v256;
														continue 'l42;
													} else {
														break 'b43;
													}
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										}
									} else {
										break 'b43;
									}
								}
								'b54: {
									if v233 {
										v264 = 0u32;
										'l53: loop {
											v265 = 4u32.wrapping_add(v264);
											v266 = i8b65cfe230d817dd(cx, fp.wrapping_add(30208), v232, v141, v206, v264);
											i35894cdc66be6697(cx, fp.wrapping_add(30208), v232, v147, v238, splat(v265 as u32), v266);
											if v233 {
												v281 = v264.wrapping_add(1u32);
												if v233 {
													if ((v281 < 3u32)) {
														v264 = v281;
														continue 'l53;
													} else {
														break 'b54;
													}
												} else {
													break 'b54;
												}
											} else {
												break 'b54;
											}
										}
									} else {
										break 'b54;
									}
								}
								v270 = (((v147.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								sta_u32(add64(splat64(v147 as u64), add64(splat64(v270 as u64), mul64(splat64(4u64 as u64), cat_w(v238, R([vdupq_n_u32(0); 2]))))), v232, splat((1i64 as i32) as u32));
								i7b7ecf4721ce8422(cx, fp.wrapping_add(31744), v232, v147, v238, splat((1i64 as i32) as u32));
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b50: {
							if v210 {
								v291 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v206)), splat(32u32 as u32));
								v293 = add64(splat64(v144 as u64), cat_w(v291, R([vdupq_n_u32(0); 2])));
								v294 = bic_r(v209, v231);
								{ let i = words2(v291); stj_u32(v209, bsl_r(v294, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v144 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v299 = fla((fp as u64).wrapping_add(28420), 8);
						v300 = ld_u32(((fp as u64).wrapping_add(28420)) as *const u8, iota(0), 8);
						v301 = add_r(v205, v300);
						v302 = any(&v9);
						if v302 {
							v304 = v204.wrapping_add(a31);
							if v302 {
								if ((v304 < v156)) {
									(v204, v205) = (v304, v301);
									continue 'l33;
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
		}
	}
}

/// `phase_ixhash`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1385fe29b544efa9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v1: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1 as u64)) as *const u64).read_unaligned();
		v16 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a2 as u64)) as *const u32).read_unaligned();
		v18 = { let w0 = words2(a3); let w1 = words2(splat(v13 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v1); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
		v20 = add_r(splat(v16 as u32), mul_r(splat(8u32 as u32), a3));
		v22 = add64(splat64(v14 as u64), cat_w(v20, R([vdupq_n_u32(0); 2])));
		v23 = cge_r(v18, splat(v17 as u32));
		v24 = v23;
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			v28 = i715303effd803260(cx, fp.wrapping_add(24064), v25, a0, a2, v18);
			v29 = add_r(v28, splat(4u32 as u32));
			v32 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v29), 1);
			v34 = bsl_r(v25, cne_r(v32, splat(0u32 as u32)), v23);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v23;
			break 'b3;
		}
	}
	'b6: {
		v38 = v37;
		v39 = bic_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			v42 = a2.wrapping_add(40u64);
			v43 = { let w0 = words2(a3); let w1 = words2(splat(v13 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v39); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
			v44 = i715303effd803260(cx, fp.wrapping_add(13824), v39, a0, a2, v18);
			v45 = i405250275705b8e5(cx, fp.wrapping_add(13824), v39, v42, v43, a0, v44);
			v46 = bsl_w(v39, v45, splat64(0u64 as u64));
			v49 = v46;
			break 'b6;
		} else {
			v49 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	stg_u64_o((0u64.wrapping_add((v14 as u64))) as *mut u8, v20, 1, v1, v49);
	return ;
}

/// `fx_own`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i138aa4c30255d865(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v26: u32;
	let mut v29: u32;
	'b3: {
		v0 = k;
		v10 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 4294967295u32);
		if v18 {
			v21 = (v17.checked_div(8u32).unwrap_or(0) == v10);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v18;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v26 = v17.checked_rem(8u32).unwrap_or(0);
			v29 = v26;
			break 'b6;
		} else {
			v29 = 4294967295u32;
			break 'b6;
		}
	}
	return v29;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i13b77bae45dcdda5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v40: u32;
	let mut v44: u64;
	let mut v46: i32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v68: u32;
	let mut v56: bool;
	let mut v70: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v80: i32;
	let mut v84: u8;
	let mut v86: u32;
	let mut v97: u32;
	let mut v99: R<4>;
	let mut v92: u32;
	let mut v93: bool;
	'b4: {
		v3 = k;
		v16 = (a4 as u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v20 != 0u64)) as i32)) != (0i64 as i32))) {
			v36 = a1;
			'l3: loop {
				'b9: {
					v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v36.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v46 = (((a2 < v40)) as i32);
					if ((((((((v46 & ((((v44 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v61 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v61 & 64u32)) != 0u32)) {
								v68 = v16;
								break 'b10;
							} else {
								v68 = v36;
								break 'b10;
							}
						}
						'b15: {
							v70 = v68.wrapping_add(((v44 as u32)));
							v74 = (((a0.wrapping_add(((v36.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v78 = (((a0.wrapping_add(((v36.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v80 = (((v74 != 0u64)) as i32);
							v84 = (((v80 & ((((a2 < v78)) as i32)))) as u8);
							v86 = v36.wrapping_add(((v74 as u32)));
							if ((((v84 as i32)) != (0i64 as i32))) {
								v92 = v86;
								break 'b15;
							} else {
								v92 = v70;
								break 'b15;
							}
						}
						v93 = any(&v3);
						if v93 {
							v36 = v92;
							continue 'l3;
						} else {
							(v54, v55) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						(v54, v55) = (v40, v36);
						break 'b9;
					}
				}
				v56 = any(&v3);
				if v56 {
					v97 = a2.wrapping_sub(v54);
					v99 = i7effba9ace8a84b9(cx, fp.wrapping_add(8704), v3, a0, v55.wrapping_add(40u32), v97, a3);
					v34 = v99;
					break 'b4;
				} else {
					v34 = splat64(0u64 as u64);
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = i7effba9ace8a84b9(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i13bf06b5a5a62a9f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v19: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: u64;
	let mut v46: u32;
	let mut v37: u64;
	let mut v38: u32;
	let mut v43: u32;
	let mut v49: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u32;
	'b6: {
		'b5: {
			v1 = k;
			v19 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v24 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v25 = (v24 as u64);
			if ((v25 != 0u64)) {
				v28 = (v19 as u64);
				if ((v28.wrapping_add(((a3 as u64))).wrapping_add(1u64) > v25)) {
					v46 = 0u32;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		v37 = i9c5f41e028bc8e44(cx, fp.wrapping_add(2560), v1, a0, v19, a3, 1u32);
		v38 = (v37 as u32);
		v43 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v38 < v43)) {
			v46 = v38;
			break 'b6;
		} else {
			v49 = v38.wrapping_sub(v43);
			v54 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v56 = v43.wrapping_add(v49.wrapping_mul(v54));
			v57 = ic1c2e4f38e6dc6de(cx, fp.wrapping_add(2560), v1, a0, a1, a2, 0u32, a3);
			v58 = v56.wrapping_add(v57);
			v46 = v58;
			break 'b6;
		}
	}
	return v46;
}

/// `delta_net_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i13e4ac4cdac3ebe2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v5: R<2>;
	let mut v11: R<2>;
	let mut v18: i32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v24: R<4>;
	let mut v25: u32;
	let mut v31: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: u64;
	let mut v43: R<4>;
	let mut v48: u32;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v76: R<2>;
	let mut v88: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v91: bool;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v98: bool;
	let mut v93: R<2>;
	let mut v126: u64;
	let mut v128: R<4>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: u32;
	'b4: {
		v5 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v18 = 0i32;
		v20 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((0u32 < v20)) {
			(v24, v25) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v26 = i44e643b17bd4521f(cx, fp.wrapping_add(8192), v5, a1, a2, v25);
				v28 = if3a19ac111e31064(cx, fp.wrapping_add(8192), v5, 0u64, 0u32, v24, v26);
				v29 = any(&v5);
				if v29 {
					v48 = v25.wrapping_add(1u32);
					if v29 {
						if ((v48 < v20)) {
							(v24, v25) = (v28, v48);
							continue 'l3;
						} else {
							v31 = v28;
							break 'b4;
						}
					} else {
						v31 = v28;
						break 'b4;
					}
				} else {
					v31 = v28;
					break 'b4;
				}
			}
		} else {
			v31 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	'b12: {
		v32 = icb712607ec6cc54d(cx, fp.wrapping_add(8192), v5, 0u64, 0u32, v31, 24301u64);
		v34 = (((v21.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
		v36 = v21.wrapping_add(((v34 as u64)));
		v38 = (((v21.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
		v39 = (v38 as u64);
		v40 = v39.wrapping_add(1u64);
		v43 = cat_w(and_r((lo::<2, 4>(v32)), splat(v38 as u32)), R([vdupq_n_u32(0); 2]));
		if ((0u64 < v40)) {
			(v56, v57, v58, v59, v60) = (v5, v43, splat(v18 as u32), v11, 0u64);
			'l11: loop {
				'b18: {
					v61 = lo::<2, 4>(v57);
					v65 = { let mut b = bits(&v56); let mut o = [0; 8]; if b != 0 { let _ix = words2(v61); let _ab: u64 = 0u64.wrapping_add((v36 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs2(o) };
					v67 = ceq_r(v65, splat(0u32 as u32));
					v68 = and_r(v56, v67);
					v69 = bsl_r(v68, splat((0i64 as i32) as u32), v58);
					v70 = orr_r(v59, v68);
					v71 = bic_r(v56, v70);
					v72 = any(&v71);
					if v72 {
						(v88, v89, v90) = (v71, 0u32, splat(if true { u32::MAX } else { 0 }));
						'l17: loop {
							'b25: {
								v91 = any(&v88);
								if v91 {
									'b28: {
										v98 = (v89 < v20);
										if v98 {
											v101 = bsl_r(v88, v90, splat(if v98 { u32::MAX } else { 0 }));
											v104 = v101;
											break 'b28;
										} else {
											v104 = splat(if v98 { u32::MAX } else { 0 });
											break 'b28;
										}
									}
									v105 = v104;
									v106 = and_r(v88, v105);
									v107 = any(&v106);
									if v107 {
										v110 = i22e3f1dab6bcb690(cx, fp.wrapping_add(8192), v106, v21, sub_r(v65, splat(1u32 as u32)), splat(v89 as u32));
										v111 = i44e643b17bd4521f(cx, fp.wrapping_add(8192), v106, a1, a2, v89);
										v113 = bsl_r(v106, eq64(v110, v111), v90);
										v114 = bic_r(v106, v70);
										v115 = any(&v114);
										if v115 {
											v118 = v89.wrapping_add(1u32);
											(v88, v89, v90) = (v114, v118, v113);
											continue 'l17;
										} else {
											v93 = v113;
											break 'b25;
										}
									} else {
										v93 = v90;
										break 'b25;
									}
								} else {
									v93 = v90;
									break 'b25;
								}
							}
							v94 = v93;
							v95 = and_r(v71, v94);
							v96 = any(&v95);
							if v96 {
								v121 = ife7cbc0e779cd77a(cx, fp.wrapping_add(8192), v95, v21, v61);
								v122 = bsl_r(v95, v121, v69);
								v123 = orr_r(v70, v95);
								(v83, v84) = (v123, v122);
								break 'b18;
							} else {
								(v83, v84) = (v70, v69);
								break 'b18;
							}
						}
					} else {
						(v83, v84) = (v70, v69);
						break 'b18;
					}
				}
				v85 = bic_r(v56, v83);
				v86 = any(&v85);
				if v86 {
					v126 = v60.wrapping_add(1u64);
					v128 = and_r(add64(v57, splat64(1u64 as u64)), splat64(v39 as u64));
					if v86 {
						if ((v126 < v40)) {
							(v56, v57, v58, v59, v60) = (v85, v128, v84, v83, v126);
							continue 'l11;
						} else {
							(v74, v75) = (v83, v84);
							break 'b12;
						}
					} else {
						(v74, v75) = (v83, v84);
						break 'b12;
					}
				} else {
					(v74, v75) = (v83, v84);
					break 'b12;
				}
			}
		} else {
			(v74, v75) = (v11, splat(v18 as u32));
			break 'b12;
		}
	}
	v76 = bic_r(v5, v74);
	return bsl_r(v76, splat((0i64 as i32) as u32), v75);
}

/// `clif_tape_start`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i143912b49cd94843(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v17: u32;
	let mut v22: u32;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v31: u32;
	let mut v36: u32;
	'b7: {
		v0 = k;
		v14 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 17u32)) {
			v17 = i1af985c4cb9e8a4d(cx, fp.wrapping_add(3072), v0, a0, a1, a2, a3);
			v22 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v17 < v22)) {
				v36 = v17;
				break 'b7;
			} else {
				v36 = v22;
				break 'b7;
			}
		} else {
			v25 = ibee258c25cccd63c(cx, fp.wrapping_add(3072), v0, a0, a1, a2, a3);
			v26 = (words2(v25)[first(&v0) & 7] as u32);
			v31 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v26 < v31)) {
				v36 = v26;
				break 'b7;
			} else {
				v36 = v31;
				break 'b7;
			}
		}
	}
	return v36;
}

/// `ch_step_term`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1449afa46bc426f2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	'b3: {
		v1 = k;
		v11 = ia4fcf93f493f616d(cx, fp.wrapping_add(9216), v1, a0, a1, a2, a3, a4, a5);
		sta_u64_o(a6, v1, splat64((0i64 as i64) as u64));
		v14 = ceq_r(v11, splat(4294967295u32 as u32));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v19 = ibdb0f2399798f81b(cx, fp.wrapping_add(9216), v15, a0, a2, cat_w(v11, R([vdupq_n_u32(0); 2])), a6);
			v20 = bsl_r(v15, v19, splat(0u32 as u32));
			v23 = v20;
			break 'b3;
		} else {
			v23 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v23;
}

/// `layer_part_rows`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i14a00c9bf4e52653(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: u64;
	let mut v25: R<4>;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: u64;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v80: R<4>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v16 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v22 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v24 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v25 = fla((fp as u64).wrapping_add(2816), 8);
		zrob((fp as u64).wrapping_add(2816), &v1, 8);
		stj_u32(v1, splat(v16 as u32), |j| (((fp as u64).wrapping_add(2816)).wrapping_add(j as u64 * 8)) as *mut u8);
		v28 = fla((fp as u64).wrapping_add(2820), 8);
		stj_u32(v1, splat(v18 as u32), |j| (((fp as u64).wrapping_add(2820)).wrapping_add(j as u64 * 8)) as *mut u8);
		if ((v20 == 4294967295u32)) {
			break 'b3;
		} else {
			if v22 {
				break 'b3;
			} else {
				'b8: {
					v39 = ie5523f221150a274(cx, fp.wrapping_add(4608), v1, a0, a1);
					v41 = ceq_r(v39, splat(4294967295u32 as u32));
					v42 = and_r(v1, v41);
					v43 = any(&v42);
					if v43 {
						v45 = ld_u32(((fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
						stj_u32(v42, v45, |j| (((fp as u64).wrapping_add(2820)).wrapping_add(j as u64 * 8)) as *mut u8);
						v47 = fla((fp as u64).wrapping_add(4096), 8);
						cpyb((fp as u64).wrapping_add(4096).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(2816), &v42, 8);
						v52 = v42;
						break 'b8;
					} else {
						v52 = v10;
						break 'b8;
					}
				}
				v53 = bic_r(v1, v52);
				v54 = any(&v53);
				if v54 {
					v56 = (v16 as u64);
					v57 = i38afa0c483837852(cx, fp.wrapping_add(6144), v53, v24, 0u32, v39, 4u32, 0u64);
					v61 = add64(splat64(v56 as u64), cat_w((lo::<2, 4>(v57)), R([vdupq_n_u32(0); 2])));
					v62 = i38afa0c483837852(cx, fp.wrapping_add(6144), v53, v24, 0u32, v39, 2u32, 0u64);
					v66 = add64(v61, cat_w((lo::<2, 4>(v62)), R([vdupq_n_u32(0); 2])));
					v67 = (v18 as u64);
					v69 = lt64(splat64(v67 as u64), v61);
					v70 = and_r(v53, v69);
					v71 = bsl_w(v70, splat64(v67 as u64), v61);
					v73 = lt64(splat64(v67 as u64), v66);
					v74 = and_r(v53, v73);
					v75 = bsl_w(v74, splat64(v67 as u64), v66);
					stj_u32(v53, (lo::<2, 4>(v71)), |j| (((fp as u64).wrapping_add(2816)).wrapping_add(j as u64 * 8)) as *mut u8);
					stj_u32(v53, (lo::<2, 4>(v75)), |j| (((fp as u64).wrapping_add(2820)).wrapping_add(j as u64 * 8)) as *mut u8);
					v80 = fla((fp as u64).wrapping_add(4096), 8);
					cpyb((fp as u64).wrapping_add(4096).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(2816), &v53, 8);
					return ;
				} else {
					return ;
				}
			}
		}
	}
	v32 = fla((fp as u64).wrapping_add(4096), 8);
	cpyb((fp as u64).wrapping_add(4096).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(2816), &v1, 8);
	return ;
}

/// `consolidate_rowsout_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i14c776364e007736(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v63: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v60: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v72: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u32;
	let mut v79: u32;
	let mut v80: bool;
	let mut v83: u32;
	'b3: {
		v2 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(47616);
		i3e5a1de908f58da4(cx, fp.wrapping_add(27648), v2, a0, a1, a2, true, v16.wrapping_sub(v17));
		v21 = (((v16.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v23 = (((v16.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v24 = a1.wrapping_add(4u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v26 = if4d177b29973b08b(cx, fp.wrapping_add(27648), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(21248);
		v28 = (fp as u64).wrapping_add(30720);
		i8b1c1eabb9d53f55(cx, fp.wrapping_add(27648), v2, v26, v23, v27.wrapping_sub(v28));
		v31 = (((v24 as u64)) as *const u32).read_unaligned();
		v32 = if4d177b29973b08b(cx, fp.wrapping_add(27648), v2, a0, v31);
		v33 = (fp as u64).wrapping_add(27648);
		core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v63 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v45 = (fp as u64).wrapping_add(25600);
				v46 = (fp as u64).wrapping_add(37376);
				ibfb62eabf996964c(cx, fp.wrapping_add(27648), v2, v16, v45.wrapping_sub(v46));
				v49 = (((v45 as u64)) as *const u32).read_unaligned();
				v50 = (fp as u64).wrapping_add(26368);
				ibfb62eabf996964c(cx, fp.wrapping_add(27648), v2, v16, v50.wrapping_sub(v46));
				v54 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v55 = v49.wrapping_add(v54);
				core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v57 = (((v33 as u64)) as *const u64).read_unaligned();
				v59 = (((v57.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v60 = v55.wrapping_mul(v59);
				if ((v44 > v60)) {
					v67 = v44;
					break 'b6;
				} else {
					v67 = v60;
					break 'b6;
				}
			}
			'b10: {
				v68 = i0f34bd395a4e6d7f(cx, fp.wrapping_add(27648), v2, v21);
				core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v70 = (((v33 as u64)) as *const u64).read_unaligned();
				v72 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v75 = v72.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v75)) {
					v78 = 1u32;
					'l9: loop {
						v79 = v78.wrapping_mul(2u32);
						v80 = any(&v2);
						if v80 {
							if ((v79 < v75)) {
								v78 = v79;
								continue 'l9;
							} else {
								v82 = v79;
								break 'b10;
							}
						} else {
							v82 = v79;
							break 'b10;
						}
					}
				} else {
					v82 = 1u32;
					break 'b10;
				}
			}
			v83 = v68.wrapping_mul(v82);
			if ((v67 > v83)) {
				v63 = v67;
				break 'b3;
			} else {
				v63 = v83;
				break 'b3;
			}
		}
	}
	return v63;
}

/// `ch_pv_head_arity`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i154117eba52b6892(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v9: u32;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v27: i64;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v17 = add64(a2, splat64(28u64 as u64));
		v18 = lda_u32(v17, v0);
		v20 = ceq_r(v18, splat(0u32 as u32));
		v21 = and_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lda_u64(a2, v21);
			v26 = lda_u64(add64(a2, splat64(8u64 as u64)), v21);
			v27 = ((-1i64 as i32) as i64);
			v28 = i60a43c48a67846d0(cx, fp.wrapping_add(9728), v21, a0, v24, v26, splat64(v27 as u64), splat64(v27 as u64));
			(v31, v32) = (v21, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v9 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v36 = lda_u32(v17, v33);
				v38 = ceq_r(v36, splat(1u32 as u32));
				v39 = and_r(v33, v38);
				v40 = any(&v39);
				if v40 {
					v46 = lda_u32(add64(a2, splat64(32u64 as u64)), v39);
					v50 = lda_u32_o(add64(a1, cat_w(add_r(v46, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v39);
					v51 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vpopcntq_u32(v50.0[r]); r += 1; } R(_o) };
					v52 = bsl_r(v39, v51, v32);
					v53 = orr_r(v31, v39);
					(v56, v57) = (v53, v52);
					break 'b9;
				} else {
					(v56, v57) = (v31, v32);
					break 'b9;
				}
			}
			v58 = bic_r(v33, v56);
			v59 = any(&v58);
			if v59 {
				'b14: {
					v62 = lda_u32(add64(a2, splat64(52u64 as u64)), v58);
					v64 = ceq_r(v62, splat(1u32 as u32));
					v65 = and_r(v58, v64);
					v66 = any(&v65);
					if v66 {
						v70 = lda_u32(add64(a2, splat64(32u64 as u64)), v65);
						v74 = lda_u32_o(add64(a1, cat_w(add_r(v70, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v65);
						v77 = bsl_r(v65, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v74, splat(16711680u32 as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), v57);
						v78 = orr_r(v56, v65);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v56, v57);
						break 'b14;
					}
				}
				v83 = bic_r(v58, v81);
				v84 = any(&v83);
				if v84 {
					v87 = lda_u32(add64(a2, splat64(32u64 as u64)), v83);
					v91 = lda_u32_o(add64(a1, cat_w(add_r(v87, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					v93 = bsl_r(v83, add_r(v91, splat(1u32 as u32)), v82);
					v43 = v93;
					break 'b8;
				} else {
					v43 = v82;
					break 'b8;
				}
			} else {
				v43 = v57;
				break 'b8;
			}
		} else {
			v43 = v32;
			break 'b8;
		}
	}
	return v43;
}

/// `runs_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i155d2e55ed3cadb3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v20: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v35: R<4>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v46: R<4>;
	let mut v44: R<4>;
	'b3: {
		v0 = k;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v20 = lda_u64_o(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v0);
			v24 = lda_u8_o(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 2]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = cat_w(a1, R([vdupq_n_u32(0); 2]));
			v35 = lda_u64_o(add64(a0, add64(v20, mul64(splat64(8u64 as u64), v30))), v28);
			v40 = lda_u32_o(add64(a0, add64(v20, mul64(splat64(4u64 as u64), v30))), v29);
			v42 = bsl_w(v29, sx64(v40), v35);
			v46 = v42;
			break 'b3;
		} else {
			v44 = i22e3f1dab6bcb690(cx, fp.wrapping_add(0), v0, v10, a1, a2);
			v46 = v44;
			break 'b3;
		}
	}
	return v46;
}

/// `sk_labels_begin`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15a2b60fb5b96d1d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) {
	let mut v5: R<2>;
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

/// `chains_measure`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15a4b6a299eeb3d2(cx: Cx) {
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
	i81ba5c9b0e7bc861(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ic_data`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15cd18e2f38668d2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u64 {
	let mut v3: R<2>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((48u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(48u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `wv_step`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15e3c223888abed2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: bool;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v51: R<2>;
	let mut v54: u32;
	v2 = k;
	v12 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, 0u32, v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				'b7: {
					v31 = (v25 < a2);
					if v31 {
						v35 = bsl_r(v24, clt_r(splat(v25 as u32), v21), splat(if v31 { u32::MAX } else { 0 }));
						v38 = v35;
						break 'b7;
					} else {
						v38 = splat(if v31 { u32::MAX } else { 0 });
						break 'b7;
					}
				}
				v39 = v38;
				v40 = and_r(v24, v39);
				v41 = any(&v40);
				if v41 {
					v43 = add_r(v26, splat(8u32 as u32));
					v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v40, v43), 1);
					v51 = bsl_r(v40, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v46)))), v26);
					if v41 {
						v54 = v25.wrapping_add(1u32);
						(v24, v25, v26) = (v40, v54, v51);
						continue 'l1;
					} else {
						v29 = v51;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `merge_count`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i16114424a45f8b87(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	ie887ab12c5e821e4(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `merge_ixplaces_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i168ec921f771382b(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = ia7e1e6eda0a507b1(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `wv_xvalue`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i16d25af0bd5c46f4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v28: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: bool;
	let mut v43: bool;
	let mut v41: bool;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v48: bool;
	let mut v46: bool;
	let mut v53: bool;
	let mut v51: bool;
	let mut v58: bool;
	let mut v56: bool;
	let mut v65: i64;
	'b7: {
		'b5: {
			v2 = k;
			v20 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
			v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
			v24 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
			if ((v20 != 0u64)) {
				'b6: {
					v28 = (((v24.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v35 = (((v24.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v28.wrapping_mul(a1).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v36 = id8ab8ec48109f12a(cx, fp.wrapping_add(12288), v2, v22, v35);
					v37 = (v36 == 0u32);
					if v37 {
						v43 = v37;
						break 'b6;
					} else {
						v41 = (v36 == 5u32);
						v43 = v41;
						break 'b6;
					}
				}
				'b10: {
					if v43 {
						v48 = v43;
						break 'b10;
					} else {
						v46 = (v36 == 6u32);
						v48 = v46;
						break 'b10;
					}
				}
				'b13: {
					if v48 {
						v53 = v48;
						break 'b13;
					} else {
						v51 = (v36 == 10u32);
						v53 = v51;
						break 'b13;
					}
				}
				'b16: {
					if v53 {
						v58 = v53;
						break 'b16;
					} else {
						v56 = (v36 == 11u32);
						v58 = v56;
						break 'b16;
					}
				}
				if v58 {
					if ((((a2.wrapping_shr(8u32 as u32) & 255u32)) != 254u32)) {
						v65 = i5698a6d9f34db42e(cx, fp.wrapping_add(10752), v2, a0, a1, a2);
						v70 = splat64(v65 as u64);
						break 'b7;
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		v68 = i8473a6fbff343348(cx, fp.wrapping_add(10752), v2, a0, a1, a2);
		v70 = v68;
		break 'b7;
	}
	return v70;
}

