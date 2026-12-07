//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i980707431ace9856(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v12: R<2>;
	let mut v35: R<2>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: R<4>;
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
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v118: u64;
	let mut v126: u64;
	let mut v129: u64;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v169: u32;
	let mut v173: R<2>;
	let mut v134: u32;
	let mut v136: u64;
	let mut v145: i64;
	let mut v156: u32;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v177: bool;
	let mut v182: u32;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v194: u32;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v228: R<2>;
	let mut v229: u32;
	let mut v230: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: u64;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v231: bool;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v237: bool;
	let mut v233: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v240: u32;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v253: u32;
	let mut v471: bool;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v300: u64;
	let mut v302: u64;
	let mut v303: bool;
	let mut v296: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v264: u64;
	let mut v268: u64;
	let mut v311: u32;
	let mut v307: u64;
	let mut v309: u32;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v273: i64;
	let mut v274: u64;
	let mut v275: u64;
	let mut v279: u64;
	let mut v281: i64;
	let mut v287: R<4>;
	let mut v288: R<2>;
	let mut v290: R<4>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v455: u32;
	let mut v313: R<2>;
	let mut v314: u32;
	let mut v315: R<2>;
	let mut v316: u64;
	let mut v318: u32;
	let mut v320: u32;
	let mut v321: bool;
	let mut v328: bool;
	let mut v330: bool;
	let mut v335: u32;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v343: u32;
	let mut v345: R<2>;
	let mut v348: R<2>;
	let mut v341: R<2>;
	let mut v332: R<2>;
	let mut v349: R<2>;
	let mut v333: R<2>;
	let mut v351: R<2>;
	let mut v352: u32;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v365: u32;
	let mut v366: bool;
	let mut v356: R<2>;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v357: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v401: R<2>;
	let mut v377: u64;
	let mut v381: u16;
	let mut v382: u32;
	let mut v384: u64;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v407: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v396: u32;
	let mut v447: u32;
	let mut v432: u32;
	let mut v418: R<4>;
	let mut v412: R<4>;
	let mut v413: u32;
	let mut v419: R<4>;
	let mut v426: u32;
	let mut v430: R<2>;
	let mut v414: i64;
	let mut v416: R<4>;
	let mut v438: u32;
	let mut v441: u32;
	v12 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v52 = (fp as u64).wrapping_add(512);
	v53 = (fp as u64).wrapping_add(17920);
	i9591b123f5bacbfc(cx, fp.wrapping_add(9216), v12, a0, a1, v52.wrapping_sub(v53));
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
					v145 = ia48e139383c72acc(cx, fp.wrapping_add(9216), v12, a0, 0u32);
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
					v160 = i49411d98b60a5439(cx, fp.wrapping_add(9216), v12, a0, a1);
					v161 = ceq_r(v160, R([vdupq_n_u32(0); 2]));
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
				v177 = iec705407d1a8b82a(cx, fp.wrapping_add(9216), v174, a0, v52);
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
													v215 = bsl_r(v199, ceq_r(v206, and_r((lo::<2, 4>(shrv64(splat64(v208 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v191), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v197);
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
																			v268 = i11c2925552d746c7(cx, fp.wrapping_add(9216), v247, v64, ((((v264.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
																			if ((v268 != 0u64)) {
																				v273 = ia48e139383c72acc(cx, fp.wrapping_add(9216), v247, a0, 0u32);
																				v274 = (fp as u64).wrapping_add(6400);
																				v275 = (fp as u64).wrapping_add(10752);
																				i0c30dfd07df0244c(cx, fp.wrapping_add(9216), v247, v268, v273, v274.wrapping_sub(v275));
																				(((v87 as u64)) as *mut u32).write_unaligned(5u32);
																				v279 = a0.wrapping_add(340u64);
																				v281 = (v268.wrapping_add(136u64) as i64);
																				(((v279 as u64)) as *mut u32).write_unaligned(((v281.wrapping_sub(((v64 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32)));
																				v287 = fla((fp as u64).wrapping_add(6400), 8);
																				v288 = ld_u32(((fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
																				(((v83 as u64)) as *mut u32).write_unaligned((words2(v288)[last(&v247)] as u32));
																				v290 = fla((fp as u64).wrapping_add(6404), 8);
																				v291 = ld_u32(((fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
																				(((v85 as u64)) as *mut u32).write_unaligned((words2(v291)[last(&v247)] as u32));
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
																			v316 = ia9a44d6e349543dd(cx, fp.wrapping_add(9216), v313, v52, v314);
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
																		v333 = cne_r(v332, R([vdupq_n_u32(0); 2]));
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
																				v359 = ceq_r(v356, R([vdupq_n_u32(0); 2]));
																				v360 = and_r(v357, v359);
																				v361 = bic_r(v357, v360);
																				v362 = bic_r(v361, v315);
																				v363 = any(&v362);
																				if v363 {
																					if v321 {
																						(((v87 as u64)) as *mut u32).write_unaligned(4u32);
																						ife751c754f9d344d(cx, fp.wrapping_add(9216), v362, a0, splat64(v316 as u64));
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
																											v414 = ia48e139383c72acc(cx, fp.wrapping_add(9216), v362, a0, v413);
																											v416 = icb712607ec6cc54d(cx, fp.wrapping_add(9216), v362, v60, 0u32, v412, ((v414 as u64)));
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
																							v419 = i1db2e76031f47c24(cx, fp.wrapping_add(9216), v362, v60, 0u32, v314, v418);
																							(((v87 as u64)) as *mut u32).write_unaligned(1u32);
																							(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v314);
																							(((v83 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(shr64(v419, (32u64 as u32) % 64))))[last(&v362)] as u32));
																							v426 = (((v83 as u64)) as *const u32).read_unaligned();
																							(((v85 as u64)) as *mut u32).write_unaligned((words2(add_r(splat(v426 as u32), (lo::<2, 4>(v419))))[last(&v362)] as u32));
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
																v485 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v469, v470).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																v486 = i7e4781592580764e(cx, fp.wrapping_add(9216), v480, a0, v52, v485, v191);
																v488 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v486.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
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
													(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words2(v191)[last(&v462)] as u32));
													(((v83 as u64)) as *mut u32).write_unaligned((words2(v469)[last(&v462)] as u32));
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

/// `clif_bloom_may`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i98337874f3e9559a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64_o(add64(a0, cat_w(add_r(v52, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) })), R([vdupq_n_u32(0); 2]))), v30);
				v58 = i0aa9b9a17c68c4e9(cx, fp.wrapping_add(7680), v30, a0, a1, a2);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = i78011a369977b97f(cx, fp.wrapping_add(0), v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `probe_may`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i984f4796ed140adc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: bool;
	let mut v63: bool;
	let mut v66: bool;
	let mut v67: bool;
	let mut v93: bool;
	let mut v69: u32;
	let mut v87: bool;
	let mut v74: u8;
	let mut v75: u32;
	let mut v77: u64;
	let mut v83: bool;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v97: u32;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v111: bool;
	let mut v100: bool;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: i64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v103: bool;
	let mut v106: bool;
	let mut v162: u32;
	let mut v126: i64;
	let mut v143: u32;
	let mut v139: u64;
	let mut v127: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v140: u64;
	let mut v141: i64;
	let mut v158: bool;
	let mut v159: R<2>;
	let mut v135: i64;
	let mut v137: u64;
	let mut v149: u32;
	let mut v152: u32;
	'b4: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v22 = false;
		v23 = if4d177b29973b08b(cx, fp.wrapping_add(4096), v8, a0, a1);
		v24 = v23.wrapping_add(432u64);
		v26 = (((v24.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31) = (0u32, v12, v22);
			'l3: loop {
				'b7: {
					v33 = 64u32.wrapping_add(v29.wrapping_mul(16u32));
					v37 = (((v24.wrapping_add(((v33.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v42 = (((v23.wrapping_add(((400u32.wrapping_add(8u32.wrapping_mul(v29)) as u64))) as u64)) as *const u64).read_unaligned();
					v45 = (((v24.wrapping_add(((v33 as u64))) as u64)) as *const u32).read_unaligned();
					v47 = (((v45 & 16u32)) != 0u32);
					if v47 {
						v57 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
						v58 = (v37 == v57);
						v61 = v58;
						break 'b7;
					} else {
						v61 = v47;
						break 'b7;
					}
				}
				'b10: {
					if v61 {
						v63 = (v42 != 0u64);
						v66 = v63;
						break 'b10;
					} else {
						v66 = v61;
						break 'b10;
					}
				}
				'b13: {
					v67 = (0u32 < v37);
					if v67 {
						v93 = v66;
						break 'b13;
					} else {
						v93 = v67;
						break 'b13;
					}
				}
				'b17: {
					if v93 {
						v69 = 0u32;
						'l16: loop {
							v74 = (((v24.wrapping_add(((v33.wrapping_add(8u32).wrapping_add(v69) as u64))) as u64)) as *const u8).read_unaligned();
							v75 = (v74 as u32);
							v77 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
							v83 = (v75 == ((((v77.wrapping_shr(((4u32.wrapping_mul(v69) as u64)) as u32) as u32)) & 15u32)));
							v84 = bic_r(v8, v30);
							v85 = any(&v84);
							if v85 {
								v97 = v69.wrapping_add(1u32);
								if v85 {
									'b33: {
										v100 = (v97 < v37);
										if v100 {
											v103 = if any(&v84) { v83 } else { v100 };
											v106 = v103;
											break 'b33;
										} else {
											v106 = v100;
											break 'b33;
										}
									}
									if v106 {
										v69 = v97;
										continue 'l16;
									} else {
										v87 = v83;
										break 'b17;
									}
								} else {
									v87 = v83;
									break 'b17;
								}
							} else {
								v87 = v83;
								break 'b17;
							}
						}
					} else {
						v87 = v66;
						break 'b17;
					}
				}
				'b24: {
					v88 = bic_r(v8, v30);
					if ((!v87)) {
						(v113, v114) = (v30, v31);
						break 'b24;
					} else {
						v111 = any(&v88);
						if v111 {
							'b38: {
								v118 = ia48e139383c72acc(cx, fp.wrapping_add(4096), v88, a0, 0u32);
								v119 = a0.wrapping_add(304u64);
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								if ((v120 > 1u32)) {
									'b45: {
										if v111 {
											v143 = (((v119 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v143)) {
												(v133, v134) = (2611923443488327891u64, 0u32);
												'l48: loop {
													v135 = ia48e139383c72acc(cx, fp.wrapping_add(4096), v88, a0, v134);
													v137 = id83468113ef9772d(cx, fp.wrapping_add(4096), v88, 0u64, 0u32, v133, ((v135 as u64)));
													if v111 {
														v149 = v134.wrapping_add(1u32);
														if v111 {
															v152 = (((v119 as u64)) as *const u32).read_unaligned();
															if ((v149 < v152)) {
																(v133, v134) = (v137, v149);
																continue 'l48;
															} else {
																v139 = v137;
																break 'b45;
															}
														} else {
															v139 = v137;
															break 'b45;
														}
													} else {
														v139 = v137;
														break 'b45;
													}
												}
											} else {
												v139 = 2611923443488327891u64;
												break 'b45;
											}
										} else {
											v139 = 2611923443488327891u64;
											break 'b45;
										}
									}
									v140 = id83468113ef9772d(cx, fp.wrapping_add(4096), v88, 0u64, 0u32, v139, 24301u64);
									v141 = (v140 as i64);
									v126 = v141;
									break 'b38;
								} else {
									v126 = v118;
									break 'b38;
								}
							}
							v127 = (v42 as u32);
							v129 = i47232ea4154443f0(cx, fp.wrapping_add(4096), v88, 0u64, 0u32, ((v126 as u64)));
							v130 = iec1a53427ae64bce(cx, fp.wrapping_add(4096), v88, v23, v127, v129);
							if ((v130 == 0u32)) {
								v158 = if any(&v88) { false } else { v31 };
								v159 = orr_r(v30, v88);
								(v113, v114) = (v159, v158);
								break 'b24;
							} else {
								(v113, v114) = (v30, v31);
								break 'b24;
							}
						} else {
							(v113, v114) = (v30, v31);
							break 'b24;
						}
					}
				}
				v115 = bic_r(v8, v113);
				v116 = any(&v115);
				if v116 {
					v162 = v29.wrapping_add(1u32);
					if v116 {
						if ((v162 < v26)) {
							(v29, v30, v31) = (v162, v113, v114);
							continue 'l3;
						} else {
							(v49, v50) = (v113, v114);
							break 'b4;
						}
					} else {
						(v49, v50) = (v113, v114);
						break 'b4;
					}
				} else {
					(v49, v50) = (v113, v114);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v12, v22);
			break 'b4;
		}
	}
	v51 = bic_r(v8, v49);
	return (if any(&v51) { true } else { v50 });
}

/// `ch_kf`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i986ebc883e2f4455(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u64) {
	let mut v0: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: R<4>;
	let mut v48: u32;
	let mut v46: u32;
	let mut v54: u32;
	let mut v52: u32;
	let mut v60: u32;
	let mut v58: u32;
	let mut v66: u32;
	let mut v64: u32;
	let mut v72: u32;
	let mut v70: u32;
	let mut v78: u32;
	let mut v76: u32;
	let mut v84: u32;
	let mut v82: u32;
	let mut v90: u32;
	let mut v88: u32;
	let mut v96: u32;
	let mut v94: u32;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	'b3: {
		v0 = k;
		v24 = (((a1 as u64)) as *const u64).read_unaligned();
		v26 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v32 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v40 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v41 = fla((fp as u64).wrapping_add(7936), 216);
		cpy(at((fp as u64).wrapping_add(7936), iota(0), 216), l64(a0), &v0, 176);
		if ((v24 == 18446744073709551615u64)) {
			v48 = 4294967295u32;
			break 'b3;
		} else {
			v46 = (v24 as u32);
			v48 = v46;
			break 'b3;
		}
	}
	'b6: {
		if ((v26 == 18446744073709551615u64)) {
			v54 = 4294967295u32;
			break 'b6;
		} else {
			v52 = (v26 as u32);
			v54 = v52;
			break 'b6;
		}
	}
	'b9: {
		if ((v28 == 18446744073709551615u64)) {
			v60 = 4294967295u32;
			break 'b9;
		} else {
			v58 = (v28 as u32);
			v60 = v58;
			break 'b9;
		}
	}
	'b12: {
		if ((v30 == 18446744073709551615u64)) {
			v66 = 4294967295u32;
			break 'b12;
		} else {
			v64 = (v30 as u32);
			v66 = v64;
			break 'b12;
		}
	}
	'b15: {
		if ((v32 == 18446744073709551615u64)) {
			v72 = 4294967295u32;
			break 'b15;
		} else {
			v70 = (v32 as u32);
			v72 = v70;
			break 'b15;
		}
	}
	'b18: {
		if ((v34 == 18446744073709551615u64)) {
			v78 = 4294967295u32;
			break 'b18;
		} else {
			v76 = (v34 as u32);
			v78 = v76;
			break 'b18;
		}
	}
	'b21: {
		if ((v36 == 18446744073709551615u64)) {
			v84 = 4294967295u32;
			break 'b21;
		} else {
			v82 = (v36 as u32);
			v84 = v82;
			break 'b21;
		}
	}
	'b24: {
		if ((v38 == 18446744073709551615u64)) {
			v90 = 4294967295u32;
			break 'b24;
		} else {
			v88 = (v38 as u32);
			v90 = v88;
			break 'b24;
		}
	}
	'b27: {
		if ((v40 == 18446744073709551615u64)) {
			v96 = 4294967295u32;
			break 'b27;
		} else {
			v94 = (v40 as u32);
			v96 = v94;
			break 'b27;
		}
	}
	v97 = fla((fp as u64).wrapping_add(14848), 216);
	v98 = add64(splat64(a2 as u64), v97);
	v99 = add64(v98, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 216), at((fp as u64).wrapping_add(7936).wrapping_add(0u64), iota(0), 216), &v0, 176);
	stj_u32(v0, splat(v48 as u32), |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v54 as u32), |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(180u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v60 as u32), |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v66 as u32), |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(188u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v72 as u32), |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v78 as u32), |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(196u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v84 as u32), |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v90 as u32), |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v96 as u32), |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	return ;
}

/// `merge_enckeys_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9872f184e4e672d6(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(56832), v6, v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7936), 176);
	v54 = (l64(v53)[first(&v6) & 7] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = ia215259217eebe44(cx, fp.wrapping_add(56832), v6, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i6506bd37c82c5674(cx, fp.wrapping_add(56832), v6, v56);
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
				i6109f43b296b50a5(cx, fp.wrapping_add(56832), v99, v49, v64, v67, false, v103.wrapping_sub(v104));
				v108 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = v64.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v99, v49, v110);
				v112 = (fp as u64).wrapping_add(33792);
				v113 = (fp as u64).wrapping_add(59904);
				id1eaa9e3d22215b1(cx, fp.wrapping_add(56832), v99, v111, v108, v112.wrapping_sub(v113));
				v116 = (((v109 as u64)) as *const u32).read_unaligned();
				v117 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v99, v49, v116);
				v119 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v120 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v99, v49, v119);
				v121 = fla((fp as u64).wrapping_add(33792), 64);
				v122 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v99, 64);
				v124 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v126 = lda_u32_o(add64(v124, splat64(4u64 as u64)), v99);
				v127 = (fp as u64).wrapping_add(38144);
				v128 = (fp as u64).wrapping_add(70656);
				i5034a73bdd5b3a4e(cx, fp.wrapping_add(56832), v99, splat64(v120 as u64), v102, v126, v127.wrapping_sub(v128));
				v131 = fla((fp as u64).wrapping_add(38144), 104);
				v132 = fla((fp as u64).wrapping_add(44800), 360);
				v133 = (fp as u64).wrapping_add(44800);
				v134 = (fp as u64).wrapping_add(89088);
				ic9d572c7ce1f165f(cx, fp.wrapping_add(56832), v99, v102, v121, splat64(v117 as u64), v131, v133.wrapping_sub(v134));
				i09a49fd395d30edd(cx, fp.wrapping_add(56832), v99, v132, v90);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `ch_term`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9910cc37220dda8a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v98: R<4>;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: R<4>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	'b3: {
		v1 = k;
		v98 = fla((fp as u64).wrapping_add(0), 4);
		v99 = (fp as u64).wrapping_add(0);
		v100 = a3.wrapping_sub(v99);
		v101 = add64(v98, splat64(v100 as u64));
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v20 = add64(a0, splat64(188u64 as u64));
		v21 = lda_u32(v20, v1);
		v22 = (words2(v21)[first(&v1) & 7] as u32);
		v23 = ib1a6b2a12d78ac5e(cx, fp.wrapping_add(8704), v1, a0, v22, a1, a2);
		v25 = cne_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v1, v25);
		v27 = any(&v26);
		if v27 {
			v29 = lda_u32(v20, v26);
			v30 = i92a77de643c91a0a(cx, fp.wrapping_add(8704), v26, a0, v29, v23, splat(2u32 as u32));
			{ let v: R<4> = v30; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v26, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v26, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			(v34, v35) = (v26, 1u32);
			break 'b3;
		} else {
			(v34, v35) = (v8, v11);
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = add64(a0, splat64(192u64 as u64));
				v40 = lda_u32(v39, v36);
				v41 = (words2(v40)[first(&v36) & 7] as u32);
				v42 = ib1a6b2a12d78ac5e(cx, fp.wrapping_add(8704), v36, a0, v41, a1, a2);
				v44 = cne_r(v42, splat(4294967295u32 as u32));
				v45 = and_r(v36, v44);
				v46 = any(&v45);
				if v46 {
					v51 = lda_u32(v39, v45);
					v52 = i92a77de643c91a0a(cx, fp.wrapping_add(8704), v45, a0, v51, v42, splat(2u32 as u32));
					{ let v: R<4> = v52; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v45, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v45, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v54 = bsl_r(v45, splat(4u32 as u32), splat(v35 as u32));
					v55 = orr_r(v34, v45);
					(v58, v59) = (v55, v54);
					break 'b9;
				} else {
					(v58, v59) = (v34, splat(v35 as u32));
					break 'b9;
				}
			}
			v60 = bic_r(v36, v58);
			v61 = any(&v60);
			if v61 {
				'b14: {
					v63 = add64(a0, splat64(196u64 as u64));
					v64 = lda_u32(v63, v60);
					v65 = (words2(v64)[first(&v60) & 7] as u32);
					v66 = ib1a6b2a12d78ac5e(cx, fp.wrapping_add(8704), v60, a0, v65, a1, a2);
					v68 = cne_r(v66, splat(4294967295u32 as u32));
					v69 = and_r(v60, v68);
					v70 = any(&v69);
					if v70 {
						v73 = lda_u32(v63, v69);
						v74 = i92a77de643c91a0a(cx, fp.wrapping_add(8704), v69, a0, v73, v66, splat(2u32 as u32));
						{ let v: R<4> = v74; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v69, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v69, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v100 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v76 = bsl_r(v69, splat(5u32 as u32), v59);
						v77 = orr_r(v58, v69);
						(v80, v81) = (v77, v76);
						break 'b14;
					} else {
						(v80, v81) = (v58, v59);
						break 'b14;
					}
				}
				v82 = bic_r(v60, v80);
				v83 = any(&v82);
				if v83 {
					v86 = lda_u32(add64(a0, splat64(200u64 as u64)), v82);
					v87 = (words2(v86)[first(&v82) & 7] as u32);
					v88 = ib1a6b2a12d78ac5e(cx, fp.wrapping_add(8704), v82, a0, v87, a1, a2);
					v90 = cne_r(v88, splat(4294967295u32 as u32));
					v91 = and_r(v82, v90);
					v92 = bsl_r(v91, splat(6u32 as u32), v81);
					v93 = orr_r(v80, v91);
					v94 = bic_r(v82, v93);
					v95 = bsl_r(v94, splat(0u32 as u32), v92);
					v49 = v95;
					break 'b8;
				} else {
					v49 = v81;
					break 'b8;
				}
			} else {
				v49 = v59;
				break 'b8;
			}
		} else {
			v49 = splat(v35 as u32);
			break 'b8;
		}
	}
	return v49;
}

