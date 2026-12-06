//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_xbound`, called.
pub(super) unsafe fn id3f735f85760fb63(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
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
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v317: R<4>;
	let mut v318: R<4>;
	let mut v320: R<4>;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v326: R<4>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v309: R<2>;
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
						v59 = ie094b41c1a91b6e4(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v51, v25, v58, v36);
						v61 = cne_r(v59, splat(4294967295u32 as u32));
						v62 = and_r(v51, v61);
						v63 = any(&v62);
						if v63 {
							v70 = fla((cx.fp as u64).wrapping_add(35840), 56);
							cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 56), [(v58 as u64); 8], &v62, 56);
							v72 = fla((cx.fp as u64).wrapping_add(35848), 56);
							v73 = ld_u64(((cx.fp as u64).wrapping_add(35848)) as *const u8, iota(0), 56);
							v78 = lda_u32(add64(v73, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v59)), R([vdupq_n_u32(0); 2]))), v62);
							v79 = ic0e818d5678b31c8(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v62, v58, v59);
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
						v94 = fla((cx.fp as u64).wrapping_add(35840), 56);
						cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 56), [(v58 as u64); 8], &v91, 56);
						v96 = fla((cx.fp as u64).wrapping_add(35880), 56);
						v97 = ld_u32(((cx.fp as u64).wrapping_add(35880)) as *const u8, iota(0), 56);
						v98 = cle_r(v97, splat(1u32 as u32));
						v99 = v98;
						v100 = bic_r(v91, v99);
						v101 = fla((cx.fp as u64).wrapping_add(35884), 56);
						v102 = ld_u32(((cx.fp as u64).wrapping_add(35884)) as *const u8, iota(0), 56);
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
						v122 = ib2dfb50495877b6b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v52, a0, v36, v42, ((v120 as i32)));
						v124 = i04086903577342e4(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v52, v25, a0.wrapping_add(208u64), v36);
						v126 = cne_r(v124, splat(4294967295u32 as u32));
						v127 = and_r(v52, v126);
						v128 = bic_r(v52, v126);
						v129 = any(&v127);
						if v129 {
							v137 = ieb49be28425d9e9b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v127, a0, a1, v124);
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
							v175 = fla((cx.fp as u64).wrapping_add(10752), 368);
							v176 = fla((cx.fp as u64).wrapping_add(22528), 368);
							i9e2d2ee1afa77603(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v172, a0, a1, v36, v122);
							v178 = fla((cx.fp as u64).wrapping_add(70656), 368);
							cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(70656), &v172, 368);
							cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(22528), &v172, 368);
							idd3a5cf378cf6e22(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v172, splat64(a0 as u64), v175, v36, v124);
							v182 = i53da41001cc52009(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v172, v175);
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
					v201 = ie97e584a0d4606ad(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v134, a0, v194);
					v202 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v134, v37), 1);
					v206 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v202.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v207 = bic_r(v134, v206);
					v208 = bsl_r(v207, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v209 = i4c107dae5ab22c67(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v134, a0);
					v210 = a0.wrapping_add(208u64);
					v211 = i81d62687cfb27141(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v134, v210, v208, splat(if v209 { u32::MAX } else { 0 }));
					v213 = i81d62687cfb27141(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v134, v210, sub_r(R([vdupq_n_u32(0); 2]), v208), splat(if v209 { u32::MAX } else { 0 }));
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
							v236 = fla((cx.fp as u64).wrapping_add(11776), 368);
							v237 = fla((cx.fp as u64).wrapping_add(23552), 368);
							ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v227, a0, v194);
							v239 = fla((cx.fp as u64).wrapping_add(53760), 368);
							cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(53760), &v227, 368);
							cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23552), &v227, 368);
							v242 = i53da41001cc52009(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v227, v236);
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
							v253 = ie97e584a0d4606ad(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v248, a0, v200);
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
										v292 = fla((cx.fp as u64).wrapping_add(12288), 80);
										ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v288, a0, v272);
										v294 = fla((cx.fp as u64).wrapping_add(44544), 80);
										cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(44544), &v288, 80);
										v297 = ld_u32(((cx.fp as u64).wrapping_add(12288).wrapping_add(52u64)) as *const u8, iota(0), 80);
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
								(v304, v305, v306) = (v281, v200, v258);
								'l47: loop {
									'b52: {
										v307 = any(&v304);
										if v307 {
											v312 = cne_r(v305, v194);
											v313 = and_r(v304, v312);
											v314 = any(&v313);
											if v314 {
												v317 = fla((cx.fp as u64).wrapping_add(12288), 80);
												v318 = fla((cx.fp as u64).wrapping_add(14848), 80);
												ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v313, a0, v305);
												v320 = fla((cx.fp as u64).wrapping_add(44544), 80);
												cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(44544), &v313, 80);
												cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(14848), &v313, 80);
												v323 = i8c76468a2734a887(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v313, v317);
												v325 = bsl_r(v313, add_r(v306, v323), v306);
												v326 = fla((cx.fp as u64).wrapping_add(12340), 80);
												v327 = ld_u32(((cx.fp as u64).wrapping_add(12340)) as *const u8, iota(0), 80);
												v328 = bsl_r(v313, v327, v305);
												v329 = bic_r(v313, v280);
												(v304, v305, v306) = (v329, v328, v325);
												continue 'l47;
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
									v309 = bsl_r(v281, v306, v279);
									v56 = v309;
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

/// `row_is`, called.
pub(super) unsafe fn id468495cee358bc7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v12: bool;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v26: R<2>;
	let mut v47: R<2>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v12 = false;
	v14 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v16 = lda_u32(add64(v14, splat64(0u64 as u64)), v3);
	(v18, v19, v20, v21) = (v3, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = clt_r(v19, v16);
				v31 = and_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v31, a1, a2, v19);
					v36 = i1b209e01bb4ccf6c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v31, a0, a3, v19);
					v38 = ne64(v35, v36);
					v39 = and_r(v31, v38);
					v40 = bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v20);
					v41 = orr_r(v21, v39);
					v42 = bic_r(v31, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v24, v25) = (v41, v40);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v3, v24);
		return bsl_r(v26, splat(if true { u32::MAX } else { 0 }), v25);
	}
}

/// `wave_map_write_items_inner`, called.
pub(super) unsafe fn id47aa47ee7756db9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v65 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_ranks_items`'s chunk of every lane.
pub(super) unsafe fn id497a86ae19a2401(cx: Cx) {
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
	i9ac9976dd7816db0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_docs_items_inner`, called.
