//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `k0_shape`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8606e2362e6e6435(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v16: u32;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v44: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v151: R<4>;
	let mut v371: u64;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v178: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v180: R<2>;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v201: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v270: R<4>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<4>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v309: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v267: R<2>;
	let mut v315: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v249: R<4>;
	let mut v250: R<4>;
	let mut v253: R<4>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v317: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v332: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v263: R<4>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v265: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v353: R<2>;
	let mut v358: R<4>;
	let mut v359: R<4>;
	let mut v360: R<4>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v366: R<2>;
	let mut v368: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v36 = lda_u32(add64(a0, splat64(284u64 as u64)), v3);
	(v38, v39, v40, v41) = (v3, v36, v10, splat(4294967295u32 as u32));
	'l1: loop {
		'b6: {
			v42 = any(&v38);
			if v42 {
				v51 = cgt_r(v39, splat(0u32 as u32));
				v52 = and_r(v38, v51);
				v53 = any(&v52);
				if v53 {
					'b13: {
						v56 = add64(a0, splat64(272u64 as u64));
						v57 = lda_u64(v56, v52);
						v58 = add64(a0, splat64(280u64 as u64));
						v59 = lda_u32(v58, v52);
						v62 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(1u32 as u32))));
						v63 = lda_u64(v56, v52);
						v64 = lda_u32(v58, v52);
						v69 = lda_u32(add64(v63, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v64)), R([vdupq_n_u32(0); 2]))), v52);
						v71 = add_r(v62, mul_r(splat(36u32 as u32), v69));
						v72 = sub_r(v39, splat(1u32 as u32));
						v73 = mul_r(splat(2u32 as u32), v72);
						v79 = lda_u32(add64(v57, cat_w(add_r(v71, mul_r(splat(4u32 as u32), add_r(v73, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v52);
						v81 = lda_u32(add64(a0, splat64(288u64 as u64)), v52);
						v83 = cne_r(v79, v81);
						v84 = and_r(v52, v83);
						v85 = orr_r(v40, v84);
						v86 = bic_r(v52, v85);
						v87 = any(&v86);
						if v87 {
							v90 = lda_u64(v56, v86);
							v91 = lda_u32(v58, v86);
							v94 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), add_r(v91, splat(1u32 as u32))));
							v95 = lda_u64(v56, v86);
							v96 = lda_u32(v58, v86);
							v101 = lda_u32(add64(v95, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v96)), R([vdupq_n_u32(0); 2]))), v86);
							v103 = add_r(v94, mul_r(splat(36u32 as u32), v101));
							v109 = lda_u32(add64(v90, cat_w(add_r(v103, mul_r(splat(4u32 as u32), add_r(v73, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v86);
							v110 = iab35810f290d081a(cx, fp.wrapping_add(4096), v86, a0, v109);
							v111 = v110;
							v112 = and_r(v86, v111);
							v113 = bic_r(v86, v112);
							v114 = any(&v113);
							if v114 {
								v122 = i415cccb8ec1d278d(cx, fp.wrapping_add(5120), v113, a0, v109);
								v125 = ceq_r(and_r(v122, splat(65535u32 as u32)), splat(21u32 as u32));
								v126 = and_r(v113, v125);
								v127 = bsl_r(v126, v109, v41);
								v128 = orr_r(v85, v113);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v85, v41);
								break 'b13;
							}
						} else {
							(v117, v118) = (v85, v41);
							break 'b13;
						}
					}
					v119 = bic_r(v52, v117);
					v120 = any(&v119);
					if v120 {
						(v38, v39, v40, v41) = (v119, v72, v117, v118);
						continue 'l1;
					} else {
						v44 = v118;
						break 'b6;
					}
				} else {
					v44 = v41;
					break 'b6;
				}
			} else {
				v44 = v41;
				break 'b6;
			}
		}
		'b14: {
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = bic_r(v3, v46);
			v48 = any(&v47);
			if v48 {
				v133 = i6efa81c7e1ac2dd4(cx, fp.wrapping_add(4096), v47, a0, v44, 26u32);
				v134 = bsl_r(v47, v133, splat(4294967295u32 as u32));
				v137 = v134;
				break 'b14;
			} else {
				v137 = splat(4294967295u32 as u32);
				break 'b14;
			}
		}
		'b19: {
			v139 = ceq_r(v137, splat(4294967295u32 as u32));
			v140 = and_r(v3, v139);
			v141 = any(&v140);
			if v141 {
				sta_u32(a3, v140, a2);
				(v146, v147) = (v140, 14u32);
				break 'b19;
			} else {
				(v146, v147) = (v10, v16);
				break 'b19;
			}
		}
		'b24: {
			v148 = bic_r(v3, v146);
			v149 = any(&v148);
			if v149 {
				v151 = fla((fp as u64).wrapping_add(1536), 4);
				v371 = (fp as u64).wrapping_add(1536);
				v152 = i32a6e6c5411270cb(cx, fp.wrapping_add(4096), v148, a0, v137, v371, a3);
				v154 = cne_r(v152, splat(4294967295u32 as u32));
				v155 = and_r(v148, v154);
				v156 = bsl_r(v155, v152, splat(v147 as u32));
				v157 = orr_r(v146, v155);
				v158 = bic_r(v148, v157);
				v159 = any(&v158);
				if v159 {
					v164 = add64(a0, splat64(8u64 as u64));
					v165 = lda_u64(v164, v158);
					v166 = add64(a0, splat64(40u64 as u64));
					v167 = lda_u64(v164, v158);
					v168 = i977143cbff8fe9cd(cx, fp.wrapping_add(5120), v158, v165, v166, v167, a2);
					(v171, v172, v173, v174, v175, v176, v177) = (v158, v168, v157, v156, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l25: loop {
						'b30: {
							v178 = any(&v171);
							if v178 {
								v189 = cne_r(v172, splat(4294967295u32 as u32));
								v190 = and_r(v171, v189);
								v191 = any(&v190);
								if v191 {
									'b35: {
										v194 = ied6e446e0aa11cd4(cx, fp.wrapping_add(4096), v190, a0, v172);
										v195 = ceq_r(v194, R([vdupq_n_u32(0); 2]));
										v196 = v195;
										v197 = bic_r(v190, v196);
										v198 = any(&v197);
										if v198 {
											v201 = i415cccb8ec1d278d(cx, fp.wrapping_add(5120), v197, a0, v172);
											v206 = bsl_r(v197, cne_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v201, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v195);
											v209 = v206;
											break 'b35;
										} else {
											v209 = v195;
											break 'b35;
										}
									}
									'b43: {
										v210 = v209;
										v211 = and_r(v190, v210);
										v212 = bic_r(v190, v211);
										v213 = bic_r(v212, v173);
										v214 = any(&v213);
										if v214 {
											'b46: {
												v216 = i415cccb8ec1d278d(cx, fp.wrapping_add(5120), v213, a0, v172);
												v219 = cne_r(and_r(v216, splat(65535u32 as u32)), splat(41u32 as u32));
												v220 = and_r(v213, v219);
												v221 = any(&v220);
												if v221 {
													sta_u32(a3, v220, a2);
													v233 = bsl_r(v220, splat(15u32 as u32), v174);
													v234 = orr_r(v173, v220);
													(v237, v238) = (v234, v233);
													break 'b46;
												} else {
													(v237, v238) = (v173, v174);
													break 'b46;
												}
											}
											v239 = bic_r(v213, v211);
											v240 = bic_r(v239, v237);
											v241 = any(&v240);
											if v241 {
												'b59: {
													v244 = ceq_r(v175, splat(0u32 as u32));
													v245 = and_r(v240, v244);
													v246 = any(&v245);
													if v246 {
														v249 = idec09aa70d097b86(cx, fp.wrapping_add(4096), v245, a0, v172);
														v250 = bsl_w(v245, v249, v176);
														v253 = v250;
														break 'b59;
													} else {
														v253 = v176;
														break 'b59;
													}
												}
												'b65: {
													v255 = ceq_r(v175, splat(1u32 as u32));
													v256 = and_r(v240, v255);
													v257 = any(&v256);
													if v257 {
														v259 = idec09aa70d097b86(cx, fp.wrapping_add(4096), v256, a0, v172);
														v260 = bsl_w(v256, v259, v177);
														v263 = v260;
														break 'b65;
													} else {
														v263 = v177;
														break 'b65;
													}
												}
												v265 = bsl_r(v240, add_r(v175, splat(1u32 as u32)), v175);
												(v224, v225, v226, v227, v228) = (v237, v238, v265, v253, v263);
												break 'b43;
											} else {
												(v224, v225, v226, v227, v228) = (v237, v238, v175, v176, v177);
												break 'b43;
											}
										} else {
											(v224, v225, v226, v227, v228) = (v173, v174, v175, v176, v177);
											break 'b43;
										}
									}
									v229 = bic_r(v190, v224);
									v230 = any(&v229);
									if v230 {
										v267 = i306bca91203e42c2(cx, fp.wrapping_add(4096), v229, a0, a2, v172);
										(v171, v172, v173, v174, v175, v176, v177) = (v229, v267, v224, v225, v226, v227, v228);
										continue 'l25;
									} else {
										(v180, v181, v182, v183, v184) = (v224, v228, v226, v225, v227);
										break 'b30;
									}
								} else {
									(v180, v181, v182, v183, v184) = (v173, v177, v175, v174, v176);
									break 'b30;
								}
							} else {
								(v180, v181, v182, v183, v184) = (v173, v177, v175, v174, v176);
								break 'b30;
							}
						}
						v185 = bic_r(v158, v180);
						v186 = any(&v185);
						if v186 {
							'b40: {
								v270 = add64(a0, splat64(232u64 as u64));
								v271 = lda_u64(v270, v185);
								v272 = eq64(v181, v271);
								v273 = v272;
								v274 = and_r(v185, v273);
								v275 = lda_u64(v270, v274);
								v277 = and_r(v272, ne64(v275, splat64((0i64 as i64) as u64)));
								v279 = and_r(v277, ceq_r(v182, splat(3u32 as u32)));
								v280 = add64(a0, splat64(240u64 as u64));
								v281 = lda_u64(v280, v185);
								v282 = eq64(v181, v281);
								v283 = v282;
								v284 = and_r(v185, v283);
								v285 = lda_u64(v280, v284);
								v287 = and_r(v282, ne64(v285, splat64((0i64 as i64) as u64)));
								v288 = clt_r(v182, splat(3u32 as u32));
								v292 = orr_r(v288, ceq_r(orr_r(v279, v287), R([vdupq_n_u32(0); 2])));
								v293 = and_r(v185, v292);
								v294 = any(&v293);
								if v294 {
									sta_u32(a3, v293, a2);
									v298 = bsl_r(v293, splat(15u32 as u32), v183);
									v299 = orr_r(v180, v293);
									(v302, v303) = (v299, v298);
									break 'b40;
								} else {
									(v302, v303) = (v180, v183);
									break 'b40;
								}
							}
							v304 = bic_r(v185, v302);
							v305 = any(&v304);
							if v305 {
								v307 = lda_u64(v164, v304);
								v308 = lda_u64(v164, v304);
								v309 = i977143cbff8fe9cd(cx, fp.wrapping_add(5120), v304, v307, v166, v308, a2);
								(v312, v313, v314) = (v304, v309, splat(0u32 as u32));
								'l49: loop {
									'b58: {
										v315 = any(&v312);
										if v315 {
											v320 = cne_r(v313, splat(4294967295u32 as u32));
											v321 = and_r(v312, v320);
											v322 = any(&v321);
											if v322 {
												'b64: {
													v325 = ied6e446e0aa11cd4(cx, fp.wrapping_add(4096), v321, a0, v313);
													v326 = ceq_r(v325, R([vdupq_n_u32(0); 2]));
													v327 = v326;
													v328 = bic_r(v321, v327);
													v329 = any(&v328);
													if v329 {
														v332 = i415cccb8ec1d278d(cx, fp.wrapping_add(5120), v328, a0, v313);
														v337 = bsl_r(v328, cne_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v332, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v326);
														v340 = v337;
														break 'b64;
													} else {
														v340 = v326;
														break 'b64;
													}
												}
												'b70: {
													v341 = v340;
													v342 = and_r(v321, v341);
													v343 = bic_r(v321, v342);
													v344 = bic_r(v343, v302);
													v345 = any(&v344);
													if v345 {
														'b71: {
															v348 = cge_r(v314, splat(2u32 as u32));
															v349 = and_r(v344, v348);
															v350 = any(&v349);
															if v350 {
																v358 = lda_u64(add64(a0, splat64(176u64 as u64)), v349);
																v359 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																v360 = idec09aa70d097b86(cx, fp.wrapping_add(4096), v349, a0, v313);
																i01fc97b46fb54bf4(cx, fp.wrapping_add(4096), v349, a1, 8u32, v358, v359, v184, v181, v360, cat_w(a2, R([vdupq_n_u32(0); 2])));
																break 'b71;
															} else {
																break 'b71;
															}
														}
														v366 = bsl_r(v344, add_r(v314, splat(1u32 as u32)), v314);
														v353 = v366;
														break 'b70;
													} else {
														v353 = v314;
														break 'b70;
													}
												}
												v354 = bic_r(v321, v302);
												v355 = any(&v354);
												if v355 {
													v368 = i306bca91203e42c2(cx, fp.wrapping_add(4096), v354, a0, a2, v313);
													(v312, v313, v314) = (v354, v368, v353);
													continue 'l49;
												} else {
													break 'b58;
												}
											} else {
												break 'b58;
											}
										} else {
											break 'b58;
										}
									}
									v317 = bsl_r(v304, splat(4294967295u32 as u32), v303);
									v162 = v317;
									break 'b24;
								}
							} else {
								v162 = v303;
								break 'b24;
							}
						} else {
							v162 = v183;
							break 'b24;
						}
					}
				} else {
					v162 = v156;
					break 'b24;
				}
			} else {
				v162 = splat(v147 as u32);
				break 'b24;
			}
		}
		return v162;
	}
}

