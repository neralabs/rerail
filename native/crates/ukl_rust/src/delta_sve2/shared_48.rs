//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wv_outputs`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i961cbe3ba97d63ff(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>, a8: R<2>, a9: R<2>, a10: u32, a11: R<4>, a12: R<2>) -> R<2> {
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
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v199: u64;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: u64;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: u64;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: u64;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v222: R<4>;
	let mut v226: R<4>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v260: R<2>;
	let mut v298: R<4>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v261: R<2>;
	let mut v315: bool;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v281: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v317: R<2>;
	let mut v353: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v342: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v364: R<2>;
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
				v86 = lda_u32_o(add64(a1, cat_w(a9, R([vdupq_n_u32(0); 2]))), v6);
				v87 = ceq_r(v86, splat(6u32 as u32));
				v90 = orr_r(v87, ceq_r(v86, splat(8u32 as u32)));
				v91 = and_r(v6, v90);
				v92 = any(&v91);
				if v92 {
					v99 = ne64(a11, splat64(0u64 as u64));
					v100 = and_r(v91, v99);
					v101 = any(&v100);
					if v101 {
						id4286dacb726849c(cx, fp.wrapping_add(33280), v100, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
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
					v120 = lda_u32_o(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v113, a8), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v106);
					v122 = lda_u32_o(add64(a1, splat64(488u64 as u64)), v106);
					v127 = lda_u32_o(add64(a1, cat_w(add_r(v122, mul_r(splat(4u32 as u32), v120)), R([vdupq_n_u32(0); 2]))), v106);
					v131 = lda_u32_o(add64(a1, cat_w(add_r(v127, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v106);
					v133 = cne_r(v131, splat(0u32 as u32));
					v134 = and_r(v106, v133);
					v135 = any(&v134);
					if v135 {
						'b16: {
							v138 = fla((fp as u64).wrapping_add(41728), 288);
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
								iec83d4b63223449c(cx, fp.wrapping_add(60416), v134, a0, a1, a4, a7, a8, a6, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
								v172 = fla((fp as u64).wrapping_add(79872), 288);
								cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(79872), &v134, 288);
								break 'b16;
							} else {
								if3dae36106848bb6(cx, fp.wrapping_add(60416), v134, v139, v143, v148, v153, a8, v158, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
								v176 = fla((fp as u64).wrapping_add(79872), 288);
								cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(79872), &v134, 288);
								break 'b16;
							}
						}
						v179 = fla((fp as u64).wrapping_add(51200), 288);
						cpyb((fp as u64).wrapping_add(51200), (fp as u64).wrapping_add(41728), &v134, 288);
						v181 = fla((fp as u64).wrapping_add(10240), 288);
						cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(51200), &v134, 288);
						v183 = ia4b3a22bcf687995(cx, fp.wrapping_add(33280), v134, v181, a5, a9, a11, a12);
						v184 = bsl_r(v134, v183, splat(v105 as u32));
						v185 = orr_r(v104, v134);
						(v166, v167) = (v185, v184);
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
						v187 = lda_u32(v112, v168);
						v194 = lda_u32_o(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v187, a8), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v168);
						v195 = fla((fp as u64).wrapping_add(19712), 176);
						v197 = lda_u64_o(add64(a6, splat64(24u64 as u64)), v168);
						v198 = fla((fp as u64).wrapping_add(25344), 176);
						v199 = (l64(a0)[first(&v168) & 7] as u64);
						v201 = eq64(a0, splat64(v199 as u64));
						v202 = bic_r(v168, v201);
						v203 = (l64(a2)[first(&v168) & 7] as u64);
						v205 = eq64(a2, splat64(v203 as u64));
						v206 = bic_r(v168, v205);
						v207 = orr_r(v202, v206);
						v208 = (l64(a3)[first(&v168) & 7] as u64);
						v210 = eq64(a3, splat64(v208 as u64));
						v211 = bic_r(v168, v210);
						v212 = orr_r(v207, v211);
						v213 = (l64(v197)[first(&v168) & 7] as u64);
						v215 = eq64(v197, splat64(v213 as u64));
						v216 = bic_r(v168, v215);
						v217 = orr_r(v212, v216);
						v218 = any(&v217);
						if v218 {
							ib92fdcf084f37d83(cx, fp.wrapping_add(33280), v168, a0, a2, v194, a3, v197);
							v222 = fla((fp as u64).wrapping_add(51200), 176);
							cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(51200), &v168, 176);
							break 'b21;
						} else {
							ie058e560c3fe1557(cx, fp.wrapping_add(33280), v168, splat64(v199 as u64), splat64(v203 as u64), v194, v208, v213);
							v226 = fla((fp as u64).wrapping_add(51200), 176);
							cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(51200), &v168, 176);
							break 'b21;
						}
					}
					'b24: {
						cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(25344), &v168, 176);
						v236 = lda_u64_o(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v194), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v168);
						v237 = v236;
						if ((a10 == 1u32)) {
							break 'b24;
						} else {
							if ((a10 == 2u32)) {
								break 'b24;
							} else {
								if v169 {
									'b38: {
										if ((a10 == 3u32)) {
											v298 = i6da76d7d48b479dc(cx, fp.wrapping_add(33280), v168, a1, v195, v237, a7, a8, a9);
											v299 = lo::<2, 4>(v298);
											v301 = lo::<2, 4>(shr64(v298, (32u64 as u32) % 64));
											v302 = i597cc8a8bb525280(cx, fp.wrapping_add(33280), v168, v195, v301, v299);
											(v311, v312, v313, v314) = (v168, v302, splat(if false { u32::MAX } else { 0 }), v20);
											'l37: loop {
												'b50: {
													v315 = any(&v311);
													if v315 {
														v320 = cne_r(v312, splat(4294967295u32 as u32));
														v321 = and_r(v311, v320);
														v322 = any(&v321);
														if v322 {
															v325 = i78e13bf6ca64a933(cx, fp.wrapping_add(33280), v321, a1, v195, v237, a7, a8, a9, v312);
															v326 = v325;
															v327 = and_r(v321, v326);
															v328 = bsl_r(v327, splat(if true { u32::MAX } else { 0 }), v313);
															v329 = orr_r(v314, v327);
															v330 = bic_r(v321, v329);
															v331 = bic_r(v330, v166);
															v332 = any(&v331);
															if v332 {
																v335 = i3c53b99fe4ddf027(cx, fp.wrapping_add(33280), v331, v195, v301, v299, v312);
																(v311, v312, v313, v314) = (v331, v335, v328, v329);
																continue 'l37;
															} else {
																v317 = v328;
																break 'b50;
															}
														} else {
															v317 = v313;
															break 'b50;
														}
													} else {
														v317 = v313;
														break 'b50;
													}
												}
												if v169 {
													v338 = and_r(v317, splat(1));
													v342 = lda_u32_o(add64(a1, cat_w(add_r(a9, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v168);
													v348 = cne_r(v338, and_r(cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v342.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
													v349 = bic_r(v168, v348);
													v350 = bsl_r(v349, splat(0u32 as u32), splat(1u32 as u32));
													v309 = v350;
													break 'b38;
												} else {
													v309 = splat(0u32 as u32);
													break 'b38;
												}
											}
										} else {
											v304 = i3b15caf52a4dfc85(cx, fp.wrapping_add(33280), v168, a1, v195, v237, a7, a8, a9);
											v305 = v304;
											v306 = bic_r(v168, v305);
											v307 = bsl_r(v306, splat(0u32 as u32), splat(1u32 as u32));
											v309 = v307;
											break 'b38;
										}
									}
									if v169 {
										'b60: {
											v353 = ceq_r(v309, splat(1u32 as u32));
											v356 = and_r(v353, ne64(a11, splat64(0u64 as u64)));
											v357 = and_r(v168, v356);
											v358 = any(&v357);
											if v358 {
												id4286dacb726849c(cx, fp.wrapping_add(33280), v357, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
												break 'b60;
											} else {
												break 'b60;
											}
										}
										v364 = bsl_r(v168, v309, v167);
										v96 = v364;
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
					v243 = lda_u32_o(add64(a1, cat_w(add_r(a9, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v168);
					v244 = i6da76d7d48b479dc(cx, fp.wrapping_add(33280), v168, a1, v195, v237, a7, a8, a9);
					v245 = lo::<2, 4>(v244);
					v247 = lo::<2, 4>(shr64(v244, (32u64 as u32) % 64));
					v248 = i597cc8a8bb525280(cx, fp.wrapping_add(33280), v168, v195, v247, v245);
					(v255, v256, v257) = (v168, v248, splat(0u32 as u32));
					'l27: loop {
						'b36: {
							v258 = any(&v255);
							if v258 {
								v264 = cne_r(v256, splat(4294967295u32 as u32));
								v265 = and_r(v255, v264);
								v266 = any(&v265);
								if v266 {
									'b47: {
										v269 = i78e13bf6ca64a933(cx, fp.wrapping_add(33280), v265, a1, v195, v237, a7, a8, a9, v256);
										v270 = v269;
										v271 = and_r(v265, v270);
										v272 = any(&v271);
										if v272 {
											'b53: {
												v276 = ne64(a11, splat64(0u64 as u64));
												v277 = and_r(v271, v276);
												v278 = any(&v277);
												if v278 {
													id4286dacb726849c(cx, fp.wrapping_add(33280), v277, a7, a8, a11, add_r(a12, v257), splat((1i64 as i32) as u32), v243, v256);
													break 'b53;
												} else {
													break 'b53;
												}
											}
											v290 = bsl_r(v271, add_r(v257, splat(1u32 as u32)), v257);
											v281 = v290;
											break 'b47;
										} else {
											v281 = v257;
											break 'b47;
										}
									}
									v282 = bic_r(v265, v166);
									v283 = any(&v282);
									if v283 {
										v292 = i3c53b99fe4ddf027(cx, fp.wrapping_add(33280), v282, v195, v247, v245, v256);
										(v255, v256, v257) = (v282, v292, v281);
										continue 'l27;
									} else {
										v260 = v281;
										break 'b36;
									}
								} else {
									v260 = v257;
									break 'b36;
								}
							} else {
								v260 = v257;
								break 'b36;
							}
						}
						v261 = bsl_r(v168, v260, v167);
						v96 = v261;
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
			v94 = i9b63a6d6c8528459(cx, fp.wrapping_add(0), v6, v38, v42, v47, v52, v57, v62, v67, v72, a8, a9, a10, v77, a12);
			v96 = v94;
			break 'b5;
		}
	}
	return v96;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i962e2e52bb33fbc9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v55: u32;
	'b4: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a1)[first(&v1) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a2)[first(&v1) & 7] as u64);
		v21 = eq64(a2, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i491e8428a7f92113(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3);
			v28 = lo::<2, 4>(shr64(v26, (32u64 as u32) % 64));
			v29 = lo::<2, 4>(v26);
			v30 = icb81523e1dbb6364(cx, fp.wrapping_add(3072), v1, a0, v28, splat(0u32 as u32), 4u32);
			v31 = lo::<2, 4>(v30);
			(v37, v38, v39) = (v1, 1u32, v31);
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v43 = cle_r(splat(v38 as u32), v29);
					v44 = and_r(v37, v43);
					v45 = any(&v44);
					if v45 {
						v50 = i2905ec87084f0a3b(cx, fp.wrapping_add(3072), v44, a0, a1, a2, v28, splat(v38 as u32), 1u32, 2u32, add_r(sub_r(a3, v29), splat(v38 as u32)));
						v52 = bsl_r(v44, add_r(v39, v50), v39);
						if v45 {
							v55 = v38.wrapping_add(1u32);
							(v37, v38, v39) = (v44, v55, v52);
							continue 'l3;
						} else {
							v35 = v52;
							break 'b4;
						}
					} else {
						v35 = v39;
						break 'b4;
					}
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i26590a09f0aae2f2(cx, fp.wrapping_add(0), v1, v10, v14, v19, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i96307319fb8099c6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v20: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v37: R<2>;
	let mut v46: bool;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v66: R<2>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v154: R<4>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v164: bool;
	let mut v107: bool;
	let mut v137: u32;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v166: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v122: R<4>;
	let mut v125: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v167: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v189: R<2>;
	let mut v190: u32;
	let mut v191: R<2>;
	let mut v185: R<2>;
	let mut v192: bool;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v194: R<2>;
	let mut v288: R<2>;
	let mut v212: u32;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v231: R<4>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v248: R<2>;
	let mut v252: R<4>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v271: bool;
	let mut v285: u32;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v282: R<2>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = ceq_r(a5, splat(4294967295u32 as u32));
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43, v44, v45) = (v32, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v46 = any(&v39);
					if v46 {
						v54 = add_r(a1, splat(8u32 as u32));
						v57 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v39, v54), 1);
						v58 = clt_r(splat(v40 as u32), v57);
						v61 = and_r(v58, clt_r(v41, splat(2u32 as u32)));
						v62 = and_r(v39, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v66 = i4c5e9a09f27d836d(cx, fp.wrapping_add(37376), v62, v28, a2, v40);
								v69 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v40)));
								v70 = add_r(a1, splat(v69 as u32));
								v73 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v62, v70), 1);
								v74 = ceq_r(v66, splat(4294967295u32 as u32));
								v75 = cne_r(v73, splat(1u32 as u32));
								v77 = and_r(v75, cne_r(v73, splat(4u32 as u32)));
								v81 = orr_r(v74, and_r(v77, cne_r(v73, splat(5u32 as u32))));
								v82 = and_r(v62, v81);
								v83 = bic_r(v62, v82);
								v84 = bic_r(v83, v31);
								v85 = any(&v84);
								if v85 {
									'b18: {
										v89 = ceq_r(v73, splat(1u32 as u32));
										v90 = and_r(v84, v89);
										v91 = bic_r(v84, v89);
										v92 = any(&v90);
										if v92 {
											v103 = i6640f549957e97fb(cx, fp.wrapping_add(37376), v90, a0, v28, a2, a3, a4, v40);
											v106 = v103;
											break 'b18;
										} else {
											v106 = splat64(v20 as u64);
											break 'b18;
										}
									}
									'b28: {
										v107 = any(&v91);
										if v107 {
											v109 = add_r(v70, splat(8u32 as u32));
											v112 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v109), 1);
											v113 = cat_w(v112, R([vdupq_n_u32(0); 2]));
											v114 = add_r(v70, splat(12u32 as u32));
											v117 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v114), 1);
											v122 = bsl_w(v91, orr_r(v113, shl64(cat_w(v117, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v106);
											v125 = v122;
											break 'b28;
										} else {
											v125 = v106;
											break 'b28;
										}
									}
									v127 = ceq_r(v41, splat(0u32 as u32));
									v128 = and_r(v84, v127);
									v129 = bic_r(v84, v127);
									v130 = bsl_r(v128, v66, v42);
									v131 = bsl_w(v128, v125, v43);
									v132 = bsl_r(v129, v66, v44);
									v133 = bsl_w(v129, v125, v45);
									v135 = bsl_r(v84, add_r(v41, splat(1u32 as u32)), v41);
									(v95, v96, v97, v98, v99) = (v135, v130, v131, v132, v133);
									break 'b16;
								} else {
									(v95, v96, v97, v98, v99) = (v41, v42, v43, v44, v45);
									break 'b16;
								}
							}
							v100 = bic_r(v62, v31);
							v101 = any(&v100);
							if v101 {
								v137 = v40.wrapping_add(1u32);
								(v39, v40, v41, v42, v43, v44, v45) = (v100, v137, v95, v96, v97, v98, v99);
								continue 'l3;
							} else {
								(v48, v49, v50, v51, v52) = (v95, v96, v98, v97, v99);
								break 'b9;
							}
						} else {
							(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
							break 'b9;
						}
					} else {
						(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
						break 'b9;
					}
				}
				if v33 {
					v140 = fla((fp as u64).wrapping_add(11776), 368);
					v141 = fla((fp as u64).wrapping_add(23552), 368);
					i132e64be3254b9d7(cx, fp.wrapping_add(37376), v32, a0, a5);
					v143 = fla((fp as u64).wrapping_add(55296), 368);
					cpyb((fp as u64).wrapping_add(23552), (fp as u64).wrapping_add(55296), &v32, 368);
					cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23552), &v32, 368);
					v146 = fla((fp as u64).wrapping_add(12080), 368);
					stj_u32(v32, v48, |j| (((fp as u64).wrapping_add(12080)).wrapping_add(j as u64 * 368)) as *mut u8);
					v148 = fla((fp as u64).wrapping_add(12056), 368);
					v149 = cat_w(v49, R([vdupq_n_u32(0); 2]));
					stj_u64(v32, orr_r(v149, shl64(cat_w(v50, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12056)).wrapping_add(j as u64 * 368)) as *mut u8);
					v154 = fla((fp as u64).wrapping_add(12040), 368);
					stj_u64(v32, v51, |j| (((fp as u64).wrapping_add(12040)).wrapping_add(j as u64 * 368)) as *mut u8);
					v156 = fla((fp as u64).wrapping_add(12048), 368);
					stj_u64(v32, v52, |j| (((fp as u64).wrapping_add(12048)).wrapping_add(j as u64 * 368)) as *mut u8);
					v158 = i73415103991219ca(cx, fp.wrapping_add(37376), v32, v140);
					(v161, v162, v163) = (v32, v158, splat(4294967295u32 as u32));
					'l17: loop {
						'b27: {
							v164 = any(&v161);
							if v164 {
								v170 = cne_r(v162, splat(4294967295u32 as u32));
								v171 = and_r(v161, v170);
								v172 = any(&v171);
								if v172 {
									'b32: {
										v176 = cge_r(v162, v163);
										v177 = and_r(v171, v176);
										v178 = bic_r(v171, v177);
										v179 = bic_r(v178, v31);
										v180 = any(&v179);
										if v180 {
											(v189, v190, v191) = (v179, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l31: loop {
												'b39: {
													v192 = any(&v189);
													if v192 {
														v199 = add_r(a1, splat(8u32 as u32));
														v202 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v189, v199), 1);
														v205 = and_r(clt_r(splat(v190 as u32), v202), v191);
														v206 = and_r(v189, v205);
														v207 = any(&v206);
														if v207 {
															'b42: {
																v212 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v190)));
																v213 = add_r(a1, splat(v212 as u32));
																v216 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v206, v213), 1);
																v218 = ceq_r(v216, splat(3u32 as u32));
																v219 = and_r(v206, v218);
																v220 = bic_r(v206, v218);
																v221 = any(&v219);
																if v221 {
																	v224 = i6640f549957e97fb(cx, fp.wrapping_add(37376), v219, a0, v28, a2, a5, v162, v190);
																	v225 = add_r(v213, splat(4u32 as u32));
																	v228 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v219, v225), 1);
																	v231 = i1cef52915103398b(cx, fp.wrapping_add(37376), v219, a0, v28, a2, a5, v162, and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v228.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v233 = bsl_r(v219, eq64(v224, v231), v191);
																	v236 = v233;
																	break 'b42;
																} else {
																	v236 = v191;
																	break 'b42;
																}
															}
															'b47: {
																v237 = any(&v220);
																if v237 {
																	'b48: {
																		v239 = ceq_r(v216, splat(4u32 as u32));
																		v242 = orr_r(v239, ceq_r(v216, splat(5u32 as u32)));
																		v243 = and_r(v220, v242);
																		v244 = bic_r(v220, v242);
																		v245 = any(&v243);
																		if v245 {
																			v252 = i6640f549957e97fb(cx, fp.wrapping_add(37376), v243, a0, v28, a2, a5, v162, v190);
																			v253 = add_r(v213, splat(8u32 as u32));
																			v256 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v243, v253), 1);
																			v257 = cat_w(v256, R([vdupq_n_u32(0); 2]));
																			v258 = add_r(v213, splat(12u32 as u32));
																			v261 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v243, v258), 1);
																			v267 = bsl_r(v243, eq64(v252, orr_r(v257, shl64(cat_w(v261, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v236);
																			v270 = v267;
																			break 'b48;
																		} else {
																			v270 = v236;
																			break 'b48;
																		}
																	}
																	v271 = any(&v244);
																	if v271 {
																		v274 = ceq_r(v216, splat(1u32 as u32));
																		v275 = and_r(v244, v274);
																		v276 = any(&v275);
																		if v276 {
																			v279 = i6640f549957e97fb(cx, fp.wrapping_add(37376), v275, a0, v28, a2, a5, v162, v190);
																			v280 = i6640f549957e97fb(cx, fp.wrapping_add(37376), v275, a0, v28, a2, a3, a4, v190);
																			v282 = bsl_r(v275, eq64(v279, v280), v270);
																			v248 = v282;
																			break 'b47;
																		} else {
																			v248 = v270;
																			break 'b47;
																		}
																	} else {
																		v248 = v270;
																		break 'b47;
																	}
																} else {
																	v248 = v236;
																	break 'b47;
																}
															}
															v249 = bic_r(v206, v31);
															v250 = any(&v249);
															if v250 {
																v285 = v190.wrapping_add(1u32);
																(v189, v190, v191) = (v249, v285, v248);
																continue 'l31;
															} else {
																v194 = v248;
																break 'b39;
															}
														} else {
															v194 = v191;
															break 'b39;
														}
													} else {
														v194 = v191;
														break 'b39;
													}
												}
												v195 = v194;
												v196 = and_r(v179, v195);
												v197 = bsl_r(v196, v162, v163);
												v185 = v197;
												break 'b32;
											}
										} else {
											v185 = v163;
											break 'b32;
										}
									}
									v186 = bic_r(v171, v31);
									v187 = any(&v186);
									if v187 {
										v288 = i73415103991219ca(cx, fp.wrapping_add(37376), v186, v140);
										(v161, v162, v163) = (v186, v288, v185);
										continue 'l17;
									} else {
										v166 = v185;
										break 'b27;
									}
								} else {
									v166 = v163;
									break 'b27;
								}
							} else {
								v166 = v163;
								break 'b27;
							}
						}
						v167 = bsl_r(v32, v166, splat(4294967295u32 as u32));
						v37 = v167;
						break 'b4;
					}
				} else {
					v37 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `ch_arity`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i96c535c3ae1b2fd6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: i64, a4: i64) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v40: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8192), 368);
			v19 = fla((fp as u64).wrapping_add(39680), 368);
			v20 = (fp as u64).wrapping_add(51456);
			i1d50410f4f32d4e1(cx, fp.wrapping_add(75264), v1, a0, v14);
			v22 = (fp as u64).wrapping_add(93184);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 368);
			cpy(at((fp as u64).wrapping_add(39680), iota(0), 368), [(v20 as u64); 8], &v1, 368);
			v25 = fla((fp as u64).wrapping_add(39984), 368);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(39984)).wrapping_add(j as u64 * 368)) as *mut u8);
			v27 = fla((fp as u64).wrapping_add(39960), 368);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(39960)).wrapping_add(j as u64 * 368)) as *mut u8);
			v29 = fla((fp as u64).wrapping_add(39944), 368);
			stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(39944)).wrapping_add(j as u64 * 368)) as *mut u8);
			v31 = fla((fp as u64).wrapping_add(39952), 368);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(39952)).wrapping_add(j as u64 * 368)) as *mut u8);
			v33 = fla((fp as u64).wrapping_add(63488), 368);
			cpyb((fp as u64).wrapping_add(63488), (fp as u64).wrapping_add(39680), &v1, 368);
			v35 = fla((fp as u64).wrapping_add(19968), 368);
			cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(63488), &v1, 368);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v1, 368);
			v38 = i73415103991219ca(cx, fp.wrapping_add(32768), v1, v18);
			(v42, v43, v44) = (v1, v38, splat(0u32 as u32));
			'l4: loop {
				v45 = any(&v42);
				if v45 {
					v48 = cne_r(v43, splat(4294967295u32 as u32));
					v49 = and_r(v42, v48);
					v50 = any(&v49);
					if v50 {
						'b11: {
							v53 = i1dc608691e3ce588(cx, fp.wrapping_add(42496), v49, a0, splat(v14 as u32), v43);
							v54 = fla((fp as u64).wrapping_add(39168), 80);
							i58705c9b4b9f16b9(cx, fp.wrapping_add(42496), v49, a0, v53);
							v56 = fla((fp as u64).wrapping_add(51200), 80);
							cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(51200), &v49, 80);
							v58 = i0317259ba8ad839f(cx, fp.wrapping_add(42496), v49, v54, v43, splat(2u32 as u32));
							v59 = eq64(v58, splat64(a3 as u64));
							v60 = v59;
							v61 = and_r(v49, v60);
							v62 = any(&v61);
							if v62 {
								v65 = i1dc608691e3ce588(cx, fp.wrapping_add(42496), v61, a0, splat(v14 as u32), v43);
								i58705c9b4b9f16b9(cx, fp.wrapping_add(42496), v61, a0, v65);
								cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(51200), &v61, 80);
								v68 = i0317259ba8ad839f(cx, fp.wrapping_add(42496), v61, v54, v43, splat(3u32 as u32));
								v70 = bsl_r(v61, eq64(v68, splat64(a4 as u64)), v59);
								v73 = v70;
								break 'b11;
							} else {
								v73 = v59;
								break 'b11;
							}
						}
						v74 = v73;
						v75 = and_r(v49, v74);
						v77 = bsl_r(v75, add_r(v44, splat(1u32 as u32)), v44);
						if v50 {
							v79 = i73415103991219ca(cx, fp.wrapping_add(32768), v49, v18);
							(v42, v43, v44) = (v49, v79, v77);
							continue 'l4;
						} else {
							v40 = v77;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `named_blocks_named_blocks_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i96f3ef17f447fd94(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = ib5638b3030290b67(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `ch_maps_in`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i970536bf45044709(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v25: u32;
	let mut v22: u32;
	let mut v29: u32;
	let mut v32: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: bool;
	let mut v43: u32;
	'b4: {
		v1 = k;
		v10 = a1.wrapping_add(48u32);
		v14 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v14)) {
			(v17, v18, v19) = (v10, 0u32, 0u32);
			'l3: loop {
				'b7: {
					v22 = (((a0.wrapping_add(((v17 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v22 == 9u32)) {
						v29 = v18.wrapping_add(1u32);
						v32 = v29;
						break 'b7;
					} else {
						v32 = v18;
						break 'b7;
					}
				}
				v36 = (((a0.wrapping_add(((v17.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v40 = v17.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))));
				v41 = any(&v1);
				if v41 {
					v43 = v19.wrapping_add(1u32);
					if v41 {
						if ((v43 < v14)) {
							(v17, v18, v19) = (v40, v32, v43);
							continue 'l3;
						} else {
							v25 = v32;
							break 'b4;
						}
					} else {
						v25 = v32;
						break 'b4;
					}
				} else {
					v25 = v32;
					break 'b4;
				}
			}
		} else {
			v25 = 0u32;
			break 'b4;
		}
	}
	return v25;
}

/// `consolidate_segments_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i97253e0680535bd8(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: u32;
	let mut v118: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(38912), v5);
	v51 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ia215259217eebe44(cx, fp.wrapping_add(38912), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i6506bd37c82c5674(cx, fp.wrapping_add(38912), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 216);
				v101 = fla((fp as u64).wrapping_add(26880), 216);
				i48d20fb61b511d41(cx, fp.wrapping_add(38912), v97, v48, v62, v65, true);
				v103 = fla((fp as u64).wrapping_add(58880), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(58880), &v97, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v97, 216);
				v107 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = fla((fp as u64).wrapping_add(33792), 64);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = ic615d51c72033cfa(cx, fp.wrapping_add(38912), v97, v48, v110);
				v112 = fla((fp as u64).wrapping_add(35840), 64);
				i14c464ff4a93e08c(cx, fp.wrapping_add(38912), v97, v111, v107);
				v114 = fla((fp as u64).wrapping_add(41984), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(41984), &v97, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v97, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = ic615d51c72033cfa(cx, fp.wrapping_add(38912), v97, v48, v117);
				i9d8328079e62def1(cx, fp.wrapping_add(38912), v97, v100, v108, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wave_filter_scan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i976f50741268ec30(cx: Cx) {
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
	i66f6463c9740a922(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_map_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i977f4fbe218132bd(cx: Cx) {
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
	ib8b63a95eac1ca57(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rr_view`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i979103fb6786f97f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) {
	let mut v24: R<2>;
	let mut v38: u32;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u32;
	let mut v68: bool;
	let mut v95: u32;
	let mut v70: u32;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v200: R<2>;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: u32;
	let mut v198: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v217: R<4>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v227: u32;
	let mut v235: u32;
	let mut v239: R<4>;
	let mut v244: R<2>;
	let mut v247: R<4>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v257: u32;
	v24 = k;
	v38 = 0u32;
	v49 = (l64(a0)[first(&v24) & 7] as u64);
	v51 = eq64(a0, splat64(v49 as u64));
	v52 = bic_r(v24, v51);
	v53 = (l64(a2)[first(&v24) & 7] as u64);
	v55 = eq64(a2, splat64(v53 as u64));
	v56 = bic_r(v24, v55);
	v57 = orr_r(v52, v56);
	v58 = any(&v57);
	if v58 {
		v63 = 0u32;
		'l3: loop {
			'b8: {
				sta_u32(add64(a2, splat64((((v63 as u64)).wrapping_mul(4u64)) as u64)), v24, splat(0u32 as u32));
				v68 = any(&v24);
				if v68 {
					v95 = v63.wrapping_add(1u32);
					if v68 {
						if ((v95 < 34u32)) {
							v63 = v95;
							continue 'l3;
						} else {
							v70 = v95;
							break 'b8;
						}
					} else {
						v70 = v95;
						break 'b8;
					}
				} else {
					v70 = v63;
					break 'b8;
				}
			}
			'b13: {
				v71 = add64(a2, splat64(4u64 as u64));
				v73 = lda_u32(add64(a0, splat64(24u64 as u64)), v24);
				sta_u32(v71, v24, v73);
				sta_u32(add64(a2, splat64(76u64 as u64)), v24, splat(255u32 as u32));
				sta_u32(add64(a2, splat64(80u64 as u64)), v24, splat(14641u32 as u32));
				v79 = add64(a2, splat64(92u64 as u64));
				v81 = lda_u32(add64(a0, splat64(16u64 as u64)), v24);
				sta_u32(v79, v24, v81);
				v83 = add64(a2, splat64(100u64 as u64));
				v85 = lda_u32(add64(a0, splat64(12u64 as u64)), v24);
				sta_u32(v83, v24, add_r(v85, splat(1u32 as u32)));
				v89 = lda_u32(add64(a0, splat64(0u64 as u64)), v24);
				v90 = ceq_r(v89, splat(1414548820u32 as u32));
				v91 = v90;
				v92 = and_r(v24, v91);
				v93 = any(&v92);
				if v93 {
					v104 = lda_u32(add64(a0, splat64(4u64 as u64)), v92);
					v106 = bsl_r(v92, ceq_r(v104, splat(927092801u32 as u32)), v90);
					v109 = v106;
					break 'b13;
				} else {
					v109 = v90;
					break 'b13;
				}
			}
			'b16: {
				v110 = v109;
				v111 = and_r(v24, v110);
				v112 = bic_r(v24, v110);
				v113 = any(&v111);
				if v113 {
					v115 = add64(a0, splat64(60u64 as u64));
					v116 = lda_u32(v115, v111);
					v117 = ceq_r(v116, splat(1u32 as u32));
					sta_u32(add64(a2, splat64(12u64 as u64)), v111, splat(17u32 as u32));
					v120 = add64(a2, splat64(20u64 as u64));
					v122 = lda_u32(add64(a0, splat64(32u64 as u64)), v111);
					sta_u32(v120, v111, v122);
					v124 = add64(a2, splat64(24u64 as u64));
					v126 = lda_u32(add64(a0, splat64(36u64 as u64)), v111);
					sta_u32(v124, v111, v126);
					v128 = add64(a2, splat64(28u64 as u64));
					v130 = lda_u32(add64(a0, splat64(56u64 as u64)), v111);
					sta_u32(v128, v111, v130);
					v132 = add64(a2, splat64(32u64 as u64));
					v133 = lda_u32(v115, v111);
					sta_u32(v132, v111, v133);
					v135 = add64(a2, splat64(36u64 as u64));
					v137 = lda_u32(add64(a0, splat64(64u64 as u64)), v111);
					sta_u32(v135, v111, v137);
					v139 = add64(a2, splat64(40u64 as u64));
					v140 = v117;
					v141 = bic_r(v111, v140);
					sta_u32(v139, v111, bsl_r(v141, splat(15u32 as u32), splat(12u32 as u32)));
					v144 = add64(a2, splat64(44u64 as u64));
					sta_u32(v144, v111, bsl_r(v141, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
					v147 = add64(a2, splat64(96u64 as u64));
					v149 = lda_u32(add64(a0, splat64(40u64 as u64)), v111);
					sta_u32(v147, v111, v149);
					v152 = lda_u32(add64(a0, splat64(48u64 as u64)), v111);
					v153 = bsl_r(v111, v152, splat(v70 as u32));
					v156 = v153;
					break 'b16;
				} else {
					v156 = splat(v70 as u32);
					break 'b16;
				}
			}
			'b21: {
				v157 = any(&v112);
				if v157 {
					'b23: {
						v160 = lda_u8(add64(a0, splat64(36u64 as u64)), v112);
						v161 = v160;
						v163 = lda_u8(add64(a0, splat64(37u64 as u64)), v112);
						v164 = v163;
						v166 = lda_u8(add64(a0, splat64(38u64 as u64)), v112);
						v167 = v166;
						v169 = orr_r(v161, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v164.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))));
						v171 = orr_r(v169, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v167.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v173 = lda_u8(add64(a0, splat64(10u64 as u64)), v112);
						v176 = orr_r(v171, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
						if v157 {
							(v188, v189) = (0u32, v176);
							'l22: loop {
								v193 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v188) as u64)) as u64)), v112);
								v194 = v193;
								v196 = 16u32.wrapping_add(4u32.wrapping_mul(v188));
								v198 = orr_r(v189, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((v196 as u32) % 32) as i32))))));
								if v157 {
									v227 = v188.wrapping_add(1u32);
									if v157 {
										if ((v227 < 4u32)) {
											(v188, v189) = (v227, v198);
											continue 'l22;
										} else {
											v200 = v198;
											break 'b23;
										}
									} else {
										v200 = v198;
										break 'b23;
									}
								} else {
									v200 = v198;
									break 'b23;
								}
							}
						} else {
							v200 = v176;
							break 'b23;
						}
					}
					'b34: {
						sta_u32(add64(a2, splat64(12u64 as u64)), v112, splat(16u32 as u32));
						sta_u32(add64(a2, splat64(16u64 as u64)), v112, v200);
						v205 = add64(a2, splat64(20u64 as u64));
						v207 = lda_u32(add64(a0, splat64(44u64 as u64)), v112);
						sta_u32(v205, v112, v207);
						sta_u32(add64(a2, splat64(24u64 as u64)), v112, splat(1u32 as u32));
						v211 = add64(a2, splat64(28u64 as u64));
						v212 = add_r(splat(1u32 as u32), v161);
						sta_u32(v211, v112, v212);
						v214 = add64(a2, splat64(32u64 as u64));
						v215 = add_r(v212, v164);
						sta_u32(v214, v112, v215);
						v217 = add64(a2, splat64(36u64 as u64));
						sta_u32(v217, v112, add_r(v215, v167));
						v220 = add64(a2, splat64(40u64 as u64));
						v222 = lda_u32(add64(a0, splat64(40u64 as u64)), v112);
						sta_u32(v220, v112, v222);
						if v157 {
							v235 = 0u32;
							'l33: loop {
								v239 = add64(a2, splat64((((11u32.wrapping_add(v235) as u64)).wrapping_mul(4u64)) as u64));
								v244 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v235)) as u64)) as u64)), v112);
								sta_u32(v239, v112, v244);
								if v157 {
									v257 = v235.wrapping_add(1u32);
									if v157 {
										if ((v257 < 8u32)) {
											v235 = v257;
											continue 'l33;
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
						} else {
							break 'b34;
						}
					}
					v247 = add64(a2, splat64(96u64 as u64));
					v249 = lda_u32(add64(a0, splat64(80u64 as u64)), v112);
					sta_u32(v247, v112, v249);
					v252 = lda_u32(add64(a0, splat64(84u64 as u64)), v112);
					v253 = bsl_r(v112, v252, v156);
					v179 = v253;
					break 'b21;
				} else {
					v179 = v156;
					break 'b21;
				}
			}
			'b30: {
				v180 = add64(a2, splat64(120u64 as u64));
				v183 = lt64(cat_w(v179, R([vdupq_n_u32(0); 2])), a1);
				v184 = and_r(v24, v183);
				v185 = bic_r(v24, v183);
				v186 = any(&v184);
				if v186 {
					v267 = mul_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v179, splat(7u32 as u32)).0[r], vdupq_n_s32(-3)))), splat(8u32 as u32));
					v270 = v267;
					break 'b30;
				} else {
					v270 = splat(v38 as u32);
					break 'b30;
				}
			}
			sta_u32(v180, v24, bsl_r(v185, splat(0u32 as u32), v270));
			return ;
		}
	} else {
		i34b063edf0539bbd(cx, fp.wrapping_add(0), v24, v49, a1, v53);
		return ;
	}
}

/// `clif_rows_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i979b129a2137f23c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v41: R<2>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = add_r(splat(v23 as u32), mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words2(v25)[first(&v36) & 7] as u32);
			v38 = (words2(a2)[first(&v36) & 7] as u32);
			v39 = i027c0fe64d458d59(cx, fp.wrapping_add(3072), v36, a0, v37, v13, v38);
			v40 = bsl_w(v36, splat64(v39 as u64), v29);
			v41 = bic_r(v27, v36);
			(v27, v28, v29) = (v41, v36, v40);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `k0_pass_clear_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i97a04c4c0860a8e6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v11: R<2>;
	let mut v25: u64;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v178: u32;
	let mut v181: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v227: u32;
	let mut v232: u32;
	'b3: {
		v11 = k;
		v25 = a2.wrapping_add(20u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v26.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v32 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v33 = ic615d51c72033cfa(cx, fp.wrapping_add(10752), v11, a0, v32);
			v35 = (((v33.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v36 = 320u32.wrapping_add(v35);
			v38 = (((v33.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v40 = v36.wrapping_sub(v38).checked_div(4u32).unwrap_or(0);
			v43 = v40;
			break 'b3;
		} else {
			v43 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v43 > 0u32)) {
			v48 = v43;
			break 'b6;
		} else {
			v48 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v49 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v49.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v55 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v56 = ic615d51c72033cfa(cx, fp.wrapping_add(10752), v11, a0, v55);
			v58 = (((v56.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v59 = 320u32.wrapping_add(v58);
			v61 = (((v56.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v63 = v59.wrapping_sub(v61).checked_div(4u32).unwrap_or(0);
			v66 = v63;
			break 'b9;
		} else {
			v66 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v66 > v48)) {
			v71 = v66;
			break 'b12;
		} else {
			v71 = v48;
			break 'b12;
		}
	}
	'b15: {
		v72 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v72.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v78 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v79 = ic615d51c72033cfa(cx, fp.wrapping_add(10752), v11, a0, v78);
			v81 = (((v79.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v82 = 320u32.wrapping_add(v81);
			v84 = (((v79.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v86 = v82.wrapping_sub(v84).checked_div(4u32).unwrap_or(0);
			v89 = v86;
			break 'b15;
		} else {
			v89 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v89 > v71)) {
			v94 = v89;
			break 'b18;
		} else {
			v94 = v71;
			break 'b18;
		}
	}
	'b21: {
		v95 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v95.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v101 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v102 = ic615d51c72033cfa(cx, fp.wrapping_add(10752), v11, a0, v101);
			v104 = (((v102.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v105 = 320u32.wrapping_add(v104);
			v107 = (((v102.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v109 = v105.wrapping_sub(v107).checked_div(4u32).unwrap_or(0);
			v112 = v109;
			break 'b21;
		} else {
			v112 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v112 > v94)) {
			v117 = v112;
			break 'b24;
		} else {
			v117 = v94;
			break 'b24;
		}
	}
	'b27: {
		v118 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v118.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v124 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v125 = ic615d51c72033cfa(cx, fp.wrapping_add(10752), v11, a0, v124);
			v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v128 = 320u32.wrapping_add(v127);
			v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
			v135 = v132;
			break 'b27;
		} else {
			v135 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v135 > v117)) {
			v140 = v135;
			break 'b30;
		} else {
			v140 = v117;
			break 'b30;
		}
	}
	'b33: {
		v141 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v141.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v147 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v148 = ic615d51c72033cfa(cx, fp.wrapping_add(10752), v11, a0, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v151 = 320u32.wrapping_add(v150);
			v153 = (((v148.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v155 = v151.wrapping_sub(v153).checked_div(4u32).unwrap_or(0);
			v158 = v155;
			break 'b33;
		} else {
			v158 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v158 > v140)) {
			v163 = v158;
			break 'b36;
		} else {
			v163 = v140;
			break 'b36;
		}
	}
	'b39: {
		v164 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v164.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v170 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = ic615d51c72033cfa(cx, fp.wrapping_add(10752), v11, a0, v170);
			v173 = (((v171.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v174 = 320u32.wrapping_add(v173);
			v176 = (((v171.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v178 = v174.wrapping_sub(v176).checked_div(4u32).unwrap_or(0);
			v181 = v178;
			break 'b39;
		} else {
			v181 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v181 > v163)) {
			v186 = v181;
			break 'b42;
		} else {
			v186 = v163;
			break 'b42;
		}
	}
	'b45: {
		v187 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v187.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v193 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v194 = ic615d51c72033cfa(cx, fp.wrapping_add(10752), v11, a0, v193);
			v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v197 = 320u32.wrapping_add(v196);
			v199 = (((v194.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v201 = v197.wrapping_sub(v199).checked_div(4u32).unwrap_or(0);
			v204 = v201;
			break 'b45;
		} else {
			v204 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v204 > v186)) {
			v209 = v204;
			break 'b48;
		} else {
			v209 = v186;
			break 'b48;
		}
	}
	'b51: {
		v210 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v210.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
			v216 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v217 = ic615d51c72033cfa(cx, fp.wrapping_add(10752), v11, a0, v216);
			v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v220 = 320u32.wrapping_add(v219);
			v222 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v224 = v220.wrapping_sub(v222).checked_div(4u32).unwrap_or(0);
			v227 = v224;
			break 'b51;
		} else {
			v227 = 0u32;
			break 'b51;
		}
	}
	'b54: {
		if ((v227 > v209)) {
			v232 = v227;
			break 'b54;
		} else {
			v232 = v209;
			break 'b54;
		}
	}
	return v232;
}

/// `cache_find`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i97f9860cc6d03b79(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<2>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i06ccfcdda3f6aa2a(cx, fp.wrapping_add(2560), v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v13 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = icfa9995207386283(cx, fp.wrapping_add(2560), v52, a0, v46, a1, a2, a3);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v68 = and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32));
					if v65 {
						(v38, v39, v40, v41) = (v64, v68, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `clif_f17_group`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9801d590de4f8da6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v16: u32;
	let mut v20: R<2>;
	let mut v25: u32;
	let mut v29: R<4>;
	let mut v34: u32;
	v2 = k;
	v11 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = lo::<2, 4>(shr64(mul64(v11, splat64(((v16 as u64)) as u64)), (35u64 as u32) % 64));
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = shl64(cat_w(add_r(splat(v25 as u32), mul_r(v20, splat(64u32 as u32))), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return orr_r(v29, cat_w(sub_r(a3, mul_r(v20, splat(v34 as u32))), R([vdupq_n_u32(0); 2])));
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i98704840faa59294(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v41: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v57: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v13 = (l64(a0)[first(&v4) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = (l64(a1)[first(&v4) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v4) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i2289a45c39004a71(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
				v30 = 1u32.wrapping_add(a3);
				v32 = ie746de89c2765659(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v30, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
				v34 = cge_r(v29, splat(8u32 as u32));
				v35 = bic_r(v4, v34);
				v36 = (!0u64);
				v41 = bsl_w(v35, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v36 as u64));
				v44 = icb81523e1dbb6364(cx, fp.wrapping_add(5120), v4, a0, v32, mul_r(and_r(a4, splat(1023u32 as u32)), v29), 8u32);
				v45 = and_r(v44, v41);
				v47 = eq64(v45, v41);
				v48 = and_r(v4, v47);
				v49 = bic_r(v4, v47);
				v50 = any(&v48);
				if v50 {
					v57 = i3b9d112d15b9d47e(cx, fp.wrapping_add(3072), v48, a0, a1, a2, a3.wrapping_add(1u32), a4);
					v60 = v57;
					break 'b6;
				} else {
					v60 = splat64(v12 as u64);
					break 'b6;
				}
			}
			v61 = bsl_w(v49, v45, v60);
			v54 = v61;
			break 'b5;
		} else {
			v52 = ic8f0431f7187dd11(cx, fp.wrapping_add(0), v4, v13, v17, v22, a3, a4);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i987195736fad658d(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = ib5638b3030290b67(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = ic615d51c72033cfa(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `anti_rows_clear_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i98abafb722eeb70e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ic615d51c72033cfa(cx, fp.wrapping_add(8704), v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `wv_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i98c5067f1d24dc65(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v15: u32;
	let mut v25: u32;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	'b5: {
		v2 = k;
		v15 = 0u32;
		v25 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v29 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v25 as u32), a3), splat(0u32 as u32))));
		v32 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v29), 1);
		v33 = id9c2061abe392fe3(cx, fp.wrapping_add(3584), v2, a0, v32, a4);
		v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
		v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v33), 1);
		v37 = ceq_r(v36, splat(6u32 as u32));
		v41 = ceq_r(orr_r(v37, ceq_r(v36, splat(8u32 as u32))), R([vdupq_n_u32(0); 2]));
		v42 = and_r(v2, v41);
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v43, v33), 1);
			v48 = ceq_r(v46, splat(8u32 as u32));
			v49 = and_r(v43, v48);
			v50 = bsl_r(v49, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
			v51 = orr_r(v42, v49);
			v52 = bic_r(v43, v51);
			v53 = any(&v52);
			if v53 {
				'b8: {
					v58 = a0.wrapping_add(488u64);
					v59 = (((v58 as u64)) as *const u32).read_unaligned();
					v60 = mul_r(splat(4u32 as u32), v32);
					v61 = add_r(splat(v59 as u32), v60);
					v64 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v61), 1);
					v65 = add_r(v64, splat(20u32 as u32));
					v68 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v65), 1);
					v70 = ceq_r(v68, splat(0u32 as u32));
					v71 = and_r(v52, v70);
					v72 = bic_r(v52, v70);
					v73 = any(&v71);
					if v73 {
						v76 = (((v58 as u64)) as *const u32).read_unaligned();
						v77 = add_r(splat(v76 as u32), v60);
						v80 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v77), 1);
						v81 = add_r(v80, splat(44u32 as u32));
						v84 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v81), 1);
						v87 = v84;
						break 'b8;
					} else {
						v87 = splat(v15 as u32);
						break 'b8;
					}
				}
				'b13: {
					v88 = any(&v72);
					if v88 {
						'b14: {
							v90 = add_r(v33, splat(4u32 as u32));
							v93 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v72, v90), 1);
							v94 = i99181a855574700e(cx, fp.wrapping_add(3584), v72, a1, v93);
							v95 = bsl_r(v72, v94, splat(4294967295u32 as u32));
							v96 = ceq_r(v95, splat(4294967295u32 as u32));
							v97 = v96;
							v98 = bic_r(v72, v97);
							v99 = any(&v98);
							if v99 {
								v112 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v95), splat(4u32 as u32))));
								v115 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v112), 1);
								v117 = bsl_r(v98, ceq_r(v115, splat(4294967295u32 as u32)), v96);
								v120 = v117;
								break 'b14;
							} else {
								v120 = v96;
								break 'b14;
							}
						}
						v121 = v120;
						v122 = and_r(v72, v121);
						v123 = bsl_r(v122, splat(4294967293u32 as u32), v50);
						v124 = orr_r(v51, v122);
						v125 = bic_r(v72, v124);
						v126 = any(&v125);
						if v126 {
							v131 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v95), splat(4u32 as u32))));
							v134 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v125, v131), 1);
							v135 = bsl_r(v125, v134, v87);
							(v102, v103, v104, v105) = (v124, v135, v123, v95);
							break 'b13;
						} else {
							(v102, v103, v104, v105) = (v124, v87, v123, v95);
							break 'b13;
						}
					} else {
						(v102, v103, v104, v105) = (v51, v87, v50, splat(4294967295u32 as u32));
						break 'b13;
					}
				}
				v106 = bic_r(v52, v102);
				v107 = any(&v106);
				if v107 {
					v138 = ceq_r(v103, splat(4294967295u32 as u32));
					v139 = v138;
					v140 = bic_r(v106, v139);
					v144 = orr_r(v138, cne_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v103.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
					v145 = and_r(v106, v144);
					v146 = bsl_r(v145, splat(4294967295u32 as u32), v104);
					v147 = orr_r(v102, v145);
					v148 = bic_r(v106, v147);
					v149 = any(&v148);
					if v149 {
						'b23: {
							v152 = cne_r(v105, splat(4294967295u32 as u32));
							v153 = v152;
							v154 = and_r(v148, v153);
							v155 = any(&v154);
							if v155 {
								v158 = add_r(v33, splat(12u32 as u32));
								v161 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v158), 1);
								v164 = bsl_r(v154, cne_r(and_r(v161, splat(16777216u32 as u32)), splat(0u32 as u32)), v152);
								v167 = v164;
								break 'b23;
							} else {
								v167 = v152;
								break 'b23;
							}
						}
						'b28: {
							v168 = v167;
							v169 = and_r(v148, v168);
							v170 = any(&v169);
							if v170 {
								'b29: {
									v175 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v105), splat(7u32 as u32))));
									v178 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v169, v175), 1);
									v180 = ceq_r(v178, splat(4294967295u32 as u32));
									v181 = bic_r(v169, v180);
									v182 = any(&v181);
									if v182 {
										v193 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v178), splat(4u32 as u32))));
										v196 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v181, v193), 1);
										v197 = bsl_r(v181, v196, splat(4294967295u32 as u32));
										v200 = v197;
										break 'b29;
									} else {
										v200 = splat(4294967295u32 as u32);
										break 'b29;
									}
								}
								v201 = ceq_r(v200, splat(4294967295u32 as u32));
								v202 = v201;
								v203 = bic_r(v169, v202);
								v207 = orr_r(v201, cne_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v200.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
								v208 = and_r(v169, v207);
								v209 = bsl_r(v208, splat(4294967292u32 as u32), v146);
								v210 = orr_r(v147, v208);
								(v185, v186) = (v210, v209);
								break 'b28;
							} else {
								(v185, v186) = (v147, v146);
								break 'b28;
							}
						}
						v187 = bic_r(v148, v185);
						v188 = any(&v187);
						if v188 {
							v213 = bsl_r(v187, and_r(v103, splat(7)), v186);
							v56 = v213;
							break 'b5;
						} else {
							v56 = v186;
							break 'b5;
						}
					} else {
						v56 = v146;
						break 'b5;
					}
				} else {
					v56 = v104;
					break 'b5;
				}
			} else {
				v56 = v50;
				break 'b5;
			}
		} else {
			v56 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v56;
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i98e05ae58e247fcf(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	v3 = k;
	v13 = i2289a45c39004a71(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 3u32);
	v15 = ie746de89c2765659(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 4u32, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
	v20 = icb81523e1dbb6364(cx, fp.wrapping_add(4096), v3, a0, v15, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v13), 8u32);
	v22 = cge_r(v13, splat(8u32 as u32));
	v23 = bic_r(v3, v22);
	v24 = (!0u64);
	return and_r(v20, bsl_w(v23, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v13, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v24 as u64)));
}

/// `merge_pscan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i98ffe49dcd7e8ebf(cx: Cx) {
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
	i94053c7dbffad223(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `rl_find`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i99181a855574700e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v18: R<2>;
	let mut v44: u64;
	let mut v45: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v51: u32;
	let mut v54: u32;
	'b5: {
		v1 = k;
		v11 = ceq_r(a1, splat(0u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b8: {
				if v14 {
					v44 = a0.wrapping_add(320u64);
					v45 = (((v44 as u64)) as *const u32).read_unaligned();
					if ((0u32 < v45)) {
						(v20, v21, v22, v23) = (v13, 0u32, splat(4294967295u32 as u32), v12);
						'l9: loop {
							v30 = (((base_on(&v20, (a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v32 = ceq_r(splat(v30 as u32), a1);
							v33 = and_r(v20, v32);
							v34 = bsl_r(v33, splat(v21 as u32), v22);
							v35 = orr_r(v23, v33);
							v36 = bic_r(v20, v35);
							v37 = any(&v36);
							if v37 {
								v51 = v21.wrapping_add(1u32);
								if v37 {
									v54 = (((v44 as u64)) as *const u32).read_unaligned();
									if ((v51 < v54)) {
										(v20, v21, v22, v23) = (v36, v51, v34, v35);
										continue 'l9;
									} else {
										(v39, v40) = (v35, v34);
										break 'b8;
									}
								} else {
									(v39, v40) = (v35, v34);
									break 'b8;
								}
							} else {
								(v39, v40) = (v35, v34);
								break 'b8;
							}
						}
					} else {
						(v39, v40) = (v12, splat(4294967295u32 as u32));
						break 'b8;
					}
				} else {
					(v39, v40) = (v12, splat(4294967295u32 as u32));
					break 'b8;
				}
			}
			v41 = bic_r(v13, v39);
			v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
			v18 = v42;
			break 'b5;
		} else {
			v18 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v18;
}

/// `room_of_room_of`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i991beb3639a63ca5(cx: Cx) {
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
	if6899a500f379cbf(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `merge_encplan_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i99353d5cc76d32c8(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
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
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ib5638b3030290b67(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = iba58a937fd3b3066(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

