//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `sk_reading`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e028084a79ed2cc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v8: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v84: u32;
	let mut v92: R<2>;
	let mut v93: u32;
	let mut v116: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v158: R<1>;
	let mut v159: u64;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v154: bool;
	let mut v162: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v210: R<2>;
	let mut v219: R<1>;
	let mut v220: u64;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v225: bool;
	let mut v217: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v193: u64;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<2>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v439: R<2>;
	let mut v444: R<1>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v230: R<1>;
	let mut v232: R<2>;
	let mut v290: R<1>;
	let mut v291: u64;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v296: bool;
	let mut v288: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v359: R<1>;
	let mut v360: u64;
	let mut v361: R<2>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v340: u64;
	let mut v364: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v272: u64;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v420: R<2>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v401: R<2>;
	let mut v405: u64;
	'b5: {
		v8 = k;
		v24 = (l64(a0)[first(&v8) & 15] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = (l64(a3)[first(&v8) & 15] as u64);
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
			v43 = ia3c5a389cfe2a2b9(cx, fp.wrapping_add(5632), v8, v35);
			v46 = cne_r(v43, splat(1u32 as u32));
			v47 = and_r(v8, v46);
			v48 = bic_r(v8, v47);
			v49 = any(&v48);
			if v49 {
				'b9: {
					v55 = ia3c5a389cfe2a2b9(cx, fp.wrapping_add(5632), v48, v35);
					v56 = v55;
					v57 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v48, v35);
					if v49 {
						(v60, v61, v62) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
						'l8: loop {
							v63 = ia3c5a389cfe2a2b9(cx, fp.wrapping_add(5632), v48, v35);
							v64 = v63;
							v66 = cgt_r(v64, splat(40u32 as u32));
							v67 = bic_r(v48, v66);
							v72 = add64(v60, bsl_w(v67, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(splat(40u32 as u32), v64), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64)));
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
							v94 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v48, v35);
							v96 = shr64(v94, (1u64 as u32) % 64);
							v102 = sx64((lo::<1, 2>(eor_r(v96, sub64(R([vdupq_n_u32(0); 2]), and_r(v94, splat64(1u64 as u64)))))));
							v104 = lt64s(v102, splat64((0i64 as i64) as u64));
							v105 = bic_r(v48, v104);
							v108 = bsl_w(v105, v102, sub64(R([vdupq_n_u32(0); 2]), v102));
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
				v117 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v48, v35);
				v118 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
				v120 = ceq_r(v118, R([vdupq_n_u32(0); 1]));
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
										v167 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
										v169 = and_r(v164, v167);
										v170 = and_r(v158, v169);
										v171 = any(&v170);
										if v171 {
											v174 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v170, v35);
											v175 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v170, v35);
											v178 = lt64s(splat64((0i64 as i64) as u64), v175);
											v179 = bic_r(v170, v178);
											v181 = cat_w(bsl_r(v179, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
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
									v210 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v198, v35);
									(v219, v220, v221, v222, v223, v224) = (v198, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v151, v152);
									'l43: loop {
										'b57: {
											v225 = any(&v219);
											if v225 {
												v234 = lt64(splat64(v220 as u64), v117);
												v235 = v234;
												v236 = and_r(v219, v235);
												v237 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
												v239 = and_r(v234, v237);
												v240 = and_r(v219, v239);
												v241 = any(&v240);
												if v241 {
													'b64: {
														v244 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v240, v35);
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
															v264 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v261, v35);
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
													v312 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
													v314 = and_r(v309, v312);
													v315 = and_r(v290, v314);
													v316 = any(&v315);
													if v316 {
														v319 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v315, v35);
														v320 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v315, v35);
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
														v374 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
														v376 = and_r(v371, v374);
														v377 = and_r(v359, v376);
														v378 = any(&v377);
														if v378 {
															'b92: {
																v381 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v377, v35);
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
																	v401 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(5632), v398, v35);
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
													v408 = iae79ef9d6bc7433f(cx, fp.wrapping_add(5632), v368, v79, v80, v57);
													v410 = bsl_w(v368, v408, v286);
													v411 = i7c6e1ab0a97d014c(cx, fp.wrapping_add(5632), v368, v57, v57);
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
						v423 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
						v424 = ceq_r(v423, R([vdupq_n_u32(0); 1]));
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
			v51 = i266e7703b2231662(cx, fp.wrapping_add(0), v8, v24, a1, a2, v28);
			v53 = v51;
			break 'b5;
		}
	}
	return v53;
}

/// `wave_gate_lowest_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e0fabc3f1bbe5cb(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: bool;
	let mut v81: bool;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: u32;
	let mut v100: u64;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u64;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(37888);
	ic086693179f2f1dc(cx, fp.wrapping_add(20992), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 15] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = if762121b01fc084b(cx, fp.wrapping_add(20992), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = id2ad57e00e046617(cx, fp.wrapping_add(20992), v5, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v74 = (v73 != 0u32);
			if v74 {
				v81 = v74;
				break 'b5;
			} else {
				v78 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v79 = (v78 != 0u32);
				v81 = v79;
				break 'b5;
			}
		}
		if v81 {
			return ;
		} else {
			v86 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v91 = (((v70.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v93 = cge_r(v86, splat(v91 as u32));
			v94 = and_r(v5, v93);
			v95 = bic_r(v5, v94);
			v96 = any(&v95);
			if v96 {
				v99 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v100 = icf4e1a1928d3c175(cx, fp.wrapping_add(20992), v95, v48, v99);
				v101 = mul_r(splat(8u32 as u32), v86);
				v104 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v101, splat(5u32 as u32))));
				v107 = ldg_u32_o((0u64.wrapping_add((v100 as u64))) as *const u8, ix_on(v95, v104), 1);
				v109 = ceq_r(v107, splat(1u32 as u32));
				v110 = and_r(v95, v109);
				v111 = any(&v110);
				if v111 {
					v114 = v100.wrapping_add(372u64);
					v117 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v101, splat(4u32 as u32))));
					v120 = ldg_u32_o((0u64.wrapping_add((v100 as u64))) as *const u8, ix_on(v110, v117), 1);
					{ let b = bits(&v110); let xs = words1(sub_r(splat(4294967295u32 as u32), v120)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v114 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `wv_xown`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e46c02092e5a61f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v16 = add_r(a2, splat(4u32 as u32));
		v19 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v16), 1);
		v20 = i1388bd71e9c74a47(cx, fp.wrapping_add(10240), v0, v13, v19);
		v21 = ceq_r(v20, splat(4294967295u32 as u32));
		v22 = v21;
		v23 = bic_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v26 = add_r(a2, splat(12u32 as u32));
			v29 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v23, v26), 1);
			v33 = bsl_r(v23, ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v29.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32)), v21);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v21;
			break 'b3;
		}
	}
	'b6: {
		v37 = v36;
		v38 = bic_r(v0, v37);
		v39 = any(&v38);
		if v39 {
			v42 = i8db82a96d881f4f6(cx, fp.wrapping_add(10240), v38, v13, a0.wrapping_add(200u64), v20);
			v44 = bsl_r(v38, cne_r(v42, splat(4294967295u32 as u32)), v36);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v36;
			break 'b6;
		}
	}
	return v47;
}

