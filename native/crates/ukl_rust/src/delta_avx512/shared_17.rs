//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `probe_open_within`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36f65d7344bee9dd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v9: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<2>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v129: bool;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v259: u32;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v262: bool;
	let mut v157: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v275: R<2>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v290: R<2>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v302: u32;
	let mut v303: R<1>;
	let mut v184: bool;
	let mut v304: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v306: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v186: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v322: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v329: R<2>;
	let mut v331: u64;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v213: bool;
	let mut v341: u32;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v361: bool;
	let mut v476: u32;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v368: R<1>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v373: R<2>;
	let mut v376: R<1>;
	let mut v384: R<2>;
	let mut v388: R<1>;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v394: R<2>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v412: R<1>;
	let mut v414: R<2>;
	let mut v416: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v452: R<1>;
	let mut v454: R<2>;
	let mut v456: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	'b4: {
		v9 = k;
		v36 = add64(a0, splat64(352u64 as u64));
		v37 = lda_u32(v36, v9);
		v39 = ceq_r(v37, splat(4294967295u32 as u32));
		v40 = and_r(v9, v39);
		v41 = bic_r(v9, v40);
		v42 = any(&v41);
		if v42 {
			v45 = lda_u32(add64(a0, splat64(304u64 as u64)), v41);
			(v50, v51) = (v41, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v52 = any(&v50);
					if v52 {
						'b10: {
							v76 = clt_r(v51, v45);
							v77 = v76;
							v78 = and_r(v50, v77);
							v80 = lda_u32(add64(a1, splat64(56u64 as u64)), v78);
							v82 = and_r(v76, clt_r(v51, v80));
							v83 = v82;
							v84 = and_r(v50, v83);
							v85 = any(&v84);
							if v85 {
								v89 = lda_u64(add64(a1, splat64(24u64 as u64)), v84);
								v92 = lda_u8(add64(v89, cat_w(v51, R([vdupq_n_u32(0); 1]))), v84);
								v93 = v92;
								v95 = lda_u64(add64(a0, splat64(280u64 as u64)), v84);
								v102 = bsl_r(v84, ceq_r(v93, and_r((lo::<1, 2>(shrv64(v95, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v51), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v82);
								v105 = v102;
								break 'b10;
							} else {
								v105 = v82;
								break 'b10;
							}
						}
						v106 = v105;
						v107 = and_r(v50, v106);
						v108 = any(&v107);
						if v108 {
							v111 = bsl_r(v107, add_r(v51, splat(1u32 as u32)), v51);
							v112 = bic_r(v107, v40);
							(v50, v51) = (v112, v111);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b16: {
					v54 = ceq_r(v51, v45);
					v55 = v54;
					v56 = and_r(v41, v55);
					v58 = lda_u32(add64(a1, splat64(56u64 as u64)), v56);
					v60 = and_r(v54, clt_r(v45, v58));
					v61 = v60;
					v62 = and_r(v41, v61);
					v64 = lda_u64(add64(a1, splat64(24u64 as u64)), v62);
					v67 = lda_u8_o(add64(v64, cat_w(v45, R([vdupq_n_u32(0); 1]))), v62);
					v68 = v67;
					v69 = lda_u32(v36, v62);
					v72 = and_r(v60, ceq_r(v68, v69));
					v73 = and_r(v41, v72);
					v74 = any(&v73);
					if v74 {
						v116 = lda_u32(add64(a1, splat64(44u64 as u64)), v73);
						v117 = add64(a1, splat64(48u64 as u64));
						v118 = lda_u32(v117, v73);
						(v126, v127, v128) = (v73, v116, v118);
						'l15: loop {
							'b23: {
								v129 = any(&v126);
								if v129 {
									v136 = clt_r(v127, v128);
									v137 = and_r(v126, v136);
									v138 = any(&v137);
									if v138 {
										v142 = R(core::array::from_fn(|r| vshlq_u32(add_r(v127, v128).0[r], vdupq_n_s32(-1))));
										v143 = ic6071ab2549f1eaf(cx, fp.wrapping_add(6144), v137, a0, a1, v142, v45);
										v145 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v143.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v146 = and_r(v137, v145);
										v147 = bic_r(v137, v145);
										v149 = bsl_r(v146, add_r(v142, splat(1u32 as u32)), v127);
										v150 = bsl_r(v147, v142, v128);
										v151 = bic_r(v137, v40);
										(v126, v127, v128) = (v151, v149, v150);
										continue 'l15;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							}
							v131 = bic_r(v73, v40);
							v132 = lda_u32(v117, v131);
							v133 = bsl_r(v131, v132, v128);
							(v154, v155, v156) = (v131, v127, v133);
							'l25: loop {
								'b35: {
									v157 = any(&v154);
									if v157 {
										v163 = clt_r(v155, v156);
										v164 = and_r(v154, v163);
										v165 = any(&v164);
										if v165 {
											v169 = R(core::array::from_fn(|r| vshlq_u32(add_r(v155, v156).0[r], vdupq_n_s32(-1))));
											v170 = ic6071ab2549f1eaf(cx, fp.wrapping_add(6144), v164, a0, a1, v169, v45);
											v172 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v170.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v173 = and_r(v164, v172);
											v174 = bic_r(v164, v172);
											v176 = bsl_r(v173, add_r(v169, splat(1u32 as u32)), v155);
											v177 = bsl_r(v174, v169, v156);
											v178 = bic_r(v164, v40);
											(v154, v155, v156) = (v178, v176, v177);
											continue 'l25;
										} else {
											break 'b35;
										}
									} else {
										break 'b35;
									}
								}
								v159 = bsl_r(v131, v127, v155);
								v160 = bsl_r(v131, v155, v156);
								(v181, v182, v183) = (v131, v159, v160);
								'l38: loop {
									'b46: {
										v184 = any(&v181);
										if v184 {
											v189 = clt_r(v182, v183);
											v190 = and_r(v181, v189);
											v191 = any(&v190);
											if v191 {
												v195 = R(core::array::from_fn(|r| vshlq_u32(add_r(v182, v183).0[r], vdupq_n_s32(-1))));
												v196 = lda_u32(v36, v190);
												v197 = i48914bcf376cec16(cx, fp.wrapping_add(6144), v190, a1, v195, v196);
												v199 = lda_u64(add64(a0, splat64(360u64 as u64)), v190);
												v201 = lt64s(v197, v199);
												v202 = and_r(v190, v201);
												v203 = bic_r(v190, v201);
												v205 = bsl_r(v202, add_r(v195, splat(1u32 as u32)), v182);
												v206 = bsl_r(v203, v195, v183);
												v207 = bic_r(v190, v40);
												(v181, v182, v183) = (v207, v205, v206);
												continue 'l38;
											} else {
												break 'b46;
											}
										} else {
											break 'b46;
										}
									}
									v186 = bsl_r(v131, v155, v183);
									(v210, v211, v212) = (v131, v182, v186);
									'l50: loop {
										'b62: {
											v213 = any(&v210);
											if v213 {
												v227 = clt_r(v211, v212);
												v228 = and_r(v210, v227);
												v229 = any(&v228);
												if v229 {
													v233 = R(core::array::from_fn(|r| vshlq_u32(add_r(v211, v212).0[r], vdupq_n_s32(-1))));
													v234 = lda_u32(v36, v228);
													v235 = i48914bcf376cec16(cx, fp.wrapping_add(6144), v228, a1, v233, v234);
													v237 = lda_u64(add64(a0, splat64(368u64 as u64)), v228);
													v239 = ge64s(v237, v235);
													v240 = and_r(v228, v239);
													v241 = bic_r(v228, v239);
													v243 = bsl_r(v240, add_r(v233, splat(1u32 as u32)), v211);
													v244 = bsl_r(v241, v233, v212);
													v245 = bic_r(v228, v40);
													(v210, v211, v212) = (v245, v243, v244);
													continue 'l50;
												} else {
													break 'b62;
												}
											} else {
												break 'b62;
											}
										}
										sta_u32(add64(a0, splat64(320u64 as u64)), v131, splat(0u32 as u32));
										sta_u32(add64(a0, splat64(336u64 as u64)), v131, v45);
										sta_u32(add64(a0, splat64(328u64 as u64)), v131, v182);
										sta_u32(add64(a0, splat64(332u64 as u64)), v131, v211);
										v223 = bsl_r(v131, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										v224 = orr_r(v40, v131);
										(v121, v122) = (v224, v223);
										break 'b16;
									}
								}
							}
						}
					} else {
						(v121, v122) = (v40, splat(if false { u32::MAX } else { 0 }));
						break 'b16;
					}
				}
				v123 = bic_r(v41, v121);
				v124 = any(&v123);
				if v124 {
					v249 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v123), R([vdupq_n_u32(0); 1]));
					v250 = v249;
					v251 = bic_r(v123, v250);
					v252 = lda_u64(a1, v251);
					v254 = lda_u32_o(add64(v252, splat64(36u64 as u64)), v251);
					v255 = bsl_r(v251, v254, splat(0u32 as u32));
					(v258, v259, v260, v261) = (v123, 0u32, v121, v122);
					'l24: loop {
						'b32: {
							v262 = any(&v258);
							if v262 {
								v270 = clt_r(splat(v259 as u32), v255);
								v271 = and_r(v258, v270);
								v272 = any(&v271);
								if v272 {
									'b39: {
										v275 = ia753f02077f7267c(cx, fp.wrapping_add(6144), v271, a1, v259);
										v277 = lda_u32(add64(v275, splat64(4u64 as u64)), v271);
										v278 = ceq_r(v277, splat(2u32 as u32));
										v279 = v278;
										v280 = and_r(v271, v279);
										v282 = lda_u32(add64(v275, splat64(0u64 as u64)), v280);
										v284 = and_r(v278, cgt_r(v282, v45));
										v285 = v284;
										v286 = and_r(v271, v285);
										v287 = any(&v286);
										if v287 {
											v290 = add64(v275, splat64(8u64 as u64));
											v294 = lda_u16(add64(v290, cat_w(mul_r(splat(2u32 as u32), v45), R([vdupq_n_u32(0); 1]))), v286);
											v295 = v294;
											v296 = lda_u32(v36, v286);
											v298 = bsl_r(v286, ceq_r(v295, v296), v284);
											(v301, v302, v303) = (v271, 0u32, v298);
											break 'b39;
										} else {
											(v301, v302, v303) = (v271, 0u32, v284);
											break 'b39;
										}
									}
									'l39: loop {
										'b49: {
											v304 = any(&v301);
											if v304 {
												v317 = and_r(clt_r(splat(v302 as u32), v45), v303);
												v318 = and_r(v301, v317);
												v319 = any(&v318);
												if v319 {
													v322 = add64(v275, splat64(8u64 as u64));
													v326 = lda_u16(add64(v322, splat64(((2u32.wrapping_mul(v302) as u64)) as u64)), v318);
													v327 = v326;
													v329 = lda_u64(add64(a0, splat64(280u64 as u64)), v318);
													v331 = (4u32.wrapping_mul(v302) as u64);
													v336 = bsl_r(v318, ceq_r(v327, and_r((lo::<1, 2>(shr64(v329, (v331 as u32) % 64))), splat(15u32 as u32))), v303);
													v337 = bic_r(v318, v260);
													v338 = any(&v337);
													if v338 {
														v341 = v302.wrapping_add(1u32);
														(v301, v302, v303) = (v337, v341, v336);
														continue 'l39;
													} else {
														v306 = v336;
														break 'b49;
													}
												} else {
													v306 = v303;
													break 'b49;
												}
											} else {
												v306 = v303;
												break 'b49;
											}
										}
										'b59: {
											v307 = bic_r(v271, v260);
											v309 = ceq_r(v306, R([vdupq_n_u32(0); 1]));
											v310 = and_r(v307, v309);
											v311 = bic_r(v307, v310);
											v312 = bic_r(v311, v260);
											v313 = any(&v312);
											if v313 {
												'b63: {
													sta_u32(add64(a0, splat64(320u64 as u64)), v312, splat(4u32 as u32));
													v347 = cne_r(v45, splat(0u32 as u32));
													v348 = and_r(v312, v347);
													v349 = bic_r(v312, v347);
													v350 = any(&v348);
													if v350 {
														if7606612079b7a6e(cx, fp.wrapping_add(6144), v348, a0, v275);
														break 'b63;
													} else {
														break 'b63;
													}
												}
												'b68: {
													v361 = any(&v349);
													if v361 {
														v363 = lda_u64(a1, v349);
														v364 = v275;
														v366 = sub64(v364, v363);
														v368 = lo::<1, 2>(({ let w0 = l64(v366); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }));
														v369 = add64(a0, splat64(340u64 as u64));
														v370 = add_r(v368, splat(40u32 as u32));
														v373 = cat_w(and_r(v370, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
														v376 = lda_u32(add64(v363, cat_w(v370, R([vdupq_n_u32(0); 1]))), v349);
														sta_u32(v369, v349, (lo::<1, 2>(add64(v373, mul64(sx64(v376), splat64((4i64 as i64) as u64))))));
														sta_u32(add64(a0, splat64(328u64 as u64)), v349, splat(0u32 as u32));
														v384 = add64(a0, splat64(332u64 as u64));
														v388 = lda_u32(add64(v363, cat_w(add_r(v370, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v349);
														sta_u32(v384, v349, v388);
														break 'b68;
													} else {
														break 'b68;
													}
												}
												v392 = add64(a0, splat64(328u64 as u64));
												v393 = lda_u32(v392, v312);
												v394 = add64(a0, splat64(332u64 as u64));
												v395 = lda_u32(v394, v312);
												v396 = lda_u32(v394, v312);
												(v398, v399, v400) = (v312, v393, v395);
												'l69: loop {
													'b74: {
														v401 = any(&v398);
														if v401 {
															v406 = clt_r(v399, v400);
															v407 = and_r(v398, v406);
															v408 = any(&v407);
															if v408 {
																v412 = R(core::array::from_fn(|r| vshlq_u32(add_r(v399, v400).0[r], vdupq_n_s32(-1))));
																v414 = lda_u64(add64(a0, splat64(184u64 as u64)), v407);
																v416 = lda_u32(add64(a0, splat64(340u64 as u64)), v407);
																v421 = lda_u32(add64(v414, cat_w(add_r(v416, mul_r(splat(4u32 as u32), v412)), R([vdupq_n_u32(0); 1]))), v407);
																v422 = lda_u32(v36, v407);
																v423 = i48914bcf376cec16(cx, fp.wrapping_add(6144), v407, a1, v421, v422);
																v425 = lda_u64(add64(a0, splat64(360u64 as u64)), v407);
																v427 = lt64s(v423, v425);
																v428 = and_r(v407, v427);
																v429 = bic_r(v407, v427);
																v431 = bsl_r(v428, add_r(v412, splat(1u32 as u32)), v399);
																v432 = bsl_r(v429, v412, v400);
																v433 = bic_r(v407, v260);
																(v398, v399, v400) = (v433, v431, v432);
																continue 'l69;
															} else {
																break 'b74;
															}
														} else {
															break 'b74;
														}
													}
													sta_u32(v392, v312, v399);
													(v436, v437, v438) = (v312, v399, v396);
													'l75: loop {
														'b80: {
															v439 = any(&v436);
															if v439 {
																v446 = clt_r(v437, v438);
																v447 = and_r(v436, v446);
																v448 = any(&v447);
																if v448 {
																	v452 = R(core::array::from_fn(|r| vshlq_u32(add_r(v437, v438).0[r], vdupq_n_s32(-1))));
																	v454 = lda_u64(add64(a0, splat64(184u64 as u64)), v447);
																	v456 = lda_u32(add64(a0, splat64(340u64 as u64)), v447);
																	v461 = lda_u32(add64(v454, cat_w(add_r(v456, mul_r(splat(4u32 as u32), v452)), R([vdupq_n_u32(0); 1]))), v447);
																	v462 = lda_u32(v36, v447);
																	v463 = i48914bcf376cec16(cx, fp.wrapping_add(6144), v447, a1, v461, v462);
																	v465 = lda_u64(add64(a0, splat64(368u64 as u64)), v447);
																	v467 = ge64s(v465, v463);
																	v468 = and_r(v447, v467);
																	v469 = bic_r(v447, v467);
																	v471 = bsl_r(v468, add_r(v452, splat(1u32 as u32)), v437);
																	v472 = bsl_r(v469, v452, v438);
																	v473 = bic_r(v447, v260);
																	(v436, v437, v438) = (v473, v471, v472);
																	continue 'l75;
																} else {
																	break 'b80;
																}
															} else {
																break 'b80;
															}
														}
														sta_u32(v394, v312, v437);
														v442 = bsl_r(v312, splat(if true { u32::MAX } else { 0 }), v261);
														v443 = orr_r(v260, v312);
														(v353, v354) = (v443, v442);
														break 'b59;
													}
												}
											} else {
												(v353, v354) = (v260, v261);
												break 'b59;
											}
										}
										v355 = bic_r(v271, v353);
										v356 = any(&v355);
										if v356 {
											v476 = v259.wrapping_add(1u32);
											(v258, v259, v260, v261) = (v355, v476, v353, v354);
											continue 'l24;
										} else {
											(v264, v265) = (v353, v354);
											break 'b32;
										}
									}
								} else {
									(v264, v265) = (v260, v261);
									break 'b32;
								}
							} else {
								(v264, v265) = (v260, v261);
								break 'b32;
							}
						}
						v266 = bic_r(v123, v264);
						v267 = bsl_r(v266, splat(if false { u32::MAX } else { 0 }), v265);
						v48 = v267;
						break 'b4;
					}
				} else {
					v48 = v122;
					break 'b4;
				}
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v48;
}

