//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_shape`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5e55ebf81d199cb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v16: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v44: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v146: R<1>;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v151: R<2>;
	let mut v371: u64;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v201: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<2>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v267: R<1>;
	let mut v315: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v317: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v332: R<1>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v265: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v353: R<1>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v366: R<1>;
	let mut v368: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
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
						v69 = lda_u32(add64(v63, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v64)), R([vdupq_n_u32(0); 1]))), v52);
						v71 = add_r(v62, mul_r(splat(36u32 as u32), v69));
						v72 = sub_r(v39, splat(1u32 as u32));
						v73 = mul_r(splat(2u32 as u32), v72);
						v79 = lda_u32(add64(v57, cat_w(add_r(v71, mul_r(splat(4u32 as u32), add_r(v73, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v52);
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
							v101 = lda_u32(add64(v95, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v96)), R([vdupq_n_u32(0); 1]))), v86);
							v103 = add_r(v94, mul_r(splat(36u32 as u32), v101));
							v109 = lda_u32(add64(v90, cat_w(add_r(v103, mul_r(splat(4u32 as u32), add_r(v73, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v86);
							v110 = i8ad1afd8fd477af5(cx, fp.wrapping_add(4096), v86, a0, v109);
							v111 = v110;
							v112 = and_r(v86, v111);
							v113 = bic_r(v86, v112);
							v114 = any(&v113);
							if v114 {
								v122 = id09516735a995677(cx, fp.wrapping_add(5120), v113, a0, v109);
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
				v133 = ia0459935ea52d69b(cx, fp.wrapping_add(4096), v47, a0, v44, 26u32);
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
				v152 = i8de94bd2a21beb26(cx, fp.wrapping_add(4096), v148, a0, v137, v371, a3);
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
					v168 = i397c3a4202f9063d(cx, fp.wrapping_add(5120), v158, v165, v166, v167, a2);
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
										v194 = if7e830f4080e280d(cx, fp.wrapping_add(4096), v190, a0, v172);
										v195 = ceq_r(v194, R([vdupq_n_u32(0); 1]));
										v196 = v195;
										v197 = bic_r(v190, v196);
										v198 = any(&v197);
										if v198 {
											v201 = id09516735a995677(cx, fp.wrapping_add(5120), v197, a0, v172);
											v206 = bsl_r(v197, cne_r(R([{ let r = 0usize; vshlq_u32(and_r(v201, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(12u32 as u32)), v195);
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
												v216 = id09516735a995677(cx, fp.wrapping_add(5120), v213, a0, v172);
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
														v249 = i46e3abf15aaaf2e4(cx, fp.wrapping_add(4096), v245, a0, v172);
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
														v259 = i46e3abf15aaaf2e4(cx, fp.wrapping_add(4096), v256, a0, v172);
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
										v267 = i01a2d4bcfe8745e1(cx, fp.wrapping_add(4096), v229, a0, a2, v172);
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
								v292 = orr_r(v288, ceq_r(orr_r(v279, v287), R([vdupq_n_u32(0); 1])));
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
								v309 = i397c3a4202f9063d(cx, fp.wrapping_add(5120), v304, v307, v166, v308, a2);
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
													v325 = if7e830f4080e280d(cx, fp.wrapping_add(4096), v321, a0, v313);
													v326 = ceq_r(v325, R([vdupq_n_u32(0); 1]));
													v327 = v326;
													v328 = bic_r(v321, v327);
													v329 = any(&v328);
													if v329 {
														v332 = id09516735a995677(cx, fp.wrapping_add(5120), v328, a0, v313);
														v337 = bsl_r(v328, cne_r(R([{ let r = 0usize; vshlq_u32(and_r(v332, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(12u32 as u32)), v326);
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
																v359 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																v360 = i46e3abf15aaaf2e4(cx, fp.wrapping_add(4096), v349, a0, v313);
																i056d08dfd9d42bc1(cx, fp.wrapping_add(4096), v349, a1, 8u32, v358, v359, v184, v181, v360, cat_w(a2, R([vdupq_n_u32(0); 1])));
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
													v368 = i01a2d4bcfe8745e1(cx, fp.wrapping_add(4096), v354, a0, a2, v313);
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

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5ec97f21919f7e5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) {
	let mut v12: R<1>;
	let mut v35: R<1>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: bool;
	let mut v74: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v94: u32;
	let mut v101: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v157: bool;
	let mut v115: u64;
	let mut v123: u64;
	let mut v126: u64;
	let mut v161: u32;
	let mut v165: bool;
	let mut v168: u32;
	let mut v131: u32;
	let mut v133: u64;
	let mut v142: i64;
	let mut v153: u32;
	let mut v172: u32;
	let mut v173: bool;
	let mut v183: bool;
	let mut v186: bool;
	let mut v189: u8;
	let mut v190: u32;
	let mut v192: u64;
	let mut v196: bool;
	let mut v199: bool;
	let mut v175: u32;
	let mut v179: u32;
	let mut v176: u32;
	let mut v177: bool;
	let mut v180: u32;
	let mut v203: u32;
	let mut v204: bool;
	let mut v230: u32;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v207: bool;
	let mut v210: bool;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v240: u32;
	let mut v214: u8;
	let mut v215: u32;
	let mut v217: u64;
	let mut v223: bool;
	let mut v226: bool;
	let mut v259: u64;
	let mut v261: u64;
	let mut v262: bool;
	let mut v295: u32;
	let mut v291: u64;
	let mut v293: u32;
	let mut v251: u64;
	let mut v255: u64;
	let mut v462: u32;
	let mut v264: i64;
	let mut v265: u64;
	let mut v266: u64;
	let mut v270: u64;
	let mut v272: i64;
	let mut v278: u32;
	let mut v280: u64;
	let mut v281: u32;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v298: u32;
	let mut v299: R<1>;
	let mut v455: u32;
	let mut v456: u32;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v300: u64;
	let mut v302: u32;
	let mut v304: u32;
	let mut v305: bool;
	let mut v458: u32;
	let mut v459: i32;
	let mut v433: u32;
	let mut v309: bool;
	let mut v311: bool;
	let mut v473: u32;
	let mut v476: u32;
	let mut v477: u32;
	let mut v436: bool;
	let mut v318: u32;
	let mut v319: bool;
	let mut v322: bool;
	let mut v325: u32;
	let mut v326: bool;
	let mut v329: bool;
	let mut v439: u32;
	let mut v441: bool;
	let mut v444: bool;
	let mut v323: i32;
	let mut v313: i32;
	let mut v330: i32;
	let mut v314: bool;
	let mut v315: u32;
	let mut v316: bool;
	let mut v356: bool;
	let mut v332: u32;
	let mut v350: bool;
	let mut v333: u64;
	let mut v337: u16;
	let mut v338: u32;
	let mut v340: u64;
	let mut v346: bool;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v351: R<1>;
	let mut v360: u32;
	let mut v377: R<1>;
	let mut v375: bool;
	let mut v363: u32;
	let mut v364: bool;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v367: bool;
	let mut v370: bool;
	let mut v425: u32;
	let mut v385: R<1>;
	let mut v410: u32;
	let mut v396: u64;
	let mut v390: u64;
	let mut v391: u32;
	let mut v397: u64;
	let mut v404: u32;
	let mut v408: R<1>;
	let mut v392: i64;
	let mut v394: u64;
	let mut v416: u32;
	let mut v419: u32;
	v12 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v52 = (fp as u64).wrapping_add(512);
	v53 = (fp as u64).wrapping_add(17920);
	i3d0d3ca31d59cedb(cx, fp.wrapping_add(9216), v12, a0, a1, v52.wrapping_sub(v53));
	v57 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = (((v52.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v61 = (((v52.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
	v63 = (((v52.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v65 = (((v52.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v67 = (((v52.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v69 = (((v52.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v71 = (((v52.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v73 = ((((v52.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
	v74 = a0.wrapping_add(184u64);
	core::ptr::copy((v52 as u64) as *const u8, (v74 as u64) as *mut u8, 80);
	(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(a1);
	(((a0.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned(v69);
	v80 = a0.wrapping_add(328u64);
	(((v80 as u64)) as *mut u32).write_unaligned(v65);
	v82 = a0.wrapping_add(332u64);
	(((v82 as u64)) as *mut u32).write_unaligned(v67);
	v84 = a0.wrapping_add(320u64);
	(((v84 as u64)) as *mut u32).write_unaligned(2u32);
	if ((v67 == v65)) {
		return ;
	} else {
		'b7: {
			v89 = a0.wrapping_add(304u64);
			v90 = (((v89 as u64)) as *const u32).read_unaligned();
			if ((v90 == 0u32)) {
				v94 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
				if ((v94 == 4294967295u32)) {
					return ;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v73 {
			v101 = (((v89 as u64)) as *const u32).read_unaligned();
			if ((v101 == 0u32)) {
				return ;
			} else {
				'b19: {
					v108 = a0.wrapping_add(280u64);
					v109 = (((v108 as u64)) as *const u64).read_unaligned();
					if ((((((v109.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
						v115 = (((v108 as u64)) as *const u64).read_unaligned();
						v123 = (((v57.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(((((v115.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64))) as u64)) as *const u64).read_unaligned();
						v126 = v123;
						break 'b19;
					} else {
						v126 = 0u64;
						break 'b19;
					}
				}
				if ((v126 == 0u64)) {
					return ;
				} else {
					v131 = (((v57.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
					(((v84 as u64)) as *mut u32).write_unaligned(3u32);
					v133 = a0.wrapping_add(344u64);
					(((v133 as u64)) as *mut u64).write_unaligned(v126.wrapping_add(4u64.wrapping_mul((((v131 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64));
					v142 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(9216), v12, a0, 0u32);
					v153 = (((v57.wrapping_add(((v126.wrapping_add(((4u32.wrapping_mul(((((((((v142 as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v131))) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
					(((v80 as u64)) as *mut u32).write_unaligned(v153);
					(((v82 as u64)) as *mut u32).write_unaligned(0u32);
					return ;
				}
			}
		} else {
			'b18: {
				v104 = (((v89 as u64)) as *const u32).read_unaligned();
				if ((v104 != 0u32)) {
					v157 = id90f062744bb3304(cx, fp.wrapping_add(9216), v12, a0, a1);
					if ((!v157)) {
						v161 = (((v80 as u64)) as *const u32).read_unaligned();
						(((v82 as u64)) as *mut u32).write_unaligned(v161);
						return ;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			}
			v165 = i8798dcae10d4c692(cx, fp.wrapping_add(9216), v12, a0, v52);
			if v165 {
				return ;
			} else {
				v168 = (((v89 as u64)) as *const u32).read_unaligned();
				if ((v168 == 0u32)) {
					return ;
				} else {
					'b28: {
						v172 = (((v89 as u64)) as *const u32).read_unaligned();
						v173 = (0u32 < v172);
						if v173 {
							v183 = (0u32 < v71);
							v186 = v183;
							break 'b28;
						} else {
							v186 = v173;
							break 'b28;
						}
					}
					'b31: {
						if v186 {
							v189 = (((v59.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
							v190 = (v189 as u32);
							v192 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
							v196 = (v190 == ((((v192.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
							v199 = v196;
							break 'b31;
						} else {
							v199 = v186;
							break 'b31;
						}
					}
					'b35: {
						if v199 {
							v175 = 0u32;
							'l34: loop {
								v176 = v175.wrapping_add(1u32);
								v177 = any(&v12);
								if v177 {
									'b44: {
										v203 = (((v89 as u64)) as *const u32).read_unaligned();
										v204 = (v176 < v203);
										if v204 {
											v207 = (v176 < v71);
											v210 = v207;
											break 'b44;
										} else {
											v210 = v204;
											break 'b44;
										}
									}
									'b56: {
										if v210 {
											v214 = (((v59.wrapping_add(((v176 as u64))) as u64)) as *const u8).read_unaligned();
											v215 = (v214 as u32);
											v217 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v223 = (v215 == ((((v217.wrapping_shr(((4u32.wrapping_mul(v176) as u64)) as u32) as u32)) & 15u32)));
											v226 = v223;
											break 'b56;
										} else {
											v226 = v210;
											break 'b56;
										}
									}
									if v226 {
										v175 = v176;
										continue 'l34;
									} else {
										v179 = v176;
										break 'b35;
									}
								} else {
									v179 = v176;
									break 'b35;
								}
							}
						} else {
							v179 = 0u32;
							break 'b35;
						}
					}
					'b43: {
						v180 = (((v89 as u64)) as *const u32).read_unaligned();
						if ((v179 < v180)) {
							(v230, v231) = (0u32, v35);
							'l42: loop {
								'b77: {
									'b53: {
										if ((v230 == 1u32)) {
											v240 = (((v89 as u64)) as *const u32).read_unaligned();
											if ((v240 == 1u32)) {
												if ((v61 != 0u64)) {
													if ((v63 != 2u32)) {
														v251 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v255 = i24d4a0b2da88f062(cx, fp.wrapping_add(9216), v12, v61, ((((v251.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
														if ((v255 != 0u64)) {
															v264 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(9216), v12, a0, 0u32);
															v265 = (fp as u64).wrapping_add(6400);
															v266 = (fp as u64).wrapping_add(10752);
															i7a5f4dc1a0cb789b(cx, fp.wrapping_add(9216), v12, v255, v264, v265.wrapping_sub(v266));
															(((v84 as u64)) as *mut u32).write_unaligned(5u32);
															v270 = a0.wrapping_add(340u64);
															v272 = (v255.wrapping_add(136u64) as i64);
															(((v270 as u64)) as *mut u32).write_unaligned(((v272.wrapping_sub(((v61 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32)));
															v278 = (((v265 as u64)) as *const u32).read_unaligned();
															(((v80 as u64)) as *mut u32).write_unaligned(v278);
															v280 = (fp as u64).wrapping_add(6404);
															v281 = (((v280 as u64)) as *const u32).read_unaligned();
															(((v82 as u64)) as *mut u32).write_unaligned(v281);
															v283 = orr_r(v231, v12);
															v286 = v283;
															break 'b77;
														} else {
															break 'b53;
														}
													} else {
														break 'b53;
													}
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
									'b67: {
										v259 = (fp as u64).wrapping_add(9216);
										core::ptr::copy((v52 as u64) as *const u8, (v259 as u64) as *mut u8, 80);
										v261 = (fp as u64).wrapping_add(9280);
										v262 = ((((v261 as u64)) as *const u8).read_unaligned() != 0);
										if v262 {
											v295 = 0u32;
											break 'b67;
										} else {
											v291 = (((v259 as u64)) as *const u64).read_unaligned();
											v293 = (((v291.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v295 = v293;
											break 'b67;
										}
									}
									if ((0u32 < v295)) {
										(v298, v299) = (0u32, v231);
										'l78: loop {
											'b100: {
												v300 = i5a998ee151fdff86(cx, fp.wrapping_add(9216), v12, v52, v298);
												v302 = (((v300.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v304 = (((v300.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v305 = (v230 == 0u32);
												if v305 {
													'b95: {
														v309 = (v304 == 2u32);
														if v309 {
															v318 = (((v89 as u64)) as *const u32).read_unaligned();
															v319 = (v302 >= v318);
															v322 = v319;
															break 'b95;
														} else {
															v322 = v309;
															break 'b95;
														}
													}
													v323 = (v322 as i32);
													v313 = v323;
													break 'b100;
												} else {
													'b96: {
														v311 = (v304 == 0u32);
														if v311 {
															v325 = (((v89 as u64)) as *const u32).read_unaligned();
															v326 = (v302 == v325);
															v329 = v326;
															break 'b96;
														} else {
															v329 = v311;
															break 'b96;
														}
													}
													v330 = (v329 as i32);
													v313 = v330;
													break 'b100;
												}
											}
											'b107: {
												v314 = (v313 != 0);
												v315 = (((v89 as u64)) as *const u32).read_unaligned();
												v316 = (0u32 < v315);
												if v316 {
													v356 = v314;
													break 'b107;
												} else {
													v356 = v316;
													break 'b107;
												}
											}
											'b111: {
												if v356 {
													v332 = 0u32;
													'l110: loop {
														v333 = v300.wrapping_add(8u64);
														v337 = (((v333.wrapping_add(((2u32.wrapping_mul(v332) as u64))) as u64)) as *const u16).read_unaligned();
														v338 = (v337 as u32);
														v340 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v346 = (v338 == ((((v340.wrapping_shr(((4u32.wrapping_mul(v332) as u64)) as u32) as u32)) & 15u32)));
														v347 = bic_r(v12, v299);
														v348 = any(&v347);
														if v348 {
															v360 = v332.wrapping_add(1u32);
															if v348 {
																'b127: {
																	v363 = (((v89 as u64)) as *const u32).read_unaligned();
																	v364 = (v360 < v363);
																	if v364 {
																		v367 = if any(&v347) { v346 } else { v364 };
																		v370 = v367;
																		break 'b127;
																	} else {
																		v370 = v364;
																		break 'b127;
																	}
																}
																if v370 {
																	v332 = v360;
																	continue 'l110;
																} else {
																	v350 = v346;
																	break 'b111;
																}
															} else {
																v350 = v346;
																break 'b111;
															}
														} else {
															v350 = v346;
															break 'b111;
														}
													}
												} else {
													v350 = v314;
													break 'b111;
												}
											}
											'b118: {
												v351 = bic_r(v12, v299);
												if ((!v350)) {
													v377 = v299;
													break 'b118;
												} else {
													v375 = any(&v351);
													if v375 {
														if v305 {
															(((v84 as u64)) as *mut u32).write_unaligned(4u32);
															ia249d972972524c1(cx, fp.wrapping_add(9216), v351, a0, v300);
															v385 = orr_r(v299, v351);
															v377 = v385;
															break 'b118;
														} else {
															if v375 {
																'b140: {
																	if v375 {
																		v410 = (((v89 as u64)) as *const u32).read_unaligned();
																		if ((0u32 < v410)) {
																			(v390, v391) = (2611923443488327891u64, 0u32);
																			'l141: loop {
																				v392 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(9216), v351, a0, v391);
																				v394 = ib9bb908e5670916f(cx, fp.wrapping_add(9216), v351, v57, 0u32, v390, ((v392 as u64)));
																				if v375 {
																					v416 = v391.wrapping_add(1u32);
																					if v375 {
																						v419 = (((v89 as u64)) as *const u32).read_unaligned();
																						if ((v416 < v419)) {
																							(v390, v391) = (v394, v416);
																							continue 'l141;
																						} else {
																							v396 = v394;
																							break 'b140;
																						}
																					} else {
																						v396 = v394;
																						break 'b140;
																					}
																				} else {
																					v396 = v394;
																					break 'b140;
																				}
																			}
																		} else {
																			v396 = 2611923443488327891u64;
																			break 'b140;
																		}
																	} else {
																		v396 = 2611923443488327891u64;
																		break 'b140;
																	}
																}
																v397 = i7ec3434578127ebd(cx, fp.wrapping_add(9216), v351, v57, 0u32, v298, v396);
																(((v84 as u64)) as *mut u32).write_unaligned(1u32);
																(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v298);
																(((v80 as u64)) as *mut u32).write_unaligned(((v397.wrapping_shr(32u64 as u32) as u32)));
																v404 = (((v80 as u64)) as *const u32).read_unaligned();
																(((v82 as u64)) as *mut u32).write_unaligned(v404.wrapping_add(((v397 as u32))));
																v408 = orr_r(v299, v351);
																v377 = v408;
																break 'b118;
															} else {
																v377 = v299;
																break 'b118;
															}
														}
													} else {
														v377 = v299;
														break 'b118;
													}
												}
											}
											v378 = bic_r(v12, v377);
											v379 = any(&v378);
											if v379 {
												v425 = v298.wrapping_add(1u32);
												if v379 {
													if ((v425 < v295)) {
														(v298, v299) = (v425, v377);
														continue 'l78;
													} else {
														v286 = v377;
														break 'b77;
													}
												} else {
													v286 = v377;
													break 'b77;
												}
											} else {
												v286 = v377;
												break 'b77;
											}
										}
									} else {
										v286 = v231;
										break 'b77;
									}
								}
								v287 = bic_r(v12, v286);
								v288 = any(&v287);
								if v288 {
									v433 = v230.wrapping_add(1u32);
									if v288 {
										'b99: {
											v436 = (v433 < 2u32);
											if v436 {
												v439 = (((v89 as u64)) as *const u32).read_unaligned();
												v441 = if any(&v287) { ((v179 < v439)) } else { v436 };
												v444 = v441;
												break 'b99;
											} else {
												v444 = v436;
												break 'b99;
											}
										}
										if v444 {
											(v230, v231) = (v433, v286);
											continue 'l42;
										} else {
											v234 = v286;
											break 'b43;
										}
									} else {
										v234 = v286;
										break 'b43;
									}
								} else {
									v234 = v286;
									break 'b43;
								}
							}
						} else {
							v234 = v35;
							break 'b43;
						}
					}
					v235 = bic_r(v12, v234);
					v236 = any(&v235);
					if v236 {
						if ((v179 == 0u32)) {
							return ;
						} else {
							if v236 {
								'b76: {
									if v236 {
										if ((v65 < v67)) {
											(v455, v456) = (v65, v67);
											'l79: loop {
												'b92: {
													v458 = v455.wrapping_add(v456).checked_div(2u32).unwrap_or(0);
													v459 = i2032b3530aa5753e(cx, fp.wrapping_add(9216), v235, a0, v52, v458, v179);
													if ((v459 < (0i64 as i32))) {
														v473 = v458.wrapping_add(1u32);
														(v476, v477) = (v473, v456);
														break 'b92;
													} else {
														(v476, v477) = (v455, v458);
														break 'b92;
													}
												}
												if v236 {
													if ((v476 < v477)) {
														(v455, v456) = (v476, v477);
														continue 'l79;
													} else {
														v462 = v476;
														break 'b76;
													}
												} else {
													v462 = v476;
													break 'b76;
												}
											}
										} else {
											v462 = v65;
											break 'b76;
										}
									} else {
										v462 = v65;
										break 'b76;
									}
								}
								(((v84 as u64)) as *mut u32).write_unaligned(0u32);
								(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v179);
								(((v80 as u64)) as *mut u32).write_unaligned(v462);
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
		}
	}
}

/// `scan_gather`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5fd3037391552d5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: u64, a6: R<1>, a7: u32, a8: u64) -> u64 {
	let mut v2: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: u64;
	let mut v27: u32;
	let mut v34: u32;
	let mut v36: bool;
	let mut v54: bool;
	let mut v57: bool;
	let mut v38: u32;
	let mut v39: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: u64;
	let mut v70: u64;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: u32;
	let mut v105: u32;
	let mut v102: u32;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v130: u32;
	let mut v132: bool;
	let mut v134: bool;
	let mut v137: bool;
	let mut v140: bool;
	'b3: {
		v2 = k;
		v17 = ceq_r(a6, splat(0u32 as u32));
		v18 = and_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			(((a8.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a4);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v26 = a8.wrapping_add(0u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		if v19 {
			(((v26 as u64)) as *mut u32).write_unaligned((words1(a3)[last(&v18)] as u32));
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v34 = (((v26 as u64)) as *const u32).read_unaligned();
		v36 = (0u32 < a7);
		if v36 {
			v54 = (v27 < v34);
			v57 = v54;
			break 'b9;
		} else {
			v57 = v36;
			break 'b9;
		}
	}
	'b13: {
		if v57 {
			(v38, v39) = (v27, 0u32);
			'l12: loop {
				'b16: {
					v40 = add_r(splat(v38 as u32), a6);
					v41 = clt_r(v40, a3);
					v42 = v41;
					v43 = and_r(v2, v42);
					v44 = any(&v43);
					if v44 {
						v61 = i490e89486aa833a0(cx, fp.wrapping_add(5120), v43, a0, a1, a2, v40);
						v62 = bsl_r(v43, v61, v41);
						v65 = v62;
						break 'b16;
					} else {
						v65 = v41;
						break 'b16;
					}
				}
				'b19: {
					v66 = v65;
					v67 = bic_r(v2, v66);
					v68 = bsl_r(v67, splat(0u32 as u32), splat(1u32 as u32));
					v69 = (fp as u64).wrapping_add(3584);
					v70 = (fp as u64).wrapping_add(8192);
					icabe9f72f5ce9c33(cx, fp.wrapping_add(5120), v2, v68, a6, a7, a8, v69.wrapping_sub(v70));
					v73 = and_r(v2, v66);
					v74 = fla((fp as u64).wrapping_add(3584), 8);
					v75 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v79 = and_r(v65, clt_r(add_r(splat(v39 as u32), v75), splat(a7 as u32)));
					v80 = and_r(v2, v79);
					v81 = any(&v80);
					if v81 {
						v83 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
						v84 = add_r(splat(v39 as u32), v83);
						{ let i = words1(v84); stj_u32(v80, v40, |j| ((0u64.wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b22: {
					v91 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v95 = and_r(v65, cge_r(add_r(splat(v39 as u32), v91), splat(a7 as u32)));
					v96 = bic_r(v2, v95);
					v98 = i943a3875a0a760bb(cx, fp.wrapping_add(5120), v2, bsl_r(v96, splat(4294967295u32 as u32), v40), a6, a7, a8);
					if ((v98 != 4294967295u32)) {
						v105 = v98;
						break 'b22;
					} else {
						v102 = v38.wrapping_add(a7);
						if ((v102 < v34)) {
							v105 = v102;
							break 'b22;
						} else {
							v105 = v34;
							break 'b22;
						}
					}
				}
				'b27: {
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned(v105);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v113 = (((v26 as u64)) as *const u32).read_unaligned();
					v115 = fla((fp as u64).wrapping_add(3588), 8);
					v116 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v119 = clt_r(add_r(splat(v39 as u32), v116), splat(a7 as u32));
					v120 = and_r(v2, v119);
					v121 = bic_r(v2, v119);
					v122 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v124 = bsl_r(v121, splat(a7 as u32), add_r(splat(v39 as u32), v122));
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned((words1(v124)[last(&v18)] as u32));
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v130 = (((v26 as u64)) as *const u32).read_unaligned();
				v132 = any(&v2);
				if v132 {
					'b35: {
						v134 = (v130 < a7);
						if v134 {
							v137 = (v113 < v34);
							v140 = v137;
							break 'b35;
						} else {
							v140 = v134;
							break 'b35;
						}
					}
					if v140 {
						(v38, v39) = (v113, v130);
						continue 'l12;
					} else {
						(v46, v47) = (v113, v130);
						break 'b13;
					}
				} else {
					(v46, v47) = (v113, v130);
					break 'b13;
				}
			}
		} else {
			(v46, v47) = (v27, 0u32);
			break 'b13;
		}
	}
	v50 = ((v46 as u64)).wrapping_shl(32u64 as u32);
	return ((v50 | ((v47 as u64))));
}

/// `consolidate_rowsout`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if643496e7aafaf6c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ic58321778241d2aa(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if65272153377c1b9(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v25: R<1>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<2>;
	let mut v92: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: bool;
	let mut v123: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v128: R<1>;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v168: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v181: u64;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v191: R<1>;
	let mut v207: u32;
	let mut v208: bool;
	let mut v192: u32;
	let mut v193: u64;
	let mut v195: u32;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v211: bool;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v230: u64;
	let mut v231: bool;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v223: u32;
	let mut v243: u32;
	let mut v244: u64;
	let mut v246: u32;
	let mut v247: bool;
	let mut v251: u32;
	let mut v252: bool;
	let mut v255: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v262: R<1>;
	let mut v266: R<1>;
	let mut v267: u32;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v271: u32;
	let mut v273: u32;
	let mut v279: u32;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v295: R<1>;
	let mut v300: u32;
	let mut v301: u64;
	let mut v303: u32;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v328: R<1>;
	let mut v329: u32;
	let mut v330: R<1>;
	let mut v777: u32;
	let mut v778: R<2>;
	let mut v780: R<2>;
	let mut v313: u32;
	let mut v315: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v331: bool;
	let mut v784: R<1>;
	let mut v785: u32;
	let mut v786: R<1>;
	let mut v318: u32;
	let mut v339: u32;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v333: R<1>;
	let mut v787: bool;
	let mut v938: R<1>;
	let mut v939: u32;
	let mut v940: R<1>;
	let mut v346: u32;
	let mut v352: u32;
	let mut v353: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: bool;
	let mut v789: R<1>;
	let mut v941: bool;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v803: u32;
	let mut v804: bool;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: bool;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v948: bool;
	let mut v943: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v421: bool;
	let mut v807: u32;
	let mut v814: u32;
	let mut v817: R<1>;
	let mut v820: R<1>;
	let mut v841: u32;
	let mut v842: u64;
	let mut v843: u32;
	let mut v844: u32;
	let mut v848: R<2>;
	let mut v951: u32;
	let mut v952: bool;
	let mut v367: u32;
	let mut v373: u32;
	let mut v375: R<1>;
	let mut v378: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: bool;
	let mut v852: R<1>;
	let mut v853: u32;
	let mut v854: R<1>;
	let mut v855: R<2>;
	let mut v960: R<1>;
	let mut v956: bool;
	let mut v958: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v429: u32;
	let mut v431: u32;
	let mut v432: u32;
	let mut v446: R<1>;
	let mut v447: u32;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v825: u32;
	let mut v827: R<1>;
	let mut v830: R<1>;
	let mut v856: bool;
	let mut v928: u32;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: bool;
	let mut v992: u32;
	let mut v993: R<2>;
	let mut v995: R<2>;
	let mut v388: u32;
	let mut v389: u64;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v397: R<1>;
	let mut v450: bool;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: bool;
	let mut v968: u32;
	let mut v974: u64;
	let mut v978: R<1>;
	let mut v981: R<1>;
	let mut v999: R<1>;
	let mut v1000: u32;
	let mut v1001: R<1>;
	let mut v401: u64;
	let mut v402: u64;
	let mut v406: u32;
	let mut v407: R<1>;
	let mut v410: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v834: u32;
	let mut v864: u32;
	let mut v865: bool;
	let mut v982: R<1>;
	let mut v983: bool;
	let mut v1002: bool;
	let mut v1115: u64;
	let mut v1116: u64;
	let mut v412: R<1>;
	let mut v414: u32;
	let mut v462: u32;
	let mut v464: u32;
	let mut v469: u32;
	let mut v473: u32;
	let mut v476: R<1>;
	let mut v477: u32;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v454: bool;
	let mut v881: R<1>;
	let mut v869: u32;
	let mut v876: u32;
	let mut v879: R<1>;
	let mut v985: u32;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: bool;
	let mut v1004: R<1>;
	let mut v480: bool;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: bool;
	let mut v1018: u32;
	let mut v1019: bool;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1010: bool;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v564: R<1>;
	let mut v567: R<1>;
	let mut v570: R<1>;
	let mut v886: u32;
	let mut v888: R<1>;
	let mut v891: R<1>;
	let mut v1022: bool;
	let mut v1024: R<1>;
	let mut v1027: R<1>;
	let mut v1042: u32;
	let mut v1043: u64;
	let mut v1044: u32;
	let mut v1045: u32;
	let mut v1049: R<2>;
	let mut v493: u32;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v571: R<1>;
	let mut v572: bool;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: bool;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: bool;
	let mut v1053: R<1>;
	let mut v1054: u32;
	let mut v1055: R<1>;
	let mut v1056: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v498: bool;
	let mut v554: u32;
	let mut v575: u64;
	let mut v576: bool;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v911: R<1>;
	let mut v912: R<2>;
	let mut v1035: u32;
	let mut v1057: bool;
	let mut v1107: u32;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v580: R<1>;
	let mut v916: u32;
	let mut v918: R<1>;
	let mut v919: u32;
	let mut v922: R<2>;
	let mut v913: R<1>;
	let mut v914: bool;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v1062: bool;
	let mut v551: u32;
	let mut v514: u32;
	let mut v515: u64;
	let mut v517: u32;
	let mut v583: u32;
	let mut v584: u64;
	let mut v587: R<1>;
	let mut v588: u32;
	let mut v925: u32;
	let mut v1065: u32;
	let mut v1066: bool;
	let mut v522: u32;
	let mut v525: u32;
	let mut v589: bool;
	let mut v1073: R<1>;
	let mut v1070: bool;
	let mut v1071: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: bool;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: bool;
	let mut v529: bool;
	let mut v608: R<1>;
	let mut v609: bool;
	let mut v615: R<1>;
	let mut v616: u32;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v1081: u32;
	let mut v1087: u64;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1094: R<1>;
	let mut v1096: R<2>;
	let mut v1099: R<1>;
	let mut v1100: R<2>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v612: u32;
	let mut v619: bool;
	let mut v1101: R<1>;
	let mut v1102: bool;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v537: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: bool;
	let mut v1104: u32;
	let mut v628: u32;
	let mut v630: u32;
	let mut v635: u32;
	let mut v639: u32;
	let mut v642: R<1>;
	let mut v643: u32;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: bool;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: bool;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v659: u32;
	let mut v650: R<1>;
	let mut v651: bool;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v664: bool;
	let mut v768: u32;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v765: u32;
	let mut v674: u32;
	let mut v675: u32;
	let mut v677: R<1>;
	let mut v682: u32;
	let mut v683: u64;
	let mut v685: u32;
	let mut v690: u32;
	let mut v693: u32;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: bool;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v704: R<1>;
	let mut v706: R<2>;
	let mut v709: R<1>;
	let mut v713: R<1>;
	let mut v717: R<1>;
	let mut v719: R<2>;
	let mut v736: R<1>;
	let mut v737: u32;
	let mut v738: bool;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: bool;
	let mut v753: u32;
	let mut v754: R<1>;
	let mut v758: R<1>;
	let mut v759: bool;
	let mut v743: R<1>;
	let mut v745: R<1>;
	let mut v762: u32;
	v25 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (fp as u64).wrapping_add(7936);
	v88 = (fp as u64).wrapping_add(49152);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(32256), v25, v87.wrapping_sub(v88));
	v91 = fla((fp as u64).wrapping_add(7936), 176);
	v92 = (l64(v91)[first(&v25) & 7] as u64);
	core::ptr::copy((v92 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v94 = i1589d6829c219f01(cx, fp.wrapping_add(32256), v25, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v98 = i31c96e1c255d59d3(cx, fp.wrapping_add(32256), v25, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v85) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v114 = v113.wrapping_add(360u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = (v115 != 0u32);
			if v116 {
				v123 = v116;
				break 'b5;
			} else {
				v120 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v121 = (v120 != 0u32);
				v123 = v121;
				break 'b5;
			}
		}
		if v123 {
			return ;
		} else {
			v128 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(8u32) as u32), a28);
			v133 = (((v112.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v135 = cge_r(v128, splat(v133 as u32));
			v136 = and_r(v25, v135);
			v137 = bic_r(v25, v136);
			v138 = any(&v137);
			if v138 {
				v141 = cne_r(v128, splat(0u32 as u32));
				v142 = and_r(v137, v141);
				v143 = orr_r(v136, v142);
				v144 = bic_r(v137, v143);
				v145 = any(&v144);
				if v145 {
					v149 = (((v102.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v150 = i3da52405010071fc(cx, fp.wrapping_add(32256), v144, v87, v149);
					v152 = (((v102.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v153 = i3da52405010071fc(cx, fp.wrapping_add(32256), v144, v87, v152);
					v155 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v156 = i3da52405010071fc(cx, fp.wrapping_add(32256), v144, v87, v155);
					v158 = (((v102.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v159 = i3da52405010071fc(cx, fp.wrapping_add(32256), v144, v87, v158);
					v161 = (((v102.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v162 = i3da52405010071fc(cx, fp.wrapping_add(32256), v144, v87, v161);
					v164 = (((v102.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v165 = i3da52405010071fc(cx, fp.wrapping_add(32256), v144, v87, v164);
					v166 = (((v105 as u64)) as *const u32).read_unaligned();
					v168 = (((v105.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v170 = (((v162.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v171 = v102.wrapping_add(56u64);
					v172 = (((v171 as u64)) as *const u32).read_unaligned();
					v173 = i3da52405010071fc(cx, fp.wrapping_add(32256), v144, v87, v172);
					v174 = v102.wrapping_add(60u64);
					v175 = (((v174 as u64)) as *const u32).read_unaligned();
					v176 = i3da52405010071fc(cx, fp.wrapping_add(32256), v144, v87, v175);
					v178 = (((v102.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v179 = i3da52405010071fc(cx, fp.wrapping_add(32256), v144, v87, v178);
					v180 = (fp as u64).wrapping_add(22528);
					v181 = (fp as u64).wrapping_add(35840);
					i448c52424cf324c8(cx, fp.wrapping_add(32256), v144, v102, v173, v176, 5u32, v168, 2u32, v179, v180.wrapping_sub(v181));
					(v186, v187, v188) = (v144, 0u32, splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v189 = any(&v186);
							if v189 {
								v202 = splat(if ((v187 < v170)) { u32::MAX } else { 0 });
								v203 = and_r(v186, v202);
								v204 = any(&v203);
								if v204 {
									'b22: {
										v207 = i5c995b064733230d(cx, fp.wrapping_add(32256), v203, v150, v159, v162, v187, v166, v168);
										v208 = (v207 != 4294967295u32);
										if v208 {
											v211 = i0bfb9f2dfc4c3e0f(cx, fp.wrapping_add(32256), v203, v150, v159, v162, v187, v166);
											v212 = bsl_r(v203, splat(if v211 { u32::MAX } else { 0 }), splat(if v208 { u32::MAX } else { 0 }));
											v215 = v212;
											break 'b22;
										} else {
											v215 = splat(if v208 { u32::MAX } else { 0 });
											break 'b22;
										}
									}
									v216 = v215;
									v217 = and_r(v203, v216);
									v219 = bsl_r(v217, add_r(v188, splat(1u32 as u32)), v188);
									v220 = bic_r(v203, v143);
									v221 = any(&v220);
									if v221 {
										v223 = v187.wrapping_add(1u32);
										(v186, v187, v188) = (v220, v223, v219);
										continue 'l12;
									} else {
										v191 = v219;
										break 'b17;
									}
								} else {
									v191 = v188;
									break 'b17;
								}
							} else {
								v191 = v188;
								break 'b17;
							}
						}
						'b23: {
							v192 = (((v171 as u64)) as *const u32).read_unaligned();
							v193 = i3da52405010071fc(cx, fp.wrapping_add(32256), v144, v87, v192);
							v195 = (((v193.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v196 = cgt_r(v191, splat(0u32 as u32));
							v197 = v196;
							v198 = and_r(v144, v197);
							v199 = any(&v198);
							if v199 {
								v230 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v195 as u32), v191))), R([vdupq_n_u32(0); 1])))[first(&v198) & 7] as u64);
								v231 = i420471b791297785(cx, fp.wrapping_add(32256), v198, v113, 14u32, v230);
								v233 = bsl_r(v198, splat(if ((!v231)) { u32::MAX } else { 0 }), v196);
								v236 = v233;
								break 'b23;
							} else {
								v236 = v196;
								break 'b23;
							}
						}
						v237 = v236;
						v238 = and_r(v144, v237);
						v239 = orr_r(v143, v238);
						v240 = bic_r(v144, v239);
						v241 = any(&v240);
						if v241 {
							'b30: {
								v243 = (((v171 as u64)) as *const u32).read_unaligned();
								v244 = i3da52405010071fc(cx, fp.wrapping_add(32256), v240, v87, v243);
								v246 = (((v244.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								v247 = (v246 != 0u32);
								if v247 {
									v251 = (((v244.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v252 = (v251 == 0u32);
									v255 = v252;
									break 'b30;
								} else {
									v255 = v247;
									break 'b30;
								}
							}
							'b35: {
								v256 = splat(if v255 { u32::MAX } else { 0 });
								v257 = and_r(v240, v256);
								v258 = any(&v257);
								if v258 {
									'b37: {
										if v258 {
											(v266, v267, v268, v269) = (v257, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
											'l36: loop {
												'b48: {
													v271 = v168.wrapping_mul(8u32).wrapping_add(v267);
													v273 = (((base_on(&v266, (v159.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
													v279 = (((base_on(&v266, (v159.wrapping_add(((v273.wrapping_add(128u32.wrapping_mul(v271)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v282 = splat(if ((!((v279 != 0u32)))) { u32::MAX } else { 0 });
													v283 = and_r(v266, v282);
													v284 = bic_r(v266, v283);
													v285 = bic_r(v284, v239);
													v286 = any(&v285);
													if v286 {
														v295 = bsl_r(v285, splat(if true { u32::MAX } else { 0 }), v268);
														v300 = (((v102.wrapping_add((((5u32.wrapping_add(v267) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v301 = i3da52405010071fc(cx, fp.wrapping_add(32256), v285, v87, v300);
														v303 = (((v301.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
														if ((v303 == 810440018u32)) {
															v313 = (((v301.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
															v315 = bsl_r(v285, add_r(v269, splat(v313 as u32)), v269);
															(v307, v308) = (v295, v315);
															break 'b48;
														} else {
															(v307, v308) = (v295, v269);
															break 'b48;
														}
													} else {
														(v307, v308) = (v268, v269);
														break 'b48;
													}
												}
												v309 = bic_r(v266, v239);
												v310 = any(&v309);
												if v310 {
													v318 = v267.wrapping_add(1u32);
													if v310 {
														if ((v318 < 8u32)) {
															(v266, v267, v268, v269) = (v309, v318, v307, v308);
															continue 'l36;
														} else {
															(v288, v289) = (v308, v307);
															break 'b37;
														}
													} else {
														(v288, v289) = (v308, v307);
														break 'b37;
													}
												} else {
													(v288, v289) = (v308, v307);
													break 'b37;
												}
											}
										} else {
											(v288, v289) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
											break 'b37;
										}
									}
									v290 = bic_r(v257, v239);
									v291 = any(&v290);
									if v291 {
										(v328, v329, v330) = (v290, 0u32, v288);
										'l49: loop {
											'b63: {
												v331 = any(&v328);
												if v331 {
													v339 = (((v159.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v341 = splat(if ((v329 < v339)) { u32::MAX } else { 0 });
													v342 = and_r(v328, v341);
													v343 = any(&v342);
													if v343 {
														'b78: {
															v346 = 8u32.wrapping_mul(v329);
															v352 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v346.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v353 = (v352 != 4294967295u32);
															if v353 {
																v358 = bsl_r(v342, splat(if ((v352.checked_div(8u32).unwrap_or(0) == v168)) { u32::MAX } else { 0 }), splat(if v353 { u32::MAX } else { 0 }));
																v361 = v358;
																break 'b78;
															} else {
																v361 = splat(if v353 { u32::MAX } else { 0 });
																break 'b78;
															}
														}
														'b99: {
															v362 = v361;
															v363 = and_r(v342, v362);
															v364 = any(&v363);
															if v364 {
																v367 = (((v159.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v373 = (((v159.wrapping_add(((v367.wrapping_add(128u32.wrapping_mul(v352)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v375 = bsl_r(v363, splat(if ((v373 != 0u32)) { u32::MAX } else { 0 }), v361);
																v378 = v375;
																break 'b99;
															} else {
																v378 = v361;
																break 'b99;
															}
														}
														'b125: {
															v379 = v378;
															v380 = and_r(v342, v379);
															v381 = any(&v380);
															if v381 {
																'b138: {
																	v388 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v346.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v389 = (fp as u64).wrapping_add(32256);
																	core::ptr::copy((v87 as u64) as *const u8, (v389 as u64) as *mut u8, 176);
																	v392 = splat(if ((v388 == 4294967295u32)) { u32::MAX } else { 0 });
																	v393 = bic_r(v380, v392);
																	v394 = any(&v393);
																	if v394 {
																		v401 = (fp as u64).wrapping_add(38144);
																		v402 = (fp as u64).wrapping_add(50176);
																		i3d0d3ca31d59cedb(cx, fp.wrapping_add(41472), v393, v389, v388, v401.wrapping_sub(v402));
																		v406 = (((v401.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																		v407 = bsl_r(v393, splat(v406 as u32), splat(0u32 as u32));
																		v410 = v407;
																		break 'b138;
																	} else {
																		v410 = splat(0u32 as u32);
																		break 'b138;
																	}
																}
																v412 = bsl_r(v380, add_r(v330, v410), v330);
																v397 = v412;
																break 'b125;
															} else {
																v397 = v330;
																break 'b125;
															}
														}
														v398 = bic_r(v342, v239);
														v399 = any(&v398);
														if v399 {
															v414 = v329.wrapping_add(1u32);
															(v328, v329, v330) = (v398, v414, v397);
															continue 'l49;
														} else {
															v333 = v397;
															break 'b63;
														}
													} else {
														v333 = v330;
														break 'b63;
													}
												} else {
													v333 = v330;
													break 'b63;
												}
											}
											v334 = v289;
											v335 = and_r(v290, v334);
											v336 = any(&v335);
											if v336 {
												(v419, v420) = (v335, splat(16u32 as u32));
												'l79: loop {
													'b102: {
														v421 = any(&v419);
														if v421 {
															v436 = clt_r(v420, mul_r(splat(2u32 as u32), v333));
															v437 = and_r(v419, v436);
															v438 = any(&v437);
															if v438 {
																v442 = bsl_r(v437, mul_r(v420, splat(2u32 as u32)), v420);
																v443 = bic_r(v437, v239);
																(v419, v420) = (v443, v442);
																continue 'l79;
															} else {
																break 'b102;
															}
														} else {
															break 'b102;
														}
													}
													v423 = bic_r(v335, v239);
													v425 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v420));
													v426 = add_r(v425, splat(4u32 as u32));
													v427 = add_r(v426, splat(160u32 as u32));
													v429 = (((base_on(&v423, (v150.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													v431 = (((base_on(&v423, (v150.wrapping_add(528u64) as u64)) as u64)) as *const u32).read_unaligned();
													v432 = v429.wrapping_add(v431);
													(v446, v447, v448, v449) = (v423, 0u32, splat(0u32 as u32), v427);
													'l113: loop {
														'b143: {
															v450 = any(&v446);
															if v450 {
																v457 = splat(if ((v447 < v432)) { u32::MAX } else { 0 });
																v458 = and_r(v446, v457);
																v459 = any(&v458);
																if v459 {
																	v462 = i6fd46db680ba43a1(cx, fp.wrapping_add(32256), v458, v150, v447);
																	v464 = (((v150.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v469 = (((v150.wrapping_add(((v464.wrapping_add(4u32.wrapping_mul(v462)) as u64))) as u64)) as *const u32).read_unaligned();
																	v473 = (((v150.wrapping_add(((v469.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(v476, v477, v478, v479) = (v458, 1u32, v448, v449);
																	'l150: loop {
																		'b169: {
																			v480 = any(&v476);
																			if v480 {
																				v488 = splat(if ((v477 < v473)) { u32::MAX } else { 0 });
																				v489 = and_r(v476, v488);
																				v490 = any(&v489);
																				if v490 {
																					'b189: {
																						v493 = ia538e8ccf4ae0d83(cx, fp.wrapping_add(32256), v489, v150, v159, v168, v447, v477);
																						if ((v493 == 0u32)) {
																							(v503, v504) = (v478, v479);
																							break 'b189;
																						} else {
																							v498 = ic93b2b0a69b868da(cx, fp.wrapping_add(32256), v489, v150, v159, v168, v447, v477, v493);
																							if ((!v498)) {
																								(v503, v504) = (v478, v479);
																								break 'b189;
																							} else {
																								if v490 {
																									'b218: {
																										v514 = (((v102.wrapping_add((((5u32.wrapping_add(((v493.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v515 = i3da52405010071fc(cx, fp.wrapping_add(32256), v489, v87, v514);
																										v517 = (((v515.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										if ((v517 == 810440018u32)) {
																											v522 = (((v515.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v525 = v522;
																											break 'b218;
																										} else {
																											v525 = 0u32;
																											break 'b218;
																										}
																									}
																									(v527, v528) = (v489, splat(16u32 as u32));
																									'l222: loop {
																										'b236: {
																											v529 = any(&v527);
																											if v529 {
																												v541 = clt_r(v528, splat(2u32.wrapping_mul(v525) as u32));
																												v542 = and_r(v527, v541);
																												v543 = any(&v542);
																												if v543 {
																													v547 = bsl_r(v542, mul_r(v528, splat(2u32 as u32)), v528);
																													v548 = bic_r(v542, v239);
																													(v527, v528) = (v548, v547);
																													continue 'l222;
																												} else {
																													break 'b236;
																												}
																											} else {
																												break 'b236;
																											}
																										}
																										v531 = bic_r(v489, v239);
																										v533 = bsl_r(v531, add_r(v478, splat(1u32 as u32)), v478);
																										v537 = bsl_r(v531, add_r(v479, mul_r(splat(4u32 as u32), add_r(v528, splat(v525 as u32)))), v479);
																										(v503, v504) = (v533, v537);
																										break 'b189;
																									}
																								} else {
																									(v503, v504) = (v478, v479);
																									break 'b189;
																								}
																							}
																						}
																					}
																					v505 = bic_r(v489, v239);
																					v506 = any(&v505);
																					if v506 {
																						v551 = v477.wrapping_add(1u32);
																						(v476, v477, v478, v479) = (v505, v551, v503, v504);
																						continue 'l150;
																					} else {
																						(v482, v483) = (v503, v504);
																						break 'b169;
																					}
																				} else {
																					(v482, v483) = (v478, v479);
																					break 'b169;
																				}
																			} else {
																				(v482, v483) = (v478, v479);
																				break 'b169;
																			}
																		}
																		v484 = bic_r(v458, v239);
																		v485 = any(&v484);
																		if v485 {
																			v554 = v447.wrapping_add(1u32);
																			(v446, v447, v448, v449) = (v484, v554, v482, v483);
																			continue 'l113;
																		} else {
																			(v452, v453) = (v482, v483);
																			break 'b143;
																		}
																	}
																} else {
																	(v452, v453) = (v448, v449);
																	break 'b143;
																}
															} else {
																(v452, v453) = (v448, v449);
																break 'b143;
															}
														}
														v454 = any(&v423);
														if v454 {
															'b170: {
																v558 = cgt_r(v452, splat(8u32 as u32));
																v559 = and_r(v423, v558);
																v560 = any(&v559);
																if v560 {
																	{ let mut b = bits(&v559); if b != 0 { let a = [(v244.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
																	(((v114 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v567 = orr_r(v239, v559);
																	v570 = v567;
																	break 'b170;
																} else {
																	v570 = v239;
																	break 'b170;
																}
															}
															v571 = bic_r(v423, v570);
															v572 = any(&v571);
															if v572 {
																v575 = (l64(cat_w(v453, R([vdupq_n_u32(0); 1])))[first(&v571) & 7] as u64);
																v576 = i420471b791297785(cx, fp.wrapping_add(32256), v571, v113, 15u32, v575);
																if ((!v576)) {
																	v580 = orr_r(v570, v571);
																	v262 = v580;
																	break 'b35;
																} else {
																	if v572 {
																		v583 = (((v174 as u64)) as *const u32).read_unaligned();
																		v584 = i3da52405010071fc(cx, fp.wrapping_add(32256), v571, v87, v583);
																		(v587, v588) = (v571, 0u32);
																		'l215: loop {
																			'b225: {
																				v589 = any(&v587);
																				if v589 {
																					v598 = clt_r(splat(v588 as u32), v420);
																					v599 = and_r(v587, v598);
																					v600 = any(&v599);
																					if v600 {
																						(((v584.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v588)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																						v608 = bic_r(v599, v570);
																						v609 = any(&v608);
																						if v609 {
																							v612 = v588.wrapping_add(1u32);
																							(v587, v588) = (v608, v612);
																							continue 'l215;
																						} else {
																							break 'b225;
																						}
																					} else {
																						break 'b225;
																					}
																				} else {
																					break 'b225;
																				}
																			}
																			(((v584.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v420)[last(&v571)] as u32));
																			stg_u32_o((0u64.wrapping_add((v584 as u64))) as *mut u8, v425, 1, v571, v452);
																			(v615, v616, v617, v618) = (v571, 0u32, splat(0u32 as u32), v427);
																			'l232: loop {
																				'b243: {
																					v619 = any(&v615);
																					if v619 {
																						v623 = splat(if ((v616 < v432)) { u32::MAX } else { 0 });
																						v624 = and_r(v615, v623);
																						v625 = any(&v624);
																						if v625 {
																							v628 = i6fd46db680ba43a1(cx, fp.wrapping_add(32256), v624, v150, v616);
																							v630 = (((v150.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																							v635 = (((v150.wrapping_add(((v630.wrapping_add(4u32.wrapping_mul(v628)) as u64))) as u64)) as *const u32).read_unaligned();
																							v639 = (((v150.wrapping_add(((v635.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																							(v642, v643, v644, v645) = (v624, 1u32, v617, v618);
																							'l244: loop {
																								'b251: {
																									v646 = any(&v642);
																									if v646 {
																										v654 = splat(if ((v643 < v639)) { u32::MAX } else { 0 });
																										v655 = and_r(v642, v654);
																										v656 = any(&v655);
																										if v656 {
																											'b256: {
																												v659 = ia538e8ccf4ae0d83(cx, fp.wrapping_add(32256), v655, v150, v159, v168, v616, v643);
																												if ((v659 == 0u32)) {
																													(v669, v670) = (v644, v645);
																													break 'b256;
																												} else {
																													v664 = ic93b2b0a69b868da(cx, fp.wrapping_add(32256), v655, v150, v159, v168, v616, v643, v659);
																													if ((!v664)) {
																														(v669, v670) = (v644, v645);
																														break 'b256;
																													} else {
																														if v656 {
																															'b265: {
																																v674 = v659.wrapping_sub(1u32);
																																v675 = (v674 & 255u32);
																																v677 = add_r(v426, mul_r(splat(20u32 as u32), v644));
																																v682 = (((v102.wrapping_add((((5u32.wrapping_add(v675) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																																v683 = i3da52405010071fc(cx, fp.wrapping_add(32256), v655, v87, v682);
																																v685 = (((v683.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																																if ((v685 == 810440018u32)) {
																																	v690 = (((v683.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																	v693 = v690;
																																	break 'b265;
																																} else {
																																	v693 = 0u32;
																																	break 'b265;
																																}
																															}
																															(v695, v696) = (v655, splat(16u32 as u32));
																															'l266: loop {
																																'b271: {
																																	v697 = any(&v695);
																																	if v697 {
																																		v726 = clt_r(v696, splat(2u32.wrapping_mul(v693) as u32));
																																		v727 = and_r(v695, v726);
																																		v728 = any(&v727);
																																		if v728 {
																																			v732 = bsl_r(v727, mul_r(v696, splat(2u32 as u32)), v696);
																																			v733 = bic_r(v727, v570);
																																			(v695, v696) = (v733, v732);
																																			continue 'l266;
																																		} else {
																																			break 'b271;
																																		}
																																	} else {
																																		break 'b271;
																																	}
																																}
																																v699 = bic_r(v655, v570);
																																v700 = add_r(v677, splat(0u32 as u32));
																																{ let i = words1(v700); stj_u32(v699, splat(v675 as u32), |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v704 = add_r(v677, splat(4u32 as u32));
																																v706 = add64(splat64(v584 as u64), cat_w(v704, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v704); stj_u32(v699, splat(v674.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v709 = add_r(v677, splat(8u32 as u32));
																																{ let i = words1(v709); stj_u32(v699, v696, |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v713 = add_r(v677, splat(12u32 as u32));
																																{ let i = words1(v713); stj_u32(v699, v645, |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v717 = add_r(v677, splat(16u32 as u32));
																																v719 = add64(splat64(v584 as u64), cat_w(v717, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v717); stj_u32(v699, add_r(v645, mul_r(splat(4u32 as u32), v696)), |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																(v736, v737) = (v699, 0u32);
																																'l272: loop {
																																	'b277: {
																																		v738 = any(&v736);
																																		if v738 {
																																			v748 = clt_r(splat(v737 as u32), v696);
																																			v749 = and_r(v736, v748);
																																			v750 = any(&v749);
																																			if v750 {
																																				v753 = 4u32.wrapping_mul(v737);
																																				v754 = add_r(v645, splat(v753 as u32));
																																				{ let i = words1(v754); stj_u32(v749, splat(0u32 as u32), |j| ((0u64.wrapping_add((v584 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																				v758 = bic_r(v749, v570);
																																				v759 = any(&v758);
																																				if v759 {
																																					v762 = v737.wrapping_add(1u32);
																																					(v736, v737) = (v758, v762);
																																					continue 'l272;
																																				} else {
																																					break 'b277;
																																				}
																																			} else {
																																				break 'b277;
																																			}
																																		} else {
																																			break 'b277;
																																		}
																																	}
																																	v743 = bsl_r(v699, add_r(v645, mul_r(splat(4u32 as u32), add_r(v696, splat(v693 as u32)))), v645);
																																	v745 = bsl_r(v699, add_r(v644, splat(1u32 as u32)), v644);
																																	(v669, v670) = (v745, v743);
																																	break 'b256;
																																}
																															}
																														} else {
																															(v669, v670) = (v644, v645);
																															break 'b256;
																														}
																													}
																												}
																											}
																											v671 = bic_r(v655, v570);
																											v672 = any(&v671);
																											if v672 {
																												v765 = v643.wrapping_add(1u32);
																												(v642, v643, v644, v645) = (v671, v765, v669, v670);
																												continue 'l244;
																											} else {
																												(v648, v649) = (v669, v670);
																												break 'b251;
																											}
																										} else {
																											(v648, v649) = (v644, v645);
																											break 'b251;
																										}
																									} else {
																										(v648, v649) = (v644, v645);
																										break 'b251;
																									}
																								}
																								v650 = bic_r(v624, v570);
																								v651 = any(&v650);
																								if v651 {
																									v768 = v616.wrapping_add(1u32);
																									(v615, v616, v617, v618) = (v650, v768, v648, v649);
																									continue 'l232;
																								} else {
																									break 'b243;
																								}
																							}
																						} else {
																							break 'b243;
																						}
																					} else {
																						break 'b243;
																					}
																				}
																				if v572 {
																					(((v244.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v420)[last(&v571)] as u32));
																					v262 = v570;
																					break 'b35;
																				} else {
																					v262 = v570;
																					break 'b35;
																				}
																			}
																		}
																	} else {
																		v262 = v570;
																		break 'b35;
																	}
																}
															} else {
																v262 = v570;
																break 'b35;
															}
														} else {
															v262 = v239;
															break 'b35;
														}
													}
												}
											} else {
												v262 = v239;
												break 'b35;
											}
										}
									} else {
										v262 = v239;
										break 'b35;
									}
								} else {
									v262 = v239;
									break 'b35;
								}
							}
							v263 = bic_r(v240, v262);
							v264 = any(&v263);
							if v264 {
								'b51: {
									if v264 {
										(v777, v778) = (0u32, splat64(0u64 as u64));
										'l50: loop {
											(v784, v785, v786) = (v263, 0u32, splat(0u32 as u32));
											'l56: loop {
												'b75: {
													v787 = any(&v784);
													if v787 {
														v798 = splat(if ((v785 < v170)) { u32::MAX } else { 0 });
														v799 = and_r(v784, v798);
														v800 = any(&v799);
														if v800 {
															'b91: {
																v803 = i8942603299f2273e(cx, fp.wrapping_add(32256), v799, v87, v150, v153, v156, v159, v180, v162, v165, v785, v166, v168);
																v804 = (v803 != 4294967295u32);
																if v804 {
																	v807 = i4340669c4a25ad1d(cx, fp.wrapping_add(34304), v799, v150, v159, v162, v785, v166);
																	v814 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v807).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v817 = bsl_r(v799, splat(if ((v814.checked_rem(8u32).unwrap_or(0) == v777)) { u32::MAX } else { 0 }), splat(if v804 { u32::MAX } else { 0 }));
																	v820 = v817;
																	break 'b91;
																} else {
																	v820 = splat(if v804 { u32::MAX } else { 0 });
																	break 'b91;
																}
															}
															'b114: {
																v821 = v820;
																v822 = and_r(v799, v821);
																v823 = any(&v822);
																if v823 {
																	v825 = i5a8a9ef419bcf103(cx, fp.wrapping_add(32256), v822, v165, v803);
																	v827 = bsl_r(v822, add_r(v786, splat(v825 as u32)), v786);
																	v830 = v827;
																	break 'b114;
																} else {
																	v830 = v786;
																	break 'b114;
																}
															}
															v831 = bic_r(v799, v262);
															v832 = any(&v831);
															if v832 {
																v834 = v785.wrapping_add(1u32);
																(v784, v785, v786) = (v831, v834, v830);
																continue 'l56;
															} else {
																v789 = v830;
																break 'b75;
															}
														} else {
															v789 = v786;
															break 'b75;
														}
													} else {
														v789 = v786;
														break 'b75;
													}
												}
												'b94: {
													v791 = ceq_r(v789, splat(0u32 as u32));
													v792 = and_r(v263, v791);
													v793 = bic_r(v263, v792);
													v794 = bic_r(v793, v262);
													v795 = any(&v794);
													if v795 {
														'b105: {
															v841 = (((v102.wrapping_add((((5u32.wrapping_add(v777) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v842 = i3da52405010071fc(cx, fp.wrapping_add(32256), v794, v87, v841);
															v843 = (words1(v789)[first(&v794) & 7] as u32);
															v844 = ic994982f6fc7e67b(cx, fp.wrapping_add(32256), v794, v842, v843);
															if ((v844 == 4294967295u32)) {
																(v852, v853, v854, v855) = (v794, 0u32, splat(268435455u32 as u32), v778);
																break 'b105;
															} else {
																(v852, v853, v854, v855) = (v794, 0u32, splat(v844 as u32), v778);
																break 'b105;
															}
														}
														'l105: loop {
															v856 = any(&v852);
															if v856 {
																v859 = splat(if ((v853 < v170)) { u32::MAX } else { 0 });
																v860 = and_r(v852, v859);
																v861 = any(&v860);
																if v861 {
																	'b153: {
																		v864 = i8942603299f2273e(cx, fp.wrapping_add(32256), v860, v87, v150, v153, v156, v159, v180, v162, v165, v853, v166, v168);
																		v865 = (v864 == 4294967295u32);
																		if v865 {
																			v881 = splat(if v865 { u32::MAX } else { 0 });
																			break 'b153;
																		} else {
																			v869 = i4340669c4a25ad1d(cx, fp.wrapping_add(34304), v860, v150, v159, v162, v853, v166);
																			v876 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v869).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																			v879 = bsl_r(v860, splat(if ((v876.checked_rem(8u32).unwrap_or(0) != v777)) { u32::MAX } else { 0 }), splat(if v865 { u32::MAX } else { 0 }));
																			v881 = v879;
																			break 'b153;
																		}
																	}
																	'b171: {
																		v882 = v881;
																		v883 = bic_r(v860, v882);
																		v884 = any(&v883);
																		if v884 {
																			v886 = i5a8a9ef419bcf103(cx, fp.wrapping_add(32256), v883, v165, v864);
																			v888 = bsl_r(v883, splat(if ((v886 == 0u32)) { u32::MAX } else { 0 }), v881);
																			v891 = v888;
																			break 'b171;
																		} else {
																			v891 = v881;
																			break 'b171;
																		}
																	}
																	'b196: {
																		v892 = v891;
																		v893 = and_r(v860, v892);
																		v894 = bic_r(v860, v893);
																		v895 = bic_r(v894, v262);
																		v896 = any(&v895);
																		if v896 {
																			(((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v864).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v854)[last(&v895)] as u32));
																			v906 = cne_r(v854, splat(268435455u32 as u32));
																			v907 = and_r(v895, v906);
																			v908 = any(&v907);
																			if v908 {
																				v916 = i5a8a9ef419bcf103(cx, fp.wrapping_add(32256), v907, v165, v864);
																				v918 = bsl_r(v907, add_r(v854, splat(v916 as u32)), v854);
																				v919 = i5a8a9ef419bcf103(cx, fp.wrapping_add(32256), v907, v165, v864);
																				v922 = bsl_w(v907, add64(v855, splat64(((v919 as u64)) as u64)), v855);
																				(v911, v912) = (v918, v922);
																				break 'b196;
																			} else {
																				(v911, v912) = (v854, v855);
																				break 'b196;
																			}
																		} else {
																			(v911, v912) = (v854, v855);
																			break 'b196;
																		}
																	}
																	v913 = bic_r(v860, v262);
																	v914 = any(&v913);
																	if v914 {
																		v925 = v853.wrapping_add(1u32);
																		(v852, v853, v854, v855) = (v913, v925, v911, v912);
																		continue 'l105;
																	} else {
																		v848 = v912;
																		break 'b94;
																	}
																} else {
																	v848 = v855;
																	break 'b94;
																}
															} else {
																v848 = v855;
																break 'b94;
															}
														}
													} else {
														v848 = v778;
														break 'b94;
													}
												}
												if v264 {
													v928 = v777.wrapping_add(1u32);
													if v264 {
														if ((v928 < 8u32)) {
															(v777, v778) = (v928, v848);
															continue 'l50;
														} else {
															v780 = v848;
															break 'b51;
														}
													} else {
														v780 = v848;
														break 'b51;
													}
												} else {
													v780 = v848;
													break 'b51;
												}
											}
										}
									} else {
										v780 = splat64(0u64 as u64);
										break 'b51;
									}
								}
								if v264 {
									(v938, v939, v940) = (v263, 0u32, splat(v195 as u32));
									'l66: loop {
										'b86: {
											v941 = any(&v938);
											if v941 {
												v946 = splat(if ((v939 < v170)) { u32::MAX } else { 0 });
												v947 = and_r(v938, v946);
												v948 = any(&v947);
												if v948 {
													'b108: {
														v951 = i5c995b064733230d(cx, fp.wrapping_add(32256), v947, v150, v159, v162, v939, v166, v168);
														v952 = (v951 == 4294967295u32);
														if v952 {
															v960 = splat(if v952 { u32::MAX } else { 0 });
															break 'b108;
														} else {
															v956 = i0bfb9f2dfc4c3e0f(cx, fp.wrapping_add(32256), v947, v150, v159, v162, v939, v166);
															v958 = bsl_r(v947, splat(if ((!v956)) { u32::MAX } else { 0 }), splat(if v952 { u32::MAX } else { 0 }));
															v960 = v958;
															break 'b108;
														}
													}
													'b134: {
														v961 = v960;
														v962 = and_r(v947, v961);
														v963 = bic_r(v947, v962);
														v964 = bic_r(v963, v262);
														v965 = any(&v964);
														if v965 {
															v968 = (((v162.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v974 = v162.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v968.wrapping_mul(v939).wrapping_add(3u32))) as u64)));
															(((v974 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v940))[last(&v964)] as u32));
															v978 = bsl_r(v964, add_r(v940, splat(1u32 as u32)), v940);
															v981 = v978;
															break 'b134;
														} else {
															v981 = v940;
															break 'b134;
														}
													}
													v982 = bic_r(v947, v262);
													v983 = any(&v982);
													if v983 {
														v985 = v939.wrapping_add(1u32);
														(v938, v939, v940) = (v982, v985, v981);
														continue 'l66;
													} else {
														v943 = v981;
														break 'b86;
													}
												} else {
													v943 = v940;
													break 'b86;
												}
											} else {
												v943 = v940;
												break 'b86;
											}
										}
										if v264 {
											'b122: {
												(((v244.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v943)[last(&v263)] as u32));
												if v264 {
													(v992, v993) = (0u32, v780);
													'l121: loop {
														(v999, v1000, v1001) = (v263, 0u32, splat(0u32 as u32));
														'l135: loop {
															'b156: {
																v1002 = any(&v999);
																if v1002 {
																	v1013 = splat(if ((v1000 < v170)) { u32::MAX } else { 0 });
																	v1014 = and_r(v999, v1013);
																	v1015 = any(&v1014);
																	if v1015 {
																		'b172: {
																			v1018 = i5c995b064733230d(cx, fp.wrapping_add(32256), v1014, v150, v159, v162, v1000, v166, v168);
																			v1019 = (v1018 == v992);
																			if v1019 {
																				v1022 = i0bfb9f2dfc4c3e0f(cx, fp.wrapping_add(32256), v1014, v150, v159, v162, v1000, v166);
																				v1024 = bsl_r(v1014, splat(if ((!v1022)) { u32::MAX } else { 0 }), splat(if v1019 { u32::MAX } else { 0 }));
																				v1027 = v1024;
																				break 'b172;
																			} else {
																				v1027 = splat(if v1019 { u32::MAX } else { 0 });
																				break 'b172;
																			}
																		}
																		v1028 = v1027;
																		v1029 = and_r(v1014, v1028);
																		v1031 = bsl_r(v1029, add_r(v1001, splat(1u32 as u32)), v1001);
																		v1032 = bic_r(v1014, v262);
																		v1033 = any(&v1032);
																		if v1033 {
																			v1035 = v1000.wrapping_add(1u32);
																			(v999, v1000, v1001) = (v1032, v1035, v1031);
																			continue 'l135;
																		} else {
																			v1004 = v1031;
																			break 'b156;
																		}
																	} else {
																		v1004 = v1001;
																		break 'b156;
																	}
																} else {
																	v1004 = v1001;
																	break 'b156;
																}
															}
															'b175: {
																v1006 = ceq_r(v1004, splat(0u32 as u32));
																v1007 = and_r(v263, v1006);
																v1008 = bic_r(v263, v1007);
																v1009 = bic_r(v1008, v262);
																v1010 = any(&v1009);
																if v1010 {
																	'b186: {
																		v1042 = (((v102.wrapping_add((((5u32.wrapping_add(v992) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		v1043 = i3da52405010071fc(cx, fp.wrapping_add(32256), v1009, v87, v1042);
																		v1044 = (words1(v1004)[first(&v1009) & 7] as u32);
																		v1045 = ic994982f6fc7e67b(cx, fp.wrapping_add(32256), v1009, v1043, v1044);
																		if ((v1045 == 4294967295u32)) {
																			(v1053, v1054, v1055, v1056) = (v1009, 0u32, splat(268435455u32 as u32), v993);
																			break 'b186;
																		} else {
																			(v1053, v1054, v1055, v1056) = (v1009, 0u32, splat(v1045 as u32), v993);
																			break 'b186;
																		}
																	}
																	'l186: loop {
																		v1057 = any(&v1053);
																		if v1057 {
																			v1060 = splat(if ((v1054 < v170)) { u32::MAX } else { 0 });
																			v1061 = and_r(v1053, v1060);
																			v1062 = any(&v1061);
																			if v1062 {
																				'b221: {
																					v1065 = i5c995b064733230d(cx, fp.wrapping_add(32256), v1061, v150, v159, v162, v1054, v166, v168);
																					v1066 = (v1065 != v992);
																					if v1066 {
																						v1073 = splat(if v1066 { u32::MAX } else { 0 });
																						break 'b221;
																					} else {
																						v1070 = i0bfb9f2dfc4c3e0f(cx, fp.wrapping_add(32256), v1061, v150, v159, v162, v1054, v166);
																						v1071 = bsl_r(v1061, splat(if v1070 { u32::MAX } else { 0 }), splat(if v1066 { u32::MAX } else { 0 }));
																						v1073 = v1071;
																						break 'b221;
																					}
																				}
																				'b233: {
																					v1074 = v1073;
																					v1075 = and_r(v1061, v1074);
																					v1076 = bic_r(v1061, v1075);
																					v1077 = bic_r(v1076, v262);
																					v1078 = any(&v1077);
																					if v1078 {
																						v1081 = (((v162.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																						v1087 = v162.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1081.wrapping_mul(v1054).wrapping_add(3u32))) as u64)));
																						(((v1087 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v1055))[last(&v1077)] as u32));
																						v1091 = cne_r(v1055, splat(268435455u32 as u32));
																						v1092 = and_r(v1077, v1091);
																						v1094 = bsl_r(v1092, add_r(v1055, splat(1u32 as u32)), v1055);
																						v1096 = bsl_w(v1092, add64(v1056, splat64(1u64 as u64)), v1056);
																						(v1099, v1100) = (v1094, v1096);
																						break 'b233;
																					} else {
																						(v1099, v1100) = (v1055, v1056);
																						break 'b233;
																					}
																				}
																				v1101 = bic_r(v1061, v262);
																				v1102 = any(&v1101);
																				if v1102 {
																					v1104 = v1054.wrapping_add(1u32);
																					(v1053, v1054, v1055, v1056) = (v1101, v1104, v1099, v1100);
																					continue 'l186;
																				} else {
																					v1049 = v1100;
																					break 'b175;
																				}
																			} else {
																				v1049 = v1056;
																				break 'b175;
																			}
																		} else {
																			v1049 = v1056;
																			break 'b175;
																		}
																	}
																} else {
																	v1049 = v993;
																	break 'b175;
																}
															}
															if v264 {
																v1107 = v992.wrapping_add(1u32);
																if v264 {
																	if ((v1107 < 8u32)) {
																		(v992, v993) = (v1107, v1049);
																		continue 'l121;
																	} else {
																		v995 = v1049;
																		break 'b122;
																	}
																} else {
																	v995 = v1049;
																	break 'b122;
																}
															} else {
																v995 = v1049;
																break 'b122;
															}
														}
													}
												} else {
													v995 = v780;
													break 'b122;
												}
											}
											if v264 {
												v1115 = v244.wrapping_add(344u64);
												v1116 = (((v1115 as u64)) as *const u64).read_unaligned();
												(((v1115 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1116 as u64), v995))[last(&v263)] as u64));
												return ;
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `change_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if66b76aff4d11e87(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i91765f2966cf80d9(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6753f5de551142e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: i64;
	let mut v36: i64;
	let mut v38: u64;
	let mut v39: i64;
	let mut v44: i64;
	let mut v47: i64;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i5d4f6c3549a7980e(cx, fp.wrapping_add(3584), v2, v18, a1.wrapping_sub(v20), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i0ab8d8ba84b44132(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = (v38 as i64);
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i041b8de5167ba023(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i8a72fd3bafc1ddf1(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `probe_of_words`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if677dec327380219(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>, a5: u64) {
	let mut v0: R<1>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v42: R<2>;
	let mut v62: u32;
	'b3: {
		v0 = k;
		v11 = fla((fp as u64).wrapping_add(6656), 368);
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = (fp as u64).wrapping_add(6656);
			v19 = (fp as u64).wrapping_add(60416);
			ia388d1c4fd47638b(cx, fp.wrapping_add(42496), v0, a0, a1, v18.wrapping_sub(v19));
			break 'b3;
		} else {
			v23 = (fp as u64).wrapping_add(6656);
			v24 = (fp as u64).wrapping_add(60416);
			ia4566d0e3873dd41(cx, fp.wrapping_add(42496), v0, v12, a1, v23.wrapping_sub(v24));
			break 'b3;
		}
	}
	v29 = ld_u64(((fp as u64).wrapping_add(6656).wrapping_add(280u64)) as *const u8, iota(0), 368);
	v30 = fla((fp as u64).wrapping_add(6960), 368);
	stj_u32(v0, a4, |j| (((fp as u64).wrapping_add(6960)).wrapping_add(j as u64 * 368)) as *mut u8);
	v32 = fla((fp as u64).wrapping_add(6832), 368);
	stj_u64(v0, a2, |j| (((fp as u64).wrapping_add(6832)).wrapping_add(j as u64 * 368)) as *mut u8);
	v34 = fla((fp as u64).wrapping_add(6956), 368);
	stj_u32(v0, a3, |j| (((fp as u64).wrapping_add(6956)).wrapping_add(j as u64 * 368)) as *mut u8);
	(v37, v38, v39) = (v0, 0u32, v29);
	'l4: loop {
		'b9: {
			v40 = any(&v37);
			if v40 {
				v47 = clt_r(splat(v38 as u32), a4);
				v48 = and_r(v37, v47);
				v49 = any(&v48);
				if v49 {
					v52 = fla((fp as u64).wrapping_add(6936), 368);
					v53 = (v38 as u64);
					v57 = orr_r(v39, splat64(v53.wrapping_shl(((4u32.wrapping_mul(v38) as u64)) as u32) as u64));
					stj_u64(v48, v57, |j| (((fp as u64).wrapping_add(6936)).wrapping_add(j as u64 * 368)) as *mut u8);
					v59 = bsl_w(v48, v57, v39);
					if v49 {
						v62 = v38.wrapping_add(1u32);
						(v37, v38, v39) = (v48, v62, v59);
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
		v42 = fla((fp as u64).wrapping_add(30720), 368);
		cpyb((fp as u64).wrapping_add(30720).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(6656), &v0, 368);
		return ;
	}
}

