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

/// `probe_price`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9673429f9013ff7d(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	v3 = k;
	(v13, v14, v15) = (v3, a1, splat64(0u64 as u64));
	'l1: loop {
		v16 = any(&v13);
		if v16 {
			v19 = cne_r(v14, splat(4294967295u32 as u32));
			v20 = and_r(v13, v19);
			v21 = any(&v20);
			if v21 {
				'b8: {
					v24 = fla(cx.fp as u64 + 6912, 80);
					v25 = fla(cx.fp as u64 + 9472, 80);
					if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v20, a0, v14);
					v27 = fla(cx.fp as u64 + 22016, 80);
					cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v20, 80);
					cpy(at((cx.fp as u64 + 6912), iota(0), 80), at((cx.fp as u64 + 9472), iota(0), 80), &v20, 80);
					v31 = and_r((lo::<1, 2>(a2)), splat(15u32 as u32));
					v32 = fla(cx.fp as u64 + 6976, 80);
					v33 = cne_r(ld_u8(((cx.fp as u64 + 6976)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
					v34 = v33;
					v35 = and_r(v20, v34);
					v36 = bic_r(v20, v34);
					v37 = cgt_r(a3, splat(0u32 as u32));
					v38 = v37;
					v39 = and_r(v35, v38);
					v40 = ld_u64(((cx.fp as u64 + 6912)) as *const u8, iota(0), 80);
					v45 = lda_u64(add64(v40, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v31)), R([vdupq_n_u32(0); 1]))), v39);
					v48 = and_r(and_r(v37, ne64(v45, splat64(0u64 as u64))), splat(1));
					v49 = any(&v36);
					if v49 {
						v52 = i4aab9a0ed5fc5b64(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v36, v24, a2, a3);
						v54 = bsl_r(v36, and_r(v52, splat(1)), v48);
						v57 = v54;
						break 'b8;
					} else {
						v57 = v48;
						break 'b8;
					}
				}
				v59 = cne_r(v57, R([vdupq_n_u32(0); 1]));
				v60 = bic_r(v20, v59);
				v61 = fla(cx.fp as u64 + 6960, 80);
				v62 = ld_u32(((cx.fp as u64 + 6960)) as *const u8, iota(0), 80);
				v63 = fla(cx.fp as u64 + 6956, 80);
				v64 = ld_u32(((cx.fp as u64 + 6956)) as *const u8, iota(0), 80);
				v69 = bsl_w(v20, add64(v15, bsl_w(v60, cat_w(sub_r(v62, v64), R([vdupq_n_u32(0); 1])), splat64(1u64 as u64))), v15);
				v70 = fla(cx.fp as u64 + 6964, 80);
				v71 = ld_u32(((cx.fp as u64 + 6964)) as *const u8, iota(0), 80);
				v72 = bsl_r(v20, v71, v14);
				(v13, v14, v15) = (v20, v72, v69);
				continue 'l1;
			} else {
				return v15;
			}
		} else {
			return v15;
		}
	}
}

/// `wv_group_work`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i968ad8b7515e0f21(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: u32;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	'b3: {
		v1 = k;
		v16 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, a6), 1);
		v17 = cne_r(v16, splat(2u32 as u32));
		v18 = v17;
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			v23 = (((a4.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v27 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v23 as u32), a5), splat(0u32 as u32))));
			v30 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v19, v27), 1);
			v31 = i4ce748229fe43cc9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v19, a1, v30);
			v33 = bsl_r(v19, ceq_r(v31, splat(0u32 as u32)), v17);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v17;
			break 'b3;
		}
	}
	'b6: {
		v37 = v36;
		v38 = and_r(v1, v37);
		v39 = bic_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			v42 = fla(cx.fp as u64 + 8448, 4);
			{ let i = words1(iota(0)); stj_u32(v39, splat(0u32 as u32), |j| (((cx.fp as u64 + 8448)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v44 = fla(cx.fp as u64 + 8704, 4);
			{ let i = words1(iota(0)); stj_u32(v39, splat(0u32 as u32), |j| (((cx.fp as u64 + 8704)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v46 = fla(cx.fp as u64 + 9216, 280);
			i0114e1d132db2539(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v39, a0, a1, a2, a4, a5, a3);
			v48 = fla(cx.fp as u64 + 36352, 280);
			cpy(at((cx.fp as u64 + 9216), iota(0), 280), at((cx.fp as u64 + 36352), iota(0), 280), &v39, 280);
			v50 = i640bd0a4c8d2b34e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v39, v46, a6, v42, v44);
			v51 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 8704)) as *const u32).add(8 * r))));
			v53 = cne_r(v50, splat(4294967295u32 as u32));
			v54 = and_r(v39, v53);
			v55 = bic_r(v39, v53);
			v56 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 8448)) as *const u32).add(8 * r))));
			v59 = bsl_r(v39, add_r(v51, bsl_r(v55, splat(0u32 as u32), v56)), splat(0u32 as u32));
			v62 = v59;
			break 'b6;
		} else {
			v62 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v62;
}

