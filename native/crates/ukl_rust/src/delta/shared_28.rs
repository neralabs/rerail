//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_outputs`, called.
pub(super) unsafe fn i5c2cacb30d769186(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>, a8: R<2>, a9: R<2>, a10: u32, a11: R<4>, a12: R<2>) -> R<2> {
	let mut v6: R<2>;
	let mut v20: R<2>;
	let mut v27: u32;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: u64;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: u32;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<4>;
	let mut v139: u64;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: u64;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v172: R<4>;
	let mut v176: R<4>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v190: R<2>;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v195: u64;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: u64;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: u64;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v218: R<4>;
	let mut v222: R<4>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v256: R<2>;
	let mut v295: R<4>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v257: R<2>;
	let mut v312: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v277: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v314: R<2>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v340: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v362: R<2>;
	'b5: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 2]);
		v27 = 0u32;
		v38 = (l64(a0)[first(&v6) & 7] as u64);
		v40 = eq64(a0, splat64(v38 as u64));
		v41 = bic_r(v6, v40);
		v42 = (l64(a1)[first(&v6) & 7] as u64);
		v44 = eq64(a1, splat64(v42 as u64));
		v45 = bic_r(v6, v44);
		v46 = orr_r(v41, v45);
		v47 = (l64(a2)[first(&v6) & 7] as u64);
		v49 = eq64(a2, splat64(v47 as u64));
		v50 = bic_r(v6, v49);
		v51 = orr_r(v46, v50);
		v52 = (l64(a3)[first(&v6) & 7] as u64);
		v54 = eq64(a3, splat64(v52 as u64));
		v55 = bic_r(v6, v54);
		v56 = orr_r(v51, v55);
		v57 = (l64(a4)[first(&v6) & 7] as u64);
		v59 = eq64(a4, splat64(v57 as u64));
		v60 = bic_r(v6, v59);
		v61 = orr_r(v56, v60);
		v62 = (l64(a5)[first(&v6) & 7] as u64);
		v64 = eq64(a5, splat64(v62 as u64));
		v65 = bic_r(v6, v64);
		v66 = orr_r(v61, v65);
		v67 = (l64(a6)[first(&v6) & 7] as u64);
		v69 = eq64(a6, splat64(v67 as u64));
		v70 = bic_r(v6, v69);
		v71 = orr_r(v66, v70);
		v72 = (l64(a7)[first(&v6) & 7] as u64);
		v74 = eq64(a7, splat64(v72 as u64));
		v75 = bic_r(v6, v74);
		v76 = orr_r(v71, v75);
		v77 = (l64(a11)[first(&v6) & 7] as u64);
		v79 = eq64(a11, splat64(v77 as u64));
		v80 = bic_r(v6, v79);
		v81 = orr_r(v76, v80);
		v82 = any(&v81);
		if v82 {
			'b8: {
				v86 = lda_u32(add64(a1, cat_w(a9, R([vdupq_n_u32(0); 2]))), v6);
				v87 = ceq_r(v86, splat(6u32 as u32));
				v90 = orr_r(v87, ceq_r(v86, splat(8u32 as u32)));
				v91 = and_r(v6, v90);
				v92 = any(&v91);
				if v92 {
					v99 = ne64(a11, splat64(0u64 as u64));
					v100 = and_r(v91, v99);
					v101 = any(&v100);
					if v101 {
						i4fecbe608e8c3c3b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v100, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
						(v104, v105) = (v91, 1u32);
						break 'b8;
					} else {
						(v104, v105) = (v91, 1u32);
						break 'b8;
					}
				} else {
					(v104, v105) = (v20, v27);
					break 'b8;
				}
			}
			v106 = bic_r(v6, v104);
			v107 = any(&v106);
			if v107 {
				'b15: {
					v112 = add64(a7, splat64(324u64 as u64));
					v113 = lda_u32(v112, v106);
					v120 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v113, a8), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v106);
					v122 = lda_u32(add64(a1, splat64(488u64 as u64)), v106);
					v127 = lda_u32(add64(a1, cat_w(add_r(v122, mul_r(splat(4u32 as u32), v120)), R([vdupq_n_u32(0); 2]))), v106);
					v131 = lda_u32(add64(a1, cat_w(add_r(v127, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v106);
					v133 = cne_r(v131, splat(0u32 as u32));
					v134 = and_r(v106, v133);
					v135 = any(&v134);
					if v135 {
						'b16: {
							v138 = fla((cx.fp as u64).wrapping_add(10240), 288);
							v139 = (l64(a0)[first(&v134) & 7] as u64);
							v141 = eq64(a0, splat64(v139 as u64));
							v142 = bic_r(v134, v141);
							v143 = (l64(a1)[first(&v134) & 7] as u64);
							v145 = eq64(a1, splat64(v143 as u64));
							v146 = bic_r(v134, v145);
							v147 = orr_r(v142, v146);
							v148 = (l64(a4)[first(&v134) & 7] as u64);
							v150 = eq64(a4, splat64(v148 as u64));
							v151 = bic_r(v134, v150);
							v152 = orr_r(v147, v151);
							v153 = (l64(a7)[first(&v134) & 7] as u64);
							v155 = eq64(a7, splat64(v153 as u64));
							v156 = bic_r(v134, v155);
							v157 = orr_r(v152, v156);
							v158 = (l64(a6)[first(&v134) & 7] as u64);
							v160 = eq64(a6, splat64(v158 as u64));
							v161 = bic_r(v134, v160);
							v162 = orr_r(v157, v161);
							v163 = any(&v162);
							if v163 {
								i6ab35dc7e836d430(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v134, a0, a1, a4, a7, a8, a6);
								v172 = fla((cx.fp as u64).wrapping_add(51200), 288);
								cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(51200), &v134, 288);
								break 'b16;
							} else {
								i322871dc8637b567(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v134, v139, v143, v148, v153, a8, v158);
								v176 = fla((cx.fp as u64).wrapping_add(51200), 288);
								cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(51200), &v134, 288);
								break 'b16;
							}
						}
						v179 = idcdfebaeb1c4d3bb(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v134, v138, a5, a9, a11, a12);
						v180 = bsl_r(v134, v179, splat(v105 as u32));
						v181 = orr_r(v104, v134);
						(v166, v167) = (v181, v180);
						break 'b15;
					} else {
						(v166, v167) = (v104, splat(v105 as u32));
						break 'b15;
					}
				}
				v168 = bic_r(v106, v166);
				v169 = any(&v168);
				if v169 {
					'b21: {
						v183 = lda_u32(v112, v168);
						v190 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v183, a8), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v168);
						v191 = fla((cx.fp as u64).wrapping_add(19712), 176);
						v193 = lda_u64(add64(a6, splat64(24u64 as u64)), v168);
						v194 = fla((cx.fp as u64).wrapping_add(25344), 176);
						v195 = (l64(a0)[first(&v168) & 7] as u64);
						v197 = eq64(a0, splat64(v195 as u64));
						v198 = bic_r(v168, v197);
						v199 = (l64(a2)[first(&v168) & 7] as u64);
						v201 = eq64(a2, splat64(v199 as u64));
						v202 = bic_r(v168, v201);
						v203 = orr_r(v198, v202);
						v204 = (l64(a3)[first(&v168) & 7] as u64);
						v206 = eq64(a3, splat64(v204 as u64));
						v207 = bic_r(v168, v206);
						v208 = orr_r(v203, v207);
						v209 = (l64(v193)[first(&v168) & 7] as u64);
						v211 = eq64(v193, splat64(v209 as u64));
						v212 = bic_r(v168, v211);
						v213 = orr_r(v208, v212);
						v214 = any(&v213);
						if v214 {
							i388bd24639fda7f7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v168, a0, a2, v190, a3, v193);
							v218 = fla((cx.fp as u64).wrapping_add(51200), 176);
							cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(51200), &v168, 176);
							break 'b21;
						} else {
							i91c0ea4b911f07e5(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v168, v195, v199, v190, v204, v209);
							v222 = fla((cx.fp as u64).wrapping_add(51200), 176);
							cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(51200), &v168, 176);
							break 'b21;
						}
					}
					'b24: {
						cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(25344), &v168, 176);
						v232 = lda_u64(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v190), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v168);
						v233 = v232;
						if ((a10 == 1u32)) {
							break 'b24;
						} else {
							if ((a10 == 2u32)) {
								break 'b24;
							} else {
								if v169 {
									'b38: {
										if ((a10 == 3u32)) {
											v295 = id5e0deb1fc893898(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v168, a1, v191, v233, a7, a8, a9);
											v296 = lo::<2, 4>(v295);
											v298 = lo::<2, 4>(shr64(v295, (32u64 as u32) % 64));
											v299 = i82fc43593483e122(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v168, v191, v298, v296);
											(v308, v309, v310, v311) = (v168, v299, splat(if false { u32::MAX } else { 0 }), v20);
											'l37: loop {
												'b50: {
													v312 = any(&v308);
													if v312 {
														v317 = cne_r(v309, splat(4294967295u32 as u32));
														v318 = and_r(v308, v317);
														v319 = any(&v318);
														if v319 {
															v322 = i9fa694fcc31e43b4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v318, a1, v191, v233, a7, a8, a9, v309);
															v323 = v322;
															v324 = and_r(v318, v323);
															v325 = bsl_r(v324, splat(if true { u32::MAX } else { 0 }), v310);
															v326 = orr_r(v311, v324);
															v327 = bic_r(v318, v326);
															v328 = bic_r(v327, v166);
															v329 = any(&v328);
															if v329 {
																v332 = i71ce31f18d4ffd76(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v328, v191, v298, v296, v309);
																v333 = bsl_r(v328, v332, v309);
																(v308, v309, v310, v311) = (v328, v333, v325, v326);
																continue 'l37;
															} else {
																v314 = v325;
																break 'b50;
															}
														} else {
															v314 = v310;
															break 'b50;
														}
													} else {
														v314 = v310;
														break 'b50;
													}
												}
												if v169 {
													v336 = and_r(v314, splat(1));
													v340 = lda_u32(add64(a1, cat_w(add_r(a9, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v168);
													v346 = cne_r(v336, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v340.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
													v347 = bic_r(v168, v346);
													v348 = bsl_r(v347, splat(0u32 as u32), splat(1u32 as u32));
													v306 = v348;
													break 'b38;
												} else {
													v306 = splat(0u32 as u32);
													break 'b38;
												}
											}
										} else {
											v301 = iea3177bb4a93ff16(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v168, a1, v191, v233, a7, a8, a9);
											v302 = v301;
											v303 = bic_r(v168, v302);
											v304 = bsl_r(v303, splat(0u32 as u32), splat(1u32 as u32));
											v306 = v304;
											break 'b38;
										}
									}
									if v169 {
										'b60: {
											v351 = ceq_r(v306, splat(1u32 as u32));
											v354 = and_r(v351, ne64(a11, splat64(0u64 as u64)));
											v355 = and_r(v168, v354);
											v356 = any(&v355);
											if v356 {
												i4fecbe608e8c3c3b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v355, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
												break 'b60;
											} else {
												break 'b60;
											}
										}
										v362 = bsl_r(v168, v306, v167);
										v96 = v362;
										break 'b5;
									} else {
										v96 = v167;
										break 'b5;
									}
								} else {
									v96 = v167;
									break 'b5;
								}
							}
						}
					}
					v239 = lda_u32(add64(a1, cat_w(add_r(a9, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v168);
					v240 = id5e0deb1fc893898(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v168, a1, v191, v233, a7, a8, a9);
					v241 = lo::<2, 4>(v240);
					v243 = lo::<2, 4>(shr64(v240, (32u64 as u32) % 64));
					v244 = i82fc43593483e122(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v168, v191, v243, v241);
					(v251, v252, v253) = (v168, v244, splat(0u32 as u32));
					'l27: loop {
						'b36: {
							v254 = any(&v251);
							if v254 {
								v260 = cne_r(v252, splat(4294967295u32 as u32));
								v261 = and_r(v251, v260);
								v262 = any(&v261);
								if v262 {
									'b47: {
										v265 = i9fa694fcc31e43b4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v261, a1, v191, v233, a7, a8, a9, v252);
										v266 = v265;
										v267 = and_r(v261, v266);
										v268 = any(&v267);
										if v268 {
											'b53: {
												v272 = ne64(a11, splat64(0u64 as u64));
												v273 = and_r(v267, v272);
												v274 = any(&v273);
												if v274 {
													i4fecbe608e8c3c3b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v273, a7, a8, a11, add_r(a12, v253), splat((1i64 as i32) as u32), v239, v252);
													break 'b53;
												} else {
													break 'b53;
												}
											}
											v286 = bsl_r(v267, add_r(v253, splat(1u32 as u32)), v253);
											v277 = v286;
											break 'b47;
										} else {
											v277 = v253;
											break 'b47;
										}
									}
									v278 = bic_r(v261, v166);
									v279 = any(&v278);
									if v279 {
										v288 = i71ce31f18d4ffd76(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v278, v191, v243, v241, v252);
										v289 = bsl_r(v278, v288, v252);
										(v251, v252, v253) = (v278, v289, v277);
										continue 'l27;
									} else {
										v256 = v277;
										break 'b36;
									}
								} else {
									v256 = v253;
									break 'b36;
								}
							} else {
								v256 = v253;
								break 'b36;
							}
						}
						v257 = bsl_r(v168, v256, v167);
						v96 = v257;
						break 'b5;
					}
				} else {
					v96 = v167;
					break 'b5;
				}
			} else {
				v96 = splat(v105 as u32);
				break 'b5;
			}
		} else {
			v94 = icc055efe1c2d9221(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v38, v42, v47, v52, v57, v62, v67, v72, a8, a9, a10, v77, a12);
			v96 = v94;
			break 'b5;
		}
	}
	return v96;
}

