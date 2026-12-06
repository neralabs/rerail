//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `delta_work`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bab11eab762fdb7(cx: Cx, k: R<1>, a0: u64) -> u64 {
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

/// `probe_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bf12b66971dfc3a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v12: R<1>;
	let mut v41: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v147: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v168: R<1>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v181: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v283: R<1>;
	let mut v284: u32;
	let mut v285: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v263: R<2>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v286: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v292: bool;
	let mut v288: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v305: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v540: bool;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v323: R<2>;
	let mut v327: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v334: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: u64;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v349: R<2>;
	let mut v353: R<2>;
	let mut v373: R<2>;
	let mut v375: R<2>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<2>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v389: R<1>;
	let mut v390: u32;
	let mut v391: R<1>;
	let mut v385: R<1>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v366: R<1>;
	let mut v368: R<2>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v392: bool;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v524: u32;
	let mut v400: R<2>;
	let mut v402: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v424: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v427: R<1>;
	let mut v428: u32;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v441: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v432: R<1>;
	let mut v449: R<2>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v456: R<2>;
	let mut v458: u64;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v468: u32;
	let mut v473: R<1>;
	let mut v479: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v484: R<1>;
	let mut v485: u32;
	let mut v486: R<2>;
	let mut v521: u32;
	let mut v487: bool;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v489: R<2>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v490: R<2>;
	let mut v497: R<1>;
	let mut v501: R<1>;
	let mut v518: u32;
	'b3: {
		v12 = k;
		v41 = 0u64;
		v52 = fla((cx.fp as u64).wrapping_add(512), 80);
		v53 = fla((cx.fp as u64).wrapping_add(3072), 80);
		v54 = (l64(a0)[first(&v12) & 7] as u64);
		v56 = eq64(a0, splat64(v54 as u64));
		v57 = bic_r(v12, v56);
		v58 = any(&v57);
		if v58 {
			i29fa7922f7265c76(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, a1);
			v61 = fla((cx.fp as u64).wrapping_add(17408), 80);
			cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v12, 80);
			break 'b3;
		} else {
			ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, v54, a1);
			v65 = fla((cx.fp as u64).wrapping_add(17408), 80);
			cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v12, 80);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v12, 80);
	v70 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)) as *const u8, iota(0), 80);
	v72 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(24u64)) as *const u8, iota(0), 80);
	v74 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(32u64)) as *const u8, iota(0), 80);
	v76 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(40u64)) as *const u8, iota(0), 80);
	v78 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v80 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v82 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(52u64)) as *const u8, iota(0), 80);
	v84 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(56u64)) as *const u8, iota(0), 80);
	v86 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3072).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
	cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64).wrapping_add(512), iota(0), 80), &v12, 80);
	sta_u32(add64(a0, splat64(312u64 as u64)), v12, a1);
	sta_u32(add64(a0, splat64(316u64 as u64)), v12, v82);
	v93 = add64(a0, splat64(328u64 as u64));
	sta_u32(v93, v12, v78);
	v95 = add64(a0, splat64(332u64 as u64));
	sta_u32(v95, v12, v80);
	v97 = add64(a0, splat64(320u64 as u64));
	sta_u32(v97, v12, splat(2u32 as u32));
	v99 = ceq_r(v80, v78);
	v100 = v99;
	v101 = bic_r(v12, v100);
	v102 = add64(a0, splat64(304u64 as u64));
	v103 = lda_u32(v102, v101);
	v104 = ceq_r(v103, splat(0u32 as u32));
	v105 = v104;
	v106 = and_r(v101, v105);
	v108 = lda_u32(add64(a0, splat64(352u64 as u64)), v106);
	v112 = orr_r(v99, and_r(v104, ceq_r(v108, splat(4294967295u32 as u32))));
	v113 = and_r(v12, v112);
	v114 = bic_r(v12, v113);
	v115 = any(&v114);
	if v115 {
		'b10: {
			v117 = v86;
			v118 = and_r(v114, v117);
			v119 = any(&v118);
			if v119 {
				v122 = lda_u32(v102, v118);
				v124 = ceq_r(v122, splat(0u32 as u32));
				v125 = and_r(v118, v124);
				v126 = orr_r(v113, v125);
				v127 = bic_r(v118, v126);
				v128 = any(&v127);
				if v128 {
					'b15: {
						v135 = add64(a0, splat64(280u64 as u64));
						v136 = lda_u64(v135, v127);
						v141 = clt_r(and_r((lo::<1, 2>(shr64(v136, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
						v142 = and_r(v127, v141);
						v143 = bic_r(v127, v141);
						v144 = any(&v142);
						if v144 {
							v147 = lda_u64(v135, v142);
							v155 = lda_u64(add64(v70, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v147, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v142);
							v158 = v155;
							break 'b15;
						} else {
							v158 = splat64(v41 as u64);
							break 'b15;
						}
					}
					v159 = bsl_w(v143, splat64(0u64 as u64), v158);
					v161 = eq64(v159, splat64(0u64 as u64));
					v162 = and_r(v127, v161);
					v163 = orr_r(v126, v162);
					v164 = bic_r(v127, v163);
					v165 = any(&v164);
					if v165 {
						v168 = lda_u32(add64(v70, splat64(632u64 as u64)), v164);
						sta_u32(v97, v164, splat(3u32 as u32));
						v170 = add64(a0, splat64(344u64 as u64));
						v172 = v159;
						sta_u64(v170, v164, mul64(shr64(add64(add64(v172, mul64(splat64(4u64 as u64), add64(cat_w(v168, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
						v181 = i64b6e3dc4727f8fc(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v164, a0, 0u32);
						v194 = lda_u32(add64(v70, add64(v159, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v181, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v168)), R([vdupq_n_u32(0); 1])))), v164);
						sta_u32(v93, v164, v194);
						sta_u32(v95, v164, splat(0u32 as u32));
						v197 = orr_r(v163, v164);
						v131 = v197;
						break 'b10;
					} else {
						v131 = v163;
						break 'b10;
					}
				} else {
					v131 = v126;
					break 'b10;
				}
			} else {
				v131 = v113;
				break 'b10;
			}
		}
		v132 = bic_r(v114, v131);
		v133 = any(&v132);
		if v133 {
			'b20: {
				v200 = lda_u32(v102, v132);
				v201 = cne_r(v200, splat(0u32 as u32));
				v202 = v201;
				v203 = and_r(v132, v202);
				v204 = any(&v203);
				if v204 {
					v207 = ica4d04eed52be5f9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v203, a0, a1);
					v209 = bsl_r(v203, ceq_r(v207, R([vdupq_n_u32(0); 1])), v201);
					v212 = v209;
					break 'b20;
				} else {
					v212 = v201;
					break 'b20;
				}
			}
			'b23: {
				v213 = v212;
				v214 = and_r(v132, v213);
				v215 = any(&v214);
				if v215 {
					v217 = lda_u32(v93, v214);
					sta_u32(v95, v214, v217);
					v219 = orr_r(v131, v214);
					v222 = v219;
					break 'b23;
				} else {
					v222 = v131;
					break 'b23;
				}
			}
			v223 = bic_r(v132, v222);
			v224 = any(&v223);
			if v224 {
				v226 = i2a32360bb82c9ada(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v223, a0, v52);
				v227 = v226;
				v228 = and_r(v223, v227);
				v229 = orr_r(v222, v228);
				v230 = bic_r(v223, v229);
				v231 = any(&v230);
				if v231 {
					v234 = lda_u32(v102, v230);
					v236 = ceq_r(v234, splat(0u32 as u32));
					v237 = and_r(v230, v236);
					v238 = orr_r(v229, v237);
					v239 = bic_r(v230, v238);
					v240 = any(&v239);
					if v240 {
						(v245, v246) = (v239, splat(0u32 as u32));
						'l30: loop {
							'b35: {
								v247 = any(&v245);
								if v247 {
									'b36: {
										v249 = lda_u32(v102, v245);
										v250 = clt_r(v246, v249);
										v252 = and_r(v250, clt_r(v246, v84));
										v253 = v252;
										v254 = and_r(v245, v253);
										v255 = any(&v254);
										if v255 {
											v260 = lda_u8(add64(v72, cat_w(v246, R([vdupq_n_u32(0); 1]))), v254);
											v261 = v260;
											v263 = lda_u64(add64(a0, splat64(280u64 as u64)), v254);
											v270 = bsl_r(v254, ceq_r(v261, and_r((lo::<1, 2>(shrv64(v263, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v246), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v252);
											v273 = v270;
											break 'b36;
										} else {
											v273 = v252;
											break 'b36;
										}
									}
									v274 = v273;
									v275 = and_r(v245, v274);
									v276 = any(&v275);
									if v276 {
										v279 = bsl_r(v275, add_r(v246, splat(1u32 as u32)), v246);
										v280 = bic_r(v275, v238);
										(v245, v246) = (v280, v279);
										continue 'l30;
									} else {
										(v283, v284, v285) = (v239, 0u32, v238);
										break 'b35;
									}
								} else {
									(v283, v284, v285) = (v239, 0u32, v238);
									break 'b35;
								}
							}
							'l35: loop {
								'b43: {
									v286 = any(&v283);
									if v286 {
										'b44: {
											v292 = (v284 < 2u32);
											if v292 {
												v295 = lda_u32(v102, v283);
												v297 = bsl_r(v283, clt_r(v246, v295), splat(if v292 { u32::MAX } else { 0 }));
												v300 = v297;
												break 'b44;
											} else {
												v300 = splat(if v292 { u32::MAX } else { 0 });
												break 'b44;
											}
										}
										v301 = v300;
										v302 = and_r(v283, v301);
										v303 = any(&v302);
										if v303 {
											'b54: {
												v305 = (v284 == 1u32);
												if v305 {
													v308 = lda_u32(v102, v302);
													v310 = bsl_r(v302, ceq_r(v308, splat(1u32 as u32)), splat(if v305 { u32::MAX } else { 0 }));
													v313 = v310;
													break 'b54;
												} else {
													v313 = splat(if v305 { u32::MAX } else { 0 });
													break 'b54;
												}
											}
											'b64: {
												v315 = and_r(v313, ne64(v74, splat64(0u64 as u64)));
												v318 = and_r(v315, cne_r(v76, splat(2u32 as u32)));
												v319 = and_r(v302, v318);
												v320 = any(&v319);
												if v320 {
													v323 = lda_u64(add64(a0, splat64(280u64 as u64)), v319);
													v327 = i2335d2297696ed9a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v319, v74, and_r((lo::<1, 2>(shr64(v323, (0u64 as u32) % 64))), splat(15u32 as u32)));
													v329 = ne64(v327, splat64(0u64 as u64));
													v330 = and_r(v319, v329);
													v331 = any(&v330);
													if v331 {
														'b69: {
															v338 = fla((cx.fp as u64).wrapping_add(6400), 8);
															v339 = i64b6e3dc4727f8fc(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v330, a0, 0u32);
															v340 = fla((cx.fp as u64).wrapping_add(6656), 8);
															v341 = (l64(v327)[first(&v330) & 7] as u64);
															v343 = eq64(v327, splat64(v341 as u64));
															v344 = bic_r(v330, v343);
															v345 = any(&v344);
															if v345 {
																i24b9d1c835c8b5d1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v330, v327, v339);
																v349 = fla((cx.fp as u64).wrapping_add(10240), 8);
																cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v330, 8);
																break 'b69;
															} else {
																i376bdd880cde7963(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v330, v341, v339);
																v353 = fla((cx.fp as u64).wrapping_add(10240), 8);
																cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v330, 8);
																break 'b69;
															}
														}
														cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v330, 8);
														sta_u32(v97, v330, splat(5u32 as u32));
														v358 = add64(a0, splat64(340u64 as u64));
														v360 = add64(v327, splat64(136u64 as u64));
														v362 = sub64(v360, v74);
														sta_u32(v358, v330, (lo::<1, 2>(({ let w0 = l64(v362); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))));
														v366 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
														sta_u32(v93, v330, v366);
														v368 = fla((cx.fp as u64).wrapping_add(6404), 8);
														v369 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
														sta_u32(v95, v330, v369);
														v371 = orr_r(v285, v330);
														v334 = v371;
														break 'b64;
													} else {
														v334 = v285;
														break 'b64;
													}
												} else {
													v334 = v285;
													break 'b64;
												}
											}
											'b71: {
												v335 = bic_r(v302, v334);
												v336 = any(&v335);
												if v336 {
													v373 = fla((cx.fp as u64).wrapping_add(8704), 80);
													cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v335, 80);
													v375 = fla((cx.fp as u64).wrapping_add(8768), 80);
													v376 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
													v377 = v376;
													v378 = bic_r(v335, v377);
													v379 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
													v381 = lda_u32(add64(v379, splat64(36u64 as u64)), v378);
													v382 = bsl_r(v378, v381, splat(0u32 as u32));
													(v389, v390, v391) = (v335, 0u32, v334);
													'l70: loop {
														v392 = any(&v389);
														if v392 {
															v395 = clt_r(splat(v390 as u32), v382);
															v396 = and_r(v389, v395);
															v397 = any(&v396);
															if v397 {
																'b80: {
																	v400 = i19bab90c717a5fd6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v396, v52, v390);
																	v402 = lda_u32(add64(v400, splat64(0u64 as u64)), v396);
																	v404 = lda_u32(add64(v400, splat64(4u64 as u64)), v396);
																	v405 = (v284 == 0u32);
																	if v405 {
																		v408 = ceq_r(v404, splat(2u32 as u32));
																		v409 = v408;
																		v410 = and_r(v396, v409);
																		v411 = lda_u32(v102, v410);
																		v414 = and_r(and_r(v408, cge_r(v402, v411)), splat(1));
																		v424 = v414;
																		break 'b80;
																	} else {
																		v416 = ceq_r(v404, splat(0u32 as u32));
																		v417 = v416;
																		v418 = and_r(v396, v417);
																		v419 = lda_u32(v102, v418);
																		v422 = and_r(and_r(v416, ceq_r(v402, v419)), splat(1));
																		v424 = v422;
																		break 'b80;
																	}
																}
																v425 = cne_r(v424, R([vdupq_n_u32(0); 1]));
																(v427, v428, v429) = (v396, 0u32, v425);
																'l81: loop {
																	'b86: {
																		v430 = any(&v427);
																		if v430 {
																			v441 = lda_u32(v102, v427);
																			v444 = and_r(clt_r(splat(v428 as u32), v441), v429);
																			v445 = and_r(v427, v444);
																			v446 = any(&v445);
																			if v446 {
																				v449 = add64(v400, splat64(8u64 as u64));
																				v453 = lda_u16(add64(v449, splat64(((2u32.wrapping_mul(v428) as u64)) as u64)), v445);
																				v454 = v453;
																				v456 = lda_u64(add64(a0, splat64(280u64 as u64)), v445);
																				v458 = (4u32.wrapping_mul(v428) as u64);
																				v463 = bsl_r(v445, ceq_r(v454, and_r((lo::<1, 2>(shr64(v456, (v458 as u32) % 64))), splat(15u32 as u32))), v429);
																				v464 = bic_r(v445, v391);
																				v465 = any(&v464);
																				if v465 {
																					v468 = v428.wrapping_add(1u32);
																					(v427, v428, v429) = (v464, v468, v463);
																					continue 'l81;
																				} else {
																					v432 = v463;
																					break 'b86;
																				}
																			} else {
																				v432 = v429;
																				break 'b86;
																			}
																		} else {
																			v432 = v429;
																			break 'b86;
																		}
																	}
																	'b93: {
																		v433 = bic_r(v396, v391);
																		v435 = ceq_r(v432, R([vdupq_n_u32(0); 1]));
																		v436 = and_r(v433, v435);
																		v437 = bic_r(v433, v436);
																		v438 = bic_r(v437, v391);
																		v439 = any(&v438);
																		if v439 {
																			if v405 {
																				sta_u32(v97, v438, splat(4u32 as u32));
																				ia94a34031388a9b1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v438, a0, v400);
																				v479 = orr_r(v391, v438);
																				v473 = v479;
																				break 'b93;
																			} else {
																				if v439 {
																					(v484, v485, v486) = (v438, 0u32, splat64(2611923443488327891u64 as u64));
																					'l98: loop {
																						'b103: {
																							v487 = any(&v484);
																							if v487 {
																								v503 = lda_u32(v102, v484);
																								v505 = clt_r(splat(v485 as u32), v503);
																								v506 = and_r(v484, v505);
																								v507 = any(&v506);
																								if v507 {
																									v510 = i64b6e3dc4727f8fc(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v506, a0, v485);
																									v512 = i7f9d3c2471731659(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v506, v70, 0u32, v486, v510);
																									v513 = bsl_w(v506, v512, v486);
																									v514 = bic_r(v506, v391);
																									v515 = any(&v514);
																									if v515 {
																										v518 = v485.wrapping_add(1u32);
																										(v484, v485, v486) = (v514, v518, v513);
																										continue 'l98;
																									} else {
																										v489 = v513;
																										break 'b103;
																									}
																								} else {
																									v489 = v486;
																									break 'b103;
																								}
																							} else {
																								v489 = v486;
																								break 'b103;
																							}
																						}
																						v490 = ia89810df6425ae11(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v438, v70, 0u32, v390, v489);
																						sta_u32(v97, v438, splat(1u32 as u32));
																						sta_u32(add64(a0, splat64(324u64 as u64)), v438, splat(v390 as u32));
																						sta_u32(v93, v438, (lo::<1, 2>(shr64(v490, (32u64 as u32) % 64))));
																						v497 = lda_u32(v93, v438);
																						sta_u32(v95, v438, add_r(v497, (lo::<1, 2>(v490))));
																						v501 = orr_r(v391, v438);
																						v473 = v501;
																						break 'b93;
																					}
																				} else {
																					v473 = v391;
																					break 'b93;
																				}
																			}
																		} else {
																			v473 = v391;
																			break 'b93;
																		}
																	}
																	v474 = bic_r(v396, v473);
																	v475 = any(&v474);
																	if v475 {
																		v521 = v390.wrapping_add(1u32);
																		(v389, v390, v391) = (v474, v521, v473);
																		continue 'l70;
																	} else {
																		v385 = v473;
																		break 'b71;
																	}
																}
															} else {
																v385 = v391;
																break 'b71;
															}
														} else {
															v385 = v391;
															break 'b71;
														}
													}
												} else {
													v385 = v334;
													break 'b71;
												}
											}
											v386 = bic_r(v302, v385);
											v387 = any(&v386);
											if v387 {
												v524 = v284.wrapping_add(1u32);
												(v283, v284, v285) = (v386, v524, v385);
												continue 'l35;
											} else {
												v288 = v385;
												break 'b43;
											}
										} else {
											v288 = v285;
											break 'b43;
										}
									} else {
										v288 = v285;
										break 'b43;
									}
								}
								v289 = bic_r(v239, v288);
								v290 = any(&v289);
								if v290 {
									v528 = ceq_r(v246, splat(0u32 as u32));
									v529 = and_r(v289, v528);
									v530 = orr_r(v288, v529);
									v531 = bic_r(v289, v530);
									v532 = any(&v531);
									if v532 {
										(v537, v538, v539) = (v531, v78, v80);
										'l53: loop {
											'b61: {
												v540 = any(&v537);
												if v540 {
													v548 = clt_r(v538, v539);
													v549 = and_r(v537, v548);
													v550 = any(&v549);
													if v550 {
														v554 = R(core::array::from_fn(|r| vshlq_u32(add_r(v538, v539).0[r], vdupq_n_s32(-1))));
														v555 = i3031fc445fba51e1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v549, a0, v52, v554, v246);
														v557 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v555.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
														v558 = and_r(v549, v557);
														v559 = bic_r(v549, v557);
														v561 = bsl_r(v558, add_r(v554, splat(1u32 as u32)), v538);
														v562 = bsl_r(v559, v554, v539);
														v563 = bic_r(v549, v530);
														(v537, v538, v539) = (v563, v561, v562);
														continue 'l53;
													} else {
														break 'b61;
													}
												} else {
													break 'b61;
												}
											}
											sta_u32(v97, v531, splat(0u32 as u32));
											sta_u32(add64(a0, splat64(336u64 as u64)), v531, v246);
											sta_u32(v93, v531, v538);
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
				} else {
					return ;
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

/// `k0_atom`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bf888152e9b6c30(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: i64, a5: R<1>, a6: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: i64;
	let mut v24: i64;
	let mut v25: R<2>;
	let mut v26: i64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: i64;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v0 = k;
		v14 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v15 = i07ba46e4277a547d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, splat64(a0 as u64), a5, v14, splat64(a6 as u64));
		v17 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v23 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
			v24 = (a2 as i64);
			v25 = sx64(a3);
			v26 = ((-1i64 as i32) as i64);
			v27 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
			i743ef164c8dd9257(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v19, a1, 1u32, splat64(v23 as u64), splat64(v24 as u64), v25, splat64(v26 as u64), splat64(a4 as u64), v27);
			v29 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
			v31 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
			v33 = ifd28fa546c9976f2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v19, a0, a1, a2, a3, a5, v29, ((a4 == v31)), a6);
			v35 = cne_r(v33, splat(4294967295u32 as u32));
			v36 = and_r(v19, v35);
			v37 = bsl_r(v36, v33, v15);
			v38 = orr_r(v18, v36);
			v39 = bic_r(v19, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v45 = ib49dbec251f4946b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v39, a0, a5, 30u32);
					v47 = ceq_r(v45, splat(4294967295u32 as u32));
					v48 = bic_r(v39, v47);
					v49 = any(&v48);
					if v49 {
						v52 = i6621bd013907057e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v48, a0, a1, splat(a2 as u32), a3, v45, a6);
						v53 = bsl_r(v48, v52, splat(4294967295u32 as u32));
						v56 = v53;
						break 'b8;
					} else {
						v56 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v57 = bsl_r(v39, v56, v37);
				v43 = v57;
				break 'b5;
			} else {
				v43 = v37;
				break 'b5;
			}
		} else {
			v43 = v15;
			break 'b5;
		}
	}
	return v43;
}