/// `consolidate_encplan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8620719adfcc2625(cx: Cx) {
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
	i3f2cdb8fd6c84b63(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i862feb4f0d33fd1c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v57: u32;
	let mut v55: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14336);
		idaf36acec298b4e3(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false);
		v15 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = ic615d51c72033cfa(cx, fp.wrapping_add(32768), v2, a0, v22);
		v24 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(32768), v2, v23, v19);
		v26 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = ic615d51c72033cfa(cx, fp.wrapping_add(32768), v2, a0, v29);
		v32 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v33 = ic615d51c72033cfa(cx, fp.wrapping_add(32768), v2, a0, v32);
		v34 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (fp as u64).wrapping_add(28928);
		i056812388f808bfe(cx, fp.wrapping_add(32768), v2, v33, v12, v38);
		v41 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			v55 = v46.wrapping_mul(v44).wrapping_mul(6u32);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `bloom_x`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i86672da441e8a651(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v62: u32;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v1, 0u32, a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = lda_u32(add64(a0, splat64(24u64 as u64)), v22);
						v37 = clt_r(splat(v23 as u32), v35);
						v38 = and_r(v22, v37);
						v39 = any(&v38);
						if v39 {
							v46 = lda_u32(add64(a0, splat64(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64)) as u64)), v38);
							v47 = ceq_r(v46, splat(16u32 as u32));
							v48 = v47;
							v49 = and_r(v38, v48);
							v51 = bsl_r(v49, sub_r(v24, splat(1u32 as u32)), v24);
							v54 = bsl_r(v49, ceq_r(v24, splat(0u32 as u32)), v47);
							v55 = and_r(v38, v54);
							v56 = bsl_r(v55, splat(v23 as u32), v25);
							v57 = orr_r(v26, v55);
							v58 = bic_r(v38, v57);
							v59 = any(&v58);
							if v59 {
								v62 = v23.wrapping_add(1u32);
								(v22, v23, v24, v25, v26) = (v58, v62, v51, v56, v57);
								continue 'l3;
							} else {
								(v29, v30) = (v57, v56);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v1, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v20 = v32;
				break 'b4;
			}
		} else {
			v18 = iadbb7b18b291409c(cx, fp.wrapping_add(0), v1, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `wv_xval`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i868494c52ebc241f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v7: i64;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v10 = add64(a0, splat64(176u64 as u64));
		v11 = lda_u64(v10, v1);
		v14 = lda_u32_o(add64(v11, cat_w(a1, R([vdupq_n_u32(0); 2]))), v1);
		v16 = ceq_r(v14, splat(2u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v16);
		v19 = any(&v17);
		if v19 {
			v21 = lda_u64(v10, v17);
			v25 = lda_u32_o(add64(v21, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v17);
			v26 = i1892015f91a92548(cx, fp.wrapping_add(10240), v17, a0, v25);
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
			v36 = lda_u32_o(add64(v32, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v18);
			v37 = cat_w(v36, R([vdupq_n_u32(0); 2]));
			v41 = lda_u32_o(add64(v32, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v18);
			v46 = bsl_w(v18, orr_r(v37, shl64(cat_w(v41, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v29);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v29;
			break 'b6;
		}
	}
	return v49;
}

/// `consolidate_seal_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i86994277fa2a54e6(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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

/// `probe_none`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i86b2e97bcd0a1571(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v2: R<2>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	v2 = k;
	v29 = fla((fp as u64).wrapping_add(5888), 368);
	cpy(at((fp as u64).wrapping_add(5888), iota(0), 368), l64(a0), &v2, 176);
	v31 = fla((fp as u64).wrapping_add(17920), 368);
	v32 = add64(v31, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(17920).wrapping_add(0u64), iota(0), 368), at((fp as u64).wrapping_add(5888).wrapping_add(0u64), iota(0), 368), &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(176u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(264u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(272u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(280u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(288u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(296u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(300u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(304u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(308u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(312u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(316u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(320u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(324u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(328u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(332u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(336u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(340u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(344u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(352u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(360u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	return ;
}

/// `ch_stratum`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i86c96bd4e4c9f35a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v37: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	'b5: {
		v0 = k;
		v7 = add64(a0, splat64(204u64 as u64));
		v8 = lda_u32(v7, v0);
		v10 = ceq_r(v8, splat(4294967295u32 as u32));
		v11 = and_r(v0, v10);
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			'b8: {
				v15 = lda_u32(v7, v12);
				v16 = (words2(v15)[first(&v12) & 7] as u32);
				v17 = i19013fcc25d052ca(cx, fp.wrapping_add(8192), v12, a0, v16, 0u32, a1);
				v19 = ceq_r(v17, splat(4294967295u32 as u32));
				v20 = bic_r(v12, v19);
				v21 = any(&v20);
				if v21 {
					'b9: {
						v26 = lda_u32(v7, v20);
						v27 = i3c4ce2bbba60dee5(cx, fp.wrapping_add(17920), v20, a0, v26, v17);
						v28 = fla((fp as u64).wrapping_add(14592), 80);
						v29 = (l64(a0)[first(&v20) & 7] as u64);
						v31 = eq64(a0, splat64(v29 as u64));
						v32 = bic_r(v20, v31);
						v33 = any(&v32);
						if v33 {
							id066f32d934c4585(cx, fp.wrapping_add(17920), v20, a0, v27);
							v40 = fla((fp as u64).wrapping_add(26624), 80);
							cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v20, 80);
							break 'b9;
						} else {
							i58705c9b4b9f16b9(cx, fp.wrapping_add(17920), v20, v29, v27);
							v44 = fla((fp as u64).wrapping_add(26624), 80);
							cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v20, 80);
							break 'b9;
						}
					}
					v47 = i71de212cba31a8ab(cx, fp.wrapping_add(17920), v20, v28, v17, splat(1u32 as u32));
					v49 = bsl_r(v20, (lo::<2, 4>(v47)), splat(4294967295u32 as u32));
					v36 = v49;
					break 'b8;
				} else {
					v36 = splat(4294967295u32 as u32);
					break 'b8;
				}
			}
			v37 = bsl_r(v12, v36, splat(4294967295u32 as u32));
			v24 = v37;
			break 'b5;
		} else {
			v24 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v24;
}

/// `rel_create`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i86ee5eb4584f5d3c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v95: R<4>;
	let mut v96: u64;
	let mut v98: R<4>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v35: R<2>;
	let mut v37: u32;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v53: R<4>;
	let mut v54: bool;
	let mut v38: R<2>;
	let mut v71: u32;
	let mut v61: u32;
	let mut v74: R<2>;
	let mut v76: R<4>;
	let mut v80: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v86: u64;
	let mut v89: R<2>;
	let mut v93: R<2>;
	'b5: {
		v2 = k;
		v95 = fla((fp as u64).wrapping_add(0), 4);
		v96 = (fp as u64).wrapping_add(0);
		v98 = add64(v95, splat64(a3.wrapping_sub(v96) as u64));
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i12229ade444f0843(cx, fp.wrapping_add(3584), v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				if v31 {
					if ((0u32 < v25)) {
						v37 = 0u32;
						'l9: loop {
							v38 = add_r(v26, splat(v37 as u32));
							{ let i = words2(v38); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v61 = v37.wrapping_add(8u32);
								if v31 {
									if ((v61 < v25)) {
										v37 = v61;
										continue 'l9;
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
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b14: {
				v43 = add_r(v26, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v43, 1, v30, splat(a4 as u32));
				v47 = add_r(v26, splat(208u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v47, 1, v30, splat(4294967295u32 as u32));
				v53 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
				v54 = (a5 == 4294967295u32);
				if v54 {
					v71 = 0u32;
					break 'b14;
				} else {
					v71 = a5;
					break 'b14;
				}
			}
			'b21: {
				stg_u16_o((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)) as *mut u8, v26, 1, v30, splat(((v71 as u16)) as u32));
				v74 = add_r(v26, splat(32u32 as u32));
				v76 = add64(splat64(a0 as u64), cat_w(v74, R([vdupq_n_u32(0); 2])));
				if v54 {
					v80 = 0u32;
					break 'b21;
				} else {
					v80 = 1u32;
					break 'b21;
				}
			}
			stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v74, 1, v30, splat(v80 as u32));
			v82 = add_r(v26, splat(40u32 as u32));
			v83 = add_r(v26, splat(256u32 as u32));
			v84 = i099898f9d795cf92(cx, fp.wrapping_add(3584), v30, a6);
			ice49f78e03fe7d9d(cx, fp.wrapping_add(3584), v30, a0, v82, v83, a3, a4, v84);
			v86 = (fp as u64).wrapping_add(2560);
			core::ptr::write_bytes((v86 as u64) as *mut u8, 0, 4);
			(((v86 as u64)) as *mut u32).write_unaligned(4u32);
			v89 = add_r(v26, splat(72u32 as u32));
			if9281a23165069a3(cx, fp.wrapping_add(3584), v30, a0, v89, add_r(v83, splat(a4.wrapping_mul(776u32) as u32)), v86, 1u32, 6u32);
			v93 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v35 = v93;
			break 'b5;
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `anti_rows_anti_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8724bd3651beda8f(cx: Cx) {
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
	i2582c3ee4cd3d554(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `delta_runs_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i87364df5e10fc58c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) -> u64 {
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
					v86 = i67520c59e280edd0(cx, fp.wrapping_add(2048), v6, a0, v84);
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

/// `kept_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8772d0124e072335(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<4>, a5: R<2>, a6: u64, a7: R<2>, a8: u64, a9: R<2>, a10: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v49: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v68: R<2>;
	let mut v72: bool;
	let mut v129: R<2>;
	let mut v74: u32;
	let mut v84: R<2>;
	let mut v86: u64;
	let mut v87: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v81: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v100: u32;
	let mut v120: R<2>;
	let mut v127: R<2>;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = fla((fp as u64).wrapping_add(8192), 368);
	v24 = fla((fp as u64).wrapping_add(39680), 368);
	v25 = (fp as u64).wrapping_add(51456);
	i1d50410f4f32d4e1(cx, fp.wrapping_add(75264), v2, a0, v22);
	v27 = (fp as u64).wrapping_add(93184);
	core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 368);
	cpy(at((fp as u64).wrapping_add(39680), iota(0), 368), [(v25 as u64); 8], &v2, 368);
	v30 = fla((fp as u64).wrapping_add(39984), 368);
	stj_u32(v2, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(39984)).wrapping_add(j as u64 * 368)) as *mut u8);
	v32 = fla((fp as u64).wrapping_add(39960), 368);
	stj_u64(v2, splat64(((a2 as u64)) as u64), |j| (((fp as u64).wrapping_add(39960)).wrapping_add(j as u64 * 368)) as *mut u8);
	v35 = fla((fp as u64).wrapping_add(39944), 368);
	stj_u64(v2, a4, |j| (((fp as u64).wrapping_add(39944)).wrapping_add(j as u64 * 368)) as *mut u8);
	v37 = fla((fp as u64).wrapping_add(63488), 368);
	cpyb((fp as u64).wrapping_add(63488), (fp as u64).wrapping_add(39680), &v2, 368);
	v39 = fla((fp as u64).wrapping_add(19968), 368);
	cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(63488), &v2, 368);
	cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v2, 368);
	v42 = id3fcf6167b3533b6(cx, fp.wrapping_add(33280), v2, v23);
	(v44, v45, v46) = (v2, v42, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v47 = any(&v44);
			if v47 {
				v52 = cne_r(v45, splat(4294967295u32 as u32));
				v53 = and_r(v44, v52);
				v54 = any(&v53);
				if v54 {
					'b11: {
						v57 = ied9382915aa52aa0(cx, fp.wrapping_add(33280), v53, a0, a1, v45);
						v59 = ceq_r(v57, R([vdupq_n_u32(0); 2]));
						v60 = and_r(v53, v59);
						v61 = bic_r(v53, v60);
						v62 = any(&v61);
						if v62 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v62 {
											if ((0u32 < a3)) {
												v74 = 0u32;
												'l22: loop {
													v75 = add_r(a7, v46);
													v76 = i1dc608691e3ce588(cx, fp.wrapping_add(43008), v61, a0, splat(v22 as u32), v45);
													v77 = fla((fp as u64).wrapping_add(39680), 80);
													i58705c9b4b9f16b9(cx, fp.wrapping_add(43008), v61, a0, v76);
													v79 = fla((fp as u64).wrapping_add(51712), 80);
													cpyb((fp as u64).wrapping_add(39680), (fp as u64).wrapping_add(51712), &v61, 80);
													v81 = i71de212cba31a8ab(cx, fp.wrapping_add(43008), v61, v77, v45, splat(v74 as u32));
													i4dc1b9be3c775291(cx, fp.wrapping_add(33280), v61, a6, v75, v74, v81);
													if v62 {
														v100 = v74.wrapping_add(1u32);
														if v62 {
															if ((v100 < a3)) {
																v74 = v100;
																continue 'l22;
															} else {
																break 'b19;
															}
														} else {
															break 'b19;
														}
													} else {
														break 'b19;
													}
												}
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v84 = add_r(a7, v46);
									v86 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v87 = mul_r(splat(4u32 as u32), v84);
									{ let i = words2(v87); stj_u32(v61, a5, |j| ((0u64.wrapping_add((v86 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									id1b780fb4113ef72(cx, fp.wrapping_add(34816), v61, a6, v84, a5);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							'b23: {
								v72 = (a8 != 0u64);
								if v72 {
									v110 = bsl_r(v61, ceq_r(a5, splat(a10 as u32)), splat(if v72 { u32::MAX } else { 0 }));
									v113 = v110;
									break 'b23;
								} else {
									v113 = splat(if v72 { u32::MAX } else { 0 });
									break 'b23;
								}
							}
							'b30: {
								v114 = v113;
								v115 = and_r(v61, v114);
								v116 = any(&v115);
								if v116 {
									v120 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(a9, v46)));
									{ let i = words2(v120); stj_u64(v115, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b30;
								} else {
									break 'b30;
								}
							}
							v127 = bsl_r(v61, add_r(v46, splat(1u32 as u32)), v46);
							v68 = v127;
							break 'b11;
						} else {
							v68 = v46;
							break 'b11;
						}
					}
					if v54 {
						v129 = id3fcf6167b3533b6(cx, fp.wrapping_add(33280), v53, v23);
						(v44, v45, v46) = (v53, v129, v68);
						continue 'l1;
					} else {
						v49 = v68;
						break 'b6;
					}
				} else {
					v49 = v46;
					break 'b6;
				}
			} else {
				v49 = v46;
				break 'b6;
			}
		}
		return v49;
	}
}

/// `pl_fold`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i877bbec6bfac489a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: u64, a4: R<2>) {
	let mut v10: R<2>;
	let mut v48: R<2>;
	let mut v50: u32;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v94: u64;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: R<4>;
	let mut v106: R<4>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: u32;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v135: R<4>;
	let mut v314: R<2>;
	let mut v315: u32;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v316: bool;
	let mut v156: R<2>;
	let mut v157: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v169: R<4>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v202: R<2>;
	let mut v203: u32;
	let mut v204: R<2>;
	let mut v189: R<4>;
	let mut v331: u32;
	let mut v332: R<2>;
	let mut v337: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v205: bool;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v345: u32;
	let mut v348: R<2>;
	let mut v352: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v207: R<2>;
	let mut v311: u32;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v222: R<2>;
	let mut v223: R<4>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v227: u64;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v374: R<2>;
	let mut v235: R<4>;
	let mut v239: R<4>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<4>;
	let mut v284: u32;
	let mut v377: R<4>;
	let mut v600: u64;
	let mut v378: R<4>;
	let mut v601: u64;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v392: R<2>;
	let mut v395: R<2>;
	let mut v375: bool;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v288: u32;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v293: R<4>;
	let mut v296: R<4>;
	let mut v396: R<4>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v458: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: u64;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v257: R<2>;
	let mut v297: R<4>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v304: R<4>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v401: bool;
	let mut v460: R<2>;
	let mut v463: R<4>;
	let mut v464: R<2>;
	let mut v467: R<4>;
	let mut v468: R<4>;
	let mut v469: R<2>;
	let mut v472: R<2>;
	let mut v473: R<4>;
	let mut v474: R<4>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v479: R<4>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<4>;
	let mut v486: R<2>;
	let mut v487: u32;
	let mut v488: R<4>;
	let mut v489: R<2>;
	let mut v265: R<4>;
	let mut v269: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v403: R<2>;
	let mut v490: bool;
	let mut v272: R<4>;
	let mut v274: R<2>;
	let mut v276: u32;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v492: R<4>;
	let mut v493: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: bool;
	let mut v494: R<2>;
	let mut v495: bool;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v512: R<2>;
	let mut v513: u32;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v518: R<4>;
	let mut v519: R<4>;
	let mut v520: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v528: R<4>;
	let mut v529: R<2>;
	let mut v566: R<2>;
	let mut v567: bool;
	let mut v435: R<2>;
	let mut v436: u32;
	let mut v437: R<4>;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v533: R<4>;
	let mut v535: R<4>;
	let mut v538: R<4>;
	let mut v530: R<2>;
	let mut v531: bool;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v578: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v543: R<2>;
	let mut v546: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v563: u32;
	let mut v589: R<4>;
	let mut v591: R<2>;
	let mut v594: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v447: R<2>;
	let mut v595: R<2>;
	v10 = k;
	v48 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v50 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v52 = add_r(splat(v50 as u32), mul_r(splat(4u32 as u32), a4));
	v55 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v52), 1);
	v56 = add_r(v48, splat(416u32 as u32));
	v58 = add64(splat64(a3 as u64), cat_w(v56, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v56); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v60 = add_r(v55, splat(16u32 as u32));
	v63 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v60), 1);
	v64 = add_r(v55, splat(20u32 as u32));
	v67 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v64), 1);
	v68 = add_r(v55, splat(36u32 as u32));
	v71 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v68), 1);
	v72 = add_r(v55, splat(24u32 as u32));
	v75 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v72), 1);
	v76 = ceq_r(v67, splat(0u32 as u32));
	v77 = v76;
	v78 = bic_r(v10, v77);
	v81 = add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v71)), splat(12u32 as u32));
	v84 = ldg_u32_o(base_on(&v78, 0u64.wrapping_add((a1 as u64))), ix_on(v78, v81), 1);
	v87 = orr_r(v76, cne_r(v84, splat(0u32 as u32)));
	v88 = and_r(v10, v87);
	v89 = bic_r(v10, v88);
	v90 = any(&v89);
	if v90 {
		'b5: {
			v92 = fla((fp as u64).wrapping_add(9472), 64);
			v93 = fla((fp as u64).wrapping_add(11520), 64);
			v94 = (l64(a0)[first(&v89) & 7] as u64);
			v96 = eq64(a0, splat64(v94 as u64));
			v97 = bic_r(v89, v96);
			v98 = any(&v97);
			if v98 {
				i5c836f7911a4dcda(cx, fp.wrapping_add(17920), v89, a0, splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), a4, v55);
				v102 = fla((fp as u64).wrapping_add(28672), 64);
				cpyb((fp as u64).wrapping_add(11520), (fp as u64).wrapping_add(28672), &v89, 64);
				break 'b5;
			} else {
				icfc21780fe23d482(cx, fp.wrapping_add(17920), v89, v94, a1, a2, a3, a4, v55);
				v106 = fla((fp as u64).wrapping_add(28672), 64);
				cpyb((fp as u64).wrapping_add(11520), (fp as u64).wrapping_add(28672), &v89, 64);
				break 'b5;
			}
		}
		cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(11520), &v89, 64);
		v111 = ld_u64(((fp as u64).wrapping_add(11520).wrapping_add(24u64)) as *const u8, iota(0), 64);
		v113 = ld_u64(((fp as u64).wrapping_add(11520).wrapping_add(32u64)) as *const u8, iota(0), 64);
		v115 = ld_u32(((fp as u64).wrapping_add(11520).wrapping_add(52u64)) as *const u8, iota(0), 64);
		v116 = add_r(v48, splat(424u32 as u32));
		v117 = add_r(v116, splat(0u32 as u32));
		v120 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v117), 1);
		v122 = ne64(cat_w(v120, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
		v123 = add_r(v116, splat(4u32 as u32));
		v126 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v123), 1);
		v127 = add_r(v55, splat(48u32 as u32));
		(v129, v130, v131, v132) = (v89, 0u32, splat64(0u64 as u64), v127);
		'l6: loop {
			'b11: {
				v133 = any(&v129);
				if v133 {
					v137 = clt_r(splat(v130 as u32), v75);
					v138 = (v130 < 64u32);
					v140 = and_r(v137, splat(if v138 { u32::MAX } else { 0 }));
					v141 = and_r(v129, v140);
					v142 = any(&v141);
					if v142 {
						'b15: {
							if v138 {
								v147 = 4u32.wrapping_mul(v130);
								v148 = add_r(v116, splat(v147 as u32));
								v151 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v141, v148), 1);
								v152 = cat_w(v151, R([vdupq_n_u32(0); 2]));
								v155 = v152;
								break 'b15;
							} else {
								v155 = splat64(0u64 as u64);
								break 'b15;
							}
						}
						'b24: {
							v156 = add_r(v48, splat(680u32 as u32));
							v157 = 4u32.wrapping_mul(v130);
							v158 = add_r(v156, splat(v157 as u32));
							v161 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v141, v158), 1);
							v162 = cat_w(v161, R([vdupq_n_u32(0); 2]));
							v164 = lt64(splat64(0u64 as u64), v155);
							v165 = and_r(v141, v164);
							v166 = any(&v165);
							if v166 {
								v169 = add64(v131, add64(v155, v162));
								v171 = lt64(v169, v131);
								v172 = bic_r(v165, v171);
								v174 = bsl_w(v165, bsl_w(v172, v169, splat64(18446744073709551615u64 as u64)), v131);
								v175 = add_r(v132, splat(16u32 as u32));
								v178 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v165, v175), 1);
								v180 = sx64(v178);
								v181 = add_r(v132, splat(20u32 as u32));
								v184 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v165, v181), 1);
								v186 = sx64(v184);
								(v202, v203, v204) = (v165, 0u32, splat(4294967295u32 as u32));
								'l23: loop {
									'b36: {
										v205 = any(&v202);
										if v205 {
											v214 = clt_r(splat(v203 as u32), v115);
											v217 = and_r(v214, ceq_r(v204, splat(4294967295u32 as u32)));
											v218 = and_r(v202, v217);
											v219 = any(&v218);
											if v219 {
												'b46: {
													v222 = i8f05645d03b6be84(cx, fp.wrapping_add(17920), v218, a0, v111, v113, splat(v203 as u32));
													v223 = add64(a0, splat64(180u64 as u64));
													v224 = lda_u32(v223, v218);
													v225 = i3c4ce2bbba60dee5(cx, fp.wrapping_add(35328), v218, a0, v224, v222);
													v226 = fla((fp as u64).wrapping_add(32000), 80);
													v227 = (l64(a0)[first(&v218) & 7] as u64);
													v229 = eq64(a0, splat64(v227 as u64));
													v230 = bic_r(v218, v229);
													v231 = any(&v230);
													if v231 {
														id066f32d934c4585(cx, fp.wrapping_add(35328), v218, a0, v225);
														v235 = fla((fp as u64).wrapping_add(44032), 80);
														cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v218, 80);
														break 'b46;
													} else {
														i58705c9b4b9f16b9(cx, fp.wrapping_add(35328), v218, v227, v225);
														v239 = fla((fp as u64).wrapping_add(44032), 80);
														cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v218, 80);
														break 'b46;
													}
												}
												'b61: {
													v242 = i71de212cba31a8ab(cx, fp.wrapping_add(35328), v218, v226, v222, splat(2u32 as u32));
													v243 = eq64(v242, v180);
													v244 = v243;
													v245 = and_r(v218, v244);
													v246 = any(&v245);
													if v246 {
														'b67: {
															v248 = lda_u32(v223, v245);
															v249 = i3c4ce2bbba60dee5(cx, fp.wrapping_add(35328), v245, a0, v248, v222);
															v250 = (l64(a0)[first(&v245) & 7] as u64);
															v252 = eq64(a0, splat64(v250 as u64));
															v253 = bic_r(v245, v252);
															v254 = any(&v253);
															if v254 {
																id066f32d934c4585(cx, fp.wrapping_add(35328), v245, a0, v249);
																v265 = fla((fp as u64).wrapping_add(44032), 80);
																cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v245, 80);
																break 'b67;
															} else {
																i58705c9b4b9f16b9(cx, fp.wrapping_add(35328), v245, v250, v249);
																v269 = fla((fp as u64).wrapping_add(44032), 80);
																cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v245, 80);
																break 'b67;
															}
														}
														v272 = i71de212cba31a8ab(cx, fp.wrapping_add(35328), v245, v226, v222, splat(3u32 as u32));
														v274 = bsl_r(v245, eq64(v272, v186), v243);
														v257 = v274;
														break 'b61;
													} else {
														v257 = v243;
														break 'b61;
													}
												}
												v258 = v257;
												v259 = and_r(v218, v258);
												v260 = bsl_r(v259, splat(v203 as u32), v204);
												v261 = bic_r(v218, v88);
												v262 = any(&v261);
												if v262 {
													v276 = v203.wrapping_add(1u32);
													(v202, v203, v204) = (v261, v276, v260);
													continue 'l23;
												} else {
													v207 = v260;
													break 'b36;
												}
											} else {
												v207 = v204;
												break 'b36;
											}
										} else {
											v207 = v204;
											break 'b36;
										}
									}
									v208 = bic_r(v165, v88);
									v210 = cne_r(v207, splat(4294967295u32 as u32));
									v211 = and_r(v208, v210);
									v212 = any(&v211);
									if v212 {
										'b54: {
											v279 = add_r(v48, splat(936u32 as u32));
											v281 = add_r(v279, mul_r(splat(8u32 as u32), v207));
											v283 = add64(splat64(a3 as u64), cat_w(v281, R([vdupq_n_u32(0); 2])));
											v284 = v130.wrapping_add(1u32);
											if ((v284 < 64u32)) {
												v288 = 4u32.wrapping_mul(v284);
												v289 = add_r(v116, splat(v288 as u32));
												v292 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v211, v289), 1);
												v293 = cat_w(v292, R([vdupq_n_u32(0); 2]));
												v296 = v293;
												break 'b54;
											} else {
												v296 = splat64(0u64 as u64);
												break 'b54;
											}
										}
										v297 = ic5d104877e342f2e(cx, fp.wrapping_add(17920), v211, v296, 65536u64);
										{ let i = words2(v281); stj_u64(v211, bsl_w(v211, { let w0 = l64(v297); let w1 = l64(v155); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v300 = add_r(v48, splat(1448u32 as u32));
										v302 = add_r(v300, mul_r(splat(4u32 as u32), v207));
										v304 = add64(splat64(a3 as u64), cat_w(v302, R([vdupq_n_u32(0); 2])));
										v305 = add_r(v132, splat(28u32 as u32));
										v308 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v211, v305), 1);
										{ let i = words2(v302); stj_u32(v211, v308, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v189 = v174;
										break 'b24;
									} else {
										v189 = v174;
										break 'b24;
									}
								}
							} else {
								v189 = v131;
								break 'b24;
							}
						}
						v190 = add_r(v132, splat(8u32 as u32));
						v193 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v141, v190), 1);
						v198 = bsl_r(v141, add_r(v132, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v193)))), v132);
						v199 = bic_r(v141, v88);
						v200 = any(&v199);
						if v200 {
							v311 = v130.wrapping_add(1u32);
							(v129, v130, v131, v132) = (v199, v311, v189, v198);
							continue 'l6;
						} else {
							v135 = v189;
							break 'b11;
						}
					} else {
						v135 = v131;
						break 'b11;
					}
				} else {
					v135 = v131;
					break 'b11;
				}
			}
			(v314, v315) = (v89, 0u32);
			'l14: loop {
				'b22: {
					v316 = any(&v314);
					if v316 {
						v323 = clt_r(splat(v315 as u32), add_r(v75, splat(1u32 as u32)));
						v326 = and_r(v323, splat(if ((v315 < 64u32)) { u32::MAX } else { 0 }));
						v327 = and_r(v314, v326);
						v328 = any(&v327);
						if v328 {
							v331 = 4u32.wrapping_mul(v315);
							v332 = add_r(v116, splat(v331 as u32));
							{ let i = words2(v332); stj_u32(v327, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v337 = add_r(add_r(v48, splat(680u32 as u32)), splat(v331 as u32));
							{ let i = words2(v337); stj_u32(v327, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v341 = bic_r(v327, v88);
							v342 = any(&v341);
							if v342 {
								v345 = v315.wrapping_add(1u32);
								(v314, v315) = (v341, v345);
								continue 'l14;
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
				'b33: {
					v318 = v122;
					v319 = and_r(v89, v318);
					v320 = any(&v319);
					if v320 {
						v348 = add_r(v48, splat(420u32 as u32));
						stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v348, 1, v319, v126);
						v352 = add_r(v48, splat(408u32 as u32));
						stg_u64_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v352, 1, v319, v135);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b45: {
					v358 = add_r(v48, splat(16u32 as u32));
					v361 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v358), 1);
					v363 = ceq_r(v361, splat(0u32 as u32));
					v364 = and_r(v89, v363);
					v365 = bic_r(v89, v363);
					v366 = any(&v364);
					if v366 {
						'b49: {
							v369 = cne_r(v63, splat(4294967295u32 as u32));
							v370 = and_r(v364, v369);
							v371 = any(&v370);
							if v371 {
								v377 = fla((fp as u64).wrapping_add(15360), 4);
								v600 = (fp as u64).wrapping_add(15360);
								v378 = fla((fp as u64).wrapping_add(15616), 4);
								v601 = (fp as u64).wrapping_add(15616);
								v379 = ia4ffeb402aa11a02(cx, fp.wrapping_add(17920), v370, a0, v92, v63, v600, v601);
								v380 = cne_r(v379, splat(4294967295u32 as u32));
								v381 = v380;
								v382 = and_r(v370, v381);
								v383 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r))));
								v385 = and_r(v380, cne_r(v383, splat(4294967295u32 as u32)));
								v386 = v385;
								v387 = and_r(v370, v386);
								v388 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r))));
								v389 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
								v392 = bsl_r(v370, and_r(v385, cne_r(v388, v389)), splat(if false { u32::MAX } else { 0 }));
								v395 = v392;
								break 'b49;
							} else {
								v395 = splat(if false { u32::MAX } else { 0 });
								break 'b49;
							}
						}
						v396 = fla((fp as u64).wrapping_add(15360), 4);
						{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v364, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						(v399, v400) = (v364, v395);
						'l55: loop {
							'b72: {
								v401 = any(&v399);
								if v401 {
									v409 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
									v410 = clt_r(v409, v115);
									v413 = and_r(v410, ceq_r(v400, R([vdupq_n_u32(0); 2])));
									v414 = and_r(v399, v413);
									v415 = any(&v414);
									if v415 {
										'b80: {
											v418 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
											v419 = cne_r(v418, v63);
											v420 = v419;
											v421 = and_r(v414, v420);
											v422 = any(&v421);
											if v422 {
												v425 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
												v426 = i64e2eecd0b64de72(cx, fp.wrapping_add(17920), v421, a0, v92, v425);
												v427 = bsl_r(v421, v426, v419);
												v430 = v427;
												break 'b80;
											} else {
												v430 = v419;
												break 'b80;
											}
										}
										'b92: {
											v431 = v430;
											v432 = and_r(v414, v431);
											v433 = any(&v432);
											if v433 {
												v435 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
												v436 = (((fp as u64).wrapping_add(15360).wrapping_add(first(&v432) as u64 * 4)) as *const u32).read_unaligned();
												v437 = iedf45bf78d243546(cx, fp.wrapping_add(17920), v432, a0, v92, v436);
												v439 = bsl_r(v432, lt64(splat64(0u64 as u64), v437), v430);
												v442 = v439;
												break 'b92;
											} else {
												v442 = v430;
												break 'b92;
											}
										}
										v443 = bsl_r(v414, v442, v400);
										v444 = bic_r(v414, v88);
										v445 = any(&v444);
										if v445 {
											v447 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r))));
											{ let v = add_r(v447, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v444, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											(v399, v400) = (v444, v443);
											continue 'l55;
										} else {
											v403 = v443;
											break 'b72;
										}
									} else {
										v403 = v400;
										break 'b72;
									}
								} else {
									v403 = v400;
									break 'b72;
								}
							}
							v404 = bic_r(v364, v88);
							v405 = v403;
							v406 = and_r(v404, v405);
							v407 = bsl_r(v406, splat(1u32 as u32), splat(0u32 as u32));
							v374 = v407;
							break 'b45;
						}
					} else {
						v374 = splat(0u32 as u32);
						break 'b45;
					}
				}
				'b58: {
					v375 = any(&v365);
					if v375 {
						v453 = cne_r(v361, splat(4u32 as u32));
						v454 = and_r(v365, v453);
						v455 = any(&v454);
						if v455 {
							v460 = add_r(v48, splat(408u32 as u32));
							v463 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v454, v460), 1);
							v464 = add_r(v48, splat(0u32 as u32));
							v467 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v454, v464), 1);
							v468 = v467;
							v469 = add_r(v48, splat(420u32 as u32));
							v472 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v454, v469), 1);
							v473 = cat_w(v472, R([vdupq_n_u32(0); 2]));
							v474 = v468;
							v476 = lt64(splat64(1u64 as u64), v473);
							v477 = bic_r(v454, v476);
							v479 = ida1944dd57e9d62b(cx, fp.wrapping_add(17920), v454, v474, bsl_w(v477, splat64(1u64 as u64), v473));
							v481 = lt64(splat64(1u64 as u64), v463);
							v482 = bic_r(v454, v481);
							v483 = bsl_w(v482, splat64(1u64 as u64), v463);
							(v486, v487, v488, v489) = (v454, 0u32, v483, splat(if false { u32::MAX } else { 0 }));
							'l64: loop {
								'b79: {
									v490 = any(&v486);
									if v490 {
										v498 = clt_r(splat(v487 as u32), v115);
										v499 = and_r(v486, v498);
										v500 = any(&v499);
										if v500 {
											'b89: {
												v503 = i64e2eecd0b64de72(cx, fp.wrapping_add(17920), v499, a0, v92, splat(v487 as u32));
												v505 = ceq_r(v503, R([vdupq_n_u32(0); 2]));
												v506 = and_r(v499, v505);
												v507 = bic_r(v499, v506);
												v508 = bic_r(v507, v88);
												v509 = any(&v508);
												if v509 {
													'b93: {
														v512 = add_r(v48, splat(152u32 as u32));
														v513 = 4u32.wrapping_mul(v487);
														v514 = add_r(v512, splat(v513 as u32));
														v517 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v508, v514), 1);
														v518 = cat_w(v517, R([vdupq_n_u32(0); 2]));
														v519 = iedf45bf78d243546(cx, fp.wrapping_add(17920), v508, a0, v92, v487);
														v520 = lt64(splat64(0u64 as u64), v518);
														v523 = and_r(v520, lt64(v518, v519));
														v524 = and_r(v508, v523);
														v525 = any(&v524);
														if v525 {
															v533 = ida1944dd57e9d62b(cx, fp.wrapping_add(17920), v524, v488, v519);
															v535 = bsl_w(v524, bsl_w(v524, { let w0 = l64(v533); let w1 = l64(v518); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), v488);
															v538 = v535;
															break 'b93;
														} else {
															v538 = v488;
															break 'b93;
														}
													}
													v539 = eq64(v463, splat64(0u64 as u64));
													v540 = v539;
													v541 = and_r(v508, v540);
													v543 = add_r(add_r(v48, splat(88u32 as u32)), splat(v487 as u32));
													v546 = ld_u8(base_on(&v541, 0u64.wrapping_add((a3 as u64))), ix_on(v541, v543), 1);
													v549 = and_r(v539, cne_r(v546, splat(0u32 as u32)));
													v550 = v549;
													v551 = and_r(v508, v550);
													v553 = lt64(splat64(1u64 as u64), v518);
													v554 = bic_r(v551, v553);
													v559 = and_r(v549, ge64(v519, mul64(splat64(2u64 as u64), bsl_w(v554, splat64(1u64 as u64), v518))));
													v560 = and_r(v508, v559);
													v561 = bsl_r(v560, splat(if true { u32::MAX } else { 0 }), v489);
													(v528, v529) = (v538, v561);
													break 'b89;
												} else {
													(v528, v529) = (v488, v489);
													break 'b89;
												}
											}
											v530 = bic_r(v499, v88);
											v531 = any(&v530);
											if v531 {
												v563 = v487.wrapping_add(1u32);
												(v486, v487, v488, v489) = (v530, v563, v528, v529);
												continue 'l64;
											} else {
												(v492, v493) = (v528, v529);
												break 'b79;
											}
										} else {
											(v492, v493) = (v488, v489);
											break 'b79;
										}
									} else {
										(v492, v493) = (v488, v489);
										break 'b79;
									}
								}
								v494 = bic_r(v454, v88);
								v495 = any(&v494);
								if v495 {
									'b98: {
										v566 = and_r(v494, v318);
										v567 = any(&v566);
										if v567 {
											'b101: {
												v570 = lt64(v479, splat64(250u64 as u64));
												v572 = and_r(v570, ge64(v463, splat64(250u64 as u64)));
												v573 = v572;
												v574 = bic_r(v566, v573);
												v575 = any(&v574);
												if v575 {
													v589 = i2a9cc208c8a851d6(cx, fp.wrapping_add(17920), v574, 8u64, v479);
													v591 = bsl_r(v574, lt64(v589, v463), v572);
													v594 = v591;
													break 'b101;
												} else {
													v594 = v572;
													break 'b101;
												}
											}
											v595 = bsl_r(v566, v594, v122);
											v578 = v595;
											break 'b98;
										} else {
											v578 = v122;
											break 'b98;
										}
									}
									v579 = v578;
									v580 = and_r(v494, v579);
									v581 = bic_r(v494, v579);
									v582 = bsl_r(v580, splat(2u32 as u32), v374);
									v585 = orr_r(ge64(v492, splat64(250u64 as u64)), v493);
									v586 = and_r(v581, v585);
									v587 = bsl_r(v586, splat(1u32 as u32), v582);
									v458 = v587;
									break 'b58;
								} else {
									v458 = v374;
									break 'b58;
								}
							}
						} else {
							v458 = v374;
							break 'b58;
						}
					} else {
						v458 = v374;
						break 'b58;
					}
				}
				if v90 {
					{ let i = words2(v56); stj_u32(v89, v458, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
				} else {
					return ;
				}
			}
		}
	} else {
		return ;
	}
}

