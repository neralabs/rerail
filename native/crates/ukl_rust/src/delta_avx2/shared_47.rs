//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `delta_group_scan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9643267e3ad08256(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v32: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: bool;
	let mut v36: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a2)) {
			(v11, v12) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v13 = add_r(splat(v11 as u32), a3);
					v15 = clt_r(v13, splat(a2 as u32));
					v16 = and_r(v0, v15);
					v17 = bic_r(v0, v15);
					v19 = add_r(splat(a1 as u32), mul_r(splat(4u32 as u32), v13));
					v21 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 1])));
					v22 = ld_u32(base_on(&v16, 0u64.wrapping_add((a0 as u64))), ix_on(v16, v19), 1);
					v23 = bsl_r(v17, splat(0u32 as u32), v22);
					v24 = fla((cx.fp as u64).wrapping_add(2560), 8);
					v25 = fla((cx.fp as u64).wrapping_add(2816), 8);
					icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, v23, a3, a4, a5);
					v27 = fla((cx.fp as u64).wrapping_add(6656), 8);
					cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(6656), &v0, 8);
					cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(2816), &v0, 8);
					v30 = any(&v16);
					if v30 {
						v36 = ld_u32(((cx.fp as u64).wrapping_add(2560)) as *const u8, iota(0), 8);
						{ let i = words1(v19); stj_u32(v16, add_r(v12, v36), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v41 = fla((cx.fp as u64).wrapping_add(2564), 8);
				v42 = ld_u32(((cx.fp as u64).wrapping_add(2564)) as *const u8, iota(0), 8);
				v43 = add_r(v12, v42);
				v44 = any(&v0);
				if v44 {
					v46 = v11.wrapping_add(a4);
					if v44 {
						if ((v46 < a2)) {
							(v11, v12) = (v46, v43);
							continue 'l3;
						} else {
							v32 = v43;
							break 'b4;
						}
					} else {
						v32 = v43;
						break 'b4;
					}
				} else {
					v32 = v43;
					break 'b4;
				}
			}
		} else {
			v32 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v32;
}

/// `tr_spec`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i966cff667aeceeac(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let mut v6: R<1>;
	let mut v12: R<1>;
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
	let mut v104: u32;
	let mut v106: u32;
	let mut v108: u32;
	let mut v110: u32;
	let mut v116: u32;
	let mut v95: u32;
	let mut v71: u32;
	let mut v76: u64;
	let mut v80: u32;
	let mut v83: u32;
	let mut v118: u32;
	let mut v119: u32;
	let mut v120: bool;
	let mut v122: u32;
	let mut v123: bool;
	let mut v87: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: u32;
	let mut v136: bool;
	let mut v133: bool;
	let mut v149: u32;
	let mut v510: u32;
	let mut v520: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v146: u32;
	let mut v212: R<1>;
	let mut v213: u32;
	let mut v214: u32;
	let mut v215: u32;
	let mut v216: bool;
	let mut v531: u32;
	let mut v156: u32;
	let mut v220: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v163: u32;
	let mut v164: u32;
	let mut v223: u32;
	let mut v224: u32;
	let mut v541: u32;
	let mut v549: u32;
	let mut v201: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v175: u32;
	let mut v233: u32;
	let mut v173: u32;
	let mut v227: u32;
	let mut v228: u32;
	let mut v234: bool;
	let mut v180: u32;
	let mut v231: u32;
	let mut v261: bool;
	let mut v258: bool;
	let mut v242: u32;
	let mut v264: bool;
	let mut v267: bool;
	let mut v251: u32;
	let mut v252: u32;
	let mut v253: bool;
	let mut v312: bool;
	let mut v306: u8;
	let mut v307: u32;
	let mut v309: bool;
	let mut v271: bool;
	let mut v272: u32;
	let mut v278: u8;
	let mut v280: bool;
	let mut v281: u32;
	let mut v326: bool;
	let mut v324: bool;
	let mut v330: bool;
	let mut v333: bool;
	let mut v283: u32;
	let mut v287: bool;
	let mut v314: u32;
	let mut v315: bool;
	let mut v290: bool;
	let mut v293: bool;
	let mut v317: u32;
	let mut v320: u32;
	let mut v322: bool;
	let mut v340: u32;
	let mut v342: bool;
	let mut v345: bool;
	let mut v433: bool;
	let mut v357: bool;
	let mut v354: bool;
	let mut v441: u32;
	let mut v449: u32;
	let mut v360: bool;
	let mut v363: bool;
	let mut v396: bool;
	let mut v459: u32;
	let mut v460: u32;
	let mut v347: u32;
	let mut v348: u32;
	let mut v349: bool;
	let mut v406: u8;
	let mut v407: u32;
	let mut v409: bool;
	let mut v412: u32;
	let mut v472: u32;
	let mut v499: u64;
	let mut v367: bool;
	let mut v368: u32;
	let mut v375: u8;
	let mut v377: bool;
	let mut v378: u32;
	let mut v415: bool;
	let mut v478: u64;
	let mut v481: u32;
	let mut v506: u32;
	let mut v419: bool;
	let mut v422: bool;
	let mut v484: u32;
	let mut v380: u32;
	let mut v384: bool;
	let mut v387: bool;
	let mut v390: bool;
	v6 = k;
	v12 = R([vdupq_n_u32(0); 1]);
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
									if v32 {
										'b33: {
											if v32 {
												v71 = 0u32;
												'l32: loop {
													v76 = a3.wrapping_add(((64u32.wrapping_add(v52.wrapping_mul(16u32)).wrapping_add(v71) as u64)));
													v80 = (((a0.wrapping_add(((v54.wrapping_add(v71) as u64))) as u64)) as *const u32).read_unaligned();
													(((v76 as u64)) as *mut u32).write_unaligned(v80);
													if v32 {
														v87 = v71.wrapping_add(4u32);
														if v32 {
															if ((v87 < 16u32)) {
																v71 = v87;
																continue 'l32;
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
											} else {
												break 'b33;
											}
										}
										v83 = v52.wrapping_add(1u32);
										v65 = v83;
										break 'b20;
									} else {
										v65 = v52;
										break 'b20;
									}
								}
							}
							if v32 {
								v95 = v51.wrapping_add(1u32);
								if v32 {
									if ((v95 < v46)) {
										(v51, v52) = (v95, v65);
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
					'b29: {
						v104 = (((a1.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
						v106 = (((a1.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
						v108 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v110 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((v110 != 0u32)) {
							v116 = 1u32;
							break 'b29;
						} else {
							v116 = 0u32;
							break 'b29;
						}
					}
					'b41: {
						if v32 {
							(v118, v119, v120) = (16u32, v61, true);
							'l40: loop {
								'b51: {
									if v32 {
										(v127, v128, v129, v130, v131, v132) = (v6, v12, 0u32, 0u32, v119, v120);
										'l50: loop {
											'b63: {
												v133 = any(&v127);
												if v133 {
													if ((0u32 < v106)) {
														(v140, v141) = (0u32, 4294967295u32);
														'l67: loop {
															'b81: {
																v143 = v104.wrapping_add(8u32.wrapping_mul(v140));
																v146 = (((a1.wrapping_add(((v143 as u64))) as u64)) as *const u32).read_unaligned();
																if ((v146 != a2)) {
																	v156 = v141;
																	break 'b81;
																} else {
																	if v133 {
																		'b105: {
																			v163 = (((a1.wrapping_add(((v143.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v164 = v163.wrapping_shr(16u32 as u32);
																			if v133 {
																				(v169, v170) = (0u32, 0u32);
																				'l104: loop {
																					v173 = v170.wrapping_add(((v164.wrapping_shr(v169 as u32) & 1u32)));
																					if v133 {
																						v180 = v169.wrapping_add(1u32);
																						if v133 {
																							if ((v180 < 32u32)) {
																								(v169, v170) = (v180, v173);
																								continue 'l104;
																							} else {
																								v175 = v173;
																								break 'b105;
																							}
																						} else {
																							v175 = v173;
																							break 'b105;
																						}
																					} else {
																						v175 = v173;
																						break 'b105;
																					}
																				}
																			} else {
																				v175 = 0u32;
																				break 'b105;
																			}
																		}
																		if ((v175 == v118)) {
																			'b133: {
																				if ((v129 == 0u32)) {
																					break 'b133;
																				} else {
																					if ((v164 > v130)) {
																						break 'b133;
																					} else {
																						v156 = v141;
																						break 'b81;
																					}
																				}
																			}
																			if ((v141 == 4294967295u32)) {
																				v156 = v164;
																				break 'b81;
																			} else {
																				if ((v164 < v141)) {
																					v156 = v164;
																					break 'b81;
																				} else {
																					v156 = v141;
																					break 'b81;
																				}
																			}
																		} else {
																			v156 = v141;
																			break 'b81;
																		}
																	} else {
																		v156 = v141;
																		break 'b81;
																	}
																}
															}
															if v133 {
																v201 = v140.wrapping_add(1u32);
																if v133 {
																	if ((v201 < v106)) {
																		(v140, v141) = (v201, v156);
																		continue 'l67;
																	} else {
																		v149 = v156;
																		break 'b63;
																	}
																} else {
																	v149 = v156;
																	break 'b63;
																}
															} else {
																v149 = v156;
																break 'b63;
															}
														}
													} else {
														v149 = 4294967295u32;
														break 'b63;
													}
												} else {
													v149 = 4294967295u32;
													break 'b63;
												}
											}
											'b78: {
												if v133 {
													if ((v149 == 4294967295u32)) {
														v220 = orr_r(v128, v127);
														(v212, v213, v214, v215, v216) = (v220, v129, v130, v131, v132);
														break 'b78;
													} else {
														if v133 {
															'b108: {
																v223 = if any(&v127) { 1u32 } else { v129 };
																v224 = if any(&v127) { v149 } else { v130 };
																if v133 {
																	if ((0u32.wrapping_add(v116) < v108)) {
																		(v227, v228) = (0u32, v116);
																		'l119: loop {
																			v231 = v228.wrapping_add(((v149.wrapping_shr(v227 as u32) & 1u32)));
																			if v133 {
																				v242 = v227.wrapping_add(1u32);
																				if v133 {
																					if ((v242.wrapping_add(v116) < v108)) {
																						(v227, v228) = (v242, v231);
																						continue 'l119;
																					} else {
																						v233 = v231;
																						break 'b108;
																					}
																				} else {
																					v233 = v231;
																					break 'b108;
																				}
																			} else {
																				v233 = v231;
																				break 'b108;
																			}
																		}
																	} else {
																		v233 = v116;
																		break 'b108;
																	}
																} else {
																	v233 = v116;
																	break 'b108;
																}
															}
															'b130: {
																v234 = (v233 <= v108);
																if v133 {
																	'b138: {
																		v261 = (0u32.wrapping_add(v116) < v108);
																		if v261 {
																			v264 = if any(&v127) { v234 } else { v261 };
																			v267 = v264;
																			break 'b138;
																		} else {
																			v267 = v261;
																			break 'b138;
																		}
																	}
																	if v267 {
																		(v251, v252, v253) = (0u32, 0u32, v234);
																		'l151: loop {
																			'b159: {
																				if ((((v149.wrapping_shr(v251 as u32) & 1u32)) == 0u32)) {
																					(v271, v272) = (v253, v252);
																					break 'b159;
																				} else {
																					v278 = (((a3.wrapping_add(((48u32.wrapping_add(v252) as u64))) as u64)) as *const u8).read_unaligned();
																					v280 = (((v278 as u32)) == v251);
																					v281 = v252.wrapping_add(1u32);
																					(v271, v272) = (v280, v281);
																					break 'b159;
																				}
																			}
																			if v133 {
																				v283 = v251.wrapping_add(1u32);
																				if v133 {
																					'b179: {
																						v287 = (v283.wrapping_add(v116) < v108);
																						if v287 {
																							v290 = if any(&v127) { v271 } else { v287 };
																							v293 = v290;
																							break 'b179;
																						} else {
																							v293 = v287;
																							break 'b179;
																						}
																					}
																					if v293 {
																						(v251, v252, v253) = (v283, v272, v271);
																						continue 'l151;
																					} else {
																						v258 = v271;
																						break 'b130;
																					}
																				} else {
																					v258 = v271;
																					break 'b130;
																				}
																			} else {
																				v258 = v271;
																				break 'b130;
																			}
																		}
																	} else {
																		v258 = v234;
																		break 'b130;
																	}
																} else {
																	v258 = v234;
																	break 'b130;
																}
															}
															if v133 {
																'b154: {
																	if v258 {
																		if ((v116 != 0u32)) {
																			v306 = (((a3.wrapping_add(((48u32.wrapping_add(v233).wrapping_sub(1u32) as u64))) as u64)) as *const u8).read_unaligned();
																			v307 = (v306 as u32);
																			v309 = (v307 == v108.wrapping_sub(1u32));
																			v312 = v309;
																			break 'b154;
																		} else {
																			v312 = v258;
																			break 'b154;
																		}
																	} else {
																		v312 = v258;
																		break 'b154;
																	}
																}
																'b162: {
																	if v133 {
																		'b165: {
																			v326 = (0u32 < v131);
																			if v326 {
																				v330 = if any(&v127) { ((!v312)) } else { v326 };
																				v333 = v330;
																				break 'b165;
																			} else {
																				v333 = v326;
																				break 'b165;
																			}
																		}
																		if v333 {
																			(v314, v315) = (0u32, v312);
																			'l176: loop {
																				'b186: {
																					v317 = 64u32.wrapping_add(v314.wrapping_mul(16u32));
																					v320 = (((a3.wrapping_add(((v317 as u64))) as u64)) as *const u32).read_unaligned();
																					v322 = (((v320 & 1u32)) != 0u32);
																					if v322 {
																						v340 = (((a3.wrapping_add(((v317.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v342 = if any(&v127) { ((v340 >= v233)) } else { v322 };
																						v345 = v342;
																						break 'b186;
																					} else {
																						v345 = v322;
																						break 'b186;
																					}
																				}
																				'b196: {
																					if v133 {
																						'b199: {
																							v357 = (0u32.wrapping_add(v116) < v108);
																							if v357 {
																								v360 = if any(&v127) { v345 } else { v357 };
																								v363 = v360;
																								break 'b199;
																							} else {
																								v363 = v357;
																								break 'b199;
																							}
																						}
																						if v363 {
																							(v347, v348, v349) = (0u32, 0u32, v345);
																							'l213: loop {
																								'b230: {
																									if ((((v149.wrapping_shr(v347 as u32) & 1u32)) == 0u32)) {
																										(v367, v368) = (v349, v348);
																										break 'b230;
																									} else {
																										v375 = (((a3.wrapping_add(((v317.wrapping_add(8u32).wrapping_add(v348) as u64))) as u64)) as *const u8).read_unaligned();
																										v377 = (((v375 as u32)) == v347);
																										v378 = v348.wrapping_add(1u32);
																										(v367, v368) = (v377, v378);
																										break 'b230;
																									}
																								}
																								if v133 {
																									v380 = v347.wrapping_add(1u32);
																									if v133 {
																										'b248: {
																											v384 = (v380.wrapping_add(v116) < v108);
																											if v384 {
																												v387 = if any(&v127) { v367 } else { v384 };
																												v390 = v387;
																												break 'b248;
																											} else {
																												v390 = v384;
																												break 'b248;
																											}
																										}
																										if v390 {
																											(v347, v348, v349) = (v380, v368, v367);
																											continue 'l213;
																										} else {
																											v354 = v367;
																											break 'b196;
																										}
																									} else {
																										v354 = v367;
																										break 'b196;
																									}
																								} else {
																									v354 = v367;
																									break 'b196;
																								}
																							}
																						} else {
																							v354 = v345;
																							break 'b196;
																						}
																					} else {
																						v354 = v345;
																						break 'b196;
																					}
																				}
																				'b209: {
																					if v133 {
																						if v354 {
																							if ((v116 != 0u32)) {
																								v406 = (((a3.wrapping_add(((v317.wrapping_add(8u32).wrapping_add(v233).wrapping_sub(1u32) as u64))) as u64)) as *const u8).read_unaligned();
																								v407 = (v406 as u32);
																								v409 = (v407 == v108.wrapping_sub(1u32));
																								v396 = v409;
																								break 'b209;
																							} else {
																								v396 = v354;
																								break 'b209;
																							}
																						} else {
																							v396 = v354;
																							break 'b209;
																						}
																					} else {
																						v396 = v315;
																						break 'b209;
																					}
																				}
																				if v133 {
																					v412 = v314.wrapping_add(1u32);
																					if v133 {
																						'b237: {
																							v415 = (v412 < v131);
																							if v415 {
																								v419 = if any(&v127) { ((!v396)) } else { v415 };
																								v422 = v419;
																								break 'b237;
																							} else {
																								v422 = v415;
																								break 'b237;
																							}
																						}
																						if v422 {
																							(v314, v315) = (v412, v396);
																							continue 'l176;
																						} else {
																							v324 = v396;
																							break 'b162;
																						}
																					} else {
																						v324 = v396;
																						break 'b162;
																					}
																				} else {
																					v324 = v396;
																					break 'b162;
																				}
																			}
																		} else {
																			v324 = v312;
																			break 'b162;
																		}
																	} else {
																		v324 = v312;
																		break 'b162;
																	}
																}
																if v133 {
																	if v324 {
																		(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v132);
																		break 'b78;
																	} else {
																		if v133 {
																			'b187: {
																				if ((v131 == 4u32)) {
																					break 'b187;
																				} else {
																					if ((v233 > 8u32)) {
																						break 'b187;
																					} else {
																						if v133 {
																							'b204: {
																								v441 = 64u32.wrapping_add(v131.wrapping_mul(16u32));
																								(((a3.wrapping_add(((v441 as u64))) as u64)) as *mut u32).write_unaligned(1u32);
																								(((a3.wrapping_add(((v441.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v233);
																								v449 = v441.wrapping_add(8u32);
																								(((a3.wrapping_add(((v449 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																								(((a3.wrapping_add(((v441.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																								if v133 {
																									if ((0u32.wrapping_add(v116) < v108)) {
																										(v459, v460) = (0u32, 0u32);
																										'l210: loop {
																											'b226: {
																												if ((((v149.wrapping_shr(v459 as u32) & 1u32)) == 0u32)) {
																													v472 = v460;
																													break 'b226;
																												} else {
																													if v133 {
																														v478 = a3.wrapping_add(((v449.wrapping_add(v460) as u64)));
																														(((v478 as u64)) as *mut u8).write_unaligned(((v459 as u8)));
																														v481 = v460.wrapping_add(1u32);
																														v472 = v481;
																														break 'b226;
																													} else {
																														v472 = v460;
																														break 'b226;
																													}
																												}
																											}
																											if v133 {
																												v484 = v459.wrapping_add(1u32);
																												if v133 {
																													if ((v484.wrapping_add(v116) < v108)) {
																														(v459, v460) = (v484, v472);
																														continue 'l210;
																													} else {
																														break 'b204;
																													}
																												} else {
																													break 'b204;
																												}
																											} else {
																												break 'b204;
																											}
																										}
																									} else {
																										break 'b204;
																									}
																								} else {
																									break 'b204;
																								}
																							}
																							if v133 {
																								'b229: {
																									if ((v116 != 0u32)) {
																										v499 = a3.wrapping_add(((v449.wrapping_add(v233).wrapping_sub(1u32) as u64)));
																										(((v499 as u64)) as *mut u8).write_unaligned(((v108.wrapping_sub(1u32) as u8)));
																										break 'b229;
																									} else {
																										break 'b229;
																									}
																								}
																								v506 = if any(&v127) { v131.wrapping_add(1u32) } else { v131 };
																								(v212, v213, v214, v215, v216) = (v128, v223, v224, v506, v132);
																								break 'b78;
																							} else {
																								(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v132);
																								break 'b78;
																							}
																						} else {
																							(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v132);
																							break 'b78;
																						}
																					}
																				}
																			}
																			v433 = if any(&v127) { false } else { v132 };
																			(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v433);
																			break 'b78;
																		} else {
																			(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v132);
																			break 'b78;
																		}
																	}
																} else {
																	(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v132);
																	break 'b78;
																}
															} else {
																(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v132);
																break 'b78;
															}
														} else {
															(v212, v213, v214, v215, v216) = (v128, v129, v130, v131, v132);
															break 'b78;
														}
													}
												} else {
													(v212, v213, v214, v215, v216) = (v128, v129, v130, v131, v132);
													break 'b78;
												}
											}
											v217 = bic_r(v127, v212);
											v218 = any(&v217);
											if v218 {
												(v127, v128, v129, v130, v131, v132) = (v217, v212, v213, v214, v215, v216);
												continue 'l50;
											} else {
												(v135, v136) = (v215, v216);
												break 'b51;
											}
										}
									} else {
										(v135, v136) = (v119, v120);
										break 'b51;
									}
								}
								if v32 {
									v510 = v118.wrapping_sub(1u32);
									if v32 {
										if ((v510 >= 1u32)) {
											(v118, v119, v120) = (v510, v135, v136);
											continue 'l40;
										} else {
											(v122, v123) = (v135, v136);
											break 'b41;
										}
									} else {
										(v122, v123) = (v135, v136);
										break 'b41;
									}
								} else {
									(v122, v123) = (v135, v136);
									break 'b41;
								}
							}
						} else {
							(v122, v123) = (v61, true);
							break 'b41;
						}
					}
					if v32 {
						'b60: {
							if v32 {
								if ((v122 < 4u32)) {
									v520 = v122;
									'l66: loop {
										'b80: {
											if v32 {
												v531 = 0u32;
												'l79: loop {
													(((a3.wrapping_add(((64u32.wrapping_add(v520.wrapping_mul(16u32)).wrapping_add(v531) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													if v32 {
														v541 = v531.wrapping_add(4u32);
														if v32 {
															if ((v541 < 16u32)) {
																v531 = v541;
																continue 'l79;
															} else {
																break 'b80;
															}
														} else {
															break 'b80;
														}
													} else {
														break 'b80;
													}
												}
											} else {
												break 'b80;
											}
										}
										if v32 {
											v549 = v520.wrapping_add(1u32);
											if v32 {
												if ((v549 < 4u32)) {
													v520 = v549;
													continue 'l66;
												} else {
													break 'b60;
												}
											} else {
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
								} else {
									break 'b60;
								}
							} else {
								break 'b60;
							}
						}
						(((a3.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v122);
						v49 = v123;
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

/// `sk_label_slot`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96d60e46d3ad1276(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v42: R<1>;
	v1 = k;
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
	v13 = ((v11 as u32)).wrapping_sub(1u32);
	v15 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, 0u64, 0u32, a1);
	v17 = and_r((lo::<1, 2>(v15)), splat(v13 as u32));
	(v19, v20) = (v1, v17);
	'l1: loop {
		v21 = any(&v19);
		if v21 {
			v23 = a0.wrapping_add(18768u64);
			v27 = add64(add64(splat64(v23 as u64), mul64(cat_w(v20, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64))), splat64(0u64 as u64));
			v28 = ld_u64((0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v19, v20), 16);
			v29 = ne64(v28, splat64((-1i64 as i64) as u64));
			v30 = v29;
			v31 = and_r(v19, v30);
			v32 = ld_u64(base_on(&v31, 0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)), ix_on(v31, v20), 16);
			v35 = and_r(v29, ne64(v32, a1));
			v36 = and_r(v19, v35);
			v37 = any(&v36);
			if v37 {
				v42 = bsl_r(v36, and_r(add_r(v20, splat(1u32 as u32)), splat(v13 as u32)), v20);
				(v19, v20) = (v36, v42);
				continue 'l1;
			} else {
				return v20;
			}
		} else {
			return v20;
		}
	}
}

/// `own_print`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i971084e7c563b150(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v17: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	v1 = k;
	(v12, v13, v14) = (v1, splat(0u32 as u32), splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(v13, a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v23, v13), 4);
					v31 = ic11a1252513996b9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v39 = bsl_r(v23, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14) = (v23, v39, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return (lo::<1, 2>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `k0_pass_stmts_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i973cde1e793836f3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i85eb4c1bf2c7f1cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `cache_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i981ce767e04151ca(cx: Cx, k: R<1>, a0: R<1>, a1: u32, a2: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = cat_w(a0, R([vdupq_n_u32(0); 1]));
	v34 = mul64(eor_r(v30, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
	v36 = eor_r(v34, splat64(v29.wrapping_mul(14029467366897019727u64) as u64));
	return (lo::<1, 2>(shr64(eor_r(v36, shr64(v36, (29u64 as u32) % 64)), (32u64 as u32) % 64)));
}

/// `atoms_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i982e4932bf88aad1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v37: i32;
	let mut v40: i32;
	let mut v42: i32;
	let mut v43: u32;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v17 = 0u32;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v18.wrapping_add(((v20.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	v28 = (((v18.wrapping_add(((v20.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
	v29 = v24.wrapping_add(v28);
	v33 = (((v18.wrapping_add(((v20.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = v20.wrapping_add(80u32);
	v37 = (((v34 & ((!7u32)))) as i32);
	v40 = (((v18.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
	v42 = v37.wrapping_add(v40.wrapping_mul((8i64 as i32)));
	v43 = (v42 as u32);
	v45 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v47 = and_r((lo::<1, 2>(a2)), splat(v33 as u32));
	(v49, v50, v51, v52) = (v3, v47, splat(v17 as u32), v8);
	'l1: loop {
		'b6: {
			v54 = add_r(splat(v43 as u32), mul_r(splat(8u32 as u32), v50));
			v57 = ld_u32(base_on(&v49, 0u64.wrapping_add((v18 as u64))), ix_on(v49, v54), 1);
			v59 = ceq_r(v57, splat(0u32 as u32));
			v60 = and_r(v49, v59);
			v61 = bsl_r(v60, splat(4294967295u32 as u32), v51);
			v62 = orr_r(v52, v60);
			v63 = bic_r(v49, v62);
			v64 = any(&v63);
			if v64 {
				'b7: {
					v66 = sub_r(v57, splat(1u32 as u32));
					v67 = add_r(v54, splat(4u32 as u32));
					v70 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v63, v67), 1);
					v71 = ceq_r(v70, v45);
					v73 = and_r(v71, cge_r(v66, splat(v24 as u32)));
					v75 = and_r(v73, clt_r(v66, splat(v29 as u32)));
					v76 = v75;
					v77 = and_r(v63, v76);
					v78 = any(&v77);
					if v78 {
						v87 = i6dbedab3f6a9cc43(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v77, a0, sub_r(v66, splat(v24 as u32)), a1);
						v88 = bsl_r(v77, v87, v75);
						v91 = v88;
						break 'b7;
					} else {
						v91 = v75;
						break 'b7;
					}
				}
				v92 = v91;
				v93 = and_r(v63, v92);
				v94 = bsl_r(v93, v66, v61);
				v95 = orr_r(v62, v93);
				(v81, v82) = (v95, v94);
				break 'b6;
			} else {
				(v81, v82) = (v62, v61);
				break 'b6;
			}
		}
		v83 = bic_r(v49, v81);
		v84 = any(&v83);
		if v84 {
			v99 = bsl_r(v83, and_r(add_r(v50, splat(1u32 as u32)), splat(v33 as u32)), v50);
			if v84 {
				(v49, v50, v51, v52) = (v83, v99, v82, v81);
				continue 'l1;
			} else {
				return v82;
			}
		} else {
			return v82;
		}
	}
}

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i992161e2b8aa0bb2(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v23 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
			v25 = cne_r(v23, splat(1u32 as u32));
			v26 = and_r(v0, v25);
			v27 = bic_r(v0, v26);
			v29 = ceq_r(a2, splat(0u32 as u32));
			v30 = bic_r(v27, v29);
			v32 = ceq_r(a2, splat(1u32 as u32));
			v33 = bic_r(v30, v32);
			v36 = bsl_r(v27, bsl_r(v30, bsl_r(v33, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
			v40 = v36;
			break 'b3;
		} else {
			v38 = i3f9fc8ac75cf5e29(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2);
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

/// `rr_lang_name`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99296d28017a5fd9(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v35: u64;
	let mut v40: u32;
	let mut v43: u64;
	let mut v45: u64;
	'b3: {
		v3 = k;
		v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
		v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
		v18 = (cx.fp as u64).wrapping_add(1536);
		core::ptr::write_bytes((v18 as u64) as *mut u8, 0, 24);
		(((v18 as u64)) as *mut u64).write_unaligned(a0);
		v21 = (cx.fp as u64).wrapping_add(1544);
		if ((a1 > 0u32)) {
			v29 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = v29;
			break 'b3;
		} else {
			v32 = 0u32;
			break 'b3;
		}
	}
	(((v21 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v32));
	v35 = (cx.fp as u64).wrapping_add(1548);
	v40 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v35 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v40));
	v43 = (cx.fp as u64).wrapping_add(1552);
	(((v43 as u64)) as *mut u8).write_unaligned((false as u8));
	v45 = (cx.fp as u64).wrapping_add(2560);
	core::ptr::copy((v18 as u64) as *const u8, (v45 as u64) as *mut u8, 24);
	return ;
}

/// `fx_hi`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i993dfc482327666c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v55: R<1>;
	'b3: {
		v0 = k;
		v14 = (l64(a0)[first(&v0) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(8u64 as u64));
			v21 = lda_u64(v20, v0);
			v27 = lda_u32(add64(v21, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			v29 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
			v30 = ceq_r(v29, splat(2u32 as u32));
			v31 = v30;
			v32 = and_r(v0, v31);
			v34 = lda_u32(add64(a0, splat64(36u64 as u64)), v32);
			v36 = and_r(v30, ceq_r(v34, splat(1u32 as u32)));
			v37 = v36;
			v38 = and_r(v0, v37);
			v40 = lda_u32(add64(a0, splat64(32u64 as u64)), v38);
			v43 = and_r(v36, cne_r(v40, splat(0u32 as u32)));
			v44 = and_r(v0, v43);
			v45 = bic_r(v0, v43);
			v46 = lda_u64(v20, v44);
			v51 = lda_u32(add64(v46, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v44);
			v53 = sub_r(v27, bsl_r(v45, splat(0u32 as u32), v51));
			v57 = v53;
			break 'b3;
		} else {
			v55 = i9dc485016827809b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, a1);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `k0_pass_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i999fe25e255a797b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v11: R<1>;
	let mut v25: u64;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v178: u32;
	let mut v181: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v227: u32;
	let mut v232: u32;
	'b3: {
		v11 = k;
		v25 = a2.wrapping_add(20u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v26.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v32 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v33 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v32);
			v35 = (((v33.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v36 = 320u32.wrapping_add(v35);
			v38 = (((v33.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v40 = v36.wrapping_sub(v38).checked_div(4u32).unwrap_or(0);
			v43 = v40;
			break 'b3;
		} else {
			v43 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v43 > 0u32)) {
			v48 = v43;
			break 'b6;
		} else {
			v48 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v49 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v49.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v55 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v56 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v55);
			v58 = (((v56.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v59 = 320u32.wrapping_add(v58);
			v61 = (((v56.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v63 = v59.wrapping_sub(v61).checked_div(4u32).unwrap_or(0);
			v66 = v63;
			break 'b9;
		} else {
			v66 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v66 > v48)) {
			v71 = v66;
			break 'b12;
		} else {
			v71 = v48;
			break 'b12;
		}
	}
	'b15: {
		v72 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v72.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v78 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v79 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v78);
			v81 = (((v79.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v82 = 320u32.wrapping_add(v81);
			v84 = (((v79.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v86 = v82.wrapping_sub(v84).checked_div(4u32).unwrap_or(0);
			v89 = v86;
			break 'b15;
		} else {
			v89 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v89 > v71)) {
			v94 = v89;
			break 'b18;
		} else {
			v94 = v71;
			break 'b18;
		}
	}
	'b21: {
		v95 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v95.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v101 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v102 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v101);
			v104 = (((v102.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v105 = 320u32.wrapping_add(v104);
			v107 = (((v102.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v109 = v105.wrapping_sub(v107).checked_div(4u32).unwrap_or(0);
			v112 = v109;
			break 'b21;
		} else {
			v112 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v112 > v94)) {
			v117 = v112;
			break 'b24;
		} else {
			v117 = v94;
			break 'b24;
		}
	}
	'b27: {
		v118 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v118.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v124 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v124);
			v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v128 = 320u32.wrapping_add(v127);
			v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
			v135 = v132;
			break 'b27;
		} else {
			v135 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v135 > v117)) {
			v140 = v135;
			break 'b30;
		} else {
			v140 = v117;
			break 'b30;
		}
	}
	'b33: {
		v141 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v141.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v147 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v148 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v151 = 320u32.wrapping_add(v150);
			v153 = (((v148.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v155 = v151.wrapping_sub(v153).checked_div(4u32).unwrap_or(0);
			v158 = v155;
			break 'b33;
		} else {
			v158 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v158 > v140)) {
			v163 = v158;
			break 'b36;
		} else {
			v163 = v140;
			break 'b36;
		}
	}
	'b39: {
		v164 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v164.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v170 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v170);
			v173 = (((v171.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v174 = 320u32.wrapping_add(v173);
			v176 = (((v171.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v178 = v174.wrapping_sub(v176).checked_div(4u32).unwrap_or(0);
			v181 = v178;
			break 'b39;
		} else {
			v181 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v181 > v163)) {
			v186 = v181;
			break 'b42;
		} else {
			v186 = v163;
			break 'b42;
		}
	}
	'b45: {
		v187 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v187.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v193 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v194 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v193);
			v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v197 = 320u32.wrapping_add(v196);
			v199 = (((v194.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v201 = v197.wrapping_sub(v199).checked_div(4u32).unwrap_or(0);
			v204 = v201;
			break 'b45;
		} else {
			v204 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v204 > v186)) {
			v209 = v204;
			break 'b48;
		} else {
			v209 = v186;
			break 'b48;
		}
	}
	'b51: {
		v210 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v210.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
			v216 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v217 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v216);
			v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v220 = 320u32.wrapping_add(v219);
			v222 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v224 = v220.wrapping_sub(v222).checked_div(4u32).unwrap_or(0);
			v227 = v224;
			break 'b51;
		} else {
			v227 = 0u32;
			break 'b51;
		}
	}
	'b54: {
		if ((v227 > v209)) {
			v232 = v227;
			break 'b54;
		} else {
			v232 = v209;
			break 'b54;
		}
	}
	return v232;
}

/// `sk_label_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a0993fc7d77f0c4(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v4: R<1>;
	let mut v15: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: u64;
	let mut v68: u64;
	v4 = k;
	v15 = ge64s(a1, splat64((0i64 as i64) as u64));
	v20 = ceq_r(and_r(v15, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
	v21 = and_r(v4, v20);
	v22 = bic_r(v4, v21);
	v23 = any(&v22);
	if v23 {
		v25 = i96d60e46d3ad1276(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v22, a0, a1);
		v26 = a0.wrapping_add(18768u64);
		v29 = add64(splat64(v26 as u64), mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
		v30 = add64(v29, splat64(8u64 as u64));
		v31 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v22, v25), 16);
		v32 = v31;
		v34 = lt64(splat64(a2 as u64), v32);
		v35 = bic_r(v22, v34);
		v36 = bsl_w(v35, v32, splat64(a2 as u64));
		v38 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v22, v25), 16);
		v39 = ne64(v38, a1);
		v42 = orr_r(v39, eq64(v36, splat64(0u64 as u64)));
		v43 = and_r(v22, v42);
		v44 = orr_r(v21, v43);
		v45 = bic_r(v22, v44);
		v46 = any(&v45);
		if v46 {
			v49 = a0.wrapping_add(64u64);
			v51 = mul64(mul64(splat64(2u64 as u64), v32), v36);
			v53 = sub64(v51, mul64(v36, v36));
			v54 = (((v49 as u64)) as *const u64).read_unaligned();
			(((v49 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v54 as u64), v53))[last(&v45)] as u64));
			v57 = v36;
			v58 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v45, v25), 16);
			{ let i = words1(v25); stj_u64(v45, sub64(v58, v57), |j| ((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v62 = eq64(v32, v36);
			v63 = and_r(v45, v62);
			v64 = any(&v63);
			if v64 {
				v67 = a0.wrapping_add(72u64);
				v68 = (((v67 as u64)) as *const u64).read_unaligned();
				(((v67 as u64)) as *mut u64).write_unaligned(v68.wrapping_add(1u64));
				return ;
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

/// `wv_adder`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a136a0b32b5e012(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v32: R<1>;
	let mut v56: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v9 = 0u32;
	v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(v13 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v15), 1);
	v19 = add_r(v18, splat(24u32 as u32));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v19), 1);
	(v24, v25, v26, v27) = (v1, splat(0u32 as u32), splat(v9 as u32), v5);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v36 = cle_r(v25, v22);
				v37 = and_r(v24, v36);
				v38 = any(&v37);
				if v38 {
					v41 = i46559a50e5440e72(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a1, v25);
					v42 = add_r(v41, splat(24u32 as u32));
					v45 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v37, v42), 1);
					v47 = ceq_r(v45, a2);
					v48 = and_r(v37, v47);
					v49 = bsl_r(v48, v41, v26);
					v50 = orr_r(v27, v48);
					v51 = bic_r(v37, v50);
					v52 = any(&v51);
					if v52 {
						v56 = bsl_r(v51, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26, v27) = (v51, v56, v49, v50);
						continue 'l1;
					} else {
						(v30, v31) = (v50, v49);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v1, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `wv_map_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a14dd3f9a91b56a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u64, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v17: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v31: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v19 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a2.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v23 = (((v19.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v23 == 0u32)) {
			v31 = splat(0u32 as u32);
			break 'b3;
		} else {
			v27 = v23.wrapping_sub(1u32);
			v28 = i47c9d3c7d89426cb(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, a3, a4, a5);
			v29 = and_r(v28, splat(v27 as u32));
			(v33, v34, v35, v36, v37) = (v1, splat(0u32 as u32), v29, splat(v17 as u32), v10);
			'l4: loop {
				'b9: {
					v38 = any(&v33);
					if v38 {
						v46 = cle_r(v34, splat(v27 as u32));
						v47 = and_r(v33, v46);
						v48 = any(&v47);
						if v48 {
							'b14: {
								v52 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v35));
								v55 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v47, v52), 1);
								v57 = ceq_r(v55, splat(0u32 as u32));
								v58 = and_r(v47, v57);
								v59 = bsl_r(v58, splat(0u32 as u32), v36);
								v60 = orr_r(v37, v58);
								v61 = bic_r(v47, v60);
								v62 = any(&v61);
								if v62 {
									'b15: {
										v67 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v55.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a3);
										v68 = v67;
										v69 = and_r(v61, v68);
										v70 = any(&v69);
										if v70 {
											v79 = i4be5a01d22f52acb(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v69, a0, a1, a2, a3, v55, a4, a5);
											v80 = bsl_r(v69, v79, v67);
											v83 = v80;
											break 'b15;
										} else {
											v83 = v67;
											break 'b15;
										}
									}
									v84 = v83;
									v85 = and_r(v61, v84);
									v86 = bsl_r(v85, v55, v59);
									v87 = orr_r(v60, v85);
									v88 = bic_r(v61, v87);
									v91 = bsl_r(v88, and_r(add_r(v35, splat(1u32 as u32)), splat(v27 as u32)), v35);
									(v73, v74, v75) = (v87, v91, v86);
									break 'b14;
								} else {
									(v73, v74, v75) = (v60, v35, v59);
									break 'b14;
								}
							}
							v76 = bic_r(v47, v73);
							v77 = any(&v76);
							if v77 {
								v94 = bsl_r(v76, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35, v36, v37) = (v76, v94, v74, v75, v73);
								continue 'l4;
							} else {
								(v40, v41) = (v73, v75);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v1, v40);
				v43 = bsl_r(v42, splat(0u32 as u32), v41);
				v31 = v43;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `consolidate_passes_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a1d2abd9b29b800(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	'b3: {
		v4 = k;
		v11 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v12 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, a1, a2, true);
		v14 = fla((cx.fp as u64).wrapping_add(46080), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(46080), &v4, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v4, 216);
		v17 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, v19);
		v21 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v22 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v23 = fla((cx.fp as u64).wrapping_add(23296), 64);
		i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, v20, v22);
		v25 = fla((cx.fp as u64).wrapping_add(29184), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(29184), &v4, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v4, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, v28);
		v30 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
		v31 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v32 = add64(v30, splat64(12u64 as u64));
		v33 = lda_u32(v32, v4);
		v35 = cge_r(v33, v31);
		v36 = and_r(v4, v35);
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = mul_r(splat(16u32 as u32), v33);
			sta_u32(v32, v37, v40);
			v42 = add64(v30, splat64(16u64 as u64));
			v43 = lda_u32(v42, v37);
			sta_u32(v42, v37, eor_r(v43, splat(1u32 as u32)));
			v47 = bsl_r(v37, clt_r(v40, v31), splat(if false { u32::MAX } else { 0 }));
			v50 = v47;
			break 'b3;
		} else {
			v50 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v50;
}

/// `change_rows_change_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a531c376f6728cf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v118: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v122 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v122);
			v125 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v126 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v125);
			i9f9bb4ad6deb2116(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v69, false, v123, v126, 0u64, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `clif_f17_length`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a6fb9d3e00550a2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v1) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i4e11b528e272a16f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
			v26 = lo::<1, 2>(shr64(v24, (32u64 as u32) % 64));
			v28 = ic65aa92fb2df28ce(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v26, (lo::<1, 2>(v24)), 2u32, 3u32, a3);
			v32 = v28;
			break 'b3;
		} else {
			v30 = i8e32f897a5f4b618(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, v12, v17, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `ow_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a85ec64510758da(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v33: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v63: R<1>;
	'b4: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a3)[first(&v2) & 7] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			(v29, v30, v31, v32) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = clt_r(v30, a4);
						v42 = and_r(v29, v41);
						v43 = any(&v42);
						if v43 {
							v48 = add64(a3, mul64(cat_w(v30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v49 = lda_u32(v48, v42);
							v50 = ie6a3059b97ea9a05(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v42, a0, a1, v49);
							v51 = lda_u32(v48, v42);
							v52 = ie6a3059b97ea9a05(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v42, a0, a2, v51);
							v54 = ne64(v50, v52);
							v55 = and_r(v42, v54);
							v56 = bsl_r(v55, splat(if false { u32::MAX } else { 0 }), v31);
							v57 = orr_r(v32, v55);
							v58 = bic_r(v42, v57);
							v59 = any(&v58);
							if v59 {
								v63 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v58, v63, v56, v57);
								continue 'l3;
							} else {
								(v35, v36) = (v57, v56);
								break 'b9;
							}
						} else {
							(v35, v36) = (v32, v31);
							break 'b9;
						}
					} else {
						(v35, v36) = (v32, v31);
						break 'b9;
					}
				}
				v37 = bic_r(v2, v35);
				v38 = bsl_r(v37, splat(if true { u32::MAX } else { 0 }), v36);
				v27 = v38;
				break 'b4;
			}
		} else {
			v25 = i28a213217943d97c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, v17, a4);
			v27 = v25;
			break 'b4;
		}
	}
	return v27;
}

/// `probe_of_words`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ac5cac59ce48448(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v26: R<2>;
	let mut v46: R<1>;
	v0 = k;
	v9 = fla((cx.fp as u64).wrapping_add(6656), 368);
	v10 = fla((cx.fp as u64).wrapping_add(18432), 368);
	i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
	v12 = fla((cx.fp as u64).wrapping_add(60416), 368);
	cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(60416), &v0, 368);
	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v0, 368);
	v15 = fla((cx.fp as u64).wrapping_add(6960), 368);
	{ let i = words1(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(6960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6832), 368);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(6832)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(6956), 368);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64).wrapping_add(6956)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	(v22, v23) = (v0, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v22);
			if v24 {
				v30 = clt_r(v23, a4);
				v31 = and_r(v22, v30);
				v32 = any(&v31);
				if v32 {
					v35 = fla((cx.fp as u64).wrapping_add(6936), 368);
					v36 = cat_w(v23, R([vdupq_n_u32(0); 1]));
					v39 = shlv64(v36, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v23), R([vdupq_n_u32(0); 1]))), splat(63)));
					v40 = ld_u64(((cx.fp as u64).wrapping_add(6936)) as *const u8, iota(0), 368);
					{ let i = words1(iota(0)); stj_u64(v31, orr_r(v40, v39), |j| (((cx.fp as u64).wrapping_add(6936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					if v32 {
						v46 = bsl_r(v31, add_r(v23, splat(1u32 as u32)), v23);
						(v22, v23) = (v31, v46);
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
		v26 = fla((cx.fp as u64).wrapping_add(30720), 368);
		cpyb((cx.fp as u64).wrapping_add(30720), (cx.fp as u64).wrapping_add(6656), &v0, 368);
		return ;
	}
}

/// `wv_proposer`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b01437a40198105(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: u64;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: u64;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: u64;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: u64;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: u64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v130: R<1>;
	let mut v142: R<2>;
	let mut v146: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v131: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v181: R<1>;
	let mut v186: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v190: R<1>;
	'b5: {
		v0 = k;
		v20 = (l64(a0)[first(&v0) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = (l64(a2)[first(&v0) & 7] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a3)[first(&v0) & 7] as u64);
		v31 = eq64(a3, splat64(v29 as u64));
		v32 = bic_r(v0, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v36 = i5bb078b7ecf99db6(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, a0, a1);
				sta_u32(a2, v0, v36);
				sta_u32(a3, v0, splat(0u32 as u32));
				v39 = add64(a0, splat64(176u64 as u64));
				v40 = lda_u64(v39, v0);
				v44 = lda_u32(add64(v40, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
				v46 = R(core::array::from_fn(|r| vshlq_u32(and_r(v44, splat(33423360u32 as u32)).0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32)))));
				v47 = lda_u64(v39, v0);
				v50 = lda_u32(add64(v47, cat_w(a1, R([vdupq_n_u32(0); 1]))), v0);
				v51 = cne_r(v50, splat(2u32 as u32));
				v53 = orr_r(v51, ceq_r(v46, splat(0u32 as u32)));
				v54 = v53;
				v55 = bic_r(v0, v54);
				v56 = any(&v55);
				if v56 {
					v62 = i1f0a0046b409592f(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v55, a0, a1);
					v63 = bsl_r(v55, v62, v53);
					v66 = v63;
					break 'b6;
				} else {
					v66 = v53;
					break 'b6;
				}
			}
			v67 = v66;
			v68 = and_r(v0, v67);
			v69 = bic_r(v0, v68);
			v70 = any(&v69);
			if v70 {
				'b11: {
					v72 = fla((cx.fp as u64).wrapping_add(10496), 280);
					v73 = lda_u64(v39, v69);
					v75 = lda_u64(add64(a0, splat64(184u64 as u64)), v69);
					v77 = lda_u64(add64(a0, splat64(192u64 as u64)), v69);
					v79 = lda_u32(add64(a0, splat64(200u64 as u64)), v69);
					v80 = add64(a0, splat64(208u64 as u64));
					v81 = lda_u64(v39, v69);
					v85 = lda_u32(add64(v81, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v69);
					v86 = fla((cx.fp as u64).wrapping_add(19456), 280);
					v87 = (l64(a0)[first(&v69) & 7] as u64);
					v89 = eq64(a0, splat64(v87 as u64));
					v90 = bic_r(v69, v89);
					v91 = (l64(v73)[first(&v69) & 7] as u64);
					v93 = eq64(v73, splat64(v91 as u64));
					v94 = bic_r(v69, v93);
					v95 = orr_r(v90, v94);
					v96 = (l64(v75)[first(&v69) & 7] as u64);
					v98 = eq64(v75, splat64(v96 as u64));
					v99 = bic_r(v69, v98);
					v100 = orr_r(v95, v99);
					v101 = (l64(v77)[first(&v69) & 7] as u64);
					v103 = eq64(v77, splat64(v101 as u64));
					v104 = bic_r(v69, v103);
					v105 = orr_r(v100, v104);
					v106 = (l64(v80)[first(&v69) & 7] as u64);
					v108 = eq64(v80, splat64(v106 as u64));
					v109 = bic_r(v69, v108);
					v110 = orr_r(v105, v109);
					v111 = any(&v110);
					if v111 {
						i2c3d226e80a5ecba(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v69, a0, v73, v75, v77, v79, v80, v85, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
						v115 = fla((cx.fp as u64).wrapping_add(48640), 280);
						cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(48640), &v69, 280);
						break 'b11;
					} else {
						ida5eb340aeb8528f(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v69, v87, v91, v96, v101, v79, v106, v85, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
						v119 = fla((cx.fp as u64).wrapping_add(48640), 280);
						cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(48640), &v69, 280);
						break 'b11;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(19456), &v69, 280);
				(v124, v125, v126, v127) = (v69, splat(0u32 as u32), a1, splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v128 = any(&v124);
						if v128 {
							v133 = clt_r(v125, splat(8u32 as u32));
							v134 = R(core::array::from_fn(|r| vshlq_u32(v46.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v125.0[r], vdupq_n_u32(31)))))));
							v137 = and_r(v133, cne_r(v134, splat(0u32 as u32)));
							v138 = and_r(v124, v137);
							v139 = any(&v138);
							if v139 {
								'b20: {
									v142 = lda_u64(v39, v138);
									v146 = lda_u32(add64(v142, cat_w(add_r(v126, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v138);
									v151 = bsl_r(v138, add_r(v126, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v146)))), v126);
									v153 = ceq_r(and_r(v134, splat(1u32 as u32)), splat(0u32 as u32));
									v154 = v153;
									v155 = bic_r(v138, v154);
									v156 = any(&v155);
									if v156 {
										v159 = i1f0a0046b409592f(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v155, a0, v151);
										v160 = bsl_r(v155, v159, v153);
										v163 = v160;
										break 'b20;
									} else {
										v163 = v153;
										break 'b20;
									}
								}
								'b25: {
									v164 = v163;
									v165 = and_r(v138, v164);
									v166 = bic_r(v138, v165);
									v167 = bic_r(v166, v68);
									v168 = any(&v167);
									if v168 {
										v170 = lda_u32(a3, v167);
										sta_u32(a3, v167, add_r(v170, splat(1u32 as u32)));
										v173 = i5bb078b7ecf99db6(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v167, v72, v151);
										v174 = lda_u32(a2, v167);
										v176 = clt_r(v173, v174);
										v177 = and_r(v167, v176);
										v178 = any(&v177);
										if v178 {
											sta_u32(a2, v177, v173);
											v186 = bsl_r(v177, v151, v127);
											v181 = v186;
											break 'b25;
										} else {
											v181 = v127;
											break 'b25;
										}
									} else {
										v181 = v127;
										break 'b25;
									}
								}
								v182 = bic_r(v138, v68);
								v183 = any(&v182);
								if v183 {
									v190 = bsl_r(v182, add_r(v125, splat(1u32 as u32)), v125);
									(v124, v125, v126, v127) = (v182, v190, v151, v181);
									continue 'l12;
								} else {
									v130 = v181;
									break 'b17;
								}
							} else {
								v130 = v127;
								break 'b17;
							}
						} else {
							v130 = v127;
							break 'b17;
						}
					}
					v131 = bsl_r(v69, v130, splat(4294967295u32 as u32));
					v60 = v131;
					break 'b5;
				}
			} else {
				v60 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v58 = i471f8246e8f0f02b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v20, a1, v24, v29);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `wv_held_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b0a959611412897(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	'b5: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = (l64(a1)[first(&v3) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v24 = ceq_r(a4, splat(4294967295u32 as u32));
			v25 = and_r(v3, v24);
			v26 = bic_r(v3, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v33 = fla((cx.fp as u64).wrapping_add(6656), 368);
					v35 = lda_u32(add64(a1, splat64(320u64 as u64)), v26);
					v37 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v35));
					v39 = lda_u32(add64(a1, splat64(324u64 as u64)), v26);
					v42 = add_r(v37, mul_r(mul_r(splat(8u32 as u32), v39), a2));
					v43 = fla((cx.fp as u64).wrapping_add(18432), 368);
					v44 = (l64(a0)[first(&v26) & 7] as u64);
					v46 = eq64(a0, splat64(v44 as u64));
					v47 = bic_r(v26, v46);
					v48 = (l64(a1)[first(&v26) & 7] as u64);
					v50 = eq64(a1, splat64(v48 as u64));
					v51 = bic_r(v26, v50);
					v52 = orr_r(v47, v51);
					v53 = any(&v52);
					if v53 {
						i6b6c1d7f777c99a1(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v26, a0, a4, a1, v42, a3);
						v57 = fla((cx.fp as u64).wrapping_add(61440), 368);
						cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(61440), &v26, 368);
						break 'b8;
					} else {
						i9ac5cac59ce48448(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v26, v44, a4, v48, v42, a3);
						v61 = fla((cx.fp as u64).wrapping_add(61440), 368);
						cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(61440), &v26, 368);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v26, 368);
				v65 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v26, v33);
				v66 = bsl_r(v26, v65, splat(4294967295u32 as u32));
				v31 = v66;
				break 'b5;
			} else {
				v31 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i65ccf7c4c739ed11(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, v16, a2, a3, a4);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `replaced_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b237d4964316726(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u64, a7: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: u64;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v74: R<1>;
	let mut v154: R<1>;
	let mut v196: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v156: u32;
	let mut v161: u64;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v94: R<1>;
	let mut v157: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v100: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v175: u32;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v106: bool;
	let mut v102: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v225: R<2>;
	let mut v229: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v231: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v239: bool;
	let mut v311: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: u64;
	let mut v112: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v233: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v139: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v256: R<1>;
	let mut v328: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v262: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v383: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v334: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v268: bool;
	let mut v264: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v385: u32;
	let mut v390: R<1>;
	let mut v392: u64;
	let mut v393: R<1>;
	let mut v340: bool;
	let mut v336: R<1>;
	let mut v377: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v386: R<1>;
	let mut v387: R<2>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v273: u64;
	let mut v274: R<1>;
	let mut v406: u32;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v345: u64;
	let mut v346: R<1>;
	let mut v301: R<1>;
	let mut v373: R<1>;
	'b5: {
		v2 = k;
		v18 = a2.wrapping_add(600u64);
		v19 = (((v18 as u64)) as *const u64).read_unaligned();
		v20 = mul_r(splat(4u32 as u32), a3);
		v21 = cat_w(v20, R([vdupq_n_u32(0); 1]));
		v25 = ld_u32((0u64.wrapping_add((v19 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v20), 1);
		v27 = ceq_r(v25, splat((0i64 as i32) as u32));
		v28 = and_r(v2, v27);
		v29 = bic_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			'b8: {
				v32 = (((v18 as u64)) as *const u64).read_unaligned();
				v36 = ld_u32((0u64.wrapping_add((v32 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v29, v20), 1);
				v38 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v39 = and_r(v29, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v40 {
									v60 = fla((cx.fp as u64).wrapping_add(7680), 368);
									v61 = fla((cx.fp as u64).wrapping_add(19456), 368);
									if1a031e101428496(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v39, a0, a1, a2, a3, a5);
									v63 = fla((cx.fp as u64).wrapping_add(62976), 368);
									cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(62976), &v39, 368);
									cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(19456), &v39, 368);
									v66 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v39, v60);
									(v69, v70, v71) = (v39, v66, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v72 = any(&v69);
											if v72 {
												v80 = cne_r(v70, splat(4294967295u32 as u32));
												v81 = and_r(v69, v80);
												v82 = any(&v81);
												if v82 {
													'b45: {
														v85 = ia523468331e4d1e1(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v81, a0, a1, v70, a2, a3, a5);
														v86 = v85;
														v87 = and_r(v81, v86);
														v88 = any(&v87);
														if v88 {
															'b53: {
																if ((a6 != 0u64)) {
																	(v104, v105) = (v87, splat(0u32 as u32));
																	'l52: loop {
																		'b68: {
																			v106 = any(&v104);
																			if v106 {
																				v121 = clt_r(v105, splat(a4 as u32));
																				v122 = and_r(v104, v121);
																				v123 = any(&v122);
																				if v123 {
																					v126 = add_r(splat(a7 as u32), v71);
																					v127 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v122, a0, a1, v70);
																					v128 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v122, a0, v127);
																					v130 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v122, 80);
																					v132 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v122, v128, v70, v105);
																					id012129b556a3d4e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v122, a6, v126, v105, v132);
																					v134 = bic_r(v122, v28);
																					v135 = any(&v134);
																					if v135 {
																						v139 = bsl_r(v134, add_r(v105, splat(1u32 as u32)), v105);
																						(v104, v105) = (v134, v139);
																						continue 'l52;
																					} else {
																						break 'b68;
																					}
																				} else {
																					break 'b68;
																				}
																			} else {
																				break 'b68;
																			}
																		}
																		v108 = bic_r(v87, v28);
																		v109 = add_r(splat(a7 as u32), v71);
																		v111 = (((base_on(&v108, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v112 = mul_r(splat(4u32 as u32), v109);
																		{ let i = words1(v112); stj_u32(v108, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v111 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i8aa46838fdf58a4f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v108, a6, v109, splat((-1i64 as i32) as u32));
																		v100 = v108;
																		break 'b53;
																	}
																} else {
																	v100 = v87;
																	break 'b53;
																}
															}
															v102 = bsl_r(v100, add_r(v71, splat(1u32 as u32)), v71);
															v94 = v102;
															break 'b45;
														} else {
															v94 = v71;
															break 'b45;
														}
													}
													v95 = bic_r(v81, v28);
													v96 = any(&v95);
													if v96 {
														v142 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v95, v60);
														v143 = bsl_r(v95, v142, v70);
														(v69, v70, v71) = (v95, v143, v94);
														continue 'l18;
													} else {
														v74 = v94;
														break 'b31;
													}
												} else {
													v74 = v71;
													break 'b31;
												}
											} else {
												v74 = v71;
												break 'b31;
											}
										}
										v75 = bic_r(v39, v28);
										v76 = bsl_r(v75, v74, splat(0u32 as u32));
										v77 = orr_r(v28, v75);
										(v48, v49) = (v77, v76);
										break 'b8;
									}
								} else {
									(v48, v49) = (v28, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v53 = orr_r(v28, v39);
					(v48, v49) = (v53, splat(0u32 as u32));
					break 'b8;
				} else {
					(v48, v49) = (v28, splat(0u32 as u32));
					break 'b8;
				}
			}
			v50 = bic_r(v29, v48);
			v51 = any(&v50);
			if v51 {
				if ((a1 == 4294967295u32)) {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v51 {
									if ((0u32 < a4)) {
										v156 = 0u32;
										'l39: loop {
											v157 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a2, a3, v156);
											i100d67d1fa0827ac(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a6, a7, v156, v157);
											if v51 {
												v175 = v156.wrapping_add(1u32);
												if v51 {
													if ((v175 < a4)) {
														v156 = v175;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v161 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							(((a6.wrapping_add(((v161.wrapping_add(((4u32.wrapping_mul(a7) as u64))) as u64))) as u64)) as *mut i32).write_unaligned((1i64 as i32));
							i8aa46838fdf58a4f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v50, a6, splat(a7 as u32), splat((1i64 as i32) as u32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v154 = bsl_r(v50, splat(1u32 as u32), v49);
					v43 = v154;
					break 'b5;
				} else {
					if v51 {
						v183 = fla((cx.fp as u64).wrapping_add(7424), 368);
						v184 = fla((cx.fp as u64).wrapping_add(19200), 368);
						if1a031e101428496(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, a0, a1, a2, a3, a5);
						v186 = fla((cx.fp as u64).wrapping_add(62976), 368);
						cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(62976), &v50, 368);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(19200), &v50, 368);
						v189 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v50, v183);
						(v192, v193, v194, v195) = (v50, v189, v49, v48);
						'l28: loop {
							'b42: {
								v196 = any(&v192);
								if v196 {
									v204 = cne_r(v193, splat(4294967295u32 as u32));
									v205 = and_r(v192, v204);
									v206 = any(&v205);
									if v206 {
										v209 = ia523468331e4d1e1(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v205, a0, a1, v193, a2, a3, a4);
										v210 = v209;
										v211 = and_r(v205, v210);
										v212 = bsl_r(v211, splat(0u32 as u32), v194);
										v213 = orr_r(v195, v211);
										v214 = bic_r(v205, v213);
										v215 = any(&v214);
										if v215 {
											v218 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v214, v183);
											v219 = bsl_r(v214, v218, v193);
											(v192, v193, v194, v195) = (v214, v219, v212, v213);
											continue 'l28;
										} else {
											(v198, v199) = (v213, v212);
											break 'b42;
										}
									} else {
										(v198, v199) = (v195, v194);
										break 'b42;
									}
								} else {
									(v198, v199) = (v195, v194);
									break 'b42;
								}
							}
							v200 = bic_r(v50, v198);
							v201 = any(&v200);
							if v201 {
								'b77: {
									if ((a5 > 0u32)) {
										v225 = fla((cx.fp as u64).wrapping_add(31232), 368);
										if1a031e101428496(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a0, a1, a2, a3, a5);
										cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(62976), &v200, 368);
										cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(31232), &v200, 368);
										v229 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, v183);
										(v236, v237, v238) = (v200, v229, splat(0u32 as u32));
										'l64: loop {
											v239 = any(&v236);
											if v239 {
												v242 = cne_r(v237, splat(4294967295u32 as u32));
												v243 = and_r(v236, v242);
												v244 = any(&v243);
												if v244 {
													'b88: {
														v247 = ia523468331e4d1e1(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v243, a0, a1, v237, a2, a3, a5);
														v248 = v247;
														v249 = and_r(v243, v248);
														v250 = any(&v249);
														if v250 {
															'b96: {
																if ((a6 != 0u64)) {
																	(v266, v267) = (v249, splat(0u32 as u32));
																	'l95: loop {
																		'b113: {
																			v268 = any(&v266);
																			if v268 {
																				v283 = clt_r(v267, splat(a4 as u32));
																				v284 = and_r(v266, v283);
																				v285 = any(&v284);
																				if v285 {
																					v288 = add_r(splat(a7 as u32), v238);
																					v289 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v284, a0, a1, v237);
																					v290 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v284, a0, v289);
																					v292 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v284, 80);
																					v294 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v284, v290, v237, v267);
																					id012129b556a3d4e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v284, a6, v288, v267, v294);
																					v296 = bic_r(v284, v198);
																					v297 = any(&v296);
																					if v297 {
																						v301 = bsl_r(v296, add_r(v267, splat(1u32 as u32)), v267);
																						(v266, v267) = (v296, v301);
																						continue 'l95;
																					} else {
																						break 'b113;
																					}
																				} else {
																					break 'b113;
																				}
																			} else {
																				break 'b113;
																			}
																		}
																		v270 = bic_r(v249, v198);
																		v271 = add_r(splat(a7 as u32), v238);
																		v273 = (((base_on(&v270, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v274 = mul_r(splat(4u32 as u32), v271);
																		{ let i = words1(v274); stj_u32(v270, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v273 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i8aa46838fdf58a4f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v270, a6, v271, splat((-1i64 as i32) as u32));
																		v262 = v270;
																		break 'b96;
																	}
																} else {
																	v262 = v249;
																	break 'b96;
																}
															}
															v264 = bsl_r(v262, add_r(v238, splat(1u32 as u32)), v238);
															v256 = v264;
															break 'b88;
														} else {
															v256 = v238;
															break 'b88;
														}
													}
													v257 = bic_r(v243, v198);
													v258 = any(&v257);
													if v258 {
														v304 = i9f8a4d65a89922e9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v257, v183);
														v305 = bsl_r(v257, v304, v237);
														(v236, v237, v238) = (v257, v305, v256);
														continue 'l64;
													} else {
														v233 = v256;
														break 'b77;
													}
												} else {
													v233 = v238;
													break 'b77;
												}
											} else {
												v233 = v238;
												break 'b77;
											}
										}
									} else {
										v231 = i721ac3fb850bcf6c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a0, a1);
										(v308, v309, v310) = (v200, splat(0u32 as u32), splat(0u32 as u32));
										'l65: loop {
											v311 = any(&v308);
											if v311 {
												v314 = clt_r(v309, v231);
												v315 = and_r(v308, v314);
												v316 = any(&v315);
												if v316 {
													'b94: {
														v319 = i4b187975a93b44d3(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v315, a0, a1, v309);
														v320 = v319;
														v321 = and_r(v315, v320);
														v322 = any(&v321);
														if v322 {
															'b103: {
																if ((a6 != 0u64)) {
																	(v338, v339) = (v321, splat(0u32 as u32));
																	'l102: loop {
																		'b118: {
																			v340 = any(&v338);
																			if v340 {
																				v355 = clt_r(v339, splat(a4 as u32));
																				v356 = and_r(v338, v355);
																				v357 = any(&v356);
																				if v357 {
																					v360 = add_r(splat(a7 as u32), v310);
																					v361 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v356, a0, a1, v309);
																					v362 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v356, a0, v361);
																					v364 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v356, 80);
																					v366 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v356, v362, v309, v339);
																					id012129b556a3d4e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v356, a6, v360, v339, v366);
																					v368 = bic_r(v356, v198);
																					v369 = any(&v368);
																					if v369 {
																						v373 = bsl_r(v368, add_r(v339, splat(1u32 as u32)), v339);
																						(v338, v339) = (v368, v373);
																						continue 'l102;
																					} else {
																						break 'b118;
																					}
																				} else {
																					break 'b118;
																				}
																			} else {
																				break 'b118;
																			}
																		}
																		v342 = bic_r(v321, v198);
																		v343 = add_r(splat(a7 as u32), v310);
																		v345 = (((base_on(&v342, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v346 = mul_r(splat(4u32 as u32), v343);
																		{ let i = words1(v346); stj_u32(v342, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v345 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		i8aa46838fdf58a4f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v342, a6, v343, splat((-1i64 as i32) as u32));
																		v334 = v342;
																		break 'b103;
																	}
																} else {
																	v334 = v321;
																	break 'b103;
																}
															}
															v336 = bsl_r(v334, add_r(v310, splat(1u32 as u32)), v310);
															v328 = v336;
															break 'b94;
														} else {
															v328 = v310;
															break 'b94;
														}
													}
													v329 = bic_r(v315, v198);
													v330 = any(&v329);
													if v330 {
														v377 = bsl_r(v329, add_r(v309, splat(1u32 as u32)), v309);
														(v308, v309, v310) = (v329, v377, v328);
														continue 'l65;
													} else {
														v233 = v328;
														break 'b77;
													}
												} else {
													v233 = v310;
													break 'b77;
												}
											} else {
												v233 = v310;
												break 'b77;
											}
										}
									}
								}
								'b91: {
									if ((a6 != 0u64)) {
										'b101: {
											if v201 {
												if ((0u32 < a4)) {
													v385 = 0u32;
													'l108: loop {
														v386 = add_r(splat(a7 as u32), v233);
														v387 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a2, a3, v385);
														i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a6, v386, v385, v387);
														if v201 {
															v406 = v385.wrapping_add(1u32);
															if v201 {
																if ((v406 < a4)) {
																	v385 = v406;
																	continue 'l108;
																} else {
																	break 'b101;
																}
															} else {
																break 'b101;
															}
														} else {
															break 'b101;
														}
													}
												} else {
													break 'b101;
												}
											} else {
												break 'b101;
											}
										}
										v390 = add_r(splat(a7 as u32), v233);
										v392 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v393 = mul_r(splat(4u32 as u32), v390);
										{ let i = words1(v393); stj_u32(v200, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v392 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i8aa46838fdf58a4f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v200, a6, v390, splat((1i64 as i32) as u32));
										break 'b91;
									} else {
										break 'b91;
									}
								}
								v383 = bsl_r(v200, add_r(v233, splat(1u32 as u32)), v199);
								v43 = v383;
								break 'b5;
							} else {
								v43 = v199;
								break 'b5;
							}
						}
					} else {
						v43 = v49;
						break 'b5;
					}
				}
			} else {
				v43 = v49;
				break 'b5;
			}
		} else {
			v43 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v43;
}

/// `wv_run_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b384d6d2416a693(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v11 as u32), a2);
	v16 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v12), 4);
	v17 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v16);
	v19 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v17, and_r(a3, splat(268435455u32 as u32)), a4);
	return v19;
}

/// `ch_view_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b71d0e2f823b9cd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v31: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v16 = (l64(a0)[first(&v1) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30) = (v1, splat(0u32 as u32), splat(v11 as u32), v5);
			'l3: loop {
				'b9: {
					v31 = any(&v27);
					if v31 {
						v39 = clt_r(v28, splat(7u32 as u32));
						v40 = and_r(v27, v39);
						v41 = any(&v40);
						if v41 {
							'b12: {
								v47 = add64(a0, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v28)), R([vdupq_n_u32(0); 1])));
								v48 = lda_u32(v47, v40);
								v50 = ne64(cat_w(v48, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
								v51 = v50;
								v52 = and_r(v40, v51);
								v53 = any(&v52);
								if v53 {
									v56 = lda_u32(v47, v52);
									v59 = bsl_r(v52, eq64(cat_w(v56, R([vdupq_n_u32(0); 1])), a1), v50);
									v62 = v59;
									break 'b12;
								} else {
									v62 = v50;
									break 'b12;
								}
							}
							'b15: {
								v63 = v62;
								v64 = and_r(v40, v63);
								v65 = any(&v64);
								if v65 {
									v68 = ceq_r(v28, splat(0u32 as u32));
									v69 = bic_r(v64, v68);
									v70 = ceq_r(v28, splat(2u32 as u32));
									v73 = orr_r(v70, ceq_r(v28, splat(3u32 as u32)));
									v74 = bic_r(v69, v73);
									v78 = bsl_r(v64, ceq_r(bsl_r(v69, bsl_r(v74, splat(3u32 as u32), splat(4u32 as u32)), splat(5u32 as u32)), a2), v62);
									v81 = v78;
									break 'b15;
								} else {
									v81 = v62;
									break 'b15;
								}
							}
							v82 = v81;
							v83 = and_r(v40, v82);
							v84 = bsl_r(v83, v28, v29);
							v85 = orr_r(v30, v83);
							v86 = bic_r(v40, v85);
							v87 = any(&v86);
							if v87 {
								v90 = bsl_r(v86, add_r(v28, splat(1u32 as u32)), v28);
								(v27, v28, v29, v30) = (v86, v90, v84, v85);
								continue 'l3;
							} else {
								(v33, v34) = (v85, v84);
								break 'b9;
							}
						} else {
							(v33, v34) = (v30, v29);
							break 'b9;
						}
					} else {
						(v33, v34) = (v30, v29);
						break 'b9;
					}
				}
				v35 = bic_r(v1, v33);
				v36 = bsl_r(v35, splat(4294967295u32 as u32), v34);
				v25 = v36;
				break 'b4;
			}
		} else {
			v23 = idd26548d97743222(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