/// `kill_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36fb50211fde5405(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v21: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	v1 = k;
	v9 = and_r(a2, splat(((!63u32)) as u32));
	v10 = add_r(v9, splat(64u32 as u32));
	v12 = clt_r(v10, a1);
	v13 = bic_r(v1, v12);
	v14 = bsl_r(v13, a1, v10);
	(v16, v17, v18) = (v1, v9, v9);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(v17, v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					'b9: {
						v29 = cne_r(v17, a2);
						v30 = v29;
						v31 = and_r(v25, v30);
						v32 = any(&v31);
						if v32 {
							v35 = i68222e4c17e4ecbf(cx, fp.wrapping_add(2560), v31, a0, v17, a2);
							v36 = bsl_r(v31, v35, v29);
							v39 = v36;
							break 'b9;
						} else {
							v39 = v29;
							break 'b9;
						}
					}
					v40 = v39;
					v41 = bic_r(v25, v40);
					v44 = bsl_r(v25, add_r(v18, bsl_r(v41, splat(0u32 as u32), splat(1u32 as u32))), v18);
					if v26 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18) = (v25, v46, v44);
						continue 'l1;
					} else {
						v21 = v44;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `text_ascii`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37774d433a6c6179(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v30: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v56: R<1>;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v6 = 0u32;
		v10 = (l64(a0)[first(&v0) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add_r(a1, splat(a3 as u32));
			v18 = clt_r(v16, a2);
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, a2, v16);
			(v26, v27, v28, v29) = (v0, a1, splat(v6 as u32), v5);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v38 = clt_r(v27, v20);
						v39 = and_r(v26, v38);
						v40 = any(&v39);
						if v40 {
							v45 = lda_u8(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 1]))), v39);
							v48 = cge_r(v45, splat(128u32 as u32));
							v49 = and_r(v39, v48);
							v50 = bsl_r(v49, splat(4294967295u32 as u32), v28);
							v51 = orr_r(v29, v49);
							v52 = bic_r(v39, v51);
							v53 = any(&v52);
							if v53 {
								v56 = add_r(v27, splat(1u32 as u32));
								(v26, v27, v28, v29) = (v52, v56, v50, v51);
								continue 'l3;
							} else {
								(v32, v33) = (v51, v50);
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
				v34 = bic_r(v0, v32);
				v35 = bsl_r(v34, v20, v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v22 = id0dc5007ec883faa(cx, fp.wrapping_add(0), v0, v10, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `own_print`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i378fbf848faadd23(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v22: R<2>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v47: u32;
	v2 = k;
	v15 = lda_u32_o(add64(a2, cat_w(add_r(a3, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
	(v17, v18, v19) = (v2, 0u32, splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v27 = clt_r(splat(v18 as u32), v15);
				v28 = and_r(v17, v27);
				v29 = any(&v28);
				if v29 {
					v34 = add64(add64(a2, cat_w(a3, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
					v38 = lda_u16(add64(v34, splat64(((2u32.wrapping_mul(v18) as u64)) as u64)), v28);
					v40 = i1b1ab8797cf335db(cx, fp.wrapping_add(10240), v28, a0, a1, v38);
					v44 = bsl_w(v28, mul64(eor_r(v19, v40), splat64(15485907386658061715u64 as u64)), v19);
					if v29 {
						v47 = v18.wrapping_add(1u32);
						(v17, v18, v19) = (v28, v47, v44);
						continue 'l1;
					} else {
						v22 = v44;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return (lo::<1, 2>(shr64(v22, (56u64 as u32) % 64)));
	}
}

/// `wave_semi_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37b78372535b6bd5(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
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
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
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
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v7);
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
				v65 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v57, v63);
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
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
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
								v140 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v57, v85, v147);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37c35e2594783700(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	v0 = k;
	v7 = add_r(a3, a4);
	v8 = add_r(a3, splat(1u32 as u32));
	v10 = clt_r(v7, v8);
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, v8);
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, v8);
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, v8);
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i382922e875a3eaf7(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v67: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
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
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v183: u64;
	let mut v188: R<1>;
	let mut v189: u32;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v193: R<1>;
	let mut v209: u32;
	let mut v210: bool;
	let mut v194: u32;
	let mut v195: u64;
	let mut v197: u32;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v213: bool;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v232: u64;
	let mut v233: bool;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v225: u32;
	let mut v245: u32;
	let mut v246: u64;
	let mut v248: u32;
	let mut v249: bool;
	let mut v253: u32;
	let mut v254: bool;
	let mut v257: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v264: R<1>;
	let mut v268: R<1>;
	let mut v269: u32;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v273: u32;
	let mut v275: u32;
	let mut v281: u32;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v297: R<1>;
	let mut v302: u32;
	let mut v303: u64;
	let mut v305: u32;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v330: R<1>;
	let mut v331: u32;
	let mut v332: R<1>;
	let mut v779: u32;
	let mut v780: R<2>;
	let mut v782: R<2>;
	let mut v315: u32;
	let mut v317: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v333: bool;
	let mut v786: R<1>;
	let mut v787: u32;
	let mut v788: R<1>;
	let mut v320: u32;
	let mut v341: u32;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v335: R<1>;
	let mut v789: bool;
	let mut v940: R<1>;
	let mut v941: u32;
	let mut v942: R<1>;
	let mut v348: u32;
	let mut v354: u32;
	let mut v355: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: bool;
	let mut v791: R<1>;
	let mut v943: bool;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v805: u32;
	let mut v806: bool;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: bool;
	let mut v945: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v423: bool;
	let mut v809: u32;
	let mut v816: u32;
	let mut v819: R<1>;
	let mut v822: R<1>;
	let mut v843: u32;
	let mut v844: u64;
	let mut v845: u32;
	let mut v846: u32;
	let mut v850: R<2>;
	let mut v953: u32;
	let mut v954: bool;
	let mut v369: u32;
	let mut v375: u32;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: bool;
	let mut v854: R<1>;
	let mut v855: u32;
	let mut v856: R<1>;
	let mut v857: R<2>;
	let mut v962: R<1>;
	let mut v958: bool;
	let mut v960: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v425: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v431: u32;
	let mut v433: u32;
	let mut v434: u32;
	let mut v448: R<1>;
	let mut v449: u32;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v827: u32;
	let mut v829: R<1>;
	let mut v832: R<1>;
	let mut v858: bool;
	let mut v930: u32;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: bool;
	let mut v994: u32;
	let mut v995: R<2>;
	let mut v997: R<2>;
	let mut v390: u32;
	let mut v391: u64;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v399: R<1>;
	let mut v452: bool;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: bool;
	let mut v970: u32;
	let mut v976: u64;
	let mut v980: R<1>;
	let mut v983: R<1>;
	let mut v1001: R<1>;
	let mut v1002: u32;
	let mut v1003: R<1>;
	let mut v403: u64;
	let mut v405: u64;
	let mut v408: u32;
	let mut v409: R<1>;
	let mut v412: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v836: u32;
	let mut v866: u32;
	let mut v867: bool;
	let mut v984: R<1>;
	let mut v985: bool;
	let mut v1004: bool;
	let mut v1211: u64;
	let mut v1212: u64;
	let mut v414: R<1>;
	let mut v416: u32;
	let mut v464: u32;
	let mut v466: u32;
	let mut v471: u32;
	let mut v475: u32;
	let mut v478: R<1>;
	let mut v479: u32;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v456: bool;
	let mut v883: R<1>;
	let mut v871: u32;
	let mut v878: u32;
	let mut v881: R<1>;
	let mut v987: u32;
	let mut v1015: R<1>;
	let mut v1016: R<1>;
	let mut v1017: bool;
	let mut v1006: R<1>;
	let mut v482: bool;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: bool;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: bool;
	let mut v1020: u32;
	let mut v1021: bool;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1012: bool;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: bool;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v566: R<1>;
	let mut v569: R<1>;
	let mut v572: R<1>;
	let mut v888: u32;
	let mut v890: R<1>;
	let mut v893: R<1>;
	let mut v1024: bool;
	let mut v1026: R<1>;
	let mut v1029: R<1>;
	let mut v1081: u32;
	let mut v1082: u64;
	let mut v1083: u32;
	let mut v1084: u32;
	let mut v1088: R<2>;
	let mut v495: u32;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: bool;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1034: R<1>;
	let mut v1035: bool;
	let mut v1092: R<1>;
	let mut v1093: u32;
	let mut v1094: R<1>;
	let mut v1095: R<2>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v500: bool;
	let mut v556: u32;
	let mut v577: u64;
	let mut v578: bool;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: bool;
	let mut v913: R<1>;
	let mut v914: R<2>;
	let mut v1037: u32;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: bool;
	let mut v1044: R<1>;
	let mut v1096: bool;
	let mut v1203: u32;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v582: R<1>;
	let mut v918: u32;
	let mut v920: R<1>;
	let mut v921: u32;
	let mut v924: R<2>;
	let mut v915: R<1>;
	let mut v916: bool;
	let mut v1048: u32;
	let mut v1050: u32;
	let mut v1057: u32;
	let mut v1058: u32;
	let mut v1062: u32;
	let mut v1063: bool;
	let mut v1045: R<1>;
	let mut v1046: bool;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1101: bool;
	let mut v553: u32;
	let mut v516: u32;
	let mut v517: u64;
	let mut v519: u32;
	let mut v585: u32;
	let mut v586: u64;
	let mut v589: R<1>;
	let mut v590: u32;
	let mut v927: u32;
	let mut v1068: u32;
	let mut v1074: u32;
	let mut v1104: u32;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1109: bool;
	let mut v524: u32;
	let mut v527: u32;
	let mut v591: bool;
	let mut v1070: u32;
	let mut v1072: R<1>;
	let mut v1112: u32;
	let mut v1114: u32;
	let mut v1121: u32;
	let mut v1122: u32;
	let mut v1126: u32;
	let mut v1127: bool;
	let mut v1130: u32;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v1137: u32;
	let mut v1132: u32;
	let mut v531: bool;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v617: R<1>;
	let mut v618: u32;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v1139: u32;
	let mut v1142: u32;
	let mut v1148: u64;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v1155: R<1>;
	let mut v1158: R<2>;
	let mut v1161: R<1>;
	let mut v1162: R<2>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v614: u32;
	let mut v621: bool;
	let mut v1163: R<1>;
	let mut v1164: bool;
	let mut v1166: u32;
	let mut v1167: bool;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v539: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: bool;
	let mut v1200: u32;
	let mut v1174: R<1>;
	let mut v1171: bool;
	let mut v1172: R<1>;
	let mut v630: u32;
	let mut v632: u32;
	let mut v637: u32;
	let mut v641: u32;
	let mut v644: R<1>;
	let mut v645: u32;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<1>;
	let mut v1179: bool;
	let mut v648: bool;
	let mut v1182: u32;
	let mut v1188: u64;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1195: R<1>;
	let mut v1197: R<2>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v661: u32;
	let mut v652: R<1>;
	let mut v653: bool;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v666: bool;
	let mut v770: u32;
	let mut v673: R<1>;
	let mut v674: bool;
	let mut v767: u32;
	let mut v676: u32;
	let mut v677: u32;
	let mut v679: R<1>;
	let mut v684: u32;
	let mut v685: u64;
	let mut v687: u32;
	let mut v692: u32;
	let mut v695: u32;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: bool;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: bool;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v706: R<1>;
	let mut v708: R<2>;
	let mut v711: R<1>;
	let mut v715: R<1>;
	let mut v719: R<1>;
	let mut v721: R<2>;
	let mut v738: R<1>;
	let mut v739: u32;
	let mut v740: bool;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: bool;
	let mut v755: u32;
	let mut v756: R<1>;
	let mut v760: R<1>;
	let mut v761: bool;
	let mut v745: R<1>;
	let mut v747: R<1>;
	let mut v764: u32;
	v25 = k;
	v67 = 0u32;
	v84 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v87 = (((a3 as u64)) as *const u32).read_unaligned();
	v88 = (fp as u64).wrapping_add(7936);
	v89 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(32256), v25);
	v91 = (fp as u64).wrapping_add(49152);
	core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 176);
	core::ptr::copy((v89 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	v94 = if762121b01fc084b(cx, fp.wrapping_add(32256), v25, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v98 = id2ad57e00e046617(cx, fp.wrapping_add(32256), v25, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v84) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v86) as u64)));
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
			v128 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(16u32) as u32), a28);
			v133 = (((v112.wrapping_add((((0u32.wrapping_add(v87) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
					v150 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v144, v88, v149);
					v152 = (((v102.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v153 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v144, v88, v152);
					v155 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v156 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v144, v88, v155);
					v158 = (((v102.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v159 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v144, v88, v158);
					v161 = (((v102.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v162 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v144, v88, v161);
					v164 = (((v102.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v165 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v144, v88, v164);
					v166 = (((v105 as u64)) as *const u32).read_unaligned();
					v168 = (((v105.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v170 = (((v162.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v171 = (fp as u64).wrapping_add(22528);
					v172 = v102.wrapping_add(56u64);
					v173 = (((v172 as u64)) as *const u32).read_unaligned();
					v174 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v144, v88, v173);
					v175 = v102.wrapping_add(60u64);
					v176 = (((v175 as u64)) as *const u32).read_unaligned();
					v177 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v144, v88, v176);
					v179 = (((v102.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v180 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v144, v88, v179);
					v181 = (fp as u64).wrapping_add(24320);
					i22c34b18c1947f56(cx, fp.wrapping_add(32256), v144, v102, v174, v177, 5u32, v168, 2u32, v180);
					v183 = (fp as u64).wrapping_add(35840);
					core::ptr::copy((v183 as u64) as *const u8, (v181 as u64) as *mut u8, 56);
					core::ptr::copy((v181 as u64) as *const u8, (v171 as u64) as *mut u8, 56);
					(v188, v189, v190) = (v144, 0u32, splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v191 = any(&v188);
							if v191 {
								v204 = splat(if ((v189 < v170)) { u32::MAX } else { 0 });
								v205 = and_r(v188, v204);
								v206 = any(&v205);
								if v206 {
									'b22: {
										v209 = i3ae591dbcfe87405(cx, fp.wrapping_add(32256), v205, v150, v159, v162, v189, v166, v168);
										v210 = (v209 != 4294967295u32);
										if v210 {
											v213 = i4dc3437494cd704b(cx, fp.wrapping_add(32256), v205, v150, v159, v162, v189, v166);
											v214 = bsl_r(v205, splat(if v213 { u32::MAX } else { 0 }), splat(if v210 { u32::MAX } else { 0 }));
											v217 = v214;
											break 'b22;
										} else {
											v217 = splat(if v210 { u32::MAX } else { 0 });
											break 'b22;
										}
									}
									v218 = v217;
									v219 = and_r(v205, v218);
									v221 = bsl_r(v219, add_r(v190, splat(1u32 as u32)), v190);
									v222 = bic_r(v205, v143);
									v223 = any(&v222);
									if v223 {
										v225 = v189.wrapping_add(1u32);
										(v188, v189, v190) = (v222, v225, v221);
										continue 'l12;
									} else {
										v193 = v221;
										break 'b17;
									}
								} else {
									v193 = v190;
									break 'b17;
								}
							} else {
								v193 = v190;
								break 'b17;
							}
						}
						'b23: {
							v194 = (((v172 as u64)) as *const u32).read_unaligned();
							v195 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v144, v88, v194);
							v197 = (((v195.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v198 = cgt_r(v193, splat(0u32 as u32));
							v199 = v198;
							v200 = and_r(v144, v199);
							v201 = any(&v200);
							if v201 {
								v232 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v197 as u32), v193))), R([vdupq_n_u32(0); 1])))[first(&v200) & 15] as u64);
								v233 = i26bf367cc1e72c2e(cx, fp.wrapping_add(32256), v200, v113, 14u32, v232);
								v235 = bsl_r(v200, splat(if ((!v233)) { u32::MAX } else { 0 }), v198);
								v238 = v235;
								break 'b23;
							} else {
								v238 = v198;
								break 'b23;
							}
						}
						v239 = v238;
						v240 = and_r(v144, v239);
						v241 = orr_r(v143, v240);
						v242 = bic_r(v144, v241);
						v243 = any(&v242);
						if v243 {
							'b30: {
								v245 = (((v172 as u64)) as *const u32).read_unaligned();
								v246 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v242, v88, v245);
								v248 = (((v246.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								v249 = (v248 != 0u32);
								if v249 {
									v253 = (((v246.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v254 = (v253 == 0u32);
									v257 = v254;
									break 'b30;
								} else {
									v257 = v249;
									break 'b30;
								}
							}
							'b35: {
								v258 = splat(if v257 { u32::MAX } else { 0 });
								v259 = and_r(v242, v258);
								v260 = any(&v259);
								if v260 {
									'b37: {
										if v260 {
											(v268, v269, v270, v271) = (v259, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
											'l36: loop {
												'b48: {
													v273 = v168.wrapping_mul(8u32).wrapping_add(v269);
													v275 = (((base_on(&v268, (v159.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
													v281 = (((base_on(&v268, (v159.wrapping_add(((v275.wrapping_add(128u32.wrapping_mul(v273)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v284 = splat(if ((!((v281 != 0u32)))) { u32::MAX } else { 0 });
													v285 = and_r(v268, v284);
													v286 = bic_r(v268, v285);
													v287 = bic_r(v286, v241);
													v288 = any(&v287);
													if v288 {
														v297 = bsl_r(v287, splat(if true { u32::MAX } else { 0 }), v270);
														v302 = (((v102.wrapping_add((((5u32.wrapping_add(v269) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v303 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v287, v88, v302);
														v305 = (((v303.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
														if ((v305 == 810440018u32)) {
															v315 = (((v303.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
															v317 = bsl_r(v287, add_r(v271, splat(v315 as u32)), v271);
															(v309, v310) = (v297, v317);
															break 'b48;
														} else {
															(v309, v310) = (v297, v271);
															break 'b48;
														}
													} else {
														(v309, v310) = (v270, v271);
														break 'b48;
													}
												}
												v311 = bic_r(v268, v241);
												v312 = any(&v311);
												if v312 {
													v320 = v269.wrapping_add(1u32);
													if v312 {
														if ((v320 < 8u32)) {
															(v268, v269, v270, v271) = (v311, v320, v309, v310);
															continue 'l36;
														} else {
															(v290, v291) = (v310, v309);
															break 'b37;
														}
													} else {
														(v290, v291) = (v310, v309);
														break 'b37;
													}
												} else {
													(v290, v291) = (v310, v309);
													break 'b37;
												}
											}
										} else {
											(v290, v291) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
											break 'b37;
										}
									}
									v292 = bic_r(v259, v241);
									v293 = any(&v292);
									if v293 {
										(v330, v331, v332) = (v292, 0u32, v290);
										'l49: loop {
											'b63: {
												v333 = any(&v330);
												if v333 {
													v341 = (((v159.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v343 = splat(if ((v331 < v341)) { u32::MAX } else { 0 });
													v344 = and_r(v330, v343);
													v345 = any(&v344);
													if v345 {
														'b78: {
															v348 = 8u32.wrapping_mul(v331);
															v354 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v348.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v355 = (v354 != 4294967295u32);
															if v355 {
																v360 = bsl_r(v344, splat(if ((v354.checked_div(8u32).unwrap_or(0) == v168)) { u32::MAX } else { 0 }), splat(if v355 { u32::MAX } else { 0 }));
																v363 = v360;
																break 'b78;
															} else {
																v363 = splat(if v355 { u32::MAX } else { 0 });
																break 'b78;
															}
														}
														'b99: {
															v364 = v363;
															v365 = and_r(v344, v364);
															v366 = any(&v365);
															if v366 {
																v369 = (((v159.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v375 = (((v159.wrapping_add(((v369.wrapping_add(128u32.wrapping_mul(v354)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v377 = bsl_r(v365, splat(if ((v375 != 0u32)) { u32::MAX } else { 0 }), v363);
																v380 = v377;
																break 'b99;
															} else {
																v380 = v363;
																break 'b99;
															}
														}
														'b125: {
															v381 = v380;
															v382 = and_r(v344, v381);
															v383 = any(&v382);
															if v383 {
																'b138: {
																	v390 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v348.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v391 = (fp as u64).wrapping_add(32256);
																	core::ptr::copy((v88 as u64) as *const u8, (v391 as u64) as *mut u8, 176);
																	v394 = splat(if ((v390 == 4294967295u32)) { u32::MAX } else { 0 });
																	v395 = bic_r(v382, v394);
																	v396 = any(&v395);
																	if v396 {
																		v403 = (fp as u64).wrapping_add(38144);
																		iee9670ae01b24017(cx, fp.wrapping_add(41472), v395, v391, v390);
																		v405 = (fp as u64).wrapping_add(50176);
																		core::ptr::copy((v405 as u64) as *const u8, (v403 as u64) as *mut u8, 80);
																		v408 = (((v403.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																		v409 = bsl_r(v395, splat(v408 as u32), splat(0u32 as u32));
																		v412 = v409;
																		break 'b138;
																	} else {
																		v412 = splat(0u32 as u32);
																		break 'b138;
																	}
																}
																v414 = bsl_r(v382, add_r(v332, v412), v332);
																v399 = v414;
																break 'b125;
															} else {
																v399 = v332;
																break 'b125;
															}
														}
														v400 = bic_r(v344, v241);
														v401 = any(&v400);
														if v401 {
															v416 = v331.wrapping_add(1u32);
															(v330, v331, v332) = (v400, v416, v399);
															continue 'l49;
														} else {
															v335 = v399;
															break 'b63;
														}
													} else {
														v335 = v332;
														break 'b63;
													}
												} else {
													v335 = v332;
													break 'b63;
												}
											}
											v336 = v291;
											v337 = and_r(v292, v336);
											v338 = any(&v337);
											if v338 {
												(v421, v422) = (v337, splat(16u32 as u32));
												'l79: loop {
													'b102: {
														v423 = any(&v421);
														if v423 {
															v438 = clt_r(v422, mul_r(splat(2u32 as u32), v335));
															v439 = and_r(v421, v438);
															v440 = any(&v439);
															if v440 {
																v444 = bsl_r(v439, mul_r(v422, splat(2u32 as u32)), v422);
																v445 = bic_r(v439, v241);
																(v421, v422) = (v445, v444);
																continue 'l79;
															} else {
																break 'b102;
															}
														} else {
															break 'b102;
														}
													}
													v425 = bic_r(v337, v241);
													v427 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v422));
													v428 = add_r(v427, splat(4u32 as u32));
													v429 = add_r(v428, splat(160u32 as u32));
													v431 = (((base_on(&v425, (v150.wrapping_add(552u64) as u64)) as u64)) as *const u32).read_unaligned();
													v433 = (((base_on(&v425, (v150.wrapping_add(560u64) as u64)) as u64)) as *const u32).read_unaligned();
													v434 = v431.wrapping_add(v433);
													(v448, v449, v450, v451) = (v425, 0u32, splat(0u32 as u32), v429);
													'l113: loop {
														'b143: {
															v452 = any(&v448);
															if v452 {
																v459 = splat(if ((v449 < v434)) { u32::MAX } else { 0 });
																v460 = and_r(v448, v459);
																v461 = any(&v460);
																if v461 {
																	v464 = icaf1854713839ea6(cx, fp.wrapping_add(32256), v460, v150, v449);
																	v466 = (((v150.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
																	v471 = (((v150.wrapping_add(((v466.wrapping_add(4u32.wrapping_mul(v464)) as u64))) as u64)) as *const u32).read_unaligned();
																	v475 = (((v150.wrapping_add(((v471.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(v478, v479, v480, v481) = (v460, 1u32, v450, v451);
																	'l150: loop {
																		'b169: {
																			v482 = any(&v478);
																			if v482 {
																				v490 = splat(if ((v479 < v475)) { u32::MAX } else { 0 });
																				v491 = and_r(v478, v490);
																				v492 = any(&v491);
																				if v492 {
																					'b189: {
																						v495 = ia192399f24d52c5a(cx, fp.wrapping_add(32256), v491, v150, v159, v168, v449, v479);
																						if ((v495 == 0u32)) {
																							(v505, v506) = (v480, v481);
																							break 'b189;
																						} else {
																							v500 = i0c1a4ca2f1d46a4d(cx, fp.wrapping_add(32256), v491, v150, v159, v168, v449, v479, v495);
																							if ((!v500)) {
																								(v505, v506) = (v480, v481);
																								break 'b189;
																							} else {
																								if v492 {
																									'b226: {
																										v516 = (((v102.wrapping_add((((5u32.wrapping_add(((v495.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v517 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v491, v88, v516);
																										v519 = (((v517.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										if ((v519 == 810440018u32)) {
																											v524 = (((v517.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v527 = v524;
																											break 'b226;
																										} else {
																											v527 = 0u32;
																											break 'b226;
																										}
																									}
																									(v529, v530) = (v491, splat(16u32 as u32));
																									'l232: loop {
																										'b249: {
																											v531 = any(&v529);
																											if v531 {
																												v543 = clt_r(v530, splat(2u32.wrapping_mul(v527) as u32));
																												v544 = and_r(v529, v543);
																												v545 = any(&v544);
																												if v545 {
																													v549 = bsl_r(v544, mul_r(v530, splat(2u32 as u32)), v530);
																													v550 = bic_r(v544, v241);
																													(v529, v530) = (v550, v549);
																													continue 'l232;
																												} else {
																													break 'b249;
																												}
																											} else {
																												break 'b249;
																											}
																										}
																										v533 = bic_r(v491, v241);
																										v535 = bsl_r(v533, add_r(v480, splat(1u32 as u32)), v480);
																										v539 = bsl_r(v533, add_r(v481, mul_r(splat(4u32 as u32), add_r(v530, splat(v527 as u32)))), v481);
																										(v505, v506) = (v535, v539);
																										break 'b189;
																									}
																								} else {
																									(v505, v506) = (v480, v481);
																									break 'b189;
																								}
																							}
																						}
																					}
																					v507 = bic_r(v491, v241);
																					v508 = any(&v507);
																					if v508 {
																						v553 = v479.wrapping_add(1u32);
																						(v478, v479, v480, v481) = (v507, v553, v505, v506);
																						continue 'l150;
																					} else {
																						(v484, v485) = (v505, v506);
																						break 'b169;
																					}
																				} else {
																					(v484, v485) = (v480, v481);
																					break 'b169;
																				}
																			} else {
																				(v484, v485) = (v480, v481);
																				break 'b169;
																			}
																		}
																		v486 = bic_r(v460, v241);
																		v487 = any(&v486);
																		if v487 {
																			v556 = v449.wrapping_add(1u32);
																			(v448, v449, v450, v451) = (v486, v556, v484, v485);
																			continue 'l113;
																		} else {
																			(v454, v455) = (v484, v485);
																			break 'b143;
																		}
																	}
																} else {
																	(v454, v455) = (v450, v451);
																	break 'b143;
																}
															} else {
																(v454, v455) = (v450, v451);
																break 'b143;
															}
														}
														v456 = any(&v425);
														if v456 {
															'b170: {
																v560 = cgt_r(v454, splat(8u32 as u32));
																v561 = and_r(v425, v560);
																v562 = any(&v561);
																if v562 {
																	{ let a = [(v246.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v561); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																	(((v114 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v569 = orr_r(v241, v561);
																	v572 = v569;
																	break 'b170;
																} else {
																	v572 = v241;
																	break 'b170;
																}
															}
															v573 = bic_r(v425, v572);
															v574 = any(&v573);
															if v574 {
																v577 = (l64(cat_w(v455, R([vdupq_n_u32(0); 1])))[first(&v573) & 15] as u64);
																v578 = i26bf367cc1e72c2e(cx, fp.wrapping_add(32256), v573, v113, 15u32, v577);
																if ((!v578)) {
																	v582 = orr_r(v572, v573);
																	v264 = v582;
																	break 'b35;
																} else {
																	if v574 {
																		v585 = (((v175 as u64)) as *const u32).read_unaligned();
																		v586 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v573, v88, v585);
																		(v589, v590) = (v573, 0u32);
																		'l222: loop {
																			'b235: {
																				v591 = any(&v589);
																				if v591 {
																					v600 = clt_r(splat(v590 as u32), v422);
																					v601 = and_r(v589, v600);
																					v602 = any(&v601);
																					if v602 {
																						(((v586.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v590)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																						v610 = bic_r(v601, v572);
																						v611 = any(&v610);
																						if v611 {
																							v614 = v590.wrapping_add(1u32);
																							(v589, v590) = (v610, v614);
																							continue 'l222;
																						} else {
																							break 'b235;
																						}
																					} else {
																						break 'b235;
																					}
																				} else {
																					break 'b235;
																				}
																			}
																			(((v586.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v422)[last(&v573)] as u32));
																			stg_u32_o((0u64.wrapping_add((v586 as u64))) as *mut u8, v427, 1, v573, v454);
																			(v617, v618, v619, v620) = (v573, 0u32, splat(0u32 as u32), v429);
																			'l243: loop {
																				'b258: {
																					v621 = any(&v617);
																					if v621 {
																						v625 = splat(if ((v618 < v434)) { u32::MAX } else { 0 });
																						v626 = and_r(v617, v625);
																						v627 = any(&v626);
																						if v627 {
																							v630 = icaf1854713839ea6(cx, fp.wrapping_add(32256), v626, v150, v618);
																							v632 = (((v150.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
																							v637 = (((v150.wrapping_add(((v632.wrapping_add(4u32.wrapping_mul(v630)) as u64))) as u64)) as *const u32).read_unaligned();
																							v641 = (((v150.wrapping_add(((v637.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																							(v644, v645, v646, v647) = (v626, 1u32, v619, v620);
																							'l260: loop {
																								'b269: {
																									v648 = any(&v644);
																									if v648 {
																										v656 = splat(if ((v645 < v641)) { u32::MAX } else { 0 });
																										v657 = and_r(v644, v656);
																										v658 = any(&v657);
																										if v658 {
																											'b274: {
																												v661 = ia192399f24d52c5a(cx, fp.wrapping_add(32256), v657, v150, v159, v168, v618, v645);
																												if ((v661 == 0u32)) {
																													(v671, v672) = (v646, v647);
																													break 'b274;
																												} else {
																													v666 = i0c1a4ca2f1d46a4d(cx, fp.wrapping_add(32256), v657, v150, v159, v168, v618, v645, v661);
																													if ((!v666)) {
																														(v671, v672) = (v646, v647);
																														break 'b274;
																													} else {
																														if v658 {
																															'b283: {
																																v676 = v661.wrapping_sub(1u32);
																																v677 = (v676 & 255u32);
																																v679 = add_r(v428, mul_r(splat(20u32 as u32), v646));
																																v684 = (((v102.wrapping_add((((5u32.wrapping_add(v677) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																																v685 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v657, v88, v684);
																																v687 = (((v685.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																																if ((v687 == 810440018u32)) {
																																	v692 = (((v685.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																	v695 = v692;
																																	break 'b283;
																																} else {
																																	v695 = 0u32;
																																	break 'b283;
																																}
																															}
																															(v697, v698) = (v657, splat(16u32 as u32));
																															'l284: loop {
																																'b289: {
																																	v699 = any(&v697);
																																	if v699 {
																																		v728 = clt_r(v698, splat(2u32.wrapping_mul(v695) as u32));
																																		v729 = and_r(v697, v728);
																																		v730 = any(&v729);
																																		if v730 {
																																			v734 = bsl_r(v729, mul_r(v698, splat(2u32 as u32)), v698);
																																			v735 = bic_r(v729, v572);
																																			(v697, v698) = (v735, v734);
																																			continue 'l284;
																																		} else {
																																			break 'b289;
																																		}
																																	} else {
																																		break 'b289;
																																	}
																																}
																																v701 = bic_r(v657, v572);
																																v702 = add_r(v679, splat(0u32 as u32));
																																{ let i = words1(v702); stj_u32(v701, splat(v677 as u32), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v706 = add_r(v679, splat(4u32 as u32));
																																v708 = add64(splat64(v586 as u64), cat_w(v706, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v706); stj_u32(v701, splat(v676.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v711 = add_r(v679, splat(8u32 as u32));
																																{ let i = words1(v711); stj_u32(v701, v698, |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v715 = add_r(v679, splat(12u32 as u32));
																																{ let i = words1(v715); stj_u32(v701, v647, |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v719 = add_r(v679, splat(16u32 as u32));
																																v721 = add64(splat64(v586 as u64), cat_w(v719, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v719); stj_u32(v701, add_r(v647, mul_r(splat(4u32 as u32), v698)), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																(v738, v739) = (v701, 0u32);
																																'l290: loop {
																																	'b295: {
																																		v740 = any(&v738);
																																		if v740 {
																																			v750 = clt_r(splat(v739 as u32), v698);
																																			v751 = and_r(v738, v750);
																																			v752 = any(&v751);
																																			if v752 {
																																				v755 = 4u32.wrapping_mul(v739);
																																				v756 = add_r(v647, splat(v755 as u32));
																																				{ let i = words1(v756); stj_u32(v751, splat(0u32 as u32), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																				v760 = bic_r(v751, v572);
																																				v761 = any(&v760);
																																				if v761 {
																																					v764 = v739.wrapping_add(1u32);
																																					(v738, v739) = (v760, v764);
																																					continue 'l290;
																																				} else {
																																					break 'b295;
																																				}
																																			} else {
																																				break 'b295;
																																			}
																																		} else {
																																			break 'b295;
																																		}
																																	}
																																	v745 = bsl_r(v701, add_r(v647, mul_r(splat(4u32 as u32), add_r(v698, splat(v695 as u32)))), v647);
																																	v747 = bsl_r(v701, add_r(v646, splat(1u32 as u32)), v646);
																																	(v671, v672) = (v747, v745);
																																	break 'b274;
																																}
																															}
																														} else {
																															(v671, v672) = (v646, v647);
																															break 'b274;
																														}
																													}
																												}
																											}
																											v673 = bic_r(v657, v572);
																											v674 = any(&v673);
																											if v674 {
																												v767 = v645.wrapping_add(1u32);
																												(v644, v645, v646, v647) = (v673, v767, v671, v672);
																												continue 'l260;
																											} else {
																												(v650, v651) = (v671, v672);
																												break 'b269;
																											}
																										} else {
																											(v650, v651) = (v646, v647);
																											break 'b269;
																										}
																									} else {
																										(v650, v651) = (v646, v647);
																										break 'b269;
																									}
																								}
																								v652 = bic_r(v626, v572);
																								v653 = any(&v652);
																								if v653 {
																									v770 = v618.wrapping_add(1u32);
																									(v617, v618, v619, v620) = (v652, v770, v650, v651);
																									continue 'l243;
																								} else {
																									break 'b258;
																								}
																							}
																						} else {
																							break 'b258;
																						}
																					} else {
																						break 'b258;
																					}
																				}
																				if v574 {
																					(((v246.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v422)[last(&v573)] as u32));
																					v264 = v572;
																					break 'b35;
																				} else {
																					v264 = v572;
																					break 'b35;
																				}
																			}
																		}
																	} else {
																		v264 = v572;
																		break 'b35;
																	}
																}
															} else {
																v264 = v572;
																break 'b35;
															}
														} else {
															v264 = v241;
															break 'b35;
														}
													}
												}
											} else {
												v264 = v241;
												break 'b35;
											}
										}
									} else {
										v264 = v241;
										break 'b35;
									}
								} else {
									v264 = v241;
									break 'b35;
								}
							}
							v265 = bic_r(v242, v264);
							v266 = any(&v265);
							if v266 {
								'b51: {
									if v266 {
										(v779, v780) = (0u32, splat64(0u64 as u64));
										'l50: loop {
											(v786, v787, v788) = (v265, 0u32, splat(0u32 as u32));
											'l56: loop {
												'b75: {
													v789 = any(&v786);
													if v789 {
														v800 = splat(if ((v787 < v170)) { u32::MAX } else { 0 });
														v801 = and_r(v786, v800);
														v802 = any(&v801);
														if v802 {
															'b91: {
																v805 = ie45dd313e99995ec(cx, fp.wrapping_add(32256), v801, v88, v150, v153, v156, v159, v171, v162, v165, v787, v166, v168);
																v806 = (v805 != 4294967295u32);
																if v806 {
																	v809 = i5c6de5ab27931bf4(cx, fp.wrapping_add(34304), v801, v150, v159, v162, v787, v166);
																	v816 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v809).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v819 = bsl_r(v801, splat(if ((v816.checked_rem(8u32).unwrap_or(0) == v779)) { u32::MAX } else { 0 }), splat(if v806 { u32::MAX } else { 0 }));
																	v822 = v819;
																	break 'b91;
																} else {
																	v822 = splat(if v806 { u32::MAX } else { 0 });
																	break 'b91;
																}
															}
															'b114: {
																v823 = v822;
																v824 = and_r(v801, v823);
																v825 = any(&v824);
																if v825 {
																	v827 = i9b33fa11da3d564d(cx, fp.wrapping_add(32256), v824, v165, v805);
																	v829 = bsl_r(v824, add_r(v788, splat(v827 as u32)), v788);
																	v832 = v829;
																	break 'b114;
																} else {
																	v832 = v788;
																	break 'b114;
																}
															}
															v833 = bic_r(v801, v264);
															v834 = any(&v833);
															if v834 {
																v836 = v787.wrapping_add(1u32);
																(v786, v787, v788) = (v833, v836, v832);
																continue 'l56;
															} else {
																v791 = v832;
																break 'b75;
															}
														} else {
															v791 = v788;
															break 'b75;
														}
													} else {
														v791 = v788;
														break 'b75;
													}
												}
												'b94: {
													v793 = ceq_r(v791, splat(0u32 as u32));
													v794 = and_r(v265, v793);
													v795 = bic_r(v265, v794);
													v796 = bic_r(v795, v264);
													v797 = any(&v796);
													if v797 {
														'b105: {
															v843 = (((v102.wrapping_add((((5u32.wrapping_add(v779) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v844 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v796, v88, v843);
															v845 = (words1(v791)[first(&v796) & 15] as u32);
															v846 = ib575f023f39a1ef9(cx, fp.wrapping_add(32256), v796, v844, v845);
															if ((v846 == 4294967295u32)) {
																(v854, v855, v856, v857) = (v796, 0u32, splat(268435455u32 as u32), v780);
																break 'b105;
															} else {
																(v854, v855, v856, v857) = (v796, 0u32, splat(v846 as u32), v780);
																break 'b105;
															}
														}
														'l105: loop {
															v858 = any(&v854);
															if v858 {
																v861 = splat(if ((v855 < v170)) { u32::MAX } else { 0 });
																v862 = and_r(v854, v861);
																v863 = any(&v862);
																if v863 {
																	'b153: {
																		v866 = ie45dd313e99995ec(cx, fp.wrapping_add(32256), v862, v88, v150, v153, v156, v159, v171, v162, v165, v855, v166, v168);
																		v867 = (v866 == 4294967295u32);
																		if v867 {
																			v883 = splat(if v867 { u32::MAX } else { 0 });
																			break 'b153;
																		} else {
																			v871 = i5c6de5ab27931bf4(cx, fp.wrapping_add(34304), v862, v150, v159, v162, v855, v166);
																			v878 = (((v159.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v871).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																			v881 = bsl_r(v862, splat(if ((v878.checked_rem(8u32).unwrap_or(0) != v779)) { u32::MAX } else { 0 }), splat(if v867 { u32::MAX } else { 0 }));
																			v883 = v881;
																			break 'b153;
																		}
																	}
																	'b171: {
																		v884 = v883;
																		v885 = bic_r(v862, v884);
																		v886 = any(&v885);
																		if v886 {
																			v888 = i9b33fa11da3d564d(cx, fp.wrapping_add(32256), v885, v165, v866);
																			v890 = bsl_r(v885, splat(if ((v888 == 0u32)) { u32::MAX } else { 0 }), v883);
																			v893 = v890;
																			break 'b171;
																		} else {
																			v893 = v883;
																			break 'b171;
																		}
																	}
																	'b196: {
																		v894 = v893;
																		v895 = and_r(v862, v894);
																		v896 = bic_r(v862, v895);
																		v897 = bic_r(v896, v264);
																		v898 = any(&v897);
																		if v898 {
																			(((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v866).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v856)[last(&v897)] as u32));
																			v908 = cne_r(v856, splat(268435455u32 as u32));
																			v909 = and_r(v897, v908);
																			v910 = any(&v909);
																			if v910 {
																				v918 = i9b33fa11da3d564d(cx, fp.wrapping_add(32256), v909, v165, v866);
																				v920 = bsl_r(v909, add_r(v856, splat(v918 as u32)), v856);
																				v921 = i9b33fa11da3d564d(cx, fp.wrapping_add(32256), v909, v165, v866);
																				v924 = bsl_w(v909, add64(v857, splat64(((v921 as u64)) as u64)), v857);
																				(v913, v914) = (v920, v924);
																				break 'b196;
																			} else {
																				(v913, v914) = (v856, v857);
																				break 'b196;
																			}
																		} else {
																			(v913, v914) = (v856, v857);
																			break 'b196;
																		}
																	}
																	v915 = bic_r(v862, v264);
																	v916 = any(&v915);
																	if v916 {
																		v927 = v855.wrapping_add(1u32);
																		(v854, v855, v856, v857) = (v915, v927, v913, v914);
																		continue 'l105;
																	} else {
																		v850 = v914;
																		break 'b94;
																	}
																} else {
																	v850 = v857;
																	break 'b94;
																}
															} else {
																v850 = v857;
																break 'b94;
															}
														}
													} else {
														v850 = v780;
														break 'b94;
													}
												}
												if v266 {
													v930 = v779.wrapping_add(1u32);
													if v266 {
														if ((v930 < 8u32)) {
															(v779, v780) = (v930, v850);
															continue 'l50;
														} else {
															v782 = v850;
															break 'b51;
														}
													} else {
														v782 = v850;
														break 'b51;
													}
												} else {
													v782 = v850;
													break 'b51;
												}
											}
										}
									} else {
										v782 = splat64(0u64 as u64);
										break 'b51;
									}
								}
								if v266 {
									(v940, v941, v942) = (v265, 0u32, splat(v197 as u32));
									'l66: loop {
										'b86: {
											v943 = any(&v940);
											if v943 {
												v948 = splat(if ((v941 < v170)) { u32::MAX } else { 0 });
												v949 = and_r(v940, v948);
												v950 = any(&v949);
												if v950 {
													'b108: {
														v953 = i3ae591dbcfe87405(cx, fp.wrapping_add(32256), v949, v150, v159, v162, v941, v166, v168);
														v954 = (v953 == 4294967295u32);
														if v954 {
															v962 = splat(if v954 { u32::MAX } else { 0 });
															break 'b108;
														} else {
															v958 = i4dc3437494cd704b(cx, fp.wrapping_add(32256), v949, v150, v159, v162, v941, v166);
															v960 = bsl_r(v949, splat(if ((!v958)) { u32::MAX } else { 0 }), splat(if v954 { u32::MAX } else { 0 }));
															v962 = v960;
															break 'b108;
														}
													}
													'b134: {
														v963 = v962;
														v964 = and_r(v949, v963);
														v965 = bic_r(v949, v964);
														v966 = bic_r(v965, v264);
														v967 = any(&v966);
														if v967 {
															v970 = (((v162.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v976 = v162.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v970.wrapping_mul(v941).wrapping_add(3u32))) as u64)));
															(((v976 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v942))[last(&v966)] as u32));
															v980 = bsl_r(v966, add_r(v942, splat(1u32 as u32)), v942);
															v983 = v980;
															break 'b134;
														} else {
															v983 = v942;
															break 'b134;
														}
													}
													v984 = bic_r(v949, v264);
													v985 = any(&v984);
													if v985 {
														v987 = v941.wrapping_add(1u32);
														(v940, v941, v942) = (v984, v987, v983);
														continue 'l66;
													} else {
														v945 = v983;
														break 'b86;
													}
												} else {
													v945 = v942;
													break 'b86;
												}
											} else {
												v945 = v942;
												break 'b86;
											}
										}
										if v266 {
											'b122: {
												(((v246.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v945)[last(&v265)] as u32));
												if v266 {
													(v994, v995) = (0u32, v782);
													'l121: loop {
														(v1001, v1002, v1003) = (v265, 0u32, splat(0u32 as u32));
														'l135: loop {
															'b156: {
																v1004 = any(&v1001);
																if v1004 {
																	v1015 = splat(if ((v1002 < v170)) { u32::MAX } else { 0 });
																	v1016 = and_r(v1001, v1015);
																	v1017 = any(&v1016);
																	if v1017 {
																		'b172: {
																			v1020 = i3ae591dbcfe87405(cx, fp.wrapping_add(32256), v1016, v150, v159, v162, v1002, v166, v168);
																			v1021 = (v1020 == v994);
																			if v1021 {
																				v1024 = i4dc3437494cd704b(cx, fp.wrapping_add(32256), v1016, v150, v159, v162, v1002, v166);
																				v1026 = bsl_r(v1016, splat(if ((!v1024)) { u32::MAX } else { 0 }), splat(if v1021 { u32::MAX } else { 0 }));
																				v1029 = v1026;
																				break 'b172;
																			} else {
																				v1029 = splat(if v1021 { u32::MAX } else { 0 });
																				break 'b172;
																			}
																		}
																		'b199: {
																			v1030 = v1029;
																			v1031 = and_r(v1016, v1030);
																			v1032 = bic_r(v1016, v1030);
																			v1034 = bsl_r(v1031, add_r(v1003, splat(1u32 as u32)), v1003);
																			v1035 = any(&v1032);
																			if v1035 {
																				v1037 = i19f7717ab5a26b32(cx, fp.wrapping_add(32256), v1032, v150, v159, v162, v1002, v166, v168);
																				v1039 = splat(if ((v1037 == v994)) { u32::MAX } else { 0 });
																				v1040 = and_r(v1032, v1039);
																				v1041 = any(&v1040);
																				if v1041 {
																					'b223: {
																						v1048 = ib9c6569e1ea9b542(cx, fp.wrapping_add(32256), v1040, v88, v150, v153, v156, v159, v171, v162, v165, v1002, v166, v168);
																						v1050 = (((v162.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																						v1057 = (((v162.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1050.wrapping_mul(v1002).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
																						v1058 = i4445c39fcefbe17c(cx, fp.wrapping_add(32256), v1040, v150, v1057, v166);
																						v1062 = (((v150.wrapping_add(((v1058.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v1063 = i657c796f325f6613(cx, fp.wrapping_add(33280), v1040, v150, v1058);
																						if v1063 {
																							v1068 = 1u32;
																							break 'b223;
																						} else {
																							v1068 = 0u32;
																							break 'b223;
																						}
																					}
																					v1070 = i6cce68f8d1031f5d(cx, fp.wrapping_add(32256), v1040, v165, v162, v1002, v1048, v1062.wrapping_sub(v1068));
																					v1072 = bsl_r(v1040, add_r(v1034, splat(v1070 as u32)), v1034);
																					v1044 = v1072;
																					break 'b199;
																				} else {
																					v1044 = v1034;
																					break 'b199;
																				}
																			} else {
																				v1044 = v1034;
																				break 'b199;
																			}
																		}
																		v1045 = bic_r(v1016, v264);
																		v1046 = any(&v1045);
																		if v1046 {
																			v1074 = v1002.wrapping_add(1u32);
																			(v1001, v1002, v1003) = (v1045, v1074, v1044);
																			continue 'l135;
																		} else {
																			v1006 = v1044;
																			break 'b156;
																		}
																	} else {
																		v1006 = v1003;
																		break 'b156;
																	}
																} else {
																	v1006 = v1003;
																	break 'b156;
																}
															}
															'b175: {
																v1008 = ceq_r(v1006, splat(0u32 as u32));
																v1009 = and_r(v265, v1008);
																v1010 = bic_r(v265, v1009);
																v1011 = bic_r(v1010, v264);
																v1012 = any(&v1011);
																if v1012 {
																	'b186: {
																		v1081 = (((v102.wrapping_add((((5u32.wrapping_add(v994) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		v1082 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v1011, v88, v1081);
																		v1083 = (words1(v1006)[first(&v1011) & 15] as u32);
																		v1084 = ib575f023f39a1ef9(cx, fp.wrapping_add(32256), v1011, v1082, v1083);
																		if ((v1084 == 4294967295u32)) {
																			(v1092, v1093, v1094, v1095) = (v1011, 0u32, splat(268435455u32 as u32), v995);
																			break 'b186;
																		} else {
																			(v1092, v1093, v1094, v1095) = (v1011, 0u32, splat(v1084 as u32), v995);
																			break 'b186;
																		}
																	}
																	'l186: loop {
																		v1096 = any(&v1092);
																		if v1096 {
																			v1099 = splat(if ((v1093 < v170)) { u32::MAX } else { 0 });
																			v1100 = and_r(v1092, v1099);
																			v1101 = any(&v1100);
																			if v1101 {
																				'b231: {
																					v1104 = i19f7717ab5a26b32(cx, fp.wrapping_add(32256), v1100, v150, v159, v162, v1093, v166, v168);
																					v1106 = splat(if ((v1104 == v994)) { u32::MAX } else { 0 });
																					v1107 = and_r(v1100, v1106);
																					v1108 = bic_r(v1100, v1106);
																					v1109 = any(&v1107);
																					if v1109 {
																						'b236: {
																							v1112 = ib9c6569e1ea9b542(cx, fp.wrapping_add(32256), v1107, v88, v150, v153, v156, v159, v171, v162, v165, v1093, v166, v168);
																							v1114 = (((v162.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																							v1121 = (((v162.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1114.wrapping_mul(v1093).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
																							v1122 = i4445c39fcefbe17c(cx, fp.wrapping_add(32256), v1107, v150, v1121, v166);
																							v1126 = (((v150.wrapping_add(((v1122.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v1127 = i657c796f325f6613(cx, fp.wrapping_add(33280), v1107, v150, v1122);
																							if v1127 {
																								v1137 = 1u32;
																								break 'b236;
																							} else {
																								v1137 = 0u32;
																								break 'b236;
																							}
																						}
																						v1139 = i6cce68f8d1031f5d(cx, fp.wrapping_add(32256), v1107, v165, v162, v1093, v1112, v1126.wrapping_sub(v1137));
																						v1130 = v1139;
																						break 'b231;
																					} else {
																						v1130 = v67;
																						break 'b231;
																					}
																				}
																				'b244: {
																					v1132 = (words1(bsl_r(v1108, splat(0u32 as u32), splat(v1130 as u32)))[first(&v1100) & 15] as u32);
																					if ((v1132 > 0u32)) {
																						v1142 = (((v162.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																						v1148 = v162.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1142.wrapping_mul(v1093).wrapping_add(3u32))) as u64)));
																						(((v1148 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v1094))[last(&v1100)] as u32));
																						v1152 = cne_r(v1094, splat(268435455u32 as u32));
																						v1153 = and_r(v1100, v1152);
																						v1155 = bsl_r(v1153, add_r(v1094, splat(v1132 as u32)), v1094);
																						v1158 = bsl_w(v1153, add64(v1095, splat64(((v1132 as u64)) as u64)), v1095);
																						(v1161, v1162) = (v1155, v1158);
																						break 'b244;
																					} else {
																						if v1101 {
																							'b259: {
																								v1166 = i3ae591dbcfe87405(cx, fp.wrapping_add(32256), v1100, v150, v159, v162, v1093, v166, v168);
																								v1167 = (v1166 != v994);
																								if v1167 {
																									v1174 = splat(if v1167 { u32::MAX } else { 0 });
																									break 'b259;
																								} else {
																									v1171 = i4dc3437494cd704b(cx, fp.wrapping_add(32256), v1100, v150, v159, v162, v1093, v166);
																									v1172 = bsl_r(v1100, splat(if v1171 { u32::MAX } else { 0 }), splat(if v1167 { u32::MAX } else { 0 }));
																									v1174 = v1172;
																									break 'b259;
																								}
																							}
																							v1175 = v1174;
																							v1176 = and_r(v1100, v1175);
																							v1177 = bic_r(v1100, v1176);
																							v1178 = bic_r(v1177, v264);
																							v1179 = any(&v1178);
																							if v1179 {
																								v1182 = (((v162.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																								v1188 = v162.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1182.wrapping_mul(v1093).wrapping_add(3u32))) as u64)));
																								(((v1188 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v1094))[last(&v1178)] as u32));
																								v1192 = cne_r(v1094, splat(268435455u32 as u32));
																								v1193 = and_r(v1178, v1192);
																								v1195 = bsl_r(v1193, add_r(v1094, splat(1u32 as u32)), v1094);
																								v1197 = bsl_w(v1193, add64(v1095, splat64(1u64 as u64)), v1095);
																								(v1161, v1162) = (v1195, v1197);
																								break 'b244;
																							} else {
																								(v1161, v1162) = (v1094, v1095);
																								break 'b244;
																							}
																						} else {
																							(v1161, v1162) = (v1094, v1095);
																							break 'b244;
																						}
																					}
																				}
																				v1163 = bic_r(v1100, v264);
																				v1164 = any(&v1163);
																				if v1164 {
																					v1200 = v1093.wrapping_add(1u32);
																					(v1092, v1093, v1094, v1095) = (v1163, v1200, v1161, v1162);
																					continue 'l186;
																				} else {
																					v1088 = v1162;
																					break 'b175;
																				}
																			} else {
																				v1088 = v1095;
																				break 'b175;
																			}
																		} else {
																			v1088 = v1095;
																			break 'b175;
																		}
																	}
																} else {
																	v1088 = v995;
																	break 'b175;
																}
															}
															if v266 {
																v1203 = v994.wrapping_add(1u32);
																if v266 {
																	if ((v1203 < 8u32)) {
																		(v994, v995) = (v1203, v1088);
																		continue 'l121;
																	} else {
																		v997 = v1088;
																		break 'b122;
																	}
																} else {
																	v997 = v1088;
																	break 'b122;
																}
															} else {
																v997 = v1088;
																break 'b122;
															}
														}
													}
												} else {
													v997 = v782;
													break 'b122;
												}
											}
											if v266 {
												v1211 = v246.wrapping_add(344u64);
												v1212 = (((v1211 as u64)) as *const u64).read_unaligned();
												(((v1211 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1212 as u64), v997))[last(&v265)] as u64));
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

/// `consolidate_ranks_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i383177f17214ecc9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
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
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v48: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v58: u64;
	let mut v62: u32;
	let mut v63: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v68: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(14336);
		i26449ffee4a15f8c(cx, fp.wrapping_add(27648), v2, a0, a1, a2, true);
		v14 = (fp as u64).wrapping_add(47616);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		v18 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = (fp as u64).wrapping_add(21248);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = icf4e1a1928d3c175(cx, fp.wrapping_add(27648), v2, a0, v21);
		v23 = (fp as u64).wrapping_add(23296);
		ib6f89b729b1e0310(cx, fp.wrapping_add(27648), v2, v22, v18);
		v25 = (fp as u64).wrapping_add(30720);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v29 = (((v23.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v30 = (((v20 as u64)) as *const u32).read_unaligned();
		v31 = icf4e1a1928d3c175(cx, fp.wrapping_add(27648), v2, a0, v30);
		v32 = (fp as u64).wrapping_add(27648);
		core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v36 != 0u32)) {
			v48 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v41 = (((v29.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
				v43 = (((v32 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v41 > v45)) {
					v52 = v41;
					break 'b6;
				} else {
					v52 = v45;
					break 'b6;
				}
			}
			v53 = (fp as u64).wrapping_add(25600);
			i1e1ca59b835b7eb5(cx, fp.wrapping_add(27648), v2, v11);
			v55 = (fp as u64).wrapping_add(37376);
			core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 20);
			v57 = (((v53 as u64)) as *const u32).read_unaligned();
			v58 = (fp as u64).wrapping_add(26368);
			i1e1ca59b835b7eb5(cx, fp.wrapping_add(27648), v2, v11);
			core::ptr::copy((v55 as u64) as *const u8, (v58 as u64) as *mut u8, 20);
			v62 = (((v58.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v63 = v57.wrapping_add(v62);
			core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
			v65 = (((v32 as u64)) as *const u64).read_unaligned();
			v67 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = v63.wrapping_mul(v67);
			if ((v52 > v68)) {
				v48 = v52;
				break 'b3;
			} else {
				v48 = v68;
				break 'b3;
			}
		}
	}
	return v48;
}

/// `scan_gather`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i385d0eb6abe4f678(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: u64, a6: R<1>, a7: u32, a8: u64) -> u64 {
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
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: u32;
	let mut v106: u32;
	let mut v103: u32;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v131: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v138: bool;
	let mut v141: bool;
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
						v61 = idf997edfd2e319fb(cx, fp.wrapping_add(5120), v43, a0, a1, a2, v40);
						v62 = bsl_r(v43, v61, v41);
						v65 = v62;
						break 'b16;
					} else {
						v65 = v41;
						break 'b16;
					}
				}
				'b19: {
					v66 = fla((fp as u64).wrapping_add(3584), 8);
					v67 = v65;
					v68 = bic_r(v2, v67);
					v69 = bsl_r(v68, splat(0u32 as u32), splat(1u32 as u32));
					v70 = fla((fp as u64).wrapping_add(3840), 8);
					ic347739698bbe823(cx, fp.wrapping_add(5120), v2, v69, a6, a7, a8);
					v72 = fla((fp as u64).wrapping_add(8192), 8);
					cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(8192), &v2, 8);
					cpyb((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(3840), &v2, 8);
					v75 = and_r(v2, v67);
					v76 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v80 = and_r(v65, clt_r(add_r(splat(v39 as u32), v76), splat(a7 as u32)));
					v81 = and_r(v2, v80);
					v82 = any(&v81);
					if v82 {
						v84 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
						v85 = add_r(splat(v39 as u32), v84);
						{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v40, v85, v81); for r in 0..1 { scatter_u32((0u64.wrapping_add((a5 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b22: {
					v92 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v96 = and_r(v65, cge_r(add_r(splat(v39 as u32), v92), splat(a7 as u32)));
					v97 = bic_r(v2, v96);
					v99 = ie2972b4bb0990f84(cx, fp.wrapping_add(5120), v2, bsl_r(v97, splat(4294967295u32 as u32), v40), a6, a7, a8);
					if ((v99 != 4294967295u32)) {
						v106 = v99;
						break 'b22;
					} else {
						v103 = v38.wrapping_add(a7);
						if ((v103 < v34)) {
							v106 = v103;
							break 'b22;
						} else {
							v106 = v34;
							break 'b22;
						}
					}
				}
				'b27: {
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned(v106);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v114 = (((v26 as u64)) as *const u32).read_unaligned();
					v116 = fla((fp as u64).wrapping_add(3588), 8);
					v117 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v120 = clt_r(add_r(splat(v39 as u32), v117), splat(a7 as u32));
					v121 = and_r(v2, v120);
					v122 = bic_r(v2, v120);
					v123 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v125 = bsl_r(v122, splat(a7 as u32), add_r(splat(v39 as u32), v123));
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned((words1(v125)[last(&v18)] as u32));
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v131 = (((v26 as u64)) as *const u32).read_unaligned();
				v133 = any(&v2);
				if v133 {
					'b35: {
						v135 = (v131 < a7);
						if v135 {
							v138 = (v114 < v34);
							v141 = v138;
							break 'b35;
						} else {
							v141 = v135;
							break 'b35;
						}
					}
					if v141 {
						(v38, v39) = (v114, v131);
						continue 'l12;
					} else {
						(v46, v47) = (v114, v131);
						break 'b13;
					}
				} else {
					(v46, v47) = (v114, v131);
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

