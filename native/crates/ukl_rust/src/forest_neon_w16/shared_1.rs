//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w16::*;
use super::shared::*;

/// `countFlatTreesBatchKernel`'s chunk of every lane.
pub(super) unsafe fn i00d9d553ede72a63(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v6: R<4>;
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
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: bool;
	let mut v126: u64;
	let mut v138: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v149: bool;
	let mut v153: u64;
	let mut v154: i16;
	let mut v159: u64;
	let mut v160: i16;
	let mut v193: u64;
	let mut v195: u32;
	let mut v202: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v205: u32;
	let mut v206: u32;
	let mut v165: u64;
	let mut v166: i32;
	let mut v167: u64;
	let mut v168: i32;
	let mut v207: u32;
	let mut v208: u64;
	let mut v211: u32;
	let mut v213: u8;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u8;
	let mut v217: u32;
	let mut v173: u64;
	let mut v174: i32;
	let mut v175: u64;
	let mut v176: i32;
	let mut v226: u64;
	let mut v230: i16;
	let mut v234: u32;
	let mut v181: u64;
	let mut v182: i32;
	let mut v183: u64;
	let mut v184: i32;
	let mut v220: bool;
	let mut v221: u32;
	let mut v222: u32;
	let mut v223: u32;
	let mut v224: u32;
	let mut v248: u32;
	let mut v352: u64;
	let mut v353: u32;
	let mut v240: u32;
	let mut v241: u32;
	let mut v242: u32;
	let mut v243: u32;
	let mut v244: u32;
	let mut v253: u32;
	let mut v256: u32;
	let mut v357: u64;
	let mut v358: i16;
	let mut v373: bool;
	let mut v374: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v365: u64;
	let mut v366: i16;
	let mut v367: u32;
	let mut v369: u32;
	let mut v263: i16;
	let mut v278: bool;
	let mut v279: u32;
	let mut v376: u32;
	let mut v377: i16;
	let mut v379: u32;
	let mut v382: u64;
	let mut v383: u64;
	let mut v385: u64;
	let mut v386: u32;
	let mut v428: u64;
	let mut v432: u64;
	let mut v437: u32;
	let mut v439: u32;
	let mut v270: u64;
	let mut v271: i16;
	let mut v272: u32;
	let mut v274: u32;
	let mut v391: u64;
	let mut v392: i16;
	let mut v281: u32;
	let mut v282: i16;
	let mut v284: u32;
	let mut v287: u64;
	let mut v288: u64;
	let mut v290: u64;
	let mut v291: u32;
	let mut v333: u64;
	let mut v337: u64;
	let mut v342: u32;
	let mut v344: u32;
	let mut v397: u64;
	let mut v398: i16;
	let mut v296: u64;
	let mut v297: i16;
	let mut v403: u64;
	let mut v404: i32;
	let mut v405: u64;
	let mut v406: i32;
	let mut v302: u64;
	let mut v303: i16;
	let mut v411: u64;
	let mut v412: i32;
	let mut v413: u64;
	let mut v414: i32;
	let mut v308: u64;
	let mut v309: i32;
	let mut v310: u64;
	let mut v311: i32;
	let mut v419: u64;
	let mut v420: i32;
	let mut v421: u64;
	let mut v422: i32;
	let mut v316: u64;
	let mut v317: i32;
	let mut v318: u64;
	let mut v319: i32;
	let mut v324: u64;
	let mut v325: i32;
	let mut v326: u64;
	let mut v327: i32;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 4]);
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
						v131 = (((v120.wrapping_add(0u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v132 = (v131 > 0u32);
						v135 = v132;
						break 'b25;
					} else {
						v135 = v122;
						break 'b25;
					}
				}
				'b30: {
					if v135 {
						v138 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v141 = v11.wrapping_add((((v138 as u64)).wrapping_mul(40u64)));
						v142 = (fp as u64).wrapping_add(18432);
						core::ptr::copy((v141 as u64) as *const u8, (v142 as u64) as *mut u8, 40);
						v144 = (fp as u64).wrapping_add(18464);
						v145 = (((v144 as u64)) as *const u32).read_unaligned();
						if ((v145 == 0u32)) {
							v149 = false;
							break 'b30;
						} else {
							v153 = (fp as u64).wrapping_add(18436);
							v154 = (((v153 as u64)) as *const i16).read_unaligned();
							if ((((v154 as i32)) < (0i64 as i32))) {
								v149 = false;
								break 'b30;
							} else {
								v159 = (fp as u64).wrapping_add(18438);
								v160 = (((v159 as u64)) as *const i16).read_unaligned();
								if ((((v160 as i32)) < (0i64 as i32))) {
									v149 = false;
									break 'b30;
								} else {
									v165 = (fp as u64).wrapping_add(18448);
									v166 = (((v165 as u64)) as *const i32).read_unaligned();
									v167 = (fp as u64).wrapping_add(18460);
									v168 = (((v167 as u64)) as *const i32).read_unaligned();
									if ((v166.wrapping_add(v168) == (0i64 as i32))) {
										v149 = false;
										break 'b30;
									} else {
										v173 = (fp as u64).wrapping_add(18440);
										v174 = (((v173 as u64)) as *const i32).read_unaligned();
										v175 = (fp as u64).wrapping_add(18452);
										v176 = (((v175 as u64)) as *const i32).read_unaligned();
										if ((v174.wrapping_add(v176) == (0i64 as i32))) {
											v149 = false;
											break 'b30;
										} else {
											v181 = (fp as u64).wrapping_add(18444);
											v182 = (((v181 as u64)) as *const i32).read_unaligned();
											v183 = (fp as u64).wrapping_add(18456);
											v184 = (((v183 as u64)) as *const i32).read_unaligned();
											if ((v182.wrapping_add(v184) == (0i64 as i32))) {
												v149 = false;
												break 'b30;
											} else {
												v149 = true;
												break 'b30;
											}
										}
									}
								}
							}
						}
					} else {
						v149 = v135;
						break 'b30;
					}
				}
				if ((!v149)) {
					(((v85 as u64)) as *mut u32).write_unaligned(1u32);
					(((v93 as u64)) as *mut u32).write_unaligned(2147483648u32);
					break 'b24;
				} else {
					v193 = v20.wrapping_add(0u64);
					v195 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					(((v193 as u64)) as *mut u32).write_unaligned(v195);
					(((v21.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(((v22.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(v202, v203, v204, v205, v206) = (1u32, 0u32, 0u32, 0u32, 0u32);
					'l37: loop {
						'b50: {
							'b55: {
								v207 = v202.wrapping_sub(1u32);
								v208 = (v207 as u64);
								v211 = (((v20.wrapping_add(v208.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
								v213 = (((v21.wrapping_add(v208) as u64)) as *const u8).read_unaligned();
								v214 = (v213 as u32);
								v215 = v22.wrapping_add(v208);
								v216 = (((v215 as u64)) as *const u8).read_unaligned();
								v217 = (v216 as u32);
								if ((v217 == 0u32)) {
									v226 = (v211 as u64);
									v230 = (((v11.wrapping_add(v226.wrapping_mul(40u64)).wrapping_add(4u64) as u64)) as *const i16).read_unaligned();
									v234 = (((v8.wrapping_add((((v230 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v234 & 65535u32)) == 65535u32)) {
										(v220, v221, v222, v223, v224) = (false, v203, v205, v204, v206);
										break 'b50;
									} else {
										'b58: {
											v248 = v203.wrapping_add(1u32);
											if ((((v234.wrapping_shr(24u32 as u32) & 255u32)) == 2u32)) {
												v253 = v204.wrapping_add(1u32);
												v256 = v253;
												break 'b58;
											} else {
												v256 = v204;
												break 'b58;
											}
										}
										'b72: {
											(((v215 as u64)) as *mut u8).write_unaligned(1u8);
											v259 = v12.wrapping_add(v226.wrapping_mul(4u64));
											v260 = v214.wrapping_add(1u32);
											if ((v260 < v121)) {
												v263 = (((v259 as u64)) as *const i16).read_unaligned();
												if ((((v263 as i32)) >= (0i64 as i32))) {
													v270 = v120.wrapping_add((((v260 as u64)).wrapping_mul(8u64)));
													v271 = (((v259 as u64)) as *const i16).read_unaligned();
													v272 = (v271 as u32);
													v274 = (((v270.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v272 < v274)) {
														v281 = (((v270 as u64)) as *const u32).read_unaligned();
														v282 = (((v259 as u64)) as *const i16).read_unaligned();
														v284 = v281.wrapping_add(((v282 as u32)));
														v287 = v11.wrapping_add((((v284 as u64)).wrapping_mul(40u64)));
														v288 = (fp as u64).wrapping_add(18432);
														core::ptr::copy((v287 as u64) as *const u8, (v288 as u64) as *mut u8, 40);
														v290 = (fp as u64).wrapping_add(18464);
														v291 = (((v290 as u64)) as *const u32).read_unaligned();
														if ((v291 == 0u32)) {
															(v278, v279) = (false, v284);
															break 'b72;
														} else {
															v296 = (fp as u64).wrapping_add(18436);
															v297 = (((v296 as u64)) as *const i16).read_unaligned();
															if ((((v297 as i32)) < (0i64 as i32))) {
																(v278, v279) = (false, v284);
																break 'b72;
															} else {
																v302 = (fp as u64).wrapping_add(18438);
																v303 = (((v302 as u64)) as *const i16).read_unaligned();
																if ((((v303 as i32)) < (0i64 as i32))) {
																	(v278, v279) = (false, v284);
																	break 'b72;
																} else {
																	v308 = (fp as u64).wrapping_add(18448);
																	v309 = (((v308 as u64)) as *const i32).read_unaligned();
																	v310 = (fp as u64).wrapping_add(18460);
																	v311 = (((v310 as u64)) as *const i32).read_unaligned();
																	if ((v309.wrapping_add(v311) == (0i64 as i32))) {
																		(v278, v279) = (false, v284);
																		break 'b72;
																	} else {
																		v316 = (fp as u64).wrapping_add(18440);
																		v317 = (((v316 as u64)) as *const i32).read_unaligned();
																		v318 = (fp as u64).wrapping_add(18452);
																		v319 = (((v318 as u64)) as *const i32).read_unaligned();
																		if ((v317.wrapping_add(v319) == (0i64 as i32))) {
																			(v278, v279) = (false, v284);
																			break 'b72;
																		} else {
																			v324 = (fp as u64).wrapping_add(18444);
																			v325 = (((v324 as u64)) as *const i32).read_unaligned();
																			v326 = (fp as u64).wrapping_add(18456);
																			v327 = (((v326 as u64)) as *const i32).read_unaligned();
																			if ((v325.wrapping_add(v327) == (0i64 as i32))) {
																				(v278, v279) = (false, v284);
																				break 'b72;
																			} else {
																				(v278, v279) = (true, v284);
																				break 'b72;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v278, v279) = (false, 0u32);
														break 'b72;
													}
												} else {
													(v278, v279) = (false, 0u32);
													break 'b72;
												}
											} else {
												(v278, v279) = (false, 0u32);
												break 'b72;
											}
										}
										if v278 {
											v333 = (v202 as u64);
											(((v20.wrapping_add(v333.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v279);
											v337 = v21.wrapping_add(v333);
											(((v337 as u64)) as *mut u8).write_unaligned(((v260 as u8)));
											(((v22.wrapping_add(v333) as u64)) as *mut u8).write_unaligned(0u8);
											v342 = v202.wrapping_add(1u32);
											(v240, v241, v242, v243, v244) = (v342, v248, v256, v205, v206);
											break 'b55;
										} else {
											v344 = v205.wrapping_add(1u32);
											if ((v260 > v206)) {
												(v240, v241, v242, v243, v244) = (v202, v248, v256, v344, v260);
												break 'b55;
											} else {
												(v240, v241, v242, v243, v244) = (v202, v248, v256, v344, v206);
												break 'b55;
											}
										}
									}
								} else {
									if ((v217 == 1u32)) {
										'b61: {
											(((v215 as u64)) as *mut u8).write_unaligned(2u8);
											v352 = v12.wrapping_add((((v211 as u64)).wrapping_mul(4u64)));
											v353 = v214.wrapping_add(1u32);
											if ((v353 < v121)) {
												v357 = v352.wrapping_add(2u64);
												v358 = (((v357 as u64)) as *const i16).read_unaligned();
												if ((((v358 as i32)) >= (0i64 as i32))) {
													v365 = v120.wrapping_add((((v353 as u64)).wrapping_mul(8u64)));
													v366 = (((v357 as u64)) as *const i16).read_unaligned();
													v367 = (v366 as u32);
													v369 = (((v365.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v367 < v369)) {
														v376 = (((v365 as u64)) as *const u32).read_unaligned();
														v377 = (((v357 as u64)) as *const i16).read_unaligned();
														v379 = v376.wrapping_add(((v377 as u32)));
														v382 = v11.wrapping_add((((v379 as u64)).wrapping_mul(40u64)));
														v383 = (fp as u64).wrapping_add(18432);
														core::ptr::copy((v382 as u64) as *const u8, (v383 as u64) as *mut u8, 40);
														v385 = (fp as u64).wrapping_add(18464);
														v386 = (((v385 as u64)) as *const u32).read_unaligned();
														if ((v386 == 0u32)) {
															(v373, v374) = (false, v379);
															break 'b61;
														} else {
															v391 = (fp as u64).wrapping_add(18436);
															v392 = (((v391 as u64)) as *const i16).read_unaligned();
															if ((((v392 as i32)) < (0i64 as i32))) {
																(v373, v374) = (false, v379);
																break 'b61;
															} else {
																v397 = (fp as u64).wrapping_add(18438);
																v398 = (((v397 as u64)) as *const i16).read_unaligned();
																if ((((v398 as i32)) < (0i64 as i32))) {
																	(v373, v374) = (false, v379);
																	break 'b61;
																} else {
																	v403 = (fp as u64).wrapping_add(18448);
																	v404 = (((v403 as u64)) as *const i32).read_unaligned();
																	v405 = (fp as u64).wrapping_add(18460);
																	v406 = (((v405 as u64)) as *const i32).read_unaligned();
																	if ((v404.wrapping_add(v406) == (0i64 as i32))) {
																		(v373, v374) = (false, v379);
																		break 'b61;
																	} else {
																		v411 = (fp as u64).wrapping_add(18440);
																		v412 = (((v411 as u64)) as *const i32).read_unaligned();
																		v413 = (fp as u64).wrapping_add(18452);
																		v414 = (((v413 as u64)) as *const i32).read_unaligned();
																		if ((v412.wrapping_add(v414) == (0i64 as i32))) {
																			(v373, v374) = (false, v379);
																			break 'b61;
																		} else {
																			v419 = (fp as u64).wrapping_add(18444);
																			v420 = (((v419 as u64)) as *const i32).read_unaligned();
																			v421 = (fp as u64).wrapping_add(18456);
																			v422 = (((v421 as u64)) as *const i32).read_unaligned();
																			if ((v420.wrapping_add(v422) == (0i64 as i32))) {
																				(v373, v374) = (false, v379);
																				break 'b61;
																			} else {
																				(v373, v374) = (true, v379);
																				break 'b61;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v373, v374) = (false, 0u32);
														break 'b61;
													}
												} else {
													(v373, v374) = (false, 0u32);
													break 'b61;
												}
											} else {
												(v373, v374) = (false, 0u32);
												break 'b61;
											}
										}
										if v373 {
											v428 = (v202 as u64);
											(((v20.wrapping_add(v428.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v374);
											v432 = v21.wrapping_add(v428);
											(((v432 as u64)) as *mut u8).write_unaligned(((v353 as u8)));
											(((v22.wrapping_add(v428) as u64)) as *mut u8).write_unaligned(0u8);
											v437 = v202.wrapping_add(1u32);
											(v240, v241, v242, v243, v244) = (v437, v203, v204, v205, v206);
											break 'b55;
										} else {
											v439 = v205.wrapping_add(1u32);
											if ((v353 > v206)) {
												(v240, v241, v242, v243, v244) = (v202, v203, v204, v439, v353);
												break 'b55;
											} else {
												(v240, v241, v242, v243, v244) = (v202, v203, v204, v439, v206);
												break 'b55;
											}
										}
									} else {
										(v240, v241, v242, v243, v244) = (v207, v203, v204, v205, v206);
										break 'b55;
									}
								}
							}
							if ((v240 > 0u32)) {
								(v202, v203, v204, v205, v206) = (v240, v241, v242, v243, v244);
								continue 'l37;
							} else {
								(v220, v221, v222, v223, v224) = (true, v241, v243, v242, v244);
								break 'b50;
							}
						}
						if v220 {
							(((v81 as u64)) as *mut u32).write_unaligned(v221);
							(((v85 as u64)) as *mut u32).write_unaligned(v222);
							(((v89 as u64)) as *mut u32).write_unaligned(v223);
							(((v93 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v224)));
							break 'b24;
						} else {
							break 'b24;
						}
					}
				}
			} else {
				break 'b24;
			}
		}
		v126 = v13.wrapping_add(v75.wrapping_mul(32u64));
		core::ptr::copy((v78 as u64) as *const u8, (v126 as u64) as *mut u8, 32);
		return;
	}
}

/// `copyContinuationBatchKernel`'s chunk of every lane.
pub(super) unsafe fn i039bda726fdec0f4(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<4>;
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
	let mut v58: R<4>;
	let mut v59: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v82: R<4>;
	let mut v83: bool;
	let mut v84: R<4>;
	let mut v85: bool;
	let mut v128: R<4>;
	let mut v130: R<8>;
	let mut v131: R<8>;
	let mut v135: R<4>;
	let mut v136: bool;
	let mut v88: R<4>;
	let mut v90: R<8>;
	let mut v91: R<8>;
	let mut v114: R<4>;
	let mut v115: R<8>;
	let mut v116: R<8>;
	let mut v117: R<8>;
	let mut v120: R<8>;
	let mut v121: R<8>;
	let mut v97: R<4>;
	let mut v98: bool;
	let mut v101: R<4>;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 4]);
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
						v90 = mul64(cat_w(v88, R([vdupq_n_u32(0); 4])), splat64(2u64 as u64));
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
					v102 = cat_w(v101, R([vdupq_n_u32(0); 4]));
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
				v130 = mul64(cat_w(v128, R([vdupq_n_u32(0); 4])), splat64(2u64 as u64));
				v131 = add64(splat64(v6 as u64), v130);
				cpy(at(0u64.wrapping_add((v6 as u64)), v128, 2), at(0u64.wrapping_add((v3 as u64)), v128, 2), &v0, 2);
				v135 = clt_r(v58, splat(v67 as u32));
				v136 = any(&v135);
				if v136 {
					v114 = add_r(splat(v59.wrapping_mul(v25) as u32), v58);
					v115 = cat_w(v114, R([vdupq_n_u32(0); 4]));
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

/// `predictValuesForest1LaneKernel`'s chunk of some lanes.
pub(super) unsafe fn i0daaa24ea0c49517(cx: Cx, k: R<4>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v22: R<4>;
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
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v43: R<4>;
	let mut v66: bool;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v91: u32;
	let mut v105: u32;
	let mut v106: R<4>;
	let mut v107: u32;
	let mut v108: R<4>;
	let mut v111: u32;
	let mut v113: R<4>;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: bool;
	let mut v95: u32;
	let mut v100: u32;
	let mut v129: R<4>;
	let mut v130: bool;
	let mut v135: R<4>;
	let mut v138: R<4>;
	let mut v142: R<4>;
	let mut v145: R<4>;
	let mut v149: R<4>;
	let mut v152: R<4>;
	let mut v156: R<4>;
	let mut v159: R<4>;
	let mut v163: R<4>;
	let mut v166: R<4>;
	let mut v170: R<4>;
	let mut v173: R<4>;
	let mut v177: R<4>;
	let mut v180: R<4>;
	let mut v184: R<4>;
	let mut v187: R<4>;
	let mut v197: R<4>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v205: R<4>;
	let mut v207: R<4>;
	let mut v210: R<4>;
	let mut v212: R<4>;
	let mut v214: R<4>;
	let mut v217: R<4>;
	let mut v218: bool;
	let mut v222: R<4>;
	let mut v225: R<4>;
	let mut v228: R<4>;
	let mut v231: R<4>;
	let mut v235: R<4>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v251: R<4>;
	let mut v252: bool;
	let mut v258: R<4>;
	let mut v261: R<4>;
	let mut v329: R<4>;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v332: R<4>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v336: R<4>;
	let mut v337: R<4>;
	let mut v338: R<4>;
	let mut v339: R<4>;
	let mut v340: R<4>;
	let mut v341: R<4>;
	let mut v342: R<4>;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v343: bool;
	let mut v265: R<4>;
	let mut v268: R<4>;
	let mut v351: R<4>;
	let mut v353: R<4>;
	let mut v354: R<4>;
	let mut v355: bool;
	let mut v345: R<4>;
	let mut v346: R<4>;
	let mut v347: R<4>;
	let mut v1358: R<4>;
	let mut v1359: R<4>;
	let mut v1360: R<4>;
	let mut v1361: R<4>;
	let mut v1362: R<4>;
	let mut v1363: R<4>;
	let mut v1355: R<4>;
	let mut v1356: R<4>;
	let mut v359: R<8>;
	let mut v361: R<4>;
	let mut v362: R<4>;
	let mut v364: R<8>;
	let mut v366: R<4>;
	let mut v367: R<4>;
	let mut v369: R<8>;
	let mut v371: R<4>;
	let mut v372: R<4>;
	let mut v374: R<8>;
	let mut v376: R<4>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v348: R<4>;
	let mut v349: bool;
	let mut v1364: bool;
	let mut v272: R<4>;
	let mut v275: R<4>;
	let mut v389: bool;
	let mut v1182: R<4>;
	let mut v1183: R<4>;
	let mut v1184: bool;
	let mut v1367: R<4>;
	let mut v1368: R<4>;
	let mut v1369: bool;
	let mut v1599: R<4>;
	let mut v1604: R<4>;
	let mut v402: bool;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v395: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v398: R<4>;
	let mut v1189: R<4>;
	let mut v1190: R<4>;
	let mut v1191: R<4>;
	let mut v1192: R<4>;
	let mut v1193: R<4>;
	let mut v1194: R<4>;
	let mut v1373: R<8>;
	let mut v1375: R<4>;
	let mut v279: R<4>;
	let mut v282: R<4>;
	let mut v406: R<4>;
	let mut v409: R<4>;
	let mut v399: R<4>;
	let mut v701: R<4>;
	let mut v702: R<4>;
	let mut v703: R<4>;
	let mut v704: R<4>;
	let mut v1195: bool;
	let mut v1391: R<4>;
	let mut v1392: R<4>;
	let mut v411: R<4>;
	let mut v413: R<4>;
	let mut v416: R<4>;
	let mut v417: R<4>;
	let mut v418: bool;
	let mut v705: bool;
	let mut v1198: R<4>;
	let mut v1199: R<4>;
	let mut v1200: bool;
	let mut v1378: R<4>;
	let mut v1379: R<4>;
	let mut v1380: R<4>;
	let mut v1381: R<4>;
	let mut v1382: i32;
	let mut v1393: R<4>;
	let mut v1394: bool;
	let mut v286: R<4>;
	let mut v289: R<4>;
	let mut v421: R<4>;
	let mut v423: R<8>;
	let mut v425: R<8>;
	let mut v426: u64;
	let mut v428: R<8>;
	let mut v429: R<4>;
	let mut v431: R<4>;
	let mut v432: R<4>;
	let mut v433: R<4>;
	let mut v435: R<4>;
	let mut v436: R<4>;
	let mut v437: R<4>;
	let mut v441: R<4>;
	let mut v443: R<4>;
	let mut v444: R<4>;
	let mut v445: R<4>;
	let mut v447: R<4>;
	let mut v448: R<4>;
	let mut v450: R<4>;
	let mut v455: R<4>;
	let mut v456: bool;
	let mut v710: R<4>;
	let mut v713: R<4>;
	let mut v714: R<4>;
	let mut v715: bool;
	let mut v707: R<4>;
	let mut v708: R<4>;
	let mut v1204: R<8>;
	let mut v1206: R<4>;
	let mut v1209: R<4>;
	let mut v1210: i32;
	let mut v1211: R<4>;
	let mut v1212: R<4>;
	let mut v1384: R<4>;
	let mut v1385: R<4>;
	let mut v1386: R<4>;
	let mut v1387: R<4>;
	let mut v1388: R<4>;
	let mut v1389: bool;
	let mut v1554: R<4>;
	let mut v1555: R<4>;
	let mut v1556: f32;
	let mut v1557: R<4>;
	let mut v1558: R<4>;
	let mut v1559: R<4>;
	let mut v1560: R<4>;
	let mut v1561: R<4>;
	let mut v1562: bool;
	let mut v1565: R<4>;
	let mut v1566: R<4>;
	let mut v1567: R<4>;
	let mut v462: R<8>;
	let mut v464: R<4>;
	let mut v465: R<4>;
	let mut v466: R<4>;
	let mut v467: R<4>;
	let mut v472: R<4>;
	let mut v478: R<4>;
	let mut v481: R<4>;
	let mut v719: R<4>;
	let mut v721: R<8>;
	let mut v723: R<8>;
	let mut v724: u64;
	let mut v726: R<8>;
	let mut v727: R<4>;
	let mut v729: R<4>;
	let mut v730: R<4>;
	let mut v731: R<4>;
	let mut v733: R<4>;
	let mut v734: R<4>;
	let mut v735: R<4>;
	let mut v739: R<4>;
	let mut v741: R<4>;
	let mut v742: R<4>;
	let mut v743: R<4>;
	let mut v745: R<4>;
	let mut v746: R<4>;
	let mut v748: R<4>;
	let mut v753: R<4>;
	let mut v754: bool;
	let mut v794: R<4>;
	let mut v795: R<4>;
	let mut v796: R<4>;
	let mut v797: R<4>;
	let mut v1213: bool;
	let mut v1404: R<4>;
	let mut v1406: R<8>;
	let mut v1408: R<8>;
	let mut v1409: u64;
	let mut v1411: R<8>;
	let mut v1412: R<4>;
	let mut v1414: R<4>;
	let mut v1415: R<4>;
	let mut v1416: R<4>;
	let mut v1419: R<4>;
	let mut v1420: R<4>;
	let mut v1575: R<4>;
	let mut v1577: R<4>;
	let mut v1578: R<4>;
	let mut v1582: R<8>;
	let mut v1585: R<4>;
	let mut v1586: R<4>;
	let mut v1587: R<4>;
	let mut v1591: R<4>;
	let mut v1592: R<4>;
	let mut v1593: R<4>;
	let mut v1568: R<4>;
	let mut v1569: R<4>;
	let mut v1570: bool;
	let mut v293: R<4>;
	let mut v296: R<4>;
	let mut v482: R<4>;
	let mut v483: R<4>;
	let mut v484: R<4>;
	let mut v489: R<4>;
	let mut v491: R<4>;
	let mut v493: R<8>;
	let mut v495: R<8>;
	let mut v497: R<8>;
	let mut v498: R<4>;
	let mut v500: R<4>;
	let mut v501: R<4>;
	let mut v502: R<4>;
	let mut v504: R<4>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v510: R<4>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v516: R<4>;
	let mut v517: R<4>;
	let mut v519: R<4>;
	let mut v524: R<4>;
	let mut v525: bool;
	let mut v760: R<8>;
	let mut v762: R<4>;
	let mut v763: R<4>;
	let mut v764: R<4>;
	let mut v765: R<4>;
	let mut v770: R<4>;
	let mut v776: R<4>;
	let mut v779: R<4>;
	let mut v798: bool;
	let mut v1229: u32;
	let mut v1230: bool;
	let mut v1215: R<4>;
	let mut v1216: R<4>;
	let mut v1422: R<4>;
	let mut v1426: R<4>;
	let mut v1431: R<4>;
	let mut v1436: R<4>;
	let mut v1441: R<4>;
	let mut v1445: R<4>;
	let mut v1492: R<4>;
	let mut v1447: R<4>;
	let mut v1451: R<4>;
	let mut v1456: R<4>;
	let mut v1461: R<4>;
	let mut v1466: R<4>;
	let mut v1471: R<4>;
	let mut v1476: R<4>;
	let mut v1481: R<4>;
	let mut v1486: R<4>;
	let mut v1490: R<4>;
	let mut v1596: R<4>;
	let mut v530: R<8>;
	let mut v532: R<4>;
	let mut v533: R<4>;
	let mut v534: R<4>;
	let mut v535: R<4>;
	let mut v540: R<4>;
	let mut v546: R<4>;
	let mut v549: R<4>;
	let mut v780: R<4>;
	let mut v781: R<4>;
	let mut v782: R<4>;
	let mut v787: R<4>;
	let mut v788: R<4>;
	let mut v789: bool;
	let mut v803: R<4>;
	let mut v806: R<4>;
	let mut v807: R<4>;
	let mut v808: bool;
	let mut v800: R<4>;
	let mut v801: R<4>;
	let mut v1234: R<4>;
	let mut v1237: R<4>;
	let mut v1217: R<4>;
	let mut v1219: R<4>;
	let mut v1220: R<4>;
	let mut v1221: f32;
	let mut v1222: R<4>;
	let mut v1223: R<4>;
	let mut v1224: R<4>;
	let mut v1225: R<4>;
	let mut v1226: R<4>;
	let mut v1227: bool;
	let mut v1494: R<4>;
	let mut v1495: R<4>;
	let mut v1496: R<4>;
	let mut v1498: R<4>;
	let mut v1499: bool;
	let mut v1544: i32;
	let mut v300: R<4>;
	let mut v303: R<4>;
	let mut v550: R<4>;
	let mut v551: R<4>;
	let mut v552: R<4>;
	let mut v557: R<4>;
	let mut v559: R<4>;
	let mut v561: R<8>;
	let mut v563: R<8>;
	let mut v565: R<8>;
	let mut v566: R<4>;
	let mut v568: R<4>;
	let mut v569: R<4>;
	let mut v570: R<4>;
	let mut v572: R<4>;
	let mut v573: R<4>;
	let mut v574: R<4>;
	let mut v578: R<4>;
	let mut v580: R<4>;
	let mut v581: R<4>;
	let mut v582: R<4>;
	let mut v584: R<4>;
	let mut v585: R<4>;
	let mut v587: R<4>;
	let mut v592: R<4>;
	let mut v593: bool;
	let mut v791: R<4>;
	let mut v812: R<4>;
	let mut v814: R<8>;
	let mut v816: R<8>;
	let mut v817: u64;
	let mut v819: R<8>;
	let mut v820: R<4>;
	let mut v822: R<4>;
	let mut v823: R<4>;
	let mut v824: R<4>;
	let mut v826: R<4>;
	let mut v827: R<4>;
	let mut v828: R<4>;
	let mut v832: R<4>;
	let mut v834: R<4>;
	let mut v835: R<4>;
	let mut v836: R<4>;
	let mut v838: R<4>;
	let mut v839: R<4>;
	let mut v841: R<4>;
	let mut v846: R<4>;
	let mut v847: bool;
	let mut v887: R<4>;
	let mut v888: R<4>;
	let mut v889: R<4>;
	let mut v890: R<4>;
	let mut v1238: R<4>;
	let mut v1239: R<4>;
	let mut v1240: bool;
	let mut v1322: R<4>;
	let mut v1324: R<4>;
	let mut v1325: R<4>;
	let mut v1329: R<8>;
	let mut v1332: R<4>;
	let mut v1333: R<4>;
	let mut v1334: R<4>;
	let mut v1338: R<4>;
	let mut v1339: R<4>;
	let mut v1340: R<4>;
	let mut v1343: R<4>;
	let mut v1344: R<4>;
	let mut v1502: R<4>;
	let mut v1503: R<4>;
	let mut v1504: R<4>;
	let mut v1506: R<4>;
	let mut v1507: bool;
	let mut v1510: R<4>;
	let mut v598: R<8>;
	let mut v600: R<4>;
	let mut v601: R<4>;
	let mut v602: R<4>;
	let mut v603: R<4>;
	let mut v608: R<4>;
	let mut v614: R<4>;
	let mut v617: R<4>;
	let mut v853: R<8>;
	let mut v855: R<4>;
	let mut v856: R<4>;
	let mut v857: R<4>;
	let mut v858: R<4>;
	let mut v863: R<4>;
	let mut v869: R<4>;
	let mut v872: R<4>;
	let mut v891: bool;
	let mut v1243: R<4>;
	let mut v1245: R<8>;
	let mut v1247: R<8>;
	let mut v1248: u64;
	let mut v1250: R<8>;
	let mut v1251: R<4>;
	let mut v1253: R<4>;
	let mut v1254: R<4>;
	let mut v1255: R<4>;
	let mut v1257: R<4>;
	let mut v1258: R<4>;
	let mut v1259: R<4>;
	let mut v1263: R<4>;
	let mut v1265: R<4>;
	let mut v1266: R<4>;
	let mut v1267: R<4>;
	let mut v1269: R<4>;
	let mut v1270: R<4>;
	let mut v1272: R<4>;
	let mut v1277: R<4>;
	let mut v1278: bool;
	let mut v1345: R<4>;
	let mut v1346: R<4>;
	let mut v1347: bool;
	let mut v1523: R<8>;
	let mut v1525: R<4>;
	let mut v1526: R<4>;
	let mut v1527: R<4>;
	let mut v1528: R<4>;
	let mut v1533: R<4>;
	let mut v1539: R<4>;
	let mut v1511: R<4>;
	let mut v1512: R<4>;
	let mut v1513: R<4>;
	let mut v1518: R<4>;
	let mut v307: R<4>;
	let mut v310: R<4>;
	let mut v618: R<4>;
	let mut v619: R<4>;
	let mut v620: R<4>;
	let mut v625: R<4>;
	let mut v627: R<4>;
	let mut v629: R<8>;
	let mut v631: R<8>;
	let mut v633: R<8>;
	let mut v634: R<4>;
	let mut v636: R<4>;
	let mut v637: R<4>;
	let mut v638: R<4>;
	let mut v640: R<4>;
	let mut v641: R<4>;
	let mut v642: R<4>;
	let mut v646: R<4>;
	let mut v648: R<4>;
	let mut v649: R<4>;
	let mut v650: R<4>;
	let mut v652: R<4>;
	let mut v653: R<4>;
	let mut v655: R<4>;
	let mut v660: R<4>;
	let mut v661: bool;
	let mut v873: R<4>;
	let mut v874: R<4>;
	let mut v875: R<4>;
	let mut v880: R<4>;
	let mut v881: R<4>;
	let mut v882: bool;
	let mut v896: R<4>;
	let mut v899: R<4>;
	let mut v900: R<4>;
	let mut v901: bool;
	let mut v893: R<4>;
	let mut v894: R<4>;
	let mut v1284: R<8>;
	let mut v1286: R<4>;
	let mut v1287: R<4>;
	let mut v1288: R<4>;
	let mut v1289: R<4>;
	let mut v1294: R<4>;
	let mut v1300: R<4>;
	let mut v1303: R<4>;
	let mut v1350: R<4>;
	let mut v313: R<4>;
	let mut v316: R<4>;
	let mut v319: R<4>;
	let mut v322: R<4>;
	let mut v666: R<8>;
	let mut v668: R<4>;
	let mut v669: R<4>;
	let mut v670: R<4>;
	let mut v671: R<4>;
	let mut v676: R<4>;
	let mut v682: R<4>;
	let mut v685: R<4>;
	let mut v884: R<4>;
	let mut v905: R<4>;
	let mut v907: R<8>;
	let mut v909: R<8>;
	let mut v910: u64;
	let mut v912: R<8>;
	let mut v913: R<4>;
	let mut v915: R<4>;
	let mut v916: R<4>;
	let mut v917: R<4>;
	let mut v919: R<4>;
	let mut v920: R<4>;
	let mut v921: R<4>;
	let mut v925: R<4>;
	let mut v927: R<4>;
	let mut v928: R<4>;
	let mut v929: R<4>;
	let mut v931: R<4>;
	let mut v932: R<4>;
	let mut v934: R<4>;
	let mut v939: R<4>;
	let mut v940: bool;
	let mut v980: R<4>;
	let mut v981: R<4>;
	let mut v982: R<4>;
	let mut v983: R<4>;
	let mut v1304: R<4>;
	let mut v1305: R<4>;
	let mut v1306: R<4>;
	let mut v1311: R<4>;
	let mut v1312: R<4>;
	let mut v1313: bool;
	let mut v686: R<4>;
	let mut v687: R<4>;
	let mut v688: R<4>;
	let mut v693: R<4>;
	let mut v694: R<4>;
	let mut v695: bool;
	let mut v946: R<8>;
	let mut v948: R<4>;
	let mut v949: R<4>;
	let mut v950: R<4>;
	let mut v951: R<4>;
	let mut v956: R<4>;
	let mut v962: R<4>;
	let mut v965: R<4>;
	let mut v984: bool;
	let mut v1316: i32;
	let mut v698: R<4>;
	let mut v966: R<4>;
	let mut v967: R<4>;
	let mut v968: R<4>;
	let mut v973: R<4>;
	let mut v974: R<4>;
	let mut v975: bool;
	let mut v1006: R<4>;
	let mut v1009: R<4>;
	let mut v1010: R<4>;
	let mut v1011: bool;
	let mut v986: R<4>;
	let mut v987: R<4>;
	let mut v977: R<4>;
	let mut v1015: R<4>;
	let mut v1017: R<8>;
	let mut v1019: R<8>;
	let mut v1020: u64;
	let mut v1022: R<8>;
	let mut v1023: R<4>;
	let mut v1025: R<4>;
	let mut v1026: R<4>;
	let mut v1027: R<4>;
	let mut v1029: R<4>;
	let mut v1030: R<4>;
	let mut v1031: R<4>;
	let mut v1035: R<4>;
	let mut v1037: R<4>;
	let mut v1038: R<4>;
	let mut v1039: R<4>;
	let mut v1041: R<4>;
	let mut v1042: R<4>;
	let mut v1044: R<4>;
	let mut v1049: R<4>;
	let mut v1050: bool;
	let mut v988: R<4>;
	let mut v990: R<4>;
	let mut v992: R<4>;
	let mut v995: R<4>;
	let mut v996: R<4>;
	let mut v997: f32;
	let mut v998: R<4>;
	let mut v999: R<4>;
	let mut v1000: R<4>;
	let mut v1001: R<4>;
	let mut v1002: R<4>;
	let mut v1003: R<4>;
	let mut v1004: bool;
	let mut v1056: R<8>;
	let mut v1058: R<4>;
	let mut v1059: R<4>;
	let mut v1060: R<4>;
	let mut v1061: R<4>;
	let mut v1066: R<4>;
	let mut v1072: R<4>;
	let mut v1075: R<4>;
	let mut v1091: R<4>;
	let mut v1093: R<4>;
	let mut v1095: R<4>;
	let mut v1097: R<4>;
	let mut v1100: R<4>;
	let mut v1104: R<8>;
	let mut v1107: R<4>;
	let mut v1111: R<8>;
	let mut v1114: R<4>;
	let mut v1118: R<8>;
	let mut v1121: R<4>;
	let mut v1125: R<8>;
	let mut v1128: R<4>;
	let mut v1129: R<4>;
	let mut v1130: R<4>;
	let mut v1134: R<4>;
	let mut v1135: R<4>;
	let mut v1136: R<4>;
	let mut v1139: R<4>;
	let mut v1140: R<4>;
	let mut v1141: R<4>;
	let mut v1145: R<4>;
	let mut v1146: R<4>;
	let mut v1147: R<4>;
	let mut v1150: R<4>;
	let mut v1151: R<4>;
	let mut v1152: R<4>;
	let mut v1156: R<4>;
	let mut v1157: R<4>;
	let mut v1158: R<4>;
	let mut v1161: R<4>;
	let mut v1162: R<4>;
	let mut v1163: R<4>;
	let mut v1167: R<4>;
	let mut v1168: R<4>;
	let mut v1169: R<4>;
	let mut v1172: R<4>;
	let mut v1173: R<4>;
	let mut v1076: R<4>;
	let mut v1077: R<4>;
	let mut v1078: R<4>;
	let mut v1083: R<4>;
	let mut v1084: R<4>;
	let mut v1085: bool;
	let mut v1174: R<4>;
	let mut v1175: R<4>;
	let mut v1176: bool;
	let mut v1087: R<4>;
	let mut v1178: R<4>;
	'b5: {
		v22 = k;
		v23 = (*cx.argv.add(0) as u64);
		v24 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v43 = R([vdupq_n_u32(0); 4]);
		v66 = false;
		v68 = (((v23 as u64)) as *const u32).read_unaligned();
		v70 = (((v23.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v23.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v74 = (((v23.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v77 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v81 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v77 >= v81)) {
				return;
			} else {
				v86 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v91 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v86 >= v91)) {
					return;
				} else {
					v95 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v100 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v95 >= v100)) {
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
	v105 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v106 = iota(cx.lid0);
	v107 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v108 = and_r(v106, splat(0xffff));
	v111 = v105.wrapping_mul(((((v107 as u16)) as u32)));
	v113 = add_r(splat(v111 as u32), v108);
	v115 = (((v24.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v116 = v68.checked_div(v70).unwrap_or(0);
	v117 = bsl_r(v22, { let w0 = words4(v113); let w1 = words4(splat(v116 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 4]));
	v119 = sub_r(v113, mul_r(v117, splat(v116 as u32)));
	v120 = cge_r(v113, splat(v68 as u32));
	v123 = orr_r(v120, cge_r(v119, splat(v115 as u32)));
	v124 = and_r(v22, v123);
	v125 = bic_r(v22, v124);
	v126 = any(&v125);
	if v126 {
		'b14: {
			v129 = add_r(mul_r(v119, splat(v70 as u32)), v117);
			v130 = (v72 <= 8u32);
			if ((0u32 < v72)) {
				v135 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v125[0], v125[1], v125[2], v125[3], v24.wrapping_add(0u64), v119[0], v119[1], v119[2], v119[3]);
				v138 = v135;
				break 'b14;
			} else {
				v138 = splat(0u32 as u32);
				break 'b14;
			}
		}
		'b17: {
			if ((1u32 < v72)) {
				v142 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v125[0], v125[1], v125[2], v125[3], v24.wrapping_add(32u64), v119[0], v119[1], v119[2], v119[3]);
				v145 = v142;
				break 'b17;
			} else {
				v145 = splat(0u32 as u32);
				break 'b17;
			}
		}
		'b20: {
			if ((2u32 < v72)) {
				v149 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v125[0], v125[1], v125[2], v125[3], v24.wrapping_add(64u64), v119[0], v119[1], v119[2], v119[3]);
				v152 = v149;
				break 'b20;
			} else {
				v152 = splat(0u32 as u32);
				break 'b20;
			}
		}
		'b23: {
			if ((3u32 < v72)) {
				v156 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v125[0], v125[1], v125[2], v125[3], v24.wrapping_add(96u64), v119[0], v119[1], v119[2], v119[3]);
				v159 = v156;
				break 'b23;
			} else {
				v159 = splat(0u32 as u32);
				break 'b23;
			}
		}
		'b26: {
			if ((4u32 < v72)) {
				v163 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v125[0], v125[1], v125[2], v125[3], v24.wrapping_add(128u64), v119[0], v119[1], v119[2], v119[3]);
				v166 = v163;
				break 'b26;
			} else {
				v166 = splat(0u32 as u32);
				break 'b26;
			}
		}
		'b29: {
			if ((5u32 < v72)) {
				v170 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v125[0], v125[1], v125[2], v125[3], v24.wrapping_add(160u64), v119[0], v119[1], v119[2], v119[3]);
				v173 = v170;
				break 'b29;
			} else {
				v173 = splat(0u32 as u32);
				break 'b29;
			}
		}
		'b32: {
			if ((6u32 < v72)) {
				v177 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v125[0], v125[1], v125[2], v125[3], v24.wrapping_add(192u64), v119[0], v119[1], v119[2], v119[3]);
				v180 = v177;
				break 'b32;
			} else {
				v180 = splat(0u32 as u32);
				break 'b32;
			}
		}
		'b35: {
			if ((7u32 < v72)) {
				v184 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v125[0], v125[1], v125[2], v125[3], v24.wrapping_add(224u64), v119[0], v119[1], v119[2], v119[3]);
				v187 = v184;
				break 'b35;
			} else {
				v187 = splat(0u32 as u32);
				break 'b35;
			}
		}
		'b38: {
			if v130 {
				v197 = bsl_r(v125, clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v138, v145), v152), v159), v166), v173), v180), v187), splat(256u32 as u32)), splat(if v130 { u32::MAX } else { 0 }));
				v200 = v197;
				break 'b38;
			} else {
				v200 = splat(if v130 { u32::MAX } else { 0 });
				break 'b38;
			}
		}
		'b43: {
			v201 = v200;
			v202 = and_r(v125, v201);
			v203 = bic_r(v125, v201);
			v205 = orr_r(v138, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v145.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v207 = orr_r(v205, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v152.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v210 = bsl_r(v202, orr_r(v207, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v159.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
			v212 = orr_r(v166, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v173.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v214 = orr_r(v212, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v180.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v217 = bsl_r(v202, orr_r(v214, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v187.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
			v218 = any(&v203);
			if v218 {
				v222 = bsl_r(v203, orr_r(v138, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v145.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v225 = bsl_r(v203, orr_r(v152, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v159.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v228 = bsl_r(v203, orr_r(v166, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v173.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v231 = bsl_r(v203, orr_r(v180, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v187.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				if ((!v130)) {
					'b48: {
						if ((8u32 < v72)) {
							v258 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v203[0], v203[1], v203[2], v203[3], v24.wrapping_add(256u64), v119[0], v119[1], v119[2], v119[3]);
							v261 = v258;
							break 'b48;
						} else {
							v261 = splat(0u32 as u32);
							break 'b48;
						}
					}
					'b57: {
						if ((9u32 < v72)) {
							v265 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v203[0], v203[1], v203[2], v203[3], v24.wrapping_add(288u64), v119[0], v119[1], v119[2], v119[3]);
							v268 = v265;
							break 'b57;
						} else {
							v268 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b72: {
						if ((10u32 < v72)) {
							v272 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v203[0], v203[1], v203[2], v203[3], v24.wrapping_add(320u64), v119[0], v119[1], v119[2], v119[3]);
							v275 = v272;
							break 'b72;
						} else {
							v275 = splat(0u32 as u32);
							break 'b72;
						}
					}
					'b87: {
						if ((11u32 < v72)) {
							v279 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v203[0], v203[1], v203[2], v203[3], v24.wrapping_add(352u64), v119[0], v119[1], v119[2], v119[3]);
							v282 = v279;
							break 'b87;
						} else {
							v282 = splat(0u32 as u32);
							break 'b87;
						}
					}
					'b106: {
						if ((12u32 < v72)) {
							v286 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v203[0], v203[1], v203[2], v203[3], v24.wrapping_add(384u64), v119[0], v119[1], v119[2], v119[3]);
							v289 = v286;
							break 'b106;
						} else {
							v289 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b131: {
						if ((13u32 < v72)) {
							v293 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v203[0], v203[1], v203[2], v203[3], v24.wrapping_add(416u64), v119[0], v119[1], v119[2], v119[3]);
							v296 = v293;
							break 'b131;
						} else {
							v296 = splat(0u32 as u32);
							break 'b131;
						}
					}
					'b158: {
						if ((14u32 < v72)) {
							v300 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v203[0], v203[1], v203[2], v203[3], v24.wrapping_add(448u64), v119[0], v119[1], v119[2], v119[3]);
							v303 = v300;
							break 'b158;
						} else {
							v303 = splat(0u32 as u32);
							break 'b158;
						}
					}
					'b182: {
						if ((15u32 < v72)) {
							v307 = i2ac269fc46db248c(cx, fp.wrapping_add(29184), v203[0], v203[1], v203[2], v203[3], v24.wrapping_add(480u64), v119[0], v119[1], v119[2], v119[3]);
							v310 = v307;
							break 'b182;
						} else {
							v310 = splat(0u32 as u32);
							break 'b182;
						}
					}
					v313 = bsl_r(v203, orr_r(v261, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v268.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v316 = bsl_r(v203, orr_r(v275, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v282.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v319 = bsl_r(v203, orr_r(v289, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v296.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v322 = bsl_r(v203, orr_r(v303, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v310.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					(v235, v236, v237, v238, v239, v240, v241, v242) = (v222, v225, v228, v231, v313, v316, v319, v322);
					break 'b43;
				} else {
					(v235, v236, v237, v238, v239, v240, v241, v242) = (v222, v225, v228, v231, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b43;
				}
			} else {
				(v235, v236, v237, v238, v239, v240, v241, v242) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b43;
			}
		}
		'b50: {
			v246 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v125, v117), 4);
			v247 = add_r(v117, splat(1u32 as u32));
			v251 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v125, v247), 4);
			v252 = any(&v202);
			if v252 {
				(v329, v330, v331, v332, v333, v334, v335, v336, v337, v338, v339, v340, v341, v342) = (v202, v246, v43, splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()), splat(if false { u32::MAX } else { 0 }));
				'l49: loop {
					'b60: {
						v343 = any(&v329);
						if v343 {
							v351 = add_r(v330, splat(4u32 as u32));
							v353 = cle_r(v351, v251);
							v354 = and_r(v329, v353);
							v355 = any(&v354);
							if v355 {
								v359 = mul64(cat_w(v330, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v361 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v354, v330), 4);
								v362 = add_r(v330, splat(1u32 as u32));
								v364 = mul64(cat_w(v362, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v366 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v354, v362), 4);
								v367 = add_r(v330, splat(2u32 as u32));
								v369 = mul64(cat_w(v367, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v371 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v354, v367), 4);
								v372 = add_r(v330, splat(3u32 as u32));
								v374 = mul64(cat_w(v372, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v376 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v354, v372), 4);
								(v379, v380, v381, v382, v383, v384, v385, v386, v387, v388) = (v354, splat(0u32 as u32), v361, v366, v371, v376, v332, v333, v334, v335);
								'l65: loop {
									'b83: {
										v389 = any(&v379);
										if v389 {
											'b88: {
												v402 = (words4(clt_r(v380, splat(v74 as u32)))[first(&v379) & 15] != 0);
												if v402 {
													v406 = bsl_r(v379, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v381.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v402 { u32::MAX } else { 0 }));
													v409 = v406;
													break 'b88;
												} else {
													v409 = splat(if v402 { u32::MAX } else { 0 });
													break 'b88;
												}
											}
											v411 = and_r(v409, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v382.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v413 = and_r(v411, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v383.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v416 = and_r(v413, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v384.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v417 = and_r(v379, v416);
											v418 = any(&v417);
											if v418 {
												'b120: {
													v421 = mul_r(v381, splat(2u32 as u32));
													v423 = mul64(cat_w(v421, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v425 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v417, v421), 8);
													v426 = v29.wrapping_add(8u64);
													v428 = ld_u64((0u64.wrapping_add((v426 as u64))) as *const u8, ix_on(v417, v421), 8);
													v429 = lo::<4, 8>(v425);
													v431 = lo::<4, 8>(shr64(v425, (32u64 as u32) % 64));
													v432 = and_r(v429, splat(65535u32 as u32));
													v433 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v429.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v435 = clt_r(v432, splat(4u32 as u32));
													v436 = bic_r(v417, v435);
													v437 = bsl_r(v436, v217, v210);
													v441 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v437.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v432, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v443 = clt_r(v433, splat(2u32 as u32));
													v444 = and_r(v417, v443);
													v445 = bic_r(v417, v443);
													v447 = ceq_r(v433, splat(1u32 as u32));
													v448 = bic_r(v444, v447);
													v450 = and_r(clt_r(v441, v431), splat(1));
													v455 = bsl_r(v444, cne_r(bsl_r(v448, and_r(ceq_r(v441, v431), splat(1)), v450), R([vdupq_n_u32(0); 4])), v385);
													v456 = any(&v445);
													if v456 {
														v462 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v431, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v464 = and_r(v441, splat(0xffff));
														v465 = clt_r(v464, splat(512u32 as u32));
														v466 = v465;
														v467 = and_r(v445, v466);
														v472 = lda_u32(add64(v462, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v464.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v467);
														v478 = bsl_r(v445, and_r(v465, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v472.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v464, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v455);
														v481 = v478;
														break 'b120;
													} else {
														v481 = v455;
														break 'b120;
													}
												}
												'b145: {
													v482 = v481;
													v483 = bic_r(v417, v482);
													v484 = lo::<4, 8>(v428);
													v489 = bsl_r(v417, bsl_r(v483, (lo::<4, 8>(shr64(v428, (32u64 as u32) % 64))), v484), v381);
													v491 = mul_r(v382, splat(2u32 as u32));
													v493 = mul64(cat_w(v491, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v495 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v417, v491), 8);
													v497 = ld_u64((0u64.wrapping_add((v426 as u64))) as *const u8, ix_on(v417, v491), 8);
													v498 = lo::<4, 8>(v495);
													v500 = lo::<4, 8>(shr64(v495, (32u64 as u32) % 64));
													v501 = and_r(v498, splat(65535u32 as u32));
													v502 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v498.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v504 = clt_r(v501, splat(4u32 as u32));
													v505 = bic_r(v417, v504);
													v506 = bsl_r(v505, v217, v210);
													v510 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v506.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v501, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v512 = clt_r(v502, splat(2u32 as u32));
													v513 = and_r(v417, v512);
													v514 = bic_r(v417, v512);
													v516 = ceq_r(v502, splat(1u32 as u32));
													v517 = bic_r(v513, v516);
													v519 = and_r(clt_r(v510, v500), splat(1));
													v524 = bsl_r(v513, cne_r(bsl_r(v517, and_r(ceq_r(v510, v500), splat(1)), v519), R([vdupq_n_u32(0); 4])), v386);
													v525 = any(&v514);
													if v525 {
														v530 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v500, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v532 = and_r(v510, splat(0xffff));
														v533 = clt_r(v532, splat(512u32 as u32));
														v534 = v533;
														v535 = and_r(v514, v534);
														v540 = lda_u32(add64(v530, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v532.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v535);
														v546 = bsl_r(v514, and_r(v533, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v540.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v532, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v524);
														v549 = v546;
														break 'b145;
													} else {
														v549 = v524;
														break 'b145;
													}
												}
												'b174: {
													v550 = v549;
													v551 = bic_r(v417, v550);
													v552 = lo::<4, 8>(v497);
													v557 = bsl_r(v417, bsl_r(v551, (lo::<4, 8>(shr64(v497, (32u64 as u32) % 64))), v552), v382);
													v559 = mul_r(v383, splat(2u32 as u32));
													v561 = mul64(cat_w(v559, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v563 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v417, v559), 8);
													v565 = ld_u64((0u64.wrapping_add((v426 as u64))) as *const u8, ix_on(v417, v559), 8);
													v566 = lo::<4, 8>(v563);
													v568 = lo::<4, 8>(shr64(v563, (32u64 as u32) % 64));
													v569 = and_r(v566, splat(65535u32 as u32));
													v570 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v566.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v572 = clt_r(v569, splat(4u32 as u32));
													v573 = bic_r(v417, v572);
													v574 = bsl_r(v573, v217, v210);
													v578 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v574.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v569, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v580 = clt_r(v570, splat(2u32 as u32));
													v581 = and_r(v417, v580);
													v582 = bic_r(v417, v580);
													v584 = ceq_r(v570, splat(1u32 as u32));
													v585 = bic_r(v581, v584);
													v587 = and_r(clt_r(v578, v568), splat(1));
													v592 = bsl_r(v581, cne_r(bsl_r(v585, and_r(ceq_r(v578, v568), splat(1)), v587), R([vdupq_n_u32(0); 4])), v387);
													v593 = any(&v582);
													if v593 {
														v598 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v568, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v600 = and_r(v578, splat(0xffff));
														v601 = clt_r(v600, splat(512u32 as u32));
														v602 = v601;
														v603 = and_r(v582, v602);
														v608 = lda_u32(add64(v598, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v600.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v603);
														v614 = bsl_r(v582, and_r(v601, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v608.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v600, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v592);
														v617 = v614;
														break 'b174;
													} else {
														v617 = v592;
														break 'b174;
													}
												}
												'b191: {
													v618 = v617;
													v619 = bic_r(v417, v618);
													v620 = lo::<4, 8>(v565);
													v625 = bsl_r(v417, bsl_r(v619, (lo::<4, 8>(shr64(v565, (32u64 as u32) % 64))), v620), v383);
													v627 = mul_r(v384, splat(2u32 as u32));
													v629 = mul64(cat_w(v627, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
													v631 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v417, v627), 8);
													v633 = ld_u64((0u64.wrapping_add((v426 as u64))) as *const u8, ix_on(v417, v627), 8);
													v634 = lo::<4, 8>(v631);
													v636 = lo::<4, 8>(shr64(v631, (32u64 as u32) % 64));
													v637 = and_r(v634, splat(65535u32 as u32));
													v638 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v634.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v640 = clt_r(v637, splat(4u32 as u32));
													v641 = bic_r(v417, v640);
													v642 = bsl_r(v641, v217, v210);
													v646 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v642.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v637, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
													v648 = clt_r(v638, splat(2u32 as u32));
													v649 = and_r(v417, v648);
													v650 = bic_r(v417, v648);
													v652 = ceq_r(v638, splat(1u32 as u32));
													v653 = bic_r(v649, v652);
													v655 = and_r(clt_r(v646, v636), splat(1));
													v660 = bsl_r(v649, cne_r(bsl_r(v653, and_r(ceq_r(v646, v636), splat(1)), v655), R([vdupq_n_u32(0); 4])), v388);
													v661 = any(&v650);
													if v661 {
														v666 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v636, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
														v668 = and_r(v646, splat(0xffff));
														v669 = clt_r(v668, splat(512u32 as u32));
														v670 = v669;
														v671 = and_r(v650, v670);
														v676 = lda_u32(add64(v666, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v668.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v671);
														v682 = bsl_r(v650, and_r(v669, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v676.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v668, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v660);
														v685 = v682;
														break 'b191;
													} else {
														v685 = v660;
														break 'b191;
													}
												}
												v686 = v685;
												v687 = bic_r(v417, v686);
												v688 = lo::<4, 8>(v633);
												v693 = bsl_r(v417, bsl_r(v687, (lo::<4, 8>(shr64(v633, (32u64 as u32) % 64))), v688), v384);
												v694 = bic_r(v417, v124);
												v695 = any(&v694);
												if v695 {
													v698 = bsl_r(v694, add_r(v380, splat(1u32 as u32)), v380);
													(v379, v380, v381, v382, v383, v384, v385, v386, v387, v388) = (v694, v698, v489, v557, v625, v693, v481, v549, v617, v685);
													continue 'l65;
												} else {
													(v391, v392, v393, v394, v395, v396, v397, v398) = (v489, v557, v625, v693, v481, v549, v617, v685);
													break 'b83;
												}
											} else {
												(v391, v392, v393, v394, v395, v396, v397, v398) = (v381, v382, v383, v384, v385, v386, v387, v388);
												break 'b83;
											}
										} else {
											(v391, v392, v393, v394, v395, v396, v397, v398) = (v381, v382, v383, v384, v385, v386, v387, v388);
											break 'b83;
										}
									}
									v399 = bic_r(v354, v124);
									(v701, v702, v703, v704) = (v399, v380, v391, v336);
									'l89: loop {
										'b111: {
											v705 = any(&v701);
											if v705 {
												v710 = clt_r(v702, splat(v74 as u32));
												v713 = and_r(v710, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v703.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
												v714 = and_r(v701, v713);
												v715 = any(&v714);
												if v715 {
													'b134: {
														v719 = mul_r(v703, splat(2u32 as u32));
														v721 = mul64(cat_w(v719, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
														v723 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v714, v719), 8);
														v724 = v29.wrapping_add(8u64);
														v726 = ld_u64((0u64.wrapping_add((v724 as u64))) as *const u8, ix_on(v714, v719), 8);
														v727 = lo::<4, 8>(v723);
														v729 = lo::<4, 8>(shr64(v723, (32u64 as u32) % 64));
														v730 = and_r(v727, splat(65535u32 as u32));
														v731 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v727.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														v733 = clt_r(v730, splat(4u32 as u32));
														v734 = bic_r(v714, v733);
														v735 = bsl_r(v734, v217, v210);
														v739 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v735.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v730, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
														v741 = clt_r(v731, splat(2u32 as u32));
														v742 = and_r(v714, v741);
														v743 = bic_r(v714, v741);
														v745 = ceq_r(v731, splat(1u32 as u32));
														v746 = bic_r(v742, v745);
														v748 = and_r(clt_r(v739, v729), splat(1));
														v753 = bsl_r(v742, cne_r(bsl_r(v746, and_r(ceq_r(v739, v729), splat(1)), v748), R([vdupq_n_u32(0); 4])), v704);
														v754 = any(&v743);
														if v754 {
															v760 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v729, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
															v762 = and_r(v739, splat(0xffff));
															v763 = clt_r(v762, splat(512u32 as u32));
															v764 = v763;
															v765 = and_r(v743, v764);
															v770 = lda_u32(add64(v760, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v762.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v765);
															v776 = bsl_r(v743, and_r(v763, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v770.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v762, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v753);
															v779 = v776;
															break 'b134;
														} else {
															v779 = v753;
															break 'b134;
														}
													}
													v780 = v779;
													v781 = bic_r(v714, v780);
													v782 = lo::<4, 8>(v726);
													v787 = bsl_r(v714, bsl_r(v781, (lo::<4, 8>(shr64(v726, (32u64 as u32) % 64))), v782), v703);
													v788 = bic_r(v714, v124);
													v789 = any(&v788);
													if v789 {
														v791 = add_r(v702, splat(1u32 as u32));
														(v701, v702, v703, v704) = (v788, v791, v787, v779);
														continue 'l89;
													} else {
														(v707, v708) = (v787, v779);
														break 'b111;
													}
												} else {
													(v707, v708) = (v703, v704);
													break 'b111;
												}
											} else {
												(v707, v708) = (v703, v704);
												break 'b111;
											}
										}
										(v794, v795, v796, v797) = (v399, v380, v392, v337);
										'l123: loop {
											'b150: {
												v798 = any(&v794);
												if v798 {
													v803 = clt_r(v795, splat(v74 as u32));
													v806 = and_r(v803, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v796.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
													v807 = and_r(v794, v806);
													v808 = any(&v807);
													if v808 {
														'b175: {
															v812 = mul_r(v796, splat(2u32 as u32));
															v814 = mul64(cat_w(v812, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
															v816 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v807, v812), 8);
															v817 = v29.wrapping_add(8u64);
															v819 = ld_u64((0u64.wrapping_add((v817 as u64))) as *const u8, ix_on(v807, v812), 8);
															v820 = lo::<4, 8>(v816);
															v822 = lo::<4, 8>(shr64(v816, (32u64 as u32) % 64));
															v823 = and_r(v820, splat(65535u32 as u32));
															v824 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v820.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v826 = clt_r(v823, splat(4u32 as u32));
															v827 = bic_r(v807, v826);
															v828 = bsl_r(v827, v217, v210);
															v832 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v828.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v823, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
															v834 = clt_r(v824, splat(2u32 as u32));
															v835 = and_r(v807, v834);
															v836 = bic_r(v807, v834);
															v838 = ceq_r(v824, splat(1u32 as u32));
															v839 = bic_r(v835, v838);
															v841 = and_r(clt_r(v832, v822), splat(1));
															v846 = bsl_r(v835, cne_r(bsl_r(v839, and_r(ceq_r(v832, v822), splat(1)), v841), R([vdupq_n_u32(0); 4])), v797);
															v847 = any(&v836);
															if v847 {
																v853 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v822, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v855 = and_r(v832, splat(0xffff));
																v856 = clt_r(v855, splat(512u32 as u32));
																v857 = v856;
																v858 = and_r(v836, v857);
																v863 = lda_u32(add64(v853, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v855.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v858);
																v869 = bsl_r(v836, and_r(v856, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v863.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v855, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v846);
																v872 = v869;
																break 'b175;
															} else {
																v872 = v846;
																break 'b175;
															}
														}
														v873 = v872;
														v874 = bic_r(v807, v873);
														v875 = lo::<4, 8>(v819);
														v880 = bsl_r(v807, bsl_r(v874, (lo::<4, 8>(shr64(v819, (32u64 as u32) % 64))), v875), v796);
														v881 = bic_r(v807, v124);
														v882 = any(&v881);
														if v882 {
															v884 = add_r(v795, splat(1u32 as u32));
															(v794, v795, v796, v797) = (v881, v884, v880, v872);
															continue 'l123;
														} else {
															(v800, v801) = (v880, v872);
															break 'b150;
														}
													} else {
														(v800, v801) = (v796, v797);
														break 'b150;
													}
												} else {
													(v800, v801) = (v796, v797);
													break 'b150;
												}
											}
											(v887, v888, v889, v890) = (v399, v380, v393, v338);
											'l163: loop {
												'b189: {
													v891 = any(&v887);
													if v891 {
														v896 = clt_r(v888, splat(v74 as u32));
														v899 = and_r(v896, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v889.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v900 = and_r(v887, v899);
														v901 = any(&v900);
														if v901 {
															'b199: {
																v905 = mul_r(v889, splat(2u32 as u32));
																v907 = mul64(cat_w(v905, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
																v909 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v900, v905), 8);
																v910 = v29.wrapping_add(8u64);
																v912 = ld_u64((0u64.wrapping_add((v910 as u64))) as *const u8, ix_on(v900, v905), 8);
																v913 = lo::<4, 8>(v909);
																v915 = lo::<4, 8>(shr64(v909, (32u64 as u32) % 64));
																v916 = and_r(v913, splat(65535u32 as u32));
																v917 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v913.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																v919 = clt_r(v916, splat(4u32 as u32));
																v920 = bic_r(v900, v919);
																v921 = bsl_r(v920, v217, v210);
																v925 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v921.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v916, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
																v927 = clt_r(v917, splat(2u32 as u32));
																v928 = and_r(v900, v927);
																v929 = bic_r(v900, v927);
																v931 = ceq_r(v917, splat(1u32 as u32));
																v932 = bic_r(v928, v931);
																v934 = and_r(clt_r(v925, v915), splat(1));
																v939 = bsl_r(v928, cne_r(bsl_r(v932, and_r(ceq_r(v925, v915), splat(1)), v934), R([vdupq_n_u32(0); 4])), v890);
																v940 = any(&v929);
																if v940 {
																	v946 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v915, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																	v948 = and_r(v925, splat(0xffff));
																	v949 = clt_r(v948, splat(512u32 as u32));
																	v950 = v949;
																	v951 = and_r(v929, v950);
																	v956 = lda_u32(add64(v946, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v948.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v951);
																	v962 = bsl_r(v929, and_r(v949, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v956.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v948, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v939);
																	v965 = v962;
																	break 'b199;
																} else {
																	v965 = v939;
																	break 'b199;
																}
															}
															v966 = v965;
															v967 = bic_r(v900, v966);
															v968 = lo::<4, 8>(v912);
															v973 = bsl_r(v900, bsl_r(v967, (lo::<4, 8>(shr64(v912, (32u64 as u32) % 64))), v968), v889);
															v974 = bic_r(v900, v124);
															v975 = any(&v974);
															if v975 {
																v977 = add_r(v888, splat(1u32 as u32));
																(v887, v888, v889, v890) = (v974, v977, v973, v965);
																continue 'l163;
															} else {
																(v893, v894) = (v973, v965);
																break 'b189;
															}
														} else {
															(v893, v894) = (v889, v890);
															break 'b189;
														}
													} else {
														(v893, v894) = (v889, v890);
														break 'b189;
													}
												}
												(v980, v981, v982, v983) = (v399, v380, v394, v339);
												'l194: loop {
													'b206: {
														v984 = any(&v980);
														if v984 {
															v1006 = clt_r(v981, splat(v74 as u32));
															v1009 = and_r(v1006, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v982.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
															v1010 = and_r(v980, v1009);
															v1011 = any(&v1010);
															if v1011 {
																'b211: {
																	v1015 = mul_r(v982, splat(2u32 as u32));
																	v1017 = mul64(cat_w(v1015, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
																	v1019 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v1010, v1015), 8);
																	v1020 = v29.wrapping_add(8u64);
																	v1022 = ld_u64((0u64.wrapping_add((v1020 as u64))) as *const u8, ix_on(v1010, v1015), 8);
																	v1023 = lo::<4, 8>(v1019);
																	v1025 = lo::<4, 8>(shr64(v1019, (32u64 as u32) % 64));
																	v1026 = and_r(v1023, splat(65535u32 as u32));
																	v1027 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1023.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																	v1029 = clt_r(v1026, splat(4u32 as u32));
																	v1030 = bic_r(v1010, v1029);
																	v1031 = bsl_r(v1030, v217, v210);
																	v1035 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1031.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1026, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
																	v1037 = clt_r(v1027, splat(2u32 as u32));
																	v1038 = and_r(v1010, v1037);
																	v1039 = bic_r(v1010, v1037);
																	v1041 = ceq_r(v1027, splat(1u32 as u32));
																	v1042 = bic_r(v1038, v1041);
																	v1044 = and_r(clt_r(v1035, v1025), splat(1));
																	v1049 = bsl_r(v1038, cne_r(bsl_r(v1042, and_r(ceq_r(v1035, v1025), splat(1)), v1044), R([vdupq_n_u32(0); 4])), v983);
																	v1050 = any(&v1039);
																	if v1050 {
																		v1056 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v1025, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																		v1058 = and_r(v1035, splat(0xffff));
																		v1059 = clt_r(v1058, splat(512u32 as u32));
																		v1060 = v1059;
																		v1061 = and_r(v1039, v1060);
																		v1066 = lda_u32(add64(v1056, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1058.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1061);
																		v1072 = bsl_r(v1039, and_r(v1059, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1066.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1058, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1049);
																		v1075 = v1072;
																		break 'b211;
																	} else {
																		v1075 = v1049;
																		break 'b211;
																	}
																}
																v1076 = v1075;
																v1077 = bic_r(v1010, v1076);
																v1078 = lo::<4, 8>(v1022);
																v1083 = bsl_r(v1010, bsl_r(v1077, (lo::<4, 8>(shr64(v1022, (32u64 as u32) % 64))), v1078), v982);
																v1084 = bic_r(v1010, v124);
																v1085 = any(&v1084);
																if v1085 {
																	v1087 = add_r(v981, splat(1u32 as u32));
																	(v980, v981, v982, v983) = (v1084, v1087, v1083, v1075);
																	continue 'l194;
																} else {
																	(v986, v987) = (v1083, v1075);
																	break 'b206;
																}
															} else {
																(v986, v987) = (v982, v983);
																break 'b206;
															}
														} else {
															(v986, v987) = (v982, v983);
															break 'b206;
														}
													}
													'b212: {
														v988 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v707.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
														v990 = orr_r(v988, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v800.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v992 = orr_r(v990, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v893.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v995 = orr_r(v992, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v986.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
														v996 = and_r(v399, v995);
														v997 = f32::from_bits(2143289344u32 as u32);
														v998 = bsl_r(v996, splat(v997.to_bits()), v340);
														v999 = bsl_r(v996, splat(v997.to_bits()), v341);
														v1000 = bsl_r(v996, splat(if true { u32::MAX } else { 0 }), v342);
														v1001 = orr_r(v331, v996);
														v1002 = bic_r(v399, v1001);
														v1003 = bic_r(v1002, v124);
														v1004 = any(&v1003);
														if v1004 {
															v1091 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1003, v330), 4);
															v1093 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1003, v362), 4);
															v1095 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1003, v367), 4);
															v1097 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1003, v372), 4);
															v1100 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v707, splat((1i64 as i32) as u32)));
															v1104 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1003, v1100), 8);
															v1107 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v800, splat((1i64 as i32) as u32)));
															v1111 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1003, v1107), 8);
															v1114 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v893, splat((1i64 as i32) as u32)));
															v1118 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1003, v1114), 8);
															v1121 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v986, splat((1i64 as i32) as u32)));
															v1125 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1003, v1121), 8);
															v1128 = ((lo::<4, 8>(v1104)));
															v1129 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1091.0[r], v1128.0[r], v999.0[r]); r += 1; } R(_o) };
															v1130 = bsl_r(v1003, v1129, v999);
															v1134 = ((lo::<4, 8>(shr64(v1104, (32u64 as u32) % 64))));
															v1135 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1091.0[r], v1134.0[r], v998.0[r]); r += 1; } R(_o) };
															v1136 = bsl_r(v1003, v1135, v998);
															v1139 = ((lo::<4, 8>(v1111)));
															v1140 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1093.0[r], v1139.0[r], v1130.0[r]); r += 1; } R(_o) };
															v1141 = bsl_r(v1003, v1140, v999);
															v1145 = ((lo::<4, 8>(shr64(v1111, (32u64 as u32) % 64))));
															v1146 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1093.0[r], v1145.0[r], v1136.0[r]); r += 1; } R(_o) };
															v1147 = bsl_r(v1003, v1146, v998);
															v1150 = ((lo::<4, 8>(v1118)));
															v1151 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1095.0[r], v1150.0[r], v1141.0[r]); r += 1; } R(_o) };
															v1152 = bsl_r(v1003, v1151, v999);
															v1156 = ((lo::<4, 8>(shr64(v1118, (32u64 as u32) % 64))));
															v1157 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1095.0[r], v1156.0[r], v1147.0[r]); r += 1; } R(_o) };
															v1158 = bsl_r(v1003, v1157, v998);
															v1161 = ((lo::<4, 8>(v1125)));
															v1162 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1097.0[r], v1161.0[r], v1152.0[r]); r += 1; } R(_o) };
															v1163 = bsl_r(v1003, v1162, v999);
															v1167 = ((lo::<4, 8>(shr64(v1125, (32u64 as u32) % 64))));
															v1168 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1097.0[r], v1167.0[r], v1158.0[r]); r += 1; } R(_o) };
															v1169 = bsl_r(v1003, v1168, v998);
															(v1172, v1173) = (v1169, v1163);
															break 'b212;
														} else {
															(v1172, v1173) = (v998, v999);
															break 'b212;
														}
													}
													v1174 = bic_r(v354, v1001);
													v1175 = bic_r(v1174, v124);
													v1176 = any(&v1175);
													if v1176 {
														v1178 = bsl_r(v1175, v351, v330);
														(v329, v330, v331, v332, v333, v334, v335, v336, v337, v338, v339, v340, v341, v342) = (v1175, v1178, v1001, v395, v396, v397, v398, v708, v801, v894, v987, v1172, v1173, v1000);
														continue 'l49;
													} else {
														(v345, v346, v347) = (v1000, v1172, v1173);
														break 'b60;
													}
												}
											}
										}
									}
								}
							} else {
								(v345, v346, v347) = (v342, v340, v341);
								break 'b60;
							}
						} else {
							(v345, v346, v347) = (v342, v340, v341);
							break 'b60;
						}
					}
					v348 = bic_r(v202, v124);
					v349 = any(&v348);
					if v349 {
						v1182 = ceq_r(v345, R([vdupq_n_u32(0); 4]));
						v1183 = and_r(v348, v1182);
						v1184 = any(&v1183);
						if v1184 {
							(v1189, v1190, v1191, v1192, v1193, v1194) = (v1183, v330, v43, splat(if v66 { u32::MAX } else { 0 }), v346, v347);
							'l84: loop {
								v1195 = any(&v1189);
								if v1195 {
									v1198 = clt_r(v1190, v251);
									v1199 = and_r(v1189, v1198);
									v1200 = any(&v1199);
									if v1200 {
										v1204 = mul64(cat_w(v1190, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
										v1206 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1199, v1190), 4);
										(v1209, v1210, v1211, v1212) = (v1199, (0i64 as i32), v1206, v1192);
										'l112: loop {
											'b139: {
												v1213 = any(&v1209);
												if v1213 {
													'b151: {
														v1229 = (v1210 as u32);
														v1230 = (v1229 < v74);
														if v1230 {
															v1234 = bsl_r(v1209, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1211.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v1230 { u32::MAX } else { 0 }));
															v1237 = v1234;
															break 'b151;
														} else {
															v1237 = splat(if v1230 { u32::MAX } else { 0 });
															break 'b151;
														}
													}
													v1238 = v1237;
													v1239 = and_r(v1209, v1238);
													v1240 = any(&v1239);
													if v1240 {
														'b190: {
															v1243 = mul_r(v1211, splat(2u32 as u32));
															v1245 = mul64(cat_w(v1243, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
															v1247 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v1239, v1243), 8);
															v1248 = v29.wrapping_add(8u64);
															v1250 = ld_u64((0u64.wrapping_add((v1248 as u64))) as *const u8, ix_on(v1239, v1243), 8);
															v1251 = lo::<4, 8>(v1247);
															v1253 = lo::<4, 8>(shr64(v1247, (32u64 as u32) % 64));
															v1254 = and_r(v1251, splat(65535u32 as u32));
															v1255 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1251.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1257 = clt_r(v1254, splat(4u32 as u32));
															v1258 = bic_r(v1239, v1257);
															v1259 = bsl_r(v1258, v217, v210);
															v1263 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1259.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1254, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
															v1265 = clt_r(v1255, splat(2u32 as u32));
															v1266 = and_r(v1239, v1265);
															v1267 = bic_r(v1239, v1265);
															v1269 = ceq_r(v1255, splat(1u32 as u32));
															v1270 = bic_r(v1266, v1269);
															v1272 = and_r(clt_r(v1263, v1253), splat(1));
															v1277 = bsl_r(v1266, cne_r(bsl_r(v1270, and_r(ceq_r(v1263, v1253), splat(1)), v1272), R([vdupq_n_u32(0); 4])), v1212);
															v1278 = any(&v1267);
															if v1278 {
																v1284 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v1253, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v1286 = and_r(v1263, splat(0xffff));
																v1287 = clt_r(v1286, splat(512u32 as u32));
																v1288 = v1287;
																v1289 = and_r(v1267, v1288);
																v1294 = lda_u32(add64(v1284, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1286.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1289);
																v1300 = bsl_r(v1267, and_r(v1287, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1294.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1286, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1277);
																v1303 = v1300;
																break 'b190;
															} else {
																v1303 = v1277;
																break 'b190;
															}
														}
														v1304 = v1303;
														v1305 = bic_r(v1239, v1304);
														v1306 = lo::<4, 8>(v1250);
														v1311 = bsl_r(v1239, bsl_r(v1305, (lo::<4, 8>(shr64(v1250, (32u64 as u32) % 64))), v1306), v1211);
														v1312 = bic_r(v1239, v124);
														v1313 = any(&v1312);
														if v1313 {
															v1316 = (v1229.wrapping_add(1u32) as i32);
															(v1209, v1210, v1211, v1212) = (v1312, v1316, v1311, v1303);
															continue 'l112;
														} else {
															(v1215, v1216) = (v1311, v1303);
															break 'b139;
														}
													} else {
														(v1215, v1216) = (v1211, v1212);
														break 'b139;
													}
												} else {
													(v1215, v1216) = (v1211, v1212);
													break 'b139;
												}
											}
											'b166: {
												v1217 = bic_r(v1199, v124);
												v1219 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1215.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v1220 = and_r(v1217, v1219);
												v1221 = f32::from_bits(2143289344u32 as u32);
												v1222 = bsl_r(v1220, splat(v1221.to_bits()), v1193);
												v1223 = bsl_r(v1220, splat(v1221.to_bits()), v1194);
												v1224 = orr_r(v1191, v1220);
												v1225 = bic_r(v1217, v1224);
												v1226 = bic_r(v1225, v124);
												v1227 = any(&v1226);
												if v1227 {
													v1322 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v1215, splat((1i64 as i32) as u32)));
													v1324 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1226, v1190), 4);
													v1325 = v1322;
													v1329 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1226, v1325), 8);
													v1332 = ((lo::<4, 8>(v1329)));
													v1333 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1324.0[r], v1332.0[r], v1223.0[r]); r += 1; } R(_o) };
													v1334 = bsl_r(v1226, v1333, v1223);
													v1338 = ((lo::<4, 8>(shr64(v1329, (32u64 as u32) % 64))));
													v1339 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1324.0[r], v1338.0[r], v1222.0[r]); r += 1; } R(_o) };
													v1340 = bsl_r(v1226, v1339, v1222);
													(v1343, v1344) = (v1340, v1334);
													break 'b166;
												} else {
													(v1343, v1344) = (v1222, v1223);
													break 'b166;
												}
											}
											v1345 = bic_r(v1199, v1224);
											v1346 = bic_r(v1345, v124);
											v1347 = any(&v1346);
											if v1347 {
												v1350 = bsl_r(v1346, add_r(v1190, splat(1u32 as u32)), v1190);
												(v1189, v1190, v1191, v1192, v1193, v1194) = (v1346, v1350, v1224, v1216, v1343, v1344);
												continue 'l84;
											} else {
												(v326, v327) = (v1343, v1344);
												break 'b50;
											}
										}
									} else {
										(v326, v327) = (v1193, v1194);
										break 'b50;
									}
								} else {
									(v326, v327) = (v1193, v1194);
									break 'b50;
								}
							}
						} else {
							(v326, v327) = (v346, v347);
							break 'b50;
						}
					} else {
						(v326, v327) = (v346, v347);
						break 'b50;
					}
				}
			} else {
				(v326, v327) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b50;
			}
		}
		'b62: {
			if v218 {
				(v1358, v1359, v1360, v1361, v1362, v1363) = (v203, v246, v43, splat(if v66 { u32::MAX } else { 0 }), v326, v327);
				'l61: loop {
					v1364 = any(&v1358);
					if v1364 {
						v1367 = clt_r(v1359, v251);
						v1368 = and_r(v1358, v1367);
						v1369 = any(&v1368);
						if v1369 {
							'b94: {
								v1373 = mul64(cat_w(v1359, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
								v1375 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v1368, v1359), 4);
								if v1369 {
									if ((0u32 < v74)) {
										(v1378, v1379, v1380, v1381, v1382) = (v1368, v1375, v43, v1361, (0i64 as i32));
										'l103: loop {
											'b128: {
												v1384 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v1379.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v1385 = and_r(v1378, v1384);
												v1386 = orr_r(v1380, v1385);
												v1387 = bic_r(v1378, v1386);
												v1388 = bic_r(v1387, v124);
												v1389 = any(&v1388);
												if v1389 {
													'b140: {
														v1404 = mul_r(v1379, splat(2u32 as u32));
														v1406 = mul64(cat_w(v1404, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64));
														v1408 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v1388, v1404), 8);
														v1409 = v29.wrapping_add(8u64);
														v1411 = ld_u64((0u64.wrapping_add((v1409 as u64))) as *const u8, ix_on(v1388, v1404), 8);
														v1412 = lo::<4, 8>(v1408);
														v1414 = lo::<4, 8>(shr64(v1408, (32u64 as u32) % 64));
														v1415 = and_r(v1412, splat(65535u32 as u32));
														v1416 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1412.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														if v130 {
															v1422 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1415.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1426 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1422, splat(0u32 as u32)), splat(1))), v235);
															v1431 = orr_r(v1426, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1422, splat(1u32 as u32)), splat(1))), v236));
															v1436 = orr_r(v1431, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1422, splat(2u32 as u32)), splat(1))), v237));
															v1441 = orr_r(v1436, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1422, splat(3u32 as u32)), splat(1))), v238));
															v1445 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1441.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1415, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v1492 = v1445;
															break 'b140;
														} else {
															v1447 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1415.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v1451 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1447, splat(0u32 as u32)), splat(1))), v235);
															v1456 = orr_r(v1451, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1447, splat(1u32 as u32)), splat(1))), v236));
															v1461 = orr_r(v1456, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1447, splat(2u32 as u32)), splat(1))), v237));
															v1466 = orr_r(v1461, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1447, splat(3u32 as u32)), splat(1))), v238));
															v1471 = orr_r(v1466, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1447, splat(4u32 as u32)), splat(1))), v239));
															v1476 = orr_r(v1471, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1447, splat(5u32 as u32)), splat(1))), v240));
															v1481 = orr_r(v1476, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1447, splat(6u32 as u32)), splat(1))), v241));
															v1486 = orr_r(v1481, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v1447, splat(7u32 as u32)), splat(1))), v242));
															v1490 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1486.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v1415, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v1492 = v1490;
															break 'b140;
														}
													}
													'b169: {
														v1494 = ceq_r(v1416, splat(1u32 as u32));
														v1495 = and_r(v1388, v1494);
														v1496 = bic_r(v1388, v1494);
														v1498 = bsl_r(v1495, clt_r(v1492, v1414), v1381);
														v1499 = any(&v1496);
														if v1499 {
															v1502 = ceq_r(v1416, splat(0u32 as u32));
															v1503 = and_r(v1496, v1502);
															v1504 = bic_r(v1496, v1502);
															v1506 = bsl_r(v1503, ceq_r(v1492, v1414), v1498);
															v1507 = any(&v1504);
															if v1507 {
																v1523 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v1414, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																v1525 = and_r(v1492, splat(0xffff));
																v1526 = clt_r(v1525, splat(512u32 as u32));
																v1527 = v1526;
																v1528 = and_r(v1504, v1527);
																v1533 = lda_u32(add64(v1523, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1525.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v1528);
																v1539 = bsl_r(v1504, and_r(v1526, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v1533.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1525, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v1506);
																v1510 = v1539;
																break 'b169;
															} else {
																v1510 = v1506;
																break 'b169;
															}
														} else {
															v1510 = v1498;
															break 'b169;
														}
													}
													v1511 = v1510;
													v1512 = bic_r(v1388, v1511);
													v1513 = lo::<4, 8>(v1411);
													v1518 = bsl_r(v1388, bsl_r(v1512, (lo::<4, 8>(shr64(v1411, (32u64 as u32) % 64))), v1513), v1379);
													(v1419, v1420) = (v1518, v1510);
													break 'b128;
												} else {
													(v1419, v1420) = (v1379, v1381);
													break 'b128;
												}
											}
											if v1389 {
												v1544 = ((((v1382 as u32)).wrapping_add(1u32)) as i32);
												if v1389 {
													if ((((v1544 as u32)) < v74)) {
														(v1378, v1379, v1380, v1381, v1382) = (v1388, v1419, v1386, v1420, v1544);
														continue 'l103;
													} else {
														(v1391, v1392) = (v1419, v1420);
														break 'b94;
													}
												} else {
													(v1391, v1392) = (v1419, v1420);
													break 'b94;
												}
											} else {
												(v1391, v1392) = (v1419, v1420);
												break 'b94;
											}
										}
									} else {
										(v1391, v1392) = (v1375, v1361);
										break 'b94;
									}
								} else {
									(v1391, v1392) = (v1375, v1361);
									break 'b94;
								}
							}
							'b117: {
								v1393 = bic_r(v1368, v124);
								v1394 = any(&v1393);
								if v1394 {
									v1554 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v1391.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v1555 = and_r(v1393, v1554);
									v1556 = f32::from_bits(2143289344u32 as u32);
									v1557 = bsl_r(v1555, splat(v1556.to_bits()), v1362);
									v1558 = bsl_r(v1555, splat(v1556.to_bits()), v1363);
									v1559 = orr_r(v1360, v1555);
									v1560 = bic_r(v1393, v1559);
									v1561 = bic_r(v1560, v124);
									v1562 = any(&v1561);
									if v1562 {
										v1575 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v1391, splat((1i64 as i32) as u32)));
										v1577 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v1561, v1359), 4);
										v1578 = v1575;
										v1582 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1561, v1578), 8);
										v1585 = ((lo::<4, 8>(v1582)));
										v1586 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1577.0[r], v1585.0[r], v1558.0[r]); r += 1; } R(_o) };
										v1587 = bsl_r(v1561, v1586, v1558);
										v1591 = ((lo::<4, 8>(shr64(v1582, (32u64 as u32) % 64))));
										v1592 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v1577.0[r], v1591.0[r], v1557.0[r]); r += 1; } R(_o) };
										v1593 = bsl_r(v1561, v1592, v1557);
										(v1565, v1566, v1567) = (v1559, v1593, v1587);
										break 'b117;
									} else {
										(v1565, v1566, v1567) = (v1559, v1557, v1558);
										break 'b117;
									}
								} else {
									(v1565, v1566, v1567) = (v1360, v1362, v1363);
									break 'b117;
								}
							}
							v1568 = bic_r(v1368, v1565);
							v1569 = bic_r(v1568, v124);
							v1570 = any(&v1569);
							if v1570 {
								v1596 = add_r(v1359, splat(1u32 as u32));
								(v1358, v1359, v1360, v1361, v1362, v1363) = (v1569, v1596, v1565, v1392, v1566, v1567);
								continue 'l61;
							} else {
								(v1355, v1356) = (v1567, v1566);
								break 'b62;
							}
						} else {
							(v1355, v1356) = (v1363, v1362);
							break 'b62;
						}
					} else {
						(v1355, v1356) = (v1363, v1362);
						break 'b62;
					}
				}
			} else {
				(v1355, v1356) = (v327, v326);
				break 'b62;
			}
		}
		if v126 {
			v1599 = mul_r(splat(2u32 as u32), v129);
			{ let i = words4(v1599); stj_u32(v125, v1355, |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v1604 = add_r(v1599, splat(1u32 as u32));
			{ let i = words4(v1604); stj_u32(v125, v1356, |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