/// `wv_row_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96be207f264ff31c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v64: bool;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v66: R<1>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v86: R<1>;
	let mut v91: R<1>;
	let mut v68: R<1>;
	let mut v95: R<1>;
	'b4: {
		v1 = k;
		v19 = (l64(a0)[first(&v1)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = (l64(a1)[first(&v1)] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v1, v25);
		v27 = orr_r(v22, v26);
		v28 = (l64(a2)[first(&v1)] as u64);
		v30 = eq64(a2, splat64(v28 as u64));
		v31 = bic_r(v1, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a3)[first(&v1)] as u64);
		v35 = eq64(a3, splat64(v33 as u64));
		v36 = bic_r(v1, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a4)[first(&v1)] as u64);
		v40 = eq64(a4, splat64(v38 as u64));
		v41 = bic_r(v1, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a5)[first(&v1)] as u64);
		v45 = eq64(a5, splat64(v43 as u64));
		v46 = bic_r(v1, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a6)[first(&v1)] as u64);
		v50 = eq64(a6, splat64(v48 as u64));
		v51 = bic_r(v1, v50);
		v52 = orr_r(v47, v51);
		v53 = any(&v52);
		if v53 {
			v55 = eor_r(splat(2654435769u32 as u32), a9);
			(v61, v62, v63) = (v1, splat(0u32 as u32), v55);
			'l3: loop {
				'b9: {
					v64 = any(&v61);
					if v64 {
						v73 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v61);
						v75 = clt_r(v62, v73);
						v76 = and_r(v61, v75);
						v77 = any(&v76);
						if v77 {
							v80 = (words1(v62)[first(&v76)] as u32);
							v81 = i4372b048686add20(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v76, a0, a1, a2, a3, a4, a5, a6, a7, a8, v80);
							v82 = v81;
							v86 = bsl_r(v76, mul_r(eor_r(v63, (lo::<1, 2>(v82))), splat(2246822519u32 as u32)), v63);
							v91 = bsl_r(v76, mul_r(eor_r(v86, (lo::<1, 2>(shr64(v82, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v63);
							if v77 {
								v95 = bsl_r(v76, add_r(v62, splat(1u32 as u32)), v62);
								(v61, v62, v63) = (v76, v95, v91);
								continue 'l3;
							} else {
								v66 = v91;
								break 'b9;
							}
						} else {
							v66 = v63;
							break 'b9;
						}
					} else {
						v66 = v63;
						break 'b9;
					}
				}
				v68 = eor_r(v66, R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v59 = v68;
				break 'b4;
			}
		} else {
			v57 = i3d26ce8af3570eb5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v19, v23, v28, v33, v38, v43, v48, a7, a8, a9);
			v59 = v57;
			break 'b4;
		}
	}
	return v59;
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

/// `consolidate_encplan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i971a40276d49d3a4(cx: Cx) {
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
	i26f209b6626a3cab(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i972732dd4d8b687d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v78: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	'b4: {
		v1 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v22 = (l64(a0)[first(&v1)] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = (l64(a1)[first(&v1)] as u64);
		v28 = eq64(a1, splat64(v26 as u64));
		v29 = bic_r(v1, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a2)[first(&v1)] as u64);
		v33 = eq64(a2, splat64(v31 as u64));
		v34 = bic_r(v1, v33);
		v35 = orr_r(v30, v34);
		v36 = (l64(a3)[first(&v1)] as u64);
		v38 = eq64(a3, splat64(v36 as u64));
		v39 = bic_r(v1, v38);
		v40 = orr_r(v35, v39);
		v41 = (l64(a4)[first(&v1)] as u64);
		v43 = eq64(a4, splat64(v41 as u64));
		v44 = bic_r(v1, v43);
		v45 = orr_r(v40, v44);
		v46 = (l64(a5)[first(&v1)] as u64);
		v48 = eq64(a5, splat64(v46 as u64));
		v49 = bic_r(v1, v48);
		v50 = orr_r(v45, v49);
		v51 = (l64(a6)[first(&v1)] as u64);
		v53 = eq64(a6, splat64(v51 as u64));
		v54 = bic_r(v1, v53);
		v55 = orr_r(v50, v54);
		v56 = (l64(a7)[first(&v1)] as u64);
		v58 = eq64(a7, splat64(v56 as u64));
		v59 = bic_r(v1, v58);
		v60 = orr_r(v55, v59);
		v61 = any(&v60);
		if v61 {
			v64 = lda_u32(add64(a7, splat64(320u64 as u64)), v1);
			v65 = sub_r(v64, splat(1u32 as u32));
			v66 = i96be207f264ff31c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
			v67 = and_r(v66, v65);
			(v73, v74, v75, v76, v77) = (v1, splat(0u32 as u32), v67, splat(v21 as u32), v15);
			'l3: loop {
				'b9: {
					v78 = any(&v73);
					if v78 {
						v86 = cle_r(v74, v65);
						v87 = and_r(v73, v86);
						v88 = any(&v87);
						if v88 {
							'b12: {
								v97 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v75), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v87);
								v99 = ceq_r(v97, splat(0u32 as u32));
								v100 = and_r(v87, v99);
								v101 = bsl_r(v100, splat(4294967295u32 as u32), v76);
								v102 = orr_r(v77, v100);
								v103 = bic_r(v87, v102);
								v104 = any(&v103);
								if v104 {
									v108 = i345e9b30fedfb0c1(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v103, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v97, splat(1u32 as u32)), a11, a12);
									v109 = v108;
									v110 = and_r(v103, v109);
									v111 = bsl_r(v110, v75, v101);
									v112 = orr_r(v102, v110);
									v113 = bic_r(v103, v112);
									v116 = bsl_r(v113, and_r(add_r(v75, splat(1u32 as u32)), v65), v75);
									(v119, v120, v121) = (v112, v116, v111);
									break 'b12;
								} else {
									(v119, v120, v121) = (v102, v75, v101);
									break 'b12;
								}
							}
							v122 = bic_r(v87, v119);
							v123 = any(&v122);
							if v123 {
								v126 = bsl_r(v122, add_r(v74, splat(1u32 as u32)), v74);
								(v73, v74, v75, v76, v77) = (v122, v126, v120, v121, v119);
								continue 'l3;
							} else {
								(v80, v81) = (v119, v121);
								break 'b9;
							}
						} else {
							(v80, v81) = (v77, v76);
							break 'b9;
						}
					} else {
						(v80, v81) = (v77, v76);
						break 'b9;
					}
				}
				v82 = bic_r(v1, v80);
				v83 = bsl_r(v82, splat(4294967295u32 as u32), v81);
				v71 = v83;
				break 'b4;
			}
		} else {
			v69 = i8f6a4cf1d3bc3bd1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v22, v26, v31, v36, v41, v46, v51, v56, a8, a9, a10, a11, a12);
			v71 = v69;
			break 'b4;
		}
	}
	return v71;
}

