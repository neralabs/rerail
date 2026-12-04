//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `uglycl_gate_run_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic33b79a9afd64734(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v36: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v115: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v121: u32;
	let mut v140: R<1>;
	let mut v127: u32;
	let mut v129: u32;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v147: bool;
	let mut v382: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v217: bool;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v232: R<1>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v239: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v318: R<2>;
	let mut v322: R<2>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v316: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v284: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v358: R<1>;
	let mut v359: R<2>;
	let mut v363: R<2>;
	let mut v364: R<1>;
	let mut v368: R<1>;
	let mut v369: u32;
	let mut v370: u32;
	let mut v371: u32;
	let mut v372: u32;
	let mut v354: R<1>;
	let mut v355: R<1>;
	v5 = k;
	v36 = R([vdupq_n_u32(0); 1]);
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64 + 7936);
	v57 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64 + 41984);
	{ let f = [(v59 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v57 as u64) as *mut u8, 176); }
	{ let f = [(v57 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v56 as u64) as *mut u8, 176); }
	v62 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(16u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v5, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v5, v101);
		v103 = bic_r(v5, v102);
		v104 = any(&v103);
		if v104 {
			'b13: {
				v115 = (((v73 as u64)) as *const u32).read_unaligned();
				v117 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v119 = 320u32.wrapping_add(4u32.wrapping_mul(v115));
				v121 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				if ((v119 > v121)) {
					v140 = splat(4u32 as u32);
					break 'b13;
				} else {
					v127 = 320u32.wrapping_add(4u32.wrapping_mul(v117));
					v129 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v127 > v129)) {
						v140 = splat(4u32 as u32);
						break 'b13;
					} else {
						v134 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v103, v56, v134);
						v137 = (((v70.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v103, v56, v137);
						(v142, v143, v144, v145, v146) = (v103, splat(0u32 as u32), splat(0u32 as u32), v36, splat(0u32 as u32));
						'l18: loop {
							v147 = any(&v142);
							if v147 {
								v150 = clt_r(v143, splat(v115 as u32));
								v151 = and_r(v142, v150);
								v152 = any(&v151);
								if v152 {
									'b29: {
										v156 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v143));
										v159 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v151, v156), 1);
										v160 = ceq_r(v159, splat(1u32 as u32));
										v161 = ceq_r(v159, splat(2u32 as u32));
										v162 = orr_r(v160, v161);
										v163 = ceq_r(v159, splat(3u32 as u32));
										v165 = orr_r(v162, v163);
										v166 = and_r(v151, v165);
										v167 = any(&v166);
										if v167 {
											v170 = add_r(v143, splat(1u32 as u32));
											v172 = cge_r(v170, splat(v115 as u32));
											v173 = and_r(v166, v172);
											v174 = bsl_r(v173, splat(2u32 as u32), v144);
											v175 = orr_r(v145, v173);
											v176 = bic_r(v166, v175);
											v177 = bic_r(v176, v102);
											v178 = any(&v177);
											if v178 {
												'b36: {
													v192 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v170));
													v195 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v177, v192), 1);
													v197 = bsl_r(v177, add_r(v143, splat(2u32 as u32)), v143);
													v198 = v163;
													v199 = and_r(v177, v198);
													v200 = bic_r(v177, v198);
													v201 = any(&v199);
													if v201 {
														v205 = ceq_r(v146, splat(0u32 as u32));
														v206 = and_r(v199, v205);
														v207 = bsl_r(v206, splat(3u32 as u32), v174);
														v208 = orr_r(v175, v206);
														v209 = bic_r(v199, v208);
														v210 = bic_r(v209, v102);
														v211 = any(&v210);
														if v211 {
															v220 = bsl_r(v210, sub_r(v146, splat(1u32 as u32)), v146);
															v222 = cge_r(v195, splat(v117 as u32));
															v223 = and_r(v210, v222);
															v224 = bsl_r(v223, splat(4u32 as u32), v207);
															v225 = orr_r(v208, v223);
															v226 = bic_r(v210, v225);
															v227 = bic_r(v226, v102);
															v228 = any(&v227);
															if v228 {
																v232 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v195));
																v234 = add64(splat64(v138 as u64), cat_w(v232, R([vdupq_n_u32(0); 1])));
																v235 = fla(cx.fp as u64 + 21248, 64);
																v239 = lda_u32(add64(v235, mul64(cat_w(v220, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v227);
																{ let i = words1(v232); stj_u32(v227, v239, |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																(v214, v215, v216) = (v220, v224, v225);
																break 'b36;
															} else {
																(v214, v215, v216) = (v220, v224, v225);
																break 'b36;
															}
														} else {
															(v214, v215, v216) = (v146, v207, v208);
															break 'b36;
														}
													} else {
														(v214, v215, v216) = (v146, v174, v175);
														break 'b36;
													}
												}
												'b49: {
													v217 = any(&v200);
													if v217 {
														v244 = ceq_r(v214, splat(16u32 as u32));
														v245 = and_r(v200, v244);
														v246 = bsl_r(v245, splat(3u32 as u32), v215);
														v247 = orr_r(v216, v245);
														v248 = bic_r(v200, v247);
														v249 = bic_r(v248, v102);
														v250 = any(&v249);
														if v250 {
															v261 = and_r(v161, cge_r(v195, splat(v117 as u32)));
															v262 = and_r(v249, v261);
															v263 = bsl_r(v262, splat(4u32 as u32), v246);
															v264 = orr_r(v247, v262);
															v265 = bic_r(v249, v264);
															v266 = bic_r(v265, v102);
															v267 = any(&v266);
															if v267 {
																v270 = fla(cx.fp as u64 + 21248, 64);
																v273 = add64(v270, mul64(cat_w(v214, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v274 = v160;
																v275 = bic_r(v266, v274);
																v277 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v195));
																v280 = ld_u32(base_on(&v275, 0u64.wrapping_add((v138 as u64))), ix_on(v275, v277), 1);
																sta_u32(v273, v266, bsl_r(v275, v280, v195));
																v284 = bsl_r(v266, add_r(v214, splat(1u32 as u32)), v214);
																(v253, v254, v255) = (v264, v284, v263);
																break 'b49;
															} else {
																(v253, v254, v255) = (v264, v214, v263);
																break 'b49;
															}
														} else {
															(v253, v254, v255) = (v247, v214, v246);
															break 'b49;
														}
													} else {
														(v253, v254, v255) = (v216, v214, v215);
														break 'b49;
													}
												}
												v256 = bic_r(v177, v253);
												v257 = bic_r(v256, v102);
												(v181, v182, v183, v184, v185) = (v253, v257, v197, v254, v255);
												break 'b29;
											} else {
												(v181, v182, v183, v184, v185) = (v175, v36, v143, v146, v174);
												break 'b29;
											}
										} else {
											(v181, v182, v183, v184, v185) = (v145, v36, v143, v146, v144);
											break 'b29;
										}
									}
									'b39: {
										v186 = bic_r(v151, v181);
										v187 = bic_r(v186, v182);
										v188 = bic_r(v187, v102);
										v189 = any(&v188);
										if v189 {
											'b46: {
												v288 = bsl_r(v188, add_r(v183, splat(1u32 as u32)), v183);
												v290 = ceq_r(v159, splat(19u32 as u32));
												v291 = and_r(v188, v290);
												v292 = bic_r(v188, v290);
												v293 = any(&v291);
												if v293 {
													v304 = ceq_r(v184, splat(0u32 as u32));
													v305 = and_r(v291, v304);
													v306 = bsl_r(v305, splat(3u32 as u32), v185);
													v307 = orr_r(v181, v305);
													v308 = bic_r(v291, v307);
													v309 = bic_r(v308, v182);
													v310 = bic_r(v309, v102);
													v311 = any(&v310);
													if v311 {
														v318 = fla(cx.fp as u64 + 21248, 64);
														v322 = add64(v318, mul64(cat_w(sub_r(v184, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v323 = lda_u32(v322, v310);
														v325 = ceq_r(v323, splat(0u32 as u32));
														v326 = bic_r(v310, v325);
														sta_u32(v322, v310, bsl_r(v326, splat(0u32 as u32), splat(1u32 as u32)));
														(v314, v315) = (v306, v307);
														break 'b46;
													} else {
														(v314, v315) = (v306, v307);
														break 'b46;
													}
												} else {
													(v314, v315) = (v185, v181);
													break 'b46;
												}
											}
											v316 = any(&v292);
											if v316 {
												'b58: {
													v331 = cge_r(v159, splat(4u32 as u32));
													v334 = and_r(v331, cle_r(v159, splat(18u32 as u32)));
													v335 = and_r(v292, v334);
													v336 = bic_r(v292, v334);
													v337 = any(&v335);
													if v337 {
														v341 = clt_r(v184, splat(2u32 as u32));
														v342 = and_r(v335, v341);
														v343 = bsl_r(v342, splat(3u32 as u32), v314);
														v344 = orr_r(v315, v342);
														v345 = bic_r(v335, v344);
														v346 = bic_r(v345, v182);
														v347 = bic_r(v346, v102);
														v348 = any(&v347);
														if v348 {
															v358 = bsl_r(v347, sub_r(v184, splat(1u32 as u32)), v184);
															v359 = fla(cx.fp as u64 + 21248, 64);
															v363 = add64(v359, mul64(cat_w(sub_r(v358, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v364 = lda_u32(v363, v347);
															v368 = lda_u32(add64(v359, mul64(cat_w(v358, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v347);
															v369 = (words1(v159)[first(&v347)] as u32);
															v370 = (words1(v364)[first(&v347)] as u32);
															v371 = (words1(v368)[first(&v347)] as u32);
															v372 = ifb96c82e09203481(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v347, v369, v370, v371);
															sta_u32(v363, v347, splat(v372 as u32));
															(v351, v352, v353) = (v343, v344, v358);
															break 'b58;
														} else {
															(v351, v352, v353) = (v343, v344, v184);
															break 'b58;
														}
													} else {
														(v351, v352, v353) = (v314, v315, v184);
														break 'b58;
													}
												}
												v354 = bsl_r(v336, splat(1u32 as u32), v351);
												v355 = orr_r(v352, v336);
												(v296, v297, v298, v299) = (v355, v288, v354, v353);
												break 'b39;
											} else {
												(v296, v297, v298, v299) = (v315, v288, v314, v184);
												break 'b39;
											}
										} else {
											(v296, v297, v298, v299) = (v181, v183, v185, v184);
											break 'b39;
										}
									}
									v300 = bic_r(v151, v296);
									v301 = bic_r(v300, v102);
									(v142, v143, v144, v145, v146) = (v301, v297, v298, v296, v299);
									continue 'l18;
								} else {
									v140 = v144;
									break 'b13;
								}
							} else {
								v140 = v144;
								break 'b13;
							}
						}
					}
				}
			}
			if v104 {
				v377 = cne_r(v140, splat(0u32 as u32));
				v378 = and_r(v103, v377);
				v379 = any(&v378);
				if v379 {
					v382 = v81.wrapping_add(360u64);
					(((v382 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v140))[last(&v378)] as u32));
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

/// `ch_single`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3625f25744d4c69(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v9: R<1>;
	let mut v18: bool;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v46: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	'b4: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v19 = (l64(a0)[first(&v4)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v4, v21);
		v23 = (l64(a1)[first(&v4)] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v4, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v30 = ieb93a7cf9d418c1e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v4, a0, a2, a3, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v36, v37, v38, v39, v40, v41, v42, v43, v44, v45) = (v4, v30, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), v9, splat(if v18 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v46 = any(&v36);
					if v46 {
						v55 = cne_r(v37, splat(4294967295u32 as u32));
						v56 = and_r(v36, v55);
						v57 = any(&v56);
						if v57 {
							'b14: {
								v60 = add64(a0, splat64(180u64 as u64));
								v61 = lda_u32(v60, v56);
								v62 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v56, a0, v61, v37, splat(2u32 as u32));
								v63 = bsl_w(v56, v62, v38);
								v64 = lda_u32(v60, v56);
								v65 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v56, a0, v64, v37, splat(3u32 as u32));
								v66 = bsl_w(v56, v65, v39);
								v67 = bsl_r(v56, splat(if false { u32::MAX } else { 0 }), v40);
								v68 = lda_u32(v60, v56);
								v69 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v56, a0, v68, v37, splat(4u32 as u32));
								v71 = lda_u32(add64(a1, splat64(424u64 as u64)), v56);
								v74 = eq64(v69, cat_w(v71, R([vdupq_n_u32(0); 1])));
								v75 = and_r(v56, v74);
								v76 = bic_r(v56, v75);
								v77 = bic_r(v76, v41);
								v78 = any(&v77);
								if v78 {
									v81 = lda_u32(v60, v77);
									v82 = i6481f0ce2e8791e9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v77, a0, v81, v37, splat(5u32 as u32));
									v83 = i6ca6a2b2987d38ce(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v77, a0, a2, a3, v63, v66);
									v84 = if8e659a83e534253(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v77, a1, v82, v83);
									v86 = ceq_r(v84, splat(4294967295u32 as u32));
									v87 = and_r(v77, v86);
									v88 = bsl_r(v87, splat(if false { u32::MAX } else { 0 }), v42);
									v89 = orr_r(v41, v87);
									v90 = bic_r(v77, v75);
									v91 = bic_r(v90, v89);
									v92 = any(&v91);
									if v92 {
										v103 = i2aadf2710f245eab(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v91, a0, a2, a3, v63, v66, splat(0u32 as u32));
										v105 = ceq_r(v103, splat(4294967295u32 as u32));
										v106 = and_r(v91, v105);
										v107 = bsl_r(v106, splat(if false { u32::MAX } else { 0 }), v88);
										v108 = orr_r(v89, v106);
										v109 = bic_r(v91, v75);
										v110 = bic_r(v109, v108);
										v111 = any(&v110);
										if v111 {
											v114 = cat_w(v103, R([vdupq_n_u32(0); 1]));
											v115 = fla(cx.fp as u64 + 9728, 8);
											v116 = i1491ebf692042eaf(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v110, a0, a2, v114, v115);
											v118 = cne_r(v116, splat(1u32 as u32));
											v119 = and_r(v110, v118);
											v120 = bsl_r(v119, splat(if false { u32::MAX } else { 0 }), v107);
											v121 = orr_r(v108, v119);
											v122 = bic_r(v110, v75);
											v123 = bic_r(v122, v121);
											v124 = v43;
											v125 = and_r(v123, v124);
											v126 = ld64n((cx.fp as u64 + 9728) as u64);
											v129 = and_r(v43, ne64(v44, v126));
											v130 = and_r(v123, v129);
											v131 = bsl_r(v130, splat(if false { u32::MAX } else { 0 }), v120);
											v132 = orr_r(v121, v130);
											v133 = bic_r(v123, v75);
											v134 = bic_r(v133, v132);
											v135 = bsl_r(v134, splat(if true { u32::MAX } else { 0 }), v45);
											v136 = bsl_r(v134, splat(if true { u32::MAX } else { 0 }), v43);
											v137 = ld64n((cx.fp as u64 + 9728) as u64);
											v138 = bsl_w(v134, v137, v44);
											(v95, v96, v97, v98, v99) = (v132, v131, v136, v138, v135);
											break 'b14;
										} else {
											(v95, v96, v97, v98, v99) = (v108, v107, v43, v44, v45);
											break 'b14;
										}
									} else {
										(v95, v96, v97, v98, v99) = (v89, v88, v43, v44, v45);
										break 'b14;
									}
								} else {
									(v95, v96, v97, v98, v99) = (v41, v42, v43, v44, v45);
									break 'b14;
								}
							}
							v100 = bic_r(v56, v95);
							v101 = any(&v100);
							if v101 {
								v141 = ieb93a7cf9d418c1e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v100, a0, a2, a3, v67, v63, v66);
								v142 = bsl_r(v100, v141, v37);
								(v36, v37, v38, v39, v40, v41, v42, v43, v44, v45) = (v100, v142, v63, v66, v67, v95, v96, v97, v98, v99);
								continue 'l3;
							} else {
								(v48, v49, v50) = (v95, v99, v96);
								break 'b9;
							}
						} else {
							(v48, v49, v50) = (v41, v45, v42);
							break 'b9;
						}
					} else {
						(v48, v49, v50) = (v41, v45, v42);
						break 'b9;
					}
				}
				v51 = bic_r(v4, v48);
				v52 = bsl_r(v51, v49, v50);
				v34 = v52;
				break 'b4;
			}
		} else {
			v32 = ia36f0dd466864b9c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v19, v23, a2, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `house_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic36584f48d139d0c(cx: Cx) {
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
	ie1acee72faa1e3f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_filter_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic38854c4d7a79de3(cx: Cx) {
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
	i45bd75e581fc68f1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `extra_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3ac659b6b6397f6(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: u32;
	let mut v22: u32;
	let mut v25: u32;
	let mut v31: R<1>;
	let mut v37: u32;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v44: u8;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: u32;
	let mut v60: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19, v20) = (v1, 0u32, a1, v8, v5);
			'l3: loop {
				'b9: {
					v22 = 64u32.wrapping_add(v17.wrapping_mul(16u32));
					v25 = (((base_on(&v16, (a0.wrapping_add(((v22 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					if ((v25 == 32u32)) {
						v37 = if any(&v16) { v18.wrapping_sub(1u32) } else { v18 };
						if ((v18 == 0u32)) {
							v44 = (((base_on(&v16, (a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
							v46 = if any(&v16) { ((v44 as u32)) } else { v19 };
							v47 = orr_r(v20, v16);
							(v50, v51, v52) = (v47, v37, v46);
							break 'b9;
						} else {
							(v50, v51, v52) = (v20, v37, v19);
							break 'b9;
						}
					} else {
						(v50, v51, v52) = (v20, v18, v19);
						break 'b9;
					}
				}
				v53 = bic_r(v16, v50);
				v54 = any(&v53);
				if v54 {
					v57 = if any(&v53) { v17.wrapping_add(1u32) } else { v17 };
					if v54 {
						v60 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v57 < v60)) {
							(v16, v17, v18, v19, v20) = (v53, v57, v51, v52, v50);
							continue 'l3;
						} else {
							(v28, v29, v30) = (v50, v51, v52);
							break 'b4;
						}
					} else {
						(v28, v29, v30) = (v50, v51, v52);
						break 'b4;
					}
				} else {
					(v28, v29, v30) = (v50, v51, v52);
					break 'b4;
				}
			}
		} else {
			(v28, v29, v30) = (v5, a1, v8);
			break 'b4;
		}
	}
	v31 = bic_r(v1, v28);
	return (if any(&v31) { v29 } else { v30 });
}

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3ad4cab15aa2f66(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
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
			v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `wave_source_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3e38ac8a70eb84a(cx: Cx) {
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
	i58334b9aa38e66b9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3ea26815365f297(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v13: R<1>;
	let mut v33: u64;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v259: R<2>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v282: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v284: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v328: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v335: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: u64;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v350: R<2>;
	let mut v354: R<2>;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<2>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v387: R<1>;
	let mut v560: bool;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v368: R<1>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v394: bool;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v542: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v402: u32;
	let mut v403: R<2>;
	let mut v405: R<1>;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v427: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v435: R<1>;
	let mut v452: R<2>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v459: R<2>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: bool;
	let mut v436: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v472: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v479: R<1>;
	let mut v485: R<1>;
	let mut v488: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v538: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v516: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v500: R<2>;
	let mut v523: R<2>;
	let mut v524: u32;
	let mut v525: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v501: R<2>;
	let mut v502: u32;
	let mut v503: R<2>;
	let mut v510: R<1>;
	let mut v514: R<1>;
	let mut v534: R<1>;
	v13 = k;
	v33 = 0u64;
	v44 = (l64(a0)[first(&v13)] as u64);
	v46 = eq64(a0, splat64(v44 as u64));
	v47 = bic_r(v13, v46);
	v48 = any(&v47);
	if v48 {
		'b5: {
			v50 = fla(cx.fp as u64 + 512, 80);
			v51 = fla(cx.fp as u64 + 3072, 80);
			if v48 {
				id71e5632ebc0cf52(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
				v56 = fla(cx.fp as u64 + 17408, 80);
				cpy(at((cx.fp as u64 + 3072), iota(0), 80), at((cx.fp as u64 + 17408), iota(0), 80), &v13, 80);
				break 'b5;
			} else {
				ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, v44, a1);
				v60 = fla(cx.fp as u64 + 17408, 80);
				cpy(at((cx.fp as u64 + 3072), iota(0), 80), at((cx.fp as u64 + 17408), iota(0), 80), &v13, 80);
				break 'b5;
			}
		}
		cpy(at((cx.fp as u64 + 512), iota(0), 80), at((cx.fp as u64 + 3072), iota(0), 80), &v13, 80);
		cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64 + 512), iota(0), 80), &v13, 80);
		sta_u32(add64(a0, splat64(312u64 as u64)), v13, a1);
		v68 = add64(a0, splat64(316u64 as u64));
		v69 = fla(cx.fp as u64 + 564, 80);
		v70 = ld_u32(((cx.fp as u64 + 564)) as *const u8, iota(0), 80);
		sta_u32(v68, v13, v70);
		v72 = add64(a0, splat64(328u64 as u64));
		v73 = fla(cx.fp as u64 + 556, 80);
		v74 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
		sta_u32(v72, v13, v74);
		v76 = add64(a0, splat64(332u64 as u64));
		v77 = fla(cx.fp as u64 + 560, 80);
		v78 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
		sta_u32(v76, v13, v78);
		v80 = add64(a0, splat64(320u64 as u64));
		sta_u32(v80, v13, splat(2u32 as u32));
		v82 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
		v83 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
		v84 = ceq_r(v82, v83);
		v85 = v84;
		v86 = bic_r(v13, v85);
		v87 = add64(a0, splat64(304u64 as u64));
		v88 = lda_u32(v87, v86);
		v89 = ceq_r(v88, splat(0u32 as u32));
		v90 = v89;
		v91 = and_r(v86, v90);
		v93 = lda_u32(add64(a0, splat64(352u64 as u64)), v91);
		v97 = orr_r(v84, and_r(v89, ceq_r(v93, splat(4294967295u32 as u32))));
		v98 = and_r(v13, v97);
		v99 = bic_r(v13, v98);
		v100 = any(&v99);
		if v100 {
			'b12: {
				v102 = fla(cx.fp as u64 + 576, 80);
				v103 = cne_r(ld_u8(((cx.fp as u64 + 576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
				v104 = v103;
				v105 = and_r(v99, v104);
				v106 = any(&v105);
				if v106 {
					v109 = lda_u32(v87, v105);
					v111 = ceq_r(v109, splat(0u32 as u32));
					v112 = and_r(v105, v111);
					v113 = orr_r(v98, v112);
					v114 = bic_r(v105, v113);
					v115 = any(&v114);
					if v115 {
						'b17: {
							v122 = add64(a0, splat64(280u64 as u64));
							v123 = lda_u64(v122, v114);
							v128 = clt_r(and_r((lo::<1, 2>(shr64(v123, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
							v129 = and_r(v114, v128);
							v130 = bic_r(v114, v128);
							v131 = any(&v129);
							if v131 {
								v134 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
								v135 = lda_u64(v122, v129);
								v143 = lda_u64(add64(v134, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v135, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v129);
								v146 = v143;
								break 'b17;
							} else {
								v146 = splat64(v33 as u64);
								break 'b17;
							}
						}
						v147 = bsl_w(v130, splat64(0u64 as u64), v146);
						v149 = eq64(v147, splat64(0u64 as u64));
						v150 = and_r(v114, v149);
						v151 = orr_r(v113, v150);
						v152 = bic_r(v114, v151);
						v153 = any(&v152);
						if v153 {
							v155 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
							v157 = lda_u32(add64(v155, splat64(632u64 as u64)), v152);
							sta_u32(v80, v152, splat(3u32 as u32));
							v159 = add64(a0, splat64(344u64 as u64));
							v161 = v147;
							sta_u64(v159, v152, mul64(shr64(add64(add64(v161, mul64(splat64(4u64 as u64), add64(cat_w(v157, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
							v170 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
							v171 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v152, a0, 0u32);
							v184 = lda_u32(add64(v170, add64(v147, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v171, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v157)), R([vdupq_n_u32(0); 1])))), v152);
							sta_u32(v72, v152, v184);
							sta_u32(v76, v152, splat(0u32 as u32));
							v187 = orr_r(v151, v152);
							v118 = v187;
							break 'b12;
						} else {
							v118 = v151;
							break 'b12;
						}
					} else {
						v118 = v113;
						break 'b12;
					}
				} else {
					v118 = v98;
					break 'b12;
				}
			}
			v119 = bic_r(v99, v118);
			v120 = any(&v119);
			if v120 {
				'b22: {
					v190 = lda_u32(v87, v119);
					v191 = cne_r(v190, splat(0u32 as u32));
					v192 = v191;
					v193 = and_r(v119, v192);
					v194 = any(&v193);
					if v194 {
						v197 = id23370e646be1383(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v193, a0, a1);
						v199 = bsl_r(v193, ceq_r(v197, R([vdupq_n_u32(0); 1])), v191);
						v202 = v199;
						break 'b22;
					} else {
						v202 = v191;
						break 'b22;
					}
				}
				'b25: {
					v203 = v202;
					v204 = and_r(v119, v203);
					v205 = any(&v204);
					if v205 {
						v207 = lda_u32(v72, v204);
						sta_u32(v76, v204, v207);
						v209 = orr_r(v118, v204);
						v212 = v209;
						break 'b25;
					} else {
						v212 = v118;
						break 'b25;
					}
				}
				v213 = bic_r(v119, v212);
				v214 = any(&v213);
				if v214 {
					v216 = ie61ab93cb6b5aa1e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v213, a0, v50);
					v217 = v216;
					v218 = and_r(v213, v217);
					v219 = orr_r(v212, v218);
					v220 = bic_r(v213, v219);
					v221 = any(&v220);
					if v221 {
						v224 = lda_u32(v87, v220);
						v226 = ceq_r(v224, splat(0u32 as u32));
						v227 = and_r(v220, v226);
						v228 = orr_r(v219, v227);
						v229 = bic_r(v220, v228);
						v230 = any(&v229);
						if v230 {
							(v235, v236) = (v229, splat(0u32 as u32));
							'l32: loop {
								'b37: {
									v237 = any(&v235);
									if v237 {
										'b38: {
											v239 = lda_u32(v87, v235);
											v240 = clt_r(v236, v239);
											v241 = v240;
											v242 = and_r(v235, v241);
											v243 = fla(cx.fp as u64 + 568, 80);
											v244 = ld_u32(((cx.fp as u64 + 568)) as *const u8, iota(0), 80);
											v246 = and_r(v240, clt_r(v236, v244));
											v247 = v246;
											v248 = and_r(v235, v247);
											v249 = any(&v248);
											if v249 {
												v252 = fla(cx.fp as u64 + 536, 80);
												v253 = ld_u64(((cx.fp as u64 + 536)) as *const u8, iota(0), 80);
												v256 = lda_u8(add64(v253, cat_w(v236, R([vdupq_n_u32(0); 1]))), v248);
												v257 = v256;
												v259 = lda_u64(add64(a0, splat64(280u64 as u64)), v248);
												v266 = bsl_r(v248, ceq_r(v257, and_r((lo::<1, 2>(shrv64(v259, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v236), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v246);
												v269 = v266;
												break 'b38;
											} else {
												v269 = v246;
												break 'b38;
											}
										}
										v270 = v269;
										v271 = and_r(v235, v270);
										v272 = any(&v271);
										if v272 {
											v275 = bsl_r(v271, add_r(v236, splat(1u32 as u32)), v236);
											v276 = bic_r(v271, v228);
											(v235, v236) = (v276, v275);
											continue 'l32;
										} else {
											(v279, v280, v281) = (v229, splat(0u32 as u32), v228);
											break 'b37;
										}
									} else {
										(v279, v280, v281) = (v229, splat(0u32 as u32), v228);
										break 'b37;
									}
								}
								'l37: loop {
									'b45: {
										v282 = any(&v279);
										if v282 {
											v288 = clt_r(v280, splat(2u32 as u32));
											v289 = v288;
											v290 = and_r(v279, v289);
											v291 = lda_u32(v87, v290);
											v294 = and_r(v288, clt_r(v236, v291));
											v295 = and_r(v279, v294);
											v296 = any(&v295);
											if v296 {
												'b52: {
													v299 = ceq_r(v280, splat(1u32 as u32));
													v300 = v299;
													v301 = and_r(v295, v300);
													v302 = lda_u32(v87, v301);
													v304 = and_r(v299, ceq_r(v302, splat(1u32 as u32)));
													v305 = v304;
													v306 = and_r(v295, v305);
													v307 = fla(cx.fp as u64 + 544, 80);
													v308 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
													v310 = and_r(v304, ne64(v308, splat64(0u64 as u64)));
													v311 = v310;
													v312 = and_r(v295, v311);
													v313 = fla(cx.fp as u64 + 552, 80);
													v314 = ld_u32(((cx.fp as u64 + 552)) as *const u8, iota(0), 80);
													v317 = and_r(v310, cne_r(v314, splat(2u32 as u32)));
													v318 = and_r(v295, v317);
													v319 = any(&v318);
													if v319 {
														v322 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
														v324 = lda_u64(add64(a0, splat64(280u64 as u64)), v318);
														v328 = ia90afb1970d08ac2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v318, v322, and_r((lo::<1, 2>(shr64(v324, (0u64 as u32) % 64))), splat(15u32 as u32)));
														v330 = ne64(v328, splat64(0u64 as u64));
														v331 = and_r(v318, v330);
														v332 = any(&v331);
														if v332 {
															'b60: {
																v339 = fla(cx.fp as u64 + 6400, 8);
																v340 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v331, a0, 0u32);
																v341 = fla(cx.fp as u64 + 6656, 8);
																v342 = (l64(v328)[first(&v331)] as u64);
																v344 = eq64(v328, splat64(v342 as u64));
																v345 = bic_r(v331, v344);
																v346 = any(&v345);
																if v346 {
																	i4920286b7489c03d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v331, v328, v340);
																	v350 = fla(cx.fp as u64 + 10240, 8);
																	cpy(at((cx.fp as u64 + 6656), iota(0), 8), at((cx.fp as u64 + 10240), iota(0), 8), &v331, 8);
																	break 'b60;
																} else {
																	i13dea87c4066182e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v331, v342, v340);
																	v354 = fla(cx.fp as u64 + 10240, 8);
																	cpy(at((cx.fp as u64 + 6656), iota(0), 8), at((cx.fp as u64 + 10240), iota(0), 8), &v331, 8);
																	break 'b60;
																}
															}
															cpy(at((cx.fp as u64 + 6400), iota(0), 8), at((cx.fp as u64 + 6656), iota(0), 8), &v331, 8);
															sta_u32(v80, v331, splat(5u32 as u32));
															v359 = add64(a0, splat64(340u64 as u64));
															v361 = add64(v328, splat64(136u64 as u64));
															v362 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
															v364 = sub64(v361, v362);
															sta_u32(v359, v331, (lo::<1, 2>(({ let w0 = l64(v364); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))));
															v368 = ld_u32(((cx.fp as u64 + 6400)) as *const u8, iota(0), 8);
															sta_u32(v72, v331, v368);
															v370 = fla(cx.fp as u64 + 6404, 8);
															v371 = ld_u32(((cx.fp as u64 + 6404)) as *const u8, iota(0), 8);
															sta_u32(v76, v331, v371);
															v373 = orr_r(v281, v331);
															v335 = v373;
															break 'b52;
														} else {
															v335 = v281;
															break 'b52;
														}
													} else {
														v335 = v281;
														break 'b52;
													}
												}
												'b62: {
													v336 = bic_r(v295, v335);
													v337 = any(&v336);
													if v337 {
														v375 = fla(cx.fp as u64 + 8704, 80);
														cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 512), iota(0), 80), &v336, 80);
														v377 = fla(cx.fp as u64 + 8768, 80);
														v378 = cne_r(ld_u8(((cx.fp as u64 + 8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v379 = v378;
														v380 = bic_r(v336, v379);
														v381 = ld_u64(((cx.fp as u64 + 8704)) as *const u8, iota(0), 80);
														v383 = lda_u32(add64(v381, splat64(36u64 as u64)), v380);
														v384 = bsl_r(v380, v383, splat(0u32 as u32));
														(v391, v392, v393) = (v336, splat(0u32 as u32), v335);
														'l61: loop {
															v394 = any(&v391);
															if v394 {
																v397 = clt_r(v392, v384);
																v398 = and_r(v391, v397);
																v399 = any(&v398);
																if v399 {
																	v402 = (words1(v392)[first(&v398)] as u32);
																	v403 = i7bef509ecefe9894(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v398, v50, v402);
																	v405 = lda_u32(add64(v403, splat64(0u64 as u64)), v398);
																	v407 = lda_u32(add64(v403, splat64(4u64 as u64)), v398);
																	v409 = ceq_r(v280, splat(0u32 as u32));
																	v410 = and_r(v398, v409);
																	v411 = bic_r(v398, v409);
																	v412 = ceq_r(v407, splat(2u32 as u32));
																	v413 = v412;
																	v414 = and_r(v410, v413);
																	v415 = lda_u32(v87, v414);
																	v418 = and_r(and_r(v412, cge_r(v405, v415)), splat(1));
																	v419 = ceq_r(v407, splat(0u32 as u32));
																	v420 = v419;
																	v421 = and_r(v411, v420);
																	v422 = lda_u32(v87, v421);
																	v427 = cne_r(bsl_r(v411, and_r(and_r(v419, ceq_r(v405, v422)), splat(1)), v418), R([vdupq_n_u32(0); 1]));
																	(v430, v431, v432) = (v398, splat(0u32 as u32), v427);
																	'l74: loop {
																		'b79: {
																			v433 = any(&v430);
																			if v433 {
																				v444 = lda_u32(v87, v430);
																				v447 = and_r(clt_r(v431, v444), v432);
																				v448 = and_r(v430, v447);
																				v449 = any(&v448);
																				if v449 {
																					v452 = add64(v403, splat64(8u64 as u64));
																					v456 = lda_u16(add64(v452, cat_w(mul_r(splat(2u32 as u32), v431), R([vdupq_n_u32(0); 1]))), v448);
																					v457 = v456;
																					v459 = lda_u64(add64(a0, splat64(280u64 as u64)), v448);
																					v466 = bsl_r(v448, ceq_r(v457, and_r((lo::<1, 2>(shrv64(v459, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v431), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v432);
																					v467 = bic_r(v448, v393);
																					v468 = any(&v467);
																					if v468 {
																						v472 = bsl_r(v467, add_r(v431, splat(1u32 as u32)), v431);
																						(v430, v431, v432) = (v467, v472, v466);
																						continue 'l74;
																					} else {
																						v435 = v466;
																						break 'b79;
																					}
																				} else {
																					v435 = v432;
																					break 'b79;
																				}
																			} else {
																				v435 = v432;
																				break 'b79;
																			}
																		}
																		'b86: {
																			v436 = bic_r(v398, v393);
																			v438 = ceq_r(v435, R([vdupq_n_u32(0); 1]));
																			v439 = and_r(v436, v438);
																			v440 = bic_r(v436, v439);
																			v441 = bic_r(v440, v393);
																			v442 = any(&v441);
																			if v442 {
																				'b87: {
																					v475 = and_r(v441, v409);
																					v476 = any(&v475);
																					if v476 {
																						sta_u32(v80, v475, splat(4u32 as u32));
																						i11fa6c5054427aaa(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v475, a0, v403);
																						v485 = orr_r(v393, v475);
																						v488 = v485;
																						break 'b87;
																					} else {
																						v488 = v393;
																						break 'b87;
																					}
																				}
																				v489 = bic_r(v441, v439);
																				v490 = bic_r(v489, v488);
																				v491 = any(&v490);
																				if v491 {
																					(v495, v496, v497) = (v490, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
																					'l92: loop {
																						'b97: {
																							v498 = any(&v495);
																							if v498 {
																								v516 = lda_u32(v87, v495);
																								v518 = clt_r(v496, v516);
																								v519 = and_r(v495, v518);
																								v520 = any(&v519);
																								if v520 {
																									v523 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																									v524 = (words1(v496)[first(&v519)] as u32);
																									v525 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v519, a0, v524);
																									v527 = i03329aa79067c3ab(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v519, v523, 0u32, v497, v525);
																									v528 = bsl_w(v519, v527, v497);
																									v529 = bic_r(v519, v488);
																									v530 = any(&v529);
																									if v530 {
																										v534 = bsl_r(v529, add_r(v496, splat(1u32 as u32)), v496);
																										(v495, v496, v497) = (v529, v534, v528);
																										continue 'l92;
																									} else {
																										v500 = v528;
																										break 'b97;
																									}
																								} else {
																									v500 = v497;
																									break 'b97;
																								}
																							} else {
																								v500 = v497;
																								break 'b97;
																							}
																						}
																						v501 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																						v502 = (words1(v392)[first(&v490)] as u32);
																						v503 = i647d65eeae57c84d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v490, v501, 0u32, v502, v500);
																						sta_u32(v80, v490, splat(1u32 as u32));
																						sta_u32(add64(a0, splat64(324u64 as u64)), v490, v392);
																						sta_u32(v72, v490, (lo::<1, 2>(shr64(v503, (32u64 as u32) % 64))));
																						v510 = lda_u32(v72, v490);
																						sta_u32(v76, v490, add_r(v510, (lo::<1, 2>(v503))));
																						v514 = orr_r(v488, v490);
																						v479 = v514;
																						break 'b86;
																					}
																				} else {
																					v479 = v488;
																					break 'b86;
																				}
																			} else {
																				v479 = v393;
																				break 'b86;
																			}
																		}
																		v480 = bic_r(v398, v479);
																		v481 = any(&v480);
																		if v481 {
																			v538 = bsl_r(v480, add_r(v392, splat(1u32 as u32)), v392);
																			(v391, v392, v393) = (v480, v538, v479);
																			continue 'l61;
																		} else {
																			v387 = v479;
																			break 'b62;
																		}
																	}
																} else {
																	v387 = v393;
																	break 'b62;
																}
															} else {
																v387 = v393;
																break 'b62;
															}
														}
													} else {
														v387 = v335;
														break 'b62;
													}
												}
												v388 = bic_r(v295, v387);
												v389 = any(&v388);
												if v389 {
													v542 = bsl_r(v388, add_r(v280, splat(1u32 as u32)), v280);
													(v279, v280, v281) = (v388, v542, v387);
													continue 'l37;
												} else {
													v284 = v387;
													break 'b45;
												}
											} else {
												v284 = v281;
												break 'b45;
											}
										} else {
											v284 = v281;
											break 'b45;
										}
									}
									v285 = bic_r(v229, v284);
									v286 = any(&v285);
									if v286 {
										v546 = ceq_r(v236, splat(0u32 as u32));
										v547 = and_r(v285, v546);
										v548 = orr_r(v284, v547);
										v549 = bic_r(v285, v548);
										v550 = any(&v549);
										if v550 {
											v553 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
											v554 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
											(v557, v558, v559) = (v549, v553, v554);
											'l59: loop {
												'b71: {
													v560 = any(&v557);
													if v560 {
														v568 = clt_r(v558, v559);
														v569 = and_r(v557, v568);
														v570 = any(&v569);
														if v570 {
															v574 = R(core::array::from_fn(|r| vshlq_u32(add_r(v558, v559).0[r], vdupq_n_s32(-1))));
															v575 = ibd55144183a5d8d4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v569, a0, v50, v574, v236);
															v577 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v575.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
															v578 = and_r(v569, v577);
															v579 = bic_r(v569, v577);
															v581 = bsl_r(v578, add_r(v574, splat(1u32 as u32)), v558);
															v582 = bsl_r(v579, v574, v559);
															v583 = bic_r(v569, v548);
															(v557, v558, v559) = (v583, v581, v582);
															continue 'l59;
														} else {
															break 'b71;
														}
													} else {
														break 'b71;
													}
												}
												sta_u32(v80, v549, splat(0u32 as u32));
												sta_u32(add64(a0, splat64(336u64 as u64)), v549, v236);
												sta_u32(v72, v549, v558);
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
	} else {
		ic7e020873863d398(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, v44, a1);
		return ;
	}
}

/// `wave_gate_gate_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic42456ec9f01cddb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v19: R<1>;
	let mut v50: R<1>;
	let mut v65: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v105: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v133: R<1>;
	let mut v129: u32;
	let mut v131: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v134: R<1>;
	let mut v137: u32;
	let mut v138: u32;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v168: u32;
	let mut v169: u64;
	let mut v165: bool;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v186: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: u64;
	let mut v190: u32;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: u64;
	let mut v202: u32;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v401: u32;
	let mut v402: u64;
	let mut v404: u32;
	let mut v406: u32;
	let mut v407: u32;
	let mut v409: u32;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v414: u32;
	let mut v415: u64;
	let mut v417: u64;
	let mut v419: u32;
	let mut v420: bool;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v424: u32;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v220: u32;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v224: u32;
	let mut v226: u32;
	let mut v232: u32;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v250: u32;
	let mut v251: u64;
	let mut v253: u32;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v265: u32;
	let mut v267: u32;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v277: u32;
	let mut v278: R<1>;
	let mut v280: u32;
	let mut v283: u64;
	let mut v284: u32;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v301: u32;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v328: u64;
	let mut v329: u32;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v337: u64;
	let mut v338: u32;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v349: u64;
	let mut v347: bool;
	let mut v354: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v366: R<1>;
	let mut v372: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v375: u32;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v383: R<1>;
	let mut v384: u64;
	let mut v387: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v395: u32;
	v19 = k;
	v50 = R([vdupq_n_u32(0); 1]);
	v65 = 0u32;
	v73 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3 as u64)) as *const u32).read_unaligned();
	v77 = (cx.fp as u64 + 7936);
	v78 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v80 = (cx.fp as u64 + 40960);
	{ let f = [(v80 as u64); 16]; core::ptr::copy(f[first(&v19)] as *const u8, (v78 as u64) as *mut u8, 176); }
	{ let f = [(v78 as u64); 16]; core::ptr::copy(f[first(&v19)] as *const u8, (v77 as u64) as *mut u8, 176); }
	v83 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a5, a3, a27);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v87 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a5, a3, v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v73) as u64)).wrapping_mul(4u64)));
			v94 = a2.wrapping_add(((v83.wrapping_mul(v75) as u64)));
			v100 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v101 = a4.wrapping_add(v100);
			v102 = a5.wrapping_add(v100);
			v105 = add_r(splat(a27.wrapping_sub(v87).wrapping_mul(16u32) as u32), a28);
			v110 = (((v101.wrapping_add((((0u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v105, splat(v110 as u32));
			v112 = v111;
			v113 = bic_r(v19, v112);
			v114 = any(&v113);
			if v114 {
				'b8: {
					v117 = (((v102.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v118 = (v117 != 0u32);
					if v118 {
						v133 = splat(if v118 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v129 = (((v102.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v131 = bsl_r(v113, splat(if ((v129 != 0u32)) { u32::MAX } else { 0 }), splat(if v118 { u32::MAX } else { 0 }));
						v133 = v131;
						break 'b8;
					}
				}
				v134 = bsl_r(v113, v133, v111);
				v121 = v134;
				break 'b7;
			} else {
				v121 = v111;
				break 'b7;
			}
		}
		v122 = v121;
		v123 = and_r(v19, v122);
		v124 = bic_r(v19, v123);
		v125 = any(&v124);
		if v125 {
			'b23: {
				'b18: {
					'b13: {
						v137 = (((v94.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v138 = (((v94 as u64)) as *const u32).read_unaligned();
						if ((v138 == 4u32)) {
							break 'b13;
						} else {
							if ((v138 == 3u32)) {
								break 'b13;
							} else {
								(v163, v164) = (v124, v50);
								break 'b18;
							}
						}
					}
					v143 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v124, v77, v143);
					v146 = (((v144.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v150 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v124, v102, 10u32, splat64(((384u32.wrapping_add(4u32.wrapping_mul(v146)) as u64)) as u64));
					v152 = ceq_r(v150, R([vdupq_n_u32(0); 1]));
					v153 = and_r(v124, v152);
					v154 = bic_r(v124, v153);
					v155 = bic_r(v154, v123);
					v156 = any(&v155);
					if v156 {
						v168 = (((v91.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v155, v77, v168);
						(((v169.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
						if ((v138 == 3u32)) {
							break 'b23;
						} else {
							(v163, v164) = (v155, v153);
							break 'b18;
						}
					} else {
						(v163, v164) = (v155, v153);
						break 'b18;
					}
				}
				v165 = any(&v163);
				if v165 {
					v179 = (((v91.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v180 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v163, v77, v179);
					v182 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v183 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v163, v77, v182);
					v184 = v183.wrapping_add(352u64);
					v185 = (((v184 as u64)) as *const u32).read_unaligned();
					v186 = (v185 == 0u32);
					v187 = splat(if v186 { u32::MAX } else { 0 });
					v188 = bic_r(v163, v187);
					v189 = v183.wrapping_add(356u64);
					v190 = (((base_on(&v188, (v189 as u64)) as u64)) as *const u32).read_unaligned();
					v193 = splat(if ((v186 | ((v190 != 0u32)))) { u32::MAX } else { 0 });
					v194 = and_r(v163, v193);
					v195 = orr_r(v164, v194);
					v196 = bic_r(v163, v195);
					v197 = bic_r(v196, v123);
					v198 = any(&v197);
					if v198 {
						'b32: {
							v201 = v183.wrapping_add(324u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v204 = splat(if ((v202 != 0u32)) { u32::MAX } else { 0 });
							v205 = and_r(v197, v204);
							v206 = any(&v205);
							if v206 {
								(((v189 as u64)) as *mut u32).write_unaligned(1u32);
								v210 = orr_r(v195, v205);
								v213 = v210;
								break 'b32;
							} else {
								v213 = v195;
								break 'b32;
							}
						}
						v214 = bic_r(v197, v213);
						v215 = bic_r(v214, v123);
						v216 = any(&v215);
						if v216 {
							'b38: {
								if v216 {
									(v220, v221, v222) = (0u32, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
									'l37: loop {
										'b45: {
											v224 = v137.wrapping_mul(8u32).wrapping_add(v220);
											v226 = (((v180.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
											v232 = (((v180.wrapping_add(((v226.wrapping_add(128u32.wrapping_mul(v224)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v235 = splat(if ((!((v232 != 0u32)))) { u32::MAX } else { 0 });
											v236 = and_r(v215, v235);
											v237 = bic_r(v215, v236);
											v238 = bic_r(v237, v123);
											v239 = any(&v238);
											if v239 {
												'b48: {
													v250 = (((v91.wrapping_add((((2u32.wrapping_add(v220) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v251 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v238, v77, v250);
													v253 = (((v251.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
													v255 = splat(if ((v253 == 810440018u32)) { u32::MAX } else { 0 });
													v256 = and_r(v238, v255);
													v257 = bic_r(v238, v255);
													v258 = any(&v256);
													if v258 {
														v265 = (((v251.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
														v267 = (((v251.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
														v269 = splat(if ((v265 < v267)) { u32::MAX } else { 0 });
														v270 = bic_r(v256, v269);
														v271 = bsl_r(v270, splat(v267 as u32), splat(v265 as u32));
														v274 = v271;
														break 'b48;
													} else {
														v274 = splat(v65 as u32);
														break 'b48;
													}
												}
												v275 = bsl_r(v257, splat(0u32 as u32), v274);
												v277 = (((base_on(&v256, (v251.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
												v278 = bsl_r(v257, splat(0u32 as u32), splat(v277 as u32));
												v280 = 384u32.wrapping_add(8u32.wrapping_mul(v220));
												v283 = v183.wrapping_add(((v280.wrapping_add(4u32) as u64)));
												v284 = (((v283 as u64)) as *const u32).read_unaligned();
												v286 = cgt_r(v278, splat(0u32 as u32));
												v287 = and_r(v238, v286);
												v288 = bsl_r(v287, splat(if true { u32::MAX } else { 0 }), v221);
												v290 = cgt_r(v275, splat(v284 as u32));
												v291 = and_r(v238, v290);
												v292 = bsl_r(v291, splat(if true { u32::MAX } else { 0 }), v222);
												if ((v138 == 2u32)) {
													(((v183.wrapping_add(((v280 as u64))) as u64)) as *mut u32).write_unaligned(v284);
													(((v283 as u64)) as *mut u32).write_unaligned((words1(v275)[last(&v238)] as u32));
													(v261, v262) = (v288, v292);
													break 'b45;
												} else {
													(v261, v262) = (v288, v292);
													break 'b45;
												}
											} else {
												(v261, v262) = (v221, v222);
												break 'b45;
											}
										}
										if v216 {
											v301 = v220.wrapping_add(1u32);
											if v216 {
												if ((v301 < 8u32)) {
													(v220, v221, v222) = (v301, v261, v262);
													continue 'l37;
												} else {
													(v241, v242) = (v261, v262);
													break 'b38;
												}
											} else {
												(v241, v242) = (v261, v262);
												break 'b38;
											}
										} else {
											(v241, v242) = (v261, v262);
											break 'b38;
										}
									}
								} else {
									(v241, v242) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
									break 'b38;
								}
							}
							if v216 {
								if ((v138 == 2u32)) {
									break 'b23;
								} else {
									if v216 {
										'b61: {
											v314 = v241;
											v315 = and_r(v215, v314);
											v316 = any(&v315);
											if v316 {
												(((v189 as u64)) as *mut u32).write_unaligned(2u32);
												v320 = orr_r(v213, v315);
												v323 = v320;
												break 'b61;
											} else {
												v323 = v213;
												break 'b61;
											}
										}
										v324 = bic_r(v215, v323);
										v325 = bic_r(v324, v123);
										v326 = any(&v325);
										if v326 {
											'b68: {
												v328 = v183.wrapping_add(364u64);
												v329 = (((v328 as u64)) as *const u32).read_unaligned();
												v331 = splat(if ((v329 == 1u32)) { u32::MAX } else { 0 });
												v332 = and_r(v325, v331);
												v333 = bic_r(v325, v331);
												v334 = any(&v332);
												if v334 {
													'b69: {
														v337 = v183.wrapping_add(372u64);
														v338 = (((v337 as u64)) as *const u32).read_unaligned();
														(((v337 as u64)) as *mut u32).write_unaligned(0u32);
														v341 = splat(if ((v338 != 0u32)) { u32::MAX } else { 0 });
														v342 = and_r(v332, v341);
														v343 = bic_r(v332, v341);
														v344 = any(&v342);
														if v344 {
															v349 = v183.wrapping_add(368u64);
															(((v349 as u64)) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(v338));
															break 'b69;
														} else {
															break 'b69;
														}
													}
													v354 = any(&v343);
													if v354 {
														(((v328 as u64)) as *mut u32).write_unaligned(2u32);
														break 'b68;
													} else {
														break 'b68;
													}
												} else {
													break 'b68;
												}
											}
											'b76: {
												v347 = any(&v333);
												if v347 {
													(((v328 as u64)) as *mut u32).write_unaligned(0u32);
													v361 = ceq_r(v242, R([vdupq_n_u32(0); 1]));
													v362 = and_r(v333, v361);
													v363 = any(&v362);
													if v363 {
														(((v189 as u64)) as *mut u32).write_unaligned(1u32);
														v372 = orr_r(v323, v362);
														v366 = v372;
														break 'b76;
													} else {
														v366 = v323;
														break 'b76;
													}
												} else {
													v366 = v323;
													break 'b76;
												}
											}
											v367 = bic_r(v325, v366);
											v368 = bic_r(v367, v123);
											v369 = any(&v368);
											if v369 {
												'b81: {
													v375 = (((v184 as u64)) as *const u32).read_unaligned();
													v377 = splat(if ((v375 >= 1024u32)) { u32::MAX } else { 0 });
													v378 = and_r(v368, v377);
													v379 = any(&v378);
													if v379 {
														(((v189 as u64)) as *mut u32).write_unaligned(1u32);
														{ let a = [(v201 as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); let b = bits(&v378); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
														v384 = v102.wrapping_add(360u64);
														(((v384 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 6u32)));
														v387 = orr_r(v366, v378);
														v390 = v387;
														break 'b81;
													} else {
														v390 = v366;
														break 'b81;
													}
												}
												v391 = bic_r(v368, v390);
												v392 = bic_r(v391, v123);
												v393 = any(&v392);
												if v393 {
													v395 = (((v184 as u64)) as *const u32).read_unaligned();
													(((v184 as u64)) as *mut u32).write_unaligned(v395.wrapping_add(1u32));
													break 'b23;
												} else {
													break 'b23;
												}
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
					} else {
						break 'b23;
					}
				} else {
					break 'b23;
				}
			}
			if v125 {
				v401 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v402 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v124, v77, v401);
				v404 = (((v94.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v406 = 320u32.wrapping_add(4u32.wrapping_mul(v404));
				v407 = v406.wrapping_add(4u32);
				v409 = (((v102.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				if ((v407 <= v409)) {
					v414 = (((v91.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v415 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v124, v77, v414);
					v417 = v415.wrapping_add(((v406 as u64)));
					v419 = (((v402.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
					v420 = (v419 != 0u32);
					v421 = splat(if v420 { u32::MAX } else { 0 });
					v422 = and_r(v124, v421);
					v424 = (((base_on(&v422, (v402.wrapping_add(356u64) as u64)) as u64)) as *const u32).read_unaligned();
					v427 = splat(if ((v420 & ((v424 == 0u32)))) { u32::MAX } else { 0 });
					v428 = bic_r(v124, v427);
					(((v417 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v428, splat(0u32 as u32), splat(1u32 as u32)))[last(&v124)] as u32));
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

/// `po_estimate`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic43421a5930406c0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v39: R<2>;
	let mut v48: bool;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v164: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v155: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v166: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v167: R<2>;
	let mut v115: bool;
	let mut v189: R<2>;
	let mut v190: u32;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v207: R<1>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	'b3: {
		v3 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v14 = 0u64;
		v21 = 0u32;
		v22 = i47ffe7b05cb43e34(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, a0, a1, a2);
		(((a6 as u64)) as *mut u32).write_unaligned(3u32);
		v25 = ceq_r(a4, splat(0u32 as u32));
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v26, a5, 65536u64);
			(v32, v33) = (v26, v29);
			break 'b3;
		} else {
			(v32, v33) = (v13, splat64(v14 as u64));
			break 'b3;
		}
	}
	'b7: {
		v34 = bic_r(v3, v32);
		v35 = any(&v34);
		if v35 {
			(v41, v42, v43, v44, v45, v46, v47) = (v34, splat(0u32 as u32), splat64(v14 as u64), splat(v21 as u32), splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			'l6: loop {
				'b12: {
					v48 = any(&v41);
					if v48 {
						v54 = clt_r(v42, v22);
						v57 = and_r(v54, clt_r(v42, splat(16u32 as u32)));
						v58 = and_r(v41, v57);
						v59 = any(&v58);
						if v59 {
							'b19: {
								v65 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v42.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
								v66 = and_r(v58, v65);
								v67 = bic_r(v58, v66);
								v68 = bic_r(v67, v32);
								v69 = any(&v68);
								if v69 {
									'b21: {
										v72 = fla(cx.fp as u64 + 11776, 8);
										v73 = (words1(v42)[first(&v68)] as u32);
										v74 = if34094f45fe0076b(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v68, splat64(a0 as u64), splat64(a1 as u64), a2, v73, v72);
										v75 = fla(cx.fp as u64 + 13056, 24);
										i4eef027a63cfe519(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v68, splat64(a0 as u64), a3, v73, v75);
										v77 = ceq_r(v74, splat(4u32 as u32));
										v79 = orr_r(v77, ceq_r(v74, splat(5u32 as u32)));
										v80 = v79;
										v81 = and_r(v68, v80);
										v82 = any(&v81);
										if v82 {
											v93 = ld64n((cx.fp as u64 + 11776) as u64);
											v94 = fla(cx.fp as u64 + 12288, 8);
											v95 = (words1(v42)[first(&v81)] as u32);
											v96 = i7181eebecdd9c02e(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v81, splat64(a0 as u64), a3, v95, v93, v94);
											v97 = bsl_r(v81, v96, v79);
											v100 = v97;
											break 'b21;
										} else {
											v100 = v79;
											break 'b21;
										}
									}
									'b31: {
										v101 = v100;
										v102 = and_r(v68, v101);
										v103 = bic_r(v68, v101);
										v104 = any(&v102);
										if v104 {
											v106 = fla(cx.fp as u64 + 12288, 8);
											v107 = ld64n((cx.fp as u64 + 12288) as u64);
											v108 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v102, v107, 65536u64);
											v109 = bsl_w(v102, v108, v43);
											v110 = bsl_r(v102, splat(1u32 as u32), v44);
											(v113, v114) = (v109, v110);
											break 'b31;
										} else {
											(v113, v114) = (v43, v44);
											break 'b31;
										}
									}
									'b39: {
										v115 = any(&v103);
										if v115 {
											'b42: {
												v117 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 24);
												v119 = eq64(v117, splat64(0u64 as u64));
												v120 = and_r(v103, v119);
												v121 = bic_r(v103, v119);
												v122 = any(&v120);
												if v122 {
													v136 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v120, a5, 65536u64);
													v137 = bsl_w(v120, v136, v113);
													v138 = bsl_r(v120, splat(4u32 as u32), v114);
													(v141, v142) = (v137, v138);
													break 'b42;
												} else {
													(v141, v142) = (v113, v114);
													break 'b42;
												}
											}
											v143 = any(&v121);
											if v143 {
												v145 = fla(cx.fp as u64 + 13072, 24);
												v146 = ld_u64(((cx.fp as u64 + 13072)) as *const u8, iota(0), 24);
												v147 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v121, v146, 65536u64);
												v148 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 24);
												v150 = bsl_w(v121, bsl_w(v121, { let w0 = l64(v147); let w1 = l64(v148); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v141);
												v151 = bsl_r(v121, splat(2u32 as u32), v142);
												(v125, v126) = (v150, v151);
												break 'b39;
											} else {
												(v125, v126) = (v141, v142);
												break 'b39;
											}
										} else {
											(v125, v126) = (v113, v114);
											break 'b39;
										}
									}
									v127 = ceq_r(v45, splat(4294967295u32 as u32));
									v130 = orr_r(v127, lt64(v125, v46));
									v131 = and_r(v68, v130);
									v132 = bsl_w(v131, v125, v46);
									v133 = bsl_r(v131, v126, v47);
									v134 = bsl_r(v131, v42, v45);
									(v85, v86, v87, v88, v89) = (v125, v126, v134, v132, v133);
									break 'b19;
								} else {
									(v85, v86, v87, v88, v89) = (v43, v44, v45, v46, v47);
									break 'b19;
								}
							}
							v90 = bic_r(v58, v32);
							v91 = any(&v90);
							if v91 {
								v155 = bsl_r(v90, add_r(v42, splat(1u32 as u32)), v42);
								(v41, v42, v43, v44, v45, v46, v47) = (v90, v155, v85, v86, v87, v88, v89);
								continue 'l6;
							} else {
								(v50, v51, v52) = (v88, v89, v87);
								break 'b12;
							}
						} else {
							(v50, v51, v52) = (v46, v47, v45);
							break 'b12;
						}
					} else {
						(v50, v51, v52) = (v46, v47, v45);
						break 'b12;
					}
				}
				if v35 {
					(((a6 as u64)) as *mut u32).write_unaligned((words1(v51)[last(&v34)] as u32));
					(v161, v162, v163) = (v34, splat(0u32 as u32), v50);
					'l20: loop {
						'b30: {
							v164 = any(&v161);
							if v164 {
								v169 = clt_r(v162, v22);
								v172 = and_r(v169, clt_r(v162, splat(16u32 as u32)));
								v173 = and_r(v161, v172);
								v174 = any(&v173);
								if v174 {
									'b36: {
										v179 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v162.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
										v182 = orr_r(v179, ceq_r(v162, v52));
										v183 = and_r(v173, v182);
										v184 = bic_r(v173, v183);
										v185 = bic_r(v184, v32);
										v186 = any(&v185);
										if v186 {
											v189 = fla(cx.fp as u64 + 11776, 24);
											v190 = (words1(v162)[first(&v185)] as u32);
											i4eef027a63cfe519(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v185, splat64(a0 as u64), a3, v190, v189);
											v192 = fla(cx.fp as u64 + 11784, 24);
											v193 = ld_u64(((cx.fp as u64 + 11784)) as *const u8, iota(0), 24);
											v195 = lt64(splat64(1u64 as u64), v193);
											v196 = bic_r(v185, v195);
											v197 = bsl_w(v196, splat64(1u64 as u64), v193);
											v199 = bsl_w(v185, bsl_w(v185, { let w0 = l64(v163); let w1 = l64(v197); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v163);
											v202 = v199;
											break 'b36;
										} else {
											v202 = v163;
											break 'b36;
										}
									}
									v203 = bic_r(v173, v32);
									v204 = any(&v203);
									if v204 {
										v207 = bsl_r(v203, add_r(v162, splat(1u32 as u32)), v162);
										(v161, v162, v163) = (v203, v207, v202);
										continue 'l20;
									} else {
										v166 = v202;
										break 'b30;
									}
								} else {
									v166 = v163;
									break 'b30;
								}
							} else {
								v166 = v163;
								break 'b30;
							}
						}
						v167 = bsl_w(v34, v166, v33);
						v39 = v167;
						break 'b7;
					}
				} else {
					v39 = v33;
					break 'b7;
				}
			}
		} else {
			v39 = v33;
			break 'b7;
		}
	}
	return v39;
}

/// `wv_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic45509d417e7e06d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v10: i64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a5), 1);
		v17 = ceq_r(v15, splat(2u32 as u32));
		v18 = and_r(v1, v17);
		v19 = bic_r(v1, v17);
		v20 = any(&v18);
		if v20 {
			v22 = add_r(a5, splat(4u32 as u32));
			v25 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v22), 1);
			v26 = i10a67b5a1ad8fb21(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1, a2, a3, a4, v25);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v19);
		if v30 {
			v32 = add_r(a5, splat(8u32 as u32));
			v35 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v32), 1);
			v36 = cat_w(v35, R([vdupq_n_u32(0); 1]));
			v37 = add_r(a5, splat(12u32 as u32));
			v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v37), 1);
			v45 = bsl_w(v19, orr_r(v36, shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v29);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v29;
			break 'b6;
		}
	}
	return v48;
}

/// `merge_enc_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic491a885103598ef(cx: Cx) {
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
	i259a8735ac07554f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4aebf71c84fe24f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i279bf6110dc6d56c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_xpasses_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4c14d2f6963fdd7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v79: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: u64;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v167: R<1>;
	let mut v154: u64;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v163: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v43 = 0u32;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		(v65, v66) = (v60, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v67 = any(&v65);
				if v67 {
					v71 = clt_r(v66, splat(v45 as u32));
					v72 = and_r(v65, v71);
					v73 = any(&v72);
					if v73 {
						'b13: {
							v79 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v81 = mul64(cat_w(v79, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v82 = add64(splat64(a4 as u64), v81);
							v83 = add64(splat64(a5 as u64), v81);
							v86 = ((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
							v87 = add64(v82, splat64(v86 as u64));
							v88 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v86 as u64))) as *const u8, ix_on(v72, v79), 4);
							v89 = ceq_r(v88, splat(0u32 as u32));
							v90 = v89;
							v91 = bic_r(v72, v90);
							v92 = any(&v91);
							if v92 {
								v96 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v91, v79), 4);
								v97 = cne_r(v96, splat(0u32 as u32));
								v98 = v97;
								v99 = bic_r(v91, v98);
								v101 = ld_u32(base_on(&v99, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v99, v79), 4);
								v104 = bsl_r(v91, orr_r(v97, cne_r(v101, splat(0u32 as u32))), v89);
								v107 = v104;
								break 'b13;
							} else {
								v107 = v89;
								break 'b13;
							}
						}
						'b16: {
							v108 = v107;
							v109 = and_r(v72, v108);
							v110 = any(&v109);
							if v110 {
								v112 = (l64(v82)[first(&v109)] as u64);
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v112, a3, 0u32);
								v116 = v109;
								break 'b16;
							} else {
								v116 = v35;
								break 'b16;
							}
						}
						'b21: {
							v117 = bic_r(v72, v116);
							v118 = bic_r(v117, v59);
							v119 = any(&v118);
							if v119 {
								'b22: {
									v124 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v66, splat(v48 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v127 = add64(splat64(a2 as u64), cat_w(mul_r(v66, splat(v50 as u32)), R([vdupq_n_u32(0); 1])));
									v128 = (l64(v124)[first(&v118)] as u64);
									v129 = (l64(v127)[first(&v118)] as u64);
									v130 = (l64(v82)[first(&v118)] as u64);
									v131 = (l64(v83)[first(&v118)] as u64);
									v132 = i7153b34d4383d638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v51, v128, v129, a3, v130, v131);
									v133 = v132;
									v134 = bic_r(v118, v133);
									{ let i = words1(v79); stj_u32(v118, bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v86 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v137 = and_r(v118, v133);
									v138 = any(&v137);
									if v138 {
										v146 = ((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
										v147 = add64(v82, splat64(v146 as u64));
										v148 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v146 as u64))) as *const u8, ix_on(v137, v79), 4);
										{ let i = words1(v79); stj_u32(v137, add_r(v148, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v146 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b22;
									} else {
										break 'b22;
									}
								}
								'b27: {
									if v138 {
										v154 = (l64(v124)[first(&v137)] as u64);
										v155 = (l64(v127)[first(&v137)] as u64);
										v156 = (l64(v82)[first(&v137)] as u64);
										v157 = (l64(v83)[first(&v137)] as u64);
										v158 = i68f2b0d2edb720ed(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v51, v154, v155, a3, v156, v157);
										v161 = v158;
										break 'b27;
									} else {
										v161 = splat(v43 as u32);
										break 'b27;
									}
								}
								v163 = (words1(bsl_r(v134, splat(0u32 as u32), v161))[first(&v118)] as u32);
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v130, a3, v163);
								break 'b21;
							} else {
								break 'b21;
							}
						}
						v141 = bic_r(v72, v59);
						v142 = any(&v141);
						if v142 {
							v167 = bsl_r(v141, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66) = (v141, v167);
							continue 'l3;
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
			if v61 {
				i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4ce09ef4e4ca123(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = i658c0d836a1addb8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
		v15 = i41270c76119fd6b6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
		v20 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v15, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), splat(v13 as u32)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return and_r(v20, splat64(v30 as u64));
}

