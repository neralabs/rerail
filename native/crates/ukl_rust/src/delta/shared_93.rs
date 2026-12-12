//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_segments_items`'s chunk of every lane.
pub(super) unsafe fn ifccf18c5a3dfe632(cx: Cx) {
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
	i8f959922f05475fd(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_end`, called.
pub(super) unsafe extern "C" fn ifcea34728cbd14c8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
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
		v36 = if74594e327578f6f(cx, fp.wrapping_add(3584), v2[0], v2[1], a0, v35[0], v35[1], a4);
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
					v61 = i7326e6ac7d05f1df(cx, fp.wrapping_add(3584), v55[0], v55[1], a0, v36[0], v36[1]);
					v62 = v61;
					v63 = and_r(v55, v62);
					v64 = any(&v63);
					if v64 {
						v67 = i16adaf3d435adaf1(cx, fp.wrapping_add(3584), v63[0], v63[1], a0, v35[0], v35[1]);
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
							v83 = { let c0: R<2> = add_r(sub_r(v80, splat(1u32 as u32)), splat(0u32 as u32)); i05ad92b8f2721b41(cx, fp.wrapping_add(3584), v74[0], v74[1], a1, c0[0], c0[1]) };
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
						v138 = i16adaf3d435adaf1(cx, fp.wrapping_add(3584), v93[0], v93[1], a0, v35[0], v35[1]);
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
								v167 = i05ad92b8f2721b41(cx, fp.wrapping_add(3584), v142[0], v142[1], a1, v166[0], v166[1]);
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
									v245 = i16adaf3d435adaf1(cx, fp.wrapping_add(5120), v242[0], v242[1], a0, v35[0], v35[1]);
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

/// `ch_shared`, called.
pub(super) unsafe extern "C" fn ifcede3d65c312186(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v15: bool;
	let mut v17: u32;
	let mut v30: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<2>;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v15 = false;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v30 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v21 = fla((fp as u64).wrapping_add(7936), 384);
			v22 = fla((fp as u64).wrapping_add(20224), 384);
			v23 = (fp as u64).wrapping_add(20224);
			v24 = (fp as u64).wrapping_add(65536);
			i2b9ec4c6a092bf0a(cx, fp.wrapping_add(33792), v2[0], v2[1], a0, v17, 0u32, a1[0], a1[1], a1[2], a1[3], 1u32, a2[0], a2[1], a2[2], a2[3], v23.wrapping_sub(v24));
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(20224), &v2, 384);
			v28 = i287fc33d2de4e71c(cx, fp.wrapping_add(33792), v2[0], v2[1], v21[0], v21[1], v21[2], v21[3]);
			(v32, v33, v34, v35) = (v2, v28, splat(if v15 { u32::MAX } else { 0 }), v10);
			'l4: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = cne_r(v33, splat(4294967295u32 as u32));
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							'b12: {
								v49 = { let c0: R<2> = splat(v17 as u32); let c1: R<2> = splat(2u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(33792), v45[0], v45[1], a0, c0[0], c0[1], v33[0], v33[1], c1[0], c1[1]) };
								v50 = ne64(v49, a3);
								v51 = v50;
								v52 = and_r(v45, v51);
								v53 = any(&v52);
								if v53 {
									v56 = { let c0: R<2> = splat(v17 as u32); let c1: R<2> = splat(5u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(33792), v52[0], v52[1], a0, c0[0], c0[1], v33[0], v33[1], c1[0], c1[1]) };
									v57 = fla((fp as u64).wrapping_add(32768), 8);
									v58 = { let c0: R<4> = splat64(a0 as u64); if618431f8f56b4a1(cx, fp.wrapping_add(33792), v52[0], v52[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a1[2], a1[3], v56[0], v56[1], v56[2], v56[3], v57[0], v57[1], v57[2], v57[3]) };
									v60 = bsl_r(v52, ceq_r(v58, splat(1u32 as u32)), v50);
									v63 = v60;
									break 'b12;
								} else {
									v63 = v50;
									break 'b12;
								}
							}
							v64 = v63;
							v65 = and_r(v45, v64);
							v66 = fla((fp as u64).wrapping_add(32768), 8);
							v67 = ld64n((fp as u64).wrapping_add(32768) as u64);
							v70 = and_r(v63, eq64(v67, a4));
							v71 = and_r(v45, v70);
							v72 = bsl_r(v71, splat(if true { u32::MAX } else { 0 }), v34);
							v73 = orr_r(v35, v71);
							v74 = bic_r(v45, v73);
							v75 = any(&v74);
							if v75 {
								v77 = i287fc33d2de4e71c(cx, fp.wrapping_add(33792), v74[0], v74[1], v21[0], v21[1], v21[2], v21[3]);
								(v32, v33, v34, v35) = (v74, v77, v72, v73);
								continue 'l4;
							} else {
								(v38, v39) = (v73, v72);
								break 'b9;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b9;
						}
					} else {
						(v38, v39) = (v35, v34);
						break 'b9;
					}
				}
				v40 = bic_r(v2, v38);
				v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v39);
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `wv_tuple`, called.
pub(super) unsafe extern "C" fn ifd1dce71bc661a0c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t, a7: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let mut v0: R<2>;
	let mut v11: R<4>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: u64;
	let mut v39: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	'b3: {
		v0 = k;
		v11 = fla((fp as u64).wrapping_add(45568), 296);
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = (l64(a1)[first(&v0) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a4)[first(&v0) & 7] as u64);
		v23 = eq64(a4, splat64(v21 as u64));
		v24 = bic_r(v0, v23);
		v25 = orr_r(v20, v24);
		v26 = (l64(a6)[first(&v0) & 7] as u64);
		v28 = eq64(a6, splat64(v26 as u64));
		v29 = bic_r(v0, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a5)[first(&v0) & 7] as u64);
		v33 = eq64(a5, splat64(v31 as u64));
		v34 = bic_r(v0, v33);
		v35 = orr_r(v30, v34);
		v36 = any(&v35);
		if v36 {
			v38 = (fp as u64).wrapping_add(45568);
			v39 = (fp as u64).wrapping_add(84480);
			iedc0047267d84efd(cx, fp.wrapping_add(65024), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a6[0], a6[1], a6[2], a6[3], a5[0], a5[1], a5[2], a5[3], 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v38.wrapping_sub(v39));
			break 'b3;
		} else {
			v43 = (fp as u64).wrapping_add(45568);
			v44 = (fp as u64).wrapping_add(84480);
			i33a26ea69f1697a5(cx, fp.wrapping_add(65024), v0[0], v0[1], v12, v16, v21, v26, v31, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v43.wrapping_sub(v44));
			break 'b3;
		}
	}
	v48 = fla((fp as u64).wrapping_add(8704), 296);
	cpyb((fp as u64).wrapping_add(8704), (fp as u64).wrapping_add(45568), &v0, 296);
	v50 = fla((fp as u64).wrapping_add(8984), 296);
	stj_u64(v0, a2, |j| (((fp as u64).wrapping_add(8984)).wrapping_add(j as u64 * 296)) as *mut u8);
	v52 = fla((fp as u64).wrapping_add(8992), 296);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(8992)).wrapping_add(j as u64 * 296)) as *mut u8);
	v54 = fla((fp as u64).wrapping_add(27648), 296);
	cpyb((fp as u64).wrapping_add(27648).wrapping_add((a7 as u64)), (fp as u64).wrapping_add(8704), &v0, 296);
	return ;
}

/// `consolidate_place_items_inner`, called.
pub(super) unsafe extern "C" fn ifdafd618ff81b072(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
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
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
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
								v143 = i3953c93f334c283f(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `wv_grp`, called.
pub(super) unsafe extern "C" fn ifdb8e950b37f113d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a7_2: uint32x4_t, a7_3: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t, a8_2: uint32x4_t, a8_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let a7 = R([a7_0, a7_1, a7_2, a7_3]);
	let a8 = R([a8_0, a8_1, a8_2, a8_3]);
	let mut v4: R<2>;
	let mut v24: R<2>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v38: R<4>;
	let mut v66: R<2>;
	let mut v43: R<2>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v93: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	'b3: {
		v4 = k;
		sta_u8(a4, v4, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
		sta_u8(a6, v4, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
		sta_u8(a8, v4, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
		v24 = if52a8bb1fb8a9c15(cx, fp.wrapping_add(3584), v4[0], v4[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
		v30 = lda_u64_o(add64(a0, cat_w(add_r(v24, mul_r(splat(8u32 as u32), add_r(a2, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v4);
		sta_u64(a5, v4, v30);
		v32 = if52a8bb1fb8a9c15(cx, fp.wrapping_add(3584), v4[0], v4[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
		v38 = lda_u64_o(add64(a0, cat_w(add_r(v32, mul_r(splat(8u32 as u32), add_r(a2, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v4);
		sta_u64(a7, v4, v38);
		if ((a3 == 6u32)) {
			v66 = splat(0u32 as u32);
			break 'b3;
		} else {
			'b6: {
				v43 = if52a8bb1fb8a9c15(cx, fp.wrapping_add(3584), v4[0], v4[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
				v49 = lda_u64_o(add64(a0, cat_w(add_r(v43, mul_r(splat(8u32 as u32), add_r(a2, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v4);
				v51 = ne64(and_r(v49, splat64((2i64 as i64) as u64)), splat64((0i64 as i64) as u64));
				v52 = if52a8bb1fb8a9c15(cx, fp.wrapping_add(3584), v4[0], v4[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
				v58 = lda_u64_o(add64(a0, cat_w(add_r(v52, mul_r(splat(8u32 as u32), add_r(a2, splat(8u32 as u32)))), R([vdupq_n_u32(0); 2]))), v4);
				v59 = lo::<2, 4>(v58);
				v61 = ceq_r(v59, splat(1u32 as u32));
				v62 = and_r(v4, v61);
				v63 = bic_r(v4, v61);
				v64 = any(&v62);
				if v64 {
					sta_u8(a4, v62, and_r(v51, splat(1)));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b11: {
				v71 = any(&v63);
				if v71 {
					'b12: {
						v74 = ceq_r(v59, splat(2u32 as u32));
						v75 = and_r(v63, v74);
						v76 = bic_r(v63, v74);
						v77 = any(&v75);
						if v77 {
							sta_u8(a8, v75, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)));
							break 'b12;
						} else {
							break 'b12;
						}
					}
					v93 = any(&v76);
					if v93 {
						v95 = v51;
						v96 = and_r(v76, v95);
						v97 = lda_u64(a5, v96);
						v98 = lda_u64(a7, v96);
						v102 = ceq_r(and_r(v51, eq64(v97, v98)), R([vdupq_n_u32(0); 2]));
						v103 = and_r(v76, v102);
						v104 = any(&v103);
						if v104 {
							sta_u8(a4, v103, and_r(v51, splat(1)));
							sta_u8(a6, v103, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)));
							break 'b11;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			v80 = cne_r(lda_u8(a4, v4), R([vdupq_n_u32(0); 2]));
			v81 = v80;
			v82 = bic_r(v4, v81);
			v83 = bsl_r(v82, splat(0u32 as u32), splat(1u32 as u32));
			v84 = cne_r(lda_u8(a6, v4), R([vdupq_n_u32(0); 2]));
			v85 = v84;
			v86 = bic_r(v4, v85);
			v88 = add_r(v83, bsl_r(v86, splat(0u32 as u32), splat(1u32 as u32)));
			v66 = v88;
			break 'b3;
		}
	}
	return v66;
}

/// `clif_t_hop`, called.
pub(super) unsafe extern "C" fn ifdfb37873c6ce703(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v12: u32;
	let mut v15: u64;
	let mut v23: u32;
	let mut v21: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v43: u32;
	'b3: {
		v0 = k;
		if ((a3 == 4294967295u32)) {
			v14 = 4294967295u32;
			break 'b3;
		} else {
			v12 = a3.wrapping_add(1u32);
			v14 = v12;
			break 'b3;
		}
	}
	'b6: {
		v15 = (a3 as u64);
		if ((v15.wrapping_add(((a4 as u64))) > 4294967295u64)) {
			v23 = 4294967295u32;
			break 'b6;
		} else {
			v21 = a3.wrapping_add(a4);
			v23 = v21;
			break 'b6;
		}
	}
	'b9: {
		if ((v23 < v14)) {
			v28 = v14;
			break 'b9;
		} else {
			v28 = v23;
			break 'b9;
		}
	}
	'b12: {
		v33 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v28 < v33)) {
			v38 = v28;
			break 'b12;
		} else {
			v38 = v33;
			break 'b12;
		}
	}
	'b15: {
		if ((v38 < v14)) {
			v43 = v14;
			break 'b15;
		} else {
			v43 = v38;
			break 'b15;
		}
	}
	return v43;
}

/// `wv_xv`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ifdfc882df3471153(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v14: i64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v50: R<4>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v14 = 0i64;
		v16 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(264u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(268u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(272u64) as u64)) as *const u32).read_unaligned();
		v28 = add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), a3))));
		v31 = ldg_u32_o((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v0, v28), 1);
		v33 = ceq_r(v31, splat(1u32 as u32));
		v34 = and_r(v0, v33);
		v35 = any(&v34);
		if v35 {
			v37 = i9a6ab989dbbe4154(cx, fp.wrapping_add(11264), v34[0], v34[1], a0, a1[0], a1[1], a3[0], a3[1]);
			v38 = i4bb2ef7e66d36c17(cx, fp.wrapping_add(11264), v34[0], v34[1], a0, v18, v20, v22, v24, v37[0], v37[1]);
			(v41, v42) = (v34, v38);
			break 'b3;
		} else {
			(v41, v42) = (v5, splat64(v14 as u64));
			break 'b3;
		}
	}
	'b6: {
		v43 = bic_r(v0, v41);
		v44 = any(&v43);
		if v44 {
			v46 = ieba1eaf9c32e3ef1(cx, fp.wrapping_add(11264), v43[0], v43[1], a0, a1[0], a1[1], v28[0], v28[1]);
			v47 = bsl_w(v43, v46, v42);
			v50 = v47;
			break 'b6;
		} else {
			v50 = v42;
			break 'b6;
		}
	}
	return v50;
}

/// `clif_tape_start`, called.
pub(super) unsafe extern "C" fn ife137fde67212fae(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v17: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v39: R<2>;
	let mut v28: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	'b3: {
		v0 = k;
		v14 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 17u32)) {
			v17 = i68f878073d18c831(cx, fp.wrapping_add(3072), v0[0], v0[1], a0, a1, a2, a3[0], a3[1]);
			v22 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v24 = clt_r(v17, splat(v22 as u32));
			v25 = bic_r(v0, v24);
			v26 = bsl_r(v25, splat(v22 as u32), v17);
			v39 = v26;
			break 'b3;
		} else {
			v28 = id2ed29b2b91e91f7(cx, fp.wrapping_add(3072), v0[0], v0[1], a0, a1, a2, a3[0], a3[1]);
			v33 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v35 = clt_r(v28, splat(v33 as u32));
			v36 = bic_r(v0, v35);
			v37 = bsl_r(v36, splat(v33 as u32), v28);
			v39 = v37;
			break 'b3;
		}
	}
	return v39;
}

/// `wv_adder`, called.
pub(super) unsafe extern "C" fn ife144141004f616e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v13 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(((v13.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v18.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 <= v22)) {
			(v25, v26, v27) = (0u32, v5, v11);
			'l3: loop {
				'b7: {
					v28 = ib7895ca422e7f5ad(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, v25);
					v32 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v32 == a2)) {
						v42 = orr_r(v26, v1);
						(v45, v46) = (v42, v28);
						break 'b7;
					} else {
						(v45, v46) = (v26, v27);
						break 'b7;
					}
				}
				v47 = bic_r(v1, v45);
				v48 = any(&v47);
				if v48 {
					v50 = v25.wrapping_add(1u32);
					if v48 {
						if ((v50 <= v22)) {
							(v25, v26, v27) = (v50, v45, v46);
							continue 'l3;
						} else {
							(v35, v36) = (v45, v46);
							break 'b4;
						}
					} else {
						(v35, v36) = (v45, v46);
						break 'b4;
					}
				} else {
					(v35, v36) = (v45, v46);
					break 'b4;
				}
			}
		} else {
			(v35, v36) = (v5, v11);
			break 'b4;
		}
	}
	v37 = bic_r(v1, v35);
	return (if any(&v37) { 4294967295u32 } else { v36 });
}

/// `delta_batch_out_inner`, called.
pub(super) unsafe extern "C" fn ife23eb89faa2d4cf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let a0: u64 = (*cx.argv.add(0) as u64);
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let mut v7: R<2>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: bool;
	let mut v59: R<2>;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v63: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: u64;
	let mut v71: u32;
	let mut v72: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v99: u32;
	let mut v128: u32;
	let mut v111: u64;
	let mut v116: u32;
	let mut v120: u32;
	v7 = k;
	v20 = (((a0 as u64)) as *const u32).read_unaligned();
	v22 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v28 = cne_r(a3, splat(0u32 as u32));
	v29 = and_r(v7, v28);
	v30 = bic_r(v7, v29);
	v31 = any(&v30);
	if v31 {
		if v31 {
			if ((0u32 < v20)) {
				v35 = 0u32;
				'l7: loop {
					'b10: {
						v42 = a1.wrapping_add((((v35.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						v43 = v42.wrapping_add(360u64);
						v44 = (((v43 as u64)) as *const u32).read_unaligned();
						v45 = (v44 != 0u32);
						if v45 {
							v59 = splat(if v45 { u32::MAX } else { 0 });
							break 'b10;
						} else {
							v55 = (((v42.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v57 = bsl_r(v30, splat(if ((v55 != 0u32)) { u32::MAX } else { 0 }), splat(if v45 { u32::MAX } else { 0 }));
							v59 = v57;
							break 'b10;
						}
					}
					'b15: {
						v60 = v59;
						v61 = and_r(v30, v60);
						v62 = a2.wrapping_add(0u64);
						v63 = (((base_on(&v61, (v62 as u64)) as u64)) as *const u32).read_unaligned();
						v66 = and_r(v59, splat(if ((v63 == 0u32)) { u32::MAX } else { 0 }));
						v67 = and_r(v30, v66);
						v68 = any(&v67);
						if v68 {
							'b16: {
								v70 = a2.wrapping_add(4u64);
								v71 = v22.wrapping_shl(2u32 as u32);
								v72 = (((v43 as u64)) as *const u32).read_unaligned();
								if ((v72 != 0u32)) {
									v79 = 1u32;
									break 'b16;
								} else {
									v79 = 0u32;
									break 'b16;
								}
							}
							'b24: {
								v80 = (v71 | v79);
								v82 = (((v42.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								if ((v82 != 0u32)) {
									v87 = 2u32;
									break 'b24;
								} else {
									v87 = 0u32;
									break 'b24;
								}
							}
							(((v70 as u64)) as *mut u32).write_unaligned(((v80 | v87)));
							(((v62 as u64)) as *mut u32).write_unaligned(1u32);
							break 'b15;
						} else {
							break 'b15;
						}
					}
					'b23: {
						if v31 {
							if ((0u32 < v24)) {
								v92 = 0u32;
								'l25: loop {
									'b32: {
										v99 = (((a2.wrapping_add((((v26.wrapping_add(v35.wrapping_mul(v24)).wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v99 != 4294967295u32)) {
											v111 = a2.wrapping_add((((72u32.wrapping_add(v99) as u64)).wrapping_mul(4u64)));
											v116 = (((v42.wrapping_add((((60u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v111 as u64)) as *mut u32).write_unaligned(v116);
											break 'b32;
										} else {
											break 'b32;
										}
									}
									if v31 {
										v120 = v92.wrapping_add(1u32);
										if v31 {
											if ((v120 < v24)) {
												v92 = v120;
												continue 'l25;
											} else {
												break 'b23;
											}
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
					if v31 {
						v128 = v35.wrapping_add(1u32);
						if v31 {
							if ((v128 < v20)) {
								v35 = v128;
								continue 'l7;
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

/// `cache_is_key`, called.
pub(super) unsafe extern "C" fn ife49506a2a947d4b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v33: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v39: R<4>;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: u32;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v67: u32;
	'b5: {
		v3 = k;
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v17 = cne_r(v16, a2);
		v18 = v17;
		v19 = bic_r(v3, v18);
		v20 = add_r(a1, splat(4u32 as u32));
		v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
		v26 = orr_r(v17, cne_r(v23, splat(a3 as u32)));
		v27 = and_r(v3, v26);
		v28 = bic_r(v3, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				if v29 {
					if ((0u32 < a3)) {
						(v35, v36, v37, v38) = (v28, 0u32, splat(if false { u32::MAX } else { 0 }), v27);
						'l9: loop {
							v39 = add64(v15, splat64(8u64 as u64));
							v41 = (2u32.wrapping_mul(v36) as u64);
							v43 = ld_u16(base_on(&v35, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v41 as u64))), ix_on(v35, a1), 1);
							v44 = v43;
							v48 = (((base_on(&v35, (a4.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v50 = cne_r(v44, splat(v48 as u32));
							v51 = and_r(v35, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v37);
							v53 = orr_r(v38, v51);
							v54 = bic_r(v35, v53);
							v55 = any(&v54);
							if v55 {
								v67 = v36.wrapping_add(1u32);
								if v55 {
									if ((v67 < a3)) {
										(v35, v36, v37, v38) = (v54, v67, v52, v53);
										continue 'l9;
									} else {
										(v57, v58) = (v53, v52);
										break 'b8;
									}
								} else {
									(v57, v58) = (v53, v52);
									break 'b8;
								}
							} else {
								(v57, v58) = (v53, v52);
								break 'b8;
							}
						}
					} else {
						(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v59 = bic_r(v28, v57);
			v60 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
			v33 = v60;
			break 'b5;
		} else {
			v33 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v33;
}

/// `consolidate_segments_inner`, called.
pub(super) unsafe extern "C" fn ife50ed90a2817cfb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: R<4>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(55808);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(38912), v5[0], v5[1], v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i21caf6f2fed31640(cx, fp.wrapping_add(38912), v5[0], v5[1], a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i7ae4700ab417ae6a(cx, fp.wrapping_add(38912), v5[0], v5[1], v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(58880);
				i767a4e028e321af8(cx, fp.wrapping_add(38912), v98[0], v98[1], v48, v63, v66, true, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v98[0], v98[1], v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(41984);
				i7489e3539928ab5c(cx, fp.wrapping_add(38912), v98[0], v98[1], v110, v107[0], v107[1], v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v98[0], v98[1], v48, v115);
				v117 = fla((fp as u64).wrapping_add(33792), 64);
				idc7c6a2557c812b3(cx, fp.wrapping_add(38912), v98[0], v98[1], v101[0], v101[1], v101[2], v101[3], v117[0], v117[1], v117[2], v117[3], v89[0], v89[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `k0_pass_docs_items_inner`, called.
pub(super) unsafe extern "C" fn ife6dbd37fb177a72(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v7[0], v7[1], v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i8de33ad058794304(cx, fp.wrapping_add(27136), v58[0], v58[1], v64);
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
			if v59 {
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
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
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
							v131 = bic_r(v58, v108);
							if v110 {
								v135 = a2.wrapping_add(((v79.wrapping_mul(v47) as u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v138 = (fp as u64).wrapping_add(28672);
								core::ptr::copy((v48 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v140 = (((v135 as u64)) as *const u64).read_unaligned();
								v142 = ifb64803d849ff25c(cx, fp.wrapping_add(35328), v109[0], v109[1], v138, ((v140 as u32)));
								v144 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v145 = (v144 as u32);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v42;
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v148 as u32)))[first(&v58) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v58[0], v58[1], v86, v150);
						if v59 {
							v153 = v79.wrapping_add(1u32);
							if v59 {
								if ((v153 < v45)) {
									v79 = v153;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v58[0], v58[1]);
		return ;
	} else {
		return ;
	}
}

/// `wv_dvalue`, called.
pub(super) unsafe extern "C" fn ife87cac5b4fc69c6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: i64, a3: u64, a4: u32, a5: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v28: i64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v34: u32;
	let mut v41: u32;
	let mut v46: u64;
	let mut v47: i64;
	let mut v51: u32;
	let mut v53: u32;
	let mut v60: u32;
	let mut v61: i64;
	let mut v63: bool;
	let mut v68: bool;
	let mut v66: bool;
	let mut v82: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v80: u32;
	let mut v83: i64;
	'b3: {
		v1 = k;
		v18 = (a5 & 255u32);
		v20 = (a5.wrapping_shr(8u32 as u32) & 255u32);
		v22 = (a5.wrapping_shr(16u32 as u32) & 255u32);
		if ((v20 == 255u32)) {
			v28 = a2;
			break 'b3;
		} else {
			if ((v20 == 253u32)) {
				v31 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
				v32 = 4u32.wrapping_add(v18);
				v34 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v41 = (((a3.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v34.wrapping_mul(a4).wrapping_add(v32))) as u64))) as u64)) as *const u32).read_unaligned();
				v46 = (((v31.wrapping_add(((384u32.wrapping_add(16u32.wrapping_mul(v41)) as u64))) as u64)) as *const u64).read_unaligned();
				v47 = (v46 as i64);
				v28 = v47;
				break 'b3;
			} else {
				if ((v20 == 252u32)) {
					v51 = 4u32.wrapping_add(v18);
					v53 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v60 = (((a3.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v53.wrapping_mul(a4).wrapping_add(v51))) as u64))) as u64)) as *const u32).read_unaligned();
					v61 = (v60 as i64);
					v28 = v61;
					break 'b3;
				} else {
					'b10: {
						v63 = (v20 == 6u32);
						if v63 {
							v68 = v63;
							break 'b10;
						} else {
							v66 = (v18 == 255u32);
							v68 = v66;
							break 'b10;
						}
					}
					'b13: {
						if v68 {
							v82 = 0u32;
							break 'b13;
						} else {
							v71 = 4u32.wrapping_add(v18);
							v73 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v80 = (((a3.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v73.wrapping_mul(a4).wrapping_add(v71))) as u64))) as u64)) as *const u32).read_unaligned();
							v82 = v80;
							break 'b13;
						}
					}
					v83 = if048953f4f05067a(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, a1, a2, v20, v82, v22);
					v28 = v83;
					break 'b3;
				}
			}
		}
	}
	return v28;
}

/// `delta_runs_end`, called.
pub(super) unsafe extern "C" fn ife9e29b8bc2b53e8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) -> u64 {
	let k = R([k_0, k_1]);
	let mut v6: R<2>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u32;
	let mut v28: u64;
	let mut v24: u8;
	let mut v29: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v45: u32;
	let mut v62: u64;
	let mut v66: u64;
	let mut v51: u64;
	let mut v52: bool;
	let mut v63: u64;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: u64;
	let mut v54: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v88: u64;
	let mut v86: bool;
	let mut v99: u64;
	let mut v102: u64;
	let mut v103: bool;
	let mut v105: u32;
	'b4: {
		v6 = k;
		v16 = 1103u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v17 = (0u32 < a1);
		if v17 {
			(v19, v20) = (v16, 0u32);
			'l3: loop {
				'b9: {
					v24 = (((a0.wrapping_add(((376u32.wrapping_add(v20) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v24 as u32)) == 1u32)) {
						v45 = 8u32;
						break 'b9;
					} else {
						v45 = 4u32;
						break 'b9;
					}
				}
				v51 = v19.wrapping_add((((v45 as u64)).wrapping_mul(a2))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v52 = any(&v6);
				if v52 {
					v54 = v20.wrapping_add(1u32);
					if v52 {
						if ((v54 < a1)) {
							(v19, v20) = (v51, v54);
							continue 'l3;
						} else {
							v28 = v51;
							break 'b4;
						}
					} else {
						v28 = v51;
						break 'b4;
					}
				} else {
					v28 = v51;
					break 'b4;
				}
			}
		} else {
			v28 = v16;
			break 'b4;
		}
	}
	'b11: {
		v29 = 4u64.wrapping_mul(a2);
		v37 = v28.wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v38 = 2u64.wrapping_mul(a2);
		if ((16u64 < v38)) {
			v62 = 16u64;
			'l10: loop {
				v63 = v62.wrapping_mul(2u64);
				v64 = any(&v6);
				if v64 {
					if ((v63 < v38)) {
						v62 = v63;
						continue 'l10;
					} else {
						v66 = v63;
						break 'b11;
					}
				} else {
					v66 = v63;
					break 'b11;
				}
			}
		} else {
			v66 = 16u64;
			break 'b11;
		}
	}
	'b23: {
		v67 = 4u64.wrapping_mul(v66);
		v75 = v37.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		if v17 {
			(v84, v85) = (0u32, v75);
			'l22: loop {
				'b28: {
					v86 = i9eaada7e1fd6d192(cx, fp.wrapping_add(2048), v6[0], v6[1], a0, v84);
					if v86 {
						v99 = v85.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
						v102 = v99;
						break 'b28;
					} else {
						v102 = v85;
						break 'b28;
					}
				}
				v103 = any(&v6);
				if v103 {
					v105 = v84.wrapping_add(1u32);
					if v103 {
						if ((v105 < a1)) {
							(v84, v85) = (v105, v102);
							continue 'l22;
						} else {
							v88 = v102;
							break 'b23;
						}
					} else {
						v88 = v102;
						break 'b23;
					}
				} else {
					v88 = v102;
					break 'b23;
				}
			}
		} else {
			v88 = v75;
			break 'b23;
		}
	}
	return v88;
}

/// `ord_of`, called.
pub(super) unsafe extern "C" fn ifebb35423bcc784c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v106: u64;
	let mut v111: u32;
	let mut v114: u32;
	let mut v116: bool;
	let mut v118: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v54: u64;
	let mut v55: u32;
	let mut v57: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v67: u64;
	let mut v68: u32;
	let mut v73: u64;
	let mut v75: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v85: u32;
	let mut v87: u32;
	let mut v92: u64;
	let mut v93: u32;
	let mut v94: u32;
	let mut v98: u64;
	let mut v99: u32;
	let mut v102: u64;
	let mut v103: u64;
	v2 = k;
	v20 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v20 as u64) as *mut u8, 16);
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = ifb64803d849ff25c(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v23);
	v25 = (fp as u64).wrapping_add(6912);
	v27 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v28 = (fp as u64).wrapping_add(11520);
	v29 = (fp as u64).wrapping_add(27648);
	ide13e63d023e53ae(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v27, v28.wrapping_sub(v29));
	core::ptr::copy((v28 as u64) as *const u8, (v25 as u64) as *mut u8, 80);
	v33 = (fp as u64).wrapping_add(7008);
	v34 = (fp as u64).wrapping_add(6152);
	v35 = (((v34 as u64)) as *const u32).read_unaligned();
	(((v33 as u64)) as *mut u32).write_unaligned(v35);
	v38 = 0u32;
	'l1: loop {
		'b4: {
			v39 = v25.wrapping_add(80u64);
			v42 = v39.wrapping_add((((v38 as u64)).wrapping_mul(4u64)));
			v43 = (((v34 as u64)) as *const u32).read_unaligned();
			if ((v38 < v43)) {
				v106 = (((v20 as u64)) as *const u64).read_unaligned();
				v111 = (((v106.wrapping_shr(((16u32.wrapping_mul(v38) as u64)) as u32) as u32)) & 65535u32);
				v114 = v111;
				break 'b4;
			} else {
				v114 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			(((v42 as u64)) as *mut u32).write_unaligned(v114);
			v116 = any(&v2);
			if v116 {
				v118 = v38.wrapping_add(1u32);
				if v116 {
					if ((v118 < 4u32)) {
						v38 = v118;
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v46 = (fp as u64).wrapping_add(7016);
		v47 = (fp as u64).wrapping_add(6156);
		v48 = (((v47 as u64)) as *const u32).read_unaligned();
		(((v46 as u64)) as *mut u32).write_unaligned(v48);
		v50 = (fp as u64).wrapping_add(7048);
		v51 = (((v47 as u64)) as *const u32).read_unaligned();
		v52 = (fp as u64).wrapping_add(19456);
		core::ptr::copy((v25 as u64) as *const u8, (v52 as u64) as *mut u8, 104);
		v54 = (fp as u64).wrapping_add(19552);
		v55 = (((v54 as u64)) as *const u32).read_unaligned();
		v57 = i051ff05b060bf234(cx, fp.wrapping_add(23552), v2[0], v2[1], v24, v51, v55, v52.wrapping_add(80u64));
		(((v50 as u64)) as *mut u8).write_unaligned((((v57 != 4294967295u32)) as u8));
		v60 = (fp as u64).wrapping_add(7020);
		v61 = (fp as u64).wrapping_add(6960);
		v62 = (((v61 as u64)) as *const u32).read_unaligned();
		v63 = (fp as u64).wrapping_add(6956);
		v64 = (((v63 as u64)) as *const u32).read_unaligned();
		(((v60 as u64)) as *mut u32).write_unaligned(v62.wrapping_sub(v64));
		v67 = (fp as u64).wrapping_add(7024);
		v68 = (((v60 as u64)) as *const u32).read_unaligned();
		(((v67 as u64)) as *mut u32).write_unaligned(v68.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
		v73 = (fp as u64).wrapping_add(7028);
		v75 = (((v24.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		(((v73 as u64)) as *mut u32).write_unaligned(384u32.wrapping_add(((v75 as u32))));
		v79 = (fp as u64).wrapping_add(7032);
		v80 = (((v73 as u64)) as *const u32).read_unaligned();
		(((v79 as u64)) as *mut u32).write_unaligned(v80.wrapping_add(32u32));
		v83 = (fp as u64).wrapping_add(7036);
		v84 = (((v79 as u64)) as *const u32).read_unaligned();
		v85 = (((v60 as u64)) as *const u32).read_unaligned();
		v87 = 4u32.wrapping_mul(v85).wrapping_add(7u32);
		(((v83 as u64)) as *mut u32).write_unaligned(v84.wrapping_add(((v87 & ((!7u32))))));
		v92 = (fp as u64).wrapping_add(7040);
		v93 = (((v83 as u64)) as *const u32).read_unaligned();
		v94 = (((v67 as u64)) as *const u32).read_unaligned();
		(((v92 as u64)) as *mut u32).write_unaligned(v93.wrapping_add(8u32.wrapping_mul(v94)));
		v98 = (fp as u64).wrapping_add(7044);
		v99 = (((v92 as u64)) as *const u32).read_unaligned();
		(((v98 as u64)) as *mut u32).write_unaligned(v99.wrapping_add(16u32));
		v102 = (fp as u64).wrapping_add(14336);
		v103 = a3.wrapping_add(v102);
		core::ptr::copy((v25 as u64) as *const u8, (v103 as u64) as *mut u8, 144);
		return ;
	}
}

/// `ic_runs`, called.
pub(super) unsafe extern "C" fn iff154f27b436fcf9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v3: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<2>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i729336f92c7873b8(cx, fp.wrapping_add(0), v3[0], v3[1], v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `anti_rows_clear_inner`, called.
pub(super) unsafe extern "C" fn iff1d000bde4deba2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v125: u32;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v8[0], v8[1], v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v8[0], v8[1], a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v8[0], v8[1], v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v107 = (((v71.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					if ((((v107.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v114 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v115 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v103[0], v103[1], v53, v114);
						v117 = (((v115.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v118 = 320u32.wrapping_add(v117);
						v120 = (((v115.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v122 = v118.wrapping_sub(v120).checked_div(4u32).unwrap_or(0);
						v125 = v122;
						break 'b12;
					} else {
						v125 = 0u32;
						break 'b12;
					}
				}
				v127 = clt_r(v94, splat(v125 as u32));
				v128 = and_r(v103, v127);
				v129 = any(&v128);
				if v129 {
					v131 = v68.wrapping_add(8u64);
					v132 = (((v131 as u64)) as *const u32).read_unaligned();
					v133 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v128[0], v128[1], v53, v132);
					v134 = (((v131 as u64)) as *const u32).read_unaligned();
					v135 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v128[0], v128[1], v53, v134);
					v137 = (((v135.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = add_r(splat(v137 as u32), mul_r(splat(4u32 as u32), v94));
					stg_u32_o((0u64.wrapping_add((v133 as u64))) as *mut u8, v139, 1, v128, splat(0u32 as u32));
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

/// `own_get`, called.
pub(super) unsafe extern "C" fn iff42f3be10bc96c4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v10: i64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v46: R<4>;
	'b3: {
		v0 = k;
		v10 = 0i64;
		v14 = lda_u32(add64(a0, splat64(24u64 as u64)), v0);
		v16 = cne_r(v14, splat(0u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v16);
		v19 = any(&v17);
		if v19 {
			v21 = add64(a0, splat64(32u64 as u64));
			v23 = lda_u64(add64(a0, splat64(8u64 as u64)), v17);
			v25 = lda_u32(add64(a0, splat64(20u64 as u64)), v17);
			v30 = lda_u32_o(add64(v23, cat_w(add_r(v25, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v17);
			v31 = i76d493d4ee7a643e(cx, fp.wrapping_add(9216), v17[0], v17[1], v21[0], v21[1], v21[2], v21[3], v30[0], v30[1], a2[0], a2[1]);
			v34 = v31;
			break 'b3;
		} else {
			v34 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v35 = any(&v18);
		if v35 {
			v37 = lda_u64(a0, v18);
			v39 = lda_u32(add64(a0, splat64(16u64 as u64)), v18);
			v41 = { let c0: R<2> = add_r(v39, splat(40u32 as u32)); i9f5028923452c466(cx, fp.wrapping_add(10752), v18[0], v18[1], v37[0], v37[1], v37[2], v37[3], c0[0], c0[1], a1[0], a1[1], a2[0], a2[1]) };
			v43 = bsl_w(v18, v41, v34);
			v46 = v43;
			break 'b6;
		} else {
			v46 = v34;
			break 'b6;
		}
	}
	return v46;
}

/// `rr_text`, called.
pub(super) unsafe extern "C" fn iff45a1e970af2db8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	v1 = k;
	v7 = fla((fp as u64).wrapping_add(512), 24);
	zrob((fp as u64).wrapping_add(512), &v1, 24);
	v9 = lda_u64(a0, v1);
	stj_u64(v1, v9, |j| (((fp as u64).wrapping_add(512)).wrapping_add(j as u64 * 24)) as *mut u8);
	v11 = fla((fp as u64).wrapping_add(520), 24);
	v12 = add64(a0, splat64(8u64 as u64));
	v13 = lda_u64(v12, v1);
	v14 = add64(a0, splat64(40u64 as u64));
	v15 = lda_u64(v12, v1);
	v16 = i2981b90a5f8a48c2(cx, fp.wrapping_add(2560), v1[0], v1[1], v13[0], v13[1], v13[2], v13[3], v14[0], v14[1], v14[2], v14[3], v15[0], v15[1], v15[2], v15[3], a1[0], a1[1]);
	stj_u32(v1, v16, |j| (((fp as u64).wrapping_add(520)).wrapping_add(j as u64 * 24)) as *mut u8);
	v18 = fla((fp as u64).wrapping_add(524), 24);
	v19 = lda_u64(v12, v1);
	v20 = lda_u64(v12, v1);
	v21 = id4339afcbeb01e3c(cx, fp.wrapping_add(2560), v1[0], v1[1], v19[0], v19[1], v19[2], v19[3], v14[0], v14[1], v14[2], v14[3], v20[0], v20[1], v20[2], v20[3], a1[0], a1[1]);
	stj_u32(v1, v21, |j| (((fp as u64).wrapping_add(524)).wrapping_add(j as u64 * 24)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(528), 24);
	stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(528)).wrapping_add(j as u64 * 24)) as *mut u8);
	v25 = fla((fp as u64).wrapping_add(1536), 24);
	cpyb((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `rr_view`, called.
pub(super) unsafe extern "C" fn iff7764fe6c75182a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v25: R<2>;
	let mut v52: u32;
	let mut v57: bool;
	let mut v62: u32;
	let mut v59: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v86: u64;
	let mut v88: u32;
	let mut v90: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v119: u32;
	let mut v124: u32;
	let mut v125: bool;
	let mut v126: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v147: u64;
	let mut v100: u8;
	let mut v101: u32;
	let mut v103: u8;
	let mut v104: u32;
	let mut v106: u8;
	let mut v107: u32;
	let mut v109: u32;
	let mut v111: u32;
	let mut v113: u8;
	let mut v116: u32;
	let mut v193: u32;
	let mut v194: u32;
	let mut v156: u32;
	let mut v198: u8;
	let mut v199: u32;
	let mut v203: u32;
	let mut v158: u64;
	let mut v229: u32;
	let mut v162: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v221: u64;
	let mut v224: u64;
	let mut v226: u32;
	let mut v237: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v241: u64;
	let mut v246: u32;
	let mut v176: u32;
	let mut v256: u32;
	let mut v180: u32;
	let mut v249: u64;
	let mut v251: u32;
	let mut v254: u32;
	let mut v150: u32;
	let mut v184: u32;
	let mut v151: u64;
	let mut v188: u32;
	let mut v266: u64;
	let mut v268: u64;
	let mut v269: u64;
	let mut v270: bool;
	let mut v272: bool;
	let mut v275: bool;
	let mut v277: u32;
	let mut v280: u32;
	v25 = k;
	v52 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v52 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v57 = any(&v25);
			if v57 {
				v62 = v52.wrapping_add(1u32);
				if v57 {
					if ((v62 < 35u32)) {
						v52 = v62;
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
		'b11: {
			v59 = a2.wrapping_add(136u64);
			if ((a1 > 4294967295u64)) {
				v72 = 4294967295u64;
				break 'b11;
			} else {
				v72 = a1;
				break 'b11;
			}
		}
		(((v59 as u64)) as *mut u32).write_unaligned(((v72 as u32)));
		if ((a1 < 128u64)) {
			return ;
		} else {
			'b48: {
				'b18: {
					v78 = a2.wrapping_add(4u64);
					v80 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					(((v78 as u64)) as *mut u32).write_unaligned(v80);
					(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
					(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
					v86 = a2.wrapping_add(92u64);
					v88 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					(((v86 as u64)) as *mut u32).write_unaligned(v88);
					v90 = a2.wrapping_add(100u64);
					v92 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					(((v90 as u64)) as *mut u32).write_unaligned(v92.wrapping_add(1u32));
					v96 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v96 == 1414548820u32)) {
						v119 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v119 == 927092801u32)) {
							'b22: {
								v124 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v125 = (v124 == 1u32);
								v126 = (v125 as u32);
								(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
								v129 = a2.wrapping_add(20u64);
								v131 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								(((v129 as u64)) as *mut u32).write_unaligned(v131);
								v133 = a2.wrapping_add(24u64);
								v135 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								(((v133 as u64)) as *mut u32).write_unaligned(v135);
								v137 = a2.wrapping_add(28u64);
								v139 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								(((v137 as u64)) as *mut u32).write_unaligned(v139);
								(((a2.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v126);
								v143 = a2.wrapping_add(36u64);
								v145 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
								(((v143 as u64)) as *mut u32).write_unaligned(v145);
								v147 = a2.wrapping_add(40u64);
								if v125 {
									v156 = 12u32;
									break 'b22;
								} else {
									v156 = 15u32;
									break 'b22;
								}
							}
							'b30: {
								(((v147 as u64)) as *mut u32).write_unaligned(v156);
								v158 = a2.wrapping_add(44u64);
								if v125 {
									v162 = 2863311531u32;
									break 'b30;
								} else {
									v162 = 2290649225u32;
									break 'b30;
								}
							}
							'b38: {
								(((v158 as u64)) as *mut u32).write_unaligned(v162);
								v164 = a2.wrapping_add(96u64);
								v166 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								(((v164 as u64)) as *mut u32).write_unaligned(v166);
								v169 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v170 = (((v129 as u64)) as *const u32).read_unaligned();
								if ((v170 > v169)) {
									break 'b38;
								} else {
									v176 = (((v133 as u64)) as *const u32).read_unaligned();
									if ((v176 > v169)) {
										break 'b38;
									} else {
										v180 = (((v137 as u64)) as *const u32).read_unaligned();
										if ((v180 > v169)) {
											break 'b38;
										} else {
											v184 = (((v143 as u64)) as *const u32).read_unaligned();
											if ((v184 > v169)) {
												break 'b38;
											} else {
												v188 = (((v164 as u64)) as *const u32).read_unaligned();
												if ((v188 > v169)) {
													break 'b38;
												} else {
													v150 = v169;
													break 'b48;
												}
											}
										}
									}
								}
							}
							(((v78 as u64)) as *mut u32).write_unaligned(0u32);
							return ;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				v100 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
				v101 = (v100 as u32);
				v103 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
				v104 = (v103 as u32);
				v106 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
				v107 = (v106 as u32);
				v109 = (v101 | v104.wrapping_shl(4u32 as u32));
				v111 = (v109 | v107.wrapping_shl(8u32 as u32));
				v113 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
				v116 = (v111 | (((v113 as u32)).wrapping_shl(12u32 as u32)));
				(v193, v194) = (0u32, v116);
				'l21: loop {
					'b29: {
						v198 = (((a0.wrapping_add(((32u32.wrapping_add(v193) as u64))) as u64)) as *const u8).read_unaligned();
						v199 = (v198 as u32);
						v203 = (v194 | v199.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v193)) as u32));
						if v57 {
							v229 = v193.wrapping_add(1u32);
							if v57 {
								if ((v229 < 4u32)) {
									(v193, v194) = (v229, v203);
									continue 'l21;
								} else {
									break 'b29;
								}
							} else {
								break 'b29;
							}
						} else {
							break 'b29;
						}
					}
					(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
					(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v203);
					v209 = a2.wrapping_add(20u64);
					v211 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					(((v209 as u64)) as *mut u32).write_unaligned(v211);
					(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
					v215 = a2.wrapping_add(28u64);
					v216 = 1u32.wrapping_add(v101);
					(((v215 as u64)) as *mut u32).write_unaligned(v216);
					v218 = a2.wrapping_add(32u64);
					v219 = v216.wrapping_add(v104);
					(((v218 as u64)) as *mut u32).write_unaligned(v219);
					v221 = a2.wrapping_add(36u64);
					(((v221 as u64)) as *mut u32).write_unaligned(v219.wrapping_add(v107));
					v224 = a2.wrapping_add(40u64);
					v226 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v224 as u64)) as *mut u32).write_unaligned(v226);
					v237 = 0u32;
					'l33: loop {
						'b43: {
							v241 = a2.wrapping_add((((11u32.wrapping_add(v237) as u64)).wrapping_mul(4u64)));
							v246 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v237)) as u64))) as u64)) as *const u32).read_unaligned();
							(((v241 as u64)) as *mut u32).write_unaligned(v246);
							if v57 {
								v256 = v237.wrapping_add(1u32);
								if v57 {
									if ((v256 < 8u32)) {
										v237 = v256;
										continue 'l33;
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
						v249 = a2.wrapping_add(96u64);
						v251 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
						(((v249 as u64)) as *mut u32).write_unaligned(v251);
						v254 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
						v150 = v254;
						break 'b48;
					}
				}
			}
			v151 = (v150 as u64);
			if ((v151 > a1)) {
				(((v78 as u64)) as *mut u32).write_unaligned(0u32);
				return ;
			} else {
				'b57: {
					v266 = v151.wrapping_add(7u64);
					v268 = (v266 & ((!7u64)));
					v269 = a2.wrapping_add(120u64);
					v270 = (a1 > v151);
					if v270 {
						v272 = (v268 <= 4294967295u64);
						v275 = v272;
						break 'b57;
					} else {
						v275 = v270;
						break 'b57;
					}
				}
				'b60: {
					if v275 {
						v277 = (v268 as u32);
						v280 = v277;
						break 'b60;
					} else {
						v280 = 0u32;
						break 'b60;
					}
				}
				(((v269 as u64)) as *mut u32).write_unaligned(v280);
				return ;
			}
		}
	}
}

/// `probe_none`, called.
pub(super) unsafe extern "C" fn iff83f045f382973f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v33: u64;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	v2 = k;
	v33 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v33 as u64) as *mut u8, 176);
	v35 = fla((fp as u64).wrapping_add(18432), 384);
	v36 = add64(splat64(a2 as u64), v35);
	v37 = add64(v36, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 384), [(v33.wrapping_add(0u64) as u64); 8], &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(280u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(288u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(296u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(300u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(304u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(308u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(312u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(316u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(320u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(324u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(328u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(332u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(336u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(340u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(65u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(344u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(352u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(360u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(368u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(376u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	return ;
}

/// `wv_map_holds`, called.
pub(super) unsafe extern "C" fn iffa8f1cb01def9c1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v40: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v54: R<2>;
	let mut v62: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v66: bool;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v110: R<2>;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v108: R<2>;
	let mut v80: R<4>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v114: bool;
	let mut v94: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v127: R<4>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v141: u32;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v21 = false;
		v25 = sub_r(and_r(a4, splat(268435455u32 as u32)), splat(1u32 as u32));
		v28 = cne_r(and_r(a4, splat(2147483648u32 as u32)), splat(0u32 as u32));
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = add64(a2, splat64(8u64 as u64));
			v33 = lda_u64(v32, v29);
			v34 = mul_r(splat(8u32 as u32), v25);
			v40 = lda_u32_o(add64(v33, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v34, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v29);
			v47 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v29);
			v48 = lda_u64(v32, v29);
			v54 = lda_u32_o(add64(v48, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v34, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v29);
			(v62, v63, v64, v65) = (v29, 0u32, splat(if v21 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v66 = any(&v62);
					if v66 {
						v75 = clt_r(splat(v63 as u32), a6);
						v76 = and_r(v62, v75);
						v77 = any(&v76);
						if v77 {
							v80 = { let c0: R<2> = splat(v63 as u32); i07d23125b72c4fda(cx, fp.wrapping_add(10752), v76[0], v76[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v40[0], v40[1], v47[0], v47[1], v54[0], v54[1], c0[0], c0[1]) };
							v84 = lda_u64(add64(a5, splat64((((v63 as u64)).wrapping_mul(8u64)) as u64)), v76);
							v86 = ne64(v80, v84);
							v87 = and_r(v76, v86);
							v88 = bsl_r(v87, splat(if false { u32::MAX } else { 0 }), v64);
							v89 = orr_r(v65, v87);
							v90 = bic_r(v76, v89);
							v91 = any(&v90);
							if v91 {
								v94 = v63.wrapping_add(1u32);
								(v62, v63, v64, v65) = (v90, v94, v88, v89);
								continue 'l3;
							} else {
								(v68, v69) = (v89, v88);
								break 'b11;
							}
						} else {
							(v68, v69) = (v65, v64);
							break 'b11;
						}
					} else {
						(v68, v69) = (v65, v64);
						break 'b11;
					}
				}
				v70 = bic_r(v29, v68);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v69);
				v72 = orr_r(v68, v70);
				(v57, v58) = (v72, v71);
				break 'b4;
			}
		} else {
			(v57, v58) = (v14, splat(if v21 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b13: {
		v59 = bic_r(v2, v57);
		v60 = any(&v59);
		if v60 {
			v97 = lda_u64(a2, v59);
			v99 = lda_u32(add64(a2, splat64(32u64 as u64)), v59);
			v104 = lda_u32_o(add64(v97, mul64(cat_w(add_r(v99, a3), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v59);
			v105 = iac68457e1027d9d1(cx, fp.wrapping_add(18944), v59[0], v59[1], a0[0], a0[1], a0[2], a0[3], v104[0], v104[1]);
			(v110, v111, v112, v113) = (v59, 0u32, v58, v57);
			'l12: loop {
				'b20: {
					v114 = any(&v110);
					if v114 {
						v122 = clt_r(splat(v111 as u32), a6);
						v123 = and_r(v110, v122);
						v124 = any(&v123);
						if v124 {
							v127 = { let c0: R<2> = splat(v111 as u32); i8cfc09f404f41556(cx, fp.wrapping_add(10752), v123[0], v123[1], v105[0], v105[1], v105[2], v105[3], v25[0], v25[1], c0[0], c0[1]) };
							v131 = lda_u64(add64(a5, splat64((((v111 as u64)).wrapping_mul(8u64)) as u64)), v123);
							v133 = ne64(v127, v131);
							v134 = and_r(v123, v133);
							v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v112);
							v136 = orr_r(v113, v134);
							v137 = bic_r(v123, v136);
							v138 = any(&v137);
							if v138 {
								v141 = v111.wrapping_add(1u32);
								(v110, v111, v112, v113) = (v137, v141, v135, v136);
								continue 'l12;
							} else {
								(v116, v117) = (v136, v135);
								break 'b20;
							}
						} else {
							(v116, v117) = (v113, v112);
							break 'b20;
						}
					} else {
						(v116, v117) = (v113, v112);
						break 'b20;
					}
				}
				v118 = bic_r(v59, v116);
				v119 = bsl_r(v118, splat(if true { u32::MAX } else { 0 }), v117);
				v108 = v119;
				break 'b13;
			}
		} else {
			v108 = v58;
			break 'b13;
		}
	}
	return v108;
}

/// `rl_head`, called.
pub(super) unsafe extern "C" fn iffadb4cc09f911e9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = ceq_r(a2, splat(0u32 as u32));
				v24 = orr_r(v21, ceq_r(a2, splat(4u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = any(&v25);
				if v26 {
					v38 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v25);
					(v41, v42) = (v25, v38);
					break 'b6;
				} else {
					(v41, v42) = (v5, splat(v11 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v0, v41);
			v44 = any(&v43);
			if v44 {
				'b11: {
					v47 = ceq_r(a2, splat(1u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v58 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v48);
						v59 = bsl_r(v48, v58, v42);
						v60 = orr_r(v41, v48);
						(v63, v64) = (v60, v59);
						break 'b11;
					} else {
						(v63, v64) = (v41, v42);
						break 'b11;
					}
				}
				v65 = bic_r(v43, v63);
				v66 = any(&v65);
				if v66 {
					'b16: {
						v69 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
						v70 = and_r(v65, v69);
						v71 = bic_r(v65, v69);
						v72 = any(&v70);
						if v72 {
							v81 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v70);
							v84 = v81;
							break 'b16;
						} else {
							v84 = splat(v11 as u32);
							break 'b16;
						}
					}
					'b19: {
						v85 = any(&v71);
						if v85 {
							v93 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v71);
							v94 = bsl_r(v71, v93, v84);
							v97 = v94;
							break 'b19;
						} else {
							v97 = v84;
							break 'b19;
						}
					}
					v98 = bsl_r(v65, v97, v64);
					v30 = v98;
					break 'b5;
				} else {
					v30 = v64;
					break 'b5;
				}
			} else {
				v30 = v42;
				break 'b5;
			}
		} else {
			v28 = i41d43a8cd57a9cdc(cx, fp.wrapping_add(0), v0[0], v0[1], v15, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1]);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `fx_own`, called.
pub(super) unsafe extern "C" fn iffb9066a4485eb9e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	'b5: {
		v0 = k;
		v9 = 0u32;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v27 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
				v28 = cne_r(v27, splat(4294967295u32 as u32));
				v29 = v28;
				v30 = and_r(v0, v29);
				v31 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v27.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
				v33 = lda_u32_o(add64(a1, splat64(36u64 as u64)), v30);
				v36 = and_r(v28, ceq_r(v31, v33));
				v37 = and_r(v0, v36);
				v38 = bic_r(v0, v36);
				v39 = any(&v37);
				if v39 {
					v45 = and_r(v27, splat(7));
					v48 = v45;
					break 'b6;
				} else {
					v48 = splat(v9 as u32);
					break 'b6;
				}
			}
			v49 = bsl_r(v38, splat(4294967295u32 as u32), v48);
			v43 = v49;
			break 'b5;
		} else {
			v41 = i2dd86d2bc222c0dc(cx, fp.wrapping_add(0), v0[0], v0[1], v10, v14, a2[0], a2[1]);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `consolidate_encsum_items_n`, called.
pub(super) unsafe extern "C" fn iffc79c2d6b2f5a56(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v41: u32;
	let mut v43: u32;
	let mut v45: u64;
	let mut v47: u32;
	let mut v54: u32;
	let mut v52: u32;
	'b3: {
		v3 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(52736);
		i5e64a34832f4e649(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, a1, a2, true, v13.wrapping_sub(v14));
		v18 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v20);
		v22 = (fp as u64).wrapping_add(21248);
		v23 = (fp as u64).wrapping_add(35840);
		i155a4e818b410361(cx, fp.wrapping_add(32768), v3[0], v3[1], v21, v18, v22.wrapping_sub(v23));
		v26 = (((v19 as u64)) as *const u32).read_unaligned();
		v27 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v26);
		v29 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v30 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v29);
		v31 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v22 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v33 = (((v31 as u64)) as *const u64).read_unaligned();
		v35 = (((v33.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v36 = (fp as u64).wrapping_add(28928);
		v37 = (fp as u64).wrapping_add(46592);
		if2c714872097bb09(cx, fp.wrapping_add(32768), v3[0], v3[1], v30, v13, v35, v36.wrapping_sub(v37));
		v41 = (((v36.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v43 = (((v36.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v22 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v45 = (((v31 as u64)) as *const u64).read_unaligned();
		v47 = (((v45.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 != 0u32)) {
			v54 = 0u32;
			break 'b3;
		} else {
			v52 = v43.wrapping_mul(v41).wrapping_mul(6u32);
			v54 = v52;
			break 'b3;
		}
	}
	return v54;
}

