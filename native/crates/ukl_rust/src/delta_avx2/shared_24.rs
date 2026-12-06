//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_cell`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c750f538eb64663(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v91: R<1>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: i64;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v203: R<1>;
	let mut v212: R<1>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: i64;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v255: R<2>;
	let mut v256: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v265: R<2>;
	let mut v270: R<1>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v288: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v306: R<2>;
	let mut v313: R<1>;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v302: R<1>;
	let mut v304: R<2>;
	'b5: {
		v2 = k;
		v32 = (l64(a0)[first(&v2) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = (l64(a1)[first(&v2) & 7] as u64);
		v38 = eq64(a1, splat64(v36 as u64));
		v39 = bic_r(v2, v38);
		v40 = orr_r(v35, v39);
		v41 = any(&v40);
		if v41 {
			v44 = ceq_r(a5, splat(0u32 as u32));
			v45 = and_r(v2, v44);
			v46 = bic_r(v2, v45);
			v47 = any(&v46);
			if v47 {
				v54 = ceq_r(a3, splat(6u32 as u32));
				v55 = and_r(v46, v54);
				v56 = add64(a1, splat64(16u64 as u64));
				v57 = lda_u64(v56, v55);
				v58 = ceq_r(a5, splat(1u32 as u32));
				v59 = v58;
				v60 = bic_r(v55, v59);
				v64 = lda_u32(add64(v57, cat_w(bsl_r(v60, splat(324u32 as u32), splat(320u32 as u32)), R([vdupq_n_u32(0); 1]))), v55);
				v66 = bsl_w(v55, cat_w(v64, R([vdupq_n_u32(0); 1])), a2);
				v67 = orr_r(v45, v55);
				v68 = bic_r(v46, v67);
				v69 = any(&v68);
				if v69 {
					'b10: {
						v72 = cle_r(a3, splat(1u32 as u32));
						v73 = ceq_r(a5, splat(2u32 as u32));
						v75 = and_r(v72, v73);
						v76 = and_r(v68, v75);
						v77 = any(&v76);
						if v77 {
							v81 = lda_u64(add64(a1, splat64(24u64 as u64)), v76);
							v82 = add64(a1, splat64(8u64 as u64));
							v83 = lda_u64(v82, v76);
							v84 = add64(a1, splat64(40u64 as u64));
							v85 = lda_u64(v82, v76);
							v86 = i554e395daa357e00(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v76, v83, v84, v85, a4);
							v91 = lda_u32(add64(v81, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v86)), R([vdupq_n_u32(0); 1]))), v76);
							v97 = lda_u32(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v91, splat(65535u32 as u32)))), R([vdupq_n_u32(0); 1]))), v76);
							v99 = bsl_w(v76, cat_w(v97, R([vdupq_n_u32(0); 1])), v66);
							v100 = orr_r(v67, v76);
							(v103, v104) = (v100, v99);
							break 'b10;
						} else {
							(v103, v104) = (v67, v66);
							break 'b10;
						}
					}
					v105 = bic_r(v68, v103);
					v106 = any(&v105);
					if v106 {
						'b15: {
							v108 = ceq_r(a3, splat(0u32 as u32));
							v109 = ceq_r(a5, splat(3u32 as u32));
							v111 = and_r(v108, v109);
							v112 = and_r(v105, v111);
							v113 = any(&v112);
							if v113 {
								v116 = add64(a1, splat64(8u64 as u64));
								v117 = lda_u64(v116, v112);
								v118 = add64(a1, splat64(40u64 as u64));
								v119 = lda_u64(v116, v112);
								v120 = ifdf0b07222d4e31a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v112, v117, v118, v119, a4);
								v122 = bsl_w(v112, cat_w(v120, R([vdupq_n_u32(0); 1])), v104);
								v123 = orr_r(v103, v112);
								(v126, v127) = (v123, v122);
								break 'b15;
							} else {
								(v126, v127) = (v103, v104);
								break 'b15;
							}
						}
						v128 = bic_r(v105, v126);
						v129 = any(&v128);
						if v129 {
							'b20: {
								v133 = and_r(v108, ceq_r(a5, splat(4u32 as u32)));
								v134 = and_r(v128, v133);
								v135 = any(&v134);
								if v135 {
									v138 = add64(a1, splat64(8u64 as u64));
									v139 = lda_u64(v138, v134);
									v140 = add64(a1, splat64(40u64 as u64));
									v141 = lda_u64(v138, v134);
									v142 = i376c2797be5913fb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v134, v139, v140, v141, a4);
									v144 = bsl_w(v134, cat_w(v142, R([vdupq_n_u32(0); 1])), v127);
									v145 = orr_r(v126, v134);
									(v148, v149) = (v145, v144);
									break 'b20;
								} else {
									(v148, v149) = (v126, v127);
									break 'b20;
								}
							}
							v150 = bic_r(v128, v148);
							v151 = any(&v150);
							if v151 {
								'b25: {
									v153 = ceq_r(a3, splat(2u32 as u32));
									v154 = ceq_r(a3, splat(3u32 as u32));
									v157 = and_r(orr_r(v153, v154), v58);
									v158 = and_r(v150, v157);
									v159 = any(&v158);
									if v159 {
										v162 = add64(a1, splat64(8u64 as u64));
										v163 = lda_u64(v162, v158);
										v164 = add64(a1, splat64(40u64 as u64));
										v165 = lda_u64(v162, v158);
										v166 = iada155d3822f1a93(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v158, v163, v164, v165, a4);
										v168 = ceq_r(v166, splat(4294967295u32 as u32));
										v169 = bic_r(v158, v168);
										v170 = bsl_r(v169, v166, splat(4294967295u32 as u32));
										v172 = ceq_r(v170, splat(4294967295u32 as u32));
										v173 = bic_r(v158, v172);
										v174 = ((-1i64 as i32) as i64);
										v177 = bsl_w(v158, bsl_w(v173, cat_w(v170, R([vdupq_n_u32(0); 1])), splat64(v174 as u64)), v149);
										v178 = orr_r(v148, v158);
										(v181, v182) = (v178, v177);
										break 'b25;
									} else {
										(v181, v182) = (v148, v149);
										break 'b25;
									}
								}
								v183 = bic_r(v150, v181);
								v184 = any(&v183);
								if v184 {
									'b30: {
										v187 = and_r(v153, v73);
										v188 = and_r(v183, v187);
										v189 = any(&v188);
										if v189 {
											v193 = lda_u64(add64(a1, splat64(24u64 as u64)), v188);
											v194 = add64(a1, splat64(8u64 as u64));
											v195 = lda_u64(v194, v188);
											v196 = add64(a1, splat64(40u64 as u64));
											v197 = lda_u64(v194, v188);
											v198 = i554e395daa357e00(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v188, v195, v196, v197, a4);
											v203 = lda_u32(add64(v193, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v198)), R([vdupq_n_u32(0); 1]))), v188);
											v212 = lda_u32(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v203, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))))), R([vdupq_n_u32(0); 1]))), v188);
											v214 = bsl_w(v188, cat_w(v212, R([vdupq_n_u32(0); 1])), v182);
											v215 = orr_r(v181, v188);
											(v218, v219) = (v215, v214);
											break 'b30;
										} else {
											(v218, v219) = (v181, v182);
											break 'b30;
										}
									}
									v220 = bic_r(v183, v218);
									v221 = any(&v220);
									if v221 {
										'b37: {
											v224 = and_r(v154, v109);
											v225 = and_r(v220, v224);
											v226 = any(&v225);
											if v226 {
												'b38: {
													v229 = add64(a1, splat64(8u64 as u64));
													v230 = lda_u64(v229, v225);
													v231 = add64(a1, splat64(40u64 as u64));
													v232 = lda_u64(v229, v225);
													v233 = iada155d3822f1a93(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v225, v230, v231, v232, a4);
													v235 = ceq_r(v233, splat(4294967295u32 as u32));
													v236 = bic_r(v225, v235);
													v237 = bsl_r(v236, v233, splat(4294967295u32 as u32));
													v239 = ceq_r(v237, splat(4294967295u32 as u32));
													v240 = bic_r(v225, v239);
													v241 = ((-1i64 as i32) as i64);
													v242 = any(&v240);
													if v242 {
														v250 = i4b034d7dde47fd12(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v240, a1, v237, a4);
														v251 = bsl_w(v240, v250, splat64(v241 as u64));
														v254 = v251;
														break 'b38;
													} else {
														v254 = splat64(v241 as u64);
														break 'b38;
													}
												}
												v255 = bsl_w(v225, v254, v219);
												v256 = orr_r(v218, v225);
												(v245, v246) = (v256, v255);
												break 'b37;
											} else {
												(v245, v246) = (v218, v219);
												break 'b37;
											}
										}
										v247 = bic_r(v220, v245);
										v248 = any(&v247);
										if v248 {
											'b43: {
												v260 = and_r(ceq_r(a3, splat(4u32 as u32)), v73);
												v261 = and_r(v247, v260);
												v262 = any(&v261);
												if v262 {
													v265 = lda_u64(v56, v261);
													v270 = lda_u32(add64(v265, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v261);
													v272 = bsl_w(v261, cat_w(v270, R([vdupq_n_u32(0); 1])), v246);
													v273 = orr_r(v245, v261);
													(v276, v277) = (v273, v272);
													break 'b43;
												} else {
													(v276, v277) = (v245, v246);
													break 'b43;
												}
											}
											v278 = bic_r(v247, v276);
											v279 = any(&v278);
											if v279 {
												'b50: {
													v283 = and_r(ceq_r(a3, splat(5u32 as u32)), v73);
													v284 = and_r(v278, v283);
													v285 = any(&v284);
													if v285 {
														v288 = fla((cx.fp as u64).wrapping_add(1536), 8);
														{ let i = words1(iota(0)); stj_u64(v284, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v290 = i7adebde0e22ec7a2(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v284, a1, a4, v288);
														v291 = v290;
														v292 = and_r(v284, v291);
														v293 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
														v294 = bsl_w(v292, v293, v277);
														v295 = orr_r(v276, v292);
														v296 = bic_r(v284, v295);
														v297 = any(&v296);
														if v297 {
															v306 = lda_u64(v56, v296);
															v313 = lda_u32(add64(v306, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v296);
															v315 = bsl_w(v296, cat_w(v313, R([vdupq_n_u32(0); 1])), v294);
															v316 = orr_r(v295, v296);
															(v300, v301) = (v316, v315);
															break 'b50;
														} else {
															(v300, v301) = (v295, v294);
															break 'b50;
														}
													} else {
														(v300, v301) = (v276, v277);
														break 'b50;
													}
												}
												v302 = bic_r(v278, v300);
												v304 = bsl_w(v302, cat_w(a4, R([vdupq_n_u32(0); 1])), v301);
												v51 = v304;
												break 'b5;
											} else {
												v51 = v277;
												break 'b5;
											}
										} else {
											v51 = v246;
											break 'b5;
										}
									} else {
										v51 = v219;
										break 'b5;
									}
								} else {
									v51 = v182;
									break 'b5;
								}
							} else {
								v51 = v149;
								break 'b5;
							}
						} else {
							v51 = v127;
							break 'b5;
						}
					} else {
						v51 = v104;
						break 'b5;
					}
				} else {
					v51 = v66;
					break 'b5;
				}
			} else {
				v51 = a2;
				break 'b5;
			}
		} else {
			v49 = ifa5ad1dce35087ec(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v32, v36, a2, a3, a4, a5);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `consolidate_rowsout`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c8e74df8fb17c87(cx: Cx) {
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
	i9c7f129396eb7cbd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c93c0f708fbe780(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v15: i64;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, v14);
				v17 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, ((v15 as u64)));
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `killed_above`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c9e1e081a5d2299(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: i32;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v24: R<1>;
	let mut v30: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: u32;
	'b4: {
		v2 = k;
		v10 = 0i32;
		v14 = add64(a0, mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
		v15 = i766f743a5479fe5f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v14, a3);
		v17 = ceq_r(v15, R([vdupq_n_u32(0); 1]));
		v18 = and_r(v2, v17);
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			(v26, v27, v28, v29) = (v19, 0u32, splat(if true { u32::MAX } else { 0 }), v18);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v38 = clt_r(splat(v27 as u32), a1);
						v39 = and_r(v26, v38);
						v40 = any(&v39);
						if v40 {
							'b12: {
								v45 = add64(a0, splat64((((v27 as u64)).wrapping_mul(80u64)) as u64));
								v46 = fla((cx.fp as u64).wrapping_add(2048), 80);
								cpy(at((cx.fp as u64).wrapping_add(2048), iota(0), 80), l64(v45), &v39, 80);
								v48 = fla((cx.fp as u64).wrapping_add(4608), 80);
								cpy(at((cx.fp as u64).wrapping_add(4608), iota(0), 80), l64(v14), &v39, 80);
								v50 = fla((cx.fp as u64).wrapping_add(2112), 80);
								v51 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(2112)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v52 = v51;
								v53 = and_r(v39, v52);
								v54 = bic_r(v39, v52);
								v55 = any(&v53);
								if v55 {
									v58 = i4c2e69a4efd0921b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v53, v46, v48, a3);
									v60 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v58.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v63 = v60;
									break 'b12;
								} else {
									v63 = splat(v10 as u32);
									break 'b12;
								}
							}
							'b15: {
								v64 = any(&v54);
								if v64 {
									v66 = i1016ad30f1d8c140(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v54, v46, a2, a3);
									v68 = bsl_r(v54, and_r(v66, splat(1)), v63);
									v71 = v68;
									break 'b15;
								} else {
									v71 = v63;
									break 'b15;
								}
							}
							v73 = cne_r(v71, R([vdupq_n_u32(0); 1]));
							v74 = and_r(v39, v73);
							v75 = bsl_r(v74, splat(if true { u32::MAX } else { 0 }), v28);
							v76 = orr_r(v29, v74);
							v77 = bic_r(v39, v76);
							v78 = any(&v77);
							if v78 {
								v80 = v27.wrapping_add(1u32);
								(v26, v27, v28, v29) = (v77, v80, v75, v76);
								continue 'l3;
							} else {
								(v32, v33) = (v76, v75);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v19, v32);
				v35 = bsl_r(v34, splat(if false { u32::MAX } else { 0 }), v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v24 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v24;
}

