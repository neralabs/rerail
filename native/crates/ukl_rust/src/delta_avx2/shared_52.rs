//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `delta_work`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8df326d953993b2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u64 {
	let mut v24: R<1>;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v98: u64;
	let mut v114: u64;
	let mut v102: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v124: u64;
	let mut v121: u32;
	let mut v125: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v140: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v156: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v172: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v188: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v204: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v220: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v236: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v252: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v268: u32;
	let mut v270: u64;
	let mut v272: u32;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v284: u32;
	let mut v286: u64;
	let mut v288: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v316: u32;
	let mut v318: u64;
	let mut v320: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v332: u32;
	let mut v334: u64;
	let mut v336: u32;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v348: u32;
	let mut v350: u64;
	let mut v352: u32;
	let mut v356: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v364: u32;
	let mut v366: u64;
	let mut v368: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v380: u32;
	let mut v382: u64;
	let mut v384: u32;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v396: u32;
	let mut v398: u64;
	let mut v400: u32;
	let mut v404: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v412: u32;
	let mut v414: u64;
	let mut v416: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v428: u32;
	let mut v430: u64;
	'b3: {
		v24 = k;
		v50 = (((a0 as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v92 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v93 = (((v50 as u64)) as *const u64).read_unaligned();
		v94 = v50.wrapping_add(8u64);
		v98 = v94.wrapping_add((((v93.wrapping_sub(1u64) as u64)).wrapping_mul(32u64)));
		if ((v93 == 0u64)) {
			v114 = 0u64;
			break 'b3;
		} else {
			v102 = (((v98 as u64)) as *const u32).read_unaligned();
			if ((v102 != 4294967295u32)) {
				v114 = 0u64;
				break 'b3;
			} else {
				'b8: {
					v106 = v52.wrapping_add(0u64);
					v107 = (((v106 as u64)) as *const u32).read_unaligned();
					v108 = v98.wrapping_add(16u64);
					v109 = (((v108 as u64)) as *const u64).read_unaligned();
					if ((v107 == ((v109.wrapping_shr(32u64 as u32) as u32)))) {
						v117 = (((v52.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v119 = v54.wrapping_sub(((v117 as u64)));
						v124 = v119;
						break 'b8;
					} else {
						v121 = (((v106 as u64)) as *const u32).read_unaligned();
						if ((v121 == 0u32)) {
							v124 = 0u64;
							break 'b8;
						} else {
							v132 = v52.wrapping_add(8u64);
							v133 = (((v132 as u64)) as *const u32).read_unaligned();
							v134 = (((v108 as u64)) as *const u64).read_unaligned();
							if ((v133 == ((v134.wrapping_shr(32u64 as u32) as u32)))) {
								v140 = (((v52.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v142 = v56.wrapping_sub(((v140 as u64)));
								v124 = v142;
								break 'b8;
							} else {
								v144 = (((v132 as u64)) as *const u32).read_unaligned();
								if ((v144 == 0u32)) {
									v124 = 0u64;
									break 'b8;
								} else {
									v148 = v52.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v150 = (((v108 as u64)) as *const u64).read_unaligned();
									if ((v149 == ((v150.wrapping_shr(32u64 as u32) as u32)))) {
										v156 = (((v52.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v158 = v58.wrapping_sub(((v156 as u64)));
										v124 = v158;
										break 'b8;
									} else {
										v160 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v160 == 0u32)) {
											v124 = 0u64;
											break 'b8;
										} else {
											v164 = v52.wrapping_add(24u64);
											v165 = (((v164 as u64)) as *const u32).read_unaligned();
											v166 = (((v108 as u64)) as *const u64).read_unaligned();
											if ((v165 == ((v166.wrapping_shr(32u64 as u32) as u32)))) {
												v172 = (((v52.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v174 = v60.wrapping_sub(((v172 as u64)));
												v124 = v174;
												break 'b8;
											} else {
												v176 = (((v164 as u64)) as *const u32).read_unaligned();
												if ((v176 == 0u32)) {
													v124 = 0u64;
													break 'b8;
												} else {
													v180 = v52.wrapping_add(32u64);
													v181 = (((v180 as u64)) as *const u32).read_unaligned();
													v182 = (((v108 as u64)) as *const u64).read_unaligned();
													if ((v181 == ((v182.wrapping_shr(32u64 as u32) as u32)))) {
														v188 = (((v52.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v190 = v62.wrapping_sub(((v188 as u64)));
														v124 = v190;
														break 'b8;
													} else {
														v192 = (((v180 as u64)) as *const u32).read_unaligned();
														if ((v192 == 0u32)) {
															v124 = 0u64;
															break 'b8;
														} else {
															v196 = v52.wrapping_add(40u64);
															v197 = (((v196 as u64)) as *const u32).read_unaligned();
															v198 = (((v108 as u64)) as *const u64).read_unaligned();
															if ((v197 == ((v198.wrapping_shr(32u64 as u32) as u32)))) {
																v204 = (((v52.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v206 = v64.wrapping_sub(((v204 as u64)));
																v124 = v206;
																break 'b8;
															} else {
																v208 = (((v196 as u64)) as *const u32).read_unaligned();
																if ((v208 == 0u32)) {
																	v124 = 0u64;
																	break 'b8;
																} else {
																	v212 = v52.wrapping_add(48u64);
																	v213 = (((v212 as u64)) as *const u32).read_unaligned();
																	v214 = (((v108 as u64)) as *const u64).read_unaligned();
																	if ((v213 == ((v214.wrapping_shr(32u64 as u32) as u32)))) {
																		v220 = (((v52.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v222 = v66.wrapping_sub(((v220 as u64)));
																		v124 = v222;
																		break 'b8;
																	} else {
																		v224 = (((v212 as u64)) as *const u32).read_unaligned();
																		if ((v224 == 0u32)) {
																			v124 = 0u64;
																			break 'b8;
																		} else {
																			v228 = v52.wrapping_add(56u64);
																			v229 = (((v228 as u64)) as *const u32).read_unaligned();
																			v230 = (((v108 as u64)) as *const u64).read_unaligned();
																			if ((v229 == ((v230.wrapping_shr(32u64 as u32) as u32)))) {
																				v236 = (((v52.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v238 = v68.wrapping_sub(((v236 as u64)));
																				v124 = v238;
																				break 'b8;
																			} else {
																				v240 = (((v228 as u64)) as *const u32).read_unaligned();
																				if ((v240 == 0u32)) {
																					v124 = 0u64;
																					break 'b8;
																				} else {
																					v244 = v52.wrapping_add(64u64);
																					v245 = (((v244 as u64)) as *const u32).read_unaligned();
																					v246 = (((v108 as u64)) as *const u64).read_unaligned();
																					if ((v245 == ((v246.wrapping_shr(32u64 as u32) as u32)))) {
																						v252 = (((v52.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																						v254 = v70.wrapping_sub(((v252 as u64)));
																						v124 = v254;
																						break 'b8;
																					} else {
																						v256 = (((v244 as u64)) as *const u32).read_unaligned();
																						if ((v256 == 0u32)) {
																							v124 = 0u64;
																							break 'b8;
																						} else {
																							v260 = v52.wrapping_add(72u64);
																							v261 = (((v260 as u64)) as *const u32).read_unaligned();
																							v262 = (((v108 as u64)) as *const u64).read_unaligned();
																							if ((v261 == ((v262.wrapping_shr(32u64 as u32) as u32)))) {
																								v268 = (((v52.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																								v270 = v72.wrapping_sub(((v268 as u64)));
																								v124 = v270;
																								break 'b8;
																							} else {
																								v272 = (((v260 as u64)) as *const u32).read_unaligned();
																								if ((v272 == 0u32)) {
																									v124 = 0u64;
																									break 'b8;
																								} else {
																									v276 = v52.wrapping_add(80u64);
																									v277 = (((v276 as u64)) as *const u32).read_unaligned();
																									v278 = (((v108 as u64)) as *const u64).read_unaligned();
																									if ((v277 == ((v278.wrapping_shr(32u64 as u32) as u32)))) {
																										v284 = (((v52.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																										v286 = v74.wrapping_sub(((v284 as u64)));
																										v124 = v286;
																										break 'b8;
																									} else {
																										v288 = (((v276 as u64)) as *const u32).read_unaligned();
																										if ((v288 == 0u32)) {
																											v124 = 0u64;
																											break 'b8;
																										} else {
																											v292 = v52.wrapping_add(88u64);
																											v293 = (((v292 as u64)) as *const u32).read_unaligned();
																											v294 = (((v108 as u64)) as *const u64).read_unaligned();
																											if ((v293 == ((v294.wrapping_shr(32u64 as u32) as u32)))) {
																												v300 = (((v52.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																												v302 = v76.wrapping_sub(((v300 as u64)));
																												v124 = v302;
																												break 'b8;
																											} else {
																												v304 = (((v292 as u64)) as *const u32).read_unaligned();
																												if ((v304 == 0u32)) {
																													v124 = 0u64;
																													break 'b8;
																												} else {
																													v308 = v52.wrapping_add(96u64);
																													v309 = (((v308 as u64)) as *const u32).read_unaligned();
																													v310 = (((v108 as u64)) as *const u64).read_unaligned();
																													if ((v309 == ((v310.wrapping_shr(32u64 as u32) as u32)))) {
																														v316 = (((v52.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																														v318 = v78.wrapping_sub(((v316 as u64)));
																														v124 = v318;
																														break 'b8;
																													} else {
																														v320 = (((v308 as u64)) as *const u32).read_unaligned();
																														if ((v320 == 0u32)) {
																															v124 = 0u64;
																															break 'b8;
																														} else {
																															v324 = v52.wrapping_add(104u64);
																															v325 = (((v324 as u64)) as *const u32).read_unaligned();
																															v326 = (((v108 as u64)) as *const u64).read_unaligned();
																															if ((v325 == ((v326.wrapping_shr(32u64 as u32) as u32)))) {
																																v332 = (((v52.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																v334 = v80.wrapping_sub(((v332 as u64)));
																																v124 = v334;
																																break 'b8;
																															} else {
																																v336 = (((v324 as u64)) as *const u32).read_unaligned();
																																if ((v336 == 0u32)) {
																																	v124 = 0u64;
																																	break 'b8;
																																} else {
																																	v340 = v52.wrapping_add(112u64);
																																	v341 = (((v340 as u64)) as *const u32).read_unaligned();
																																	v342 = (((v108 as u64)) as *const u64).read_unaligned();
																																	if ((v341 == ((v342.wrapping_shr(32u64 as u32) as u32)))) {
																																		v348 = (((v52.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																		v350 = v82.wrapping_sub(((v348 as u64)));
																																		v124 = v350;
																																		break 'b8;
																																	} else {
																																		v352 = (((v340 as u64)) as *const u32).read_unaligned();
																																		if ((v352 == 0u32)) {
																																			v124 = 0u64;
																																			break 'b8;
																																		} else {
																																			v356 = v52.wrapping_add(120u64);
																																			v357 = (((v356 as u64)) as *const u32).read_unaligned();
																																			v358 = (((v108 as u64)) as *const u64).read_unaligned();
																																			if ((v357 == ((v358.wrapping_shr(32u64 as u32) as u32)))) {
																																				v364 = (((v52.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																				v366 = v84.wrapping_sub(((v364 as u64)));
																																				v124 = v366;
																																				break 'b8;
																																			} else {
																																				v368 = (((v356 as u64)) as *const u32).read_unaligned();
																																				if ((v368 == 0u32)) {
																																					v124 = 0u64;
																																					break 'b8;
																																				} else {
																																					v372 = v52.wrapping_add(128u64);
																																					v373 = (((v372 as u64)) as *const u32).read_unaligned();
																																					v374 = (((v108 as u64)) as *const u64).read_unaligned();
																																					if ((v373 == ((v374.wrapping_shr(32u64 as u32) as u32)))) {
																																						v380 = (((v52.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																						v382 = v86.wrapping_sub(((v380 as u64)));
																																						v124 = v382;
																																						break 'b8;
																																					} else {
																																						v384 = (((v372 as u64)) as *const u32).read_unaligned();
																																						if ((v384 == 0u32)) {
																																							v124 = 0u64;
																																							break 'b8;
																																						} else {
																																							v388 = v52.wrapping_add(136u64);
																																							v389 = (((v388 as u64)) as *const u32).read_unaligned();
																																							v390 = (((v108 as u64)) as *const u64).read_unaligned();
																																							if ((v389 == ((v390.wrapping_shr(32u64 as u32) as u32)))) {
																																								v396 = (((v52.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																								v398 = v88.wrapping_sub(((v396 as u64)));
																																								v124 = v398;
																																								break 'b8;
																																							} else {
																																								v400 = (((v388 as u64)) as *const u32).read_unaligned();
																																								if ((v400 == 0u32)) {
																																									v124 = 0u64;
																																									break 'b8;
																																								} else {
																																									v404 = v52.wrapping_add(144u64);
																																									v405 = (((v404 as u64)) as *const u32).read_unaligned();
																																									v406 = (((v108 as u64)) as *const u64).read_unaligned();
																																									if ((v405 == ((v406.wrapping_shr(32u64 as u32) as u32)))) {
																																										v412 = (((v52.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																										v414 = v90.wrapping_sub(((v412 as u64)));
																																										v124 = v414;
																																										break 'b8;
																																									} else {
																																										v416 = (((v404 as u64)) as *const u32).read_unaligned();
																																										if ((v416 == 0u32)) {
																																											v124 = 0u64;
																																											break 'b8;
																																										} else {
																																											v421 = (((v52.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																											v422 = (((v108 as u64)) as *const u64).read_unaligned();
																																											if ((v421 == ((v422.wrapping_shr(32u64 as u32) as u32)))) {
																																												v428 = (((v52.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																												v430 = v92.wrapping_sub(((v428 as u64)));
																																												v124 = v430;
																																												break 'b8;
																																											} else {
																																												v124 = 0u64;
																																												break 'b8;
																																											}
																																										}
																																									}
																																								}
																																							}
																																						}
																																					}
																																				}
																																			}
																																		}
																																	}
																																}
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
				v125 = (((v108 as u64)) as *const u64).read_unaligned();
				v129 = v124.wrapping_add(((((v125 as u32)) as u64))).wrapping_add(320u64);
				v114 = v129;
				break 'b3;
			}
		}
	}
	return v114;
}

/// `layer_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id907dbf9427ff9f1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v12: i64;
	let mut v14: R<1>;
	let mut v20: R<2>;
	v3 = k;
	v8 = lda_u64(a0, v3);
	v9 = lda_u64(a0, v3);
	v12 = (((112u32 & ((!7u32)))) as i64);
	v14 = lda_u32_o(add64(v9, splat64(112u64 as u64)), v3);
	v20 = add64(v8, cat_w((lo::<1, 2>(add64(splat64(v12 as u64), mul64(sx64(v14), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
	return add64(v20, splat64(((a1.wrapping_mul(120u32) as u64)) as u64));
}

/// `k0_pass_docs_items_n`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id92d2c45d298ed6b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v1: R<1>;
	let mut v4: u64;
	let mut v6: u64;
	let mut v8: u64;
	v1 = k;
	v4 = (((a2 as u64)) as *const u64).read_unaligned();
	v6 = i66e97e4abdc83e73(cx, fp.wrapping_add(14848), v1, a0, ((v4 as u32)));
	v8 = (((v6.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	return ((v8 as u32));
}

/// `merge_ranges_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9be88f1e360bd0a(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = id8df326d953993b2(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i83f010956e8b202a(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v86, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9c6a23636cdb08b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v9: i64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	'b3: {
		v0 = k;
		v9 = 0i64;
		v13 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
		v14 = v13;
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = add64(a0, splat64(32u64 as u64));
			v21 = lda_u64(add64(a0, splat64(8u64 as u64)), v15);
			v23 = lda_u32(add64(a0, splat64(20u64 as u64)), v15);
			v28 = lda_u32_o(add64(v21, cat_w(add_r(v23, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v15);
			v29 = ie32e2655eb4d1476(cx, fp.wrapping_add(8704), v15, v19, v28, a2);
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat64(v9 as u64);
			break 'b3;
		}
	}
	'b6: {
		v33 = any(&v16);
		if v33 {
			v35 = lda_u64(a0, v16);
			v37 = lda_u32(add64(a0, splat64(16u64 as u64)), v16);
			v39 = i8c324a1954edeb20(cx, fp.wrapping_add(10240), v16, v35, add_r(v37, splat(40u32 as u32)), a1, splat(a2 as u32));
			v41 = bsl_w(v16, v39, v32);
			v44 = v41;
			break 'b6;
		} else {
			v44 = v32;
			break 'b6;
		}
	}
	return v44;
}

/// `wv_xoutputs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9e47d3fd65e62ed(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: u64, a5: u32) -> R<1> {
	let mut v5: R<1>;
	let mut v13: R<1>;
	let mut v14: u32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v167: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v106: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	'b3: {
		v5 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v14 = 0u32;
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v34 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v5, a3), 1);
		v35 = ceq_r(v34, splat(1u32 as u32));
		v38 = orr_r(v35, ceq_r(v34, splat(2u32 as u32)));
		v39 = and_r(v5, v38);
		v40 = any(&v39);
		if v40 {
			v42 = i1bfe99ee20746239(cx, fp.wrapping_add(10240), v39, a0, a1, a3, false, a4, a5);
			(v45, v46) = (v39, v42);
			break 'b3;
		} else {
			(v45, v46) = (v13, splat(v14 as u32));
			break 'b3;
		}
	}
	'b8: {
		v47 = bic_r(v5, v45);
		v48 = any(&v47);
		if v48 {
			'b9: {
				v51 = ceq_r(v34, splat(7u32 as u32));
				v52 = and_r(v47, v51);
				v53 = bic_r(v47, v51);
				v54 = any(&v52);
				if v54 {
					v59 = i93a11befc2bef474(cx, fp.wrapping_add(10240), v52, a0, a1, a2, a3);
					v60 = v59;
					v61 = bic_r(v52, v60);
					v62 = bsl_r(v61, splat(0u32 as u32), splat(1u32 as u32));
					v65 = v62;
					break 'b9;
				} else {
					v65 = splat(v14 as u32);
					break 'b9;
				}
			}
			'b14: {
				v66 = any(&v53);
				if v66 {
					'b15: {
						v68 = ceq_r(v34, splat(4u32 as u32));
						v69 = v68;
						v70 = and_r(v53, v69);
						v71 = any(&v70);
						if v71 {
							v82 = add_r(a3, splat(12u32 as u32));
							v85 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v70, v82), 1);
							v89 = bsl_r(v70, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v85.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32)), v68);
							v92 = v89;
							break 'b15;
						} else {
							v92 = v68;
							break 'b15;
						}
					}
					'b23: {
						v93 = v92;
						v94 = and_r(v53, v93);
						v95 = bic_r(v53, v93);
						v96 = any(&v94);
						if v96 {
							'b24: {
								v98 = i9e32e06e8bb814a9(cx, fp.wrapping_add(10240), v94, a0, a1, a3, 0u32);
								v99 = ceq_r(v98, R([vdupq_n_u32(0); 1]));
								v100 = v99;
								v101 = and_r(v94, v100);
								v102 = any(&v101);
								if v102 {
									v108 = i9e32e06e8bb814a9(cx, fp.wrapping_add(10240), v101, a0, a1, a3, 1u32);
									v110 = bsl_r(v101, ceq_r(v108, R([vdupq_n_u32(0); 1])), v99);
									v113 = v110;
									break 'b24;
								} else {
									v113 = v99;
									break 'b24;
								}
							}
							v114 = v113;
							v115 = bic_r(v94, v114);
							v117 = bsl_r(v94, bsl_r(v115, splat(0u32 as u32), splat(1u32 as u32)), v65);
							v105 = v117;
							break 'b23;
						} else {
							v105 = v65;
							break 'b23;
						}
					}
					v106 = any(&v95);
					if v106 {
						'b29: {
							v121 = orr_r(ceq_r(v34, splat(3u32 as u32)), v68);
							v122 = and_r(v95, v121);
							v123 = bic_r(v95, v121);
							v124 = any(&v122);
							if v124 {
								v127 = i1bfe99ee20746239(cx, fp.wrapping_add(10240), v122, a0, a1, a3, true, 0u64, 0u32);
								v128 = cgt_r(v127, splat(0u32 as u32));
								v129 = add_r(a3, splat(12u32 as u32));
								v132 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v122, v129), 1);
								v136 = and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
								v139 = cne_r(and_r(v128, splat(1)), v136);
								v140 = bic_r(v122, v139);
								v142 = bsl_r(v122, bsl_r(v140, splat(0u32 as u32), splat(1u32 as u32)), v105);
								v145 = v142;
								break 'b29;
							} else {
								v145 = v105;
								break 'b29;
							}
						}
						v146 = any(&v123);
						if v146 {
							v148 = add_r(a3, splat(12u32 as u32));
							v151 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v123, v148), 1);
							v152 = and_r(v151, splat(255u32 as u32));
							v154 = i9f860ac84617ae3e(cx, fp.wrapping_add(10240), v123, a0, a1, add_r(a3, splat(32u32 as u32)));
							v156 = i9f860ac84617ae3e(cx, fp.wrapping_add(10240), v123, a0, a1, add_r(a3, splat(48u32 as u32)));
							v157 = i6c143e8e5d2b7c7d(cx, fp.wrapping_add(10240), v123, v152, v154, v156);
							v158 = v157;
							v159 = bic_r(v123, v158);
							v161 = bsl_r(v123, bsl_r(v159, splat(0u32 as u32), splat(1u32 as u32)), v145);
							v74 = v161;
							break 'b14;
						} else {
							v74 = v145;
							break 'b14;
						}
					} else {
						v74 = v105;
						break 'b14;
					}
				} else {
					v74 = v65;
					break 'b14;
				}
			}
			'b20: {
				v75 = ceq_r(v74, splat(1u32 as u32));
				v78 = and_r(v75, splat(if ((a4 != 0u64)) { u32::MAX } else { 0 }));
				v79 = and_r(v47, v78);
				v80 = any(&v79);
				if v80 {
					ifea2a16ec9fa8ac5(cx, fp.wrapping_add(10240), v79, v31, a1, a4, a5, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
					break 'b20;
				} else {
					break 'b20;
				}
			}
			v167 = bsl_r(v47, v74, v46);
			v57 = v167;
			break 'b8;
		} else {
			v57 = v46;
			break 'b8;
		}
	}
	return v57;
}

/// `enc_run_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida0561bcb740ccb1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v11: R<1>;
	let mut v16: i64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v97: R<1>;
	let mut v125: R<1>;
	v1 = k;
	v7 = 0u32;
	v11 = R([vdupq_n_u32(0); 1]);
	v16 = 0i64;
	v18 = lda_u64_o(add64(a0, splat64(240u64 as u64)), v1);
	v19 = add64(a1, splat64(20u64 as u64));
	v20 = lda_u32(v19, v1);
	v23 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v20, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-7))));
	(v25, v26, v27) = (v1, v23, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v25);
			if v28 {
				v55 = cgt_r(sub_r(v26, v27), splat(1u32 as u32));
				v56 = and_r(v25, v55);
				v57 = any(&v56);
				if v57 {
					v61 = R(core::array::from_fn(|r| vshlq_u32(add_r(v27, v26).0[r], vdupq_n_s32(-1))));
					v63 = lda_u32(add64(a1, splat64(24u64 as u64)), v56);
					v65 = lda_u32(add64(a1, splat64(28u64 as u64)), v56);
					v71 = lda_u32(add64(v18, cat_w(add_r(add_r(v63, mul_r(v61, v65)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v56);
					v73 = cle_r(v71, a2);
					v74 = and_r(v56, v73);
					v75 = bic_r(v56, v73);
					v76 = bsl_r(v74, v61, v27);
					v77 = bsl_r(v75, v61, v26);
					(v25, v26, v27) = (v56, v77, v76);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v30 = mul_r(v27, splat(128u32 as u32));
			v31 = lda_u32(v19, v1);
			v32 = add_r(v30, splat(128u32 as u32));
			v34 = clt_r(v31, v32);
			v35 = bic_r(v1, v34);
			v36 = bsl_r(v35, v32, v31);
			v38 = lda_u32(add64(a1, splat64(24u64 as u64)), v1);
			v40 = lda_u32(add64(a1, splat64(28u64 as u64)), v1);
			v46 = lda_u32_o(add64(v18, cat_w(add_r(add_r(v38, mul_r(v27, v40)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v48 = cgt_r(v30, splat(0u32 as u32));
			v49 = and_r(v1, v48);
			v50 = bic_r(v1, v48);
			v51 = any(&v49);
			if v51 {
				v81 = ieeb2945b369646be(cx, fp.wrapping_add(15360), v49, a0, a1, sub_r(v30, splat(1u32 as u32)));
				v84 = v81;
				break 'b9;
			} else {
				v84 = splat64(v16 as u64);
				break 'b9;
			}
		}
		v85 = bsl_w(v50, splat64((0i64 as i64) as u64), v84);
		(v87, v88, v89, v90, v91, v92) = (v1, v30, v85, v46, splat(v7 as u32), v11);
		'l10: loop {
			'b15: {
				v93 = any(&v87);
				if v93 {
					v101 = clt_r(v88, v36);
					v102 = and_r(v87, v101);
					v103 = any(&v102);
					if v103 {
						v106 = ieeb2945b369646be(cx, fp.wrapping_add(15360), v102, a0, a1, v88);
						v107 = ceq_r(v88, splat(0u32 as u32));
						v110 = orr_r(v107, ne64(v106, v89));
						v111 = and_r(v102, v110);
						v113 = ceq_r(v90, a2);
						v114 = and_r(v111, v113);
						v115 = bsl_r(v114, v88, v91);
						v116 = orr_r(v92, v114);
						v117 = bic_r(v111, v116);
						v119 = bsl_r(v117, add_r(v90, splat(1u32 as u32)), v90);
						v120 = bic_r(v102, v116);
						v121 = bsl_w(v120, v106, v89);
						v122 = any(&v120);
						if v122 {
							v125 = add_r(v88, splat(1u32 as u32));
							(v87, v88, v89, v90, v91, v92) = (v120, v125, v121, v119, v115, v116);
							continue 'l10;
						} else {
							(v95, v96) = (v116, v115);
							break 'b15;
						}
					} else {
						(v95, v96) = (v92, v91);
						break 'b15;
					}
				} else {
					(v95, v96) = (v92, v91);
					break 'b15;
				}
			}
			v97 = bic_r(v1, v95);
			return bsl_r(v97, v36, v96);
		}
	}
}

/// `consolidate_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida13d8d08b377c2e(cx: Cx) {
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
	id5e1001aede999d3(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `delta_batch_out_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida4312c868cdad23(cx: &Cx, fp: *mut u8, k: R<1>, a3: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as u64);
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let mut v7: R<1>;
	let mut v13: u32;
	let mut v21: bool;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: bool;
	let mut v64: R<1>;
	let mut v60: u32;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: u64;
	let mut v69: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v73: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v82: R<1>;
	let mut v86: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v89: u32;
	let mut v101: u32;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v94: R<1>;
	let mut v108: u32;
	let mut v137: u32;
	let mut v120: u64;
	let mut v125: u32;
	let mut v129: u32;
	v7 = k;
	v13 = 0u32;
	v21 = false;
	v22 = (((a0 as u64)) as *const u32).read_unaligned();
	v24 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v30 = cne_r(a3, splat(0u32 as u32));
	v31 = and_r(v7, v30);
	v32 = bic_r(v7, v31);
	v33 = any(&v32);
	if v33 {
		if v33 {
			if ((0u32 < v22)) {
				(v37, v38, v39, v40) = (0u32, splat(if v21 { u32::MAX } else { 0 }), splat(v13 as u32), splat(v13 as u32));
				'l7: loop {
					'b10: {
						v47 = a1.wrapping_add((((v37.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						v48 = v47.wrapping_add(360u64);
						v49 = (((v48 as u64)) as *const u32).read_unaligned();
						v50 = (v49 != 0u32);
						if v50 {
							v64 = splat(if v50 { u32::MAX } else { 0 });
							break 'b10;
						} else {
							v60 = (((v47.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v62 = bsl_r(v32, splat(if ((v60 != 0u32)) { u32::MAX } else { 0 }), splat(if v50 { u32::MAX } else { 0 }));
							v64 = v62;
							break 'b10;
						}
					}
					'b15: {
						v65 = bsl_r(v32, v64, v38);
						v66 = (words1(v65)[first(&v32) & 7] != 0);
						if v66 {
							v68 = a2.wrapping_add(0u64);
							v69 = (((v68 as u64)) as *const u32).read_unaligned();
							if ((v69 == 0u32)) {
								'b20: {
									v73 = a2.wrapping_add(4u64);
									v74 = v24.wrapping_shl(2u32 as u32);
									v75 = (((v48 as u64)) as *const u32).read_unaligned();
									if ((v75 != 0u32)) {
										v82 = bsl_r(v32, splat(1u32 as u32), v39);
										v86 = v82;
										break 'b20;
									} else {
										v84 = bsl_r(v32, splat(0u32 as u32), v39);
										v86 = v84;
										break 'b20;
									}
								}
								'b29: {
									v87 = orr_r(splat(v74 as u32), v86);
									v89 = (((v47.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
									if ((v89 != 0u32)) {
										v92 = bsl_r(v32, splat(2u32 as u32), v40);
										v96 = v92;
										break 'b29;
									} else {
										v94 = bsl_r(v32, splat(0u32 as u32), v40);
										v96 = v94;
										break 'b29;
									}
								}
								(((v73 as u64)) as *mut u32).write_unaligned((words1(orr_r(v87, v96))[last(&v32)] as u32));
								(((v68 as u64)) as *mut u32).write_unaligned(1u32);
								(v79, v80) = (v86, v96);
								break 'b15;
							} else {
								(v79, v80) = (v39, v40);
								break 'b15;
							}
						} else {
							(v79, v80) = (v39, v40);
							break 'b15;
						}
					}
					'b23: {
						if v33 {
							if ((0u32 < v26)) {
								v101 = 0u32;
								'l26: loop {
									'b34: {
										v108 = (((a2.wrapping_add((((v28.wrapping_add(v37.wrapping_mul(v26)).wrapping_add(v101) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v108 != 4294967295u32)) {
											v120 = a2.wrapping_add((((72u32.wrapping_add(v108) as u64)).wrapping_mul(4u64)));
											v125 = (((v47.wrapping_add((((60u32.wrapping_add(v101) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v120 as u64)) as *mut u32).write_unaligned(v125);
											break 'b34;
										} else {
											break 'b34;
										}
									}
									if v33 {
										v129 = v101.wrapping_add(1u32);
										if v33 {
											if ((v129 < v26)) {
												v101 = v129;
												continue 'l26;
											} else {
												break 'b23;
											}
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
					if v33 {
						v137 = v37.wrapping_add(1u32);
						if v33 {
							if ((v137 < v22)) {
								(v37, v38, v39, v40) = (v137, v65, v79, v80);
								continue 'l7;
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

/// `rl_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida6a0fffd3a02c69(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v41: R<2>;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: u64;
	let mut v100: u64;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v101: u64;
	let mut v67: R<2>;
	let mut v102: u64;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = id7ac07b92e2cca31(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i195719816d06ee6a(cx, fp.wrapping_add(18944), v23, a0, a3, a4);
			v27 = fla((fp as u64).wrapping_add(15616), 80);
			i3291427a7694ae4b(cx, fp.wrapping_add(18944), v23, a0, v26);
			v29 = fla((fp as u64).wrapping_add(27648), 80);
			cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v23, 80);
			v31 = i151aedc7069fe6e7(cx, fp.wrapping_add(18944), v23, v27, a4, v20);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b10: {
				if v37 {
					(v43, v44) = (0u32, splat64(v10 as u64));
					'l9: loop {
						v45 = fla((fp as u64).wrapping_add(7168), 4);
						v47 = ((v43 as u64)).wrapping_mul(8u64);
						v100 = v47.wrapping_shl(5u64 as u32);
						v48 = add64(v45, splat64(v100 as u64));
						v49 = 11u32.wrapping_add(v43);
						v50 = i195719816d06ee6a(cx, fp.wrapping_add(18944), v36, a0, a3, a4);
						v51 = fla((fp as u64).wrapping_add(15616), 80);
						i3291427a7694ae4b(cx, fp.wrapping_add(18944), v36, a0, v50);
						v53 = fla((fp as u64).wrapping_add(27648), 80);
						cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v36, 80);
						v55 = i151aedc7069fe6e7(cx, fp.wrapping_add(18944), v36, v51, a4, splat(v49 as u32));
						v56 = bsl_w(v36, v55, v44);
						{ let v: R<2> = v56; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v100 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v36, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v100 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v100 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v36, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v100 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						if v37 {
							v79 = v43.wrapping_add(1u32);
							if v37 {
								if ((v79 < 4u32)) {
									(v43, v44) = (v79, v56);
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v62 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v65 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v36, v62), 1);
			v66 = fla((fp as u64).wrapping_add(7168), 4);
			v101 = (fp as u64).wrapping_add(7168);
			v67 = fla((fp as u64).wrapping_add(8192), 4);
			v102 = (fp as u64).wrapping_add(8192);
			v68 = ie0fa9ff0145cc21b(cx, fp.wrapping_add(9216), v36, a0, v65, v101, v102);
			v70 = ceq_r(v68, R([vdupq_n_u32(0); 1]));
			v71 = and_r(v36, v70);
			v72 = bsl_w(v71, splat64((0i64 as i64) as u64), v35);
			v73 = orr_r(v34, v71);
			v74 = bic_r(v36, v73);
			v75 = any(&v74);
			if v75 {
				v87 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(8 * r))));
				v88 = i02b4556c8eeca10f(cx, fp.wrapping_add(9216), v74, a0, v87);
				v89 = fla((fp as u64).wrapping_add(8320), 4);
				v90 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(8 * r))));
				v94 = lda_u32_o(add64(v88, cat_w(add_r(v90, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v74);
				v96 = bsl_w(v74, cat_w(v94, R([vdupq_n_u32(0); 1])), v72);
				v41 = v96;
				break 'b8;
			} else {
				v41 = v72;
				break 'b8;
			}
		} else {
			v41 = v35;
			break 'b8;
		}
	}
	return v41;
}

/// `wv_head_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida71b91380ef5534(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	v0 = k;
	v15 = add_r(a8, splat(8u32 as u32));
	v18 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v15), 1);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				v32 = add64(a9, splat64((((v21 as u64)).wrapping_mul(8u64)) as u64));
				v33 = id5538ef4ff36145c(cx, fp.wrapping_add(10240), v26, a0, a1, a2, a3, a4, a5, a6, a7, a8, v21);
				sta_u64(v32, v26, v33);
				if v27 {
					v37 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v37);
					continue 'l1;
				} else {
					return v18;
				}
			} else {
				return v18;
			}
		} else {
			return v18;
		}
	}
}

/// `k0_reindex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida98aa2b0809f80d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) {
	let mut v6: R<1>;
	let mut v12: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: u32;
	let mut v47: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v53: R<1>;
	let mut v57: u64;
	let mut v67: u32;
	let mut v68: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v96: u32;
	let mut v104: u32;
	let mut v105: R<1>;
	let mut v109: u32;
	let mut v120: u32;
	let mut v130: u32;
	let mut v134: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v143: R<1>;
	let mut v144: u32;
	v6 = k;
	v12 = 0u32;
	v24 = a0.wrapping_add(352u64);
	v25 = (((v24 as u64)) as *const u64).read_unaligned();
	v27 = 384u32.wrapping_add(((v25 as u32)));
	(v29, v30) = (v6, a2);
	'l1: loop {
		'b6: {
			v31 = any(&v29);
			if v31 {
				v40 = clt_r(v30, splat(a1 as u32));
				v41 = and_r(v29, v40);
				v42 = any(&v41);
				if v42 {
					v45 = v27.wrapping_add(32u32);
					v47 = add_r(splat(v45 as u32), mul_r(splat(4u32 as u32), v30));
					{ let i = words1(v47); stj_u32(v41, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v42 {
						v53 = add_r(v30, splat(a3 as u32));
						(v29, v30) = (v41, v53);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b13: {
			v35 = ceq_r(a2, splat(0u32 as u32));
			v36 = and_r(v6, v35);
			v37 = any(&v36);
			if v37 {
				'b15: {
					v57 = a0.wrapping_add(((v27 as u64)));
					(((v57 as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v27.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
					if v37 {
						v67 = 0u32;
						'l14: loop {
							v68 = v57.wrapping_add(8u64);
							(((v68.wrapping_add(((2u32.wrapping_mul(v67) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
							if v37 {
								v96 = v67.wrapping_add(1u32);
								if v37 {
									if ((v96 < 4u32)) {
										v67 = v96;
										continue 'l14;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				}
				(((a0.wrapping_add(((v27.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a1);
				(((a0.wrapping_add(((v27.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v82 = v27.wrapping_add(32u32);
				(((v24 as u64)) as *mut u64).write_unaligned(((v82.wrapping_add(4u32.wrapping_mul(a1)).wrapping_sub(384u32) as u64)));
				v88 = a0.wrapping_add(360u64);
				(((v88 as u64)) as *mut u64).write_unaligned(((v27 as u64)));
				(((a0.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
				if v37 {
					if ((384u32 < v27)) {
						(v104, v105) = (384u32, splat(v12 as u32));
						'l26: loop {
							'b31: {
								v109 = (((a0.wrapping_add(((v104.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v109 <= 4u32)) {
									v120 = (((a0.wrapping_add(((v104 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v120 != 4294967295u32)) {
										i9034cff5125b3161(cx, fp.wrapping_add(2048), v36, a0, v104);
										break 'b31;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							if v37 {
								v130 = (((a0.wrapping_add(((v104.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v134 = (((a0.wrapping_add(((v104.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
								v135 = v104.wrapping_add(32u32);
								v137 = 4u32.wrapping_mul(v130).wrapping_add(7u32);
								v140 = v135.wrapping_add(((v137 & ((!7u32)))));
								v142 = v140.wrapping_add(8u32.wrapping_mul(v134));
								v143 = bsl_r(v36, splat(v142 as u32), v105);
								v144 = v142;
								if v37 {
									if ((v144 < v27)) {
										(v104, v105) = (v144, v143);
										continue 'l26;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		return ;
	}
}

/// `src_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idacec3054f19c64a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64, a3: R<2>) {
	let mut v2: R<1>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v17: i64;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v93: R<1>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	v2 = k;
	v129 = fla((fp as u64).wrapping_add(0), 4);
	v130 = (fp as u64).wrapping_add(0);
	v131 = a2.wrapping_sub(v130);
	v132 = add64(v129, splat64(v131 as u64));
	v12 = 0u32;
	v14 = R([vdupq_n_u32(0); 1]);
	v17 = 0i64;
	v18 = fla((fp as u64).wrapping_add(7424), 80);
	v20 = lda_u32(add64(a0, splat64(192u64 as u64)), v2);
	v21 = fla((fp as u64).wrapping_add(9984), 80);
	i7de1537e5475e705(cx, fp.wrapping_add(18432), v2, a0, v20);
	v23 = fla((fp as u64).wrapping_add(27136), 80);
	cpyb((fp as u64).wrapping_add(9984), (fp as u64).wrapping_add(27136), &v2, 80);
	cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(27136), &v2, 80);
	v27 = ld_u64(((fp as u64).wrapping_add(9984).wrapping_add(16u64)) as *const u8, iota(0), 80);
	v29 = ld_u32(((fp as u64).wrapping_add(9984).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v31 = ld_u32(((fp as u64).wrapping_add(9984).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v33 = ld_u32(((fp as u64).wrapping_add(9984).wrapping_add(52u64)) as *const u8, iota(0), 80);
	(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45) = (v2, v31, v29, a1, 0u32, v27, splat(v12 as u32), splat64(v17 as u64), splat(v12 as u32), v14, v33);
	'l1: loop {
		'b6: {
			v46 = sub_r(v36, v37);
			v47 = i99da1fb202198b6d(cx, fp.wrapping_add(18432), v35, v18);
			v48 = add_r(v46, v47);
			v49 = clt_r(v38, v48);
			v50 = v49;
			v51 = bic_r(v35, v50);
			v52 = v39.wrapping_add(1u32);
			v54 = lda_u32(add64(a0, splat64(196u64 as u64)), v51);
			v57 = orr_r(v49, ceq_r(splat(v52 as u32), v54));
			v58 = and_r(v35, v57);
			v59 = any(&v58);
			if v59 {
				'b7: {
					sta_u8(a3, v58, and_r(cge_r(v38, v46), splat(1)));
					v63 = cne_r(lda_u8(a3, v58), R([vdupq_n_u32(0); 1]));
					v64 = v63;
					v65 = and_r(v58, v64);
					v66 = bic_r(v58, v64);
					v67 = any(&v65);
					if v67 {
						v78 = lda_u32(add64(v40, splat64(8u64 as u64)), v65);
						v79 = bsl_r(v65, v78, v41);
						v82 = i15b1498c3964b0ec(cx, fp.wrapping_add(19968), v65, v40, 0u32, sub_r(add_r(v79, v38), v46), splat(1u32 as u32), 0u64);
						v84 = bsl_w(v65, v82, v42);
						v86 = bsl_r(v65, (lo::<1, 2>(v84)), v43);
						(v89, v90, v91) = (v86, v79, v84);
						break 'b7;
					} else {
						(v89, v90, v91) = (v43, v41, v42);
						break 'b7;
					}
				}
				v93 = bsl_r(v66, add_r(v37, v38), v89);
				{ let v = v93; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v58, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v131 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v95 = fla((fp as u64).wrapping_add(15872), 80);
				cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(7424), &v58, 80);
				v97 = orr_r(v44, v58);
				(v70, v71, v72, v73) = (v97, v90, v91, v93);
				break 'b6;
			} else {
				(v70, v71, v72, v73) = (v44, v41, v42, v43);
				break 'b6;
			}
		}
		'b10: {
			v74 = bic_r(v35, v70);
			v75 = any(&v74);
			if v75 {
				v100 = bsl_r(v74, sub_r(v38, v48), v38);
				v101 = fla((fp as u64).wrapping_add(13312), 80);
				i7de1537e5475e705(cx, fp.wrapping_add(18432), v74, a0, v45);
				cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(27136), &v74, 80);
				cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(27136), &v74, 80);
				v106 = ld_u64(((fp as u64).wrapping_add(13312).wrapping_add(16u64)) as *const u8, iota(0), 80);
				v108 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v110 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v112 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v113 = bsl_w(v74, v106, v40);
				v114 = bsl_r(v74, v108, v37);
				v115 = bsl_r(v74, v110, v36);
				v116 = bsl_r(v74, v112, v45);
				(v119, v120, v121, v122, v123) = (v115, v114, v100, v113, v116);
				break 'b10;
			} else {
				(v119, v120, v121, v122, v123) = (v36, v37, v38, v40, v45);
				break 'b10;
			}
		}
		if v75 {
			if v75 {
				(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45) = (v74, v119, v120, v121, v52, v122, v71, v72, v73, v70, v123);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `src_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb213e5f6f3f628b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v6: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: R<2>;
	let mut v30: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v49: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	'b3: {
		v1 = k;
		v6 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = ie250cbed1a946b99(cx, fp.wrapping_add(13312), v1, v9, a1, a2);
			v30 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = fla((fp as u64).wrapping_add(7680), 80);
				v17 = fla((fp as u64).wrapping_add(7168), 4);
				v49 = (fp as u64).wrapping_add(7168);
				v18 = fla((fp as u64).wrapping_add(7424), 1);
				v19 = fla((fp as u64).wrapping_add(10240), 4);
				i512e5a427c552e4d(cx, fp.wrapping_add(13312), v1, a0, a1, v49, v18);
				v21 = fla((fp as u64).wrapping_add(29184), 80);
				cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(29184), &v1, 80);
				v24 = cne_r(ld_u8(((fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
				v25 = v24;
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v32 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(8 * r))));
					v33 = i44a083cce78e90e0(cx, fp.wrapping_add(23040), v26, a0, v11, v32);
					v34 = fla((fp as u64).wrapping_add(19712), 80);
					i3291427a7694ae4b(cx, fp.wrapping_add(23040), v26, a0, v33);
					v36 = fla((fp as u64).wrapping_add(31744), 80);
					cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(31744), &v26, 80);
					v38 = i151aedc7069fe6e7(cx, fp.wrapping_add(23040), v26, v34, v32, splat(a2 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat64(v6 as u64);
					break 'b6;
				}
			}
			v42 = any(&v27);
			if v42 {
				v44 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(8 * r))));
				v45 = i151aedc7069fe6e7(cx, fp.wrapping_add(13312), v27, v16, v44, splat(a2 as u32));
				v46 = bsl_w(v27, v45, v41);
				v30 = v46;
				break 'b3;
			} else {
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `wave_head_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb289debd7cf2ac2(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = id8df326d953993b2(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = ie364125629222b6b(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v86, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb4d4b07e5f7fca2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v26: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	'b3: {
		v0 = k;
		v12 = 0i64;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(7936), 352);
			v19 = fla((fp as u64).wrapping_add(19200), 4);
			ieddc4ebf25ba437c(cx, fp.wrapping_add(31232), v0, a0, v14, 0u32, a1, 1u32, a2);
			v21 = fla((fp as u64).wrapping_add(60928), 352);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(60928), &v0, 352);
			v24 = i1c7f7e89fe296d29(cx, fp.wrapping_add(31232), v0, v18);
			(v28, v29, v30, v31, v32) = (v0, v24, splat64(v12 as u64), splat64(v12 as u64), splat(0u32 as u32));
			'l4: loop {
				v33 = any(&v28);
				if v33 {
					v36 = cne_r(v29, splat(4294967295u32 as u32));
					v37 = and_r(v28, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = ic6c878647d143c65(cx, fp.wrapping_add(40960), v37, splat64(a0 as u64), splat(v14 as u32), v29);
							v42 = fla((fp as u64).wrapping_add(37632), 80);
							i7de1537e5475e705(cx, fp.wrapping_add(40960), v37, splat64(a0 as u64), v41);
							v44 = fla((fp as u64).wrapping_add(49664), 80);
							cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v37, 80);
							v46 = i151aedc7069fe6e7(cx, fp.wrapping_add(40960), v37, v42, v29, splat(2u32 as u32));
							v47 = bsl_w(v37, v46, v30);
							v48 = eq64(v47, a3);
							v49 = v48;
							v50 = and_r(v37, v49);
							v51 = any(&v50);
							if v51 {
								v54 = ic6c878647d143c65(cx, fp.wrapping_add(40960), v50, splat64(a0 as u64), splat(v14 as u32), v29);
								i7de1537e5475e705(cx, fp.wrapping_add(40960), v50, splat64(a0 as u64), v54);
								cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v50, 80);
								v57 = i151aedc7069fe6e7(cx, fp.wrapping_add(40960), v50, v42, v29, splat(3u32 as u32));
								v58 = bsl_w(v50, v57, v31);
								v60 = bsl_r(v50, eq64(v58, a4), v48);
								(v63, v64) = (v60, v58);
								break 'b11;
							} else {
								(v63, v64) = (v48, v31);
								break 'b11;
							}
						}
						v65 = v63;
						v66 = and_r(v37, v65);
						v68 = bsl_r(v66, add_r(v32, splat(1u32 as u32)), v32);
						if v38 {
							v70 = i1c7f7e89fe296d29(cx, fp.wrapping_add(31232), v37, v18);
							(v28, v29, v30, v31, v32) = (v37, v70, v47, v64, v68);
							continue 'l4;
						} else {
							v26 = v68;
							break 'b3;
						}
					} else {
						v26 = v32;
						break 'b3;
					}
				} else {
					v26 = v32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `perm_span`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbd8157526175a54(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = a0.wrapping_add(72u64);
		v9 = ifbf69463369444fb(cx, fp.wrapping_add(2048), v2, v7, a1);
		v10 = fla((fp as u64).wrapping_add(1280), 8);
		zrob((fp as u64).wrapping_add(1280), &v2, 8);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 8)) as *mut u8);
		v13 = fla((fp as u64).wrapping_add(1284), 8);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(1284)).wrapping_add(j as u64 * 8)) as *mut u8);
		v16 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = clt_r(v9, splat(v16 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = if4b2039b3708dfb4(cx, fp.wrapping_add(2048), v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = if4b2039b3708dfb4(cx, fp.wrapping_add(2048), v29, v8, v9);
			stj_u32(v29, (lo::<1, 2>(v32)), |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 8)) as *mut u8);
			v36 = if4b2039b3708dfb4(cx, fp.wrapping_add(2048), v29, v8, add_r(v9, splat(1u32 as u32)));
			stj_u32(v29, (lo::<1, 2>(v36)), |j| (((fp as u64).wrapping_add(1284)).wrapping_add(j as u64 * 8)) as *mut u8);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((fp as u64).wrapping_add(1536), 8);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `house_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc1eaafb8a2ed77e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v8: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v8);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v8, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v8, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v8, v100);
			v102 = bic_r(v8, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v106 = (((v70.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
					if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v113 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v114 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v102, v53, v113);
						v116 = (((v114.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v117 = 320u32.wrapping_add(v116);
						v119 = (((v114.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v121 = v117.wrapping_sub(v119).checked_div(4u32).unwrap_or(0);
						v124 = v121;
						break 'b12;
					} else {
						v124 = 0u32;
						break 'b12;
					}
				}
				v126 = clt_r(v93, splat(v124 as u32));
				v127 = and_r(v102, v126);
				v128 = any(&v127);
				if v128 {
					v130 = v67.wrapping_add(8u64);
					v131 = (((v130 as u64)) as *const u32).read_unaligned();
					v132 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v127, v53, v131);
					v133 = (((v130 as u64)) as *const u32).read_unaligned();
					v134 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v127, v53, v133);
					v136 = (((v134.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v138 = add_r(splat(v136 as u32), mul_r(splat(4u32 as u32), v93));
					stg_u32_o((0u64.wrapping_add((v132 as u64))) as *mut u8, v138, 1, v127, splat(0u32 as u32));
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

/// `delta_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc45676517c3fee4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v11: u32;
	let mut v15: bool;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v36: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = false;
		v16 = (l64(a0)[first(&v6) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v6, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v6, a1, splat(if v15 { u32::MAX } else { 0 }), splat(0u32 as u32), splat(v11 as u32), v9, splat(v11 as u32), splat(v11 as u32), splat(v11 as u32));
			'l3: loop {
				'b9: {
					v36 = any(&v27);
					if v36 {
						v42 = cne_r(v28, splat(4294967295u32 as u32));
						v43 = and_r(v27, v42);
						v44 = any(&v43);
						if v44 {
							'b12: {
								v47 = id264ca9a0abe8e71(cx, fp.wrapping_add(7168), v43, a0, v28);
								v49 = lda_u32(add64(v47, splat64(328u64 as u64)), v43);
								v51 = bsl_r(v43, ceq_r(v49, splat(810440018u32 as u32)), v29);
								v53 = ceq_r(v51, R([vdupq_n_u32(0); 1]));
								v54 = and_r(v43, v53);
								v55 = any(&v54);
								if v55 {
									v58 = i1808fb361227f8ab(cx, fp.wrapping_add(7168), v54, v47);
									v60 = bsl_r(v54, add_r(v30, v58), v31);
									v61 = orr_r(v32, v54);
									(v64, v65) = (v61, v60);
									break 'b12;
								} else {
									(v64, v65) = (v32, v31);
									break 'b12;
								}
							}
							v66 = bic_r(v43, v64);
							v67 = any(&v66);
							if v67 {
								v70 = lda_u32(add64(v47, splat64(336u64 as u64)), v66);
								v72 = lda_u32(add64(v47, splat64(332u64 as u64)), v66);
								v74 = clt_r(v70, v72);
								v75 = and_r(v66, v74);
								v76 = bic_r(v66, v74);
								v78 = bsl_r(v76, v72, bsl_r(v75, v70, v33));
								v79 = bsl_r(v66, v78, v34);
								v81 = bsl_r(v66, add_r(v30, v79), v30);
								v83 = lda_u32(add64(v47, splat64(64u64 as u64)), v66);
								v84 = ceq_r(v83, splat(809911634u32 as u32));
								v85 = v84;
								v86 = and_r(v66, v85);
								v88 = lda_u32(add64(v47, splat64(68u64 as u64)), v86);
								v91 = and_r(v84, cgt_r(v88, splat(0u32 as u32)));
								v92 = and_r(v66, v91);
								v93 = bic_r(v66, v91);
								v95 = lda_u32(add64(v47, splat64(72u64 as u64)), v92);
								v97 = bsl_r(v93, splat(4294967295u32 as u32), bsl_r(v92, v95, v35));
								v98 = bsl_r(v66, v97, v28);
								(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v66, v98, v51, v81, v65, v64, v78, v79, v97);
								continue 'l3;
							} else {
								(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v66, v28, v51, v30, v65, v64, v33, v34, v35);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v38 = bic_r(v6, v32);
				v39 = bsl_r(v38, v30, v31);
				v25 = v39;
				break 'b4;
			}
		} else {
			v23 = i9a0d394408654ea8(cx, fp.wrapping_add(0), v6, v16, a1);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `layer_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc8efba68534e329(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v47: R<2>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	v1 = k;
	v8 = 0i64;
	v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v13 = (((v11.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v14 = i25373c793e61d841(cx, fp.wrapping_add(4608), v1, v11);
	(v16, v17, v18, v19) = (v1, splat(v13 as u32), splat(v14 as u32), splat64(v8 as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v18);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = R(core::array::from_fn(|r| vshlq_u32(add_r(v17, v18).0[r], vdupq_n_s32(-1))));
					v35 = i29451ee5e667eec9(cx, fp.wrapping_add(6144), v29, v11, 0u32, v34, splat(0u32 as u32), 0u64);
					v37 = bsl_w(v29, v35, v19);
					v39 = lt64s(v37, a1);
					v40 = and_r(v29, v39);
					v41 = bic_r(v29, v39);
					v43 = bsl_r(v40, add_r(v34, splat(1u32 as u32)), v17);
					v44 = bsl_r(v41, v34, v18);
					(v16, v17, v18, v19) = (v29, v43, v44, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v22 = clt_r(v17, splat(v14 as u32));
			v23 = v22;
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v47 = i29451ee5e667eec9(cx, fp.wrapping_add(6144), v24, v11, 0u32, v17, splat(0u32 as u32), 0u64);
				v50 = bsl_r(v24, eq64(v47, a1), v22);
				v53 = v50;
				break 'b9;
			} else {
				v53 = v22;
				break 'b9;
			}
		}
		v54 = v53;
		v55 = bic_r(v1, v54);
		return bsl_r(v55, splat(4294967295u32 as u32), v17);
	}
}

/// `px_hash_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idca5b54ce8092d4d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v45: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: u32;
	let mut v38: R<1>;
	'b4: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v22 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
			(v28, v29) = (0u32, v22);
			'l3: loop {
				'b7: {
					v33 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v28 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v34 = and_r(v1, v33);
					v35 = any(&v34);
					if v35 {
						v40 = ic3769cb257134eb6(cx, fp.wrapping_add(2048), v34, a0, a1, splat(v28 as u32));
						v41 = v40;
						v45 = bsl_r(v34, mul_r(eor_r(v29, (lo::<1, 2>(v41))), splat(2246822519u32 as u32)), v29);
						v50 = bsl_r(v34, mul_r(eor_r(v45, (lo::<1, 2>(shr64(v41, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v29);
						v53 = v50;
						break 'b7;
					} else {
						v53 = v29;
						break 'b7;
					}
				}
				'b12: {
					v54 = any(&v1);
					if v54 {
						v56 = v28.wrapping_add(1u32);
						if v54 {
							if ((v56 < 16u32)) {
								(v28, v29) = (v56, v53);
								continue 'l3;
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
				v38 = eor_r(v53, R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v26 = v38;
				break 'b4;
			}
		} else {
			v24 = if0b9277ea1e027fd(cx, fp.wrapping_add(0), v1, v14, a1, a2, a3);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

/// `reach`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcafb06b740162c5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v26: bool;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	let mut v32: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 <= ((v15 as u64)))) {
			v26 = true;
			break 'b3;
		} else {
			'b6: {
				v23 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
				if ((a2 > 4294967295u64)) {
					v31 = 4294967295u32;
					break 'b6;
				} else {
					v29 = (a2 as u32);
					v31 = v29;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let xs = words1(splat(v31 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v23 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v26 = false;
			break 'b3;
		}
	}
	return v26;
}

/// `ord_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd30bd1f1ef50fdf(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = a4;
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = a4;
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = i770f839351ca8259(cx, fp.wrapping_add(6144), v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 1])));
	v35 = add_r(splat(v19 as u32), mul_r(splat(4u32 as u32), a7));
	v38 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v31, 1, v0, v38);
	return ;
}

/// `clif_f16_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd801be0325a9dbd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	v3 = k;
	v8 = ibdf074a0877258cb(cx, fp.wrapping_add(2048), v3, a0, a1, a2, a3);
	(v10, v11) = (v3, v8);
	'l1: loop {
		'b6: {
			v12 = any(&v10);
			if v12 {
				v19 = ne64(and_r(v11, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v25 = ibdf074a0877258cb(cx, fp.wrapping_add(2048), v20, a0, a1, a2, (lo::<1, 2>(v11)));
					v26 = bsl_w(v20, v25, v11);
					(v10, v11) = (v20, v26);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		return (lo::<1, 2>(v11));
	}
}

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddc02c9fb7d80b1d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v17 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `consolidate_passes`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddc212f07f428198(cx: Cx) {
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
	id722005e7b059238(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_rows_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddc72852021a8601(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: R<1>;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i39b58ca7d44c30ed(cx, fp.wrapping_add(3072), v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `consolidate_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddd0d5ee21683788(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v37: u32;
	let mut v53: i32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v91: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v111: R<1>;
	let mut v108: u32;
	let mut v109: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: u32;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v128: u64;
	let mut v130: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: u32;
	let mut v156: R<1>;
	let mut v157: u32;
	let mut v125: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: u32;
	let mut v182: u32;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: u32;
	let mut v190: u32;
	let mut v191: bool;
	let mut v194: u32;
	let mut v202: u32;
	v5 = k;
	v37 = 0u32;
	v53 = 0i32;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (fp as u64).wrapping_add(8704);
	v60 = (fp as u64).wrapping_add(14336);
	i2a65e354c8445799(cx, fp.wrapping_add(40448), v5);
	v62 = (fp as u64).wrapping_add(57344);
	core::ptr::copy((v62 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = i1589d6829c219f01(cx, fp.wrapping_add(40448), v5, a29);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v69 = i31c96e1c255d59d3(cx, fp.wrapping_add(40448), v5, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v57) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v85 = a29.wrapping_sub(v69);
			v87 = ceq_r(a30, splat(0u32 as u32));
			v88 = and_r(v5, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v91 = a27.wrapping_add(0u64);
					v96 = (((v83.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v97 = (v85 >= v96);
					if v97 {
						v111 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v108 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v109 = (v108 != 0u32);
							if v109 {
								v124 = splat(if v109 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v120 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v122 = bsl_r(v88, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
								v124 = v122;
								break 'b13;
							}
						}
						v125 = bsl_r(v88, v124, splat(if v97 { u32::MAX } else { 0 }));
						v111 = v125;
						break 'b8;
					}
				}
				v112 = v111;
				v113 = bic_r(v88, v112);
				v115 = (words1(bsl_r(v113, splat(0u32 as u32), splat(1u32 as u32)))[first(&v88) & 7] as u32);
				(((v91 as u64)) as *mut u32).write_unaligned(v115);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v102 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v103 = (v102 != 0u32);
		if v103 {
			return ;
		} else {
			v128 = (fp as u64).wrapping_add(27648);
			i4eb7eb87f00c4840(cx, fp.wrapping_add(40448), v5, v59, v73, v76, true);
			v130 = (fp as u64).wrapping_add(59904);
			core::ptr::copy((v130 as u64) as *const u8, (v128 as u64) as *mut u8, 208);
			v133 = (((v128.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v134 = v73.wrapping_add(4u64);
			v135 = (((v134 as u64)) as *const u32).read_unaligned();
			v136 = i66e97e4abdc83e73(cx, fp.wrapping_add(40448), v5, v59, v135);
			v137 = (fp as u64).wrapping_add(36352);
			i2aad52c6f8475174(cx, fp.wrapping_add(40448), v5, v136, v133);
			v139 = (fp as u64).wrapping_add(43520);
			core::ptr::copy((v139 as u64) as *const u8, (v137 as u64) as *mut u8, 64);
			v142 = (((v137.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v144 = (((v137.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v146 = (((v137.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v148 = (((v137.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v149 = (((v134 as u64)) as *const u32).read_unaligned();
			v150 = i66e97e4abdc83e73(cx, fp.wrapping_add(40448), v5, v59, v149);
			(v152, v153, v154, v155, v156, v157) = (0u32, splat(v53 as u32), splat(v37 as u32), 0u32, splat(v37 as u32), 0u32);
			'l14: loop {
				'b19: {
					v160 = add_r(splat(v85.wrapping_mul(64u32).wrapping_add(v152) as u32), a30);
					v162 = clt_r(add_r(splat(v152 as u32), a30), splat(64u32 as u32));
					v165 = and_r(v162, clt_r(v160, splat(v133 as u32)));
					v166 = and_r(v5, v165);
					v167 = bic_r(v5, v165);
					v169 = add_r(splat(v144 as u32), mul_r(splat(4u32 as u32), v160));
					v172 = ld_u32(base_on(&v166, 0u64.wrapping_add((v142 as u64))), ix_on(v166, v169), 1);
					v174 = bsl_r(v167, splat((0i64 as i32) as u32), bsl_r(v166, v172, v153));
					v176 = cne_r(v174, splat((0i64 as i32) as u32));
					v177 = and_r(v5, v176);
					v178 = bic_r(v5, v176);
					v180 = bsl_r(v178, splat(0u32 as u32), bsl_r(v177, splat(1u32 as u32), v154));
					v181 = i2c2c1f422cc5b921(cx, fp.wrapping_add(40448), v5, v180, a30, a31, a27);
					v182 = v155.wrapping_add(v181);
					v184 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v174.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v185 = and_r(v5, v184);
					v186 = bic_r(v5, v184);
					v188 = bsl_r(v186, splat(0u32 as u32), bsl_r(v185, splat(1u32 as u32), v156));
					v189 = i2c2c1f422cc5b921(cx, fp.wrapping_add(40448), v5, v188, a30, a31, a27);
					v190 = v157.wrapping_add(v189);
					v191 = any(&v5);
					if v191 {
						v194 = v152.wrapping_add(a31);
						if v191 {
							if ((v194 < 64u32)) {
								(v152, v153, v154, v155, v156, v157) = (v194, v174, v180, v182, v188, v190);
								continue 'l14;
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
				if v89 {
					v202 = 4u32.wrapping_mul(v85);
					(((v142.wrapping_add(((v146.wrapping_add(v202) as u64))) as u64)) as *mut u32).write_unaligned(v182);
					(((v142.wrapping_add(((v148.wrapping_add(v202) as u64))) as u64)) as *mut u32).write_unaligned(v190);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

