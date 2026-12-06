//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `chains_names_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1a232c22b814171d(cx: Cx) {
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
	i13f251fb59475b4c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `tr_spec`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1a5a4f341866adb9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let mut v6: R<2>;
	let mut v12: R<2>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: bool;
	let mut v36: u32;
	let mut v49: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v100: u32;
	let mut v102: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v112: u32;
	let mut v91: u32;
	let mut v83: u32;
	let mut v81: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v118: u32;
	let mut v119: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v129: bool;
	let mut v145: u32;
	let mut v506: u32;
	let mut v516: u32;
	let mut v136: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v142: u32;
	let mut v208: R<2>;
	let mut v209: u32;
	let mut v210: u32;
	let mut v211: u32;
	let mut v212: bool;
	let mut v527: u32;
	let mut v152: u32;
	let mut v216: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v159: u32;
	let mut v160: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v537: u32;
	let mut v545: u32;
	let mut v197: u32;
	let mut v165: u32;
	let mut v166: u32;
	let mut v171: u32;
	let mut v229: u32;
	let mut v169: u32;
	let mut v223: u32;
	let mut v224: u32;
	let mut v230: bool;
	let mut v176: u32;
	let mut v227: u32;
	let mut v257: bool;
	let mut v254: bool;
	let mut v238: u32;
	let mut v260: bool;
	let mut v263: bool;
	let mut v247: u32;
	let mut v248: u32;
	let mut v249: bool;
	let mut v308: bool;
	let mut v302: u8;
	let mut v303: u32;
	let mut v305: bool;
	let mut v267: bool;
	let mut v268: u32;
	let mut v274: u8;
	let mut v276: bool;
	let mut v277: u32;
	let mut v322: bool;
	let mut v320: bool;
	let mut v326: bool;
	let mut v329: bool;
	let mut v279: u32;
	let mut v283: bool;
	let mut v310: u32;
	let mut v311: bool;
	let mut v286: bool;
	let mut v289: bool;
	let mut v313: u32;
	let mut v316: u32;
	let mut v318: bool;
	let mut v336: u32;
	let mut v338: bool;
	let mut v341: bool;
	let mut v429: bool;
	let mut v353: bool;
	let mut v350: bool;
	let mut v437: u32;
	let mut v445: u32;
	let mut v356: bool;
	let mut v359: bool;
	let mut v392: bool;
	let mut v455: u32;
	let mut v456: u32;
	let mut v343: u32;
	let mut v344: u32;
	let mut v345: bool;
	let mut v402: u8;
	let mut v403: u32;
	let mut v405: bool;
	let mut v408: u32;
	let mut v468: u32;
	let mut v495: u64;
	let mut v363: bool;
	let mut v364: u32;
	let mut v371: u8;
	let mut v373: bool;
	let mut v374: u32;
	let mut v411: bool;
	let mut v474: u64;
	let mut v477: u32;
	let mut v502: u32;
	let mut v415: bool;
	let mut v418: bool;
	let mut v480: u32;
	let mut v376: u32;
	let mut v380: bool;
	let mut v383: bool;
	let mut v386: bool;
	v6 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v23 = false;
	v26 = 0u32;
	'l1: loop {
		'b6: {
			v27 = (v26 as u64);
			v28 = a3.wrapping_add(v27);
			v30 = (((a0.wrapping_add(v27) as u64)) as *const u32).read_unaligned();
			(((v28 as u64)) as *mut u32).write_unaligned(v30);
			v32 = any(&v6);
			if v32 {
				v36 = v26.wrapping_add(4u32);
				if v32 {
					if ((v36 < 128u32)) {
						v26 = v36;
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
		'b11: {
			if ((a2 == 0u32)) {
				v49 = true;
				break 'b11;
			} else {
				'b15: {
					v46 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v46)) {
						(v51, v52) = (0u32, 0u32);
						'l14: loop {
							'b20: {
								v54 = 64u32.wrapping_add(v51.wrapping_mul(16u32));
								v57 = (((a0.wrapping_add(((v54 as u64))) as u64)) as *const u32).read_unaligned();
								if ((((v57 & 1u32)) != 0u32)) {
									v65 = v52;
									break 'b20;
								} else {
									v69 = 0u32;
									'l21: loop {
										'b33: {
											v74 = a3.wrapping_add(((64u32.wrapping_add(v52.wrapping_mul(16u32)).wrapping_add(v69) as u64)));
											v78 = (((a0.wrapping_add(((v54.wrapping_add(v69) as u64))) as u64)) as *const u32).read_unaligned();
											(((v74 as u64)) as *mut u32).write_unaligned(v78);
											if v32 {
												v83 = v69.wrapping_add(4u32);
												if v32 {
													if ((v83 < 16u32)) {
														v69 = v83;
														continue 'l21;
													} else {
														break 'b33;
													}
												} else {
													break 'b33;
												}
											} else {
												break 'b33;
											}
										}
										v81 = v52.wrapping_add(1u32);
										v65 = v81;
										break 'b20;
									}
								}
							}
							if v32 {
								v91 = v51.wrapping_add(1u32);
								if v32 {
									if ((v91 < v46)) {
										(v51, v52) = (v91, v65);
										continue 'l14;
									} else {
										v61 = v65;
										break 'b15;
									}
								} else {
									v61 = v65;
									break 'b15;
								}
							} else {
								v61 = v65;
								break 'b15;
							}
						}
					} else {
						v61 = 0u32;
						break 'b15;
					}
				}
				if v32 {
					'b28: {
						v100 = (((a1.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
						v102 = (((a1.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
						v104 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v106 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((v106 != 0u32)) {
							v112 = 1u32;
							break 'b28;
						} else {
							v112 = 0u32;
							break 'b28;
						}
					}
					'b41: {
						if v32 {
							(v114, v115, v116) = (16u32, v61, true);
							'l40: loop {
								'b47: {
									if v32 {
										(v123, v124, v125, v126, v127, v128) = (v6, v12, 0u32, 0u32, v115, v116);
										'l46: loop {
											'b59: {
												v129 = any(&v123);
												if v129 {
													if ((0u32 < v102)) {
														(v136, v137) = (0u32, 4294967295u32);
														'l63: loop {
															'b77: {
																v139 = v100.wrapping_add(8u32.wrapping_mul(v136));
																v142 = (((a1.wrapping_add(((v139 as u64))) as u64)) as *const u32).read_unaligned();
																if ((v142 != a2)) {
																	v152 = v137;
																	break 'b77;
																} else {
																	if v129 {
																		'b101: {
																			v159 = (((a1.wrapping_add(((v139.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v160 = v159.wrapping_shr(16u32 as u32);
																			if v129 {
																				(v165, v166) = (0u32, 0u32);
																				'l100: loop {
																					v169 = v166.wrapping_add(((v160.wrapping_shr(v165 as u32) & 1u32)));
																					if v129 {
																						v176 = v165.wrapping_add(1u32);
																						if v129 {
																							if ((v176 < 32u32)) {
																								(v165, v166) = (v176, v169);
																								continue 'l100;
																							} else {
																								v171 = v169;
																								break 'b101;
																							}
																						} else {
																							v171 = v169;
																							break 'b101;
																						}
																					} else {
																						v171 = v169;
																						break 'b101;
																					}
																				}
																			} else {
																				v171 = 0u32;
																				break 'b101;
																			}
																		}
																		if ((v171 == v114)) {
																			'b129: {
																				if ((v125 == 0u32)) {
																					break 'b129;
																				} else {
																					if ((v160 > v126)) {
																						break 'b129;
																					} else {
																						v152 = v137;
																						break 'b77;
																					}
																				}
																			}
																			if ((v137 == 4294967295u32)) {
																				v152 = v160;
																				break 'b77;
																			} else {
																				if ((v160 < v137)) {
																					v152 = v160;
																					break 'b77;
																				} else {
																					v152 = v137;
																					break 'b77;
																				}
																			}
																		} else {
																			v152 = v137;
																			break 'b77;
																		}
																	} else {
																		v152 = v137;
																		break 'b77;
																	}
																}
															}
															if v129 {
																v197 = v136.wrapping_add(1u32);
																if v129 {
																	if ((v197 < v102)) {
																		(v136, v137) = (v197, v152);
																		continue 'l63;
																	} else {
																		v145 = v152;
																		break 'b59;
																	}
																} else {
																	v145 = v152;
																	break 'b59;
																}
															} else {
																v145 = v152;
																break 'b59;
															}
														}
													} else {
														v145 = 4294967295u32;
														break 'b59;
													}
												} else {
													v145 = 4294967295u32;
													break 'b59;
												}
											}
											'b74: {
												if v129 {
													if ((v145 == 4294967295u32)) {
														v216 = orr_r(v124, v123);
														(v208, v209, v210, v211, v212) = (v216, v125, v126, v127, v128);
														break 'b74;
													} else {
														if v129 {
															'b104: {
																v219 = if any(&v123) { 1u32 } else { v125 };
																v220 = if any(&v123) { v145 } else { v126 };
																if v129 {
																	if ((0u32.wrapping_add(v112) < v104)) {
																		(v223, v224) = (0u32, v112);
																		'l115: loop {
																			v227 = v224.wrapping_add(((v145.wrapping_shr(v223 as u32) & 1u32)));
																			if v129 {
																				v238 = v223.wrapping_add(1u32);
																				if v129 {
																					if ((v238.wrapping_add(v112) < v104)) {
																						(v223, v224) = (v238, v227);
																						continue 'l115;
																					} else {
																						v229 = v227;
																						break 'b104;
																					}
																				} else {
																					v229 = v227;
																					break 'b104;
																				}
																			} else {
																				v229 = v227;
																				break 'b104;
																			}
																		}
																	} else {
																		v229 = v112;
																		break 'b104;
																	}
																} else {
																	v229 = v112;
																	break 'b104;
																}
															}
															'b126: {
																v230 = (v229 <= v104);
																if v129 {
																	'b134: {
																		v257 = (0u32.wrapping_add(v112) < v104);
																		if v257 {
																			v260 = if any(&v123) { v230 } else { v257 };
																			v263 = v260;
																			break 'b134;
																		} else {
																			v263 = v257;
																			break 'b134;
																		}
																	}
																	if v263 {
																		(v247, v248, v249) = (0u32, 0u32, v230);
																		'l147: loop {
																			'b155: {
																				if ((((v145.wrapping_shr(v247 as u32) & 1u32)) == 0u32)) {
																					(v267, v268) = (v249, v248);
																					break 'b155;
																				} else {
																					v274 = (((a3.wrapping_add(((48u32.wrapping_add(v248) as u64))) as u64)) as *const u8).read_unaligned();
																					v276 = (((v274 as u32)) == v247);
																					v277 = v248.wrapping_add(1u32);
																					(v267, v268) = (v276, v277);
																					break 'b155;
																				}
																			}
																			if v129 {
																				v279 = v247.wrapping_add(1u32);
																				if v129 {
																					'b175: {
																						v283 = (v279.wrapping_add(v112) < v104);
																						if v283 {
																							v286 = if any(&v123) { v267 } else { v283 };
																							v289 = v286;
																							break 'b175;
																						} else {
																							v289 = v283;
																							break 'b175;
																						}
																					}
																					if v289 {
																						(v247, v248, v249) = (v279, v268, v267);
																						continue 'l147;
																					} else {
																						v254 = v267;
																						break 'b126;
																					}
																				} else {
																					v254 = v267;
																					break 'b126;
																				}
																			} else {
																				v254 = v267;
																				break 'b126;
																			}
																		}
																	} else {
																		v254 = v230;
																		break 'b126;
																	}
																} else {
																	v254 = v230;
																	break 'b126;
																}
															}
															if v129 {
																'b150: {
																	if v254 {
																		if ((v112 != 0u32)) {
																			v302 = (((a3.wrapping_add(((48u32.wrapping_add(v229).wrapping_sub(1u32) as u64))) as u64)) as *const u8).read_unaligned();
																			v303 = (v302 as u32);
																			v305 = (v303 == v104.wrapping_sub(1u32));
																			v308 = v305;
																			break 'b150;
																		} else {
																			v308 = v254;
																			break 'b150;
																		}
																	} else {
																		v308 = v254;
																		break 'b150;
																	}
																}
																'b158: {
																	if v129 {
																		'b161: {
																			v322 = (0u32 < v127);
																			if v322 {
																				v326 = if any(&v123) { ((!v308)) } else { v322 };
																				v329 = v326;
																				break 'b161;
																			} else {
																				v329 = v322;
																				break 'b161;
																			}
																		}
																		if v329 {
																			(v310, v311) = (0u32, v308);
																			'l172: loop {
																				'b182: {
																					v313 = 64u32.wrapping_add(v310.wrapping_mul(16u32));
																					v316 = (((a3.wrapping_add(((v313 as u64))) as u64)) as *const u32).read_unaligned();
																					v318 = (((v316 & 1u32)) != 0u32);
																					if v318 {
																						v336 = (((a3.wrapping_add(((v313.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v338 = if any(&v123) { ((v336 >= v229)) } else { v318 };
																						v341 = v338;
																						break 'b182;
																					} else {
																						v341 = v318;
																						break 'b182;
																					}
																				}
																				'b192: {
																					if v129 {
																						'b195: {
																							v353 = (0u32.wrapping_add(v112) < v104);
																							if v353 {
																								v356 = if any(&v123) { v341 } else { v353 };
																								v359 = v356;
																								break 'b195;
																							} else {
																								v359 = v353;
																								break 'b195;
																							}
																						}
																						if v359 {
																							(v343, v344, v345) = (0u32, 0u32, v341);
																							'l209: loop {
																								'b226: {
																									if ((((v145.wrapping_shr(v343 as u32) & 1u32)) == 0u32)) {
																										(v363, v364) = (v345, v344);
																										break 'b226;
																									} else {
																										v371 = (((a3.wrapping_add(((v313.wrapping_add(8u32).wrapping_add(v344) as u64))) as u64)) as *const u8).read_unaligned();
																										v373 = (((v371 as u32)) == v343);
																										v374 = v344.wrapping_add(1u32);
																										(v363, v364) = (v373, v374);
																										break 'b226;
																									}
																								}
																								if v129 {
																									v376 = v343.wrapping_add(1u32);
																									if v129 {
																										'b244: {
																											v380 = (v376.wrapping_add(v112) < v104);
																											if v380 {
																												v383 = if any(&v123) { v363 } else { v380 };
																												v386 = v383;
																												break 'b244;
																											} else {
																												v386 = v380;
																												break 'b244;
																											}
																										}
																										if v386 {
																											(v343, v344, v345) = (v376, v364, v363);
																											continue 'l209;
																										} else {
																											v350 = v363;
																											break 'b192;
																										}
																									} else {
																										v350 = v363;
																										break 'b192;
																									}
																								} else {
																									v350 = v363;
																									break 'b192;
																								}
																							}
																						} else {
																							v350 = v341;
																							break 'b192;
																						}
																					} else {
																						v350 = v341;
																						break 'b192;
																					}
																				}
																				'b205: {
																					if v129 {
																						if v350 {
																							if ((v112 != 0u32)) {
																								v402 = (((a3.wrapping_add(((v313.wrapping_add(8u32).wrapping_add(v229).wrapping_sub(1u32) as u64))) as u64)) as *const u8).read_unaligned();
																								v403 = (v402 as u32);
																								v405 = (v403 == v104.wrapping_sub(1u32));
																								v392 = v405;
																								break 'b205;
																							} else {
																								v392 = v350;
																								break 'b205;
																							}
																						} else {
																							v392 = v350;
																							break 'b205;
																						}
																					} else {
																						v392 = v311;
																						break 'b205;
																					}
																				}
																				if v129 {
																					v408 = v310.wrapping_add(1u32);
																					if v129 {
																						'b233: {
																							v411 = (v408 < v127);
																							if v411 {
																								v415 = if any(&v123) { ((!v392)) } else { v411 };
																								v418 = v415;
																								break 'b233;
																							} else {
																								v418 = v411;
																								break 'b233;
																							}
																						}
																						if v418 {
																							(v310, v311) = (v408, v392);
																							continue 'l172;
																						} else {
																							v320 = v392;
																							break 'b158;
																						}
																					} else {
																						v320 = v392;
																						break 'b158;
																					}
																				} else {
																					v320 = v392;
																					break 'b158;
																				}
																			}
																		} else {
																			v320 = v308;
																			break 'b158;
																		}
																	} else {
																		v320 = v308;
																		break 'b158;
																	}
																}
																if v129 {
																	if v320 {
																		(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																		break 'b74;
																	} else {
																		if v129 {
																			'b183: {
																				if ((v127 == 4u32)) {
																					break 'b183;
																				} else {
																					if ((v229 > 8u32)) {
																						break 'b183;
																					} else {
																						if v129 {
																							'b200: {
																								v437 = 64u32.wrapping_add(v127.wrapping_mul(16u32));
																								(((a3.wrapping_add(((v437 as u64))) as u64)) as *mut u32).write_unaligned(1u32);
																								(((a3.wrapping_add(((v437.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v229);
																								v445 = v437.wrapping_add(8u32);
																								(((a3.wrapping_add(((v445 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																								(((a3.wrapping_add(((v437.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																								if v129 {
																									if ((0u32.wrapping_add(v112) < v104)) {
																										(v455, v456) = (0u32, 0u32);
																										'l206: loop {
																											'b222: {
																												if ((((v145.wrapping_shr(v455 as u32) & 1u32)) == 0u32)) {
																													v468 = v456;
																													break 'b222;
																												} else {
																													if v129 {
																														v474 = a3.wrapping_add(((v445.wrapping_add(v456) as u64)));
																														(((v474 as u64)) as *mut u8).write_unaligned(((v455 as u8)));
																														v477 = v456.wrapping_add(1u32);
																														v468 = v477;
																														break 'b222;
																													} else {
																														v468 = v456;
																														break 'b222;
																													}
																												}
																											}
																											if v129 {
																												v480 = v455.wrapping_add(1u32);
																												if v129 {
																													if ((v480.wrapping_add(v112) < v104)) {
																														(v455, v456) = (v480, v468);
																														continue 'l206;
																													} else {
																														break 'b200;
																													}
																												} else {
																													break 'b200;
																												}
																											} else {
																												break 'b200;
																											}
																										}
																									} else {
																										break 'b200;
																									}
																								} else {
																									break 'b200;
																								}
																							}
																							if v129 {
																								'b225: {
																									if ((v112 != 0u32)) {
																										v495 = a3.wrapping_add(((v445.wrapping_add(v229).wrapping_sub(1u32) as u64)));
																										(((v495 as u64)) as *mut u8).write_unaligned(((v104.wrapping_sub(1u32) as u8)));
																										break 'b225;
																									} else {
																										break 'b225;
																									}
																								}
																								v502 = if any(&v123) { v127.wrapping_add(1u32) } else { v127 };
																								(v208, v209, v210, v211, v212) = (v124, v219, v220, v502, v128);
																								break 'b74;
																							} else {
																								(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																								break 'b74;
																							}
																						} else {
																							(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																							break 'b74;
																						}
																					}
																				}
																			}
																			v429 = if any(&v123) { false } else { v128 };
																			(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v429);
																			break 'b74;
																		} else {
																			(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																			break 'b74;
																		}
																	}
																} else {
																	(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																	break 'b74;
																}
															} else {
																(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																break 'b74;
															}
														} else {
															(v208, v209, v210, v211, v212) = (v124, v125, v126, v127, v128);
															break 'b74;
														}
													}
												} else {
													(v208, v209, v210, v211, v212) = (v124, v125, v126, v127, v128);
													break 'b74;
												}
											}
											v213 = bic_r(v123, v208);
											v214 = any(&v213);
											if v214 {
												(v123, v124, v125, v126, v127, v128) = (v213, v208, v209, v210, v211, v212);
												continue 'l46;
											} else {
												(v131, v132) = (v211, v212);
												break 'b47;
											}
										}
									} else {
										(v131, v132) = (v115, v116);
										break 'b47;
									}
								}
								if v32 {
									v506 = v114.wrapping_sub(1u32);
									if v32 {
										if ((v506 >= 1u32)) {
											(v114, v115, v116) = (v506, v131, v132);
											continue 'l40;
										} else {
											(v118, v119) = (v131, v132);
											break 'b41;
										}
									} else {
										(v118, v119) = (v131, v132);
										break 'b41;
									}
								} else {
									(v118, v119) = (v131, v132);
									break 'b41;
								}
							}
						} else {
							(v118, v119) = (v61, true);
							break 'b41;
						}
					}
					if v32 {
						'b56: {
							if v32 {
								if ((v118 < 4u32)) {
									v516 = v118;
									'l62: loop {
										'b76: {
											if v32 {
												v527 = 0u32;
												'l75: loop {
													(((a3.wrapping_add(((64u32.wrapping_add(v516.wrapping_mul(16u32)).wrapping_add(v527) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													if v32 {
														v537 = v527.wrapping_add(4u32);
														if v32 {
															if ((v537 < 16u32)) {
																v527 = v537;
																continue 'l75;
															} else {
																break 'b76;
															}
														} else {
															break 'b76;
														}
													} else {
														break 'b76;
													}
												}
											} else {
												break 'b76;
											}
										}
										if v32 {
											v545 = v516.wrapping_add(1u32);
											if v32 {
												if ((v545 < 4u32)) {
													v516 = v545;
													continue 'l62;
												} else {
													break 'b56;
												}
											} else {
												break 'b56;
											}
										} else {
											break 'b56;
										}
									}
								} else {
									break 'b56;
								}
							} else {
								break 'b56;
							}
						}
						(((a3.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v118);
						v49 = v119;
						break 'b11;
					} else {
						v49 = v23;
						break 'b11;
					}
				} else {
					v49 = v23;
					break 'b11;
				}
			}
		}
		return v49;
	}
}

/// `wave_semi_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1a68c9d59afa934b(cx: Cx) {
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
	ie644b621ca05c9b5(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1a7723451497073f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i729c76c183c5c717(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i7b49d0fa752d2bfe(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i4cb1fe2ff383ad77(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `ic_data`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1ad73666598345c5(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<2>;
	let mut v22: R<4>;
	let mut v26: R<4>;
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
			v22 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i15cd18e2f38668d2(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `wave_filter_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1aebadba82b8e393(cx: Cx) {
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
	i481daac78166b655(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `sk_register`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1b1a43db55a54be8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u8;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: u8;
	let mut v15: u64;
	let mut v22: u32;
	let mut v27: u8;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: u8;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u8;
	(v12, v13, v14) = (32u32, v5, v10);
	'l1: loop {
		'b4: {
			v15 = a0.wrapping_add(51536u64);
			v22 = (((v15.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v12).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 > 0u32)) {
				v27 = (v12 as u8);
				v28 = orr_r(v13, v1);
				(v31, v32) = (v28, v27);
				break 'b4;
			} else {
				(v31, v32) = (v13, v14);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v1, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v12.wrapping_sub(1u32);
				if v34 {
					if ((v36 > 0u32)) {
						(v12, v13, v14) = (v36, v31, v32);
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		return (if any(&v33) { 0u8 } else { v32 });
	}
}

/// `keys_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1b68d08d2b79bcba(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) {
	let mut v4: R<2>;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: bool;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v38: R<2>;
	let mut v35: u32;
	let mut v39: bool;
	let mut v43: R<2>;
	let mut v47: bool;
	let mut v110: bool;
	let mut v44: bool;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v102: u32;
	let mut v61: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v63: R<2>;
	let mut v87: R<2>;
	let mut v90: R<4>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v99: u32;
	let mut v127: u32;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v132: R<4>;
	let mut v166: u32;
	let mut v158: u32;
	let mut v171: u32;
	let mut v214: R<4>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v218: u32;
	let mut v223: R<4>;
	let mut v224: R<2>;
	let mut v226: u32;
	let mut v206: u32;
	let mut v220: u32;
	let mut v221: bool;
	let mut v260: u32;
	let mut v237: u32;
	let mut v238: bool;
	let mut v241: bool;
	let mut v263: R<4>;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v250: u32;
	'b4: {
		v4 = k;
		v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v21 = fla((fp as u64).wrapping_add(6912), 216);
		stj_u32(v4, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(6912)).wrapping_add(j as u64 * 216)) as *mut u8);
		v24 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v27 = (0u32 < v26);
		if v27 {
			(v29, v30) = (0u32, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v35 = (((v20.wrapping_add(((64u32.wrapping_add(v29.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 != 8u32)) {
						v43 = v30;
						break 'b9;
					} else {
						v47 = any(&v4);
						if v47 {
							v49 = add64(v21, splat64(56u64 as u64));
							v50 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
							v54 = ieb923041c99596f9(cx, fp.wrapping_add(23040), v4, splat64(v20 as u64), v29, add64(v49, mul64(cat_w(v50, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))));
							v55 = ceq_r(v54, splat(v24 as u32));
							(v58, v59, v60) = (v4, 0u32, v55);
							'l16: loop {
								'b28: {
									v61 = any(&v58);
									if v61 {
										v82 = and_r(clt_r(splat(v59 as u32), v54), v60);
										v83 = and_r(v58, v82);
										v84 = any(&v83);
										if v84 {
											v87 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
											v90 = add64(v49, mul64(cat_w(v87, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
											v94 = lda_u32(add64(v90, splat64((((v59 as u64)).wrapping_mul(4u64)) as u64)), v83);
											v96 = bsl_r(v83, ceq_r(v94, splat(v59 as u32)), v60);
											if v84 {
												v99 = v59.wrapping_add(1u32);
												(v58, v59, v60) = (v83, v99, v96);
												continue 'l16;
											} else {
												v63 = v96;
												break 'b28;
											}
										} else {
											v63 = v60;
											break 'b28;
										}
									} else {
										v63 = v60;
										break 'b28;
									}
								}
								v64 = orr_r(v30, v63);
								v65 = add64(v21, splat64(36u64 as u64));
								v66 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v65, mul64(cat_w(v66, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v4, splat(8u32 as u32));
								v71 = add64(v21, splat64(16u64 as u64));
								v72 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								stj_u32(v4, add_r(v72, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(6912)).wrapping_add(j as u64 * 216)) as *mut u8);
								sta_u32(add64(v71, mul64(cat_w(v72, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v4, v54);
								v43 = v64;
								break 'b9;
							}
						} else {
							v43 = v30;
							break 'b9;
						}
					}
				}
				v44 = any(&v4);
				if v44 {
					v102 = v29.wrapping_add(1u32);
					if v44 {
						if ((v102 < v26)) {
							(v29, v30) = (v102, v43);
							continue 'l3;
						} else {
							v38 = v43;
							break 'b4;
						}
					} else {
						v38 = v43;
						break 'b4;
					}
				} else {
					v38 = v43;
					break 'b4;
				}
			}
		} else {
			v38 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	v39 = any(&v4);
	if v39 {
		'b17: {
			v110 = (v24 <= 8u32);
			if v110 {
				v113 = ceq_r(v38, R([vdupq_n_u32(0); 2]));
				v116 = v113;
				break 'b17;
			} else {
				v116 = splat(if v110 { u32::MAX } else { 0 });
				break 'b17;
			}
		}
		'b31: {
			v117 = v116;
			v118 = and_r(v4, v117);
			v119 = any(&v118);
			if v119 {
				'b36: {
					if v119 {
						if ((0u32 < v24)) {
							v127 = 0u32;
							'l39: loop {
								v128 = add64(v21, splat64(56u64 as u64));
								v129 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v132 = add64(v128, mul64(cat_w(v129, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
								sta_u32(add64(v132, splat64((((v127 as u64)).wrapping_mul(4u64)) as u64)), v118, splat(v127 as u32));
								if v119 {
									v158 = v127.wrapping_add(1u32);
									if v119 {
										if ((v158 < v24)) {
											v127 = v158;
											continue 'l39;
										} else {
											break 'b36;
										}
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							}
						} else {
							break 'b36;
						}
					} else {
						break 'b36;
					}
				}
				v138 = add64(v21, splat64(36u64 as u64));
				v139 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
				sta_u32_o(add64(v138, mul64(cat_w(v139, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v118, splat(8u32 as u32));
				v144 = add64(v21, splat64(16u64 as u64));
				v145 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
				stj_u32(v118, add_r(v145, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(6912)).wrapping_add(j as u64 * 216)) as *mut u8);
				sta_u32_o(add64(v144, mul64(cat_w(v145, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v118, splat(v24 as u32));
				break 'b31;
			} else {
				break 'b31;
			}
		}
		'b42: {
			v123 = fla((fp as u64).wrapping_add(6916), 216);
			v124 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
			stj_u32(v4, v124, |j| (((fp as u64).wrapping_add(6916)).wrapping_add(j as u64 * 216)) as *mut u8);
			if v39 {
				if v27 {
					v166 = 0u32;
					'l45: loop {
						'b56: {
							v171 = (((v20.wrapping_add(((64u32.wrapping_add(v166.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v171 & 1u32)) == 0u32)) {
								break 'b56;
							} else {
								if v39 {
									v183 = add64(v21, splat64(36u64 as u64));
									v184 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
									sta_u32(add64(v183, mul64(cat_w(v184, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v4, splat(v171 as u32));
									v189 = add64(v21, splat64(16u64 as u64));
									v190 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
									v193 = add64(v189, mul64(cat_w(v190, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v194 = add64(v21, splat64(56u64 as u64));
									v195 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
									v199 = ieb923041c99596f9(cx, fp.wrapping_add(23040), v4, splat64(v20 as u64), v166, add64(v194, mul64(cat_w(v195, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))));
									sta_u32(v193, v4, v199);
									v201 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
									stj_u32(v4, add_r(v201, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(6912)).wrapping_add(j as u64 * 216)) as *mut u8);
									break 'b56;
								} else {
									break 'b56;
								}
							}
						}
						if v39 {
							v206 = v166.wrapping_add(1u32);
							if v39 {
								if ((v206 < v26)) {
									v166 = v206;
									continue 'l45;
								} else {
									break 'b42;
								}
							} else {
								break 'b42;
							}
						} else {
							break 'b42;
						}
					}
				} else {
					break 'b42;
				}
			} else {
				break 'b42;
			}
		}
		if v39 {
			'b61: {
				v214 = fla((fp as u64).wrapping_add(6924), 216);
				stj_u32(v4, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(6924)).wrapping_add(j as u64 * 216)) as *mut u8);
				if v39 {
					if v27 {
						v218 = 0u32;
						'l64: loop {
							'b74: {
								v220 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v221 = (v220 != 0u32);
								if v221 {
									v237 = (((v20.wrapping_add(((64u32.wrapping_add(v218.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v238 = (v237 == 32u32);
									v241 = v238;
									break 'b74;
								} else {
									v241 = v221;
									break 'b74;
								}
							}
							'b77: {
								if v241 {
									v245 = 1u32;
									break 'b77;
								} else {
									v245 = 0u32;
									break 'b77;
								}
							}
							v246 = ld_u32(((fp as u64).wrapping_add(6924)) as *const u8, iota(0), 216);
							stj_u32(v4, add_r(v246, splat(v245 as u32)), |j| (((fp as u64).wrapping_add(6924)).wrapping_add(j as u64 * 216)) as *mut u8);
							if v39 {
								v250 = v218.wrapping_add(1u32);
								if v39 {
									if ((v250 < v26)) {
										v218 = v250;
										continue 'l64;
									} else {
										break 'b61;
									}
								} else {
									break 'b61;
								}
							} else {
								break 'b61;
							}
						}
					} else {
						break 'b61;
					}
				} else {
					break 'b61;
				}
			}
			'b71: {
				v223 = fla((fp as u64).wrapping_add(6920), 216);
				v224 = ld_u32(((fp as u64).wrapping_add(6924)) as *const u8, iota(0), 216);
				v226 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v226 == 3u32)) {
					v260 = v24;
					break 'b71;
				} else {
					v260 = 0u32;
					break 'b71;
				}
			}
			stj_u32(v4, add_r(v224, splat(v260 as u32)), |j| (((fp as u64).wrapping_add(6920)).wrapping_add(j as u64 * 216)) as *mut u8);
			v263 = fla((fp as u64).wrapping_add(15872), 216);
			cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(6912), &v4, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1b9350df220e112c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = ibee7ab0da3a1ba7b(cx, fp.wrapping_add(3072), v1, a0, a1, a2);
				v23 = cne_r(v22, splat(4294967295u32 as u32));
				v24 = v23;
				v25 = and_r(v1, v24);
				v27 = lda_u32(add64(a1, splat64(40u64 as u64)), v25);
				v29 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
				v30 = v29;
				v31 = and_r(v1, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u32(add64(a1, splat64(36u64 as u64)), v31);
					v41 = add_r(mul_r(v39, splat(8u32 as u32)), v22);
					v43 = lda_u32_o(add64(a0, splat64(324u64 as u64)), v31);
					v49 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v43, mul_r(splat(128u32 as u32), v41)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v31);
					v51 = bsl_r(v31, cne_r(v49, splat(0u32 as u32)), v29);
					v54 = v51;
					break 'b6;
				} else {
					v54 = v29;
					break 'b6;
				}
			}
			v55 = v54;
			v56 = bic_r(v1, v55);
			v57 = bsl_r(v56, splat(4294967295u32 as u32), v22);
			v36 = v57;
			break 'b5;
		} else {
			v34 = i49d5386cfc0a67cd(cx, fp.wrapping_add(0), v1, v11, v15, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `house_adds`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1bfcd548bcf57d42(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v48: R<2>;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v96: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v102: bool;
	let mut v60: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v66: i64;
	let mut v69: R<2>;
	let mut v72: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v91: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v116: u64;
	let mut v122: i32;
	let mut v123: bool;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v83: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v176: R<2>;
	let mut v144: i64;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v151: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v170: u32;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v188: u64;
	let mut v190: u64;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v211: bool;
	let mut v162: u32;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v233: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v244: R<4>;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v249: R<4>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v268: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v260: u32;
	v4 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	(v22, v23, v24, v25) = (v4, 0u32, v12, splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v34 = clt_r(splat(v23 as u32), a5);
				v35 = and_r(v22, v34);
				v36 = any(&v35);
				if v36 {
					'b12: {
						if v36 {
							(v41, v42, v43) = (v35, splat(if true { u32::MAX } else { 0 }), 0u32);
							'l11: loop {
								'b21: {
									v44 = v42;
									v45 = and_r(v41, v44);
									v46 = any(&v45);
									if v46 {
										v60 = 320u32.wrapping_add(40u32.wrapping_mul(v23));
										v61 = 8u32.wrapping_mul(v43);
										v65 = (((a1.wrapping_add(((v60.wrapping_add(v61) as u64))) as u64)) as *const u64).read_unaligned();
										v66 = (v65 as i64);
										v69 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v61 as u32));
										v72 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v45, v69), 1);
										v75 = bsl_r(v45, eq64(splat64(v66 as u64), v72), v42);
										v78 = v75;
										break 'b21;
									} else {
										v78 = v42;
										break 'b21;
									}
								}
								v79 = bsl_r(v41, v78, v42);
								v80 = bic_r(v41, v24);
								v81 = any(&v80);
								if v81 {
									v83 = v43.wrapping_add(1u32);
									if v81 {
										if ((v83 < 4u32)) {
											(v41, v42, v43) = (v80, v79, v83);
											continue 'l11;
										} else {
											v48 = v79;
											break 'b12;
										}
									} else {
										v48 = v79;
										break 'b12;
									}
								} else {
									v48 = v79;
									break 'b12;
								}
							}
						} else {
							v48 = splat(if true { u32::MAX } else { 0 });
							break 'b12;
						}
					}
					v49 = bic_r(v35, v24);
					v50 = v48;
					v51 = and_r(v49, v50);
					v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v25);
					v53 = orr_r(v24, v51);
					v54 = bic_r(v35, v53);
					v55 = any(&v54);
					if v55 {
						v91 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v54, v91, v53, v52);
						continue 'l1;
					} else {
						(v28, v29) = (v53, v52);
						break 'b6;
					}
				} else {
					(v28, v29) = (v24, v25);
					break 'b6;
				}
			} else {
				(v28, v29) = (v24, v25);
				break 'b6;
			}
		}
		'b14: {
			v30 = bic_r(v4, v28);
			v31 = any(&v30);
			if v31 {
				(v98, v99, v100, v101) = (v30, 0u32, v28, v29);
				'l13: loop {
					'b24: {
						v102 = any(&v98);
						if v102 {
							v110 = clt_r(splat(v99 as u32), a3);
							v111 = and_r(v98, v110);
							v112 = any(&v111);
							if v112 {
								'b34: {
									v116 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v122 = (((a2.wrapping_add(((v116.wrapping_add(((4u32.wrapping_mul(v99) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
									v123 = (v122 > (0i64 as i32));
									if v112 {
										(v126, v127, v128) = (v111, splat(if v123 { u32::MAX } else { 0 }), 0u32);
										'l33: loop {
											'b45: {
												v129 = v127;
												v130 = and_r(v126, v129);
												v131 = any(&v130);
												if v131 {
													v144 = i2b0e86c58884f0fd(cx, fp.wrapping_add(31744), v130, a2, v99, v128);
													v146 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v147 = 8u32.wrapping_mul(v128);
													v148 = add_r(v146, splat(v147 as u32));
													v151 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v130, v148), 1);
													v154 = bsl_r(v130, eq64(splat64(v144 as u64), v151), v127);
													v157 = v154;
													break 'b45;
												} else {
													v157 = v127;
													break 'b45;
												}
											}
											v158 = bsl_r(v126, v157, v127);
											v159 = bic_r(v126, v100);
											v160 = any(&v159);
											if v160 {
												v162 = v128.wrapping_add(1u32);
												if v160 {
													if ((v162 < 4u32)) {
														(v126, v127, v128) = (v159, v158, v162);
														continue 'l33;
													} else {
														v133 = v158;
														break 'b34;
													}
												} else {
													v133 = v158;
													break 'b34;
												}
											} else {
												v133 = v158;
												break 'b34;
											}
										}
									} else {
										v133 = splat(if v123 { u32::MAX } else { 0 });
										break 'b34;
									}
								}
								v134 = bic_r(v111, v100);
								v135 = v133;
								v136 = and_r(v134, v135);
								v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v101);
								v138 = orr_r(v100, v136);
								v139 = bic_r(v111, v138);
								v140 = any(&v139);
								if v140 {
									v170 = v99.wrapping_add(1u32);
									(v98, v99, v100, v101) = (v139, v170, v138, v137);
									continue 'l13;
								} else {
									(v104, v105) = (v138, v137);
									break 'b24;
								}
							} else {
								(v104, v105) = (v100, v101);
								break 'b24;
							}
						} else {
							(v104, v105) = (v100, v101);
							break 'b24;
						}
					}
					v106 = bic_r(v30, v104);
					v107 = any(&v106);
					if v107 {
						if ((a4 == 4294967295u32)) {
							v176 = bsl_r(v106, splat(if true { u32::MAX } else { 0 }), v105);
							v96 = v176;
							break 'b14;
						} else {
							if v107 {
								v179 = fla((fp as u64).wrapping_add(6912), 368);
								v181 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v182 = add_r(v181, splat(0u32 as u32));
								v185 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v106, v182), 1);
								v186 = v185;
								v187 = fla((fp as u64).wrapping_add(38144), 368);
								v188 = (fp as u64).wrapping_add(49920);
								i1d50410f4f32d4e1(cx, fp.wrapping_add(73728), v106, a0, a4);
								v190 = (fp as u64).wrapping_add(91648);
								cpy(at((fp as u64).wrapping_add(38144), iota(0), 368), [(v190 as u64); 8], &v106, 368);
								v193 = fla((fp as u64).wrapping_add(38448), 368);
								stj_u32(v106, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 368)) as *mut u8);
								v195 = fla((fp as u64).wrapping_add(38424), 368);
								stj_u64(v106, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 368)) as *mut u8);
								v197 = fla((fp as u64).wrapping_add(38408), 368);
								stj_u64(v106, v186, |j| (((fp as u64).wrapping_add(38408)).wrapping_add(j as u64 * 368)) as *mut u8);
								v199 = fla((fp as u64).wrapping_add(61952), 4);
								v201 = fla((fp as u64).wrapping_add(18688), 4);
								cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(38144), &v106, 368);
								v204 = i5c835ea7c8e2c577(cx, fp.wrapping_add(31744), v106, v179);
								(v207, v208, v209, v210) = (v106, v204, v104, v105);
								'l46: loop {
									'b55: {
										v211 = any(&v207);
										if v211 {
											v219 = cne_r(v208, splat(4294967295u32 as u32));
											v220 = and_r(v207, v219);
											v221 = any(&v220);
											if v221 {
												'b61: {
													if v221 {
														(v226, v227, v228) = (v220, splat(if true { u32::MAX } else { 0 }), 1u32);
														'l60: loop {
															'b66: {
																v229 = v227;
																v230 = and_r(v226, v229);
																v231 = any(&v230);
																if v231 {
																	v244 = i544d88d7863fb3a1(cx, fp.wrapping_add(31744), v230, a0, a4, v208, v228);
																	v245 = 8u32.wrapping_mul(v228);
																	v246 = add_r(v181, splat(v245 as u32));
																	v249 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v230, v246), 1);
																	v252 = bsl_r(v230, eq64(v244, v249), v227);
																	v255 = v252;
																	break 'b66;
																} else {
																	v255 = v227;
																	break 'b66;
																}
															}
															v256 = bsl_r(v226, v255, v227);
															v257 = bic_r(v226, v209);
															v258 = any(&v257);
															if v258 {
																v260 = v228.wrapping_add(1u32);
																if v258 {
																	if ((v260 < 4u32)) {
																		(v226, v227, v228) = (v257, v256, v260);
																		continue 'l60;
																	} else {
																		v233 = v256;
																		break 'b61;
																	}
																} else {
																	v233 = v256;
																	break 'b61;
																}
															} else {
																v233 = v256;
																break 'b61;
															}
														}
													} else {
														v233 = splat(if true { u32::MAX } else { 0 });
														break 'b61;
													}
												}
												v234 = bic_r(v220, v209);
												v235 = v233;
												v236 = and_r(v234, v235);
												v237 = bsl_r(v236, splat(if false { u32::MAX } else { 0 }), v210);
												v238 = orr_r(v209, v236);
												v239 = bic_r(v220, v238);
												v240 = any(&v239);
												if v240 {
													v268 = i5c835ea7c8e2c577(cx, fp.wrapping_add(31744), v239, v179);
													(v207, v208, v209, v210) = (v239, v268, v238, v237);
													continue 'l46;
												} else {
													(v213, v214) = (v238, v237);
													break 'b55;
												}
											} else {
												(v213, v214) = (v209, v210);
												break 'b55;
											}
										} else {
											(v213, v214) = (v209, v210);
											break 'b55;
										}
									}
									v215 = bic_r(v106, v213);
									v216 = bsl_r(v215, splat(if true { u32::MAX } else { 0 }), v214);
									v96 = v216;
									break 'b14;
								}
							} else {
								v96 = v105;
								break 'b14;
							}
						}
					} else {
						v96 = v105;
						break 'b14;
					}
				}
			} else {
				v96 = v29;
				break 'b14;
			}
		}
		return v96;
	}
}

/// `item_digest`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1bfeee11eaeb23b0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<4>;
	let mut v17: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v19: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v20: R<4>;
	let mut v34: u32;
	v2 = k;
	v10 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v2);
	v12 = lda_u32_o(add64(v10, splat64(0u64 as u64)), v2);
	(v14, v15, v16) = (v2, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v23 = clt_r(splat(v15 as u32), v12);
				v24 = and_r(v14, v23);
				v25 = any(&v24);
				if v25 {
					v28 = ib4a1c2e0b1c93b8c(cx, fp.wrapping_add(8704), v24, a0, a1, splat(v15 as u32));
					v30 = i770d44d66c27b524(cx, fp.wrapping_add(8704), v24, 0u64, 0u32, v16, v28);
					v31 = bsl_w(v24, v30, v16);
					if v25 {
						v34 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v24, v34, v31);
						continue 'l1;
					} else {
						v19 = v31;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		v20 = i683a5532e8ad9779(cx, fp.wrapping_add(8704), v2, 0u64, 0u32, v19, 24301u64);
		return v20;
	}
}

/// `layer_part`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1c1293e3459ee9e0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	'b4: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v15 = add64(a0, splat64(8u64 as u64));
			v16 = lda_u64(v15, v1);
			v18 = lda_u32_o(add64(v16, splat64(8u64 as u64)), v1);
			v19 = lda_u64(v15, v1);
			v20 = i4081054453975a81(cx, fp.wrapping_add(4608), v1, v19);
			(v26, v27, v28) = (v1, v18, v20);
			'l3: loop {
				'b9: {
					v29 = any(&v26);
					if v29 {
						v37 = clt_r(v27, v28);
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							v43 = R(core::array::from_fn(|r| vshlq_u32(add_r(v27, v28).0[r], vdupq_n_s32(-1))));
							v44 = lda_u64(v15, v38);
							v45 = ifba5b53509c3280e(cx, fp.wrapping_add(6144), v38, v44, 0u32, v43, splat(0u32 as u32), 0u64);
							v48 = lt64s(v45, a1);
							v49 = and_r(v38, v48);
							v50 = bic_r(v38, v48);
							v52 = bsl_r(v49, add_r(v43, splat(1u32 as u32)), v27);
							v53 = bsl_r(v50, v43, v28);
							(v26, v27, v28) = (v38, v52, v53);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v31 = clt_r(v27, v20);
					v32 = v31;
					v33 = and_r(v1, v32);
					v34 = any(&v33);
					if v34 {
						v56 = lda_u64(v15, v33);
						v57 = ifba5b53509c3280e(cx, fp.wrapping_add(6144), v33, v56, 0u32, v27, splat(0u32 as u32), 0u64);
						v60 = bsl_r(v33, eq64(v57, a1), v31);
						v63 = v60;
						break 'b12;
					} else {
						v63 = v31;
						break 'b12;
					}
				}
				v64 = v63;
				v65 = bic_r(v1, v64);
				v66 = bsl_r(v65, splat(4294967295u32 as u32), v27);
				v24 = v66;
				break 'b4;
			}
		} else {
			v22 = ida3f1bddc038cf66(cx, fp.wrapping_add(0), v1, v9, a1);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1c1e2874fff9787d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<4> {
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	v9 = lo::<2, 4>(a2);
	v11 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v14 = eor_r(v9, mul_r(v11, splat(((18446744072069020081u64 as u32)) as u32)));
	v16 = eor_r(v14, R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = mul_r(v16, splat(((18446744071661406827u64 as u32)) as u32));
	v20 = eor_r(v18, R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v22 = mul_r(v20, splat(((18446744072681074229u64 as u32)) as u32));
	v24 = eor_r(v22, R(core::array::from_fn(|r| vshlq_u32(v22.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v25 = mul_r(v24, splat(668265263u32 as u32));
	v27 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v28 = cat_w(v24, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v27, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v28);
}

/// `plan_order_patterns_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1c42acac249d3013(cx: Cx) {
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
	i5b621ff1eb59974b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rr_counted`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1c7ba23c74688626(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = i81ca846644698d1c(cx, fp.wrapping_add(2048), v0, a0, a1);
			v16 = ceq_r(cne_r(and_r(v13, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
			v17 = v16;
			v18 = and_r(v0, v17);
			v19 = any(&v18);
			if v19 {
				v25 = i81ca846644698d1c(cx, fp.wrapping_add(2048), v18, a0, a1);
				v28 = bsl_r(v18, clt_r(and_r(v25, splat(65535u32 as u32)), splat(51u32 as u32)), v16);
				v23 = v28;
				break 'b5;
			} else {
				v23 = v16;
				break 'b5;
			}
		} else {
			v21 = id5604f6bd2d4bc7d(cx, fp.wrapping_add(0), v0, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `consolidate_sort_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1c80fcd429201ae1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v40: bool;
	v3 = k;
	v12 = (fp as u64).wrapping_add(7424);
	v13 = (fp as u64).wrapping_add(14336);
	iad9e486a0ca9127d(cx, fp.wrapping_add(26624), v3, a0, a1, a2, true);
	v15 = (fp as u64).wrapping_add(46592);
	core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
	core::ptr::copy((v15 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
	v19 = (((v13.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v22 = (fp as u64).wrapping_add(21248);
	v23 = a1.wrapping_add(4u64);
	v24 = (((v23 as u64)) as *const u32).read_unaligned();
	v25 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v24);
	v26 = (fp as u64).wrapping_add(23296);
	ieb18acef1b9e67bd(cx, fp.wrapping_add(26624), v3, v25, v21);
	v28 = (fp as u64).wrapping_add(29696);
	core::ptr::copy((v28 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
	v31 = (((v23 as u64)) as *const u32).read_unaligned();
	v32 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v31);
	v33 = i4b5ab4a6667dd87f(cx, fp.wrapping_add(26624), v3, v12, v22, a5);
	v35 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v36 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v35);
	v38 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v40 = i1a5a4f341866adb9(cx, fp.wrapping_add(26624), v3, v19, v36, v38, v32.wrapping_add(432u64));
	return v33;
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1c878c09d45483a0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ie03f46af605f54e7(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i7f330379017412f1(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `po_group_walk`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1c9dba0908d09d42(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<4>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v25: R<4>;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v28: R<4>;
	let mut v35: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v49: R<4>;
	let mut v246: u64;
	let mut v51: R<4>;
	let mut v247: u64;
	let mut v53: R<4>;
	let mut v248: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v242: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v244: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v116: R<2>;
	let mut v117: u32;
	let mut v118: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v119: bool;
	let mut v224: u32;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v121: R<2>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v199: R<4>;
	let mut v249: u64;
	let mut v201: R<4>;
	let mut v251: u64;
	let mut v203: R<4>;
	let mut v250: u64;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v169: u32;
	'b4: {
		v4 = k;
		v12 = 0u64;
		v16 = i85c5ebb7d2d04940(cx, fp.wrapping_add(14848), v4, a0, a1, a2);
		v17 = ia02617d468ceb0e0(cx, fp.wrapping_add(14848), v4, a0, a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v25 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(a2, R([vdupq_n_u32(0); 2]))), splat(63))));
			(v30, v31, v32, v33, v34) = (v20, 0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v35 = any(&v30);
					if v35 {
						v42 = lda_u32(add64(a1, splat64(52u64 as u64)), v30);
						v44 = clt_r(splat(v31 as u32), v42);
						v45 = and_r(v30, v44);
						v46 = any(&v45);
						if v46 {
							'b14: {
								v49 = fla((fp as u64).wrapping_add(11264), 4);
								v246 = (fp as u64).wrapping_add(11264);
								{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v45, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v51 = fla((fp as u64).wrapping_add(11520), 4);
								v247 = (fp as u64).wrapping_add(11520);
								{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v45, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v53 = fla((fp as u64).wrapping_add(11776), 4);
								v248 = (fp as u64).wrapping_add(11776);
								{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v45, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v55 = ceq_r(splat(v31 as u32), a2);
								v56 = (v31 as u64);
								v60 = orr_r(v55, ne64(and_r(shr64(a3, (v56 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v61 = v60;
								v62 = bic_r(v45, v61);
								v63 = any(&v62);
								if v63 {
									v66 = ia1b938d36bef7081(cx, fp.wrapping_add(14848), v62, a0, a1, splat(v31 as u32));
									v68 = bsl_r(v62, ceq_r(v66, R([vdupq_n_u32(0); 2])), v60);
									v71 = v68;
									break 'b14;
								} else {
									v71 = v60;
									break 'b14;
								}
							}
							'b20: {
								v72 = v71;
								v73 = bic_r(v45, v72);
								v74 = any(&v73);
								if v74 {
									v76 = ia02617d468ceb0e0(cx, fp.wrapping_add(14848), v73, a0, a1, splat(v31 as u32));
									v77 = bsl_r(v73, v76, v71);
									v80 = v77;
									break 'b20;
								} else {
									v80 = v71;
									break 'b20;
								}
							}
							'b23: {
								v81 = v80;
								v82 = bic_r(v45, v81);
								v83 = any(&v82);
								if v83 {
									v85 = ie39675c1b4452bbf(cx, fp.wrapping_add(14848), v82, a0, a1, splat(v31 as u32), v246, v247);
									v87 = bsl_r(v82, ceq_r(v85, splat(4294967295u32 as u32)), v80);
									v90 = v87;
									break 'b23;
								} else {
									v90 = v80;
									break 'b23;
								}
							}
							'b28: {
								v91 = v90;
								v92 = and_r(v45, v91);
								v93 = bic_r(v45, v92);
								v94 = bic_r(v93, v19);
								v95 = any(&v94);
								if v95 {
									v97 = i5fd205478acbe0c0(cx, fp.wrapping_add(14848), v94, a0, a1, splat(v31 as u32), v25, v248);
									v98 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r))));
									v100 = ceq_r(v98, splat(0u32 as u32));
									v101 = and_r(v94, v100);
									v102 = orr_r(v92, v101);
									v103 = bic_r(v94, v102);
									v104 = bic_r(v103, v19);
									v105 = any(&v104);
									if v105 {
										(v116, v117, v118) = (v104, 0u32, splat(0u32 as u32));
										'l29: loop {
											'b36: {
												v119 = any(&v116);
												if v119 {
													v131 = clt_r(splat(v117 as u32), v16);
													v132 = and_r(v116, v131);
													v133 = any(&v132);
													if v133 {
														'b41: {
															v136 = fla((fp as u64).wrapping_add(12544), 8);
															stj_u64(v132, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(12544)).wrapping_add(j as u64 * 8)) as *mut u8);
															v138 = iaa261d3929840b83(cx, fp.wrapping_add(14848), v132, a0, a1, a2, v117, v136);
															v139 = ceq_r(v138, splat(1u32 as u32));
															v140 = v139;
															v141 = and_r(v132, v140);
															v142 = any(&v141);
															if v142 {
																v145 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v146 = i72f6e5f89fb76e16(cx, fp.wrapping_add(14848), v141, a0, a1, v145, a3);
																v148 = bsl_r(v141, ceq_r(v146, R([vdupq_n_u32(0); 2])), v139);
																v151 = v148;
																break 'b41;
															} else {
																v151 = v139;
																break 'b41;
															}
														}
														'b48: {
															v152 = v151;
															v153 = and_r(v132, v152);
															v154 = any(&v153);
															if v154 {
																v156 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v157 = i001904198b4bf2d1(cx, fp.wrapping_add(14848), v153, a0, a1, v31, v156);
																v159 = bsl_r(v153, ceq_r(v157, R([vdupq_n_u32(0); 2])), v151);
																v162 = v159;
																break 'b48;
															} else {
																v162 = v151;
																break 'b48;
															}
														}
														v163 = v162;
														v164 = and_r(v132, v163);
														v165 = bsl_r(v164, splat(1u32 as u32), v118);
														v166 = bic_r(v132, v19);
														v167 = any(&v166);
														if v167 {
															v169 = v117.wrapping_add(1u32);
															(v116, v117, v118) = (v166, v169, v165);
															continue 'l29;
														} else {
															v121 = v165;
															break 'b36;
														}
													} else {
														v121 = v118;
														break 'b36;
													}
												} else {
													v121 = v118;
													break 'b36;
												}
											}
											v123 = cne_r(v121, splat(0u32 as u32));
											v124 = and_r(v104, v123);
											v125 = orr_r(v102, v124);
											v126 = bic_r(v104, v125);
											v127 = bic_r(v126, v19);
											v128 = any(&v127);
											if v128 {
												v172 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r))));
												v174 = cne_r(v172, splat(4294967295u32 as u32));
												v175 = and_r(v127, v174);
												v176 = bic_r(v127, v174);
												v177 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r))));
												v178 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r))));
												v179 = bsl_r(v176, v178, v177);
												v181 = ceq_r(v179, splat(4294967295u32 as u32));
												v182 = and_r(v127, v181);
												v183 = orr_r(v125, v182);
												v184 = bic_r(v127, v183);
												v185 = bic_r(v184, v19);
												v186 = any(&v185);
												if v186 {
													v189 = i5fd205478acbe0c0(cx, fp.wrapping_add(14848), v185, a0, a1, splat(v31 as u32), a3, v248);
													v191 = ceq_r(v189, splat(0u32 as u32));
													v192 = and_r(v185, v191);
													v193 = orr_r(v183, v192);
													v194 = bic_r(v185, v193);
													v195 = bic_r(v194, v19);
													v196 = any(&v195);
													if v196 {
														v199 = fla((fp as u64).wrapping_add(12800), 4);
														v249 = (fp as u64).wrapping_add(12800);
														{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v195, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v201 = fla((fp as u64).wrapping_add(13056), 4);
														v251 = (fp as u64).wrapping_add(13056);
														{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v195, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v203 = fla((fp as u64).wrapping_add(13312), 4);
														v250 = (fp as u64).wrapping_add(13312);
														{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v195, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v195, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
														v205 = i85c5ebb7d2d04940(cx, fp.wrapping_add(14848), v195, a0, a1, splat(v31 as u32));
														v206 = i4c90cef3ae5853dc(cx, fp.wrapping_add(14848), v195, v205, v189, v249);
														v207 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r))));
														v208 = i17f4dcfa9773a6f5(cx, fp.wrapping_add(14848), v195, a0, v179, v206, v207, v250);
														v209 = i73f82c4594b93c9a(cx, fp.wrapping_add(14848), v195, a0, v179, splat64(0u64 as u64), splat(0u32 as u32));
														v210 = i32866d6f53f3ae45(cx, fp.wrapping_add(14848), v195, a0, a1, splat(v31 as u32), v179, v189, v209, v251);
														v212 = lt64(v210, v32);
														v213 = and_r(v195, v212);
														v214 = bsl_w(v213, v210, v32);
														v215 = add64(v33, v208);
														v217 = lt64(v215, v33);
														v218 = bic_r(v195, v217);
														v220 = bsl_w(v195, bsl_w(v218, v215, splat64(18446744073709551615u64 as u64)), v33);
														v221 = bsl_r(v195, splat(1u32 as u32), v34);
														(v108, v109, v110) = (v214, v220, v221);
														break 'b28;
													} else {
														(v108, v109, v110) = (v32, v33, v34);
														break 'b28;
													}
												} else {
													(v108, v109, v110) = (v32, v33, v34);
													break 'b28;
												}
											} else {
												(v108, v109, v110) = (v32, v33, v34);
												break 'b28;
											}
										}
									} else {
										(v108, v109, v110) = (v32, v33, v34);
										break 'b28;
									}
								} else {
									(v108, v109, v110) = (v32, v33, v34);
									break 'b28;
								}
							}
							v111 = bic_r(v45, v19);
							v112 = any(&v111);
							if v112 {
								v224 = v31.wrapping_add(1u32);
								(v30, v31, v32, v33, v34) = (v111, v224, v108, v109, v110);
								continue 'l3;
							} else {
								(v37, v38, v39) = (v110, v108, v109);
								break 'b9;
							}
						} else {
							(v37, v38, v39) = (v34, v32, v33);
							break 'b9;
						}
					} else {
						(v37, v38, v39) = (v34, v32, v33);
						break 'b9;
					}
				}
				if v21 {
					'b19: {
						v228 = cne_r(v37, splat(0u32 as u32));
						v229 = and_r(v20, v228);
						v230 = bic_r(v20, v228);
						v231 = any(&v229);
						if v231 {
							v234 = ic5d104877e342f2e(cx, fp.wrapping_add(14848), v229, v39, 65536u64);
							v235 = add64(v38, v234);
							v237 = lt64(v235, v38);
							v238 = bic_r(v229, v237);
							v239 = bsl_w(v238, v235, splat64(18446744073709551615u64 as u64));
							v242 = v239;
							break 'b19;
						} else {
							v242 = splat64(v12 as u64);
							break 'b19;
						}
					}
					v244 = bsl_w(v20, bsl_w(v230, splat64(18446744073709551615u64 as u64), v242), splat64(18446744073709551615u64 as u64));
					v28 = v244;
					break 'b4;
				} else {
					v28 = splat64(18446744073709551615u64 as u64);
					break 'b4;
				}
			}
		} else {
			v28 = splat64(18446744073709551615u64 as u64);
			break 'b4;
		}
	}
	return v28;
}

