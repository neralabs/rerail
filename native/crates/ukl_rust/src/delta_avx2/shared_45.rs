//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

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

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96b5e8d7b0c7938a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v20: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v37: R<1>;
	let mut v46: bool;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v165: bool;
	let mut v107: bool;
	let mut v138: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v167: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v168: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v186: R<1>;
	let mut v193: bool;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v195: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v232: R<2>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v249: R<1>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v272: bool;
	let mut v287: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v283: R<1>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = ceq_r(a5, splat(4294967295u32 as u32));
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43, v44, v45) = (v32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v46 = any(&v39);
					if v46 {
						v54 = add_r(a1, splat(8u32 as u32));
						v57 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v39, v54), 1);
						v58 = clt_r(v40, v57);
						v61 = and_r(v58, clt_r(v41, splat(2u32 as u32)));
						v62 = and_r(v39, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v66 = i3f9fc8ac75cf5e29(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v62, v28, a2, v40);
								v70 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v40))));
								v73 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v62, v70), 1);
								v74 = ceq_r(v66, splat(4294967295u32 as u32));
								v75 = cne_r(v73, splat(1u32 as u32));
								v77 = and_r(v75, cne_r(v73, splat(4u32 as u32)));
								v81 = orr_r(v74, and_r(v77, cne_r(v73, splat(5u32 as u32))));
								v82 = and_r(v62, v81);
								v83 = bic_r(v62, v82);
								v84 = bic_r(v83, v31);
								v85 = any(&v84);
								if v85 {
									'b18: {
										v89 = ceq_r(v73, splat(1u32 as u32));
										v90 = and_r(v84, v89);
										v91 = bic_r(v84, v89);
										v92 = any(&v90);
										if v92 {
											v103 = if0320ad89935f246(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v90, a0, v28, a2, a3, a4, v40);
											v106 = v103;
											break 'b18;
										} else {
											v106 = splat64(v20 as u64);
											break 'b18;
										}
									}
									'b28: {
										v107 = any(&v91);
										if v107 {
											v109 = add_r(v70, splat(8u32 as u32));
											v112 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v109), 1);
											v113 = cat_w(v112, R([vdupq_n_u32(0); 1]));
											v114 = add_r(v70, splat(12u32 as u32));
											v117 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v114), 1);
											v122 = bsl_w(v91, orr_r(v113, shl64(cat_w(v117, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v106);
											v125 = v122;
											break 'b28;
										} else {
											v125 = v106;
											break 'b28;
										}
									}
									v127 = ceq_r(v41, splat(0u32 as u32));
									v128 = and_r(v84, v127);
									v129 = bic_r(v84, v127);
									v130 = bsl_r(v128, v66, v42);
									v131 = bsl_w(v128, v125, v43);
									v132 = bsl_r(v129, v66, v44);
									v133 = bsl_w(v129, v125, v45);
									v135 = bsl_r(v84, add_r(v41, splat(1u32 as u32)), v41);
									(v95, v96, v97, v98, v99) = (v135, v130, v131, v132, v133);
									break 'b16;
								} else {
									(v95, v96, v97, v98, v99) = (v41, v42, v43, v44, v45);
									break 'b16;
								}
							}
							v100 = bic_r(v62, v31);
							v101 = any(&v100);
							if v101 {
								v138 = bsl_r(v100, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42, v43, v44, v45) = (v100, v138, v95, v96, v97, v98, v99);
								continue 'l3;
							} else {
								(v48, v49, v50, v51, v52) = (v95, v96, v98, v97, v99);
								break 'b9;
							}
						} else {
							(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
							break 'b9;
						}
					} else {
						(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
						break 'b9;
					}
				}
				if v33 {
					v141 = fla((cx.fp as u64).wrapping_add(11776), 368);
					v142 = fla((cx.fp as u64).wrapping_add(23552), 368);
					i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v32, a0, a5);
					v144 = fla((cx.fp as u64).wrapping_add(55296), 368);
					cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(55296), &v32, 368);
					cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23552), &v32, 368);
					v147 = fla((cx.fp as u64).wrapping_add(12080), 368);
					{ let i = words1(iota(0)); stj_u32(v32, v48, |j| (((cx.fp as u64).wrapping_add(12080)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v149 = fla((cx.fp as u64).wrapping_add(12056), 368);
					v150 = cat_w(v49, R([vdupq_n_u32(0); 1]));
					{ let i = words1(iota(0)); stj_u64(v32, orr_r(v150, shl64(cat_w(v50, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(12056)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v155 = fla((cx.fp as u64).wrapping_add(12040), 368);
					{ let i = words1(iota(0)); stj_u64(v32, v51, |j| (((cx.fp as u64).wrapping_add(12040)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v157 = fla((cx.fp as u64).wrapping_add(12048), 368);
					{ let i = words1(iota(0)); stj_u64(v32, v52, |j| (((cx.fp as u64).wrapping_add(12048)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v159 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v32, v141);
					(v162, v163, v164) = (v32, v159, splat(4294967295u32 as u32));
					'l17: loop {
						'b27: {
							v165 = any(&v162);
							if v165 {
								v171 = cne_r(v163, splat(4294967295u32 as u32));
								v172 = and_r(v162, v171);
								v173 = any(&v172);
								if v173 {
									'b32: {
										v177 = cge_r(v163, v164);
										v178 = and_r(v172, v177);
										v179 = bic_r(v172, v178);
										v180 = bic_r(v179, v31);
										v181 = any(&v180);
										if v181 {
											(v190, v191, v192) = (v180, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
											'l31: loop {
												'b39: {
													v193 = any(&v190);
													if v193 {
														v200 = add_r(a1, splat(8u32 as u32));
														v203 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v190, v200), 1);
														v206 = and_r(clt_r(v191, v203), v192);
														v207 = and_r(v190, v206);
														v208 = any(&v207);
														if v208 {
															'b42: {
																v214 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v191))));
																v217 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v207, v214), 1);
																v219 = ceq_r(v217, splat(3u32 as u32));
																v220 = and_r(v207, v219);
																v221 = bic_r(v207, v219);
																v222 = any(&v220);
																if v222 {
																	v225 = if0320ad89935f246(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v220, a0, v28, a2, a5, v163, v191);
																	v226 = add_r(v214, splat(4u32 as u32));
																	v229 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v220, v226), 1);
																	v232 = if0320ad89935f246(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v220, a0, v28, a2, a5, v163, and_r(R(core::array::from_fn(|r| vshlq_u32(v229.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v234 = bsl_r(v220, eq64(v225, v232), v192);
																	v237 = v234;
																	break 'b42;
																} else {
																	v237 = v192;
																	break 'b42;
																}
															}
															'b47: {
																v238 = any(&v221);
																if v238 {
																	'b48: {
																		v240 = ceq_r(v217, splat(4u32 as u32));
																		v243 = orr_r(v240, ceq_r(v217, splat(5u32 as u32)));
																		v244 = and_r(v221, v243);
																		v245 = bic_r(v221, v243);
																		v246 = any(&v244);
																		if v246 {
																			v253 = if0320ad89935f246(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v244, a0, v28, a2, a5, v163, v191);
																			v254 = add_r(v214, splat(8u32 as u32));
																			v257 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v254), 1);
																			v258 = cat_w(v257, R([vdupq_n_u32(0); 1]));
																			v259 = add_r(v214, splat(12u32 as u32));
																			v262 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v259), 1);
																			v268 = bsl_r(v244, eq64(v253, orr_r(v258, shl64(cat_w(v262, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v237);
																			v271 = v268;
																			break 'b48;
																		} else {
																			v271 = v237;
																			break 'b48;
																		}
																	}
																	v272 = any(&v245);
																	if v272 {
																		v275 = ceq_r(v217, splat(1u32 as u32));
																		v276 = and_r(v245, v275);
																		v277 = any(&v276);
																		if v277 {
																			v280 = if0320ad89935f246(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v276, a0, v28, a2, a5, v163, v191);
																			v281 = if0320ad89935f246(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v276, a0, v28, a2, a3, a4, v191);
																			v283 = bsl_r(v276, eq64(v280, v281), v271);
																			v249 = v283;
																			break 'b47;
																		} else {
																			v249 = v271;
																			break 'b47;
																		}
																	} else {
																		v249 = v271;
																		break 'b47;
																	}
																} else {
																	v249 = v237;
																	break 'b47;
																}
															}
															v250 = bic_r(v207, v31);
															v251 = any(&v250);
															if v251 {
																v287 = bsl_r(v250, add_r(v191, splat(1u32 as u32)), v191);
																(v190, v191, v192) = (v250, v287, v249);
																continue 'l31;
															} else {
																v195 = v249;
																break 'b39;
															}
														} else {
															v195 = v192;
															break 'b39;
														}
													} else {
														v195 = v192;
														break 'b39;
													}
												}
												v196 = v195;
												v197 = and_r(v180, v196);
												v198 = bsl_r(v197, v163, v164);
												v186 = v198;
												break 'b32;
											}
										} else {
											v186 = v164;
											break 'b32;
										}
									}
									v187 = bic_r(v172, v31);
									v188 = any(&v187);
									if v188 {
										v290 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v187, v141);
										v291 = bsl_r(v187, v290, v163);
										(v162, v163, v164) = (v187, v291, v186);
										continue 'l17;
									} else {
										v167 = v186;
										break 'b27;
									}
								} else {
									v167 = v164;
									break 'b27;
								}
							} else {
								v167 = v164;
								break 'b27;
							}
						}
						v168 = bsl_r(v32, v167, splat(4294967295u32 as u32));
						v37 = v168;
						break 'b4;
					}
				} else {
					v37 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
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

/// `po_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98d941329d1a5b70(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<2>, a7: bool, a8: R<2>) -> R<1> {
	let mut v7: R<1>;
	let mut v21: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v46: R<2>;
	let mut v50: u32;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v56: R<1>;
	let mut v62: bool;
	let mut v81: bool;
	let mut v64: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v102: bool;
	let mut v636: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v645: u32;
	let mut v646: R<1>;
	let mut v643: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v265: R<1>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v647: u64;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: bool;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v273: R<1>;
	let mut v660: R<2>;
	let mut v664: R<1>;
	let mut v667: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v255: R<1>;
	let mut v294: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: u64;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: u64;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v296: R<1>;
	let mut v669: u32;
	let mut v177: R<2>;
	let mut v181: R<2>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v185: R<2>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v346: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: R<2>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v223: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v337: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v578: R<2>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v594: R<2>;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v415: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v595: R<2>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v551: R<1>;
	let mut v600: R<2>;
	let mut v601: R<1>;
	let mut v604: R<1>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<2>;
	let mut v620: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: u64;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: u64;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v626: R<2>;
	let mut v628: R<2>;
	let mut v630: R<2>;
	let mut v632: R<1>;
	let mut v438: R<2>;
	let mut v442: R<2>;
	let mut v446: R<2>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v473: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: bool;
	let mut v486: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v496: R<1>;
	let mut v487: R<1>;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v521: R<1>;
	let mut v524: R<1>;
	let mut v498: R<1>;
	let mut v525: R<1>;
	'b4: {
		v7 = k;
		v21 = R([vdupq_n_u32(0); 1]);
		v34 = false;
		v36 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
		v37 = add64(a1, splat64(52u64 as u64));
		v38 = lda_u32(v37, v7);
		v40 = ceq_r(v38, splat(64u32 as u32));
		v41 = bic_r(v7, v40);
		v42 = lda_u32(v37, v41);
		v46 = bsl_w(v41, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v42, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
		if a7 {
			v50 = 0u32;
			'l3: loop {
				sta_u8(add64(a6, cat_w(add_r(add_r(v36, splat(88u32 as u32)), splat(v50 as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u8 as u32));
				v56 = add_r(v36, splat(152u32 as u32));
				sta_u32(add64(a6, cat_w(add_r(v56, splat(4u32.wrapping_mul(v50) as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u32 as u32));
				v62 = any(&v7);
				if v62 {
					v64 = v50.wrapping_add(1u32);
					if v62 {
						if ((v64 < 64u32)) {
							v50 = v64;
							continue 'l3;
						} else {
							(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b4;
						}
					} else {
						(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
						break 'b4;
					}
				} else {
					(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b4;
				}
			}
		} else {
			(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v81 = any(&v72);
			if v81 {
				v87 = ne64(v73, v46);
				v88 = and_r(v72, v87);
				v89 = any(&v88);
				if v89 {
					(v94, v95, v96, v97, v98, v99, v100, v101) = (v88, splat(0u32 as u32), v73, v74, v75, v76, v77, splat(if false { u32::MAX } else { 0 }));
					'l16: loop {
						'b26: {
							v102 = any(&v94);
							if v102 {
								v113 = lda_u32(v37, v94);
								v115 = clt_r(v95, v113);
								v116 = and_r(v94, v115);
								v117 = any(&v116);
								if v117 {
									'b37: {
										v120 = cat_w(v95, R([vdupq_n_u32(0); 1]));
										v124 = ne64(and_r(shrv64(v96, and_r(lo::<1, 2>(v120), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
										v125 = and_r(v116, v124);
										v126 = bic_r(v116, v125);
										v127 = bic_r(v126, v97);
										v128 = any(&v127);
										if v128 {
											'b43: {
												v131 = fla((cx.fp as u64).wrapping_add(13056), 4);
												v132 = i4e3c1f994b6f5edf(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v127, a0, a1, v95, v96, v131);
												v133 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(13056)) as *const u32).add(8 * r))));
												v134 = ceq_r(v133, splat(0u32 as u32));
												v135 = v134;
												v136 = bic_r(v127, v135);
												v137 = any(&v136);
												if v137 {
													v149 = i4802d58a786b50be(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v136, a0, a1, v95, v96);
													v151 = bsl_r(v136, ceq_r(v149, R([vdupq_n_u32(0); 1])), v134);
													v154 = v151;
													break 'b43;
												} else {
													v154 = v134;
													break 'b43;
												}
											}
											v155 = v154;
											v156 = and_r(v127, v155);
											v157 = orr_r(v125, v156);
											v158 = bic_r(v127, v157);
											v159 = bic_r(v158, v97);
											v160 = any(&v159);
											if v160 {
												'b61: {
													v162 = fla((cx.fp as u64).wrapping_add(13312), 48);
													v163 = fla((cx.fp as u64).wrapping_add(14848), 48);
													v164 = (l64(a0)[first(&v159) & 7] as u64);
													v166 = eq64(a0, splat64(v164 as u64));
													v167 = bic_r(v159, v166);
													v168 = (l64(a1)[first(&v159) & 7] as u64);
													v170 = eq64(a1, splat64(v168 as u64));
													v171 = bic_r(v159, v170);
													v172 = orr_r(v167, v171);
													v173 = any(&v172);
													if v173 {
														i3e2175c166a9dbe9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v159, a0, a1, v95, v96);
														v177 = fla((cx.fp as u64).wrapping_add(34304), 48);
														cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(34304), &v159, 48);
														break 'b61;
													} else {
														ieedc9869f954eaaa(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v159, v164, v168, v95, v96);
														v181 = fla((cx.fp as u64).wrapping_add(34304), 48);
														cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(34304), &v159, 48);
														break 'b61;
													}
												}
												cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(14848), &v159, 48);
												v185 = fla((cx.fp as u64).wrapping_add(13356), 48);
												v186 = ld_u32(((cx.fp as u64).wrapping_add(13356)) as *const u8, iota(0), 48);
												v188 = ceq_r(v186, splat(0u32 as u32));
												v189 = and_r(v159, v188);
												v190 = bsl_r(v189, splat(if false { u32::MAX } else { 0 }), v98);
												v191 = orr_r(v97, v189);
												v192 = bic_r(v159, v157);
												v193 = bic_r(v192, v191);
												v194 = any(&v193);
												if v194 {
													'b79: {
														v196 = id8ae96e5d06482a4(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v193, v162, v99, v100);
														v197 = bsl_w(v193, v196, v99);
														v198 = fla((cx.fp as u64).wrapping_add(13320), 48);
														v199 = ld_u64(((cx.fp as u64).wrapping_add(13320)) as *const u8, iota(0), 48);
														v200 = ge64(splat64(4294967295u64 as u64), v100);
														v203 = and_r(v200, ge64(splat64(4294967295u64 as u64), v199));
														v204 = and_r(v193, v203);
														v206 = shr64(mul64(v100, v199), (16u64 as u32) % 64);
														v207 = bic_r(v193, v157);
														v208 = bic_r(v207, v204);
														v209 = any(&v208);
														if v209 {
															v213 = ge64(v100, v199);
															v214 = bic_r(v208, v213);
															v215 = bsl_w(v214, v199, v100);
															v216 = bsl_w(v214, v100, v199);
															v218 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v208, shr64(v215, (16u64 as u32) % 64), v216);
															v219 = bsl_w(v208, v218, v206);
															v222 = v219;
															break 'b79;
														} else {
															v222 = v206;
															break 'b79;
														}
													}
													'b92: {
														v223 = bsl_w(v193, v222, v100);
														if a7 {
															v228 = add64(a6, cat_w(add_r(add_r(v36, splat(88u32 as u32)), v95), R([vdupq_n_u32(0); 1])));
															v229 = fla((cx.fp as u64).wrapping_add(13352), 48);
															v230 = ld_u32(((cx.fp as u64).wrapping_add(13352)) as *const u8, iota(0), 48);
															sta_u8(v228, v193, and_r(v230, splat(0xff)));
															v233 = add_r(v36, splat(152u32 as u32));
															v237 = add64(a6, cat_w(add_r(v233, mul_r(splat(4u32 as u32), v95)), R([vdupq_n_u32(0); 1])));
															v238 = fla((cx.fp as u64).wrapping_add(13336), 48);
															v239 = ld_u64(((cx.fp as u64).wrapping_add(13336)) as *const u8, iota(0), 48);
															v241 = lt64(splat64(4294967295u64 as u64), v239);
															v242 = bic_r(v193, v241);
															v243 = ld_u64(((cx.fp as u64).wrapping_add(13336)) as *const u8, iota(0), 48);
															sta_u32(v237, v193, bsl_r(v242, (lo::<1, 2>(v243)), splat(4294967295u32 as u32)));
															break 'b92;
														} else {
															break 'b92;
														}
													}
													v251 = bsl_w(v193, orr_r(v96, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v120), splat(63)))), v96);
													v252 = bsl_r(v193, splat(if true { u32::MAX } else { 0 }), v101);
													(v140, v141, v142, v143, v144, v145) = (v191, v251, v190, v197, v223, v252);
													break 'b37;
												} else {
													(v140, v141, v142, v143, v144, v145) = (v191, v96, v190, v99, v100, v101);
													break 'b37;
												}
											} else {
												(v140, v141, v142, v143, v144, v145) = (v97, v96, v98, v99, v100, v101);
												break 'b37;
											}
										} else {
											(v140, v141, v142, v143, v144, v145) = (v97, v96, v98, v99, v100, v101);
											break 'b37;
										}
									}
									v146 = bic_r(v116, v140);
									v147 = any(&v146);
									if v147 {
										v255 = bsl_r(v146, add_r(v95, splat(1u32 as u32)), v95);
										(v94, v95, v96, v97, v98, v99, v100, v101) = (v146, v255, v141, v140, v142, v143, v144, v145);
										continue 'l16;
									} else {
										(v104, v105, v106, v107, v108, v109) = (v140, v145, v141, v142, v143, v144);
										break 'b26;
									}
								} else {
									(v104, v105, v106, v107, v108, v109) = (v97, v101, v96, v98, v99, v100);
									break 'b26;
								}
							} else {
								(v104, v105, v106, v107, v108, v109) = (v97, v101, v96, v98, v99, v100);
								break 'b26;
							}
						}
						'b40: {
							v110 = bic_r(v88, v104);
							v111 = any(&v110);
							if v111 {
								v258 = v105;
								v259 = and_r(v110, v258);
								v260 = bic_r(v110, v259);
								v261 = bic_r(v260, v104);
								v262 = any(&v261);
								if v262 {
									v275 = fla((cx.fp as u64).wrapping_add(13056), 48);
									{ let i = words1(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v277 = fla((cx.fp as u64).wrapping_add(13064), 48);
									{ let i = words1(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v279 = fla((cx.fp as u64).wrapping_add(13072), 48);
									{ let i = words1(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v281 = fla((cx.fp as u64).wrapping_add(13080), 48);
									{ let i = words1(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v283 = fla((cx.fp as u64).wrapping_add(13088), 48);
									{ let i = words1(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v285 = fla((cx.fp as u64).wrapping_add(13096), 48);
									{ let i = words1(iota(0)); stj_u32(v261, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v287 = fla((cx.fp as u64).wrapping_add(13100), 48);
									{ let i = words1(iota(0)); stj_u32(v261, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									(v291, v292, v293) = (v261, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
									'l46: loop {
										'b58: {
											v294 = any(&v291);
											if v294 {
												v298 = lda_u32(v37, v291);
												v299 = clt_r(v292, v298);
												v302 = and_r(v299, ceq_r(v293, R([vdupq_n_u32(0); 1])));
												v303 = and_r(v291, v302);
												v304 = any(&v303);
												if v304 {
													'b69: {
														v310 = eq64(and_r(shrv64(v106, and_r(lo::<1, 2>(cat_w(v292, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
														v311 = v310;
														v312 = and_r(v303, v311);
														v313 = any(&v312);
														if v313 {
															v316 = iae88ecaab9b7c2a1(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v312, a0, a1, v292);
															v317 = bsl_r(v312, v316, v310);
															v320 = v317;
															break 'b69;
														} else {
															v320 = v310;
															break 'b69;
														}
													}
													'b80: {
														v321 = v320;
														v322 = and_r(v303, v321);
														v323 = any(&v322);
														if v323 {
															v325 = i4802d58a786b50be(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v322, a0, a1, v292, v106);
															v326 = bsl_r(v322, v325, v320);
															v329 = v326;
															break 'b80;
														} else {
															v329 = v320;
															break 'b80;
														}
													}
													v330 = v329;
													v331 = and_r(v303, v330);
													v332 = bsl_r(v331, splat(if true { u32::MAX } else { 0 }), v293);
													v333 = bic_r(v303, v104);
													v334 = any(&v333);
													if v334 {
														v337 = bsl_r(v333, add_r(v292, splat(1u32 as u32)), v292);
														(v291, v292, v293) = (v333, v337, v332);
														continue 'l46;
													} else {
														v296 = v332;
														break 'b58;
													}
												} else {
													v296 = v293;
													break 'b58;
												}
											} else {
												v296 = v293;
												break 'b58;
											}
										}
										(v340, v341, v342, v343, v344, v345) = (v261, splat(0u32 as u32), v104, v107, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }));
										'l64: loop {
											'b78: {
												v346 = any(&v340);
												if v346 {
													v356 = clt_r(v341, splat(64u32 as u32));
													v357 = and_r(v340, v356);
													v358 = any(&v357);
													if v358 {
														'b89: {
															v362 = ceq_r(a3, splat(2u32 as u32));
															v363 = and_r(v357, v362);
															v364 = bic_r(v357, v362);
															v366 = lda_u64(add64(a1, splat64(16u64 as u64)), v363);
															v371 = lda_u8(add64(v366, cat_w(add_r(add_r(v36, splat(24u32 as u32)), v341), R([vdupq_n_u32(0); 1]))), v363);
															v373 = bsl_r(v364, v341, v371);
															v374 = lda_u32(v37, v357);
															v375 = cge_r(v373, v374);
															v380 = orr_r(v375, ne64(and_r(shrv64(v106, and_r(lo::<1, 2>(cat_w(v373, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
															v381 = v380;
															v382 = bic_r(v357, v381);
															v383 = any(&v382);
															if v383 {
																v386 = iae88ecaab9b7c2a1(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v382, a0, a1, v373);
																v388 = bsl_r(v382, ceq_r(v386, R([vdupq_n_u32(0); 1])), v380);
																v391 = v388;
																break 'b89;
															} else {
																v391 = v380;
																break 'b89;
															}
														}
														'b99: {
															v392 = v391;
															v393 = and_r(v357, v392);
															v394 = bic_r(v357, v393);
															v395 = bic_r(v394, v342);
															v396 = any(&v395);
															if v396 {
																'b101: {
																	v398 = v296;
																	v399 = and_r(v395, v398);
																	v400 = any(&v399);
																	if v400 {
																		v410 = i4802d58a786b50be(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v399, a0, a1, v373, v106);
																		v412 = bsl_r(v399, ceq_r(v410, R([vdupq_n_u32(0); 1])), v296);
																		v415 = v412;
																		break 'b101;
																	} else {
																		v415 = v296;
																		break 'b101;
																	}
																}
																v416 = v415;
																v417 = and_r(v395, v416);
																v418 = orr_r(v393, v417);
																v419 = bic_r(v395, v418);
																v420 = bic_r(v419, v342);
																v421 = any(&v420);
																if v421 {
																	'b111: {
																		v423 = fla((cx.fp as u64).wrapping_add(15616), 48);
																		v424 = fla((cx.fp as u64).wrapping_add(17152), 48);
																		v425 = (l64(a0)[first(&v420) & 7] as u64);
																		v427 = eq64(a0, splat64(v425 as u64));
																		v428 = bic_r(v420, v427);
																		v429 = (l64(a1)[first(&v420) & 7] as u64);
																		v431 = eq64(a1, splat64(v429 as u64));
																		v432 = bic_r(v420, v431);
																		v433 = orr_r(v428, v432);
																		v434 = any(&v433);
																		if v434 {
																			i3e2175c166a9dbe9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v420, a0, a1, v373, v106);
																			v438 = fla((cx.fp as u64).wrapping_add(34304), 48);
																			cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(34304), &v420, 48);
																			break 'b111;
																		} else {
																			ieedc9869f954eaaa(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v420, v425, v429, v373, v106);
																			v442 = fla((cx.fp as u64).wrapping_add(34304), 48);
																			cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(34304), &v420, 48);
																			break 'b111;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(17152), &v420, 48);
																	v446 = fla((cx.fp as u64).wrapping_add(15660), 48);
																	v447 = ld_u32(((cx.fp as u64).wrapping_add(15660)) as *const u8, iota(0), 48);
																	v449 = ceq_r(v447, splat(0u32 as u32));
																	v450 = and_r(v420, v449);
																	v451 = bsl_r(v450, splat(if false { u32::MAX } else { 0 }), v343);
																	v452 = orr_r(v342, v450);
																	v453 = bic_r(v420, v418);
																	v454 = bic_r(v453, v452);
																	v455 = any(&v454);
																	if v455 {
																		'b118: {
																			v457 = fla((cx.fp as u64).wrapping_add(18688), 4);
																			v458 = i4e3c1f994b6f5edf(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v454, a0, a1, v373, v106, v457);
																			v459 = cne_r(v458, splat(0u32 as u32));
																			v460 = and_r(v459, splat(1));
																			v462 = ceq_r(v344, splat(4294967295u32 as u32));
																			v463 = bic_r(v454, v462);
																			v464 = any(&v463);
																			if v464 {
																				'b121: {
																					v468 = cne_r(a3, splat(1u32 as u32));
																					v469 = bic_r(v463, v468);
																					v470 = any(&v469);
																					if v470 {
																						'b126: {
																							v480 = and_r(v459, ceq_r(v345, R([vdupq_n_u32(0); 1])));
																							v481 = v480;
																							v482 = bic_r(v469, v481);
																							v483 = any(&v482);
																							if v483 {
																								'b127: {
																									v490 = ceq_r(v460, and_r(v345, splat(1)));
																									v491 = v490;
																									v492 = and_r(v482, v491);
																									v493 = any(&v492);
																									if v493 {
																										v500 = fla((cx.fp as u64).wrapping_add(19968), 48);
																										cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(15616), &v492, 48);
																										v502 = ld_u64(((cx.fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																										v503 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v492, v502, 65536u64);
																										v504 = fla((cx.fp as u64).wrapping_add(19976), 48);
																										v505 = ld_u64(((cx.fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																										v506 = add64(v503, v505);
																										v508 = lt64(v506, v503);
																										v509 = bic_r(v492, v508);
																										v510 = bsl_w(v509, v506, splat64(18446744073709551615u64 as u64));
																										cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(13056), &v492, 48);
																										v512 = ld_u64(((cx.fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																										v513 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v492, v512, 65536u64);
																										v514 = ld_u64(((cx.fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																										v515 = add64(v513, v514);
																										v517 = lt64(v515, v513);
																										v518 = bic_r(v492, v517);
																										v521 = bsl_r(v492, lt64(v510, bsl_w(v518, v515, splat64(18446744073709551615u64 as u64))), v490);
																										v524 = v521;
																										break 'b127;
																									} else {
																										v524 = v490;
																										break 'b127;
																									}
																								}
																								v525 = bsl_r(v482, v524, v480);
																								v496 = v525;
																								break 'b126;
																							} else {
																								v496 = v480;
																								break 'b126;
																							}
																						}
																						v498 = bsl_r(v469, and_r(v496, splat(1)), splat((0i64 as i32) as u32));
																						v486 = v498;
																						break 'b121;
																					} else {
																						v486 = splat((0i64 as i32) as u32);
																						break 'b121;
																					}
																				}
																				v487 = bsl_r(v463, v486, splat((1i64 as i32) as u32));
																				v473 = v487;
																				break 'b118;
																			} else {
																				v473 = splat((1i64 as i32) as u32);
																				break 'b118;
																			}
																		}
																		v475 = cne_r(v473, R([vdupq_n_u32(0); 1]));
																		v476 = and_r(v454, v475);
																		v477 = any(&v476);
																		if v477 {
																			v527 = bsl_r(v476, v373, v344);
																			v528 = ld_u64(((cx.fp as u64).wrapping_add(15616)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v476, v528, |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v530 = fla((cx.fp as u64).wrapping_add(15624), 48);
																			v531 = ld_u64(((cx.fp as u64).wrapping_add(15624)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v476, v531, |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v533 = fla((cx.fp as u64).wrapping_add(15632), 48);
																			v534 = ld_u64(((cx.fp as u64).wrapping_add(15632)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v476, v534, |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v536 = fla((cx.fp as u64).wrapping_add(15640), 48);
																			v537 = ld_u64(((cx.fp as u64).wrapping_add(15640)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v476, v537, |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v539 = fla((cx.fp as u64).wrapping_add(15648), 48);
																			v540 = ld_u64(((cx.fp as u64).wrapping_add(15648)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v476, v540, |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v542 = fla((cx.fp as u64).wrapping_add(15656), 48);
																			v543 = ld_u32(((cx.fp as u64).wrapping_add(15656)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u32(v476, v543, |j| (((cx.fp as u64).wrapping_add(13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v545 = ld_u32(((cx.fp as u64).wrapping_add(15660)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u32(v476, v545, |j| (((cx.fp as u64).wrapping_add(13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v547 = bsl_r(v476, v459, v345);
																			(v403, v404, v405, v406) = (v452, v451, v527, v547);
																			break 'b99;
																		} else {
																			(v403, v404, v405, v406) = (v452, v451, v344, v345);
																			break 'b99;
																		}
																	} else {
																		(v403, v404, v405, v406) = (v452, v451, v344, v345);
																		break 'b99;
																	}
																} else {
																	(v403, v404, v405, v406) = (v342, v343, v344, v345);
																	break 'b99;
																}
															} else {
																(v403, v404, v405, v406) = (v342, v343, v344, v345);
																break 'b99;
															}
														}
														v407 = bic_r(v357, v403);
														v408 = any(&v407);
														if v408 {
															v551 = bsl_r(v407, add_r(v341, splat(1u32 as u32)), v341);
															(v340, v341, v342, v343, v344, v345) = (v407, v551, v403, v404, v405, v406);
															continue 'l64;
														} else {
															(v348, v349, v350, v351) = (v403, v405, v404, v406);
															break 'b78;
														}
													} else {
														(v348, v349, v350, v351) = (v342, v344, v343, v345);
														break 'b78;
													}
												} else {
													(v348, v349, v350, v351) = (v342, v344, v343, v345);
													break 'b78;
												}
											}
											v352 = bic_r(v261, v348);
											v353 = any(&v352);
											if v353 {
												v555 = ceq_r(v349, splat(4294967295u32 as u32));
												v556 = and_r(v352, v555);
												v557 = bsl_r(v556, splat(if false { u32::MAX } else { 0 }), v350);
												v558 = orr_r(v348, v556);
												v559 = bic_r(v352, v259);
												v560 = bic_r(v559, v558);
												v561 = any(&v560);
												if v561 {
													'b100: {
														v565 = ceq_r(v351, R([vdupq_n_u32(0); 1]));
														v566 = and_r(v560, v565);
														v568 = bsl_r(v566, add_r(v78, splat(1u32 as u32)), v78);
														v569 = id8ae96e5d06482a4(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v560, v275, v108, v109);
														v570 = bsl_w(v560, v569, v108);
														v571 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 48);
														v572 = ge64(splat64(4294967295u64 as u64), v109);
														v575 = and_r(v572, ge64(splat64(4294967295u64 as u64), v571));
														v576 = and_r(v560, v575);
														v578 = shr64(mul64(v109, v571), (16u64 as u32) % 64);
														v579 = bic_r(v560, v259);
														v580 = bic_r(v579, v576);
														v581 = any(&v580);
														if v581 {
															v585 = ge64(v109, v571);
															v586 = bic_r(v580, v585);
															v587 = bsl_w(v586, v571, v109);
															v588 = bsl_w(v586, v109, v571);
															v590 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v580, shr64(v587, (16u64 as u32) % 64), v588);
															v591 = bsl_w(v580, v590, v578);
															v594 = v591;
															break 'b100;
														} else {
															v594 = v578;
															break 'b100;
														}
													}
													'b108: {
														v595 = bsl_w(v560, v594, v109);
														if a7 {
															v600 = add64(a6, cat_w(add_r(add_r(v36, splat(88u32 as u32)), v349), R([vdupq_n_u32(0); 1])));
															v601 = ld_u32(((cx.fp as u64).wrapping_add(13096)) as *const u8, iota(0), 48);
															sta_u8(v600, v560, and_r(v601, splat(0xff)));
															v604 = add_r(v36, splat(152u32 as u32));
															v608 = add64(a6, cat_w(add_r(v604, mul_r(splat(4u32 as u32), v349)), R([vdupq_n_u32(0); 1])));
															v609 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 48);
															v611 = lt64(splat64(4294967295u64 as u64), v609);
															v612 = bic_r(v560, v611);
															v613 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 48);
															sta_u32(v608, v560, bsl_r(v612, (lo::<1, 2>(v613)), splat(4294967295u32 as u32)));
															v620 = add64(a6, cat_w(add_r(add_r(v36, splat(24u32 as u32)), v79), R([vdupq_n_u32(0); 1])));
															sta_u8(v620, v560, and_r(v349, splat(0xff)));
															break 'b108;
														} else {
															break 'b108;
														}
													}
													v626 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v349, R([vdupq_n_u32(0); 1]))), splat(63)));
													v628 = bsl_w(v560, orr_r(v80, v626), v80);
													v630 = bsl_w(v560, orr_r(v106, v626), v106);
													v632 = bsl_r(v560, add_r(v79, splat(1u32 as u32)), v79);
													(v265, v266, v267, v268, v269, v270, v271, v272) = (v558, v630, v557, v570, v595, v568, v632, v628);
													break 'b40;
												} else {
													(v265, v266, v267, v268, v269, v270, v271, v272) = (v558, v106, v557, v108, v109, v78, v79, v80);
													break 'b40;
												}
											} else {
												(v265, v266, v267, v268, v269, v270, v271, v272) = (v348, v106, v350, v108, v109, v78, v79, v80);
												break 'b40;
											}
										}
									}
								} else {
									(v265, v266, v267, v268, v269, v270, v271, v272) = (v104, v106, v107, v108, v109, v78, v79, v80);
									break 'b40;
								}
							} else {
								(v265, v266, v267, v268, v269, v270, v271, v272) = (v104, v106, v107, v108, v109, v78, v79, v80);
								break 'b40;
							}
						}
						v273 = bic_r(v88, v265);
						(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v273, v266, v265, v267, v268, v269, v270, v271, v272);
						continue 'l4;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		'b23: {
			v83 = bic_r(v7, v74);
			v84 = any(&v83);
			if v84 {
				'b29: {
					if a7 {
						if v84 {
							(v645, v646) = (0u32, v79);
							'l34: loop {
								'b47: {
									v647 = (v645 as u64);
									v651 = eq64(and_r(shr64(v80, (v647 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v652 = and_r(v83, v651);
									v653 = any(&v652);
									if v653 {
										v660 = add64(a6, cat_w(add_r(add_r(v36, splat(24u32 as u32)), v646), R([vdupq_n_u32(0); 1])));
										sta_u8(v660, v652, splat(((v645 as u8)) as u32));
										v664 = bsl_r(v652, add_r(v646, splat(1u32 as u32)), v646);
										v667 = v664;
										break 'b47;
									} else {
										v667 = v646;
										break 'b47;
									}
								}
								if v84 {
									v669 = v645.wrapping_add(1u32);
									if v84 {
										if ((v669 < 64u32)) {
											(v645, v646) = (v669, v667);
											continue 'l34;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
						} else {
							break 'b29;
						}
					} else {
						break 'b29;
					}
				}
				sta_u64(a4, v83, v76);
				sta_u32(a5, v83, v78);
				sta_u32(a8, v83, v79);
				v643 = bsl_r(v83, splat(if true { u32::MAX } else { 0 }), v75);
				v636 = v643;
				break 'b23;
			} else {
				v636 = v75;
				break 'b23;
			}
		}
		return v636;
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

/// `po_joins`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i998fd29875b975b0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v7: u64;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v3 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = i56d467ace28287b2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v3, a0, a1, a2);
		v10 = (((v7.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
		v12 = ne64(v8, splat64(((v10 as i64)) as u64));
		v13 = v12;
		v14 = and_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = (((v7.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v21 = bsl_r(v14, ne64(v8, splat64(((v18 as i64)) as u64)), v12);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		v25 = v24;
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v30 = (((v7.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v33 = bsl_r(v26, ne64(v8, splat64(((v30 as i64)) as u64)), v24);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v24;
			break 'b6;
		}
	}
	return v36;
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