/// `house_hash`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i87bc3c99346ed167(cx: Cx) {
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
	i389cc6b32e1cd938(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `seq_line`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i87e7e4d1d3665df4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	'b3: {
		v2 = k;
		v9 = 0u32;
		v29 = add64(a0, splat64(68u64 as u64));
		v30 = lda_u32(v29, v2);
		v32 = clt_r(a1, v30);
		v33 = bic_r(v2, v32);
		v34 = lda_u32(v29, v33);
		v35 = add64(a0, splat64(80u64 as u64));
		v36 = lda_u32(v35, v33);
		v39 = clt_r(a1, add_r(v34, v36));
		v40 = bic_r(v33, v39);
		v42 = bsl_r(v33, bsl_r(v40, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v43 = lda_u32(v29, v2);
		v45 = clt_r(a1, v43);
		v46 = bic_r(v2, v45);
		v47 = any(&v46);
		if v47 {
			v49 = lda_u32(v29, v46);
			v50 = lda_u32(v35, v46);
			v53 = clt_r(a1, add_r(v49, v50));
			v54 = and_r(v46, v53);
			v55 = bic_r(v46, v53);
			v56 = lda_u32(v29, v54);
			v57 = sub_r(a1, v56);
			v58 = lda_u32(v29, v55);
			v59 = sub_r(a1, v58);
			v60 = lda_u32(v35, v55);
			v63 = bsl_r(v46, bsl_r(v55, sub_r(v59, v60), v57), splat(0u32 as u32));
			v66 = v63;
			break 'b3;
		} else {
			v66 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v67 = add64(a0, splat64(72u64 as u64));
		v68 = lda_u32(v67, v2);
		v70 = ceq_r(v68, splat(2u32 as u32));
		v71 = bic_r(v2, v70);
		v73 = bsl_r(v71, splat(0u32 as u32), R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
		v74 = lda_u32(v67, v2);
		v76 = ceq_r(v74, splat(2u32 as u32));
		v77 = and_r(v2, v76);
		v78 = bic_r(v2, v76);
		v79 = any(&v77);
		if v79 {
			v82 = lda_u32(add64(a0, splat64(64u64 as u64)), v77);
			v83 = sub_r(v82, v73);
			v85 = clt_r(splat(4096u32 as u32), v83);
			v86 = bic_r(v77, v85);
			v87 = bsl_r(v86, v83, splat(4096u32 as u32));
			v90 = v87;
			break 'b6;
		} else {
			v90 = splat(v9 as u32);
			break 'b6;
		}
	}
	v92 = lda_u32(add64(a0, splat64(64u64 as u64)), v78);
	v93 = bsl_r(v78, v92, v90);
	v94 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v73.0[r], vdupq_n_s32(-7))));
	v96 = lda_u32(add64(a0, splat64(36u64 as u64)), v2);
	v98 = lda_u32(add64(a0, splat64(88u64 as u64)), v2);
	v104 = add_r(v96, mul_r(add_r(mul_r(add_r(mul_r(a1, v98), v94), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v105 = fla((fp as u64).wrapping_add(5120), 4);
	{ let v = v42; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a2; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v66; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v73; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v93; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v104; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(384u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	return ;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8824525876109a48(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v44: u64;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v68: bool;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v100: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v102: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v120: R<2>;
	'b5: {
		v8 = k;
		v23 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
		v24 = i98e05ae58e247fcf(cx, fp.wrapping_add(3584), v8, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<2, 4>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = i4a2f800bba0423f2(cx, fp.wrapping_add(3584), v31, a0, a1, a2, 1u32);
				if ((v34 == 1u32)) {
					'b9: {
						v41 = ie1429bbda28b239e(cx, fp.wrapping_add(3584), v31, a0, a1, a2, 2u32, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v43 = i01f52b41d832f55b(cx, fp.wrapping_add(5632), v31, a0, v41, and_r(v25, splat(1023u32 as u32)), 8u32);
						v44 = (!0u64);
						v48 = shrv64(splat64(v44 as u64), and_r(lo::<2, 4>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
						v50 = and_r(v48, splat64(((!255u64)) as u64));
						v51 = and_r(v43, v50);
						v52 = mvn_r(v51);
						v60 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v52, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v52)), splat64(9259542123273814144u64 as u64)), v50), splat64(0u64 as u64));
						v61 = and_r(v31, v60);
						v62 = any(&v61);
						if v62 {
							v70 = and_r(v51, splat64(71777214294589695u64 as u64));
							v74 = bsl_w(v61, add64(v70, and_r(shr64(v51, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v51);
							v75 = and_r(v74, splat64(281470681808895u64 as u64));
							v79 = bsl_w(v61, add64(v75, and_r(shr64(v74, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v51);
							v80 = and_r(v79, splat64(4294967295u64 as u64));
							v86 = bsl_r(v61, (lo::<2, 4>(add64(v24, bsl_w(v61, add64(v80, shr64(v79, (32u64 as u32) % 64)), v51)))), v30);
							v87 = orr_r(v29, v61);
							(v90, v91) = (v87, v86);
							break 'b9;
						} else {
							(v90, v91) = (v29, v30);
							break 'b9;
						}
					}
					v92 = bic_r(v31, v90);
					(v65, v66, v67) = (v92, v90, v91);
					break 'b8;
				} else {
					(v65, v66, v67) = (v31, v29, v30);
					break 'b8;
				}
			}
			v68 = any(&v65);
			if v68 {
				v94 = add_r(v25, splat(1u32 as u32));
				(v97, v98, v99) = (v65, v94, v24);
				'l12: loop {
					'b17: {
						v100 = any(&v97);
						if v100 {
							v108 = cle_r(v98, a3);
							v109 = and_r(v97, v108);
							v110 = any(&v109);
							if v110 {
								v113 = i9e8e0aa719412ad5(cx, fp.wrapping_add(3584), v109, a0, a1, a2, 1u32, v98);
								v115 = bsl_w(v109, add64(v99, v113), v99);
								v116 = bic_r(v109, v66);
								v117 = any(&v116);
								if v117 {
									v120 = add_r(v98, splat(1u32 as u32));
									(v97, v98, v99) = (v116, v120, v115);
									continue 'l12;
								} else {
									v102 = v115;
									break 'b17;
								}
							} else {
								v102 = v99;
								break 'b17;
							}
						} else {
							v102 = v99;
							break 'b17;
						}
					}
					v103 = bic_r(v65, v66);
					v105 = bsl_r(v103, (lo::<2, 4>(v102)), v67);
					v38 = v105;
					break 'b5;
				}
			} else {
				v38 = v67;
				break 'b5;
			}
		} else {
			v38 = v30;
			break 'b5;
		}
	}
	return v38;
}

/// `enc_rel`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i885f3be17fdc1123(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v19: R<2>;
	let mut v24: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v26: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: u8;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: u8;
	let mut v59: u32;
	let mut v64: u32;
	let mut v66: R<2>;
	'b4: {
		v2 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23) = (v14, 0u32, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v24 = any(&v21);
					if v24 {
						v36 = clt_r(a1, splat(8u32 as u32));
						v37 = bic_r(v21, v36);
						v40 = clt_r(splat(v22 as u32), bsl_r(v37, splat(8u32 as u32), a1));
						v41 = and_r(v21, v40);
						v42 = any(&v41);
						if v42 {
							v45 = v23;
							v46 = bic_r(v41, v45);
							v50 = (((base_on(&v46, (a0.wrapping_add(((48u32.wrapping_add(v22) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
							v54 = bsl_r(v41, orr_r(v23, ceq_r(splat(((v50 as u32)) as u32), a2)), v23);
							v55 = bic_r(v41, v13);
							v56 = any(&v55);
							if v56 {
								v59 = v22.wrapping_add(1u32);
								(v21, v22, v23) = (v55, v59, v54);
								continue 'l3;
							} else {
								v26 = v54;
								break 'b9;
							}
						} else {
							v26 = v23;
							break 'b9;
						}
					} else {
						v26 = v23;
						break 'b9;
					}
				}
				'b14: {
					v28 = ceq_r(v26, R([vdupq_n_u32(0); 2]));
					v29 = bic_r(v14, v28);
					v31 = (((base_on(&v29, (a0.wrapping_add(48u64) as u64)) as u64)) as *const u8).read_unaligned();
					if ((((v31 as u32)) == 0u32)) {
						v64 = 1u32;
						break 'b14;
					} else {
						v64 = 0u32;
						break 'b14;
					}
				}
				v66 = bsl_r(v14, bsl_r(v29, splat(v64 as u32), splat(2u32 as u32)), splat(0u32 as u32));
				v19 = v66;
				break 'b4;
			}
		} else {
			v19 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `merge_ranks_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i88cbb367c33ea569(cx: Cx) {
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
	i37d96b360e32003e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f16_size`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i88f7999a5ad96d4f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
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
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v2) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = i35c9b8c9dcc7bbf7(cx, fp.wrapping_add(3584), v2, a0, a1, a2, 0u32, a3);
			v28 = ne64(and_r(v25, splat64(1u64 as u64)), splat64(0u64 as u64));
			v29 = bic_r(v2, v28);
			v30 = any(&v29);
			if v30 {
				v37 = lo::<2, 4>(shr64(v25, (1u64 as u32) % 64));
				v39 = clt_r(v37, splat(1u32 as u32));
				v40 = bic_r(v29, v39);
				v42 = bsl_r(v29, bsl_r(v40, v37, splat(1u32 as u32)), splat(1u32 as u32));
				v34 = v42;
				break 'b5;
			} else {
				v34 = splat(1u32 as u32);
				break 'b5;
			}
		} else {
			v32 = i61ac15572bbc40b8(cx, fp.wrapping_add(0), v2, v9, v13, v18, a3);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i88fded382311fa92(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v12: u32;
	let mut v13: i32;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(((v6.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = i8b7827c7e8b13de2(cx, fp.wrapping_add(1024), v1, a0, v12);
	return v13;
}

/// `wave_source_scan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i891d6f0f00f5c989(cx: Cx) {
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
	i84e9a7e6d30e700f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `house_clear`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i89c726a00de265cc(cx: Cx) {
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
	ib6be76567b62b25a(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