/// `wave_gate_lowest_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cd88c7fb8b1f75a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: bool;
	let mut v20: u32;
	let mut v21: bool;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: bool;
	let mut v32: u32;
	let mut v33: bool;
	let mut v37: bool;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v13);
		v16 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v17 = (v16 != 0u32);
		if v17 {
			v20 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v21 = (v20 == 0u32);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v17;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v27 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 == 1u32);
			v31 = v28;
			break 'b6;
		} else {
			v31 = v24;
			break 'b6;
		}
	}
	'b9: {
		v32 = (((a2 as u64)) as *const u32).read_unaligned();
		v33 = (v32 == 4u32);
		if v33 {
			v37 = v31;
			break 'b9;
		} else {
			v37 = v33;
			break 'b9;
		}
	}
	'b12: {
		if v37 {
			v40 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v43 = v40;
			break 'b12;
		} else {
			v43 = 0u32;
			break 'b12;
		}
	}
	return v43;
}

/// `probe_built`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cdaee5be76837af(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v32: R<2>;
	let mut v40: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v42: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v92: R<1>;
	'b3: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v15 = 0u32;
		sta_u64(a4, v2, splat64(0u64 as u64));
		v18 = ceq_r(a3, splat(0u32 as u32));
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i56dbc83efde5f186(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v19, a0, a1, a2, a3);
			(v25, v26) = (v19, v22);
			break 'b3;
		} else {
			(v25, v26) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b7: {
		v27 = bic_r(v2, v25);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36, v37, v38, v39) = (v27, a1, splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat64(0u64 as u64));
			'l6: loop {
				'b12: {
					v40 = any(&v34);
					if v40 {
						v45 = cne_r(v35, splat(4294967295u32 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							'b15: {
								v50 = fla((cx.fp as u64).wrapping_add(7168), 80);
								v51 = fla((cx.fp as u64).wrapping_add(9728), 80);
								v52 = (l64(a0)[first(&v46) & 7] as u64);
								v54 = eq64(a0, splat64(v52 as u64));
								v55 = bic_r(v46, v54);
								v56 = any(&v55);
								if v56 {
									i31e8d7fd28576223(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v46, a0, v35);
									v60 = fla((cx.fp as u64).wrapping_add(21504), 80);
									cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								} else {
									i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v46, v52, v35);
									v64 = fla((cx.fp as u64).wrapping_add(21504), 80);
									cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								}
							}
							'b18: {
								cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(9728), &v46, 80);
								v69 = ld_u32(((cx.fp as u64).wrapping_add(9728).wrapping_add(44u64)) as *const u8, iota(0), 80);
								v71 = ld_u32(((cx.fp as u64).wrapping_add(9728).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v73 = ld_u32(((cx.fp as u64).wrapping_add(9728).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v74 = bsl_r(v46, v69, v36);
								v75 = bsl_r(v46, v71, v37);
								v76 = bsl_r(v46, v73, v38);
								v78 = bsl_w(v46, add64(v39, splat64(1u64 as u64)), v39);
								v79 = ia6e26f4e89084ff2(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v46, v50, a2, a3);
								v81 = ceq_r(v79, R([vdupq_n_u32(0); 1]));
								v82 = and_r(v46, v81);
								v83 = any(&v82);
								if v83 {
									v86 = cat_w(sub_r(v75, v74), R([vdupq_n_u32(0); 1]));
									v87 = lda_u64(a4, v82);
									sta_u64(a4, v82, add64(v87, v86));
									break 'b18;
								} else {
									break 'b18;
								}
							}
							v92 = bic_r(v46, v25);
							(v34, v35, v36, v37, v38, v39) = (v92, v76, v74, v75, v76, v78);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v42 = bsl_w(v27, v39, v26);
				v32 = v42;
				break 'b7;
			}
		} else {
			v32 = v26;
			break 'b7;
		}
	}
	return v32;
}

