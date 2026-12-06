//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `probe_bound`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib2eb7aa33d381ef0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> R<2> {
	let mut v11: R<2>;
	let mut v15: R<2>;
	let mut v42: u32;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v76: R<2>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: bool;
	let mut v71: u32;
	let mut v72: u64;
	let mut v80: R<2>;
	let mut v84: bool;
	let mut v81: bool;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v99: u64;
	let mut v107: u64;
	let mut v110: u64;
	let mut v96: bool;
	let mut v194: u64;
	let mut v195: u32;
	let mut v196: bool;
	let mut v113: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v117: u32;
	let mut v124: u64;
	let mut v125: i64;
	let mut v136: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v142: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v226: u32;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v231: R<2>;
	let mut v160: u64;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: bool;
	let mut v167: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v173: u32;
	let mut v174: R<4>;
	let mut v176: i64;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v238: bool;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v191: R<2>;
	let mut v246: u32;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v260: u64;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v240: u32;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v276: R<2>;
	let mut v289: bool;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v337: u64;
	let mut v339: u64;
	let mut v340: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v312: bool;
	let mut v348: u32;
	let mut v344: u64;
	let mut v346: u32;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v350: R<2>;
	let mut v351: u32;
	let mut v352: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v353: bool;
	let mut v357: bool;
	let mut v355: R<2>;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: u32;
	let mut v443: R<2>;
	let mut v445: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v369: u64;
	let mut v371: u32;
	let mut v372: bool;
	let mut v454: u64;
	let mut v458: u64;
	let mut v460: u64;
	let mut v464: R<2>;
	let mut v376: u32;
	let mut v377: u32;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v383: u32;
	let mut v384: R<2>;
	let mut v468: R<4>;
	let mut v469: i64;
	let mut v470: u64;
	let mut v472: u64;
	let mut v475: R<4>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v466: bool;
	let mut v385: bool;
	let mut v487: u32;
	let mut v483: u64;
	let mut v485: u32;
	let mut v394: u32;
	let mut v395: bool;
	let mut v387: R<2>;
	let mut v489: R<2>;
	let mut v490: u32;
	let mut v491: R<2>;
	let mut v398: R<2>;
	let mut v401: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v492: bool;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v427: u32;
	let mut v428: u32;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v502: bool;
	let mut v494: R<2>;
	let mut v406: u64;
	let mut v410: u16;
	let mut v411: u32;
	let mut v413: u64;
	let mut v420: R<2>;
	let mut v506: R<2>;
	let mut v509: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v500: R<2>;
	let mut v423: u32;
	let mut v435: u32;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: bool;
	let mut v514: u64;
	let mut v516: u32;
	let mut v517: bool;
	let mut v521: u32;
	let mut v522: u32;
	let mut v524: R<2>;
	let mut v527: R<2>;
	let mut v528: u32;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v539: u32;
	let mut v540: bool;
	let mut v532: R<2>;
	let mut v543: R<2>;
	let mut v546: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v573: R<2>;
	let mut v551: u64;
	let mut v555: u16;
	let mut v556: u32;
	let mut v558: u64;
	let mut v565: R<2>;
	let mut v586: u32;
	let mut v581: R<4>;
	let mut v568: u32;
	let mut v575: R<4>;
	let mut v576: u32;
	let mut v582: R<4>;
	let mut v584: R<2>;
	let mut v601: u32;
	let mut v577: i64;
	let mut v579: R<4>;
	let mut v592: u32;
	let mut v595: u32;
	'b4: {
		v11 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v42 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		if ((v42 != 4294967295u32)) {
			(v45, v46) = (v42, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v47 = (fp as u64).wrapping_add(768);
					v48 = (fp as u64).wrapping_add(3328);
					i841100fc9a10d192(cx, fp.wrapping_add(9728), v11, a0, v45);
					v50 = (fp as u64).wrapping_add(18432);
					core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 80);
					core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 80);
					v54 = (((v48.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v56 = (((v48.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					v58 = (((v48.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
					v60 = (((v48.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v62 = (((v48.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v64 = (((v48.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v66 = (((v48.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v68 = (((v48.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v70 = ((((v48.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
					v71 = v64.wrapping_sub(v62);
					v72 = a0.wrapping_add(184u64);
					core::ptr::copy((v47 as u64) as *const u8, (v72 as u64) as *mut u8, 80);
					if ((v71 == 0u32)) {
						v80 = v46;
						break 'b7;
					} else {
						v84 = any(&v11);
						if v84 {
							'b18: {
								if v70 {
									'b19: {
										v88 = a0.wrapping_add(304u64);
										v89 = (((v88 as u64)) as *const u32).read_unaligned();
										if ((v89 != 0u32)) {
											v99 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v107 = (((v54.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(((((v99.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64))) as u64)) as *const u64).read_unaligned();
											v110 = v107;
											break 'b19;
										} else {
											v110 = 0u64;
											break 'b19;
										}
									}
									if ((v110 == 0u64)) {
										v113 = add_r(v46, splat(v71 as u32));
										v80 = v113;
										break 'b7;
									} else {
										if v84 {
											v117 = (((v54.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
											v124 = v110.wrapping_add(4u64.wrapping_mul((((v117 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
											v125 = ia48e139383c72acc(cx, fp.wrapping_add(9728), v11, a0, 0u32);
											v136 = (((v54.wrapping_add(((v110.wrapping_add(((4u32.wrapping_mul(((((((((v125 as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v117))) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
											(v139, v140, v141) = (v11, splat(v136 as u32), v46);
											'l29: loop {
												v142 = any(&v139);
												if v142 {
													v145 = cne_r(v140, splat(0u32 as u32));
													v146 = and_r(v139, v145);
													v147 = any(&v146);
													if v147 {
														'b46: {
															v151 = sub_r(add_r(splat(v62 as u32), v140), splat(1u32 as u32));
															v152 = (((v88 as u64)) as *const u32).read_unaligned();
															v153 = i7e4781592580764e(cx, fp.wrapping_add(9728), v146, a0, v47, v151, splat(v152 as u32));
															v154 = ceq_r(v153, splat((0i64 as i32) as u32));
															v155 = v154;
															v156 = and_r(v146, v155);
															v157 = any(&v156);
															if v157 {
																'b48: {
																	v160 = (fp as u64).wrapping_add(9984);
																	core::ptr::copy((v47 as u64) as *const u8, (v160 as u64) as *mut u8, 80);
																	v162 = a0.wrapping_add(352u64);
																	v163 = (((v162 as u64)) as *const u32).read_unaligned();
																	v164 = (v163 != 4294967295u32);
																	if v164 {
																		v173 = (((v162 as u64)) as *const u32).read_unaligned();
																		v174 = i072517ba66dc101c(cx, fp.wrapping_add(13312), v156, v160, v151, splat(v173 as u32));
																		v176 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																		v178 = bsl_r(v156, ge64s(v174, splat64(v176 as u64)), splat(if v164 { u32::MAX } else { 0 }));
																		v181 = v178;
																		break 'b48;
																	} else {
																		v181 = splat(if v164 { u32::MAX } else { 0 });
																		break 'b48;
																	}
																}
																v183 = bsl_r(v156, ceq_r(v181, R([vdupq_n_u32(0); 2])), v154);
																v167 = v183;
																break 'b46;
															} else {
																v167 = v154;
																break 'b46;
															}
														}
														v168 = v167;
														v169 = and_r(v146, v168);
														v171 = bsl_r(v169, add_r(v141, splat(1u32 as u32)), v141);
														if v147 {
															v186 = mul_r(splat(4u32 as u32), sub_r(v140, splat(1u32 as u32)));
															v191 = ld_u32((0u64.wrapping_add((v124 as u64)).wrapping_add((v54 as u64))) as *const u8, ix_on(v146, v186), 1);
															(v139, v140, v141) = (v146, v191, v171);
															continue 'l29;
														} else {
															(v93, v94, v95) = (v15, v11, v171);
															break 'b18;
														}
													} else {
														(v93, v94, v95) = (v15, v11, v141);
														break 'b18;
													}
												} else {
													(v93, v94, v95) = (v15, v11, v141);
													break 'b18;
												}
											}
										} else {
											(v93, v94, v95) = (v11, v15, v46);
											break 'b18;
										}
									}
								} else {
									(v93, v94, v95) = (v11, v15, v46);
									break 'b18;
								}
							}
							v96 = any(&v93);
							if v96 {
								'b28: {
									v194 = a0.wrapping_add(304u64);
									v195 = (((v194 as u64)) as *const u32).read_unaligned();
									v196 = (v195 != 0u32);
									if v196 {
										v199 = i42bba078202114b4(cx, fp.wrapping_add(9728), v93, splat64(a0 as u64), splat(v45 as u32));
										v201 = bsl_r(v93, ceq_r(v199, R([vdupq_n_u32(0); 2])), splat(if v196 { u32::MAX } else { 0 }));
										v204 = v201;
										break 'b28;
									} else {
										v204 = splat(if v196 { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								v205 = v204;
								v206 = and_r(v93, v205);
								v207 = orr_r(v94, v206);
								v208 = bic_r(v93, v207);
								v209 = any(&v208);
								if v209 {
									v211 = ib53d5d7f8fc9c231(cx, fp.wrapping_add(9728), v208, splat64(a0 as u64), v47);
									v212 = v211;
									v213 = and_r(v208, v212);
									v214 = a0.wrapping_add(332u64);
									v215 = (((base_on(&v213, (v214 as u64)) as u64)) as *const u32).read_unaligned();
									v216 = a0.wrapping_add(328u64);
									v217 = (((base_on(&v213, (v216 as u64)) as u64)) as *const u32).read_unaligned();
									v220 = bsl_r(v213, add_r(v95, splat(v215.wrapping_sub(v217) as u32)), v95);
									v221 = orr_r(v207, v213);
									v222 = bic_r(v208, v221);
									v223 = any(&v222);
									if v223 {
										v226 = (((v194 as u64)) as *const u32).read_unaligned();
										if ((v226 == 0u32)) {
											v231 = bsl_r(v222, add_r(v220, splat(v71 as u32)), v220);
											v80 = v231;
											break 'b7;
										} else {
											if v223 {
												(v236, v237) = (v222, splat(0u32 as u32));
												'l47: loop {
													'b55: {
														v238 = any(&v236);
														if v238 {
															'b56: {
																v246 = (((v194 as u64)) as *const u32).read_unaligned();
																v247 = clt_r(v237, splat(v246 as u32));
																v249 = and_r(v247, clt_r(v237, splat(v68 as u32)));
																v250 = v249;
																v251 = and_r(v236, v250);
																v252 = any(&v251);
																if v252 {
																	v257 = ld_u8((0u64.wrapping_add((v56 as u64))) as *const u8, ix_on(v251, v237), 1);
																	v258 = v257;
																	v260 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																	v267 = bsl_r(v251, ceq_r(v258, and_r((lo::<2, 4>(shrv64(splat64(v260 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v237), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v249);
																	v270 = v267;
																	break 'b56;
																} else {
																	v270 = v249;
																	break 'b56;
																}
															}
															v271 = v270;
															v272 = and_r(v236, v271);
															v273 = any(&v272);
															if v273 {
																v276 = bsl_r(v272, add_r(v237, splat(1u32 as u32)), v237);
																(v236, v237) = (v272, v276);
																continue 'l47;
															} else {
																break 'b55;
															}
														} else {
															break 'b55;
														}
													}
													'b62: {
														v240 = (((v194 as u64)) as *const u32).read_unaligned();
														v242 = ceq_r(v237, splat(v240 as u32));
														v243 = and_r(v222, v242);
														v244 = any(&v243);
														if v244 {
															(v286, v287, v288) = (v243, splat(v62 as u32), splat(v64 as u32));
															'l61: loop {
																'b69: {
																	v289 = any(&v286);
																	if v289 {
																		v292 = clt_r(v287, v288);
																		v293 = and_r(v286, v292);
																		v294 = any(&v293);
																		if v294 {
																			v298 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v287, v288).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																			v299 = ibae4f2dfbf03480e(cx, fp.wrapping_add(9728), v293, splat64(a0 as u64), splat64(v47 as u64), v298, v237);
																			v301 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v299.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
																			v302 = and_r(v293, v301);
																			v303 = bic_r(v293, v301);
																			v305 = bsl_r(v302, add_r(v298, splat(1u32 as u32)), v287);
																			v306 = bsl_r(v303, v298, v288);
																			(v286, v287, v288) = (v293, v305, v306);
																			continue 'l61;
																		} else {
																			(v309, v310, v311) = (v243, v287, splat(v64 as u32));
																			break 'b69;
																		}
																	} else {
																		(v309, v310, v311) = (v243, v287, splat(v64 as u32));
																		break 'b69;
																	}
																}
																'l69: loop {
																	'b77: {
																		v312 = any(&v309);
																		if v312 {
																			v320 = clt_r(v310, v311);
																			v321 = and_r(v309, v320);
																			v322 = any(&v321);
																			if v322 {
																				v326 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v310, v311).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																				v327 = ibae4f2dfbf03480e(cx, fp.wrapping_add(9728), v321, splat64(a0 as u64), splat64(v47 as u64), v326, v237);
																				v329 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v327.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
																				v330 = and_r(v321, v329);
																				v331 = bic_r(v321, v329);
																				v333 = bsl_r(v330, add_r(v326, splat(1u32 as u32)), v310);
																				v334 = bsl_r(v331, v326, v311);
																				(v309, v310, v311) = (v321, v333, v334);
																				continue 'l69;
																			} else {
																				break 'b77;
																			}
																		} else {
																			break 'b77;
																		}
																	}
																	v316 = bsl_r(v243, add_r(v220, sub_r(v310, v287)), v220);
																	v317 = orr_r(v221, v243);
																	(v281, v282) = (v317, v316);
																	break 'b62;
																}
															}
														} else {
															(v281, v282) = (v221, v220);
															break 'b62;
														}
													}
													v283 = bic_r(v222, v281);
													v284 = any(&v283);
													if v284 {
														'b74: {
															v337 = (fp as u64).wrapping_add(9728);
															core::ptr::copy((v47 as u64) as *const u8, (v337 as u64) as *mut u8, 80);
															v339 = (fp as u64).wrapping_add(9792);
															v340 = ((((v339 as u64)) as *const u8).read_unaligned() != 0);
															if v340 {
																v348 = 0u32;
																break 'b74;
															} else {
																v344 = (((v337 as u64)) as *const u64).read_unaligned();
																v346 = (((v344.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																v348 = v346;
																break 'b74;
															}
														}
														(v350, v351, v352) = (v283, 0u32, splat(4294967295u32 as u32));
														'l78: loop {
															'b83: {
																v353 = any(&v350);
																if v353 {
																	'b84: {
																		v357 = (v351 < v348);
																		if v357 {
																			v361 = bsl_r(v350, ceq_r(v352, splat(4294967295u32 as u32)), splat(if v357 { u32::MAX } else { 0 }));
																			v364 = v361;
																			break 'b84;
																		} else {
																			v364 = splat(if v357 { u32::MAX } else { 0 });
																			break 'b84;
																		}
																	}
																	v365 = v364;
																	v366 = and_r(v350, v365);
																	v367 = any(&v366);
																	if v367 {
																		'b96: {
																			v369 = ia9a44d6e349543dd(cx, fp.wrapping_add(9728), v366, v47, v351);
																			v371 = (((v369.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
																			v372 = (v371 == 2u32);
																			if v372 {
																				v376 = (((v369.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
																				v377 = (((v194 as u64)) as *const u32).read_unaligned();
																				v379 = bsl_r(v366, splat(if ((v376 >= v377)) { u32::MAX } else { 0 }), splat(if v372 { u32::MAX } else { 0 }));
																				(v382, v383, v384) = (v366, 0u32, v379);
																				break 'b96;
																			} else {
																				(v382, v383, v384) = (v366, 0u32, splat(if v372 { u32::MAX } else { 0 }));
																				break 'b96;
																			}
																		}
																		'l96: loop {
																			'b104: {
																				v385 = any(&v382);
																				if v385 {
																					'b106: {
																						v394 = (((v194 as u64)) as *const u32).read_unaligned();
																						v395 = (v383 < v394);
																						if v395 {
																							v398 = bsl_r(v382, v384, splat(if v395 { u32::MAX } else { 0 }));
																							v401 = v398;
																							break 'b106;
																						} else {
																							v401 = splat(if v395 { u32::MAX } else { 0 });
																							break 'b106;
																						}
																					}
																					v402 = v401;
																					v403 = and_r(v382, v402);
																					v404 = any(&v403);
																					if v404 {
																						v406 = v369.wrapping_add(8u64);
																						v410 = (((v406.wrapping_add(((2u32.wrapping_mul(v383) as u64))) as u64)) as *const u16).read_unaligned();
																						v411 = (v410 as u32);
																						v413 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v420 = bsl_r(v403, splat(if ((v411 == ((((v413.wrapping_shr(((4u32.wrapping_mul(v383) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v384);
																						if v404 {
																							v423 = v383.wrapping_add(1u32);
																							(v382, v383, v384) = (v403, v423, v420);
																							continue 'l96;
																						} else {
																							v387 = v420;
																							break 'b104;
																						}
																					} else {
																						v387 = v384;
																						break 'b104;
																					}
																				} else {
																					v387 = v384;
																					break 'b104;
																				}
																			}
																			'b113: {
																				v389 = ceq_r(v387, R([vdupq_n_u32(0); 2]));
																				v390 = and_r(v366, v389);
																				v391 = bic_r(v366, v390);
																				v392 = any(&v391);
																				if v392 {
																					ifee8b6aabd5b8a45(cx, fp.wrapping_add(9728), v391, a0, v369);
																					v427 = (((v214 as u64)) as *const u32).read_unaligned();
																					v428 = (((v216 as u64)) as *const u32).read_unaligned();
																					v430 = bsl_r(v391, splat(v427.wrapping_sub(v428) as u32), v352);
																					v433 = v430;
																					break 'b113;
																				} else {
																					v433 = v352;
																					break 'b113;
																				}
																			}
																			if v367 {
																				v435 = v351.wrapping_add(1u32);
																				(v350, v351, v352) = (v366, v435, v433);
																				continue 'l78;
																			} else {
																				v355 = v433;
																				break 'b83;
																			}
																		}
																	} else {
																		v355 = v352;
																		break 'b83;
																	}
																} else {
																	v355 = v352;
																	break 'b83;
																}
															}
															if v284 {
																'b95: {
																	v438 = ceq_r(v355, splat(4294967295u32 as u32));
																	v439 = v438;
																	v440 = and_r(v283, v439);
																	v441 = (((base_on(&v440, (v194 as u64)) as u64)) as *const u32).read_unaligned();
																	v443 = and_r(v438, splat(if ((v441 == 1u32)) { u32::MAX } else { 0 }));
																	v445 = and_r(v443, splat(if ((v58 != 0u64)) { u32::MAX } else { 0 }));
																	v448 = and_r(v445, splat(if ((v60 != 2u32)) { u32::MAX } else { 0 }));
																	v449 = and_r(v283, v448);
																	v450 = any(&v449);
																	if v450 {
																		v454 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																		v458 = i11c2925552d746c7(cx, fp.wrapping_add(9728), v449, v58, ((((v454.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
																		v460 = (((v458 as u64)) as u64);
																		if ((v460 != 0u64)) {
																			v468 = fla((fp as u64).wrapping_add(8192), 8);
																			v469 = ia48e139383c72acc(cx, fp.wrapping_add(9728), v449, a0, 0u32);
																			v470 = (fp as u64).wrapping_add(8448);
																			i356b71f95bb2d41a(cx, fp.wrapping_add(9728), v449, v460, v469);
																			v472 = (fp as u64).wrapping_add(11264);
																			core::ptr::copy((v472 as u64) as *const u8, (v470 as u64) as *mut u8, 8);
																			cpy(at((fp as u64).wrapping_add(8192), iota(0), 8), [(v470 as u64); 8], &v449, 8);
																			v475 = fla((fp as u64).wrapping_add(8196), 8);
																			v476 = ld_u32(((fp as u64).wrapping_add(8196)) as *const u8, iota(0), 8);
																			v477 = ld_u32(((fp as u64).wrapping_add(8192)) as *const u8, iota(0), 8);
																			v479 = bsl_r(v449, sub_r(v476, v477), v355);
																			v464 = v479;
																			break 'b95;
																		} else {
																			v464 = v355;
																			break 'b95;
																		}
																	} else {
																		v464 = v355;
																		break 'b95;
																	}
																}
																'b101: {
																	core::ptr::copy((v47 as u64) as *const u8, (v337 as u64) as *mut u8, 80);
																	v466 = ((((v339 as u64)) as *const u8).read_unaligned() != 0);
																	if v466 {
																		v487 = 0u32;
																		break 'b101;
																	} else {
																		v483 = (((v337 as u64)) as *const u64).read_unaligned();
																		v485 = (((v483.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																		v487 = v485;
																		break 'b101;
																	}
																}
																(v489, v490, v491) = (v283, 0u32, v464);
																'l105: loop {
																	'b116: {
																		v492 = any(&v489);
																		if v492 {
																			'b121: {
																				v502 = (v490 < v487);
																				if v502 {
																					v506 = bsl_r(v489, ceq_r(v491, splat(4294967295u32 as u32)), splat(if v502 { u32::MAX } else { 0 }));
																					v509 = v506;
																					break 'b121;
																				} else {
																					v509 = splat(if v502 { u32::MAX } else { 0 });
																					break 'b121;
																				}
																			}
																			v510 = v509;
																			v511 = and_r(v489, v510);
																			v512 = any(&v511);
																			if v512 {
																				'b126: {
																					v514 = ia9a44d6e349543dd(cx, fp.wrapping_add(9728), v511, v47, v490);
																					v516 = (((v514.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
																					v517 = (v516 == 0u32);
																					if v517 {
																						v521 = (((v514.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
																						v522 = (((v194 as u64)) as *const u32).read_unaligned();
																						v524 = bsl_r(v511, splat(if ((v521 == v522)) { u32::MAX } else { 0 }), splat(if v517 { u32::MAX } else { 0 }));
																						(v527, v528, v529) = (v511, 0u32, v524);
																						break 'b126;
																					} else {
																						(v527, v528, v529) = (v511, 0u32, splat(if v517 { u32::MAX } else { 0 }));
																						break 'b126;
																					}
																				}
																				'l126: loop {
																					'b131: {
																						v530 = any(&v527);
																						if v530 {
																							'b132: {
																								v539 = (((v194 as u64)) as *const u32).read_unaligned();
																								v540 = (v528 < v539);
																								if v540 {
																									v543 = bsl_r(v527, v529, splat(if v540 { u32::MAX } else { 0 }));
																									v546 = v543;
																									break 'b132;
																								} else {
																									v546 = splat(if v540 { u32::MAX } else { 0 });
																									break 'b132;
																								}
																							}
																							v547 = v546;
																							v548 = and_r(v527, v547);
																							v549 = any(&v548);
																							if v549 {
																								v551 = v514.wrapping_add(8u64);
																								v555 = (((v551.wrapping_add(((2u32.wrapping_mul(v528) as u64))) as u64)) as *const u16).read_unaligned();
																								v556 = (v555 as u32);
																								v558 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																								v565 = bsl_r(v548, splat(if ((v556 == ((((v558.wrapping_shr(((4u32.wrapping_mul(v528) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v529);
																								if v549 {
																									v568 = v528.wrapping_add(1u32);
																									(v527, v528, v529) = (v548, v568, v565);
																									continue 'l126;
																								} else {
																									v532 = v565;
																									break 'b131;
																								}
																							} else {
																								v532 = v529;
																								break 'b131;
																							}
																						} else {
																							v532 = v529;
																							break 'b131;
																						}
																					}
																					'b139: {
																						v534 = ceq_r(v532, R([vdupq_n_u32(0); 2]));
																						v535 = and_r(v511, v534);
																						v536 = bic_r(v511, v535);
																						v537 = any(&v536);
																						if v537 {
																							'b144: {
																								if v537 {
																									v586 = (((v194 as u64)) as *const u32).read_unaligned();
																									if ((0u32 < v586)) {
																										(v575, v576) = (splat64(2611923443488327891u64 as u64), 0u32);
																										'l147: loop {
																											v577 = ia48e139383c72acc(cx, fp.wrapping_add(9728), v536, a0, v576);
																											v579 = i39677bf322b423d6(cx, fp.wrapping_add(9728), v536, splat64(v54 as u64), 0u32, v575, splat64(((v577 as u64)) as u64));
																											if v537 {
																												v592 = v576.wrapping_add(1u32);
																												if v537 {
																													v595 = (((v194 as u64)) as *const u32).read_unaligned();
																													if ((v592 < v595)) {
																														(v575, v576) = (v579, v592);
																														continue 'l147;
																													} else {
																														v581 = v579;
																														break 'b144;
																													}
																												} else {
																													v581 = v579;
																													break 'b144;
																												}
																											} else {
																												v581 = v579;
																												break 'b144;
																											}
																										}
																									} else {
																										v581 = splat64(2611923443488327891u64 as u64);
																										break 'b144;
																									}
																								} else {
																									v581 = splat64(2611923443488327891u64 as u64);
																									break 'b144;
																								}
																							}
																							v582 = i9e3177730ae5fc3d(cx, fp.wrapping_add(9728), v536, splat64(v54 as u64), 0u32, v490, v581);
																							v584 = bsl_r(v536, (lo::<2, 4>(v582)), v491);
																							v573 = v584;
																							break 'b139;
																						} else {
																							v573 = v491;
																							break 'b139;
																						}
																					}
																					if v512 {
																						v601 = v490.wrapping_add(1u32);
																						(v489, v490, v491) = (v511, v601, v573);
																						continue 'l105;
																					} else {
																						v494 = v573;
																						break 'b116;
																					}
																				}
																			} else {
																				v494 = v491;
																				break 'b116;
																			}
																		} else {
																			v494 = v491;
																			break 'b116;
																		}
																	}
																	v496 = ceq_r(v494, splat(4294967295u32 as u32));
																	v497 = bic_r(v283, v496);
																	v500 = bsl_r(v283, add_r(v282, bsl_r(v497, v494, splat(v71 as u32))), v282);
																	v80 = v500;
																	break 'b7;
																}
															} else {
																v80 = v282;
																break 'b7;
															}
														}
													} else {
														v80 = v282;
														break 'b7;
													}
												}
											} else {
												v80 = v220;
												break 'b7;
											}
										}
									} else {
										v80 = v220;
										break 'b7;
									}
								} else {
									v80 = v95;
									break 'b7;
								}
							} else {
								v80 = v95;
								break 'b7;
							}
						} else {
							v80 = v46;
							break 'b7;
						}
					}
				}
				v81 = any(&v11);
				if v81 {
					if ((v66 != 4294967295u32)) {
						(v45, v46) = (v66, v80);
						continue 'l3;
					} else {
						v76 = v80;
						break 'b4;
					}
				} else {
					v76 = v80;
					break 'b4;
				}
			}
		} else {
			v76 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v76;
}

/// `ukl_tg_min`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib34fede5257da79d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v23: u32;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v38: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v39: u32;
	let mut v61: R<2>;
	'b3: {
		v0 = k;
		v10 = and_r(a1, splat(7));
		v11 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
		v12 = a2.checked_div(8u32).unwrap_or(0);
		if ((v12 <= 1u32)) {
			v15 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v23 = v15;
			break 'b3;
		} else {
			'b6: {
				v17 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v19 = ceq_r(v10, splat(0u32 as u32));
				v20 = and_r(v0, v19);
				v21 = any(&v20);
				if v21 {
					{ let (v, ix, km): (R<2>, R<2>, R<2>) = (splat(v17 as u32), v11, v20); for r in 0..2 { scatter_u32((0u64.wrapping_add((a3 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v33, v34, v35) = (v0, v10, splat(4294967295u32 as u32));
			'l7: loop {
				'b12: {
					v36 = any(&v33);
					if v36 {
						v43 = clt_r(v34, splat(v12 as u32));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v50 = add64(splat64(a3 as u64), mul64(cat_w(v34, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v51 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v34.0[r], v44.0[r]); r += 1; } R(_o) };
							v53 = clt_r(v51, v35);
							v54 = and_r(v44, v53);
							v55 = bic_r(v44, v53);
							v56 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v34.0[r], v54.0[r]); r += 1; } R(_o) };
							v58 = bsl_r(v44, bsl_r(v55, v35, v56), v35);
							if v45 {
								v61 = add_r(v34, splat(8u32 as u32));
								(v33, v34, v35) = (v44, v61, v58);
								continue 'l7;
							} else {
								v38 = v58;
								break 'b12;
							}
						} else {
							v38 = v35;
							break 'b12;
						}
					} else {
						v38 = v35;
						break 'b12;
					}
				}
				v39 = { let v = words2(v38); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v23 = v39;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `wave_retract_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib38ebbcef1b19873(cx: Cx) {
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
	ib56fbdbb4de21f5a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_pass_header`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib439c4dd5b754cc5(cx: Cx) {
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
	i94901dd9582692c1(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `layer_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib456cca0e4dcbdbf(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	'b3: {
		v16 = k;
		v19 = R([vdupq_n_u32(0); 2]);
		v38 = ie57194e366189d18(cx, fp.wrapping_add(11264), v16, a0, a1);
		v39 = ia238f23fa9a9e89a(cx, fp.wrapping_add(11264), v16, a0);
		v41 = lda_u32(add64(v38, splat64(328u64 as u64)), v16);
		v43 = ceq_r(v41, splat(810440018u32 as u32));
		v44 = and_r(v16, v43);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(v38, splat64(64u64 as u64)), v44);
			v49 = ceq_r(v48, splat(809911634u32 as u32));
			v50 = v49;
			v51 = and_r(v44, v50);
			v53 = lda_u32(add64(v38, splat64(68u64 as u64)), v51);
			v56 = and_r(v49, cgt_r(v53, splat(0u32 as u32)));
			v57 = and_r(v44, v56);
			v58 = bic_r(v44, v56);
			v60 = lda_u32(add64(v38, splat64(72u64 as u64)), v57);
			v61 = bsl_r(v58, splat(4294967295u32 as u32), v60);
			v62 = if7c6c52faad1b7f6(cx, fp.wrapping_add(11264), v44, a0, v61);
			v64 = lda_u32(add64(v38, splat64(336u64 as u64)), v44);
			v66 = lda_u32(add64(v38, splat64(332u64 as u64)), v44);
			v68 = clt_r(v64, v66);
			v69 = bic_r(v44, v68);
			v71 = add_r(v62, bsl_r(v69, v66, v64));
			v72 = add64(v38, splat64(344u64 as u64));
			v73 = lda_u32(v72, v44);
			v75 = lda_u32(add64(v38, splat64(348u64 as u64)), v44);
			v76 = add64(v72, splat64(48u64 as u64));
			v77 = fla((fp as u64).wrapping_add(8704), 80);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v76, |j| (((fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v62, |j| (((fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v71, |j| (((fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v61, |j| (((fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v73, |j| (((fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v75, |j| (((fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u8(v44, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, splat64(v39 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			v106 = v44;
			break 'b3;
		} else {
			v106 = v19;
			break 'b3;
		}
	}
	v107 = bic_r(v16, v106);
	v108 = any(&v107);
	if v108 {
		v111 = lda_u64(add64(v38, splat64(336u64 as u64)), v107);
		v113 = add64(v38, v111);
		v115 = lda_u64(add64(v38, splat64(344u64 as u64)), v107);
		v117 = add64(v38, v115);
		v119 = lda_u64(add64(v38, splat64(352u64 as u64)), v107);
		v121 = add64(v38, v119);
		v123 = lda_u32(add64(v113, splat64(8u64 as u64)), v107);
		v125 = lda_u32(add64(v38, splat64(444u64 as u64)), v107);
		v126 = cne_r(v125, splat(0u32 as u32));
		v127 = v126;
		v128 = and_r(v107, v127);
		v129 = add64(v38, splat64(392u64 as u64));
		v130 = lda_u64(v129, v128);
		v133 = and_r(v126, ne64(v130, splat64(0u64 as u64)));
		v134 = and_r(v107, v133);
		v135 = bic_r(v107, v133);
		v136 = lda_u64(v129, v134);
		v139 = bsl_w(v135, splat64(0u64 as u64), add64(v38, v136));
		v140 = i579fa1f5bf61f675(cx, fp.wrapping_add(11264), v107, v38);
		v142 = lda_u32(add64(v113, splat64(4u64 as u64)), v107);
		v145 = cne_r(and_r(v142, splat(64u32 as u32)), splat(0u32 as u32));
		v146 = and_r(v107, v145);
		v147 = bic_r(v107, v145);
		v149 = lda_u32(add64(v113, splat64(208u64 as u64)), v146);
		v150 = bsl_r(v147, splat(4294967295u32 as u32), v149);
		v151 = add64(v38, splat64(432u64 as u64));
		v152 = lda_u32(v151, v107);
		v154 = lda_u32(add64(v38, splat64(436u64 as u64)), v107);
		v155 = add64(v151, splat64(48u64 as u64));
		v156 = fla((fp as u64).wrapping_add(8704), 80);
		stj_u64(v107, v113, |j| (((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v117, |j| (((fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v121, |j| (((fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v155, |j| (((fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v139, |j| (((fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v125, |j| (((fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v123, |j| (((fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v140, |j| (((fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v150, |j| (((fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v152, |j| (((fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v154, |j| (((fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, splat64(v39 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	} else {
		return ;
	}
}

/// `part_at`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib469cdd2e411cbe4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	v0 = k;
	v13 = (((a0 as u64)) as *const u64).read_unaligned();
	v15 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v19 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v22 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v19), 1);
	v25 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32))));
	v28 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v25), 1);
	v30 = add_r(splat(v17 as u32), mul_r(splat(4u32 as u32), v22));
	v33 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v30), 1);
	v35 = add_r(splat(v17 as u32), mul_r(splat(4u32 as u32), v28));
	v38 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v35), 1);
	v39 = sub_r(v38, v33);
	v41 = sub_r(sub_r(v28, v22), v39);
	v42 = sub_r(v22, v33);
	v43 = fla((fp as u64).wrapping_add(3072), 4);
	{ let v = v22; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v28; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v33; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v39; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v41; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v42; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	return ;
}

/// `ch_single`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib46a758d430e6551(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v16: bool;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v44: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v141: u64;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v138: R<2>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v16 = false;
		v17 = (l64(a0)[first(&v3) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = (l64(a1)[first(&v3) & 7] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v3, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v28 = i3859aaa098c3ae01(cx, fp.wrapping_add(10752), v3, a0, a2, a3, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v34, v35, v36, v37, v38, v39, v40, v41, v42, v43) = (v3, v28, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), v8, splat(if v16 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v44 = any(&v34);
					if v44 {
						v53 = cne_r(v35, splat(4294967295u32 as u32));
						v54 = and_r(v34, v53);
						v55 = any(&v54);
						if v55 {
							'b14: {
								v58 = add64(a0, splat64(180u64 as u64));
								v59 = lda_u32(v58, v54);
								v60 = i577f513c44605e6f(cx, fp.wrapping_add(18432), v54, a0, v59, v35, splat(2u32 as u32));
								v61 = bsl_w(v54, v60, v36);
								v62 = lda_u32(v58, v54);
								v63 = i577f513c44605e6f(cx, fp.wrapping_add(18432), v54, a0, v62, v35, splat(3u32 as u32));
								v64 = bsl_w(v54, v63, v37);
								v65 = bsl_r(v54, splat(if false { u32::MAX } else { 0 }), v38);
								v66 = lda_u32(v58, v54);
								v67 = i577f513c44605e6f(cx, fp.wrapping_add(10752), v54, a0, v66, v35, splat(4u32 as u32));
								v68 = lda_u32(v58, v54);
								v69 = i577f513c44605e6f(cx, fp.wrapping_add(10752), v54, a0, v68, v35, splat(5u32 as u32));
								v70 = i133bc1caa99b5e63(cx, fp.wrapping_add(10752), v54, a1, v67, v69);
								v71 = v70;
								v72 = and_r(v54, v71);
								v73 = bic_r(v54, v72);
								v74 = bic_r(v73, v39);
								v75 = any(&v74);
								if v75 {
									v78 = lda_u32(v58, v74);
									v79 = i577f513c44605e6f(cx, fp.wrapping_add(10752), v74, a0, v78, v35, splat(5u32 as u32));
									v80 = i97e3556d90d3e9b8(cx, fp.wrapping_add(10752), v74, a0, a2, a3, v61, v64);
									v81 = i6608ffbe68efb8e6(cx, fp.wrapping_add(10752), v74, a1, v79, v80);
									v83 = ceq_r(v81, splat(4294967295u32 as u32));
									v84 = and_r(v74, v83);
									v85 = bsl_r(v84, splat(if false { u32::MAX } else { 0 }), v40);
									v86 = orr_r(v39, v84);
									v87 = bic_r(v74, v72);
									v88 = bic_r(v87, v86);
									v89 = any(&v88);
									if v89 {
										v100 = id77645fd4b57c9eb(cx, fp.wrapping_add(10752), v88, a0, a2, a3, v61, v64, splat64((0i64 as i64) as u64));
										v102 = ceq_r(v100, splat(4294967295u32 as u32));
										v103 = and_r(v88, v102);
										v104 = bsl_r(v103, splat(if false { u32::MAX } else { 0 }), v85);
										v105 = orr_r(v86, v103);
										v106 = bic_r(v88, v72);
										v107 = bic_r(v106, v105);
										v108 = any(&v107);
										if v108 {
											v111 = cat_w(v100, R([vdupq_n_u32(0); 2]));
											v112 = fla((fp as u64).wrapping_add(9728), 4);
											v141 = (fp as u64).wrapping_add(9728);
											v113 = i642e67398c4b4d6c(cx, fp.wrapping_add(10752), v107, a0, a2, v111, v141);
											v115 = cne_r(v113, splat(1u32 as u32));
											v116 = and_r(v107, v115);
											v117 = bsl_r(v116, splat(if false { u32::MAX } else { 0 }), v104);
											v118 = orr_r(v105, v116);
											v119 = bic_r(v107, v72);
											v120 = bic_r(v119, v118);
											v121 = v41;
											v122 = and_r(v120, v121);
											v123 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v126 = and_r(v41, ne64(v42, v123));
											v127 = and_r(v120, v126);
											v128 = bsl_r(v127, splat(if false { u32::MAX } else { 0 }), v117);
											v129 = orr_r(v118, v127);
											v130 = bic_r(v120, v72);
											v131 = bic_r(v130, v129);
											v132 = bsl_r(v131, splat(if true { u32::MAX } else { 0 }), v43);
											v133 = bsl_r(v131, splat(if true { u32::MAX } else { 0 }), v41);
											v134 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v135 = bsl_w(v131, v134, v42);
											(v92, v93, v94, v95, v96) = (v129, v128, v133, v135, v132);
											break 'b14;
										} else {
											(v92, v93, v94, v95, v96) = (v105, v104, v41, v42, v43);
											break 'b14;
										}
									} else {
										(v92, v93, v94, v95, v96) = (v86, v85, v41, v42, v43);
										break 'b14;
									}
								} else {
									(v92, v93, v94, v95, v96) = (v39, v40, v41, v42, v43);
									break 'b14;
								}
							}
							v97 = bic_r(v54, v92);
							v98 = any(&v97);
							if v98 {
								v138 = i3859aaa098c3ae01(cx, fp.wrapping_add(10752), v97, a0, a2, a3, v65, v61, v64);
								(v34, v35, v36, v37, v38, v39, v40, v41, v42, v43) = (v97, v138, v61, v64, v65, v92, v93, v94, v95, v96);
								continue 'l3;
							} else {
								(v46, v47, v48) = (v92, v96, v93);
								break 'b9;
							}
						} else {
							(v46, v47, v48) = (v39, v43, v40);
							break 'b9;
						}
					} else {
						(v46, v47, v48) = (v39, v43, v40);
						break 'b9;
					}
				}
				v49 = bic_r(v3, v46);
				v50 = bsl_r(v49, v47, v48);
				v32 = v50;
				break 'b4;
			}
		} else {
			v30 = i6f7626555fe9d636(cx, fp.wrapping_add(0), v3, v17, v21, a2, a3);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `consolidate_enckeys_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib4898c9eeaf7b345(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
				v68 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i5ac9d748b0bf199c(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `consolidate_seal_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib4c64a4cfdebffa0(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
				v60 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v52, v58);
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

/// `intern_made_hash_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib502ed0d48885eaa(cx: Cx) {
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
	id43382136b2a08a2(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `replace_rows_replace_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib528613fac0ea089(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v120: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v117: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(14336);
	i10479d4debb85a5b(cx, fp.wrapping_add(22528), v6);
	v54 = (fp as u64).wrapping_add(39424);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ia215259217eebe44(cx, fp.wrapping_add(22528), v6, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i6506bd37c82c5674(cx, fp.wrapping_add(22528), v6, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words2(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = (fp as u64).wrapping_add(20992);
			core::ptr::copy((v68 as u64) as *const u8, (v120 as u64) as *mut u8, 32);
			v123 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = if4d177b29973b08b(cx, fp.wrapping_add(22528), v6, v51, v123);
			v125 = (fp as u64).wrapping_add(21000);
			v126 = (((v125 as u64)) as *const u64).read_unaligned();
			v128 = v124.wrapping_add(((v126 as u64)));
			v130 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = if4d177b29973b08b(cx, fp.wrapping_add(22528), v6, v51, v130);
			ia115c15ca5771d43(cx, fp.wrapping_add(22528), v6, v51, v120, v128, v131, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `probe_open_below`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib53d5d7f8fc9c231(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64) -> R<2> {
	let mut v9: R<2>;
	let mut v36: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v58: R<2>;
	let mut v62: bool;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<4>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v123: bool;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v218: u32;
	let mut v216: u32;
	let mut v150: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v220: R<2>;
	let mut v221: u32;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v177: bool;
	let mut v224: u64;
	let mut v226: u32;
	let mut v227: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v240: u32;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v250: u64;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v262: u32;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v266: R<2>;
	let mut v282: u64;
	let mut v286: u16;
	let mut v287: u32;
	let mut v289: R<4>;
	let mut v291: u64;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v301: u32;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v321: bool;
	let mut v396: u32;
	let mut v323: i64;
	let mut v327: u32;
	let mut v328: R<4>;
	let mut v329: u32;
	let mut v332: i64;
	let mut v335: i32;
	let mut v343: R<4>;
	let mut v347: u32;
	let mut v352: R<2>;
	let mut v353: R<4>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v372: R<2>;
	let mut v374: R<4>;
	let mut v376: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<4>;
	let mut v385: R<4>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	'b4: {
		v9 = k;
		v36 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v40 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v42 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v44 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v45 = (((a1 as u64)) as *const u64).read_unaligned();
		v46 = add64(a0, splat64(352u64 as u64));
		v47 = lda_u32(v46, v9);
		v49 = ceq_r(v47, splat(4294967295u32 as u32));
		v50 = and_r(v9, v49);
		v51 = bic_r(v9, v50);
		v52 = any(&v51);
		if v52 {
			v55 = lda_u32(add64(a0, splat64(304u64 as u64)), v51);
			(v60, v61) = (v51, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v62 = any(&v60);
					if v62 {
						'b10: {
							v80 = clt_r(v61, v55);
							v82 = and_r(v80, clt_r(v61, splat(v36 as u32)));
							v83 = v82;
							v84 = and_r(v60, v83);
							v85 = any(&v84);
							if v85 {
								v90 = ld_u8((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v84, v61), 1);
								v91 = v90;
								v93 = lda_u64(add64(a0, splat64(280u64 as u64)), v84);
								v100 = bsl_r(v84, ceq_r(v91, and_r((lo::<2, 4>(shrv64(v93, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v61), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v82);
								v103 = v100;
								break 'b10;
							} else {
								v103 = v82;
								break 'b10;
							}
						}
						v104 = v103;
						v105 = and_r(v60, v104);
						v106 = any(&v105);
						if v106 {
							v109 = bsl_r(v105, add_r(v61, splat(1u32 as u32)), v61);
							v110 = bic_r(v105, v50);
							(v60, v61) = (v110, v109);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b16: {
					v64 = ceq_r(v61, v55);
					v66 = and_r(v64, clt_r(v55, splat(v36 as u32)));
					v67 = v66;
					v68 = and_r(v51, v67);
					v71 = ldg_u8_o(base_on(&v68, 0u64.wrapping_add((v38 as u64))), ix_on(v68, v55), 1);
					v72 = v71;
					v73 = lda_u32(v46, v68);
					v76 = and_r(v66, ceq_r(v72, v73));
					v77 = and_r(v51, v76);
					v78 = any(&v77);
					if v78 {
						(v120, v121, v122) = (v77, splat(v40 as u32), splat(v42 as u32));
						'l15: loop {
							'b23: {
								v123 = any(&v120);
								if v123 {
									v129 = clt_r(v121, v122);
									v130 = and_r(v120, v129);
									v131 = any(&v130);
									if v131 {
										v135 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v121, v122).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
										v136 = ibae4f2dfbf03480e(cx, fp.wrapping_add(5632), v130, a0, splat64(a1 as u64), v135, v55);
										v138 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v136.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
										v139 = and_r(v130, v138);
										v140 = bic_r(v130, v138);
										v142 = bsl_r(v139, add_r(v135, splat(1u32 as u32)), v121);
										v143 = bsl_r(v140, v135, v122);
										v144 = bic_r(v130, v50);
										(v120, v121, v122) = (v144, v142, v143);
										continue 'l15;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							}
							v125 = bic_r(v77, v50);
							v126 = bsl_r(v125, splat(v42 as u32), v122);
							(v147, v148, v149) = (v125, v121, v126);
							'l26: loop {
								'b34: {
									v150 = any(&v147);
									if v150 {
										v156 = clt_r(v148, v149);
										v157 = and_r(v147, v156);
										v158 = any(&v157);
										if v158 {
											v162 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v148, v149).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
											v163 = ibae4f2dfbf03480e(cx, fp.wrapping_add(5632), v157, a0, splat64(a1 as u64), v162, v55);
											v165 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v163.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
											v166 = and_r(v157, v165);
											v167 = bic_r(v157, v165);
											v169 = bsl_r(v166, add_r(v162, splat(1u32 as u32)), v148);
											v170 = bsl_r(v167, v162, v149);
											v171 = bic_r(v157, v50);
											(v147, v148, v149) = (v171, v169, v170);
											continue 'l26;
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								}
								v152 = bsl_r(v125, v121, v148);
								v153 = bsl_r(v125, v148, v149);
								(v174, v175, v176) = (v125, v152, v153);
								'l38: loop {
									'b46: {
										v177 = any(&v174);
										if v177 {
											v191 = clt_r(v175, v176);
											v192 = and_r(v174, v191);
											v193 = any(&v192);
											if v193 {
												v197 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v175, v176).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
												v198 = lda_u32(v46, v192);
												v199 = i072517ba66dc101c(cx, fp.wrapping_add(5632), v192, a1, v197, v198);
												v201 = lda_u64(add64(a0, splat64(360u64 as u64)), v192);
												v203 = lt64s(v199, v201);
												v204 = and_r(v192, v203);
												v205 = bic_r(v192, v203);
												v207 = bsl_r(v204, add_r(v197, splat(1u32 as u32)), v175);
												v208 = bsl_r(v205, v197, v176);
												v209 = bic_r(v192, v50);
												(v174, v175, v176) = (v209, v207, v208);
												continue 'l38;
											} else {
												break 'b46;
											}
										} else {
											break 'b46;
										}
									}
									sta_u32(add64(a0, splat64(320u64 as u64)), v125, splat(0u32 as u32));
									sta_u32(add64(a0, splat64(336u64 as u64)), v125, v55);
									sta_u32(add64(a0, splat64(328u64 as u64)), v125, v121);
									sta_u32(add64(a0, splat64(332u64 as u64)), v125, v175);
									v187 = bsl_r(v125, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
									v188 = orr_r(v50, v125);
									(v115, v116) = (v188, v187);
									break 'b16;
								}
							}
						}
					} else {
						(v115, v116) = (v50, splat(if false { u32::MAX } else { 0 }));
						break 'b16;
					}
				}
				v117 = bic_r(v51, v115);
				v118 = any(&v117);
				if v118 {
					'b27: {
						if v44 {
							v218 = 0u32;
							break 'b27;
						} else {
							v216 = (((v45.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							v218 = v216;
							break 'b27;
						}
					}
					'b37: {
						if v118 {
							if ((0u32 < v218)) {
								(v220, v221, v222, v223) = (v117, 0u32, v115, v116);
								'l39: loop {
									'b47: {
										v224 = ia9a44d6e349543dd(cx, fp.wrapping_add(5632), v220, a1, v221);
										v226 = (((base_on(&v220, (v224.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
										v227 = (v226 == 2u32);
										if v227 {
											v240 = (((base_on(&v220, (v224.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
											v242 = bsl_r(v220, cgt_r(splat(v240 as u32), v55), splat(if v227 { u32::MAX } else { 0 }));
											v245 = v242;
											break 'b47;
										} else {
											v245 = splat(if v227 { u32::MAX } else { 0 });
											break 'b47;
										}
									}
									'b50: {
										v246 = v245;
										v247 = and_r(v220, v246);
										v248 = any(&v247);
										if v248 {
											v250 = v224.wrapping_add(8u64);
											v251 = mul_r(splat(2u32 as u32), v55);
											v254 = ld_u16((0u64.wrapping_add((v250 as u64))) as *const u8, ix_on(v247, v251), 1);
											v255 = v254;
											v256 = lda_u32(v46, v247);
											v258 = bsl_r(v247, ceq_r(v255, v256), v245);
											(v261, v262, v263) = (v220, 0u32, v258);
											break 'b50;
										} else {
											(v261, v262, v263) = (v220, 0u32, v245);
											break 'b50;
										}
									}
									'l50: loop {
										'b55: {
											v264 = any(&v261);
											if v264 {
												v277 = and_r(clt_r(splat(v262 as u32), v55), v263);
												v278 = and_r(v261, v277);
												v279 = any(&v278);
												if v279 {
													v282 = v224.wrapping_add(8u64);
													v286 = (((v282.wrapping_add(((2u32.wrapping_mul(v262) as u64))) as u64)) as *const u16).read_unaligned();
													v287 = (v286 as u32);
													v289 = lda_u64(add64(a0, splat64(280u64 as u64)), v278);
													v291 = (4u32.wrapping_mul(v262) as u64);
													v296 = bsl_r(v278, ceq_r(splat(v287 as u32), and_r((lo::<2, 4>(shr64(v289, (v291 as u32) % 64))), splat(15u32 as u32))), v263);
													v297 = bic_r(v278, v222);
													v298 = any(&v297);
													if v298 {
														v301 = v262.wrapping_add(1u32);
														(v261, v262, v263) = (v297, v301, v296);
														continue 'l50;
													} else {
														v266 = v296;
														break 'b55;
													}
												} else {
													v266 = v263;
													break 'b55;
												}
											} else {
												v266 = v263;
												break 'b55;
											}
										}
										'b62: {
											v267 = bic_r(v220, v222);
											v269 = ceq_r(v266, R([vdupq_n_u32(0); 2]));
											v270 = and_r(v267, v269);
											v271 = bic_r(v267, v270);
											v272 = bic_r(v271, v222);
											v273 = any(&v272);
											if v273 {
												'b63: {
													sta_u32(add64(a0, splat64(320u64 as u64)), v272, splat(4u32 as u32));
													v307 = cne_r(v55, splat(0u32 as u32));
													v308 = and_r(v272, v307);
													v309 = bic_r(v272, v307);
													v310 = any(&v308);
													if v310 {
														if6bcd88350dd6b61(cx, fp.wrapping_add(5632), v308, a0, splat64(v224 as u64));
														break 'b63;
													} else {
														break 'b63;
													}
												}
												'b70: {
													v321 = any(&v309);
													if v321 {
														v323 = (v224 as i64);
														v327 = (v323.wrapping_sub(((v45 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
														v328 = add64(a0, splat64(340u64 as u64));
														v329 = v327.wrapping_add(40u32);
														v332 = (((v329 & ((!3u32)))) as i64);
														v335 = (((v45.wrapping_add(((v329 as u64))) as u64)) as *const i32).read_unaligned();
														sta_u32(v328, v309, splat(((v332.wrapping_add((((v335 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u32));
														sta_u32(add64(a0, splat64(328u64 as u64)), v309, splat(0u32 as u32));
														v343 = add64(a0, splat64(332u64 as u64));
														v347 = (((v45.wrapping_add(((v329.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
														sta_u32(v343, v309, splat(v347 as u32));
														break 'b70;
													} else {
														break 'b70;
													}
												}
												v352 = lda_u32(add64(a0, splat64(328u64 as u64)), v272);
												v353 = add64(a0, splat64(332u64 as u64));
												v354 = lda_u32(v353, v272);
												(v356, v357, v358) = (v272, v352, v354);
												'l73: loop {
													'b78: {
														v359 = any(&v356);
														if v359 {
															v366 = clt_r(v357, v358);
															v367 = and_r(v356, v366);
															v368 = any(&v367);
															if v368 {
																v372 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v357, v358).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																v374 = lda_u64(add64(a0, splat64(184u64 as u64)), v367);
																v376 = lda_u32(add64(a0, splat64(340u64 as u64)), v367);
																v381 = lda_u32(add64(v374, cat_w(add_r(v376, mul_r(splat(4u32 as u32), v372)), R([vdupq_n_u32(0); 2]))), v367);
																v382 = lda_u32(v46, v367);
																v383 = i072517ba66dc101c(cx, fp.wrapping_add(5632), v367, a1, v381, v382);
																v385 = lda_u64(add64(a0, splat64(360u64 as u64)), v367);
																v387 = lt64s(v383, v385);
																v388 = and_r(v367, v387);
																v389 = bic_r(v367, v387);
																v391 = bsl_r(v388, add_r(v372, splat(1u32 as u32)), v357);
																v392 = bsl_r(v389, v372, v358);
																v393 = bic_r(v367, v222);
																(v356, v357, v358) = (v393, v391, v392);
																continue 'l73;
															} else {
																break 'b78;
															}
														} else {
															break 'b78;
														}
													}
													sta_u32(v353, v272, v357);
													v362 = bsl_r(v272, splat(if true { u32::MAX } else { 0 }), v223);
													v363 = orr_r(v222, v272);
													(v313, v314) = (v363, v362);
													break 'b62;
												}
											} else {
												(v313, v314) = (v222, v223);
												break 'b62;
											}
										}
										v315 = bic_r(v220, v313);
										v316 = any(&v315);
										if v316 {
											v396 = v221.wrapping_add(1u32);
											if v316 {
												if ((v396 < v218)) {
													(v220, v221, v222, v223) = (v315, v396, v313, v314);
													continue 'l39;
												} else {
													(v229, v230) = (v313, v314);
													break 'b37;
												}
											} else {
												(v229, v230) = (v313, v314);
												break 'b37;
											}
										} else {
											(v229, v230) = (v313, v314);
											break 'b37;
										}
									}
								}
							} else {
								(v229, v230) = (v115, v116);
								break 'b37;
							}
						} else {
							(v229, v230) = (v115, v116);
							break 'b37;
						}
					}
					v231 = bic_r(v117, v229);
					v232 = bsl_r(v231, splat(if false { u32::MAX } else { 0 }), v230);
					v58 = v232;
					break 'b4;
				} else {
					v58 = v116;
					break 'b4;
				}
			}
		} else {
			v58 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v58;
}

