//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_segments_items`'s chunk of every lane.
pub(super) unsafe fn i0f1d31d767c97c30(cx: Cx) {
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
	i9c53adcfd729ce0a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_xbound`, called.
pub(super) unsafe fn i0f611ec54b72e226(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v58: u64;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v68: bool;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v113: u32;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v210: u64;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v239: R<4>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v178: R<4>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v292: R<4>;
	let mut v294: R<4>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v318: R<4>;
	let mut v319: R<4>;
	let mut v321: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<4>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v310: R<2>;
	'b5: {
		v1 = k;
		v12 = 0u32;
		v25 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v32 = add_r(a1, splat(4u32 as u32));
		v35 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v1, v32), 1);
		v36 = i71431aa99c991e87(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v1, v25, v35);
		v37 = add_r(a1, splat(12u32 as u32));
		v39 = add64(splat64(v27 as u64), cat_w(v37, R([vdupq_n_u32(0); 2])));
		v40 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v1, v37), 1);
		v42 = and_r(R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v44 = ceq_r(v36, splat(4294967295u32 as u32));
		v45 = and_r(v1, v44);
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			'b8: {
				v50 = ceq_r(v42, splat(2u32 as u32));
				v51 = and_r(v46, v50);
				v52 = bic_r(v46, v50);
				v53 = any(&v51);
				if v53 {
					'b9: {
						v58 = a0.wrapping_add(208u64);
						v59 = i9b8910276b3dc34b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v51, v25, v58, v36);
						v61 = cne_r(v59, splat(4294967295u32 as u32));
						v62 = and_r(v51, v61);
						v63 = any(&v62);
						if v63 {
							v70 = fla(cx.fp as u64 + 35840, 48);
							cpy(at((cx.fp as u64 + 35840), iota(0), 48), [(v58 as u64); 8], &v62, 48);
							v72 = fla(cx.fp as u64 + 35848, 48);
							v73 = ld_u64(((cx.fp as u64 + 35848)) as *const u8, iota(0), 48);
							v78 = lda_u32(add64(v73, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v59)), R([vdupq_n_u32(0); 2]))), v62);
							v79 = ib3802049aec2c3c3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v62, v58, v59);
							v81 = clt_r(v78, v79);
							v82 = bic_r(v62, v81);
							v85 = bsl_r(v62, bsl_r(v82, splat(0u32 as u32), sub_r(v79, v78)), splat(0u32 as u32));
							v86 = orr_r(v45, v62);
							(v89, v90) = (v86, v85);
							break 'b9;
						} else {
							(v89, v90) = (v45, splat(0u32 as u32));
							break 'b9;
						}
					}
					v91 = bic_r(v51, v89);
					v92 = any(&v91);
					if v92 {
						v94 = fla(cx.fp as u64 + 35840, 48);
						cpy(at((cx.fp as u64 + 35840), iota(0), 48), [(v58 as u64); 8], &v91, 48);
						v96 = fla(cx.fp as u64 + 35872, 48);
						v97 = ld_u32(((cx.fp as u64 + 35872)) as *const u8, iota(0), 48);
						v98 = cle_r(v97, splat(1u32 as u32));
						v99 = v98;
						v100 = bic_r(v91, v99);
						v101 = fla(cx.fp as u64 + 35876, 48);
						v102 = ld_u32(((cx.fp as u64 + 35876)) as *const u8, iota(0), 48);
						v106 = ceq_r(orr_r(v98, ceq_r(v102, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
						v107 = and_r(v91, v106);
						v108 = bsl_r(v107, splat(0u32 as u32), v90);
						v109 = orr_r(v89, v107);
						(v66, v67) = (v108, v109);
						break 'b8;
					} else {
						(v66, v67) = (v90, v89);
						break 'b8;
					}
				} else {
					(v66, v67) = (splat(0u32 as u32), v45);
					break 'b8;
				}
			}
			'b16: {
				v68 = any(&v52);
				if v68 {
					'b17: {
						v113 = (((v29.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v120 = (((v29.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v113.wrapping_mul(v31).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v122 = i7eec9579df043ed7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v52, a0, v36, v42, ((v120 as i32)));
						v124 = ieadd1a37dcd540f4(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v52, v25, a0.wrapping_add(208u64), v36);
						v126 = cne_r(v124, splat(4294967295u32 as u32));
						v127 = and_r(v52, v126);
						v128 = bic_r(v52, v126);
						v129 = any(&v127);
						if v129 {
							v137 = idc78fc695c03f098(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v127, a0, a1, v124);
							v140 = v137;
							break 'b17;
						} else {
							v140 = splat(v12 as u32);
							break 'b17;
						}
					}
					v141 = bsl_r(v128, splat(0u32 as u32), v140);
					v143 = ceq_r(v122, splat(4294967295u32 as u32));
					v144 = and_r(v52, v143);
					v145 = bsl_r(v144, v141, v66);
					v146 = orr_r(v67, v144);
					v147 = bic_r(v52, v146);
					v148 = any(&v147);
					if v148 {
						'b29: {
							v150 = ceq_r(v42, splat(4u32 as u32));
							v151 = v150;
							v152 = and_r(v147, v151);
							v153 = any(&v152);
							if v153 {
								v159 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v36), splat(2u32 as u32))));
								v162 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v152, v159), 1);
								v164 = bsl_r(v152, ceq_r(v162, splat(4294967295u32 as u32)), v150);
								v167 = v164;
								break 'b29;
							} else {
								v167 = v150;
								break 'b29;
							}
						}
						v168 = v167;
						v169 = and_r(v147, v168);
						v170 = bsl_r(v169, splat(0u32 as u32), v145);
						v171 = orr_r(v146, v169);
						v172 = bic_r(v147, v171);
						v173 = any(&v172);
						if v173 {
							v175 = fla(cx.fp as u64 + 10496, 368);
							v176 = fla(cx.fp as u64 + 22272, 368);
							ie76a72f4668cd0f0(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v172, a0, a1, v36, v122);
							v178 = fla(cx.fp as u64 + 70656, 368);
							cpy(at((cx.fp as u64 + 22272), iota(0), 368), at((cx.fp as u64 + 70656), iota(0), 368), &v172, 368);
							cpy(at((cx.fp as u64 + 10496), iota(0), 368), at((cx.fp as u64 + 22272), iota(0), 368), &v172, 368);
							ied16c6fc4a84c810(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v172, splat64(a0 as u64), v175, v36, v124);
							v182 = i0df1bdba883899b7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v172, v175);
							v184 = bsl_r(v172, add_r(v182, v141), v170);
							v185 = orr_r(v171, v172);
							(v132, v133) = (v185, v184);
							break 'b16;
						} else {
							(v132, v133) = (v171, v170);
							break 'b16;
						}
					} else {
						(v132, v133) = (v146, v145);
						break 'b16;
					}
				} else {
					(v132, v133) = (v67, v66);
					break 'b16;
				}
			}
			v134 = bic_r(v46, v132);
			v135 = any(&v134);
			if v135 {
				'b28: {
					v188 = mul_r(splat(8u32 as u32), v36);
					v191 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v188, splat(2u32 as u32))));
					v194 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v134, v191), 1);
					v197 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v188, splat(3u32 as u32))));
					v200 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v134, v197), 1);
					v201 = i3639bd77c5ca0ccb(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v134, a0, v194);
					v202 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v134, v37), 1);
					v206 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v202.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v207 = bic_r(v134, v206);
					v208 = bsl_r(v207, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v209 = ib174b33bd2042f43(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v134, a0);
					v210 = a0.wrapping_add(208u64);
					v211 = id09839cecc425d95(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v134, v210, v208, splat(if v209 { u32::MAX } else { 0 }));
					v213 = id09839cecc425d95(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v134, v210, sub_r(R([vdupq_n_u32(0); 2]), v208), splat(if v209 { u32::MAX } else { 0 }));
					v215 = ceq_r(v200, splat(4294967295u32 as u32));
					v216 = and_r(v134, v215);
					v217 = any(&v216);
					if v217 {
						v220 = ceq_r(v194, splat(4294967295u32 as u32));
						v223 = orr_r(v220, ceq_r(v213, R([vdupq_n_u32(0); 2])));
						v224 = and_r(v216, v223);
						v225 = bsl_r(v224, splat(0u32 as u32), v133);
						v226 = orr_r(v132, v224);
						v227 = bic_r(v216, v226);
						v228 = any(&v227);
						if v228 {
							v236 = fla(cx.fp as u64 + 11520, 368);
							v237 = fla(cx.fp as u64 + 23296, 368);
							i86a79ec3fb1deacf(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v227, a0, v194);
							v239 = fla(cx.fp as u64 + 53760, 368);
							cpy(at((cx.fp as u64 + 23296), iota(0), 368), at((cx.fp as u64 + 53760), iota(0), 368), &v227, 368);
							cpy(at((cx.fp as u64 + 11520), iota(0), 368), at((cx.fp as u64 + 23296), iota(0), 368), &v227, 368);
							v242 = i0df1bdba883899b7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v227, v236);
							v243 = bsl_r(v227, v242, v225);
							v244 = orr_r(v226, v227);
							(v231, v232) = (v244, v243);
							break 'b28;
						} else {
							(v231, v232) = (v226, v225);
							break 'b28;
						}
					} else {
						(v231, v232) = (v132, v133);
						break 'b28;
					}
				}
				v233 = bic_r(v134, v231);
				v234 = any(&v233);
				if v234 {
					'b36: {
						v247 = v211;
						v248 = and_r(v233, v247);
						v249 = bic_r(v233, v247);
						v250 = any(&v248);
						if v250 {
							v253 = i3639bd77c5ca0ccb(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v248, a0, v200);
							v254 = sub_r(v253, v201);
							v257 = v254;
							break 'b36;
						} else {
							v257 = splat(v12 as u32);
							break 'b36;
						}
					}
					v258 = bsl_r(v249, splat(0u32 as u32), v257);
					v259 = ceq_r(v194, splat(4294967295u32 as u32));
					v262 = orr_r(v259, ceq_r(v213, R([vdupq_n_u32(0); 2])));
					v263 = and_r(v233, v262);
					v264 = bsl_r(v263, v258, v232);
					v265 = orr_r(v231, v263);
					v266 = bic_r(v233, v265);
					v267 = any(&v266);
					if v267 {
						(v271, v272) = (v266, v200);
						'l39: loop {
							'b44: {
								v273 = any(&v271);
								if v273 {
									v284 = cne_r(v272, splat(4294967295u32 as u32));
									v287 = and_r(v284, cne_r(v272, v194));
									v288 = and_r(v271, v287);
									v289 = any(&v288);
									if v289 {
										v292 = fla(cx.fp as u64 + 12032, 80);
										i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v288, a0, v272);
										v294 = fla(cx.fp as u64 + 44544, 80);
										cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 44544), iota(0), 80), &v288, 80);
										v297 = ld_u32(((cx.fp as u64 + 12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
										v298 = bsl_r(v288, v297, v272);
										v299 = bic_r(v288, v265);
										(v271, v272) = (v299, v298);
										continue 'l39;
									} else {
										break 'b44;
									}
								} else {
									break 'b44;
								}
							}
							v276 = cne_r(v272, v194);
							v277 = and_r(v266, v276);
							v279 = bsl_r(v277, add_r(v258, v201), v264);
							v280 = orr_r(v265, v277);
							v281 = bic_r(v266, v280);
							v282 = any(&v281);
							if v282 {
								v302 = bsl_r(v281, v200, v272);
								(v305, v306, v307) = (v281, v302, v258);
								'l47: loop {
									'b52: {
										v308 = any(&v305);
										if v308 {
											v313 = cne_r(v306, v194);
											v314 = and_r(v305, v313);
											v315 = any(&v314);
											if v315 {
												v318 = fla(cx.fp as u64 + 12032, 80);
												v319 = fla(cx.fp as u64 + 14592, 80);
												i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v314, a0, v306);
												v321 = fla(cx.fp as u64 + 44544, 80);
												cpy(at((cx.fp as u64 + 14592), iota(0), 80), at((cx.fp as u64 + 44544), iota(0), 80), &v314, 80);
												cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 14592), iota(0), 80), &v314, 80);
												v324 = ie9cddeb60a0e0146(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v314, v318);
												v326 = bsl_r(v314, add_r(v307, v324), v307);
												v327 = fla(cx.fp as u64 + 12084, 80);
												v328 = ld_u32(((cx.fp as u64 + 12084)) as *const u8, iota(0), 80);
												v329 = bsl_r(v314, v328, v306);
												v330 = bic_r(v314, v280);
												(v305, v306, v307) = (v330, v329, v326);
												continue 'l47;
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
									v310 = bsl_r(v281, v307, v279);
									v56 = v310;
									break 'b5;
								}
							} else {
								v56 = v279;
								break 'b5;
							}
						}
					} else {
						v56 = v264;
						break 'b5;
					}
				} else {
					v56 = v232;
					break 'b5;
				}
			} else {
				v56 = v133;
				break 'b5;
			}
		} else {
			v56 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v56;
}

/// `k0_pass_place`'s chunk of every lane.
pub(super) unsafe fn i0fd60a77cbee80f0(cx: Cx) {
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
	i76a5449e630face2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `runs_set`, called.
pub(super) unsafe fn i0fe545df1ea0fa13(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) {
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
	let mut v30: bool;
	let mut v42: bool;
	let mut v48: R<4>;
	v0 = k;
	v10 = (l64(a0)[first(&v0)] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v0, v12);
	v14 = any(&v13);
	if v14 {
		'b5: {
			v20 = lda_u64(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v0);
			v24 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 2]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = any(&v28);
			if v30 {
				sta_u64(add64(a0, add64(v20, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v28, a3);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v42 = any(&v29);
		if v42 {
			v48 = add64(a0, add64(v20, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]))));
			sta_u32(v48, v29, (lo::<2, 4>(a3)));
			return ;
		} else {
			return ;
		}
	} else {
		if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
		return ;
	}
}

/// `wv_own_set_chain`, called.
pub(super) unsafe fn i103b66d7976e3be4(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	'b5: {
		v3 = k;
		v21 = (l64(a0)[first(&v3)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = add64(a0, splat64(192u64 as u64));
				v28 = lda_u64(v27, v3);
				v29 = lda_u64(v27, v3);
				v31 = lda_u32(add64(a0, splat64(200u64 as u64)), v3);
				v33 = lda_u32(add64(v29, splat64(324u64 as u64)), v3);
				v40 = lda_u32(add64(v28, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v33, v31), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v3);
				v41 = add64(a0, splat64(176u64 as u64));
				v42 = lda_u64(v41, v3);
				v43 = lda_u64(v41, v3);
				v44 = lda_u64(v41, v3);
				v46 = lda_u32(add64(v44, splat64(488u64 as u64)), v3);
				v51 = lda_u32(add64(v44, cat_w(add_r(v46, mul_r(splat(4u32 as u32), v40)), R([vdupq_n_u32(0); 2]))), v3);
				v55 = lda_u32(add64(v43, cat_w(add_r(v51, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v56 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v42, v40, v55);
				v57 = lda_u64(v41, v3);
				v60 = lda_u32(add64(v57, cat_w(v56, R([vdupq_n_u32(0); 2]))), v3);
				v61 = cne_r(v60, splat(6u32 as u32));
				v62 = v61;
				v63 = bic_r(v3, v62);
				v64 = any(&v63);
				if v64 {
					v70 = lda_u64(v41, v63);
					v74 = lda_u32(add64(v70, cat_w(add_r(v56, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v63);
					v77 = bsl_r(v63, cne_r(and_r(v74, splat(16777216u32 as u32)), splat(0u32 as u32)), v61);
					v80 = v77;
					break 'b6;
				} else {
					v80 = v61;
					break 'b6;
				}
			}
			v81 = v80;
			v82 = and_r(v3, v81);
			v83 = bic_r(v3, v82);
			v84 = any(&v83);
			if v84 {
				'b11: {
					v86 = add64(a0, splat64(184u64 as u64));
					v87 = lda_u64(v86, v83);
					v88 = lda_u64(v41, v83);
					v92 = lda_u32(add64(v88, cat_w(add_r(v56, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					v93 = ife10b38941e68c64(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v83, v87, v92);
					v95 = ceq_r(v93, splat(4294967295u32 as u32));
					v96 = bic_r(v83, v95);
					v97 = any(&v96);
					if v97 {
						v100 = lda_u64(v86, v96);
						v102 = ia1fba282ddb0c832(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v96, v100, add64(a0, splat64(208u64 as u64)), v93);
						v103 = bsl_r(v96, v102, splat(4294967295u32 as u32));
						v106 = v103;
						break 'b11;
					} else {
						v106 = splat(4294967295u32 as u32);
						break 'b11;
					}
				}
				'b14: {
					v107 = cne_r(v106, splat(4294967295u32 as u32));
					v108 = v107;
					v109 = and_r(v83, v108);
					v110 = any(&v109);
					if v110 {
						v112 = lda_u64(v86, v109);
						v114 = lda_u32(add64(a0, splat64(236u64 as u64)), v109);
						v116 = add_r(mul_r(v114, splat(8u32 as u32)), v106);
						v118 = lda_u32(add64(v112, splat64(324u64 as u64)), v109);
						v124 = lda_u32(add64(v112, cat_w(add_r(add_r(v118, mul_r(splat(128u32 as u32), v116)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v109);
						v126 = bsl_r(v109, cne_r(v124, splat(0u32 as u32)), v107);
						v129 = v126;
						break 'b14;
					} else {
						v129 = v107;
						break 'b14;
					}
				}
				v130 = bsl_r(v83, v129, splat(if false { u32::MAX } else { 0 }));
				v68 = v130;
				break 'b5;
			} else {
				v68 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v66 = ib174b33bd2042f43(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v21);
			v68 = splat(if v66 { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v68;
}

/// `xt_full`, called.
pub(super) unsafe fn i104181feaf942e80(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: u64, a6: u32, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: R<2>) {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v14 = fla(cx.fp as u64 + 9728, 280);
	cpy(at((cx.fp as u64 + 9728), iota(0), 280), [(a0 as u64); 8], &v0, 176);
	v16 = fla(cx.fp as u64 + 9904, 280);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a1 as u64), |j| (((cx.fp as u64 + 9904)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 9912, 280);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 9912)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v20 = fla(cx.fp as u64 + 9920, 280);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64 + 9920)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 9928, 280);
	{ let i = words2(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64 + 9928)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	cpy(at((cx.fp as u64 + 9728).wrapping_add(208u64), iota(0), 280), [(a5 as u64); 8], &v0, 48);
	v26 = fla(cx.fp as u64 + 9984, 280);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a6 as u32), |j| (((cx.fp as u64 + 9984)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 9988, 280);
	{ let i = words2(iota(0)); stj_u32(v0, a7, |j| (((cx.fp as u64 + 9988)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v30 = fla(cx.fp as u64 + 9992, 280);
	{ let i = words2(iota(0)); stj_u32(v0, a8, |j| (((cx.fp as u64 + 9992)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 9996, 280);
	{ let i = words2(iota(0)); stj_u32(v0, a9, |j| (((cx.fp as u64 + 9996)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 10000, 280);
	{ let i = words2(iota(0)); stj_u32(v0, a10, |j| (((cx.fp as u64 + 10000)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v36 = fla(cx.fp as u64 + 10004, 280);
	{ let i = words2(iota(0)); stj_u32(v0, a11, |j| (((cx.fp as u64 + 10004)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 18944, 280);
	cpy(at((cx.fp as u64 + 18944), iota(0), 280), at((cx.fp as u64 + 9728), iota(0), 280), &v0, 280);
	return ;
}

/// `wave_retract_clear`'s chunk of every lane.
pub(super) unsafe fn i1046946f668d5a28(cx: Cx) {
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
	i94b2e89cb0ca4238(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_col_get`, called.
#[inline(never)]
pub(super) unsafe fn i104892e598ddbe8f(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v22: R<4>;
	let mut v24: u64;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v60: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v77: R<4>;
	let mut v78: bool;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v90: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<4>;
	let mut v101: u32;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: bool;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<4>;
	let mut v130: bool;
	let mut v133: R<4>;
	let mut v118: R<4>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v147: R<4>;
	let mut v134: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v163: R<2>;
	let mut v148: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v206: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	'b3: {
		v4 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v22 = cat_w(a3, R([vdupq_n_u32(0); 2]));
		v24 = (((a2 & 63u32)) as u64);
		v26 = add64(shr64(v22, (v24 as u32) % 64), splat64(1u64 as u64));
		v27 = { let w0 = l64(v26); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v29 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v27)));
		v35 = sub64(v22, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v29, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v24 as u32) % 64));
		v36 = add_r(splat(a2 as u32), v29);
		v37 = (18446744073709551614u64 as u32);
		v38 = add_r(v36, splat(v37 as u32));
		v39 = and_r(v38, splat(63u32 as u32));
		v42 = lo::<2, 4>(shrv64(v35, and_r(lo::<2, 4>(cat_w(v39, R([vdupq_n_u32(0); 2]))), splat(63))));
		v44 = add_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v42);
		v46 = clt_r(v39, splat(32u32 as u32));
		v47 = bic_r(v4, v46);
		v50 = bsl_r(v47, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v38, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v52 = add_r(v50, splat(((18446744073709551615u64 as u32)) as u32));
		v54 = and_r((lo::<2, 4>(v35)), v52);
		v57 = add_r(add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v44.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v60 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v57), 1);
		v65 = cne_r(and_r(ne64(and_r(v60, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v66 = and_r(v4, v65);
		v67 = bic_r(v4, v65);
		v68 = any(&v66);
		if v68 {
			v73 = iad459fdf1b96b1f2(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v66, a0, add_r(splat(a1 as u32), and_r((lo::<2, 4>(v60)), splat(v37 as u32))), v54);
			v74 = bsl_w(v66, v73, splat64(0u64 as u64));
			v77 = v74;
			break 'b3;
		} else {
			v77 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v78 = any(&v67);
		if v78 {
			'b11: {
				v82 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v83 = iafcad3172f383bf4(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, splat(a1 as u32), splat(a2 as u32), a3);
				v84 = bsl_r(v67, v83, splat(0u32 as u32));
				if ((((((v82 == 4u32)) as i32)) != (0i64 as i32))) {
					'b14: {
						v94 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v84), 1);
						v95 = bsl_r(v67, v94, splat(0u32 as u32));
						v97 = bsl_w(v67, cat_w(v95, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
						v101 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v67, splat(v101 as u32), splat(0u32 as u32));
						v106 = cne_r(and_r(ceq_r(v102, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v107 = and_r(v67, v106);
						v108 = bic_r(v67, v106);
						v109 = bsl_w(v107, v97, splat64(0u64 as u64));
						v110 = any(&v108);
						if v110 {
							'b17: {
								v124 = cne_r(and_r(ceq_r(v102, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v125 = and_r(v108, v124);
								v126 = bic_r(v108, v124);
								v129 = bsl_w(v125, sx64(v95), splat64(0u64 as u64));
								v130 = any(&v126);
								if v130 {
									'b19: {
										v140 = bsl_r(v126, add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v102.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v143 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v126, v140), 1);
										v144 = bsl_r(v126, v143, splat(0u32 as u32));
										if v130 {
											(v150, v151, v152, v153, v154) = (v126, splat(0u32 as u32), v144, splat(0u32 as u32), v12);
											'l18: loop {
												'b24: {
													v158 = cne_r(and_r(clt_r(v151, v152), splat(1)), splat((0i64 as i32) as u32));
													v159 = and_r(v150, v158);
													v160 = bic_r(v150, v158);
													v161 = any(&v159);
													if v161 {
														v169 = add_r(v151, R(core::array::from_fn(|r| vshlq_u32(sub_r(v152, v151).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v172 = add_r(add_r(v140, R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
														v175 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v159, v172), 1);
														v177 = and_r(cle_r(v175, a3), splat(1));
														v178 = add_r(v169, splat(1u32 as u32));
														v180 = cne_r(v177, splat((0i64 as i32) as u32));
														v181 = bic_r(v159, v180);
														v182 = bsl_r(v181, v151, v178);
														v183 = bsl_r(v181, v169, v152);
														v184 = bsl_r(v159, v182, v151);
														v185 = bsl_r(v159, v183, v152);
														(v188, v189) = (v184, v185);
														break 'b24;
													} else {
														(v188, v189) = (v151, v152);
														break 'b24;
													}
												}
												v190 = bsl_r(v160, v188, v153);
												v191 = orr_r(v154, v160);
												v192 = bic_r(v150, v191);
												v193 = any(&v192);
												if v193 {
													(v150, v151, v152, v153, v154) = (v192, v188, v189, v190, v191);
													continue 'l18;
												} else {
													v163 = v190;
													break 'b19;
												}
											}
										} else {
											v163 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v130 {
										v199 = add_r(add_r(v140, R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v202 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v126, v199), 1);
										v206 = bsl_w(v126, orr_r(shl64(cat_w(v202, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v97), v129);
										v147 = v206;
										break 'b17;
									} else {
										v147 = v129;
										break 'b17;
									}
								} else {
									v147 = v129;
									break 'b17;
								}
							}
							v148 = bsl_w(v108, v147, v109);
							v133 = v148;
							break 'b14;
						} else {
							v133 = v109;
							break 'b14;
						}
					}
					v134 = bsl_w(v67, v133, splat64(0u64 as u64));
					v117 = v134;
					break 'b11;
				} else {
					v114 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v84), 1);
					v115 = bsl_w(v67, v114, splat64(0u64 as u64));
					v117 = v115;
					break 'b11;
				}
			}
			v118 = bsl_w(v67, v117, v77);
			v90 = v118;
			break 'b8;
		} else {
			v90 = v77;
			break 'b8;
		}
	}
	return v90;
}

/// `layer_get`, called.
pub(super) unsafe fn i1077e53a1f1a27b4(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = ic284d5a0d2944b9b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = ie43a7af2a7bc4c16(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i20bdcd0340798940(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `drop_parts_drop_items`'s chunk of every lane.
pub(super) unsafe fn i1082e2611ea64806(cx: Cx) {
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
	ib2fc248ef34d10b9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_of`, called.
pub(super) unsafe fn i109159ceb49c965c(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v179: R<4>;
	'b3: {
		v21 = k;
		v24 = R([vdupq_n_u32(0); 2]);
		v30 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
		v31 = fla(cx.fp as u64 + 6216, 80);
		v32 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
		{ let i = words2(iota(0)); stj_u64(v21, v32, |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v35 = lda_u32(add64(v30, splat64(328u64 as u64)), v21);
		v37 = ceq_r(v35, splat(810440018u32 as u32));
		v38 = and_r(v21, v37);
		v39 = any(&v38);
		if v39 {
			v41 = fla(cx.fp as u64 + 6208, 80);
			{ let i = words2(iota(0)); stj_u8(v38, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla(cx.fp as u64 + 6144, 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla(cx.fp as u64 + 6152, 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v47 = fla(cx.fp as u64 + 6160, 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v49 = fla(cx.fp as u64 + 6196, 80);
			v51 = lda_u32(add64(v30, splat64(64u64 as u64)), v38);
			v52 = ceq_r(v51, splat(809911634u32 as u32));
			v53 = v52;
			v54 = and_r(v38, v53);
			v56 = lda_u32(add64(v30, splat64(68u64 as u64)), v54);
			v59 = and_r(v52, cgt_r(v56, splat(0u32 as u32)));
			v60 = and_r(v38, v59);
			v61 = bic_r(v38, v59);
			v63 = lda_u32(add64(v30, splat64(72u64 as u64)), v60);
			{ let i = words2(iota(0)); stj_u32(v38, bsl_r(v61, splat(4294967295u32 as u32), v63), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v66 = fla(cx.fp as u64 + 6188, 80);
			v67 = ld_u32(((cx.fp as u64 + 6196)) as *const u8, iota(0), 80);
			v68 = i54e72754eb82a4fd(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, v67);
			{ let i = words2(iota(0)); stj_u32(v38, v68, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v70 = fla(cx.fp as u64 + 6192, 80);
			v71 = ld_u32(((cx.fp as u64 + 6188)) as *const u8, iota(0), 80);
			v73 = lda_u32(add64(v30, splat64(336u64 as u64)), v38);
			v75 = lda_u32(add64(v30, splat64(332u64 as u64)), v38);
			v77 = clt_r(v73, v75);
			v78 = bic_r(v38, v77);
			{ let i = words2(iota(0)); stj_u32(v38, add_r(v71, bsl_r(v78, v75, v73)), |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v82 = fla(cx.fp as u64 + 6200, 80);
			v83 = add64(v30, splat64(344u64 as u64));
			v84 = lda_u32(v83, v38);
			{ let i = words2(iota(0)); stj_u32(v38, v84, |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v86 = fla(cx.fp as u64 + 6204, 80);
			v88 = lda_u32(add64(v30, splat64(348u64 as u64)), v38);
			{ let i = words2(iota(0)); stj_u32(v38, v88, |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v90 = fla(cx.fp as u64 + 6168, 80);
			{ let i = words2(iota(0)); stj_u64(v38, add64(v83, splat64(48u64 as u64)), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v93 = fla(cx.fp as u64 + 6176, 80);
			{ let i = words2(iota(0)); stj_u64(v38, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v95 = fla(cx.fp as u64 + 6184, 80);
			{ let i = words2(iota(0)); stj_u32(v38, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v97 = fla(cx.fp as u64 + 8704, 80);
			cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 6144), iota(0), 80), &v38, 80);
			v101 = v38;
			break 'b3;
		} else {
			v101 = v24;
			break 'b3;
		}
	}
	v102 = bic_r(v21, v101);
	v103 = any(&v102);
	if v103 {
		v105 = fla(cx.fp as u64 + 6208, 80);
		{ let i = words2(iota(0)); stj_u8(v102, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v107 = fla(cx.fp as u64 + 6144, 80);
		v109 = lda_u64(add64(v30, splat64(336u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v109), |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla(cx.fp as u64 + 6152, 80);
		v115 = lda_u64(add64(v30, splat64(344u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v115), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v119 = fla(cx.fp as u64 + 6160, 80);
		v121 = lda_u64(add64(v30, splat64(352u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v121), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v125 = fla(cx.fp as u64 + 6188, 80);
		v126 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v128 = lda_u32(add64(v126, splat64(8u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v128, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v130 = fla(cx.fp as u64 + 6184, 80);
		v132 = lda_u32(add64(v30, splat64(444u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v132, |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v134 = fla(cx.fp as u64 + 6176, 80);
		v135 = ld_u32(((cx.fp as u64 + 6184)) as *const u8, iota(0), 80);
		v136 = cne_r(v135, splat(0u32 as u32));
		v137 = v136;
		v138 = and_r(v102, v137);
		v139 = add64(v30, splat64(392u64 as u64));
		v140 = lda_u64(v139, v138);
		v143 = and_r(v136, ne64(v140, splat64(0u64 as u64)));
		v144 = and_r(v102, v143);
		v145 = bic_r(v102, v143);
		v146 = lda_u64(v139, v144);
		{ let i = words2(iota(0)); stj_u64(v102, bsl_w(v145, splat64(0u64 as u64), add64(v30, v146)), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v151 = fla(cx.fp as u64 + 6192, 80);
		v152 = iac627d3a4786591f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, v30);
		{ let i = words2(iota(0)); stj_u32(v102, v152, |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v154 = fla(cx.fp as u64 + 6196, 80);
		v155 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v157 = lda_u32(add64(v155, splat64(4u64 as u64)), v102);
		v160 = cne_r(and_r(v157, splat(64u32 as u32)), splat(0u32 as u32));
		v161 = and_r(v102, v160);
		v162 = bic_r(v102, v160);
		v163 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v165 = lda_u32(add64(v163, splat64(208u64 as u64)), v161);
		{ let i = words2(iota(0)); stj_u32(v102, bsl_r(v162, splat(4294967295u32 as u32), v165), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla(cx.fp as u64 + 6200, 80);
		v169 = add64(v30, splat64(432u64 as u64));
		v170 = lda_u32(v169, v102);
		{ let i = words2(iota(0)); stj_u32(v102, v170, |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla(cx.fp as u64 + 6204, 80);
		v174 = lda_u32(add64(v30, splat64(436u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v174, |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v176 = fla(cx.fp as u64 + 6168, 80);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v169, splat64(48u64 as u64)), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v179 = fla(cx.fp as u64 + 8704, 80);
		cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 6144), iota(0), 80), &v102, 80);
		return ;
	} else {
		return ;
	}
}

/// `phase_bloom_set`, called.
pub(super) unsafe fn i1094f7deccc5a76d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: u64;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v72: R<2>;
	'b4: {
		v3 = k;
		v18 = (((a2.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v21 = bsl_r(v3, { let w0 = words2(a3); let w1 = words2(splat(v18 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v22 = i909392f6eb458546(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, v20, v21);
		v25 = v18.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
		if ((1u32 < v25)) {
			v28 = 1u32;
			'l3: loop {
				v29 = v28.wrapping_mul(2u32);
				v30 = any(&v3);
				if v30 {
					if ((v29 < v25)) {
						v28 = v29;
						continue 'l3;
					} else {
						v32 = v29;
						break 'b4;
					}
				} else {
					v32 = v29;
					break 'b4;
				}
			}
		} else {
			v32 = 1u32;
			break 'b4;
		}
	}
	'b11: {
		v33 = a2.wrapping_add(232u64);
		v35 = i85a682a6635f25d9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, v33, v20, v22, bsl_r(v3, { let w0 = words2(a3); let w1 = words2(splat(v18 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])));
		v36 = idee32e6508f82a50(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, 0u64, 0u32, v35);
		v37 = mul_r(v21, splat(v32 as u32));
		v39 = lo::<2, 4>(shr64(v35, (32u64 as u32) % 64));
		v43 = i533d68bcdc301aad(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, a1, v20, v32, add_r(v37, and_r(v39, splat(v32.wrapping_sub(1u32) as u32))));
		v44 = lo::<2, 4>(v36);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = and_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			{ let a = at(0u64.wrapping_add((a1 as u64)), v43, 1); let xs = words2(v44); let ys = [0; 8]; let b = bits(&v47); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			break 'b11;
		} else {
			break 'b11;
		}
	}
	v63 = lo::<2, 4>(shr64(v36, (32u64 as u32) % 64));
	v65 = cne_r(v63, splat(0u32 as u32));
	v66 = and_r(v3, v65);
	v67 = any(&v66);
	if v67 {
		{ let a = at(0u64.wrapping_add((a1 as u64)).wrapping_add(4u64), v43, 1); let xs = words2(v63); let ys = [0; 8]; let b = bits(&v66); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs2(o) };
		return ;
	} else {
		return ;
	}
}

/// `text_len`, called.
pub(super) unsafe fn i109a771f6ddda018(cx: Cx, k: R<2>, a0: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v7: u32;
	let mut v8: R<4>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v28: R<2>;
	v0 = k;
	v5 = 0u32;
	v7 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v8 = fla(cx.fp as u64 + 768, 4);
	{ let i = words2(iota(0)); stj_u32(v0, splat(v7 as u32), |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v11, v12, v13) = (v0, splat(v5 as u32), splat(0u32 as u32));
	'l1: loop {
		v14 = any(&v11);
		if v14 {
			v16 = fla(cx.fp as u64 + 1024, 4);
			v17 = i68c13b0f5aa23acc(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v11, splat64(a0 as u64), v8, v16);
			v18 = bsl_r(v11, v17, v12);
			v19 = cne_r(v17, splat(0u32 as u32));
			v22 = and_r(v19, cne_r(v18, splat(4294967295u32 as u32)));
			v23 = and_r(v11, v22);
			v24 = any(&v23);
			if v24 {
				v28 = bsl_r(v23, add_r(v13, v18), v13);
				(v11, v12, v13) = (v23, v18, v28);
				continue 'l1;
			} else {
				return v13;
			}
		} else {
			return v13;
		}
	}
}

/// `wave_head_header_items_inner`, called.
pub(super) unsafe fn i10d41992fc94a3bd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_place`'s chunk of every lane.
pub(super) unsafe fn i10e6181ac9dfbad5(cx: Cx) {
	let mut v8: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v42: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v59: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v96: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v100: u32;
	let mut v104: u64;
	let mut v107: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: u64;
	let mut v126: u32;
	let mut v127: bool;
	let mut v141: R<2>;
	let mut v138: u32;
	let mut v139: bool;
	let mut v132: u32;
	let mut v133: bool;
	let mut v142: bool;
	let mut v150: R<2>;
	let mut v146: u32;
	let mut v148: R<2>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v168: R<4>;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v158: u32;
	let mut v152: i32;
	let mut v154: R<2>;
	let mut v181: R<4>;
	let mut v185: R<4>;
	let mut v189: u32;
	let mut v190: u64;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v198: u32;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v211: u32;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: u32;
	let mut v243: bool;
	let mut v245: R<4>;
	let mut v250: R<2>;
	let mut v251: u32;
	let mut v248: R<4>;
	let mut v288: R<2>;
	let mut v289: u32;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: u32;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: u32;
	let mut v266: R<2>;
	let mut v268: R<4>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v273: u32;
	let mut v275: R<4>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v282: R<4>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v311: R<4>;
	let mut v312: R<2>;
	let mut v408: R<4>;
	let mut v413: R<2>;
	let mut v414: u32;
	let mut v411: R<4>;
	let mut v445: R<2>;
	let mut v446: u32;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v425: u32;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v457: u32;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v334: R<2>;
	let mut v335: u32;
	let mut v429: R<2>;
	let mut v431: R<4>;
	let mut v434: R<4>;
	let mut v435: R<2>;
	let mut v436: u32;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v345: u32;
	let mut v440: R<4>;
	let mut v443: bool;
	let mut v468: R<4>;
	let mut v469: R<2>;
	let mut v349: R<4>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v357: R<4>;
	let mut v358: R<2>;
	let mut v389: u32;
	let mut v364: R<4>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v373: R<4>;
	let mut v377: u32;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<4>;
	let mut v569: R<4>;
	let mut v570: R<4>;
	let mut v571: R<2>;
	let mut v572: u32;
	let mut v573: R<4>;
	let mut v574: R<2>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v584: R<2>;
	let mut v585: R<4>;
	let mut v586: R<4>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v593: R<4>;
	let mut v594: R<4>;
	let mut v595: R<2>;
	let mut v598: R<4>;
	let mut v599: R<2>;
	let mut v602: R<4>;
	let mut v603: R<4>;
	let mut v604: R<2>;
	let mut v609: R<2>;
	let mut v610: R<4>;
	let mut v611: R<4>;
	let mut v613: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v380: u32;
	let mut v381: u32;
	let mut v633: R<4>;
	let mut v634: R<4>;
	let mut v635: R<2>;
	let mut v622: R<4>;
	let mut v623: R<2>;
	let mut v624: u32;
	let mut v625: R<2>;
	let mut v626: R<4>;
	let mut v627: R<2>;
	let mut v628: u32;
	let mut v629: R<2>;
	let mut v630: u32;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v490: R<2>;
	let mut v491: u32;
	let mut v384: u64;
	let mut v385: u32;
	let mut v387: u32;
	let mut v643: bool;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v501: u32;
	let mut v400: u32;
	let mut v645: R<2>;
	let mut v646: bool;
	let mut v505: R<4>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v513: R<4>;
	let mut v514: R<2>;
	let mut v545: u32;
	let mut v520: R<4>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v529: R<4>;
	let mut v533: u32;
	let mut v649: R<4>;
	let mut v651: R<4>;
	let mut v652: R<4>;
	let mut v654: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v487: R<4>;
	let mut v536: u32;
	let mut v537: u32;
	let mut v659: bool;
	let mut v540: u64;
	let mut v541: u32;
	let mut v543: u32;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: bool;
	let mut v556: u32;
	let mut v668: u64;
	let mut v669: u32;
	let mut v670: u32;
	let mut v671: R<4>;
	let mut v672: u32;
	let mut v674: R<2>;
	let mut v678: R<2>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 2]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v53 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v59 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v63 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v59 >= v63)) {
				return;
			} else {
				v68 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v73 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v68 >= v73)) {
					return;
				} else {
					v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v82 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v77 >= v82)) {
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
	v87 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v88 = iota(cx.lid0);
	v89 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v90 = (cx.fp as u64 + 16896);
	v91 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v93 = (cx.fp as u64 + 65024);
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v91 as u64) as *mut u8, 176); }
	{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v90 as u64) as *mut u8, 176); }
	v96 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v14, v12, v87);
	if ((v96 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v100 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v14, v12, v96);
			v104 = v10.wrapping_add((((v96.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v107 = v11.wrapping_add(((v96.wrapping_mul(v55) as u64)));
			v113 = ((v96.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v114 = v13.wrapping_add(v113);
			v115 = v14.wrapping_add(v113);
			v116 = v87.wrapping_sub(v100);
			v118 = ceq_r(v88, splat(0u32 as u32));
			v119 = any(&v118);
			if v119 {
				'b17: {
					v121 = v42.wrapping_add(0u64);
					v126 = (((v114.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v127 = (v116 >= v126);
					if v127 {
						v141 = splat(if v127 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v138 = (((v115.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v139 = (v138 != 0u32);
							if v139 {
								v150 = splat(if v139 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v146 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v148 = bsl_r(v118, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v139 { u32::MAX } else { 0 }));
								v150 = v148;
								break 'b24;
							}
						}
						v152 = (words2(and_r(v150, splat(1)))[first(&v118)] as i32);
						v154 = bsl_r(v118, splat(if ((v152 != 0)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v141 = v154;
						break 'b17;
					}
				}
				'b27: {
					v142 = (words2(v141)[first(&v118)] != 0);
					if v142 {
						v158 = 1u32;
						break 'b27;
					} else {
						v158 = 0u32;
						break 'b27;
					}
				}
				(((v121 as u64)) as *mut u32).write_unaligned(v158);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v132 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v133 = (v132 != 0u32);
		if v133 {
			return;
		} else {
			'b28: {
				v162 = fla(cx.fp as u64 + 29184, 216);
				v163 = fla(cx.fp as u64 + 36096, 216);
				i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v90, v104, v107, true);
				v165 = fla(cx.fp as u64 + 68096, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 68096), iota(0), 216), &v8, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v8, 216);
				v168 = fla(cx.fp as u64 + 43008, 64);
				v169 = v104.wrapping_add(4u64);
				v170 = (((v169 as u64)) as *const u32).read_unaligned();
				v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v90, v170);
				v172 = fla(cx.fp as u64 + 29396, 216);
				v173 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v174 = fla(cx.fp as u64 + 45056, 64);
				v176 = splat(if ((v171 == v171)) { u32::MAX } else { 0 });
				v177 = bic_r(v8, v176);
				v178 = any(&v177);
				if v178 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, splat64(v171 as u64), v173);
					v181 = fla(cx.fp as u64 + 51200, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 51200), iota(0), 64), &v8, 64);
					break 'b28;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v171, v173);
					v185 = fla(cx.fp as u64 + 51200, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 51200), iota(0), 64), &v8, 64);
					break 'b28;
				}
			}
			cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v8, 64);
			v189 = (((v169 as u64)) as *const u32).read_unaligned();
			v190 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v90, v189);
			v191 = fla(cx.fp as u64 + 48128, 216);
			cpy(at((cx.fp as u64 + 48128), iota(0), 216), at((cx.fp as u64 + 29184), iota(0), 216), &v8, 216);
			v193 = fla(cx.fp as u64 + 55040, 64);
			cpy(at((cx.fp as u64 + 55040), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v8, 64);
			v195 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
			v196 = fla(cx.fp as u64 + 55068, 64);
			v197 = ld_u32(((cx.fp as u64 + 55068)) as *const u8, iota(0), 64);
			v198 = 4u32.wrapping_mul(v116);
			v202 = lda_u32(add64(v195, cat_w(add_r(v197, splat(v198 as u32)), R([vdupq_n_u32(0); 2]))), R([vdupq_n_u32(u32::MAX); 2]));
			v203 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
			v204 = fla(cx.fp as u64 + 55072, 64);
			v205 = ld_u32(((cx.fp as u64 + 55072)) as *const u8, iota(0), 64);
			v209 = lda_u32(add64(v203, cat_w(add_r(v205, splat(v198 as u32)), R([vdupq_n_u32(0); 2]))), R([vdupq_n_u32(u32::MAX); 2]));
			(v211, v212, v213) = (0u32, v202, v209);
			'l29: loop {
				'b38: {
					v216 = add_r(splat(v116.wrapping_mul(64u32).wrapping_add(v211) as u32), v88);
					v218 = clt_r(add_r(splat(v211 as u32), v88), splat(64u32 as u32));
					v219 = v218;
					v220 = fla(cx.fp as u64 + 48340, 216);
					v221 = ld_u32(((cx.fp as u64 + 48340)) as *const u8, iota(0), 216);
					v224 = and_r(v218, clt_r(v216, v221));
					v225 = bic_r(v8, v224);
					v226 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
					v227 = fla(cx.fp as u64 + 55064, 64);
					v228 = ld_u32(((cx.fp as u64 + 55064)) as *const u8, iota(0), 64);
					v229 = mul_r(splat(4u32 as u32), v216);
					v233 = lda_u32(add64(v226, cat_w(add_r(v228, v229), R([vdupq_n_u32(0); 2]))), v224);
					v234 = bsl_r(v225, splat((0i64 as i32) as u32), v233);
					v235 = fla(cx.fp as u64 + 59648, 8);
					v237 = cne_r(v234, splat((0i64 as i32) as u32));
					v238 = bic_r(v8, v237);
					v239 = bsl_r(v238, splat(0u32 as u32), splat(1u32 as u32));
					v240 = and_r(v88, splat(7));
					v241 = R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32(-3))));
					v242 = v89.checked_div(8u32).unwrap_or(0);
					v243 = (v242 <= 1u32);
					if v243 {
						v245 = fla(cx.fp as u64 + 64512, 4);
						{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
						(v250, v251) = (v239, 1u32);
						'l32: loop {
							v252 = { let v = words2(v250); let l = words2(splat(v251 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v253 = iota(cx.lid0 % 32);
							v255 = cge_r(v253, splat(v251 as u32));
							v256 = bic_r(v8, v255);
							v257 = bsl_r(v256, v250, v252);
							v259 = cge_r(v240, splat(v251 as u32));
							v261 = bsl_r(v259, add_r(v250, v257), v250);
							v262 = v251.wrapping_shl(1u32 as u32);
							if ((v262 < 8u32)) {
								(v250, v251) = (v261, v262);
								continue 'l32;
							} else {
								v266 = { let v = words2(v261); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								{ let v: R<2> = v266; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
								v268 = fla(cx.fp as u64 + 64256, 8);
								{ let i = words2(iota(0)); stjf_u32(sub_r(v261, v239), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v271 = fla(cx.fp as u64 + 64260, 8);
								v272 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
								v273 = (((cx.fp as u64 + 64512).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words2(iota(0)); stjf_u32(splat(v273 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v275 = fla(cx.fp as u64 + 65536, 8);
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								break 'b38;
							}
						}
					} else {
						v248 = fla(cx.fp as u64 + 64512, 4);
						(v288, v289) = (v239, 1u32);
						'l33: loop {
							v290 = { let v = words2(v288); let l = words2(splat(v289 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v291 = iota(cx.lid0 % 32);
							v293 = cge_r(v291, splat(v289 as u32));
							v294 = bic_r(v8, v293);
							v295 = bsl_r(v294, v288, v290);
							v297 = cge_r(v240, splat(v289 as u32));
							v299 = bsl_r(v297, add_r(v288, v295), v288);
							v300 = v289.wrapping_shl(1u32 as u32);
							if ((v300 < 8u32)) {
								(v288, v289) = (v299, v300);
								continue 'l33;
							} else {
								'b43: {
									{ let v: R<2> = v299; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
									v306 = ceq_r(v240, splat(7u32 as u32));
									v307 = any(&v306);
									if v307 {
										v311 = add64(splat64(v42 as u64), mul64(cat_w(v241, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v312 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
										{ let i = words2(v241); stj_u32(v306, v312, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b43;
									} else {
										break 'b43;
									}
								}
								'b66: {
									if ((v242 <= 8u32)) {
										v320 = clt_r(v240, splat(v242 as u32));
										v321 = bic_r(v8, v320);
										v325 = ld_u32(base_on(&v320, 0u64.wrapping_add((v42 as u64))), ix_on(v320, v240), 4);
										v326 = bsl_r(v321, splat(0u32 as u32), v325);
										(v334, v335) = (v326, 1u32);
										'l52: loop {
											v336 = { let v = words2(v334); let l = words2(splat(v335 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
											v338 = cge_r(v291, splat(v335 as u32));
											v339 = bic_r(v8, v338);
											v340 = bsl_r(v339, v334, v336);
											v342 = cge_r(v240, splat(v335 as u32));
											v344 = bsl_r(v342, add_r(v334, v340), v334);
											v345 = v335.wrapping_shl(1u32 as u32);
											if ((v345 < 8u32)) {
												(v334, v335) = (v344, v345);
												continue 'l52;
											} else {
												v349 = fla(cx.fp as u64 + 64256, 8);
												v350 = sub_r(v344, v326);
												v352 = { let v = words2(v350); let l = words2(and_r(v241, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												v353 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v352, v353), v239), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v357 = fla(cx.fp as u64 + 64260, 8);
												v358 = { let v = words2(v344); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												{ let i = words2(iota(0)); stjf_u32(v358, |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b66;
											}
										}
									} else {
										'b62: {
											if v119 {
												'b69: {
													if v119 {
														if ((0u32 < v242)) {
															(v380, v381) = (0u32, 0u32);
															'l75: loop {
																v384 = v42.wrapping_add((((v380 as u64)).wrapping_mul(4u64)));
																v385 = (((v384 as u64)) as *const u32).read_unaligned();
																(((v384 as u64)) as *mut u32).write_unaligned(v381);
																v387 = v381.wrapping_add(v385);
																if v119 {
																	v400 = v380.wrapping_add(1u32);
																	if v119 {
																		if ((v400 < v242)) {
																			(v380, v381) = (v400, v387);
																			continue 'l75;
																		} else {
																			v389 = v387;
																			break 'b69;
																		}
																	} else {
																		v389 = v387;
																		break 'b69;
																	}
																} else {
																	v389 = v387;
																	break 'b69;
																}
															}
														} else {
															v389 = 0u32;
															break 'b69;
														}
													} else {
														v389 = 0u32;
														break 'b69;
													}
												}
												(((v42.wrapping_add((((v242 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v389);
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v364 = fla(cx.fp as u64 + 64256, 8);
										v368 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v241, 4);
										v369 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
										{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v368, v369), v239), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v373 = fla(cx.fp as u64 + 64260, 8);
										v377 = (((v42.wrapping_add((((v242 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v377 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										break 'b66;
									}
								}
								v330 = fla(cx.fp as u64 + 64256, 8);
								v331 = fla(cx.fp as u64 + 65536, 8);
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								break 'b38;
							}
						}
					}
				}
				'b55: {
					v278 = fla(cx.fp as u64 + 65536, 8);
					v279 = fla(cx.fp as u64 + 59904, 8);
					cpy(at((cx.fp as u64 + 59904), iota(0), 8), at((cx.fp as u64 + 65536), iota(0), 8), &v8, 8);
					cpy(at((cx.fp as u64 + 59648), iota(0), 8), at((cx.fp as u64 + 59904), iota(0), 8), &v8, 8);
					v282 = fla(cx.fp as u64 + 60160, 8);
					v283 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v234.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v284 = v283;
					v285 = bic_r(v8, v284);
					v286 = bsl_r(v285, splat(0u32 as u32), splat(1u32 as u32));
					if v243 {
						v408 = fla(cx.fp as u64 + 64512, 4);
						{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
						(v413, v414) = (v286, 1u32);
						'l44: loop {
							v415 = { let v = words2(v413); let l = words2(splat(v414 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v416 = iota(cx.lid0 % 32);
							v418 = cge_r(v416, splat(v414 as u32));
							v419 = bic_r(v8, v418);
							v420 = bsl_r(v419, v413, v415);
							v422 = cge_r(v240, splat(v414 as u32));
							v424 = bsl_r(v422, add_r(v413, v420), v413);
							v425 = v414.wrapping_shl(1u32 as u32);
							if ((v425 < 8u32)) {
								(v413, v414) = (v424, v425);
								continue 'l44;
							} else {
								v429 = { let v = words2(v424); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								{ let v: R<2> = v429; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
								v431 = fla(cx.fp as u64 + 64256, 8);
								{ let i = words2(iota(0)); stjf_u32(sub_r(v424, v286), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v434 = fla(cx.fp as u64 + 64260, 8);
								v435 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
								v436 = (((cx.fp as u64 + 64512).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words2(iota(0)); stjf_u32(splat(v436 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								break 'b55;
							}
						}
					} else {
						v411 = fla(cx.fp as u64 + 64512, 4);
						(v445, v446) = (v286, 1u32);
						'l45: loop {
							v447 = { let v = words2(v445); let l = words2(splat(v446 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v448 = iota(cx.lid0 % 32);
							v450 = cge_r(v448, splat(v446 as u32));
							v451 = bic_r(v8, v450);
							v452 = bsl_r(v451, v445, v447);
							v454 = cge_r(v240, splat(v446 as u32));
							v456 = bsl_r(v454, add_r(v445, v452), v445);
							v457 = v446.wrapping_shl(1u32 as u32);
							if ((v457 < 8u32)) {
								(v445, v446) = (v456, v457);
								continue 'l45;
							} else {
								'b65: {
									{ let v: R<2> = v456; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
									v463 = ceq_r(v240, splat(7u32 as u32));
									v464 = any(&v463);
									if v464 {
										v468 = add64(splat64(v42 as u64), mul64(cat_w(v241, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v469 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
										{ let i = words2(v241); stj_u32(v463, v469, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								'b95: {
									if ((v242 <= 8u32)) {
										v477 = clt_r(v240, splat(v242 as u32));
										v478 = bic_r(v8, v477);
										v482 = ld_u32(base_on(&v477, 0u64.wrapping_add((v42 as u64))), ix_on(v477, v240), 4);
										v483 = bsl_r(v478, splat(0u32 as u32), v482);
										(v490, v491) = (v483, 1u32);
										'l79: loop {
											v492 = { let v = words2(v490); let l = words2(splat(v491 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
											v494 = cge_r(v448, splat(v491 as u32));
											v495 = bic_r(v8, v494);
											v496 = bsl_r(v495, v490, v492);
											v498 = cge_r(v240, splat(v491 as u32));
											v500 = bsl_r(v498, add_r(v490, v496), v490);
											v501 = v491.wrapping_shl(1u32 as u32);
											if ((v501 < 8u32)) {
												(v490, v491) = (v500, v501);
												continue 'l79;
											} else {
												v505 = fla(cx.fp as u64 + 64256, 8);
												v506 = sub_r(v500, v483);
												v508 = { let v = words2(v506); let l = words2(and_r(v241, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												v509 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v508, v509), v286), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v513 = fla(cx.fp as u64 + 64260, 8);
												v514 = { let v = words2(v500); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												{ let i = words2(iota(0)); stjf_u32(v514, |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b95;
											}
										}
									} else {
										'b90: {
											if v119 {
												'b98: {
													if v119 {
														if ((0u32 < v242)) {
															(v536, v537) = (0u32, 0u32);
															'l102: loop {
																v540 = v42.wrapping_add((((v536 as u64)).wrapping_mul(4u64)));
																v541 = (((v540 as u64)) as *const u32).read_unaligned();
																(((v540 as u64)) as *mut u32).write_unaligned(v537);
																v543 = v537.wrapping_add(v541);
																if v119 {
																	v556 = v536.wrapping_add(1u32);
																	if v119 {
																		if ((v556 < v242)) {
																			(v536, v537) = (v556, v543);
																			continue 'l102;
																		} else {
																			v545 = v543;
																			break 'b98;
																		}
																	} else {
																		v545 = v543;
																		break 'b98;
																	}
																} else {
																	v545 = v543;
																	break 'b98;
																}
															}
														} else {
															v545 = 0u32;
															break 'b98;
														}
													} else {
														v545 = 0u32;
														break 'b98;
													}
												}
												(((v42.wrapping_add((((v242 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v545);
												break 'b90;
											} else {
												break 'b90;
											}
										}
										v520 = fla(cx.fp as u64 + 64256, 8);
										v524 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v241, 4);
										v525 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
										{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v524, v525), v286), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v529 = fla(cx.fp as u64 + 64260, 8);
										v533 = (((v42.wrapping_add((((v242 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v533 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										break 'b95;
									}
								}
								v487 = fla(cx.fp as u64 + 64256, 8);
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								break 'b55;
							}
						}
					}
				}
				'b72: {
					v440 = fla(cx.fp as u64 + 60416, 8);
					cpy(at((cx.fp as u64 + 60416), iota(0), 8), at((cx.fp as u64 + 65536), iota(0), 8), &v8, 8);
					cpy(at((cx.fp as u64 + 60160), iota(0), 8), at((cx.fp as u64 + 60416), iota(0), 8), &v8, 8);
					v443 = any(&v237);
					if v443 {
						'b76: {
							v564 = ld_u32(((cx.fp as u64 + 59648)) as *const u8, iota(0), 8);
							v565 = add_r(v212, v564);
							v566 = ld_u32(((cx.fp as u64 + 60160)) as *const u8, iota(0), 8);
							v567 = add_r(v213, v566);
							v568 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v569 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v570 = fla(cx.fp as u64 + 55056, 64);
							v571 = ld_u32(((cx.fp as u64 + 55056)) as *const u8, iota(0), 64);
							v572 = (((cx.fp as u64 + 55056).wrapping_add(first(&v237) as u64 * 64)) as *const u32).read_unaligned();
							v573 = fla(cx.fp as u64 + 55060, 64);
							v574 = ld_u32(((cx.fp as u64 + 55060)) as *const u8, iota(0), 64);
							v576 = lda_u32(add64(v569, splat64(16u64 as u64)), v237);
							v578 = cne_r(v576, splat(0u32 as u32));
							v579 = bic_r(v237, v578);
							v584 = lda_u32(add64(v568, cat_w(add_r(bsl_r(v579, splat(v572 as u32), v574), v229), R([vdupq_n_u32(0); 2]))), v237);
							v585 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v586 = fla(cx.fp as u64 + 55076, 64);
							v587 = ld_u32(((cx.fp as u64 + 55076)) as *const u8, iota(0), 64);
							v588 = mul_r(splat(4u32 as u32), v565);
							sta_u32(add64(v585, cat_w(add_r(v587, v588), R([vdupq_n_u32(0); 2]))), v237, v584);
							v593 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v594 = fla(cx.fp as u64 + 55080, 64);
							v595 = ld_u32(((cx.fp as u64 + 55080)) as *const u8, iota(0), 64);
							v598 = add64(v593, cat_w(add_r(v595, v588), R([vdupq_n_u32(0); 2])));
							v599 = bic_r(v237, v284);
							sta_u32(v598, v237, bsl_r(v599, splat(4294967295u32 as u32), splat(1u32 as u32)));
							v602 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v603 = fla(cx.fp as u64 + 55088, 64);
							v604 = ld_u32(((cx.fp as u64 + 55088)) as *const u8, iota(0), 64);
							sta_u32(add64(v602, cat_w(add_r(v604, v588), R([vdupq_n_u32(0); 2]))), v237, v567);
							v609 = and_r(v237, v284);
							v610 = fla(cx.fp as u64 + 48312, 216);
							v611 = ld_u64(((cx.fp as u64 + 48312)) as *const u8, iota(0), 216);
							v613 = lda_u32(add64(v611, splat64(12u64 as u64)), v609);
							v616 = and_r(v283, cne_r(v613, splat(0u32 as u32)));
							v617 = and_r(v237, v616);
							v618 = bic_r(v237, v616);
							v619 = any(&v617);
							if v619 {
								v633 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
								v634 = fla(cx.fp as u64 + 55100, 64);
								v635 = ld_u32(((cx.fp as u64 + 55100)) as *const u8, iota(0), 64);
								sta_u32(add64(v633, cat_w(add_r(v635, mul_r(splat(4u32 as u32), v567)), R([vdupq_n_u32(0); 2]))), v617, v584);
								break 'b76;
							} else {
								break 'b76;
							}
						}
						v643 = any(&v618);
						if v643 {
							v645 = and_r(v618, v284);
							v646 = any(&v645);
							if v646 {
								v649 = fla(cx.fp as u64 + 62464, 216);
								cpy(at((cx.fp as u64 + 62464), iota(0), 216), at((cx.fp as u64 + 48128), iota(0), 216), &v645, 216);
								v651 = fla(cx.fp as u64 + 62648, 216);
								v652 = ld_u64(((cx.fp as u64 + 62648)) as *const u8, iota(0), 216);
								v654 = lda_u32(add64(v652, splat64(0u64 as u64)), v645);
								(v657, v658) = (v645, splat(0u32 as u32));
								'l101: loop {
									v659 = any(&v657);
									if v659 {
										v662 = clt_r(v658, v654);
										v663 = and_r(v657, v662);
										v664 = any(&v663);
										if v664 {
											v668 = (((v190.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
											v669 = (v668 as u32);
											v670 = (words2(v658)[first(&v663)] as u32);
											v671 = i7146beddfb8011fb(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v663, v191, v584, splat(v670 as u32));
											v672 = v669.wrapping_add(40u32);
											v674 = i6586bd1b54651b82(Cx { fp: cx.fp.wrapping_add(64512), ..cx }, v663, splat64(v190 as u64), splat(v672 as u32), v567, v670, v671);
											if v664 {
												v678 = bsl_r(v663, add_r(v658, splat(1u32 as u32)), v658);
												(v657, v658) = (v663, v678);
												continue 'l101;
											} else {
												break 'b72;
											}
										} else {
											break 'b72;
										}
									} else {
										break 'b72;
									}
								}
							} else {
								break 'b72;
							}
						} else {
							break 'b72;
						}
					} else {
						break 'b72;
					}
				}
				v622 = fla(cx.fp as u64 + 59652, 8);
				v623 = ld_u32(((cx.fp as u64 + 59652)) as *const u8, iota(0), 8);
				v624 = (((cx.fp as u64 + 59652).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
				v625 = add_r(v212, splat(v624 as u32));
				v626 = fla(cx.fp as u64 + 60164, 8);
				v627 = ld_u32(((cx.fp as u64 + 60164)) as *const u8, iota(0), 8);
				v628 = (((cx.fp as u64 + 60164).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
				v629 = add_r(v213, splat(v628 as u32));
				v630 = v211.wrapping_add(v89);
				if ((v630 < 64u32)) {
					(v211, v212, v213) = (v630, v625, v629);
					continue 'l29;
				} else {
					return;
				}
			}
		}
	}
}

/// `rl_cell`, called.
pub(super) unsafe fn i110c633054a673a9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<4>;
	let mut v38: u32;
	let mut v39: R<4>;
	let mut v41: u64;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = ie2ceaedc25d7e5f6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i5c76404f53f9ad08(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v23, a0, a3, a4, v20);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla(cx.fp as u64 + 7168, 32);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v42 = add64(v39, splat64(v41 as u64));
						v44 = ida4e112f6bbe8273(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, a0, a3, a4, 11u32.wrapping_add(v38));
						{ let i = words2(iota(0)); stj_u64(v31, v44, |j| (((cx.fp as u64 + 7168).wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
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
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v31, v50), 1);
			v54 = fla(cx.fp as u64 + 7168, 32);
			v55 = fla(cx.fp as u64 + 8192, 12);
			v56 = i2ba83dc55036c5a7(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, splat64(a0 as u64), v53, v54, v55);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = ld_u32(((cx.fp as u64 + 8192)) as *const u8, iota(0), 12);
				v76 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v62, a0, v75);
				v77 = fla(cx.fp as u64 + 8196, 12);
				v78 = ld_u32(((cx.fp as u64 + 8196)) as *const u8, iota(0), 12);
				v82 = lda_u32(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 2])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

/// `seq_b`, called.
pub(super) unsafe fn i113d3a281cae4cc5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v49: R<2>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	v0 = k;
	v17 = fla(cx.fp as u64 + 3840, 32);
	v19 = ceq_r(a2, splat(0u32 as u32));
	v20 = bic_r(v0, v19);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v20, splat(4u32 as u32), splat(3u32 as u32)), |j| (((cx.fp as u64 + 3840)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 3844, 32);
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64 + 3844)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 3848, 32);
	{ let i = words2(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64 + 3848)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 3852, 32);
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64 + 3852)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 3856, 32);
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64 + 3856)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 3860, 32);
	v32 = lda_u64(a0, v0);
	v34 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v35 = add_r(v34, a1);
	v37 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v39 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v49 = lda_u32(add64(v32, cat_w(add_r(add_r(v37, mul_r(add_r(mul_r(add_r(mul_r(v35, v39), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
	{ let i = words2(iota(0)); stj_u32(v0, add_r(v49, a2), |j| (((cx.fp as u64 + 3860)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v52 = fla(cx.fp as u64 + 3864, 32);
	v54 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v56 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v58 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	{ let i = words2(iota(0)); stj_u32(v0, add_r(v54, mul_r(add_r(mul_r(v56, v58), splat(0u32 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64 + 3864)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v64 = fla(cx.fp as u64 + 3868, 32);
	{ let i = words2(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64 + 3868)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v66 = fla(cx.fp as u64 + 5120, 32);
	cpy(at((cx.fp as u64 + 5120), iota(0), 32), at((cx.fp as u64 + 3840), iota(0), 32), &v0, 32);
	return ;
}

/// `enc_forms`, called.
pub(super) unsafe fn i119f29d0e2905030(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v14 = (l64(a0)[first(&v0)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0)] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v25 = add64(a0, splat64(68u64 as u64));
				v26 = lda_u32(v25, v0);
				v28 = clt_r(a2, v26);
				v29 = and_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					v37 = lda_u32(add64(a0, splat64(72u64 as u64)), v29);
					v39 = cne_r(v37, splat(1u32 as u32));
					v40 = bic_r(v29, v39);
					v41 = any(&v40);
					if v41 {
						v49 = lda_u32(v25, v40);
						v50 = i4a6f9655b67a6d15(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v40, a1, v49, a2);
						v52 = cne_r(v50, splat(0u32 as u32));
						v53 = bic_r(v40, v52);
						v55 = bsl_r(v40, bsl_r(v53, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
						(v44, v45) = (v29, v55);
						break 'b8;
					} else {
						(v44, v45) = (v29, splat(1u32 as u32));
						break 'b8;
					}
				} else {
					(v44, v45) = (v4, splat(v8 as u32));
					break 'b8;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v58 = lda_u32(v25, v46);
				v59 = add64(a0, splat64(80u64 as u64));
				v60 = lda_u32(v59, v46);
				v62 = cge_r(a2, add_r(v58, v60));
				v63 = v62;
				v64 = and_r(v46, v63);
				v65 = lda_u32(v25, v64);
				v66 = sub_r(a2, v65);
				v67 = lda_u32(v59, v64);
				v68 = sub_r(v66, v67);
				v70 = lda_u32(add64(a0, splat64(76u64 as u64)), v64);
				v73 = and_r(v62, cge_r(v68, v70));
				v74 = and_r(v46, v73);
				v75 = bsl_r(v74, splat(0u32 as u32), v45);
				v76 = orr_r(v44, v74);
				v77 = bic_r(v46, v76);
				v78 = bsl_r(v77, splat(1u32 as u32), v75);
				v34 = v78;
				break 'b5;
			} else {
				v34 = v45;
				break 'b5;
			}
		} else {
			v32 = i4e7329df8b97e8e7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, a2);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

