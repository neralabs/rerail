//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `countFlatTreesBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf7b09ff21857371(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v6: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v71: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v75: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v103: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v114: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: bool;
	let mut v129: u32;
	let mut v130: bool;
	let mut v133: bool;
	let mut v125: bool;
	let mut v458: u64;
	let mut v136: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v143: u32;
	let mut v147: bool;
	let mut v151: u64;
	let mut v152: i16;
	let mut v157: u64;
	let mut v158: i16;
	let mut v191: u64;
	let mut v193: u32;
	let mut v200: u32;
	let mut v201: u32;
	let mut v202: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v163: u64;
	let mut v164: i32;
	let mut v165: u64;
	let mut v166: i32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: u32;
	let mut v211: u8;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u8;
	let mut v215: u32;
	let mut v171: u64;
	let mut v172: i32;
	let mut v173: u64;
	let mut v174: i32;
	let mut v225: u64;
	let mut v229: i16;
	let mut v233: u32;
	let mut v179: u64;
	let mut v180: i32;
	let mut v181: u64;
	let mut v182: i32;
	let mut v218: bool;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: u32;
	let mut v222: u32;
	let mut v247: u32;
	let mut v351: u64;
	let mut v352: u32;
	let mut v239: u32;
	let mut v240: u32;
	let mut v241: u32;
	let mut v242: u32;
	let mut v243: u32;
	let mut v223: bool;
	let mut v252: u32;
	let mut v255: u32;
	let mut v356: u64;
	let mut v357: i16;
	let mut v372: bool;
	let mut v373: u32;
	let mut v244: bool;
	let mut v258: u64;
	let mut v259: u32;
	let mut v364: u64;
	let mut v365: i16;
	let mut v366: u32;
	let mut v368: u32;
	let mut v262: i16;
	let mut v277: bool;
	let mut v278: u32;
	let mut v375: u32;
	let mut v376: i16;
	let mut v378: u32;
	let mut v381: u64;
	let mut v382: u64;
	let mut v384: u64;
	let mut v385: u32;
	let mut v427: u64;
	let mut v431: u64;
	let mut v436: u32;
	let mut v438: u32;
	let mut v269: u64;
	let mut v270: i16;
	let mut v271: u32;
	let mut v273: u32;
	let mut v390: u64;
	let mut v391: i16;
	let mut v280: u32;
	let mut v281: i16;
	let mut v283: u32;
	let mut v286: u64;
	let mut v287: u64;
	let mut v289: u64;
	let mut v290: u32;
	let mut v332: u64;
	let mut v336: u64;
	let mut v341: u32;
	let mut v343: u32;
	let mut v396: u64;
	let mut v397: i16;
	let mut v295: u64;
	let mut v296: i16;
	let mut v402: u64;
	let mut v403: i32;
	let mut v404: u64;
	let mut v405: i32;
	let mut v301: u64;
	let mut v302: i16;
	let mut v410: u64;
	let mut v411: i32;
	let mut v412: u64;
	let mut v413: i32;
	let mut v307: u64;
	let mut v308: i32;
	let mut v309: u64;
	let mut v310: i32;
	let mut v418: u64;
	let mut v419: i32;
	let mut v420: u64;
	let mut v421: i32;
	let mut v315: u64;
	let mut v316: i32;
	let mut v317: u64;
	let mut v318: i32;
	let mut v323: u64;
	let mut v324: i32;
	let mut v325: u64;
	let mut v326: i32;
	'b5: {
		v6 = k;
		v7 = (*cx.argv.add(0) as u64);
		v8 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(8) as *const u32).read_unaligned();
		v20 = (cx.tg as u64).wrapping_add(0);
		v21 = (cx.tg as u64).wrapping_add(128);
		v22 = (cx.tg as u64).wrapping_add(160);
		v36 = (((v7 as u64)) as *const u32).read_unaligned();
		v38 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v14 != 0)) {
			v43 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v47 = (((v14.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v43 >= v47)) {
				return;
			} else {
				v52 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v57 = (((v14.wrapping_add((((v15.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v52 >= v57)) {
					return;
				} else {
					v61 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v66 = (((v14.wrapping_add((((v15.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v61 >= v66)) {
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
	v71 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v71 >= v36)) {
		return;
	} else {
		'b14: {
			v75 = (v71 as u64);
			v77 = v9.wrapping_add(v75.wrapping_mul(28u64));
			v78 = (fp as u64).wrapping_add(10496);
			core::ptr::write_bytes((v78 as u64) as *mut u8, 0, 32);
			(((v78 as u64)) as *mut u32).write_unaligned(0u32);
			v81 = (fp as u64).wrapping_add(10500);
			(((v81 as u64)) as *mut u32).write_unaligned(0u32);
			v83 = (fp as u64).wrapping_add(10504);
			(((v83 as u64)) as *mut u32).write_unaligned(0u32);
			v85 = (fp as u64).wrapping_add(10508);
			(((v85 as u64)) as *mut u32).write_unaligned(0u32);
			v87 = (fp as u64).wrapping_add(10512);
			(((v87 as u64)) as *mut u32).write_unaligned(0u32);
			v89 = (fp as u64).wrapping_add(10516);
			(((v89 as u64)) as *mut u32).write_unaligned(0u32);
			v91 = (fp as u64).wrapping_add(10520);
			(((v91 as u64)) as *mut i32).write_unaligned((0i64 as i32));
			v93 = (fp as u64).wrapping_add(10524);
			(((v93 as u64)) as *mut u32).write_unaligned(0u32);
			v96 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v97 = (v96 != 0u32);
			if v97 {
				v103 = v97;
				break 'b14;
			} else {
				v100 = (((v77 as u64)) as *const u32).read_unaligned();
				v101 = (v100 < v40);
				if v101 {
					v106 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 > 0u32);
					v103 = v107;
					break 'b14;
				} else {
					v103 = v101;
					break 'b14;
				}
			}
		}
		'b19: {
			if v103 {
				v114 = v103;
				break 'b19;
			} else {
				v111 = (((v77 as u64)) as *const u32).read_unaligned();
				v112 = (v111 > 31u32);
				v114 = v112;
				break 'b19;
			}
		}
		'b24: {
			if ((!v114)) {
				'b25: {
					v120 = v10.wrapping_add((((v71.wrapping_mul(v38) as u64)).wrapping_mul(8u64)));
					v121 = (((v77 as u64)) as *const u32).read_unaligned();
					v122 = (v121 > 0u32);
					if v122 {
						v129 = (((v120.wrapping_add(0u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v130 = (v129 > 0u32);
						v133 = v130;
						break 'b25;
					} else {
						v133 = v122;
						break 'b25;
					}
				}
				'b32: {
					if v133 {
						v136 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v139 = v11.wrapping_add((((v136 as u64)).wrapping_mul(40u64)));
						v140 = (fp as u64).wrapping_add(18432);
						core::ptr::copy((v139 as u64) as *const u8, (v140 as u64) as *mut u8, 40);
						v142 = (fp as u64).wrapping_add(18464);
						v143 = (((v142 as u64)) as *const u32).read_unaligned();
						if ((v143 == 0u32)) {
							v147 = false;
							break 'b32;
						} else {
							v151 = (fp as u64).wrapping_add(18436);
							v152 = (((v151 as u64)) as *const i16).read_unaligned();
							if ((((v152 as i32)) < (0i64 as i32))) {
								v147 = false;
								break 'b32;
							} else {
								v157 = (fp as u64).wrapping_add(18438);
								v158 = (((v157 as u64)) as *const i16).read_unaligned();
								if ((((v158 as i32)) < (0i64 as i32))) {
									v147 = false;
									break 'b32;
								} else {
									v163 = (fp as u64).wrapping_add(18448);
									v164 = (((v163 as u64)) as *const i32).read_unaligned();
									v165 = (fp as u64).wrapping_add(18460);
									v166 = (((v165 as u64)) as *const i32).read_unaligned();
									if ((v164.wrapping_add(v166) == (0i64 as i32))) {
										v147 = false;
										break 'b32;
									} else {
										v171 = (fp as u64).wrapping_add(18440);
										v172 = (((v171 as u64)) as *const i32).read_unaligned();
										v173 = (fp as u64).wrapping_add(18452);
										v174 = (((v173 as u64)) as *const i32).read_unaligned();
										if ((v172.wrapping_add(v174) == (0i64 as i32))) {
											v147 = false;
											break 'b32;
										} else {
											v179 = (fp as u64).wrapping_add(18444);
											v180 = (((v179 as u64)) as *const i32).read_unaligned();
											v181 = (fp as u64).wrapping_add(18456);
											v182 = (((v181 as u64)) as *const i32).read_unaligned();
											if ((v180.wrapping_add(v182) == (0i64 as i32))) {
												v147 = false;
												break 'b32;
											} else {
												v147 = true;
												break 'b32;
											}
										}
									}
								}
							}
						}
					} else {
						v147 = v133;
						break 'b32;
					}
				}
				if ((!v147)) {
					(((v85 as u64)) as *mut u32).write_unaligned(1u32);
					(((v93 as u64)) as *mut u32).write_unaligned(2147483648u32);
					break 'b24;
				} else {
					v191 = v20.wrapping_add(0u64);
					v193 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					(((v191 as u64)) as *mut u32).write_unaligned(v193);
					(((v21.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(((v22.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(v200, v201, v202, v203, v204) = (1u32, 0u32, 0u32, 0u32, 0u32);
					'l39: loop {
						'b52: {
							'b57: {
								v205 = v200.wrapping_sub(1u32);
								v206 = (v205 as u64);
								v209 = (((v20.wrapping_add(v206.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
								v211 = (((v21.wrapping_add(v206) as u64)) as *const u8).read_unaligned();
								v212 = (v211 as u32);
								v213 = v22.wrapping_add(v206);
								v214 = (((v213 as u64)) as *const u8).read_unaligned();
								v215 = (v214 as u32);
								if ((v215 == 0u32)) {
									v225 = (v209 as u64);
									v229 = (((v11.wrapping_add(v225.wrapping_mul(40u64)).wrapping_add(4u64) as u64)) as *const i16).read_unaligned();
									v233 = (((v8.wrapping_add((((v229 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v233 & 65535u32)) == 65535u32)) {
										(v218, v219, v220, v221, v222) = (false, v201, v203, v202, v204);
										break 'b52;
									} else {
										'b60: {
											v247 = v201.wrapping_add(1u32);
											if ((((v233.wrapping_shr(24u32 as u32) & 255u32)) == 2u32)) {
												v252 = v202.wrapping_add(1u32);
												v255 = v252;
												break 'b60;
											} else {
												v255 = v202;
												break 'b60;
											}
										}
										'b78: {
											(((v213 as u64)) as *mut u8).write_unaligned(1u8);
											v258 = v12.wrapping_add(v225.wrapping_mul(4u64));
											v259 = v212.wrapping_add(1u32);
											if ((v259 < v121)) {
												v262 = (((v258 as u64)) as *const i16).read_unaligned();
												if ((((v262 as i32)) >= (0i64 as i32))) {
													v269 = v120.wrapping_add((((v259 as u64)).wrapping_mul(8u64)));
													v270 = (((v258 as u64)) as *const i16).read_unaligned();
													v271 = (v270 as u32);
													v273 = (((v269.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v271 < v273)) {
														v280 = (((v269 as u64)) as *const u32).read_unaligned();
														v281 = (((v258 as u64)) as *const i16).read_unaligned();
														v283 = v280.wrapping_add(((v281 as u32)));
														v286 = v11.wrapping_add((((v283 as u64)).wrapping_mul(40u64)));
														v287 = (fp as u64).wrapping_add(18432);
														core::ptr::copy((v286 as u64) as *const u8, (v287 as u64) as *mut u8, 40);
														v289 = (fp as u64).wrapping_add(18464);
														v290 = (((v289 as u64)) as *const u32).read_unaligned();
														if ((v290 == 0u32)) {
															(v277, v278) = (false, v283);
															break 'b78;
														} else {
															v295 = (fp as u64).wrapping_add(18436);
															v296 = (((v295 as u64)) as *const i16).read_unaligned();
															if ((((v296 as i32)) < (0i64 as i32))) {
																(v277, v278) = (false, v283);
																break 'b78;
															} else {
																v301 = (fp as u64).wrapping_add(18438);
																v302 = (((v301 as u64)) as *const i16).read_unaligned();
																if ((((v302 as i32)) < (0i64 as i32))) {
																	(v277, v278) = (false, v283);
																	break 'b78;
																} else {
																	v307 = (fp as u64).wrapping_add(18448);
																	v308 = (((v307 as u64)) as *const i32).read_unaligned();
																	v309 = (fp as u64).wrapping_add(18460);
																	v310 = (((v309 as u64)) as *const i32).read_unaligned();
																	if ((v308.wrapping_add(v310) == (0i64 as i32))) {
																		(v277, v278) = (false, v283);
																		break 'b78;
																	} else {
																		v315 = (fp as u64).wrapping_add(18440);
																		v316 = (((v315 as u64)) as *const i32).read_unaligned();
																		v317 = (fp as u64).wrapping_add(18452);
																		v318 = (((v317 as u64)) as *const i32).read_unaligned();
																		if ((v316.wrapping_add(v318) == (0i64 as i32))) {
																			(v277, v278) = (false, v283);
																			break 'b78;
																		} else {
																			v323 = (fp as u64).wrapping_add(18444);
																			v324 = (((v323 as u64)) as *const i32).read_unaligned();
																			v325 = (fp as u64).wrapping_add(18456);
																			v326 = (((v325 as u64)) as *const i32).read_unaligned();
																			if ((v324.wrapping_add(v326) == (0i64 as i32))) {
																				(v277, v278) = (false, v283);
																				break 'b78;
																			} else {
																				(v277, v278) = (true, v283);
																				break 'b78;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v277, v278) = (false, 0u32);
														break 'b78;
													}
												} else {
													(v277, v278) = (false, 0u32);
													break 'b78;
												}
											} else {
												(v277, v278) = (false, 0u32);
												break 'b78;
											}
										}
										if v277 {
											v332 = (v200 as u64);
											(((v20.wrapping_add(v332.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v278);
											v336 = v21.wrapping_add(v332);
											(((v336 as u64)) as *mut u8).write_unaligned(((v259 as u8)));
											(((v22.wrapping_add(v332) as u64)) as *mut u8).write_unaligned(0u8);
											v341 = v200.wrapping_add(1u32);
											(v239, v240, v241, v242, v243) = (v341, v247, v255, v203, v204);
											break 'b57;
										} else {
											v343 = v203.wrapping_add(1u32);
											if ((v259 > v204)) {
												(v239, v240, v241, v242, v243) = (v200, v247, v255, v343, v259);
												break 'b57;
											} else {
												(v239, v240, v241, v242, v243) = (v200, v247, v255, v343, v204);
												break 'b57;
											}
										}
									}
								} else {
									if ((v215 == 1u32)) {
										'b63: {
											(((v213 as u64)) as *mut u8).write_unaligned(2u8);
											v351 = v12.wrapping_add((((v209 as u64)).wrapping_mul(4u64)));
											v352 = v212.wrapping_add(1u32);
											if ((v352 < v121)) {
												v356 = v351.wrapping_add(2u64);
												v357 = (((v356 as u64)) as *const i16).read_unaligned();
												if ((((v357 as i32)) >= (0i64 as i32))) {
													v364 = v120.wrapping_add((((v352 as u64)).wrapping_mul(8u64)));
													v365 = (((v356 as u64)) as *const i16).read_unaligned();
													v366 = (v365 as u32);
													v368 = (((v364.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v366 < v368)) {
														v375 = (((v364 as u64)) as *const u32).read_unaligned();
														v376 = (((v356 as u64)) as *const i16).read_unaligned();
														v378 = v375.wrapping_add(((v376 as u32)));
														v381 = v11.wrapping_add((((v378 as u64)).wrapping_mul(40u64)));
														v382 = (fp as u64).wrapping_add(18432);
														core::ptr::copy((v381 as u64) as *const u8, (v382 as u64) as *mut u8, 40);
														v384 = (fp as u64).wrapping_add(18464);
														v385 = (((v384 as u64)) as *const u32).read_unaligned();
														if ((v385 == 0u32)) {
															(v372, v373) = (false, v378);
															break 'b63;
														} else {
															v390 = (fp as u64).wrapping_add(18436);
															v391 = (((v390 as u64)) as *const i16).read_unaligned();
															if ((((v391 as i32)) < (0i64 as i32))) {
																(v372, v373) = (false, v378);
																break 'b63;
															} else {
																v396 = (fp as u64).wrapping_add(18438);
																v397 = (((v396 as u64)) as *const i16).read_unaligned();
																if ((((v397 as i32)) < (0i64 as i32))) {
																	(v372, v373) = (false, v378);
																	break 'b63;
																} else {
																	v402 = (fp as u64).wrapping_add(18448);
																	v403 = (((v402 as u64)) as *const i32).read_unaligned();
																	v404 = (fp as u64).wrapping_add(18460);
																	v405 = (((v404 as u64)) as *const i32).read_unaligned();
																	if ((v403.wrapping_add(v405) == (0i64 as i32))) {
																		(v372, v373) = (false, v378);
																		break 'b63;
																	} else {
																		v410 = (fp as u64).wrapping_add(18440);
																		v411 = (((v410 as u64)) as *const i32).read_unaligned();
																		v412 = (fp as u64).wrapping_add(18452);
																		v413 = (((v412 as u64)) as *const i32).read_unaligned();
																		if ((v411.wrapping_add(v413) == (0i64 as i32))) {
																			(v372, v373) = (false, v378);
																			break 'b63;
																		} else {
																			v418 = (fp as u64).wrapping_add(18444);
																			v419 = (((v418 as u64)) as *const i32).read_unaligned();
																			v420 = (fp as u64).wrapping_add(18456);
																			v421 = (((v420 as u64)) as *const i32).read_unaligned();
																			if ((v419.wrapping_add(v421) == (0i64 as i32))) {
																				(v372, v373) = (false, v378);
																				break 'b63;
																			} else {
																				(v372, v373) = (true, v378);
																				break 'b63;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v372, v373) = (false, 0u32);
														break 'b63;
													}
												} else {
													(v372, v373) = (false, 0u32);
													break 'b63;
												}
											} else {
												(v372, v373) = (false, 0u32);
												break 'b63;
											}
										}
										if v372 {
											v427 = (v200 as u64);
											(((v20.wrapping_add(v427.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v373);
											v431 = v21.wrapping_add(v427);
											(((v431 as u64)) as *mut u8).write_unaligned(((v352 as u8)));
											(((v22.wrapping_add(v427) as u64)) as *mut u8).write_unaligned(0u8);
											v436 = v200.wrapping_add(1u32);
											(v239, v240, v241, v242, v243) = (v436, v201, v202, v203, v204);
											break 'b57;
										} else {
											v438 = v203.wrapping_add(1u32);
											if ((v352 > v204)) {
												(v239, v240, v241, v242, v243) = (v200, v201, v202, v438, v352);
												break 'b57;
											} else {
												(v239, v240, v241, v242, v243) = (v200, v201, v202, v438, v204);
												break 'b57;
											}
										}
									} else {
										(v239, v240, v241, v242, v243) = (v205, v201, v202, v203, v204);
										break 'b57;
									}
								}
							}
							v244 = any(&v6);
							if v244 {
								if ((v239 > 0u32)) {
									(v200, v201, v202, v203, v204) = (v239, v240, v241, v242, v243);
									continue 'l39;
								} else {
									(v218, v219, v220, v221, v222) = (true, v240, v242, v241, v243);
									break 'b52;
								}
							} else {
								(v218, v219, v220, v221, v222) = (true, v240, v242, v241, v243);
								break 'b52;
							}
						}
						v223 = any(&v6);
						if v223 {
							if v218 {
								(((v81 as u64)) as *mut u32).write_unaligned(v219);
								(((v85 as u64)) as *mut u32).write_unaligned(v220);
								(((v89 as u64)) as *mut u32).write_unaligned(v221);
								(((v93 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v222)));
								break 'b24;
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
				}
			} else {
				break 'b24;
			}
		}
		v125 = any(&v6);
		if v125 {
			v458 = v13.wrapping_add(v75.wrapping_mul(32u64));
			core::ptr::copy((v78 as u64) as *const u8, (v458 as u64) as *mut u8, 32);
			return;
		} else {
			return;
		}
	}
}

/// `emitFlatTreesBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1c57f1c2e0d796c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v6: R<1>;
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
	let mut v20: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v55: u32;
	let mut v60: u32;
	let mut v65: u32;
	let mut v79: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: i32;
	let mut v122: f32;
	let mut v123: u64;
	let mut v124: i32;
	let mut v126: f32;
	let mut v127: f32;
	let mut v128: u32;
	let mut v132: u64;
	let mut v135: u32;
	let mut v140: u64;
	let mut v143: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v171: u32;
	let mut v172: i32;
	let mut v173: u32;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: u64;
	let mut v178: u32;
	let mut v180: u8;
	let mut v181: u32;
	let mut v182: u64;
	let mut v183: u8;
	let mut v184: u32;
	let mut v187: u64;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v193: i16;
	let mut v197: u32;
	let mut v199: u16;
	let mut v202: u8;
	let mut v205: u8;
	let mut v206: u64;
	let mut v207: i16;
	let mut v208: u32;
	let mut v221: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v225: u64;
	let mut v226: u64;
	let mut v227: u32;
	let mut v230: u64;
	let mut v232: u32;
	let mut v236: u32;
	let mut v237: u32;
	let mut v454: u64;
	let mut v455: u64;
	let mut v457: u64;
	let mut v460: u32;
	let mut v462: u64;
	let mut v464: u64;
	let mut v466: u32;
	let mut v214: u32;
	let mut v215: u32;
	let mut v216: u32;
	let mut v217: i32;
	let mut v218: u32;
	let mut v238: u32;
	let mut v239: u64;
	let mut v240: u32;
	let mut v243: u64;
	let mut v247: u64;
	let mut v250: u64;
	let mut v252: u64;
	let mut v254: u64;
	let mut v256: u64;
	let mut v258: u64;
	let mut v260: u32;
	let mut v263: u64;
	let mut v265: u64;
	let mut v266: u32;
	let mut v470: u64;
	let mut v471: i16;
	let mut v488: u8;
	let mut v489: u32;
	let mut v270: u32;
	let mut v274: u64;
	let mut v275: u32;
	let mut v276: u32;
	let mut v281: u32;
	let mut v283: u32;
	let mut v286: u32;
	let mut v289: u32;
	let mut v295: i32;
	let mut v309: i32;
	let mut v297: u64;
	let mut v299: u64;
	let mut v302: u32;
	let mut v305: u8;
	let mut v476: u64;
	let mut v479: u64;
	let mut v481: i16;
	let mut v482: u32;
	let mut v483: u64;
	let mut v484: u32;
	let mut v311: u64;
	let mut v313: u64;
	let mut v315: u32;
	let mut v318: u32;
	let mut v322: u64;
	let mut v323: i32;
	let mut v326: u32;
	let mut v330: u64;
	let mut v331: i32;
	let mut v492: u32;
	let mut v493: i16;
	let mut v495: u32;
	let mut v498: u64;
	let mut v499: u64;
	let mut v501: u64;
	let mut v502: u32;
	let mut v547: u64;
	let mut v548: u64;
	let mut v553: u64;
	let mut v558: u32;
	let mut v560: u32;
	let mut v561: u32;
	let mut v562: u32;
	let mut v563: u64;
	let mut v564: u64;
	let mut v565: i32;
	let mut v569: u64;
	let mut v570: u64;
	let mut v571: i32;
	let mut v575: f32;
	let mut v576: f32;
	let mut v577: f32;
	let mut v578: u32;
	let mut v581: u64;
	let mut v582: f32;
	let mut v588: u64;
	let mut v589: f32;
	let mut v595: u64;
	let mut v334: i16;
	let mut v351: bool;
	let mut v352: u32;
	let mut v526: bool;
	let mut v507: u64;
	let mut v508: i16;
	let mut v339: u64;
	let mut v342: u64;
	let mut v344: i16;
	let mut v345: u32;
	let mut v346: u64;
	let mut v347: u32;
	let mut v527: u8;
	let mut v513: u64;
	let mut v514: i16;
	let mut v354: u32;
	let mut v355: i16;
	let mut v357: u32;
	let mut v360: u64;
	let mut v361: u64;
	let mut v363: u64;
	let mut v364: u32;
	let mut v406: u64;
	let mut v407: u64;
	let mut v412: u64;
	let mut v417: u32;
	let mut v419: u32;
	let mut v420: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v423: i32;
	let mut v425: f32;
	let mut v426: u64;
	let mut v427: i32;
	let mut v429: f32;
	let mut v430: f32;
	let mut v431: u32;
	let mut v434: u64;
	let mut v440: u64;
	let mut v443: u32;
	let mut v447: u64;
	let mut v519: u64;
	let mut v520: i32;
	let mut v521: u64;
	let mut v522: i32;
	let mut v369: u64;
	let mut v370: i16;
	let mut v530: u64;
	let mut v531: i32;
	let mut v532: u64;
	let mut v533: i32;
	let mut v375: u64;
	let mut v376: i16;
	let mut v538: u64;
	let mut v539: i32;
	let mut v540: u64;
	let mut v541: i32;
	let mut v381: u64;
	let mut v382: i32;
	let mut v383: u64;
	let mut v384: i32;
	let mut v389: u64;
	let mut v390: i32;
	let mut v391: u64;
	let mut v392: i32;
	let mut v397: u64;
	let mut v398: i32;
	let mut v399: u64;
	let mut v400: i32;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 1]);
		v7 = (*cx.argv.add(0) as u64);
		v8 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v26 = (cx.tg as u64).wrapping_add(0);
		v27 = (cx.tg as u64).wrapping_add(128);
		v28 = (cx.tg as u64).wrapping_add(256);
		v29 = (cx.tg as u64).wrapping_add(288);
		v44 = (((v7 as u64)) as *const u32).read_unaligned();
		v46 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v48 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v19 != 0)) {
			v51 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v55 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v51 >= v55)) {
				return;
			} else {
				v60 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v65 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v60 >= v65)) {
					return;
				} else {
					v69 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v74 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v69 >= v74)) {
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
	v79 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v79 >= v44)) {
		return;
	} else {
		v83 = (fp as u64).wrapping_add(14080);
		v84 = (v79 as u64);
		v86 = v15.wrapping_add(v84.wrapping_mul(32u64));
		core::ptr::copy((v86 as u64) as *const u8, (v83 as u64) as *mut u8, 32);
		v88 = (fp as u64).wrapping_add(14108);
		v89 = (((v88 as u64)) as *const u32).read_unaligned();
		if ((((v89 & 2147483648u32)) == 0u32)) {
			return;
		} else {
			v98 = v15.wrapping_add((((v79.checked_div(v46).unwrap_or(0).wrapping_mul(v46) as u64)).wrapping_mul(32u64)));
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			v101 = (((v98.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v103 = (((v98.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v104 = (((v83 as u64)) as *const u32).read_unaligned();
			v105 = v104.wrapping_sub(v99);
			v106 = (fp as u64).wrapping_add(14088);
			v107 = (((v106 as u64)) as *const u32).read_unaligned();
			v108 = v107.wrapping_sub(v101);
			v109 = (fp as u64).wrapping_add(14096);
			v110 = (((v109 as u64)) as *const u32).read_unaligned();
			v111 = v110.wrapping_sub(v103);
			v112 = (fp as u64).wrapping_add(14084);
			v113 = (((v112 as u64)) as *const u32).read_unaligned();
			if ((v113 == 0u32)) {
				v116 = (fp as u64).wrapping_add(17152);
				v118 = v10.wrapping_add(v84.wrapping_mul(12u64));
				core::ptr::copy((v118 as u64) as *const u8, (v116 as u64) as *mut u8, 12);
				v120 = (((v116 as u64)) as *const i32).read_unaligned();
				v122 = (((v120 as f32)) * f32::from_bits(813694976u32));
				v123 = (fp as u64).wrapping_add(17156);
				v124 = (((v123 as u64)) as *const i32).read_unaligned();
				v126 = (((v124 as f32)) * f32::from_bits(813694976u32));
				v127 = (v122 + v126);
				v128 = (((v106 as u64)) as *const u32).read_unaligned();
				v132 = v17.wrapping_add((((v128.wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				(((v132 as u64)) as *mut f32).write_unaligned(((v122 / v127)));
				v135 = (((v106 as u64)) as *const u32).read_unaligned();
				v140 = v17.wrapping_add((((v135.wrapping_mul(2u32).wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
				(((v140 as u64)) as *mut f32).write_unaligned(((v126 / v127)));
				v143 = v86.wrapping_add(24u64);
				(((v143 as u64)) as *mut i32).write_unaligned(((((v108 as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
				return;
			} else {
				v149 = (fp as u64).wrapping_add(17152);
				v151 = v9.wrapping_add(v84.wrapping_mul(28u64));
				core::ptr::copy((v151 as u64) as *const u8, (v149 as u64) as *mut u8, 28);
				v156 = v11.wrapping_add((((v79.wrapping_mul(v48) as u64)).wrapping_mul(8u64)));
				v157 = (((v149 as u64)) as *const u32).read_unaligned();
				v158 = v26.wrapping_add(0u64);
				v160 = (((v156.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				(((v158 as u64)) as *mut u32).write_unaligned(v160);
				(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v28.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(((v29.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(v169, v170, v171, v172, v173) = (1u32, 0u32, 0u32, (0i64 as i32), 0u32);
				'l16: loop {
					'b28: {
						v174 = v169.wrapping_sub(1u32);
						v175 = (v174 as u64);
						v176 = v175.wrapping_mul(4u64);
						v178 = (((v26.wrapping_add(v176) as u64)) as *const u32).read_unaligned();
						v180 = (((v28.wrapping_add(v175) as u64)) as *const u8).read_unaligned();
						v181 = (v180 as u32);
						v182 = v29.wrapping_add(v175);
						v183 = (((v182 as u64)) as *const u8).read_unaligned();
						v184 = (v183 as u32);
						if ((v184 == 0u32)) {
							'b25: {
								v187 = (fp as u64).wrapping_add(20992);
								v188 = (v178 as u64);
								v190 = v12.wrapping_add(v188.wrapping_mul(40u64));
								core::ptr::copy((v190 as u64) as *const u8, (v187 as u64) as *mut u8, 40);
								v192 = (fp as u64).wrapping_add(20996);
								v193 = (((v192 as u64)) as *const i16).read_unaligned();
								v197 = (((v8.wrapping_add((((v193 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v199 = (((v197 & 65535u32)) as u16);
								v202 = (((v197.wrapping_shr(16u32 as u32) & 255u32)) as u8);
								v205 = (((v197.wrapping_shr(24u32 as u32) & 255u32)) as u8);
								v206 = (fp as u64).wrapping_add(20998);
								v207 = (((v206 as u64)) as *const i16).read_unaligned();
								v208 = (v207 as u32);
								if ((((v205 as u32)) == 2u32)) {
									'b30: {
										v221 = v111.wrapping_add(v170);
										v222 = (((v109 as u64)) as *const u32).read_unaligned();
										v224 = v222.wrapping_add(v170).wrapping_mul(16u32);
										v225 = (fp as u64).wrapping_add(23808);
										v226 = (fp as u64).wrapping_add(21028);
										v227 = (((v226 as u64)) as *const u32).read_unaligned();
										(((v225 as u64)) as *mut u32).write_unaligned(v227.wrapping_mul(16u32));
										v230 = (fp as u64).wrapping_add(24064);
										(((v230 as u64)) as *mut u32).write_unaligned(0u32);
										v232 = (((v230 as u64)) as *const u32).read_unaligned();
										if ((v232 < 16u32)) {
											'l29: loop {
												v270 = (((v230 as u64)) as *const u32).read_unaligned();
												v274 = v18.wrapping_add((((v224.wrapping_add(v270) as u64)).wrapping_mul(4u64)));
												v275 = (((v225 as u64)) as *const u32).read_unaligned();
												v276 = (((v230 as u64)) as *const u32).read_unaligned();
												v281 = (((v13.wrapping_add((((v275.wrapping_add(v276) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												(((v274 as u64)) as *mut u32).write_unaligned(v281);
												v283 = (((v230 as u64)) as *const u32).read_unaligned();
												(((v230 as u64)) as *mut u32).write_unaligned(v283.wrapping_add(1u32));
												v286 = (((v230 as u64)) as *const u32).read_unaligned();
												if ((v286 < 16u32)) {
													continue 'l29;
												} else {
													break 'b30;
												}
											}
										} else {
											break 'b30;
										}
									}
									v289 = v170.wrapping_add(1u32);
									(v236, v237) = (v221, v289);
									break 'b25;
								} else {
									(v236, v237) = (v208, v170);
									break 'b25;
								}
							}
							'b40: {
								v238 = v171.wrapping_add(1u32);
								v239 = (fp as u64).wrapping_add(23808);
								v240 = (((v83 as u64)) as *const u32).read_unaligned();
								(((v239 as u64)) as *mut u32).write_unaligned(v240.wrapping_add(v171));
								v243 = (fp as u64).wrapping_add(24064);
								(((v243 as u64)) as *mut i32).write_unaligned(((v105.wrapping_add(v171) as i32)));
								v247 = (fp as u64).wrapping_add(24320);
								core::ptr::write_bytes((v247 as u64) as *mut u8, 0, 16);
								(((v247 as u64)) as *mut u16).write_unaligned(v199);
								v250 = (fp as u64).wrapping_add(24322);
								(((v250 as u64)) as *mut u8).write_unaligned(v202);
								v252 = (fp as u64).wrapping_add(24323);
								(((v252 as u64)) as *mut u8).write_unaligned(v205);
								v254 = (fp as u64).wrapping_add(24324);
								(((v254 as u64)) as *mut u32).write_unaligned(v236);
								v256 = (fp as u64).wrapping_add(24328);
								(((v256 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v258 = (fp as u64).wrapping_add(24332);
								(((v258 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v260 = (((v239 as u64)) as *const u32).read_unaligned();
								v263 = v16.wrapping_add((((v260 as u64)).wrapping_mul(16u64)));
								core::ptr::copy((v247 as u64) as *const u8, (v263 as u64) as *mut u8, 16);
								v265 = v27.wrapping_add(v176);
								v266 = (((v239 as u64)) as *const u32).read_unaligned();
								(((v265 as u64)) as *mut u32).write_unaligned(v266);
								if ((v169 == 1u32)) {
									v295 = (((v243 as u64)) as *const i32).read_unaligned();
									v309 = v295;
									break 'b40;
								} else {
									v297 = (fp as u64).wrapping_add(24832);
									v299 = (v174.wrapping_sub(1u32) as u64);
									v302 = (((v27.wrapping_add(v299.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
									(((v297 as u64)) as *mut u32).write_unaligned(v302);
									v305 = (((v29.wrapping_add(v299) as u64)) as *const u8).read_unaligned();
									if ((((v305 as u32)) == 1u32)) {
										v318 = (((v297 as u64)) as *const u32).read_unaligned();
										v322 = v16.wrapping_add((((v318 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
										v323 = (((v243 as u64)) as *const i32).read_unaligned();
										(((v322 as u64)) as *mut i32).write_unaligned(v323);
										v309 = v172;
										break 'b40;
									} else {
										v326 = (((v297 as u64)) as *const u32).read_unaligned();
										v330 = v16.wrapping_add((((v326 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
										v331 = (((v243 as u64)) as *const i32).read_unaligned();
										(((v330 as u64)) as *mut i32).write_unaligned(v331);
										v309 = v172;
										break 'b40;
									}
								}
							}
							'b53: {
								(((v182 as u64)) as *mut u8).write_unaligned(1u8);
								v311 = (fp as u64).wrapping_add(24832);
								v313 = v14.wrapping_add(v188.wrapping_mul(4u64));
								core::ptr::copy((v313 as u64) as *const u8, (v311 as u64) as *mut u8, 4);
								v315 = v181.wrapping_add(1u32);
								if ((v315 < v157)) {
									v334 = (((v311 as u64)) as *const i16).read_unaligned();
									if ((((v334 as i32)) >= (0i64 as i32))) {
										v339 = (fp as u64).wrapping_add(25600);
										v342 = v156.wrapping_add((((v315 as u64)).wrapping_mul(8u64)));
										core::ptr::copy((v342 as u64) as *const u8, (v339 as u64) as *mut u8, 8);
										v344 = (((v311 as u64)) as *const i16).read_unaligned();
										v345 = (v344 as u32);
										v346 = (fp as u64).wrapping_add(25604);
										v347 = (((v346 as u64)) as *const u32).read_unaligned();
										if ((v345 < v347)) {
											v354 = (((v339 as u64)) as *const u32).read_unaligned();
											v355 = (((v311 as u64)) as *const i16).read_unaligned();
											v357 = v354.wrapping_add(((v355 as u32)));
											v360 = v12.wrapping_add((((v357 as u64)).wrapping_mul(40u64)));
											v361 = (fp as u64).wrapping_add(27648);
											core::ptr::copy((v360 as u64) as *const u8, (v361 as u64) as *mut u8, 40);
											v363 = (fp as u64).wrapping_add(27680);
											v364 = (((v363 as u64)) as *const u32).read_unaligned();
											if ((v364 == 0u32)) {
												(v351, v352) = (false, v357);
												break 'b53;
											} else {
												v369 = (fp as u64).wrapping_add(27652);
												v370 = (((v369 as u64)) as *const i16).read_unaligned();
												if ((((v370 as i32)) < (0i64 as i32))) {
													(v351, v352) = (false, v357);
													break 'b53;
												} else {
													v375 = (fp as u64).wrapping_add(27654);
													v376 = (((v375 as u64)) as *const i16).read_unaligned();
													if ((((v376 as i32)) < (0i64 as i32))) {
														(v351, v352) = (false, v357);
														break 'b53;
													} else {
														v381 = (fp as u64).wrapping_add(27664);
														v382 = (((v381 as u64)) as *const i32).read_unaligned();
														v383 = (fp as u64).wrapping_add(27676);
														v384 = (((v383 as u64)) as *const i32).read_unaligned();
														if ((v382.wrapping_add(v384) == (0i64 as i32))) {
															(v351, v352) = (false, v357);
															break 'b53;
														} else {
															v389 = (fp as u64).wrapping_add(27656);
															v390 = (((v389 as u64)) as *const i32).read_unaligned();
															v391 = (fp as u64).wrapping_add(27668);
															v392 = (((v391 as u64)) as *const i32).read_unaligned();
															if ((v390.wrapping_add(v392) == (0i64 as i32))) {
																(v351, v352) = (false, v357);
																break 'b53;
															} else {
																v397 = (fp as u64).wrapping_add(27660);
																v398 = (((v397 as u64)) as *const i32).read_unaligned();
																v399 = (fp as u64).wrapping_add(27672);
																v400 = (((v399 as u64)) as *const i32).read_unaligned();
																if ((v398.wrapping_add(v400) == (0i64 as i32))) {
																	(v351, v352) = (false, v357);
																	break 'b53;
																} else {
																	(v351, v352) = (true, v357);
																	break 'b53;
																}
															}
														}
													}
												}
											}
										} else {
											(v351, v352) = (false, 0u32);
											break 'b53;
										}
									} else {
										(v351, v352) = (false, 0u32);
										break 'b53;
									}
								} else {
									(v351, v352) = (false, 0u32);
									break 'b53;
								}
							}
							if v351 {
								v406 = (v169 as u64);
								v407 = v406.wrapping_mul(4u64);
								(((v26.wrapping_add(v407) as u64)) as *mut u32).write_unaligned(v352);
								(((v27.wrapping_add(v407) as u64)) as *mut u32).write_unaligned(0u32);
								v412 = v28.wrapping_add(v406);
								(((v412 as u64)) as *mut u8).write_unaligned(((v315 as u8)));
								(((v29.wrapping_add(v406) as u64)) as *mut u8).write_unaligned(0u8);
								v417 = v169.wrapping_add(1u32);
								(v214, v215, v216, v217, v218) = (v417, v237, v238, v309, v173);
								break 'b28;
							} else {
								v419 = v173.wrapping_add(1u32);
								v420 = (((v106 as u64)) as *const u32).read_unaligned();
								v421 = v420.wrapping_add(v173);
								v422 = (fp as u64).wrapping_add(21000);
								v423 = (((v422 as u64)) as *const i32).read_unaligned();
								v425 = (((v423 as f32)) * f32::from_bits(813694976u32));
								v426 = (fp as u64).wrapping_add(21004);
								v427 = (((v426 as u64)) as *const i32).read_unaligned();
								v429 = (((v427 as f32)) * f32::from_bits(813694976u32));
								v430 = (v425 + v429);
								v431 = v421.wrapping_mul(2u32);
								v434 = v17.wrapping_add((((v431 as u64)).wrapping_mul(4u64)));
								(((v434 as u64)) as *mut f32).write_unaligned(((v425 / v430)));
								v440 = v17.wrapping_add((((v431.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v440 as u64)) as *mut f32).write_unaligned(((v429 / v430)));
								v443 = (((v239 as u64)) as *const u32).read_unaligned();
								v447 = v16.wrapping_add((((v443 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
								(((v447 as u64)) as *mut i32).write_unaligned(((((v108.wrapping_add(v173) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
								(v214, v215, v216, v217, v218) = (v169, v237, v238, v309, v419);
								break 'b28;
							}
						} else {
							if ((v184 == 1u32)) {
								'b35: {
									v454 = (fp as u64).wrapping_add(20992);
									v455 = (v178 as u64);
									v457 = v12.wrapping_add(v455.wrapping_mul(40u64));
									core::ptr::copy((v457 as u64) as *const u8, (v454 as u64) as *mut u8, 40);
									v460 = (((v27.wrapping_add(v176) as u64)) as *const u32).read_unaligned();
									(((v182 as u64)) as *mut u8).write_unaligned(2u8);
									v462 = (fp as u64).wrapping_add(22528);
									v464 = v14.wrapping_add(v455.wrapping_mul(4u64));
									core::ptr::copy((v464 as u64) as *const u8, (v462 as u64) as *mut u8, 4);
									v466 = v181.wrapping_add(1u32);
									if ((v466 < v157)) {
										v470 = (fp as u64).wrapping_add(22530);
										v471 = (((v470 as u64)) as *const i16).read_unaligned();
										if ((((v471 as i32)) >= (0i64 as i32))) {
											v476 = (fp as u64).wrapping_add(23296);
											v479 = v156.wrapping_add((((v466 as u64)).wrapping_mul(8u64)));
											core::ptr::copy((v479 as u64) as *const u8, (v476 as u64) as *mut u8, 8);
											v481 = (((v470 as u64)) as *const i16).read_unaligned();
											v482 = (v481 as u32);
											v483 = (fp as u64).wrapping_add(23300);
											v484 = (((v483 as u64)) as *const u32).read_unaligned();
											if ((v482 < v484)) {
												'b54: {
													v492 = (((v476 as u64)) as *const u32).read_unaligned();
													v493 = (((v470 as u64)) as *const i16).read_unaligned();
													v495 = v492.wrapping_add(((v493 as u32)));
													v498 = v12.wrapping_add((((v495 as u64)).wrapping_mul(40u64)));
													v499 = (fp as u64).wrapping_add(27648);
													core::ptr::copy((v498 as u64) as *const u8, (v499 as u64) as *mut u8, 40);
													v501 = (fp as u64).wrapping_add(27680);
													v502 = (((v501 as u64)) as *const u32).read_unaligned();
													if ((v502 == 0u32)) {
														v526 = false;
														break 'b54;
													} else {
														v507 = (fp as u64).wrapping_add(27652);
														v508 = (((v507 as u64)) as *const i16).read_unaligned();
														if ((((v508 as i32)) < (0i64 as i32))) {
															v526 = false;
															break 'b54;
														} else {
															v513 = (fp as u64).wrapping_add(27654);
															v514 = (((v513 as u64)) as *const i16).read_unaligned();
															if ((((v514 as i32)) < (0i64 as i32))) {
																v526 = false;
																break 'b54;
															} else {
																v519 = (fp as u64).wrapping_add(27664);
																v520 = (((v519 as u64)) as *const i32).read_unaligned();
																v521 = (fp as u64).wrapping_add(27676);
																v522 = (((v521 as u64)) as *const i32).read_unaligned();
																if ((v520.wrapping_add(v522) == (0i64 as i32))) {
																	v526 = false;
																	break 'b54;
																} else {
																	v530 = (fp as u64).wrapping_add(27656);
																	v531 = (((v530 as u64)) as *const i32).read_unaligned();
																	v532 = (fp as u64).wrapping_add(27668);
																	v533 = (((v532 as u64)) as *const i32).read_unaligned();
																	if ((v531.wrapping_add(v533) == (0i64 as i32))) {
																		v526 = false;
																		break 'b54;
																	} else {
																		v538 = (fp as u64).wrapping_add(27660);
																		v539 = (((v538 as u64)) as *const i32).read_unaligned();
																		v540 = (fp as u64).wrapping_add(27672);
																		v541 = (((v540 as u64)) as *const i32).read_unaligned();
																		if ((v539.wrapping_add(v541) == (0i64 as i32))) {
																			v526 = false;
																			break 'b54;
																		} else {
																			v526 = true;
																			break 'b54;
																		}
																	}
																}
															}
														}
													}
												}
												v527 = (v526 as u8);
												(v488, v489) = (v527, v495);
												break 'b35;
											} else {
												(v488, v489) = (0u8, 0u32);
												break 'b35;
											}
										} else {
											(v488, v489) = (0u8, 0u32);
											break 'b35;
										}
									} else {
										(v488, v489) = (0u8, 0u32);
										break 'b35;
									}
								}
								if ((v488 != 0)) {
									v547 = (v169 as u64);
									v548 = v547.wrapping_mul(4u64);
									(((v26.wrapping_add(v548) as u64)) as *mut u32).write_unaligned(v489);
									(((v27.wrapping_add(v548) as u64)) as *mut u32).write_unaligned(0u32);
									v553 = v28.wrapping_add(v547);
									(((v553 as u64)) as *mut u8).write_unaligned(((v466 as u8)));
									(((v29.wrapping_add(v547) as u64)) as *mut u8).write_unaligned(0u8);
									v558 = v169.wrapping_add(1u32);
									(v214, v215, v216, v217, v218) = (v558, v170, v171, v172, v173);
									break 'b28;
								} else {
									v560 = v173.wrapping_add(1u32);
									v561 = (((v106 as u64)) as *const u32).read_unaligned();
									v562 = v561.wrapping_add(v173);
									v563 = (fp as u64).wrapping_add(23808);
									v564 = (fp as u64).wrapping_add(21012);
									v565 = (((v564 as u64)) as *const i32).read_unaligned();
									(((v563 as u64)) as *mut f32).write_unaligned(((((v565 as f32)) * f32::from_bits(813694976u32))));
									v569 = (fp as u64).wrapping_add(24064);
									v570 = (fp as u64).wrapping_add(21016);
									v571 = (((v570 as u64)) as *const i32).read_unaligned();
									(((v569 as u64)) as *mut f32).write_unaligned(((((v571 as f32)) * f32::from_bits(813694976u32))));
									v575 = (((v563 as u64)) as *const f32).read_unaligned();
									v576 = (((v569 as u64)) as *const f32).read_unaligned();
									v577 = (v575 + v576);
									v578 = v562.wrapping_mul(2u32);
									v581 = v17.wrapping_add((((v578 as u64)).wrapping_mul(4u64)));
									v582 = (((v563 as u64)) as *const f32).read_unaligned();
									(((v581 as u64)) as *mut f32).write_unaligned(((v582 / v577)));
									v588 = v17.wrapping_add((((v578.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									v589 = (((v569 as u64)) as *const f32).read_unaligned();
									(((v588 as u64)) as *mut f32).write_unaligned(((v589 / v577)));
									v595 = v16.wrapping_add((((v460 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
									(((v595 as u64)) as *mut i32).write_unaligned(((((v108.wrapping_add(v173) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
									(v214, v215, v216, v217, v218) = (v169, v170, v171, v172, v560);
									break 'b28;
								}
							} else {
								(v214, v215, v216, v217, v218) = (v174, v170, v171, v172, v173);
								break 'b28;
							}
						}
					}
					if ((v214 > 0u32)) {
						(v169, v170, v171, v172, v173) = (v214, v215, v216, v217, v218);
						continue 'l16;
					} else {
						(((v86.wrapping_add(24u64) as u64)) as *mut i32).write_unaligned(v217);
						return;
					}
				}
			}
		}
	}
}

/// `predictValuesForestKernel`'s region 1 (Split(530, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5782ad3e62fedba(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v19: R<1>;
	let mut v73: u32;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v121: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v540: R<1>;
	let mut v545: R<1>;
	let mut v552: R<2>;
	let mut v575: R<1>;
	let mut v556: u32;
	let mut v557: R<1>;
	let mut v576: R<1>;
	let mut v581: R<1>;
	let mut v584: R<2>;
	let mut v585: R<1>;
	let mut v560: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v593: u32;
	v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
	v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
	v19 = (st.add(16) as *const R<1>).read_unaligned();
	v73 = (st.add(80) as *const u32).read_unaligned();
	v110 = (st.add(96) as *const u32).read_unaligned();
	v112 = (st.add(112) as *const R<1>).read_unaligned();
	v113 = (st.add(176) as *const R<1>).read_unaligned();
	v121 = (st.add(240) as *const R<1>).read_unaligned();
	v126 = (st.add(304) as *const R<1>).read_unaligned();
	v128 = (st.add(368) as *const R<1>).read_unaligned();
	v129 = (st.add(432) as *const bool).read_unaligned();
	v136 = (st.add(448) as *const R<1>).read_unaligned();
	v137 = (st.add(512) as *const R<1>).read_unaligned();
	if ((v73 == 1u32)) {
		if v129 {
			v540 = mul_r(splat(2u32 as u32), v121);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v136, v540, v128); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v545 = add_r(v540, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v137, v545, v128); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v536 = and_r(v126, ceq_r(v113, splat(0u32 as u32)));
		v537 = and_r(v19, v536);
		v538 = any(&v537);
		if v538 {
			'b11: {
				v552 = fla((fp as u64).wrapping_add(19200), 4);
				{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v537, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				if v538 {
					if ((0u32 < v73)) {
						(v556, v557) = (0u32, splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v560 = mul_r(splat(2u32 as u32), add_r(splat(v556.wrapping_mul(v110) as u32), v112));
							v564 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v560.0[r], v537.0[r])));
							v565 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v557.0[r], v564.0[r])));
							v566 = add_r(v560, splat(1u32 as u32));
							v570 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v566.0[r], v537.0[r])));
							v571 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(16 * r))));
							{ let v = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v571.0[r], v570.0[r]))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v537, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							if v538 {
								v593 = v556.wrapping_add(1u32);
								if v538 {
									if ((v593 < v73)) {
										(v556, v557) = (v593, v565);
										continue 'l12;
									} else {
										v575 = v565;
										break 'b11;
									}
								} else {
									v575 = v565;
									break 'b11;
								}
							} else {
								v575 = v565;
								break 'b11;
							}
						}
					} else {
						v575 = splat(f32::from_bits(0u32).to_bits());
						break 'b11;
					}
				} else {
					v575 = splat(f32::from_bits(0u32).to_bits());
					break 'b11;
				}
			}
			v576 = mul_r(splat(2u32 as u32), v121);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v575, v576, v537); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v581 = add_r(v576, splat(1u32 as u32));
			v584 = add64(splat64(v32 as u64), mul64(cat_w(v581, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v585 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(16 * r))));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v585, v581, v537); for r in 0..1 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `fixupBucketsBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6a669b8cec87566(cx: Cx, k: R<1>) {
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
	let mut v12: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v90: u32;
	let mut v96: u32;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v130: u32;
	let mut v132: u64;
	let mut v134: u16;
	let mut v135: u32;
	let mut v137: u16;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v150: R<2>;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: R<1>;
	let mut v160: i32;
	let mut v161: i32;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: i32;
	let mut v168: i32;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: i32;
	let mut v175: i32;
	let mut v180: u32;
	let mut v181: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v194: R<2>;
	let mut v196: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v212: u64;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v234: u32;
	'b5: {
		v1 = k;
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v26 = (((v2 as u64)) as *const u32).read_unaligned();
		v28 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = (v11 != 0);
		if v33 {
			v35 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v39 = (((v11.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 >= v39)) {
				return;
			} else {
				v44 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v49 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v44 >= v49)) {
					return;
				} else {
					v53 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v58 = (((v11.wrapping_add((((v12.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v53 >= v58)) {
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
	'b12: {
		v63 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v64 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v33 {
			v70 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v71 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v72 = v70.wrapping_mul(v71);
			v76 = v72;
			break 'b12;
		} else {
			v74 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v76 = v74;
			break 'b12;
		}
	}
	v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v77 >= v26)) {
		return;
	} else {
		v81 = (v77 as u64);
		v82 = v81.wrapping_mul(28u64);
		v83 = v4.wrapping_add(v82);
		v85 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v85 != 0u32)) {
			return;
		} else {
			v90 = (((v83.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v90 == 0u32)) {
				return;
			} else {
				v96 = (((v7.wrapping_add(v81.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
				if ((v96 == 0u32)) {
					return;
				} else {
					v102 = (((v3.wrapping_add(v82).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v104 = cge_r(v63, splat(v102 as u32));
					v105 = and_r(v1, v104);
					v106 = bic_r(v1, v105);
					v107 = any(&v106);
					if v107 {
						v109 = v77.wrapping_mul(v30);
						v113 = v8.wrapping_add((((v109.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
						v114 = (v109 as u64);
						v116 = v9.wrapping_add(v114.wrapping_mul(12u64));
						v120 = v10.wrapping_add((((v109.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
						v121 = v114.wrapping_mul(2u64);
						v122 = v5.wrapping_add(v121);
						v123 = v6.wrapping_add(v121);
						v124 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
						v125 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v124.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
						v127 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v124, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))));
						if v107 {
							if ((v64 < v96)) {
								v130 = v64;
								'l27: loop {
									'b30: {
										v132 = ((v130 as u64)).wrapping_mul(2u64);
										v134 = (((v122.wrapping_add(v132) as u64)) as *const u16).read_unaligned();
										v135 = (v134 as u32);
										v137 = (((v123.wrapping_add(v132) as u64)) as *const u16).read_unaligned();
										v138 = (v137 as u32);
										v140 = ceq_r(v63, splat(0u32 as u32));
										v141 = and_r(v106, v140);
										v142 = any(&v141);
										if v142 {
											v150 = fla((fp as u64).wrapping_add(14848), 12);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), [(v116.wrapping_add((((v134 as u64)).wrapping_mul(12u64))) as u64); 16], &v141, 12);
											v157 = v116.wrapping_add((((v137 as u64)).wrapping_mul(12u64)));
											v158 = v157.wrapping_add(0u64);
											v159 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
											v160 = (((fp as u64).wrapping_add(14848).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v161 = (((v158 as u64)) as *const i32).read_unaligned();
											(((v158 as u64)) as *mut i32).write_unaligned(v161.wrapping_sub(v160));
											v164 = v157.wrapping_add(4u64);
											v165 = fla((fp as u64).wrapping_add(14852), 12);
											v166 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
											v167 = (((fp as u64).wrapping_add(14852).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v168 = (((v164 as u64)) as *const i32).read_unaligned();
											(((v164 as u64)) as *mut i32).write_unaligned(v168.wrapping_sub(v167));
											v171 = v157.wrapping_add(8u64);
											v172 = fla((fp as u64).wrapping_add(14856), 12);
											v173 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v174 = (((fp as u64).wrapping_add(14856).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v175 = (((v171 as u64)) as *const i32).read_unaligned();
											(((v171 as u64)) as *mut i32).write_unaligned(v175.wrapping_sub(v174));
											break 'b30;
										} else {
											break 'b30;
										}
									}
									'b35: {
										v180 = v135.wrapping_mul(v32);
										v181 = add_r(splat(v180 as u32), v125);
										v185 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v120 as u64))) as *const u32, v181.0[r], v106.0[r])));
										v188 = ceq_r(and_r(v185, v127), splat(0u32 as u32));
										v189 = and_r(v106, v188);
										v190 = bic_r(v106, v189);
										v191 = bic_r(v190, v105);
										v192 = any(&v191);
										if v192 {
											v194 = fla((fp as u64).wrapping_add(14848), 12);
											v196 = add_r(splat(v135.wrapping_mul(v102) as u32), v63);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), at(0u64.wrapping_add((v113 as u64)), v196, 12), &v191, 12);
											v201 = fla((fp as u64).wrapping_add(14856), 12);
											v202 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v204 = cne_r(v202, splat((0i64 as i32) as u32));
											v205 = and_r(v191, v204);
											v206 = any(&v205);
											if v206 {
												v212 = v113.wrapping_add((((v138.wrapping_mul(v102) as u64)).wrapping_mul(12u64)));
												v215 = add64(splat64(v212 as u64), mul64(cat_w(v63, R([vdupq_n_u32(0); 1])), splat64(12u64 as u64)));
												v216 = add64(v215, splat64(0u64 as u64));
												v217 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
												v218 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v218, v217), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(0u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v221 = add64(v215, splat64(4u64 as u64));
												v222 = fla((fp as u64).wrapping_add(14852), 12);
												v223 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
												v224 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v224, v223), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(4u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v227 = add64(v215, splat64(8u64 as u64));
												v228 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
												v229 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v229, v228), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(8u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												break 'b35;
											} else {
												break 'b35;
											}
										} else {
											break 'b35;
										}
									}
									if v107 {
										v234 = v130.wrapping_add(v76);
										if v107 {
											if ((v234 < v96)) {
												v130 = v234;
												continue 'l27;
											} else {
												return;
											}
										} else {
											return;
										}
									} else {
										return;
									}
								}
							} else {
								return;
							}
						} else {
							return;
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `copyContinuationBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8b836385d470ff4(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<1>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 1]);
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(9) as *const u32).read_unaligned();
		v21 = (((v1 as u64)) as *const u32).read_unaligned();
		v23 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v30 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v34 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v30 >= v34)) {
				return;
			} else {
				v39 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v44 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v39 >= v44)) {
					return;
				} else {
					v48 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v53 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v48 >= v53)) {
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
	v58 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v59 = ((if (1u32 as usize) == 0 { cx.lid0 } else { 0u32 }).wrapping_add(if (1u32 as usize) < 3 { cx.l.group[1u32 as usize].wrapping_mul(cx.l.block[1u32 as usize]) } else { 0 })) as u32;
	if ((v59 >= v21)) {
		return;
	} else {
		v65 = v2.wrapping_add((((v59 as u64)).wrapping_mul(28u64)));
		v67 = (((v65.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v67 == 0u32)) {
			return;
		} else {
			'b18: {
				v72 = (((v65.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v72 != 1u32)) {
					v75 = (((v65 as u64)) as *const u32).read_unaligned();
					if ((v75 >= v27)) {
						return;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			}
			v82 = clt_r(v58, splat(v23 as u32));
			v83 = any(&v82);
			v84 = bic_r(v0, v82);
			v85 = any(&v84);
			if v85 {
				'b25: {
					if v83 {
						v88 = add_r(splat(v59.wrapping_mul(v23) as u32), v58);
						v90 = mul64(cat_w(v88, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
						v91 = add64(splat64(v6 as u64), v90);
						cpy(at(0u64.wrapping_add((v6 as u64)), v88, 2), at(0u64.wrapping_add((v3 as u64)), v88, 2), &v82, 2);
						break 'b25;
					} else {
						break 'b25;
					}
				}
				v97 = clt_r(v58, splat(v67 as u32));
				v98 = any(&v97);
				if v98 {
					v101 = add_r(splat(v59.wrapping_mul(v25) as u32), v58);
					v102 = cat_w(v101, R([vdupq_n_u32(0); 1]));
					v103 = mul64(v102, splat64(12u64 as u64));
					v104 = add64(splat64(v7 as u64), v103);
					cpy(at(0u64.wrapping_add((v7 as u64)), v101, 12), at(0u64.wrapping_add((v4 as u64)), v101, 12), &v97, 12);
					v107 = mul64(v102, splat64(4u64 as u64));
					v108 = add64(splat64(v8 as u64), v107);
					cpy(at(0u64.wrapping_add((v8 as u64)), v101, 4), at(0u64.wrapping_add((v5 as u64)), v101, 4), &v97, 4);
					return;
				} else {
					return;
				}
			} else {
				v128 = add_r(splat(v59.wrapping_mul(v23) as u32), v58);
				v130 = mul64(cat_w(v128, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64));
				v131 = add64(splat64(v6 as u64), v130);
				cpy(at(0u64.wrapping_add((v6 as u64)), v128, 2), at(0u64.wrapping_add((v3 as u64)), v128, 2), &v0, 2);
				v135 = clt_r(v58, splat(v67 as u32));
				v136 = any(&v135);
				if v136 {
					v114 = add_r(splat(v59.wrapping_mul(v25) as u32), v58);
					v115 = cat_w(v114, R([vdupq_n_u32(0); 1]));
					v116 = mul64(v115, splat64(12u64 as u64));
					v117 = add64(splat64(v7 as u64), v116);
					cpy(at(0u64.wrapping_add((v7 as u64)), v114, 12), at(0u64.wrapping_add((v4 as u64)), v114, 12), &v135, 12);
					v120 = mul64(v115, splat64(4u64 as u64));
					v121 = add64(splat64(v8 as u64), v120);
					cpy(at(0u64.wrapping_add((v8 as u64)), v114, 4), at(0u64.wrapping_add((v5 as u64)), v114, 4), &v135, 4);
					return;
				} else {
					return;
				}
			}
		}
	}
}

/// `predictForestKernel`'s region 1 (Split(648, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie115da34d864ccce(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v13: R<1>;
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: bool;
	let mut v658: R<1>;
	let mut v663: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v672: u32;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v692: R<1>;
	let mut v697: R<1>;
	let mut v677: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v708: u32;
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v66 = (st.add(80) as *const u32).read_unaligned();
	v105 = (st.add(96) as *const u32).read_unaligned();
	v107 = (st.add(112) as *const R<1>).read_unaligned();
	v108 = (st.add(176) as *const R<1>).read_unaligned();
	v116 = (st.add(240) as *const R<1>).read_unaligned();
	v117 = (st.add(304) as *const R<1>).read_unaligned();
	v119 = (st.add(368) as *const R<1>).read_unaligned();
	v120 = (st.add(432) as *const bool).read_unaligned();
	v126 = (st.add(448) as *const R<1>).read_unaligned();
	v127 = (st.add(512) as *const R<1>).read_unaligned();
	if ((v66 == 1u32)) {
		if v120 {
			v658 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v126, v658, v119); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v663 = add_r(v658, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v127, v663, v119); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v654 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v655 = and_r(v13, v654);
		v656 = any(&v655);
		if v656 {
			'b11: {
				if v656 {
					if ((0u32 < v66)) {
						(v672, v673, v674) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v677 = mul_r(splat(2u32 as u32), add_r(splat(v672.wrapping_mul(v105) as u32), v107));
							v681 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v677.0[r], v655.0[r])));
							v682 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v673.0[r], v681.0[r])));
							v683 = add_r(v677, splat(1u32 as u32));
							v687 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v683.0[r], v655.0[r])));
							v688 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v674.0[r], v687.0[r])));
							if v656 {
								v708 = v672.wrapping_add(1u32);
								if v656 {
									if ((v708 < v66)) {
										(v672, v673, v674) = (v708, v682, v688);
										continue 'l12;
									} else {
										(v690, v691) = (v682, v688);
										break 'b11;
									}
								} else {
									(v690, v691) = (v682, v688);
									break 'b11;
								}
							} else {
								(v690, v691) = (v682, v688);
								break 'b11;
							}
						}
					} else {
						(v690, v691) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v690, v691) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v692 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v690, v692, v655); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v697 = add_r(v692, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v691, v697, v655); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `fixupBucketsBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4c80b6cefa5c677(cx: Cx) {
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
	let mut v12: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v90: u32;
	let mut v96: u32;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: u32;
	let mut v131: u64;
	let mut v133: u16;
	let mut v134: u32;
	let mut v136: u16;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v149: R<2>;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<1>;
	let mut v159: i32;
	let mut v160: i32;
	let mut v163: u64;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v166: i32;
	let mut v167: i32;
	let mut v170: u64;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: i32;
	let mut v174: i32;
	let mut v179: u32;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v211: u64;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v233: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v26 = (((v2 as u64)) as *const u32).read_unaligned();
		v28 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = (v11 != 0);
		if v33 {
			v35 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v39 = (((v11.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 >= v39)) {
				return;
			} else {
				v44 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v49 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v44 >= v49)) {
					return;
				} else {
					v53 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v58 = (((v11.wrapping_add((((v12.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v53 >= v58)) {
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
	'b12: {
		v63 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v64 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v33 {
			v70 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v71 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v72 = v70.wrapping_mul(v71);
			v76 = v72;
			break 'b12;
		} else {
			v74 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v76 = v74;
			break 'b12;
		}
	}
	v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v77 >= v26)) {
		return;
	} else {
		v81 = (v77 as u64);
		v82 = v81.wrapping_mul(28u64);
		v83 = v4.wrapping_add(v82);
		v85 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v85 != 0u32)) {
			return;
		} else {
			v90 = (((v83.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v90 == 0u32)) {
				return;
			} else {
				v96 = (((v7.wrapping_add(v81.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
				if ((v96 == 0u32)) {
					return;
				} else {
					v102 = (((v3.wrapping_add(v82).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v104 = cge_r(v63, splat(v102 as u32));
					v105 = bic_r(v1, v104);
					v106 = any(&v105);
					if v106 {
						v108 = v77.wrapping_mul(v30);
						v112 = v8.wrapping_add((((v108.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
						v113 = (v108 as u64);
						v115 = v9.wrapping_add(v113.wrapping_mul(12u64));
						v119 = v10.wrapping_add((((v108.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
						v120 = v113.wrapping_mul(2u64);
						v121 = v5.wrapping_add(v120);
						v122 = v6.wrapping_add(v120);
						v123 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
						v124 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v123.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
						v126 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v123, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))));
						if v106 {
							if ((v64 < v96)) {
								v129 = v64;
								'l27: loop {
									'b30: {
										v131 = ((v129 as u64)).wrapping_mul(2u64);
										v133 = (((v121.wrapping_add(v131) as u64)) as *const u16).read_unaligned();
										v134 = (v133 as u32);
										v136 = (((v122.wrapping_add(v131) as u64)) as *const u16).read_unaligned();
										v137 = (v136 as u32);
										v139 = ceq_r(v63, splat(0u32 as u32));
										v140 = and_r(v105, v139);
										v141 = any(&v140);
										if v141 {
											v149 = fla((fp as u64).wrapping_add(14848), 12);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), [(v115.wrapping_add((((v133 as u64)).wrapping_mul(12u64))) as u64); 16], &v140, 12);
											v156 = v115.wrapping_add((((v136 as u64)).wrapping_mul(12u64)));
											v157 = v156.wrapping_add(0u64);
											v158 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
											v159 = (((fp as u64).wrapping_add(14848).wrapping_add(first(&v140) as u64 * 12)) as *const i32).read_unaligned();
											v160 = (((v157 as u64)) as *const i32).read_unaligned();
											(((v157 as u64)) as *mut i32).write_unaligned(v160.wrapping_sub(v159));
											v163 = v156.wrapping_add(4u64);
											v164 = fla((fp as u64).wrapping_add(14852), 12);
											v165 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
											v166 = (((fp as u64).wrapping_add(14852).wrapping_add(first(&v140) as u64 * 12)) as *const i32).read_unaligned();
											v167 = (((v163 as u64)) as *const i32).read_unaligned();
											(((v163 as u64)) as *mut i32).write_unaligned(v167.wrapping_sub(v166));
											v170 = v156.wrapping_add(8u64);
											v171 = fla((fp as u64).wrapping_add(14856), 12);
											v172 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v173 = (((fp as u64).wrapping_add(14856).wrapping_add(first(&v140) as u64 * 12)) as *const i32).read_unaligned();
											v174 = (((v170 as u64)) as *const i32).read_unaligned();
											(((v170 as u64)) as *mut i32).write_unaligned(v174.wrapping_sub(v173));
											break 'b30;
										} else {
											break 'b30;
										}
									}
									'b35: {
										v179 = v134.wrapping_mul(v32);
										v180 = add_r(splat(v179 as u32), v124);
										v184 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v119 as u64))) as *const u32, v180.0[r], v105.0[r])));
										v187 = ceq_r(and_r(v184, v126), splat(0u32 as u32));
										v188 = and_r(v105, v187);
										v189 = bic_r(v105, v188);
										v190 = bic_r(v189, v104);
										v191 = any(&v190);
										if v191 {
											v193 = fla((fp as u64).wrapping_add(14848), 12);
											v195 = add_r(splat(v134.wrapping_mul(v102) as u32), v63);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), at(0u64.wrapping_add((v112 as u64)), v195, 12), &v190, 12);
											v200 = fla((fp as u64).wrapping_add(14856), 12);
											v201 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v203 = cne_r(v201, splat((0i64 as i32) as u32));
											v204 = and_r(v190, v203);
											v205 = any(&v204);
											if v205 {
												v211 = v112.wrapping_add((((v137.wrapping_mul(v102) as u64)).wrapping_mul(12u64)));
												v214 = add64(splat64(v211 as u64), mul64(cat_w(v63, R([vdupq_n_u32(0); 1])), splat64(12u64 as u64)));
												v215 = add64(v214, splat64(0u64 as u64));
												v216 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
												v217 = ld_u32((0u64.wrapping_add((v211 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v204, v63), 12);
												stj_u32(v204, sub_r(v217, v216), |j| ((0u64.wrapping_add((v211 as u64)).wrapping_add(0u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v220 = add64(v214, splat64(4u64 as u64));
												v221 = fla((fp as u64).wrapping_add(14852), 12);
												v222 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
												v223 = ld_u32((0u64.wrapping_add((v211 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v204, v63), 12);
												stj_u32(v204, sub_r(v223, v222), |j| ((0u64.wrapping_add((v211 as u64)).wrapping_add(4u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v226 = add64(v214, splat64(8u64 as u64));
												v227 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
												v228 = ld_u32((0u64.wrapping_add((v211 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v204, v63), 12);
												stj_u32(v204, sub_r(v228, v227), |j| ((0u64.wrapping_add((v211 as u64)).wrapping_add(8u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												break 'b35;
											} else {
												break 'b35;
											}
										} else {
											break 'b35;
										}
									}
									if v106 {
										v233 = v129.wrapping_add(v76);
										if v106 {
											if ((v233 < v96)) {
												v129 = v233;
												continue 'l27;
											} else {
												return;
											}
										} else {
											return;
										}
									} else {
										return;
									}
								}
							} else {
								return;
							}
						} else {
							return;
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `rowBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie67917a51f8d13c1(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v5: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v124: u32;
	'b5: {
		v5 = k;
		v6 = (*cx.argv.add(0) as u64);
		v7 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(8) as *const u32).read_unaligned();
		v19 = R([vdupq_n_u32(0); 1]);
		v21 = (((v6 as u64)) as *const u32).read_unaligned();
		v23 = (((v6.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v6.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v13 != 0)) {
			v28 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v32 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v28 >= v32)) {
				return;
			} else {
				v37 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v42 = (((v13.wrapping_add((((v14.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v37 >= v42)) {
					return;
				} else {
					v46 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v51 = (((v13.wrapping_add((((v14.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v46 >= v51)) {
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
	v56 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v59 = cge_r(v56, splat(v23.wrapping_mul(v25) as u32));
	v60 = and_r(v5, v59);
	v61 = bic_r(v5, v60);
	v62 = any(&v61);
	if v62 {
		'b16: {
			v64 = bsl_r(v61, { let w0 = words1(v56); let w1 = words1(splat(v25 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v66 = mul_r(bsl_r(v61, { let w0 = words1(v56); let w1 = words1(splat(v25 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(8u32 as u32));
			v69 = add64(splat64(v7 as u64), mul64(cat_w(v66, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v71 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(4u64)) as *const u32, v66.0[r], v61.0[r])));
			v73 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(28u64)) as *const u32, v66.0[r], v61.0[r])));
			v75 = clt_r(v64, v73);
			v76 = and_r(v61, v75);
			v77 = any(&v76);
			if v77 {
				v80 = mul_r(splat(32u32 as u32), v64);
				v81 = bsl_r(v76, { let w0 = words1(v80); let w1 = words1(v71); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
				if v77 {
					(v86, v87, v88, v89) = (v76, 0u32, v19, splat(0u32 as u32));
					'l17: loop {
						'b22: {
							v90 = add_r(v81, splat(v87 as u32));
							v91 = cge_r(v90, splat(v21 as u32));
							v92 = mul_r(v90, v71);
							v96 = orr_r(v91, cge_r(v92, add_r(v80, splat(32u32 as u32))));
							v97 = and_r(v86, v96);
							v98 = orr_r(v88, v97);
							v99 = bic_r(v86, v98);
							v100 = bic_r(v99, v60);
							v101 = any(&v100);
							if v101 {
								v105 = v92;
								v107 = sub_r(v105, v80);
								v108 = iba914ccc28f47c9e(cx, fp.wrapping_add(11264), v100, v69, v90);
								v110 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v107.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v111 = bic_r(v100, v110);
								v113 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v108.0[r], vreinterpretq_s32_u32(vandq_u32(v107.0[r], vdupq_n_u32(31))))));
								v119 = bsl_r(v100, orr_r(v89, bsl_r(v111, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v108.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 1]), v107).0[r], vdupq_n_u32(31))))))), v113)), v89);
								v122 = v119;
								break 'b22;
							} else {
								v122 = v89;
								break 'b22;
							}
						}
						if v101 {
							v124 = v87.wrapping_add(1u32);
							if v101 {
								if ((v124 < 34u32)) {
									(v86, v87, v88, v89) = (v100, v124, v98, v122);
									continue 'l17;
								} else {
									v84 = v122;
									break 'b16;
								}
							} else {
								v84 = v122;
								break 'b16;
							}
						} else {
							v84 = v122;
							break 'b16;
						}
					}
				} else {
					v84 = splat(0u32 as u32);
					break 'b16;
				}
			} else {
				v84 = splat(0u32 as u32);
				break 'b16;
			}
		}
		if v62 {
			{ let v: R<1> = v84; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v12 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v61.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `predictForestKernel`'s region 1 (Split(647, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0c14e4bfa98e906(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v13: R<1>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v653: R<1>;
	let mut v654: bool;
	let mut v656: R<1>;
	let mut v661: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v670: u32;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v690: R<1>;
	let mut v695: R<1>;
	let mut v675: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v706: u32;
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v66 = (st.add(576) as *const u32).read_unaligned();
	v105 = (st.add(592) as *const u32).read_unaligned();
	v107 = (st.add(608) as *const R<1>).read_unaligned();
	v108 = (st.add(672) as *const R<1>).read_unaligned();
	v116 = (st.add(736) as *const R<1>).read_unaligned();
	v117 = (st.add(800) as *const R<1>).read_unaligned();
	v118 = (st.add(864) as *const R<1>).read_unaligned();
	v119 = (st.add(928) as *const bool).read_unaligned();
	v125 = (st.add(944) as *const R<1>).read_unaligned();
	v126 = (st.add(1008) as *const R<1>).read_unaligned();
	if ((v66 == 1u32)) {
		if v119 {
			v656 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v125, v656, v118); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v661 = add_r(v656, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v126, v661, v118); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v653 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v654 = any(&v653);
		if v654 {
			'b11: {
				if v654 {
					if ((0u32 < v66)) {
						(v670, v671, v672) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v675 = mul_r(splat(2u32 as u32), add_r(splat(v670.wrapping_mul(v105) as u32), v107));
							v679 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v675.0[r], v653.0[r])));
							v680 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v671.0[r], v679.0[r])));
							v681 = add_r(v675, splat(1u32 as u32));
							v685 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v681.0[r], v653.0[r])));
							v686 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v672.0[r], v685.0[r])));
							if v654 {
								v706 = v670.wrapping_add(1u32);
								if v654 {
									if ((v706 < v66)) {
										(v670, v671, v672) = (v706, v680, v686);
										continue 'l12;
									} else {
										(v688, v689) = (v680, v686);
										break 'b11;
									}
								} else {
									(v688, v689) = (v680, v686);
									break 'b11;
								}
							} else {
								(v688, v689) = (v680, v686);
								break 'b11;
							}
						}
					} else {
						(v688, v689) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v688, v689) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v690 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v688, v690, v653); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v695 = add_r(v690, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v689, v695, v653); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