pub(super) unsafe fn id4a9159fa8d8a860(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v137: u64;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v142: u64;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v152: u32;
	let mut v155: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v65 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v137 = a2.wrapping_add(((v81.wrapping_mul(v47) as u64)));
								v138 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v140 = fla((cx.fp as u64).wrapping_add(28672), 176);
								cpyb((cx.fp as u64).wrapping_add(28672), (cx.fp as u64).wrapping_add(20480), &v111, 176);
								v142 = (((v137 as u64)) as *const u64).read_unaligned();
								v144 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v111, v140, splat(((v142 as u32)) as u32));
								v146 = lda_u64(add64(v144, splat64(328u64 as u64)), v111);
								v147 = lo::<2, 4>(v146);
								v150 = v147;
								break 'b25;
							} else {
								v150 = splat(v42 as u32);
								break 'b25;
							}
						}
						v152 = (words2(bsl_r(v133, splat(0u32 as u32), v150))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v152);
						if v58 {
							v155 = v81.wrapping_add(1u32);
							if v58 {
								if ((v155 < v45)) {
									v81 = v155;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ord_of`, called.
pub(super) unsafe fn id4ba27cad03ba9ba(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64) {
	let mut v2: R<2>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<4>;
	let mut v39: R<4>;
	let mut v43: R<4>;
	let mut v44: u64;
	let mut v45: u32;
	let mut v48: u32;
	let mut v49: R<4>;
	let mut v51: u64;
	let mut v52: R<4>;
	let mut v53: u32;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v66: bool;
	let mut v129: u32;
	let mut v68: R<4>;
	let mut v69: u64;
	let mut v70: u32;
	let mut v72: R<4>;
	let mut v73: u32;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: u64;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v97: R<4>;
	let mut v99: R<4>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v126: R<4>;
	'b3: {
		v2 = k;
		v19 = (cx.fp as u64).wrapping_add(6144);
		core::ptr::copy((a2 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
		v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v23 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v22 as u32));
		v24 = fla((cx.fp as u64).wrapping_add(6912), 144);
		v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v27 = fla((cx.fp as u64).wrapping_add(11520), 80);
		v28 = (l64(a0)[first(&v2) & 7] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = any(&v31);
		if v32 {
			i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v26 as u32));
			v35 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(27648), &v2, 80);
			break 'b3;
		} else {
			id913bd590f64a2f4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, v28, v26);
			v39 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(27648), &v2, 80);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64).wrapping_add(6912), iota(0), 144), at((cx.fp as u64).wrapping_add(11520), iota(0), 80), &v2, 80);
	v43 = fla((cx.fp as u64).wrapping_add(7008), 144);
	v44 = (cx.fp as u64).wrapping_add(6152);
	v45 = (((v44 as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v2, splat(v45 as u32), |j| (((cx.fp as u64).wrapping_add(7008)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
	v48 = 0u32;
	'l4: loop {
		'b9: {
			v49 = add64(v24, splat64(80u64 as u64));
			v51 = ((v48 as u64)).wrapping_mul(4u64);
			v52 = add64(v49, splat64(v51 as u64));
			v53 = (((v44 as u64)) as *const u32).read_unaligned();
			v55 = splat(if ((v48 < v53)) { u32::MAX } else { 0 });
			v56 = and_r(v2, v55);
			v57 = bic_r(v2, v55);
			v58 = (((base_on(&v56, (v19 as u64)) as u64)) as *const u64).read_unaligned();
			{ let i = words2(iota(0)); stj_u32(v2, splat((if any(&v57) { 0u32 } else { ((((v58.wrapping_shr(((16u32.wrapping_mul(v48) as u64)) as u32) as u32)) & 65535u32)) }) as u32), |j| (((cx.fp as u64).wrapping_add(6912).wrapping_add(80u64).wrapping_add((v51 as u64))).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
			v66 = any(&v2);
			if v66 {
				v129 = v48.wrapping_add(1u32);
				if v66 {
					if ((v129 < 4u32)) {
						v48 = v129;
						continue 'l4;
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
		v68 = fla((cx.fp as u64).wrapping_add(7016), 144);
		v69 = (cx.fp as u64).wrapping_add(6156);
		v70 = (((v69 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v2, splat(v70 as u32), |j| (((cx.fp as u64).wrapping_add(7016)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v72 = fla((cx.fp as u64).wrapping_add(7048), 144);
		v73 = (((v69 as u64)) as *const u32).read_unaligned();
		v74 = fla((cx.fp as u64).wrapping_add(19456), 104);
		cpy(at((cx.fp as u64).wrapping_add(19456), iota(0), 104), at((cx.fp as u64).wrapping_add(6912), iota(0), 144), &v2, 104);
		v76 = fla((cx.fp as u64).wrapping_add(19552), 104);
		v77 = ld_u32(((cx.fp as u64).wrapping_add(19552)) as *const u8, iota(0), 104);
		v78 = add64(v74, splat64(80u64 as u64));
		v79 = (l64(v23)[first(&v2) & 7] as u64);
		v80 = (((cx.fp as u64).wrapping_add(19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v81 = i2241c0171d7b29a9(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v2, v79, splat(v73 as u32), v80, v78);
		{ let i = words2(iota(0)); stj_u8(v2, and_r(cne_r(v81, splat(4294967295u32 as u32)), splat(1)), |j| (((cx.fp as u64).wrapping_add(7048)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v84 = fla((cx.fp as u64).wrapping_add(7020), 144);
		v85 = fla((cx.fp as u64).wrapping_add(6960), 144);
		v86 = ld_u32(((cx.fp as u64).wrapping_add(6960)) as *const u8, iota(0), 144);
		v87 = fla((cx.fp as u64).wrapping_add(6956), 144);
		v88 = ld_u32(((cx.fp as u64).wrapping_add(6956)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, sub_r(v86, v88), |j| (((cx.fp as u64).wrapping_add(7020)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v91 = fla((cx.fp as u64).wrapping_add(7024), 144);
		v92 = ld_u32(((cx.fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v92, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64).wrapping_add(7024)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v97 = fla((cx.fp as u64).wrapping_add(7028), 144);
		v99 = lda_u64(add64(v23, splat64(352u64 as u64)), v2);
		{ let i = words2(iota(0)); stj_u32(v2, add_r(splat(384u32 as u32), (lo::<2, 4>(v99))), |j| (((cx.fp as u64).wrapping_add(7028)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v103 = fla((cx.fp as u64).wrapping_add(7032), 144);
		v104 = ld_u32(((cx.fp as u64).wrapping_add(7028)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v104, splat(32u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7032)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v107 = fla((cx.fp as u64).wrapping_add(7036), 144);
		v108 = ld_u32(((cx.fp as u64).wrapping_add(7032)) as *const u8, iota(0), 144);
		v109 = ld_u32(((cx.fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		v111 = add_r(mul_r(splat(4u32 as u32), v109), splat(7u32 as u32));
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v108, and_r(v111, splat(((!7u32)) as u32))), |j| (((cx.fp as u64).wrapping_add(7036)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v116 = fla((cx.fp as u64).wrapping_add(7040), 144);
		v117 = ld_u32(((cx.fp as u64).wrapping_add(7036)) as *const u8, iota(0), 144);
		v118 = ld_u32(((cx.fp as u64).wrapping_add(7024)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v117, mul_r(splat(8u32 as u32), v118)), |j| (((cx.fp as u64).wrapping_add(7040)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v122 = fla((cx.fp as u64).wrapping_add(7044), 144);
		v123 = ld_u32(((cx.fp as u64).wrapping_add(7040)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v123, splat(16u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7044)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v126 = fla((cx.fp as u64).wrapping_add(14336), 144);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(6912), &v2, 144);
		return ;
	}
}

/// `wave_gate_lowest_items`'s chunk of every lane.
pub(super) unsafe fn id50c4384ea57a43f(cx: Cx) {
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
	i1628c256d2983f25(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rel_end`, called.
#[inline]
pub(super) unsafe fn id59c7ae05c93466d(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `phase_seal`, called.
pub(super) unsafe fn id5ac3bfc13c8c2cf(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: u64) {
	let mut v15: R<2>;
	let mut v21: u32;
	let mut v25: u64;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<4>;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v72: u64;
	let mut v74: u64;
	let mut v80: u32;
	let mut v82: u64;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v87: u64;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v115: u64;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v124: u64;
	let mut v127: u64;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v105: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: u32;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v145: u64;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	'b5: {
		v15 = k;
		v21 = 0u32;
		v25 = 0u64;
		v29 = lda_u64(a1, v15);
		v31 = lda_u32(add64(v29, splat64(8u64 as u64)), v15);
		v33 = ceq_r(v31, splat(0u32 as u32));
		v34 = and_r(v15, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = fla((cx.fp as u64).wrapping_add(10240), 248);
				v38 = (l64(a0)[first(&v34) & 7] as u64);
				v40 = eq64(a0, splat64(v38 as u64));
				v41 = bic_r(v34, v40);
				v42 = any(&v41);
				if v42 {
					i45c94b9b732fbed0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, a0, splat64(a2 as u64));
					v50 = fla((cx.fp as u64).wrapping_add(36352), 248);
					cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(36352), &v34, 248);
					break 'b6;
				} else {
					i37a886ff9c5eaee6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, v38, a2);
					v54 = (cx.fp as u64).wrapping_add(36352);
					cpy(at((cx.fp as u64).wrapping_add(10240), iota(0), 248), [(v54 as u64); 8], &v34, 248);
					break 'b6;
				}
			}
			'b13: {
				v57 = i2fead3e76ef900ac(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, v37);
				v58 = bsl_r(v34, v57, splat(0u32 as u32));
				v60 = (((a2.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
				v66 = (((a2.wrapping_add(((((((v60 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				v67 = bsl_r(v34, splat(v66 as u32), splat(0u32 as u32));
				(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v58)[last(&v34)] as u32));
				(((a2.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned((words2(v67)[last(&v34)] as u32));
				v72 = a2.wrapping_add(368u64);
				v74 = (((a2.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
				v80 = (((a2.wrapping_add(((((((v74 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((v72 as u64)) as *mut u32).write_unaligned(v80);
				v82 = a2.wrapping_add(376u64);
				v83 = lda_u64(a1, v34);
				v85 = lda_u64(add64(v83, splat64(40u64 as u64)), v34);
				(((v82 as u64)) as *mut u64).write_unaligned((l64(v85)[last(&v34)] as u64));
				v87 = a2.wrapping_add(384u64);
				v88 = lda_u64(a1, v34);
				v90 = lda_u64(add64(v88, splat64(40u64 as u64)), v34);
				v91 = add64(a0, splat64(208u64 as u64));
				v92 = lda_u32(v91, v34);
				v94 = cne_r(v92, splat(4294967295u32 as u32));
				v95 = and_r(v34, v94);
				v96 = bic_r(v34, v94);
				v97 = any(&v95);
				if v97 {
					v99 = lda_u32(v91, v95);
					v100 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v95, a0, v99);
					v102 = lda_u64(add64(v100, splat64(384u64 as u64)), v95);
					v105 = v102;
					break 'b13;
				} else {
					v105 = splat64(v25 as u64);
					break 'b13;
				}
			}
			(((v87 as u64)) as *mut u64).write_unaligned((l64(add64(v90, bsl_w(v96, splat64(0u64 as u64), v105)))[last(&v34)] as u64));
			(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(2u32);
			(v45, v46) = (v58, v67);
			break 'b5;
		} else {
			(v45, v46) = (splat(0u32 as u32), splat(0u32 as u32));
			break 'b5;
		}
	}
	if ((a3 == 0u64)) {
		return ;
	} else {
		'b14: {
			(((a3.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(56u64);
			v115 = a3.wrapping_add(328u64);
			(((v115 as u64)) as *mut u64).write_unaligned((l64(cat_w(v31, R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
			v118 = a3.wrapping_add(336u64);
			v119 = lda_u64(a1, v15);
			v121 = lda_u32(add64(v119, splat64(0u64 as u64)), v15);
			(((v118 as u64)) as *mut u64).write_unaligned((l64(cat_w(v121, R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
			v124 = a3.wrapping_add(344u64);
			(((v124 as u64)) as *mut u64).write_unaligned((l64(cat_w(v45, R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
			v127 = a3.wrapping_add(352u64);
			(((v127 as u64)) as *mut u64).write_unaligned((l64(cat_w(v46, R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
			v130 = a3.wrapping_add(360u64);
			v131 = bic_r(v15, v33);
			if v35 {
				v134 = lda_u32(add64(a0, splat64(208u64 as u64)), v34);
				v135 = add_r(v45, v46);
				v136 = (words2(v134)[first(&v34) & 7] as u32);
				v137 = (words2(v135)[first(&v34) & 7] as u32);
				v138 = i38c56f0f3d37ed8f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, a0, v136, v137);
				v141 = v138;
				break 'b14;
			} else {
				v141 = splat(v21 as u32);
				break 'b14;
			}
		}
		(((v130 as u64)) as *mut u64).write_unaligned((l64(cat_w(bsl_r(v131, splat(0u32 as u32), v141), R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
		v145 = a3.wrapping_add(368u64);
		v147 = lda_u64(add64(a0, splat64(176u64 as u64)), v15);
		v149 = lda_u32(add64(v147, splat64(336u64 as u64)), v15);
		v151 = lda_u32(add64(v147, splat64(332u64 as u64)), v15);
		v153 = clt_r(v149, v151);
		v154 = bic_r(v15, v153);
		(((v145 as u64)) as *mut u64).write_unaligned((l64(cat_w(bsl_r(v154, v151, v149), R([vdupq_n_u32(0); 2])))[last(&v15)] as u64));
		return ;
	}
}

/// `sk_group_add_own`, called.
pub(super) unsafe fn id5c13876287b54ba(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32, a5: u64) {
	let mut v7: R<2>;
	let mut v16: i64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v30: u64;
	let mut v31: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: u32;
	let mut v55: i64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: u64;
	let mut v68: i64;
	let mut v69: R<4>;
	let mut v70: i64;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v92: u32;
	let mut v101: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v108: u32;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: u32;
	let mut v153: u32;
	let mut v151: u32;
	let mut v99: bool;
	let mut v118: u32;
	let mut v172: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v155: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u64;
	let mut v156: R<4>;
	let mut v164: u32;
	v7 = k;
	v16 = 0i64;
	v21 = 0u64;
	v24 = i06192742d3c87aba(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v7, a1);
	if ((0u32 < v24)) {
		v27 = 0u32;
		'l3: loop {
			'b6: {
				v28 = add_r(splat(v27 as u32), a3);
				v30 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v31 = (v30 as u32);
				v33 = clt_r(v28, splat(v24 as u32));
				v34 = and_r(v7, v33);
				v35 = bic_r(v7, v33);
				v36 = any(&v34);
				if v36 {
					v40 = i452f447f6e40886a(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v34, a1, v28, a2);
					v43 = v40;
					break 'b6;
				} else {
					v43 = splat64(v16 as u64);
					break 'b6;
				}
			}
			'b9: {
				v44 = bsl_w(v35, splat64((0i64 as i64) as u64), v43);
				v45 = (v31 == 3u32);
				if v45 {
					v50 = splat(if v45 { u32::MAX } else { 0 });
					break 'b9;
				} else {
					v48 = (v31 == 1u32);
					if v48 {
						v61 = cge_r(v28, splat(v24 as u32));
						v62 = v61;
						v63 = bic_r(v7, v62);
						v64 = any(&v63);
						if v64 {
							v67 = a0.wrapping_add(24u64);
							v68 = (((v67 as u64)) as *const i64).read_unaligned();
							v69 = sub64(v44, splat64(v68 as u64));
							v70 = (((v67 as u64)) as *const i64).read_unaligned();
							v71 = ge64s(v44, splat64(v70 as u64));
							v73 = and_r(v71, ge64s(v69, splat64((0i64 as i64) as u64)));
							v76 = and_r(v73, lt64s(v69, splat64((4096i64 as i64) as u64)));
							v77 = bic_r(v63, v76);
							v81 = bsl_r(v63, cne_r(bsl_r(v77, splat(4294967295u32 as u32), (lo::<2, 4>(v69))), splat(4294967295u32 as u32)), v61);
							v50 = v81;
							break 'b9;
						} else {
							v50 = v61;
							break 'b9;
						}
					} else {
						v50 = splat(if v48 { u32::MAX } else { 0 });
						break 'b9;
					}
				}
			}
			'b16: {
				v51 = v50;
				v52 = bic_r(v7, v51);
				v54 = iffbd69af9b2354e1(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v7, bsl_r(v52, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
				v55 = (a5 as i64);
				v57 = ceq_r(a3, splat(0u32 as u32));
				v58 = and_r(v7, v57);
				v59 = any(&v58);
				if v59 {
					((((((v55 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v54);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b26: {
				v92 = ((((((v55 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
				if ((v92 != 0u32)) {
					'b23: {
						if v36 {
							v101 = if345c9e908fe28dd(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v34, a0, v44);
							v104 = v101;
							break 'b23;
						} else {
							v104 = splat64(v21 as u64);
							break 'b23;
						}
					}
					v105 = bsl_w(v35, splat64(0u64 as u64), v104);
					v108 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v7, (lo::<2, 4>(and_r(v105, splat64(65535u64 as u64)))), a3, a4, a5);
					v111 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v7, (lo::<2, 4>(shr64(v105, (16u64 as u32) % 64))), a3, a4, a5);
					v113 = eq64(v105, splat64(1u64 as u64));
					v114 = bic_r(v7, v113);
					v116 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v7, bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
					if v59 {
						'b38: {
							v118 = v24.wrapping_sub(v27);
							if ((v118 < a4)) {
								v124 = v118;
								break 'b38;
							} else {
								v124 = a4;
								break 'b38;
							}
						}
						v125 = (v124 as u64);
						v126 = (((a0 as u64)) as *const u64).read_unaligned();
						(((a0 as u64)) as *mut u64).write_unaligned(v126.wrapping_add(v125));
						if ((v31 == 1u32)) {
							v131 = a0.wrapping_add(40u64);
							v132 = (v108 as u64);
							v135 = v132.wrapping_add((((v111 as u64)).wrapping_shl(16u64 as u32)));
							v136 = (((v131 as u64)) as *const u64).read_unaligned();
							(((v131 as u64)) as *mut u64).write_unaligned(v136.wrapping_add(v135));
							v139 = a0.wrapping_add(32u64);
							v140 = (v116 as u64);
							v141 = (((v139 as u64)) as *const u64).read_unaligned();
							(((v139 as u64)) as *mut u64).write_unaligned(v141.wrapping_add(v140));
							break 'b26;
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				} else {
					if v59 {
						'b29: {
							if ((v24.wrapping_sub(v27) < a4)) {
								v153 = v24;
								break 'b29;
							} else {
								v151 = v27.wrapping_add(a4);
								v153 = v151;
								break 'b29;
							}
						}
						if v59 {
							if ((v27 < v153)) {
								v155 = v27;
								'l45: loop {
									v156 = i6261cf822ddbd418(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v58, a1, v155, a2);
									i5a8a83e0181eb845(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v58, a0, v156, 1u64);
									if v59 {
										v164 = v155.wrapping_add(1u32);
										if v59 {
											if ((v164 < v153)) {
												v155 = v164;
												continue 'l45;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
			}
			v99 = any(&v7);
			if v99 {
				v172 = v27.wrapping_add(a4);
				if v99 {
					if ((v172 < v24)) {
						v27 = v172;
						continue 'l3;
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

/// `k0_pass_scan_items_inner`, called.
pub(super) unsafe fn id5ce4bdda8c4e467(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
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

/// `ch_arg`, called.
pub(super) unsafe fn id5da9e6d940650bf(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: i64, a3: R<4>, a4: R<4>, a5: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v30: R<2>;
	let mut v22: R<4>;
	let mut v23: u64;
	let mut v25: u64;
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
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v61: R<2>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v23 = (cx.fp as u64).wrapping_add(19968);
			i321f90f0b5fc4a94(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = (cx.fp as u64).wrapping_add(63488);
			core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 368);
			cpy(at((cx.fp as u64).wrapping_add(8192), iota(0), 368), [(v23 as u64); 8], &v0, 368);
			v28 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v22);
			(v32, v33, v34, v35) = (v0, v28, splat(v16 as u32), v9);
			'l4: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = cne_r(v33, splat(4294967295u32 as u32));
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							'b12: {
								v49 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, a0, v18, v33);
								v50 = fla((cx.fp as u64).wrapping_add(39168), 80);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, a0, v49);
								v52 = fla((cx.fp as u64).wrapping_add(51200), 80);
								cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v45, 80);
								v54 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, v50, v33, splat(2u32 as u32));
								v55 = eq64(v54, a3);
								v56 = v55;
								v57 = and_r(v45, v56);
								v58 = any(&v57);
								if v58 {
									v61 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, a0, v18, v33);
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, a0, v61);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v57, 80);
									v64 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, v50, v33, splat(3u32 as u32));
									v66 = bsl_r(v57, eq64(v64, a4), v55);
									v69 = v66;
									break 'b12;
								} else {
									v69 = v55;
									break 'b12;
								}
							}
							'b15: {
								v70 = v69;
								v71 = and_r(v45, v70);
								v72 = any(&v71);
								if v72 {
									v74 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, a0, v18, v33);
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, a0, v74);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v71, 80);
									v77 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, v50, v33, splat(4u32 as u32));
									v79 = bsl_r(v71, eq64(v77, a5), v69);
									v82 = v79;
									break 'b15;
								} else {
									v82 = v69;
									break 'b15;
								}
							}
							'b18: {
								v83 = v82;
								v84 = and_r(v45, v83);
								v85 = any(&v84);
								if v85 {
									v87 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v18, v33);
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v87);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v84, 80);
									v90 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, v50, v33, splat(5u32 as u32));
									v92 = bsl_r(v84, (lo::<2, 4>(v90)), v34);
									v93 = orr_r(v35, v84);
									(v96, v97) = (v93, v92);
									break 'b18;
								} else {
									(v96, v97) = (v35, v34);
									break 'b18;
								}
							}
							v98 = bic_r(v45, v96);
							v99 = any(&v98);
							if v99 {
								v101 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v98, v22);
								v102 = bsl_r(v98, v101, v33);
								(v32, v33, v34, v35) = (v98, v102, v97, v96);
								continue 'l4;
							} else {
								(v38, v39) = (v96, v97);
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
				v40 = bic_r(v0, v38);
				v41 = bsl_r(v40, splat(4294967295u32 as u32), v39);
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `wv_mode`, called.
pub(super) unsafe fn id5e0deb1fc893898(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: u64;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v184: R<4>;
	'b5: {
		v6 = k;
		v26 = (l64(a0)[first(&v6) & 7] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v6, v28);
		v30 = (l64(a1)[first(&v6) & 7] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v6, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v6) & 7] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v6, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			'b6: {
				v45 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
				v46 = and_r(v45, splat(255u32 as u32));
				v49 = lda_u32(add64(add64(a1, splat64(40u64 as u64)), splat64(4u64 as u64)), v6);
				v50 = add_r(a5, splat(32u32 as u32));
				v53 = lda_u32(add64(a0, cat_w(v50, R([vdupq_n_u32(0); 2]))), v6);
				v54 = ceq_r(v53, splat(2u32 as u32));
				v56 = orr_r(v54, ceq_r(v53, splat(4u32 as u32)));
				v58 = orr_r(v56, ceq_r(v53, splat(5u32 as u32)));
				v59 = v58;
				v60 = and_r(v6, v59);
				v61 = any(&v60);
				if v61 {
					v67 = icff3c734d16609c6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v60, a0, a1, a2, a3, a4, v50);
					v69 = bsl_r(v60, ne64(v67, a2), v58);
					v72 = v69;
					break 'b6;
				} else {
					v72 = v58;
					break 'b6;
				}
			}
			v73 = v72;
			v74 = and_r(v6, v73);
			v75 = 0u64.wrapping_shl(32u64 as u32);
			v76 = bic_r(v6, v74);
			v77 = any(&v76);
			if v77 {
				v80 = ceq_r(v46, splat(6u32 as u32));
				v81 = and_r(v76, v80);
				v82 = 1u64.wrapping_shl(32u64 as u32);
				v83 = bsl_w(v81, splat64(v82 as u64), splat64(v75 as u64));
				v84 = orr_r(v74, v81);
				v85 = bic_r(v76, v84);
				v86 = any(&v85);
				if v86 {
					'b13: {
						v89 = ceq_r(v46, splat(2u32 as u32));
						v90 = v89;
						v91 = bic_r(v85, v90);
						v92 = ceq_r(v46, splat(3u32 as u32));
						v93 = v92;
						v94 = bic_r(v91, v93);
						v100 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v91, bsl_r(v94, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
						v101 = add_r(a5, splat(48u32 as u32));
						v104 = lda_u32(add64(a0, cat_w(v100, R([vdupq_n_u32(0); 2]))), v85);
						v105 = ceq_r(v104, splat(2u32 as u32));
						v107 = orr_r(v105, ceq_r(v104, splat(4u32 as u32)));
						v110 = orr_r(v107, ceq_r(v104, splat(5u32 as u32)));
						v111 = and_r(v85, v110);
						v112 = any(&v111);
						if v112 {
							v115 = icff3c734d16609c6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v111, a0, a1, a2, a3, a4, v100);
							v116 = lt64s(v115, splat64((0i64 as i64) as u64));
							v120 = orr_r(v116, ge64s(v115, cat_w(v49, R([vdupq_n_u32(0); 2]))));
							v121 = and_r(v111, v120);
							v122 = bsl_w(v121, splat64(v75 as u64), v83);
							v123 = orr_r(v84, v121);
							v124 = bic_r(v111, v123);
							v127 = bsl_w(v124, orr_r(splat64(v82 as u64), v115), v122);
							v128 = orr_r(v123, v124);
							(v131, v132) = (v128, v127);
							break 'b13;
						} else {
							(v131, v132) = (v84, v83);
							break 'b13;
						}
					}
					v133 = bic_r(v85, v131);
					v134 = any(&v133);
					if v134 {
						'b18: {
							v136 = orr_r(v89, v92);
							v137 = v136;
							v138 = and_r(v133, v137);
							v139 = any(&v138);
							if v139 {
								v144 = lda_u32(add64(a0, cat_w(v101, R([vdupq_n_u32(0); 2]))), v138);
								v145 = ceq_r(v144, splat(2u32 as u32));
								v147 = orr_r(v145, ceq_r(v144, splat(4u32 as u32)));
								v150 = bsl_r(v138, orr_r(v147, ceq_r(v144, splat(5u32 as u32))), v136);
								v153 = v150;
								break 'b18;
							} else {
								v153 = v136;
								break 'b18;
							}
						}
						'b21: {
							v154 = v153;
							v155 = and_r(v133, v154);
							v156 = any(&v155);
							if v156 {
								v158 = icff3c734d16609c6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v155, a0, a1, a2, a3, a4, v101);
								v159 = lt64s(v158, splat64((0i64 as i64) as u64));
								v163 = orr_r(v159, ge64s(v158, cat_w(v49, R([vdupq_n_u32(0); 2]))));
								v164 = and_r(v155, v163);
								v165 = bsl_w(v164, splat64(v75 as u64), v132);
								v166 = orr_r(v131, v164);
								v167 = bic_r(v155, v166);
								v168 = 2u64.wrapping_shl(32u64 as u32);
								v171 = bsl_w(v167, orr_r(splat64(v168 as u64), v158), v165);
								v172 = orr_r(v166, v167);
								(v175, v176) = (v172, v171);
								break 'b21;
							} else {
								(v175, v176) = (v131, v132);
								break 'b21;
							}
						}
						v177 = bic_r(v133, v175);
						v179 = ceq_r(v49, splat(0u32 as u32));
						v180 = bic_r(v177, v179);
						v184 = bsl_w(v177, shl64(cat_w(bsl_r(v180, splat(3u32 as u32), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v176);
						v65 = v184;
						break 'b5;
					} else {
						v65 = v132;
						break 'b5;
					}
				} else {
					v65 = v83;
					break 'b5;
				}
			} else {
				v65 = splat64(v75 as u64);
				break 'b5;
			}
		} else {
			v63 = ib23e64e87f3a8c34(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v26, v30, a2, v35, a4, a5);
			v65 = v63;
			break 'b5;
		}
	}
	return v65;
}

/// `po_kf`, called.
pub(super) unsafe fn id608d42099088ba4(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v38: u32;
	let mut v36: u32;
	let mut v40: u64;
	let mut v46: u32;
	let mut v44: u32;
	let mut v48: u64;
	let mut v54: u32;
	let mut v52: u32;
	let mut v56: u64;
	let mut v62: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v70: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v78: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v86: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v94: u32;
	let mut v92: u32;
	let mut v96: u64;
	let mut v102: u32;
	let mut v100: u32;
	let mut v104: u64;
	'b3: {
		v0 = k;
		v13 = (((a1 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v30 = (cx.fp as u64).wrapping_add(8448);
		core::ptr::copy((a0 as u64) as *const u8, (v30 as u64) as *mut u8, 176);
		v32 = (cx.fp as u64).wrapping_add(8624);
		if ((v13 == 18446744073709551615u64)) {
			v38 = 4294967295u32;
			break 'b3;
		} else {
			v36 = (v13 as u32);
			v38 = v36;
			break 'b3;
		}
	}
	'b6: {
		(((v32 as u64)) as *mut u32).write_unaligned(v38);
		v40 = (cx.fp as u64).wrapping_add(8628);
		if ((v15 == 18446744073709551615u64)) {
			v46 = 4294967295u32;
			break 'b6;
		} else {
			v44 = (v15 as u32);
			v46 = v44;
			break 'b6;
		}
	}
	'b9: {
		(((v40 as u64)) as *mut u32).write_unaligned(v46);
		v48 = (cx.fp as u64).wrapping_add(8632);
		if ((v17 == 18446744073709551615u64)) {
			v54 = 4294967295u32;
			break 'b9;
		} else {
			v52 = (v17 as u32);
			v54 = v52;
			break 'b9;
		}
	}
	'b12: {
		(((v48 as u64)) as *mut u32).write_unaligned(v54);
		v56 = (cx.fp as u64).wrapping_add(8636);
		if ((v19 == 18446744073709551615u64)) {
			v62 = 4294967295u32;
			break 'b12;
		} else {
			v60 = (v19 as u32);
			v62 = v60;
			break 'b12;
		}
	}
	'b15: {
		(((v56 as u64)) as *mut u32).write_unaligned(v62);
		v64 = (cx.fp as u64).wrapping_add(8640);
		if ((v21 == 18446744073709551615u64)) {
			v70 = 4294967295u32;
			break 'b15;
		} else {
			v68 = (v21 as u32);
			v70 = v68;
			break 'b15;
		}
	}
	'b18: {
		(((v64 as u64)) as *mut u32).write_unaligned(v70);
		v72 = (cx.fp as u64).wrapping_add(8644);
		if ((v23 == 18446744073709551615u64)) {
			v78 = 4294967295u32;
			break 'b18;
		} else {
			v76 = (v23 as u32);
			v78 = v76;
			break 'b18;
		}
	}
	'b21: {
		(((v72 as u64)) as *mut u32).write_unaligned(v78);
		v80 = (cx.fp as u64).wrapping_add(8648);
		if ((v25 == 18446744073709551615u64)) {
			v86 = 4294967295u32;
			break 'b21;
		} else {
			v84 = (v25 as u32);
			v86 = v84;
			break 'b21;
		}
	}
	'b24: {
		(((v80 as u64)) as *mut u32).write_unaligned(v86);
		v88 = (cx.fp as u64).wrapping_add(8652);
		if ((v27 == 18446744073709551615u64)) {
			v94 = 4294967295u32;
			break 'b24;
		} else {
			v92 = (v27 as u32);
			v94 = v92;
			break 'b24;
		}
	}
	'b27: {
		(((v88 as u64)) as *mut u32).write_unaligned(v94);
		v96 = (cx.fp as u64).wrapping_add(8656);
		if ((v29 == 18446744073709551615u64)) {
			v102 = 4294967295u32;
			break 'b27;
		} else {
			v100 = (v29 as u32);
			v102 = v100;
			break 'b27;
		}
	}
	(((v96 as u64)) as *mut u32).write_unaligned(v102);
	v104 = (cx.fp as u64).wrapping_add(15360);
	core::ptr::copy((v30 as u64) as *const u8, (v104 as u64) as *mut u8, 216);
	return ;
}

/// `ukl_tg_exclusive_max`, called.
pub(super) unsafe fn id622937653b1a086(cx: Cx, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v44: u32;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: u32;
	let mut v76: R<2>;
	let mut v77: u32;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v94: u32;
	let mut v96: u32;
	v1 = k;
	v10 = and_r(a1, splat(7));
	v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v12 = a2.checked_div(8u32).unwrap_or(0);
	(v14, v15) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v16 = { let v = words2(v14); let l = words2(splat(v15 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
			v17 = iota(cx.lid0 % 32);
			v19 = cge_r(v17, splat(v15 as u32));
			v20 = bic_r(v1, v19);
			v21 = bsl_r(v20, v14, v16);
			v22 = cge_r(v10, splat(v15 as u32));
			v25 = and_r(v22, cgt_r(v21, v14));
			v26 = and_r(v1, v25);
			v27 = bsl_r(v26, v21, v14);
			v28 = any(&v1);
			if v28 {
				v44 = v15.wrapping_shl(1u32 as u32);
				if v28 {
					if ((v44 < 8u32)) {
						(v14, v15) = (v27, v44);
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
			v30 = { let v = words2(v27); let l = words2(splat(1u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
			v32 = cge_r(v17, splat(1u32 as u32));
			v33 = bic_r(v1, v32);
			v34 = bsl_r(v33, v27, v30);
			v36 = ceq_r(v10, splat(0u32 as u32));
			v37 = and_r(v1, v36);
			v38 = bsl_r(v37, splat(0u32 as u32), v34);
			v40 = ceq_r(v10, splat(7u32 as u32));
			v41 = and_r(v1, v40);
			v42 = any(&v41);
			if v42 {
				{ let i = words2(v11); stj_u32(v41, v27, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v12)) {
				(v61, v62, v63) = (0u32, splat(0u32 as u32), 0u32);
				'l14: loop {
					'b18: {
						v67 = (((a3.wrapping_add((((v61 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v68 = clt_r(splat(v61 as u32), v11);
						v71 = and_r(v68, cgt_r(splat(v67 as u32), v62));
						v72 = and_r(v1, v71);
						v73 = bsl_r(v72, splat(v67 as u32), v62);
						if ((v67 > v63)) {
							v94 = v67;
							break 'b18;
						} else {
							v94 = v63;
							break 'b18;
						}
					}
					if v28 {
						v96 = v61.wrapping_add(1u32);
						if v28 {
							if ((v96 < v12)) {
								(v61, v62, v63) = (v96, v73, v94);
								continue 'l14;
							} else {
								(v76, v77) = (v73, v94);
								break 'b15;
							}
						} else {
							(v76, v77) = (v73, v94);
							break 'b15;
						}
					} else {
						(v76, v77) = (v73, v94);
						break 'b15;
					}
				}
			} else {
				(v76, v77) = (splat(0u32 as u32), 0u32);
				break 'b15;
			}
		}
		v79 = fla((cx.fp as u64).wrapping_add(2816), 8);
		v81 = cgt_r(v76, v38);
		v82 = bic_r(v1, v81);
		{ let i = words2(iota(0)); stj_u32(v1, bsl_r(v82, v38, v76), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v85 = fla((cx.fp as u64).wrapping_add(2820), 8);
		{ let i = words2(iota(0)); stj_u32(v1, splat(v77 as u32), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v87 = fla((cx.fp as u64).wrapping_add(3584), 8);
		cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v1, 8);
		return ;
	}
}

/// `consolidate_ranges_items`'s chunk of every lane.
pub(super) unsafe fn id63580a4cf2486d2(cx: Cx) {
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
	i0b51e68381eb92a3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `member_kill`, called.
pub(super) unsafe fn id64e04f2e31d6926(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v98: R<4>;
	let mut v102: R<4>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v130: bool;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v132: R<2>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	'b5: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v18 = (l64(a0)[first(&v3) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v30 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v3), R([vdupq_n_u32(0); 2]));
				v32 = ceq_r(v30, R([vdupq_n_u32(0); 2]));
				v33 = and_r(v3, v32);
				v34 = any(&v33);
				if v34 {
					v40 = add64(a1, splat64(16u64 as u64));
					v41 = lda_u64(v40, v33);
					v42 = lda_u64(v40, v33);
					v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v33);
					v46 = i49729403a07e9f07(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v33, v41, 0u32, add_r(v44, a2), splat(1u32 as u32), 0u64);
					v48 = lo::<2, 4>(v46);
					(v51, v52) = (v33, v48);
					break 'b6;
				} else {
					(v51, v52) = (v7, splat(v10 as u32));
					break 'b6;
				}
			}
			v53 = bic_r(v3, v51);
			v54 = any(&v53);
			if v54 {
				'b11: {
					v56 = lda_u64(a1, v53);
					v57 = i4aaca7a011ea7b06(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v53, v56, a2);
					v58 = ceq_r(v57, R([vdupq_n_u32(0); 2]));
					v59 = v58;
					v60 = bic_r(v53, v59);
					v61 = any(&v60);
					if v61 {
						v64 = lda_u64(a1, v60);
						v65 = ic8c40edbe40d4550(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v60, v64, a2);
						v67 = bsl_r(v60, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v65.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v58);
						v70 = v67;
						break 'b11;
					} else {
						v70 = v58;
						break 'b11;
					}
				}
				v71 = v70;
				v72 = and_r(v53, v71);
				v73 = bsl_r(v72, splat(4294967295u32 as u32), v52);
				v74 = orr_r(v51, v72);
				v75 = bic_r(v53, v74);
				v76 = any(&v75);
				if v76 {
					'b16: {
						v78 = fla((cx.fp as u64).wrapping_add(8448), 368);
						v80 = lda_u32(add64(a1, splat64(52u64 as u64)), v75);
						v81 = lda_u64(a1, v75);
						v82 = add64(a1, splat64(56u64 as u64));
						v83 = lda_u32(v82, v75);
						v84 = fla((cx.fp as u64).wrapping_add(20224), 368);
						v85 = (l64(a0)[first(&v75) & 7] as u64);
						v87 = eq64(a0, splat64(v85 as u64));
						v88 = bic_r(v75, v87);
						v89 = (l64(v81)[first(&v75) & 7] as u64);
						v91 = eq64(v81, splat64(v89 as u64));
						v92 = bic_r(v75, v91);
						v93 = orr_r(v88, v92);
						v94 = any(&v93);
						if v94 {
							ia8590d7c0a1e172c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v75, a0, v80, v81, a2, v83);
							v98 = fla((cx.fp as u64).wrapping_add(52224), 368);
							cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(52224), &v75, 368);
							break 'b16;
						} else {
							i3516161500ae1ebe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v75, v85, v80, v89, a2, v83);
							v102 = fla((cx.fp as u64).wrapping_add(52224), 368);
							cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(52224), &v75, 368);
							break 'b16;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(20224), &v75, 368);
					v106 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v75, v78);
					(v108, v109, v110, v111) = (v75, v106, v74, v73);
					'l17: loop {
						'b22: {
							v112 = any(&v108);
							if v112 {
								v120 = cne_r(v109, splat(4294967295u32 as u32));
								v121 = and_r(v108, v120);
								v122 = any(&v121);
								if v122 {
									(v127, v128, v129) = (v121, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
									'l23: loop {
										'b28: {
											v130 = any(&v127);
											if v130 {
												v141 = lda_u32(v82, v127);
												v144 = and_r(clt_r(v128, v141), v129);
												v145 = and_r(v127, v144);
												v146 = any(&v145);
												if v146 {
													v150 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v145, add64(v78, splat64(184u64 as u64)), v109, v128);
													v151 = lda_u64(a1, v145);
													v152 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v145, v151, a2, v128);
													v154 = bsl_r(v145, eq64(v150, v152), v129);
													v155 = bic_r(v145, v110);
													v156 = any(&v155);
													if v156 {
														v160 = bsl_r(v155, add_r(v128, splat(1u32 as u32)), v128);
														(v127, v128, v129) = (v155, v160, v154);
														continue 'l23;
													} else {
														v132 = v154;
														break 'b28;
													}
												} else {
													v132 = v129;
													break 'b28;
												}
											} else {
												v132 = v129;
												break 'b28;
											}
										}
										v133 = bic_r(v121, v110);
										v134 = v132;
										v135 = and_r(v133, v134);
										v136 = bsl_r(v135, v109, v111);
										v137 = orr_r(v110, v135);
										v138 = bic_r(v121, v137);
										v139 = any(&v138);
										if v139 {
											v163 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v138, v78);
											v164 = bsl_r(v138, v163, v109);
											(v108, v109, v110, v111) = (v138, v164, v137, v136);
											continue 'l17;
										} else {
											(v114, v115) = (v137, v136);
											break 'b22;
										}
									}
								} else {
									(v114, v115) = (v110, v111);
									break 'b22;
								}
							} else {
								(v114, v115) = (v110, v111);
								break 'b22;
							}
						}
						v116 = bic_r(v75, v114);
						v117 = bsl_r(v116, splat(4294967295u32 as u32), v115);
						v38 = v117;
						break 'b5;
					}
				} else {
					v38 = v73;
					break 'b5;
				}
			} else {
				v38 = v52;
				break 'b5;
			}
		} else {
			v36 = i8e8b774ae00a81ea(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, v22, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `blob_find`, called.
pub(super) unsafe fn id6549c19db7e41a8(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v17: bool;
	let mut v18: R<4>;
	let mut v20: i64;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v36: R<2>;
	let mut v50: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v52: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v96: u64;
	let mut v97: R<2>;
	let mut v100: R<4>;
	let mut v103: u64;
	let mut v104: R<2>;
	let mut v107: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v17 = false;
	v18 = fla((cx.fp as u64).wrapping_add(6400), 368);
	v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
	v21 = fla((cx.fp as u64).wrapping_add(18176), 368);
	i9c41be5a23e72066(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, a0, a1, 0u32, v20);
	v23 = fla((cx.fp as u64).wrapping_add(61440), 368);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(61440), &v3, 368);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v3, 368);
	v26 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, v18);
	(v28, v29, v30, v31) = (v3, v26, v10, splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = cne_r(v29, splat(4294967295u32 as u32));
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					(v47, v48, v49) = (v41, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }));
					'l7: loop {
						'b12: {
							v50 = any(&v47);
							if v50 {
								v63 = and_r(clt_r(v48, splat(4u32 as u32)), v49);
								v64 = and_r(v47, v63);
								v65 = any(&v64);
								if v65 {
									v68 = ibed0439fe1ddd212(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, a1, v29);
									v69 = fla((cx.fp as u64).wrapping_add(37632), 80);
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, v68);
									v71 = fla((cx.fp as u64).wrapping_add(49664), 80);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v64, 80);
									v73 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, v69, v29, v48);
									v77 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v64, v48), 8);
									v79 = bsl_r(v64, eq64(v73, v77), v49);
									v80 = bic_r(v64, v30);
									v81 = any(&v80);
									if v81 {
										v85 = bsl_r(v80, add_r(v48, splat(1u32 as u32)), v48);
										(v47, v48, v49) = (v80, v85, v79);
										continue 'l7;
									} else {
										v52 = v79;
										break 'b12;
									}
								} else {
									v52 = v49;
									break 'b12;
								}
							} else {
								v52 = v49;
								break 'b12;
							}
						}
						'b17: {
							v53 = bic_r(v41, v30);
							v55 = ceq_r(v52, R([vdupq_n_u32(0); 2]));
							v56 = and_r(v53, v55);
							v57 = bic_r(v53, v56);
							v58 = bic_r(v57, v30);
							v59 = any(&v58);
							if v59 {
								v88 = ibed0439fe1ddd212(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, a1, v29);
								v89 = fla((cx.fp as u64).wrapping_add(37632), 80);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, v88);
								v91 = fla((cx.fp as u64).wrapping_add(49664), 80);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v58, 80);
								v93 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, v89, v29, splat(4u32 as u32));
								(((a3 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v93)))[last(&v58)] as u32));
								v96 = a3.wrapping_add(4u64);
								v97 = ibed0439fe1ddd212(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, a1, v29);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, v97);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v58, 80);
								v100 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, v89, v29, splat(5u32 as u32));
								(((v96 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v100)))[last(&v58)] as u32));
								v103 = a3.wrapping_add(8u64);
								v104 = ibed0439fe1ddd212(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, a1, v29);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, v104);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v58, 80);
								v107 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, v89, v29, splat(6u32 as u32));
								(((v103 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v107)))[last(&v58)] as u32));
								v110 = bsl_r(v58, splat(if true { u32::MAX } else { 0 }), v31);
								v111 = orr_r(v30, v58);
								(v114, v115) = (v111, v110);
								break 'b17;
							} else {
								(v114, v115) = (v30, v31);
								break 'b17;
							}
						}
						v116 = bic_r(v41, v114);
						v117 = any(&v116);
						if v117 {
							v119 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v116, v18);
							v120 = bsl_r(v116, v119, v29);
							(v28, v29, v30, v31) = (v116, v120, v114, v115);
							continue 'l1;
						} else {
							(v34, v35) = (v114, v115);
							break 'b6;
						}
					}
				} else {
					(v34, v35) = (v30, v31);
					break 'b6;
				}
			} else {
				(v34, v35) = (v30, v31);
				break 'b6;
			}
		}
		v36 = bic_r(v3, v34);
		return bsl_r(v36, splat(if false { u32::MAX } else { 0 }), v35);
	}
}

/// `change_rows_change_inner`, called.
pub(super) unsafe fn id6a704313d6ec99f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v118: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v122 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v122);
			v125 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v125);
			i0056016e4375372c(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v69, false, v123, v126, 0u64, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `phase_enckeys`, called.
pub(super) unsafe fn id6d77e2e659b6241(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v3: R<2>;
	let mut v14: i64;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<4>;
	let mut v45: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: i64;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v78: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: R<4>;
	let mut v98: u64;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<4>;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v203: R<4>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v129: R<4>;
	let mut v134: R<4>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v160: R<4>;
	let mut v212: R<2>;
	'b3: {
		v3 = k;
		v14 = 0i64;
		v22 = add64(a0, splat64(340u64 as u64));
		v23 = lda_u32(v22, v3);
		v24 = bsl_r(v3, { let w0 = words2(a1); let w1 = words2(v23); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v25 = lda_u32(v22, v3);
		v27 = and_r(bsl_r(v3, { let w0 = words2(a1); let w1 = words2(v25); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(1));
		v28 = lda_u32(v22, v3);
		v30 = R(core::array::from_fn(|r| vshlq_u32(bsl_r(v3, { let w0 = words2(a1); let w1 = words2(v28); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])).0[r], vdupq_n_s32(-1))));
		v31 = fla((cx.fp as u64).wrapping_add(12544), 32);
		v32 = add64(a0, splat64(248u64 as u64));
		v33 = fla((cx.fp as u64).wrapping_add(13568), 32);
		v34 = (l64(v32)[first(&v3) & 7] as u64);
		v36 = eq64(v32, splat64(v34 as u64));
		v37 = bic_r(v3, v36);
		v38 = any(&v37);
		if v38 {
			i27c835b3d50b7b0e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v3, v32, v30, v27);
			v41 = fla((cx.fp as u64).wrapping_add(27136), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(27136), &v3, 32);
			break 'b3;
		} else {
			ifd3d0e3a3f967393(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v3, v34, v30, v27);
			v45 = fla((cx.fp as u64).wrapping_add(27136), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(27136), &v3, 32);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13568), &v3, 32);
	v49 = mul_r(v24, splat(128u32 as u32));
	v50 = fla((cx.fp as u64).wrapping_add(12564), 32);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
	v52 = add_r(v49, splat(128u32 as u32));
	v54 = clt_r(v51, v52);
	v55 = bic_r(v3, v54);
	v56 = bsl_r(v55, v52, v51);
	v58 = cge_r(v49, v56);
	v59 = and_r(v3, v58);
	v60 = bic_r(v3, v59);
	v61 = any(&v60);
	if v61 {
		'b8: {
			v63 = ic8b1138b2e8f039c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v60, a0, v31, splat(0u32 as u32));
			v64 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
			v66 = ic8b1138b2e8f039c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v60, a0, v31, sub_r(v64, splat(1u32 as u32)));
			v67 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
			v68 = i2b87ff4839c94f00(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v60, v63, v66, v67);
			v69 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v71 = cgt_r(v49, splat(0u32 as u32));
			v72 = and_r(v60, v71);
			v73 = bic_r(v60, v71);
			v74 = any(&v72);
			if v74 {
				v78 = ic8b1138b2e8f039c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v72, a0, v31, sub_r(v49, splat(1u32 as u32)));
				v81 = v78;
				break 'b8;
			} else {
				v81 = splat64(v14 as u64);
				break 'b8;
			}
		}
		v82 = bsl_w(v73, splat64((0i64 as i64) as u64), v81);
		v83 = fla((cx.fp as u64).wrapping_add(16384), 16);
		v84 = (cx.fp as u64).wrapping_add(22016);
		(((v84 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v87 = (cx.fp as u64).wrapping_add(22024);
		(((v87 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v89 = (cx.fp as u64).wrapping_add(22528);
		core::ptr::copy((v84 as u64) as *const u8, (v89 as u64) as *mut u8, 16);
		v91 = (cx.fp as u64).wrapping_add(16896);
		core::ptr::copy((v89 as u64) as *const u8, (v91 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(16384), iota(0), 16), [(v91 as u64); 8], &v60, 16);
		v94 = fla((cx.fp as u64).wrapping_add(17408), 16);
		(((v84 as u64)) as *mut u64).write_unaligned(0u64);
		(((v87 as u64)) as *mut i64).write_unaligned(v69);
		core::ptr::copy((v84 as u64) as *const u8, (v89 as u64) as *mut u8, 16);
		v98 = (cx.fp as u64).wrapping_add(17920);
		core::ptr::copy((v89 as u64) as *const u8, (v98 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 16), [(v98 as u64); 8], &v60, 16);
		(v102, v103, v104, v105, v106, v107) = (v60, v49, splat64((9223372036854775807i64 as i64) as u64), splat64(v69 as u64), v82, splat(0u32 as u32));
		'l9: loop {
			'b14: {
				v108 = any(&v102);
				if v108 {
					v167 = clt_r(v103, v56);
					v168 = and_r(v102, v167);
					v169 = any(&v168);
					if v169 {
						v172 = ic8b1138b2e8f039c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v168, a0, v31, v103);
						v174 = lt64s(v172, v104);
						v175 = bic_r(v168, v174);
						v177 = bsl_w(v168, bsl_w(v175, v104, v172), v104);
						v179 = lt64s(v105, v172);
						v180 = bic_r(v168, v179);
						v182 = bsl_w(v168, bsl_w(v180, v105, v172), v105);
						v183 = ceq_r(v103, splat(0u32 as u32));
						v186 = orr_r(v183, ne64(v172, v106));
						v187 = bic_r(v168, v186);
						v190 = bsl_r(v168, add_r(v107, bsl_r(v187, splat(0u32 as u32), splat(1u32 as u32))), v107);
						v191 = bsl_w(v168, v172, v106);
						v192 = fla((cx.fp as u64).wrapping_add(19200), 16);
						v193 = fla((cx.fp as u64).wrapping_add(19712), 16);
						i4668f40c8816aaa1(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v168, v172, v63, v103, v68);
						v195 = fla((cx.fp as u64).wrapping_add(26624), 16);
						cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(26624), &v168, 16);
						cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(19712), &v168, 16);
						v198 = fla((cx.fp as u64).wrapping_add(20224), 16);
						i209a5ef63f1fec6b(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v168, v83, v192);
						v200 = fla((cx.fp as u64).wrapping_add(23552), 16);
						cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(23552), &v168, 16);
						cpyb((cx.fp as u64).wrapping_add(16384), (cx.fp as u64).wrapping_add(20224), &v168, 16);
						v203 = fla((cx.fp as u64).wrapping_add(20736), 16);
						ib7aa8e6ee3102187(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v168, v94, v192);
						cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(23552), &v168, 16);
						cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(20736), &v168, 16);
						v207 = bic_r(v168, v59);
						v208 = any(&v207);
						if v208 {
							v212 = bsl_r(v207, add_r(v103, splat(1u32 as u32)), v103);
							(v102, v103, v104, v105, v106, v107) = (v207, v212, v177, v182, v191, v190);
							continue 'l9;
						} else {
							(v110, v111, v112) = (v177, v182, v190);
							break 'b14;
						}
					} else {
						(v110, v111, v112) = (v104, v105, v107);
						break 'b14;
					}
				} else {
					(v110, v111, v112) = (v104, v105, v107);
					break 'b14;
				}
			}
			v113 = fla((cx.fp as u64).wrapping_add(22016), 104);
			cpy(at((cx.fp as u64).wrapping_add(22016), iota(0), 104), l64(v32), &v60, 104);
			v115 = fla((cx.fp as u64).wrapping_add(22060), 104);
			v116 = ld_u32(((cx.fp as u64).wrapping_add(22060)) as *const u8, iota(0), 104);
			v118 = add_r(mul_r(splat(2u32 as u32), v30), v27);
			v119 = fla((cx.fp as u64).wrapping_add(22108), 104);
			v120 = ld_u32(((cx.fp as u64).wrapping_add(22108)) as *const u8, iota(0), 104);
			v124 = add_r(v116, mul_r(add_r(mul_r(v118, v120), v24), splat(64u32 as u32)));
			v125 = lda_u64(v32, v60);
			sta_u64(add64(v125, cat_w(v124, R([vdupq_n_u32(0); 2]))), v60, v110);
			v129 = lda_u64(v32, v60);
			sta_u64(add64(v129, cat_w(add_r(v124, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v60, v111);
			v134 = lda_u64(v32, v60);
			v137 = add64(v134, cat_w(add_r(v124, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
			v138 = ld_u64(((cx.fp as u64).wrapping_add(16384)) as *const u8, iota(0), 16);
			sta_u64(v137, v60, v138);
			v140 = lda_u64(v32, v60);
			v143 = add64(v140, cat_w(add_r(v124, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
			v144 = fla((cx.fp as u64).wrapping_add(16392), 16);
			v145 = ld_u64(((cx.fp as u64).wrapping_add(16392)) as *const u8, iota(0), 16);
			sta_u64(v143, v60, v145);
			v147 = lda_u64(v32, v60);
			v150 = add64(v147, cat_w(add_r(v124, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
			v151 = ld_u64(((cx.fp as u64).wrapping_add(17408)) as *const u8, iota(0), 16);
			sta_u64(v150, v60, v151);
			v153 = lda_u64(v32, v60);
			v156 = add64(v153, cat_w(add_r(v124, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
			v157 = fla((cx.fp as u64).wrapping_add(17416), 16);
			v158 = ld_u64(((cx.fp as u64).wrapping_add(17416)) as *const u8, iota(0), 16);
			sta_u64(v156, v60, v158);
			v160 = lda_u64(v32, v60);
			sta_u32(add64(v160, cat_w(add_r(v124, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v60, v112);
			return ;
		}
	} else {
		return ;
	}
}

