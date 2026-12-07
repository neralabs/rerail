//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `sk_reading`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idfc89f8e495879bf(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v8: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v84: u32;
	let mut v92: R<4>;
	let mut v93: u32;
	let mut v116: R<4>;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v158: R<2>;
	let mut v159: u64;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v154: bool;
	let mut v162: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v210: R<4>;
	let mut v219: R<2>;
	let mut v220: u64;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<4>;
	let mut v185: R<4>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v225: bool;
	let mut v217: bool;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v193: u64;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v439: R<4>;
	let mut v444: R<2>;
	let mut v244: R<4>;
	let mut v246: R<4>;
	let mut v247: bool;
	let mut v230: R<2>;
	let mut v232: R<4>;
	let mut v290: R<2>;
	let mut v291: u64;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v296: bool;
	let mut v288: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v264: R<4>;
	let mut v267: R<4>;
	let mut v270: R<4>;
	let mut v319: R<4>;
	let mut v320: R<4>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v333: R<4>;
	let mut v336: R<4>;
	let mut v337: bool;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v359: R<2>;
	let mut v360: u64;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v340: u64;
	let mut v364: bool;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v272: u64;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v381: R<4>;
	let mut v383: R<4>;
	let mut v384: bool;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v388: R<2>;
	let mut v391: R<2>;
	let mut v408: R<4>;
	let mut v410: R<4>;
	let mut v411: R<4>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v420: R<4>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v401: R<4>;
	let mut v405: u64;
	'b5: {
		v8 = k;
		v24 = (l64(a0)[first(&v8) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = (l64(a3)[first(&v8) & 7] as u64);
		v30 = eq64(a3, splat64(v28 as u64));
		v31 = bic_r(v8, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			v35 = fla((fp as u64).wrapping_add(1024), 24);
			stj_u64(v8, a0, |j| (((fp as u64).wrapping_add(1024)).wrapping_add(j as u64 * 24)) as *mut u8);
			v37 = fla((fp as u64).wrapping_add(1032), 24);
			stj_u32(v8, a1, |j| (((fp as u64).wrapping_add(1032)).wrapping_add(j as u64 * 24)) as *mut u8);
			v39 = fla((fp as u64).wrapping_add(1036), 24);
			stj_u32(v8, a2, |j| (((fp as u64).wrapping_add(1036)).wrapping_add(j as u64 * 24)) as *mut u8);
			v41 = fla((fp as u64).wrapping_add(1040), 24);
			stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1040)).wrapping_add(j as u64 * 24)) as *mut u8);
			v43 = i31e8c4ddd0eb1e4b(cx, fp.wrapping_add(5632), v8, v35);
			v46 = cne_r(v43, splat(1u32 as u32));
			v47 = and_r(v8, v46);
			v48 = bic_r(v8, v47);
			v49 = any(&v48);
			if v49 {
				'b9: {
					v55 = i31e8c4ddd0eb1e4b(cx, fp.wrapping_add(5632), v48, v35);
					v56 = v55;
					v57 = ic6f8d3a5c8fa980c(cx, fp.wrapping_add(5632), v48, v35);
					if v49 {
						(v60, v61, v62) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
						'l8: loop {
							v63 = i31e8c4ddd0eb1e4b(cx, fp.wrapping_add(5632), v48, v35);
							v64 = v63;
							v66 = cgt_r(v64, splat(40u32 as u32));
							v67 = bic_r(v48, v66);
							v72 = add64(v60, bsl_w(v67, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(splat(40u32 as u32), v64), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64)));
							v74 = ceq_r(v64, splat(0u32 as u32));
							v75 = bic_r(v48, v74);
							v77 = add_r(v61, bsl_r(v75, splat(0u32 as u32), splat(1u32 as u32)));
							if v49 {
								v84 = v62.wrapping_add(1u32);
								if v49 {
									if ((v84 < 256u32)) {
										(v60, v61, v62) = (v72, v77, v84);
										continue 'l8;
									} else {
										(v79, v80) = (v72, v77);
										break 'b9;
									}
								} else {
									(v79, v80) = (v72, v77);
									break 'b9;
								}
							} else {
								(v79, v80) = (v72, v77);
								break 'b9;
							}
						}
					} else {
						(v79, v80) = (splat64(0u64 as u64), splat(0u32 as u32));
						break 'b9;
					}
				}
				'b17: {
					if v49 {
						(v92, v93) = (splat64(0u64 as u64), 0u32);
						'l16: loop {
							v94 = ic6f8d3a5c8fa980c(cx, fp.wrapping_add(5632), v48, v35);
							v96 = shr64(v94, (1u64 as u32) % 64);
							v102 = sx64((lo::<2, 4>(eor_r(v96, sub64(R([vdupq_n_u32(0); 4]), and_r(v94, splat64(1u64 as u64)))))));
							v104 = lt64s(v102, splat64((0i64 as i64) as u64));
							v105 = bic_r(v48, v104);
							v108 = bsl_w(v105, v102, sub64(R([vdupq_n_u32(0); 4]), v102));
							v110 = add64(v92, mul64(v108, v108));
							v112 = lt64(v110, v92);
							v113 = bic_r(v48, v112);
							v114 = bsl_w(v113, v110, splat64(18446744073709551615u64 as u64));
							if v49 {
								v128 = v93.wrapping_add(1u32);
								if v49 {
									if ((v128 < 256u32)) {
										(v92, v93) = (v114, v128);
										continue 'l16;
									} else {
										v116 = v114;
										break 'b17;
									}
								} else {
									v116 = v114;
									break 'b17;
								}
							} else {
								v116 = v114;
								break 'b17;
							}
						}
					} else {
						v116 = splat64(0u64 as u64);
						break 'b17;
					}
				}
				v117 = ic6f8d3a5c8fa980c(cx, fp.wrapping_add(5632), v48, v35);
				v118 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
				v120 = ceq_r(v118, R([vdupq_n_u32(0); 2]));
				v121 = and_r(v48, v120);
				v122 = orr_r(v47, v121);
				v123 = bic_r(v48, v122);
				v124 = any(&v123);
				if v124 {
					'b32: {
						v137 = ceq_r(v56, splat(0u32 as u32));
						v138 = and_r(v123, v137);
						v139 = bic_r(v123, v137);
						v140 = any(&v138);
						if v140 {
							v144 = lt64(splat64(64u64 as u64), v117);
							v145 = and_r(v138, v144);
							v146 = orr_r(v122, v145);
							v147 = bic_r(v138, v146);
							v148 = any(&v147);
							if v148 {
								(v158, v159, v160, v161) = (v147, 0u64, splat64((0i64 as i64) as u64), splat64(0u64 as u64));
								'l33: loop {
									v162 = any(&v158);
									if v162 {
										v164 = lt64(splat64(v159 as u64), v117);
										v165 = v164;
										v166 = and_r(v158, v165);
										v167 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
										v169 = and_r(v164, v167);
										v170 = and_r(v158, v169);
										v171 = any(&v170);
										if v171 {
											v174 = ic6f8d3a5c8fa980c(cx, fp.wrapping_add(5632), v170, v35);
											v175 = ic6f8d3a5c8fa980c(cx, fp.wrapping_add(5632), v170, v35);
											v178 = lt64s(splat64((0i64 as i64) as u64), v175);
											v179 = bic_r(v170, v178);
											v181 = cat_w(bsl_r(v179, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
											v185 = bsl_w(v170, add64(v160, v181), v160);
											v188 = bsl_w(v170, add64(v161, mul64(v175, v175)), v161);
											v189 = bic_r(v170, v146);
											v190 = any(&v189);
											if v190 {
												v193 = v159.wrapping_add(1u64);
												(v158, v159, v160, v161) = (v189, v193, v185, v188);
												continue 'l33;
											} else {
												(v151, v152, v153) = (v146, v188, v185);
												break 'b32;
											}
										} else {
											(v151, v152, v153) = (v146, v161, v160);
											break 'b32;
										}
									} else {
										(v151, v152, v153) = (v146, v161, v160);
										break 'b32;
									}
								}
							} else {
								(v151, v152, v153) = (v146, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
								break 'b32;
							}
						} else {
							(v151, v152, v153) = (v122, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b32;
						}
					}
					'b40: {
						v154 = any(&v139);
						if v154 {
							'b44: {
								v197 = ceq_r(v56, splat(1u32 as u32));
								v198 = and_r(v139, v197);
								v199 = bic_r(v139, v197);
								v200 = any(&v198);
								if v200 {
									v210 = ic6f8d3a5c8fa980c(cx, fp.wrapping_add(5632), v198, v35);
									(v219, v220, v221, v222, v223, v224) = (v198, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v151, v152);
									'l43: loop {
										'b57: {
											v225 = any(&v219);
											if v225 {
												v234 = lt64(splat64(v220 as u64), v117);
												v235 = v234;
												v236 = and_r(v219, v235);
												v237 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
												v239 = and_r(v234, v237);
												v240 = and_r(v219, v239);
												v241 = any(&v240);
												if v241 {
													'b64: {
														v244 = ic6f8d3a5c8fa980c(cx, fp.wrapping_add(5632), v240, v35);
														v246 = bsl_w(v240, add64(v221, v244), v221);
														v247 = (v220 > 0u64);
														if v247 {
															v251 = bsl_r(v240, eq64(v244, splat64(0u64 as u64)), splat(if v247 { u32::MAX } else { 0 }));
															v254 = v251;
															break 'b64;
														} else {
															v254 = splat(if v247 { u32::MAX } else { 0 });
															break 'b64;
														}
													}
													'b76: {
														v257 = orr_r(v254, ge64(v246, splat64(4096u64 as u64)));
														v258 = and_r(v240, v257);
														v259 = bsl_r(v258, splat(if false { u32::MAX } else { 0 }), v222);
														v260 = orr_r(v223, v258);
														v261 = bic_r(v240, v260);
														v262 = any(&v261);
														if v262 {
															v264 = ic6f8d3a5c8fa980c(cx, fp.wrapping_add(5632), v261, v35);
															v267 = bsl_w(v261, add64(v224, mul64(v264, v264)), v224);
															v270 = v267;
															break 'b76;
														} else {
															v270 = v224;
															break 'b76;
														}
													}
													if v262 {
														v272 = v220.wrapping_add(1u64);
														(v219, v220, v221, v222, v223, v224) = (v261, v272, v246, v259, v260, v270);
														continue 'l43;
													} else {
														(v227, v228, v229) = (v260, v259, v270);
														break 'b57;
													}
												} else {
													(v227, v228, v229) = (v223, v222, v224);
													break 'b57;
												}
											} else {
												(v227, v228, v229) = (v223, v222, v224);
												break 'b57;
											}
										}
										v230 = bic_r(v198, v227);
										v232 = bsl_w(v230, v117, v153);
										(v213, v214, v215, v216) = (v228, v227, v232, v229);
										break 'b44;
									}
								} else {
									(v213, v214, v215, v216) = (splat(if false { u32::MAX } else { 0 }), v151, v153, v152);
									break 'b44;
								}
							}
							v217 = any(&v199);
							if v217 {
								'b63: {
									v276 = ceq_r(v56, splat(2u32 as u32));
									v277 = and_r(v199, v276);
									v278 = bic_r(v199, v276);
									v279 = any(&v277);
									if v279 {
										(v290, v291, v292, v293, v294, v295) = (v277, 0u64, v213, v214, v215, v216);
										'l62: loop {
											'b73: {
												v296 = any(&v290);
												if v296 {
													v309 = lt64(splat64(v291 as u64), v117);
													v310 = v309;
													v311 = and_r(v290, v310);
													v312 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
													v314 = and_r(v309, v312);
													v315 = and_r(v290, v314);
													v316 = any(&v315);
													if v316 {
														v319 = ic6f8d3a5c8fa980c(cx, fp.wrapping_add(5632), v315, v35);
														v320 = ic6f8d3a5c8fa980c(cx, fp.wrapping_add(5632), v315, v35);
														v322 = ge64(v319, splat64(4294967296u64 as u64));
														v323 = and_r(v315, v322);
														v324 = bsl_r(v323, splat(if false { u32::MAX } else { 0 }), v292);
														v325 = orr_r(v293, v323);
														v326 = bic_r(v315, v325);
														v328 = lt64(splat64(0u64 as u64), v320);
														v329 = and_r(v326, v328);
														v333 = bsl_w(v329, add64(v294, splat64(1u64 as u64)), v294);
														v336 = bsl_w(v329, add64(v295, mul64(v320, v320)), v295);
														v337 = any(&v326);
														if v337 {
															v340 = v291.wrapping_add(1u64);
															(v290, v291, v292, v293, v294, v295) = (v326, v340, v324, v325, v333, v336);
															continue 'l62;
														} else {
															(v298, v299, v300, v301) = (v325, v324, v333, v336);
															break 'b73;
														}
													} else {
														(v298, v299, v300, v301) = (v293, v292, v294, v295);
														break 'b73;
													}
												} else {
													(v298, v299, v300, v301) = (v293, v292, v294, v295);
													break 'b73;
												}
											}
											v302 = bic_r(v277, v298);
											v304 = lt64(splat64(1024u64 as u64), v117);
											v305 = and_r(v302, v304);
											v306 = bsl_r(v305, splat(if false { u32::MAX } else { 0 }), v299);
											v307 = orr_r(v298, v305);
											(v284, v285, v286, v287) = (v306, v307, v300, v301);
											break 'b63;
										}
									} else {
										(v284, v285, v286, v287) = (v213, v214, v215, v216);
										break 'b63;
									}
								}
								v288 = any(&v278);
								if v288 {
									'b80: {
										v344 = ceq_r(v56, splat(3u32 as u32));
										v345 = and_r(v278, v344);
										v346 = bic_r(v278, v344);
										v347 = any(&v345);
										if v347 {
											(v359, v360, v361, v362, v363) = (v345, 0u64, splat64(0u64 as u64), v284, v285);
											'l79: loop {
												'b87: {
													v364 = any(&v359);
													if v364 {
														v371 = lt64(splat64(v360 as u64), v117);
														v372 = v371;
														v373 = and_r(v359, v372);
														v374 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
														v376 = and_r(v371, v374);
														v377 = and_r(v359, v376);
														v378 = any(&v377);
														if v378 {
															'b92: {
																v381 = ic6f8d3a5c8fa980c(cx, fp.wrapping_add(5632), v377, v35);
																v383 = bsl_w(v377, add64(v361, v381), v361);
																v384 = (v360 > 0u64);
																if v384 {
																	v388 = bsl_r(v377, eq64(v381, splat64(0u64 as u64)), splat(if v384 { u32::MAX } else { 0 }));
																	v391 = v388;
																	break 'b92;
																} else {
																	v391 = splat(if v384 { u32::MAX } else { 0 });
																	break 'b92;
																}
															}
															'b95: {
																v394 = orr_r(v391, ge64(v383, splat64(8192u64 as u64)));
																v395 = and_r(v377, v394);
																v396 = bsl_r(v395, splat(if false { u32::MAX } else { 0 }), v362);
																v397 = orr_r(v363, v395);
																v398 = bic_r(v377, v397);
																v399 = any(&v398);
																if v399 {
																	v401 = ic6f8d3a5c8fa980c(cx, fp.wrapping_add(5632), v398, v35);
																	break 'b95;
																} else {
																	break 'b95;
																}
															}
															if v399 {
																v405 = v360.wrapping_add(1u64);
																(v359, v360, v361, v362, v363) = (v398, v405, v383, v396, v397);
																continue 'l79;
															} else {
																(v366, v367) = (v397, v396);
																break 'b87;
															}
														} else {
															(v366, v367) = (v363, v362);
															break 'b87;
														}
													} else {
														(v366, v367) = (v363, v362);
														break 'b87;
													}
												}
												v368 = bic_r(v345, v366);
												v369 = any(&v368);
												if v369 {
													v408 = if7dfc10672176853(cx, fp.wrapping_add(5632), v368, v79, v80, v57);
													v410 = bsl_w(v368, v408, v286);
													v411 = icbb9f74aa9893f90(cx, fp.wrapping_add(5632), v368, v57, v57);
													v413 = lt64(v116, v57);
													v414 = bic_r(v368, v413);
													v416 = lt64(v411, v116);
													v417 = bic_r(v414, v416);
													v420 = bsl_w(v368, bsl_w(v414, bsl_w(v417, v116, v411), v57), v287);
													(v352, v353, v354, v355) = (v367, v366, v410, v420);
													break 'b80;
												} else {
													(v352, v353, v354, v355) = (v367, v366, v286, v287);
													break 'b80;
												}
											}
										} else {
											(v352, v353, v354, v355) = (v284, v285, v286, v287);
											break 'b80;
										}
									}
									v356 = bsl_r(v346, splat(if false { u32::MAX } else { 0 }), v352);
									v357 = orr_r(v353, v346);
									(v203, v204, v205, v206) = (v357, v356, v354, v355);
									break 'b40;
								} else {
									(v203, v204, v205, v206) = (v285, v284, v286, v287);
									break 'b40;
								}
							} else {
								(v203, v204, v205, v206) = (v214, v213, v215, v216);
								break 'b40;
							}
						} else {
							(v203, v204, v205, v206) = (v151, splat(if false { u32::MAX } else { 0 }), v153, v152);
							break 'b40;
						}
					}
					v207 = bic_r(v123, v203);
					v208 = any(&v207);
					if v208 {
						v423 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
						v424 = ceq_r(v423, R([vdupq_n_u32(0); 2]));
						v425 = v424;
						v426 = bic_r(v207, v425);
						v427 = ld_u32(((fp as u64).wrapping_add(1032)) as *const u8, iota(0), 24);
						v430 = orr_r(v424, cne_r(v427, a2));
						v431 = and_r(v207, v430);
						v432 = bsl_r(v431, splat(if false { u32::MAX } else { 0 }), v204);
						v433 = orr_r(v203, v431);
						v434 = bic_r(v207, v433);
						v435 = any(&v434);
						if v435 {
							sta_u64(a3, v434, v57);
							v439 = add64(a3, splat64(8u64 as u64));
							sta_u64(v439, v434, v205);
							sta_u64(add64(a3, splat64(16u64 as u64)), v434, v206);
							v444 = bsl_r(v434, splat(if true { u32::MAX } else { 0 }), v432);
							v53 = v444;
							break 'b5;
						} else {
							v53 = v432;
							break 'b5;
						}
					} else {
						v53 = v204;
						break 'b5;
					}
				} else {
					v53 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v51 = i5079f8d2f1c4b684(cx, fp.wrapping_add(0), v8, v24, a1, a2, v28);
			v53 = v51;
			break 'b5;
		}
	}
	return v53;
}

