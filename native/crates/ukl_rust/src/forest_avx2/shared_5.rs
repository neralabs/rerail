//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `countFlatTreesBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76db17447ca8360f(cx: Cx, k: R<1>) {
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

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77c05bd8e7920706(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v19: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v42: R<1>;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v104: u32;
	let mut v105: R<1>;
	let mut v106: u32;
	let mut v107: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: u32;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: u32;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v94: u32;
	let mut v99: u32;
	let mut v131: bool;
	let mut v132: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v518: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v213: R<1>;
	let mut v217: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: u32;
	let mut v312: R<1>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v313: bool;
	let mut v327: bool;
	let mut v315: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: f32;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v250: R<2>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v488: R<1>;
	let mut v489: R<2>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v340: R<2>;
	let mut v345: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v364: R<1>;
	let mut v369: R<1>;
	let mut v374: R<1>;
	let mut v379: R<1>;
	let mut v383: R<1>;
	let mut v430: R<1>;
	let mut v385: R<1>;
	let mut v389: R<1>;
	let mut v394: R<1>;
	let mut v399: R<1>;
	let mut v404: R<1>;
	let mut v409: R<1>;
	let mut v414: R<1>;
	let mut v419: R<1>;
	let mut v424: R<1>;
	let mut v428: R<1>;
	let mut v514: R<1>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v442: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v451: R<2>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v461: R<1>;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v471: R<1>;
	let mut v474: R<1>;
	let mut v478: R<1>;
	let mut v481: R<1>;
	let mut v483: u32;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	'b5: {
		v19 = k;
		v20 = (*cx.argv.add(0) as u64);
		v21 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(15) as *const u32).read_unaligned();
		v42 = R([vdupq_n_u32(0); 1]);
		v65 = (((v20 as u64)) as *const u32).read_unaligned();
		v67 = (((v20.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v20.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v73 = (((v20.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v76 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v80 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v76 >= v80)) {
				return 4294967295;
			} else {
				v85 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v90 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v85 >= v90)) {
					return 4294967295;
				} else {
					v94 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v99 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v94 >= v99)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	'b14: {
		v104 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v105 = iota(cx.lid0);
		v106 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v107 = and_r(v105, splat(0xffff));
		v110 = ((((v106 as u16)) as u32)).checked_div(v73).unwrap_or(0);
		v111 = v107;
		v112 = bsl_r(v19, { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v113 = bsl_r(v19, { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = bsl_r(v19, { let w0 = words1(v115); let w1 = words1(splat(v116 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v119 = sub_r(v115, mul_r(v117, splat(v116 as u32)));
		v121 = add_r(mul_r(v119, splat(v67 as u32)), v117);
		v123 = (((v21.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v124 = clt_r(v115, splat(v65 as u32));
		v126 = and_r(v124, clt_r(v119, splat(v123 as u32)));
		v127 = v126;
		v128 = and_r(v19, v127);
		v129 = any(&v128);
		if v129 {
			'b15: {
				v131 = (v69 <= 8u32);
				v132 = fla((fp as u64).wrapping_add(19200), 4);
				if ((0u32 < v69)) {
					v141 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(0u64), v119);
					v144 = v141;
					break 'b15;
				} else {
					v144 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				{ let v = v144; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v128, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				if ((1u32 < v69)) {
					v149 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(32u64), v119);
					v152 = v149;
					break 'b21;
				} else {
					v152 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v156 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(64u64), v119);
					v159 = v156;
					break 'b24;
				} else {
					v159 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v163 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(96u64), v119);
					v166 = v163;
					break 'b27;
				} else {
					v166 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v170 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(128u64), v119);
					v173 = v170;
					break 'b30;
				} else {
					v173 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v177 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(160u64), v119);
					v180 = v177;
					break 'b33;
				} else {
					v180 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v184 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(192u64), v119);
					v187 = v184;
					break 'b36;
				} else {
					v187 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v191 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(224u64), v119);
					v194 = v191;
					break 'b39;
				} else {
					v194 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v195 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(8 * r))));
				v197 = orr_r(v195, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v152.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v199 = orr_r(v159, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v166.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v201 = orr_r(v173, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v180.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v203 = orr_r(v187, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				if ((!v131)) {
					'b45: {
						if ((8u32 < v69)) {
							v225 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(256u64), v119);
							v228 = v225;
							break 'b45;
						} else {
							v228 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v232 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(288u64), v119);
							v235 = v232;
							break 'b51;
						} else {
							v235 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v239 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(320u64), v119);
							v242 = v239;
							break 'b57;
						} else {
							v242 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v246 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(352u64), v119);
							v249 = v246;
							break 'b65;
						} else {
							v249 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						v250 = fla((fp as u64).wrapping_add(24320), 4);
						if ((12u32 < v69)) {
							v254 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(384u64), v119);
							v257 = v254;
							break 'b74;
						} else {
							v257 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						{ let v = v257; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v128, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						if ((13u32 < v69)) {
							v262 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(416u64), v119);
							v265 = v262;
							break 'b82;
						} else {
							v265 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v269 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(448u64), v119);
							v272 = v269;
							break 'b88;
						} else {
							v272 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v276 = ic44615a12d346f6e(cx, fp.wrapping_add(26624), v128, v21.wrapping_add(480u64), v119);
							v279 = v276;
							break 'b93;
						} else {
							v279 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v281 = orr_r(v228, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v235.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v283 = orr_r(v242, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v249.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v284 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r))));
					v286 = orr_r(v284, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v265.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v288 = orr_r(v272, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v279.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(v209, v210, v211, v212) = (v281, v283, v286, v288);
					break 'b44;
				} else {
					(v209, v210, v211, v212) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v213 = add_r(v117, splat(1u32 as u32));
			v217 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v213.0[r], v128.0[r])));
			v221 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v117.0[r], v128.0[r])));
			v222 = add_r(v221, v113);
			(v290, v291, v292, v293, v294) = (v128, v222, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v295 = any(&v290);
				if v295 {
					v298 = clt_r(v291, v217);
					v299 = and_r(v290, v298);
					v300 = any(&v299);
					if v300 {
						v304 = mul64(cat_w(v291, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v306 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v291.0[r], v299.0[r])));
						v307 = v306;
						(v310, v311, v312) = (v299, 0u32, v307);
						'l56: loop {
							'b64: {
								v313 = any(&v310);
								if v313 {
									'b66: {
										v327 = (v311 < v71);
										if v327 {
											v332 = bsl_r(v310, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v312.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v327 { u32::MAX } else { 0 }));
											v335 = v332;
											break 'b66;
										} else {
											v335 = splat(if v327 { u32::MAX } else { 0 });
											break 'b66;
										}
									}
									v336 = v335;
									v337 = and_r(v310, v336);
									v338 = any(&v337);
									if v338 {
										'b81: {
											v340 = fla((fp as u64).wrapping_add(24320), 4);
											{ let v = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v312.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v337, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
											v345 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r))));
											v349 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v345.0[r], v337.0[r])));
											v350 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r))));
											v351 = add_r(v350, splat(1u32 as u32));
											v355 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v351.0[r], v337.0[r])));
											v356 = and_r(v349, splat(65535u32 as u32));
											v357 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v349.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v131 {
												v360 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v356.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v364 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v360, splat(0u32 as u32)), splat(1))), v197);
												v369 = orr_r(v364, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v360, splat(1u32 as u32)), splat(1))), v199));
												v374 = orr_r(v369, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v360, splat(2u32 as u32)), splat(1))), v201));
												v379 = orr_r(v374, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v360, splat(3u32 as u32)), splat(1))), v203));
												v383 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v379.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v356, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v430 = v383;
												break 'b81;
											} else {
												v385 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v356.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v389 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(0u32 as u32)), splat(1))), v197);
												v394 = orr_r(v389, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(1u32 as u32)), splat(1))), v199));
												v399 = orr_r(v394, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(2u32 as u32)), splat(1))), v201));
												v404 = orr_r(v399, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(3u32 as u32)), splat(1))), v203));
												v409 = orr_r(v404, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(4u32 as u32)), splat(1))), v209));
												v414 = orr_r(v409, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(5u32 as u32)), splat(1))), v210));
												v419 = orr_r(v414, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(6u32 as u32)), splat(1))), v211));
												v424 = orr_r(v419, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(7u32 as u32)), splat(1))), v212));
												v428 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v424.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v356, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v430 = v428;
												break 'b81;
											}
										}
										'b87: {
											v431 = ceq_r(v357, splat(1u32 as u32));
											v432 = clt_r(v430, v355);
											v433 = and_r(v431, splat(1));
											v435 = and_r(v433, and_r(v432, splat(1)));
											v436 = ceq_r(v357, splat(0u32 as u32));
											v437 = ceq_r(v430, v355);
											v438 = and_r(v436, splat(1));
											v442 = cne_r(orr_r(v435, and_r(v438, and_r(v437, splat(1)))), R([vdupq_n_u32(0); 1]));
											v444 = ceq_r(v357, splat(2u32 as u32));
											v445 = and_r(v337, v444);
											v446 = any(&v445);
											if v446 {
												v451 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v355, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v453 = and_r(v430, splat(0xffff));
												v454 = clt_r(v453, splat(512u32 as u32));
												v455 = v454;
												v456 = and_r(v445, v455);
												v461 = lda_u32(add64(v451, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v453.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v456);
												v467 = bsl_r(v445, and_r(v454, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v461.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v453, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v442);
												v470 = v467;
												break 'b87;
											} else {
												v470 = v442;
												break 'b87;
											}
										}
										v471 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r))));
										v474 = add_r(v471, sub_r(splat(3u32 as u32), and_r(v470, splat(1))));
										v478 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v474.0[r], v337.0[r])));
										v481 = bsl_r(v337, v478, v312);
										if v338 {
											v483 = v311.wrapping_add(1u32);
											(v310, v311, v312) = (v337, v483, v481);
											continue 'l56;
										} else {
											v315 = v481;
											break 'b64;
										}
									} else {
										v315 = v312;
										break 'b64;
									}
								} else {
									v315 = v312;
									break 'b64;
								}
							}
							'b73: {
								v316 = v315;
								v318 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v316.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v319 = and_r(v299, v318);
								v320 = f32::from_bits(2143289344u32 as u32);
								v321 = bsl_r(v319, splat(v320.to_bits()), v293);
								v322 = bsl_r(v319, splat(v320.to_bits()), v294);
								v323 = orr_r(v292, v319);
								v324 = bic_r(v299, v323);
								v325 = any(&v324);
								if v325 {
									v488 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v316, splat((1i64 as i32) as u32)));
									v489 = fla((fp as u64).wrapping_add(24320), 4);
									v491 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v291.0[r], v324.0[r])));
									{ let v = v491; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v324, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
									v493 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r))));
									v494 = mul_r(splat(2u32 as u32), v488);
									v498 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v494.0[r], v324.0[r])));
									v499 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v493.0[r], v498.0[r], v322.0[r])));
									v500 = bsl_r(v324, v499, v322);
									v501 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r))));
									v502 = add_r(v494, splat(1u32 as u32));
									v506 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v502.0[r], v324.0[r])));
									v507 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v501.0[r], v506.0[r], v321.0[r])));
									v508 = bsl_r(v324, v507, v321);
									(v511, v512) = (v508, v500);
									break 'b73;
								} else {
									(v511, v512) = (v321, v322);
									break 'b73;
								}
							}
							if v325 {
								v514 = add_r(v291, splat(v73 as u32));
								(v290, v291, v292, v293, v294) = (v324, v514, v323, v511, v512);
								continue 'l46;
							} else {
								(v136, v137) = (v512, v511);
								break 'b14;
							}
						}
					} else {
						(v136, v137) = (v294, v293);
						break 'b14;
					}
				} else {
					(v136, v137) = (v294, v293);
					break 'b14;
				}
			}
		} else {
			(v136, v137) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b20: {
		if ((v73 != 1u32)) {
			v518 = mul_r(splat((2i64 as i32) as u32), v107);
			sta_u32(add64(splat64(v33 as u64), mul64(sx64(v518), splat64(4u64 as u64))), v19, v136);
			sta_u32(add64(splat64(v33 as u64), mul64(sx64(add_r(v518, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v19, v137);
			break 'b20;
		} else {
			break 'b20;
		}
	}
	(st.add(16) as *mut R<1>).write_unaligned(v19);
	(st.add(48) as *mut u32).write_unaligned(v73);
	(st.add(64) as *mut u32).write_unaligned(v110);
	(st.add(80) as *mut R<1>).write_unaligned(v112);
	(st.add(112) as *mut R<1>).write_unaligned(v113);
	(st.add(144) as *mut R<1>).write_unaligned(v121);
	(st.add(176) as *mut R<1>).write_unaligned(v126);
	(st.add(208) as *mut R<1>).write_unaligned(v128);
	(st.add(240) as *mut bool).write_unaligned(v129);
	(st.add(256) as *mut R<1>).write_unaligned(v136);
	(st.add(288) as *mut R<1>).write_unaligned(v137);
	return 1;
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7af86701e37faa4e(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v57: u32;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v67: u64;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v131: R<1>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	'b5: {
		v1 = k;
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v18 = (((v2 as u64)) as *const u32).read_unaligned();
		v20 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v22 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v24 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v8 != 0)) {
			v29 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v33 = (((v8.wrapping_add((((v9 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v29 >= v33)) {
				return 4294967295;
			} else {
				v38 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v43 = (((v8.wrapping_add((((v9.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v38 >= v43)) {
					return 4294967295;
				} else {
					v47 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v52 = (((v8.wrapping_add((((v9.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v47 >= v52)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v58 = iota(cx.lid0);
	v59 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	if ((v57 >= v18)) {
		return 4294967295;
	} else {
		v67 = v3.wrapping_add((((v57.wrapping_mul(v20.wrapping_add(1u32)) as u64)).wrapping_mul(4u64)));
		v71 = v4.wrapping_add((((v57.wrapping_mul(v22) as u64)).wrapping_mul(4u64)));
		v72 = v57.wrapping_mul(v26);
		v76 = v5.wrapping_add((((v72.wrapping_mul(v24) as u64)).wrapping_mul(12u64)));
		v79 = v6.wrapping_add((((v72 as u64)).wrapping_mul(12u64)));
		v81 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v85 = (((v67.wrapping_add((((v81 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v86 = add_r(splat(v85 as u32), v58);
		(v88, v89, v90, v91, v92) = (v1, v86, splat((0i64 as i32) as u32), splat((0i64 as i32) as u32), splat((0i64 as i32) as u32));
		'l12: loop {
			'b17: {
				v93 = any(&v88);
				if v93 {
					v107 = (((v67.wrapping_add((((v81.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v109 = clt_r(v89, splat(v107 as u32));
					v110 = and_r(v88, v109);
					v111 = any(&v110);
					if v111 {
						v116 = add64(splat64(v76 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 1])), splat64(12u64 as u64)));
						v118 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v110, v89), 12);
						v120 = bsl_r(v110, add_r(v90, v118), v90);
						v122 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v110, v89), 12);
						v124 = bsl_r(v110, add_r(v91, v122), v91);
						v126 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v110, v89), 12);
						v128 = bsl_r(v110, add_r(v92, v126), v92);
						if v111 {
							v131 = add_r(v89, splat(v59 as u32));
							(v88, v89, v90, v91, v92) = (v110, v131, v120, v124, v128);
							continue 'l12;
						} else {
							(v95, v96, v97) = (v120, v124, v128);
							break 'b17;
						}
					} else {
						(v95, v96, v97) = (v90, v91, v92);
						break 'b17;
					}
				} else {
					(v95, v96, v97) = (v90, v91, v92);
					break 'b17;
				}
			}
			'b22: {
				v99 = cne_r(v95, splat((0i64 as i32) as u32));
				v100 = and_r(v1, v99);
				v101 = any(&v100);
				if v101 {
					{ let a = [(v79.wrapping_add(0u64) as u64); 8]; let xs = words1(v95); let ys = [0; 8]; let b = bits(&v100); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v139 = cne_r(v96, splat((0i64 as i32) as u32));
				v140 = and_r(v1, v139);
				v141 = any(&v140);
				if v141 {
					{ let a = [(v79.wrapping_add(4u64) as u64); 8]; let xs = words1(v96); let ys = [0; 8]; let b = bits(&v140); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v148 = cne_r(v97, splat((0i64 as i32) as u32));
				v149 = and_r(v1, v148);
				v150 = any(&v149);
				if v150 {
					{ let a = [(v79.wrapping_add(8u64) as u64); 8]; let xs = words1(v97); let ys = [0; 8]; let b = bits(&v149); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b28;
				} else {
					break 'b28;
				}
			}
			(st.add(16) as *mut R<1>).write_unaligned(v1);
			(st.add(48) as *mut u64).write_unaligned(v79);
			return 1;
		}
	}
}

/// `rowBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b19ab6767ccd1e3(cx: Cx, k: R<1>) {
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
								v108 = i4d38008080a25f7a(cx, fp.wrapping_add(11264), v100, v69, v90);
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
			{ let v: R<1> = v84; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v12 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v61.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `rootWeightsBatchKernel`'s region 1 (Split(153, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80070ea90afd97e5(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v79: u64;
	let mut v58: R<1>;
	let mut v57: u32;
	let mut v7: u64;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v160: u64;
	let mut v161: u64;
	v58 = iota(cx.lid0);
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
	v79 = (st.add(64) as *const u64).read_unaligned();
	v155 = ceq_r(v58, splat(0u32 as u32));
	v156 = any(&v155);
	if v156 {
		v160 = v7.wrapping_add((((v57 as u64)).wrapping_mul(12u64)));
		v161 = v79.wrapping_add(0u64);
		core::ptr::copy((v161 as u64) as *const u8, (v160 as u64) as *mut u8, 12);
		return 4294967295;
	} else {
		return 4294967295;
	}
}

/// `markCodesKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i878c89d523df78b6(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v10: u32;
	let mut v12: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v24: u32;
	let mut v29: u32;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v33: u32;
	let mut v38: u32;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v10 = (((v2 as u64)) as *const u32).read_unaligned();
		v12 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v15 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v19 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v15 >= v19)) {
				return;
			} else {
				v24 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v29 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v24 >= v29)) {
					return;
				} else {
					v33 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v38 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v33 >= v38)) {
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
	v43 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v45 = cge_r(v43, splat(v10 as u32));
	v46 = bic_r(v1, v45);
	v47 = any(&v46);
	if v47 {
		v52 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(8 * r), v46.0[r])));
		v54 = clt_r(v52, splat(v12 as u32));
		v55 = bic_r(v46, v54);
		v56 = bsl_r(v55, splat(v12 as u32), v52);
		{ let i = words1(v56); stj_u32(v46, splat(1u32 as u32), |j| ((0u64.wrapping_add((v4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return;
	} else {
		return;
	}
}

/// `clearBucketsBatchKernel`'s region 3 (Split(197, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8878552ee4a9d6f1(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v31: u32;
	let mut v75: u32;
	let mut v109: u32;
	let mut v115: u32;
	let mut v116: u64;
	let mut v128: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v144: u32;
	let mut v0: R<1>;
	let mut v198: u32;
	v0 = R([vdupq_n_u32(u32::MAX); 1]);
	v31 = (st.add(368) as *const u32).read_unaligned();
	v75 = (st.add(384) as *const u32).read_unaligned();
	v109 = (st.add(400) as *const u32).read_unaligned();
	v115 = (st.add(416) as *const u32).read_unaligned();
	v116 = (st.add(432) as *const u64).read_unaligned();
	v128 = (st.add(448) as *const u64).read_unaligned();
	v131 = (st.add(464) as *const u64).read_unaligned();
	v135 = (st.add(480) as *const u64).read_unaligned();
	v137 = (st.add(496) as *const u64).read_unaligned();
	v139 = (st.add(512) as *const R<1>).read_unaligned();
	v141 = (st.add(544) as *const R<1>).read_unaligned();
	v144 = (st.add(576) as *const u32).read_unaligned();
	v198 = v144.wrapping_add(v75);
	if ((v198 < v109)) {
		v144 = v198;
		(st.add(368) as *mut u32).write_unaligned(v31);
		(st.add(384) as *mut u32).write_unaligned(v75);
		(st.add(400) as *mut u32).write_unaligned(v109);
		(st.add(416) as *mut u32).write_unaligned(v115);
		(st.add(432) as *mut u64).write_unaligned(v116);
		(st.add(448) as *mut u64).write_unaligned(v128);
		(st.add(464) as *mut u64).write_unaligned(v131);
		(st.add(480) as *mut u64).write_unaligned(v135);
		(st.add(496) as *mut u64).write_unaligned(v137);
		(st.add(512) as *mut R<1>).write_unaligned(v139);
		(st.add(544) as *mut R<1>).write_unaligned(v141);
		(st.add(576) as *mut u32).write_unaligned(v144);
		return 1;
	} else {
		return 4294967295;
	}
}

/// `predictForestKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b77cbea198629cd(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => ia02cb0cda21e8337(cx, k, st),
		1 => i2b501fef4cdff7b6(cx, k, st),
		_ => 4294967295,
	}
}

/// `numericBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fd27455c1910955(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<1>;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v35: u32;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v39: u32;
	let mut v44: u32;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v74: R<1>;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v71: R<1>;
	let mut v78: bool;
	let mut v84: bool;
	let mut v80: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v82: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v101: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v111: u32;
	'b5: {
		v2 = k;
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v14 = (((v3 as u64)) as *const u32).read_unaligned();
		v16 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v18 = (((v3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v7 != 0)) {
			v21 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v25 = (((v7.wrapping_add((((v8 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v21 >= v25)) {
				return;
			} else {
				v30 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v35 = (((v7.wrapping_add((((v8.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v30 >= v35)) {
					return;
				} else {
					v39 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v44 = (((v7.wrapping_add((((v8.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 >= v44)) {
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
	v49 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v51 = cge_r(v49, splat(v14 as u32));
	v52 = and_r(v2, v51);
	v53 = bic_r(v2, v52);
	v54 = any(&v53);
	if v54 {
		'b15: {
			v56 = cat_w(v49, R([vdupq_n_u32(0); 1]));
			v59 = ld_u64((0u64.wrapping_add((v4 as u64))) as *const u8, ix_on(v53, v49), 8);
			v61 = add64(splat64(v6 as u64), mul64(v56, splat64(4u64 as u64)));
			v64 = eq64(v59, splat64(((9223372036854775808u64 as i64)) as u64));
			v65 = bic_r(v53, v64);
			v66 = any(&v65);
			if v66 {
				(v74, v75, v76, v77) = (v65, 0u32, splat(0u32 as u32), splat(v16 as u32));
				'l14: loop {
					'b20: {
						v78 = any(&v74);
						if v78 {
							'b21: {
								v84 = (v75 < 32u32);
								if v84 {
									v88 = bsl_r(v74, clt_r(v76, v77), splat(if v84 { u32::MAX } else { 0 }));
									v91 = v88;
									break 'b21;
								} else {
									v91 = splat(if v84 { u32::MAX } else { 0 });
									break 'b21;
								}
							}
							v92 = v91;
							v93 = and_r(v74, v92);
							v94 = any(&v93);
							if v94 {
								v97 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v76, v77).0[r], vdupq_n_s32(-1))));
								v101 = ld_u64((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v93, v97), 8);
								v103 = lt64s(v101, v59);
								v104 = and_r(v93, v103);
								v105 = bic_r(v93, v103);
								v107 = bsl_r(v104, add_r(v97, splat(1u32 as u32)), v76);
								v108 = bsl_r(v105, v97, v77);
								if v94 {
									v111 = v75.wrapping_add(1u32);
									(v74, v75, v76, v77) = (v93, v111, v107, v108);
									continue 'l14;
								} else {
									v80 = v107;
									break 'b20;
								}
							} else {
								v80 = v76;
								break 'b20;
							}
						} else {
							v80 = v76;
							break 'b20;
						}
					}
					v82 = bsl_r(v65, add_r(splat(v18 as u32), v80), splat(0u32 as u32));
					v71 = v82;
					break 'b15;
				}
			} else {
				v71 = splat(0u32 as u32);
				break 'b15;
			}
		}
		{ let v: R<1> = v71; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v53.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `scanFlatTreesKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92514372c288a109(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<1>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v35: u32;
	let mut v40: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v60: u64;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v81: u32;
	'b5: {
		v0 = k;
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u32).read_unaligned();
		v14 = (((v1 as u64)) as *const u32).read_unaligned();
		if ((v3 != 0)) {
			v17 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v21 = (((v3.wrapping_add((((v4 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v17 >= v21)) {
				return;
			} else {
				v26 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v31 = (((v3.wrapping_add((((v4.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v26 >= v31)) {
					return;
				} else {
					v35 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v40 = (((v3.wrapping_add((((v4.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 >= v40)) {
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
	v45 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = and_r(v0, v47);
	v49 = bic_r(v0, v48);
	v50 = any(&v49);
	if v50 {
		if v50 {
			if ((0u32 < v14)) {
				(v54, v55, v56, v57) = (0u32, 0u32, 0u32, 0u32);
				'l16: loop {
					v60 = v2.wrapping_add((((v54 as u64)).wrapping_mul(32u64)));
					(((v60 as u64)) as *mut u32).write_unaligned(v55);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v56);
					(((v60.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v57);
					v67 = (((v60.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v68 = v55.wrapping_add(v67);
					v70 = (((v60.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v71 = v56.wrapping_add(v70);
					v73 = (((v60.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v74 = v57.wrapping_add(v73);
					if v50 {
						v81 = v54.wrapping_add(1u32);
						if v50 {
							if ((v81 < v14)) {
								(v54, v55, v56, v57) = (v81, v68, v71, v74);
								continue 'l16;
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

/// `rootWeightsBatchKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i948f534b5d15e225(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i7af86701e37faa4e(cx, k, st),
		1 => i55d6da6d24e78a23(cx, k, st),
		_ => 4294967295,
	}
}

/// `clearBucketsBatchKernel`'s region 1 (Join(27)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i949a123fb79d8a1b(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<1>;
	let mut v31: u32;
	let mut v75: u32;
	let mut v110: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: u32;
	let mut v62: R<1>;
	let mut v149: u16;
	let mut v150: u32;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v160: u64;
	let mut v167: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v0 = (st.add(16) as *const R<1>).read_unaligned();
	v31 = (st.add(48) as *const u32).read_unaligned();
	v75 = (st.add(64) as *const u32).read_unaligned();
	v110 = (st.add(80) as *const u32).read_unaligned();
	v116 = (st.add(96) as *const u32).read_unaligned();
	v117 = (st.add(112) as *const u64).read_unaligned();
	v129 = (st.add(128) as *const u64).read_unaligned();
	v132 = (st.add(144) as *const u64).read_unaligned();
	v136 = (st.add(160) as *const u64).read_unaligned();
	v138 = (st.add(176) as *const u64).read_unaligned();
	v140 = (st.add(192) as *const R<1>).read_unaligned();
	v142 = (st.add(224) as *const R<1>).read_unaligned();
	v145 = (st.add(256) as *const u32).read_unaligned();
	'b3: {
		v149 = (((v138.wrapping_add((((v145 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
		v150 = (v149 as u32);
		v152 = ceq_r(v62, splat(0u32 as u32));
		v153 = and_r(v0, v152);
		v154 = any(&v153);
		if v154 {
			v160 = v132.wrapping_add((((v149 as u64)).wrapping_mul(12u64)));
			core::ptr::copy((v117 as u64) as *const u8, (v160 as u64) as *mut u8, 12);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v167 = v136.wrapping_add((((v150.wrapping_mul(v31) as u64)).wrapping_mul(4u64)));
		v168 = clt_r(v62, splat(v116 as u32));
		v169 = v168;
		v170 = and_r(v0, v169);
		v173 = add64(splat64(v167 as u64), mul64(cat_w(v140, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v174 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v167 as u64))) as *const u32, v140.0[r], v170.0[r])));
		v177 = and_r(v168, cne_r(and_r(v174, v142), splat(0u32 as u32)));
		v178 = v177;
		v179 = and_r(v0, v178);
		v180 = any(&v179);
		if v180 {
			v183 = add_r(splat(v150.wrapping_mul(v116) as u32), v62);
			cpy(at(0u64.wrapping_add((v129 as u64)), v183, 12), [(v117 as u64); 8], &v179, 12);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	(st.add(16) as *mut R<1>).write_unaligned(v0);
	(st.add(48) as *mut u32).write_unaligned(v31);
	(st.add(64) as *mut u32).write_unaligned(v75);
	(st.add(80) as *mut u32).write_unaligned(v110);
	(st.add(96) as *mut u32).write_unaligned(v116);
	(st.add(112) as *mut u64).write_unaligned(v117);
	(st.add(128) as *mut u64).write_unaligned(v129);
	(st.add(144) as *mut u64).write_unaligned(v132);
	(st.add(160) as *mut u64).write_unaligned(v136);
	(st.add(176) as *mut u64).write_unaligned(v138);
	(st.add(192) as *mut R<1>).write_unaligned(v140);
	(st.add(224) as *mut R<1>).write_unaligned(v142);
	(st.add(256) as *mut u32).write_unaligned(v145);
	(st.add(272) as *mut R<2>).write_unaligned(v173);
	(st.add(336) as *mut R<1>).write_unaligned(v177);
	return 2;
}

/// `extract16BitRange32`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i984c36fb9b2107fe(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u16, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u16;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: i32;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	'b3: {
		v1 = k;
		v11 = 0u16;
		v13 = mul_r(splat(((a1 as u32)) as u32), a2);
		v14 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-5))));
		v16 = and_r(and_r(v13, splat(31)), splat(0xffff));
		v17 = (a1 as i32);
		v22 = { let w0 = words1(splat(v17 as u32)); let w1 = words1(and_r(sub_r(splat((32i64 as i32) as u32), v16), splat(0xffff))); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
		v23 = and_r(v22, splat(0xffff));
		v26 = and_r(sub_r(splat(v17 as u32), v23), splat(0xffff));
		v29 = ceq_r(v26, splat((0i64 as i32) as u32));
		v30 = and_r(v1, v29);
		v31 = bic_r(v1, v29);
		v32 = any(&v30);
		if v32 {
			v37 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v14.0[r], v30.0[r])));
			v38 = v23;
			v40 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v37.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31)))))));
			v42 = cge_r(v38, splat(32u32 as u32));
			v43 = bic_r(v30, v42);
			v48 = and_r(and_r(v40, bsl_r(v43, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v38.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v51 = v48;
			break 'b3;
		} else {
			v51 = splat(v11 as u32);
			break 'b3;
		}
	}
	'b6: {
		v52 = any(&v31);
		if v52 {
			v57 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v14.0[r], v31.0[r])));
			v58 = v23;
			v60 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31)))))));
			v62 = cge_r(v58, splat(32u32 as u32));
			v63 = bic_r(v31, v62);
			v69 = and_r(and_r(v60, bsl_r(v63, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v70 = add_r(v14, splat(1u32 as u32));
			v74 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v70.0[r], v31.0[r])));
			v75 = v26;
			v76 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v74.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32)))));
			v78 = cge_r(v75, splat(32u32 as u32));
			v79 = bic_r(v31, v78);
			v87 = bsl_r(v31, and_r(orr_r(v69, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v76, bsl_r(v79, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v75.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31))))))), splat(0xffff)), v51);
			v90 = v87;
			break 'b6;
		} else {
			v90 = v51;
			break 'b6;
		}
	}
	return v90;
}

/// `updatePartitionNumbersBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9eb6c7b4ca30481a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<1>;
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
	let mut v20: u32;
	let mut v40: i32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: bool;
	let mut v51: u32;
	let mut v55: u32;
	let mut v60: u32;
	let mut v65: u32;
	let mut v79: R<1>;
	let mut v69: u32;
	let mut v74: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v90: u32;
	let mut v88: u32;
	let mut v91: R<1>;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v101: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v113: u16;
	let mut v115: u16;
	let mut v116: u32;
	let mut v118: u32;
	let mut v122: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v147: u64;
	let mut v149: R<1>;
	let mut v150: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v158: bool;
	let mut v169: u32;
	let mut v178: u32;
	let mut v179: u32;
	let mut v181: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v162: u32;
	let mut v195: R<1>;
	let mut v218: R<1>;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: u16;
	let mut v222: i32;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v230: R<2>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v246: R<1>;
	let mut v260: R<2>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v267: R<2>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v274: R<2>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v296: R<1>;
	let mut v309: R<1>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v322: R<1>;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v343: R<1>;
	let mut v344: u32;
	let mut v345: u32;
	let mut v346: R<1>;
	let mut v347: u32;
	let mut v348: u32;
	let mut v350: u32;
	let mut v336: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v362: R<1>;
	let mut v405: u32;
	let mut v363: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v409: bool;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v384: R<1>;
	let mut v388: R<1>;
	let mut v390: R<2>;
	let mut v391: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v421: u64;
	let mut v425: R<1>;
	'b5: {
		v2 = R([vdupq_n_u32(u32::MAX); 1]);
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(17) as *const u32).read_unaligned();
		v40 = 0i32;
		v42 = (((v3 as u64)) as *const u32).read_unaligned();
		v44 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v48 = (((v3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v49 = (v19 != 0);
		if v49 {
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
	'b12: {
		v79 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v49 {
			v84 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v86 = v84.wrapping_mul(v85);
			v90 = v86;
			break 'b12;
		} else {
			v88 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v90 = v88;
			break 'b12;
		}
	}
	v91 = iota(cx.lid0);
	v92 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
	v93 = and_r(v91, splat(0xffff));
	if ((v92 >= v42)) {
		return;
	} else {
		v97 = (v92 as u64);
		v98 = v97.wrapping_mul(28u64);
		v99 = v5.wrapping_add(v98);
		v101 = (((v99.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v101 != 0u32)) {
			return;
		} else {
			v106 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v106 == 0u32)) {
				return;
			} else {
				v110 = v4.wrapping_add(v98);
				v111 = (((v99 as u64)) as *const u32).read_unaligned();
				v113 = (v111.wrapping_sub(1u32) as u16);
				v115 = (((v110.wrapping_add(18u64) as u64)) as *const u16).read_unaligned();
				v116 = (v115 as u32);
				v118 = v44.checked_div(2u32).unwrap_or(0).wrapping_add(2u32);
				v122 = v6.wrapping_add((((v92.wrapping_mul(v44) as u64)).wrapping_mul(2u64)));
				v126 = v7.wrapping_add((((v92.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
				v128 = v8.wrapping_add(v97.wrapping_mul(4u64));
				v132 = v9.wrapping_add((((v92.wrapping_mul(v118) as u64)).wrapping_mul(16u64)));
				v134 = (v92.wrapping_mul(v46) as u64);
				v135 = v10.wrapping_add(v134);
				v137 = (((v99.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v140 = v11.wrapping_add((((v137 as u64)).wrapping_mul(40u64)));
				v142 = v13.wrapping_add(v134.wrapping_mul(8u64));
				v147 = v18.wrapping_add((((v116.wrapping_mul(v44).wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				v149 = { let mut _a = [0u32; 8]; vst1q_u32(_a.as_mut_ptr(), R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-3)))).0[0]); splat(_a[0]) };
				v150 = v90.checked_div(8u32).unwrap_or(0);
				v152 = v44.wrapping_add(31u32).wrapping_shr(5u32 as u32);
				v153 = (words1(v149)[first(&v2) & 7] as u32);
				if ((v153 < v152)) {
					v156 = v153;
					'l21: loop {
						'b27: {
							'b26: {
								v158 = (((v113 as u32)) != 0u32);
								if v158 {
									v169 = (((v126.wrapping_add((((v156.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v169.wrapping_shr(((v156 & 31u32)) as u32) & 1u32)) == 0u32)) {
										break 'b27;
									} else {
										(v178, v179) = (0u32, 0u32);
										break 'b26;
									}
								} else {
									(v178, v179) = (0u32, 0u32);
									break 'b26;
								}
							}
							'l26: loop {
								'b32: {
									v181 = v156.wrapping_mul(32u32).wrapping_add(v178);
									v182 = v93;
									v183 = add_r(splat(v181 as u32), v182);
									v184 = clt_r(v183, splat(v44 as u32));
									v185 = v184;
									v186 = bic_r(v2, v185);
									v189 = add64(splat64(v122 as u64), mul64(cat_w(v183, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64)));
									v190 = ld_i16(base_on(&v185, 0u64.wrapping_add((v122 as u64))), ix_on(v185, v183), 2);
									v193 = and_r(bsl_r(v186, splat(0u32 as u32), v190), splat(0xffff));
									if v158 {
										v195 = v193;
										v218 = v195;
										break 'b32;
									} else {
										v197 = mul_r(splat(2u32 as u32), v183);
										v201 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v147 as u64))) as *const u32, v197.0[r], v185.0[r])));
										v203 = and_r(v184, ({ let w0 = words1(v201); let w1 = words1(splat(f32::from_bits(0u32).to_bits())); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
										v204 = v203;
										v205 = add_r(v197, splat(1u32 as u32));
										v209 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v147 as u64))) as *const u32, v205.0[r], v204.0[r])));
										v212 = and_r(v203, ({ let w0 = words1(v209); let w1 = words1(splat(f32::from_bits(0u32).to_bits())); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
										v213 = bic_r(v2, v212);
										v216 = bsl_r(v213, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
										v218 = v216;
										break 'b32;
									}
								}
								'b37: {
									v219 = and_r(v218, splat(0xffff));
									v220 = v219;
									v221 = ((-1i64 as i32) as u16);
									v222 = (v221 as i32);
									v225 = and_r(v184, cne_r(v220, splat(v222 as u32)));
									v226 = any(&v225);
									if v226 {
										v230 = add64(splat64(v142 as u64), mul64(cat_w(v219, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
										v231 = ld_u32((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v225, v219), 8);
										v232 = ceq_r(v231, splat((-1i64 as i32) as u32));
										v233 = v232;
										v234 = bic_r(v225, v233);
										v235 = add64(v230, splat64(4u64 as u64));
										v236 = ld_u32(base_on(&v234, 0u64.wrapping_add((v142 as u64)).wrapping_add(4u64)), ix_on(v234, v219), 8);
										v239 = orr_r(v232, ceq_r(v236, splat((-1i64 as i32) as u32)));
										v240 = and_r(v225, v239);
										v241 = bic_r(v225, v239);
										v242 = bsl_r(v240, splat(v221 as u32), v219);
										v243 = any(&v241);
										if v243 {
											'b44: {
												v260 = add64(splat64(v140 as u64), mul64(cat_w(v242, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
												v262 = ld_i16((0u64.wrapping_add((v140 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v241, v242), 40);
												v264 = ld_i16((0u64.wrapping_add((v140 as u64)).wrapping_add(6u64)) as *const u8, ix_on(v241, v242), 40);
												v265 = and_r(v264, splat(0xffff));
												v267 = mul64(sx64(v262), splat64(4u64 as u64));
												v269 = lda_u32(add64(splat64(v17 as u64), v267), v241);
												v271 = lda_u32(add64(splat64(v15 as u64), v267), v241);
												v274 = add64(splat64(v14 as u64), mul64(cat_w(v271, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v276 = lda_u32(add64(splat64(v16 as u64), v267), v241);
												v278 = i26b0281e6bbe8f25(cx, fp.wrapping_add(31232), v241, v274, and_r(v276, splat(0xffff)), v183);
												v280 = ceq_r(v269, splat(1u32 as u32));
												v281 = bic_r(v241, v280);
												v282 = v278;
												v283 = v265;
												v285 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v282.0[r]), vreinterpretq_s32_u32(v283.0[r])))), splat(1));
												v286 = any(&v281);
												if v286 {
													'b46: {
														v290 = ceq_r(v269, splat(2u32 as u32));
														v291 = and_r(v281, v290);
														v292 = bic_r(v281, v290);
														v293 = any(&v291);
														if v293 {
															v309 = ld_u32((0u64.wrapping_add((v140 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v291, v242), 40);
															v313 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v309, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v314 = v278;
															v315 = clt_r(v314, splat(512u32 as u32));
															v316 = v315;
															v317 = and_r(v291, v316);
															v322 = lda_u32(add64(v313, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v314.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v317);
															v329 = and_r(ceq_r(and_r(v315, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v322.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v314, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
															v332 = v329;
															break 'b46;
														} else {
															v332 = splat(v40 as u32);
															break 'b46;
														}
													}
													v336 = bsl_r(v281, bsl_r(v292, and_r(cne_r(v282, v283), splat(1)), v332), v285);
													v296 = v336;
													break 'b44;
												} else {
													v296 = v285;
													break 'b44;
												}
											}
											v299 = cne_r(and_r(v296, splat(0xffff)), R([vdupq_n_u32(0); 1]));
											v300 = and_r(v241, v299);
											v301 = bic_r(v241, v299);
											v302 = ld_u32(base_on(&v300, 0u64.wrapping_add((v142 as u64)).wrapping_add(4u64)), ix_on(v300, v219), 8);
											v303 = ld_u32(base_on(&v301, 0u64.wrapping_add((v142 as u64))), ix_on(v301, v219), 8);
											v306 = bsl_r(v241, and_r(bsl_r(v301, v303, v302), splat(0xffff)), v242);
											v246 = v306;
											break 'b37;
										} else {
											v246 = v242;
											break 'b37;
										}
									} else {
										v246 = v219;
										break 'b37;
									}
								}
								'b45: {
									v247 = v246;
									v249 = and_r(v184, cne_r(v247, v220));
									v250 = cne_r(v247, splat(v222 as u32));
									v251 = and_r(v249, v250);
									v255 = and_r(v184, cne_r(v247, v193));
									v256 = any(&v255);
									if v256 {
										{ let i = words1(v183); stj_u16(v255, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v246.0[r])))))), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
										break 'b45;
									} else {
										break 'b45;
									}
								}
								'b51: {
									v343 = and_r(v184, v250);
									v344 = bits(&v343) as u32;
									v345 = (v179 | v344);
									v346 = v251;
									v347 = bits(&v346) as u32;
									v348 = (v347.count_ones() as u32);
									v350 = (((v348 as u16)) as u32);
									if ((v350 != 0u32)) {
										'b52: {
											v354 = ceq_r(v182, splat(0u32 as u32));
											v355 = any(&v354);
											if v355 {
												v358 = { let b = bits(&v354); let x = (v350 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v128 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v359 = bsl_r(v354, v358, splat(0u32 as u32));
												v362 = v359;
												break 'b52;
											} else {
												v362 = splat(0u32 as u32);
												break 'b52;
											}
										}
										v363 = { let mut _a = [0u32; 8]; vst1q_u32(_a.as_mut_ptr(), v362.0[0]); splat(_a[0]) };
										v367 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v347 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v182.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
										v368 = and_r(v367, splat(0xffff));
										v369 = any(&v346);
										if v369 {
											v373 = ld_u8((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v346, v246), 1);
											v374 = v373;
											v375 = fla((fp as u64).wrapping_add(26368), 16);
											zrob((fp as u64).wrapping_add(26368), &v346, 16);
											{ let i = words1(iota(0)); stj_u32(v346, v183, |j| (((fp as u64).wrapping_add(26368)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v378 = fla((fp as u64).wrapping_add(26372), 16);
											{ let i = words1(iota(0)); stj_u16(v346, v246, |j| (((fp as u64).wrapping_add(26372)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v380 = fla((fp as u64).wrapping_add(26374), 16);
											{ let i = words1(iota(0)); stj_u16(v346, v374, |j| (((fp as u64).wrapping_add(26374)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v382 = fla((fp as u64).wrapping_add(26376), 16);
											zro(at((fp as u64).wrapping_add(26376), iota(0), 16), &v346, 8);
											v384 = mul_r(splat(2u32 as u32), v183);
											v388 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v147 as u64))) as *const u32, v384.0[r], v346.0[r])));
											{ let i = words1(iota(0)); stj_u32(v346, v388, |j| (((fp as u64).wrapping_add(26376)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v390 = fla((fp as u64).wrapping_add(26380), 16);
											v391 = add_r(v384, splat(1u32 as u32));
											v395 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v147 as u64))) as *const u32, v391.0[r], v346.0[r])));
											{ let i = words1(iota(0)); stj_u32(v346, v395, |j| (((fp as u64).wrapping_add(26380)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v398 = add_r(v363, v368);
											cpy(at(0u64.wrapping_add((v132 as u64)), v398, 16), at((fp as u64).wrapping_add(26368), iota(0), 16), &v346, 16);
											break 'b51;
										} else {
											break 'b51;
										}
									} else {
										break 'b51;
									}
								}
								v405 = v178.wrapping_add(8u32);
								if ((v405 < 32u32)) {
									(v178, v179) = (v405, v345);
									continue 'l26;
								} else {
									'b59: {
										v409 = (v345 == 0u32);
										if v409 {
											v411 = ceq_r(v182, splat(0u32 as u32));
											v414 = v411;
											break 'b59;
										} else {
											v414 = splat(if v409 { u32::MAX } else { 0 });
											break 'b59;
										}
									}
									v415 = v414;
									v416 = any(&v415);
									if v416 {
										v421 = v126.wrapping_add((((v156.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
										{ let b = bits(&v415); let xs = words1(splat(((!1u32.wrapping_shl(((v156 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r & x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v421 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
										break 'b27;
									} else {
										break 'b27;
									}
								}
							}
						}
						v162 = v156.wrapping_add(v150);
						if ((v162 < v152)) {
							v156 = v162;
							continue 'l21;
						} else {
							return;
						}
					}
				} else {
					return;
				}
			}
		}
	}
}

