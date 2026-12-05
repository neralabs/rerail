//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `delta_work`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34885a9e8ddb7d15(cx: Cx, k: R<1>, a0: u64) -> u64 {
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

/// `wave_retract_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34917731a81d1bdd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v31 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v54 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v77 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v100 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v192 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `delta_key_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34d2ebdd258d1aab(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v9: R<1>;
	let mut v13: bool;
	let mut v14: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v54: bool;
	let mut v36: u32;
	let mut v37: bool;
	let mut v38: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v59: u8;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v64: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: u32;
	let mut v75: bool;
	let mut v79: bool;
	let mut v82: bool;
	'b3: {
		v9 = k;
		v13 = false;
		v14 = R([vdupq_n_u32(0); 1]);
		v18 = a0.wrapping_add(344u64);
		v20 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v20)) {
			v29 = false;
			break 'b3;
		} else {
			v25 = (((v18.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
			if ((((v25 as u32)) == a1)) {
				v29 = true;
				break 'b3;
			} else {
				'b8: {
					v33 = (((v18.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v34 = (0u32 < v33);
					if v34 {
						v54 = true;
						break 'b8;
					} else {
						v54 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v54 {
						(v36, v37, v38) = (0u32, v13, v14);
						'l11: loop {
							'b17: {
								v39 = v18.wrapping_add(64u64);
								v42 = v39.wrapping_add(((v36.wrapping_mul(16u32) as u64)));
								v44 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v44 > 0u32)) {
									v59 = (((v42.wrapping_add(8u64) as u64)) as *const u8).read_unaligned();
									if ((((v59 as u32)) == a1)) {
										v64 = orr_r(v38, v9);
										(v67, v68) = (v64, true);
										break 'b17;
									} else {
										(v67, v68) = (v38, v37);
										break 'b17;
									}
								} else {
									(v67, v68) = (v38, v37);
									break 'b17;
								}
							}
							v69 = bic_r(v9, v67);
							v70 = any(&v69);
							if v70 {
								v72 = v36.wrapping_add(1u32);
								if v70 {
									'b24: {
										v75 = (v72 < v33);
										if v75 {
											v79 = if any(&v69) { ((v72 < 4u32)) } else { v75 };
											v82 = v79;
											break 'b24;
										} else {
											v82 = v75;
											break 'b24;
										}
									}
									if v82 {
										(v36, v37, v38) = (v72, v68, v67);
										continue 'l11;
									} else {
										(v47, v48) = (v67, v68);
										break 'b12;
									}
								} else {
									(v47, v48) = (v67, v68);
									break 'b12;
								}
							} else {
								(v47, v48) = (v67, v68);
								break 'b12;
							}
						}
					} else {
						(v47, v48) = (v14, v13);
						break 'b12;
					}
				}
				v49 = bic_r(v9, v47);
				v50 = if any(&v49) { false } else { v48 };
				v29 = v50;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `phase_encwords`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3500eaa3dfdf9c0b(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<1>) {
	let mut v2: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v116: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<2>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	v2 = k;
	v21 = add64(a0, splat64(240u64 as u64));
	v22 = lda_u64(v21, v2);
	v23 = add64(a0, splat64(300u64 as u64));
	v24 = lda_u32(v23, v2);
	v27 = lda_u32(add64(v22, cat_w(v24, R([vdupq_n_u32(0); 1]))), v2);
	(v29, v30, v31) = (v2, v27, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v92 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v93 = and_r(v29, v92);
				v94 = any(&v93);
				if v94 {
					v98 = R(core::array::from_fn(|r| vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1))));
					v99 = lda_u64(v21, v93);
					v100 = lda_u32(v23, v93);
					v101 = add_r(v100, splat(64u32 as u32));
					v107 = lda_u32(add64(v99, cat_w(add_r(add_r(v101, mul_r(v98, splat(32u32 as u32))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v93);
					v109 = cle_r(v107, a2);
					v110 = and_r(v93, v109);
					v111 = bic_r(v93, v109);
					v112 = bsl_r(v110, v98, v31);
					v113 = bsl_r(v111, v98, v30);
					(v29, v30, v31) = (v93, v113, v112);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = lda_u32(v23, v2);
			v35 = add_r(v34, splat(64u32 as u32));
			v37 = add_r(v35, mul_r(v31, splat(32u32 as u32)));
			v38 = lda_u64(v21, v2);
			v41 = lda_u32(add64(v38, cat_w(v37, R([vdupq_n_u32(0); 1]))), v2);
			v42 = lda_u64(v21, v2);
			v46 = lda_u32(add64(v42, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v47 = lda_u64(v21, v2);
			v51 = lda_u32(add64(v47, cat_w(add_r(v37, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v52 = lda_u64(v21, v2);
			v56 = lda_u32(add64(v52, cat_w(add_r(v37, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v57 = lda_u64(v21, v2);
			v61 = lda_u32(add64(v57, cat_w(add_r(v37, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v62 = lda_u64(v21, v2);
			v66 = lda_u32(add64(v62, cat_w(add_r(v37, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v67 = lda_u64(v21, v2);
			v71 = lda_u32(add64(v67, cat_w(add_r(v37, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v72 = sub_r(a2, v71);
			v73 = fla((cx.fp as u64).wrapping_add(14336), 32);
			v75 = ceq_r(v51, splat(1u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = bsl_r(v76, v56, splat(0u32 as u32));
			v79 = ceq_r(v51, splat(2u32 as u32));
			v80 = bic_r(v2, v79);
			v81 = bsl_r(v80, v61, splat(0u32 as u32));
			v82 = fla((cx.fp as u64).wrapping_add(15360), 32);
			i3218fb40e1b0df12(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v21, v77, v81, v66);
			v84 = fla((cx.fp as u64).wrapping_add(23552), 32);
			cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(23552), &v2, 32);
			cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(15360), &v2, 32);
			v87 = and_r(v2, v75);
			v88 = any(&v87);
			if v88 {
				v116 = fla((cx.fp as u64).wrapping_add(16384), 32);
				i85ab33a4522ca0b9(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v87, v21, v56, v61);
				cpyb((cx.fp as u64).wrapping_add(16384), (cx.fp as u64).wrapping_add(23552), &v87, 32);
				cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(16384), &v87, 32);
				break 'b9;
			} else {
				break 'b9;
			}
		}
		v123 = ceq_r(v46, splat(0u32 as u32));
		v124 = bic_r(v2, v123);
		v126 = add_r(v41, bsl_r(v124, splat(56u32 as u32), splat(48u32 as u32)));
		v129 = cat_w(and_r(v126, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
		v132 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v126), 1);
		v136 = lo::<1, 2>(add64(v129, mul64(sx64(v132), splat64((8i64 as i64) as u64))));
		v138 = add_r(v136, mul_r(splat(8u32 as u32), v72));
		v140 = add64(splat64(a1 as u64), cat_w(v138, R([vdupq_n_u32(0); 1])));
		v142 = i35e1c3567718e16a(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, a1, v41, v73, v46, bsl_r(v80, splat(0u32 as u32), v61), v72);
		{ let i = words1(v138); stj_u64(v2, v142, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	}
}

/// `consolidate_sketch_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3532308670c24377(cx: Cx) {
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
	i58e3f74ea4d49ed4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `seq_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3577972475d69dd6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v4: i64;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v4 = 0i64;
		v8 = i4747bc23d020309d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2);
		v9 = lda_u32(a1, v0);
		v11 = ceq_r(v9, splat(0u32 as u32));
		v12 = and_r(v0, v11);
		v13 = bic_r(v0, v11);
		v14 = any(&v12);
		if v14 {
			v16 = add64(a1, splat64(8u64 as u64));
			v17 = lda_u32(v16, v12);
			v18 = lda_u32(v16, v12);
			v20 = ic4215604efc63699(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v12, a0, a1, a2, cge_r(v18, splat(3u32 as u32)));
			v21 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v12, v17, v8, v20);
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat64(v4 as u64);
			break 'b3;
		}
	}
	return bsl_w(v13, v8, v24);
}

/// `semi_change_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i359c9010f72583f7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v112: u64;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<1>;
	let mut v151: u32;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u32;
	let mut v163: u32;
	let mut v165: u32;
	let mut v168: u32;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v180: u32;
	let mut v182: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = v70.wrapping_add(60u64);
				v113 = (((v112 as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v133 = clt_r(v81, splat(v131 as u32));
				v134 = and_r(v100, v133);
				v135 = any(&v134);
				if v135 {
					v137 = v67.wrapping_add(8u64);
					v138 = (((v137 as u64)) as *const u32).read_unaligned();
					v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
					v140 = (((v137 as u64)) as *const u32).read_unaligned();
					v141 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
					v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
					{ let i = words1(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v151 = (((v112 as u64)) as *const u32).read_unaligned();
				if ((((v151.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v157 = (((v67.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v158 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v157);
					v160 = (((v158.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v161 = 320u32.wrapping_add(v160);
					v163 = (((v158.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v165 = v161.wrapping_sub(v163).checked_div(4u32).unwrap_or(0);
					v168 = v165;
					break 'b19;
				} else {
					v168 = 0u32;
					break 'b19;
				}
			}
			v170 = clt_r(v81, splat(v168 as u32));
			v171 = and_r(v100, v170);
			v172 = any(&v171);
			if v172 {
				v174 = v67.wrapping_add(16u64);
				v175 = (((v174 as u64)) as *const u32).read_unaligned();
				v176 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v171, v53, v175);
				v177 = (((v174 as u64)) as *const u32).read_unaligned();
				v178 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v171, v53, v177);
				v180 = (((v178.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v182 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words1(v182); stj_u32(v171, splat(0u32 as u32), |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_relation`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35a23f7539b9afaa(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v6 = 0u32;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = i2ed4b24022854553(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			sta_u32(a3, v13, a1);
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v8, v6);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i45d2383cfb7d2daa(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v21, a0, v10);
			sta_u64(a2, v21, v24);
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `enc_word`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35e1c3567718e16a(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v16: u32;
	let mut v22: i64;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v113: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v198: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v115: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v220: R<1>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v232: bool;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v144: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v234: R<2>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v177: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v235: R<1>;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v302: R<2>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v189: R<1>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v316: R<2>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v264: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v280: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v328: bool;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: bool;
	let mut v292: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v754: R<2>;
	let mut v756: R<1>;
	let mut v758: R<2>;
	let mut v759: R<1>;
	let mut v761: R<1>;
	let mut v764: R<2>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: bool;
	let mut v771: R<1>;
	let mut v772: R<2>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v350: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v330: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v548: R<1>;
	let mut v549: R<2>;
	let mut v551: R<2>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v560: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v780: R<1>;
	let mut v781: R<2>;
	let mut v783: R<2>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v789: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v792: R<1>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v773: R<1>;
	let mut v774: R<2>;
	let mut v373: bool;
	let mut v584: bool;
	let mut v561: R<2>;
	let mut v567: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<2>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v803: bool;
	let mut v795: R<1>;
	let mut v796: bool;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v375: R<2>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: bool;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: bool;
	let mut v805: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v862: R<1>;
	let mut v863: R<2>;
	let mut v865: R<2>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v871: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v390: R<1>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v376: R<2>;
	let mut v377: R<1>;
	let mut v593: R<2>;
	let mut v595: R<1>;
	let mut v597: R<1>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v605: R<2>;
	let mut v607: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<2>;
	let mut v614: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v623: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v649: R<1>;
	let mut v652: R<1>;
	let mut v817: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v824: R<2>;
	let mut v826: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<2>;
	let mut v833: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v842: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v850: R<2>;
	let mut v851: R<1>;
	let mut v852: bool;
	let mut v806: R<1>;
	let mut v807: R<2>;
	let mut v808: R<1>;
	let mut v879: bool;
	let mut v407: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v417: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v636: R<1>;
	let mut v653: R<1>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v659: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v855: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: bool;
	let mut v881: R<2>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v672: bool;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v882: R<2>;
	let mut v883: R<1>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v461: R<1>;
	let mut v464: R<1>;
	let mut v535: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: bool;
	let mut v674: R<2>;
	let mut v898: bool;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v685: R<1>;
	let mut v687: R<1>;
	let mut v689: R<1>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v697: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v702: R<1>;
	let mut v704: R<1>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v711: R<2>;
	let mut v714: R<2>;
	let mut v715: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<2>;
	let mut v722: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v731: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v739: R<2>;
	let mut v740: R<1>;
	let mut v741: bool;
	let mut v675: R<2>;
	let mut v676: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v935: bool;
	let mut v488: bool;
	let mut v744: R<1>;
	let mut v939: R<1>;
	let mut v943: R<2>;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v900: R<1>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v905: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: R<2>;
	let mut v912: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v921: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v929: R<2>;
	let mut v930: bool;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v955: R<1>;
	let mut v497: R<2>;
	let mut v499: R<2>;
	let mut v502: R<2>;
	let mut v503: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<2>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v519: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v527: R<2>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v532: R<1>;
	'b5: {
		v7 = k;
		v16 = 0u32;
		v22 = 0i64;
		v25 = 0u64;
		v27 = R([vdupq_n_u32(0); 1]);
		v39 = add_r(a2, splat(0u32 as u32));
		v42 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v39), 1);
		v43 = add_r(a2, splat(4u32 as u32));
		v46 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v43), 1);
		v47 = add_r(a2, splat(8u32 as u32));
		v50 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v47), 1);
		v51 = add_r(a2, splat(12u32 as u32));
		v54 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v51), 1);
		v55 = add_r(a2, splat(16u32 as u32));
		v58 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v55), 1);
		v59 = add_r(a2, splat(24u32 as u32));
		v62 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v59), 1);
		v63 = add_r(a2, splat(32u32 as u32));
		v66 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v63), 1);
		v67 = add_r(a2, splat(40u32 as u32));
		v70 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v67), 1);
		v71 = ceq_r(v42, splat(1u32 as u32));
		v72 = ceq_r(v42, splat(3u32 as u32));
		v74 = orr_r(v71, v72);
		v75 = and_r(v7, v74);
		v76 = any(&v75);
		if v76 {
			v79 = ceq_r(v46, splat(0u32 as u32));
			v80 = and_r(v75, v79);
			v81 = bic_r(v75, v80);
			v82 = any(&v81);
			if v82 {
				v92 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
				v93 = cat_w(v46, R([vdupq_n_u32(0); 1]));
				v95 = lo::<1, 2>(bsl_w(v81, { let w0 = l64(v92); let w1 = l64(v93); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
				v96 = add64(v92, splat64(63u64 as u64));
				v98 = add64(bsl_w(v81, { let w0 = l64(v96); let w1 = l64(v93); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
				v101 = lt64(v98, cat_w(v50, R([vdupq_n_u32(0); 1])));
				v102 = bic_r(v81, v101);
				v104 = bsl_r(v102, v50, (lo::<1, 2>(v98)));
				(v107, v108, v109, v110, v111, v112) = (v81, v95, splat64(v22 as u64), splat64(v25 as u64), splat64(v25 as u64), splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v113 = any(&v107);
						if v113 {
							v120 = clt_r(v108, v104);
							v121 = and_r(v107, v120);
							v122 = any(&v121);
							if v122 {
								'b25: {
									v125 = i3577972475d69dd6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v121, a0, a3, v108);
									v126 = v125;
									v128 = sub64(v126, v62);
									v129 = v72;
									v130 = and_r(v121, v129);
									v131 = any(&v130);
									if v131 {
										v134 = cat_w(v108, R([vdupq_n_u32(0); 1]));
										v137 = mul64(v134, cat_w((lo::<1, 2>(v66)), R([vdupq_n_u32(0); 1])));
										v138 = cat_w(v108, R([vdupq_n_u32(0); 1]));
										v144 = shl64(mul64(v138, sar64(v66, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v148 = bsl_w(v130, add64(v144, shr64(v137, (16u64 as u32) % 64)), v109);
										v150 = sub64(v128, v148);
										v153 = bsl_w(v130, sub64(v150, v70), v128);
										(v156, v157) = (v153, v148);
										break 'b25;
									} else {
										(v156, v157) = (v128, v109);
										break 'b25;
									}
								}
								v159 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), v93);
								v161 = ge64(v159, add64(v92, splat64(64u64 as u64)));
								v165 = orr_r(v161, ge64(v92, add64(v159, v93)));
								v166 = and_r(v121, v165);
								v167 = bsl_w(v166, splat64(0u64 as u64), v110);
								v168 = bic_r(v121, v166);
								v170 = ge64(v159, v92);
								v171 = and_r(v168, v170);
								v172 = bic_r(v168, v170);
								v177 = bsl_w(v171, shlv64(v156, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v159, v92))), R([vdupq_n_u32(0); 1]))), splat(63))), v111);
								v182 = bsl_w(v172, shrv64(v156, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v92, v159))), R([vdupq_n_u32(0); 1]))), splat(63))), v177);
								v183 = bsl_w(v168, v182, v167);
								v185 = bsl_w(v121, orr_r(v112, v183), v112);
								v186 = bic_r(v121, v80);
								v187 = any(&v186);
								if v187 {
									v189 = add_r(v108, splat(1u32 as u32));
									(v107, v108, v109, v110, v111, v112) = (v186, v189, v157, v183, v182, v185);
									continue 'l6;
								} else {
									v115 = v185;
									break 'b16;
								}
							} else {
								v115 = v112;
								break 'b16;
							}
						} else {
							v115 = v112;
							break 'b16;
						}
					}
					v116 = bsl_w(v81, v115, splat64(0u64 as u64));
					v117 = orr_r(v80, v81);
					(v85, v86, v87) = (v117, v115, v116);
					break 'b5;
				}
			} else {
				(v85, v86, v87) = (v80, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v85, v86, v87) = (v27, splat64(0u64 as u64), splat64(v25 as u64));
			break 'b5;
		}
	}
	'b13: {
		v88 = bic_r(v7, v85);
		v89 = any(&v88);
		if v89 {
			'b18: {
				v193 = ceq_r(v42, splat(2u32 as u32));
				v194 = and_r(v88, v193);
				v195 = any(&v194);
				if v195 {
					v201 = ceq_r(a4, splat(0u32 as u32));
					v202 = bic_r(v194, v201);
					v203 = bsl_r(v202, v54, v46);
					v205 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v206 = cat_w(v203, R([vdupq_n_u32(0); 1]));
					v208 = lo::<1, 2>(bsl_w(v194, { let w0 = l64(v205); let w1 = l64(v206); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
					v209 = add64(v205, splat64(63u64 as u64));
					v211 = add64(bsl_w(v194, { let w0 = l64(v209); let w1 = l64(v206); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
					v214 = lt64(v211, cat_w(v58, R([vdupq_n_u32(0); 1])));
					v215 = bic_r(v194, v214);
					v217 = bsl_r(v215, v58, (lo::<1, 2>(v211)));
					(v226, v227, v228, v229, v230, v231) = (v194, v208, splat64(v25 as u64), splat64(v25 as u64), splat64(v25 as u64), v86);
					'l17: loop {
						'b28: {
							v232 = any(&v226);
							if v232 {
								v240 = clt_r(v227, v217);
								v241 = and_r(v226, v240);
								v242 = any(&v241);
								if v242 {
									'b38: {
										v245 = i309ae78e9cdf965e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v241, a0, a3, v227);
										v246 = and_r(v241, v201);
										v247 = bic_r(v241, v201);
										v248 = any(&v246);
										if v248 {
											v251 = i3577972475d69dd6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v246, a0, a3, v245);
											v252 = v251;
											v255 = bsl_w(v246, sub64(v252, v62), v228);
											v258 = v255;
											break 'b38;
										} else {
											v258 = v228;
											break 'b38;
										}
									}
									v260 = bsl_w(v247, cat_w(v245, R([vdupq_n_u32(0); 1])), v258);
									v262 = mul64(cat_w(v227, R([vdupq_n_u32(0); 1])), v206);
									v264 = ge64(v262, add64(v205, splat64(64u64 as u64)));
									v268 = orr_r(v264, ge64(v205, add64(v262, v206)));
									v269 = and_r(v241, v268);
									v270 = bsl_w(v269, splat64(0u64 as u64), v229);
									v271 = bic_r(v241, v269);
									v273 = ge64(v262, v205);
									v274 = and_r(v271, v273);
									v275 = bic_r(v271, v273);
									v280 = bsl_w(v274, shlv64(v260, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v262, v205))), R([vdupq_n_u32(0); 1]))), splat(63))), v230);
									v285 = bsl_w(v275, shrv64(v260, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v205, v262))), R([vdupq_n_u32(0); 1]))), splat(63))), v280);
									v286 = bsl_w(v271, v285, v270);
									v288 = bsl_w(v241, orr_r(v231, v286), v231);
									v289 = bic_r(v241, v85);
									v290 = any(&v289);
									if v290 {
										v292 = add_r(v227, splat(1u32 as u32));
										(v226, v227, v228, v229, v230, v231) = (v289, v292, v260, v286, v285, v288);
										continue 'l17;
									} else {
										v234 = v288;
										break 'b28;
									}
								} else {
									v234 = v231;
									break 'b28;
								}
							} else {
								v234 = v231;
								break 'b28;
							}
						}
						v235 = bic_r(v194, v85);
						v236 = bsl_w(v235, v234, v87);
						v237 = orr_r(v85, v235);
						(v220, v221, v222) = (v237, v234, v236);
						break 'b18;
					}
				} else {
					(v220, v221, v222) = (v85, v86, v87);
					break 'b18;
				}
			}
			v223 = bic_r(v88, v220);
			v224 = any(&v223);
			if v224 {
				'b37: {
					v296 = ceq_r(v42, splat(4u32 as u32));
					v297 = and_r(v223, v296);
					v298 = any(&v297);
					if v298 {
						'b40: {
							v302 = lda_u64(add64(a0, splat64(240u64 as u64)), v297);
							v304 = ceq_r(a4, splat(0u32 as u32));
							v305 = and_r(v297, v304);
							v306 = any(&v305);
							if v306 {
								v316 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								(v325, v326, v327) = (v305, v58, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v328 = any(&v325);
										if v328 {
											v334 = cgt_r(sub_r(v326, v327), splat(1u32 as u32));
											v335 = and_r(v325, v334);
											v336 = any(&v335);
											if v336 {
												v340 = R(core::array::from_fn(|r| vshlq_u32(add_r(v327, v326).0[r], vdupq_n_s32(-1))));
												v342 = lda_u32(add64(a3, splat64(24u64 as u64)), v335);
												v344 = lda_u32(add64(a3, splat64(28u64 as u64)), v335);
												v350 = lda_u64(add64(v302, cat_w(add_r(add_r(v342, mul_r(v340, v344)), splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v335);
												v352 = ge64(v316, v350);
												v353 = and_r(v335, v352);
												v354 = bic_r(v335, v352);
												v355 = bsl_r(v353, v340, v327);
												v356 = bsl_r(v354, v340, v326);
												v357 = bic_r(v335, v220);
												(v325, v326, v327) = (v357, v356, v355);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v330 = bic_r(v305, v220);
									(v360, v361, v362, v363, v364, v365, v366, v367, v368, v369, v370, v371, v372) = (v330, v327, v27, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v221);
									'l59: loop {
										'b76: {
											v373 = any(&v360);
											if v373 {
												v380 = clt_r(v361, v58);
												v381 = and_r(v360, v380);
												v382 = any(&v381);
												if v382 {
													'b96: {
														v386 = lda_u32(add64(a3, splat64(24u64 as u64)), v381);
														v388 = lda_u32(add64(a3, splat64(28u64 as u64)), v381);
														v390 = add_r(v386, mul_r(v361, v388));
														v394 = lda_u64(add64(v302, cat_w(add_r(v390, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v381);
														v395 = add64(v316, splat64(64u64 as u64));
														v397 = ge64(v394, v395);
														v398 = and_r(v381, v397);
														v399 = orr_r(v362, v398);
														v400 = bic_r(v381, v399);
														v401 = bic_r(v400, v220);
														v402 = any(&v401);
														if v402 {
															v407 = lda_u64(add64(v302, cat_w(v390, R([vdupq_n_u32(0); 1]))), v401);
															v411 = lda_u64(add64(v302, cat_w(add_r(v390, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v401);
															v412 = v411;
															v413 = v407;
															v414 = sub64(v412, v413);
															v415 = { let w0 = l64(v414); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v417 = bsl_r(v401, (lo::<1, 2>(v415)), v363);
															v419 = bsl_r(v401, sub_r(splat(64u32 as u32), v417), v364);
															v420 = mul_r(v361, splat(128u32 as u32));
															v421 = sub_r(v50, v420);
															v423 = clt_r(splat(128u32 as u32), v421);
															v424 = and_r(v401, v423);
															v425 = bic_r(v401, v423);
															v427 = bsl_r(v425, v421, bsl_r(v424, splat(128u32 as u32), v365));
															v428 = bsl_r(v401, v427, v366);
															v430 = ceq_r(v419, splat(0u32 as u32));
															v431 = and_r(v401, v430);
															v432 = bic_r(v401, v399);
															v433 = bic_r(v432, v431);
															v434 = bic_r(v433, v220);
															v435 = any(&v434);
															if v435 {
																'b108: {
																	v450 = ge64(v394, v316);
																	v451 = and_r(v434, v450);
																	v452 = bic_r(v434, v450);
																	v453 = bsl_r(v451, splat(0u32 as u32), v367);
																	v454 = any(&v452);
																	if v454 {
																		v457 = sub64(v316, v394);
																		v458 = cat_w(v419, R([vdupq_n_u32(0); 1]));
																		v461 = bsl_r(v452, (lo::<1, 2>(bsl_w(v452, { let w0 = l64(v457); let w1 = l64(v458); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), v453);
																		v464 = v461;
																		break 'b108;
																	} else {
																		v464 = v453;
																		break 'b108;
																	}
																}
																v465 = add64(v316, splat64(63u64 as u64));
																v466 = sub64(v465, v394);
																v467 = cat_w(v419, R([vdupq_n_u32(0); 1]));
																v470 = add_r((lo::<1, 2>(bsl_w(v434, { let w0 = l64(v466); let w1 = l64(v467); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
																v472 = clt_r(v428, v470);
																v473 = and_r(v434, v472);
																v474 = bic_r(v434, v472);
																v476 = bsl_r(v474, v470, bsl_r(v473, v428, v368));
																v477 = bsl_r(v434, v476, v369);
																v479 = lt64(v465, v394);
																v480 = and_r(v434, v479);
																v481 = bsl_r(v480, splat(0u32 as u32), v477);
																(v483, v484, v485, v486, v487) = (v434, v464, v370, v371, v372);
																'l114: loop {
																	v488 = any(&v483);
																	if v488 {
																		v491 = clt_r(v484, v481);
																		v492 = and_r(v483, v491);
																		v493 = any(&v492);
																		if v493 {
																			v497 = i3577972475d69dd6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v492, a0, a3, add_r(v420, v484));
																			v499 = sub64(v497, v413);
																			v502 = add64(v394, mul64(cat_w(v484, R([vdupq_n_u32(0); 1])), v467));
																			v503 = ge64(v502, v395);
																			v507 = orr_r(v503, ge64(v316, add64(v502, v467)));
																			v508 = and_r(v492, v507);
																			v509 = bsl_w(v508, splat64(0u64 as u64), v485);
																			v510 = bic_r(v492, v508);
																			v512 = ge64(v502, v316);
																			v513 = and_r(v510, v512);
																			v514 = bic_r(v510, v512);
																			v519 = bsl_w(v513, shlv64(v499, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v502, v316))), R([vdupq_n_u32(0); 1]))), splat(63))), v486);
																			v524 = bsl_w(v514, shrv64(v499, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v316, v502))), R([vdupq_n_u32(0); 1]))), splat(63))), v519);
																			v525 = bsl_w(v510, v524, v509);
																			v527 = bsl_w(v492, orr_r(v487, v525), v487);
																			v528 = bic_r(v492, v220);
																			v529 = any(&v528);
																			if v529 {
																				v532 = add_r(v484, splat(1u32 as u32));
																				(v483, v484, v485, v486, v487) = (v528, v532, v525, v524, v527);
																				continue 'l114;
																			} else {
																				(v438, v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v417, v419, v427, v428, v464, v476, v477, v525, v524, v527);
																				break 'b96;
																			}
																		} else {
																			(v438, v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v417, v419, v427, v428, v464, v476, v477, v485, v486, v487);
																			break 'b96;
																		}
																	} else {
																		(v438, v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v417, v419, v427, v428, v464, v476, v477, v485, v486, v487);
																		break 'b96;
																	}
																}
															} else {
																(v438, v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v417, v419, v427, v428, v367, v368, v369, v370, v371, v372);
																break 'b96;
															}
														} else {
															(v438, v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v363, v364, v365, v366, v367, v368, v369, v370, v371, v372);
															break 'b96;
														}
													}
													if v402 {
														v535 = add_r(v361, splat(1u32 as u32));
														(v360, v361, v362, v363, v364, v365, v366, v367, v368, v369, v370, v371, v372) = (v401, v535, v399, v438, v439, v440, v441, v442, v443, v444, v445, v446, v447);
														continue 'l59;
													} else {
														v375 = v447;
														break 'b76;
													}
												} else {
													v375 = v372;
													break 'b76;
												}
											} else {
												v375 = v372;
												break 'b76;
											}
										}
										v376 = bsl_w(v330, v375, v222);
										v377 = orr_r(v220, v330);
										(v319, v320, v321) = (v377, v375, v376);
										break 'b40;
									}
								}
							} else {
								(v319, v320, v321) = (v220, v221, v222);
								break 'b40;
							}
						}
						v322 = bic_r(v297, v319);
						v323 = any(&v322);
						if v323 {
							'b61: {
								v539 = cgt_r(v46, splat(0u32 as u32));
								v540 = and_r(v322, v539);
								v541 = any(&v540);
								if v541 {
									v545 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v546 = cat_w(v46, R([vdupq_n_u32(0); 1]));
									v548 = lo::<1, 2>(bsl_w(v540, { let w0 = l64(v545); let w1 = l64(v546); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v549 = add64(v545, splat64(63u64 as u64));
									v551 = add64(bsl_w(v540, { let w0 = l64(v549); let w1 = l64(v546); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v554 = lt64(v551, cat_w(v58, R([vdupq_n_u32(0); 1])));
									v555 = bic_r(v540, v554);
									v557 = bsl_r(v555, v58, (lo::<1, 2>(v551)));
									(v579, v580, v581, v582, v583) = (v540, v548, splat64(v25 as u64), splat64(v25 as u64), v320);
									'l60: loop {
										v584 = any(&v579);
										if v584 {
											v587 = clt_r(v580, v557);
											v588 = and_r(v579, v587);
											v589 = any(&v588);
											if v589 {
												v593 = mul64(cat_w(v580, R([vdupq_n_u32(0); 1])), v546);
												v595 = lda_u32(add64(a3, splat64(24u64 as u64)), v588);
												v597 = lda_u32(add64(a3, splat64(28u64 as u64)), v588);
												v602 = lda_u64(add64(v302, cat_w(add_r(v595, mul_r(v580, v597)), R([vdupq_n_u32(0); 1]))), v588);
												v603 = v602;
												v605 = sub64(v603, v62);
												v607 = ge64(v593, add64(v545, splat64(64u64 as u64)));
												v611 = orr_r(v607, ge64(v545, add64(v593, v546)));
												v612 = and_r(v588, v611);
												v613 = bsl_w(v612, splat64(0u64 as u64), v581);
												v614 = bic_r(v588, v612);
												v616 = ge64(v593, v545);
												v617 = and_r(v614, v616);
												v618 = bic_r(v614, v616);
												v623 = bsl_w(v617, shlv64(v605, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v593, v545))), R([vdupq_n_u32(0); 1]))), splat(63))), v582);
												v628 = bsl_w(v618, shrv64(v605, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v545, v593))), R([vdupq_n_u32(0); 1]))), splat(63))), v623);
												v629 = bsl_w(v614, v628, v613);
												v631 = bsl_w(v588, orr_r(v583, v629), v583);
												v632 = bic_r(v588, v319);
												v633 = any(&v632);
												if v633 {
													v636 = add_r(v580, splat(1u32 as u32));
													(v579, v580, v581, v582, v583) = (v632, v636, v629, v628, v631);
													continue 'l60;
												} else {
													v560 = v631;
													break 'b61;
												}
											} else {
												v560 = v583;
												break 'b61;
											}
										} else {
											v560 = v583;
											break 'b61;
										}
									}
								} else {
									v560 = v320;
									break 'b61;
								}
							}
							v561 = cat_w(v58, R([vdupq_n_u32(0); 1]));
							v567 = mul64(add64(shr64(add64(mul64(v561, cat_w(v46, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v569 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
							v570 = add64(v569, splat64(64u64 as u64));
							v572 = ge64(v567, v570);
							v573 = and_r(v322, v572);
							v574 = bsl_w(v573, v560, v321);
							v575 = orr_r(v319, v573);
							v576 = bic_r(v322, v575);
							v577 = any(&v576);
							if v577 {
								'b89: {
									v640 = lt64(v567, v569);
									v641 = and_r(v576, v640);
									v642 = bic_r(v576, v640);
									v643 = any(&v641);
									if v643 {
										v646 = sub64(v569, v567);
										v647 = cat_w(v54, R([vdupq_n_u32(0); 1]));
										v649 = lo::<1, 2>(bsl_w(v641, { let w0 = l64(v646); let w1 = l64(v647); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v652 = v649;
										break 'b89;
									} else {
										v652 = splat(v16 as u32);
										break 'b89;
									}
								}
								v653 = bsl_r(v642, splat(0u32 as u32), v652);
								v655 = sub64(add64(v569, splat64(63u64 as u64)), v567);
								v656 = cat_w(v54, R([vdupq_n_u32(0); 1]));
								v659 = add_r((lo::<1, 2>(bsl_w(v576, { let w0 = l64(v655); let w1 = l64(v656); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
								v661 = clt_r(v58, v659);
								v662 = bic_r(v576, v661);
								v663 = bsl_r(v662, v659, v58);
								(v665, v666, v667, v668, v669, v670, v671) = (v576, v653, splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v560);
								'l97: loop {
									'b111: {
										v672 = any(&v665);
										if v672 {
											v679 = clt_r(v666, v663);
											v680 = and_r(v665, v679);
											v681 = any(&v680);
											if v681 {
												v685 = lda_u32(add64(a3, splat64(24u64 as u64)), v680);
												v687 = lda_u32(add64(a3, splat64(28u64 as u64)), v680);
												v689 = add_r(v685, mul_r(v666, v687));
												v693 = lda_u64(add64(v302, cat_w(add_r(v689, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v680);
												v694 = v693;
												v697 = lda_u64(add64(v302, cat_w(v689, R([vdupq_n_u32(0); 1]))), v680);
												v699 = sub64(v694, v697);
												v700 = { let w0 = l64(v699); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v702 = bsl_r(v680, (lo::<1, 2>(v700)), v667);
												v704 = bsl_r(v680, sub_r(splat(64u32 as u32), v702), v668);
												v708 = lda_u64(add64(v302, cat_w(add_r(v689, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v680);
												v709 = shl64(v708, (7u64 as u32) % 64);
												v711 = orr_r(v709, cat_w(v704, R([vdupq_n_u32(0); 1])));
												v714 = add64(v567, mul64(cat_w(v666, R([vdupq_n_u32(0); 1])), v656));
												v715 = ge64(v714, v570);
												v719 = orr_r(v715, ge64(v569, add64(v714, v656)));
												v720 = and_r(v680, v719);
												v721 = bsl_w(v720, splat64(0u64 as u64), v669);
												v722 = bic_r(v680, v720);
												v724 = ge64(v714, v569);
												v725 = and_r(v722, v724);
												v726 = bic_r(v722, v724);
												v731 = bsl_w(v725, shlv64(v711, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v714, v569))), R([vdupq_n_u32(0); 1]))), splat(63))), v670);
												v736 = bsl_w(v726, shrv64(v711, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v569, v714))), R([vdupq_n_u32(0); 1]))), splat(63))), v731);
												v737 = bsl_w(v722, v736, v721);
												v739 = bsl_w(v680, orr_r(v671, v737), v671);
												v740 = bic_r(v680, v575);
												v741 = any(&v740);
												if v741 {
													v744 = add_r(v666, splat(1u32 as u32));
													(v665, v666, v667, v668, v669, v670, v671) = (v740, v744, v702, v704, v737, v736, v739);
													continue 'l97;
												} else {
													v674 = v739;
													break 'b111;
												}
											} else {
												v674 = v671;
												break 'b111;
											}
										} else {
											v674 = v671;
											break 'b111;
										}
									}
									v675 = bsl_w(v576, v674, v574);
									v676 = orr_r(v575, v576);
									(v309, v310, v311) = (v676, v674, v675);
									break 'b37;
								}
							} else {
								(v309, v310, v311) = (v575, v560, v574);
								break 'b37;
							}
						} else {
							(v309, v310, v311) = (v319, v320, v321);
							break 'b37;
						}
					} else {
						(v309, v310, v311) = (v220, v221, v222);
						break 'b37;
					}
				}
				v312 = bic_r(v223, v309);
				v313 = any(&v312);
				if v313 {
					'b58: {
						v748 = ceq_r(v42, splat(5u32 as u32));
						v749 = and_r(v312, v748);
						v750 = any(&v749);
						if v750 {
							'b63: {
								v754 = lda_u64(add64(a0, splat64(240u64 as u64)), v749);
								v756 = lda_u32(add64(a0, splat64(296u64 as u64)), v749);
								v758 = add64(v754, cat_w(v756, R([vdupq_n_u32(0); 1])));
								v759 = mul_r(splat(8u32 as u32), a5);
								v761 = lda_u32(add64(a0, splat64(304u64 as u64)), v749);
								v764 = add64(v758, cat_w(mul_r(v759, v761), R([vdupq_n_u32(0); 1])));
								v766 = ceq_r(a4, splat(1u32 as u32));
								v767 = and_r(v749, v766);
								v768 = any(&v767);
								if v768 {
									v777 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v778 = cat_w(v46, R([vdupq_n_u32(0); 1]));
									v780 = lo::<1, 2>(bsl_w(v767, { let w0 = l64(v777); let w1 = l64(v778); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v781 = add64(v777, splat64(63u64 as u64));
									v783 = add64(bsl_w(v767, { let w0 = l64(v781); let w1 = l64(v778); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v786 = lt64(v783, cat_w(v58, R([vdupq_n_u32(0); 1])));
									v787 = bic_r(v767, v786);
									v789 = bsl_r(v787, v58, (lo::<1, 2>(v783)));
									(v798, v799, v800, v801, v802) = (v767, v780, splat64(v25 as u64), splat64(v25 as u64), v310);
									'l62: loop {
										'b83: {
											v803 = any(&v798);
											if v803 {
												v811 = clt_r(v799, v789);
												v812 = and_r(v798, v811);
												v813 = any(&v812);
												if v813 {
													v817 = mul64(cat_w(v799, R([vdupq_n_u32(0); 1])), v778);
													v821 = lda_u64(add64(v764, cat_w(mul_r(splat(8u32 as u32), v799), R([vdupq_n_u32(0); 1]))), v812);
													v822 = v821;
													v824 = sub64(v822, v62);
													v826 = ge64(v817, add64(v777, splat64(64u64 as u64)));
													v830 = orr_r(v826, ge64(v777, add64(v817, v778)));
													v831 = and_r(v812, v830);
													v832 = bsl_w(v831, splat64(0u64 as u64), v800);
													v833 = bic_r(v812, v831);
													v835 = ge64(v817, v777);
													v836 = and_r(v833, v835);
													v837 = bic_r(v833, v835);
													v842 = bsl_w(v836, shlv64(v824, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v817, v777))), R([vdupq_n_u32(0); 1]))), splat(63))), v801);
													v847 = bsl_w(v837, shrv64(v824, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v777, v817))), R([vdupq_n_u32(0); 1]))), splat(63))), v842);
													v848 = bsl_w(v833, v847, v832);
													v850 = bsl_w(v812, orr_r(v802, v848), v802);
													v851 = bic_r(v812, v309);
													v852 = any(&v851);
													if v852 {
														v855 = add_r(v799, splat(1u32 as u32));
														(v798, v799, v800, v801, v802) = (v851, v855, v848, v847, v850);
														continue 'l62;
													} else {
														v805 = v850;
														break 'b83;
													}
												} else {
													v805 = v802;
													break 'b83;
												}
											} else {
												v805 = v802;
												break 'b83;
											}
										}
										v806 = bic_r(v767, v309);
										v807 = bsl_w(v806, v805, v311);
										v808 = orr_r(v309, v806);
										(v792, v793, v794) = (v808, v805, v807);
										break 'b63;
									}
								} else {
									(v792, v793, v794) = (v309, v310, v311);
									break 'b63;
								}
							}
							v795 = bic_r(v749, v792);
							v796 = any(&v795);
							if v796 {
								v859 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v860 = cat_w(v54, R([vdupq_n_u32(0); 1]));
								v862 = lo::<1, 2>(bsl_w(v795, { let w0 = l64(v859); let w1 = l64(v860); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
								v863 = add64(v859, splat64(63u64 as u64));
								v865 = add64(bsl_w(v795, { let w0 = l64(v863); let w1 = l64(v860); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
								v868 = lt64(v865, cat_w(v50, R([vdupq_n_u32(0); 1])));
								v869 = bic_r(v795, v868);
								v871 = bsl_r(v869, v50, (lo::<1, 2>(v865)));
								(v874, v875, v876, v877, v878) = (v795, v862, splat64(v25 as u64), splat64(v25 as u64), v793);
								'l84: loop {
									'b100: {
										v879 = any(&v874);
										if v879 {
											v886 = clt_r(v875, v871);
											v887 = and_r(v874, v886);
											v888 = any(&v887);
											if v888 {
												v891 = i3577972475d69dd6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v887, a0, a3, v875);
												v892 = v891;
												(v895, v896, v897) = (v887, splat(0u32 as u32), v58);
												'l107: loop {
													'b119: {
														v898 = any(&v895);
														if v898 {
															v933 = clt_r(v896, v897);
															v934 = and_r(v895, v933);
															v935 = any(&v934);
															if v935 {
																v939 = R(core::array::from_fn(|r| vshlq_u32(add_r(v896, v897).0[r], vdupq_n_s32(-1))));
																v943 = lda_u64(add64(v764, cat_w(mul_r(splat(8u32 as u32), v939), R([vdupq_n_u32(0); 1]))), v934);
																v946 = lt64s(v943, v892);
																v947 = and_r(v934, v946);
																v948 = bic_r(v934, v946);
																v950 = bsl_r(v947, add_r(v939, splat(1u32 as u32)), v896);
																v951 = bsl_r(v948, v939, v897);
																v952 = bic_r(v934, v792);
																(v895, v896, v897) = (v952, v950, v951);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v900 = bic_r(v887, v792);
													v902 = mul64(cat_w(v875, R([vdupq_n_u32(0); 1])), v860);
													v903 = cat_w(v896, R([vdupq_n_u32(0); 1]));
													v905 = ge64(v902, add64(v859, splat64(64u64 as u64)));
													v909 = orr_r(v905, ge64(v859, add64(v902, v860)));
													v910 = and_r(v900, v909);
													v911 = bsl_w(v910, splat64(0u64 as u64), v876);
													v912 = bic_r(v900, v910);
													v914 = ge64(v902, v859);
													v915 = and_r(v912, v914);
													v916 = bic_r(v912, v914);
													v921 = bsl_w(v915, shlv64(v903, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v902, v859))), R([vdupq_n_u32(0); 1]))), splat(63))), v877);
													v926 = bsl_w(v916, shrv64(v903, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v859, v902))), R([vdupq_n_u32(0); 1]))), splat(63))), v921);
													v927 = bsl_w(v912, v926, v911);
													v929 = bsl_w(v900, orr_r(v878, v927), v878);
													v930 = any(&v900);
													if v930 {
														v955 = add_r(v875, splat(1u32 as u32));
														(v874, v875, v876, v877, v878) = (v900, v955, v927, v926, v929);
														continue 'l84;
													} else {
														v881 = v929;
														break 'b100;
													}
												}
											} else {
												v881 = v878;
												break 'b100;
											}
										} else {
											v881 = v878;
											break 'b100;
										}
									}
									v882 = bsl_w(v795, v881, v794);
									v883 = orr_r(v792, v795);
									(v771, v772) = (v883, v882);
									break 'b58;
								}
							} else {
								(v771, v772) = (v792, v794);
								break 'b58;
							}
						} else {
							(v771, v772) = (v309, v311);
							break 'b58;
						}
					}
					v773 = bic_r(v312, v771);
					v774 = bsl_w(v773, splat64(0u64 as u64), v772);
					v198 = v774;
					break 'b13;
				} else {
					v198 = v311;
					break 'b13;
				}
			} else {
				v198 = v222;
				break 'b13;
			}
		} else {
			v198 = v87;
			break 'b13;
		}
	}
	return v198;
}

/// `wave_gate_lowest_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i363a2bdef46bb792(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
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
								v143 = ia21706ec1d3d47fe(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