/// `enc_b`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i974ded51f4fc49f9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	'b5: {
		v1 = k;
		v8 = 0i64;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a1)[first(&v1)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = a3;
				v21 = and_r(v1, v20);
				v22 = lda_u32(a1, v21);
				v25 = and_r(a3, ceq_r(v22, splat(0u32 as u32)));
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v35 = lda_u32(add64(a1, splat64(16u64 as u64)), v26);
					v37 = i2c834ab7089b788c(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v26, a0, add_r(v35, a2), splat(0u32 as u32));
					v40 = v37;
					break 'b6;
				} else {
					v40 = splat64(v8 as u64);
					break 'b6;
				}
			}
			v41 = bsl_w(v27, splat64((0i64 as i64) as u64), v40);
			v32 = v41;
			break 'b5;
		} else {
			v30 = ibd493f44ef85b32c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, v13, a2, a3);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `src_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97667266ee40fc80(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: R<2>;
	let mut v31: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = i9136e0b9ec5ed93e(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, v9, a1, a2);
			v31 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = fla(cx.fp as u64 + 7936, 80);
				v17 = fla(cx.fp as u64 + 7424, 4);
				v18 = fla(cx.fp as u64 + 7680, 1);
				v19 = fla(cx.fp as u64 + 10496, 80);
				v20 = (l64(v17)[first(&v1)] as u64);
				v22 = eq64(v17, splat64(v20 as u64));
				v23 = bic_r(v1, v22);
				v24 = (l64(v18)[first(&v1)] as u64);
				v26 = eq64(v18, splat64(v24 as u64));
				v27 = bic_r(v1, v26);
				v28 = orr_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					i7008615afab438f1(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, splat64(a0 as u64), a1, v17, v18);
					v34 = fla(cx.fp as u64 + 30208, 80);
					cpy(at((cx.fp as u64 + 10496), iota(0), 80), at((cx.fp as u64 + 30208), iota(0), 80), &v1, 80);
					break 'b6;
				} else {
					i26b42a92c5931f53(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, a0, a1, v20, v24);
					v38 = fla(cx.fp as u64 + 30208, 80);
					cpy(at((cx.fp as u64 + 10496), iota(0), 80), at((cx.fp as u64 + 30208), iota(0), 80), &v1, 80);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7936), iota(0), 80), at((cx.fp as u64 + 10496), iota(0), 80), &v1, 80);
				v42 = cne_r(ld_u8(((cx.fp as u64 + 7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
				v43 = v42;
				v44 = and_r(v1, v43);
				v45 = bic_r(v1, v43);
				v46 = any(&v44);
				if v46 {
					v48 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 7424)) as *const u32).add(8 * r))));
					v49 = i64148e5bb506cdd7(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v44, a0, v11, v48, a2);
					v52 = v49;
					break 'b9;
				} else {
					v52 = splat64(v7 as u64);
					break 'b9;
				}
			}
			v53 = any(&v45);
			if v53 {
				v55 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 7424)) as *const u32).add(8 * r))));
				v56 = ifb53bc974dbe54ac(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v45, v16, v55, a2);
				v57 = bsl_w(v45, v56, v52);
				v31 = v57;
				break 'b3;
			} else {
				v31 = v52;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `k0_is_shape`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9769d874318ad4b5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	'b5: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = add64(a0, splat64(200u64 as u64));
				v17 = lda_u64(v16, v2);
				v18 = eq64(v17, splat64((0i64 as i64) as u64));
				v19 = v18;
				v20 = bic_r(v2, v19);
				v21 = any(&v20);
				if v21 {
					v27 = i38d8e66992ee72fd(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v20, a0, a1);
					v30 = bsl_r(v20, cne_r(and_r(v27, splat(65535u32 as u32)), splat(18u32 as u32)), v18);
					v33 = v30;
					break 'b6;
				} else {
					v33 = v18;
					break 'b6;
				}
			}
			v34 = v33;
			v35 = and_r(v2, v34);
			v36 = bic_r(v2, v35);
			v37 = any(&v36);
			if v37 {
				'b11: {
					v39 = i8761f7d8b0aef176(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v36, a0, a1, 2u32);
					v40 = cne_r(v39, splat(4294967295u32 as u32));
					v41 = v40;
					v42 = and_r(v36, v41);
					v43 = any(&v42);
					if v43 {
						v46 = ib398c505c9a43621(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v42, a0, v39);
						v47 = lda_u64(v16, v42);
						v49 = bsl_r(v42, eq64(v46, v47), v40);
						v52 = v49;
						break 'b11;
					} else {
						v52 = v40;
						break 'b11;
					}
				}
				v53 = bsl_r(v36, v52, splat(if false { u32::MAX } else { 0 }));
				v25 = v53;
				break 'b5;
			} else {
				v25 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v23 = i40dd3f4f563993ef(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, a1);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `wave_head_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97a7ffecb1ad299a(cx: Cx) {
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
	i85f440adcbae90b3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_of2`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97d0d46151edf6b7(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32, a5: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	v1 = k;
	v9 = fla(cx.fp as u64 + 6912, 368);
	v10 = (cx.fp as u64 + 18688);
	i5f2da8883094a88b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a1);
	v12 = (cx.fp as u64 + 60416);
	{ let f = [(v12 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v10 as u64) as *mut u8, 368); }
	cpy(at((cx.fp as u64 + 6912), iota(0), 368), [(v10 as u64); 8], &v1, 368);
	v15 = fla(cx.fp as u64 + 7216, 368);
	{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7192, 368);
	v18 = (a2 as u64);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 7176, 368);
	{ let i = words1(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 7184, 368);
	{ let i = words1(iota(0)); stj_u64(v1, a5, |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 30720, 368);
	cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6912), iota(0), 368), &v1, 368);
	return ;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97d9f6a6cad0f389(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v48: u32;
	let mut v50: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	'b5: {
		v0 = k;
		v15 = (l64(a0)[first(&v0)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(184u64 as u64));
			v22 = lda_u32(v21, v0);
			v24 = ceq_r(v22, splat(4294967295u32 as u32));
			v25 = and_r(v0, v24);
			v26 = bic_r(v0, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v33 = fla(cx.fp as u64 + 8192, 368);
					v34 = lda_u32(v21, v26);
					v35 = fla(cx.fp as u64 + 19968, 368);
					v36 = (l64(a0)[first(&v26)] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v26, v38);
					v40 = any(&v39);
					if v40 {
						v43 = (words1(v34)[first(&v26)] as u32);
						ifcdee67b45af4554(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v26, a0, v43, 0u32, a1, 1u32, a2);
						v45 = fla(cx.fp as u64 + 63488, 368);
						cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v26, 368);
						break 'b8;
					} else {
						v48 = (words1(v34)[first(&v26)] as u32);
						i97d0d46151edf6b7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v26, v36, v48, 0u32, a1, 1u32, a2);
						v50 = fla(cx.fp as u64 + 63488, 368);
						cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v26, 368);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v26, 368);
				v54 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v26, v33);
				(v56, v57, v58, v59) = (v26, v54, splat(4294967295u32 as u32), v25);
				'l9: loop {
					'b14: {
						v60 = any(&v56);
						if v60 {
							v68 = cne_r(v57, splat(4294967295u32 as u32));
							v69 = and_r(v56, v68);
							v70 = any(&v69);
							if v70 {
								'b17: {
									v73 = lda_u32(v21, v69);
									v74 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v69, a0, v73, v57, splat(2u32 as u32));
									v75 = eq64(v74, a3);
									v76 = v75;
									v77 = and_r(v69, v76);
									v78 = any(&v77);
									if v78 {
										v81 = lda_u32(v21, v77);
										v82 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v77, a0, v81, v57, splat(3u32 as u32));
										v84 = bsl_r(v77, eq64(v82, a4), v75);
										v87 = v84;
										break 'b17;
									} else {
										v87 = v75;
										break 'b17;
									}
								}
								'b20: {
									v88 = v87;
									v89 = and_r(v69, v88);
									v90 = any(&v89);
									if v90 {
										v92 = lda_u32(v21, v89);
										v93 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v89, a0, v92, v57, splat(4u32 as u32));
										v96 = bsl_r(v89, eq64(v93, cat_w(a5, R([vdupq_n_u32(0); 1]))), v87);
										v99 = v96;
										break 'b20;
									} else {
										v99 = v87;
										break 'b20;
									}
								}
								'b23: {
									v100 = v99;
									v101 = and_r(v69, v100);
									v102 = any(&v101);
									if v102 {
										v104 = lda_u32(v21, v101);
										v105 = if1761dabb6693350(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v101, a0, v104, v57, splat(5u32 as u32));
										v107 = bsl_r(v101, (lo::<1, 2>(v105)), v58);
										v108 = orr_r(v59, v101);
										(v111, v112) = (v108, v107);
										break 'b23;
									} else {
										(v111, v112) = (v59, v58);
										break 'b23;
									}
								}
								v113 = bic_r(v69, v111);
								v114 = any(&v113);
								if v114 {
									v116 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v113, v33);
									v117 = bsl_r(v113, v116, v57);
									(v56, v57, v58, v59) = (v113, v117, v112, v111);
									continue 'l9;
								} else {
									(v62, v63) = (v111, v112);
									break 'b14;
								}
							} else {
								(v62, v63) = (v59, v58);
								break 'b14;
							}
						} else {
							(v62, v63) = (v59, v58);
							break 'b14;
						}
					}
					v64 = bic_r(v26, v62);
					v65 = bsl_r(v64, splat(4294967295u32 as u32), v63);
					v31 = v65;
					break 'b5;
				}
			} else {
				v31 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v29 = iba124ff9333e2af7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97e5fa354d1ec1db(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: u32;
	let mut v46: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v115: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<1>;
	let mut v120: R<1>;
	let mut v122: u32;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: u64;
	let mut v151: R<2>;
	let mut v196: R<1>;
	'b5: {
		v5 = k;
		v24 = (l64(a0)[first(&v5)] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v5, v26);
		v28 = (l64(a1)[first(&v5)] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v5, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v5)] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v5, v35);
		v37 = orr_r(v32, v36);
		v38 = any(&v37);
		if v38 {
			'b6: {
				v40 = 4u32.wrapping_mul(a3);
				v46 = lda_u32(add64(a1, splat64((((44u32.wrapping_add(v40).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v52 = lda_u32(add64(a1, splat64((((60u32.wrapping_add(v40).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v54 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
				v55 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v52, v54, 4u32);
				v56 = lo::<1, 2>(v55);
				v58 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v52, add_r(v54, splat(4u32 as u32)), 4u32);
				v59 = lo::<1, 2>(v58);
				v64 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v67 = sub_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v64, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v54);
				v69 = clt_r(splat(4u32 as u32), v67);
				v70 = bic_r(v5, v69);
				v71 = bsl_r(v70, v67, splat(4u32 as u32));
				v73 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v75 = ceq_r(v73, splat(0u32 as u32));
				v76 = bic_r(v5, v75);
				v77 = any(&v76);
				if v77 {
					v85 = add_r(v56, mul_r(splat(2u32 as u32), sub_r(v73, splat(1u32 as u32))));
					v87 = clt_r(v85, v59);
					v88 = bic_r(v76, v87);
					v90 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v76, a0, v46, bsl_r(v88, v59, v85), 2u32);
					v92 = bsl_r(v76, (lo::<1, 2>(v90)), splat(0u32 as u32));
					v95 = v92;
					break 'b6;
				} else {
					v95 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v97 = add_r(v56, mul_r(splat(2u32 as u32), v73));
			v99 = clt_r(v97, v59);
			v100 = bic_r(v5, v99);
			v102 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v46, bsl_r(v100, v59, v97), 2u32);
			v103 = lo::<1, 2>(v102);
			v105 = add_r(v56, mul_r(splat(2u32 as u32), v71));
			v108 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
			(v110, v111, v112) = (v5, v95, v95);
			'l7: loop {
				'b12: {
					v113 = any(&v110);
					if v113 {
						v154 = clt_r(v111, v103);
						v155 = and_r(v110, v154);
						v156 = any(&v155);
						if v156 {
							v159 = add_r(v105, v111);
							v161 = clt_r(v159, v59);
							v162 = bic_r(v155, v161);
							v164 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v155, a0, v46, bsl_r(v162, v59, v159), 8u32);
							v165 = orr_r(v164, splat64(9259542123273814144u64 as u64));
							v168 = sub64(v165, and_r(v108, splat64(((!9259542123273814144u64)) as u64)));
							v170 = and_r(mvn_r(v164), v108);
							v172 = mvn_r(eor_r(v164, v108));
							v176 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v170, and_r(v172, mvn_r(v168))));
							v177 = sub_r(v103, v111);
							v179 = cge_r(v177, splat(8u32 as u32));
							v180 = bic_r(v155, v179);
							v188 = bsl_w(v180, and_r(v176, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v177), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v176);
							v189 = { let w0 = l64(v188); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v192 = bsl_r(v155, add_r(v112, (lo::<1, 2>(v189))), v112);
							if v156 {
								v196 = bsl_r(v155, add_r(v111, splat(8u32 as u32)), v111);
								(v110, v111, v112) = (v155, v196, v192);
								continue 'l7;
							} else {
								v115 = v192;
								break 'b12;
							}
						} else {
							v115 = v112;
							break 'b12;
						}
					} else {
						v115 = v112;
						break 'b12;
					}
				}
				v120 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v122 = (v40.wrapping_add(16u32) & 31u32);
				v124 = and_r(R(core::array::from_fn(|r| vshlq_u32(v120.0[r], vdupq_n_s32(-(((v122 as u32) % 32) as i32))))), splat(15u32 as u32));
				v127 = add_r(v56, mul_r(splat(2u32 as u32), sub_r(v71, splat(1u32 as u32))));
				v129 = clt_r(v127, v59);
				v130 = bic_r(v5, v129);
				v132 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v46, bsl_r(v130, v59, v127), 2u32);
				v134 = add_r(v105, (lo::<1, 2>(v132)));
				v136 = add_r(v134, mul_r(v115, v124));
				v138 = clt_r(v136, v59);
				v139 = bic_r(v5, v138);
				v141 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v46, bsl_r(v139, v59, v136), 8u32);
				v143 = cge_r(v124, splat(8u32 as u32));
				v144 = bic_r(v5, v143);
				v145 = (!0u64);
				v151 = and_r(v141, bsl_w(v144, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v124, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v145 as u64)));
				v81 = v151;
				break 'b5;
			}
		} else {
			v79 = i108566c37977c378(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v24, v28, v33, a3, a4);
			v81 = v79;
			break 'b5;
		}
	}
	return v81;
}

/// `room_of_room_of_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9812c889c80dbd16(cx: Cx) {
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
	i537af8392390b929(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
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

/// `consolidate_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98519d2b03a9c0e4(cx: Cx) {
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
	i0b7519b43f4c934a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9862fb540fb8256f(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v12: R<1>;
	let mut v24: u64;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v138: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v166: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v168: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v169: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v263: bool;
	let mut v202: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v291: R<2>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v307: R<1>;
	let mut v322: bool;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<2>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v324: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v387: bool;
	let mut v347: bool;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v389: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v399: u32;
	let mut v400: R<2>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v416: bool;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v418: R<1>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v505: R<1>;
	let mut v433: R<2>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v440: R<2>;
	let mut v447: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: u64;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v451: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v526: R<2>;
	let mut v530: R<2>;
	let mut v543: bool;
	let mut v534: R<2>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v538: R<1>;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: bool;
	let mut v545: R<1>;
	let mut v464: R<1>;
	let mut v561: u32;
	let mut v562: R<2>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v578: bool;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: bool;
	let mut v580: R<1>;
	let mut v595: R<2>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v602: R<2>;
	let mut v609: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v613: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<2>;
	let mut v618: R<1>;
	let mut v623: bool;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: bool;
	let mut v625: R<2>;
	let mut v652: R<1>;
	let mut v639: R<2>;
	let mut v640: u32;
	let mut v641: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v626: R<2>;
	let mut v627: u32;
	let mut v628: R<2>;
	let mut v630: R<1>;
	let mut v648: R<1>;
	'b4: {
		v12 = k;
		v24 = 0u64;
		v31 = (l64(a0)[first(&v12)] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v12, v33);
		v35 = any(&v34);
		if v35 {
			v38 = lda_u32(add64(a0, splat64(308u64 as u64)), v12);
			(v44, v45, v46) = (v12, v38, splat(0u32 as u32));
			'l3: loop {
				v47 = any(&v44);
				if v47 {
					v50 = cne_r(v45, splat(4294967295u32 as u32));
					v51 = and_r(v44, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = fla(cx.fp as u64 + 768, 80);
							v56 = fla(cx.fp as u64 + 3328, 80);
							v57 = (l64(a0)[first(&v51)] as u64);
							v59 = eq64(a0, splat64(v57 as u64));
							v60 = bic_r(v51, v59);
							v61 = any(&v60);
							if v61 {
								i58938a7268705b63(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v51, a0, v45);
								v65 = fla(cx.fp as u64 + 17920, 80);
								cpy(at((cx.fp as u64 + 3328), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v51, 80);
								break 'b11;
							} else {
								if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v51, v57, v45);
								v69 = fla(cx.fp as u64 + 17920, 80);
								cpy(at((cx.fp as u64 + 3328), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v51, 80);
								break 'b11;
							}
						}
						cpy(at((cx.fp as u64 + 768), iota(0), 80), at((cx.fp as u64 + 3328), iota(0), 80), &v51, 80);
						v73 = fla(cx.fp as u64 + 816, 80);
						v74 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
						v75 = fla(cx.fp as u64 + 812, 80);
						v76 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
						v77 = sub_r(v74, v76);
						v78 = fla(cx.fp as u64 + 820, 80);
						v79 = ld_u32(((cx.fp as u64 + 820)) as *const u8, iota(0), 80);
						v80 = bsl_r(v51, v79, v45);
						cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64 + 768), iota(0), 80), &v51, 80);
						v84 = ceq_r(v77, splat(0u32 as u32));
						v85 = and_r(v51, v84);
						v86 = bic_r(v51, v85);
						v87 = any(&v86);
						if v87 {
							'b18: {
								v89 = fla(cx.fp as u64 + 832, 80);
								v90 = cne_r(ld_u8(((cx.fp as u64 + 832)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v91 = v90;
								v92 = and_r(v86, v91);
								v93 = any(&v92);
								if v93 {
									'b19: {
										v96 = add64(a0, splat64(304u64 as u64));
										v97 = lda_u32(v96, v92);
										v99 = cne_r(v97, splat(0u32 as u32));
										v100 = and_r(v92, v99);
										v101 = bic_r(v92, v99);
										v102 = any(&v100);
										if v102 {
											v110 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
											v112 = lda_u64(add64(a0, splat64(280u64 as u64)), v100);
											v120 = lda_u64(add64(v110, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v112, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v100);
											v123 = v120;
											break 'b19;
										} else {
											v123 = splat64(v24 as u64);
											break 'b19;
										}
									}
									v124 = bsl_w(v101, splat64(0u64 as u64), v123);
									v126 = eq64(v124, splat64(0u64 as u64));
									v127 = and_r(v92, v126);
									v129 = bsl_r(v127, add_r(v46, v77), v46);
									v130 = orr_r(v85, v127);
									v131 = bic_r(v92, v130);
									v132 = any(&v131);
									if v132 {
										v134 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
										v136 = lda_u32(add64(v134, splat64(632u64 as u64)), v131);
										v138 = v124;
										v145 = mul64(shr64(add64(add64(v138, mul64(splat64(4u64 as u64), add64(cat_w(v136, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
										v146 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
										v147 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v131, a0, 0u32);
										v160 = lda_u32(add64(v146, add64(v124, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v147, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v136)), R([vdupq_n_u32(0); 1])))), v131);
										(v163, v164, v165) = (v131, v160, v129);
										'l26: loop {
											'b34: {
												v166 = any(&v163);
												if v166 {
													v172 = cne_r(v164, splat(0u32 as u32));
													v173 = and_r(v163, v172);
													v174 = any(&v173);
													if v174 {
														'b41: {
															v177 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
															v179 = sub_r(add_r(v177, v164), splat(1u32 as u32));
															v180 = lda_u32(v96, v173);
															v181 = i84532b1e2ddfb6b2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v173, a0, v55, v179, v180);
															v182 = ceq_r(v181, splat((0i64 as i32) as u32));
															v183 = v182;
															v184 = and_r(v173, v183);
															v185 = any(&v184);
															if v185 {
																v188 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
																v191 = id1dd0df613587eeb(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v184, a0, v55, sub_r(add_r(v188, v164), splat(1u32 as u32)));
																v193 = bsl_r(v184, ceq_r(v191, R([vdupq_n_u32(0); 1])), v182);
																v196 = v193;
																break 'b41;
															} else {
																v196 = v182;
																break 'b41;
															}
														}
														v197 = v196;
														v198 = and_r(v173, v197);
														v200 = bsl_r(v198, add_r(v165, splat(1u32 as u32)), v165);
														if v174 {
															v202 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
															v209 = lda_u32(add64(v202, add64(v145, cat_w(mul_r(splat(4u32 as u32), sub_r(v164, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v173);
															v210 = bsl_r(v173, v209, v164);
															(v163, v164, v165) = (v173, v210, v200);
															continue 'l26;
														} else {
															v168 = v200;
															break 'b34;
														}
													} else {
														v168 = v165;
														break 'b34;
													}
												} else {
													v168 = v165;
													break 'b34;
												}
											}
											v169 = orr_r(v130, v131);
											(v105, v106) = (v169, v168);
											break 'b18;
										}
									} else {
										(v105, v106) = (v130, v129);
										break 'b18;
									}
								} else {
									(v105, v106) = (v85, v46);
									break 'b18;
								}
							}
							v107 = bic_r(v86, v105);
							v108 = any(&v107);
							if v108 {
								'b27: {
									v213 = add64(a0, splat64(304u64 as u64));
									v214 = lda_u32(v213, v107);
									v215 = cne_r(v214, splat(0u32 as u32));
									v216 = v215;
									v217 = and_r(v107, v216);
									v218 = any(&v217);
									if v218 {
										v221 = i72926c7e3410c485(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v217, a0, v45);
										v223 = bsl_r(v217, ceq_r(v221, R([vdupq_n_u32(0); 1])), v215);
										v226 = v223;
										break 'b27;
									} else {
										v226 = v215;
										break 'b27;
									}
								}
								v227 = v226;
								v228 = and_r(v107, v227);
								v229 = orr_r(v105, v228);
								v230 = bic_r(v107, v229);
								v231 = any(&v230);
								if v231 {
									v233 = ib845692c5d041b00(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v230, a0, v55);
									v234 = v233;
									v235 = and_r(v230, v234);
									v236 = add64(a0, splat64(332u64 as u64));
									v237 = lda_u32(v236, v235);
									v238 = add64(a0, splat64(328u64 as u64));
									v239 = lda_u32(v238, v235);
									v242 = bsl_r(v235, add_r(v106, sub_r(v237, v239)), v106);
									v243 = orr_r(v229, v235);
									v244 = bic_r(v230, v243);
									v245 = any(&v244);
									if v245 {
										v248 = lda_u32(v213, v244);
										v250 = ceq_r(v248, splat(0u32 as u32));
										v251 = and_r(v244, v250);
										v253 = bsl_r(v251, add_r(v242, v77), v242);
										v254 = orr_r(v243, v251);
										v255 = bic_r(v244, v254);
										v256 = any(&v255);
										if v256 {
											(v261, v262) = (v255, splat(0u32 as u32));
											'l42: loop {
												'b49: {
													v263 = any(&v261);
													if v263 {
														'b50: {
															v271 = lda_u32(v213, v261);
															v272 = clt_r(v262, v271);
															v273 = v272;
															v274 = and_r(v261, v273);
															v275 = fla(cx.fp as u64 + 824, 80);
															v276 = ld_u32(((cx.fp as u64 + 824)) as *const u8, iota(0), 80);
															v278 = and_r(v272, clt_r(v262, v276));
															v279 = v278;
															v280 = and_r(v261, v279);
															v281 = any(&v280);
															if v281 {
																v284 = fla(cx.fp as u64 + 792, 80);
																v285 = ld_u64(((cx.fp as u64 + 792)) as *const u8, iota(0), 80);
																v288 = lda_u8(add64(v285, cat_w(v262, R([vdupq_n_u32(0); 1]))), v280);
																v289 = v288;
																v291 = lda_u64(add64(a0, splat64(280u64 as u64)), v280);
																v298 = bsl_r(v280, ceq_r(v289, and_r((lo::<1, 2>(shrv64(v291, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v262), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v278);
																v301 = v298;
																break 'b50;
															} else {
																v301 = v278;
																break 'b50;
															}
														}
														v302 = v301;
														v303 = and_r(v261, v302);
														v304 = any(&v303);
														if v304 {
															v307 = bsl_r(v303, add_r(v262, splat(1u32 as u32)), v262);
															(v261, v262) = (v303, v307);
															continue 'l42;
														} else {
															break 'b49;
														}
													} else {
														break 'b49;
													}
												}
												'b56: {
													v265 = lda_u32(v213, v255);
													v267 = ceq_r(v262, v265);
													v268 = and_r(v255, v267);
													v269 = any(&v268);
													if v269 {
														v310 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
														v311 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
														(v319, v320, v321) = (v268, v310, v311);
														'l55: loop {
															'b63: {
																v322 = any(&v319);
																if v322 {
																	v327 = clt_r(v320, v321);
																	v328 = and_r(v319, v327);
																	v329 = any(&v328);
																	if v329 {
																		v333 = R(core::array::from_fn(|r| vshlq_u32(add_r(v320, v321).0[r], vdupq_n_s32(-1))));
																		v334 = i84532b1e2ddfb6b2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v328, a0, v55, v333, v262);
																		v336 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v334.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v337 = and_r(v328, v336);
																		v338 = bic_r(v328, v336);
																		v340 = bsl_r(v337, add_r(v333, splat(1u32 as u32)), v320);
																		v341 = bsl_r(v338, v333, v321);
																		(v319, v320, v321) = (v328, v340, v341);
																		continue 'l55;
																	} else {
																		break 'b63;
																	}
																} else {
																	break 'b63;
																}
															}
															v324 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
															(v344, v345, v346) = (v268, v320, v324);
															'l65: loop {
																'b75: {
																	v347 = any(&v344);
																	if v347 {
																		v355 = clt_r(v345, v346);
																		v356 = and_r(v344, v355);
																		v357 = any(&v356);
																		if v357 {
																			v361 = R(core::array::from_fn(|r| vshlq_u32(add_r(v345, v346).0[r], vdupq_n_s32(-1))));
																			v362 = i84532b1e2ddfb6b2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v356, a0, v55, v361, v262);
																			v364 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v362.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																			v365 = and_r(v356, v364);
																			v366 = bic_r(v356, v364);
																			v368 = bsl_r(v365, add_r(v361, splat(1u32 as u32)), v345);
																			v369 = bsl_r(v366, v361, v346);
																			(v344, v345, v346) = (v356, v368, v369);
																			continue 'l65;
																		} else {
																			break 'b75;
																		}
																	} else {
																		break 'b75;
																	}
																}
																v351 = bsl_r(v268, add_r(v253, sub_r(v345, v320)), v253);
																v352 = orr_r(v254, v268);
																(v314, v315) = (v352, v351);
																break 'b56;
															}
														}
													} else {
														(v314, v315) = (v254, v253);
														break 'b56;
													}
												}
												v316 = bic_r(v255, v314);
												v317 = any(&v316);
												if v317 {
													v372 = fla(cx.fp as u64 + 9216, 80);
													cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 768), iota(0), 80), &v316, 80);
													v374 = fla(cx.fp as u64 + 9280, 80);
													v375 = cne_r(ld_u8(((cx.fp as u64 + 9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
													v376 = v375;
													v377 = bic_r(v316, v376);
													v378 = ld_u64(((cx.fp as u64 + 9216)) as *const u8, iota(0), 80);
													v380 = lda_u32(add64(v378, splat64(36u64 as u64)), v377);
													v381 = bsl_r(v377, v380, splat(0u32 as u32));
													(v384, v385, v386) = (v316, splat(0u32 as u32), splat(4294967295u32 as u32));
													'l64: loop {
														'b72: {
															v387 = any(&v384);
															if v387 {
																v391 = clt_r(v385, v381);
																v394 = and_r(v391, ceq_r(v386, splat(4294967295u32 as u32)));
																v395 = and_r(v384, v394);
																v396 = any(&v395);
																if v396 {
																	v399 = (words1(v385)[first(&v395)] as u32);
																	v400 = i3017ca466a537e85(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v395, v55, v399);
																	v402 = lda_u32(add64(v400, splat64(4u64 as u64)), v395);
																	v403 = ceq_r(v402, splat(2u32 as u32));
																	v404 = v403;
																	v405 = and_r(v395, v404);
																	v407 = lda_u32(add64(v400, splat64(0u64 as u64)), v405);
																	v408 = lda_u32(v213, v405);
																	v410 = and_r(v403, cge_r(v407, v408));
																	(v413, v414, v415) = (v395, splat(0u32 as u32), v410);
																	'l76: loop {
																		'b85: {
																			v416 = any(&v413);
																			if v416 {
																				v425 = lda_u32(v213, v413);
																				v428 = and_r(clt_r(v414, v425), v415);
																				v429 = and_r(v413, v428);
																				v430 = any(&v429);
																				if v430 {
																					v433 = add64(v400, splat64(8u64 as u64));
																					v437 = lda_u16(add64(v433, cat_w(mul_r(splat(2u32 as u32), v414), R([vdupq_n_u32(0); 1]))), v429);
																					v438 = v437;
																					v440 = lda_u64(add64(a0, splat64(280u64 as u64)), v429);
																					v447 = bsl_r(v429, ceq_r(v438, and_r((lo::<1, 2>(shrv64(v440, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v414), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v415);
																					if v430 {
																						v451 = bsl_r(v429, add_r(v414, splat(1u32 as u32)), v414);
																						(v413, v414, v415) = (v429, v451, v447);
																						continue 'l76;
																					} else {
																						v418 = v447;
																						break 'b85;
																					}
																				} else {
																					v418 = v415;
																					break 'b85;
																				}
																			} else {
																				v418 = v415;
																				break 'b85;
																			}
																		}
																		'b96: {
																			v420 = ceq_r(v418, R([vdupq_n_u32(0); 1]));
																			v421 = and_r(v395, v420);
																			v422 = bic_r(v395, v421);
																			v423 = any(&v422);
																			if v423 {
																				i8349e816c9237148(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v422, a0, v400);
																				v455 = lda_u32(v236, v422);
																				v456 = lda_u32(v238, v422);
																				v458 = bsl_r(v422, sub_r(v455, v456), v386);
																				v461 = v458;
																				break 'b96;
																			} else {
																				v461 = v386;
																				break 'b96;
																			}
																		}
																		if v396 {
																			v464 = bsl_r(v395, add_r(v385, splat(1u32 as u32)), v385);
																			(v384, v385, v386) = (v395, v464, v461);
																			continue 'l64;
																		} else {
																			v389 = v461;
																			break 'b72;
																		}
																	}
																} else {
																	v389 = v386;
																	break 'b72;
																}
															} else {
																v389 = v386;
																break 'b72;
															}
														}
														if v317 {
															'b88: {
																v467 = ceq_r(v389, splat(4294967295u32 as u32));
																v468 = v467;
																v469 = and_r(v316, v468);
																v470 = lda_u32(v213, v469);
																v472 = and_r(v467, ceq_r(v470, splat(1u32 as u32)));
																v473 = v472;
																v474 = and_r(v316, v473);
																v475 = fla(cx.fp as u64 + 800, 80);
																v476 = ld_u64(((cx.fp as u64 + 800)) as *const u8, iota(0), 80);
																v478 = and_r(v472, ne64(v476, splat64(0u64 as u64)));
																v479 = v478;
																v480 = and_r(v316, v479);
																v481 = fla(cx.fp as u64 + 808, 80);
																v482 = ld_u32(((cx.fp as u64 + 808)) as *const u8, iota(0), 80);
																v485 = and_r(v478, cne_r(v482, splat(2u32 as u32)));
																v486 = and_r(v316, v485);
																v487 = any(&v486);
																if v487 {
																	v490 = ld_u64(((cx.fp as u64 + 800)) as *const u8, iota(0), 80);
																	v492 = lda_u64(add64(a0, splat64(280u64 as u64)), v486);
																	v496 = iba8ab1eae14dbad9(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v486, v490, and_r((lo::<1, 2>(shr64(v492, (0u64 as u32) % 64))), splat(15u32 as u32)));
																	v498 = v496;
																	v500 = ne64(v498, splat64(0u64 as u64));
																	v501 = and_r(v486, v500);
																	v502 = any(&v501);
																	if v502 {
																		'b97: {
																			v515 = fla(cx.fp as u64 + 7168, 8);
																			v516 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v501, a0, 0u32);
																			v517 = fla(cx.fp as u64 + 7424, 8);
																			v518 = (l64(v498)[first(&v501)] as u64);
																			v520 = eq64(v498, splat64(v518 as u64));
																			v521 = bic_r(v501, v520);
																			v522 = any(&v521);
																			if v522 {
																				if60bc7b92c40ba46(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v501, v498, v516);
																				v526 = fla(cx.fp as u64 + 10752, 8);
																				cpy(at((cx.fp as u64 + 7424), iota(0), 8), at((cx.fp as u64 + 10752), iota(0), 8), &v501, 8);
																				break 'b97;
																			} else {
																				i1e872a418f1f20b6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v501, v518, v516);
																				v530 = fla(cx.fp as u64 + 10752, 8);
																				cpy(at((cx.fp as u64 + 7424), iota(0), 8), at((cx.fp as u64 + 10752), iota(0), 8), &v501, 8);
																				break 'b97;
																			}
																		}
																		cpy(at((cx.fp as u64 + 7168), iota(0), 8), at((cx.fp as u64 + 7424), iota(0), 8), &v501, 8);
																		v534 = fla(cx.fp as u64 + 7172, 8);
																		v535 = ld_u32(((cx.fp as u64 + 7172)) as *const u8, iota(0), 8);
																		v536 = ld_u32(((cx.fp as u64 + 7168)) as *const u8, iota(0), 8);
																		v538 = bsl_r(v501, sub_r(v535, v536), v389);
																		v505 = v538;
																		break 'b88;
																	} else {
																		v505 = v389;
																		break 'b88;
																	}
																} else {
																	v505 = v389;
																	break 'b88;
																}
															}
															cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 768), iota(0), 80), &v316, 80);
															v507 = cne_r(ld_u8(((cx.fp as u64 + 9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
															v508 = v507;
															v509 = bic_r(v316, v508);
															v510 = ld_u64(((cx.fp as u64 + 9216)) as *const u8, iota(0), 80);
															v512 = lda_u32(add64(v510, splat64(36u64 as u64)), v509);
															v513 = bsl_r(v509, v512, splat(0u32 as u32));
															(v540, v541, v542) = (v316, splat(0u32 as u32), v505);
															'l95: loop {
																'b104: {
																	v543 = any(&v540);
																	if v543 {
																		v553 = clt_r(v541, v513);
																		v556 = and_r(v553, ceq_r(v542, splat(4294967295u32 as u32)));
																		v557 = and_r(v540, v556);
																		v558 = any(&v557);
																		if v558 {
																			v561 = (words1(v541)[first(&v557)] as u32);
																			v562 = i3017ca466a537e85(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v557, v55, v561);
																			v564 = lda_u32(add64(v562, splat64(4u64 as u64)), v557);
																			v565 = ceq_r(v564, splat(0u32 as u32));
																			v566 = v565;
																			v567 = and_r(v557, v566);
																			v569 = lda_u32(add64(v562, splat64(0u64 as u64)), v567);
																			v570 = lda_u32(v213, v567);
																			v572 = and_r(v565, ceq_r(v569, v570));
																			(v575, v576, v577) = (v557, splat(0u32 as u32), v572);
																			'l105: loop {
																				'b110: {
																					v578 = any(&v575);
																					if v578 {
																						v587 = lda_u32(v213, v575);
																						v590 = and_r(clt_r(v576, v587), v577);
																						v591 = and_r(v575, v590);
																						v592 = any(&v591);
																						if v592 {
																							v595 = add64(v562, splat64(8u64 as u64));
																							v599 = lda_u16(add64(v595, cat_w(mul_r(splat(2u32 as u32), v576), R([vdupq_n_u32(0); 1]))), v591);
																							v600 = v599;
																							v602 = lda_u64(add64(a0, splat64(280u64 as u64)), v591);
																							v609 = bsl_r(v591, ceq_r(v600, and_r((lo::<1, 2>(shrv64(v602, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v576), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v577);
																							if v592 {
																								v613 = bsl_r(v591, add_r(v576, splat(1u32 as u32)), v576);
																								(v575, v576, v577) = (v591, v613, v609);
																								continue 'l105;
																							} else {
																								v580 = v609;
																								break 'b110;
																							}
																						} else {
																							v580 = v577;
																							break 'b110;
																						}
																					} else {
																						v580 = v577;
																						break 'b110;
																					}
																				}
																				'b116: {
																					v582 = ceq_r(v580, R([vdupq_n_u32(0); 1]));
																					v583 = and_r(v557, v582);
																					v584 = bic_r(v557, v583);
																					v585 = any(&v584);
																					if v585 {
																						(v620, v621, v622) = (v584, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
																						'l115: loop {
																							'b123: {
																								v623 = any(&v620);
																								if v623 {
																									v632 = lda_u32(v213, v620);
																									v634 = clt_r(v621, v632);
																									v635 = and_r(v620, v634);
																									v636 = any(&v635);
																									if v636 {
																										v639 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
																										v640 = (words1(v621)[first(&v635)] as u32);
																										v641 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v635, a0, v640);
																										v643 = ifc0f34beb769797a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v635, v639, 0u32, v622, v641);
																										v644 = bsl_w(v635, v643, v622);
																										if v636 {
																											v648 = bsl_r(v635, add_r(v621, splat(1u32 as u32)), v621);
																											(v620, v621, v622) = (v635, v648, v644);
																											continue 'l115;
																										} else {
																											v625 = v644;
																											break 'b123;
																										}
																									} else {
																										v625 = v622;
																										break 'b123;
																									}
																								} else {
																									v625 = v622;
																									break 'b123;
																								}
																							}
																							v626 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
																							v627 = (words1(v541)[first(&v584)] as u32);
																							v628 = i543f776e5a9c0bec(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v584, v626, 0u32, v627, v625);
																							v630 = bsl_r(v584, (lo::<1, 2>(v628)), v542);
																							v618 = v630;
																							break 'b116;
																						}
																					} else {
																						v618 = v542;
																						break 'b116;
																					}
																				}
																				if v558 {
																					v652 = bsl_r(v557, add_r(v541, splat(1u32 as u32)), v541);
																					(v540, v541, v542) = (v557, v652, v618);
																					continue 'l95;
																				} else {
																					v545 = v618;
																					break 'b104;
																				}
																			}
																		} else {
																			v545 = v542;
																			break 'b104;
																		}
																	} else {
																		v545 = v542;
																		break 'b104;
																	}
																}
																v547 = ceq_r(v545, splat(4294967295u32 as u32));
																v548 = bic_r(v316, v547);
																v551 = bsl_r(v316, add_r(v315, bsl_r(v548, v545, v77)), v315);
																(v44, v45, v46) = (v51, v80, v551);
																continue 'l3;
															}
														} else {
															(v44, v45, v46) = (v51, v80, v315);
															continue 'l3;
														}
													}
												} else {
													(v44, v45, v46) = (v51, v80, v315);
													continue 'l3;
												}
											}
										} else {
											(v44, v45, v46) = (v51, v80, v253);
											continue 'l3;
										}
									} else {
										(v44, v45, v46) = (v51, v80, v242);
										continue 'l3;
									}
								} else {
									(v44, v45, v46) = (v51, v80, v106);
									continue 'l3;
								}
							} else {
								(v44, v45, v46) = (v51, v80, v106);
								continue 'l3;
							}
						} else {
							(v44, v45, v46) = (v51, v80, v46);
							continue 'l3;
						}
					} else {
						v42 = v46;
						break 'b4;
					}
				} else {
					v42 = v46;
					break 'b4;
				}
			}
		} else {
			v40 = i4a5504aeeadffa93(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v12, v31);
			v42 = v40;
			break 'b4;
		}
	}
	return v42;
}