/// `wv_value`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c2b05ab4b8c4707(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v47: R<1>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	'b5: {
		v1 = k;
		v17 = and_r(a5, splat(255u32 as u32));
		v19 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v21 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v23 = ceq_r(v19, splat(255u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = ceq_r(v19, splat(253u32 as u32));
				v30 = and_r(v25, v29);
				v31 = any(&v30);
				if v31 {
					v37 = lda_u64(add64(a1, splat64(32u64 as u64)), v30);
					v38 = add_r(splat(4u32 as u32), v17);
					v40 = lda_u32(add64(a3, splat64(324u64 as u64)), v30);
					v47 = lda_u32(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v40, a4), v38))), R([vdupq_n_u32(0); 1]))), v30);
					v52 = lda_u64(add64(v37, cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v47)), R([vdupq_n_u32(0); 1]))), v30);
					v54 = bsl_w(v30, v52, a2);
					v55 = orr_r(v24, v30);
					(v58, v59) = (v55, v54);
					break 'b6;
				} else {
					(v58, v59) = (v24, a2);
					break 'b6;
				}
			}
			v60 = bic_r(v25, v58);
			v61 = any(&v60);
			if v61 {
				'b11: {
					v63 = ceq_r(v19, splat(6u32 as u32));
					v66 = orr_r(v63, ceq_r(v17, splat(255u32 as u32)));
					v67 = bic_r(v60, v66);
					v68 = any(&v67);
					if v68 {
						v71 = add_r(splat(4u32 as u32), v17);
						v73 = lda_u32(add64(a3, splat64(324u64 as u64)), v67);
						v80 = lda_u32(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v73, a4), v71))), R([vdupq_n_u32(0); 1]))), v67);
						v81 = bsl_r(v67, v80, splat(0u32 as u32));
						v84 = v81;
						break 'b11;
					} else {
						v84 = splat(0u32 as u32);
						break 'b11;
					}
				}
				v85 = i1080fb2be380aa06(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v60, a0, a1, a2, v19, v84, v21);
				v86 = bsl_w(v60, v85, v59);
				v34 = v86;
				break 'b5;
			} else {
				v34 = v59;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `semi_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c49113755e5ca04(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<1>;
	let mut v21: u32;
	let mut v29: i32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v65: u64;
	let mut v66: u32;
	let mut v67: bool;
	let mut v69: bool;
	let mut v72: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v73: bool;
	let mut v80: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v102: R<1>;
	let mut v106: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v117: R<1>;
	let mut v122: bool;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: i32;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v170: bool;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v174: u32;
	let mut v175: u32;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v163: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v227: u64;
	let mut v207: u32;
	let mut v238: u32;
	let mut v241: u32;
	let mut v232: u32;
	let mut v233: R<2>;
	let mut v235: u32;
	let mut v251: R<1>;
	let mut v252: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v224: R<1>;
	let mut v243: u64;
	let mut v255: bool;
	let mut v215: u32;
	let mut v217: u32;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v245: u32;
	let mut v248: u32;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v393: R<1>;
	let mut v394: u32;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v398: bool;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v400: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v411: R<2>;
	let mut v413: R<2>;
	let mut v415: u32;
	let mut v417: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v422: u32;
	let mut v423: bool;
	let mut v424: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v402: u32;
	let mut v403: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v443: u32;
	let mut v445: u32;
	let mut v446: R<2>;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v288: R<1>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<2>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v453: R<1>;
	let mut v454: R<2>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v347: u64;
	let mut v348: u32;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v470: R<2>;
	let mut v471: R<1>;
	let mut v472: R<2>;
	let mut v476: R<2>;
	let mut v477: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<2>;
	let mut v321: u32;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v338: u64;
	let mut v339: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v367: u32;
	let mut v368: R<1>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v375: R<1>;
	let mut v488: R<1>;
	let mut v490: R<1>;
	let mut v493: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v381: R<2>;
	let mut v382: R<1>;
	let mut v384: R<1>;
	let mut v385: R<2>;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v354: u32;
	let mut v390: u32;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<2>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v515: u64;
	let mut v516: R<1>;
	let mut v357: u32;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v531: u32;
	let mut v533: u32;
	let mut v534: R<2>;
	let mut v553: u64;
	let mut v538: R<2>;
	let mut v539: R<1>;
	let mut v541: R<1>;
	let mut v542: R<2>;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v546: R<2>;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v559: R<1>;
	let mut v561: u32;
	'b5: {
		v3 = k;
		v21 = 0u32;
		v29 = 0i32;
		v35 = (cx.fp as u64).wrapping_add(7936);
		v36 = (cx.fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v38 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v41 = (cx.fp as u64).wrapping_add(19204);
		v43 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v43 as u32)));
		v46 = (cx.fp as u64).wrapping_add(19456);
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v48 = (cx.fp as u64).wrapping_add(8192);
		core::ptr::copy((v46 as u64) as *const u8, (v48 as u64) as *mut u8, 8);
		core::ptr::copy((v48 as u64) as *const u8, (v35 as u64) as *mut u8, 8);
		v51 = (cx.fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v54 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v54 as u32)));
		v58 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v58 as u32)));
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v62 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v46 as u64) as *const u8, (v62 as u64) as *mut u8, 8);
		core::ptr::copy((v62 as u64) as *const u8, (v51 as u64) as *mut u8, 8);
		v65 = (cx.fp as u64).wrapping_add(7940);
		v66 = (((v65 as u64)) as *const u32).read_unaligned();
		v67 = (v66 != 4294967295u32);
		if v67 {
			v69 = (!a2);
			if v69 {
				v72 = v69;
				break 'b5;
			} else {
				v76 = (cx.fp as u64).wrapping_add(8452);
				v77 = (((v76 as u64)) as *const u32).read_unaligned();
				v78 = (v77 != 4294967295u32);
				v72 = v78;
				break 'b5;
			}
		} else {
			v72 = v67;
			break 'b5;
		}
	}
	'b8: {
		v73 = (a5 != 0u64);
		if v73 {
			v80 = (cx.fp as u64).wrapping_add(8452);
			v81 = (((v80 as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 4294967295u32);
			v85 = v82;
			break 'b8;
		} else {
			v85 = v73;
			break 'b8;
		}
	}
	'b11: {
		v86 = fla((cx.fp as u64).wrapping_add(9472), 24);
		v87 = fla((cx.fp as u64).wrapping_add(10240), 24);
		i875c4585bae8889c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, splat64(a0 as u64), v35);
		v89 = fla((cx.fp as u64).wrapping_add(31232), 24);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(10240), &v3, 24);
		v93 = ld_u32(((cx.fp as u64).wrapping_add(10240).wrapping_add(16u64)) as *const u8, iota(0), 24);
		v95 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(10240).wrapping_add(20u64)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
		v96 = fla((cx.fp as u64).wrapping_add(11008), 24);
		v97 = fla((cx.fp as u64).wrapping_add(11776), 24);
		i875c4585bae8889c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, splat64(a0 as u64), v51);
		cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(11776), &v3, 24);
		v102 = ld_u32(((cx.fp as u64).wrapping_add(11776).wrapping_add(16u64)) as *const u8, iota(0), 24);
		if v72 {
			v106 = v93;
			break 'b11;
		} else {
			v106 = splat(0u32 as u32);
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v85 {
				v110 = splat(if v85 { u32::MAX } else { 0 });
				break 'b16;
			} else {
				if v72 {
					v117 = ceq_r(v95, R([vdupq_n_u32(0); 1]));
					v110 = v117;
					break 'b16;
				} else {
					v110 = splat(if v72 { u32::MAX } else { 0 });
					break 'b16;
				}
			}
		} else {
			v110 = splat(if a2 { u32::MAX } else { 0 });
			break 'b16;
		}
	}
	'b21: {
		v111 = v110;
		v112 = bic_r(v3, v111);
		v113 = bsl_r(v112, splat(0u32 as u32), v102);
		if v72 {
			v122 = a2;
			break 'b21;
		} else {
			v122 = v72;
			break 'b21;
		}
	}
	'b24: {
		if v122 {
			v124 = ceq_r(v95, R([vdupq_n_u32(0); 1]));
			v127 = v124;
			break 'b24;
		} else {
			v127 = splat(if v122 { u32::MAX } else { 0 });
			break 'b24;
		}
	}
	v129 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v130 = (v129 as u32);
	(v132, v133, v134) = (v3, a6, splat(0u32 as u32));
	'l25: loop {
		'b30: {
			v135 = any(&v132);
			if v135 {
				v138 = clt_r(v133, v106);
				v139 = and_r(v132, v138);
				v140 = any(&v139);
				if v140 {
					'b35: {
						v143 = i829740c37c3ee256(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v139, splat64(a0 as u64), v86, v133);
						v144 = cne_r(v143, splat(4294967295u32 as u32));
						v145 = v144;
						v146 = and_r(v139, v145);
						v147 = any(&v146);
						if v147 {
							v150 = fla((cx.fp as u64).wrapping_add(14336), 4);
							v151 = iee1114eb0f353860(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v146, splat64(a0 as u64), a1, a2, v143, v150);
							v153 = bsl_r(v146, cne_r(v151, splat((0i64 as i32) as u32)), v144);
							v156 = v153;
							break 'b35;
						} else {
							v156 = v144;
							break 'b35;
						}
					}
					v157 = v156;
					v158 = bic_r(v139, v157);
					v161 = bsl_r(v139, add_r(v134, bsl_r(v158, splat(0u32 as u32), splat(1u32 as u32))), v134);
					if v140 {
						v163 = add_r(v133, splat(a7 as u32));
						(v132, v133, v134) = (v139, v163, v161);
						continue 'l25;
					} else {
						(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v161);
						break 'b30;
					}
				} else {
					(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v134);
					break 'b30;
				}
			} else {
				(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v134);
				break 'b30;
			}
		}
		'l30: loop {
			'b38: {
				v170 = any(&v166);
				if v170 {
					v182 = clt_r(v167, v113);
					v183 = and_r(v166, v182);
					v184 = any(&v183);
					if v184 {
						'b47: {
							v188 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v189 = fla((cx.fp as u64).wrapping_add(14336), 8);
							v190 = if4d7f879815262d4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v183, splat64(a0 as u64), v96, splat64(v51 as u64), v188, v167, v189);
							v194 = ceq_r(v190, splat((0i64 as i32) as u32));
							v195 = and_r(v183, v194);
							v196 = bic_r(v183, v195);
							v197 = any(&v196);
							if v197 {
								'b51: {
									if v85 {
										v207 = 1u32;
										break 'b51;
									} else {
										v207 = 0u32;
										break 'b51;
									}
								}
								v209 = bsl_r(v196, add_r(v168, splat(v207 as u32)), v168);
								v210 = v127;
								v211 = and_r(v196, v210);
								v212 = any(&v211);
								if v212 {
									v215 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v217 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v218 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v219 = i389dcc9a11b1042b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v211, a0, v35, v215, v217, v218, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v130);
									v221 = bsl_r(v211, add_r(v169, v219), v169);
									(v202, v203) = (v209, v221);
									break 'b47;
								} else {
									(v202, v203) = (v209, v169);
									break 'b47;
								}
							} else {
								(v202, v203) = (v168, v169);
								break 'b47;
							}
						}
						if v184 {
							v224 = add_r(v167, splat(a7 as u32));
							(v166, v167, v168, v169) = (v183, v224, v202, v203);
							continue 'l30;
						} else {
							(v172, v173) = (v203, v202);
							break 'b38;
						}
					} else {
						(v172, v173) = (v169, v168);
						break 'b38;
					}
				} else {
					(v172, v173) = (v169, v168);
					break 'b38;
				}
			}
			'b50: {
				v174 = i65402ad81c864bd6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v172, a6, a7, a8);
				v175 = i65402ad81c864bd6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v173, a6, a7, a8);
				v177 = ceq_r(a6, splat(0u32 as u32));
				v178 = and_r(v3, v177);
				v179 = any(&v178);
				if v179 {
					'b54: {
						v227 = a9.wrapping_add(0u64);
						if v72 {
							v238 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v178, a3, v174);
							v241 = v238;
							break 'b54;
						} else {
							v241 = 4294967295u32;
							break 'b54;
						}
					}
					'b62: {
						(((v227 as u64)) as *mut u32).write_unaligned(v241);
						v243 = a9.wrapping_add(4u64);
						if v85 {
							v245 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v178, a5, v175);
							v248 = v245;
							break 'b62;
						} else {
							v248 = 4294967295u32;
							break 'b62;
						}
					}
					(((v243 as u64)) as *mut u32).write_unaligned(v248);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			v232 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v233 = fla((cx.fp as u64).wrapping_add(14336), 4);
			v235 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let v: R<1> = splat(v235 as u32); for r in 0..1 { store_masked_u32((((cx.fp as u64).wrapping_add(14336)) as *mut u32).add(8 * r), v.0[r], v3.0[r]); } }
			(v251, v252, v253, v254) = (v3, 0u32, splat(0u32 as u32), splat(0u32 as u32));
			'l55: loop {
				'b65: {
					v255 = any(&v251);
					if v255 {
						v258 = clt_r(splat(v252 as u32), v106);
						v259 = and_r(v251, v258);
						v260 = any(&v259);
						if v260 {
							'b70: {
								v263 = add_r(splat(v252 as u32), a6);
								v264 = fla((cx.fp as u64).wrapping_add(15872), 4);
								{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { store_masked_u32((((cx.fp as u64).wrapping_add(15872)) as *mut u32).add(8 * r), v.0[r], v259.0[r]); } }
								v267 = clt_r(v263, v106);
								v268 = and_r(v259, v267);
								v269 = bic_r(v259, v267);
								v270 = any(&v268);
								if v270 {
									v273 = i829740c37c3ee256(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v268, splat64(a0 as u64), v86, v263);
									v276 = v273;
									break 'b70;
								} else {
									v276 = splat(v21 as u32);
									break 'b70;
								}
							}
							'b78: {
								v277 = bsl_r(v269, splat(4294967295u32 as u32), v276);
								v279 = cne_r(v277, splat(4294967295u32 as u32));
								v280 = and_r(v259, v279);
								v281 = bic_r(v259, v279);
								v282 = any(&v280);
								if v282 {
									v284 = iee1114eb0f353860(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v280, splat64(a0 as u64), a1, a2, v277, v264);
									v287 = v284;
									break 'b78;
								} else {
									v287 = splat(v29 as u32);
									break 'b78;
								}
							}
							'b86: {
								v288 = bsl_r(v281, splat((0i64 as i32) as u32), v287);
								v289 = fla((cx.fp as u64).wrapping_add(16640), 8);
								v290 = cne_r(v288, splat((0i64 as i32) as u32));
								v291 = v290;
								v292 = bic_r(v259, v291);
								v293 = bsl_r(v292, splat(0u32 as u32), splat(1u32 as u32));
								v294 = fla((cx.fp as u64).wrapping_add(16896), 8);
								i7fddeabf6fee5dfd(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v259, v293, a6, a7, a8);
								v296 = fla((cx.fp as u64).wrapping_add(22016), 8);
								cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v259, 8);
								cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v259, 8);
								v299 = fla((cx.fp as u64).wrapping_add(17152), 8);
								v303 = and_r(v290, ceq_r(v288, splat(v130 as u32)));
								v304 = bic_r(v259, v303);
								v305 = bsl_r(v304, splat(0u32 as u32), splat(1u32 as u32));
								v306 = fla((cx.fp as u64).wrapping_add(17408), 8);
								i7fddeabf6fee5dfd(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v259, v305, a6, a7, a8);
								cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v259, 8);
								cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v259, 8);
								v312 = and_r(v290, splat(if ((v232 != 4294967295u32)) { u32::MAX } else { 0 }));
								v313 = and_r(v259, v312);
								v314 = any(&v313);
								if v314 {
									'b90: {
										if v314 {
											v347 = a1.wrapping_add(32u64);
											v348 = (((v347 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v348)) {
												v321 = 0u32;
												'l95: loop {
													v322 = add_r(splat(v232 as u32), v253);
													v323 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v324 = add_r(v322, v323);
													v325 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
													v326 = i6f20f0e630588b82(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v313, a0, v325, v277);
													v327 = fla((cx.fp as u64).wrapping_add(25344), 80);
													ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v313, a0, v326);
													v329 = fla((cx.fp as u64).wrapping_add(37376), 80);
													cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v313, 80);
													v331 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v313, v327, v277, splat(v321 as u32));
													i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v313, a3, v324, v321, v331);
													if v314 {
														v354 = v321.wrapping_add(1u32);
														if v314 {
															v357 = (((v347 as u64)) as *const u32).read_unaligned();
															if ((v354 < v357)) {
																v321 = v354;
																continue 'l95;
															} else {
																break 'b90;
															}
														} else {
															break 'b90;
														}
													} else {
														break 'b90;
													}
												}
											} else {
												break 'b90;
											}
										} else {
											break 'b90;
										}
									}
									v334 = add_r(splat(v232 as u32), v253);
									v335 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v336 = add_r(v334, v335);
									v338 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v339 = mul_r(splat(4u32 as u32), v336);
									{ let i = words1(v339); stj_u32(v313, v288, |j| ((0u64.wrapping_add((v338 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ifacbefef0a687edc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v313, a3, v336, v288);
									break 'b86;
								} else {
									break 'b86;
								}
							}
							'b96: {
								v318 = and_r(v259, v303);
								v319 = any(&v318);
								if v319 {
									v363 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v364 = add_r(v254, v363);
									v365 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v367 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v368 = i6f20f0e630588b82(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v318, a0, v365, v277);
									v369 = fla((cx.fp as u64).wrapping_add(25344), 80);
									ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v318, a0, v368);
									v371 = fla((cx.fp as u64).wrapping_add(37376), 80);
									cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v318, 80);
									v373 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v318, v369, v277, splat(v367 as u32));
									v375 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v364));
									{ let i = words1(v375); stj_u64(v318, v373, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v381 = fla((cx.fp as u64).wrapping_add(16644), 8);
							v382 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v384 = bsl_r(v259, add_r(v253, v382), v253);
							v385 = fla((cx.fp as u64).wrapping_add(17156), 8);
							v386 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v388 = bsl_r(v259, add_r(v254, v386), v254);
							if v260 {
								v390 = v252.wrapping_add(a7);
								(v251, v252, v253, v254) = (v259, v390, v384, v388);
								continue 'l55;
							} else {
								(v393, v394, v395, v396, v397) = (v3, 0u32, splat(0u32 as u32), v384, v388);
								break 'b65;
							}
						} else {
							(v393, v394, v395, v396, v397) = (v3, 0u32, splat(0u32 as u32), v253, v254);
							break 'b65;
						}
					} else {
						(v393, v394, v395, v396, v397) = (v3, 0u32, splat(0u32 as u32), v253, v254);
						break 'b65;
					}
				}
				'l65: loop {
					'b73: {
						v398 = any(&v393);
						if v398 {
							v406 = clt_r(splat(v394 as u32), v113);
							v407 = and_r(v393, v406);
							v408 = any(&v407);
							if v408 {
								'b79: {
									v411 = fla((cx.fp as u64).wrapping_add(15616), 8);
									{ let i = words1(iota(0)); stj_u64(v407, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v413 = fla((cx.fp as u64).wrapping_add(15872), 4);
									v415 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v417 = if4d7f879815262d4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v407, splat64(a0 as u64), v96, splat64(v51 as u64), v415, add_r(splat(v394 as u32), a6), v411);
									{ let v: R<1> = v417; for r in 0..1 { store_masked_u32((((cx.fp as u64).wrapping_add(15872)) as *mut u32).add(8 * r), v.0[r], v407.0[r]); } }
									v419 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v420 = ceq_r(v419, splat((1i64 as i32) as u32));
									v422 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v423 = (v422 != 0u32);
									v424 = and_r(v420, splat(1));
									v427 = cne_r(v424, splat(((v423 as i32)) as u32));
									v428 = bic_r(v407, v427);
									v430 = bsl_r(v428, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
									v431 = v127;
									v432 = and_r(v407, v431);
									v433 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v436 = and_r(v127, cne_r(v433, splat((0i64 as i32) as u32)));
									v437 = and_r(v407, v436);
									v438 = bic_r(v407, v436);
									v439 = any(&v437);
									if v439 {
										v443 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v445 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v446 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										v448 = idba5e0aa8bdaccd1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v437, a0, v35, v443, v445, v446, v430, 0u64, 0u32, 0u64, 0u32, v130);
										v451 = v448;
										break 'b79;
									} else {
										v451 = splat(v21 as u32);
										break 'b79;
									}
								}
								'b87: {
									v453 = bsl_r(v438, splat(0u32 as u32), v451);
									v454 = fla((cx.fp as u64).wrapping_add(16640), 8);
									if v85 {
										v456 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
										v458 = bsl_r(v407, cne_r(v456, splat((0i64 as i32) as u32)), splat(if v85 { u32::MAX } else { 0 }));
										v461 = v458;
										break 'b87;
									} else {
										v461 = splat(if v85 { u32::MAX } else { 0 });
										break 'b87;
									}
								}
								'b97: {
									v462 = v461;
									v463 = bic_r(v407, v462);
									v464 = bsl_r(v463, splat(0u32 as u32), splat(1u32 as u32));
									v465 = fla((cx.fp as u64).wrapping_add(16896), 8);
									i7fddeabf6fee5dfd(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v407, v464, a6, a7, a8);
									v467 = fla((cx.fp as u64).wrapping_add(22016), 8);
									cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v407, 8);
									cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v407, 8);
									v470 = fla((cx.fp as u64).wrapping_add(17152), 8);
									v471 = v453;
									v472 = fla((cx.fp as u64).wrapping_add(17408), 8);
									i7fddeabf6fee5dfd(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v407, v471, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v407, 8);
									cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v407, 8);
									v476 = fla((cx.fp as u64).wrapping_add(17664), 8);
									v477 = v430;
									v480 = ceq_r(v477, splat(v130 as u32));
									v481 = bic_r(v407, v480);
									v482 = bsl_r(v481, splat(0u32 as u32), v471);
									v483 = fla((cx.fp as u64).wrapping_add(17920), 8);
									i7fddeabf6fee5dfd(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v407, v482, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(22016), &v407, 8);
									cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(17920), &v407, 8);
									if v85 {
										v488 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
										v490 = bsl_r(v407, cne_r(v488, splat((0i64 as i32) as u32)), splat(if v85 { u32::MAX } else { 0 }));
										v493 = v490;
										break 'b97;
									} else {
										v493 = splat(if v85 { u32::MAX } else { 0 });
										break 'b97;
									}
								}
								'b106: {
									v494 = v493;
									v495 = and_r(v407, v494);
									v496 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
									v499 = and_r(v493, cne_r(v496, splat(4294967295u32 as u32)));
									v500 = and_r(v407, v499);
									v501 = any(&v500);
									if v501 {
										v503 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
										v504 = add_r(v503, v395);
										v505 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v506 = add_r(v504, v505);
										v507 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v500, a5, v506, 0u32, v507);
										v509 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
										v510 = add_r(v509, v395);
										v511 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v512 = add_r(v510, v511);
										v513 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
										v515 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v516 = mul_r(splat(4u32 as u32), v512);
										{ let i = words1(v516); stj_u32(v500, v513, |j| ((0u64.wrapping_add((v515 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										ifacbefef0a687edc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v500, a5, v512, v513);
										break 'b106;
									} else {
										break 'b106;
									}
								}
								'b113: {
									v526 = cne_r(v471, splat(0u32 as u32));
									v527 = and_r(v407, v526);
									v528 = any(&v527);
									if v528 {
										'b114: {
											v531 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v533 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v534 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
											if ((v232 != 4294967295u32)) {
												v553 = a3;
												break 'b114;
											} else {
												v553 = 0u64;
												break 'b114;
											}
										}
										v554 = add_r(splat(v232 as u32), v396);
										v555 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v556 = add_r(v554, v555);
										v557 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
										v559 = i0c3610c32855d2d4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v527, a0, v35, v531, v533, v534, v477, v553, v556, a4, add_r(v397, v557), v130);
										break 'b113;
									} else {
										break 'b113;
									}
								}
								v538 = fla((cx.fp as u64).wrapping_add(16644), 8);
								v539 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v541 = bsl_r(v407, add_r(v395, v539), v395);
								v542 = fla((cx.fp as u64).wrapping_add(17156), 8);
								v543 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v545 = bsl_r(v407, add_r(v396, v543), v396);
								v546 = fla((cx.fp as u64).wrapping_add(17668), 8);
								v547 = ld_u32(((cx.fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
								v549 = bsl_r(v407, add_r(v397, v547), v397);
								if v408 {
									v561 = v394.wrapping_add(a7);
									(v393, v394, v395, v396, v397) = (v407, v561, v541, v545, v549);
									continue 'l65;
								} else {
									v400 = v549;
									break 'b73;
								}
							} else {
								v400 = v397;
								break 'b73;
							}
						} else {
							v400 = v397;
							break 'b73;
						}
					}
					v402 = (words1(v400)[first(&v3) & 7] as u32);
					v403 = ifeb77bcc9001d7f5(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a4, v402, a6, a7, a8);
					return ;
				}
			}
		}
	}
}

/// `merge_enc`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c6ffe281ea00e53(cx: Cx) {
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
	i2ebbec7757306e2a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `blooms_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c85f44953c445eb(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v20: u32;
	let mut v17: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v7 = a0.wrapping_add(24u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v17 = (((a0.wrapping_add(((64u32.wrapping_add(v11.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v17 == 16u32)) {
						v26 = 1u32;
						break 'b7;
					} else {
						v26 = 0u32;
						break 'b7;
					}
				}
				v27 = v12.wrapping_add(v26);
				v28 = any(&v1);
				if v28 {
					v30 = v11.wrapping_add(1u32);
					if v28 {
						v33 = (((v7 as u64)) as *const u32).read_unaligned();
						if ((v30 < v33)) {
							(v11, v12) = (v30, v27);
							continue 'l3;
						} else {
							v20 = v27;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v20 = 0u32;
			break 'b4;
		}
	}
	return v20;
}

/// `member_kills_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c8e1d5105a55b3e(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v12: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v23: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v8 {
			v16 = v10.wrapping_sub(v12);
			v23 = v16;
			break 'b3;
		} else {
			v18 = i7cd30643281a2aba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v14);
			v20 = (((v14.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = v18.wrapping_sub(v20);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `wv_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ca5d5eb101e769f(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: u64, a4: u64) {
	let mut v1: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v51: R<2>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	v1 = k;
	v16 = fla((cx.fp as u64).wrapping_add(6656), 176);
	v17 = mul_r(splat(8u32 as u32), a2);
	v20 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(1u32 as u32))));
	v23 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v20), 1);
	v25 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<1, 2>(v23)));
	v28 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(4u32 as u32))));
	v31 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v28), 1);
	v34 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(2u32 as u32))));
	v37 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v34), 1);
	v39 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<1, 2>(v37)));
	v42 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(6u32 as u32))));
	v45 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v42), 1);
	v48 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(7u32 as u32))));
	v51 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v48), 1);
	v54 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(3u32 as u32))));
	v57 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v54), 1);
	v59 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<1, 2>(v57)));
	v60 = fla((cx.fp as u64).wrapping_add(25344), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v25, v31), |j| (((cx.fp as u64).wrapping_add(25344)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(25352), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v39, v45), |j| (((cx.fp as u64).wrapping_add(25352)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v68 = fla((cx.fp as u64).wrapping_add(25360), 176);
	{ let i = words1(iota(0)); stj_u64(v1, v59, |j| (((cx.fp as u64).wrapping_add(25360)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v70 = fla((cx.fp as u64).wrapping_add(25368), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(25368)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v72 = fla((cx.fp as u64).wrapping_add(25376), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(25376)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v74 = ld_u64(((cx.fp as u64).wrapping_add(25352)) as *const u8, iota(0), 176);
	i02499b24c0ed6850(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v1, v74, v51, add64(v60, splat64(40u64 as u64)));
	v77 = fla((cx.fp as u64).wrapping_add(31232), 176);
	cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(25344), &v1, 176);
	v79 = fla((cx.fp as u64).wrapping_add(12288), 176);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(31232), &v1, 176);
	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(12288), &v1, 176);
	v82 = fla((cx.fp as u64).wrapping_add(6688), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(6688)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v84 = fla((cx.fp as u64).wrapping_add(17920), 176);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(6656), &v1, 176);
	return ;
}

/// `rel_end`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cd30643281a2aba(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `pl_init`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d1ad2eed7de2920(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v2: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v52: u32;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v87: R<1>;
	let mut v91: bool;
	let mut v93: u32;
	v2 = k;
	v23 = add_r(a1, splat(0u32 as u32));
	{ let i = words1(v23); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v27 = add_r(a1, splat(8u32 as u32));
	{ let i = words1(v27); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v31 = add_r(a1, splat(408u32 as u32));
	{ let i = words1(v31); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v35 = add_r(a1, splat(16u32 as u32));
	{ let i = words1(v35); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v39 = add_r(a1, splat(20u32 as u32));
	{ let i = words1(v39); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v43 = add_r(a1, splat(416u32 as u32));
	{ let i = words1(v43); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v47 = add_r(a1, splat(420u32 as u32));
	{ let i = words1(v47); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v52 = 0u32;
	'l1: loop {
		v54 = add_r(add_r(a1, splat(24u32 as u32)), splat(v52 as u32));
		v56 = add64(splat64(a0 as u64), cat_w(v54, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v54); stj_u8(v2, splat(((v52 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v60 = add_r(add_r(a1, splat(88u32 as u32)), splat(v52 as u32));
		{ let i = words1(v60); stj_u8(v2, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v64 = add_r(a1, splat(152u32 as u32));
		v65 = 4u32.wrapping_mul(v52);
		v66 = add_r(v64, splat(v65 as u32));
		{ let i = words1(v66); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v71 = add_r(add_r(a1, splat(424u32 as u32)), splat(v65 as u32));
		{ let i = words1(v71); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v76 = add_r(add_r(a1, splat(680u32 as u32)), splat(v65 as u32));
		{ let i = words1(v76); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v80 = add_r(a1, splat(936u32 as u32));
		v81 = 8u32.wrapping_mul(v52);
		v82 = add_r(v80, splat(v81 as u32));
		{ let i = words1(v82); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v87 = add_r(add_r(a1, splat(1448u32 as u32)), splat(v65 as u32));
		{ let i = words1(v87); stj_u32(v2, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v91 = any(&v2);
		if v91 {
			v93 = v52.wrapping_add(1u32);
			if v91 {
				if ((v93 < 64u32)) {
					v52 = v93;
					continue 'l1;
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

/// `wv_xprobe`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d3fd9ef51ff7be7(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v107: R<2>;
	let mut v111: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v103: u32;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	v2 = k;
	(v15, v16, v17, v18, v19, v20, v21) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v22 = any(&v15);
			if v22 {
				v38 = lda_u64(add64(a0, splat64(176u64 as u64)), v15);
				v42 = lda_u32(add64(v38, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v15);
				v43 = clt_r(splat(v16 as u32), v42);
				v46 = and_r(v43, clt_r(v17, splat(2u32 as u32)));
				v47 = and_r(v15, v46);
				v48 = any(&v47);
				if v48 {
					'b11: {
						v52 = lda_u64(add64(a0, splat64(184u64 as u64)), v47);
						v53 = i992161e2b8aa0bb2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v47, v52, a2, splat(v16 as u32));
						v54 = ceq_r(v53, splat(4294967295u32 as u32));
						v55 = v54;
						v56 = bic_r(v47, v55);
						v57 = any(&v56);
						if v57 {
							v60 = ibad0752c71655133(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v56, a0, a1, v16);
							v62 = bsl_r(v56, ceq_r(v60, R([vdupq_n_u32(0); 1])), v54);
							v65 = v62;
							break 'b11;
						} else {
							v65 = v54;
							break 'b11;
						}
					}
					'b17: {
						v66 = v65;
						v67 = and_r(v47, v66);
						v68 = bic_r(v47, v67);
						v69 = any(&v68);
						if v69 {
							'b18: {
								v72 = ceq_r(v17, splat(0u32 as u32));
								v73 = and_r(v68, v72);
								v74 = bic_r(v68, v72);
								v75 = any(&v73);
								if v75 {
									v84 = bsl_r(v73, v53, v18);
									v85 = i0576aed556c8adcc(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v73, a0, a1, v16);
									v86 = bsl_w(v73, v85, v19);
									(v89, v90) = (v84, v86);
									break 'b18;
								} else {
									(v89, v90) = (v18, v19);
									break 'b18;
								}
							}
							'b23: {
								v91 = any(&v74);
								if v91 {
									v93 = bsl_r(v74, v53, v20);
									v94 = i0576aed556c8adcc(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v74, a0, a1, v16);
									v95 = bsl_w(v74, v94, v21);
									(v98, v99) = (v93, v95);
									break 'b23;
								} else {
									(v98, v99) = (v20, v21);
									break 'b23;
								}
							}
							v101 = bsl_r(v68, add_r(v17, splat(1u32 as u32)), v17);
							(v78, v79, v80, v81, v82) = (v101, v89, v90, v98, v99);
							break 'b17;
						} else {
							(v78, v79, v80, v81, v82) = (v17, v18, v19, v20, v21);
							break 'b17;
						}
					}
					if v48 {
						v103 = v16.wrapping_add(1u32);
						(v15, v16, v17, v18, v19, v20, v21) = (v47, v103, v78, v79, v80, v81, v82);
						continue 'l1;
					} else {
						(v24, v25, v26, v27, v28) = (v78, v79, v81, v80, v82);
						break 'b6;
					}
				} else {
					(v24, v25, v26, v27, v28) = (v17, v18, v20, v19, v21);
					break 'b6;
				}
			} else {
				(v24, v25, v26, v27, v28) = (v17, v18, v20, v19, v21);
				break 'b6;
			}
		}
		'b12: {
			v29 = fla((cx.fp as u64).wrapping_add(11264), 368);
			v30 = fla((cx.fp as u64).wrapping_add(23040), 368);
			v31 = (l64(a0)[first(&v2) & 7] as u64);
			v33 = eq64(a0, splat64(v31 as u64));
			v34 = bic_r(v2, v33);
			v35 = any(&v34);
			if v35 {
				i6951f81a3737cc38(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v2, a0, a3);
				v107 = fla((cx.fp as u64).wrapping_add(64512), 368);
				cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(64512), &v2, 368);
				break 'b12;
			} else {
				i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v2, v31, a3);
				v111 = fla((cx.fp as u64).wrapping_add(64512), 368);
				cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(64512), &v2, 368);
				break 'b12;
			}
		}
		cpyb((cx.fp as u64).wrapping_add(11264), (cx.fp as u64).wrapping_add(23040), &v2, 368);
		v115 = fla((cx.fp as u64).wrapping_add(11568), 368);
		{ let i = words1(iota(0)); stj_u32(v2, v24, |j| (((cx.fp as u64).wrapping_add(11568)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v117 = fla((cx.fp as u64).wrapping_add(11544), 368);
		v118 = cat_w(v25, R([vdupq_n_u32(0); 1]));
		{ let i = words1(iota(0)); stj_u64(v2, orr_r(v118, shl64(cat_w(v26, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(11544)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v123 = fla((cx.fp as u64).wrapping_add(11528), 368);
		{ let i = words1(iota(0)); stj_u64(v2, v27, |j| (((cx.fp as u64).wrapping_add(11528)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v125 = fla((cx.fp as u64).wrapping_add(11536), 368);
		{ let i = words1(iota(0)); stj_u64(v2, v28, |j| (((cx.fp as u64).wrapping_add(11536)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v127 = fla((cx.fp as u64).wrapping_add(34816), 368);
		cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(11264), &v2, 368);
		return ;
	}
}

/// `chains_place_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d427ee8eb266473(cx: Cx) {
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
	i26849ad8716d2b0b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `kill_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d6963baa0c9fd67(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = lda_u64(a0, v0);
			v14 = add64(a0, splat64(8u64 as u64));
			v15 = lda_u32(v14, v0);
			v16 = mul_r(splat(4u32 as u32), a1);
			v20 = lda_u32(add64(v13, cat_w(add_r(v15, v16), R([vdupq_n_u32(0); 1]))), v0);
			v21 = lda_u64(a0, v0);
			v22 = lda_u32(v14, v0);
			v23 = mul_r(splat(4u32 as u32), a2);
			v27 = lda_u32(add64(v21, cat_w(add_r(v22, v23), R([vdupq_n_u32(0); 1]))), v0);
			v29 = cne_r(v20, v27);
			v30 = and_r(v0, v29);
			v31 = clt_r(v20, v27);
			v32 = bic_r(v0, v30);
			v33 = any(&v32);
			if v33 {
				v39 = lda_u64(a0, v32);
				v40 = add64(a0, splat64(12u64 as u64));
				v41 = lda_u32(v40, v32);
				v45 = lda_u32(add64(v39, cat_w(add_r(v41, v16), R([vdupq_n_u32(0); 1]))), v32);
				v46 = lda_u64(a0, v32);
				v47 = lda_u32(v40, v32);
				v51 = lda_u32(add64(v46, cat_w(add_r(v47, v23), R([vdupq_n_u32(0); 1]))), v32);
				v53 = cne_r(v45, v51);
				v54 = and_r(v32, v53);
				v56 = bsl_r(v54, clt_r(v45, v51), v31);
				v57 = orr_r(v30, v54);
				v58 = bic_r(v32, v57);
				v60 = bsl_r(v58, clt_r(a1, a2), v56);
				v37 = v60;
				break 'b5;
			} else {
				v37 = v31;
				break 'b5;
			}
		} else {
			v35 = i02dd7dc3aa4626dc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `wave_retract_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d6b1518532822f1(cx: Cx) {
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
	iff324851cead1553(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

