//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `probe_bound`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iad052d7217f274f7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> R<2> {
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
	let mut v211: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v215: u32;
	let mut v217: u32;
	let mut v220: R<2>;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v223: u32;
	let mut v160: u64;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: bool;
	let mut v167: R<2>;
	let mut v228: R<2>;
	let mut v173: u32;
	let mut v174: R<4>;
	let mut v176: i64;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v191: R<2>;
	let mut v235: bool;
	let mut v243: u32;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v257: u64;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v237: u32;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v273: R<2>;
	let mut v286: bool;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v334: u64;
	let mut v336: u64;
	let mut v337: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v309: bool;
	let mut v345: u32;
	let mut v341: u64;
	let mut v343: u32;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v347: R<2>;
	let mut v348: u32;
	let mut v349: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v350: bool;
	let mut v354: bool;
	let mut v352: R<2>;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: u32;
	let mut v442: R<2>;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v366: u64;
	let mut v368: u32;
	let mut v369: bool;
	let mut v453: u64;
	let mut v457: u64;
	let mut v459: u64;
	let mut v463: R<2>;
	let mut v373: u32;
	let mut v374: u32;
	let mut v376: R<2>;
	let mut v379: R<2>;
	let mut v380: u32;
	let mut v381: R<2>;
	let mut v467: R<4>;
	let mut v468: i64;
	let mut v469: u64;
	let mut v471: u64;
	let mut v474: R<4>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v478: R<2>;
	let mut v465: bool;
	let mut v382: bool;
	let mut v486: u32;
	let mut v482: u64;
	let mut v484: u32;
	let mut v391: u32;
	let mut v392: bool;
	let mut v384: R<2>;
	let mut v488: R<2>;
	let mut v489: u32;
	let mut v490: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v491: bool;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v425: u32;
	let mut v427: u32;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v501: bool;
	let mut v493: R<2>;
	let mut v403: u64;
	let mut v407: u16;
	let mut v408: u32;
	let mut v410: u64;
	let mut v417: R<2>;
	let mut v505: R<2>;
	let mut v508: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v499: R<2>;
	let mut v420: u32;
	let mut v434: u32;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v513: u64;
	let mut v515: u32;
	let mut v516: bool;
	let mut v520: u32;
	let mut v521: u32;
	let mut v523: R<2>;
	let mut v526: R<2>;
	let mut v527: u32;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v538: u32;
	let mut v539: bool;
	let mut v531: R<2>;
	let mut v542: R<2>;
	let mut v545: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: bool;
	let mut v572: R<2>;
	let mut v550: u64;
	let mut v554: u16;
	let mut v555: u32;
	let mut v557: u64;
	let mut v564: R<2>;
	let mut v585: u32;
	let mut v580: R<4>;
	let mut v567: u32;
	let mut v574: R<4>;
	let mut v575: u32;
	let mut v581: R<4>;
	let mut v583: R<2>;
	let mut v600: u32;
	let mut v576: i64;
	let mut v578: R<4>;
	let mut v591: u32;
	let mut v594: u32;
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
					ib0b879522bbc598d(cx, fp.wrapping_add(9728), v11, a0, v45);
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
															v153 = i63651821bd387672(cx, fp.wrapping_add(9728), v146, a0, v47, v151, splat(v152 as u32));
															v154 = ceq_r(v153, splat((0i64 as i32) as u32));
															v155 = v154;
															v156 = and_r(v146, v155);
															v157 = any(&v156);
															if v157 {
																'b49: {
																	v160 = (fp as u64).wrapping_add(9984);
																	core::ptr::copy((v47 as u64) as *const u8, (v160 as u64) as *mut u8, 80);
																	v162 = a0.wrapping_add(352u64);
																	v163 = (((v162 as u64)) as *const u32).read_unaligned();
																	v164 = (v163 != 4294967295u32);
																	if v164 {
																		v173 = (((v162 as u64)) as *const u32).read_unaligned();
																		v174 = iea40e9d9b7b17207(cx, fp.wrapping_add(13312), v156, v160, v151, splat(v173 as u32));
																		v176 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																		v178 = bsl_r(v156, ge64s(v174, splat64(v176 as u64)), splat(if v164 { u32::MAX } else { 0 }));
																		v181 = v178;
																		break 'b49;
																	} else {
																		v181 = splat(if v164 { u32::MAX } else { 0 });
																		break 'b49;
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
										v199 = i60163712b18a8e39(cx, fp.wrapping_add(9728), v93, a0, v45);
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
									v211 = id65a8c3dc506453f(cx, fp.wrapping_add(9728), v208, a0, v47);
									if v211 {
										v215 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
										v217 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
										v220 = bsl_r(v208, add_r(v95, splat(v215.wrapping_sub(v217) as u32)), v95);
										v80 = v220;
										break 'b7;
									} else {
										if v209 {
											v223 = (((v194 as u64)) as *const u32).read_unaligned();
											if ((v223 == 0u32)) {
												v228 = bsl_r(v208, add_r(v95, splat(v71 as u32)), v95);
												v80 = v228;
												break 'b7;
											} else {
												if v209 {
													(v233, v234) = (v208, splat(0u32 as u32));
													'l52: loop {
														'b57: {
															v235 = any(&v233);
															if v235 {
																'b58: {
																	v243 = (((v194 as u64)) as *const u32).read_unaligned();
																	v244 = clt_r(v234, splat(v243 as u32));
																	v246 = and_r(v244, clt_r(v234, splat(v68 as u32)));
																	v247 = v246;
																	v248 = and_r(v233, v247);
																	v249 = any(&v248);
																	if v249 {
																		v254 = ld_u8((0u64.wrapping_add((v56 as u64))) as *const u8, ix_on(v248, v234), 1);
																		v255 = v254;
																		v257 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																		v264 = bsl_r(v248, ceq_r(v255, and_r((lo::<2, 4>(shrv64(splat64(v257 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v234), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v246);
																		v267 = v264;
																		break 'b58;
																	} else {
																		v267 = v246;
																		break 'b58;
																	}
																}
																v268 = v267;
																v269 = and_r(v233, v268);
																v270 = any(&v269);
																if v270 {
																	v273 = bsl_r(v269, add_r(v234, splat(1u32 as u32)), v234);
																	(v233, v234) = (v269, v273);
																	continue 'l52;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														}
														'b64: {
															v237 = (((v194 as u64)) as *const u32).read_unaligned();
															v239 = ceq_r(v234, splat(v237 as u32));
															v240 = and_r(v208, v239);
															v241 = any(&v240);
															if v241 {
																(v283, v284, v285) = (v240, splat(v62 as u32), splat(v64 as u32));
																'l63: loop {
																	'b71: {
																		v286 = any(&v283);
																		if v286 {
																			v289 = clt_r(v284, v285);
																			v290 = and_r(v283, v289);
																			v291 = any(&v290);
																			if v291 {
																				v295 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v284, v285).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																				v296 = i6f6b471bd18754ad(cx, fp.wrapping_add(9728), v290, splat64(a0 as u64), splat64(v47 as u64), v295, v234);
																				v298 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v296.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
																				v299 = and_r(v290, v298);
																				v300 = bic_r(v290, v298);
																				v302 = bsl_r(v299, add_r(v295, splat(1u32 as u32)), v284);
																				v303 = bsl_r(v300, v295, v285);
																				(v283, v284, v285) = (v290, v302, v303);
																				continue 'l63;
																			} else {
																				(v306, v307, v308) = (v240, v284, splat(v64 as u32));
																				break 'b71;
																			}
																		} else {
																			(v306, v307, v308) = (v240, v284, splat(v64 as u32));
																			break 'b71;
																		}
																	}
																	'l71: loop {
																		'b79: {
																			v309 = any(&v306);
																			if v309 {
																				v317 = clt_r(v307, v308);
																				v318 = and_r(v306, v317);
																				v319 = any(&v318);
																				if v319 {
																					v323 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v307, v308).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																					v324 = i6f6b471bd18754ad(cx, fp.wrapping_add(9728), v318, splat64(a0 as u64), splat64(v47 as u64), v323, v234);
																					v326 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v324.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
																					v327 = and_r(v318, v326);
																					v328 = bic_r(v318, v326);
																					v330 = bsl_r(v327, add_r(v323, splat(1u32 as u32)), v307);
																					v331 = bsl_r(v328, v323, v308);
																					(v306, v307, v308) = (v318, v330, v331);
																					continue 'l71;
																				} else {
																					break 'b79;
																				}
																			} else {
																				break 'b79;
																			}
																		}
																		v313 = bsl_r(v240, add_r(v95, sub_r(v307, v284)), v95);
																		v314 = orr_r(v207, v240);
																		(v278, v279) = (v314, v313);
																		break 'b64;
																	}
																}
															} else {
																(v278, v279) = (v207, v95);
																break 'b64;
															}
														}
														v280 = bic_r(v208, v278);
														v281 = any(&v280);
														if v281 {
															'b76: {
																v334 = (fp as u64).wrapping_add(9728);
																core::ptr::copy((v47 as u64) as *const u8, (v334 as u64) as *mut u8, 80);
																v336 = (fp as u64).wrapping_add(9792);
																v337 = ((((v336 as u64)) as *const u8).read_unaligned() != 0);
																if v337 {
																	v345 = 0u32;
																	break 'b76;
																} else {
																	v341 = (((v334 as u64)) as *const u64).read_unaligned();
																	v343 = (((v341.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v345 = v343;
																	break 'b76;
																}
															}
															(v347, v348, v349) = (v280, 0u32, splat(4294967295u32 as u32));
															'l80: loop {
																'b85: {
																	v350 = any(&v347);
																	if v350 {
																		'b86: {
																			v354 = (v348 < v345);
																			if v354 {
																				v358 = bsl_r(v347, ceq_r(v349, splat(4294967295u32 as u32)), splat(if v354 { u32::MAX } else { 0 }));
																				v361 = v358;
																				break 'b86;
																			} else {
																				v361 = splat(if v354 { u32::MAX } else { 0 });
																				break 'b86;
																			}
																		}
																		v362 = v361;
																		v363 = and_r(v347, v362);
																		v364 = any(&v363);
																		if v364 {
																			'b98: {
																				v366 = ia9a44d6e349543dd(cx, fp.wrapping_add(9728), v363, v47, v348);
																				v368 = (((v366.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
																				v369 = (v368 == 2u32);
																				if v369 {
																					v373 = (((v366.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
																					v374 = (((v194 as u64)) as *const u32).read_unaligned();
																					v376 = bsl_r(v363, splat(if ((v373 >= v374)) { u32::MAX } else { 0 }), splat(if v369 { u32::MAX } else { 0 }));
																					(v379, v380, v381) = (v363, 0u32, v376);
																					break 'b98;
																				} else {
																					(v379, v380, v381) = (v363, 0u32, splat(if v369 { u32::MAX } else { 0 }));
																					break 'b98;
																				}
																			}
																			'l98: loop {
																				'b106: {
																					v382 = any(&v379);
																					if v382 {
																						'b108: {
																							v391 = (((v194 as u64)) as *const u32).read_unaligned();
																							v392 = (v380 < v391);
																							if v392 {
																								v395 = bsl_r(v379, v381, splat(if v392 { u32::MAX } else { 0 }));
																								v398 = v395;
																								break 'b108;
																							} else {
																								v398 = splat(if v392 { u32::MAX } else { 0 });
																								break 'b108;
																							}
																						}
																						v399 = v398;
																						v400 = and_r(v379, v399);
																						v401 = any(&v400);
																						if v401 {
																							v403 = v366.wrapping_add(8u64);
																							v407 = (((v403.wrapping_add(((2u32.wrapping_mul(v380) as u64))) as u64)) as *const u16).read_unaligned();
																							v408 = (v407 as u32);
																							v410 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																							v417 = bsl_r(v400, splat(if ((v408 == ((((v410.wrapping_shr(((4u32.wrapping_mul(v380) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v381);
																							if v401 {
																								v420 = v380.wrapping_add(1u32);
																								(v379, v380, v381) = (v400, v420, v417);
																								continue 'l98;
																							} else {
																								v384 = v417;
																								break 'b106;
																							}
																						} else {
																							v384 = v381;
																							break 'b106;
																						}
																					} else {
																						v384 = v381;
																						break 'b106;
																					}
																				}
																				'b115: {
																					v386 = ceq_r(v384, R([vdupq_n_u32(0); 2]));
																					v387 = and_r(v363, v386);
																					v388 = bic_r(v363, v387);
																					v389 = any(&v388);
																					if v389 {
																						i9764ab47a11c3055(cx, fp.wrapping_add(9728), v388, a0, v366);
																						v425 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																						v427 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																						v429 = bsl_r(v388, splat(v425.wrapping_sub(v427) as u32), v349);
																						v432 = v429;
																						break 'b115;
																					} else {
																						v432 = v349;
																						break 'b115;
																					}
																				}
																				if v364 {
																					v434 = v348.wrapping_add(1u32);
																					(v347, v348, v349) = (v363, v434, v432);
																					continue 'l80;
																				} else {
																					v352 = v432;
																					break 'b85;
																				}
																			}
																		} else {
																			v352 = v349;
																			break 'b85;
																		}
																	} else {
																		v352 = v349;
																		break 'b85;
																	}
																}
																if v281 {
																	'b97: {
																		v437 = ceq_r(v352, splat(4294967295u32 as u32));
																		v438 = v437;
																		v439 = and_r(v280, v438);
																		v440 = (((base_on(&v439, (v194 as u64)) as u64)) as *const u32).read_unaligned();
																		v442 = and_r(v437, splat(if ((v440 == 1u32)) { u32::MAX } else { 0 }));
																		v444 = and_r(v442, splat(if ((v58 != 0u64)) { u32::MAX } else { 0 }));
																		v447 = and_r(v444, splat(if ((v60 != 2u32)) { u32::MAX } else { 0 }));
																		v448 = and_r(v280, v447);
																		v449 = any(&v448);
																		if v449 {
																			v453 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																			v457 = i11c2925552d746c7(cx, fp.wrapping_add(9728), v448, v58, ((((v453.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
																			v459 = (((v457 as u64)) as u64);
																			if ((v459 != 0u64)) {
																				v467 = fla((fp as u64).wrapping_add(8192), 8);
																				v468 = ia48e139383c72acc(cx, fp.wrapping_add(9728), v448, a0, 0u32);
																				v469 = (fp as u64).wrapping_add(8448);
																				i356b71f95bb2d41a(cx, fp.wrapping_add(9728), v448, v459, v468);
																				v471 = (fp as u64).wrapping_add(11264);
																				core::ptr::copy((v471 as u64) as *const u8, (v469 as u64) as *mut u8, 8);
																				cpy(at((fp as u64).wrapping_add(8192), iota(0), 8), [(v469 as u64); 8], &v448, 8);
																				v474 = fla((fp as u64).wrapping_add(8196), 8);
																				v475 = ld_u32(((fp as u64).wrapping_add(8196)) as *const u8, iota(0), 8);
																				v476 = ld_u32(((fp as u64).wrapping_add(8192)) as *const u8, iota(0), 8);
																				v478 = bsl_r(v448, sub_r(v475, v476), v352);
																				v463 = v478;
																				break 'b97;
																			} else {
																				v463 = v352;
																				break 'b97;
																			}
																		} else {
																			v463 = v352;
																			break 'b97;
																		}
																	}
																	'b103: {
																		core::ptr::copy((v47 as u64) as *const u8, (v334 as u64) as *mut u8, 80);
																		v465 = ((((v336 as u64)) as *const u8).read_unaligned() != 0);
																		if v465 {
																			v486 = 0u32;
																			break 'b103;
																		} else {
																			v482 = (((v334 as u64)) as *const u64).read_unaligned();
																			v484 = (((v482.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																			v486 = v484;
																			break 'b103;
																		}
																	}
																	(v488, v489, v490) = (v280, 0u32, v463);
																	'l107: loop {
																		'b118: {
																			v491 = any(&v488);
																			if v491 {
																				'b123: {
																					v501 = (v489 < v486);
																					if v501 {
																						v505 = bsl_r(v488, ceq_r(v490, splat(4294967295u32 as u32)), splat(if v501 { u32::MAX } else { 0 }));
																						v508 = v505;
																						break 'b123;
																					} else {
																						v508 = splat(if v501 { u32::MAX } else { 0 });
																						break 'b123;
																					}
																				}
																				v509 = v508;
																				v510 = and_r(v488, v509);
																				v511 = any(&v510);
																				if v511 {
																					'b128: {
																						v513 = ia9a44d6e349543dd(cx, fp.wrapping_add(9728), v510, v47, v489);
																						v515 = (((v513.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
																						v516 = (v515 == 0u32);
																						if v516 {
																							v520 = (((v513.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
																							v521 = (((v194 as u64)) as *const u32).read_unaligned();
																							v523 = bsl_r(v510, splat(if ((v520 == v521)) { u32::MAX } else { 0 }), splat(if v516 { u32::MAX } else { 0 }));
																							(v526, v527, v528) = (v510, 0u32, v523);
																							break 'b128;
																						} else {
																							(v526, v527, v528) = (v510, 0u32, splat(if v516 { u32::MAX } else { 0 }));
																							break 'b128;
																						}
																					}
																					'l128: loop {
																						'b133: {
																							v529 = any(&v526);
																							if v529 {
																								'b134: {
																									v538 = (((v194 as u64)) as *const u32).read_unaligned();
																									v539 = (v527 < v538);
																									if v539 {
																										v542 = bsl_r(v526, v528, splat(if v539 { u32::MAX } else { 0 }));
																										v545 = v542;
																										break 'b134;
																									} else {
																										v545 = splat(if v539 { u32::MAX } else { 0 });
																										break 'b134;
																									}
																								}
																								v546 = v545;
																								v547 = and_r(v526, v546);
																								v548 = any(&v547);
																								if v548 {
																									v550 = v513.wrapping_add(8u64);
																									v554 = (((v550.wrapping_add(((2u32.wrapping_mul(v527) as u64))) as u64)) as *const u16).read_unaligned();
																									v555 = (v554 as u32);
																									v557 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																									v564 = bsl_r(v547, splat(if ((v555 == ((((v557.wrapping_shr(((4u32.wrapping_mul(v527) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v528);
																									if v548 {
																										v567 = v527.wrapping_add(1u32);
																										(v526, v527, v528) = (v547, v567, v564);
																										continue 'l128;
																									} else {
																										v531 = v564;
																										break 'b133;
																									}
																								} else {
																									v531 = v528;
																									break 'b133;
																								}
																							} else {
																								v531 = v528;
																								break 'b133;
																							}
																						}
																						'b141: {
																							v533 = ceq_r(v531, R([vdupq_n_u32(0); 2]));
																							v534 = and_r(v510, v533);
																							v535 = bic_r(v510, v534);
																							v536 = any(&v535);
																							if v536 {
																								'b146: {
																									if v536 {
																										v585 = (((v194 as u64)) as *const u32).read_unaligned();
																										if ((0u32 < v585)) {
																											(v574, v575) = (splat64(2611923443488327891u64 as u64), 0u32);
																											'l149: loop {
																												v576 = ia48e139383c72acc(cx, fp.wrapping_add(9728), v535, a0, v575);
																												v578 = i39677bf322b423d6(cx, fp.wrapping_add(9728), v535, splat64(v54 as u64), 0u32, v574, splat64(((v576 as u64)) as u64));
																												if v536 {
																													v591 = v575.wrapping_add(1u32);
																													if v536 {
																														v594 = (((v194 as u64)) as *const u32).read_unaligned();
																														if ((v591 < v594)) {
																															(v574, v575) = (v578, v591);
																															continue 'l149;
																														} else {
																															v580 = v578;
																															break 'b146;
																														}
																													} else {
																														v580 = v578;
																														break 'b146;
																													}
																												} else {
																													v580 = v578;
																													break 'b146;
																												}
																											}
																										} else {
																											v580 = splat64(2611923443488327891u64 as u64);
																											break 'b146;
																										}
																									} else {
																										v580 = splat64(2611923443488327891u64 as u64);
																										break 'b146;
																									}
																								}
																								v581 = i9e3177730ae5fc3d(cx, fp.wrapping_add(9728), v535, splat64(v54 as u64), 0u32, v489, v580);
																								v583 = bsl_r(v535, (lo::<2, 4>(v581)), v490);
																								v572 = v583;
																								break 'b141;
																							} else {
																								v572 = v490;
																								break 'b141;
																							}
																						}
																						if v511 {
																							v600 = v489.wrapping_add(1u32);
																							(v488, v489, v490) = (v510, v600, v572);
																							continue 'l107;
																						} else {
																							v493 = v572;
																							break 'b118;
																						}
																					}
																				} else {
																					v493 = v490;
																					break 'b118;
																				}
																			} else {
																				v493 = v490;
																				break 'b118;
																			}
																		}
																		v495 = ceq_r(v493, splat(4294967295u32 as u32));
																		v496 = bic_r(v280, v495);
																		v499 = bsl_r(v280, add_r(v279, bsl_r(v496, v493, splat(v71 as u32))), v279);
																		v80 = v499;
																		break 'b7;
																	}
																} else {
																	v80 = v279;
																	break 'b7;
																}
															}
														} else {
															v80 = v279;
															break 'b7;
														}
													}
												} else {
													v80 = v95;
													break 'b7;
												}
											}
										} else {
											v80 = v95;
											break 'b7;
										}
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

/// `named_row`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iad19733c9c799e20(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v103: R<4>;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: R<4>;
	let mut v14: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: u32;
	let mut v33: R<4>;
	let mut v35: u64;
	let mut v108: u64;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v110: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v111: u64;
	let mut v56: R<4>;
	let mut v112: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v65: R<4>;
	let mut v69: R<4>;
	let mut v85: R<2>;
	let mut v87: u64;
	let mut v114: u64;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v72: R<4>;
	let mut v75: u32;
	let mut v95: u32;
	v0 = k;
	v103 = fla((fp as u64).wrapping_add(0), 4);
	v104 = (fp as u64).wrapping_add(0);
	v105 = a3.wrapping_sub(v104);
	v106 = add64(v103, splat64(v105 as u64));
	v14 = fla((fp as u64).wrapping_add(7424), 4);
	zrow((fp as u64).wrapping_add(7424), &v0, 12);
	v17 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
	{ let v = v17; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	v19 = fla((fp as u64).wrapping_add(7552), 4);
	v21 = lda_u32(add64(a1, splat64(28u64 as u64)), v0);
	{ let v = v21; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7552)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7552)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	v23 = fla((fp as u64).wrapping_add(7680), 4);
	v25 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
	{ let v = v25; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	(v28, v29) = (0u32, splat(0u32 as u32));
	'l1: loop {
		'b5: {
			v30 = any(&v0);
			if v30 {
				v32 = 0u32;
				'l4: loop {
					'b10: {
						v33 = fla((fp as u64).wrapping_add(8448), 4);
						v35 = ((v32 as u64)).wrapping_mul(8u64);
						v108 = v35.wrapping_shl(5u64 as u32);
						v36 = add64(v33, splat64(v108 as u64));
						v37 = lda_u64(a1, v0);
						v38 = lo::<2, 4>(v37);
						v40 = ((v28 as u64)).wrapping_mul(4u64);
						v110 = v40.wrapping_shl(5u64 as u32);
						v42 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424).wrapping_add((v110 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v43 = add_r(v42, splat(v32 as u32));
						v44 = i85320335af5121a9(cx, fp.wrapping_add(20480), v0, a0, v38, a2);
						v45 = fla((fp as u64).wrapping_add(17152), 80);
						v46 = (l64(a0)[first(&v0) & 7] as u64);
						v48 = eq64(a0, splat64(v46 as u64));
						v49 = bic_r(v0, v48);
						v50 = any(&v49);
						if v50 {
							ide1a6f8a5c2fea25(cx, fp.wrapping_add(20480), v0, a0, v44);
							v65 = fla((fp as u64).wrapping_add(29184), 80);
							cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(29184), &v0, 80);
							break 'b10;
						} else {
							ib8f1e233fd8b0629(cx, fp.wrapping_add(20480), v0, v46, v44);
							v69 = fla((fp as u64).wrapping_add(29184), 80);
							cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(29184), &v0, 80);
							break 'b10;
						}
					}
					v72 = i7d64427bc1138725(cx, fp.wrapping_add(20480), v0, v45, a2, v43);
					{ let v: R<4> = v72; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8448).wrapping_add((v108 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8448).wrapping_add((v108 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8448).wrapping_add((v108 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8448).wrapping_add((v108 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					if v30 {
						v75 = v32.wrapping_add(1u32);
						if v30 {
							if ((v75 < 4u32)) {
								v32 = v75;
								continue 'l4;
							} else {
								break 'b5;
							}
						} else {
							break 'b5;
						}
					} else {
						break 'b5;
					}
				}
			} else {
				break 'b5;
			}
		}
		'b11: {
			v53 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
			v54 = lo::<2, 4>(v53);
			v55 = fla((fp as u64).wrapping_add(8448), 4);
			v111 = (fp as u64).wrapping_add(8448);
			v56 = fla((fp as u64).wrapping_add(9472), 4);
			v112 = (fp as u64).wrapping_add(9472);
			v57 = i80e61ef907e29d8e(cx, fp.wrapping_add(10752), v0, a0, v54, v111, v112);
			v58 = v57;
			v59 = and_r(v0, v58);
			v60 = any(&v59);
			if v60 {
				v85 = bsl_r(v59, orr_r(v29, splat(1u32.wrapping_shl(v28 as u32) as u32)), v29);
				v87 = ((v28 as u64)).wrapping_mul(4u64);
				v114 = v87.wrapping_shl(5u64 as u32);
				v88 = add64(v106, splat64(v114 as u64));
				v89 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = v89; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v105 as u64)).wrapping_add((v114 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v59, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v105 as u64)).wrapping_add((v114 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v93 = v85;
				break 'b11;
			} else {
				v93 = v29;
				break 'b11;
			}
		}
		if v30 {
			v95 = v28.wrapping_add(1u32);
			if v30 {
				if ((v95 < 3u32)) {
					(v28, v29) = (v95, v93);
					continue 'l1;
				} else {
					return v93;
				}
			} else {
				return v93;
			}
		} else {
			return v93;
		}
	}
}

/// `consolidate_stats_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iad54c805606da7e2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v60: u32;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v58: u32;
	'b3: {
		v2 = k;
		v9 = (fp as u64).wrapping_add(7424);
		v10 = (fp as u64).wrapping_add(14336);
		idaf36acec298b4e3(cx, fp.wrapping_add(35328), v2, a0, a1, a2, true);
		v12 = (fp as u64).wrapping_add(55296);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 216);
		v16 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v17 = (fp as u64).wrapping_add(21248);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ic615d51c72033cfa(cx, fp.wrapping_add(35328), v2, a0, v19);
		v21 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(35328), v2, v20, v16);
		v23 = (fp as u64).wrapping_add(38400);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		core::ptr::copy((v21 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
		v26 = (((v18 as u64)) as *const u32).read_unaligned();
		v27 = ic615d51c72033cfa(cx, fp.wrapping_add(35328), v2, a0, v26);
		v28 = (fp as u64).wrapping_add(35328);
		core::ptr::copy((v17 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			v36 = (fp as u64).wrapping_add(25600);
			i62822cdc0fa67e64(cx, fp.wrapping_add(35328), v2, v9, v27);
			v38 = (fp as u64).wrapping_add(60416);
			core::ptr::copy((v38 as u64) as *const u8, (v36 as u64) as *mut u8, 288);
			v40 = (fp as u64).wrapping_add(35328);
			core::ptr::copy((v36 as u64) as *const u8, (v40 as u64) as *mut u8, 288);
			v42 = (fp as u64).wrapping_add(35340);
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			v44 = (fp as u64).wrapping_add(35352);
			v45 = (((v44 as u64)) as *const u32).read_unaligned();
			v46 = v43.wrapping_mul(v45);
			v47 = (fp as u64).wrapping_add(35344);
			v48 = (((v47 as u64)) as *const u32).read_unaligned();
			v49 = (fp as u64).wrapping_add(35356);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			v52 = v46.wrapping_add(v48.wrapping_mul(v50));
			v53 = (fp as u64).wrapping_add(35348);
			v54 = (((v53 as u64)) as *const u32).read_unaligned();
			v55 = (fp as u64).wrapping_add(35360);
			v56 = (((v55 as u64)) as *const u32).read_unaligned();
			v58 = v52.wrapping_add(v54.wrapping_mul(v56));
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `bloom_x`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iadbb7b18b291409c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v24: u32;
	let mut v25: bool;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v52: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v11 = a0.wrapping_add(24u64);
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18, v19) = (v1, 0u32, a1, splat(v8 as u32), v5);
			'l3: loop {
				'b7: {
					v24 = (((base_on(&v15, (a0.wrapping_add(((64u32.wrapping_add(v16.wrapping_mul(16u32)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v25 = (v24 == 16u32);
					if v25 {
						v35 = bsl_r(v15, sub_r(v17, splat(1u32 as u32)), v17);
						v37 = bsl_r(v15, ceq_r(v17, splat(0u32 as u32)), splat(if v25 { u32::MAX } else { 0 }));
						(v40, v41) = (v37, v35);
						break 'b7;
					} else {
						(v40, v41) = (splat(if v25 { u32::MAX } else { 0 }), v17);
						break 'b7;
					}
				}
				v42 = v40;
				v43 = and_r(v15, v42);
				v44 = bsl_r(v43, splat(v16 as u32), v18);
				v45 = orr_r(v19, v43);
				v46 = bic_r(v15, v45);
				v47 = any(&v46);
				if v47 {
					v49 = v16.wrapping_add(1u32);
					if v47 {
						v52 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v49 < v52)) {
							(v15, v16, v17, v18, v19) = (v46, v49, v41, v44, v45);
							continue 'l3;
						} else {
							(v27, v28) = (v45, v44);
							break 'b4;
						}
					} else {
						(v27, v28) = (v45, v44);
						break 'b4;
					}
				} else {
					(v27, v28) = (v45, v44);
					break 'b4;
				}
			}
		} else {
			(v27, v28) = (v5, splat(v8 as u32));
			break 'b4;
		}
	}
	v29 = bic_r(v1, v27);
	return bsl_r(v29, splat(4294967295u32 as u32), v28);
}

/// `consolidate_stats`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iade68ace240f661b(cx: Cx) {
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
	i2e53fa24fa09b4f8(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `rr_entry`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iade9576311f3ab73(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	v0 = k;
	v9 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(40u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i368f4a8137946899(cx, fp.wrapping_add(1024), v0, v11, v12, v13, a1);
	v19 = (((v9.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v14)) as u64))) as u64)) as *const u32).read_unaligned();
	return v19;
}

/// `consolidate_encsum_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iadea759c769969e0(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
								v142 = idb424a5883686503(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `wv_xoutputs`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iae225788a0f139f2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v5: R<2>;
	let mut v12: R<2>;
	let mut v15: u32;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v111: R<4>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v198: R<4>;
	let mut v200: R<2>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v136: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v177: bool;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v187: R<4>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	'b3: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v5);
		v32 = lda_u32_o(add64(v29, cat_w(a2, R([vdupq_n_u32(0); 2]))), v5);
		v33 = fla((fp as u64).wrapping_add(10752), 4);
		{ let p = ((fp as u64).wrapping_add(10752)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v5.0[r], v.0[r], o)); } }
		v35 = ceq_r(v32, splat(2u32 as u32));
		v36 = v35;
		v37 = and_r(v5, v36);
		v38 = bic_r(v5, v36);
		v39 = any(&v37);
		if v39 {
			v41 = fla((fp as u64).wrapping_add(10496), 4);
			v42 = i8e29ac92e0512ae3(cx, fp.wrapping_add(11776), v37, a0, a2, v41, v33);
			v45 = v42;
			break 'b3;
		} else {
			v45 = splat(v15 as u32);
			break 'b3;
		}
	}
	'b6: {
		v46 = bsl_r(v38, splat(4294967295u32 as u32), v45);
		v48 = cne_r(v46, splat(4294967295u32 as u32));
		v49 = and_r(v5, v48);
		v50 = any(&v49);
		if v50 {
			v52 = i4390bcaaba81ac7c(cx, fp.wrapping_add(11776), v49, a0, a2, v46, a3, a4);
			(v55, v56) = (v49, v52);
			break 'b6;
		} else {
			(v55, v56) = (v12, splat(v15 as u32));
			break 'b6;
		}
	}
	'b11: {
		v57 = bic_r(v5, v55);
		v58 = any(&v57);
		if v58 {
			'b12: {
				v62 = orr_r(ceq_r(v32, splat(1u32 as u32)), v35);
				v63 = and_r(v57, v62);
				v64 = any(&v63);
				if v64 {
					v69 = i10a1fb2687519e10(cx, fp.wrapping_add(11776), v63, a0, a2, false, a3, a4);
					v70 = bsl_r(v63, v69, v56);
					v71 = orr_r(v55, v63);
					(v74, v75) = (v71, v70);
					break 'b12;
				} else {
					(v74, v75) = (v55, v56);
					break 'b12;
				}
			}
			v76 = bic_r(v57, v74);
			v77 = any(&v76);
			if v77 {
				'b17: {
					v80 = ceq_r(v32, splat(7u32 as u32));
					v81 = and_r(v76, v80);
					v82 = bic_r(v76, v80);
					v83 = any(&v81);
					if v83 {
						v86 = fla((fp as u64).wrapping_add(10496), 4);
						v87 = idbb6428dfd663145(cx, fp.wrapping_add(11776), v81, a0, a1, a2);
						v88 = v87;
						v89 = bic_r(v81, v88);
						{ let p = ((fp as u64).wrapping_add(10496)) as *mut u32; let v: R<2> = bsl_r(v89, splat(0u32 as u32), splat(1u32 as u32)); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v81.0[r], v.0[r], o)); } }
						break 'b17;
					} else {
						break 'b17;
					}
				}
				'b22: {
					v94 = any(&v82);
					if v94 {
						'b23: {
							v96 = ceq_r(v32, splat(4u32 as u32));
							v97 = v96;
							v98 = and_r(v82, v97);
							v99 = any(&v98);
							if v99 {
								v111 = lda_u64(v28, v98);
								v115 = lda_u32_o(add64(v111, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v98);
								v119 = bsl_r(v98, ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v115.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32)), v96);
								v122 = v119;
								break 'b23;
							} else {
								v122 = v96;
								break 'b23;
							}
						}
						'b31: {
							v123 = v122;
							v124 = and_r(v82, v123);
							v125 = bic_r(v82, v123);
							v126 = any(&v124);
							if v126 {
								'b32: {
									v128 = fla((fp as u64).wrapping_add(10496), 4);
									v129 = i609ce7cd55c2eeff(cx, fp.wrapping_add(11776), v124, a0, a2, 0u32);
									v130 = ceq_r(v129, R([vdupq_n_u32(0); 2]));
									v131 = v130;
									v132 = and_r(v124, v131);
									v133 = any(&v132);
									if v133 {
										v138 = i609ce7cd55c2eeff(cx, fp.wrapping_add(11776), v132, a0, a2, 1u32);
										v140 = bsl_r(v132, ceq_r(v138, R([vdupq_n_u32(0); 2])), v130);
										v143 = v140;
										break 'b32;
									} else {
										v143 = v130;
										break 'b32;
									}
								}
								v144 = v143;
								v145 = bic_r(v124, v144);
								{ let p = ((fp as u64).wrapping_add(10496)) as *mut u32; let v: R<2> = bsl_r(v145, splat(0u32 as u32), splat(1u32 as u32)); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v124.0[r], v.0[r], o)); } }
								break 'b31;
							} else {
								break 'b31;
							}
						}
						v136 = any(&v125);
						if v136 {
							'b37: {
								v151 = orr_r(ceq_r(v32, splat(3u32 as u32)), v96);
								v152 = and_r(v125, v151);
								v153 = bic_r(v125, v151);
								v154 = any(&v152);
								if v154 {
									v157 = fla((fp as u64).wrapping_add(10496), 4);
									v158 = i10a1fb2687519e10(cx, fp.wrapping_add(11776), v152, a0, a2, true, splat64(0u64 as u64), splat(0u32 as u32));
									v159 = cgt_r(v158, splat(0u32 as u32));
									v160 = lda_u64(v28, v152);
									v164 = lda_u32_o(add64(v160, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v152);
									v168 = and_r(cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v164.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
									v171 = cne_r(and_r(v159, splat(1)), v168);
									v172 = bic_r(v152, v171);
									{ let p = ((fp as u64).wrapping_add(10496)) as *mut u32; let v: R<2> = bsl_r(v172, splat(0u32 as u32), splat(1u32 as u32)); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v152.0[r], v.0[r], o)); } }
									break 'b37;
								} else {
									break 'b37;
								}
							}
							v177 = any(&v153);
							if v177 {
								v179 = fla((fp as u64).wrapping_add(10496), 4);
								v180 = lda_u64(v28, v153);
								v184 = lda_u32_o(add64(v180, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v153);
								v185 = and_r(v184, splat(255u32 as u32));
								v187 = if7c11bf7b3b9aded(cx, fp.wrapping_add(11776), v153, a0, add_r(a2, splat(32u32 as u32)));
								v189 = if7c11bf7b3b9aded(cx, fp.wrapping_add(11776), v153, a0, add_r(a2, splat(48u32 as u32)));
								v190 = i8d7110a82444ec0f(cx, fp.wrapping_add(11776), v153, v185, v187, v189);
								v191 = v190;
								v192 = bic_r(v153, v191);
								{ let p = ((fp as u64).wrapping_add(10496)) as *mut u32; let v: R<2> = bsl_r(v192, splat(0u32 as u32), splat(1u32 as u32)); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v153.0[r], v.0[r], o)); } }
								break 'b22;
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
				'b28: {
					v102 = fla((fp as u64).wrapping_add(10496), 4);
					v103 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v104 = ceq_r(v103, splat(1u32 as u32));
					v107 = and_r(v104, ne64(a3, splat64(0u64 as u64)));
					v108 = and_r(v76, v107);
					v109 = any(&v108);
					if v109 {
						v198 = lda_u64(add64(a0, splat64(192u64 as u64)), v108);
						v200 = lda_u32(add64(a0, splat64(200u64 as u64)), v108);
						id4286dacb726849c(cx, fp.wrapping_add(11776), v108, v198, v200, a3, a4, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
						break 'b28;
					} else {
						break 'b28;
					}
				}
				v204 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v205 = bsl_r(v76, v204, v75);
				v67 = v205;
				break 'b11;
			} else {
				v67 = v75;
				break 'b11;
			}
		} else {
			v67 = v56;
			break 'b11;
		}
	}
	return v67;
}

/// `state_layers`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iae276490bdf0471d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v16: R<2>;
	let mut v27: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v54: R<2>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(a1 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v18 = cne_r(v12, splat(4294967295u32 as u32));
				v21 = and_r(v18, clt_r(v13, splat(65u32 as u32)));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v27 = bsl_r(v22, add_r(v13, splat(1u32 as u32)), v13);
						v30 = add64(a2, mul64(cat_w(v13, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
						v31 = fla((fp as u64).wrapping_add(6656), 80);
						v32 = (l64(a0)[first(&v22) & 7] as u64);
						v34 = eq64(a0, splat64(v32 as u64));
						v35 = bic_r(v22, v34);
						v36 = any(&v35);
						if v36 {
							ide1a6f8a5c2fea25(cx, fp.wrapping_add(9728), v22, a0, v12);
							v40 = fla((fp as u64).wrapping_add(18432), 80);
							cpyb((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(18432), &v22, 80);
							break 'b9;
						} else {
							ib8f1e233fd8b0629(cx, fp.wrapping_add(9728), v22, v32, v12);
							v44 = fla((fp as u64).wrapping_add(18432), 80);
							cpyb((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(18432), &v22, 80);
							break 'b9;
						}
					}
					cpy(l64(v30), at((fp as u64).wrapping_add(6656), iota(0), 80), &v22, 80);
					if v23 {
						v54 = lda_u32(add64(add64(a2, mul64(cat_w(sub_r(v27, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(80u64 as u64))), splat64(52u64 as u64)), v22);
						(v11, v12, v13) = (v22, v54, v27);
						continue 'l1;
					} else {
						v16 = v27;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `clif_f16_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iae50d6d3da00e181(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	v0 = k;
	v8 = i938af16ecf88f37c(cx, fp.wrapping_add(2048), v0, a0, splat64(a1 as u64), splat64(a2 as u64), a3);
	v9 = iee6abb84cef058d1(cx, fp.wrapping_add(2048), v0, a0, splat64(a1 as u64), splat64(a2 as u64), a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `clif_t_hop`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iae6c8be12f9df19e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v7 = add_r(splat(a3 as u32), a4);
	v8 = a3.wrapping_add(1u32);
	v10 = clt_r(v7, splat(v8 as u32));
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, splat(v8 as u32));
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, splat(v8 as u32));
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, splat(v8 as u32));
}

/// `wave_source_scan_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iae76717da3bbd2c0(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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

/// `merge_pscan_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iae805bdd260af348(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		idaf36acec298b4e3(cx, fp.wrapping_add(26112), v2, a0, a1, a2, false);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ic615d51c72033cfa(cx, fp.wrapping_add(26112), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(26112), v2, v19, v15);
		v22 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v25 = (((v17 as u64)) as *const u32).read_unaligned();
		v26 = ic615d51c72033cfa(cx, fp.wrapping_add(26112), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v16 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	return v36;
}

/// `sk_reading`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iaf195924a7c138af(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64) -> R<2> {
	let mut v8: R<2>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v71: u32;
	let mut v79: R<4>;
	let mut v80: u32;
	let mut v103: R<4>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v115: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v145: R<2>;
	let mut v146: u64;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v141: bool;
	let mut v149: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v197: R<4>;
	let mut v206: R<2>;
	let mut v207: u64;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<4>;
	let mut v172: R<4>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v212: bool;
	let mut v204: bool;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v180: u64;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<4>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v426: u64;
	let mut v431: R<2>;
	let mut v231: R<4>;
	let mut v233: R<4>;
	let mut v234: bool;
	let mut v217: R<2>;
	let mut v219: R<4>;
	let mut v277: R<2>;
	let mut v278: u64;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v283: bool;
	let mut v275: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v251: R<4>;
	let mut v254: R<4>;
	let mut v257: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v320: R<4>;
	let mut v323: R<4>;
	let mut v324: bool;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v346: R<2>;
	let mut v347: u64;
	let mut v348: R<4>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<4>;
	let mut v342: R<4>;
	let mut v327: u64;
	let mut v351: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v259: u64;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v368: R<4>;
	let mut v370: R<4>;
	let mut v371: bool;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v395: R<4>;
	let mut v397: R<4>;
	let mut v398: R<4>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v407: R<4>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v388: R<4>;
	let mut v392: u64;
	'b5: {
		v8 = k;
		v24 = fla((fp as u64).wrapping_add(1024), 24);
		stj_u64(v8, splat64(a0 as u64), |j| (((fp as u64).wrapping_add(1024)).wrapping_add(j as u64 * 24)) as *mut u8);
		v26 = fla((fp as u64).wrapping_add(1032), 24);
		stj_u32(v8, a1, |j| (((fp as u64).wrapping_add(1032)).wrapping_add(j as u64 * 24)) as *mut u8);
		v28 = fla((fp as u64).wrapping_add(1036), 24);
		stj_u32(v8, a2, |j| (((fp as u64).wrapping_add(1036)).wrapping_add(j as u64 * 24)) as *mut u8);
		v30 = fla((fp as u64).wrapping_add(1040), 24);
		stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1040)).wrapping_add(j as u64 * 24)) as *mut u8);
		v32 = i46f6e13513fa0bcb(cx, fp.wrapping_add(5632), v8, v24);
		v35 = cne_r(v32, splat(1u32 as u32));
		v36 = and_r(v8, v35);
		v37 = bic_r(v8, v36);
		v38 = any(&v37);
		if v38 {
			'b7: {
				v40 = i46f6e13513fa0bcb(cx, fp.wrapping_add(5632), v37, v24);
				v41 = v40;
				v42 = i7d1bf03829120860(cx, fp.wrapping_add(5632), v37, v24);
				if v38 {
					(v47, v48, v49) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
					'l6: loop {
						v50 = i46f6e13513fa0bcb(cx, fp.wrapping_add(5632), v37, v24);
						v51 = v50;
						v53 = cgt_r(v51, splat(40u32 as u32));
						v54 = bic_r(v37, v53);
						v59 = add64(v47, bsl_w(v54, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(splat(40u32 as u32), v51), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64)));
						v61 = ceq_r(v51, splat(0u32 as u32));
						v62 = bic_r(v37, v61);
						v64 = add_r(v48, bsl_r(v62, splat(0u32 as u32), splat(1u32 as u32)));
						if v38 {
							v71 = v49.wrapping_add(1u32);
							if v38 {
								if ((v71 < 256u32)) {
									(v47, v48, v49) = (v59, v64, v71);
									continue 'l6;
								} else {
									(v66, v67) = (v59, v64);
									break 'b7;
								}
							} else {
								(v66, v67) = (v59, v64);
								break 'b7;
							}
						} else {
							(v66, v67) = (v59, v64);
							break 'b7;
						}
					}
				} else {
					(v66, v67) = (splat64(0u64 as u64), splat(0u32 as u32));
					break 'b7;
				}
			}
			'b15: {
				if v38 {
					(v79, v80) = (splat64(0u64 as u64), 0u32);
					'l14: loop {
						v81 = i7d1bf03829120860(cx, fp.wrapping_add(5632), v37, v24);
						v83 = shr64(v81, (1u64 as u32) % 64);
						v89 = sx64((lo::<2, 4>(eor_r(v83, sub64(R([vdupq_n_u32(0); 4]), and_r(v81, splat64(1u64 as u64)))))));
						v91 = lt64s(v89, splat64((0i64 as i64) as u64));
						v92 = bic_r(v37, v91);
						v95 = bsl_w(v92, v89, sub64(R([vdupq_n_u32(0); 4]), v89));
						v97 = add64(v79, mul64(v95, v95));
						v99 = lt64(v97, v79);
						v100 = bic_r(v37, v99);
						v101 = bsl_w(v100, v97, splat64(18446744073709551615u64 as u64));
						if v38 {
							v115 = v80.wrapping_add(1u32);
							if v38 {
								if ((v115 < 256u32)) {
									(v79, v80) = (v101, v115);
									continue 'l14;
								} else {
									v103 = v101;
									break 'b15;
								}
							} else {
								v103 = v101;
								break 'b15;
							}
						} else {
							v103 = v101;
							break 'b15;
						}
					}
				} else {
					v103 = splat64(0u64 as u64);
					break 'b15;
				}
			}
			v104 = i7d1bf03829120860(cx, fp.wrapping_add(5632), v37, v24);
			v105 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
			v107 = ceq_r(v105, R([vdupq_n_u32(0); 2]));
			v108 = and_r(v37, v107);
			v109 = orr_r(v36, v108);
			v110 = bic_r(v37, v109);
			v111 = any(&v110);
			if v111 {
				'b30: {
					v124 = ceq_r(v41, splat(0u32 as u32));
					v125 = and_r(v110, v124);
					v126 = bic_r(v110, v124);
					v127 = any(&v125);
					if v127 {
						v131 = lt64(splat64(64u64 as u64), v104);
						v132 = and_r(v125, v131);
						v133 = orr_r(v109, v132);
						v134 = bic_r(v125, v133);
						v135 = any(&v134);
						if v135 {
							(v145, v146, v147, v148) = (v134, 0u64, splat64((0i64 as i64) as u64), splat64(0u64 as u64));
							'l31: loop {
								v149 = any(&v145);
								if v149 {
									v151 = lt64(splat64(v146 as u64), v104);
									v152 = v151;
									v153 = and_r(v145, v152);
									v154 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
									v156 = and_r(v151, v154);
									v157 = and_r(v145, v156);
									v158 = any(&v157);
									if v158 {
										v161 = i7d1bf03829120860(cx, fp.wrapping_add(5632), v157, v24);
										v162 = i7d1bf03829120860(cx, fp.wrapping_add(5632), v157, v24);
										v165 = lt64s(splat64((0i64 as i64) as u64), v162);
										v166 = bic_r(v157, v165);
										v168 = cat_w(bsl_r(v166, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
										v172 = bsl_w(v157, add64(v147, v168), v147);
										v175 = bsl_w(v157, add64(v148, mul64(v162, v162)), v148);
										v176 = bic_r(v157, v133);
										v177 = any(&v176);
										if v177 {
											v180 = v146.wrapping_add(1u64);
											(v145, v146, v147, v148) = (v176, v180, v172, v175);
											continue 'l31;
										} else {
											(v138, v139, v140) = (v133, v175, v172);
											break 'b30;
										}
									} else {
										(v138, v139, v140) = (v133, v148, v147);
										break 'b30;
									}
								} else {
									(v138, v139, v140) = (v133, v148, v147);
									break 'b30;
								}
							}
						} else {
							(v138, v139, v140) = (v133, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b30;
						}
					} else {
						(v138, v139, v140) = (v109, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
						break 'b30;
					}
				}
				'b38: {
					v141 = any(&v126);
					if v141 {
						'b42: {
							v184 = ceq_r(v41, splat(1u32 as u32));
							v185 = and_r(v126, v184);
							v186 = bic_r(v126, v184);
							v187 = any(&v185);
							if v187 {
								v197 = i7d1bf03829120860(cx, fp.wrapping_add(5632), v185, v24);
								(v206, v207, v208, v209, v210, v211) = (v185, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v138, v139);
								'l41: loop {
									'b55: {
										v212 = any(&v206);
										if v212 {
											v221 = lt64(splat64(v207 as u64), v104);
											v222 = v221;
											v223 = and_r(v206, v222);
											v224 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
											v226 = and_r(v221, v224);
											v227 = and_r(v206, v226);
											v228 = any(&v227);
											if v228 {
												'b62: {
													v231 = i7d1bf03829120860(cx, fp.wrapping_add(5632), v227, v24);
													v233 = bsl_w(v227, add64(v208, v231), v208);
													v234 = (v207 > 0u64);
													if v234 {
														v238 = bsl_r(v227, eq64(v231, splat64(0u64 as u64)), splat(if v234 { u32::MAX } else { 0 }));
														v241 = v238;
														break 'b62;
													} else {
														v241 = splat(if v234 { u32::MAX } else { 0 });
														break 'b62;
													}
												}
												'b74: {
													v244 = orr_r(v241, ge64(v233, splat64(4096u64 as u64)));
													v245 = and_r(v227, v244);
													v246 = bsl_r(v245, splat(if false { u32::MAX } else { 0 }), v209);
													v247 = orr_r(v210, v245);
													v248 = bic_r(v227, v247);
													v249 = any(&v248);
													if v249 {
														v251 = i7d1bf03829120860(cx, fp.wrapping_add(5632), v248, v24);
														v254 = bsl_w(v248, add64(v211, mul64(v251, v251)), v211);
														v257 = v254;
														break 'b74;
													} else {
														v257 = v211;
														break 'b74;
													}
												}
												if v249 {
													v259 = v207.wrapping_add(1u64);
													(v206, v207, v208, v209, v210, v211) = (v248, v259, v233, v246, v247, v257);
													continue 'l41;
												} else {
													(v214, v215, v216) = (v247, v246, v257);
													break 'b55;
												}
											} else {
												(v214, v215, v216) = (v210, v209, v211);
												break 'b55;
											}
										} else {
											(v214, v215, v216) = (v210, v209, v211);
											break 'b55;
										}
									}
									v217 = bic_r(v185, v214);
									v219 = bsl_w(v217, v104, v140);
									(v200, v201, v202, v203) = (v215, v214, v219, v216);
									break 'b42;
								}
							} else {
								(v200, v201, v202, v203) = (splat(if false { u32::MAX } else { 0 }), v138, v140, v139);
								break 'b42;
							}
						}
						v204 = any(&v186);
						if v204 {
							'b61: {
								v263 = ceq_r(v41, splat(2u32 as u32));
								v264 = and_r(v186, v263);
								v265 = bic_r(v186, v263);
								v266 = any(&v264);
								if v266 {
									(v277, v278, v279, v280, v281, v282) = (v264, 0u64, v200, v201, v202, v203);
									'l60: loop {
										'b71: {
											v283 = any(&v277);
											if v283 {
												v296 = lt64(splat64(v278 as u64), v104);
												v297 = v296;
												v298 = and_r(v277, v297);
												v299 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
												v301 = and_r(v296, v299);
												v302 = and_r(v277, v301);
												v303 = any(&v302);
												if v303 {
													v306 = i7d1bf03829120860(cx, fp.wrapping_add(5632), v302, v24);
													v307 = i7d1bf03829120860(cx, fp.wrapping_add(5632), v302, v24);
													v309 = ge64(v306, splat64(4294967296u64 as u64));
													v310 = and_r(v302, v309);
													v311 = bsl_r(v310, splat(if false { u32::MAX } else { 0 }), v279);
													v312 = orr_r(v280, v310);
													v313 = bic_r(v302, v312);
													v315 = lt64(splat64(0u64 as u64), v307);
													v316 = and_r(v313, v315);
													v320 = bsl_w(v316, add64(v281, splat64(1u64 as u64)), v281);
													v323 = bsl_w(v316, add64(v282, mul64(v307, v307)), v282);
													v324 = any(&v313);
													if v324 {
														v327 = v278.wrapping_add(1u64);
														(v277, v278, v279, v280, v281, v282) = (v313, v327, v311, v312, v320, v323);
														continue 'l60;
													} else {
														(v285, v286, v287, v288) = (v312, v311, v320, v323);
														break 'b71;
													}
												} else {
													(v285, v286, v287, v288) = (v280, v279, v281, v282);
													break 'b71;
												}
											} else {
												(v285, v286, v287, v288) = (v280, v279, v281, v282);
												break 'b71;
											}
										}
										v289 = bic_r(v264, v285);
										v291 = lt64(splat64(1024u64 as u64), v104);
										v292 = and_r(v289, v291);
										v293 = bsl_r(v292, splat(if false { u32::MAX } else { 0 }), v286);
										v294 = orr_r(v285, v292);
										(v271, v272, v273, v274) = (v293, v294, v287, v288);
										break 'b61;
									}
								} else {
									(v271, v272, v273, v274) = (v200, v201, v202, v203);
									break 'b61;
								}
							}
							v275 = any(&v265);
							if v275 {
								'b78: {
									v331 = ceq_r(v41, splat(3u32 as u32));
									v332 = and_r(v265, v331);
									v333 = bic_r(v265, v331);
									v334 = any(&v332);
									if v334 {
										(v346, v347, v348, v349, v350) = (v332, 0u64, splat64(0u64 as u64), v271, v272);
										'l77: loop {
											'b85: {
												v351 = any(&v346);
												if v351 {
													v358 = lt64(splat64(v347 as u64), v104);
													v359 = v358;
													v360 = and_r(v346, v359);
													v361 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
													v363 = and_r(v358, v361);
													v364 = and_r(v346, v363);
													v365 = any(&v364);
													if v365 {
														'b90: {
															v368 = i7d1bf03829120860(cx, fp.wrapping_add(5632), v364, v24);
															v370 = bsl_w(v364, add64(v348, v368), v348);
															v371 = (v347 > 0u64);
															if v371 {
																v375 = bsl_r(v364, eq64(v368, splat64(0u64 as u64)), splat(if v371 { u32::MAX } else { 0 }));
																v378 = v375;
																break 'b90;
															} else {
																v378 = splat(if v371 { u32::MAX } else { 0 });
																break 'b90;
															}
														}
														'b93: {
															v381 = orr_r(v378, ge64(v370, splat64(8192u64 as u64)));
															v382 = and_r(v364, v381);
															v383 = bsl_r(v382, splat(if false { u32::MAX } else { 0 }), v349);
															v384 = orr_r(v350, v382);
															v385 = bic_r(v364, v384);
															v386 = any(&v385);
															if v386 {
																v388 = i7d1bf03829120860(cx, fp.wrapping_add(5632), v385, v24);
																break 'b93;
															} else {
																break 'b93;
															}
														}
														if v386 {
															v392 = v347.wrapping_add(1u64);
															(v346, v347, v348, v349, v350) = (v385, v392, v370, v383, v384);
															continue 'l77;
														} else {
															(v353, v354) = (v384, v383);
															break 'b85;
														}
													} else {
														(v353, v354) = (v350, v349);
														break 'b85;
													}
												} else {
													(v353, v354) = (v350, v349);
													break 'b85;
												}
											}
											v355 = bic_r(v332, v353);
											v356 = any(&v355);
											if v356 {
												v395 = i3fc053ab91f73da1(cx, fp.wrapping_add(5632), v355, v66, v67, v42);
												v397 = bsl_w(v355, v395, v273);
												v398 = i8f91b9a45f00b2c2(cx, fp.wrapping_add(5632), v355, v42, v42);
												v400 = lt64(v103, v42);
												v401 = bic_r(v355, v400);
												v403 = lt64(v398, v103);
												v404 = bic_r(v401, v403);
												v407 = bsl_w(v355, bsl_w(v401, bsl_w(v404, v103, v398), v42), v274);
												(v339, v340, v341, v342) = (v354, v353, v397, v407);
												break 'b78;
											} else {
												(v339, v340, v341, v342) = (v354, v353, v273, v274);
												break 'b78;
											}
										}
									} else {
										(v339, v340, v341, v342) = (v271, v272, v273, v274);
										break 'b78;
									}
								}
								v343 = bsl_r(v333, splat(if false { u32::MAX } else { 0 }), v339);
								v344 = orr_r(v340, v333);
								(v190, v191, v192, v193) = (v344, v343, v341, v342);
								break 'b38;
							} else {
								(v190, v191, v192, v193) = (v272, v271, v273, v274);
								break 'b38;
							}
						} else {
							(v190, v191, v192, v193) = (v201, v200, v202, v203);
							break 'b38;
						}
					} else {
						(v190, v191, v192, v193) = (v138, splat(if false { u32::MAX } else { 0 }), v140, v139);
						break 'b38;
					}
				}
				v194 = bic_r(v110, v190);
				v195 = any(&v194);
				if v195 {
					v410 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
					v411 = ceq_r(v410, R([vdupq_n_u32(0); 2]));
					v412 = v411;
					v413 = bic_r(v194, v412);
					v414 = ld_u32(((fp as u64).wrapping_add(1032)) as *const u8, iota(0), 24);
					v417 = orr_r(v411, cne_r(v414, a2));
					v418 = and_r(v194, v417);
					v419 = bsl_r(v418, splat(if false { u32::MAX } else { 0 }), v191);
					v420 = orr_r(v190, v418);
					v421 = bic_r(v194, v420);
					v422 = any(&v421);
					if v422 {
						(((a3 as u64)) as *mut u64).write_unaligned((l64(v42)[last(&v421)] as u64));
						v426 = a3.wrapping_add(8u64);
						(((v426 as u64)) as *mut u64).write_unaligned((l64(v192)[last(&v421)] as u64));
						(((a3.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned((l64(v193)[last(&v421)] as u64));
						v431 = bsl_r(v421, splat(if true { u32::MAX } else { 0 }), v419);
						v45 = v431;
						break 'b5;
					} else {
						v45 = v419;
						break 'b5;
					}
				} else {
					v45 = v191;
					break 'b5;
				}
			} else {
				v45 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v45 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v45;
}

/// `merge_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iaf4147f3061ae2df(cx: Cx) {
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
	ic57877707ec51b8f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `phase_parts`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iaf8bf1230cb1b61c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>) {
	let mut v1: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v29: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v54: R<4>;
	let mut v57: R<4>;
	let mut v60: R<4>;
	let mut v63: R<4>;
	let mut v67: u32;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v72: u64;
	let mut v95: u64;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: u32;
	'b3: {
		v1 = k;
		v17 = fla((fp as u64).wrapping_add(13568), 4);
		v18 = (l64(a1)[first(&v1) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = any(&v21);
		if v22 {
			i0bcfe9be433e1e88(cx, fp.wrapping_add(16896), v1, a1, a4);
			v25 = fla((fp as u64).wrapping_add(19968), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(19968), &v1, 24);
			break 'b3;
		} else {
			ib469cdd2e411cbe4(cx, fp.wrapping_add(16896), v1, v18, a4);
			v29 = fla((fp as u64).wrapping_add(19968), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(19968), &v1, 24);
			break 'b3;
		}
	}
	v33 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
	v35 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
	v37 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
	v39 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
	v41 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
	v43 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
	v44 = fla((fp as u64).wrapping_add(14336), 4);
	zrow((fp as u64).wrapping_add(14336), &v1, 48);
	v46 = ie015132c6f1605fd(cx, fp.wrapping_add(16896), v1, a0, a1, v33);
	{ let v: R<4> = v46; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v48 = fla((fp as u64).wrapping_add(14592), 4);
	v49 = ibb60dc630f1904dc(cx, fp.wrapping_add(16896), v1, a1, a2, v35);
	v50 = ibb60dc630f1904dc(cx, fp.wrapping_add(16896), v1, a1, a2, v33);
	{ let v: R<4> = sub64(v49, v50); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v54 = fla((fp as u64).wrapping_add(14848), 4);
	{ let v: R<4> = cat_w(v39, R([vdupq_n_u32(0); 2])); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v57 = fla((fp as u64).wrapping_add(15104), 4);
	{ let v: R<4> = cat_w(v41, R([vdupq_n_u32(0); 2])); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v60 = fla((fp as u64).wrapping_add(15360), 4);
	{ let v: R<4> = cat_w(v37, R([vdupq_n_u32(0); 2])); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v63 = fla((fp as u64).wrapping_add(15616), 4);
	{ let v: R<4> = cat_w(v43, R([vdupq_n_u32(0); 2])); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v67 = 0u32;
	'l4: loop {
		v69 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
		v70 = lo::<2, 4>(v69);
		v72 = ((v67 as u64)).wrapping_mul(8u64);
		v95 = v72.wrapping_shl(5u64 as u32);
		v74 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336).wrapping_add((v95 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336).wrapping_add((v95 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
		v75 = add_r(v70, splat(40u32 as u32));
		v77 = i2f8743990bd31510(cx, fp.wrapping_add(18944), v1, a3, v75, a4, v67, v74);
		v78 = any(&v1);
		if v78 {
			v80 = v67.wrapping_add(1u32);
			if v78 {
				if ((v80 < 6u32)) {
					v67 = v80;
					continue 'l4;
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