/// `wv_xval`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d2bb6507d228133(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v10 = add64(a0, splat64(176u64 as u64));
		v11 = lda_u64(v10, v1);
		v14 = lda_u32(add64(v11, cat_w(a1, R([vdupq_n_u32(0); 1]))), v1);
		v16 = ceq_r(v14, splat(2u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v16);
		v19 = any(&v17);
		if v19 {
			v21 = lda_u64(v10, v17);
			v25 = lda_u32(add64(v21, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v17);
			v26 = iccb8c3cf2e991ee2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v17, a0, v25);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v7 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v18);
		if v30 {
			v32 = lda_u64(v10, v18);
			v36 = lda_u32(add64(v32, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v18);
			v37 = cat_w(v36, R([vdupq_n_u32(0); 1]));
			v41 = lda_u32(add64(v32, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v18);
			v46 = bsl_w(v18, orr_r(v37, shl64(cat_w(v41, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v29);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v29;
			break 'b6;
		}
	}
	return v49;
}

/// `house_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d3cb343565db6ad(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v117: R<1>;
	let mut v122: u32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: u32;
	let mut v130: bool;
	let mut v133: R<1>;
	let mut v145: R<1>;
	let mut v141: u32;
	let mut v143: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v146: R<1>;
	let mut v149: u32;
	let mut v150: u64;
	let mut v154: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v193: u32;
	let mut v194: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v249: u32;
	let mut v250: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v281: u32;
	let mut v282: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v291: u32;
	let mut v292: u64;
	let mut v294: u64;
	v36 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v94 = (((v88.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v95 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v95 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v99 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v95);
			v103 = a1.wrapping_add((((v95.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v106 = a2.wrapping_add(((v95.wrapping_mul(v85) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = a4.wrapping_add(v112);
			v114 = a5.wrapping_add(v112);
			v117 = add_r(splat(a27.wrapping_sub(v99).wrapping_mul(8u32) as u32), a28);
			v122 = (((v113.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v123 = cge_r(v117, splat(v122 as u32));
			v124 = v123;
			v125 = bic_r(v36, v124);
			v126 = any(&v125);
			if v126 {
				'b8: {
					v129 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v130 = (v129 != 0u32);
					if v130 {
						v145 = splat(if v130 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v141 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v143 = bsl_r(v125, splat(if ((v141 != 0u32)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
						v145 = v143;
						break 'b8;
					}
				}
				v146 = bsl_r(v125, v145, v123);
				v133 = v146;
				break 'b7;
			} else {
				v133 = v123;
				break 'b7;
			}
		}
		v134 = v133;
		v135 = and_r(v36, v134);
		v136 = bic_r(v36, v135);
		v137 = any(&v136);
		if v137 {
			v149 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v150 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v149);
			i973e6dbbfac8d5eb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v150, v106.wrapping_add(16u64), 16u32);
			v154 = (((v106.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
			if ((((v154.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v160 = v103.wrapping_add(8u64);
				v161 = (((v160 as u64)) as *const u32).read_unaligned();
				v162 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v161);
				(((v162.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
				v165 = (((v160 as u64)) as *const u32).read_unaligned();
				v166 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v165);
				(((v166.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
				v169 = (((v160 as u64)) as *const u32).read_unaligned();
				v170 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v169);
				(((v170.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v173 = (((v160 as u64)) as *const u32).read_unaligned();
				v174 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v173);
				(((v174.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v177 = (((v160 as u64)) as *const u32).read_unaligned();
				v178 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v177);
				(((v178.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v181 = (((v160 as u64)) as *const u32).read_unaligned();
				v182 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v181);
				(((v182.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v185 = (((v160 as u64)) as *const u32).read_unaligned();
				v186 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v185);
				(((v186.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v189 = (((v160 as u64)) as *const u32).read_unaligned();
				v190 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v189);
				(((v190.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v193 = (((v160 as u64)) as *const u32).read_unaligned();
				v194 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v193);
				(((v194.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
				v197 = (((v160 as u64)) as *const u32).read_unaligned();
				v198 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v197);
				(((v198.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
				v201 = (((v160 as u64)) as *const u32).read_unaligned();
				v202 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v201);
				(((v202.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v205 = (((v160 as u64)) as *const u32).read_unaligned();
				v206 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v205);
				(((v206.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v209 = (((v160 as u64)) as *const u32).read_unaligned();
				v210 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v209);
				(((v210.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v213 = (((v160 as u64)) as *const u32).read_unaligned();
				v214 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v213);
				(((v214.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
				v217 = (((v160 as u64)) as *const u32).read_unaligned();
				v218 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v217);
				(((v218.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v221 = (((v160 as u64)) as *const u32).read_unaligned();
				v222 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v221);
				(((v222.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v225 = (((v160 as u64)) as *const u32).read_unaligned();
				v226 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v225);
				(((v226.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v229 = (((v160 as u64)) as *const u32).read_unaligned();
				v230 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v229);
				(((v230.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v233 = (((v160 as u64)) as *const u32).read_unaligned();
				v234 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v233);
				(((v234.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v237 = (((v160 as u64)) as *const u32).read_unaligned();
				v238 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v237);
				(((v238.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v241 = (((v160 as u64)) as *const u32).read_unaligned();
				v242 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v241);
				(((v242.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v245 = (((v160 as u64)) as *const u32).read_unaligned();
				v246 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v245);
				(((v246.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v249 = (((v160 as u64)) as *const u32).read_unaligned();
				v250 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v249);
				(((v250.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v253 = (((v160 as u64)) as *const u32).read_unaligned();
				v254 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v253);
				(((v254.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v257 = (((v160 as u64)) as *const u32).read_unaligned();
				v258 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v257);
				(((v258.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v261 = (((v160 as u64)) as *const u32).read_unaligned();
				v262 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v261);
				(((v262.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v265 = (((v160 as u64)) as *const u32).read_unaligned();
				v266 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v265);
				(((v266.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v269 = (((v160 as u64)) as *const u32).read_unaligned();
				v270 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v269);
				(((v270.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v273 = (((v160 as u64)) as *const u32).read_unaligned();
				v274 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v273);
				(((v274.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v277 = (((v160 as u64)) as *const u32).read_unaligned();
				v278 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v277);
				(((v278.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v281 = (((v160 as u64)) as *const u32).read_unaligned();
				v282 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v281);
				(((v282.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v285 = (((v160 as u64)) as *const u32).read_unaligned();
				v286 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v285);
				(((v286.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v289 = (((v160 as u64)) as *const u32).read_unaligned();
				v290 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v289);
				v291 = (((v160 as u64)) as *const u32).read_unaligned();
				v292 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v94, v291);
				v294 = (((v292.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i9f90c162bf397842(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v290, v294);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_args`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d3fb36bd301f655(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v32: R<1>;
	let mut v51: i64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: i64;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v17 = a0.wrapping_add(8u64);
	v18 = (((v17 as u64)) as *const u64).read_unaligned();
	v19 = a0.wrapping_add(40u64);
	v20 = (((v17 as u64)) as *const u64).read_unaligned();
	v21 = i169d9d8373896066(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v18, v19, v20, a4);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v16 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = i0c233e87d8aa9942(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v37, a0, v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
							v52 = cat_w(a2, R([vdupq_n_u32(0); 1]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							i743ef164c8dd9257(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a1, 2u32, splat64(v51 as u64), v52, v53, splat64(v54 as u64), v57, cat_w(v24, R([vdupq_n_u32(0); 1])));
							v60 = ie03a4ea45322c842(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a0, a1, v24, a5);
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = (((v17 as u64)) as *const u64).read_unaligned();
						v75 = (((v17 as u64)) as *const u64).read_unaligned();
						v76 = ibd937002b7f15df2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v71, v74, v19, v75, v24);
						v77 = (((v17 as u64)) as *const u64).read_unaligned();
						v78 = (((v17 as u64)) as *const u64).read_unaligned();
						v79 = ibd937002b7f15df2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v71, v77, v19, v78, a4);
						v81 = clt_r(v76, v79);
						v82 = bic_r(v71, v81);
						v83 = bsl_r(v82, splat(4294967295u32 as u32), v76);
						(v23, v24, v25, v26, v27) = (v71, v83, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `phase_freeze`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d6d1cab8ffe5e3e(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: u8;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v40: u64;
	v4 = k;
	v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v12 = a1.wrapping_add(336u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = (v13 as u32);
	v16 = (((v11.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v17 = (v16 as u32);
	v18 = (cx.fp as u64).wrapping_add(7168);
	ifd950ddf34382993(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a0);
	v20 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 216);
	v22 = (((v18 as u64)) as *const u32).read_unaligned();
	ib20f3f7631bf609e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a1, v14, v17, v22);
	v24 = (((v12 as u64)) as *const u64).read_unaligned();
	v28 = a1.wrapping_add((((((v24 as u32)).wrapping_add(12u32)) as u64)));
	v29 = (cx.fp as u64).wrapping_add(14080);
	ib89871481d1d4053(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a0, a1);
	v31 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 248);
	v33 = i6501c27f84d4eb11(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v29);
	(((v28 as u64)) as *mut u32).write_unaligned(v33);
	v36 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	ib20f3f7631bf609e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a1, ((v36 as u32)), 0u32, 0u32);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	ib20f3f7631bf609e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a1, ((v40 as u32)), 0u32, 0u32);
	return ;
}

/// `wv_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d74ce7babb3fd65(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v20: u32;
	let mut v26: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: bool;
	let mut v43: bool;
	let mut v41: bool;
	let mut v50: u32;
	let mut v47: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u32;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v87: bool;
	let mut v95: u64;
	let mut v96: u32;
	let mut v100: u32;
	let mut v105: u32;
	let mut v119: u32;
	let mut v130: u32;
	let mut v144: u32;
	let mut v142: u32;
	let mut v156: u32;
	let mut v147: u32;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v26 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v26.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v33, a4);
		v36 = a0.wrapping_add(((v34 as u64)));
		v37 = (((v36 as u64)) as *const u32).read_unaligned();
		v38 = (v37 == 6u32);
		if v38 {
			v43 = v38;
			break 'b3;
		} else {
			v41 = (v37 == 8u32);
			v43 = v41;
			break 'b3;
		}
	}
	'b6: {
		if ((!v43)) {
			v50 = 4294967295u32;
			break 'b6;
		} else {
			v47 = (((v36 as u64)) as *const u32).read_unaligned();
			if ((v47 == 8u32)) {
				v50 = 4294967294u32;
				break 'b6;
			} else {
				'b11: {
					v53 = a0.wrapping_add(488u64);
					v54 = (((v53 as u64)) as *const u32).read_unaligned();
					v55 = 4u32.wrapping_mul(v33);
					v59 = (((a0.wrapping_add(((v54.wrapping_add(v55) as u64))) as u64)) as *const u32).read_unaligned();
					v63 = (((a0.wrapping_add(((v59.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v63 == 0u32)) {
						v66 = (((v53 as u64)) as *const u32).read_unaligned();
						v70 = (((a0.wrapping_add(((v66.wrapping_add(v55) as u64))) as u64)) as *const u32).read_unaligned();
						v74 = (((a0.wrapping_add(((v70.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
						(v83, v84, v85, v86) = (v2, v74, v20, 4294967295u32);
						break 'b11;
					} else {
						v79 = (((a0.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v80 = ie1467d4ba78b96b0(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v79);
						if ((v80 == 4294967295u32)) {
							(v83, v84, v85, v86) = (v10, v20, 4294967293u32, v80);
							break 'b11;
						} else {
							v95 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v80).wrapping_add(4u32))) as u64)));
							v96 = (((v95 as u64)) as *const u32).read_unaligned();
							if ((v96 == 4294967295u32)) {
								(v83, v84, v85, v86) = (v10, v20, 4294967293u32, v80);
								break 'b11;
							} else {
								v100 = (((v95 as u64)) as *const u32).read_unaligned();
								(v83, v84, v85, v86) = (v2, v100, v20, v80);
								break 'b11;
							}
						}
					}
				}
				v87 = any(&v83);
				if v87 {
					'b20: {
						if ((v84 == 4294967295u32)) {
							break 'b20;
						} else {
							if ((v84.checked_div(8u32).unwrap_or(0) != a5)) {
								break 'b20;
							} else {
								if v87 {
									'b29: {
										if ((v86 != 4294967295u32)) {
											v119 = (((a0.wrapping_add(((v34.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											if ((((v119 & 16777216u32)) != 0u32)) {
												'b34: {
													v130 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v86).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v130 == 4294967295u32)) {
														v144 = 4294967295u32;
														break 'b34;
													} else {
														v142 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v130).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v144 = v142;
														break 'b34;
													}
												}
												'b37: {
													if ((v144 == 4294967295u32)) {
														break 'b37;
													} else {
														if ((v144.checked_div(8u32).unwrap_or(0) != a5)) {
															break 'b37;
														} else {
															break 'b29;
														}
													}
												}
												v147 = if any(&v83) { 4294967292u32 } else { v85 };
												v50 = v147;
												break 'b6;
											} else {
												break 'b29;
											}
										} else {
											break 'b29;
										}
									}
									if v87 {
										v156 = if any(&v83) { v84.checked_rem(8u32).unwrap_or(0) } else { v85 };
										v50 = v156;
										break 'b6;
									} else {
										v50 = v85;
										break 'b6;
									}
								} else {
									v50 = v85;
									break 'b6;
								}
							}
						}
					}
					v105 = if any(&v83) { 4294967295u32 } else { v85 };
					v50 = v105;
					break 'b6;
				} else {
					v50 = v85;
					break 'b6;
				}
			}
		}
	}
	return v50;
}

/// `ic_runs`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d81e59d69a1dbb6(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((56u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(56u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `wave_filter_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d852a4e4b79db01(cx: Cx) {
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
	i451dff81dafe25b2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_xfits`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4dc21ac241ce38c3(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v18: bool;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v47: u32;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v32: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: u32;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v18 = false;
	v20 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v24, v25, v26, v27) = (v2, 0u32, splat(if v18 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v35 = add_r(a1, splat(8u32 as u32));
				v38 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v24, v35), 1);
				v40 = clt_r(splat(v25 as u32), v38);
				v41 = and_r(v24, v40);
				v42 = any(&v41);
				if v42 {
					'b9: {
						v47 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v25)));
						v48 = add_r(a1, splat(v47 as u32));
						v51 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v41, v48), 1);
						v53 = ceq_r(v51, splat(3u32 as u32));
						v54 = and_r(v41, v53);
						v55 = bic_r(v41, v53);
						v56 = any(&v54);
						if v56 {
							v59 = i0b282a0f6eb71549(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, v22, a2, a3, a4, v25);
							v60 = add_r(v48, splat(4u32 as u32));
							v63 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v54, v60), 1);
							v66 = if82c8d34091de1df(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, v22, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v68 = ne64(v59, v66);
							v69 = and_r(v54, v68);
							v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v26);
							v71 = orr_r(v27, v69);
							(v74, v75) = (v70, v71);
							break 'b9;
						} else {
							(v74, v75) = (v26, v27);
							break 'b9;
						}
					}
					'b14: {
						v76 = any(&v55);
						if v76 {
							'b15: {
								v78 = i11db11797c0953c8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v55, a0, a1, v25);
								v79 = v78;
								v80 = and_r(v55, v79);
								v81 = any(&v80);
								if v81 {
									v89 = i0b282a0f6eb71549(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v80, a0, v22, a2, a3, a4, v25);
									v90 = ibb5b71f3e7a44033(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v80, a0, a1, v25);
									v92 = bsl_r(v80, ne64(v89, v90), v78);
									v95 = v92;
									break 'b15;
								} else {
									v95 = v78;
									break 'b15;
								}
							}
							v96 = v95;
							v97 = and_r(v55, v96);
							v98 = bsl_r(v97, splat(if false { u32::MAX } else { 0 }), v74);
							v99 = orr_r(v75, v97);
							(v84, v85) = (v99, v98);
							break 'b14;
						} else {
							(v84, v85) = (v75, v74);
							break 'b14;
						}
					}
					v86 = bic_r(v41, v84);
					v87 = any(&v86);
					if v87 {
						v101 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27) = (v86, v101, v85, v84);
						continue 'l1;
					} else {
						(v30, v31) = (v84, v85);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v2, v30);
		return bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
	}
}

/// `wv_xval`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4de163b49122e4d5(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: i64;
	let mut v36: i64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v30: u32;
	let mut v34: i64;
	'b3: {
		v1 = k;
		v10 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v13 = (((v10.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 2u32)) {
			v19 = (((v10.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = ia709688ec3a88b31(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, a0, v19);
			v36 = v20;
			break 'b3;
		} else {
			v25 = (((v10.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v26 = (v25 as u64);
			v30 = (((v10.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v34 = (((v26 | (((v30 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `clif_f17_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e11b528e272a16f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v58: R<2>;
	'b3: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v34 = lda_u32(add64(a1, splat64((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v38 = lo::<1, 2>(shr64(mul64(v29, cat_w(v34, R([vdupq_n_u32(0); 1]))), (35u64 as u32) % 64));
			v43 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v47 = shl64(cat_w(add_r(v43, mul_r(v38, splat(64u32 as u32))), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
			v52 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v56 = orr_r(v47, cat_w(sub_r(a3, mul_r(v38, v52)), R([vdupq_n_u32(0); 1])));
			v60 = v56;
			break 'b3;
		} else {
			v58 = i7b0799f45714a1dc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, v17, v22, a3);
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e284a36ebe39323(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v16: R<1>;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v75: u32;
	let mut v79: u32;
	let mut v83: u64;
	let mut v86: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v97: R<1>;
	let mut v102: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v125: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v126: R<1>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: u32;
	let mut v165: u32;
	let mut v166: u32;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v193: u32;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v216: R<2>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: R<1>;
	let mut v229: u64;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v223: bool;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v266: u32;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v241: R<1>;
	let mut v243: R<2>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v256: u32;
	let mut v260: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v298: u32;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v318: R<2>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v336: R<2>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v343: R<1>;
	let mut v349: R<1>;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v357: R<2>;
	let mut v359: R<1>;
	let mut v362: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v363: R<1>;
	let mut v365: u32;
	let mut v369: R<1>;
	v16 = k;
	v65 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a3 as u64)) as *const u32).read_unaligned();
	v69 = (cx.fp as u64).wrapping_add(7936);
	v70 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v72 = (cx.fp as u64).wrapping_add(45568);
	core::ptr::copy((v72 as u64) as *const u8, (v70 as u64) as *mut u8, 176);
	core::ptr::copy((v70 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
	v75 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v16, a5, a3, a27);
	if ((v75 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v79 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v16, a5, a3, v75);
			v83 = a1.wrapping_add((((v75.wrapping_mul(v65) as u64)).wrapping_mul(4u64)));
			v86 = a2.wrapping_add(((v75.wrapping_mul(v67) as u64)));
			v92 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v93 = a4.wrapping_add(v92);
			v94 = a5.wrapping_add(v92);
			v97 = add_r(splat(a27.wrapping_sub(v79).wrapping_mul(8u32) as u32), a28);
			v102 = (((v93.wrapping_add((((0u32.wrapping_add(v68) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v97, splat(v102 as u32));
			v104 = v103;
			v105 = bic_r(v16, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v109 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v110 = (v109 != 0u32);
					if v110 {
						v125 = splat(if v110 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v121 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v123 = bsl_r(v105, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
						v125 = v123;
						break 'b8;
					}
				}
				v126 = bsl_r(v105, v125, v103);
				v113 = v126;
				break 'b7;
			} else {
				v113 = v103;
				break 'b7;
			}
		}
		v114 = v113;
		v115 = and_r(v16, v114);
		v116 = bic_r(v16, v115);
		v117 = any(&v116);
		if v117 {
			v129 = (((v83.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v130 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v116, v69, v129);
			v132 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v133 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v116, v69, v132);
			v135 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v136 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v116, v69, v135);
			v138 = (((v83.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v139 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v116, v69, v138);
			v141 = (((v83.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v142 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v116, v69, v141);
			v144 = (((v83.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v145 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v116, v69, v144);
			v146 = v142.wrapping_add(324u64);
			v147 = (((v146 as u64)) as *const u32).read_unaligned();
			v151 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v147 as u32), v97), splat(3u32 as u32))));
			v154 = ld_u32((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v116, v151), 1);
			v156 = cne_r(v154, splat(1610612737u32 as u32));
			v157 = and_r(v116, v156);
			v158 = orr_r(v115, v157);
			v159 = bic_r(v116, v158);
			v160 = any(&v159);
			if v160 {
				'b17: {
					v163 = (((v86 as u64)) as *const u32).read_unaligned();
					v165 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v166 = (((v146 as u64)) as *const u32).read_unaligned();
					v170 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v166 as u32), v97), splat(0u32 as u32))));
					v173 = ld_u32((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v159, v170), 1);
					v174 = i6266100bcb3cfb0c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v159, v130, v173, v163);
					v175 = i5135ffdeafc697a5(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v159, v130, v139, v142, v97, v163);
					v176 = i66c2f5ef4b5abde8(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v159, v130, v139, v142, v97, v163, v165);
					v177 = (cx.fp as u64).wrapping_add(22784);
					v178 = v83.wrapping_add(56u64);
					v179 = (((v178 as u64)) as *const u32).read_unaligned();
					v180 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v159, v69, v179);
					v182 = (((v83.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v183 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v159, v69, v182);
					v185 = (((v83.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v186 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v159, v69, v185);
					v187 = (cx.fp as u64).wrapping_add(24576);
					i0ec8fdd2d15a0caa(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v159, v83, v180, v183, 5u32, v165, 2u32, v186);
					v189 = (cx.fp as u64).wrapping_add(32256);
					core::ptr::copy((v189 as u64) as *const u8, (v187 as u64) as *mut u8, 56);
					core::ptr::copy((v187 as u64) as *const u8, (v177 as u64) as *mut u8, 56);
					v193 = (((v187.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v195 = cne_r(v175, splat(4294967295u32 as u32));
					v196 = and_r(v159, v195);
					v197 = bic_r(v159, v195);
					v198 = any(&v196);
					if v198 {
						'b18: {
							v201 = i3d788d20d633c49b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v196, v69, v130, v133, v136, v139, v177, v142, v145, v97, v174, v176, v163, v165);
							v202 = add_r(v174, splat(8u32 as u32));
							v205 = ld_u32((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v196, v202), 1);
							v206 = iec99c19fc473bcc2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v196, v69, v139, v145, v201, v205, v175);
							v207 = mul_r(splat(4u32 as u32), v201);
							v210 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v207, splat(1u32 as u32))));
							v213 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v196, v210), 1);
							v216 = add64(v206, sx64(v213));
							v218 = lt64s(v216, splat64((0i64 as i64) as u64));
							v219 = and_r(v196, v218);
							v220 = any(&v219);
							if v220 {
								v225 = (((v178 as u64)) as *const u32).read_unaligned();
								v226 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v219, v69, v225);
								{ let a = [(v226.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v219); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
								v229 = v94.wrapping_add(360u64);
								(((v229 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
								v232 = orr_r(v158, v219);
								v235 = v232;
								break 'b18;
							} else {
								v235 = v158;
								break 'b18;
							}
						}
						v236 = bic_r(v196, v235);
						v237 = any(&v236);
						if v237 {
							v241 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v207, splat(2u32 as u32))));
							v243 = add64(splat64(v145 as u64), cat_w(v241, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v241); stj_u32(v236, (lo::<1, 2>(v206)), |j| ((0u64.wrapping_add((v145 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v246 = eq64(v206, splat64((0i64 as i64) as u64));
							v247 = eq64(v216, splat64((0i64 as i64) as u64));
							v248 = and_r(v246, splat(1));
							v251 = ceq_r(v248, and_r(v247, splat(1)));
							v252 = and_r(v236, v251);
							v253 = any(&v252);
							if v253 {
								v256 = (((v146 as u64)) as *const u32).read_unaligned();
								v260 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v256 as u32), v97), splat(3u32 as u32))));
								{ let i = words1(v260); stj_u32(v252, splat(1879048190u32 as u32), |j| ((0u64.wrapping_add((v142 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b17;
							} else {
								break 'b17;
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				v223 = any(&v197);
				if v223 {
					'b27: {
						v266 = (((v146 as u64)) as *const u32).read_unaligned();
						v270 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v266 as u32), v97), splat(2u32 as u32))));
						v273 = ld_u32((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v197, v270), 1);
						v275 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v273.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v276 = v275;
						v277 = and_r(v197, v276);
						v278 = any(&v277);
						if v278 {
							v281 = i947d719fa98979b9(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v277, v130, v139, v142, v97, v163);
							v283 = bsl_r(v277, cne_r(v281, splat(4294967295u32 as u32)), v275);
							v286 = v283;
							break 'b27;
						} else {
							v286 = v275;
							break 'b27;
						}
					}
					v287 = v286;
					v288 = and_r(v197, v287);
					v289 = any(&v288);
					if v289 {
						'b34: {
							v291 = i947d719fa98979b9(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v288, v130, v139, v142, v97, v163);
							v292 = and_r(v176, splat(2147483647u32 as u32));
							v293 = i3d788d20d633c49b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v288, v69, v130, v133, v136, v139, v177, v142, v145, v97, v174, v292, v163, v165);
							v294 = cne_r(v293, splat(4294967295u32 as u32));
							v296 = add_r(splat(v165.wrapping_mul(8u32) as u32), v292);
							v298 = (((v139.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v301 = add_r(add_r(splat(v298 as u32), mul_r(splat(128u32 as u32), v296)), splat(8u32 as u32));
							v304 = ld_u32((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v288, v301), 1);
							v305 = cne_r(v304, splat(0u32 as u32));
							v308 = and_r(v305, splat(if ((v193 != 0u32)) { u32::MAX } else { 0 }));
							v309 = and_r(v288, v308);
							v310 = any(&v309);
							if v310 {
								'b35: {
									v313 = i3d788d20d633c49b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v309, v69, v130, v133, v136, v139, v177, v142, v145, v97, v174, v176, v163, v165);
									v314 = add_r(v174, splat(8u32 as u32));
									v317 = ld_u32((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v309, v314), 1);
									v318 = fla((cx.fp as u64).wrapping_add(28672), 176);
									cpy(at((cx.fp as u64).wrapping_add(28672), iota(0), 176), [(v69 as u64); 8], &v309, 176);
									v320 = mul_r(splat(8u32 as u32), v291);
									v323 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v320, splat(2u32 as u32))));
									v325 = add64(splat64(v139 as u64), cat_w(v323, R([vdupq_n_u32(0); 1])));
									v326 = ld_u32((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v309, v323), 1);
									v327 = iab7490ee85dd7124(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v309, v318, splat64(v145 as u64), v313, v317, v326);
									v331 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v313), splat(2u32 as u32))));
									v334 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v309, v331), 1);
									v336 = cat_w(sub_r(splat(4294967295u32 as u32), v334), R([vdupq_n_u32(0); 1]));
									v337 = ceq_r(v327, splat(4294967295u32 as u32));
									v338 = v337;
									v339 = bic_r(v309, v338);
									v340 = any(&v339);
									if v340 {
										v349 = ld_u32((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v339, v323), 1);
										v352 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v320, splat(1u32 as u32))));
										v355 = ld_u32((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v339, v352), 1);
										v357 = i6a8760dbbd14004e(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v339, v69, v349, v327, sub_r(v355, splat(1u32 as u32)));
										v359 = bsl_r(v339, lt64s(v357, v336), v337);
										v362 = v359;
										break 'b35;
									} else {
										v362 = v337;
										break 'b35;
									}
								}
								v363 = bsl_r(v309, v362, splat(if false { u32::MAX } else { 0 }));
								v343 = v363;
								break 'b34;
							} else {
								v343 = splat(if false { u32::MAX } else { 0 });
								break 'b34;
							}
						}
						v345 = orr_r(v294, v343);
						v346 = and_r(v288, v345);
						v347 = any(&v346);
						if v347 {
							v365 = (((v146 as u64)) as *const u32).read_unaligned();
							v369 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v365 as u32), v97), splat(3u32 as u32))));
							{ let i = words1(v369); stj_u32(v346, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v142 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
	}
}

/// `wv_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e92e30f88461b04(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u64) {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v23: u64;
	let mut v25: u64;
	let mut v31: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v45: u64;
	let mut v51: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v64: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u64;
	let mut v84: u64;
	v1 = k;
	v16 = (cx.fp as u64).wrapping_add(6656);
	v17 = 8u32.wrapping_mul(a2);
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v25 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, ((v23 as u32)));
	v31 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v39 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, ((v37 as u32)));
	v45 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v51 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v59 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, ((v57 as u32)));
	v60 = (cx.fp as u64).wrapping_add(25344);
	(((v60 as u64)) as *mut u64).write_unaligned(v25.wrapping_add(((v31 as u64))));
	v64 = (cx.fp as u64).wrapping_add(25352);
	(((v64 as u64)) as *mut u64).write_unaligned(v39.wrapping_add(((v45 as u64))));
	v68 = (cx.fp as u64).wrapping_add(25360);
	(((v68 as u64)) as *mut u64).write_unaligned(v59);
	v70 = (cx.fp as u64).wrapping_add(25368);
	(((v70 as u64)) as *mut u64).write_unaligned(a3);
	v72 = (cx.fp as u64).wrapping_add(25376);
	(((v72 as u64)) as *mut u64).write_unaligned(0u64);
	v74 = (((v64 as u64)) as *const u64).read_unaligned();
	i20157f5e26775d20(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v1, v74, v51, v60.wrapping_add(40u64));
	v77 = (cx.fp as u64).wrapping_add(31232);
	core::ptr::copy((v60 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v79 = (cx.fp as u64).wrapping_add(12288);
	core::ptr::copy((v77 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	core::ptr::copy((v79 as u64) as *const u8, (v16 as u64) as *mut u8, 176);
	v82 = (cx.fp as u64).wrapping_add(6688);
	(((v82 as u64)) as *mut u64).write_unaligned(a4);
	v84 = (cx.fp as u64).wrapping_add(17920);
	core::ptr::copy((v16 as u64) as *const u8, (v84 as u64) as *mut u8, 176);
	return ;
}

/// `merge_encplan_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ea1a080ef312ff3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v43: u32;
	let mut v45: u64;
	let mut v47: u32;
	let mut v53: u32;
	'b3: {
		v2 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14336);
		i80b547134ca60ea2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v14 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		v18 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = (cx.fp as u64).wrapping_add(21248);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v21);
		v23 = (cx.fp as u64).wrapping_add(23296);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v22, v18);
		v25 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v28 = (((v20 as u64)) as *const u32).read_unaligned();
		v29 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v28);
		v31 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v31);
		v33 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v38 = (cx.fp as u64).wrapping_add(28928);
		iee03e93c085ee3bb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v32, v11, v37);
		v40 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v40 as u64) as *const u8, (v38 as u64) as *mut u8, 104);
		v43 = (((v38.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v45 = (((v33 as u64)) as *const u64).read_unaligned();
		v47 = (((v45.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 != 0u32)) {
			v53 = 0u32;
			break 'b3;
		} else {
			if ((v43 != 0u32)) {
				v53 = 1u32;
				break 'b3;
			} else {
				v53 = 0u32;
				break 'b3;
			}
		}
	}
	return v53;
}

/// `wave_head_size_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ea3c254f8d2df66(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
				v61 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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

/// `merge_passes_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4eea8cef99fc62ea(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v92: R<1>;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v109: R<1>;
	let mut v104: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: bool;
	let mut v126: u32;
	let mut v145: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7680);
	v51 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v5, v57);
	v59 = bic_r(v5, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if v60 {
				if ((0u32 < v44)) {
					v64 = 0u32;
					'l8: loop {
						'b13: {
							v70 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v71 = a4.wrapping_add(v70);
							v72 = a5.wrapping_add(v70);
							v76 = v71.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v77 = (((v76 as u64)) as *const u32).read_unaligned();
							v78 = (v77 == 0u32);
							if v78 {
								v92 = splat(if v78 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v89 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v90 = (v89 != 0u32);
									if v90 {
										v103 = splat(if v90 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v101 = bsl_r(v59, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
										v103 = v101;
										break 'b18;
									}
								}
								v104 = bsl_r(v59, v103, splat(if v78 { u32::MAX } else { 0 }));
								v92 = v104;
								break 'b13;
							}
						}
						'b19: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = any(&v94);
							if v95 {
								iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v71, a3, 0u32);
								v109 = v94;
								break 'b19;
							} else {
								v109 = v35;
								break 'b19;
							}
						}
						'b24: {
							v110 = bic_r(v59, v109);
							v111 = bic_r(v110, v58);
							v112 = any(&v111);
							if v112 {
								'b25: {
									v117 = a1.wrapping_add((((v64.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v120 = a2.wrapping_add(((v64.wrapping_mul(v49) as u64)));
									v121 = id7e4c6b24ad720f5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v50, v117, v120, a3, v71, v72);
									if v121 {
										v126 = 1u32;
										break 'b25;
									} else {
										v126 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v76 as u64)) as *mut u32).write_unaligned(v126);
									if v121 {
										v132 = v71.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v133 = (((v132 as u64)) as *const u32).read_unaligned();
										(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v121 {
										v139 = ib0ba5c54f49d1f13(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v50, v117, v120, a3, v71, v72);
										v142 = v139;
										break 'b37;
									} else {
										v142 = 0u32;
										break 'b37;
									}
								}
								iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v71, a3, v142);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v60 {
							v145 = v64.wrapping_add(1u32);
							if v60 {
								if ((v145 < v44)) {
									v64 = v145;
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v60 {
			i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `probe_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ef43305d37ed663(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v22: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v46: u32;
	let mut v50: R<1>;
	let mut v55: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v36: R<1>;
	let mut v74: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v76: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v101: u64;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v111: u32;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v140: R<1>;
	let mut v141: u32;
	let mut v142: R<2>;
	let mut v129: R<2>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v143: bool;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v169: u32;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v145: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v166: u32;
	v8 = k;
	v12 = R([vdupq_n_u32(0); 1]);
	v22 = false;
	v23 = i38b8ab5bd56eb9ae(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
	v24 = add64(v23, splat64(432u64 as u64));
	v26 = lda_u32(add64(v24, splat64(24u64 as u64)), v8);
	(v28, v29, v30, v31) = (v8, 0u32, v12, splat(if v22 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(splat(v29 as u32), v26);
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v46 = 64u32.wrapping_add(v29.wrapping_mul(16u32));
					v50 = lda_u32(add64(v24, splat64(((v46.wrapping_add(4u32) as u64)) as u64)), v41);
					v55 = lda_u64(add64(v23, splat64(((400u32.wrapping_add(8u32.wrapping_mul(v29)) as u64)) as u64)), v41);
					v58 = lda_u32(add64(v24, splat64(((v46 as u64)) as u64)), v41);
					v60 = cne_r(and_r(v58, splat(16u32 as u32)), splat(0u32 as u32));
					v61 = v60;
					v62 = and_r(v41, v61);
					v63 = add64(a0, splat64(304u64 as u64));
					v64 = lda_u32(v63, v62);
					v66 = and_r(v60, ceq_r(v50, v64));
					v68 = and_r(v66, ne64(v55, splat64(0u64 as u64)));
					(v71, v72, v73) = (v41, 0u32, v68);
					'l7: loop {
						'b12: {
							v74 = any(&v71);
							if v74 {
								v87 = and_r(clt_r(splat(v72 as u32), v50), v73);
								v88 = and_r(v71, v87);
								v89 = any(&v88);
								if v89 {
									v96 = lda_u8(add64(v24, splat64(((v46.wrapping_add(8u32).wrapping_add(v72) as u64)) as u64)), v88);
									v97 = v96;
									v99 = lda_u64(add64(a0, splat64(280u64 as u64)), v88);
									v101 = (4u32.wrapping_mul(v72) as u64);
									v106 = bsl_r(v88, ceq_r(v97, and_r((lo::<1, 2>(shr64(v99, (v101 as u32) % 64))), splat(15u32 as u32))), v73);
									v107 = bic_r(v88, v30);
									v108 = any(&v107);
									if v108 {
										v111 = v72.wrapping_add(1u32);
										(v71, v72, v73) = (v107, v111, v106);
										continue 'l7;
									} else {
										v76 = v106;
										break 'b12;
									}
								} else {
									v76 = v73;
									break 'b12;
								}
							} else {
								v76 = v73;
								break 'b12;
							}
						}
						'b19: {
							v77 = bic_r(v41, v30);
							v79 = ceq_r(v76, R([vdupq_n_u32(0); 1]));
							v80 = and_r(v77, v79);
							v81 = bic_r(v77, v80);
							v82 = bic_r(v81, v30);
							v83 = any(&v82);
							if v83 {
								'b21: {
									v114 = i64b6e3dc4727f8fc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, a0, 0u32);
									v115 = lda_u32(v63, v82);
									v117 = cgt_r(v115, splat(1u32 as u32));
									v118 = and_r(v82, v117);
									v119 = any(&v118);
									if v119 {
										(v140, v141, v142) = (v118, 0u32, splat64(2611923443488327891u64 as u64));
										'l20: loop {
											'b28: {
												v143 = any(&v140);
												if v143 {
													v151 = lda_u32(v63, v140);
													v153 = clt_r(splat(v141 as u32), v151);
													v154 = and_r(v140, v153);
													v155 = any(&v154);
													if v155 {
														v158 = i64b6e3dc4727f8fc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v154, a0, v141);
														v160 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v154, 0u64, 0u32, v142, v158);
														v161 = bsl_w(v154, v160, v142);
														v162 = bic_r(v154, v30);
														v163 = any(&v162);
														if v163 {
															v166 = v141.wrapping_add(1u32);
															(v140, v141, v142) = (v162, v166, v161);
															continue 'l20;
														} else {
															v145 = v161;
															break 'b28;
														}
													} else {
														v145 = v142;
														break 'b28;
													}
												} else {
													v145 = v142;
													break 'b28;
												}
											}
											v146 = bic_r(v118, v30);
											v147 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v146, 0u64, 0u32, v145, 24301u64);
											v149 = bsl_w(v146, v147, v114);
											v129 = v149;
											break 'b21;
										}
									} else {
										v129 = v114;
										break 'b21;
									}
								}
								v130 = lo::<1, 2>(v55);
								v132 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v129);
								v133 = ic05174aa85cc987e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, v23, v130, v132);
								v135 = ceq_r(v133, splat(0u32 as u32));
								v136 = and_r(v82, v135);
								v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v31);
								v138 = orr_r(v30, v136);
								(v122, v123) = (v138, v137);
								break 'b19;
							} else {
								(v122, v123) = (v30, v31);
								break 'b19;
							}
						}
						v124 = bic_r(v41, v122);
						v125 = any(&v124);
						if v125 {
							v169 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31) = (v124, v169, v122, v123);
							continue 'l1;
						} else {
							(v34, v35) = (v122, v123);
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
		v36 = bic_r(v8, v34);
		return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
	}
}

/// `layer_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f0d54bad26db17e(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	'b3: {
		v16 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v38 = i0785482509883014(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0, a1);
		v39 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0);
		v41 = lda_u32(add64(v38, splat64(328u64 as u64)), v16);
		v43 = ceq_r(v41, splat(810440018u32 as u32));
		v44 = and_r(v16, v43);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(v38, splat64(64u64 as u64)), v44);
			v49 = ceq_r(v48, splat(809911634u32 as u32));
			v50 = v49;
			v51 = and_r(v44, v50);
			v53 = lda_u32(add64(v38, splat64(68u64 as u64)), v51);
			v56 = and_r(v49, cgt_r(v53, splat(0u32 as u32)));
			v57 = and_r(v44, v56);
			v58 = bic_r(v44, v56);
			v60 = lda_u32(add64(v38, splat64(72u64 as u64)), v57);
			v61 = bsl_r(v58, splat(4294967295u32 as u32), v60);
			v62 = ie1c1b8a50bebfb9d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v44, a0, v61);
			v64 = lda_u32(add64(v38, splat64(336u64 as u64)), v44);
			v66 = lda_u32(add64(v38, splat64(332u64 as u64)), v44);
			v68 = clt_r(v64, v66);
			v69 = bic_r(v44, v68);
			v71 = add_r(v62, bsl_r(v69, v66, v64));
			v72 = add64(v38, splat64(344u64 as u64));
			v73 = lda_u32(v72, v44);
			v75 = lda_u32(add64(v38, splat64(348u64 as u64)), v44);
			v76 = add64(v72, splat64(48u64 as u64));
			v77 = fla((cx.fp as u64).wrapping_add(8704), 80);
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v76, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v62, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v71, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v61, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v73, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v75, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u8(v44, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, splat64(v39 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v106 = v44;
			break 'b3;
		} else {
			v106 = v19;
			break 'b3;
		}
	}
	v107 = bic_r(v16, v106);
	v108 = any(&v107);
	if v108 {
		v111 = lda_u64(add64(v38, splat64(336u64 as u64)), v107);
		v113 = add64(v38, v111);
		v115 = lda_u64(add64(v38, splat64(344u64 as u64)), v107);
		v117 = add64(v38, v115);
		v119 = lda_u64(add64(v38, splat64(352u64 as u64)), v107);
		v121 = add64(v38, v119);
		v123 = lda_u32(add64(v113, splat64(8u64 as u64)), v107);
		v125 = lda_u32(add64(v38, splat64(444u64 as u64)), v107);
		v126 = cne_r(v125, splat(0u32 as u32));
		v127 = v126;
		v128 = and_r(v107, v127);
		v129 = add64(v38, splat64(392u64 as u64));
		v130 = lda_u64(v129, v128);
		v133 = and_r(v126, ne64(v130, splat64(0u64 as u64)));
		v134 = and_r(v107, v133);
		v135 = bic_r(v107, v133);
		v136 = lda_u64(v129, v134);
		v139 = bsl_w(v135, splat64(0u64 as u64), add64(v38, v136));
		v140 = i9604a50aa2747c1b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v107, v38);
		v142 = lda_u32(add64(v113, splat64(4u64 as u64)), v107);
		v145 = cne_r(and_r(v142, splat(64u32 as u32)), splat(0u32 as u32));
		v146 = and_r(v107, v145);
		v147 = bic_r(v107, v145);
		v149 = lda_u32(add64(v113, splat64(208u64 as u64)), v146);
		v150 = bsl_r(v147, splat(4294967295u32 as u32), v149);
		v151 = add64(v38, splat64(432u64 as u64));
		v152 = lda_u32(v151, v107);
		v154 = lda_u32(add64(v38, splat64(436u64 as u64)), v107);
		v155 = add64(v151, splat64(48u64 as u64));
		v156 = fla((cx.fp as u64).wrapping_add(8704), 80);
		{ let i = words1(iota(0)); stj_u64(v107, v113, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v117, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v121, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v155, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v139, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v125, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v123, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v140, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v150, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v152, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v154, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, splat64(v39 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `rows_init`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f25a093db680dc9(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>, a4: u32, a5: u32) {
	let mut v0: R<1>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v58: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				v22 = v21.wrapping_mul(776u32);
				v23 = add_r(a2, splat(v22 as u32));
				v24 = add_r(v23, splat(0u32 as u32));
				v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 1])));
				v29 = add64(a3, splat64((((v21 as u64)).wrapping_mul(4u64)) as u64));
				v30 = lda_u32(v29, v0);
				{ let i = words1(v24); stj_u32(v0, and_r(v30, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v33 = add_r(v23, splat(4u32 as u32));
				v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 1])));
				v36 = lda_u32(v29, v0);
				v38 = ceq_r(v36, splat(65540u32 as u32));
				v39 = bic_r(v0, v38);
				{ let i = words1(v33); stj_u32(v0, bsl_r(v39, splat((0i64 as i32) as u32), splat(((2147483648u32 as i32)) as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v43 = any(&v0);
				if v43 {
					v58 = v21.wrapping_add(1u32);
					if v43 {
						if ((v58 < a4)) {
							v21 = v58;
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
	v45 = add_r(a1, splat(8u32 as u32));
	{ let i = words1(v45); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v49 = add_r(a1, splat(20u32 as u32));
	{ let i = words1(v49); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	ia73195ae9b9a53b5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