/// `wave_map_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e5df0e5118642af(cx: Cx) {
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
	i58184c2ca556fa42(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e7bae18c6463834(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v25: bool;
	let mut v26: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v38: i64;
	let mut v41: i32;
	let mut v45: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v76: u32;
	let mut v77: bool;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v187: u64;
	let mut v188: u32;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v87: R<1>;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v92: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v142: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v151: u64;
	let mut v153: u64;
	let mut v113: u32;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v164: u32;
	let mut v123: u32;
	let mut v127: u64;
	let mut v128: R<2>;
	let mut v167: u32;
	let mut v171: u64;
	let mut v173: u64;
	let mut v134: u32;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v25 = false;
		v26 = a3.wrapping_add(40u32);
		v30 = (((a0.wrapping_add(((v26.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(((v26.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		v35 = v26.wrapping_add(24u32);
		v38 = (((v35 & ((!7u32)))) as i64);
		v41 = (((a0.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		v45 = (v38.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v48 = a0.wrapping_add(((v26.wrapping_add(12u32) as u64)));
		v49 = (((v48 as u64)) as *const u32).read_unaligned();
		v50 = v49.checked_div(4u32).unwrap_or(0);
		v53 = 1u64.wrapping_shl(((v50 as u64)) as u32).wrapping_sub(1u64);
		v54 = (v30 as u64);
		v55 = v53.wrapping_shl(v54 as u32);
		v57 = (v49.checked_rem(4u32).unwrap_or(0) as u64);
		v63 = v55.wrapping_add(v57.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v50).wrapping_sub(2u32) as u64)) as u32)));
		v64 = (a4 as u64);
		if ((v63 < v64)) {
			(v67, v68, v69, v70) = (v4, v49, splat(if v25 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v76 = (1u64.wrapping_shl(((v30.wrapping_add(v68.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64)) as u32) as u32);
					v77 = any(&v67);
					if v77 {
						if ((0u32 < v34)) {
							(v87, v88, v89, v90) = (v67, 0u32, v69, v70);
							'l13: loop {
								'b19: {
									v92 = v45.wrapping_add(v88.wrapping_mul(776u32));
									v96 = (((base_on(&v87, (a0.wrapping_add(((v92.wrapping_add(0u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v97 = v76.wrapping_mul(v96);
									if ((v97 >= 16384u32)) {
										v113 = 16384u32;
										break 'b19;
									} else {
										v113 = 64u32;
										break 'b19;
									}
								}
								'b26: {
									v114 = i34451a7278878ad4(cx, fp.wrapping_add(4608), v87, a1, a2, v97, v113);
									v116 = ceq_r(v114, splat(4294967295u32 as u32));
									v117 = and_r(v87, v116);
									v118 = bsl_r(v117, splat(if false { u32::MAX } else { 0 }), v89);
									v119 = orr_r(v90, v117);
									v120 = bic_r(v87, v119);
									v121 = any(&v120);
									if v121 {
										v123 = v92.wrapping_add(8u32);
										v127 = a0.wrapping_add(((v123.wrapping_add(8u32.wrapping_mul(v68)) as u64)));
										v128 = cat_w(v114, R([vdupq_n_u32(0); 1]));
										(((v127 as u64)) as *mut i64).write_unaligned((l64(sub64(v128, splat64(((v92 as i64)) as u64)))[last(&v120)] as i64));
										break 'b26;
									} else {
										break 'b26;
									}
								}
								if v121 {
									v134 = v88.wrapping_add(1u32);
									if v121 {
										if ((v134 < v34)) {
											(v87, v88, v89, v90) = (v120, v134, v118, v119);
											continue 'l13;
										} else {
											(v100, v101) = (v119, v118);
											break 'b11;
										}
									} else {
										(v100, v101) = (v119, v118);
										break 'b11;
									}
								} else {
									(v100, v101) = (v119, v118);
									break 'b11;
								}
							}
						} else {
							(v100, v101) = (v70, v69);
							break 'b11;
						}
					} else {
						(v100, v101) = (v70, v69);
						break 'b11;
					}
				}
				'b18: {
					v102 = bic_r(v67, v100);
					v103 = any(&v102);
					if v103 {
						v142 = v68.wrapping_add(1u32);
						(((v48 as u64)) as *mut u32).write_unaligned(v142);
						v146 = a0.wrapping_add(((v26.wrapping_add(4u32) as u64)));
						v147 = v142.checked_div(4u32).unwrap_or(0);
						v151 = 1u64.wrapping_shl(((v147 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v54 as u32);
						v153 = (v142.checked_rem(4u32).unwrap_or(0) as u64);
						(((v146 as u64)) as *mut u32).write_unaligned(((v151.wrapping_add(v153.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v147).wrapping_sub(2u32) as u64)) as u32))) as u32)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				if v103 {
					v164 = v68.wrapping_add(1u32);
					if v103 {
						v167 = v164.checked_div(4u32).unwrap_or(0);
						v171 = 1u64.wrapping_shl(((v167 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v54 as u32);
						v173 = (v164.checked_rem(4u32).unwrap_or(0) as u64);
						if ((v171.wrapping_add(v173.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v167).wrapping_sub(2u32) as u64)) as u32))) < v64)) {
							(v67, v68, v69, v70) = (v102, v164, v101, v100);
							continue 'l3;
						} else {
							(v79, v80) = (v100, v101);
							break 'b4;
						}
					} else {
						(v79, v80) = (v100, v101);
						break 'b4;
					}
				} else {
					(v79, v80) = (v100, v101);
					break 'b4;
				}
			}
		} else {
			(v79, v80) = (v14, splat(if v25 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v81 = bic_r(v4, v79);
		v82 = any(&v81);
		if v82 {
			v187 = a0.wrapping_add(((v26.wrapping_add(0u32) as u64)));
			v188 = (((v187 as u64)) as *const u32).read_unaligned();
			(((v187 as u64)) as *mut u32).write_unaligned(v188.wrapping_add(a4));
			v191 = bsl_r(v81, splat(if true { u32::MAX } else { 0 }), v80);
			v194 = v191;
			break 'b12;
		} else {
			v194 = v80;
			break 'b12;
		}
	}
	return v194;
}

/// `po_price`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ed00d3588bf9653(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u64) {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v33: i64;
	let mut v35: i64;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v58: u32;
	let mut v59: R<1>;
	let mut v60: u32;
	let mut v65: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v90: R<1>;
	let mut v96: u64;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v241: u64;
	let mut v109: R<2>;
	let mut v242: u64;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v243: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v183: u64;
	let mut v173: R<1>;
	let mut v176: R<2>;
	let mut v179: R<1>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v244: u64;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v222: R<1>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	'b3: {
		v2 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v26 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a1 as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v35 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v36 = fla((fp as u64).wrapping_add(9472), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 48)) as *mut u8);
		v38 = fla((fp as u64).wrapping_add(9480), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
		v40 = fla((fp as u64).wrapping_add(9488), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
		v42 = fla((fp as u64).wrapping_add(9496), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9496)).wrapping_add(j as u64 * 48)) as *mut u8);
		v44 = fla((fp as u64).wrapping_add(9504), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9504)).wrapping_add(j as u64 * 48)) as *mut u8);
		v46 = fla((fp as u64).wrapping_add(9512), 48);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
		v48 = fla((fp as u64).wrapping_add(9516), 48);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9516)).wrapping_add(j as u64 * 48)) as *mut u8);
		v50 = if6c69ea05d9d6924(cx, fp.wrapping_add(15872), v2, a0, a1, a2);
		v51 = fla((fp as u64).wrapping_add(11264), 4);
		v52 = id24833816a610942(cx, fp.wrapping_add(15872), v2, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), a3, v51);
		v53 = v28.wrapping_add(1448u32);
		v58 = (((v26.wrapping_add(((v53.wrapping_add(4u32.wrapping_mul(a2)) as u64))) as u64)) as *const u32).read_unaligned();
		v59 = ceq_r(splat(v58 as u32), v52);
		v60 = v28.wrapping_add(936u32);
		v65 = (((v26.wrapping_add(((v60.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v66 = ieb691b88ea0dd162(cx, fp.wrapping_add(15872), v2, a0, a1, a2);
		v67 = ceq_r(v66, R([vdupq_n_u32(0); 1]));
		v68 = v67;
		v69 = and_r(v2, v68);
		v70 = any(&v69);
		if v70 {
			v72 = i5d1296a3f6f67832(cx, fp.wrapping_add(25600), v69, a0, v33, v35, a2);
			v73 = i31ef6102826fb309(cx, fp.wrapping_add(25600), v69, a0, v31, v72, 4u32);
			v74 = id22391e8c74a7e81(cx, fp.wrapping_add(15872), v69, v29, v73);
			v75 = bsl_r(v69, v74, v67);
			v78 = v75;
			break 'b3;
		} else {
			v78 = v67;
			break 'b3;
		}
	}
	'b8: {
		v79 = v78;
		v80 = and_r(v2, v79);
		v81 = any(&v80);
		if v81 {
			'b9: {
				stj_u32(v80, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(9516)).wrapping_add(j as u64 * 48)) as *mut u8);
				v84 = v59;
				v85 = and_r(v80, v84);
				v86 = bic_r(v80, v84);
				if ((v65 < 65536u64)) {
					v96 = v65;
					break 'b9;
				} else {
					v96 = 65536u64;
					break 'b9;
				}
			}
			stj_u64(v80, bsl_w(v86, splat64(65536u64 as u64), splat64(v96 as u64)), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
			stj_u32(v80, orr_r(bsl_r(v86, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
			v102 = ld_u64(((fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
			stj_u64(v80, v102, |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
			v104 = fla((fp as u64).wrapping_add(14336), 48);
			cpyb((fp as u64).wrapping_add(14336).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(9472), &v80, 48);
			v90 = v80;
			break 'b8;
		} else {
			v90 = v15;
			break 'b8;
		}
	}
	v91 = bic_r(v2, v90);
	v92 = any(&v91);
	if v92 {
		'b14: {
			v108 = fla((fp as u64).wrapping_add(12544), 4);
			v241 = (fp as u64).wrapping_add(12544);
			v109 = fla((fp as u64).wrapping_add(12800), 4);
			v242 = (fp as u64).wrapping_add(12800);
			v110 = i74bf9f7ae7fe79cc(cx, fp.wrapping_add(15872), v91, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v241, v242);
			v111 = ceq_r(v110, splat(4294967295u32 as u32));
			v112 = v111;
			v113 = and_r(v91, v112);
			v114 = any(&v113);
			if v114 {
				v117 = i5d1296a3f6f67832(cx, fp.wrapping_add(25600), v113, a0, v33, v35, a2);
				v118 = i31ef6102826fb309(cx, fp.wrapping_add(25600), v113, a0, v31, v117, 5u32);
				v119 = if6c69ea05d9d6924(cx, fp.wrapping_add(15872), v113, a0, a1, a2);
				v120 = i739bcc51bf7f2e50(cx, fp.wrapping_add(15872), v113, v29, v118, v119);
				v122 = bsl_r(v113, cne_r(v120, splat(4294967295u32 as u32)), v111);
				v125 = v122;
				break 'b14;
			} else {
				v125 = v111;
				break 'b14;
			}
		}
		v126 = v125;
		v127 = and_r(v91, v126);
		v128 = fla((fp as u64).wrapping_add(14336), 48);
		v129 = add64(splat64(a4 as u64), v128);
		cpyb((fp as u64).wrapping_add(14336).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(9472), &v127, 48);
		v131 = orr_r(v90, v127);
		v132 = bic_r(v91, v131);
		v133 = any(&v132);
		if v133 {
			'b21: {
				v135 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v137 = cne_r(v135, splat(4294967295u32 as u32));
				v138 = and_r(v132, v137);
				v139 = bic_r(v132, v137);
				v140 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v141 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v142 = bsl_r(v139, v141, v140);
				v143 = fla((fp as u64).wrapping_add(11520), 4);
				v243 = (fp as u64).wrapping_add(11520);
				v144 = i97cfe6bd96584a40(cx, fp.wrapping_add(15872), v132, v50, v52, v243);
				stj_u32(v132, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(9516)).wrapping_add(j as u64 * 48)) as *mut u8);
				v146 = i0c88bcc7b6ae8307(cx, fp.wrapping_add(15872), v132, a0, v142, 0u64, 0u32);
				stj_u64(v132, v146, |j| (((fp as u64).wrapping_add(9496)).wrapping_add(j as u64 * 48)) as *mut u8);
				v148 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v150 = ie398e7f07f9e2526(cx, fp.wrapping_add(15872), v132, splat64(a0 as u64), v142, v144, v148, add64(v36, splat64(32u64 as u64)));
				stj_u64(v132, v150, |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 48)) as *mut u8);
				v152 = ieb691b88ea0dd162(cx, fp.wrapping_add(15872), v132, a0, a1, a2);
				v154 = ceq_r(v152, R([vdupq_n_u32(0); 1]));
				v155 = and_r(v132, v154);
				v156 = any(&v155);
				if v156 {
					'b24: {
						stj_u64(v155, splat64(65536u64 as u64), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
						stj_u32(v155, splat(5u32 as u32), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
						v161 = v59;
						v162 = and_r(v155, v161);
						v163 = any(&v162);
						if v163 {
							'b27: {
								if ((v65 < 65536u64)) {
									v183 = v65;
									break 'b27;
								} else {
									v183 = 65536u64;
									break 'b27;
								}
							}
							stj_u64(v162, splat64(v183 as u64), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
							stj_u32(v162, splat(7u32 as u32), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v173 = ld_u32(((fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
					stj_u32(v155, orr_r(v173, splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
					v176 = ld_u64(((fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					stj_u64(v155, v176, |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
					cpyb((fp as u64).wrapping_add(14336).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(9472), &v155, 48);
					v179 = orr_r(v131, v155);
					v166 = v179;
					break 'b21;
				} else {
					v166 = v131;
					break 'b21;
				}
			}
			v167 = bic_r(v132, v166);
			v168 = any(&v167);
			if v168 {
				'b32: {
					v187 = ld_u64(((fp as u64).wrapping_add(9496)) as *const u8, iota(0), 48);
					v188 = fla((fp as u64).wrapping_add(13568), 4);
					v244 = (fp as u64).wrapping_add(13568);
					v189 = i7621e8a39434559f(cx, fp.wrapping_add(15872), v167, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v142, v52, v187, v244);
					v190 = v59;
					v191 = bic_r(v167, v190);
					stj_u64(v167, bsl_w(v191, v189, splat64(v65 as u64)), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
					v194 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					stj_u32(v167, bsl_r(v191, v194, splat(7u32 as u32)), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
					v197 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11264)) as *const u32).add(16 * r)) }]);
					v199 = cne_r(v197, splat(0u32 as u32));
					v200 = and_r(v167, v199);
					v201 = any(&v200);
					if v201 {
						'b33: {
							v204 = ld_u64(((fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
							v206 = lt64(splat64(65536u64 as u64), v204);
							v207 = and_r(v200, v206);
							v208 = any(&v207);
							if v208 {
								stj_u64(v207, splat64(65536u64 as u64), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
								break 'b33;
							} else {
								break 'b33;
							}
						}
						v222 = ld_u32(((fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
						stj_u32(v200, orr_r(v222, splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
						break 'b32;
					} else {
						break 'b32;
					}
				}
				'b36: {
					v211 = ld_u64(((fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					stj_u64(v167, v211, |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
					v213 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11264)) as *const u32).add(16 * r)) }]);
					v215 = cne_r(v213, splat(0u32 as u32));
					v216 = bic_r(v167, v215);
					v217 = any(&v216);
					if v217 {
						v226 = i87fbc92af579e13e(cx, fp.wrapping_add(15872), v216, a0, a1, a2, a3, v189);
						v227 = bsl_w(v216, v226, splat64(18446744073709551615u64 as u64));
						v230 = v227;
						break 'b36;
					} else {
						v230 = splat64(18446744073709551615u64 as u64);
						break 'b36;
					}
				}
				'b39: {
					v232 = ne64(v230, splat64(18446744073709551615u64 as u64));
					v233 = and_r(v167, v232);
					v234 = any(&v233);
					if v234 {
						stj_u64(v233, v230, |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
						break 'b39;
					} else {
						break 'b39;
					}
				}
				cpyb((fp as u64).wrapping_add(14336).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(9472), &v167, 48);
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

/// `rl_head`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6edf19e9c2d056ec(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let mut v0: R<1>;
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

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f4b73abca4242f9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: u64;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = ibf8df15c78b477b5(cx, fp.wrapping_add(2048), v2, a0, v9.wrapping_add(((a2 as u64))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = (v12 & v27);
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `sk_end_few`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f6fa84e6589961e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v8: R<1>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v48: u64;
	let mut v49: i64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: i64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: i64;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v76: bool;
	let mut v98: u32;
	let mut v96: bool;
	let mut v84: R<1>;
	let mut v86: u32;
	let mut v99: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v114: u32;
	let mut v122: u32;
	let mut v131: R<1>;
	let mut v184: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: i64;
	let mut v186: u32;
	let mut v198: R<1>;
	let mut v142: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v192: i64;
	let mut v194: i64;
	let mut v214: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v151: R<1>;
	let mut v154: R<2>;
	let mut v155: i64;
	let mut v158: i64;
	let mut v159: u64;
	let mut v160: i64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v204: u32;
	let mut v215: u64;
	let mut v167: u32;
	let mut v224: u32;
	let mut v232: u32;
	let mut v233: u64;
	let mut v236: u64;
	let mut v238: i64;
	let mut v240: i64;
	let mut v258: u32;
	let mut v250: u32;
	let mut v259: u64;
	let mut v261: u64;
	let mut v262: u8;
	let mut v271: u32;
	'b4: {
		v8 = k;
		v29 = and_r(a1, splat64(((!(4095i64 as i64))) as u64));
		v30 = a0.wrapping_add(16u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v32 = (v31 as u32);
		v33 = ge64s(a1, splat64((0i64 as i64) as u64));
		v36 = and_r(v33, lt64(a1, splat64(4294967296u64 as u64)));
		v37 = (0u32 < v32);
		if v37 {
			(v39, v40, v41) = (v36, 0u32, v36);
			'l3: loop {
				'b11: {
					v42 = v39;
					v43 = and_r(v8, v42);
					v44 = a0.wrapping_add(1360u64);
					v48 = v44.wrapping_add((((v40 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
					v49 = (((base_on(&v43, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v51 = and_r(v39, ge64s(splat64(v49 as u64), v29));
					v52 = v51;
					v53 = and_r(v8, v52);
					v54 = (((base_on(&v53, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v57 = and_r(v51, lt64s(sub64(splat64(v54 as u64), v29), splat64((4096i64 as i64) as u64)));
					v58 = v41;
					v59 = and_r(v8, v58);
					v60 = any(&v59);
					if v60 {
						'b15: {
							v71 = (((v48 as u64)) as *const i64).read_unaligned();
							v72 = (v71 >= (0i64 as i64));
							if v72 {
								v80 = bsl_r(v59, splat(if ((((v71 as u64)) < 4294967296u64)) { u32::MAX } else { 0 }), splat(if v72 { u32::MAX } else { 0 }));
								v83 = v80;
								break 'b15;
							} else {
								v83 = splat(if v72 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v84 = bsl_r(v59, v83, v41);
						v75 = v84;
						break 'b11;
					} else {
						v75 = v41;
						break 'b11;
					}
				}
				v76 = any(&v8);
				if v76 {
					v86 = v40.wrapping_add(1u32);
					if v76 {
						if ((v86 < v32)) {
							(v39, v40, v41) = (v57, v86, v75);
							continue 'l3;
						} else {
							(v62, v63) = (v57, v75);
							break 'b4;
						}
					} else {
						(v62, v63) = (v57, v75);
						break 'b4;
					}
				} else {
					(v62, v63) = (v57, v75);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v36, v36);
			break 'b4;
		}
	}
	'b14: {
		v64 = v62;
		v65 = and_r(v8, v64);
		v66 = bic_r(v8, v64);
		v67 = any(&v65);
		if v67 {
			'b19: {
				if v67 {
					v98 = 0u32;
					'l18: loop {
						v99 = a0.wrapping_add(2384u64);
						(((v99.wrapping_add((((v98 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v67 {
							v114 = v98.wrapping_add(1u32);
							if v67 {
								if ((v114 < 4096u32)) {
									v98 = v114;
									continue 'l18;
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
			}
			'b36: {
				(((a0.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned((l64(v29)[last(&v65)] as i64));
				v107 = a0.wrapping_add(32u64);
				(((v107 as u64)) as *mut u64).write_unaligned(0u64);
				v109 = a0.wrapping_add(40u64);
				(((v109 as u64)) as *mut u64).write_unaligned(0u64);
				if v67 {
					if v37 {
						v122 = 0u32;
						'l42: loop {
							'b53: {
								v123 = a0.wrapping_add(1360u64);
								v126 = v123.wrapping_add((((v122 as u64)).wrapping_mul(16u64)));
								v127 = v126.wrapping_add(8u64);
								v128 = (((v127 as u64)) as *const i64).read_unaligned();
								if ((v128 > (0i64 as i64))) {
									v142 = 1u32;
									break 'b53;
								} else {
									v142 = 0u32;
									break 'b53;
								}
							}
							v143 = (v142 as u64);
							v144 = (((v107 as u64)) as *const u64).read_unaligned();
							(((v107 as u64)) as *mut u64).write_unaligned(v144.wrapping_add(v143));
							v147 = a0.wrapping_add(2384u64);
							v149 = (((v126.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v151 = lo::<1, 2>(sub64(splat64(v149 as u64), v29));
							v154 = add64(splat64(v147 as u64), mul64(cat_w(v151, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v155 = (((v127 as u64)) as *const i64).read_unaligned();
							{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(((v155 as u32)) as u32), v151, v65); for r in 0..1 { scatter_u32((0u64.wrapping_add((v147 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
							v158 = (((v127 as u64)) as *const i64).read_unaligned();
							v159 = (v158 as u64);
							v160 = (((v127 as u64)) as *const i64).read_unaligned();
							v162 = v159.wrapping_mul(((v160 as u64)));
							v163 = (((v109 as u64)) as *const u64).read_unaligned();
							(((v109 as u64)) as *mut u64).write_unaligned(v163.wrapping_add(v162));
							if v67 {
								v167 = v122.wrapping_add(1u32);
								if v67 {
									if ((v167 < v32)) {
										v122 = v167;
										continue 'l42;
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v131 = i0532dbbc4e74883b(cx, fp.wrapping_add(2560), v65, a0, a1, a2);
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
			(((v30 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			break 'b14;
		} else {
			break 'b14;
		}
	}
	v96 = any(&v66);
	if v96 {
		'b39: {
			v175 = v63;
			v176 = and_r(v66, v175);
			v177 = bic_r(v66, v175);
			v178 = any(&v176);
			if v178 {
				'b45: {
					ia55b6633c41b03d4(cx, fp.wrapping_add(2560), v176, a0);
					if v178 {
						if v37 {
							v186 = 0u32;
							'l50: loop {
								v187 = a0.wrapping_add(1360u64);
								v190 = v187.wrapping_add((((v186 as u64)).wrapping_mul(16u64)));
								v192 = (((v190.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v194 = (((v190.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								ie9702f4178e61770(cx, fp.wrapping_add(2560), v176, a0, v192, ((v194 as u64)));
								if v178 {
									v204 = v186.wrapping_add(1u32);
									if v178 {
										if ((v204 < v32)) {
											v186 = v204;
											continue 'l50;
										} else {
											break 'b45;
										}
									} else {
										break 'b45;
									}
								} else {
									break 'b45;
								}
							}
						} else {
							break 'b45;
						}
					} else {
						break 'b45;
					}
				}
				v198 = i9463f2de3039ff4e(cx, fp.wrapping_add(2560), v176, a0, a1, a2);
				break 'b39;
			} else {
				break 'b39;
			}
		}
		v184 = any(&v177);
		if v184 {
			'b57: {
				if v184 {
					v214 = 0u32;
					'l56: loop {
						v215 = a0.wrapping_add(51536u64);
						(((v215.wrapping_add((((v214 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v184 {
							v224 = v214.wrapping_add(1u32);
							if v184 {
								if ((v224 < 8192u32)) {
									v214 = v224;
									continue 'l56;
								} else {
									break 'b57;
								}
							} else {
								break 'b57;
							}
						} else {
							break 'b57;
						}
					}
				} else {
					break 'b57;
				}
			}
			'b74: {
				if v184 {
					if v37 {
						v232 = 0u32;
						'l79: loop {
							v233 = a0.wrapping_add(1360u64);
							v236 = v233.wrapping_add((((v232 as u64)).wrapping_mul(16u64)));
							v238 = (((v236.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v240 = (((v236.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
							i715d45acf39f56cf(cx, fp.wrapping_add(2560), v177, a0, v238, ((v240 as u64)));
							if v184 {
								v250 = v232.wrapping_add(1u32);
								if v184 {
									if ((v250 < v32)) {
										v232 = v250;
										continue 'l79;
									} else {
										break 'b74;
									}
								} else {
									break 'b74;
								}
							} else {
								break 'b74;
							}
						}
					} else {
						break 'b74;
					}
				} else {
					break 'b74;
				}
			}
			'b85: {
				i81d6e94c4ab63a2c(cx, fp.wrapping_add(2560), v177, a0, a1, a2);
				if v184 {
					v258 = 0u32;
					'l84: loop {
						v259 = a0.wrapping_add(80u64);
						v261 = v259.wrapping_add(((v258 as u64)));
						v262 = i674b0cbf98a31d8b(cx, fp.wrapping_add(3584), v177, a0, v258);
						(((v261 as u64)) as *mut u8).write_unaligned(v262);
						if v184 {
							v271 = v258.wrapping_add(1u32);
							if v184 {
								if ((v271 < 256u32)) {
									v258 = v271;
									continue 'l84;
								} else {
									break 'b85;
								}
							} else {
								break 'b85;
							}
						} else {
							break 'b85;
						}
					}
				} else {
					break 'b85;
				}
			}
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
			(((v30 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `probe_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fe75966d662e33c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: i64;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v38: R<2>;
	let mut v36: R<2>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v72: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	'b5: {
		v2 = k;
		v15 = (l64(a0)[first(&v2) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = add64(a0, splat64(176u64 as u64));
				v22 = lda_u64(v21, v2);
				v24 = eq64(v22, splat64(0u64 as u64));
				v25 = and_r(v2, v24);
				if ((a1 == 0u32)) {
					v33 = lda_u64(add64(a0, splat64(264u64 as u64)), v25);
					v38 = v33;
					break 'b6;
				} else {
					v36 = lda_u64(add64(a0, splat64(272u64 as u64)), v25);
					v38 = v36;
					break 'b6;
				}
			}
			v39 = bic_r(v2, v25);
			v40 = any(&v39);
			if v40 {
				'b11: {
					v42 = add64(a0, splat64(300u64 as u64));
					v43 = lda_u32(v42, v39);
					v45 = cne_r(v43, splat(4294967295u32 as u32));
					v46 = and_r(v39, v45);
					v47 = any(&v46);
					if v47 {
						v50 = lda_u64(v21, v46);
						v51 = lda_u32(v42, v46);
						v56 = lda_u64_o(add64(v50, cat_w(add_r(v51, splat(8u32.wrapping_mul(a1) as u32)), R([vdupq_n_u32(0); 1]))), v46);
						v57 = bsl_w(v46, v56, v38);
						v58 = orr_r(v25, v46);
						(v61, v62) = (v58, v57);
						break 'b11;
					} else {
						(v61, v62) = (v25, v38);
						break 'b11;
					}
				}
				v63 = bic_r(v39, v61);
				v64 = any(&v63);
				if v64 {
					v66 = lda_u64(v21, v63);
					v68 = lda_u32(add64(a0, splat64(296u64 as u64)), v63);
					v70 = lda_u64(add64(a0, splat64(288u64 as u64)), v63);
					v72 = (4u32.wrapping_mul(a1) as u64);
					v76 = ibf86343aaae0c354(cx, fp.wrapping_add(1024), v63, v66, v68, and_r((lo::<1, 2>(shr64(v70, (v72 as u32) % 64))), splat(15u32 as u32)));
					v77 = bsl_w(v63, v76, v62);
					v30 = v77;
					break 'b5;
				} else {
					v30 = v62;
					break 'b5;
				}
			} else {
				v30 = v38;
				break 'b5;
			}
		} else {
			v28 = ifb0ebf1c9554a379(cx, fp.wrapping_add(0), v2, v15, a1);
			v30 = splat64(v28 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ff3d19ff721f59c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v13: u32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v17 = (l64(a0)[first(&v0) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = add64(a0, splat64(184u64 as u64));
				v24 = lda_u64(v23, v0);
				v25 = mul_r(splat(8u32 as u32), a2);
				v31 = lda_u32_o(add64(v24, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v25, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = lda_u64(v23, v34);
					v47 = lda_u32_o(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v25, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v34);
					(v50, v51) = (v34, v47);
					break 'b6;
				} else {
					(v50, v51) = (v6, splat(v13 as u32));
					break 'b6;
				}
			}
			v52 = bic_r(v0, v50);
			v53 = any(&v52);
			if v53 {
				'b11: {
					v55 = add64(a0, splat64(200u64 as u64));
					v56 = fla((fp as u64).wrapping_add(10752), 56);
					cpy(at((fp as u64).wrapping_add(10752), iota(0), 56), l64(v55), &v52, 56);
					v58 = fla((fp as u64).wrapping_add(10792), 56);
					v59 = ld_u32(((fp as u64).wrapping_add(10792)) as *const u8, iota(0), 56);
					v60 = cle_r(v59, splat(1u32 as u32));
					v61 = v60;
					v62 = bic_r(v52, v61);
					v63 = fla((fp as u64).wrapping_add(10796), 56);
					v64 = ld_u32(((fp as u64).wrapping_add(10796)) as *const u8, iota(0), 56);
					v68 = ceq_r(orr_r(v60, ceq_r(v64, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v69 = and_r(v52, v68);
					v70 = any(&v69);
					if v70 {
						v73 = lda_u64(v23, v69);
						v79 = lda_u32_o(add64(v73, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v25, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v69);
						v80 = bsl_r(v69, v79, v51);
						v81 = orr_r(v50, v69);
						(v84, v85) = (v81, v80);
						break 'b11;
					} else {
						(v84, v85) = (v50, v51);
						break 'b11;
					}
				}
				v86 = bic_r(v52, v84);
				v87 = any(&v86);
				if v87 {
					v89 = lda_u64(v23, v86);
					v90 = ibf22d3e526205772(cx, fp.wrapping_add(10752), v86, v89, a2, a3, a4);
					v91 = bsl_r(v86, v90, v85);
					v39 = v91;
					break 'b5;
				} else {
					v39 = v85;
					break 'b5;
				}
			} else {
				v39 = v51;
				break 'b5;
			}
		} else {
			v37 = i4abbc3ff89668ab5(cx, fp.wrapping_add(0), v0, v17, a1, a2, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `state_first`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7022d1cc046cc665(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	v0 = k;
	v6 = fla((fp as u64).wrapping_add(6400), 368);
	v7 = (fp as u64).wrapping_add(37120);
	v8 = (fp as u64).wrapping_add(90624);
	i3ca1345d6d0bad49(cx, fp.wrapping_add(72704), v0, a0, a1, v7.wrapping_sub(v8));
	v11 = fla((fp as u64).wrapping_add(37424), 368);
	stj_u32(v0, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(37424)).wrapping_add(j as u64 * 368)) as *mut u8);
	v13 = fla((fp as u64).wrapping_add(37400), 368);
	stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((fp as u64).wrapping_add(37400)).wrapping_add(j as u64 * 368)) as *mut u8);
	v16 = fla((fp as u64).wrapping_add(37384), 368);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(37384)).wrapping_add(j as u64 * 368)) as *mut u8);
	v18 = fla((fp as u64).wrapping_add(37120), 368);
	v19 = fla((fp as u64).wrapping_add(60928), 4);
	v21 = fla((fp as u64).wrapping_add(18176), 4);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(37120), &v0, 368);
	v24 = ic972d4fdf4d330e0(cx, fp.wrapping_add(30720), v0, v6);
	return v24;
}

/// `enc_dict`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i706bd244971c1808(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<1>;
	let mut v16: u32;
	let mut v17: i64;
	let mut v19: bool;
	let mut v21: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v73: u64;
	'b3: {
		v3 = k;
		v16 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const i64).read_unaligned();
		v19 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v21 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v24 = (fp as u64).wrapping_add(8192);
		v25 = (fp as u64).wrapping_add(17920);
		i458d3238ee242809(cx, fp.wrapping_add(15360), v3, v16, v17, v24.wrapping_sub(v25));
		if v19 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v39 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v41 = 64u32.wrapping_sub(((v39 as u32)));
				v42 = (v16 as u64);
				v47 = v42.wrapping_mul(((v41 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v48 = (a1 as u64);
				v53 = v48.wrapping_mul(((v21 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v47.wrapping_add(v53) >= v23)) {
					v57 = (fp as u64).wrapping_add(13312);
					v58 = a2.wrapping_add(v57);
					core::ptr::copy((v24 as u64) as *const u8, (v58 as u64) as *mut u8, 64);
					return ;
				} else {
					(((v24 as u64)) as *mut u32).write_unaligned(5u32);
					v62 = (fp as u64).wrapping_add(8196);
					(((v62 as u64)) as *mut u32).write_unaligned(v21);
					v64 = (fp as u64).wrapping_add(8200);
					(((v64 as u64)) as *mut u32).write_unaligned(v41);
					v66 = (fp as u64).wrapping_add(8204);
					(((v66 as u64)) as *mut u32).write_unaligned(a1);
					v68 = (fp as u64).wrapping_add(8240);
					(((v68 as u64)) as *mut u64).write_unaligned(v47);
					v70 = (fp as u64).wrapping_add(8248);
					(((v70 as u64)) as *mut u64).write_unaligned(v53);
					v72 = (fp as u64).wrapping_add(13312);
					v73 = a2.wrapping_add(v72);
					core::ptr::copy((v24 as u64) as *const u8, (v73 as u64) as *mut u8, 64);
					return ;
				}
			}
		}
	}
	v29 = (fp as u64).wrapping_add(13312);
	v30 = a2.wrapping_add(v29);
	core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
	return ;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70a2b573526827c2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	'b5: {
		v0 = k;
		v15 = (l64(a0)[first(&v0) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(184u64 as u64));
			v22 = lda_u32(v21, v0);
			v24 = ceq_r(v22, splat(4294967295u32 as u32));
			v25 = and_r(v0, v24);
			v26 = bic_r(v0, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v33 = fla((fp as u64).wrapping_add(8192), 368);
					v34 = lda_u32(v21, v26);
					v35 = fla((fp as u64).wrapping_add(19968), 368);
					v36 = (l64(a0)[first(&v26) & 15] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v26, v38);
					v40 = any(&v39);
					if v40 {
						v43 = (words1(v34)[first(&v26) & 15] as u32);
						v44 = (fp as u64).wrapping_add(19968);
						v45 = (fp as u64).wrapping_add(63488);
						i44eb531afe46a780(cx, fp.wrapping_add(32768), v26, a0, v43, 0u32, a1, 1u32, a2, v44.wrapping_sub(v45));
						break 'b8;
					} else {
						v49 = (words1(v34)[first(&v26) & 15] as u32);
						v50 = (fp as u64).wrapping_add(19968);
						v51 = (fp as u64).wrapping_add(63488);
						ia324e76e9192b00f(cx, fp.wrapping_add(32768), v26, v36, v49, 0u32, a1, 1u32, a2, v50.wrapping_sub(v51));
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v26, 368);
				v56 = ic972d4fdf4d330e0(cx, fp.wrapping_add(32768), v26, v33);
				(v58, v59, v60, v61) = (v26, v56, splat(4294967295u32 as u32), v25);
				'l9: loop {
					'b14: {
						v62 = any(&v58);
						if v62 {
							v70 = cne_r(v59, splat(4294967295u32 as u32));
							v71 = and_r(v58, v70);
							v72 = any(&v71);
							if v72 {
								'b17: {
									v75 = lda_u32(v21, v71);
									v76 = i8f02bbde5cd7cbc5(cx, fp.wrapping_add(32768), v71, a0, v75, v59, splat(2u32 as u32));
									v77 = eq64(v76, a3);
									v78 = v77;
									v79 = and_r(v71, v78);
									v80 = any(&v79);
									if v80 {
										v83 = lda_u32(v21, v79);
										v84 = i8f02bbde5cd7cbc5(cx, fp.wrapping_add(32768), v79, a0, v83, v59, splat(3u32 as u32));
										v86 = bsl_r(v79, eq64(v84, a4), v77);
										v89 = v86;
										break 'b17;
									} else {
										v89 = v77;
										break 'b17;
									}
								}
								'b20: {
									v90 = v89;
									v91 = and_r(v71, v90);
									v92 = any(&v91);
									if v92 {
										v94 = lda_u32(v21, v91);
										v95 = i8f02bbde5cd7cbc5(cx, fp.wrapping_add(32768), v91, a0, v94, v59, splat(4u32 as u32));
										v97 = bsl_r(v91, eq64(v95, a5), v89);
										v100 = v97;
										break 'b20;
									} else {
										v100 = v89;
										break 'b20;
									}
								}
								'b23: {
									v101 = v100;
									v102 = and_r(v71, v101);
									v103 = any(&v102);
									if v103 {
										v105 = lda_u32(v21, v102);
										v106 = i8f02bbde5cd7cbc5(cx, fp.wrapping_add(32768), v102, a0, v105, v59, splat(5u32 as u32));
										v108 = bsl_r(v102, (lo::<1, 2>(v106)), v60);
										v109 = orr_r(v61, v102);
										(v112, v113) = (v109, v108);
										break 'b23;
									} else {
										(v112, v113) = (v61, v60);
										break 'b23;
									}
								}
								v114 = bic_r(v71, v112);
								v115 = any(&v114);
								if v115 {
									v117 = ic972d4fdf4d330e0(cx, fp.wrapping_add(32768), v114, v33);
									(v58, v59, v60, v61) = (v114, v117, v113, v112);
									continue 'l9;
								} else {
									(v64, v65) = (v112, v113);
									break 'b14;
								}
							} else {
								(v64, v65) = (v61, v60);
								break 'b14;
							}
						} else {
							(v64, v65) = (v61, v60);
							break 'b14;
						}
					}
					v66 = bic_r(v26, v64);
					v67 = bsl_r(v66, splat(4294967295u32 as u32), v65);
					v31 = v67;
					break 'b5;
				}
			} else {
				v31 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i3d53a3bd4f3f55c8(cx, fp.wrapping_add(0), v0, v15, a1, a2, a3, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `runs_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70f5c22e8083a243(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v14 = mul_r(splat(4u32 as u32), a1);
	v19 = ldg_u32_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v23 = { let mut b = bits(&v2); let mut o = [0; 16]; if b != 0 { let _ix = words1(v19); let _ab: u64 = 0u64.wrapping_add((v11 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs1(o) };
	return ceq_r(v23, add_r(a1, splat(1u32 as u32)));
}

/// `semi_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i710137414f01164a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<1>;
	let mut v21: u32;
	let mut v29: i32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v57: bool;
	let mut v59: bool;
	let mut v62: bool;
	let mut v66: u32;
	let mut v67: bool;
	let mut v63: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v88: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v103: R<1>;
	let mut v108: bool;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v115: i32;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v156: bool;
	let mut v136: R<2>;
	let mut v536: u64;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v174: u32;
	let mut v175: R<2>;
	let mut v537: u64;
	let mut v176: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v160: u32;
	let mut v161: u32;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v149: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v213: u64;
	let mut v193: u32;
	let mut v224: u32;
	let mut v227: u32;
	let mut v218: u32;
	let mut v219: R<2>;
	let mut v221: u32;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v210: R<1>;
	let mut v229: u64;
	let mut v241: bool;
	let mut v201: u32;
	let mut v203: u32;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v231: u32;
	let mut v234: u32;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v368: R<1>;
	let mut v369: u32;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v249: R<1>;
	let mut v250: R<2>;
	let mut v538: u64;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v373: bool;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v375: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v386: R<2>;
	let mut v539: u64;
	let mut v388: R<2>;
	let mut v390: u32;
	let mut v392: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v397: u32;
	let mut v398: bool;
	let mut v399: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v377: u32;
	let mut v378: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v418: u32;
	let mut v420: u32;
	let mut v421: R<2>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: u64;
	let mut v280: u64;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: u64;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v428: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v435: R<1>;
	let mut v326: u64;
	let mut v327: u32;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: u64;
	let mut v440: u64;
	let mut v443: R<1>;
	let mut v444: u64;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: u64;
	let mut v303: u32;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: u64;
	let mut v318: R<1>;
	let mut v342: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v347: u32;
	let mut v348: R<2>;
	let mut v350: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v462: R<1>;
	let mut v304: R<1>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<2>;
	let mut v356: R<2>;
	let mut v357: R<1>;
	let mut v359: R<1>;
	let mut v360: R<2>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v333: u32;
	let mut v365: u32;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<2>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<2>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v485: u64;
	let mut v486: R<1>;
	let mut v336: u32;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v501: u32;
	let mut v503: u32;
	let mut v504: R<2>;
	let mut v523: u64;
	let mut v508: R<2>;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<2>;
	let mut v513: R<1>;
	let mut v515: R<1>;
	let mut v516: R<2>;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v524: R<1>;
	let mut v525: R<2>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v533: u32;
	'b5: {
		v3 = k;
		v21 = 0u32;
		v29 = 0i32;
		v35 = (fp as u64).wrapping_add(7936);
		core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 8);
		v37 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v35 as u64)) as *mut u32).write_unaligned(((v37 as u32)));
		v40 = (fp as u64).wrapping_add(7940);
		v42 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v40 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		v45 = (fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v45 as u64) as *mut u8, 0, 8);
		v48 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(((v48 as u32)));
		v51 = (fp as u64).wrapping_add(8452);
		v53 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v51 as u64)) as *mut u32).write_unaligned(((v53 as u32)));
		v56 = (((v40 as u64)) as *const u32).read_unaligned();
		v57 = (v56 != 4294967295u32);
		if v57 {
			v59 = (!a2);
			if v59 {
				v62 = v59;
				break 'b5;
			} else {
				v66 = (((v51 as u64)) as *const u32).read_unaligned();
				v67 = (v66 != 4294967295u32);
				v62 = v67;
				break 'b5;
			}
		} else {
			v62 = v57;
			break 'b5;
		}
	}
	'b8: {
		v63 = (a5 != 0u64);
		if v63 {
			v69 = (((v51 as u64)) as *const u32).read_unaligned();
			v70 = (v69 != 4294967295u32);
			v73 = v70;
			break 'b8;
		} else {
			v73 = v63;
			break 'b8;
		}
	}
	'b11: {
		v74 = fla((fp as u64).wrapping_add(9472), 24);
		v75 = (fp as u64).wrapping_add(9472);
		v76 = (fp as u64).wrapping_add(31232);
		id7a1f854e286867d(cx, fp.wrapping_add(18944), v3, splat64(a0 as u64), v35, v75.wrapping_sub(v76));
		v80 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(16u64)) as *const u8, iota(0), 24);
		v82 = cne_r(ld_u8(((fp as u64).wrapping_add(9472).wrapping_add(20u64)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
		v83 = fla((fp as u64).wrapping_add(11008), 24);
		v84 = (fp as u64).wrapping_add(11008);
		id7a1f854e286867d(cx, fp.wrapping_add(18944), v3, splat64(a0 as u64), v45, v84.wrapping_sub(v76));
		v88 = ld_u32(((fp as u64).wrapping_add(11008).wrapping_add(16u64)) as *const u8, iota(0), 24);
		if v62 {
			v92 = v80;
			break 'b11;
		} else {
			v92 = splat(0u32 as u32);
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v73 {
				v96 = splat(if v73 { u32::MAX } else { 0 });
				break 'b16;
			} else {
				if v62 {
					v103 = ceq_r(v82, R([vdupq_n_u32(0); 1]));
					v96 = v103;
					break 'b16;
				} else {
					v96 = splat(if v62 { u32::MAX } else { 0 });
					break 'b16;
				}
			}
		} else {
			v96 = splat(if a2 { u32::MAX } else { 0 });
			break 'b16;
		}
	}
	'b21: {
		v97 = v96;
		v98 = bic_r(v3, v97);
		v99 = bsl_r(v98, splat(0u32 as u32), v88);
		if v62 {
			v108 = a2;
			break 'b21;
		} else {
			v108 = v62;
			break 'b21;
		}
	}
	'b24: {
		if v108 {
			v110 = ceq_r(v82, R([vdupq_n_u32(0); 1]));
			v113 = v110;
			break 'b24;
		} else {
			v113 = splat(if v108 { u32::MAX } else { 0 });
			break 'b24;
		}
	}
	v115 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v116 = (v115 as u32);
	(v118, v119, v120) = (v3, a6, splat(0u32 as u32));
	'l25: loop {
		'b30: {
			v121 = any(&v118);
			if v121 {
				v124 = clt_r(v119, v92);
				v125 = and_r(v118, v124);
				v126 = any(&v125);
				if v126 {
					'b35: {
						v129 = i3656a1ed2fadc472(cx, fp.wrapping_add(18944), v125, splat64(a0 as u64), v74, v119);
						v130 = cne_r(v129, splat(4294967295u32 as u32));
						v131 = v130;
						v132 = and_r(v125, v131);
						v133 = any(&v132);
						if v133 {
							v136 = fla((fp as u64).wrapping_add(14336), 4);
							v536 = (fp as u64).wrapping_add(14336);
							v137 = i8c96e3d80d465acb(cx, fp.wrapping_add(18944), v132, splat64(a0 as u64), a1, a2, v129, v536);
							v139 = bsl_r(v132, cne_r(v137, splat((0i64 as i32) as u32)), v130);
							v142 = v139;
							break 'b35;
						} else {
							v142 = v130;
							break 'b35;
						}
					}
					v143 = v142;
					v144 = bic_r(v125, v143);
					v147 = bsl_r(v125, add_r(v120, bsl_r(v144, splat(0u32 as u32), splat(1u32 as u32))), v120);
					if v126 {
						v149 = add_r(v119, splat(a7 as u32));
						(v118, v119, v120) = (v125, v149, v147);
						continue 'l25;
					} else {
						(v152, v153, v154, v155) = (v3, a6, splat(0u32 as u32), v147);
						break 'b30;
					}
				} else {
					(v152, v153, v154, v155) = (v3, a6, splat(0u32 as u32), v120);
					break 'b30;
				}
			} else {
				(v152, v153, v154, v155) = (v3, a6, splat(0u32 as u32), v120);
				break 'b30;
			}
		}
		'l30: loop {
			'b38: {
				v156 = any(&v152);
				if v156 {
					v168 = clt_r(v153, v99);
					v169 = and_r(v152, v168);
					v170 = any(&v169);
					if v170 {
						'b47: {
							v174 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v175 = fla((fp as u64).wrapping_add(14336), 4);
							v537 = (fp as u64).wrapping_add(14336);
							v176 = i92e7f9975ad5205d(cx, fp.wrapping_add(18944), v169, splat64(a0 as u64), v83, splat64(v45 as u64), v174, v153, v537);
							v180 = ceq_r(v176, splat((0i64 as i32) as u32));
							v181 = and_r(v169, v180);
							v182 = bic_r(v169, v181);
							v183 = any(&v182);
							if v183 {
								'b51: {
									if v73 {
										v193 = 1u32;
										break 'b51;
									} else {
										v193 = 0u32;
										break 'b51;
									}
								}
								v195 = bsl_r(v182, add_r(v154, splat(v193 as u32)), v154);
								v196 = v113;
								v197 = and_r(v182, v196);
								v198 = any(&v197);
								if v198 {
									v201 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v203 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v204 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v205 = i0089ff1c9d35ae7c(cx, fp.wrapping_add(18944), v197, a0, v35, v201, v203, v204, splat((0i64 as i32) as u32), 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v116);
									v207 = bsl_r(v197, add_r(v155, v205), v155);
									(v188, v189) = (v195, v207);
									break 'b47;
								} else {
									(v188, v189) = (v195, v155);
									break 'b47;
								}
							} else {
								(v188, v189) = (v154, v155);
								break 'b47;
							}
						}
						if v170 {
							v210 = add_r(v153, splat(a7 as u32));
							(v152, v153, v154, v155) = (v169, v210, v188, v189);
							continue 'l30;
						} else {
							(v158, v159) = (v189, v188);
							break 'b38;
						}
					} else {
						(v158, v159) = (v155, v154);
						break 'b38;
					}
				} else {
					(v158, v159) = (v155, v154);
					break 'b38;
				}
			}
			'b50: {
				v160 = i761eaf2154378788(cx, fp.wrapping_add(18944), v3, v158, a6, a7, a8);
				v161 = i761eaf2154378788(cx, fp.wrapping_add(18944), v3, v159, a6, a7, a8);
				v163 = ceq_r(a6, splat(0u32 as u32));
				v164 = and_r(v3, v163);
				v165 = any(&v164);
				if v165 {
					'b54: {
						v213 = a9.wrapping_add(0u64);
						if v62 {
							v224 = i4c90fc69e944046a(cx, fp.wrapping_add(18944), v164, a3, v160);
							v227 = v224;
							break 'b54;
						} else {
							v227 = 4294967295u32;
							break 'b54;
						}
					}
					'b62: {
						(((v213 as u64)) as *mut u32).write_unaligned(v227);
						v229 = a9.wrapping_add(4u64);
						if v73 {
							v231 = i4c90fc69e944046a(cx, fp.wrapping_add(18944), v164, a5, v161);
							v234 = v231;
							break 'b62;
						} else {
							v234 = 4294967295u32;
							break 'b62;
						}
					}
					(((v229 as u64)) as *mut u32).write_unaligned(v234);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			v218 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v219 = fla((fp as u64).wrapping_add(14336), 4);
			v221 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let v = splat(v221 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			(v237, v238, v239, v240) = (v3, 0u32, splat(0u32 as u32), splat(0u32 as u32));
			'l55: loop {
				'b65: {
					v241 = any(&v237);
					if v241 {
						v244 = clt_r(splat(v238 as u32), v92);
						v245 = and_r(v237, v244);
						v246 = any(&v245);
						if v246 {
							'b70: {
								v249 = add_r(splat(v238 as u32), a6);
								v250 = fla((fp as u64).wrapping_add(15872), 4);
								v538 = (fp as u64).wrapping_add(15872);
								{ let v = splat(4294967295u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v245, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v253 = clt_r(v249, v92);
								v254 = and_r(v245, v253);
								v255 = bic_r(v245, v253);
								v256 = any(&v254);
								if v256 {
									v259 = i3656a1ed2fadc472(cx, fp.wrapping_add(18944), v254, splat64(a0 as u64), v74, v249);
									v262 = v259;
									break 'b70;
								} else {
									v262 = splat(v21 as u32);
									break 'b70;
								}
							}
							'b78: {
								v263 = bsl_r(v255, splat(4294967295u32 as u32), v262);
								v265 = cne_r(v263, splat(4294967295u32 as u32));
								v266 = and_r(v245, v265);
								v267 = bic_r(v245, v265);
								v268 = any(&v266);
								if v268 {
									v270 = i8c96e3d80d465acb(cx, fp.wrapping_add(18944), v266, splat64(a0 as u64), a1, a2, v263, v538);
									v273 = v270;
									break 'b78;
								} else {
									v273 = splat(v29 as u32);
									break 'b78;
								}
							}
							'b86: {
								v274 = bsl_r(v267, splat((0i64 as i32) as u32), v273);
								v275 = cne_r(v274, splat((0i64 as i32) as u32));
								v276 = v275;
								v277 = bic_r(v245, v276);
								v278 = bsl_r(v277, splat(0u32 as u32), splat(1u32 as u32));
								v279 = (fp as u64).wrapping_add(16640);
								v280 = (fp as u64).wrapping_add(22016);
								i9098b59116e3a2de(cx, fp.wrapping_add(18944), v245, v278, a6, a7, a8, v279.wrapping_sub(v280));
								v286 = and_r(v275, ceq_r(v274, splat(v116 as u32)));
								v287 = bic_r(v245, v286);
								v288 = bsl_r(v287, splat(0u32 as u32), splat(1u32 as u32));
								v289 = (fp as u64).wrapping_add(17152);
								i9098b59116e3a2de(cx, fp.wrapping_add(18944), v245, v288, a6, a7, a8, v289.wrapping_sub(v280));
								v294 = and_r(v275, splat(if ((v218 != 4294967295u32)) { u32::MAX } else { 0 }));
								v295 = and_r(v245, v294);
								v296 = any(&v295);
								if v296 {
									'b90: {
										if v296 {
											v326 = a1.wrapping_add(32u64);
											v327 = (((v326 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v327)) {
												v303 = 0u32;
												'l95: loop {
													v304 = add_r(splat(v218 as u32), v239);
													v305 = fla((fp as u64).wrapping_add(16640), 8);
													v306 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v307 = add_r(v304, v306);
													v308 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
													v309 = i4a0c317ed7bcc2bd(cx, fp.wrapping_add(18944), v295, a0, v308, v263, splat(v303 as u32));
													i8dbfb2cdd40cd667(cx, fp.wrapping_add(18944), v295, a3, v307, splat(v303 as u32), v309);
													if v296 {
														v333 = v303.wrapping_add(1u32);
														if v296 {
															v336 = (((v326 as u64)) as *const u32).read_unaligned();
															if ((v333 < v336)) {
																v303 = v333;
																continue 'l95;
															} else {
																break 'b90;
															}
														} else {
															break 'b90;
														}
													} else {
														break 'b90;
													}
												}
											} else {
												break 'b90;
											}
										} else {
											break 'b90;
										}
									}
									v312 = add_r(splat(v218 as u32), v239);
									v313 = fla((fp as u64).wrapping_add(16640), 8);
									v314 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v315 = add_r(v312, v314);
									v317 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v318 = mul_r(splat(4u32 as u32), v315);
									{ let i = words1(v318); stj_u32(v295, v274, |j| ((0u64.wrapping_add((v317 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i23373f07ad018e66(cx, fp.wrapping_add(20480), v295, a3, v315, v274);
									break 'b86;
								} else {
									break 'b86;
								}
							}
							'b96: {
								v300 = and_r(v245, v286);
								v301 = any(&v300);
								if v301 {
									v342 = fla((fp as u64).wrapping_add(17152), 8);
									v343 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v344 = add_r(v240, v343);
									v345 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v347 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v348 = i4a0c317ed7bcc2bd(cx, fp.wrapping_add(18944), v300, a0, v345, v263, splat(v347 as u32));
									v350 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v344));
									{ let i = words1(v350); stj_u64(v300, v348, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v356 = fla((fp as u64).wrapping_add(16644), 8);
							v357 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v359 = bsl_r(v245, add_r(v239, v357), v239);
							v360 = fla((fp as u64).wrapping_add(17156), 8);
							v361 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v363 = bsl_r(v245, add_r(v240, v361), v240);
							if v246 {
								v365 = v238.wrapping_add(a7);
								(v237, v238, v239, v240) = (v245, v365, v359, v363);
								continue 'l55;
							} else {
								(v368, v369, v370, v371, v372) = (v3, 0u32, splat(0u32 as u32), v359, v363);
								break 'b65;
							}
						} else {
							(v368, v369, v370, v371, v372) = (v3, 0u32, splat(0u32 as u32), v239, v240);
							break 'b65;
						}
					} else {
						(v368, v369, v370, v371, v372) = (v3, 0u32, splat(0u32 as u32), v239, v240);
						break 'b65;
					}
				}
				'l65: loop {
					'b73: {
						v373 = any(&v368);
						if v373 {
							v381 = clt_r(splat(v369 as u32), v99);
							v382 = and_r(v368, v381);
							v383 = any(&v382);
							if v383 {
								'b79: {
									v386 = fla((fp as u64).wrapping_add(15616), 4);
									v539 = (fp as u64).wrapping_add(15616);
									{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v382, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v382, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
									v388 = fla((fp as u64).wrapping_add(15872), 4);
									v390 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v392 = i92e7f9975ad5205d(cx, fp.wrapping_add(18944), v382, splat64(a0 as u64), v83, splat64(v45 as u64), v390, add_r(splat(v369 as u32), a6), v539);
									{ let v = v392; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v382, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									v394 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v395 = ceq_r(v394, splat((1i64 as i32) as u32));
									v397 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v398 = (v397 != 0u32);
									v399 = and_r(v395, splat(1));
									v402 = cne_r(v399, splat(((v398 as i32)) as u32));
									v403 = bic_r(v382, v402);
									v405 = bsl_r(v403, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
									v406 = v113;
									v407 = and_r(v382, v406);
									v408 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v411 = and_r(v113, cne_r(v408, splat((0i64 as i32) as u32)));
									v412 = and_r(v382, v411);
									v413 = bic_r(v382, v411);
									v414 = any(&v412);
									if v414 {
										v418 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v420 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v421 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										v423 = i0089ff1c9d35ae7c(cx, fp.wrapping_add(18944), v412, a0, v35, v418, v420, v421, v405, 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v116);
										v426 = v423;
										break 'b79;
									} else {
										v426 = splat(v21 as u32);
										break 'b79;
									}
								}
								'b87: {
									v428 = bsl_r(v413, splat(0u32 as u32), v426);
									if v73 {
										v430 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
										v432 = bsl_r(v382, cne_r(v430, splat((0i64 as i32) as u32)), splat(if v73 { u32::MAX } else { 0 }));
										v435 = v432;
										break 'b87;
									} else {
										v435 = splat(if v73 { u32::MAX } else { 0 });
										break 'b87;
									}
								}
								'b97: {
									v436 = v435;
									v437 = bic_r(v382, v436);
									v438 = bsl_r(v437, splat(0u32 as u32), splat(1u32 as u32));
									v439 = (fp as u64).wrapping_add(16640);
									v440 = (fp as u64).wrapping_add(22016);
									i9098b59116e3a2de(cx, fp.wrapping_add(18944), v382, v438, a6, a7, a8, v439.wrapping_sub(v440));
									v443 = v428;
									v444 = (fp as u64).wrapping_add(17152);
									i9098b59116e3a2de(cx, fp.wrapping_add(18944), v382, v443, a6, a7, a8, v444.wrapping_sub(v440));
									v447 = v405;
									v450 = ceq_r(v447, splat(v116 as u32));
									v451 = bic_r(v382, v450);
									v452 = bsl_r(v451, splat(0u32 as u32), v443);
									v453 = (fp as u64).wrapping_add(17920);
									i9098b59116e3a2de(cx, fp.wrapping_add(18944), v382, v452, a6, a7, a8, v453.wrapping_sub(v440));
									if v73 {
										v457 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
										v459 = bsl_r(v382, cne_r(v457, splat((0i64 as i32) as u32)), splat(if v73 { u32::MAX } else { 0 }));
										v462 = v459;
										break 'b97;
									} else {
										v462 = splat(if v73 { u32::MAX } else { 0 });
										break 'b97;
									}
								}
								'b106: {
									v463 = v462;
									v464 = and_r(v382, v463);
									v465 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v468 = and_r(v462, cne_r(v465, splat(4294967295u32 as u32)));
									v469 = and_r(v382, v468);
									v470 = any(&v469);
									if v470 {
										v472 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
										v473 = add_r(v472, v370);
										v474 = fla((fp as u64).wrapping_add(16640), 8);
										v475 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v476 = add_r(v473, v475);
										v477 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										i8dbfb2cdd40cd667(cx, fp.wrapping_add(18944), v469, a5, v476, splat(0u32 as u32), v477);
										v479 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]);
										v480 = add_r(v479, v370);
										v481 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v482 = add_r(v480, v481);
										v483 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(16 * r)) }]);
										v485 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v486 = mul_r(splat(4u32 as u32), v482);
										{ let i = words1(v486); stj_u32(v469, v483, |j| ((0u64.wrapping_add((v485 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i23373f07ad018e66(cx, fp.wrapping_add(20480), v469, a5, v482, v483);
										break 'b106;
									} else {
										break 'b106;
									}
								}
								'b113: {
									v496 = cne_r(v443, splat(0u32 as u32));
									v497 = and_r(v382, v496);
									v498 = any(&v497);
									if v498 {
										'b114: {
											v501 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v503 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v504 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											if ((v218 != 4294967295u32)) {
												v523 = a3;
												break 'b114;
											} else {
												v523 = 0u64;
												break 'b114;
											}
										}
										v524 = add_r(splat(v218 as u32), v371);
										v525 = fla((fp as u64).wrapping_add(17152), 8);
										v526 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v527 = add_r(v524, v526);
										v528 = fla((fp as u64).wrapping_add(17920), 8);
										v529 = ld_u32(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 8);
										v531 = i0089ff1c9d35ae7c(cx, fp.wrapping_add(18944), v497, a0, v35, v501, v503, v504, v447, v523, v527, a4, add_r(v372, v529), v116);
										break 'b113;
									} else {
										break 'b113;
									}
								}
								v508 = fla((fp as u64).wrapping_add(16644), 8);
								v509 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v511 = bsl_r(v382, add_r(v370, v509), v370);
								v512 = fla((fp as u64).wrapping_add(17156), 8);
								v513 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v515 = bsl_r(v382, add_r(v371, v513), v371);
								v516 = fla((fp as u64).wrapping_add(17924), 8);
								v517 = ld_u32(((fp as u64).wrapping_add(17924)) as *const u8, iota(0), 8);
								v519 = bsl_r(v382, add_r(v372, v517), v372);
								if v383 {
									v533 = v369.wrapping_add(a7);
									(v368, v369, v370, v371, v372) = (v382, v533, v511, v515, v519);
									continue 'l65;
								} else {
									v375 = v519;
									break 'b73;
								}
							} else {
								v375 = v372;
								break 'b73;
							}
						} else {
							v375 = v372;
							break 'b73;
						}
					}
					v377 = (words1(v375)[first(&v3) & 15] as u32);
					v378 = i3c63b59956d276c6(cx, fp.wrapping_add(18944), v3, a4, v377, a6, a7, a8);
					return ;
				}
			}
		}
	}
}