/// `rows_init`, called.
pub(super) unsafe fn i5ca2c321ebeda21d(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>, a4: u32, a5: u32) {
	let mut v0: R<2>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v58: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				v22 = v21.wrapping_mul(776u32);
				v23 = add_r(a2, splat(v22 as u32));
				v24 = add_r(v23, splat(0u32 as u32));
				v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 2])));
				v29 = add64(a3, splat64((((v21 as u64)).wrapping_mul(4u64)) as u64));
				v30 = lda_u32(v29, v0);
				{ let i = words2(v24); stj_u32(v0, and_r(v30, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v33 = add_r(v23, splat(4u32 as u32));
				v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
				v36 = lda_u32(v29, v0);
				v38 = ceq_r(v36, splat(65540u32 as u32));
				v39 = bic_r(v0, v38);
				{ let i = words2(v33); stj_u32(v0, bsl_r(v39, splat((0i64 as i32) as u32), splat(((2147483648u32 as i32)) as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
	{ let i = words2(v45); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v49 = add_r(a1, splat(20u32 as u32));
	{ let i = words2(v49); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `consolidate_places_inner`, called.
pub(super) unsafe fn i5ca77f7b97874c5f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v80: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v141: R<4>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v177: R<4>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v200: R<4>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v216: R<4>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v222: R<4>;
	let mut v225: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v233: R<4>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(144896);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v112 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v66, v69, true);
				v114 = fla((cx.fp as u64).wrapping_add(147968), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(147968), &v99, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v99, 216);
				v117 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v119);
				v121 = fla((cx.fp as u64).wrapping_add(20180), 216);
				v122 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
				v123 = fla((cx.fp as u64).wrapping_add(35840), 64);
				if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v120, v122);
				v125 = fla((cx.fp as u64).wrapping_add(131072), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(131072), &v99, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v99, 64);
				v128 = (((v118 as u64)) as *const u32).read_unaligned();
				v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v128);
				v130 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v132 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v133 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v132);
				v134 = fla((cx.fp as u64).wrapping_add(128000), 64);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v136 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v138 = lda_u32(add64(v136, splat64(4u64 as u64)), v99);
				v139 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i00c8dd84ede31406(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, splat64(v133 as u64), v111, v138);
				v141 = fla((cx.fp as u64).wrapping_add(154112), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(154112), &v99, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v99, 104);
				v144 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
				v145 = fla((cx.fp as u64).wrapping_add(38168), 104);
				v146 = ld_u32(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 104);
				v147 = fla((cx.fp as u64).wrapping_add(38172), 104);
				v148 = ld_u32(((cx.fp as u64).wrapping_add(38172)) as *const u8, iota(0), 104);
				v150 = lda_u32(add64(v144, splat64(36u64 as u64)), v99);
				v152 = cne_r(v150, splat(0u32 as u32));
				v153 = bic_r(v99, v152);
				v154 = bsl_r(v153, v146, v148);
				v155 = fla((cx.fp as u64).wrapping_add(20152), 216);
				v156 = ld_u64(((cx.fp as u64).wrapping_add(20152)) as *const u8, iota(0), 216);
				v157 = iaeb14eca4664f5aa(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v156);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v159 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v161 = lda_u32(add64(v159, splat64(4u64 as u64)), v99);
				v164 = clt_r(v80, mul_r(v157, v161));
				v165 = and_r(v99, v164);
				v166 = any(&v165);
				if v166 {
					v169 = fla((cx.fp as u64).wrapping_add(45056), 480);
					ib5f0a2436a199448(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v165, v111, splat64(v129 as u64));
					v171 = fla((cx.fp as u64).wrapping_add(165376), 480);
					cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(165376), &v165, 480);
					i7f5922443b21f67e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v165, v111, splat64(v129 as u64), v169, v80);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v177 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v179 = lda_u32(add64(v177, splat64(0u64 as u64)), v99);
				v181 = clt_r(v80, v179);
				v182 = and_r(v99, v181);
				v183 = any(&v182);
				if v183 {
					ic02030e531a3378a(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v182, v111, v117, splat64(v129 as u64), v80);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v188 = fla((cx.fp as u64).wrapping_add(60416), 216);
				i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
				v190 = fla((cx.fp as u64).wrapping_add(143872), 216);
				cpyb((cx.fp as u64).wrapping_add(60416), (cx.fp as u64).wrapping_add(143872), &v99, 216);
				v192 = ld_u32(((cx.fp as u64).wrapping_add(60416)) as *const u8, iota(0), 216);
				v193 = fla((cx.fp as u64).wrapping_add(67328), 216);
				i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
				cpyb((cx.fp as u64).wrapping_add(67328), (cx.fp as u64).wrapping_add(143872), &v99, 216);
				v197 = ld_u32(((cx.fp as u64).wrapping_add(67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v198 = add_r(v192, v197);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v200 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v202 = lda_u32(add64(v200, splat64(4u64 as u64)), v99);
				v205 = clt_r(v80, mul_r(v198, v202));
				v206 = and_r(v99, v205);
				v207 = any(&v206);
				if v207 {
					v209 = fla((cx.fp as u64).wrapping_add(74240), 480);
					ib5f0a2436a199448(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v206, v111, splat64(v129 as u64));
					v211 = fla((cx.fp as u64).wrapping_add(165376), 480);
					cpyb((cx.fp as u64).wrapping_add(74240), (cx.fp as u64).wrapping_add(165376), &v206, 480);
					i90bd2822d63e6fbd(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v206, splat64(v129 as u64), v130, v209, v154, v80);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			v216 = fla((cx.fp as u64).wrapping_add(89600), 216);
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
			cpyb((cx.fp as u64).wrapping_add(89600), (cx.fp as u64).wrapping_add(143872), &v99, 216);
			v219 = ld_u32(((cx.fp as u64).wrapping_add(89600)) as *const u8, iota(0), 216);
			v220 = fla((cx.fp as u64).wrapping_add(96512), 480);
			ib5f0a2436a199448(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111, splat64(v129 as u64));
			v222 = fla((cx.fp as u64).wrapping_add(165376), 480);
			cpyb((cx.fp as u64).wrapping_add(96512), (cx.fp as u64).wrapping_add(165376), &v99, 480);
			v225 = ld_u32(((cx.fp as u64).wrapping_add(96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v229 = clt_r(v80, mul_r(v219, add_r(v225, splat(1u32 as u32))));
			v230 = and_r(v99, v229);
			v231 = any(&v230);
			if v231 {
				v233 = fla((cx.fp as u64).wrapping_add(111872), 480);
				ib5f0a2436a199448(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v230, v111, splat64(v129 as u64));
				cpyb((cx.fp as u64).wrapping_add(111872), (cx.fp as u64).wrapping_add(165376), &v230, 480);
				i2cd41345eadfdfc6(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v230, splat64(v129 as u64), v130, v233, v154, v80);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_retract_write_items_inner`, called.
pub(super) unsafe fn i5d058251f0ae2ecc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `clif_col_get`, called.
#[inline(never)]
pub(super) unsafe fn i5d0abb31dc3a68ba(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v9: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v66: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v87: R<4>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: bool;
	let mut v125: R<4>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v141: R<4>;
	let mut v142: bool;
	let mut v145: R<4>;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v159: R<4>;
	let mut v146: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v175: R<2>;
	let mut v160: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v181: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v214: R<2>;
	let mut v218: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v22 = (l64(a0)[first(&v4) & 7] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = cat_w(a3, R([vdupq_n_u32(0); 2]));
				v30 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]));
				v32 = add64(shrv64(v28, and_r(lo::<2, 4>(v30), splat(63))), splat64(1u64 as u64));
				v33 = { let w0 = l64(v32); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
				v35 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v33)));
				v41 = sub64(v28, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v35, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<2, 4>(v30), splat(63))));
				v42 = add_r(a2, v35);
				v43 = (18446744073709551614u64 as u32);
				v44 = add_r(v42, splat(v43 as u32));
				v45 = and_r(v44, splat(63u32 as u32));
				v48 = lo::<2, 4>(shrv64(v41, and_r(lo::<2, 4>(cat_w(v45, R([vdupq_n_u32(0); 2]))), splat(63))));
				v50 = add_r(R(core::array::from_fn(|r| vshlq_u32(v35.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v48);
				v52 = clt_r(v45, splat(32u32 as u32));
				v53 = bic_r(v4, v52);
				v56 = bsl_r(v53, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v44, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
				v58 = add_r(v56, splat(((18446744073709551615u64 as u32)) as u32));
				v60 = and_r((lo::<2, 4>(v41)), v58);
				v66 = lda_u64(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
				v71 = cne_r(and_r(ne64(and_r(v66, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v72 = and_r(v4, v71);
				v73 = bic_r(v4, v71);
				v74 = any(&v72);
				if v74 {
					v83 = i905467efb8796150(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v72, a0, add_r(a1, and_r((lo::<2, 4>(v66)), splat(v43 as u32))), v60);
					v84 = bsl_w(v72, v83, splat64(0u64 as u64));
					v87 = v84;
					break 'b6;
				} else {
					v87 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v88 = any(&v73);
			if v88 {
				'b13: {
					v92 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v73);
					v93 = i2438a872eb476190(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v73, a0, a1, a2, a3);
					v94 = bsl_r(v73, v93, splat(0u32 as u32));
					v98 = cne_r(and_r(ceq_r(v92, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
					v99 = and_r(v73, v98);
					v100 = bic_r(v73, v98);
					v101 = any(&v99);
					if v101 {
						'b16: {
							v106 = lda_u32(add64(a0, cat_w(v94, R([vdupq_n_u32(0); 2]))), v99);
							v107 = bsl_r(v99, v106, splat(0u32 as u32));
							v109 = bsl_w(v99, cat_w(v107, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
							v113 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v99);
							v114 = bsl_r(v99, v113, splat(0u32 as u32));
							v118 = cne_r(and_r(ceq_r(v114, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
							v119 = and_r(v99, v118);
							v120 = bic_r(v99, v118);
							v121 = bsl_w(v119, v109, splat64(0u64 as u64));
							v122 = any(&v120);
							if v122 {
								'b19: {
									v136 = cne_r(and_r(ceq_r(v114, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
									v137 = and_r(v120, v136);
									v138 = bic_r(v120, v136);
									v141 = bsl_w(v137, sx64(v107), splat64(0u64 as u64));
									v142 = any(&v138);
									if v142 {
										'b21: {
											v152 = bsl_r(v138, add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v114.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
											v155 = lda_u32(add64(a0, cat_w(v152, R([vdupq_n_u32(0); 2]))), v138);
											v156 = bsl_r(v138, v155, splat(0u32 as u32));
											if v142 {
												(v162, v163, v164, v165, v166) = (v138, splat(0u32 as u32), v156, splat(0u32 as u32), v9);
												'l20: loop {
													'b26: {
														v170 = cne_r(and_r(clt_r(v163, v164), splat(1)), splat((0i64 as i32) as u32));
														v171 = and_r(v162, v170);
														v172 = bic_r(v162, v170);
														v173 = any(&v171);
														if v173 {
															v181 = add_r(v163, R(core::array::from_fn(|r| vshlq_u32(sub_r(v164, v163).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
															v187 = lda_u32(add64(a0, cat_w(add_r(add_r(v152, R(core::array::from_fn(|r| vshlq_u32(v181.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v171);
															v189 = and_r(cle_r(v187, a3), splat(1));
															v190 = add_r(v181, splat(1u32 as u32));
															v192 = cne_r(v189, splat((0i64 as i32) as u32));
															v193 = bic_r(v171, v192);
															v194 = bsl_r(v193, v163, v190);
															v195 = bsl_r(v193, v181, v164);
															v196 = bsl_r(v171, v194, v163);
															v197 = bsl_r(v171, v195, v164);
															(v200, v201) = (v196, v197);
															break 'b26;
														} else {
															(v200, v201) = (v163, v164);
															break 'b26;
														}
													}
													v202 = bsl_r(v172, v200, v165);
													v203 = orr_r(v166, v172);
													v204 = bic_r(v162, v203);
													v205 = any(&v204);
													if v205 {
														(v162, v163, v164, v165, v166) = (v204, v200, v201, v202, v203);
														continue 'l20;
													} else {
														v175 = v202;
														break 'b21;
													}
												}
											} else {
												v175 = splat(0u32 as u32);
												break 'b21;
											}
										}
										if v142 {
											v214 = lda_u32(add64(a0, cat_w(add_r(add_r(v152, R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v138);
											v218 = bsl_w(v138, orr_r(shl64(cat_w(v214, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v109), v141);
											v159 = v218;
											break 'b19;
										} else {
											v159 = v141;
											break 'b19;
										}
									} else {
										v159 = v141;
										break 'b19;
									}
								}
								v160 = bsl_w(v120, v159, v121);
								v145 = v160;
								break 'b16;
							} else {
								v145 = v121;
								break 'b16;
							}
						}
						v146 = bsl_w(v99, v145, splat64(0u64 as u64));
						v125 = v146;
						break 'b13;
					} else {
						v125 = splat64(0u64 as u64);
						break 'b13;
					}
				}
				v128 = lda_u64(add64(a0, cat_w(v94, R([vdupq_n_u32(0); 2]))), v100);
				v130 = bsl_w(v73, bsl_w(v100, v128, v125), v87);
				v78 = v130;
				break 'b5;
			} else {
				v78 = v87;
				break 'b5;
			}
		} else {
			v76 = i8f710e8b2f2947a3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v22, a1, a2, a3);
			v78 = v76;
			break 'b5;
		}
	}
	return v78;
}

/// `replace_rows_header`'s chunk of every lane.
pub(super) unsafe fn i5d16838433ddbd52(cx: Cx) {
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
	i404131a6a37c1876(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `src_place_pass`, called.
pub(super) unsafe fn i5d3b17d5e831f20d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = ia190b81cdea7c9b2(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

/// `chains_finish_items`'s chunk of every lane.
pub(super) unsafe fn i5d63d8361048b3a5(cx: Cx) {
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
	i40617e3da3ed7064(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_xpasses_items_n`, called.
pub(super) unsafe fn i5d6e20a0fac01548(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	'b3: {
		v4 = k;
		v11 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v12 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, a1, a2, true);
		v14 = fla((cx.fp as u64).wrapping_add(59904), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(59904), &v4, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v4, 216);
		v17 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, v19);
		v21 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v22 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v23 = fla((cx.fp as u64).wrapping_add(23296), 64);
		if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, v20, v22);
		v25 = fla((cx.fp as u64).wrapping_add(43008), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(43008), &v4, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v4, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, v28);
		v30 = fla((cx.fp as u64).wrapping_add(39936), 64);
		cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v4, 64);
		v32 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
		v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v4);
		v36 = cne_r(v34, splat(0u32 as u32));
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v42 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v44 = lda_u32(add64(v42, splat64(0u64 as u64)), v37);
			v46 = lda_u32(add64(v40, splat64(24u64 as u64)), v37);
			v48 = clt_r(v46, v44);
			v49 = bic_r(v37, v48);
			v50 = bsl_r(v49, splat(0u32 as u32), v44);
			v51 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
			v52 = fla((cx.fp as u64).wrapping_add(25600), 216);
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v37, v11);
			v54 = fla((cx.fp as u64).wrapping_add(55808), 216);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(55808), &v37, 216);
			v56 = ld_u32(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 216);
			v57 = fla((cx.fp as u64).wrapping_add(32512), 216);
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v37, v11);
			cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(55808), &v37, 216);
			v61 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v62 = add_r(v56, v61);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v37, 64);
			v64 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v66 = lda_u32(add64(v64, splat64(4u64 as u64)), v37);
			v67 = mul_r(v62, v66);
			v69 = lda_u32(add64(v51, splat64(32u64 as u64)), v37);
			v71 = clt_r(v69, v67);
			v72 = bic_r(v37, v71);
			v75 = bsl_r(v37, add_r(v50, bsl_r(v72, splat(0u32 as u32), v67)), splat(0u32 as u32));
			v78 = v75;
			break 'b3;
		} else {
			v78 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v78;
}

/// `clif_t_hop`, called.
pub(super) unsafe fn i5d8db046ba0dd723(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v45: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add_r(a3, a4);
			v26 = add_r(a3, splat(1u32 as u32));
			v28 = clt_r(v25, v26);
			v29 = bic_r(v0, v28);
			v30 = bsl_r(v29, v25, v26);
			v35 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v37 = clt_r(v30, v35);
			v38 = bic_r(v0, v37);
			v39 = bsl_r(v38, v35, v30);
			v41 = clt_r(v39, v26);
			v42 = bic_r(v0, v41);
			v43 = bsl_r(v42, v39, v26);
			v47 = v43;
			break 'b3;
		} else {
			v45 = i1ffcb449ebb69a85(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3, a4);
			v47 = v45;
			break 'b3;
		}
	}
	return v47;
}

