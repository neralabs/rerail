//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i40327b68789677f2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v11: R<2>;
	let mut v40: u64;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<4>;
	let mut v62: u64;
	let mut v63: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v150: R<4>;
	let mut v158: R<4>;
	let mut v161: R<4>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v171: R<2>;
	let mut v173: R<4>;
	let mut v182: R<4>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v284: R<2>;
	let mut v285: u32;
	let mut v286: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v264: R<4>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v287: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v293: bool;
	let mut v289: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: bool;
	let mut v306: bool;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v541: bool;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: bool;
	let mut v324: R<4>;
	let mut v328: R<4>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v335: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v339: R<4>;
	let mut v340: u64;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v347: u64;
	let mut v348: u64;
	let mut v352: u64;
	let mut v353: u64;
	let mut v374: R<4>;
	let mut v376: R<4>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<4>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v390: R<2>;
	let mut v391: u32;
	let mut v392: R<2>;
	let mut v386: R<2>;
	let mut v358: R<4>;
	let mut v360: R<4>;
	let mut v362: R<4>;
	let mut v366: R<4>;
	let mut v367: R<2>;
	let mut v369: R<4>;
	let mut v370: R<2>;
	let mut v372: R<2>;
	let mut v393: bool;
	let mut v387: R<2>;
	let mut v388: bool;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v525: u32;
	let mut v401: R<4>;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v415: R<2>;
	let mut v425: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v428: R<2>;
	let mut v429: u32;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v433: R<2>;
	let mut v450: R<4>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v457: R<4>;
	let mut v459: u64;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: bool;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v469: u32;
	let mut v474: R<2>;
	let mut v480: R<2>;
	let mut v475: R<2>;
	let mut v476: bool;
	let mut v485: R<2>;
	let mut v486: u32;
	let mut v487: R<4>;
	let mut v522: u32;
	let mut v488: bool;
	let mut v504: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: bool;
	let mut v490: R<4>;
	let mut v511: R<4>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v491: R<4>;
	let mut v498: R<2>;
	let mut v502: R<2>;
	let mut v519: u32;
	v11 = k;
	v40 = 0u64;
	v52 = (l64(a0)[first(&v11) & 7] as u64);
	v54 = eq64(a0, splat64(v52 as u64));
	v55 = bic_r(v11, v54);
	v56 = any(&v55);
	if v56 {
		'b5: {
			v58 = fla((fp as u64).wrapping_add(512), 80);
			if v56 {
				v62 = (fp as u64).wrapping_add(512);
				v63 = (fp as u64).wrapping_add(17920);
				i7cfd740552a3f27f(cx, fp.wrapping_add(9216), v11, a0, a1, v62.wrapping_sub(v63));
				break 'b5;
			} else {
				v67 = (fp as u64).wrapping_add(512);
				v68 = (fp as u64).wrapping_add(17920);
				i24fd5690fc2e3f96(cx, fp.wrapping_add(9216), v11, v52, a1, v67.wrapping_sub(v68));
				break 'b5;
			}
		}
		v73 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(0u64)) as *const u8, iota(0), 80);
		v75 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(24u64)) as *const u8, iota(0), 80);
		v77 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(32u64)) as *const u8, iota(0), 80);
		v79 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(40u64)) as *const u8, iota(0), 80);
		v81 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(44u64)) as *const u8, iota(0), 80);
		v83 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(48u64)) as *const u8, iota(0), 80);
		v85 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(52u64)) as *const u8, iota(0), 80);
		v87 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(56u64)) as *const u8, iota(0), 80);
		v89 = cne_r(ld_u8(((fp as u64).wrapping_add(512).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
		cpy(l64(add64(a0, splat64(184u64 as u64))), at((fp as u64).wrapping_add(512), iota(0), 80), &v11, 80);
		sta_u32(add64(a0, splat64(312u64 as u64)), v11, a1);
		sta_u32(add64(a0, splat64(316u64 as u64)), v11, v85);
		v96 = add64(a0, splat64(328u64 as u64));
		sta_u32(v96, v11, v81);
		v98 = add64(a0, splat64(332u64 as u64));
		sta_u32(v98, v11, v83);
		v100 = add64(a0, splat64(320u64 as u64));
		sta_u32(v100, v11, splat(2u32 as u32));
		v102 = ceq_r(v83, v81);
		v103 = v102;
		v104 = bic_r(v11, v103);
		v105 = add64(a0, splat64(304u64 as u64));
		v106 = lda_u32(v105, v104);
		v107 = ceq_r(v106, splat(0u32 as u32));
		v108 = v107;
		v109 = and_r(v104, v108);
		v111 = lda_u32(add64(a0, splat64(360u64 as u64)), v109);
		v115 = orr_r(v102, and_r(v107, ceq_r(v111, splat(4294967295u32 as u32))));
		v116 = and_r(v11, v115);
		v117 = bic_r(v11, v116);
		v118 = any(&v117);
		if v118 {
			'b12: {
				v120 = v89;
				v121 = and_r(v117, v120);
				v122 = any(&v121);
				if v122 {
					v125 = lda_u32(v105, v121);
					v127 = ceq_r(v125, splat(0u32 as u32));
					v128 = and_r(v121, v127);
					v129 = orr_r(v116, v128);
					v130 = bic_r(v121, v129);
					v131 = any(&v130);
					if v131 {
						'b17: {
							v138 = add64(a0, splat64(280u64 as u64));
							v139 = lda_u64(v138, v130);
							v144 = clt_r(and_r((lo::<2, 4>(shr64(v139, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
							v145 = and_r(v130, v144);
							v146 = bic_r(v130, v144);
							v147 = any(&v145);
							if v147 {
								v150 = lda_u64(v138, v145);
								v158 = lda_u64_o(add64(v73, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(shr64(v150, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v145);
								v161 = v158;
								break 'b17;
							} else {
								v161 = splat64(v40 as u64);
								break 'b17;
							}
						}
						v162 = bsl_w(v146, splat64(0u64 as u64), v161);
						v164 = eq64(v162, splat64(0u64 as u64));
						v165 = and_r(v130, v164);
						v166 = orr_r(v129, v165);
						v167 = bic_r(v130, v166);
						v168 = any(&v167);
						if v168 {
							v171 = lda_u32(add64(v73, splat64(632u64 as u64)), v167);
							sta_u32(v100, v167, splat(3u32 as u32));
							v173 = add64(a0, splat64(352u64 as u64));
							sta_u64(v173, v167, mul64(shr64(add64(add64(v162, mul64(splat64(4u64 as u64), add64(cat_w(v171, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
							v182 = ideb9da9d73ad0863(cx, fp.wrapping_add(9216), v167, a0, 0u32);
							v193 = lda_u32_o(add64(v73, add64(v162, mul64(splat64(4u64 as u64), cat_w(and_r((lo::<2, 4>(shr64(mul64(v182, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v171), R([vdupq_n_u32(0); 2]))))), v167);
							sta_u32(v96, v167, v193);
							v196 = lda_u32(add64(v73, splat64(332u64 as u64)), v167);
							sta_u32(v98, v167, v196);
							v198 = orr_r(v166, v167);
							v134 = v198;
							break 'b12;
						} else {
							v134 = v166;
							break 'b12;
						}
					} else {
						v134 = v129;
						break 'b12;
					}
				} else {
					v134 = v116;
					break 'b12;
				}
			}
			v135 = bic_r(v117, v134);
			v136 = any(&v135);
			if v136 {
				'b22: {
					v201 = lda_u32(v105, v135);
					v202 = cne_r(v201, splat(0u32 as u32));
					v203 = v202;
					v204 = and_r(v135, v203);
					v205 = any(&v204);
					if v205 {
						v208 = ia49c60614a0e84a3(cx, fp.wrapping_add(9216), v204, a0, a1);
						v210 = bsl_r(v204, ceq_r(v208, R([vdupq_n_u32(0); 2])), v202);
						v213 = v210;
						break 'b22;
					} else {
						v213 = v202;
						break 'b22;
					}
				}
				'b25: {
					v214 = v213;
					v215 = and_r(v135, v214);
					v216 = any(&v215);
					if v216 {
						v218 = lda_u32(v96, v215);
						sta_u32(v98, v215, v218);
						v220 = orr_r(v134, v215);
						v223 = v220;
						break 'b25;
					} else {
						v223 = v134;
						break 'b25;
					}
				}
				v224 = bic_r(v135, v223);
				v225 = any(&v224);
				if v225 {
					v227 = ibfa978a021d1c0b7(cx, fp.wrapping_add(9216), v224, a0, v58);
					v228 = v227;
					v229 = and_r(v224, v228);
					v230 = orr_r(v223, v229);
					v231 = bic_r(v224, v230);
					v232 = any(&v231);
					if v232 {
						v235 = lda_u32(v105, v231);
						v237 = ceq_r(v235, splat(0u32 as u32));
						v238 = and_r(v231, v237);
						v239 = orr_r(v230, v238);
						v240 = bic_r(v231, v239);
						v241 = any(&v240);
						if v241 {
							(v246, v247) = (v240, splat(0u32 as u32));
							'l32: loop {
								'b37: {
									v248 = any(&v246);
									if v248 {
										'b38: {
											v250 = lda_u32(v105, v246);
											v251 = clt_r(v247, v250);
											v253 = and_r(v251, clt_r(v247, v87));
											v254 = v253;
											v255 = and_r(v246, v254);
											v256 = any(&v255);
											if v256 {
												v261 = lda_u8(add64(v75, cat_w(v247, R([vdupq_n_u32(0); 2]))), v255);
												v262 = v261;
												v264 = lda_u64(add64(a0, splat64(280u64 as u64)), v255);
												v271 = bsl_r(v255, ceq_r(v262, and_r((lo::<2, 4>(shrv64(v264, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v247), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v253);
												v274 = v271;
												break 'b38;
											} else {
												v274 = v253;
												break 'b38;
											}
										}
										v275 = v274;
										v276 = and_r(v246, v275);
										v277 = any(&v276);
										if v277 {
											v280 = bsl_r(v276, add_r(v247, splat(1u32 as u32)), v247);
											v281 = bic_r(v276, v239);
											(v246, v247) = (v281, v280);
											continue 'l32;
										} else {
											(v284, v285, v286) = (v240, 0u32, v239);
											break 'b37;
										}
									} else {
										(v284, v285, v286) = (v240, 0u32, v239);
										break 'b37;
									}
								}
								'l37: loop {
									'b45: {
										v287 = any(&v284);
										if v287 {
											'b46: {
												v293 = (v285 < 2u32);
												if v293 {
													v296 = lda_u32(v105, v284);
													v298 = bsl_r(v284, clt_r(v247, v296), splat(if v293 { u32::MAX } else { 0 }));
													v301 = v298;
													break 'b46;
												} else {
													v301 = splat(if v293 { u32::MAX } else { 0 });
													break 'b46;
												}
											}
											v302 = v301;
											v303 = and_r(v284, v302);
											v304 = any(&v303);
											if v304 {
												'b56: {
													v306 = (v285 == 1u32);
													if v306 {
														v309 = lda_u32(v105, v303);
														v311 = bsl_r(v303, ceq_r(v309, splat(1u32 as u32)), splat(if v306 { u32::MAX } else { 0 }));
														v314 = v311;
														break 'b56;
													} else {
														v314 = splat(if v306 { u32::MAX } else { 0 });
														break 'b56;
													}
												}
												'b66: {
													v316 = and_r(v314, ne64(v77, splat64(0u64 as u64)));
													v319 = and_r(v316, cne_r(v79, splat(2u32 as u32)));
													v320 = and_r(v303, v319);
													v321 = any(&v320);
													if v321 {
														v324 = lda_u64(add64(a0, splat64(280u64 as u64)), v320);
														v328 = i9d4f360786739392(cx, fp.wrapping_add(9216), v320, v77, and_r((lo::<2, 4>(shr64(v324, (0u64 as u32) % 64))), splat(15u32 as u32)));
														v330 = ne64(v328, splat64(0u64 as u64));
														v331 = and_r(v320, v330);
														v332 = any(&v331);
														if v332 {
															'b71: {
																v339 = ideb9da9d73ad0863(cx, fp.wrapping_add(9216), v331, a0, 0u32);
																v340 = (l64(v328)[first(&v331) & 7] as u64);
																v342 = eq64(v328, splat64(v340 as u64));
																v343 = bic_r(v331, v342);
																v344 = any(&v343);
																if v344 {
																	v347 = (fp as u64).wrapping_add(6400);
																	v348 = (fp as u64).wrapping_add(10752);
																	if00148d5d44c5e98(cx, fp.wrapping_add(9216), v331, v328, v339, v347.wrapping_sub(v348));
																	break 'b71;
																} else {
																	v352 = (fp as u64).wrapping_add(6400);
																	v353 = (fp as u64).wrapping_add(10752);
																	ic627dac896821dc7(cx, fp.wrapping_add(9216), v331, v340, v339, v352.wrapping_sub(v353));
																	break 'b71;
																}
															}
															sta_u32(v100, v331, splat(5u32 as u32));
															v358 = add64(a0, splat64(340u64 as u64));
															v360 = add64(v328, splat64(136u64 as u64));
															v362 = sub64(v360, v77);
															sta_u32(v358, v331, (lo::<2, 4>(({ let w0 = l64(v362); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }))));
															v366 = fla((fp as u64).wrapping_add(6400), 8);
															v367 = ld_u32(((fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
															sta_u32(v96, v331, v367);
															v369 = fla((fp as u64).wrapping_add(6404), 8);
															v370 = ld_u32(((fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
															sta_u32(v98, v331, v370);
															v372 = orr_r(v286, v331);
															v335 = v372;
															break 'b66;
														} else {
															v335 = v286;
															break 'b66;
														}
													} else {
														v335 = v286;
														break 'b66;
													}
												}
												'b73: {
													v336 = bic_r(v303, v335);
													v337 = any(&v336);
													if v337 {
														v374 = fla((fp as u64).wrapping_add(9216), 80);
														cpyb((fp as u64).wrapping_add(9216), (fp as u64).wrapping_add(512), &v336, 80);
														v376 = fla((fp as u64).wrapping_add(9280), 80);
														v377 = cne_r(ld_u8(((fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
														v378 = v377;
														v379 = bic_r(v336, v378);
														v380 = ld_u64(((fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
														v382 = lda_u32(add64(v380, splat64(36u64 as u64)), v379);
														v383 = bsl_r(v379, v382, splat(0u32 as u32));
														(v390, v391, v392) = (v336, 0u32, v335);
														'l72: loop {
															v393 = any(&v390);
															if v393 {
																v396 = clt_r(splat(v391 as u32), v383);
																v397 = and_r(v390, v396);
																v398 = any(&v397);
																if v398 {
																	'b82: {
																		v401 = ib737ef52a56dbd2f(cx, fp.wrapping_add(9216), v397, v58, v391);
																		v403 = lda_u32(add64(v401, splat64(0u64 as u64)), v397);
																		v405 = lda_u32(add64(v401, splat64(4u64 as u64)), v397);
																		v406 = (v285 == 0u32);
																		if v406 {
																			v409 = ceq_r(v405, splat(2u32 as u32));
																			v410 = v409;
																			v411 = and_r(v397, v410);
																			v412 = lda_u32(v105, v411);
																			v415 = and_r(and_r(v409, cge_r(v403, v412)), splat(1));
																			v425 = v415;
																			break 'b82;
																		} else {
																			v417 = ceq_r(v405, splat(0u32 as u32));
																			v418 = v417;
																			v419 = and_r(v397, v418);
																			v420 = lda_u32(v105, v419);
																			v423 = and_r(and_r(v417, ceq_r(v403, v420)), splat(1));
																			v425 = v423;
																			break 'b82;
																		}
																	}
																	v426 = cne_r(v425, R([vdupq_n_u32(0); 2]));
																	(v428, v429, v430) = (v397, 0u32, v426);
																	'l83: loop {
																		'b88: {
																			v431 = any(&v428);
																			if v431 {
																				v442 = lda_u32(v105, v428);
																				v445 = and_r(clt_r(splat(v429 as u32), v442), v430);
																				v446 = and_r(v428, v445);
																				v447 = any(&v446);
																				if v447 {
																					v450 = add64(v401, splat64(8u64 as u64));
																					v454 = lda_u16(add64(v450, splat64(((2u32.wrapping_mul(v429) as u64)) as u64)), v446);
																					v455 = v454;
																					v457 = lda_u64(add64(a0, splat64(280u64 as u64)), v446);
																					v459 = (4u32.wrapping_mul(v429) as u64);
																					v464 = bsl_r(v446, ceq_r(v455, and_r((lo::<2, 4>(shr64(v457, (v459 as u32) % 64))), splat(15u32 as u32))), v430);
																					v465 = bic_r(v446, v392);
																					v466 = any(&v465);
																					if v466 {
																						v469 = v429.wrapping_add(1u32);
																						(v428, v429, v430) = (v465, v469, v464);
																						continue 'l83;
																					} else {
																						v433 = v464;
																						break 'b88;
																					}
																				} else {
																					v433 = v430;
																					break 'b88;
																				}
																			} else {
																				v433 = v430;
																				break 'b88;
																			}
																		}
																		'b95: {
																			v434 = bic_r(v397, v392);
																			v436 = ceq_r(v433, R([vdupq_n_u32(0); 2]));
																			v437 = and_r(v434, v436);
																			v438 = bic_r(v434, v437);
																			v439 = bic_r(v438, v392);
																			v440 = any(&v439);
																			if v440 {
																				if v406 {
																					sta_u32(v100, v439, splat(4u32 as u32));
																					iddc8788510e8c1d4(cx, fp.wrapping_add(9216), v439, a0, v401);
																					v480 = orr_r(v392, v439);
																					v474 = v480;
																					break 'b95;
																				} else {
																					if v440 {
																						(v485, v486, v487) = (v439, 0u32, splat64(2611923443488327891u64 as u64));
																						'l100: loop {
																							'b105: {
																								v488 = any(&v485);
																								if v488 {
																									v504 = lda_u32(v105, v485);
																									v506 = clt_r(splat(v486 as u32), v504);
																									v507 = and_r(v485, v506);
																									v508 = any(&v507);
																									if v508 {
																										v511 = ideb9da9d73ad0863(cx, fp.wrapping_add(9216), v507, a0, v486);
																										v513 = i72aa3ab776aae9a9(cx, fp.wrapping_add(9216), v507, v73, 0u32, v487, v511);
																										v514 = bsl_w(v507, v513, v487);
																										v515 = bic_r(v507, v392);
																										v516 = any(&v515);
																										if v516 {
																											v519 = v486.wrapping_add(1u32);
																											(v485, v486, v487) = (v515, v519, v514);
																											continue 'l100;
																										} else {
																											v490 = v514;
																											break 'b105;
																										}
																									} else {
																										v490 = v487;
																										break 'b105;
																									}
																								} else {
																									v490 = v487;
																									break 'b105;
																								}
																							}
																							v491 = iddf22e2f1a6a545b(cx, fp.wrapping_add(9216), v439, v73, 0u32, v391, v490);
																							sta_u32(v100, v439, splat(1u32 as u32));
																							sta_u32(add64(a0, splat64(324u64 as u64)), v439, splat(v391 as u32));
																							sta_u32(v96, v439, (lo::<2, 4>(shr64(v491, (32u64 as u32) % 64))));
																							v498 = lda_u32(v96, v439);
																							sta_u32(v98, v439, add_r(v498, (lo::<2, 4>(v491))));
																							v502 = orr_r(v392, v439);
																							v474 = v502;
																							break 'b95;
																						}
																					} else {
																						v474 = v392;
																						break 'b95;
																					}
																				}
																			} else {
																				v474 = v392;
																				break 'b95;
																			}
																		}
																		v475 = bic_r(v397, v474);
																		v476 = any(&v475);
																		if v476 {
																			v522 = v391.wrapping_add(1u32);
																			(v390, v391, v392) = (v475, v522, v474);
																			continue 'l72;
																		} else {
																			v386 = v474;
																			break 'b73;
																		}
																	}
																} else {
																	v386 = v392;
																	break 'b73;
																}
															} else {
																v386 = v392;
																break 'b73;
															}
														}
													} else {
														v386 = v335;
														break 'b73;
													}
												}
												v387 = bic_r(v303, v386);
												v388 = any(&v387);
												if v388 {
													v525 = v285.wrapping_add(1u32);
													(v284, v285, v286) = (v387, v525, v386);
													continue 'l37;
												} else {
													v289 = v386;
													break 'b45;
												}
											} else {
												v289 = v286;
												break 'b45;
											}
										} else {
											v289 = v286;
											break 'b45;
										}
									}
									v290 = bic_r(v240, v289);
									v291 = any(&v290);
									if v291 {
										v529 = ceq_r(v247, splat(0u32 as u32));
										v530 = and_r(v290, v529);
										v531 = orr_r(v289, v530);
										v532 = bic_r(v290, v531);
										v533 = any(&v532);
										if v533 {
											(v538, v539, v540) = (v532, v81, v83);
											'l55: loop {
												'b63: {
													v541 = any(&v538);
													if v541 {
														v549 = clt_r(v539, v540);
														v550 = and_r(v538, v549);
														v551 = any(&v550);
														if v551 {
															v556 = add_r(v539, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v540, v539).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
															v557 = i2a16a128ad0708d9(cx, fp.wrapping_add(9216), v550, a0, v58, v556, v247);
															v559 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v557.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
															v560 = and_r(v550, v559);
															v561 = bic_r(v550, v559);
															v563 = bsl_r(v560, add_r(v556, splat(1u32 as u32)), v539);
															v564 = bsl_r(v561, v556, v540);
															v565 = bic_r(v550, v531);
															(v538, v539, v540) = (v565, v563, v564);
															continue 'l55;
														} else {
															break 'b63;
														}
													} else {
														break 'b63;
													}
												}
												sta_u32(v100, v532, splat(0u32 as u32));
												sta_u32(add64(a0, splat64(336u64 as u64)), v532, v247);
												sta_u32(v96, v532, v539);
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
		i49708633f5354bfa(cx, fp.wrapping_add(0), v11, v52, a1);
		return ;
	}
}

/// `clif_t_hop`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i404af05fede951a1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	v0 = k;
	v10 = ceq_r(a3, splat(4294967295u32 as u32));
	v11 = bic_r(v0, v10);
	v13 = bsl_r(v11, add_r(a3, splat(1u32 as u32)), splat(4294967295u32 as u32));
	v14 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v18 = lt64(splat64(4294967295u64 as u64), add64(v14, cat_w(a4, R([vdupq_n_u32(0); 2]))));
	v19 = bic_r(v0, v18);
	v21 = bsl_r(v19, add_r(a3, a4), splat(4294967295u32 as u32));
	v23 = clt_r(v21, v13);
	v24 = bic_r(v0, v23);
	v25 = bsl_r(v24, v21, v13);
	v30 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v32 = clt_r(v25, splat(v30 as u32));
	v33 = bic_r(v0, v32);
	v34 = bsl_r(v33, splat(v30 as u32), v25);
	v36 = clt_r(v34, v13);
	v37 = bic_r(v0, v36);
	return bsl_r(v37, v34, v13);
}

/// `k0_pass_place_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i40726aa161bbe61d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v25: u64;
	let mut v35: u32;
	let mut v33: u32;
	'b3: {
		v5 = k;
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = if4efe24dd03617c6(cx, fp.wrapping_add(9216), v5, a0, v13);
		v15 = (((a2 as u64)) as *const u64).read_unaligned();
		v17 = if4efe24dd03617c6(cx, fp.wrapping_add(15872), v5, a0, ((v15 as u32)));
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = if4efe24dd03617c6(cx, fp.wrapping_add(9216), v5, a0, v19);
		v22 = (((v17.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		v25 = (((v14.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
		if ((v25 != 18446744073709551615u64)) {
			v35 = 0u32;
			break 'b3;
		} else {
			v33 = (((v14.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `hp_pop_far`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i40a9ea08fcccce25(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v68: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v117: R<2>;
	let mut v119: u32;
	let mut v153: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v169: R<2>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v181: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<4>;
	let mut v197: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v239: R<4>;
	let mut v240: R<2>;
	let mut v245: R<4>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v13 = ceq_r(a2, splat(1u32 as u32));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = sub_r(a2, splat(1u32 as u32));
			v20 = ceq_r(v18, splat(1u32 as u32));
			v21 = and_r(v15, v20);
			v22 = bsl_r(v21, splat(1u32 as u32), splat(0u32 as u32));
			v23 = orr_r(v14, v21);
			v24 = bic_r(v15, v23);
			v25 = any(&v24);
			if v25 {
				'b9: {
					v30 = lda_u32(a1, v24);
					v35 = lda_u64_o(add64(a0, cat_w(add_r(v30, mul_r(splat(8u32 as u32), v18)), R([vdupq_n_u32(0); 2]))), v24);
					if v25 {
						(v38, v39, v40, v41) = (v24, v5, splat(0u32 as u32), v35);
						'l8: loop {
							'b13: {
								v42 = any(&v38);
								if v42 {
									(v48, v49, v50) = (v38, 1u32, splat(4294967295u32 as u32));
									'l12: loop {
										'b20: {
											v53 = mul_r(splat(2u32 as u32), add_r(mul_r(splat(2u32 as u32), v40), splat(v49 as u32)));
											v54 = add_r(v53, splat(1u32 as u32));
											v56 = clt_r(v54, v18);
											v57 = bic_r(v48, v56);
											v59 = clt_r(v53, v18);
											v60 = bic_r(v57, v59);
											v62 = bsl_r(v57, bsl_r(v60, splat(4294967295u32 as u32), v53), v54);
											v63 = cne_r(v62, splat(4294967295u32 as u32));
											v64 = v63;
											v65 = and_r(v48, v64);
											v66 = any(&v65);
											if v66 {
												'b22: {
													v77 = ceq_r(v50, splat(4294967295u32 as u32));
													v78 = v77;
													v79 = bic_r(v65, v78);
													v80 = any(&v79);
													if v80 {
														v91 = lda_u32(add64(a1, splat64(4u64 as u64)), v79);
														v92 = lda_u32(a1, v79);
														v97 = lda_u64(add64(a0, cat_w(add_r(v92, mul_r(splat(8u32 as u32), v50)), R([vdupq_n_u32(0); 2]))), v79);
														v98 = lda_u32(a1, v79);
														v103 = lda_u64(add64(a0, cat_w(add_r(v98, mul_r(splat(8u32 as u32), v62)), R([vdupq_n_u32(0); 2]))), v79);
														v105 = ceq_r(v91, splat(3u32 as u32));
														v106 = bic_r(v79, v105);
														v108 = and_r(lt64s(v97, v103), splat(1));
														v113 = bsl_r(v79, cne_r(bsl_r(v106, and_r(lt64s(v103, v97), splat(1)), v108), R([vdupq_n_u32(0); 2])), v77);
														v116 = v113;
														break 'b22;
													} else {
														v116 = v77;
														break 'b22;
													}
												}
												v117 = bsl_r(v65, v116, v63);
												v83 = v117;
												break 'b20;
											} else {
												v83 = v63;
												break 'b20;
											}
										}
										v84 = v83;
										v85 = and_r(v48, v84);
										v86 = bsl_r(v85, v62, v50);
										v87 = bic_r(v48, v23);
										v88 = any(&v87);
										if v88 {
											v119 = v49.wrapping_add(1u32);
											if v88 {
												if ((v119 <= 2u32)) {
													(v48, v49, v50) = (v87, v119, v86);
													continue 'l12;
												} else {
													v68 = v86;
													break 'b13;
												}
											} else {
												v68 = v86;
												break 'b13;
											}
										} else {
											v68 = v86;
											break 'b13;
										}
									}
								} else {
									v68 = splat(4294967295u32 as u32);
									break 'b13;
								}
							}
							'b21: {
								v69 = bic_r(v38, v23);
								v70 = ceq_r(v68, splat(4294967295u32 as u32));
								v71 = v70;
								v72 = bic_r(v69, v71);
								v73 = any(&v72);
								if v73 {
									v128 = lda_u32(add64(a1, splat64(4u64 as u64)), v72);
									v129 = lda_u32(a1, v72);
									v134 = lda_u64(add64(a0, cat_w(add_r(v129, mul_r(splat(8u32 as u32), v68)), R([vdupq_n_u32(0); 2]))), v72);
									v136 = ceq_r(v128, splat(3u32 as u32));
									v137 = bic_r(v72, v136);
									v139 = and_r(lt64s(v41, v134), splat(1));
									v145 = bsl_r(v72, ceq_r(cne_r(bsl_r(v137, and_r(lt64s(v134, v41), splat(1)), v139), R([vdupq_n_u32(0); 2])), R([vdupq_n_u32(0); 2])), v70);
									v148 = v145;
									break 'b21;
								} else {
									v148 = v70;
									break 'b21;
								}
							}
							'b29: {
								v149 = v148;
								v150 = and_r(v69, v149);
								v151 = any(&v150);
								if v151 {
									v153 = lda_u32(a1, v150);
									sta_u64(add64(a0, cat_w(add_r(v153, mul_r(splat(8u32 as u32), add_r(mul_r(splat(2u32 as u32), v40), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v150, v41);
									v161 = orr_r(v39, v150);
									v164 = v161;
									break 'b29;
								} else {
									v164 = v39;
									break 'b29;
								}
							}
							'b36: {
								v165 = bic_r(v69, v164);
								v166 = bic_r(v165, v23);
								v167 = any(&v166);
								if v167 {
									'b37: {
										v169 = lda_u32(a1, v166);
										v175 = add64(a0, cat_w(add_r(v169, mul_r(splat(8u32 as u32), add_r(mul_r(splat(2u32 as u32), v40), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
										v176 = lda_u32(a1, v166);
										v177 = mul_r(splat(8u32 as u32), v68);
										v181 = lda_u64(add64(a0, cat_w(add_r(v176, v177), R([vdupq_n_u32(0); 2]))), v166);
										sta_u64(v175, v166, v181);
										v185 = ceq_r(and_r(v68, splat(1)), splat(0u32 as u32));
										v186 = and_r(v166, v185);
										v187 = any(&v186);
										if v187 {
											v197 = lda_u32(a1, v186);
											sta_u64(add64(a0, cat_w(add_r(v197, v177), R([vdupq_n_u32(0); 2]))), v186, v41);
											v202 = orr_r(v164, v186);
											v205 = v202;
											break 'b37;
										} else {
											v205 = v164;
											break 'b37;
										}
									}
									v206 = bic_r(v166, v205);
									v207 = bic_r(v206, v23);
									v208 = any(&v207);
									if v208 {
										v211 = bsl_r(v207, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v68.0[r], vdupq_n_s32(-1)); r += 1; } R(_o) }), v40);
										v213 = lda_u32(add64(a1, splat64(4u64 as u64)), v207);
										v214 = lda_u32(a1, v207);
										v216 = mul_r(splat(8u32 as u32), mul_r(splat(2u32 as u32), v211));
										v220 = lda_u64(add64(a0, cat_w(add_r(v214, v216), R([vdupq_n_u32(0); 2]))), v207);
										v222 = ceq_r(v213, splat(3u32 as u32));
										v223 = bic_r(v207, v222);
										v225 = and_r(lt64s(v41, v220), splat(1));
										v230 = cne_r(bsl_r(v223, and_r(lt64s(v220, v41), splat(1)), v225), R([vdupq_n_u32(0); 2]));
										v231 = and_r(v207, v230);
										v232 = any(&v231);
										if v232 {
											v235 = lda_u32(a1, v231);
											v239 = lda_u64(add64(a0, cat_w(add_r(v235, v216), R([vdupq_n_u32(0); 2]))), v231);
											v240 = lda_u32(a1, v231);
											sta_u64(add64(a0, cat_w(add_r(v240, v216), R([vdupq_n_u32(0); 2]))), v231, v41);
											v245 = bsl_w(v231, v239, v41);
											(v190, v191, v192) = (v205, v211, v245);
											break 'b36;
										} else {
											(v190, v191, v192) = (v205, v211, v41);
											break 'b36;
										}
									} else {
										(v190, v191, v192) = (v205, v40, v41);
										break 'b36;
									}
								} else {
									(v190, v191, v192) = (v164, v40, v41);
									break 'b36;
								}
							}
							v193 = bic_r(v38, v190);
							v194 = bic_r(v193, v23);
							v195 = any(&v194);
							if v195 {
								(v38, v39, v40, v41) = (v194, v190, v191, v192);
								continue 'l8;
							} else {
								break 'b9;
							}
						}
					} else {
						break 'b9;
					}
				}
				v44 = bsl_r(v24, v18, v22);
				v28 = v44;
				break 'b5;
			} else {
				v28 = v22;
				break 'b5;
			}
		} else {
			v28 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v28;
}

/// `wave_seed_open`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i40e5f23943409154(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ic2286a4b5bcedc03(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_xtrace`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i40e72907a1df0bd2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v3: R<2>;
	let mut v14: R<2>;
	let mut v30: i64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v55: u32;
	let mut v60: u64;
	let mut v61: i64;
	let mut v65: R<4>;
	let mut v67: u32;
	let mut v69: u32;
	let mut v76: u32;
	let mut v77: i64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v96: u64;
	let mut v97: u32;
	let mut v103: u32;
	let mut v106: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u32;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u32;
	let mut v129: u32;
	let mut v130: i64;
	let mut v132: u32;
	let mut v139: u32;
	let mut v140: i32;
	let mut v141: u32;
	let mut v146: u32;
	let mut v155: i32;
	let mut v152: i32;
	let mut v156: u32;
	let mut v157: u32;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v173: i64;
	let mut v176: u32;
	let mut v192: R<2>;
	let mut v193: i32;
	let mut v194: u32;
	let mut v195: i64;
	let mut v187: u32;
	let mut v196: bool;
	let mut v205: u32;
	let mut v208: u32;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v202: i32;
	let mut v203: u32;
	'b3: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v30 = 0i64;
		v32 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v39 = (a2 & 255u32);
		v41 = (a2.wrapping_shr(16u32 as u32) & 255u32);
		v43 = (a2.wrapping_shr(8u32 as u32) & 255u32);
		if ((v43 == 253u32)) {
			v46 = 4u32.wrapping_add(v39);
			v48 = (((v34.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v55 = (((v34.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v48.wrapping_mul(a1).wrapping_add(v46))) as u64))) as u64)) as *const u32).read_unaligned();
			v60 = (((v32.wrapping_add(((384u32.wrapping_add(16u32.wrapping_mul(v55)) as u64))) as u64)) as *const u64).read_unaligned();
			v61 = (v60 as i64);
			v65 = splat64(v61 as u64);
			break 'b3;
		} else {
			if ((v43 == 252u32)) {
				v67 = 4u32.wrapping_add(v39);
				v69 = (((v34.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v76 = (((v34.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v69.wrapping_mul(a1).wrapping_add(v67))) as u64))) as u64)) as *const u32).read_unaligned();
				v77 = (v76 as i64);
				v65 = splat64(v77 as u64);
				break 'b3;
			} else {
				'b8: {
					v79 = v34.wrapping_add(324u64);
					v80 = (((v79 as u64)) as *const u32).read_unaligned();
					v87 = (((v34.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v80.wrapping_mul(a1).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v88 = i6f606f366395bb21(cx, fp.wrapping_add(12800), v3, v36, v87, v39);
					v92 = (((v36.wrapping_add(((v88.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v93 = ifa6571dbf67a89d4(cx, fp.wrapping_add(12800), v3, v38, v92);
					v96 = v36.wrapping_add(((v88.wrapping_add(12u32) as u64)));
					v97 = (((v96 as u64)) as *const u32).read_unaligned();
					if ((((v97.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
						v103 = ia13b1a2c1c3e0a95(cx, fp.wrapping_add(12800), v3, v38, a0.wrapping_add(200u64), v93);
						v106 = v103;
						break 'b8;
					} else {
						v106 = 4294967295u32;
						break 'b8;
					}
				}
				if ((v106 != 4294967295u32)) {
					v109 = a0.wrapping_add(200u64);
					v110 = (fp as u64).wrapping_add(18432);
					core::ptr::copy((v109 as u64) as *const u8, (v110 as u64) as *mut u8, 56);
					v112 = (((v110 as u64)) as *const u64).read_unaligned();
					v113 = (fp as u64).wrapping_add(18464);
					v114 = (((v113 as u64)) as *const u32).read_unaligned();
					v119 = (((v112.wrapping_add((((v114.wrapping_add(v106) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v120 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v3, a0, v119);
					v121 = 4u32.wrapping_add(v39);
					v122 = (((v79 as u64)) as *const u32).read_unaligned();
					v129 = (((v34.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v122.wrapping_mul(a1).wrapping_add(v121))) as u64))) as u64)) as *const u32).read_unaligned();
					v130 = i682f4450f41c3e7d(cx, fp.wrapping_add(12800), v3, v120, v129, v41);
					v65 = splat64(v130 as u64);
					break 'b3;
				} else {
					'b15: {
						v132 = (((v79 as u64)) as *const u32).read_unaligned();
						v139 = (((v34.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v132.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v140 = (v139 as i32);
						v141 = (((v96 as u64)) as *const u32).read_unaligned();
						if ((((v141.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
							v146 = (((v96 as u64)) as *const u32).read_unaligned();
							if ((((v146.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
								v152 = v140.wrapping_neg();
								v155 = v152;
								break 'b15;
							} else {
								v155 = v140;
								break 'b15;
							}
						} else {
							v155 = v140;
							break 'b15;
						}
					}
					'b20: {
						v156 = 4u32.wrapping_add(v39);
						v157 = (((v79 as u64)) as *const u32).read_unaligned();
						v164 = (((v34.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v157.wrapping_mul(a1).wrapping_add(v156))) as u64))) as u64)) as *const u32).read_unaligned();
						v165 = a0.wrapping_add(200u64);
						v166 = i40f91cbb04053852(cx, fp.wrapping_add(12800), v3, v38, v165, v93);
						if ((((v164 & 2147483648u32)) != 0u32)) {
							if ((v166 != 4294967295u32)) {
								v173 = ifed60e98f977e95c(cx, fp.wrapping_add(12800), v3, a0, v165, v166, v164, v41);
								v65 = splat64(v173 as u64);
								break 'b3;
							} else {
								break 'b20;
							}
						} else {
							break 'b20;
						}
					}
					'b25: {
						v176 = (((v96 as u64)) as *const u32).read_unaligned();
						if ((((v176 & 536870912u32)) != 0u32)) {
							if ((((v164 & 1073741824u32)) != 0u32)) {
								v187 = (((v36.wrapping_add(((v88.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 == v187.wrapping_sub(1u32))) {
									(v192, v193, v194, v195) = (v14, v155, v164, (0i64 as i64));
									break 'b25;
								} else {
									if ((v164 == 2147483647u32)) {
										(v192, v193, v194, v195) = (v14, v155, v164, (0i64 as i64));
										break 'b25;
									} else {
										v202 = v155.wrapping_neg();
										v203 = (v164 & 1073741823u32);
										(v192, v193, v194, v195) = (v3, v202, v203, v30);
										break 'b25;
									}
								}
							} else {
								(v192, v193, v194, v195) = (v3, v155, v164, v30);
								break 'b25;
							}
						} else {
							(v192, v193, v194, v195) = (v3, v155, v164, v30);
							break 'b25;
						}
					}
					v196 = any(&v192);
					if v196 {
						v205 = (((v96 as u64)) as *const u32).read_unaligned();
						v208 = i5993496258180598(cx, fp.wrapping_add(12800), v192, a0, splat(a1 as u32), v93, ((v205.wrapping_shr(8u32 as u32) & 255u32)), v193);
						v209 = i3814d3a71000b857(cx, fp.wrapping_add(12800), v192, a0, v38, v93, v208, v194, v41);
						v210 = bsl_w(v192, v209, splat64(v195 as u64));
						v65 = v210;
						break 'b3;
					} else {
						v65 = splat64(v195 as u64);
						break 'b3;
					}
				}
			}
		}
	}
	return v65;
}

/// `ch_arg`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i40f3f23593f5db24(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: i64) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v31: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla((fp as u64).wrapping_add(8192), 384);
			v23 = fla((fp as u64).wrapping_add(20480), 384);
			v24 = (fp as u64).wrapping_add(20480);
			v25 = (fp as u64).wrapping_add(65536);
			i68283428d3be995d(cx, fp.wrapping_add(33792), v0, a0, v18, 0u32, a1, 1u32, a2, v24.wrapping_sub(v25));
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20480), &v0, 384);
			v29 = ib12153af08d061e4(cx, fp.wrapping_add(33792), v0, v22);
			(v33, v34, v35, v36) = (v0, v29, splat(v16 as u32), v9);
			'l4: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = cne_r(v34, splat(4294967295u32 as u32));
						v46 = and_r(v33, v45);
						v47 = any(&v46);
						if v47 {
							'b12: {
								v50 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(33792), v46, a0, splat(v18 as u32), v34, splat(2u32 as u32));
								v51 = eq64(v50, a3);
								v52 = v51;
								v53 = and_r(v46, v52);
								v54 = any(&v53);
								if v54 {
									v57 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(33792), v53, a0, splat(v18 as u32), v34, splat(3u32 as u32));
									v59 = bsl_r(v53, eq64(v57, a4), v51);
									v62 = v59;
									break 'b12;
								} else {
									v62 = v51;
									break 'b12;
								}
							}
							'b15: {
								v63 = v62;
								v64 = and_r(v46, v63);
								v65 = any(&v64);
								if v65 {
									v67 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(33792), v64, a0, splat(v18 as u32), v34, splat(4u32 as u32));
									v69 = bsl_r(v64, eq64(v67, splat64(a5 as u64)), v62);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v62;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v46, v73);
								v75 = any(&v74);
								if v75 {
									v77 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(33792), v74, a0, splat(v18 as u32), v34, splat(5u32 as u32));
									v79 = bsl_r(v74, (lo::<2, 4>(v77)), v35);
									v80 = orr_r(v36, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v36, v35);
									break 'b18;
								}
							}
							v85 = bic_r(v46, v83);
							v86 = any(&v85);
							if v86 {
								v88 = ib12153af08d061e4(cx, fp.wrapping_add(33792), v85, v22);
								(v33, v34, v35, v36) = (v85, v88, v84, v83);
								continue 'l4;
							} else {
								(v39, v40) = (v83, v84);
								break 'b9;
							}
						} else {
							(v39, v40) = (v36, v35);
							break 'b9;
						}
					} else {
						(v39, v40) = (v36, v35);
						break 'b9;
					}
				}
				v41 = bic_r(v0, v39);
				v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
				v31 = v42;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i40f91cbb04053852(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: u32;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v36: bool;
	let mut v40: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = ia13b1a2c1c3e0a95(cx, fp.wrapping_add(3072), v1, a0, a1, a2);
		v16 = (v15 != 4294967295u32);
		if v16 {
			v18 = (v12 != 0u32);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	'b6: {
		if v21 {
			v24 = v14.wrapping_mul(8u32).wrapping_add(v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v32 = (((a0.wrapping_add(((v26.wrapping_add(128u32.wrapping_mul(v24)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (v32 != 0u32);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v21;
			break 'b6;
		}
	}
	'b9: {
		if v36 {
			v40 = v15;
			break 'b9;
		} else {
			v40 = 4294967295u32;
			break 'b9;
		}
	}
	return v40;
}

/// `merge_seal_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i413f01ff0c8ef061(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ic72888c6ddae8510(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `sk_counter_add`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4141ae286833ff9b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: i64) {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	v4 = k;
	v14 = lo::<2, 4>(and_r(shr64(a1, (8u64 as u32) % 64), splat64(255u64 as u64)));
	v15 = a0.wrapping_add(336u64);
	v18 = add64(splat64(v15 as u64), mul64(cat_w(v14, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
	v19 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v4, v14), 4);
	v20 = v19;
	v23 = eq64(and_r(a1, splat64(1u64 as u64)), splat64(0u64 as u64));
	v24 = bic_r(v4, v23);
	v26 = bsl_r(v24, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
	{ let i = words2(v14); stj_u32(v4, add_r(v20, mul_r(v26, splat(((a2 as u32)) as u32))), |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	return ;
}

/// `ch_has_var`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4177aa890b089ce7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v15: bool;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v71: u32;
	'b4: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v15 = false;
		v16 = (l64(a0)[first(&v2) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = (l64(a1)[first(&v2) & 7] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = add64(a0, splat64(180u64 as u64));
			v28 = lda_u32(v27, v2);
			v29 = i623357a786526f15(cx, fp.wrapping_add(17408), v2, a0, v28, a4, splat(2u32 as u32));
			v30 = lda_u32(v27, v2);
			v31 = i623357a786526f15(cx, fp.wrapping_add(17408), v2, a0, v30, a4, splat(3u32 as u32));
			v32 = i3e05cda8b10f8612(cx, fp.wrapping_add(9728), v2, a0, a2, a3, v29, v31);
			(v38, v39, v40, v41) = (v2, 0u32, splat(if v15 { u32::MAX } else { 0 }), v9);
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v55 = fla((fp as u64).wrapping_add(8704), 8);
							v56 = i1a0596f5bee28950(cx, fp.wrapping_add(9728), v51, a0, a1, a2, a3, a4, splat(v39 as u32), v55);
							v57 = ceq_r(v56, splat(1u32 as u32));
							v58 = v57;
							v59 = and_r(v51, v58);
							v60 = ld64n((fp as u64).wrapping_add(8704) as u64);
							v63 = and_r(v57, eq64(v60, a5));
							v64 = and_r(v51, v63);
							v65 = bsl_r(v64, splat(if true { u32::MAX } else { 0 }), v40);
							v66 = orr_r(v41, v64);
							v67 = bic_r(v51, v66);
							v68 = any(&v67);
							if v68 {
								v71 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v67, v71, v65, v66);
								continue 'l3;
							} else {
								(v44, v45) = (v66, v65);
								break 'b9;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b9;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b9;
					}
				}
				v46 = bic_r(v2, v44);
				v47 = bsl_r(v46, splat(if false { u32::MAX } else { 0 }), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = i3f505ecb6575bacb(cx, fp.wrapping_add(0), v2, v16, v20, a2, a3, a4, a5);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `merge_places`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i41a0f312b8e51e70(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i5888993d44ad24cf(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `k0_pass_docs_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i41a8418af9c7578e(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v14: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<4>;
	let mut v71: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: u64;
	let mut v104: u32;
	let mut v105: bool;
	let mut v119: R<2>;
	let mut v116: u32;
	let mut v117: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: u32;
	let mut v132: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v154: bool;
	let mut v133: R<2>;
	let mut v158: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v167: R<4>;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: R<4>;
	let mut v174: R<4>;
	let mut v176: u32;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v194: u32;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v187: u64;
	let mut v188: u64;
	let mut v192: u32;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v195: R<4>;
	let mut v197: u32;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: u64;
	let mut v205: R<4>;
	let mut v206: u64;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v213: u64;
	let mut v214: u64;
	let mut v215: u64;
	let mut v218: R<4>;
	let mut v219: u64;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v224: u64;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v230: u64;
	let mut v232: u32;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: R<4>;
	let mut v239: u64;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v244: u64;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v282: bool;
	let mut v256: u32;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v284: R<2>;
	let mut v260: u64;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v269: u32;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v285: u32;
	let mut v271: u32;
	let mut v301: R<2>;
	v14 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(8704);
	v67 = (fp as u64).wrapping_add(52224);
	ifda0216f638d56dc(cx, fp.wrapping_add(35328), v14, v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(8704), 176);
	v71 = (l64(v70)[first(&v14) & 7] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = ic2c17aa8155b9af3(cx, fp.wrapping_add(35328), v14, a29);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = ib9bd12cf59c960a7(cx, fp.wrapping_add(35328), v14, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v64) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v93 = a29.wrapping_sub(v77);
			v94 = ceq_r(a30, splat(0u32 as u32));
			v95 = v94;
			v96 = and_r(v14, v95);
			v97 = any(&v96);
			if v97 {
				'b8: {
					v99 = a27.wrapping_add(0u64);
					v104 = (((v91.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v105 = (v93 >= v104);
					if v105 {
						v119 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v116 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v117 = (v116 != 0u32);
							if v117 {
								v132 = splat(if v117 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v128 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v130 = bsl_r(v96, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
								v132 = v130;
								break 'b13;
							}
						}
						v133 = bsl_r(v96, v132, splat(if v105 { u32::MAX } else { 0 }));
						v119 = v133;
						break 'b8;
					}
				}
				v120 = v119;
				v121 = bic_r(v96, v120);
				v123 = (words2(bsl_r(v121, splat(0u32 as u32), splat(1u32 as u32)))[first(&v96) & 7] as u32);
				(((v99 as u64)) as *mut u32).write_unaligned(v123);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v110 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v111 = (v110 != 0u32);
		if v111 {
			return ;
		} else {
			v137 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v138 = if4efe24dd03617c6(cx, fp.wrapping_add(35328), v14, v66, v137);
			v139 = (fp as u64).wrapping_add(35328);
			core::ptr::copy((v66 as u64) as *const u8, (v139 as u64) as *mut u8, 176);
			v141 = (((v84 as u64)) as *const u64).read_unaligned();
			v143 = if4efe24dd03617c6(cx, fp.wrapping_add(41984), v14, v139, ((v141 as u32)));
			v145 = (((v81.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v146 = if4efe24dd03617c6(cx, fp.wrapping_add(35328), v14, v66, v145);
			v148 = (((v143.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v154 = ide5e70a0c2d208a8(cx, fp.wrapping_add(35328), v14, v92, 2u32, ((428u32.wrapping_add(4u32.wrapping_mul((((v148 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v154)) {
				return ;
			} else {
				'b18: {
					v158 = (v93 == 0u32);
					if v158 {
						v162 = v94;
						break 'b18;
					} else {
						v162 = splat(if v158 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b23: {
					v163 = v162;
					v164 = and_r(v14, v163);
					v165 = any(&v164);
					if v165 {
						'b25: {
							v167 = fla((fp as u64).wrapping_add(22016), 16);
							v169 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v170 = if4efe24dd03617c6(cx, fp.wrapping_add(35328), v164, v66, v169);
							v171 = fla((fp as u64).wrapping_add(35584), 16);
							zrob((fp as u64).wrapping_add(35584), &v164, 16);
							stj_u64(v164, splat64(v170 as u64), |j| (((fp as u64).wrapping_add(35584)).wrapping_add(j as u64 * 16)) as *mut u8);
							v174 = fla((fp as u64).wrapping_add(35592), 16);
							v176 = (((v170.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							stj_u32(v164, splat(v176 as u32), |j| (((fp as u64).wrapping_add(35592)).wrapping_add(j as u64 * 16)) as *mut u8);
							v178 = fla((fp as u64).wrapping_add(36352), 16);
							cpyb((fp as u64).wrapping_add(36352), (fp as u64).wrapping_add(35584), &v164, 16);
							v180 = fla((fp as u64).wrapping_add(22528), 16);
							cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(35584), &v164, 16);
							cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(35584), &v164, 16);
							if v165 {
								v194 = 0u32;
								'l24: loop {
									'b31: {
										v195 = fla((fp as u64).wrapping_add(23296), 24);
										v197 = (((v146.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
										v200 = v197.wrapping_sub(4u32).wrapping_sub(8u32).wrapping_add(v194);
										v201 = (fp as u64).wrapping_add(24064);
										v202 = (fp as u64).wrapping_add(37888);
										i60b1dd0b21cbcd85(cx, fp.wrapping_add(35328), v164, v146, v200, v201.wrapping_sub(v202));
										v205 = fla((fp as u64).wrapping_add(24064), 24);
										v206 = (l64(v205)[first(&v164) & 7] as u64);
										core::ptr::copy((v206 as u64) as *const u8, (v201 as u64) as *mut u8, 24);
										cpy(at((fp as u64).wrapping_add(23296), iota(0), 24), [(v201 as u64); 8], &v164, 24);
										v209 = id489462528d239bf(cx, fp.wrapping_add(35328), v164, v195);
										v210 = id26e3c4bcac353b2(cx, fp.wrapping_add(35328), v164, v167, v195, v209);
										if ((v194 == 7u32)) {
											v256 = 8u32;
											break 'b31;
										} else {
											if ((v194 == 6u32)) {
												v256 = 6u32;
												break 'b31;
											} else {
												v269 = v194.wrapping_add(3u32).checked_rem(6u32).unwrap_or(0);
												v256 = v269;
												break 'b31;
											}
										}
									}
									v260 = v138.wrapping_add(((388u32.wrapping_add(4u32.wrapping_mul(v256)) as u64)));
									v262 = ceq_r(v210, splat(4294967295u32 as u32));
									v263 = bic_r(v164, v262);
									(((v260 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v263, v210, splat(0u32 as u32)))[last(&v164)] as u32));
									if v165 {
										v271 = v194.wrapping_add(1u32);
										if v165 {
											if ((v271 < 8u32)) {
												v194 = v271;
												continue 'l24;
											} else {
												break 'b25;
											}
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
							} else {
								break 'b25;
							}
						}
						v213 = (fp as u64).wrapping_add(23040);
						v214 = (fp as u64).wrapping_add(23808);
						v215 = (fp as u64).wrapping_add(37888);
						i60b1dd0b21cbcd85(cx, fp.wrapping_add(35328), v164, v146, 104u32, v214.wrapping_sub(v215));
						v218 = fla((fp as u64).wrapping_add(23808), 24);
						v219 = (l64(v218)[first(&v164) & 7] as u64);
						core::ptr::copy((v219 as u64) as *const u8, (v214 as u64) as *mut u8, 24);
						core::ptr::copy((v214 as u64) as *const u8, (v213 as u64) as *mut u8, 24);
						v222 = i8e8dfc2b9544e1c2(cx, fp.wrapping_add(35328), v164, v213);
						v223 = id26e3c4bcac353b2(cx, fp.wrapping_add(35328), v164, v167, splat64(v213 as u64), v222);
						v224 = v138.wrapping_add(424u64);
						v226 = ceq_r(v223, splat(4294967295u32 as u32));
						v227 = bic_r(v164, v226);
						(((v224 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v227, v223, splat(0u32 as u32)))[last(&v164)] as u32));
						v230 = (fp as u64).wrapping_add(24832);
						v232 = (((v146.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
						v234 = v232.wrapping_sub(33u32).wrapping_add(7u32);
						v235 = (fp as u64).wrapping_add(25600);
						i60b1dd0b21cbcd85(cx, fp.wrapping_add(35328), v164, v146, v234, v235.wrapping_sub(v215));
						v238 = fla((fp as u64).wrapping_add(25600), 24);
						v239 = (l64(v238)[first(&v164) & 7] as u64);
						core::ptr::copy((v239 as u64) as *const u8, (v235 as u64) as *mut u8, 24);
						core::ptr::copy((v235 as u64) as *const u8, (v230 as u64) as *mut u8, 24);
						v242 = i8e8dfc2b9544e1c2(cx, fp.wrapping_add(35328), v164, v230);
						v243 = id26e3c4bcac353b2(cx, fp.wrapping_add(35328), v164, v167, splat64(v230 as u64), v242);
						v244 = v138.wrapping_add(416u64);
						v246 = ceq_r(v243, splat(4294967295u32 as u32));
						v247 = bic_r(v164, v246);
						(((v244 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v247, v243, splat(0u32 as u32)))[last(&v164)] as u32));
						break 'b23;
					} else {
						break 'b23;
					}
				}
				v185 = fla((fp as u64).wrapping_add(22016), 184);
				v186 = fla((fp as u64).wrapping_add(27904), 184);
				v187 = (fp as u64).wrapping_add(27904);
				v188 = (fp as u64).wrapping_add(47616);
				i0ea9e01742a819ba(cx, fp.wrapping_add(35328), v14, v66, v143, v146, v93, v187.wrapping_sub(v188));
				cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(27904), &v14, 184);
				v192 = i5e3d2e655c609172(cx, fp.wrapping_add(35328), v14, v66, v143, v93);
				(v279, v280, v281) = (v14, a30, splat(0u32 as u32));
				'l26: loop {
					'b36: {
						v282 = any(&v279);
						if v282 {
							v288 = clt_r(v280, splat(v192 as u32));
							v289 = and_r(v279, v288);
							v290 = any(&v289);
							if v290 {
								v293 = if3b750ba07e709b8(cx, fp.wrapping_add(35328), v289, v185, v280);
								v294 = v293;
								v295 = bic_r(v289, v294);
								v298 = bsl_r(v289, add_r(v281, bsl_r(v295, splat(0u32 as u32), splat(1u32 as u32))), v281);
								if v290 {
									v301 = add_r(v280, splat(a31 as u32));
									(v279, v280, v281) = (v289, v301, v298);
									continue 'l26;
								} else {
									v284 = v298;
									break 'b36;
								}
							} else {
								v284 = v281;
								break 'b36;
							}
						} else {
							v284 = v281;
							break 'b36;
						}
					}
					v285 = i61bcfa55701745d2(cx, fp.wrapping_add(35328), v14, v284, a30, a31, a27);
					if v97 {
						(((v138.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v93)) as u64))) as u64)) as *mut u32).write_unaligned(v285);
						return ;
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `wave_join_scan`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i41baefc95c87010d(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i27709556ac635706(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `cand_id`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i41d6ecef3407b197(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<4>;
	let mut v65: u64;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v72: u64;
	let mut v73: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	'b5: {
		v0 = k;
		v5 = 0u32;
		v12 = cne_r(lda_u8(add64(a1, splat64(20u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
		v13 = v12;
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a1, splat64(12u64 as u64));
			v19 = lda_u32(v18, v15);
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v15);
			v24 = clt_r(a2, sub_r(v19, v21));
			v25 = and_r(v15, v24);
			v26 = lda_u32(v20, v25);
			v28 = bsl_r(v25, add_r(v26, a2), a2);
			v29 = orr_r(v14, v25);
			v30 = bic_r(v15, v29);
			v31 = any(&v30);
			if v31 {
				v36 = lda_u32(v18, v30);
				v37 = lda_u32(v20, v30);
				v39 = sub_r(a2, sub_r(v36, v37));
				v41 = lda_u32(add64(a1, splat64(4u64 as u64)), v30);
				(v44, v45, v46, v47, v48, v49) = (v30, v41, splat(v5 as u32), v39, v28, v29);
				'l6: loop {
					'b11: {
						v50 = any(&v44);
						if v50 {
							v55 = lda_u32(a1, v44);
							v56 = cne_r(v45, v55);
							v59 = and_r(v56, cne_r(v45, splat(4294967295u32 as u32)));
							v60 = and_r(v44, v59);
							v61 = any(&v60);
							if v61 {
								'b14: {
									v64 = fla((fp as u64).wrapping_add(6912), 80);
									v65 = (l64(a0)[first(&v60) & 7] as u64);
									v67 = eq64(a0, splat64(v65 as u64));
									v68 = bic_r(v60, v67);
									v69 = any(&v68);
									if v69 {
										v72 = (fp as u64).wrapping_add(6912);
										v73 = (fp as u64).wrapping_add(22016);
										i7cfd740552a3f27f(cx, fp.wrapping_add(13312), v60, a0, v45, v72.wrapping_sub(v73));
										break 'b14;
									} else {
										v77 = (fp as u64).wrapping_add(6912);
										v78 = (fp as u64).wrapping_add(22016);
										i24fd5690fc2e3f96(cx, fp.wrapping_add(13312), v60, v65, v45, v77.wrapping_sub(v78));
										break 'b14;
									}
								}
								'b17: {
									v83 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(52u64)) as *const u8, iota(0), 80);
									v84 = bsl_r(v60, v83, v46);
									v85 = i19b045b2055f7c62(cx, fp.wrapping_add(13312), v60, v64);
									v87 = clt_r(v47, v85);
									v88 = and_r(v60, v87);
									v89 = any(&v88);
									if v89 {
										v91 = i30e9219355adec9f(cx, fp.wrapping_add(13312), v88, a0, v64, v47);
										v92 = lda_u32(v20, v88);
										v94 = clt_r(v91, v92);
										v95 = bic_r(v88, v94);
										v97 = bsl_r(v88, bsl_r(v95, splat(4294967295u32 as u32), v91), v48);
										v98 = orr_r(v49, v88);
										(v101, v102) = (v98, v97);
										break 'b17;
									} else {
										(v101, v102) = (v49, v48);
										break 'b17;
									}
								}
								v103 = bic_r(v60, v101);
								v105 = bsl_r(v103, sub_r(v47, v85), v47);
								v106 = bsl_r(v103, v84, v45);
								(v44, v45, v46, v47, v48, v49) = (v103, v106, v84, v105, v102, v101);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v52 = bic_r(v30, v49);
					v53 = bsl_r(v52, splat(4294967295u32 as u32), v48);
					v34 = v53;
					break 'b5;
				}
			} else {
				v34 = v28;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `ch_pv_agg`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i41f3ec820a7151b8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	'b3: {
		v0 = k;
		v12 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v17 = ceq_r(a3, splat(4294967294u32 as u32));
		v19 = orr_r(v17, ceq_r(a3, splat(4294967295u32 as u32)));
		v20 = v19;
		v21 = bic_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = ia3832fbc4d89846b(cx, fp.wrapping_add(9728), v21, a0, a1, a3);
			v26 = bsl_r(v21, ceq_r(v24, R([vdupq_n_u32(0); 2])), v19);
			v29 = v26;
			break 'b3;
		} else {
			v29 = v19;
			break 'b3;
		}
	}
	'b6: {
		v30 = v29;
		v31 = and_r(v0, v30);
		v32 = bic_r(v0, v31);
		v33 = any(&v32);
		if v33 {
			v35 = i6bf9f808c95e2d9f(cx, fp.wrapping_add(17408), v32, a0, v16, a3, 2u32);
			v36 = ieb561b4953280219(cx, fp.wrapping_add(9728), v32, a1, v12, v14, v35);
			v37 = bsl_r(v32, v36, splat(4294967295u32 as u32));
			v40 = v37;
			break 'b6;
		} else {
			v40 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v40;
}

/// `merge_encruns_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i421917be3dc294e1(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<4>;
	let mut v54: u64;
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
	let mut v102: R<4>;
	let mut v103: u64;
	let mut v104: u64;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v134: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(73728);
	ifda0216f638d56dc(cx, fp.wrapping_add(56832), v6, v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7936), 176);
	v54 = (l64(v53)[first(&v6) & 7] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = ic2c17aa8155b9af3(cx, fp.wrapping_add(56832), v6, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = ib9bd12cf59c960a7(cx, fp.wrapping_add(56832), v6, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v47) as u64)));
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
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v6, v97);
			v99 = bic_r(v6, v98);
			v100 = any(&v99);
			if v100 {
				v102 = fla((fp as u64).wrapping_add(19968), 216);
				v103 = (fp as u64).wrapping_add(19968);
				v104 = (fp as u64).wrapping_add(76800);
				i0e2e9fe770bd96dc(cx, fp.wrapping_add(56832), v99, v49, v64, v67, false, v103.wrapping_sub(v104));
				v108 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = v64.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v99, v49, v110);
				v112 = (fp as u64).wrapping_add(33792);
				v113 = (fp as u64).wrapping_add(59904);
				i7c01ab7a53887ba9(cx, fp.wrapping_add(56832), v99, v111, v108, v112.wrapping_sub(v113));
				v116 = (((v109 as u64)) as *const u32).read_unaligned();
				v117 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v99, v49, v116);
				v119 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v120 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v99, v49, v119);
				v121 = fla((fp as u64).wrapping_add(33792), 64);
				v122 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v99, 64);
				v124 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v126 = lda_u32_o(add64(v124, splat64(4u64 as u64)), v99);
				v127 = (fp as u64).wrapping_add(38144);
				v128 = (fp as u64).wrapping_add(70656);
				id078272466add6b3(cx, fp.wrapping_add(56832), v99, splat64(v120 as u64), v102, v126, v127.wrapping_sub(v128));
				v131 = fla((fp as u64).wrapping_add(38144), 104);
				v132 = fla((fp as u64).wrapping_add(44800), 360);
				v133 = (fp as u64).wrapping_add(44800);
				v134 = (fp as u64).wrapping_add(89088);
				i1735f9ef814ed48c(cx, fp.wrapping_add(56832), v99, v102, v121, splat64(v117 as u64), v131, v133.wrapping_sub(v134));
				i9263cba19c029cc7(cx, fp.wrapping_add(56832), v99, v132, v90);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i42274b94e9927fd9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u32, a4: R<2>, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v31: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v66: R<2>;
	let mut v57: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v80: R<2>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = 384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a3).wrapping_add(0u32)));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v31 = a2.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v27)) as u64)));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				(((v31 as u64)) as *mut u32).write_unaligned((words2(v66)[last(&v2)] as u32));
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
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
	v36 = a2.wrapping_add(((v24.wrapping_add(8u32) as u64)));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	(((v36 as u64)) as *mut u32).write_unaligned((words2(mul_r(v44, a4))[last(&v2)] as u32));
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v80, 1, v51, a6);
		return ;
	} else {
		return ;
	}
}

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i422fc01126f9b8db(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v55: u32;
	let mut v60: u32;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(52736);
		i05a0a2b81072f040(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false, v13.wrapping_sub(v14));
		v18 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v2, a0, v20);
		v22 = (fp as u64).wrapping_add(21248);
		v23 = (fp as u64).wrapping_add(35840);
		i19f34fa7df511e7d(cx, fp.wrapping_add(32768), v2, v21, v18, v22.wrapping_sub(v23));
		v26 = (((v19 as u64)) as *const u32).read_unaligned();
		v27 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v2, a0, v26);
		v29 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v30 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v2, a0, v29);
		v31 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v22 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v33 = (((v31 as u64)) as *const u64).read_unaligned();
		v35 = (((v33.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v36 = (fp as u64).wrapping_add(28928);
		v37 = (fp as u64).wrapping_add(46592);
		i7e06558401bb4de0(cx, fp.wrapping_add(32768), v2, v30, v13, v35, v36.wrapping_sub(v37));
		v41 = (((v36.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v43 = (((v36.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v45 = (((v36.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v22 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v47 = (((v31 as u64)) as *const u64).read_unaligned();
		v49 = (((v47.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v49 != 0u32)) {
			v55 = 0u32;
			break 'b3;
		} else {
			if ((v45 != 0u32)) {
				v60 = (((v41.wrapping_add(((v43.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v55 = v60;
				break 'b3;
			} else {
				v55 = 0u32;
				break 'b3;
			}
		}
	}
	return v55;
}

/// `probe_of_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4235f2b374351f39(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: u64) {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<4>;
	let mut v15: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v17: R<4>;
	let mut v47: u64;
	let mut v52: R<4>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v55: u32;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v42 = clt_r(splat(v13 as u32), a4);
				v43 = and_r(v12, v42);
				v44 = any(&v43);
				if v44 {
					v47 = (v13 as u64);
					v52 = bsl_w(v43, orr_r(v14, splat64(v47.wrapping_shl(((4u32.wrapping_mul(v13) as u64)) as u32) as u64)), v14);
					if v44 {
						v55 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v43, v55, v52);
						continue 'l1;
					} else {
						v17 = v52;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		v18 = (fp as u64).wrapping_add(38656);
		v19 = (fp as u64).wrapping_add(94208);
		i5e56dafe18d4ec34(cx, fp.wrapping_add(75776), v1, a0, a1, v18.wrapping_sub(v19));
		v22 = fla((fp as u64).wrapping_add(38960), 384);
		stj_u32(v1, a4, |j| (((fp as u64).wrapping_add(38960)).wrapping_add(j as u64 * 384)) as *mut u8);
		v24 = fla((fp as u64).wrapping_add(38832), 384);
		stj_u64(v1, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(38832)).wrapping_add(j as u64 * 384)) as *mut u8);
		v26 = fla((fp as u64).wrapping_add(38952), 384);
		stj_u32(v1, a3, |j| (((fp as u64).wrapping_add(38952)).wrapping_add(j as u64 * 384)) as *mut u8);
		v28 = fla((fp as u64).wrapping_add(38936), 384);
		stj_u64(v1, v17, |j| (((fp as u64).wrapping_add(38936)).wrapping_add(j as u64 * 384)) as *mut u8);
		v30 = fla((fp as u64).wrapping_add(38944), 384);
		stj_u64(v1, v17, |j| (((fp as u64).wrapping_add(38944)).wrapping_add(j as u64 * 384)) as *mut u8);
		v32 = fla((fp as u64).wrapping_add(38656), 384);
		v33 = fla((fp as u64).wrapping_add(63488), 4);
		v35 = fla((fp as u64).wrapping_add(6912), 4);
		v37 = fla((fp as u64).wrapping_add(19456), 384);
		cpyb((fp as u64).wrapping_add(19456).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(38656), &v1, 384);
		return ;
	}
}

/// `wv_compare`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4292231496b0f4cf(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	'b5: {
		v0 = k;
		v10 = ceq_r(a0, splat(0u32 as u32));
		v11 = and_r(v0, v10);
		v12 = eq64(a1, a2);
		v13 = bic_r(v0, v11);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a0, splat(1u32 as u32));
			v18 = and_r(v13, v17);
			v20 = bsl_r(v18, ne64(a1, a2), v12);
			v21 = orr_r(v11, v18);
			v22 = bic_r(v13, v21);
			v23 = any(&v22);
			if v23 {
				v29 = ceq_r(a0, splat(2u32 as u32));
				v30 = and_r(v22, v29);
				v32 = bsl_r(v30, lt64s(a1, a2), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v22, v33);
				v35 = any(&v34);
				if v35 {
					v39 = ceq_r(a0, splat(3u32 as u32));
					v40 = and_r(v34, v39);
					v42 = bsl_r(v40, ge64s(a2, a1), v32);
					v43 = orr_r(v33, v40);
					v44 = bic_r(v34, v43);
					v46 = ceq_r(a0, splat(4u32 as u32));
					v47 = and_r(v44, v46);
					v49 = bsl_r(v47, lt64s(a2, a1), v42);
					v50 = orr_r(v43, v47);
					v51 = bic_r(v44, v50);
					v53 = bsl_r(v51, ge64s(a1, a2), v49);
					v26 = v53;
					break 'b5;
				} else {
					v26 = v32;
					break 'b5;
				}
			} else {
				v26 = v20;
				break 'b5;
			}
		} else {
			v26 = v12;
			break 'b5;
		}
	}
	return v26;
}

/// `chains_names_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i42d33187e9520624(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ife7529954ccc50b3(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `digest_before`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i42e0d055bfc680c6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<4>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v12 = lda_u64_o(a0, v1);
		v14 = lda_u32_o(add64(v12, splat64(0u64 as u64)), v1);
		v16 = ceq_r(a2, v14);
		v17 = and_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(a1, v17);
			v22 = lda_u32(add64(a1, splat64(12u64 as u64)), v17);
			v30 = lda_u64_o(add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(add_r(v14, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) }))), R([vdupq_n_u32(0); 2]))), v17);
			(v33, v34) = (v17, v30);
			break 'b3;
		} else {
			(v33, v34) = (v5, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b6: {
		v35 = bic_r(v1, v33);
		v36 = any(&v35);
		if v36 {
			v38 = lda_u64(a1, v35);
			v40 = lda_u32(add64(a1, splat64(12u64 as u64)), v35);
			v46 = lda_u64_o(add64(v38, cat_w(add_r(v40, mul_r(splat(8u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a2.0[r], vdupq_n_s32(-6)); r += 1; } R(_o) }))), R([vdupq_n_u32(0); 2]))), v35);
			v47 = lda_u64(a1, v35);
			v49 = lda_u32(add64(a1, splat64(8u64 as u64)), v35);
			v54 = lda_u64_o(add64(v47, cat_w(add_r(v49, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v35);
			v56 = bsl_w(v35, add64(v46, v54), v34);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v34;
			break 'b6;
		}
	}
	return v59;
}