/// `rl_find`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i99181a855574700e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v18: R<2>;
	let mut v44: u64;
	let mut v45: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v51: u32;
	let mut v54: u32;
	'b5: {
		v1 = k;
		v11 = ceq_r(a1, splat(0u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b8: {
				if v14 {
					v44 = a0.wrapping_add(320u64);
					v45 = (((v44 as u64)) as *const u32).read_unaligned();
					if ((0u32 < v45)) {
						(v20, v21, v22, v23) = (v13, 0u32, splat(4294967295u32 as u32), v12);
						'l9: loop {
							v30 = (((base_on(&v20, (a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v32 = ceq_r(splat(v30 as u32), a1);
							v33 = and_r(v20, v32);
							v34 = bsl_r(v33, splat(v21 as u32), v22);
							v35 = orr_r(v23, v33);
							v36 = bic_r(v20, v35);
							v37 = any(&v36);
							if v37 {
								v51 = v21.wrapping_add(1u32);
								if v37 {
									v54 = (((v44 as u64)) as *const u32).read_unaligned();
									if ((v51 < v54)) {
										(v20, v21, v22, v23) = (v36, v51, v34, v35);
										continue 'l9;
									} else {
										(v39, v40) = (v35, v34);
										break 'b8;
									}
								} else {
									(v39, v40) = (v35, v34);
									break 'b8;
								}
							} else {
								(v39, v40) = (v35, v34);
								break 'b8;
							}
						}
					} else {
						(v39, v40) = (v12, splat(4294967295u32 as u32));
						break 'b8;
					}
				} else {
					(v39, v40) = (v12, splat(4294967295u32 as u32));
					break 'b8;
				}
			}
			v41 = bic_r(v13, v39);
			v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
			v18 = v42;
			break 'b5;
		} else {
			v18 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v18;
}

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i99209c886fd4fe62(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v10: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: R<4>;
	let mut v69: u64;
	let mut v72: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v120: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v136: u32;
	let mut v144: u32;
	let mut v139: u32;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v157: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: u32;
	let mut v185: u32;
	let mut v189: u32;
	let mut v171: u32;
	let mut v197: u32;
	let mut v192: u32;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v210: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u64;
	let mut v232: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v236: u32;
	let mut v238: u32;
	let mut v242: u32;
	let mut v224: u32;
	let mut v250: u32;
	let mut v245: u32;
	let mut v252: u32;
	let mut v253: u64;
	let mut v254: u32;
	let mut v257: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v263: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v272: u64;
	let mut v285: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v289: u32;
	let mut v291: u32;
	let mut v295: u32;
	let mut v277: u32;
	let mut v303: u32;
	let mut v298: u32;
	let mut v305: u32;
	let mut v306: u64;
	let mut v307: u32;
	let mut v310: u64;
	let mut v311: u32;
	let mut v312: u64;
	let mut v316: u32;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v323: u64;
	let mut v325: u64;
	let mut v338: u64;
	let mut v339: u32;
	let mut v340: u64;
	let mut v342: u32;
	let mut v344: u32;
	let mut v348: u32;
	let mut v330: u32;
	let mut v356: u32;
	let mut v351: u32;
	let mut v358: u32;
	let mut v359: u64;
	let mut v360: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v369: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v375: u32;
	let mut v376: u64;
	let mut v378: u64;
	let mut v391: u64;
	let mut v392: u32;
	let mut v393: u64;
	let mut v395: u32;
	let mut v397: u32;
	let mut v401: u32;
	let mut v383: u32;
	let mut v409: u32;
	let mut v404: u32;
	let mut v411: u32;
	let mut v412: u64;
	let mut v413: u32;
	let mut v416: u64;
	let mut v417: u32;
	let mut v418: u64;
	let mut v422: u32;
	let mut v425: u64;
	let mut v426: u32;
	let mut v427: u64;
	let mut v428: u32;
	let mut v429: u64;
	let mut v431: u64;
	let mut v444: u64;
	let mut v445: u32;
	let mut v446: u64;
	let mut v448: u32;
	let mut v450: u32;
	let mut v454: u32;
	let mut v436: u32;
	let mut v462: u32;
	let mut v457: u32;
	let mut v464: u32;
	let mut v465: u64;
	let mut v466: u32;
	let mut v469: u64;
	let mut v470: u32;
	let mut v471: u64;
	let mut v475: u32;
	let mut v478: u64;
	let mut v479: u32;
	let mut v480: u64;
	let mut v481: u32;
	let mut v482: u64;
	let mut v484: u64;
	let mut v497: u64;
	let mut v498: u32;
	let mut v499: u64;
	let mut v501: u32;
	let mut v503: u32;
	let mut v507: u32;
	let mut v489: u32;
	let mut v510: u32;
	let mut v512: u32;
	let mut v513: u64;
	let mut v514: u32;
	let mut v517: u64;
	let mut v518: u32;
	let mut v519: u64;
	let mut v523: u32;
	let mut v526: u64;
	let mut v527: u32;
	let mut v528: u64;
	let mut v529: u32;
	let mut v530: u64;
	let mut v532: u64;
	let mut v537: u32;
	v10 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(37888);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20992), v10, v64.wrapping_sub(v65));
	v68 = fla((fp as u64).wrapping_add(7936), 176);
	v69 = (l64(v68)[first(&v10) & 7] as u64);
	core::ptr::copy((v69 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v72 = (((v64.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v73 = ia215259217eebe44(cx, fp.wrapping_add(20992), v10, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = i6506bd37c82c5674(cx, fp.wrapping_add(20992), v10, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v62) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v107 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v112 = (((v91.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v107, splat(v112 as u32));
			v115 = and_r(v10, v114);
			v116 = bic_r(v10, v115);
			v117 = any(&v116);
			if v117 {
				'b14: {
					v119 = v84.wrapping_add(16u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v120.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v126 = v81.wrapping_add(0u64);
							v127 = (((v126 as u64)) as *const u32).read_unaligned();
							v128 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v127);
							v130 = (((v128.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v132 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v136 = v130.wrapping_add(128u32.wrapping_mul(v132.wrapping_mul(8u32).wrapping_add(0u32)));
							if v117 {
								v144 = 0u32;
								'l15: loop {
									v146 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
									v147 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v146);
									v148 = 4u32.wrapping_mul(v144);
									v151 = v147.wrapping_add(((344u32.wrapping_add(v148) as u64)));
									v152 = (((v126 as u64)) as *const u32).read_unaligned();
									v153 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v152);
									v157 = (((v153.wrapping_add(((v136.wrapping_add(v148) as u64))) as u64)) as *const u32).read_unaligned();
									(((v151 as u64)) as *mut u32).write_unaligned(v157);
									if v117 {
										v171 = v144.wrapping_add(1u32);
										if v117 {
											if ((v171 < 32u32)) {
												v144 = v171;
												continue 'l15;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						}
						v160 = v81.wrapping_add(8u64);
						v161 = (((v160 as u64)) as *const u32).read_unaligned();
						v162 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v161);
						v163 = (((v160 as u64)) as *const u32).read_unaligned();
						v164 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v116, v72, v163);
						v166 = (((v164.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v116, v162, v166);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v139 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v139.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v179 = v81.wrapping_add(0u64);
							v180 = (((v179 as u64)) as *const u32).read_unaligned();
							v181 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v180);
							v183 = (((v181.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v185 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v189 = v183.wrapping_add(128u32.wrapping_mul(v185.wrapping_mul(8u32).wrapping_add(1u32)));
							if v117 {
								v197 = 0u32;
								'l26: loop {
									v199 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v200 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v199);
									v201 = 4u32.wrapping_mul(v197);
									v204 = v200.wrapping_add(((344u32.wrapping_add(v201) as u64)));
									v205 = (((v179 as u64)) as *const u32).read_unaligned();
									v206 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v205);
									v210 = (((v206.wrapping_add(((v189.wrapping_add(v201) as u64))) as u64)) as *const u32).read_unaligned();
									(((v204 as u64)) as *mut u32).write_unaligned(v210);
									if v117 {
										v224 = v197.wrapping_add(1u32);
										if v117 {
											if ((v224 < 32u32)) {
												v197 = v224;
												continue 'l26;
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								}
							} else {
								break 'b27;
							}
						}
						v213 = v81.wrapping_add(12u64);
						v214 = (((v213 as u64)) as *const u32).read_unaligned();
						v215 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v214);
						v216 = (((v213 as u64)) as *const u32).read_unaligned();
						v217 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v116, v72, v216);
						v219 = (((v217.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v116, v215, v219);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v192 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v192.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v232 = v81.wrapping_add(0u64);
							v233 = (((v232 as u64)) as *const u32).read_unaligned();
							v234 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v233);
							v236 = (((v234.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v238 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v242 = v236.wrapping_add(128u32.wrapping_mul(v238.wrapping_mul(8u32).wrapping_add(2u32)));
							if v117 {
								v250 = 0u32;
								'l39: loop {
									v252 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v253 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v252);
									v254 = 4u32.wrapping_mul(v250);
									v257 = v253.wrapping_add(((344u32.wrapping_add(v254) as u64)));
									v258 = (((v232 as u64)) as *const u32).read_unaligned();
									v259 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v258);
									v263 = (((v259.wrapping_add(((v242.wrapping_add(v254) as u64))) as u64)) as *const u32).read_unaligned();
									(((v257 as u64)) as *mut u32).write_unaligned(v263);
									if v117 {
										v277 = v250.wrapping_add(1u32);
										if v117 {
											if ((v277 < 32u32)) {
												v250 = v277;
												continue 'l39;
											} else {
												break 'b40;
											}
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								}
							} else {
								break 'b40;
							}
						}
						v266 = v81.wrapping_add(16u64);
						v267 = (((v266 as u64)) as *const u32).read_unaligned();
						v268 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v267);
						v269 = (((v266 as u64)) as *const u32).read_unaligned();
						v270 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v116, v72, v269);
						v272 = (((v270.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v116, v268, v272);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v245 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v245.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v285 = v81.wrapping_add(0u64);
							v286 = (((v285 as u64)) as *const u32).read_unaligned();
							v287 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v286);
							v289 = (((v287.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v291 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v295 = v289.wrapping_add(128u32.wrapping_mul(v291.wrapping_mul(8u32).wrapping_add(3u32)));
							if v117 {
								v303 = 0u32;
								'l52: loop {
									v305 = (((v81.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v306 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v305);
									v307 = 4u32.wrapping_mul(v303);
									v310 = v306.wrapping_add(((344u32.wrapping_add(v307) as u64)));
									v311 = (((v285 as u64)) as *const u32).read_unaligned();
									v312 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v311);
									v316 = (((v312.wrapping_add(((v295.wrapping_add(v307) as u64))) as u64)) as *const u32).read_unaligned();
									(((v310 as u64)) as *mut u32).write_unaligned(v316);
									if v117 {
										v330 = v303.wrapping_add(1u32);
										if v117 {
											if ((v330 < 32u32)) {
												v303 = v330;
												continue 'l52;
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
							} else {
								break 'b53;
							}
						}
						v319 = v81.wrapping_add(20u64);
						v320 = (((v319 as u64)) as *const u32).read_unaligned();
						v321 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v320);
						v322 = (((v319 as u64)) as *const u32).read_unaligned();
						v323 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v116, v72, v322);
						v325 = (((v323.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v116, v321, v325);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v298 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v298.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v338 = v81.wrapping_add(0u64);
							v339 = (((v338 as u64)) as *const u32).read_unaligned();
							v340 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v339);
							v342 = (((v340.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v344 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v348 = v342.wrapping_add(128u32.wrapping_mul(v344.wrapping_mul(8u32).wrapping_add(4u32)));
							if v117 {
								v356 = 0u32;
								'l65: loop {
									v358 = (((v81.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v359 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v358);
									v360 = 4u32.wrapping_mul(v356);
									v363 = v359.wrapping_add(((344u32.wrapping_add(v360) as u64)));
									v364 = (((v338 as u64)) as *const u32).read_unaligned();
									v365 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v364);
									v369 = (((v365.wrapping_add(((v348.wrapping_add(v360) as u64))) as u64)) as *const u32).read_unaligned();
									(((v363 as u64)) as *mut u32).write_unaligned(v369);
									if v117 {
										v383 = v356.wrapping_add(1u32);
										if v117 {
											if ((v383 < 32u32)) {
												v356 = v383;
												continue 'l65;
											} else {
												break 'b66;
											}
										} else {
											break 'b66;
										}
									} else {
										break 'b66;
									}
								}
							} else {
								break 'b66;
							}
						}
						v372 = v81.wrapping_add(24u64);
						v373 = (((v372 as u64)) as *const u32).read_unaligned();
						v374 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v373);
						v375 = (((v372 as u64)) as *const u32).read_unaligned();
						v376 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v116, v72, v375);
						v378 = (((v376.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v116, v374, v378);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v351 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v351.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v391 = v81.wrapping_add(0u64);
							v392 = (((v391 as u64)) as *const u32).read_unaligned();
							v393 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v392);
							v395 = (((v393.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v397 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v401 = v395.wrapping_add(128u32.wrapping_mul(v397.wrapping_mul(8u32).wrapping_add(5u32)));
							if v117 {
								v409 = 0u32;
								'l78: loop {
									v411 = (((v81.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v412 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v411);
									v413 = 4u32.wrapping_mul(v409);
									v416 = v412.wrapping_add(((344u32.wrapping_add(v413) as u64)));
									v417 = (((v391 as u64)) as *const u32).read_unaligned();
									v418 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v417);
									v422 = (((v418.wrapping_add(((v401.wrapping_add(v413) as u64))) as u64)) as *const u32).read_unaligned();
									(((v416 as u64)) as *mut u32).write_unaligned(v422);
									if v117 {
										v436 = v409.wrapping_add(1u32);
										if v117 {
											if ((v436 < 32u32)) {
												v409 = v436;
												continue 'l78;
											} else {
												break 'b79;
											}
										} else {
											break 'b79;
										}
									} else {
										break 'b79;
									}
								}
							} else {
								break 'b79;
							}
						}
						v425 = v81.wrapping_add(28u64);
						v426 = (((v425 as u64)) as *const u32).read_unaligned();
						v427 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v426);
						v428 = (((v425 as u64)) as *const u32).read_unaligned();
						v429 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v116, v72, v428);
						v431 = (((v429.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v116, v427, v431);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v404 = (((v119 as u64)) as *const u32).read_unaligned();
					if ((((v404.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v444 = v81.wrapping_add(0u64);
							v445 = (((v444 as u64)) as *const u32).read_unaligned();
							v446 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v445);
							v448 = (((v446.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v450 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v454 = v448.wrapping_add(128u32.wrapping_mul(v450.wrapping_mul(8u32).wrapping_add(6u32)));
							if v117 {
								v462 = 0u32;
								'l91: loop {
									v464 = (((v81.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v465 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v464);
									v466 = 4u32.wrapping_mul(v462);
									v469 = v465.wrapping_add(((344u32.wrapping_add(v466) as u64)));
									v470 = (((v444 as u64)) as *const u32).read_unaligned();
									v471 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v470);
									v475 = (((v471.wrapping_add(((v454.wrapping_add(v466) as u64))) as u64)) as *const u32).read_unaligned();
									(((v469 as u64)) as *mut u32).write_unaligned(v475);
									if v117 {
										v489 = v462.wrapping_add(1u32);
										if v117 {
											if ((v489 < 32u32)) {
												v462 = v489;
												continue 'l91;
											} else {
												break 'b92;
											}
										} else {
											break 'b92;
										}
									} else {
										break 'b92;
									}
								}
							} else {
								break 'b92;
							}
						}
						v478 = v81.wrapping_add(32u64);
						v479 = (((v478 as u64)) as *const u32).read_unaligned();
						v480 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v479);
						v481 = (((v478 as u64)) as *const u32).read_unaligned();
						v482 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v116, v72, v481);
						v484 = (((v482.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v116, v480, v484);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v457 = (((v119 as u64)) as *const u32).read_unaligned();
				if ((((v457.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v497 = v81.wrapping_add(0u64);
						v498 = (((v497 as u64)) as *const u32).read_unaligned();
						v499 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v498);
						v501 = (((v499.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v503 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v507 = v501.wrapping_add(128u32.wrapping_mul(v503.wrapping_mul(8u32).wrapping_add(7u32)));
						if v117 {
							v510 = 0u32;
							'l103: loop {
								v512 = (((v81.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v513 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v512);
								v514 = 4u32.wrapping_mul(v510);
								v517 = v513.wrapping_add(((344u32.wrapping_add(v514) as u64)));
								v518 = (((v497 as u64)) as *const u32).read_unaligned();
								v519 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v518);
								v523 = (((v519.wrapping_add(((v507.wrapping_add(v514) as u64))) as u64)) as *const u32).read_unaligned();
								(((v517 as u64)) as *mut u32).write_unaligned(v523);
								if v117 {
									v537 = v510.wrapping_add(1u32);
									if v117 {
										if ((v537 < 32u32)) {
											v510 = v537;
											continue 'l103;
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
					}
					v526 = v81.wrapping_add(36u64);
					v527 = (((v526 as u64)) as *const u32).read_unaligned();
					v528 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v116, v64, v527);
					v529 = (((v526 as u64)) as *const u32).read_unaligned();
					v530 = i20da52abc35fd108(cx, fp.wrapping_add(20992), v116, v72, v529);
					v532 = (((v530.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2fbb0bc42e9d9057(cx, fp.wrapping_add(20992), v116, v528, v532);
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

/// `wv_rfits`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i99376b8dbc851570(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v18: bool;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v31: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: u32;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	(v23, v24, v25, v26) = (v2, 0u32, splat(if v18 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v27 = any(&v23);
			if v27 {
				v34 = add_r(a2, splat(8u32 as u32));
				v37 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v23, v34), 1);
				v39 = clt_r(splat(v24 as u32), v37);
				v40 = and_r(v23, v39);
				v41 = any(&v40);
				if v41 {
					'b9: {
						v46 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v24)));
						v47 = add_r(a2, splat(v46 as u32));
						v49 = add64(splat64(v21 as u64), cat_w(v47, R([vdupq_n_u32(0); 2])));
						v50 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v40, v47), 1);
						v52 = ceq_r(v50, splat(3u32 as u32));
						v53 = and_r(v40, v52);
						v54 = bic_r(v40, v52);
						v55 = any(&v53);
						if v55 {
							v58 = i16ac204cdd657e7e(cx, fp.wrapping_add(11264), v53, a3, a4, v24);
							v59 = add_r(v47, splat(4u32 as u32));
							v62 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v53, v59), 1);
							v65 = i51bde785418e9ecf(cx, fp.wrapping_add(11264), v53, a3, a4, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v62.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)));
							v67 = ne64(v58, v65);
							v68 = and_r(v53, v67);
							v69 = bsl_r(v68, splat(if false { u32::MAX } else { 0 }), v25);
							v70 = orr_r(v26, v68);
							(v73, v74) = (v69, v70);
							break 'b9;
						} else {
							(v73, v74) = (v25, v26);
							break 'b9;
						}
					}
					'b14: {
						v75 = any(&v54);
						if v75 {
							'b15: {
								v77 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v54, v47), 1);
								v78 = ceq_r(v77, splat(2u32 as u32));
								v80 = orr_r(v78, ceq_r(v77, splat(4u32 as u32)));
								v82 = orr_r(v80, ceq_r(v77, splat(5u32 as u32)));
								v83 = v82;
								v84 = and_r(v54, v83);
								v85 = any(&v84);
								if v85 {
									v93 = i16ac204cdd657e7e(cx, fp.wrapping_add(11264), v84, a3, a4, v24);
									v94 = i170192b05cbaed33(cx, fp.wrapping_add(11264), v84, a0, a1, v47);
									v96 = bsl_r(v84, ne64(v93, v94), v82);
									v99 = v96;
									break 'b15;
								} else {
									v99 = v82;
									break 'b15;
								}
							}
							v100 = v99;
							v101 = and_r(v54, v100);
							v102 = bsl_r(v101, splat(if false { u32::MAX } else { 0 }), v73);
							v103 = orr_r(v74, v101);
							(v88, v89) = (v103, v102);
							break 'b14;
						} else {
							(v88, v89) = (v74, v73);
							break 'b14;
						}
					}
					v90 = bic_r(v40, v88);
					v91 = any(&v90);
					if v91 {
						v105 = v24.wrapping_add(1u32);
						(v23, v24, v25, v26) = (v90, v105, v89, v88);
						continue 'l1;
					} else {
						(v29, v30) = (v88, v89);
						break 'b6;
					}
				} else {
					(v29, v30) = (v26, v25);
					break 'b6;
				}
			} else {
				(v29, v30) = (v26, v25);
				break 'b6;
			}
		}
		v31 = bic_r(v2, v29);
		return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
	}
}

/// `packed_col`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9948347530c41256(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v16: i64;
	let mut v18: R<2>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v29: R<4>;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v16 = (((32u32 & ((!7u32)))) as i64);
			v18 = lda_u32_o(add64(a0, splat64(32u64 as u64)), v3);
			v24 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v16 as u64), mul64(sx64(v18), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v27 = add64(v24, cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 2])));
			v31 = v27;
			break 'b3;
		} else {
			v29 = i0edadd52b1c73f77(cx, fp.wrapping_add(0), v3, v8, a1);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `part_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i99a8ab933c88b63e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v27: R<4>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	'b3: {
		v2 = k;
		v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a1 as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v16 == 4294967295u32)) {
			v27 = splat64((0i64 as i64) as u64);
			break 'b3;
		} else {
			v21 = add_r(splat(v14 as u32), mul_r(splat(4u32 as u32), a2));
			v24 = ldg_u32_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = id16302bb16d09a68(cx, fp.wrapping_add(10240), v2, a0, v24, v16);
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `merge_digests_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9a0aff0e7696ae5f(cx: Cx) {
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
	i6acc1ac77e471fe6(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_xfits`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9a181205c79679f3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v19: bool;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v35: bool;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v77: R<2>;
	let mut v80: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: u32;
	'b4: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v19 = false;
		v20 = (l64(a0)[first(&v2) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			(v31, v32, v33, v34) = (v2, 0u32, splat(if v19 { u32::MAX } else { 0 }), v9);
			'l3: loop {
				'b9: {
					v35 = any(&v31);
					if v35 {
						v42 = add64(a0, splat64(176u64 as u64));
						v43 = lda_u64(v42, v31);
						v47 = lda_u32(add64(v43, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v31);
						v49 = clt_r(splat(v32 as u32), v47);
						v50 = and_r(v31, v49);
						v51 = any(&v50);
						if v51 {
							'b12: {
								v57 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v32))) as u32));
								v58 = lda_u64(v42, v50);
								v61 = lda_u32(add64(v58, cat_w(v57, R([vdupq_n_u32(0); 2]))), v50);
								v63 = ceq_r(v61, splat(3u32 as u32));
								v64 = and_r(v50, v63);
								v65 = bic_r(v50, v63);
								v66 = any(&v64);
								if v66 {
									v69 = add64(a0, splat64(184u64 as u64));
									v70 = lda_u64(v69, v64);
									v71 = id0937034bcc2f897(cx, fp.wrapping_add(11264), v64, a0, v70, a3, a4, a5, splat(v32 as u32));
									v72 = lda_u64(v69, v64);
									v73 = lda_u64(v42, v64);
									v77 = lda_u32(add64(v73, cat_w(add_r(v57, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v64);
									v80 = id0937034bcc2f897(cx, fp.wrapping_add(11264), v64, a0, v72, a3, a4, a5, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v77.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)));
									v82 = ne64(v71, v80);
									v83 = and_r(v64, v82);
									v84 = bsl_r(v83, splat(if false { u32::MAX } else { 0 }), v33);
									v85 = orr_r(v34, v83);
									(v88, v89) = (v84, v85);
									break 'b12;
								} else {
									(v88, v89) = (v33, v34);
									break 'b12;
								}
							}
							'b17: {
								v90 = any(&v65);
								if v90 {
									'b18: {
										v92 = i1e12525aafe75e0e(cx, fp.wrapping_add(11264), v65, a0, a1, a2, v32);
										v93 = v92;
										v94 = and_r(v65, v93);
										v95 = any(&v94);
										if v95 {
											v104 = lda_u64(add64(a0, splat64(184u64 as u64)), v94);
											v105 = id0937034bcc2f897(cx, fp.wrapping_add(11264), v94, a0, v104, a3, a4, a5, splat(v32 as u32));
											v106 = ic6c32245e10489f0(cx, fp.wrapping_add(11264), v94, a0, a1, a2, v32);
											v108 = bsl_r(v94, ne64(v105, v106), v92);
											v111 = v108;
											break 'b18;
										} else {
											v111 = v92;
											break 'b18;
										}
									}
									v112 = v111;
									v113 = and_r(v65, v112);
									v114 = bsl_r(v113, splat(if false { u32::MAX } else { 0 }), v88);
									v115 = orr_r(v89, v113);
									(v98, v99) = (v115, v114);
									break 'b17;
								} else {
									(v98, v99) = (v89, v88);
									break 'b17;
								}
							}
							v100 = bic_r(v50, v98);
							v101 = any(&v100);
							if v101 {
								v117 = v32.wrapping_add(1u32);
								(v31, v32, v33, v34) = (v100, v117, v99, v98);
								continue 'l3;
							} else {
								(v37, v38) = (v98, v99);
								break 'b9;
							}
						} else {
							(v37, v38) = (v34, v33);
							break 'b9;
						}
					} else {
						(v37, v38) = (v34, v33);
						break 'b9;
					}
				}
				v39 = bic_r(v2, v37);
				v40 = bsl_r(v39, splat(if true { u32::MAX } else { 0 }), v38);
				v29 = v40;
				break 'b4;
			}
		} else {
			v27 = i59a9a199acca8306(cx, fp.wrapping_add(0), v2, v20, a1, a2, a3, a4, a5);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `merge_enc`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9a49628635e860ae(cx: Cx) {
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
	i31014b7b5441eaef(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `rr_counted`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9a50c5e3e27f6bdd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	'b3: {
		v0 = k;
		v7 = i89e65c43e9412e1c(cx, fp.wrapping_add(2048), v0, a0, a1);
		v10 = ceq_r(cne_r(and_r(v7, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = i89e65c43e9412e1c(cx, fp.wrapping_add(2048), v12, a0, a1);
			v18 = bsl_r(v12, clt_r(and_r(v15, splat(65535u32 as u32)), splat(51u32 as u32)), v10);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v10;
			break 'b3;
		}
	}
	return v21;
}

/// `seq_val`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9a519d4b27ca43e9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v14: i64;
	let mut v15: bool;
	let mut v17: bool;
	let mut v20: i64;
	let mut v24: bool;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: i64;
	'b5: {
		v1 = k;
		v9 = (((a1 as u64)) as *const u32).read_unaligned();
		v11 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v14 = if75a29c5970f61a1(cx, fp.wrapping_add(13824), v1, a0, a1, a2);
		v15 = (v9 == 0u32);
		if v15 {
			'b6: {
				v17 = (v11 >= 3u32);
				if v17 {
					v24 = v15;
					break 'b6;
				} else {
					v24 = v17;
					break 'b6;
				}
			}
			'b9: {
				if v24 {
					v27 = i9ba3a184ff09ffef(cx, fp.wrapping_add(27648), v1, a0, v13.wrapping_add(a2), 0u32);
					v30 = v27;
					break 'b9;
				} else {
					v30 = (0i64 as i64);
					break 'b9;
				}
			}
			v31 = i4cd228033115ee3e(cx, fp.wrapping_add(13824), v1, v11, v14, v30);
			v20 = v31;
			break 'b5;
		} else {
			v20 = v14;
			break 'b5;
		}
	}
	return v20;
}

/// `merge_ranks_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9aaf6acf6f65f05b(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v106: R<4>;
	let mut v107: u64;
	let mut v108: u64;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u64;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v177: R<4>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v191: R<4>;
	let mut v192: u64;
	let mut v193: u64;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v198: u64;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: R<4>;
	let mut v215: u64;
	let mut v216: u64;
	let mut v219: R<4>;
	let mut v220: u64;
	let mut v221: u64;
	let mut v224: R<4>;
	let mut v225: u64;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v230: u64;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<4>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(84480);
	i9c8e94a77e689ade(cx, fp.wrapping_add(67584), v6, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v6) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = ia215259217eebe44(cx, fp.wrapping_add(67584), v6, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i6506bd37c82c5674(cx, fp.wrapping_add(67584), v6, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v106 = fla((fp as u64).wrapping_add(19968), 216);
					v107 = (fp as u64).wrapping_add(19968);
					v108 = (fp as u64).wrapping_add(87552);
					i6109f43b296b50a5(cx, fp.wrapping_add(67584), v103, v53, v68, v71, false, v107.wrapping_sub(v108));
					v112 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = v68.wrapping_add(4u64);
					v114 = (((v113 as u64)) as *const u32).read_unaligned();
					v115 = if4d177b29973b08b(cx, fp.wrapping_add(67584), v103, v53, v114);
					v116 = fla((fp as u64).wrapping_add(33792), 64);
					v117 = (fp as u64).wrapping_add(33792);
					v118 = (fp as u64).wrapping_add(70656);
					id1eaa9e3d22215b1(cx, fp.wrapping_add(67584), v103, v115, v112, v117.wrapping_sub(v118));
					v122 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v124 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v125 = (((v113 as u64)) as *const u32).read_unaligned();
					v126 = if4d177b29973b08b(cx, fp.wrapping_add(67584), v103, v53, v125);
					v128 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v129 = if4d177b29973b08b(cx, fp.wrapping_add(67584), v103, v53, v128);
					v130 = fla((fp as u64).wrapping_add(67584), 64);
					cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v103, 64);
					v132 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
					v134 = lda_u32_o(add64(v132, splat64(4u64 as u64)), v103);
					v135 = fla((fp as u64).wrapping_add(38144), 104);
					v136 = (fp as u64).wrapping_add(38144);
					v137 = (fp as u64).wrapping_add(81408);
					i5034a73bdd5b3a4e(cx, fp.wrapping_add(67584), v103, splat64(v129 as u64), v106, v134, v136.wrapping_sub(v137));
					v141 = ld_u64(((fp as u64).wrapping_add(38144).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v143 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v145 = lda_u32_o(add64(v122, splat64(20u64 as u64)), v103);
					v147 = clt_r(v94, v145);
					v148 = and_r(v103, v147);
					v149 = any(&v148);
					if v149 {
						i1e2371ae1b94e542(cx, fp.wrapping_add(67584), v148, v106, v116, v135, splat64(v126 as u64), v94);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v103, 64);
					v156 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
					v158 = lda_u32_o(add64(v156, splat64(0u64 as u64)), v103);
					v160 = clt_r(v94, v158);
					v161 = and_r(v103, v160);
					v162 = any(&v161);
					if v162 {
						cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v161, 64);
						v165 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
						v166 = fla((fp as u64).wrapping_add(67608), 64);
						v167 = ld_u32(((fp as u64).wrapping_add(67608)) as *const u8, iota(0), 64);
						v168 = fla((fp as u64).wrapping_add(67628), 64);
						v169 = ld_u32(((fp as u64).wrapping_add(67628)) as *const u8, iota(0), 64);
						v170 = fla((fp as u64).wrapping_add(70144), 16);
						stj_u64(v161, v165, |j| (((fp as u64).wrapping_add(70144).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v161, v167, |j| (((fp as u64).wrapping_add(70144).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v161, v169, |j| (((fp as u64).wrapping_add(70144).wrapping_add(12u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						v177 = fla((fp as u64).wrapping_add(44800), 16);
						cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(70144), &v161, 16);
						cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v161, 64);
						v180 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
						v182 = lda_u32_o(add64(v180, splat64(0u64 as u64)), v161);
						v183 = i3efe414146f6fdb3(cx, fp.wrapping_add(67584), v161, v177, v182, v94);
						sta_u32_o(add64(v122, cat_w(add_r(v124, mul_r(splat(4u32 as u32), v183)), R([vdupq_n_u32(0); 2]))), v161, v94);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v191 = fla((fp as u64).wrapping_add(45312), 20);
				v192 = (fp as u64).wrapping_add(45312);
				v193 = (fp as u64).wrapping_add(77312);
				ic6cab163c5b7f20d(cx, fp.wrapping_add(67584), v103, v106, v192.wrapping_sub(v193));
				v196 = ld_u32(((fp as u64).wrapping_add(45312)) as *const u8, iota(0), 20);
				v197 = fla((fp as u64).wrapping_add(46080), 20);
				v198 = (fp as u64).wrapping_add(46080);
				ic6cab163c5b7f20d(cx, fp.wrapping_add(67584), v103, v106, v198.wrapping_sub(v193));
				v202 = ld_u32(((fp as u64).wrapping_add(46080).wrapping_add(8u64)) as *const u8, iota(0), 20);
				v203 = add_r(v196, v202);
				cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v103, 64);
				v205 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
				v207 = lda_u32_o(add64(v205, splat64(4u64 as u64)), v103);
				v210 = clt_r(v94, mul_r(v203, v207));
				v211 = and_r(v103, v210);
				v212 = any(&v211);
				if v212 {
					v214 = fla((fp as u64).wrapping_add(56064), 288);
					v215 = (fp as u64).wrapping_add(56064);
					v216 = (fp as u64).wrapping_add(92672);
					i8f58991025432f93(cx, fp.wrapping_add(67584), v211, v106, splat64(v126 as u64), v215.wrapping_sub(v216));
					v219 = fla((fp as u64).wrapping_add(46848), 288);
					v220 = (fp as u64).wrapping_add(46848);
					v221 = (fp as u64).wrapping_add(89600);
					i58ace32df6b69619(cx, fp.wrapping_add(67584), v211, v135, v214, splat64(v126 as u64), v220.wrapping_sub(v221));
					v224 = fla((fp as u64).wrapping_add(65280), 20);
					v225 = (fp as u64).wrapping_add(65280);
					ic6cab163c5b7f20d(cx, fp.wrapping_add(67584), v211, v106, v225.wrapping_sub(v193));
					v228 = ld_u32(((fp as u64).wrapping_add(65280)) as *const u8, iota(0), 20);
					v229 = fla((fp as u64).wrapping_add(66048), 20);
					v230 = (fp as u64).wrapping_add(66048);
					ic6cab163c5b7f20d(cx, fp.wrapping_add(67584), v211, v106, v230.wrapping_sub(v193));
					v234 = ld_u32(((fp as u64).wrapping_add(66048).wrapping_add(8u64)) as *const u8, iota(0), 20);
					v235 = add_r(v228, v234);
					cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v211, 64);
					v237 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
					v239 = lda_u32_o(add64(v237, splat64(4u64 as u64)), v211);
					v241 = if5ce92f8859eb6d0(cx, fp.wrapping_add(67584), v211, v219, mul_r(v235, v239), v94);
					sta_u32_o(add64(v141, cat_w(add_r(v143, mul_r(splat(4u32 as u32), v241)), R([vdupq_n_u32(0); 2]))), v211, v94);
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

/// `extra_col`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9ad522aaee75f25e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v28: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v45: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v69: u32;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v1, 0u32, a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v28 = any(&v23);
					if v28 {
						v37 = lda_u32(add64(a0, splat64(24u64 as u64)), v23);
						v39 = clt_r(splat(v24 as u32), v37);
						v40 = and_r(v23, v39);
						v41 = any(&v40);
						if v41 {
							v45 = 64u32.wrapping_add(v24.wrapping_mul(16u32));
							v48 = lda_u32(add64(a0, splat64(((v45 as u64)) as u64)), v40);
							v49 = ceq_r(v48, splat(32u32 as u32));
							v50 = v49;
							v51 = and_r(v40, v50);
							v53 = bsl_r(v51, sub_r(v25, splat(1u32 as u32)), v25);
							v56 = bsl_r(v51, ceq_r(v25, splat(0u32 as u32)), v49);
							v57 = and_r(v40, v56);
							v61 = lda_u8(add64(a0, splat64(((v45.wrapping_add(8u32) as u64)) as u64)), v57);
							v63 = bsl_r(v57, v61, v26);
							v64 = orr_r(v27, v57);
							v65 = bic_r(v40, v64);
							v66 = any(&v65);
							if v66 {
								v69 = v24.wrapping_add(1u32);
								(v23, v24, v25, v26, v27) = (v65, v69, v53, v63, v64);
								continue 'l3;
							} else {
								(v30, v31, v32) = (v64, v53, v63);
								break 'b9;
							}
						} else {
							(v30, v31, v32) = (v27, v25, v26);
							break 'b9;
						}
					} else {
						(v30, v31, v32) = (v27, v25, v26);
						break 'b9;
					}
				}
				v33 = bic_r(v1, v30);
				v34 = bsl_r(v33, v31, v32);
				v21 = v34;
				break 'b4;
			}
		} else {
			v19 = iebc4ae6b2c1a7cf6(cx, fp.wrapping_add(0), v1, v12, a1);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `ch_kkind`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9ad63684e87a6d2d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v34: R<4>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = (l64(a1)[first(&v0) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = cne_r(a2, splat(4294967295u32 as u32));
			v26 = and_r(v23, clt_r(a3, splat(64u32 as u32)));
			v27 = and_r(v0, v26);
			v28 = bic_r(v0, v26);
			v29 = add_r(a2, splat(1688u32 as u32));
			v34 = lda_u64_o(add64(a1, cat_w(add_r(v29, mul_r(splat(8u32 as u32), a3)), R([vdupq_n_u32(0); 2]))), v27);
			v35 = any(&v28);
			if v35 {
				v42 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v28);
				v43 = i92a77de643c91a0a(cx, fp.wrapping_add(8704), v28, a0, v42, a4, splat(4u32 as u32));
				v44 = bsl_w(v28, v43, v34);
				v39 = v44;
				break 'b5;
			} else {
				v39 = v34;
				break 'b5;
			}
		} else {
			v37 = i5faf58d215f411ae(cx, fp.wrapping_add(0), v0, v12, v16, a2, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

