//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_shape`, called.
pub(super) unsafe extern "C" fn i5589fa22468f94d2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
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
	v36 = lda_u32(add64(a0, splat64(276u64 as u64)), v3);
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
						v56 = add64(a0, splat64(264u64 as u64));
						v57 = lda_u64(v56, v52);
						v58 = add64(a0, splat64(272u64 as u64));
						v59 = lda_u32(v58, v52);
						v62 = add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(1u32 as u32))));
						v63 = lda_u64(v56, v52);
						v64 = lda_u32(v58, v52);
						v69 = lda_u32(add64(v63, cat_w(add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), v64)), R([vdupq_n_u32(0); 2]))), v52);
						v71 = add_r(v62, mul_r(splat(36u32 as u32), v69));
						v72 = sub_r(v39, splat(1u32 as u32));
						v73 = mul_r(splat(2u32 as u32), v72);
						v79 = lda_u32(add64(v57, cat_w(add_r(v71, mul_r(splat(4u32 as u32), add_r(v73, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v52);
						v81 = lda_u32(add64(a0, splat64(280u64 as u64)), v52);
						v83 = cne_r(v79, v81);
						v84 = and_r(v52, v83);
						v85 = orr_r(v40, v84);
						v86 = bic_r(v52, v85);
						v87 = any(&v86);
						if v87 {
							v90 = lda_u64(v56, v86);
							v91 = lda_u32(v58, v86);
							v94 = add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), add_r(v91, splat(1u32 as u32))));
							v95 = lda_u64(v56, v86);
							v96 = lda_u32(v58, v86);
							v101 = lda_u32(add64(v95, cat_w(add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), v96)), R([vdupq_n_u32(0); 2]))), v86);
							v103 = add_r(v94, mul_r(splat(36u32 as u32), v101));
							v109 = lda_u32(add64(v90, cat_w(add_r(v103, mul_r(splat(4u32 as u32), add_r(v73, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v86);
							v110 = i94d111aa3e8f436b(cx, fp.wrapping_add(4096), v86[0], v86[1], a0[0], a0[1], a0[2], a0[3], v109[0], v109[1]);
							v111 = v110;
							v112 = and_r(v86, v111);
							v113 = bic_r(v86, v112);
							v114 = any(&v113);
							if v114 {
								v122 = iad1b04ef3790dc38(cx, fp.wrapping_add(5120), v113[0], v113[1], a0[0], a0[1], a0[2], a0[3], v109[0], v109[1]);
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
				v133 = i643122b6a29879cf(cx, fp.wrapping_add(4096), v47[0], v47[1], a0[0], a0[1], a0[2], a0[3], v44[0], v44[1], 26u32);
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
				v152 = ifbab7100768c79f2(cx, fp.wrapping_add(4096), v148[0], v148[1], a0[0], a0[1], a0[2], a0[3], v137[0], v137[1], v371, a3[0], a3[1], a3[2], a3[3]);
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
					v168 = i012ca67eef702d1b(cx, fp.wrapping_add(5120), v158[0], v158[1], v165[0], v165[1], v165[2], v165[3], v166[0], v166[1], v166[2], v166[3], v167[0], v167[1], v167[2], v167[3], a2[0], a2[1]);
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
										v194 = i8476cb3b342f4ebd(cx, fp.wrapping_add(4096), v190[0], v190[1], a0[0], a0[1], a0[2], a0[3], v172[0], v172[1]);
										v195 = ceq_r(v194, R([vdupq_n_u32(0); 2]));
										v196 = v195;
										v197 = bic_r(v190, v196);
										v198 = any(&v197);
										if v198 {
											v201 = iad1b04ef3790dc38(cx, fp.wrapping_add(5120), v197[0], v197[1], a0[0], a0[1], a0[2], a0[3], v172[0], v172[1]);
											v206 = bsl_r(v197, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v201, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v195);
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
												v216 = iad1b04ef3790dc38(cx, fp.wrapping_add(5120), v213[0], v213[1], a0[0], a0[1], a0[2], a0[3], v172[0], v172[1]);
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
														v249 = ib901be0e6c84ae90(cx, fp.wrapping_add(4096), v245[0], v245[1], a0[0], a0[1], a0[2], a0[3], v172[0], v172[1]);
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
														v259 = ib901be0e6c84ae90(cx, fp.wrapping_add(4096), v256[0], v256[1], a0[0], a0[1], a0[2], a0[3], v172[0], v172[1]);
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
										v267 = i27f550b3ab437a95(cx, fp.wrapping_add(4096), v229[0], v229[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], v172[0], v172[1]);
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
								v309 = i012ca67eef702d1b(cx, fp.wrapping_add(5120), v304[0], v304[1], v307[0], v307[1], v307[2], v307[3], v166[0], v166[1], v166[2], v166[3], v308[0], v308[1], v308[2], v308[3], a2[0], a2[1]);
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
													v325 = i8476cb3b342f4ebd(cx, fp.wrapping_add(4096), v321[0], v321[1], a0[0], a0[1], a0[2], a0[3], v313[0], v313[1]);
													v326 = ceq_r(v325, R([vdupq_n_u32(0); 2]));
													v327 = v326;
													v328 = bic_r(v321, v327);
													v329 = any(&v328);
													if v329 {
														v332 = iad1b04ef3790dc38(cx, fp.wrapping_add(5120), v328[0], v328[1], a0[0], a0[1], a0[2], a0[3], v313[0], v313[1]);
														v337 = bsl_r(v328, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v332, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v326);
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
																v360 = ib901be0e6c84ae90(cx, fp.wrapping_add(4096), v349[0], v349[1], a0[0], a0[1], a0[2], a0[3], v313[0], v313[1]);
																{ let c0: R<4> = cat_w(a2, R([vdupq_n_u32(0); 2])); ie1ff5c02150dbd3e(cx, fp.wrapping_add(4096), v349[0], v349[1], a1[0], a1[1], a1[2], a1[3], 8u32, v358[0], v358[1], v358[2], v358[3], v359[0], v359[1], v359[2], v359[3], v184[0], v184[1], v184[2], v184[3], v181[0], v181[1], v181[2], v181[3], v360[0], v360[1], v360[2], v360[3], c0[0], c0[1], c0[2], c0[3]) };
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
													v368 = i27f550b3ab437a95(cx, fp.wrapping_add(4096), v354[0], v354[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], v313[0], v313[1]);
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

/// `order_passes_again_inner`, called.
pub(super) unsafe extern "C" fn i55b36001de856a77(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v92: R<2>;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v109: R<2>;
	let mut v104: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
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
	v35 = R([vdupq_n_u32(0); 2]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(13312);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v5[0], v5[1]);
	v53 = (fp as u64).wrapping_add(37376);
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
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v94[0], v94[1], v71, 0u32);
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
									v121 = i907bbeb020b62de6(cx, fp.wrapping_add(20480), v111[0], v111[1], v50, v117, v120, v71, v72);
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
										v139 = i63ccc919c4d5a85d(cx, fp.wrapping_add(20480), v111[0], v111[1], v50, v117, v120, v71, v72);
										v142 = v139;
										break 'b37;
									} else {
										v142 = 0u32;
										break 'b37;
									}
								}
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v111[0], v111[1], v71, v142);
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
			i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v59[0], v59[1]);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `house_clear`'s chunk of every lane.
pub(super) unsafe fn i55ec0782078f4c69(cx: Cx) {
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
	ide4985e7feac4f87(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `layer_entry`, called.
#[inline]
pub(super) unsafe extern "C" fn i55f2b49d0a64fd3f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v11: i64;
	let mut v13: i32;
	let mut v19: u64;
	v3 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v11 = (((112u32 & ((!7u32)))) as i64);
	v13 = (((v8.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
	v19 = v8.wrapping_add(((((v11.wrapping_add((((v13 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v19.wrapping_add(((a1.wrapping_mul(120u32) as u64)));
}

/// `wv_run_get`, called.
pub(super) unsafe extern "C" fn i56282e14bb084f5b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: i64;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v16 = (((v9.wrapping_add((((v11.wrapping_add(a2) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v17 = ifb64803d849ff25c(cx, fp.wrapping_add(16896), v0[0], v0[1], a0, v16);
	v19 = i02046eb0ff24ad87(cx, fp.wrapping_add(8704), v0[0], v0[1], v17, ((a3 & 268435455u32)), a4);
	return v19;
}

/// `house_clear_items`'s chunk of every lane.
pub(super) unsafe fn i56393f129982d251(cx: Cx) {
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
	i1181a31b592900aa(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `drop_parts_clear_items_n`, called.
pub(super) unsafe extern "C" fn i566b6b4d3aff3907(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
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
		v13 = (((a2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ifb64803d849ff25c(cx, fp.wrapping_add(8704), v4[0], v4[1], a0, v19);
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

/// `chains_finish_inner`, called.
pub(super) unsafe extern "C" fn i5684ec2f481c492d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v29: R<2>;
	let mut v87: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v126: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v131: R<2>;
	let mut v136: u32;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: u64;
	let mut v145: u64;
	let mut v148: u32;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v159: u32;
	let mut v161: u32;
	let mut v164: u32;
	let mut v168: u32;
	let mut v172: u32;
	let mut v196: R<2>;
	let mut v217: u32;
	let mut v188: u32;
	let mut v192: u32;
	let mut v193: bool;
	let mut v199: u64;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v219: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v205: bool;
	let mut v206: R<2>;
	let mut v209: u32;
	let mut v236: u32;
	let mut v241: u32;
	let mut v245: u32;
	let mut v246: bool;
	let mut v262: u32;
	let mut v249: u32;
	let mut v264: u32;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: bool;
	let mut v254: u32;
	let mut v281: u32;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v349: u32;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v351: u32;
	let mut v354: u64;
	let mut v355: u32;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v291: bool;
	let mut v292: R<2>;
	let mut v295: R<2>;
	let mut v371: u32;
	let mut v389: R<2>;
	let mut v390: u32;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v399: u32;
	let mut v402: u32;
	let mut v406: u32;
	let mut v410: u32;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v570: R<2>;
	let mut v302: u64;
	let mut v303: u32;
	let mut v381: u32;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v439: bool;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v308: u32;
	let mut v309: bool;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v441: bool;
	let mut v573: R<2>;
	let mut v574: u32;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v314: u32;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v553: u32;
	let mut v590: u32;
	let mut v593: u32;
	let mut v597: u32;
	let mut v601: u32;
	let mut v975: u64;
	let mut v976: R<2>;
	let mut v1003: u64;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v444: R<2>;
	let mut v445: u32;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v637: R<2>;
	let mut v638: R<4>;
	let mut v639: R<2>;
	let mut v640: R<4>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v655: bool;
	let mut v324: bool;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v458: u32;
	let mut v459: u32;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v657: bool;
	let mut v1022: u64;
	let mut v1024: u32;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: bool;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v967: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v481: bool;
	let mut v660: R<2>;
	let mut v661: u32;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v672: u32;
	let mut v677: u32;
	let mut v681: u32;
	let mut v682: u32;
	let mut v683: u32;
	let mut v341: u32;
	let mut v545: u32;
	let mut v487: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v500: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v708: bool;
	let mut v524: u32;
	let mut v528: u32;
	let mut v529: bool;
	let mut v532: R<2>;
	let mut v505: R<2>;
	let mut v700: R<2>;
	let mut v701: bool;
	let mut v712: u64;
	let mut v713: u32;
	let mut v716: R<2>;
	let mut v717: u32;
	let mut v718: R<2>;
	let mut v542: R<2>;
	let mut v539: bool;
	let mut v540: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v510: R<2>;
	let mut v959: u32;
	let mut v719: bool;
	let mut v543: R<2>;
	let mut v515: R<2>;
	let mut v518: R<2>;
	let mut v747: bool;
	let mut v721: R<2>;
	let mut v751: R<2>;
	let mut v754: R<2>;
	let mut v722: R<2>;
	let mut v727: R<2>;
	let mut v728: bool;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v733: R<2>;
	let mut v736: u64;
	let mut v737: u32;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: u32;
	let mut v742: R<2>;
	let mut v743: u32;
	let mut v745: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: bool;
	let mut v782: R<2>;
	let mut v784: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: bool;
	let mut v801: R<2>;
	let mut v803: R<2>;
	let mut v808: bool;
	let mut v767: u32;
	let mut v774: R<2>;
	let mut v893: R<2>;
	let mut v813: u32;
	let mut v814: u32;
	let mut v815: bool;
	let mut v818: R<2>;
	let mut v771: R<2>;
	let mut v775: R<2>;
	let mut v776: bool;
	let mut v881: R<2>;
	let mut v882: u32;
	let mut v894: bool;
	let mut v828: R<2>;
	let mut v825: bool;
	let mut v826: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: bool;
	let mut v778: u32;
	let mut v883: R<2>;
	let mut v886: R<2>;
	let mut v891: R<2>;
	let mut v909: R<2>;
	let mut v912: R<2>;
	let mut v829: R<2>;
	let mut v832: R<2>;
	let mut v834: R<2>;
	let mut v840: R<2>;
	let mut v901: u32;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: bool;
	let mut v841: bool;
	let mut v917: bool;
	let mut v920: R<2>;
	let mut v925: u32;
	let mut v929: u32;
	let mut v931: u32;
	let mut v935: u32;
	let mut v936: bool;
	let mut v939: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v923: bool;
	let mut v846: R<2>;
	let mut v848: R<2>;
	let mut v946: R<2>;
	let mut v944: R<2>;
	let mut v940: R<2>;
	let mut v951: R<2>;
	let mut v953: R<4>;
	let mut v954: R<2>;
	let mut v856: R<2>;
	let mut v858: R<2>;
	let mut v949: R<2>;
	let mut v866: R<2>;
	let mut v868: R<2>;
	let mut v874: R<2>;
	let mut v876: R<2>;
	v29 = k;
	v87 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v89 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3 as u64)) as *const u32).read_unaligned();
	v91 = (fp as u64).wrapping_add(7936);
	v92 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(46080), v29[0], v29[1]);
	v94 = (fp as u64).wrapping_add(62976);
	core::ptr::copy((v94 as u64) as *const u8, (v92 as u64) as *mut u8, 176);
	core::ptr::copy((v92 as u64) as *const u8, (v91 as u64) as *mut u8, 176);
	v97 = i21caf6f2fed31640(cx, fp.wrapping_add(46080), v29[0], v29[1], a27);
	if ((v97 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v101 = i7ae4700ab417ae6a(cx, fp.wrapping_add(46080), v29[0], v29[1], v97);
			v105 = a1.wrapping_add((((v97.wrapping_mul(v87) as u64)).wrapping_mul(4u64)));
			v108 = a2.wrapping_add(((v97.wrapping_mul(v89) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = a4.wrapping_add(v114);
			v116 = a5.wrapping_add(v114);
			v117 = v116.wrapping_add(360u64);
			v118 = (((v117 as u64)) as *const u32).read_unaligned();
			v119 = (v118 != 0u32);
			if v119 {
				v126 = v119;
				break 'b5;
			} else {
				v123 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v124 = (v123 != 0u32);
				v126 = v124;
				break 'b5;
			}
		}
		if v126 {
			return ;
		} else {
			v131 = add_r(splat(a27.wrapping_sub(v101).wrapping_mul(8u32) as u32), a28);
			v136 = (((v115.wrapping_add((((0u32.wrapping_add(v90) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v138 = cge_r(v131, splat(v136 as u32));
			v139 = and_r(v29, v138);
			v140 = bic_r(v29, v139);
			v141 = any(&v140);
			if v141 {
				'b14: {
					v143 = (fp as u64).wrapping_add(26880);
					i236a1669afbe74aa(cx, fp.wrapping_add(46080), v140[0], v140[1], v91, v108);
					v145 = (fp as u64).wrapping_add(60928);
					core::ptr::copy((v145 as u64) as *const u8, (v143 as u64) as *mut u8, 216);
					v148 = (((v143.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v150 = (((v105.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v151 = ifb64803d849ff25c(cx, fp.wrapping_add(46080), v140[0], v140[1], v91, v150);
					v152 = if79c07d39ee8d36f(cx, fp.wrapping_add(46080), v140[0], v140[1], v91, v108);
					v154 = (((v151.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v155 = v151.wrapping_add(536u64);
					v156 = (((v155 as u64)) as *const u32).read_unaligned();
					if v141 {
						if ((0u32 < v152)) {
							v159 = 0u32;
							'l15: loop {
								'b25: {
									v161 = 2560u32.wrapping_add(24u32.wrapping_mul(v159));
									v164 = (((v151.wrapping_add(((v161 as u64))) as u64)) as *const u32).read_unaligned();
									v168 = (((v151.wrapping_add(((v161.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v172 = (((v151.wrapping_add(((v161.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v172 == 0u32)) {
										if ((v168 > 0u32)) {
											v188 = (((v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v164)) as u64))) as u64)) as *const u32).read_unaligned();
											v192 = (((v151.wrapping_add(((v188.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v193 = (v192 != 0u32);
											if v193 {
												v205 = ie743a79a1ae80d14(cx, fp.wrapping_add(46080), v140[0], v140[1], v151, v188);
												v206 = bsl_r(v140, splat(if v205 { u32::MAX } else { 0 }), splat(if v193 { u32::MAX } else { 0 }));
												v196 = v206;
												break 'b25;
											} else {
												v196 = splat(if v193 { u32::MAX } else { 0 });
												break 'b25;
											}
										} else {
											v196 = splat(if false { u32::MAX } else { 0 });
											break 'b25;
										}
									} else {
										v196 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v199 = v151.wrapping_add(((v161.wrapping_add(8u32) as u64)));
								v200 = v196;
								v201 = bic_r(v140, v200);
								(((v199 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v201, splat(0u32 as u32), splat(1u32 as u32)))[last(&v140)] as u32));
								if v141 {
									v209 = v159.wrapping_add(1u32);
									if v141 {
										if ((v209 < v152)) {
											v159 = v209;
											continue 'l15;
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
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				'b22: {
					if v141 {
						if ((0u32 < v152)) {
							v217 = 0u32;
							'l26: loop {
								'b42: {
									v219 = 2560u32.wrapping_add(24u32.wrapping_mul(v217));
									v222 = v151.wrapping_add(((v219.wrapping_add(8u32) as u64)));
									v223 = (((v222 as u64)) as *const u32).read_unaligned();
									if ((((v223 & 1u32)) != 0u32)) {
										v236 = (((v151.wrapping_add(((v219 as u64))) as u64)) as *const u32).read_unaligned();
										v241 = (((v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v236)) as u64))) as u64)) as *const u32).read_unaligned();
										v245 = (((v151.wrapping_add(((v241.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v246 = i785cf321153153ae(cx, fp.wrapping_add(48128), v140[0], v140[1], v151, v152, v154, v245, v245);
										if v246 {
											v249 = (((v222 as u64)) as *const u32).read_unaligned();
											(((v222 as u64)) as *mut u32).write_unaligned(((v249 | 2u32)));
											break 'b42;
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
								if v141 {
									v254 = v217.wrapping_add(1u32);
									if v141 {
										if ((v254 < v152)) {
											v217 = v254;
											continue 'l26;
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
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b37: {
					if v141 {
						if ((0u32 < v152)) {
							v262 = 0u32;
							'l43: loop {
								'b57: {
									v264 = 2560u32.wrapping_add(24u32.wrapping_mul(v262));
									v267 = v151.wrapping_add(((v264.wrapping_add(12u32) as u64)));
									v268 = (((v267 as u64)) as *const u32).read_unaligned();
									v269 = (v268 == 0u32);
									if v269 {
										v281 = (((v151.wrapping_add(((v264.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v283 = bsl_r(v140, splat(if ((v281 > 0u32)) { u32::MAX } else { 0 }), splat(if v269 { u32::MAX } else { 0 }));
										v286 = v283;
										break 'b57;
									} else {
										v286 = splat(if v269 { u32::MAX } else { 0 });
										break 'b57;
									}
								}
								'b70: {
									v287 = v286;
									v288 = and_r(v140, v287);
									v289 = any(&v288);
									if v289 {
										v291 = i736e6ff0e79f4da6(cx, fp.wrapping_add(46080), v288[0], v288[1], v151, v152, v154, v262);
										v292 = bsl_r(v288, splat(if v291 { u32::MAX } else { 0 }), v286);
										v295 = v292;
										break 'b70;
									} else {
										v295 = v286;
										break 'b70;
									}
								}
								'b85: {
									v296 = v295;
									v297 = and_r(v140, v296);
									v298 = any(&v297);
									if v298 {
										v302 = v151.wrapping_add(((v264.wrapping_add(8u32) as u64)));
										v303 = (((v302 as u64)) as *const u32).read_unaligned();
										(((v302 as u64)) as *mut u32).write_unaligned(((v303 | 8u32)));
										break 'b85;
									} else {
										break 'b85;
									}
								}
								'b105: {
									v308 = (((v267 as u64)) as *const u32).read_unaligned();
									v309 = (v308 == 0u32);
									if v309 {
										v314 = (((v151.wrapping_add(((v264.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v316 = bsl_r(v140, splat(if ((v314 > 0u32)) { u32::MAX } else { 0 }), splat(if v309 { u32::MAX } else { 0 }));
										v319 = v316;
										break 'b105;
									} else {
										v319 = splat(if v309 { u32::MAX } else { 0 });
										break 'b105;
									}
								}
								'b123: {
									v320 = v319;
									v321 = and_r(v140, v320);
									v322 = any(&v321);
									if v322 {
										v324 = id137eb1cfd1a3c82(cx, fp.wrapping_add(46080), v321[0], v321[1], v151, v152, v154, v262);
										v325 = bsl_r(v321, splat(if v324 { u32::MAX } else { 0 }), v319);
										v328 = v325;
										break 'b123;
									} else {
										v328 = v319;
										break 'b123;
									}
								}
								'b141: {
									v329 = v328;
									v330 = and_r(v140, v329);
									v331 = any(&v330);
									if v331 {
										v335 = v151.wrapping_add(((v264.wrapping_add(8u32) as u64)));
										v336 = (((v335 as u64)) as *const u32).read_unaligned();
										(((v335 as u64)) as *mut u32).write_unaligned(((v336 | 16u32)));
										break 'b141;
									} else {
										break 'b141;
									}
								}
								if v141 {
									v341 = v262.wrapping_add(1u32);
									if v141 {
										if ((v341 < v152)) {
											v262 = v341;
											continue 'l43;
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				'b54: {
					if v141 {
						if ((0u32 < v152)) {
							v349 = 0u32;
							'l58: loop {
								'b71: {
									v351 = 2560u32.wrapping_add(24u32.wrapping_mul(v349));
									v354 = v151.wrapping_add(((v351.wrapping_add(8u32) as u64)));
									v355 = (((v354 as u64)) as *const u32).read_unaligned();
									if ((((v355 & 8u32)) != 0u32)) {
										(((v151.wrapping_add(((v351.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b71;
									} else {
										v371 = (((v354 as u64)) as *const u32).read_unaligned();
										if ((((v371 & 16u32)) != 0u32)) {
											(((v151.wrapping_add(((v351.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(13u32);
											break 'b71;
										} else {
											break 'b71;
										}
									}
								}
								if v141 {
									v381 = v349.wrapping_add(1u32);
									if v141 {
										if ((v381 < v152)) {
											v349 = v381;
											continue 'l58;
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
					} else {
						break 'b54;
					}
				}
				'b69: {
					if v141 {
						if ((0u32 < v152)) {
							(v389, v390, v391, v392, v393, v394, v395, v396, v397) = (v140, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l74: loop {
								'b88: {
									v399 = 2560u32.wrapping_add(24u32.wrapping_mul(v390));
									v402 = (((base_on(&v389, (v151.wrapping_add(((v399 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v406 = (((base_on(&v389, (v151.wrapping_add(((v399.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v410 = (((base_on(&v389, (v151.wrapping_add(((v399.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v410 != 0u32)) {
										(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
										break 'b88;
									} else {
										v439 = any(&v389);
										if v439 {
											v441 = i03c2738628359660(cx, fp.wrapping_add(46080), v389[0], v389[1], v151, v152, v154, v390);
											if v439 {
												if ((0u32 < v406)) {
													(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v389, 0u32, v391, v392, v393, v394, v395, v396, v397);
													'l118: loop {
														'b142: {
															'b136: {
																v458 = (((base_on(&v444, (v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v402.wrapping_add(v445))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v459 = ib58ca4aea9fee2e8(cx, fp.wrapping_add(46080), v444[0], v444[1], v151, v458);
																if v441 {
																	if ((v459 == 3u32)) {
																		(v466, v467, v468, v469, v470, v471, v472) = (v446, v447, v448, v449, v450, v451, v452);
																		break 'b142;
																	} else {
																		break 'b136;
																	}
																} else {
																	break 'b136;
																}
															}
															v481 = any(&v444);
															if v481 {
																'b160: {
																	if ((v459 == 0u32)) {
																		v487 = bsl_r(v444, add_r(v446, splat(1u32 as u32)), v446);
																		(v491, v492, v493, v494, v495, v496) = (v487, v447, v448, v449, v450, v451);
																		break 'b160;
																	} else {
																		if ((v459 == 1u32)) {
																			v500 = bsl_r(v444, add_r(v447, splat(1u32 as u32)), v447);
																			(v491, v492, v493, v494, v495, v496) = (v446, v500, v448, v449, v450, v451);
																			break 'b160;
																		} else {
																			if ((v459 == 2u32)) {
																				v505 = bsl_r(v444, add_r(v448, splat(1u32 as u32)), v448);
																				(v491, v492, v493, v494, v495, v496) = (v446, v447, v505, v449, v450, v451);
																				break 'b160;
																			} else {
																				if ((v459 == 3u32)) {
																					v510 = bsl_r(v444, add_r(v449, splat(1u32 as u32)), v449);
																					(v491, v492, v493, v494, v495, v496) = (v446, v447, v448, v510, v450, v451);
																					break 'b160;
																				} else {
																					if ((v459 == 4u32)) {
																						v515 = bsl_r(v444, add_r(v450, splat(1u32 as u32)), v450);
																						(v491, v492, v493, v494, v495, v496) = (v446, v447, v448, v449, v515, v451);
																						break 'b160;
																					} else {
																						v518 = bsl_r(v444, add_r(v451, splat(1u32 as u32)), v451);
																						(v491, v492, v493, v494, v495, v496) = (v446, v447, v448, v449, v450, v518);
																						break 'b160;
																					}
																				}
																			}
																		}
																	}
																}
																'b179: {
																	v497 = (v459 == 2u32);
																	if v497 {
																		'b185: {
																			v524 = (((v151.wrapping_add(((v458.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v528 = (((v151.wrapping_add(((v458.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v529 = (v524 == v528);
																			if v529 {
																				v542 = splat(if v529 { u32::MAX } else { 0 });
																				break 'b185;
																			} else {
																				v539 = i785cf321153153ae(cx, fp.wrapping_add(48128), v444[0], v444[1], v151, v152, v154, v524, v528);
																				v540 = bsl_r(v444, splat(if v539 { u32::MAX } else { 0 }), splat(if v529 { u32::MAX } else { 0 }));
																				v542 = v540;
																				break 'b185;
																			}
																		}
																		v543 = bsl_r(v444, v542, splat(if v497 { u32::MAX } else { 0 }));
																		v532 = v543;
																		break 'b179;
																	} else {
																		v532 = splat(if v497 { u32::MAX } else { 0 });
																		break 'b179;
																	}
																}
																v533 = v532;
																v534 = and_r(v444, v533);
																v536 = bsl_r(v534, add_r(v452, splat(1u32 as u32)), v452);
																(v466, v467, v468, v469, v470, v471, v472) = (v491, v492, v493, v494, v495, v496, v536);
																break 'b142;
															} else {
																(v466, v467, v468, v469, v470, v471, v472) = (v446, v447, v448, v449, v450, v451, v452);
																break 'b142;
															}
														}
														v473 = bic_r(v444, v139);
														v474 = any(&v473);
														if v474 {
															v545 = v445.wrapping_add(1u32);
															if v474 {
																if ((v545 < v406)) {
																	(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v473, v545, v466, v467, v468, v469, v470, v471, v472);
																	continue 'l118;
																} else {
																	(v428, v429, v430, v431, v432, v433, v434) = (v466, v467, v468, v469, v470, v471, v472);
																	break 'b88;
																}
															} else {
																(v428, v429, v430, v431, v432, v433, v434) = (v466, v467, v468, v469, v470, v471, v472);
																break 'b88;
															}
														} else {
															(v428, v429, v430, v431, v432, v433, v434) = (v466, v467, v468, v469, v470, v471, v472);
															break 'b88;
														}
													}
												} else {
													(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
													break 'b88;
												}
											} else {
												(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
												break 'b88;
											}
										} else {
											(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
											break 'b88;
										}
									}
								}
								v435 = bic_r(v389, v139);
								v436 = any(&v435);
								if v436 {
									v553 = v390.wrapping_add(1u32);
									if v436 {
										if ((v553 < v152)) {
											(v389, v390, v391, v392, v393, v394, v395, v396, v397) = (v435, v553, v428, v429, v430, v431, v432, v433, v434);
											continue 'l74;
										} else {
											(v413, v414, v415, v416, v417, v418, v419) = (v428, v429, v430, v431, v432, v434, v433);
											break 'b69;
										}
									} else {
										(v413, v414, v415, v416, v417, v418, v419) = (v428, v429, v430, v431, v432, v434, v433);
										break 'b69;
									}
								} else {
									(v413, v414, v415, v416, v417, v418, v419) = (v428, v429, v430, v431, v432, v434, v433);
									break 'b69;
								}
							}
						} else {
							(v413, v414, v415, v416, v417, v418, v419) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b69;
						}
					} else {
						(v413, v414, v415, v416, v417, v418, v419) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b69;
					}
				}
				v420 = bic_r(v140, v139);
				v421 = any(&v420);
				if v421 {
					'b93: {
						v562 = add_r(splat(v156 as u32), mul_r(splat(4u32 as u32), v413));
						v564 = add_r(v562, mul_r(splat(4u32 as u32), v414));
						v566 = add_r(v564, mul_r(splat(4u32 as u32), v415));
						v568 = add_r(v566, mul_r(splat(4u32 as u32), v416));
						v570 = add_r(v568, mul_r(splat(4u32 as u32), v417));
						if v421 {
							if ((0u32 < v152)) {
								(v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588) = (v420, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v418, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l102: loop {
									'b119: {
										v590 = 2560u32.wrapping_add(24u32.wrapping_mul(v574));
										v593 = (((base_on(&v573, (v151.wrapping_add(((v590 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v597 = (((base_on(&v573, (v151.wrapping_add(((v590.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v601 = (((base_on(&v573, (v151.wrapping_add(((v590.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v601 != 0u32)) {
											v637 = bsl_r(v573, add_r(v575, splat(1u32 as u32)), v575);
											v638 = if7186b15624b8547(cx, fp.wrapping_add(46080), v573[0], v573[1], v91, v148, v574, 0u32);
											v639 = lo::<2, 4>(v638);
											v640 = if7186b15624b8547(cx, fp.wrapping_add(46080), v573[0], v573[1], v91, v148, v574, 1u32);
											v641 = lo::<2, 4>(v640);
											v642 = ceq_r(v576, splat(0u32 as u32));
											v644 = orr_r(v642, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v639.0[r]), vreinterpretq_s32_u32(v577.0[r])))));
											v645 = ceq_r(v639, v577);
											v649 = orr_r(v644, and_r(v645, clt_r(v641, v578)));
											v650 = and_r(v573, v649);
											v651 = bsl_r(v650, v639, v577);
											v652 = bsl_r(v650, v641, v578);
											v653 = bsl_r(v650, splat(v601 as u32), v576);
											(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v637, v653, v651, v652, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
											break 'b119;
										} else {
											v655 = any(&v573);
											if v655 {
												v657 = i03c2738628359660(cx, fp.wrapping_add(46080), v573[0], v573[1], v151, v152, v154, v574);
												if v655 {
													if ((0u32 < v597)) {
														(v660, v661, v662, v663, v664, v665, v666, v667, v668, v669, v670, v671) = (v573, 0u32, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
														'l147: loop {
															'b174: {
																'b165: {
																	v672 = v593.wrapping_add(v661);
																	v677 = (((base_on(&v660, (v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v672)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v681 = (((base_on(&v660, (v151.wrapping_add(((v677.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v682 = v677.wrapping_add(48u32);
																	v683 = ib58ca4aea9fee2e8(cx, fp.wrapping_add(46080), v660[0], v660[1], v151, v677);
																	if v657 {
																		if ((v683 == 3u32)) {
																			(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v662, v663, v664, v665, v666, v667, v668, v669, v670, v671);
																			break 'b174;
																		} else {
																			break 'b165;
																		}
																	} else {
																		break 'b165;
																	}
																}
																v708 = any(&v660);
																if v708 {
																	v712 = v151.wrapping_add(((v677.wrapping_add(8u32) as u64)));
																	v713 = (((v712 as u64)) as *const u32).read_unaligned();
																	(v716, v717, v718) = (v660, 0u32, splat(4294967295u32 as u32));
																	'l184: loop {
																		'b196: {
																			v719 = any(&v716);
																			if v719 {
																				'b197: {
																					v747 = (v717 < 8u32);
																					if v747 {
																						v751 = bsl_r(v716, ceq_r(v718, splat(4294967295u32 as u32)), splat(if v747 { u32::MAX } else { 0 }));
																						v754 = v751;
																						break 'b197;
																					} else {
																						v754 = splat(if v747 { u32::MAX } else { 0 });
																						break 'b197;
																					}
																				}
																				v755 = v754;
																				v756 = and_r(v716, v755);
																				v757 = any(&v756);
																				if v757 {
																					'b213: {
																						if ((v713 != 0u32)) {
																							v767 = (((v151.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v717))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v767 == v713)) {
																								v771 = bsl_r(v756, splat(v717 as u32), v718);
																								v774 = v771;
																								break 'b213;
																							} else {
																								v774 = v718;
																								break 'b213;
																							}
																						} else {
																							v774 = v718;
																							break 'b213;
																						}
																					}
																					v775 = bic_r(v756, v139);
																					v776 = any(&v775);
																					if v776 {
																						v778 = v717.wrapping_add(1u32);
																						(v716, v717, v718) = (v775, v778, v774);
																						continue 'l184;
																					} else {
																						v721 = v774;
																						break 'b196;
																					}
																				} else {
																					v721 = v718;
																					break 'b196;
																				}
																			} else {
																				v721 = v718;
																				break 'b196;
																			}
																		}
																		'b202: {
																			v722 = bic_r(v660, v139);
																			if any(&v722) { (((v151.wrapping_add(((v677.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v721)[last(&v722)] as u32)); }
																			v727 = ceq_r(v721, splat(4294967295u32 as u32));
																			v728 = (v683 == 0u32);
																			v730 = and_r(v727, splat(if v728 { u32::MAX } else { 0 }));
																			v731 = and_r(v722, v730);
																			v733 = bsl_r(v731, add_r(v662, splat(1u32 as u32)), v662);
																			v736 = v151.wrapping_add(((v677.wrapping_add(28u32) as u64)));
																			v737 = (((base_on(&v722, (v736 as u64)) as u64)) as *const u32).read_unaligned();
																			v739 = cgt_r(splat(v737 as u32), v663);
																			v740 = and_r(v722, v739);
																			v741 = (((base_on(&v740, (v736 as u64)) as u64)) as *const u32).read_unaligned();
																			v742 = bsl_r(v740, splat(v741 as u32), v663);
																			v743 = i845122a0d6174191(cx, fp.wrapping_add(46080), v722[0], v722[1], v151, v677);
																			v745 = bsl_r(v722, add_r(v664, splat(v743 as u32)), v664);
																			if v728 {
																				v782 = bsl_r(v722, add_r(v665, splat(1u32 as u32)), v665);
																				v784 = add_r(splat(v156 as u32), mul_r(splat(4u32 as u32), v665));
																				{ let i = words2(v784); stj_u32(v722, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v791, v792, v793, v794, v795, v796, v797) = (v782, v666, v667, v668, v669, v670, v671);
																				break 'b202;
																			} else {
																				if ((v683 == 1u32)) {
																					v801 = bsl_r(v722, add_r(v666, splat(1u32 as u32)), v666);
																					v803 = add_r(v562, mul_r(splat(4u32 as u32), v666));
																					{ let i = words2(v803); stj_u32(v722, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					(v791, v792, v793, v794, v795, v796, v797) = (v665, v801, v667, v668, v669, v670, v671);
																					break 'b202;
																				} else {
																					'b219: {
																						v808 = (v683 == 2u32);
																						if v808 {
																							'b225: {
																								v813 = (((base_on(&v722, (v151.wrapping_add(((v682.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																								v814 = (((base_on(&v722, (v712 as u64)) as u64)) as *const u32).read_unaligned();
																								v815 = (v813 == v814);
																								if v815 {
																									v828 = splat(if v815 { u32::MAX } else { 0 });
																									break 'b225;
																								} else {
																									v825 = i785cf321153153ae(cx, fp.wrapping_add(48128), v722[0], v722[1], v151, v152, v154, v813, v814);
																									v826 = bsl_r(v722, splat(if v825 { u32::MAX } else { 0 }), splat(if v815 { u32::MAX } else { 0 }));
																									v828 = v826;
																									break 'b225;
																								}
																							}
																							v829 = bsl_r(v722, v828, splat(if v808 { u32::MAX } else { 0 }));
																							v818 = v829;
																							break 'b219;
																						} else {
																							v818 = splat(if v808 { u32::MAX } else { 0 });
																							break 'b219;
																						}
																					}
																					'b231: {
																						v819 = v818;
																						v820 = and_r(v722, v819);
																						v821 = bic_r(v722, v819);
																						v822 = any(&v820);
																						if v822 {
																							v832 = bsl_r(v820, add_r(v667, splat(1u32 as u32)), v667);
																							v834 = add_r(v564, mul_r(splat(4u32 as u32), v667));
																							{ let i = words2(v834); stj_u32(v820, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v840 = v832;
																							break 'b231;
																						} else {
																							v840 = v667;
																							break 'b231;
																						}
																					}
																					v841 = any(&v821);
																					if v841 {
																						if v808 {
																							v846 = bsl_r(v821, add_r(v668, splat(1u32 as u32)), v668);
																							v848 = add_r(v564, mul_r(splat(4u32 as u32), v668));
																							{ let i = words2(v848); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v846, v669, v670, v671);
																							break 'b202;
																						} else {
																							if ((v683 == 3u32)) {
																								v856 = bsl_r(v821, add_r(v669, splat(1u32 as u32)), v669);
																								v858 = add_r(v566, mul_r(splat(4u32 as u32), v669));
																								{ let i = words2(v858); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v856, v670, v671);
																								break 'b202;
																							} else {
																								if ((v683 == 4u32)) {
																									v866 = bsl_r(v821, add_r(v670, splat(1u32 as u32)), v670);
																									v868 = add_r(v568, mul_r(splat(4u32 as u32), v670));
																									{ let i = words2(v868); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v669, v866, v671);
																									break 'b202;
																								} else {
																									v874 = bsl_r(v821, add_r(v671, splat(1u32 as u32)), v671);
																									v876 = add_r(v570, mul_r(splat(4u32 as u32), v671));
																									{ let i = words2(v876); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v669, v670, v874);
																									break 'b202;
																								}
																							}
																						}
																					} else {
																						(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v669, v670, v671);
																						break 'b202;
																					}
																				}
																			}
																		}
																		'b216: {
																			v798 = any(&v722);
																			if v798 {
																				if ((0u32 < v681)) {
																					(v881, v882) = (splat(v682 as u32), 0u32);
																					'l222: loop {
																						v883 = add_r(v881, splat(8u32 as u32));
																						v886 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v722, v883), 1);
																						v891 = bsl_r(v722, add_r(v881, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v886)))), v881);
																						if v798 {
																							v901 = v882.wrapping_add(1u32);
																							if v798 {
																								if ((v901 < v681)) {
																									(v881, v882) = (v891, v901);
																									continue 'l222;
																								} else {
																									v893 = v891;
																									break 'b216;
																								}
																							} else {
																								v893 = v891;
																								break 'b216;
																							}
																						} else {
																							v893 = v891;
																							break 'b216;
																						}
																					}
																				} else {
																					v893 = splat(v682 as u32);
																					break 'b216;
																				}
																			} else {
																				v893 = splat(v682 as u32);
																				break 'b216;
																			}
																		}
																		'b230: {
																			v894 = (v683 < 4u32);
																			if v894 {
																				v909 = bsl_r(v722, splat(if v657 { u32::MAX } else { 0 }), splat(if v894 { u32::MAX } else { 0 }));
																				v912 = v909;
																				break 'b230;
																			} else {
																				v912 = splat(if v894 { u32::MAX } else { 0 });
																				break 'b230;
																			}
																		}
																		'b242: {
																			v913 = v912;
																			v914 = bic_r(v722, v913);
																			v915 = any(&v914);
																			if v915 {
																				'b247: {
																					v917 = (v683 >= 4u32);
																					if v917 {
																						'b252: {
																							v925 = i4c8e0b4bb442d705(cx, fp.wrapping_add(47616), v914[0], v914[1], v151, v677);
																							v929 = (((v151.wrapping_add(((v925.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v931 = ((v929 & 234881024u32)).wrapping_shr(25u32 as u32);
																							v935 = (((v151.wrapping_add(((v677.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v936 = (v935 == 3u32);
																							if v936 {
																								v946 = splat(if v936 { u32::MAX } else { 0 });
																								break 'b252;
																							} else {
																								v944 = bsl_r(v914, splat(if ((v931 == 3u32)) { u32::MAX } else { 0 }), splat(if v936 { u32::MAX } else { 0 }));
																								v946 = v944;
																								break 'b252;
																							}
																						}
																						v949 = bsl_r(v914, orr_r(v946, splat(if ((v931 == 4u32)) { u32::MAX } else { 0 })), splat(if v917 { u32::MAX } else { 0 }));
																						v939 = v949;
																						break 'b247;
																					} else {
																						v939 = splat(if v917 { u32::MAX } else { 0 });
																						break 'b247;
																					}
																				}
																				v940 = bsl_r(v914, v939, v912);
																				v920 = v940;
																				break 'b242;
																			} else {
																				v920 = v912;
																				break 'b242;
																			}
																		}
																		v921 = v920;
																		v922 = and_r(v722, v921);
																		v923 = any(&v922);
																		if v923 {
																			v951 = add_r(v893, splat(12u32 as u32));
																			v953 = add64(splat64(v151 as u64), cat_w(v951, R([vdupq_n_u32(0); 2])));
																			v954 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v922, v951), 1);
																			{ let i = words2(v951); stj_u32(v922, orr_r(v954, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v733, v742, v745, v791, v792, v793, v794, v795, v796, v797);
																			break 'b174;
																		} else {
																			(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v733, v742, v745, v791, v792, v793, v794, v795, v796, v797);
																			break 'b174;
																		}
																	}
																} else {
																	(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v662, v663, v664, v665, v666, v667, v668, v669, v670, v671);
																	break 'b174;
																}
															}
															v700 = bic_r(v660, v139);
															v701 = any(&v700);
															if v701 {
																v959 = v661.wrapping_add(1u32);
																if v701 {
																	if ((v959 < v597)) {
																		(v660, v661, v662, v663, v664, v665, v666, v667, v668, v669, v670, v671) = (v700, v959, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																		continue 'l147;
																	} else {
																		(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																		break 'b119;
																	}
																} else {
																	(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																	break 'b119;
																}
															} else {
																(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																break 'b119;
															}
														}
													} else {
														(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
														break 'b119;
													}
												} else {
													(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
													break 'b119;
												}
											} else {
												(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
												break 'b119;
											}
										}
									}
									v633 = bic_r(v573, v139);
									v634 = any(&v633);
									if v634 {
										v967 = v574.wrapping_add(1u32);
										if v634 {
											if ((v967 < v152)) {
												(v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588) = (v633, v967, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632);
												continue 'l102;
											} else {
												(v604, v605, v606, v607, v608, v609, v610) = (v619, v624, v623, v625, v620, v621, v622);
												break 'b93;
											}
										} else {
											(v604, v605, v606, v607, v608, v609, v610) = (v619, v624, v623, v625, v620, v621, v622);
											break 'b93;
										}
									} else {
										(v604, v605, v606, v607, v608, v609, v610) = (v619, v624, v623, v625, v620, v621, v622);
										break 'b93;
									}
								}
							} else {
								(v604, v605, v606, v607, v608, v609, v610) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b93;
							}
						} else {
							(v604, v605, v606, v607, v608, v609, v610) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b93;
						}
					}
					v611 = bic_r(v420, v139);
					v612 = any(&v611);
					if v612 {
						'b122: {
							v975 = v151.wrapping_add(508u64);
							v976 = i8cd80ca84c2c03d5(cx, fp.wrapping_add(46080), v611[0], v611[1], v151, v152);
							(((v975 as u64)) as *mut u32).write_unaligned((words2(v976)[last(&v611)] as u32));
							(((v151.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words2(v604)[last(&v611)] as u32));
							(((v151.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v605)[last(&v611)] as u32));
							(((v151.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v413)[last(&v611)] as u32));
							(((v155 as u64)) as *mut u32).write_unaligned(v156);
							(((v151.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned((words2(v414)[last(&v611)] as u32));
							(((v151.wrapping_add(548u64) as u64)) as *mut u32).write_unaligned((words2(v562)[last(&v611)] as u32));
							(((v151.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned((words2(v415)[last(&v611)] as u32));
							(((v151.wrapping_add(556u64) as u64)) as *mut u32).write_unaligned((words2(v564)[last(&v611)] as u32));
							(((v151.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned((words2(v416)[last(&v611)] as u32));
							(((v151.wrapping_add(564u64) as u64)) as *mut u32).write_unaligned((words2(v566)[last(&v611)] as u32));
							(((v151.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v606)[last(&v611)] as u32));
							(((v151.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned((words2(v418)[last(&v611)] as u32));
							(((v151.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned((words2(v607)[last(&v611)] as u32));
							v1003 = v151.wrapping_add(576u64);
							(((v1003 as u64)) as *mut u32).write_unaligned((words2(add_r(v417, v419))[last(&v611)] as u32));
							(((v151.wrapping_add(580u64) as u64)) as *mut u32).write_unaligned((words2(v568)[last(&v611)] as u32));
							v1009 = cne_r(v608, splat(0u32 as u32));
							v1010 = and_r(v611, v1009);
							v1011 = any(&v1010);
							if v1011 {
								(((v151.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v608)[last(&v1010)] as u32));
								(((v151.wrapping_add(500u64) as u64)) as *mut i32).write_unaligned((words2(v609)[last(&v1010)] as i32));
								(((v151.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words2(v610)[last(&v1010)] as u32));
								break 'b122;
							} else {
								break 'b122;
							}
						}
						v1022 = v116.wrapping_add(412u64);
						v1024 = (((v151.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
						(((v1022 as u64)) as *mut u32).write_unaligned(v1024.wrapping_sub(320u32));
						v1028 = cne_r(v604, splat(0u32 as u32));
						v1029 = and_r(v611, v1028);
						v1030 = any(&v1029);
						if v1030 {
							(((v117 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v608))[last(&v1029)] as u32));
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
	}
}

/// `docs_of_docs_of`'s chunk of every lane.
pub(super) unsafe fn i56d3290ea1be1408(cx: Cx) {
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
	icab2be91229453e2(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `plan_lines_list_items_inner`, called.
pub(super) unsafe extern "C" fn i570bfcf9655810f3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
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
				v60 = i8de33ad058794304(cx, fp.wrapping_add(27136), v52[0], v52[1], v58);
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
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v52[0], v52[1], v80, v133);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v52[0], v52[1]);
		return ;
	} else {
		return ;
	}
}

/// `own_of`, called.
pub(super) unsafe extern "C" fn i572628a8dfce3e9e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64) {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v20: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v30: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: bool;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	v3 = k;
	v18 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v24 = a1.wrapping_add(((((623u32 & ((!63u32)))) as u64)));
	v26 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	v27 = (v26 as u32);
	v28 = (fp as u64).wrapping_add(15104);
	i9bfe04c43c9cc5c3(cx, fp.wrapping_add(25600), v3[0], v3[1], a1, v18);
	v30 = (fp as u64).wrapping_add(28672);
	core::ptr::copy((v30 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
	v33 = (((v28.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	v35 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v36 = (v35 != 0u32);
	v37 = (fp as u64).wrapping_add(7168);
	v38 = v37.wrapping_add(32u64);
	core::ptr::copy((a0 as u64) as *const u8, (v38 as u64) as *mut u8, 216);
	v40 = (fp as u64).wrapping_add(17408);
	v41 = v40.wrapping_add(32u64);
	core::ptr::copy((v38 as u64) as *const u8, (v41 as u64) as *mut u8, 216);
	(((v40.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v40.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v24);
	(((v40.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v27);
	(((v40.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v33);
	(((v40.wrapping_add(24u64) as u64)) as *mut u8).write_unaligned((v36 as u8));
	return ;
}

/// `same_key`, called.
pub(super) unsafe extern "C" fn i57449d96b77c4ba0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v33: u64;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v23: R<2>;
	let mut v48: u32;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, 0u32, splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(splat(v16 as u32), a2);
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v33 = (4u32.wrapping_mul(v16) as u64);
					v36 = and_r((lo::<2, 4>(shr64(a1, (v33 as u32) % 64))), splat(15u32 as u32));
					v37 = i4575c124eb42ae82(cx, fp.wrapping_add(9216), v28[0], v28[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], v36[0], v36[1]);
					v38 = i4575c124eb42ae82(cx, fp.wrapping_add(9216), v28[0], v28[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], v36[0], v36[1]);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v16.wrapping_add(1u32);
						(v15, v16, v17, v18) = (v44, v48, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `fx_own`, called.
pub(super) unsafe extern "C" fn i575644dad12e662b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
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

/// `anti_rows_anti`'s chunk of every lane.
pub(super) unsafe fn i57693e4db2a929e0(cx: Cx) {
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
	i90fd621752529a37(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `probe_built`, called.
pub(super) unsafe extern "C" fn i576d1e79df802223(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v94: R<4>;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: R<4>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v32: R<4>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v42: R<4>;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v92: R<2>;
	'b3: {
		v2 = k;
		v94 = fla((fp as u64).wrapping_add(0), 4);
		v95 = (fp as u64).wrapping_add(0);
		v96 = a4.wrapping_sub(v95);
		v97 = add64(v94, splat64(v96 as u64));
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v15 = 0u32;
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v18 = ceq_r(a3, splat(0u32 as u32));
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = ib6d82fabe521f90d(cx, fp.wrapping_add(12800), v19[0], v19[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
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
								v50 = fla((fp as u64).wrapping_add(7168), 80);
								v51 = fla((fp as u64).wrapping_add(9728), 80);
								v52 = (l64(a0)[first(&v46) & 7] as u64);
								v54 = eq64(a0, splat64(v52 as u64));
								v55 = bic_r(v46, v54);
								v56 = any(&v55);
								if v56 {
									i12cad7b607542d85(cx, fp.wrapping_add(12800), v46[0], v46[1], a0[0], a0[1], a0[2], a0[3], v35[0], v35[1]);
									v60 = fla((fp as u64).wrapping_add(21504), 80);
									cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								} else {
									i4ef657b8f2763438(cx, fp.wrapping_add(12800), v46[0], v46[1], v52, v35[0], v35[1]);
									v64 = fla((fp as u64).wrapping_add(21504), 80);
									cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								}
							}
							'b18: {
								cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(9728), &v46, 80);
								v69 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(44u64)) as *const u8, iota(0), 80);
								v71 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v73 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v74 = bsl_r(v46, v69, v36);
								v75 = bsl_r(v46, v71, v37);
								v76 = bsl_r(v46, v73, v38);
								v78 = bsl_w(v46, add64(v39, splat64(1u64 as u64)), v39);
								v79 = i50f054267057617d(cx, fp.wrapping_add(12800), v46[0], v46[1], v50[0], v50[1], v50[2], v50[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
								v81 = ceq_r(v79, R([vdupq_n_u32(0); 2]));
								v82 = and_r(v46, v81);
								v83 = any(&v82);
								if v83 {
									v86 = cat_w(sub_r(v75, v74), R([vdupq_n_u32(0); 2]));
									v87 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
									{ let v: R<4> = add64(v87, v86); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v82, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v82, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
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

/// `rr_next`, called.
pub(super) unsafe extern "C" fn i57769928965c527e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	'b3: {
		v0 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = (((v7 as u64)) as *const u64).read_unaligned();
		v9 = a0.wrapping_add(40u64);
		v10 = (((v7 as u64)) as *const u64).read_unaligned();
		v11 = id452f5a3df6d985e(cx, fp.wrapping_add(1536), v0[0], v0[1], v8, v9, v10, a2);
		v12 = (((v7 as u64)) as *const u64).read_unaligned();
		v13 = (((v7 as u64)) as *const u64).read_unaligned();
		v14 = id452f5a3df6d985e(cx, fp.wrapping_add(1536), v0[0], v0[1], v12, v9, v13, a1);
		if ((v11 < v14)) {
			v19 = v11;
			break 'b3;
		} else {
			v19 = 4294967295u32;
			break 'b3;
		}
	}
	return v19;
}

/// `clif_f16_end_of`, called.
#[inline]
pub(super) unsafe extern "C" fn i5793ec6c16195f48(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = i6dd0aaea10bba260(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
	v6 = ieef993e4cfce3bd6(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3, v5);
	return v6;
}

/// `wv_writer`, called.
pub(super) unsafe extern "C" fn i579fcb5975a90bb4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v17: u32;
	let mut v24: u32;
	let mut v31: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v33: bool;
	let mut v36: bool;
	let mut v38: bool;
	let mut v41: bool;
	let mut v43: bool;
	let mut v46: bool;
	'b3: {
		v2 = k;
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v24 != 1610612737u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b6: {
				v28 = i37db14fe5962d767(cx, fp.wrapping_add(2560), v2[0], v2[1], a0, a1, a2, a3, a4, a5);
				v29 = (v28 != 4294967295u32);
				if v29 {
					v33 = (v28 != 4294967294u32);
					v36 = v33;
					break 'b6;
				} else {
					v36 = v29;
					break 'b6;
				}
			}
			'b9: {
				if v36 {
					v38 = (v28 != 4294967293u32);
					v41 = v38;
					break 'b9;
				} else {
					v41 = v36;
					break 'b9;
				}
			}
			'b12: {
				if v41 {
					v43 = (v28 != 4294967292u32);
					v46 = v43;
					break 'b12;
				} else {
					v46 = v41;
					break 'b12;
				}
			}
			if v46 {
				v31 = v28;
				break 'b3;
			} else {
				v31 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return v31;
}