/// `consolidate_encsum`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1d09a5cc6343aa91(cx: Cx) {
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
	i13e86c3749b3302a(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `k0_put`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1d4bcc78e89bd9b1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>) {
	let mut v1: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v70: u64;
	let mut v71: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: u64;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: i32;
	let mut v98: u64;
	let mut v106: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(144u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(36u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 36);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (fp as u64).wrapping_add(3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (fp as u64).wrapping_add(3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (fp as u64).wrapping_add(3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (fp as u64).wrapping_add(3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (fp as u64).wrapping_add(3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (fp as u64).wrapping_add(3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (fp as u64).wrapping_add(3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v52 = (fp as u64).wrapping_add(3360);
					(((v52 as u64)) as *mut u32).write_unaligned(6u32);
					v55 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v56 = a0.wrapping_add(72u64);
					v58 = v56.wrapping_add(v28.wrapping_mul(8u64));
					v59 = (((v58 as u64)) as *const u64).read_unaligned();
					v60 = (((v30 as u64)) as *const u32).read_unaligned();
					ia4787643d3486212(cx, fp.wrapping_add(3072), v1, v59, v60, 0u32, a2);
					v62 = (((v58 as u64)) as *const u64).read_unaligned();
					v63 = (((v30 as u64)) as *const u32).read_unaligned();
					ia4787643d3486212(cx, fp.wrapping_add(3072), v1, v62, v63, 1u32, a3);
					if ((v55 > 2u32)) {
						v75 = (((v58 as u64)) as *const u64).read_unaligned();
						v76 = (((v30 as u64)) as *const u32).read_unaligned();
						ia4787643d3486212(cx, fp.wrapping_add(3072), v1, v75, v76, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v55 > 3u32)) {
						v82 = (((v58 as u64)) as *const u64).read_unaligned();
						v83 = (((v30 as u64)) as *const u32).read_unaligned();
						ia4787643d3486212(cx, fp.wrapping_add(3072), v1, v82, v83, 3u32, a5);
						v85 = (((v58 as u64)) as *const u64).read_unaligned();
						v86 = (((v30 as u64)) as *const u32).read_unaligned();
						ia4787643d3486212(cx, fp.wrapping_add(3072), v1, v85, v86, 4u32, a6);
						v88 = (((v58 as u64)) as *const u64).read_unaligned();
						v89 = (((v30 as u64)) as *const u32).read_unaligned();
						ia4787643d3486212(cx, fp.wrapping_add(3072), v1, v88, v89, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v93 = (((v58 as u64)) as *const u64).read_unaligned();
				v94 = (((v30 as u64)) as *const u32).read_unaligned();
				v96 = (((a0.wrapping_add(148u64) as u64)) as *const i32).read_unaligned();
				v98 = (((v93.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v93.wrapping_add(((v98.wrapping_add(((4u32.wrapping_mul(v94) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v96);
				ie7fda3d322affc08(cx, fp.wrapping_add(4608), v1, v93, v94, v96);
				v106 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v106.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v70 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v71 = (((v70 as u64)) as *const u32).read_unaligned();
	(((v70 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
	return ;
}

/// `wave_source_count_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1d4c6f2c8e95d56f(cx: Cx) {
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
	i7f4a920839deaed9(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `probe_none`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1d50410f4f32d4e1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v2: R<2>;
	let mut v29: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	v2 = k;
	v29 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v29 as u64) as *mut u8, 176);
	v31 = (fp as u64).wrapping_add(17920);
	v32 = v31.wrapping_add(0u64);
	v33 = v29.wrapping_add(0u64);
	core::ptr::copy((v33 as u64) as *const u8, (v32 as u64) as *mut u8, 176);
	(((v31.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v31.wrapping_add(264u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v31.wrapping_add(272u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v31.wrapping_add(280u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v31.wrapping_add(288u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v31.wrapping_add(296u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v31.wrapping_add(300u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v31.wrapping_add(304u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v31.wrapping_add(308u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v31.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v31.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v31.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(2u32);
	(((v31.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v31.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v31.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v31.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v31.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v31.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v31.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v31.wrapping_add(360u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	return ;
}

/// `enc_stats`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1d883aace61a611d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v0: R<2>;
	let mut v28: i64;
	let mut v32: i64;
	let mut v36: u64;
	let mut v40: i64;
	let mut v44: u64;
	let mut v48: i64;
	let mut v52: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: i64;
	let mut v68: i64;
	let mut v72: i64;
	let mut v73: u64;
	v0 = k;
	v28 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const i64).read_unaligned();
	v32 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
	v36 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
	v40 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
	v44 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
	v52 = (((a0.wrapping_add(((a1.wrapping_add(48u32) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = (((a0.wrapping_add(((a1.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	v60 = (((a0.wrapping_add(((a1.wrapping_add(60u32) as u64))) as u64)) as *const u32).read_unaligned();
	v64 = (((a0.wrapping_add(((a1.wrapping_add(64u32) as u64))) as u64)) as *const i64).read_unaligned();
	v68 = (((a0.wrapping_add(((a1.wrapping_add(72u32) as u64))) as u64)) as *const i64).read_unaligned();
	v72 = (((a0.wrapping_add(((a1.wrapping_add(80u32) as u64))) as u64)) as *const i64).read_unaligned();
	v73 = (fp as u64).wrapping_add(3584);
	(((v73.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v28);
	(((v73.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v32);
	(((v73.wrapping_add(16u64) as u64)) as *mut i64).write_unaligned(v64);
	(((v73.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned(v68);
	(((v73.wrapping_add(32u64) as u64)) as *mut i64).write_unaligned(v72);
	(((v73.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v36);
	(((v73.wrapping_add(48u64) as u64)) as *mut i64).write_unaligned(v40);
	(((v73.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v44);
	(((v73.wrapping_add(64u64) as u64)) as *mut i64).write_unaligned(v48);
	(((v73.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v52);
	(((v73.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(v56);
	(((v73.wrapping_add(84u64) as u64)) as *mut u32).write_unaligned(v60);
	return ;
}

/// `consolidate_segments`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1dbb509b20a77b9b(cx: Cx) {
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
	icada6245e210856b(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