/// `names_of`, called.
pub(super) unsafe fn i5da8c18fdbdbf181(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<4>;
	let mut v23: R<4>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v50: R<4>;
	let mut v58: R<2>;
	'b3: {
		v0 = k;
		v8 = i4e059ede5928e9a4(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla((cx.fp as u64).wrapping_add(768), 56);
		v11 = fla((cx.fp as u64).wrapping_add(2560), 24);
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			i09fca59333c93440(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
			v19 = fla((cx.fp as u64).wrapping_add(7168), 24);
			cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(7168), &v0, 24);
			break 'b3;
		} else {
			ib27e6225865f0a65(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v12, a1);
			v23 = fla((cx.fp as u64).wrapping_add(7168), 24);
			cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(7168), &v0, 24);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64).wrapping_add(768), iota(0), 56), at((cx.fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v27 = fla((cx.fp as u64).wrapping_add(817), 56);
		v28 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words2(iota(0)); stj_u8(v0, and_r(orr_r(v28, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64).wrapping_add(817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v32 = fla((cx.fp as u64).wrapping_add(816), 56);
		v33 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v34 = v33;
		v35 = bic_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			'b9: {
				v38 = cge_r(v9, splat(51u32 as u32));
				v39 = v38;
				v40 = and_r(v35, v39);
				v41 = any(&v40);
				if v41 {
					v53 = i6a561802e401810b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, a0, a1);
					v54 = bsl_r(v40, v53, v38);
					v57 = v54;
					break 'b9;
				} else {
					v57 = v38;
					break 'b9;
				}
			}
			v58 = bsl_r(v35, v57, v33);
			v44 = v58;
			break 'b8;
		} else {
			v44 = v33;
			break 'b8;
		}
	}
	{ let i = words2(iota(0)); stj_u8(v0, and_r(v44, splat(1)), |j| (((cx.fp as u64).wrapping_add(816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v46 = fla((cx.fp as u64).wrapping_add(818), 56);
	v48 = i1bfa9519fc91a070(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words2(iota(0)); stj_u8(v0, and_r(v48, splat(1)), |j| (((cx.fp as u64).wrapping_add(818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v50 = fla((cx.fp as u64).wrapping_add(3584), 56);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `consolidate_ranks`'s chunk of every lane.
pub(super) unsafe fn i5dcf7cf7d5e4954e(cx: Cx) {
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
	ie789487115663401(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_arg`, called.
pub(super) unsafe fn i5df9e6b9d547ba13(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: i64) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v30: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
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
			v23 = fla((cx.fp as u64).wrapping_add(19968), 368);
			i16fc5ea172d86596(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = fla((cx.fp as u64).wrapping_add(63488), 368);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v0, 368);
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v0, 368);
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
									v79 = bsl_r(v71, eq64(v77, splat64(a5 as u64)), v69);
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

/// `cache_open_open`'s chunk of every lane.
pub(super) unsafe fn i5e303ca6a3934783(cx: Cx) {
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
	i7e8572641607d4e6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_of_key`, called.
pub(super) unsafe fn i5e311af68d4aa602(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u32) {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v21: u64;
	let mut v14: u64;
	let mut v18: u64;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v31: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a4)) {
			(v12, v13) = (0u32, 0u64);
			'l3: loop {
				v14 = (v12 as u64);
				v18 = (v13 | v14.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32));
				v19 = any(&v1);
				if v19 {
					v31 = v12.wrapping_add(1u32);
					if v19 {
						if ((v31 < a4)) {
							(v12, v13) = (v31, v18);
							continue 'l3;
						} else {
							v21 = v18;
							break 'b4;
						}
					} else {
						v21 = v18;
						break 'b4;
					}
				} else {
					v21 = v18;
					break 'b4;
				}
			}
		} else {
			v21 = 0u64;
			break 'b4;
		}
	}
	v22 = fla((cx.fp as u64).wrapping_add(6912), 368);
	i0b79773035184901(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v1, a0, a1, a2, a3, v21, a4);
	v24 = fla((cx.fp as u64).wrapping_add(61440), 368);
	cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(61440), &v1, 368);
	v26 = fla((cx.fp as u64).wrapping_add(18944), 368);
	cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(6912), &v1, 368);
	return ;
}

/// `wave_head_count`'s chunk of every lane.
pub(super) unsafe fn i5e3512d705f92f1f(cx: Cx) {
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
	i63cdc1cc7b26522a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_order`, called.
pub(super) unsafe fn i5e65e7ad03410ddc(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v59: R<4>;
	let mut v62: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v77: R<4>;
	let mut v80: R<2>;
	let mut v84: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v109: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<4>;
	let mut v181: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v138: bool;
	let mut v188: bool;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v190: R<4>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v133: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v210: u32;
	let mut v211: R<4>;
	let mut v215: R<4>;
	let mut v193: R<4>;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v333: bool;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v219: R<2>;
	let mut v226: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v176: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v228: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v357: bool;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v376: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v274: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v261: R<2>;
	let mut v282: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v290: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v300: R<2>;
	let mut v305: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v325: R<2>;
	v6 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v28 = (l64(a0)[first(&v6) & 7] as u64);
	v30 = eq64(a0, splat64(v28 as u64));
	v31 = bic_r(v6, v30);
	v32 = (l64(a1)[first(&v6) & 7] as u64);
	v34 = eq64(a1, splat64(v32 as u64));
	v35 = bic_r(v6, v34);
	v36 = orr_r(v31, v35);
	v37 = any(&v36);
	if v37 {
		'b6: {
			v40 = lda_u64(add64(a0, splat64(184u64 as u64)), v6);
			v41 = a1;
			v43 = sub64(v41, v40);
			v45 = lo::<2, 4>(({ let w0 = l64(v43); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }));
			v46 = add_r(v45, splat(40u32 as u32));
			v50 = lda_u32(add64(v40, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
			v51 = add_r(v45, splat(56u32 as u32));
			v55 = lda_u32(add64(v40, cat_w(add_r(v51, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
			v56 = add64(a0, splat64(340u64 as u64));
			v59 = cat_w(and_r(v46, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v62 = lda_u32(add64(v40, cat_w(v46, R([vdupq_n_u32(0); 2]))), v6);
			sta_u32(v56, v6, (lo::<2, 4>(add64(v59, mul64(sx64(v62), splat64((4i64 as i64) as u64))))));
			v69 = cne_r(v55, splat(0u32 as u32));
			v70 = and_r(v6, v69);
			v71 = any(&v70);
			if v71 {
				v77 = cat_w(and_r(v51, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
				v80 = lda_u32(add64(v40, cat_w(v51, R([vdupq_n_u32(0); 2]))), v70);
				v84 = lo::<2, 4>(add64(v77, mul64(sx64(v80), splat64((8i64 as i64) as u64))));
				(v107, v108) = (v70, splat(0u32 as u32));
				'l5: loop {
					'b13: {
						v109 = any(&v107);
						if v109 {
							'b16: {
								v111 = clt_r(v108, v55);
								v112 = v111;
								v113 = and_r(v107, v112);
								v114 = any(&v113);
								if v114 {
									v121 = lda_u64(add64(v40, cat_w(add_r(v84, mul_r(splat(8u32 as u32), v108)), R([vdupq_n_u32(0); 2]))), v113);
									v122 = i766b640bccf12b22(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v113, a0, 0u32);
									v124 = bsl_r(v113, lt64s(v121, v122), v111);
									v127 = v124;
									break 'b16;
								} else {
									v127 = v111;
									break 'b16;
								}
							}
							v128 = v127;
							v129 = and_r(v107, v128);
							v130 = any(&v129);
							if v130 {
								v133 = bsl_r(v129, add_r(v108, splat(1u32 as u32)), v108);
								(v107, v108) = (v129, v133);
								continue 'l5;
							} else {
								(v136, v137) = (v70, v108);
								break 'b13;
							}
						} else {
							(v136, v137) = (v70, v108);
							break 'b13;
						}
					}
					'l13: loop {
						'b27: {
							v138 = any(&v136);
							if v138 {
								'b32: {
									v154 = clt_r(v137, v55);
									v155 = v154;
									v156 = and_r(v136, v155);
									v157 = any(&v156);
									if v157 {
										v164 = lda_u64(add64(v40, cat_w(add_r(v84, mul_r(splat(8u32 as u32), v137)), R([vdupq_n_u32(0); 2]))), v156);
										v165 = i766b640bccf12b22(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v156, a0, 0u32);
										v167 = bsl_r(v156, eq64(v164, v165), v154);
										v170 = v167;
										break 'b32;
									} else {
										v170 = v154;
										break 'b32;
									}
								}
								v171 = v170;
								v172 = and_r(v136, v171);
								v173 = any(&v172);
								if v173 {
									v176 = bsl_r(v172, add_r(v137, splat(1u32 as u32)), v137);
									(v136, v137) = (v172, v176);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v141 = cgt_r(v108, splat(0u32 as u32));
						v142 = bic_r(v70, v141);
						v146 = bsl_r(v70, mul_r(bsl_r(v142, splat(0u32 as u32), sub_r(v108, splat(1u32 as u32))), splat(64u32 as u32)), splat(0u32 as u32));
						v147 = mul_r(v137, splat(64u32 as u32));
						v149 = clt_r(v147, v50);
						v150 = bic_r(v70, v149);
						v152 = bsl_r(v70, bsl_r(v150, v50, v147), v50);
						(v87, v88) = (v152, v146);
						break 'b6;
					}
				}
			} else {
				(v87, v88) = (v50, splat(0u32 as u32));
				break 'b6;
			}
		}
		'b15: {
			v90 = lda_u32(add64(a1, splat64(0u64 as u64)), v6);
			v91 = add_r(v45, splat(72u32 as u32));
			v95 = lda_u32(add64(v40, cat_w(add_r(v91, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
			v96 = cne_r(v95, splat(0u32 as u32));
			v97 = v96;
			v98 = and_r(v6, v97);
			v99 = add64(a0, splat64(304u64 as u64));
			v100 = lda_u32(v99, v98);
			v103 = and_r(v96, cge_r(v100, v90));
			v104 = and_r(v6, v103);
			v105 = any(&v104);
			if v105 {
				(v185, v186, v187) = (v104, splat(0u32 as u32), splat64(2685821657736338717u64 as u64));
				'l14: loop {
					'b30: {
						v188 = any(&v185);
						if v188 {
							v205 = clt_r(v186, v90);
							v206 = and_r(v185, v205);
							v207 = any(&v206);
							if v207 {
								v210 = (words2(v186)[first(&v206) & 7] as u32);
								v211 = i766b640bccf12b22(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v206, a0, v210);
								v215 = bsl_w(v206, mul64(eor_r(v187, v211), splat64(15485907386658061715u64 as u64)), v187);
								if v207 {
									v219 = bsl_r(v206, add_r(v186, splat(1u32 as u32)), v186);
									(v185, v186, v187) = (v206, v219, v215);
									continue 'l14;
								} else {
									v190 = v215;
									break 'b30;
								}
							} else {
								v190 = v187;
								break 'b30;
							}
						} else {
							v190 = v187;
							break 'b30;
						}
					}
					v193 = cat_w(and_r(v91, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 2]));
					v196 = lda_u32(add64(v40, cat_w(v91, R([vdupq_n_u32(0); 2]))), v104);
					v200 = lo::<2, 4>(add64(v193, mul64(sx64(v196), splat64((1i64 as i64) as u64))));
					v202 = lo::<2, 4>(shr64(v190, (56u64 as u32) % 64));
					(v222, v223, v224, v225) = (v104, v88, v87, v9);
					'l35: loop {
						'b47: {
							v226 = any(&v222);
							if v226 {
								v231 = clt_r(v223, v87);
								v232 = and_r(v222, v231);
								v233 = any(&v232);
								if v233 {
									'b57: {
										v239 = lda_u8(add64(v40, cat_w(add_r(v200, v223), R([vdupq_n_u32(0); 2]))), v232);
										v241 = ceq_r(v239, v202);
										v242 = v241;
										v243 = and_r(v232, v242);
										v244 = any(&v243);
										if v244 {
											v247 = ice8103cd6c7b2ed6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v243, a0, v223, v90);
											v249 = bsl_r(v243, ceq_r(v247, splat((0i64 as i32) as u32)), v241);
											v252 = v249;
											break 'b57;
										} else {
											v252 = v241;
											break 'b57;
										}
									}
									v253 = v252;
									v254 = and_r(v232, v253);
									v255 = bsl_r(v254, v223, v224);
									v256 = orr_r(v225, v254);
									v257 = bic_r(v232, v256);
									v258 = any(&v257);
									if v258 {
										v261 = bsl_r(v257, add_r(v223, splat(1u32 as u32)), v223);
										(v222, v223, v224, v225) = (v257, v261, v255, v256);
										continue 'l35;
									} else {
										v228 = v255;
										break 'b47;
									}
								} else {
									v228 = v224;
									break 'b47;
								}
							} else {
								v228 = v224;
								break 'b47;
							}
						}
						if v105 {
							'b64: {
								v265 = clt_r(v228, v87);
								v266 = and_r(v104, v265);
								v267 = any(&v266);
								if v267 {
									v270 = add_r(v228, splat(1u32 as u32));
									v271 = bsl_r(v266, v270, v228);
									(v280, v281) = (v266, v271);
									'l63: loop {
										'b71: {
											v282 = any(&v280);
											if v282 {
												v284 = clt_r(v281, v87);
												v285 = v284;
												v286 = and_r(v280, v285);
												v290 = lda_u8(add64(v40, cat_w(add_r(v200, v281), R([vdupq_n_u32(0); 2]))), v286);
												v294 = and_r(v284, ceq_r(v290, v202));
												v295 = and_r(v280, v294);
												v296 = any(&v295);
												if v296 {
													v300 = bsl_r(v295, add_r(v281, splat(1u32 as u32)), v281);
													(v280, v281) = (v295, v300);
													continue 'l63;
												} else {
													(v303, v304) = (v266, v281);
													break 'b71;
												}
											} else {
												(v303, v304) = (v266, v281);
												break 'b71;
											}
										}
										'l71: loop {
											v305 = any(&v303);
											if v305 {
												'b76: {
													v307 = cgt_r(v304, v270);
													v308 = v307;
													v309 = and_r(v303, v308);
													v310 = any(&v309);
													if v310 {
														v314 = ice8103cd6c7b2ed6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v309, a0, sub_r(v304, splat(1u32 as u32)), v90);
														v316 = bsl_r(v309, cne_r(v314, splat((0i64 as i32) as u32)), v307);
														v319 = v316;
														break 'b76;
													} else {
														v319 = v307;
														break 'b76;
													}
												}
												v320 = v319;
												v321 = and_r(v303, v320);
												v322 = any(&v321);
												if v322 {
													v325 = bsl_r(v321, sub_r(v304, splat(1u32 as u32)), v304);
													(v303, v304) = (v321, v325);
													continue 'l71;
												} else {
													v274 = v304;
													break 'b64;
												}
											} else {
												v274 = v304;
												break 'b64;
											}
										}
									}
								} else {
									v274 = v228;
									break 'b64;
								}
							}
							sta_u32(add64(a0, splat64(328u64 as u64)), v104, v228);
							sta_u32(add64(a0, splat64(332u64 as u64)), v104, v274);
							v181 = v104;
							break 'b15;
						} else {
							v181 = v9;
							break 'b15;
						}
					}
				}
			} else {
				v181 = v9;
				break 'b15;
			}
		}
		v182 = bic_r(v6, v181);
		v183 = any(&v182);
		if v183 {
			(v330, v331, v332) = (v182, v88, v87);
			'l31: loop {
				'b44: {
					v333 = any(&v330);
					if v333 {
						v336 = clt_r(v331, v332);
						v337 = and_r(v330, v336);
						v338 = any(&v337);
						if v338 {
							v342 = R(core::array::from_fn(|r| vshlq_u32(add_r(v331, v332).0[r], vdupq_n_s32(-1))));
							v343 = lda_u32(v99, v337);
							v344 = ice8103cd6c7b2ed6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v337, a0, v342, v343);
							v346 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v344.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v347 = and_r(v337, v346);
							v348 = bic_r(v337, v346);
							v350 = bsl_r(v347, add_r(v342, splat(1u32 as u32)), v331);
							v351 = bsl_r(v348, v342, v332);
							v352 = bic_r(v337, v181);
							(v330, v331, v332) = (v352, v350, v351);
							continue 'l31;
						} else {
							(v355, v356) = (v182, v331);
							break 'b44;
						}
					} else {
						(v355, v356) = (v182, v331);
						break 'b44;
					}
				}
				'l44: loop {
					'b56: {
						v357 = any(&v355);
						if v357 {
							'b60: {
								v364 = clt_r(v356, v50);
								v365 = v364;
								v366 = and_r(v355, v365);
								v367 = any(&v366);
								if v367 {
									v370 = lda_u32(v99, v366);
									v371 = ice8103cd6c7b2ed6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v366, a0, v356, v370);
									v373 = bsl_r(v366, ceq_r(v371, splat((0i64 as i32) as u32)), v364);
									v376 = v373;
									break 'b60;
								} else {
									v376 = v364;
									break 'b60;
								}
							}
							v377 = v376;
							v378 = and_r(v355, v377);
							v379 = any(&v378);
							if v379 {
								v382 = bsl_r(v378, add_r(v356, splat(1u32 as u32)), v356);
								v383 = bic_r(v378, v181);
								(v355, v356) = (v383, v382);
								continue 'l44;
							} else {
								break 'b56;
							}
						} else {
							break 'b56;
						}
					}
					sta_u32(add64(a0, splat64(328u64 as u64)), v182, v331);
					sta_u32(add64(a0, splat64(332u64 as u64)), v182, v356);
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		iff779ef3a9fa537a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v28, v32);
		return ;
	}
}

/// `row_before`, called.
pub(super) unsafe fn i5e6c37971422abc0(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v21: R<2>;
	let mut v51: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v11 = false;
	(v13, v14, v15, v16) = (v1, splat(0u32 as u32), splat(if v11 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v17 = any(&v13);
			if v17 {
				v25 = lda_u32(add64(a0, splat64(56u64 as u64)), v13);
				v27 = clt_r(v14, v25);
				v28 = and_r(v13, v27);
				v29 = any(&v28);
				if v29 {
					v33 = lda_u64(add64(a0, splat64(24u64 as u64)), v28);
					v36 = lda_u8(add64(v33, cat_w(v14, R([vdupq_n_u32(0); 2]))), v28);
					v37 = v36;
					v38 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v28, a0, a1, v37);
					v39 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v28, a2, a3, v37);
					v41 = ne64(v38, v39);
					v42 = and_r(v28, v41);
					v44 = bsl_r(v42, lt64s(v38, v39), v15);
					v45 = orr_r(v16, v42);
					v46 = bic_r(v28, v45);
					v47 = any(&v46);
					if v47 {
						v51 = bsl_r(v46, add_r(v14, splat(1u32 as u32)), v14);
						(v13, v14, v15, v16) = (v46, v51, v44, v45);
						continue 'l1;
					} else {
						(v19, v20) = (v45, v44);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v1, v19);
		return bsl_r(v21, splat(if false { u32::MAX } else { 0 }), v20);
	}
}

/// `uglycl_gate_run_inner`, called.
pub(super) unsafe fn i5e6e5c119c6cc815(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v36: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v116: u32;
	let mut v118: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v141: R<2>;
	let mut v128: u32;
	let mut v130: u32;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v148: bool;
	let mut v383: u64;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v218: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v233: R<2>;
	let mut v235: R<4>;
	let mut v236: R<4>;
	let mut v240: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v319: R<4>;
	let mut v323: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v317: bool;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v271: R<4>;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v285: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v359: R<2>;
	let mut v360: R<4>;
	let mut v364: R<4>;
	let mut v365: R<2>;
	let mut v369: R<2>;
	let mut v370: u32;
	let mut v371: u32;
	let mut v372: u32;
	let mut v373: u32;
	let mut v355: R<2>;
	let mut v356: R<2>;
	v5 = k;
	v36 = R([vdupq_n_u32(0); 2]);
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v5, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v5, v102);
		v104 = bic_r(v5, v103);
		v105 = any(&v104);
		if v105 {
			'b13: {
				v116 = (((v74 as u64)) as *const u32).read_unaligned();
				v118 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v120 = 320u32.wrapping_add(4u32.wrapping_mul(v116));
				v122 = (((v82.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				if ((v120 > v122)) {
					v141 = splat(4u32 as u32);
					break 'b13;
				} else {
					v128 = 320u32.wrapping_add(4u32.wrapping_mul(v118));
					v130 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v128 > v130)) {
						v141 = splat(4u32 as u32);
						break 'b13;
					} else {
						v135 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v104, v57, v135);
						v138 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v104, v57, v138);
						(v143, v144, v145, v146, v147) = (v104, splat(0u32 as u32), splat(0u32 as u32), v36, splat(0u32 as u32));
						'l18: loop {
							v148 = any(&v143);
							if v148 {
								v151 = clt_r(v144, splat(v116 as u32));
								v152 = and_r(v143, v151);
								v153 = any(&v152);
								if v153 {
									'b29: {
										v157 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v144));
										v160 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v152, v157), 1);
										v161 = ceq_r(v160, splat(1u32 as u32));
										v162 = ceq_r(v160, splat(2u32 as u32));
										v163 = orr_r(v161, v162);
										v164 = ceq_r(v160, splat(3u32 as u32));
										v166 = orr_r(v163, v164);
										v167 = and_r(v152, v166);
										v168 = any(&v167);
										if v168 {
											v171 = add_r(v144, splat(1u32 as u32));
											v173 = cge_r(v171, splat(v116 as u32));
											v174 = and_r(v167, v173);
											v175 = bsl_r(v174, splat(2u32 as u32), v145);
											v176 = orr_r(v146, v174);
											v177 = bic_r(v167, v176);
											v178 = bic_r(v177, v103);
											v179 = any(&v178);
											if v179 {
												'b36: {
													v193 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v171));
													v196 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v178, v193), 1);
													v198 = bsl_r(v178, add_r(v144, splat(2u32 as u32)), v144);
													v199 = v164;
													v200 = and_r(v178, v199);
													v201 = bic_r(v178, v199);
													v202 = any(&v200);
													if v202 {
														v206 = ceq_r(v147, splat(0u32 as u32));
														v207 = and_r(v200, v206);
														v208 = bsl_r(v207, splat(3u32 as u32), v175);
														v209 = orr_r(v176, v207);
														v210 = bic_r(v200, v209);
														v211 = bic_r(v210, v103);
														v212 = any(&v211);
														if v212 {
															v221 = bsl_r(v211, sub_r(v147, splat(1u32 as u32)), v147);
															v223 = cge_r(v196, splat(v118 as u32));
															v224 = and_r(v211, v223);
															v225 = bsl_r(v224, splat(4u32 as u32), v208);
															v226 = orr_r(v209, v224);
															v227 = bic_r(v211, v226);
															v228 = bic_r(v227, v103);
															v229 = any(&v228);
															if v229 {
																v233 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v196));
																v235 = add64(splat64(v139 as u64), cat_w(v233, R([vdupq_n_u32(0); 2])));
																v236 = fla((cx.fp as u64).wrapping_add(21248), 64);
																v240 = lda_u32(add64(v236, mul64(cat_w(v221, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v228);
																{ let i = words2(v233); stj_u32(v228, v240, |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																(v215, v216, v217) = (v221, v225, v226);
																break 'b36;
															} else {
																(v215, v216, v217) = (v221, v225, v226);
																break 'b36;
															}
														} else {
															(v215, v216, v217) = (v147, v208, v209);
															break 'b36;
														}
													} else {
														(v215, v216, v217) = (v147, v175, v176);
														break 'b36;
													}
												}
												'b49: {
													v218 = any(&v201);
													if v218 {
														v245 = ceq_r(v215, splat(16u32 as u32));
														v246 = and_r(v201, v245);
														v247 = bsl_r(v246, splat(3u32 as u32), v216);
														v248 = orr_r(v217, v246);
														v249 = bic_r(v201, v248);
														v250 = bic_r(v249, v103);
														v251 = any(&v250);
														if v251 {
															v262 = and_r(v162, cge_r(v196, splat(v118 as u32)));
															v263 = and_r(v250, v262);
															v264 = bsl_r(v263, splat(4u32 as u32), v247);
															v265 = orr_r(v248, v263);
															v266 = bic_r(v250, v265);
															v267 = bic_r(v266, v103);
															v268 = any(&v267);
															if v268 {
																v271 = fla((cx.fp as u64).wrapping_add(21248), 64);
																v274 = add64(v271, mul64(cat_w(v215, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v275 = v161;
																v276 = bic_r(v267, v275);
																v278 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v196));
																v281 = ld_u32(base_on(&v276, 0u64.wrapping_add((v139 as u64))), ix_on(v276, v278), 1);
																sta_u32(v274, v267, bsl_r(v276, v281, v196));
																v285 = bsl_r(v267, add_r(v215, splat(1u32 as u32)), v215);
																(v254, v255, v256) = (v265, v285, v264);
																break 'b49;
															} else {
																(v254, v255, v256) = (v265, v215, v264);
																break 'b49;
															}
														} else {
															(v254, v255, v256) = (v248, v215, v247);
															break 'b49;
														}
													} else {
														(v254, v255, v256) = (v217, v215, v216);
														break 'b49;
													}
												}
												v257 = bic_r(v178, v254);
												v258 = bic_r(v257, v103);
												(v182, v183, v184, v185, v186) = (v254, v258, v198, v255, v256);
												break 'b29;
											} else {
												(v182, v183, v184, v185, v186) = (v176, v36, v144, v147, v175);
												break 'b29;
											}
										} else {
											(v182, v183, v184, v185, v186) = (v146, v36, v144, v147, v145);
											break 'b29;
										}
									}
									'b39: {
										v187 = bic_r(v152, v182);
										v188 = bic_r(v187, v183);
										v189 = bic_r(v188, v103);
										v190 = any(&v189);
										if v190 {
											'b46: {
												v289 = bsl_r(v189, add_r(v184, splat(1u32 as u32)), v184);
												v291 = ceq_r(v160, splat(19u32 as u32));
												v292 = and_r(v189, v291);
												v293 = bic_r(v189, v291);
												v294 = any(&v292);
												if v294 {
													v305 = ceq_r(v185, splat(0u32 as u32));
													v306 = and_r(v292, v305);
													v307 = bsl_r(v306, splat(3u32 as u32), v186);
													v308 = orr_r(v182, v306);
													v309 = bic_r(v292, v308);
													v310 = bic_r(v309, v183);
													v311 = bic_r(v310, v103);
													v312 = any(&v311);
													if v312 {
														v319 = fla((cx.fp as u64).wrapping_add(21248), 64);
														v323 = add64(v319, mul64(cat_w(sub_r(v185, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v324 = lda_u32(v323, v311);
														v326 = ceq_r(v324, splat(0u32 as u32));
														v327 = bic_r(v311, v326);
														sta_u32(v323, v311, bsl_r(v327, splat(0u32 as u32), splat(1u32 as u32)));
														(v315, v316) = (v307, v308);
														break 'b46;
													} else {
														(v315, v316) = (v307, v308);
														break 'b46;
													}
												} else {
													(v315, v316) = (v186, v182);
													break 'b46;
												}
											}
											v317 = any(&v293);
											if v317 {
												'b58: {
													v332 = cge_r(v160, splat(4u32 as u32));
													v335 = and_r(v332, cle_r(v160, splat(18u32 as u32)));
													v336 = and_r(v293, v335);
													v337 = bic_r(v293, v335);
													v338 = any(&v336);
													if v338 {
														v342 = clt_r(v185, splat(2u32 as u32));
														v343 = and_r(v336, v342);
														v344 = bsl_r(v343, splat(3u32 as u32), v315);
														v345 = orr_r(v316, v343);
														v346 = bic_r(v336, v345);
														v347 = bic_r(v346, v183);
														v348 = bic_r(v347, v103);
														v349 = any(&v348);
														if v349 {
															v359 = bsl_r(v348, sub_r(v185, splat(1u32 as u32)), v185);
															v360 = fla((cx.fp as u64).wrapping_add(21248), 64);
															v364 = add64(v360, mul64(cat_w(sub_r(v359, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v365 = lda_u32(v364, v348);
															v369 = lda_u32(add64(v360, mul64(cat_w(v359, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v348);
															v370 = (words2(v160)[first(&v348) & 7] as u32);
															v371 = (words2(v365)[first(&v348) & 7] as u32);
															v372 = (words2(v369)[first(&v348) & 7] as u32);
															v373 = i09fb556f5acf3d7f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v348, v370, v371, v372);
															sta_u32(v364, v348, splat(v373 as u32));
															(v352, v353, v354) = (v344, v345, v359);
															break 'b58;
														} else {
															(v352, v353, v354) = (v344, v345, v185);
															break 'b58;
														}
													} else {
														(v352, v353, v354) = (v315, v316, v185);
														break 'b58;
													}
												}
												v355 = bsl_r(v337, splat(1u32 as u32), v352);
												v356 = orr_r(v353, v337);
												(v297, v298, v299, v300) = (v356, v289, v355, v354);
												break 'b39;
											} else {
												(v297, v298, v299, v300) = (v316, v289, v315, v185);
												break 'b39;
											}
										} else {
											(v297, v298, v299, v300) = (v182, v184, v186, v185);
											break 'b39;
										}
									}
									v301 = bic_r(v152, v297);
									v302 = bic_r(v301, v103);
									(v143, v144, v145, v146, v147) = (v302, v298, v299, v297, v300);
									continue 'l18;
								} else {
									v141 = v145;
									break 'b13;
								}
							} else {
								v141 = v145;
								break 'b13;
							}
						}
					}
				}
			}
			if v105 {
				v378 = cne_r(v141, splat(0u32 as u32));
				v379 = and_r(v104, v378);
				v380 = any(&v379);
				if v380 {
					v383 = v82.wrapping_add(360u64);
					(((v383 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v141))[last(&v379)] as u32));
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
	}
}

