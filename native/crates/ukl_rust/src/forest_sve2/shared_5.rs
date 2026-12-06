//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `countFlatTreesBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ibb7720acd7441292(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v6: R<2>;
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

/// `emitFlatTreesBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ibceb8963784cd032(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v6: R<2>;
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
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v80: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v99: u64;
	let mut v100: u32;
	let mut v102: u32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v106: u32;
	let mut v107: u64;
	let mut v108: u32;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: i32;
	let mut v123: f32;
	let mut v124: u64;
	let mut v125: i32;
	let mut v127: f32;
	let mut v128: f32;
	let mut v129: u32;
	let mut v133: u64;
	let mut v136: u32;
	let mut v141: u64;
	let mut v144: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v170: u32;
	let mut v171: u32;
	let mut v172: u32;
	let mut v173: i32;
	let mut v174: u32;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u64;
	let mut v179: u32;
	let mut v181: u8;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u8;
	let mut v185: u32;
	let mut v191: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v197: i16;
	let mut v201: u32;
	let mut v203: u16;
	let mut v206: u8;
	let mut v209: u8;
	let mut v210: u64;
	let mut v211: i16;
	let mut v212: u32;
	let mut v225: u32;
	let mut v226: u32;
	let mut v228: u32;
	let mut v229: u64;
	let mut v230: u32;
	let mut v231: u32;
	let mut v263: u32;
	let mut v234: u32;
	let mut v235: u32;
	let mut v442: u64;
	let mut v443: u64;
	let mut v445: u64;
	let mut v448: u32;
	let mut v450: u64;
	let mut v452: u64;
	let mut v454: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: i32;
	let mut v222: u32;
	let mut v267: u64;
	let mut v272: u32;
	let mut v274: bool;
	let mut v236: u32;
	let mut v237: u32;
	let mut v238: u32;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u64;
	let mut v247: u64;
	let mut v249: u64;
	let mut v251: u64;
	let mut v253: u64;
	let mut v257: u64;
	let mut v458: u64;
	let mut v459: i16;
	let mut v476: bool;
	let mut v477: u32;
	let mut v223: bool;
	let mut v278: u32;
	let mut v286: i32;
	let mut v298: i32;
	let mut v289: u64;
	let mut v292: u32;
	let mut v294: u8;
	let mut v464: u64;
	let mut v467: u64;
	let mut v469: i16;
	let mut v470: u32;
	let mut v471: u64;
	let mut v472: u32;
	let mut v276: u32;
	let mut v300: u64;
	let mut v302: u64;
	let mut v304: u32;
	let mut v310: u64;
	let mut v317: u64;
	let mut v479: u32;
	let mut v480: i16;
	let mut v482: u32;
	let mut v485: u64;
	let mut v486: u64;
	let mut v488: u64;
	let mut v489: u32;
	let mut v531: u64;
	let mut v532: u64;
	let mut v537: u64;
	let mut v542: u32;
	let mut v544: u32;
	let mut v545: u32;
	let mut v546: u32;
	let mut v547: u64;
	let mut v548: i32;
	let mut v550: f32;
	let mut v551: u64;
	let mut v552: i32;
	let mut v554: f32;
	let mut v555: f32;
	let mut v556: u32;
	let mut v559: u64;
	let mut v565: u64;
	let mut v571: u64;
	let mut v321: i16;
	let mut v338: bool;
	let mut v339: u32;
	let mut v494: u64;
	let mut v495: i16;
	let mut v326: u64;
	let mut v329: u64;
	let mut v331: i16;
	let mut v332: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v500: u64;
	let mut v501: i16;
	let mut v341: u32;
	let mut v342: i16;
	let mut v344: u32;
	let mut v347: u64;
	let mut v348: u64;
	let mut v350: u64;
	let mut v351: u32;
	let mut v398: u64;
	let mut v399: u64;
	let mut v404: u64;
	let mut v409: u32;
	let mut v411: u32;
	let mut v412: u32;
	let mut v413: u32;
	let mut v414: u64;
	let mut v415: i32;
	let mut v417: f32;
	let mut v418: u64;
	let mut v419: i32;
	let mut v421: f32;
	let mut v422: f32;
	let mut v423: u32;
	let mut v426: u64;
	let mut v432: u64;
	let mut v435: u64;
	let mut v506: u64;
	let mut v507: i32;
	let mut v508: u64;
	let mut v509: i32;
	let mut v356: u64;
	let mut v357: i16;
	let mut v514: u64;
	let mut v515: i32;
	let mut v516: u64;
	let mut v517: i32;
	let mut v362: u64;
	let mut v363: i16;
	let mut v522: u64;
	let mut v523: i32;
	let mut v524: u64;
	let mut v525: i32;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: i32;
	let mut v372: u64;
	let mut v373: i32;
	let mut v380: u64;
	let mut v381: i32;
	let mut v382: u64;
	let mut v383: i32;
	let mut v389: u64;
	let mut v390: i32;
	let mut v391: u64;
	let mut v392: i32;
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
		v44 = false;
		v45 = (((v7 as u64)) as *const u32).read_unaligned();
		v47 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v19 != 0)) {
			v52 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v56 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v52 >= v56)) {
				return;
			} else {
				v61 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v66 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v61 >= v66)) {
					return;
				} else {
					v70 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v75 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v70 >= v75)) {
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
	v80 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v80 >= v45)) {
		return;
	} else {
		v84 = (fp as u64).wrapping_add(14080);
		v85 = (v80 as u64);
		v87 = v15.wrapping_add(v85.wrapping_mul(32u64));
		core::ptr::copy((v87 as u64) as *const u8, (v84 as u64) as *mut u8, 32);
		v89 = (fp as u64).wrapping_add(14108);
		v90 = (((v89 as u64)) as *const u32).read_unaligned();
		if ((((v90 & 2147483648u32)) == 0u32)) {
			return;
		} else {
			v99 = v15.wrapping_add((((v80.checked_div(v47).unwrap_or(0).wrapping_mul(v47) as u64)).wrapping_mul(32u64)));
			v100 = (((v99 as u64)) as *const u32).read_unaligned();
			v102 = (((v99.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v104 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v105 = (((v84 as u64)) as *const u32).read_unaligned();
			v106 = v105.wrapping_sub(v100);
			v107 = (fp as u64).wrapping_add(14088);
			v108 = (((v107 as u64)) as *const u32).read_unaligned();
			v109 = v108.wrapping_sub(v102);
			v110 = (fp as u64).wrapping_add(14096);
			v111 = (((v110 as u64)) as *const u32).read_unaligned();
			v112 = v111.wrapping_sub(v104);
			v113 = (fp as u64).wrapping_add(14084);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			if ((v114 == 0u32)) {
				v117 = (fp as u64).wrapping_add(17152);
				v119 = v10.wrapping_add(v85.wrapping_mul(12u64));
				core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 12);
				v121 = (((v117 as u64)) as *const i32).read_unaligned();
				v123 = (((v121 as f32)) * f32::from_bits(813694976u32));
				v124 = (fp as u64).wrapping_add(17156);
				v125 = (((v124 as u64)) as *const i32).read_unaligned();
				v127 = (((v125 as f32)) * f32::from_bits(813694976u32));
				v128 = (v123 + v127);
				v129 = (((v107 as u64)) as *const u32).read_unaligned();
				v133 = v17.wrapping_add((((v129.wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				(((v133 as u64)) as *mut f32).write_unaligned(((v123 / v128)));
				v136 = (((v107 as u64)) as *const u32).read_unaligned();
				v141 = v17.wrapping_add((((v136.wrapping_mul(2u32).wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
				(((v141 as u64)) as *mut f32).write_unaligned(((v127 / v128)));
				v144 = v87.wrapping_add(24u64);
				(((v144 as u64)) as *mut i32).write_unaligned(((((v109 as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
				return;
			} else {
				v150 = (fp as u64).wrapping_add(17152);
				v152 = v9.wrapping_add(v85.wrapping_mul(28u64));
				core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 28);
				v157 = v11.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(8u64)));
				v158 = (((v150 as u64)) as *const u32).read_unaligned();
				v159 = v26.wrapping_add(0u64);
				v161 = (((v157.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				(((v159 as u64)) as *mut u32).write_unaligned(v161);
				(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v28.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(((v29.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(v170, v171, v172, v173, v174) = (1u32, 0u32, 0u32, (0i64 as i32), 0u32);
				'l16: loop {
					'b27: {
						v175 = v170.wrapping_sub(1u32);
						v176 = (v175 as u64);
						v177 = v176.wrapping_mul(4u64);
						v179 = (((v26.wrapping_add(v177) as u64)) as *const u32).read_unaligned();
						v181 = (((v28.wrapping_add(v176) as u64)) as *const u8).read_unaligned();
						v182 = (v181 as u32);
						v183 = v29.wrapping_add(v176);
						v184 = (((v183 as u64)) as *const u8).read_unaligned();
						v185 = (v184 as u32);
						if ((v185 == 0u32)) {
							'b24: {
								v191 = (fp as u64).wrapping_add(21248);
								v192 = (v179 as u64);
								v194 = v12.wrapping_add(v192.wrapping_mul(40u64));
								core::ptr::copy((v194 as u64) as *const u8, (v191 as u64) as *mut u8, 40);
								v196 = (fp as u64).wrapping_add(21252);
								v197 = (((v196 as u64)) as *const i16).read_unaligned();
								v201 = (((v8.wrapping_add((((v197 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v203 = (((v201 & 65535u32)) as u16);
								v206 = (((v201.wrapping_shr(16u32 as u32) & 255u32)) as u8);
								v209 = (((v201.wrapping_shr(24u32 as u32) & 255u32)) as u8);
								v210 = (fp as u64).wrapping_add(21254);
								v211 = (((v210 as u64)) as *const i16).read_unaligned();
								v212 = (v211 as u32);
								if ((((v209 as u32)) == 2u32)) {
									v225 = v112.wrapping_add(v171);
									v226 = (((v110 as u64)) as *const u32).read_unaligned();
									v228 = v226.wrapping_add(v171).wrapping_mul(16u32);
									v229 = (fp as u64).wrapping_add(21284);
									v230 = (((v229 as u64)) as *const u32).read_unaligned();
									v231 = v230.wrapping_mul(16u32);
									v263 = 0u32;
									'l23: loop {
										'b39: {
											v267 = v18.wrapping_add((((v228.wrapping_add(v263) as u64)).wrapping_mul(4u64)));
											v272 = (((v13.wrapping_add((((v231.wrapping_add(v263) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v267 as u64)) as *mut u32).write_unaligned(v272);
											v274 = any(&v6);
											if v274 {
												v278 = v263.wrapping_add(1u32);
												if v274 {
													if ((v278 < 16u32)) {
														v263 = v278;
														continue 'l23;
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											} else {
												break 'b39;
											}
										}
										v276 = v171.wrapping_add(1u32);
										(v234, v235) = (v225, v276);
										break 'b24;
									}
								} else {
									(v234, v235) = (v212, v171);
									break 'b24;
								}
							}
							'b40: {
								v236 = v172.wrapping_add(1u32);
								v237 = (((v84 as u64)) as *const u32).read_unaligned();
								v238 = v237.wrapping_add(v172);
								v241 = (((v106.wrapping_add(v172) as i32)) as u32);
								v242 = (fp as u64).wrapping_add(24576);
								core::ptr::write_bytes((v242 as u64) as *mut u8, 0, 16);
								(((v242 as u64)) as *mut u16).write_unaligned(v203);
								v245 = (fp as u64).wrapping_add(24578);
								(((v245 as u64)) as *mut u8).write_unaligned(v206);
								v247 = (fp as u64).wrapping_add(24579);
								(((v247 as u64)) as *mut u8).write_unaligned(v209);
								v249 = (fp as u64).wrapping_add(24580);
								(((v249 as u64)) as *mut u32).write_unaligned(v234);
								v251 = (fp as u64).wrapping_add(24584);
								(((v251 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v253 = (fp as u64).wrapping_add(24588);
								(((v253 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v257 = v16.wrapping_add((((v238 as u64)).wrapping_mul(16u64)));
								core::ptr::copy((v242 as u64) as *const u8, (v257 as u64) as *mut u8, 16);
								(((v27.wrapping_add(v177) as u64)) as *mut u32).write_unaligned(v238);
								if ((v170 == 1u32)) {
									v286 = (v241 as i32);
									v298 = v286;
									break 'b40;
								} else {
									v289 = (v175.wrapping_sub(1u32) as u64);
									v292 = (((v27.wrapping_add(v289.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
									v294 = (((v29.wrapping_add(v289) as u64)) as *const u8).read_unaligned();
									if ((((v294 as u32)) == 1u32)) {
										v310 = v16.wrapping_add((((v292 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
										(((v310 as u64)) as *mut i32).write_unaligned(((v241 as i32)));
										v298 = v173;
										break 'b40;
									} else {
										v317 = v16.wrapping_add((((v292 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
										(((v317 as u64)) as *mut i32).write_unaligned(((v241 as i32)));
										v298 = v173;
										break 'b40;
									}
								}
							}
							'b58: {
								(((v183 as u64)) as *mut u8).write_unaligned(1u8);
								v300 = (fp as u64).wrapping_add(25344);
								v302 = v14.wrapping_add(v192.wrapping_mul(4u64));
								core::ptr::copy((v302 as u64) as *const u8, (v300 as u64) as *mut u8, 4);
								v304 = v182.wrapping_add(1u32);
								if ((v304 < v158)) {
									v321 = (((v300 as u64)) as *const i16).read_unaligned();
									if ((((v321 as i32)) >= (0i64 as i32))) {
										v326 = (fp as u64).wrapping_add(26112);
										v329 = v157.wrapping_add((((v304 as u64)).wrapping_mul(8u64)));
										core::ptr::copy((v329 as u64) as *const u8, (v326 as u64) as *mut u8, 8);
										v331 = (((v300 as u64)) as *const i16).read_unaligned();
										v332 = (v331 as u32);
										v333 = (fp as u64).wrapping_add(26116);
										v334 = (((v333 as u64)) as *const u32).read_unaligned();
										if ((v332 < v334)) {
											v341 = (((v326 as u64)) as *const u32).read_unaligned();
											v342 = (((v300 as u64)) as *const i16).read_unaligned();
											v344 = v341.wrapping_add(((v342 as u32)));
											v347 = v12.wrapping_add((((v344 as u64)).wrapping_mul(40u64)));
											v348 = (fp as u64).wrapping_add(28160);
											core::ptr::copy((v347 as u64) as *const u8, (v348 as u64) as *mut u8, 40);
											v350 = (fp as u64).wrapping_add(28192);
											v351 = (((v350 as u64)) as *const u32).read_unaligned();
											if ((v351 == 0u32)) {
												(v338, v339) = (false, v344);
												break 'b58;
											} else {
												v356 = (fp as u64).wrapping_add(28164);
												v357 = (((v356 as u64)) as *const i16).read_unaligned();
												if ((((v357 as i32)) < (0i64 as i32))) {
													(v338, v339) = (false, v344);
													break 'b58;
												} else {
													v362 = (fp as u64).wrapping_add(28166);
													v363 = (((v362 as u64)) as *const i16).read_unaligned();
													if ((((v363 as i32)) < (0i64 as i32))) {
														(v338, v339) = (false, v344);
														break 'b58;
													} else {
														v368 = any(&v6);
														if v368 {
															v370 = (fp as u64).wrapping_add(28176);
															v371 = (((v370 as u64)) as *const i32).read_unaligned();
															v372 = (fp as u64).wrapping_add(28188);
															v373 = (((v372 as u64)) as *const i32).read_unaligned();
															if ((v371.wrapping_add(v373) == (0i64 as i32))) {
																(v338, v339) = (false, v344);
																break 'b58;
															} else {
																if v368 {
																	v380 = (fp as u64).wrapping_add(28168);
																	v381 = (((v380 as u64)) as *const i32).read_unaligned();
																	v382 = (fp as u64).wrapping_add(28180);
																	v383 = (((v382 as u64)) as *const i32).read_unaligned();
																	if ((v381.wrapping_add(v383) == (0i64 as i32))) {
																		(v338, v339) = (false, v344);
																		break 'b58;
																	} else {
																		v389 = (fp as u64).wrapping_add(28172);
																		v390 = (((v389 as u64)) as *const i32).read_unaligned();
																		v391 = (fp as u64).wrapping_add(28184);
																		v392 = (((v391 as u64)) as *const i32).read_unaligned();
																		if ((v390.wrapping_add(v392) == (0i64 as i32))) {
																			(v338, v339) = (false, v344);
																			break 'b58;
																		} else {
																			(v338, v339) = (true, v344);
																			break 'b58;
																		}
																	}
																} else {
																	(v338, v339) = (v44, v344);
																	break 'b58;
																}
															}
														} else {
															(v338, v339) = (v44, v344);
															break 'b58;
														}
													}
												}
											}
										} else {
											(v338, v339) = (false, 0u32);
											break 'b58;
										}
									} else {
										(v338, v339) = (false, 0u32);
										break 'b58;
									}
								} else {
									(v338, v339) = (false, 0u32);
									break 'b58;
								}
							}
							if v338 {
								v398 = (v170 as u64);
								v399 = v398.wrapping_mul(4u64);
								(((v26.wrapping_add(v399) as u64)) as *mut u32).write_unaligned(v339);
								(((v27.wrapping_add(v399) as u64)) as *mut u32).write_unaligned(0u32);
								v404 = v28.wrapping_add(v398);
								(((v404 as u64)) as *mut u8).write_unaligned(((v304 as u8)));
								(((v29.wrapping_add(v398) as u64)) as *mut u8).write_unaligned(0u8);
								v409 = v170.wrapping_add(1u32);
								(v218, v219, v220, v221, v222) = (v409, v235, v236, v298, v174);
								break 'b27;
							} else {
								v411 = v174.wrapping_add(1u32);
								v412 = (((v107 as u64)) as *const u32).read_unaligned();
								v413 = v412.wrapping_add(v174);
								v414 = (fp as u64).wrapping_add(21256);
								v415 = (((v414 as u64)) as *const i32).read_unaligned();
								v417 = (((v415 as f32)) * f32::from_bits(813694976u32));
								v418 = (fp as u64).wrapping_add(21260);
								v419 = (((v418 as u64)) as *const i32).read_unaligned();
								v421 = (((v419 as f32)) * f32::from_bits(813694976u32));
								v422 = (v417 + v421);
								v423 = v413.wrapping_mul(2u32);
								v426 = v17.wrapping_add((((v423 as u64)).wrapping_mul(4u64)));
								(((v426 as u64)) as *mut f32).write_unaligned(((v417 / v422)));
								v432 = v17.wrapping_add((((v423.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v432 as u64)) as *mut f32).write_unaligned(((v421 / v422)));
								v435 = v257.wrapping_add(8u64);
								(((v435 as u64)) as *mut i32).write_unaligned(((((v109.wrapping_add(v174) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
								(v218, v219, v220, v221, v222) = (v170, v235, v236, v298, v411);
								break 'b27;
							}
						} else {
							if ((v185 == 1u32)) {
								'b34: {
									v442 = (fp as u64).wrapping_add(21248);
									v443 = (v179 as u64);
									v445 = v12.wrapping_add(v443.wrapping_mul(40u64));
									core::ptr::copy((v445 as u64) as *const u8, (v442 as u64) as *mut u8, 40);
									v448 = (((v27.wrapping_add(v177) as u64)) as *const u32).read_unaligned();
									(((v183 as u64)) as *mut u8).write_unaligned(2u8);
									v450 = (fp as u64).wrapping_add(24576);
									v452 = v14.wrapping_add(v443.wrapping_mul(4u64));
									core::ptr::copy((v452 as u64) as *const u8, (v450 as u64) as *mut u8, 4);
									v454 = v182.wrapping_add(1u32);
									if ((v454 < v158)) {
										v458 = (fp as u64).wrapping_add(24578);
										v459 = (((v458 as u64)) as *const i16).read_unaligned();
										if ((((v459 as i32)) >= (0i64 as i32))) {
											v464 = (fp as u64).wrapping_add(25344);
											v467 = v157.wrapping_add((((v454 as u64)).wrapping_mul(8u64)));
											core::ptr::copy((v467 as u64) as *const u8, (v464 as u64) as *mut u8, 8);
											v469 = (((v458 as u64)) as *const i16).read_unaligned();
											v470 = (v469 as u32);
											v471 = (fp as u64).wrapping_add(25348);
											v472 = (((v471 as u64)) as *const u32).read_unaligned();
											if ((v470 < v472)) {
												v479 = (((v464 as u64)) as *const u32).read_unaligned();
												v480 = (((v458 as u64)) as *const i16).read_unaligned();
												v482 = v479.wrapping_add(((v480 as u32)));
												v485 = v12.wrapping_add((((v482 as u64)).wrapping_mul(40u64)));
												v486 = (fp as u64).wrapping_add(28160);
												core::ptr::copy((v485 as u64) as *const u8, (v486 as u64) as *mut u8, 40);
												v488 = (fp as u64).wrapping_add(28192);
												v489 = (((v488 as u64)) as *const u32).read_unaligned();
												if ((v489 == 0u32)) {
													(v476, v477) = (false, v482);
													break 'b34;
												} else {
													v494 = (fp as u64).wrapping_add(28164);
													v495 = (((v494 as u64)) as *const i16).read_unaligned();
													if ((((v495 as i32)) < (0i64 as i32))) {
														(v476, v477) = (false, v482);
														break 'b34;
													} else {
														v500 = (fp as u64).wrapping_add(28166);
														v501 = (((v500 as u64)) as *const i16).read_unaligned();
														if ((((v501 as i32)) < (0i64 as i32))) {
															(v476, v477) = (false, v482);
															break 'b34;
														} else {
															v506 = (fp as u64).wrapping_add(28176);
															v507 = (((v506 as u64)) as *const i32).read_unaligned();
															v508 = (fp as u64).wrapping_add(28188);
															v509 = (((v508 as u64)) as *const i32).read_unaligned();
															if ((v507.wrapping_add(v509) == (0i64 as i32))) {
																(v476, v477) = (false, v482);
																break 'b34;
															} else {
																v514 = (fp as u64).wrapping_add(28168);
																v515 = (((v514 as u64)) as *const i32).read_unaligned();
																v516 = (fp as u64).wrapping_add(28180);
																v517 = (((v516 as u64)) as *const i32).read_unaligned();
																if ((v515.wrapping_add(v517) == (0i64 as i32))) {
																	(v476, v477) = (false, v482);
																	break 'b34;
																} else {
																	v522 = (fp as u64).wrapping_add(28172);
																	v523 = (((v522 as u64)) as *const i32).read_unaligned();
																	v524 = (fp as u64).wrapping_add(28184);
																	v525 = (((v524 as u64)) as *const i32).read_unaligned();
																	if ((v523.wrapping_add(v525) == (0i64 as i32))) {
																		(v476, v477) = (false, v482);
																		break 'b34;
																	} else {
																		(v476, v477) = (true, v482);
																		break 'b34;
																	}
																}
															}
														}
													}
												}
											} else {
												(v476, v477) = (false, 0u32);
												break 'b34;
											}
										} else {
											(v476, v477) = (false, 0u32);
											break 'b34;
										}
									} else {
										(v476, v477) = (false, 0u32);
										break 'b34;
									}
								}
								if v476 {
									v531 = (v170 as u64);
									v532 = v531.wrapping_mul(4u64);
									(((v26.wrapping_add(v532) as u64)) as *mut u32).write_unaligned(v477);
									(((v27.wrapping_add(v532) as u64)) as *mut u32).write_unaligned(0u32);
									v537 = v28.wrapping_add(v531);
									(((v537 as u64)) as *mut u8).write_unaligned(((v454 as u8)));
									(((v29.wrapping_add(v531) as u64)) as *mut u8).write_unaligned(0u8);
									v542 = v170.wrapping_add(1u32);
									(v218, v219, v220, v221, v222) = (v542, v171, v172, v173, v174);
									break 'b27;
								} else {
									v544 = v174.wrapping_add(1u32);
									v545 = (((v107 as u64)) as *const u32).read_unaligned();
									v546 = v545.wrapping_add(v174);
									v547 = (fp as u64).wrapping_add(21268);
									v548 = (((v547 as u64)) as *const i32).read_unaligned();
									v550 = (((v548 as f32)) * f32::from_bits(813694976u32));
									v551 = (fp as u64).wrapping_add(21272);
									v552 = (((v551 as u64)) as *const i32).read_unaligned();
									v554 = (((v552 as f32)) * f32::from_bits(813694976u32));
									v555 = (v550 + v554);
									v556 = v546.wrapping_mul(2u32);
									v559 = v17.wrapping_add((((v556 as u64)).wrapping_mul(4u64)));
									(((v559 as u64)) as *mut f32).write_unaligned(((v550 / v555)));
									v565 = v17.wrapping_add((((v556.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									(((v565 as u64)) as *mut f32).write_unaligned(((v554 / v555)));
									v571 = v16.wrapping_add((((v448 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
									(((v571 as u64)) as *mut i32).write_unaligned(((((v109.wrapping_add(v174) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
									(v218, v219, v220, v221, v222) = (v170, v171, v172, v173, v544);
									break 'b27;
								}
							} else {
								(v218, v219, v220, v221, v222) = (v175, v171, v172, v173, v174);
								break 'b27;
							}
						}
					}
					'b49: {
						v223 = any(&v6);
						if v223 {
							if ((v218 > 0u32)) {
								(v170, v171, v172, v173, v174) = (v218, v219, v220, v221, v222);
								continue 'l16;
							} else {
								break 'b49;
							}
						} else {
							break 'b49;
						}
					}
					(((v87.wrapping_add(24u64) as u64)) as *mut i32).write_unaligned(v221);
					return;
				}
			}
		}
	}
}

/// `numericBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic4a6d3e3e8a5ea99(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<2>;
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
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v39: u32;
	let mut v44: u32;
	let mut v55: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v73: R<2>;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v70: R<2>;
	let mut v77: bool;
	let mut v83: bool;
	let mut v79: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v81: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v110: u32;
	'b5: {
		v2 = R([vdupq_n_u32(u32::MAX); 2]);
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
	v52 = bic_r(v2, v51);
	v53 = any(&v52);
	if v53 {
		'b15: {
			v55 = cat_w(v49, R([vdupq_n_u32(0); 2]));
			v58 = ld_u64((0u64.wrapping_add((v4 as u64))) as *const u8, ix_on(v52, v49), 8);
			v60 = add64(splat64(v6 as u64), mul64(v55, splat64(4u64 as u64)));
			v63 = eq64(v58, splat64(((9223372036854775808u64 as i64)) as u64));
			v64 = bic_r(v52, v63);
			v65 = any(&v64);
			if v65 {
				(v73, v74, v75, v76) = (v64, 0u32, splat(0u32 as u32), splat(v16 as u32));
				'l14: loop {
					'b20: {
						v77 = any(&v73);
						if v77 {
							'b21: {
								v83 = (v74 < 32u32);
								if v83 {
									v87 = bsl_r(v73, clt_r(v75, v76), splat(if v83 { u32::MAX } else { 0 }));
									v90 = v87;
									break 'b21;
								} else {
									v90 = splat(if v83 { u32::MAX } else { 0 });
									break 'b21;
								}
							}
							v91 = v90;
							v92 = and_r(v73, v91);
							v93 = any(&v92);
							if v93 {
								v96 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v75, v76).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
								v100 = ld_u64((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v92, v96), 8);
								v102 = lt64s(v100, v58);
								v103 = and_r(v92, v102);
								v104 = bic_r(v92, v102);
								v106 = bsl_r(v103, add_r(v96, splat(1u32 as u32)), v75);
								v107 = bsl_r(v104, v96, v76);
								if v93 {
									v110 = v74.wrapping_add(1u32);
									(v73, v74, v75, v76) = (v92, v110, v106, v107);
									continue 'l14;
								} else {
									v79 = v106;
									break 'b20;
								}
							} else {
								v79 = v75;
								break 'b20;
							}
						} else {
							v79 = v75;
							break 'b20;
						}
					}
					v81 = bsl_r(v64, add_r(splat(v18 as u32), v79), splat(0u32 as u32));
					v70 = v81;
					break 'b15;
				}
			} else {
				v70 = splat(0u32 as u32);
				break 'b15;
			}
		}
		{ let v: R<2> = v70; for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v52.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic4e3fc66b026268e(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v58: R<2>;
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
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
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
						v116 = add64(splat64(v76 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 2])), splat64(12u64 as u64)));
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
					{ let mut b = bits(&v100); if b != 0 { let a = [(v79.wrapping_add(0u64) as u64); 8]; let xs = words2(v95);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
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
					{ let mut b = bits(&v140); if b != 0 { let a = [(v79.wrapping_add(4u64) as u64); 8]; let xs = words2(v96);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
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
					{ let mut b = bits(&v149); if b != 0 { let a = [(v79.wrapping_add(8u64) as u64); 8]; let xs = words2(v97);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			(st.add(16) as *mut R<2>).write_unaligned(v1);
			(st.add(48) as *mut u64).write_unaligned(v79);
			return 1;
		}
	}
}

/// `predictForestKernel`'s region 1 (Split(636, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic8901e57bed21be8(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v13: R<2>;
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v646: R<2>;
	let mut v651: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v660: u32;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v680: R<2>;
	let mut v685: R<2>;
	let mut v665: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v696: u32;
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v13 = (st.add(16) as *const R<2>).read_unaligned();
	v66 = (st.add(48) as *const u32).read_unaligned();
	v105 = (st.add(64) as *const u32).read_unaligned();
	v107 = (st.add(80) as *const R<2>).read_unaligned();
	v108 = (st.add(112) as *const R<2>).read_unaligned();
	v116 = (st.add(144) as *const R<2>).read_unaligned();
	v117 = (st.add(176) as *const R<2>).read_unaligned();
	v119 = (st.add(208) as *const R<2>).read_unaligned();
	v120 = (st.add(240) as *const bool).read_unaligned();
	v126 = (st.add(256) as *const R<2>).read_unaligned();
	v127 = (st.add(288) as *const R<2>).read_unaligned();
	if ((v66 == 1u32)) {
		if v120 {
			v646 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v126, v646, v119); for r in 0..2 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v651 = add_r(v646, splat(1u32 as u32));
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v127, v651, v119); for r in 0..2 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v642 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v643 = and_r(v13, v642);
		v644 = any(&v643);
		if v644 {
			'b11: {
				if v644 {
					if ((0u32 < v66)) {
						(v660, v661, v662) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v665 = mul_r(splat(2u32 as u32), add_r(splat(v660.wrapping_mul(v105) as u32), v107));
							v669 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v665.0[r], v643.0[r]); r += 1; } R(_o) };
							v670 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfaddq_f32_bits(v661.0[r], v669.0[r]); r += 1; } R(_o) };
							v671 = add_r(v665, splat(1u32 as u32));
							v675 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v671.0[r], v643.0[r]); r += 1; } R(_o) };
							v676 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfaddq_f32_bits(v662.0[r], v675.0[r]); r += 1; } R(_o) };
							if v644 {
								v696 = v660.wrapping_add(1u32);
								if v644 {
									if ((v696 < v66)) {
										(v660, v661, v662) = (v696, v670, v676);
										continue 'l12;
									} else {
										(v678, v679) = (v670, v676);
										break 'b11;
									}
								} else {
									(v678, v679) = (v670, v676);
									break 'b11;
								}
							} else {
								(v678, v679) = (v670, v676);
								break 'b11;
							}
						}
					} else {
						(v678, v679) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v678, v679) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v680 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v678, v680, v643); for r in 0..2 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v685 = add_r(v680, splat(1u32 as u32));
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v679, v685, v643); for r in 0..2 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `packBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic93178ca7ba26260(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v3: R<2>;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v13: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v40: u32;
	let mut v45: u32;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v77: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v103: u32;
	'b5: {
		v3 = R([vdupq_n_u32(u32::MAX); 2]);
		v4 = (*cx.argv.add(0) as u64);
		v5 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v13 = R([vdupq_n_u32(0); 2]);
		v15 = (((v4 as u64)) as *const u32).read_unaligned();
		v17 = (((v4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v19 = (((v4.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v7 != 0)) {
			v22 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v26 = (((v7.wrapping_add((((v8 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 >= v26)) {
				return;
			} else {
				v31 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v36 = (((v7.wrapping_add((((v8.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v31 >= v36)) {
					return;
				} else {
					v40 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v45 = (((v7.wrapping_add((((v8.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v40 >= v45)) {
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
	v50 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v52 = cge_r(v50, splat(v19 as u32));
	v53 = bic_r(v3, v52);
	v54 = any(&v53);
	if v54 {
		'b15: {
			v56 = mul_r(splat(32u32 as u32), v50);
			v57 = bsl_r(v53, { let w0 = words2(v56); let w1 = words2(splat(v17 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
			if v54 {
				(v60, v61, v62, v63) = (v53, 0u32, v13, splat(0u32 as u32));
				'l14: loop {
					'b20: {
						v64 = add_r(v57, splat(v61 as u32));
						v65 = cge_r(v64, splat(v15 as u32));
						v66 = mul_r(v64, splat(v17 as u32));
						v70 = orr_r(v65, cge_r(v66, add_r(v56, splat(32u32 as u32))));
						v71 = and_r(v60, v70);
						v72 = orr_r(v62, v71);
						v73 = bic_r(v60, v72);
						v74 = bic_r(v73, v52);
						v75 = any(&v74);
						if v75 {
							v81 = v66;
							v83 = sub_r(v81, v56);
							v87 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v5 as u64))) as *const u32, v64.0[r], v74.0[r]); r += 1; } R(_o) };
							v89 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v83.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
							v90 = bic_r(v74, v89);
							v92 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v87.0[r], vreinterpretq_s32_u32(vandq_u32(v83.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) };
							v98 = bsl_r(v74, orr_r(v63, bsl_r(v90, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v87.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 2]), v83).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), v92)), v63);
							v101 = v98;
							break 'b20;
						} else {
							v101 = v63;
							break 'b20;
						}
					}
					if v75 {
						v103 = v61.wrapping_add(1u32);
						if v75 {
							if ((v103 < 34u32)) {
								(v60, v61, v62, v63) = (v74, v103, v72, v101);
								continue 'l14;
							} else {
								v77 = v101;
								break 'b15;
							}
						} else {
							v77 = v101;
							break 'b15;
						}
					} else {
						v77 = v101;
						break 'b15;
					}
				}
			} else {
				v77 = splat(0u32 as u32);
				break 'b15;
			}
		}
		if v54 {
			{ let v: R<2> = v77; for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v53.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `predictValuesForestKernel`'s region 1 (Split(515, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn id4ac8829a61afc8d(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v19: R<2>;
	let mut v73: u32;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v121: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v525: R<2>;
	let mut v530: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v539: u32;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v559: R<2>;
	let mut v564: R<2>;
	let mut v544: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v575: u32;
	v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
	v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
	v19 = (st.add(16) as *const R<2>).read_unaligned();
	v73 = (st.add(48) as *const u32).read_unaligned();
	v110 = (st.add(64) as *const u32).read_unaligned();
	v112 = (st.add(80) as *const R<2>).read_unaligned();
	v113 = (st.add(112) as *const R<2>).read_unaligned();
	v121 = (st.add(144) as *const R<2>).read_unaligned();
	v126 = (st.add(176) as *const R<2>).read_unaligned();
	v128 = (st.add(208) as *const R<2>).read_unaligned();
	v129 = (st.add(240) as *const bool).read_unaligned();
	v135 = (st.add(256) as *const R<2>).read_unaligned();
	v136 = (st.add(288) as *const R<2>).read_unaligned();
	if ((v73 == 1u32)) {
		if v129 {
			v525 = mul_r(splat(2u32 as u32), v121);
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v135, v525, v128); for r in 0..2 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v530 = add_r(v525, splat(1u32 as u32));
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v136, v530, v128); for r in 0..2 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v521 = and_r(v126, ceq_r(v113, splat(0u32 as u32)));
		v522 = and_r(v19, v521);
		v523 = any(&v522);
		if v523 {
			'b11: {
				if v523 {
					if ((0u32 < v73)) {
						(v539, v540, v541) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v544 = mul_r(splat(2u32 as u32), add_r(splat(v539.wrapping_mul(v110) as u32), v112));
							v548 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v544.0[r], v522.0[r]); r += 1; } R(_o) };
							v549 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfaddq_f32_bits(v540.0[r], v548.0[r]); r += 1; } R(_o) };
							v550 = add_r(v544, splat(1u32 as u32));
							v554 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v550.0[r], v522.0[r]); r += 1; } R(_o) };
							v555 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfaddq_f32_bits(v541.0[r], v554.0[r]); r += 1; } R(_o) };
							if v523 {
								v575 = v539.wrapping_add(1u32);
								if v523 {
									if ((v575 < v73)) {
										(v539, v540, v541) = (v575, v549, v555);
										continue 'l12;
									} else {
										(v557, v558) = (v549, v555);
										break 'b11;
									}
								} else {
									(v557, v558) = (v549, v555);
									break 'b11;
								}
							} else {
								(v557, v558) = (v549, v555);
								break 'b11;
							}
						}
					} else {
						(v557, v558) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v557, v558) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v559 = mul_r(splat(2u32 as u32), v121);
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v557, v559, v522); for r in 0..2 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v564 = add_r(v559, splat(1u32 as u32));
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v558, v564, v522); for r in 0..2 { scatter_u32((0u64.wrapping_add((v32 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

