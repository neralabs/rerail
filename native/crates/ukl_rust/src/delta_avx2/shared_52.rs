//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia926d14e019e7cfd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) {
	let mut v12: R<1>;
	let mut v35: R<1>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v76: bool;
	let mut v77: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v104: u32;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: u64;
	let mut v112: u64;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v118: u64;
	let mut v126: u64;
	let mut v129: u64;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v169: u32;
	let mut v173: R<1>;
	let mut v134: u32;
	let mut v136: u64;
	let mut v145: i64;
	let mut v156: u32;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v177: bool;
	let mut v182: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v194: u32;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v228: R<1>;
	let mut v229: u32;
	let mut v230: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v208: u64;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v231: bool;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v237: bool;
	let mut v233: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v240: u32;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v253: u32;
	let mut v471: bool;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v300: u64;
	let mut v302: u64;
	let mut v303: bool;
	let mut v296: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v264: u64;
	let mut v268: u64;
	let mut v311: u32;
	let mut v307: u64;
	let mut v309: u32;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v273: i64;
	let mut v274: u64;
	let mut v275: u64;
	let mut v279: u64;
	let mut v281: i64;
	let mut v287: R<2>;
	let mut v288: R<1>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v455: u32;
	let mut v313: R<1>;
	let mut v314: u32;
	let mut v315: R<1>;
	let mut v316: u64;
	let mut v318: u32;
	let mut v320: u32;
	let mut v321: bool;
	let mut v328: bool;
	let mut v330: bool;
	let mut v335: u32;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v343: u32;
	let mut v345: R<1>;
	let mut v348: R<1>;
	let mut v341: R<1>;
	let mut v332: R<1>;
	let mut v349: R<1>;
	let mut v333: R<1>;
	let mut v351: R<1>;
	let mut v352: u32;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v365: u32;
	let mut v366: bool;
	let mut v356: R<1>;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v357: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v401: R<1>;
	let mut v377: u64;
	let mut v381: u16;
	let mut v382: u32;
	let mut v384: u64;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v407: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v396: u32;
	let mut v447: u32;
	let mut v432: u32;
	let mut v418: R<2>;
	let mut v412: R<2>;
	let mut v413: u32;
	let mut v419: R<2>;
	let mut v426: u32;
	let mut v430: R<1>;
	let mut v414: i64;
	let mut v416: R<2>;
	let mut v438: u32;
	let mut v441: u32;
	v12 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v52 = (fp as u64).wrapping_add(512);
	v53 = (fp as u64).wrapping_add(17920);
	if9fb45c3361d9b6d(cx, fp.wrapping_add(9216), v12, a0, a1, v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(512), 80);
	v57 = (l64(v56)[first(&v12) & 7] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 80);
	v60 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v62 = (((v52.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v64 = (((v52.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
	v66 = (((v52.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v68 = (((v52.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v70 = (((v52.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v72 = (((v52.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v74 = (((v52.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v76 = ((((v52.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
	v77 = a0.wrapping_add(184u64);
	core::ptr::copy((v52 as u64) as *const u8, (v77 as u64) as *mut u8, 80);
	(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(a1);
	(((a0.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned(v72);
	v83 = a0.wrapping_add(328u64);
	(((v83 as u64)) as *mut u32).write_unaligned(v68);
	v85 = a0.wrapping_add(332u64);
	(((v85 as u64)) as *mut u32).write_unaligned(v70);
	v87 = a0.wrapping_add(320u64);
	(((v87 as u64)) as *mut u32).write_unaligned(2u32);
	if ((v70 == v68)) {
		return ;
	} else {
		'b7: {
			v92 = a0.wrapping_add(304u64);
			v93 = (((v92 as u64)) as *const u32).read_unaligned();
			if ((v93 == 0u32)) {
				v97 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
				if ((v97 == 4294967295u32)) {
					return ;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v76 {
			v104 = (((v92 as u64)) as *const u32).read_unaligned();
			if ((v104 == 0u32)) {
				return ;
			} else {
				'b17: {
					v111 = a0.wrapping_add(280u64);
					v112 = (((v111 as u64)) as *const u64).read_unaligned();
					if ((((((v112.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
						v118 = (((v111 as u64)) as *const u64).read_unaligned();
						v126 = (((v60.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(((((v118.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64))) as u64)) as *const u64).read_unaligned();
						v129 = v126;
						break 'b17;
					} else {
						v129 = 0u64;
						break 'b17;
					}
				}
				if ((v129 == 0u64)) {
					return ;
				} else {
					v134 = (((v60.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
					(((v87 as u64)) as *mut u32).write_unaligned(3u32);
					v136 = a0.wrapping_add(344u64);
					(((v136 as u64)) as *mut u64).write_unaligned(v129.wrapping_add(4u64.wrapping_mul((((v134 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64));
					v145 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(9216), v12, a0, 0u32);
					v156 = (((v60.wrapping_add(((v129.wrapping_add(((4u32.wrapping_mul(((((((((v145 as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v134))) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
					(((v83 as u64)) as *mut u32).write_unaligned(v156);
					(((v85 as u64)) as *mut u32).write_unaligned(0u32);
					return ;
				}
			}
		} else {
			'b16: {
				v107 = (((v92 as u64)) as *const u32).read_unaligned();
				v108 = (v107 != 0u32);
				if v108 {
					v160 = i24142b5009ba775c(cx, fp.wrapping_add(9216), v12, a0, a1);
					v161 = ceq_r(v160, R([vdupq_n_u32(0); 1]));
					v164 = v161;
					break 'b16;
				} else {
					v164 = splat(if v108 { u32::MAX } else { 0 });
					break 'b16;
				}
			}
			'b22: {
				v165 = v164;
				v166 = and_r(v12, v165);
				v167 = any(&v166);
				if v167 {
					v169 = (((v83 as u64)) as *const u32).read_unaligned();
					(((v85 as u64)) as *mut u32).write_unaligned(v169);
					v173 = v166;
					break 'b22;
				} else {
					v173 = v35;
					break 'b22;
				}
			}
			v174 = bic_r(v12, v173);
			v175 = any(&v174);
			if v175 {
				v177 = ibfaba0a10dcba461(cx, fp.wrapping_add(9216), v174, a0, v52);
				if v177 {
					return ;
				} else {
					if v175 {
						v182 = (((v92 as u64)) as *const u32).read_unaligned();
						if ((v182 == 0u32)) {
							return ;
						} else {
							if v175 {
								(v190, v191) = (v174, splat(0u32 as u32));
								'l33: loop {
									'b38: {
										v192 = any(&v190);
										if v192 {
											'b39: {
												v194 = (((v92 as u64)) as *const u32).read_unaligned();
												v195 = clt_r(v191, splat(v194 as u32));
												v197 = and_r(v195, clt_r(v191, splat(v74 as u32)));
												v198 = v197;
												v199 = and_r(v190, v198);
												v200 = any(&v199);
												if v200 {
													v205 = ld_u8((0u64.wrapping_add((v62 as u64))) as *const u8, ix_on(v199, v191), 1);
													v206 = v205;
													v208 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
													v215 = bsl_r(v199, ceq_r(v206, and_r((lo::<1, 2>(shrv64(splat64(v208 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v191), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v197);
													v218 = v215;
													break 'b39;
												} else {
													v218 = v197;
													break 'b39;
												}
											}
											v219 = v218;
											v220 = and_r(v190, v219);
											v221 = any(&v220);
											if v221 {
												v224 = bsl_r(v220, add_r(v191, splat(1u32 as u32)), v191);
												v225 = bic_r(v220, v173);
												(v190, v191) = (v225, v224);
												continue 'l33;
											} else {
												(v228, v229, v230) = (v174, 0u32, v173);
												break 'b38;
											}
										} else {
											(v228, v229, v230) = (v174, 0u32, v173);
											break 'b38;
										}
									}
									'l38: loop {
										'b46: {
											v231 = any(&v228);
											if v231 {
												'b47: {
													v237 = (v229 < 2u32);
													if v237 {
														v240 = (((v92 as u64)) as *const u32).read_unaligned();
														v242 = bsl_r(v228, clt_r(v191, splat(v240 as u32)), splat(if v237 { u32::MAX } else { 0 }));
														v245 = v242;
														break 'b47;
													} else {
														v245 = splat(if v237 { u32::MAX } else { 0 });
														break 'b47;
													}
												}
												v246 = v245;
												v247 = and_r(v228, v246);
												v248 = any(&v247);
												if v248 {
													'b73: {
														'b59: {
															if ((v229 == 1u32)) {
																v253 = (((v92 as u64)) as *const u32).read_unaligned();
																if ((v253 == 1u32)) {
																	if ((v64 != 0u64)) {
																		if ((v66 != 2u32)) {
																			v264 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																			v268 = i24d4a0b2da88f062(cx, fp.wrapping_add(9216), v247, v64, ((((v264.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
																			if ((v268 != 0u64)) {
																				v273 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(9216), v247, a0, 0u32);
																				v274 = (fp as u64).wrapping_add(6400);
																				v275 = (fp as u64).wrapping_add(10752);
																				i24d7ab316be6b100(cx, fp.wrapping_add(9216), v247, v268, v273, v274.wrapping_sub(v275));
																				(((v87 as u64)) as *mut u32).write_unaligned(5u32);
																				v279 = a0.wrapping_add(340u64);
																				v281 = (v268.wrapping_add(136u64) as i64);
																				(((v279 as u64)) as *mut u32).write_unaligned(((v281.wrapping_sub(((v64 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32)));
																				v287 = fla((fp as u64).wrapping_add(6400), 8);
																				v288 = ld_u32(((fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
																				(((v83 as u64)) as *mut u32).write_unaligned((words1(v288)[last(&v247)] as u32));
																				v290 = fla((fp as u64).wrapping_add(6404), 8);
																				v291 = ld_u32(((fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
																				(((v85 as u64)) as *mut u32).write_unaligned((words1(v291)[last(&v247)] as u32));
																				v293 = orr_r(v230, v247);
																				v296 = v293;
																				break 'b73;
																			} else {
																				break 'b59;
																			}
																		} else {
																			break 'b59;
																		}
																	} else {
																		break 'b59;
																	}
																} else {
																	break 'b59;
																}
															} else {
																break 'b59;
															}
														}
														if v248 {
															'b76: {
																v300 = (fp as u64).wrapping_add(9216);
																core::ptr::copy((v52 as u64) as *const u8, (v300 as u64) as *mut u8, 80);
																v302 = (fp as u64).wrapping_add(9280);
																v303 = ((((v302 as u64)) as *const u8).read_unaligned() != 0);
																if v303 {
																	v311 = 0u32;
																	break 'b76;
																} else {
																	v307 = (((v300 as u64)) as *const u64).read_unaligned();
																	v309 = (((v307.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v311 = v309;
																	break 'b76;
																}
															}
															if v248 {
																if ((0u32 < v311)) {
																	(v313, v314, v315) = (v247, 0u32, v230);
																	'l83: loop {
																		'b92: {
																			v316 = i5a998ee151fdff86(cx, fp.wrapping_add(9216), v313, v52, v314);
																			v318 = (((base_on(&v313, (v316.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
																			v320 = (((base_on(&v313, (v316.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
																			v321 = (v229 == 0u32);
																			if v321 {
																				'b90: {
																					v328 = (v320 == 2u32);
																					if v328 {
																						v335 = (((base_on(&v313, (v92 as u64)) as u64)) as *const u32).read_unaligned();
																						v337 = bsl_r(v313, splat(if ((v318 >= v335)) { u32::MAX } else { 0 }), splat(if v328 { u32::MAX } else { 0 }));
																						v340 = v337;
																						break 'b90;
																					} else {
																						v340 = splat(if v328 { u32::MAX } else { 0 });
																						break 'b90;
																					}
																				}
																				v341 = and_r(v340, splat(1));
																				v332 = v341;
																				break 'b92;
																			} else {
																				'b91: {
																					v330 = (v320 == 0u32);
																					if v330 {
																						v343 = (((base_on(&v313, (v92 as u64)) as u64)) as *const u32).read_unaligned();
																						v345 = bsl_r(v313, splat(if ((v318 == v343)) { u32::MAX } else { 0 }), splat(if v330 { u32::MAX } else { 0 }));
																						v348 = v345;
																						break 'b91;
																					} else {
																						v348 = splat(if v330 { u32::MAX } else { 0 });
																						break 'b91;
																					}
																				}
																				v349 = and_r(v348, splat(1));
																				v332 = v349;
																				break 'b92;
																			}
																		}
																		v333 = cne_r(v332, R([vdupq_n_u32(0); 1]));
																		(v351, v352, v353) = (v313, 0u32, v333);
																		'l93: loop {
																			'b98: {
																				v354 = any(&v351);
																				if v354 {
																					'b99: {
																						v365 = (((v92 as u64)) as *const u32).read_unaligned();
																						v366 = (v352 < v365);
																						if v366 {
																							v369 = bsl_r(v351, v353, splat(if v366 { u32::MAX } else { 0 }));
																							v372 = v369;
																							break 'b99;
																						} else {
																							v372 = splat(if v366 { u32::MAX } else { 0 });
																							break 'b99;
																						}
																					}
																					v373 = v372;
																					v374 = and_r(v351, v373);
																					v375 = any(&v374);
																					if v375 {
																						v377 = v316.wrapping_add(8u64);
																						v381 = (((v377.wrapping_add(((2u32.wrapping_mul(v352) as u64))) as u64)) as *const u16).read_unaligned();
																						v382 = (v381 as u32);
																						v384 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v391 = bsl_r(v374, splat(if ((v382 == ((((v384.wrapping_shr(((4u32.wrapping_mul(v352) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v353);
																						v392 = bic_r(v374, v315);
																						v393 = any(&v392);
																						if v393 {
																							v396 = v352.wrapping_add(1u32);
																							(v351, v352, v353) = (v392, v396, v391);
																							continue 'l93;
																						} else {
																							v356 = v391;
																							break 'b98;
																						}
																					} else {
																						v356 = v353;
																						break 'b98;
																					}
																				} else {
																					v356 = v353;
																					break 'b98;
																				}
																			}
																			'b106: {
																				v357 = bic_r(v313, v315);
																				v359 = ceq_r(v356, R([vdupq_n_u32(0); 1]));
																				v360 = and_r(v357, v359);
																				v361 = bic_r(v357, v360);
																				v362 = bic_r(v361, v315);
																				v363 = any(&v362);
																				if v363 {
																					if v321 {
																						(((v87 as u64)) as *mut u32).write_unaligned(4u32);
																						i066ec4d66285a103(cx, fp.wrapping_add(9216), v362, a0, splat64(v316 as u64));
																						v407 = orr_r(v315, v362);
																						v401 = v407;
																						break 'b106;
																					} else {
																						if v363 {
																							'b119: {
																								if v363 {
																									v432 = (((v92 as u64)) as *const u32).read_unaligned();
																									if ((0u32 < v432)) {
																										(v412, v413) = (splat64(2611923443488327891u64 as u64), 0u32);
																										'l122: loop {
																											v414 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(9216), v362, a0, v413);
																											v416 = i86097075667e1903(cx, fp.wrapping_add(9216), v362, v60, 0u32, v412, ((v414 as u64)));
																											if v363 {
																												v438 = v413.wrapping_add(1u32);
																												if v363 {
																													v441 = (((v92 as u64)) as *const u32).read_unaligned();
																													if ((v438 < v441)) {
																														(v412, v413) = (v416, v438);
																														continue 'l122;
																													} else {
																														v418 = v416;
																														break 'b119;
																													}
																												} else {
																													v418 = v416;
																													break 'b119;
																												}
																											} else {
																												v418 = v416;
																												break 'b119;
																											}
																										}
																									} else {
																										v418 = splat64(2611923443488327891u64 as u64);
																										break 'b119;
																									}
																								} else {
																									v418 = splat64(2611923443488327891u64 as u64);
																									break 'b119;
																								}
																							}
																							v419 = i25f7cfec9bbe502b(cx, fp.wrapping_add(9216), v362, v60, 0u32, v314, v418);
																							(((v87 as u64)) as *mut u32).write_unaligned(1u32);
																							(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v314);
																							(((v83 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v419, (32u64 as u32) % 64))))[last(&v362)] as u32));
																							v426 = (((v83 as u64)) as *const u32).read_unaligned();
																							(((v85 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v426 as u32), (lo::<1, 2>(v419))))[last(&v362)] as u32));
																							v430 = orr_r(v315, v362);
																							v401 = v430;
																							break 'b106;
																						} else {
																							v401 = v315;
																							break 'b106;
																						}
																					}
																				} else {
																					v401 = v315;
																					break 'b106;
																				}
																			}
																			v402 = bic_r(v313, v401);
																			v403 = any(&v402);
																			if v403 {
																				v447 = v314.wrapping_add(1u32);
																				if v403 {
																					if ((v447 < v311)) {
																						(v313, v314, v315) = (v402, v447, v401);
																						continue 'l83;
																					} else {
																						v296 = v401;
																						break 'b73;
																					}
																				} else {
																					v296 = v401;
																					break 'b73;
																				}
																			} else {
																				v296 = v401;
																				break 'b73;
																			}
																		}
																	}
																} else {
																	v296 = v230;
																	break 'b73;
																}
															} else {
																v296 = v230;
																break 'b73;
															}
														} else {
															v296 = v230;
															break 'b73;
														}
													}
													v297 = bic_r(v247, v296);
													v298 = any(&v297);
													if v298 {
														v455 = v229.wrapping_add(1u32);
														(v228, v229, v230) = (v297, v455, v296);
														continue 'l38;
													} else {
														v233 = v296;
														break 'b46;
													}
												} else {
													v233 = v230;
													break 'b46;
												}
											} else {
												v233 = v230;
												break 'b46;
											}
										}
										v234 = bic_r(v174, v233);
										v235 = any(&v234);
										if v235 {
											v459 = ceq_r(v191, splat(0u32 as u32));
											v460 = and_r(v234, v459);
											v461 = orr_r(v233, v460);
											v462 = bic_r(v234, v461);
											v463 = any(&v462);
											if v463 {
												(v468, v469, v470) = (v462, splat(v68 as u32), splat(v70 as u32));
												'l56: loop {
													'b68: {
														v471 = any(&v468);
														if v471 {
															v479 = clt_r(v469, v470);
															v480 = and_r(v468, v479);
															v481 = any(&v480);
															if v481 {
																v485 = R([{ let r = 0usize; vshlq_u32(add_r(v469, v470).0[r], vdupq_n_s32(-1)) }]);
																v486 = i4710580829d1829c(cx, fp.wrapping_add(9216), v480, a0, v52, v485, v191);
																v488 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v486.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
																v489 = and_r(v480, v488);
																v490 = bic_r(v480, v488);
																v492 = bsl_r(v489, add_r(v485, splat(1u32 as u32)), v469);
																v493 = bsl_r(v490, v485, v470);
																v494 = bic_r(v480, v461);
																(v468, v469, v470) = (v494, v492, v493);
																continue 'l56;
															} else {
																break 'b68;
															}
														} else {
															break 'b68;
														}
													}
													(((v87 as u64)) as *mut u32).write_unaligned(0u32);
													(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words1(v191)[last(&v462)] as u32));
													(((v83 as u64)) as *mut u32).write_unaligned((words1(v469)[last(&v462)] as u32));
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
						}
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

/// `wv_xv`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia928de684b029e54(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v14: i64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v14 = 0i64;
		v16 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(264u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(268u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(272u64) as u64)) as *const u32).read_unaligned();
		v27 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a3)));
		v28 = add_r(a2, splat(v27 as u32));
		v31 = ldg_u32_o((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v0, v28), 1);
		v33 = ceq_r(v31, splat(1u32 as u32));
		v34 = and_r(v0, v33);
		v35 = any(&v34);
		if v35 {
			v37 = iaecd4f1e9fcbc110(cx, fp.wrapping_add(10752), v34, a0, a1, a3);
			v38 = i1718a9c1806b8f6a(cx, fp.wrapping_add(10752), v34, a0, v18, v20, v22, v24, v37);
			(v41, v42) = (v34, v38);
			break 'b3;
		} else {
			(v41, v42) = (v5, splat64(v14 as u64));
			break 'b3;
		}
	}
	'b6: {
		v43 = bic_r(v0, v41);
		v44 = any(&v43);
		if v44 {
			v46 = i3a73aed2dbb3a471(cx, fp.wrapping_add(10752), v43, a0, a1, v28);
			v47 = bsl_w(v43, v46, v42);
			v50 = v47;
			break 'b6;
		} else {
			v50 = v42;
			break 'b6;
		}
	}
	return v50;
}

/// `anti_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia97e5fb59e995292(cx: Cx) {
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
	ic226b5b92a9fbe20(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia98c45c8bbdb248c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ibe78dd4dfd13c9a5(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i7752a4a49a91a6a2(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `ic_data`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9a5453c250ede59(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i7250e5a171c370d9(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `consolidate_ranges_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9b46dd97dd63d83(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = iaf2ef6c0de94752a(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `anti_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9bfdc3a54fe401d(cx: Cx) {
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
	ic30cc225ff48ff89(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