/// `merge_enc_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idfcdeabdd6f67bca(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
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
				v68 = i81472c7df5287549(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i52b73c944a8ceaf5(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `ch_reads_none`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idff7c0156381402a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: u32;
	let mut v17: R<2>;
	let mut v20: R<2>;
	'b3: {
		v2 = k;
		v6 = (((a0.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v8 = eq64(a1, splat64(((v6 as i64)) as u64));
		v9 = v8;
		v10 = bic_r(v2, v9);
		v11 = any(&v10);
		if v11 {
			v14 = (((a0.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v17 = bsl_r(v10, eq64(a1, splat64(((v14 as i64)) as u64)), v8);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v8;
			break 'b3;
		}
	}
	return v20;
}

/// `wv_doc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie06feeb09ae13316(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u64, a4: u64) {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v31: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v45: R<4>;
	let mut v51: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	v1 = k;
	v16 = fla((fp as u64).wrapping_add(6656), 176);
	v17 = mul_r(splat(8u32 as u32), a2);
	v23 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v25 = i384f666445c570fb(cx, fp.wrapping_add(23552), v1, a0, (lo::<2, 4>(v23)));
	v31 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v37 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v39 = i384f666445c570fb(cx, fp.wrapping_add(23552), v1, a0, (lo::<2, 4>(v37)));
	v45 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v51 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v57 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v59 = i384f666445c570fb(cx, fp.wrapping_add(23552), v1, a0, (lo::<2, 4>(v57)));
	v60 = fla((fp as u64).wrapping_add(25344), 176);
	stj_u64(v1, add64(v25, v31), |j| (((fp as u64).wrapping_add(25344)).wrapping_add(j as u64 * 176)) as *mut u8);
	v64 = fla((fp as u64).wrapping_add(25352), 176);
	stj_u64(v1, add64(v39, v45), |j| (((fp as u64).wrapping_add(25352)).wrapping_add(j as u64 * 176)) as *mut u8);
	v68 = fla((fp as u64).wrapping_add(25360), 176);
	stj_u64(v1, v59, |j| (((fp as u64).wrapping_add(25360)).wrapping_add(j as u64 * 176)) as *mut u8);
	v70 = fla((fp as u64).wrapping_add(25368), 176);
	stj_u64(v1, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(25368)).wrapping_add(j as u64 * 176)) as *mut u8);
	v72 = fla((fp as u64).wrapping_add(25376), 176);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(25376)).wrapping_add(j as u64 * 176)) as *mut u8);
	v74 = ld_u64(((fp as u64).wrapping_add(25352)) as *const u8, iota(0), 176);
	ie4c1efb8dd2e323a(cx, fp.wrapping_add(36864), v1, v74, v51, add64(v60, splat64(40u64 as u64)));
	v77 = fla((fp as u64).wrapping_add(31232), 176);
	cpyb((fp as u64).wrapping_add(31232), (fp as u64).wrapping_add(25344), &v1, 176);
	v79 = fla((fp as u64).wrapping_add(12288), 176);
	cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(31232), &v1, 176);
	cpyb((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(12288), &v1, 176);
	v82 = fla((fp as u64).wrapping_add(6688), 176);
	stj_u64(v1, splat64(a4 as u64), |j| (((fp as u64).wrapping_add(6688)).wrapping_add(j as u64 * 176)) as *mut u8);
	v84 = fla((fp as u64).wrapping_add(17920), 176);
	cpyb((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(6656), &v1, 176);
	return ;
}

/// `uglycl_gate_run_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie0a1acfe5a30e61c(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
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
				v60 = i81472c7df5287549(cx, fp.wrapping_add(27136), v52, v58);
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
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `rl_head`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie0b68d1e8e9a32dd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let mut v0: R<2>;
	let mut v21: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v47: u32;
	let mut v55: u32;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v37 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v47 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v47;
							break 'b6;
						} else {
							v55 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v21 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `replaced_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie0b7a8fc35bd2b09(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v146: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v75: R<2>;
	let mut v154: R<2>;
	let mut v196: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v156: u32;
	let mut v161: u64;
	let mut v162: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v95: R<2>;
	let mut v157: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v101: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v175: u32;
	let mut v218: R<2>;
	let mut v103: R<2>;
	let mut v143: R<2>;
	let mut v224: R<4>;
	let mut v228: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v105: R<2>;
	let mut v106: u32;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v237: bool;
	let mut v313: u32;
	let mut v306: u64;
	let mut v308: u64;
	let mut v311: u32;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v231: R<2>;
	let mut v135: u32;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v254: R<2>;
	let mut v315: u32;
	let mut v316: R<2>;
	let mut v260: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v398: R<2>;
	let mut v317: u32;
	let mut v318: bool;
	let mut v262: R<2>;
	let mut v302: R<2>;
	let mut v400: u32;
	let mut v405: R<2>;
	let mut v407: u64;
	let mut v408: R<2>;
	let mut v325: R<4>;
	let mut v327: u64;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v333: R<2>;
	let mut v264: R<2>;
	let mut v265: u32;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v280: u64;
	let mut v281: R<2>;
	let mut v401: R<2>;
	let mut v402: R<4>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<4>;
	let mut v270: R<4>;
	let mut v272: R<4>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v421: u32;
	let mut v341: R<2>;
	let mut v294: u32;
	let mut v345: R<2>;
	let mut v347: R<2>;
	let mut v387: u32;
	let mut v349: R<2>;
	let mut v350: u32;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v365: u64;
	let mut v366: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<4>;
	let mut v355: R<4>;
	let mut v357: R<4>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v379: u32;
	'b5: {
		v2 = k;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v21 = mul_r(splat(4u32 as u32), a3);
		v22 = cat_w(v21, R([vdupq_n_u32(0); 2]));
		v26 = ld_u32((0u64.wrapping_add((v20 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v21), 1);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = ld_u32((0u64.wrapping_add((v33 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v30, v21), 1);
				v39 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
				v40 = and_r(v30, v39);
				v41 = any(&v40);
				if v41 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v41 {
									v61 = fla((fp as u64).wrapping_add(7680), 368);
									v62 = fla((fp as u64).wrapping_add(19456), 368);
									i8689925fd29acbdc(cx, fp.wrapping_add(44032), v40, a0, a1, a2, a3, a5);
									v64 = fla((fp as u64).wrapping_add(62976), 368);
									cpyb((fp as u64).wrapping_add(19456), (fp as u64).wrapping_add(62976), &v40, 368);
									cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(19456), &v40, 368);
									v67 = i14634d8a6843aa61(cx, fp.wrapping_add(44032), v40, v61);
									(v70, v71, v72) = (v40, v67, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v73 = any(&v70);
											if v73 {
												v81 = cne_r(v71, splat(4294967295u32 as u32));
												v82 = and_r(v70, v81);
												v83 = any(&v82);
												if v83 {
													'b45: {
														v86 = i294ea44e97d7f94e(cx, fp.wrapping_add(44032), v82, a0, a1, v71, a2, a3, a5);
														v87 = v86;
														v88 = and_r(v82, v87);
														v89 = any(&v88);
														if v89 {
															'b54: {
																if ((a6 != 0u64)) {
																	'b63: {
																		if v89 {
																			if ((0u32 < a4)) {
																				(v105, v106) = (v88, 0u32);
																				'l69: loop {
																					v107 = add_r(a7, v72);
																					v108 = i682bb0f122bca55e(cx, fp.wrapping_add(53760), v105, a0, splat(a1 as u32), v71);
																					v109 = fla((fp as u64).wrapping_add(50432), 80);
																					id9d54fb3f9a63d3e(cx, fp.wrapping_add(53760), v105, a0, v108);
																					v111 = fla((fp as u64).wrapping_add(62464), 80);
																					cpyb((fp as u64).wrapping_add(50432), (fp as u64).wrapping_add(62464), &v105, 80);
																					v113 = i09973015d4c5aecc(cx, fp.wrapping_add(53760), v105, v109, v71, splat(v106 as u32));
																					id97c77068fe33fd1(cx, fp.wrapping_add(44032), v105, a6, v107, v106, v113);
																					v115 = bic_r(v105, v29);
																					v116 = any(&v115);
																					if v116 {
																						v135 = v106.wrapping_add(1u32);
																						if v116 {
																							if ((v135 < a4)) {
																								(v105, v106) = (v115, v135);
																								continue 'l69;
																							} else {
																								break 'b63;
																							}
																						} else {
																							break 'b63;
																						}
																					} else {
																						break 'b63;
																					}
																				}
																			} else {
																				break 'b63;
																			}
																		} else {
																			break 'b63;
																		}
																	}
																	v118 = bic_r(v88, v29);
																	v119 = add_r(a7, v72);
																	v121 = (((base_on(&v118, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v122 = mul_r(splat(4u32 as u32), v119);
																	{ let i = words2(v122); stj_u32(v118, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v121 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	ice2d2debfc5c7dff(cx, fp.wrapping_add(45568), v118, a6, v119, (-1i64 as i32));
																	v101 = v118;
																	break 'b54;
																} else {
																	v101 = v88;
																	break 'b54;
																}
															}
															v103 = bsl_r(v101, add_r(v72, splat(1u32 as u32)), v72);
															v95 = v103;
															break 'b45;
														} else {
															v95 = v72;
															break 'b45;
														}
													}
													v96 = bic_r(v82, v29);
													v97 = any(&v96);
													if v97 {
														v143 = i14634d8a6843aa61(cx, fp.wrapping_add(44032), v96, v61);
														(v70, v71, v72) = (v96, v143, v95);
														continue 'l18;
													} else {
														v75 = v95;
														break 'b31;
													}
												} else {
													v75 = v72;
													break 'b31;
												}
											} else {
												v75 = v72;
												break 'b31;
											}
										}
										v76 = bic_r(v40, v29);
										v77 = bsl_r(v76, v75, splat(0u32 as u32));
										v78 = orr_r(v29, v76);
										(v49, v50) = (v78, v77);
										break 'b8;
									}
								} else {
									(v49, v50) = (v29, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v54 = orr_r(v29, v40);
					(v49, v50) = (v54, splat(0u32 as u32));
					break 'b8;
				} else {
					(v49, v50) = (v29, splat(0u32 as u32));
					break 'b8;
				}
			}
			v51 = bic_r(v30, v49);
			v52 = any(&v51);
			if v52 {
				v146 = (a1 == 4294967295u32);
				if v146 {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v156 = 0u32;
										'l39: loop {
											v157 = iedd7398fd8dc28ae(cx, fp.wrapping_add(44032), v51, a2, a3, v156);
											id97c77068fe33fd1(cx, fp.wrapping_add(44032), v51, a6, a7, v156, v157);
											if v52 {
												v175 = v156.wrapping_add(1u32);
												if v52 {
													if ((v175 < a4)) {
														v156 = v175;
														continue 'l39;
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
								} else {
									break 'b34;
								}
							}
							v161 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v162 = mul_r(splat(4u32 as u32), a7);
							stg_u32_o((0u64.wrapping_add((v161 as u64)).wrapping_add((a6 as u64))) as *mut u8, v162, 1, v51, splat((1i64 as i32) as u32));
							ice2d2debfc5c7dff(cx, fp.wrapping_add(45568), v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v154 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v154;
					break 'b5;
				} else {
					if v52 {
						v183 = fla((fp as u64).wrapping_add(7424), 368);
						v184 = fla((fp as u64).wrapping_add(19200), 368);
						i8689925fd29acbdc(cx, fp.wrapping_add(44032), v51, a0, a1, a2, a3, a5);
						v186 = fla((fp as u64).wrapping_add(62976), 368);
						cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(62976), &v51, 368);
						cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(19200), &v51, 368);
						v189 = i14634d8a6843aa61(cx, fp.wrapping_add(44032), v51, v183);
						(v192, v193, v194, v195) = (v51, v189, v50, v49);
						'l28: loop {
							'b42: {
								v196 = any(&v192);
								if v196 {
									v204 = cne_r(v193, splat(4294967295u32 as u32));
									v205 = and_r(v192, v204);
									v206 = any(&v205);
									if v206 {
										v209 = i294ea44e97d7f94e(cx, fp.wrapping_add(44032), v205, a0, a1, v193, a2, a3, a4);
										v210 = v209;
										v211 = and_r(v205, v210);
										v212 = bsl_r(v211, splat(0u32 as u32), v194);
										v213 = orr_r(v195, v211);
										v214 = bic_r(v205, v213);
										v215 = any(&v214);
										if v215 {
											v218 = i14634d8a6843aa61(cx, fp.wrapping_add(44032), v214, v183);
											(v192, v193, v194, v195) = (v214, v218, v212, v213);
											continue 'l28;
										} else {
											(v198, v199) = (v213, v212);
											break 'b42;
										}
									} else {
										(v198, v199) = (v195, v194);
										break 'b42;
									}
								} else {
									(v198, v199) = (v195, v194);
									break 'b42;
								}
							}
							v200 = bic_r(v51, v198);
							v201 = any(&v200);
							if v201 {
								'b77: {
									if ((a5 > 0u32)) {
										v224 = fla((fp as u64).wrapping_add(31232), 368);
										i8689925fd29acbdc(cx, fp.wrapping_add(44032), v200, a0, a1, a2, a3, a5);
										cpyb((fp as u64).wrapping_add(31232), (fp as u64).wrapping_add(62976), &v200, 368);
										cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(31232), &v200, 368);
										v228 = i14634d8a6843aa61(cx, fp.wrapping_add(44032), v200, v183);
										(v234, v235, v236) = (v200, v228, splat(0u32 as u32));
										'l66: loop {
											v237 = any(&v234);
											if v237 {
												v240 = cne_r(v235, splat(4294967295u32 as u32));
												v241 = and_r(v234, v240);
												v242 = any(&v241);
												if v242 {
													'b92: {
														v245 = i294ea44e97d7f94e(cx, fp.wrapping_add(44032), v241, a0, a1, v235, a2, a3, a5);
														v246 = v245;
														v247 = and_r(v241, v246);
														v248 = any(&v247);
														if v248 {
															'b99: {
																if ((a6 != 0u64)) {
																	'b109: {
																		if v248 {
																			if ((0u32 < a4)) {
																				(v264, v265) = (v247, 0u32);
																				'l112: loop {
																					v266 = add_r(a7, v236);
																					v267 = i682bb0f122bca55e(cx, fp.wrapping_add(53760), v264, a0, splat(a1 as u32), v235);
																					v268 = fla((fp as u64).wrapping_add(50432), 80);
																					id9d54fb3f9a63d3e(cx, fp.wrapping_add(53760), v264, a0, v267);
																					v270 = fla((fp as u64).wrapping_add(62464), 80);
																					cpyb((fp as u64).wrapping_add(50432), (fp as u64).wrapping_add(62464), &v264, 80);
																					v272 = i09973015d4c5aecc(cx, fp.wrapping_add(53760), v264, v268, v235, splat(v265 as u32));
																					id97c77068fe33fd1(cx, fp.wrapping_add(44032), v264, a6, v266, v265, v272);
																					v274 = bic_r(v264, v198);
																					v275 = any(&v274);
																					if v275 {
																						v294 = v265.wrapping_add(1u32);
																						if v275 {
																							if ((v294 < a4)) {
																								(v264, v265) = (v274, v294);
																								continue 'l112;
																							} else {
																								break 'b109;
																							}
																						} else {
																							break 'b109;
																						}
																					} else {
																						break 'b109;
																					}
																				}
																			} else {
																				break 'b109;
																			}
																		} else {
																			break 'b109;
																		}
																	}
																	v277 = bic_r(v247, v198);
																	v278 = add_r(a7, v236);
																	v280 = (((base_on(&v277, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v281 = mul_r(splat(4u32 as u32), v278);
																	{ let i = words2(v281); stj_u32(v277, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v280 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	ice2d2debfc5c7dff(cx, fp.wrapping_add(45568), v277, a6, v278, (-1i64 as i32));
																	v260 = v277;
																	break 'b99;
																} else {
																	v260 = v247;
																	break 'b99;
																}
															}
															v262 = bsl_r(v260, add_r(v236, splat(1u32 as u32)), v236);
															v254 = v262;
															break 'b92;
														} else {
															v254 = v236;
															break 'b92;
														}
													}
													v255 = bic_r(v241, v198);
													v256 = any(&v255);
													if v256 {
														v302 = i14634d8a6843aa61(cx, fp.wrapping_add(44032), v255, v183);
														(v234, v235, v236) = (v255, v302, v254);
														continue 'l66;
													} else {
														v231 = v254;
														break 'b77;
													}
												} else {
													v231 = v236;
													break 'b77;
												}
											} else {
												v231 = v236;
												break 'b77;
											}
										}
									} else {
										'b72: {
											if v146 {
												v313 = 0u32;
												break 'b72;
											} else {
												v306 = (fp as u64).wrapping_add(49920);
												i5b162e18c64da9ee(cx, fp.wrapping_add(53248), v200, a0, a1);
												v308 = (fp as u64).wrapping_add(61952);
												core::ptr::copy((v308 as u64) as *const u8, (v306 as u64) as *mut u8, 80);
												v311 = (((v306.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												v313 = v311;
												break 'b72;
											}
										}
										if v201 {
											if ((0u32 < v313)) {
												(v315, v316) = (0u32, splat(0u32 as u32));
												'l96: loop {
													'b111: {
														v317 = ifcbdd89a670eaaa4(cx, fp.wrapping_add(53760), v200, a0, a1, v315);
														v318 = (v317 != 4294967295u32);
														if v318 {
															v325 = fla((fp as u64).wrapping_add(50432), 80);
															i5b162e18c64da9ee(cx, fp.wrapping_add(53760), v200, a0, v317);
															v327 = (fp as u64).wrapping_add(62464);
															cpy(at((fp as u64).wrapping_add(50432), iota(0), 80), [(v327 as u64); 8], &v200, 80);
															v329 = i36a619d5bd3d99b0(cx, fp.wrapping_add(53760), v200, splat64(a0 as u64), splat(a1 as u32), splat(v317 as u32), v325, splat(v315 as u32));
															v330 = bsl_r(v200, v329, splat(if v318 { u32::MAX } else { 0 }));
															v333 = v330;
															break 'b111;
														} else {
															v333 = splat(if v318 { u32::MAX } else { 0 });
															break 'b111;
														}
													}
													'b123: {
														v334 = v333;
														v335 = and_r(v200, v334);
														v336 = any(&v335);
														if v336 {
															'b130: {
																if ((a6 != 0u64)) {
																	'b137: {
																		if v336 {
																			if ((0u32 < a4)) {
																				(v349, v350) = (v335, 0u32);
																				'l140: loop {
																					v351 = add_r(a7, v316);
																					v352 = i682bb0f122bca55e(cx, fp.wrapping_add(53760), v349, a0, splat(a1 as u32), splat(v315 as u32));
																					v353 = fla((fp as u64).wrapping_add(50432), 80);
																					id9d54fb3f9a63d3e(cx, fp.wrapping_add(53760), v349, a0, v352);
																					v355 = fla((fp as u64).wrapping_add(62464), 80);
																					cpyb((fp as u64).wrapping_add(50432), (fp as u64).wrapping_add(62464), &v349, 80);
																					v357 = i09973015d4c5aecc(cx, fp.wrapping_add(53760), v349, v353, splat(v315 as u32), splat(v350 as u32));
																					id97c77068fe33fd1(cx, fp.wrapping_add(44032), v349, a6, v351, v350, v357);
																					v359 = bic_r(v349, v198);
																					v360 = any(&v359);
																					if v360 {
																						v379 = v350.wrapping_add(1u32);
																						if v360 {
																							if ((v379 < a4)) {
																								(v349, v350) = (v359, v379);
																								continue 'l140;
																							} else {
																								break 'b137;
																							}
																						} else {
																							break 'b137;
																						}
																					} else {
																						break 'b137;
																					}
																				}
																			} else {
																				break 'b137;
																			}
																		} else {
																			break 'b137;
																		}
																	}
																	v362 = bic_r(v335, v198);
																	v363 = add_r(a7, v316);
																	v365 = (((base_on(&v362, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v366 = mul_r(splat(4u32 as u32), v363);
																	{ let i = words2(v366); stj_u32(v362, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v365 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	ice2d2debfc5c7dff(cx, fp.wrapping_add(45568), v362, a6, v363, (-1i64 as i32));
																	v345 = v362;
																	break 'b130;
																} else {
																	v345 = v335;
																	break 'b130;
																}
															}
															v347 = bsl_r(v345, add_r(v316, splat(1u32 as u32)), v316);
															v341 = v347;
															break 'b123;
														} else {
															v341 = v316;
															break 'b123;
														}
													}
													if v201 {
														v387 = v315.wrapping_add(1u32);
														if v201 {
															if ((v387 < v313)) {
																(v315, v316) = (v387, v341);
																continue 'l96;
															} else {
																v231 = v341;
																break 'b77;
															}
														} else {
															v231 = v341;
															break 'b77;
														}
													} else {
														v231 = v341;
														break 'b77;
													}
												}
											} else {
												v231 = splat(0u32 as u32);
												break 'b77;
											}
										} else {
											v231 = splat(0u32 as u32);
											break 'b77;
										}
									}
								}
								'b95: {
									if ((a6 != 0u64)) {
										'b104: {
											if v201 {
												if ((0u32 < a4)) {
													v400 = 0u32;
													'l110: loop {
														v401 = add_r(a7, v231);
														v402 = iedd7398fd8dc28ae(cx, fp.wrapping_add(44032), v200, a2, a3, v400);
														id97c77068fe33fd1(cx, fp.wrapping_add(44032), v200, a6, v401, v400, v402);
														if v201 {
															v421 = v400.wrapping_add(1u32);
															if v201 {
																if ((v421 < a4)) {
																	v400 = v421;
																	continue 'l110;
																} else {
																	break 'b104;
																}
															} else {
																break 'b104;
															}
														} else {
															break 'b104;
														}
													}
												} else {
													break 'b104;
												}
											} else {
												break 'b104;
											}
										}
										v405 = add_r(a7, v231);
										v407 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v408 = mul_r(splat(4u32 as u32), v405);
										stg_u32_o((0u64.wrapping_add((v407 as u64)).wrapping_add((a6 as u64))) as *mut u8, v408, 1, v200, splat((1i64 as i32) as u32));
										ice2d2debfc5c7dff(cx, fp.wrapping_add(45568), v200, a6, v405, (1i64 as i32));
										break 'b95;
									} else {
										break 'b95;
									}
								}
								v398 = bsl_r(v200, add_r(v231, splat(1u32 as u32)), v199);
								v44 = v398;
								break 'b5;
							} else {
								v44 = v199;
								break 'b5;
							}
						}
					} else {
						v44 = v50;
						break 'b5;
					}
				}
			} else {
				v44 = v50;
				break 'b5;
			}
		} else {
			v44 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v44;
}

/// `plan_order_order_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie0d77bbd404bf76e(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v11: R<2>;
	let mut v49: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v72: u64;
	let mut v74: u64;
	let mut v87: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v126: R<2>;
	let mut v122: u32;
	let mut v124: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v128: R<2>;
	let mut v133: u64;
	let mut v134: u32;
	let mut v139: R<2>;
	let mut v144: u64;
	let mut v147: u64;
	let mut v148: u64;
	let mut v151: u64;
	let mut v155: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v157: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v174: u32;
	v11 = k;
	v49 = 0u32;
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7680);
	v58 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v11);
	v60 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = cne_r(a27, splat(0u32 as u32));
	v65 = and_r(v11, v64);
	v66 = bic_r(v11, v65);
	v67 = any(&v66);
	if v67 {
		'b7: {
			if ((v50 == 0u32)) {
				v72 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v57 as u64) as *const u8, (v72 as u64) as *mut u8, 176);
				v74 = i81472c7df5287549(cx, fp.wrapping_add(27136), v66, v72);
				if ((v74 != 0u64)) {
					(((v74.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v74.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v74.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v67 {
				if ((0u32 < v52)) {
					v87 = 0u32;
					'l13: loop {
						'b18: {
							v93 = ((v87.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v126 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v122 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v124 = bsl_r(v66, splat(if ((v122 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v126 = v124;
										break 'b19;
									}
								}
								v128 = bsl_r(v66, ceq_r(v126, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
								v115 = v128;
								break 'b18;
							} else {
								v115 = splat(if v101 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v116 = v115;
							v117 = and_r(v66, v116);
							v118 = any(&v117);
							if v118 {
								v133 = v94.wrapping_add((((160u32.wrapping_add(v50) as u64)).wrapping_mul(4u64)));
								v134 = (((v133 as u64)) as *const u32).read_unaligned();
								(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v139 = bic_r(v66, v116);
							if v118 {
								v144 = a1.wrapping_add((((v87.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
								v147 = a2.wrapping_add(((v87.wrapping_mul(v56) as u64)));
								v148 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v57 as u64) as *const u8, (v148 as u64) as *mut u8, 176);
								v151 = (((v147.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
								if ((v151 != 0u64)) {
									v161 = (((v144.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
									v162 = i658f86c8e68d155d(cx, fp.wrapping_add(28672), v117, v148, v161);
									v164 = (((v162.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v155 = v164;
									break 'b27;
								} else {
									if v118 {
										v168 = (((v144.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
										v169 = i658f86c8e68d155d(cx, fp.wrapping_add(28672), v117, v148, v168);
										v171 = (((v169.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
										v155 = v171;
										break 'b27;
									} else {
										v155 = v49;
										break 'b27;
									}
								}
							} else {
								v155 = v49;
								break 'b27;
							}
						}
						v157 = (words2(bsl_r(v139, splat(0u32 as u32), splat(v155 as u32)))[first(&v66) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v66, v94, v157);
						if v67 {
							v174 = v87.wrapping_add(1u32);
							if v67 {
								if ((v174 < v52)) {
									v87 = v174;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v66);
		return ;
	} else {
		return ;
	}
}

/// `drop_parts_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie0e311c3f6c43b28(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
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
				v60 = i81472c7df5287549(cx, fp.wrapping_add(27136), v52, v58);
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
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `change_rows_clear_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie10146b2ff1e74e4(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	let mut v79: u32;
	let mut v80: bool;
	let mut v87: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v112: u32;
	let mut v113: u64;
	let mut v115: u32;
	let mut v116: u32;
	let mut v118: u32;
	let mut v120: u32;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v137: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7936);
	v53 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v7);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v7, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v62 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v7, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v79 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 != 0u32);
			if v80 {
				v87 = v80;
				break 'b5;
			} else {
				v84 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v85 = (v84 != 0u32);
				v87 = v85;
				break 'b5;
			}
		}
		if v87 {
			return ;
		} else {
			v92 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v97 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v92, splat(v97 as u32));
			v100 = and_r(v7, v99);
			v101 = bic_r(v7, v100);
			v102 = any(&v101);
			if v102 {
				'b12: {
					v105 = (((v69.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					if ((((v105.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v112 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v113 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v101, v52, v112);
						v115 = (((v113.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v116 = 320u32.wrapping_add(v115);
						v118 = (((v113.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v120 = v116.wrapping_sub(v118).checked_div(4u32).unwrap_or(0);
						v123 = v120;
						break 'b12;
					} else {
						v123 = 0u32;
						break 'b12;
					}
				}
				v125 = clt_r(v92, splat(v123 as u32));
				v126 = and_r(v101, v125);
				v127 = any(&v126);
				if v127 {
					v129 = v66.wrapping_add(4u64);
					v130 = (((v129 as u64)) as *const u32).read_unaligned();
					v131 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v126, v52, v130);
					v132 = (((v129 as u64)) as *const u32).read_unaligned();
					v133 = i658f86c8e68d155d(cx, fp.wrapping_add(20480), v126, v52, v132);
					v135 = (((v133.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v137 = add_r(splat(v135 as u32), mul_r(splat(4u32 as u32), v92));
					stg_u32_o((0u64.wrapping_add((v131 as u64))) as *mut u8, v137, 1, v126, splat(0u32 as u32));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `enc_rel`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie15d3e85dd103af0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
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
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v26: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v64: u32;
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
						v41 = clt_r(a1, splat(8u32 as u32));
						v42 = bic_r(v21, v41);
						v45 = clt_r(splat(v22 as u32), bsl_r(v42, splat(8u32 as u32), a1));
						v46 = and_r(v21, v45);
						v47 = any(&v46);
						if v47 {
							v50 = v23;
							v51 = bic_r(v46, v50);
							v55 = lda_u8(add64(a0, splat64(((48u32.wrapping_add(v22) as u64)) as u64)), v51);
							v59 = bsl_r(v46, orr_r(v23, ceq_r(v55, a2)), v23);
							v60 = bic_r(v46, v13);
							v61 = any(&v60);
							if v61 {
								v64 = v22.wrapping_add(1u32);
								(v21, v22, v23) = (v60, v64, v59);
								continue 'l3;
							} else {
								v26 = v59;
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
				v28 = ceq_r(v26, R([vdupq_n_u32(0); 2]));
				v29 = bic_r(v14, v28);
				v31 = lda_u8(add64(a0, splat64(48u64 as u64)), v29);
				v34 = ceq_r(v31, splat(0u32 as u32));
				v35 = bic_r(v29, v34);
				v38 = bsl_r(v14, bsl_r(v29, bsl_r(v35, splat(0u32 as u32), splat(1u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
				v19 = v38;
				break 'b4;
			}
		} else {
			v19 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `claim`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie17118a3f476e16a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v25 = and_r(v22, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 2]));
			v29 = i76d19a73e3c2516c(cx, fp.wrapping_add(2560), v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 2]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let mut b = bits(&v35); let mut o = [0; 8]; if b != 0 { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v25, a2)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `cache_commit_commit_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie17ed552bf2e7d9c(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v8: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	v8 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20992), v8);
	v53 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20992), v8, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20992), v8, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v8, v97);
			v99 = bic_r(v8, v98);
			v100 = any(&v99);
			if v100 {
				v103 = cne_r(v90, splat(0u32 as u32));
				v104 = and_r(v99, v103);
				v105 = orr_r(v98, v104);
				v106 = bic_r(v99, v105);
				v107 = any(&v106);
				if v107 {
					v111 = (((v64.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v112 = i658f86c8e68d155d(cx, fp.wrapping_add(20992), v106, v50, v111);
					v113 = v112.wrapping_add(328u64);
					v114 = (((v67 as u64)) as *const u64).read_unaligned();
					(((v113 as u64)) as *mut u64).write_unaligned(v114);
					(((v112.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `clif_f16_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie19a4290e719bc42(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v13: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v8 = ia0d3411b2465e453(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
		v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v8 < v13)) {
			v18 = v8;
			break 'b3;
		} else {
			v18 = v13;
			break 'b3;
		}
	}
	return v18;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie19c69c72dffbd94(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	v0 = k;
	v8 = icc128731e0070922(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
	v9 = i6b4f28090fc4a9f2(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = lda_u32_o(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
	v20 = clt_r(v13, v18);
	v21 = bic_r(v0, v20);
	return bsl_r(v21, v18, v13);
}

/// `sk_few_remove`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie19ea14ffbea8873(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: i64) -> R<4> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: i64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v38: R<2>;
	let mut v44: u64;
	let mut v45: i64;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v59: i64;
	let mut v74: u32;
	let mut v64: i64;
	let mut v65: i64;
	let mut v68: i64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v70: i64;
	let mut v71: R<4>;
	let mut v72: R<2>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v13 = 0i64;
		v15 = a0.wrapping_add(16u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v16)) {
			(v19, v20, v21, v22) = (v3, 0u32, v8, splat64(v13 as u64));
			'l3: loop {
				'b9: {
					v23 = a0.wrapping_add(1360u64);
					v26 = v23.wrapping_add((((v20 as u64)).wrapping_mul(16u64)));
					v28 = (((base_on(&v19, (v26.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v30 = ne64(splat64(v28 as u64), a1);
					v31 = and_r(v19, v30);
					v32 = bic_r(v19, v31);
					v33 = bic_r(v32, v21);
					v34 = any(&v33);
					if v34 {
						v44 = v26.wrapping_add(8u64);
						v45 = (((v44 as u64)) as *const i64).read_unaligned();
						if ((v45 <= (0i64 as i64))) {
							v55 = bsl_w(v33, splat64((((-1i64 as i32) as i64)) as u64), v22);
							v56 = orr_r(v21, v33);
							(v49, v50) = (v56, v55);
							break 'b9;
						} else {
							if v34 {
								'b18: {
									v59 = (((v44 as u64)) as *const i64).read_unaligned();
									if ((v59.wrapping_sub(a2) > (0i64 as i64))) {
										v64 = (((v44 as u64)) as *const i64).read_unaligned();
										v65 = v64.wrapping_sub(a2);
										v68 = v65;
										break 'b18;
									} else {
										v68 = (0i64 as i64);
										break 'b18;
									}
								}
								(((v44 as u64)) as *mut i64).write_unaligned(v68);
								v70 = (((v44 as u64)) as *const i64).read_unaligned();
								v71 = bsl_w(v33, splat64(v70 as u64), v22);
								v72 = orr_r(v21, v33);
								(v49, v50) = (v72, v71);
								break 'b9;
							} else {
								(v49, v50) = (v21, v22);
								break 'b9;
							}
						}
					} else {
						(v49, v50) = (v21, v22);
						break 'b9;
					}
				}
				v51 = bic_r(v19, v49);
				v52 = any(&v51);
				if v52 {
					v74 = v20.wrapping_add(1u32);
					if v52 {
						v77 = (v74 as u64);
						v78 = (((v15 as u64)) as *const u64).read_unaligned();
						if ((v77 < v78)) {
							(v19, v20, v21, v22) = (v51, v74, v49, v50);
							continue 'l3;
						} else {
							(v36, v37) = (v49, v50);
							break 'b4;
						}
					} else {
						(v36, v37) = (v49, v50);
						break 'b4;
					}
				} else {
					(v36, v37) = (v49, v50);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v8, splat64(v13 as u64));
			break 'b4;
		}
	}
	v38 = bic_r(v3, v36);
	return bsl_w(v38, splat64((((-1i64 as i32) as i64)) as u64), v37);
}

/// `merge_passes_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie1b2b0e0f9f6df51(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v5: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v110: R<2>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(38912), v5);
	v54 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ic2c17aa8155b9af3(cx, fp.wrapping_add(38912), v5, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = ib9bd12cf59c960a7(cx, fp.wrapping_add(38912), v5, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla((fp as u64).wrapping_add(19968), 216);
				v104 = fla((fp as u64).wrapping_add(26880), 216);
				i2f4acc1f483af5fd(cx, fp.wrapping_add(38912), v100, v51, v65, v68, false);
				v106 = fla((fp as u64).wrapping_add(58880), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(58880), &v100, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v100, 216);
				v110 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v111 = v65.wrapping_add(4u64);
				v112 = (((v111 as u64)) as *const u32).read_unaligned();
				v113 = i658f86c8e68d155d(cx, fp.wrapping_add(38912), v100, v51, v112);
				v114 = fla((fp as u64).wrapping_add(35840), 64);
				i6607c243d359cf84(cx, fp.wrapping_add(38912), v100, v113, v110);
				v116 = fla((fp as u64).wrapping_add(41984), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(41984), &v100, 64);
				v119 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v121 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v123 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
				v124 = (((v111 as u64)) as *const u32).read_unaligned();
				v125 = i658f86c8e68d155d(cx, fp.wrapping_add(38912), v100, v51, v124);
				v126 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v100) as u64 * 64)) as *const u32).read_unaligned();
				iaee5a597ae225bff(cx, fp.wrapping_add(38912), v100, v103, v119, 12u32, v119, v126, v123, v110, v91);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_rel_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie1d2ed57a9c5adbc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u64) -> u64 {
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v67: u64;
	let mut v69: u64;
	'b3: {
		v3 = k;
		v18 = (a3 as u32);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = 0u64;
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = (v18 & v44);
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = v55.wrapping_add(v45.wrapping_shl(2u32 as u32));
			v60 = (((a0.wrapping_add(((v57 as u64))) as u64)) as *const u32).read_unaligned();
			v64 = (((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v65 = v64.wrapping_sub(v60);
			v67 = ((v60 as u64)).wrapping_shl(32u64 as u32);
			v69 = (v67 | ((v65 as u64)));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `ch_pattern_insert`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie1e0ece3b41e864e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v57: u32;
	let mut v53: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27) = (v23, v7, v16);
	'l1: loop {
		'b4: {
			v29 = a1.wrapping_add(8u32.wrapping_mul(v25));
			v31 = a0.wrapping_add(((v29 as u64)));
			v32 = (((v31 as u64)) as *const u32).read_unaligned();
			v35 = a0.wrapping_add(((v29.wrapping_add(4u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v32 == 0u32)) {
				(((v31 as u64)) as *mut u32).write_unaligned(a3);
				(((v35 as u64)) as *mut u32).write_unaligned(a4);
				v41 = orr_r(v26, v1);
				(v45, v46) = (v41, true);
				break 'b4;
			} else {
				if ((v32 == a3)) {
					if ((v36 == a4)) {
						v53 = orr_r(v26, v1);
						(v45, v46) = (v53, false);
						break 'b4;
					} else {
						(v45, v46) = (v26, v27);
						break 'b4;
					}
				} else {
					(v45, v46) = (v26, v27);
					break 'b4;
				}
			}
		}
		v47 = bic_r(v1, v45);
		v48 = any(&v47);
		if v48 {
			v57 = (v25.wrapping_add(1u32) & v22);
			if v48 {
				(v25, v26, v27) = (v57, v45, v46);
				continue 'l1;
			} else {
				return v46;
			}
		} else {
			return v46;
		}
	}
}

/// `member_kills_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie21db4617787a845(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v1: R<2>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v12: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v23: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v8 {
			v16 = v10.wrapping_sub(v12);
			v23 = v16;
			break 'b3;
		} else {
			v18 = ib0cdc86cb028c362(cx, fp.wrapping_add(3072), v1, v14);
			v20 = (((v14.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = v18.wrapping_sub(v20);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

