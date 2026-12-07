//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `tr_spec`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c744c1df432eff1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v33: bool;
	let mut v37: u32;
	let mut v50: bool;
	let mut v47: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v62: u32;
	let mut v55: u32;
	let mut v58: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v75: u64;
	let mut v79: u32;
	let mut v113: u32;
	let mut v92: u32;
	let mut v84: u32;
	let mut v82: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: u32;
	let mut v133: bool;
	let mut v130: bool;
	let mut v146: u32;
	let mut v436: u32;
	let mut v446: u32;
	let mut v137: u32;
	let mut v138: u32;
	let mut v140: u32;
	let mut v143: u32;
	let mut v217: R<1>;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: bool;
	let mut v457: u32;
	let mut v153: u32;
	let mut v225: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v160: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v228: u32;
	let mut v229: u32;
	let mut v467: u32;
	let mut v475: u32;
	let mut v206: u32;
	let mut v167: u32;
	let mut v168: u32;
	let mut v173: u32;
	let mut v236: u32;
	let mut v171: u32;
	let mut v237: u32;
	let mut v179: u32;
	let mut v189: u32;
	let mut v246: u32;
	let mut v239: u32;
	let mut v240: u32;
	let mut v247: bool;
	let mut v244: u32;
	let mut v275: bool;
	let mut v273: bool;
	let mut v255: u32;
	let mut v278: bool;
	let mut v281: bool;
	let mut v309: bool;
	let mut v307: bool;
	let mut v264: u32;
	let mut v313: bool;
	let mut v316: bool;
	let mut v268: u8;
	let mut v269: u32;
	let mut v270: u32;
	let mut v271: bool;
	let mut v285: u32;
	let mut v298: u32;
	let mut v288: bool;
	let mut v300: u32;
	let mut v303: u32;
	let mut v305: bool;
	let mut v291: bool;
	let mut v294: bool;
	let mut v323: u32;
	let mut v325: bool;
	let mut v328: bool;
	let mut v384: bool;
	let mut v392: u32;
	let mut v400: u32;
	let mut v342: bool;
	let mut v340: bool;
	let mut v345: bool;
	let mut v348: bool;
	let mut v410: u32;
	let mut v419: u32;
	let mut v365: u32;
	let mut v413: u64;
	let mut v414: u32;
	let mut v330: u32;
	let mut v368: bool;
	let mut v426: u32;
	let mut v335: u8;
	let mut v336: u32;
	let mut v337: u32;
	let mut v338: bool;
	let mut v372: bool;
	let mut v375: bool;
	let mut v352: u32;
	let mut v355: bool;
	let mut v358: bool;
	let mut v361: bool;
	v6 = k;
	v12 = R([vdupq_n_u32(0); 1]);
	v24 = false;
	v27 = 0u32;
	'l1: loop {
		'b6: {
			v28 = (v27 as u64);
			v29 = a3.wrapping_add(v28);
			v31 = (((a0.wrapping_add(v28) as u64)) as *const u32).read_unaligned();
			(((v29 as u64)) as *mut u32).write_unaligned(v31);
			v33 = any(&v6);
			if v33 {
				v37 = v27.wrapping_add(4u32);
				if v33 {
					if ((v37 < 128u32)) {
						v27 = v37;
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
				v50 = true;
				break 'b11;
			} else {
				'b15: {
					v47 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v47)) {
						(v52, v53) = (0u32, 0u32);
						'l14: loop {
							'b20: {
								v55 = 64u32.wrapping_add(v52.wrapping_mul(16u32));
								v58 = (((a0.wrapping_add(((v55 as u64))) as u64)) as *const u32).read_unaligned();
								if ((((v58 & 1u32)) != 0u32)) {
									v66 = v53;
									break 'b20;
								} else {
									v70 = 0u32;
									'l21: loop {
										'b33: {
											v75 = a3.wrapping_add(((64u32.wrapping_add(v53.wrapping_mul(16u32)).wrapping_add(v70) as u64)));
											v79 = (((a0.wrapping_add(((v55.wrapping_add(v70) as u64))) as u64)) as *const u32).read_unaligned();
											(((v75 as u64)) as *mut u32).write_unaligned(v79);
											if v33 {
												v84 = v70.wrapping_add(4u32);
												if v33 {
													if ((v84 < 16u32)) {
														v70 = v84;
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
										v82 = v53.wrapping_add(1u32);
										v66 = v82;
										break 'b20;
									}
								}
							}
							if v33 {
								v92 = v52.wrapping_add(1u32);
								if v33 {
									if ((v92 < v47)) {
										(v52, v53) = (v92, v66);
										continue 'l14;
									} else {
										v62 = v66;
										break 'b15;
									}
								} else {
									v62 = v66;
									break 'b15;
								}
							} else {
								v62 = v66;
								break 'b15;
							}
						}
					} else {
						v62 = 0u32;
						break 'b15;
					}
				}
				if v33 {
					'b28: {
						v101 = (((a1.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
						v103 = (((a1.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
						v105 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v107 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((v107 != 0u32)) {
							v113 = 1u32;
							break 'b28;
						} else {
							v113 = 0u32;
							break 'b28;
						}
					}
					'b41: {
						if v33 {
							(v115, v116, v117) = (16u32, v62, true);
							'l40: loop {
								'b47: {
									if v33 {
										(v124, v125, v126, v127, v128, v129) = (v6, v12, 0u32, 0u32, v116, v117);
										'l46: loop {
											'b59: {
												v130 = any(&v124);
												if v130 {
													if ((0u32 < v103)) {
														(v137, v138) = (0u32, 4294967295u32);
														'l63: loop {
															'b77: {
																v140 = v101.wrapping_add(8u32.wrapping_mul(v137));
																v143 = (((a1.wrapping_add(((v140 as u64))) as u64)) as *const u32).read_unaligned();
																if ((v143 != a2)) {
																	v153 = v138;
																	break 'b77;
																} else {
																	if v130 {
																		'b101: {
																			v160 = (((a1.wrapping_add(((v140.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v161 = v160.wrapping_shr(8u32 as u32);
																			v162 = v161.wrapping_shr(8u32 as u32);
																			if v130 {
																				(v167, v168) = (0u32, 0u32);
																				'l100: loop {
																					v171 = v168.wrapping_add(((v162.wrapping_shr(v167 as u32) & 1u32)));
																					if v130 {
																						v179 = v167.wrapping_add(1u32);
																						if v130 {
																							if ((v179 < 32u32)) {
																								(v167, v168) = (v179, v171);
																								continue 'l100;
																							} else {
																								v173 = v171;
																								break 'b101;
																							}
																						} else {
																							v173 = v171;
																							break 'b101;
																						}
																					} else {
																						v173 = v171;
																						break 'b101;
																					}
																				}
																			} else {
																				v173 = 0u32;
																				break 'b101;
																			}
																		}
																		'b117: {
																			if ((((v161 & 255u32)) != 0u32)) {
																				v189 = 1u32;
																				break 'b117;
																			} else {
																				v189 = 0u32;
																				break 'b117;
																			}
																		}
																		if ((v173.wrapping_add(v189) == v115)) {
																			'b135: {
																				if ((v126 == 0u32)) {
																					break 'b135;
																				} else {
																					if ((v161 > v127)) {
																						break 'b135;
																					} else {
																						v153 = v138;
																						break 'b77;
																					}
																				}
																			}
																			if ((v138 == 4294967295u32)) {
																				v153 = v161;
																				break 'b77;
																			} else {
																				if ((v161 < v138)) {
																					v153 = v161;
																					break 'b77;
																				} else {
																					v153 = v138;
																					break 'b77;
																				}
																			}
																		} else {
																			v153 = v138;
																			break 'b77;
																		}
																	} else {
																		v153 = v138;
																		break 'b77;
																	}
																}
															}
															if v130 {
																v206 = v137.wrapping_add(1u32);
																if v130 {
																	if ((v206 < v103)) {
																		(v137, v138) = (v206, v153);
																		continue 'l63;
																	} else {
																		v146 = v153;
																		break 'b59;
																	}
																} else {
																	v146 = v153;
																	break 'b59;
																}
															} else {
																v146 = v153;
																break 'b59;
															}
														}
													} else {
														v146 = 4294967295u32;
														break 'b59;
													}
												} else {
													v146 = 4294967295u32;
													break 'b59;
												}
											}
											'b74: {
												if v130 {
													if ((v146 == 4294967295u32)) {
														v225 = orr_r(v125, v124);
														(v217, v218, v219, v220, v221) = (v225, v126, v127, v128, v129);
														break 'b74;
													} else {
														if v130 {
															'b102: {
																v228 = if any(&v124) { 1u32 } else { v126 };
																v229 = if any(&v124) { v146 } else { v127 };
																if ((((v146 & 255u32)) != 0u32)) {
																	v236 = 1u32;
																	break 'b102;
																} else {
																	v236 = 0u32;
																	break 'b102;
																}
															}
															'b120: {
																v237 = v113.wrapping_add(v236);
																if v130 {
																	if ((0u32.wrapping_add(v113) < v105)) {
																		(v239, v240) = (0u32, v237);
																		'l125: loop {
																			v244 = v240.wrapping_add(((v146.wrapping_shr(8u32.wrapping_add(v239) as u32) & 1u32)));
																			if v130 {
																				v255 = v239.wrapping_add(1u32);
																				if v130 {
																					if ((v255.wrapping_add(v113) < v105)) {
																						(v239, v240) = (v255, v244);
																						continue 'l125;
																					} else {
																						v246 = v244;
																						break 'b120;
																					}
																				} else {
																					v246 = v244;
																					break 'b120;
																				}
																			} else {
																				v246 = v244;
																				break 'b120;
																			}
																		}
																	} else {
																		v246 = v237;
																		break 'b120;
																	}
																} else {
																	v246 = v237;
																	break 'b120;
																}
															}
															'b134: {
																v247 = (v246 <= v105);
																if v130 {
																	'b140: {
																		v275 = (0u32 < v246);
																		if v275 {
																			v278 = if any(&v124) { v247 } else { v275 };
																			v281 = v278;
																			break 'b140;
																		} else {
																			v281 = v275;
																			break 'b140;
																		}
																	}
																	if v281 {
																		v264 = 0u32;
																		'l154: loop {
																			v268 = (((a3.wrapping_add(((48u32.wrapping_add(v264) as u64))) as u64)) as *const u8).read_unaligned();
																			v269 = (v268 as u32);
																			v270 = i826d0b81e65cd030(cx, fp.wrapping_add(6144), v124, v146, v264, v113, v105);
																			v271 = (v269 == v270);
																			if v130 {
																				v285 = v264.wrapping_add(1u32);
																				if v130 {
																					'b176: {
																						v288 = (v285 < v246);
																						if v288 {
																							v291 = if any(&v124) { v271 } else { v288 };
																							v294 = v291;
																							break 'b176;
																						} else {
																							v294 = v288;
																							break 'b176;
																						}
																					}
																					if v294 {
																						v264 = v285;
																						continue 'l154;
																					} else {
																						v273 = v271;
																						break 'b134;
																					}
																				} else {
																					v273 = v271;
																					break 'b134;
																				}
																			} else {
																				v273 = v271;
																				break 'b134;
																			}
																		}
																	} else {
																		v273 = v247;
																		break 'b134;
																	}
																} else {
																	v273 = v247;
																	break 'b134;
																}
															}
															'b151: {
																if v130 {
																	'b155: {
																		v309 = (0u32 < v128);
																		if v309 {
																			v313 = if any(&v124) { ((!v273)) } else { v309 };
																			v316 = v313;
																			break 'b155;
																		} else {
																			v316 = v309;
																			break 'b155;
																		}
																	}
																	if v316 {
																		v298 = 0u32;
																		'l166: loop {
																			'b177: {
																				v300 = 64u32.wrapping_add(v298.wrapping_mul(16u32));
																				v303 = (((a3.wrapping_add(((v300 as u64))) as u64)) as *const u32).read_unaligned();
																				v305 = (((v303 & 1u32)) != 0u32);
																				if v305 {
																					v323 = (((a3.wrapping_add(((v300.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v325 = if any(&v124) { ((v323 >= v246)) } else { v305 };
																					v328 = v325;
																					break 'b177;
																				} else {
																					v328 = v305;
																					break 'b177;
																				}
																			}
																			'b188: {
																				if v130 {
																					'b192: {
																						v342 = (0u32 < v246);
																						if v342 {
																							v345 = if any(&v124) { v328 } else { v342 };
																							v348 = v345;
																							break 'b192;
																						} else {
																							v348 = v342;
																							break 'b192;
																						}
																					}
																					if v348 {
																						v330 = 0u32;
																						'l202: loop {
																							v335 = (((a3.wrapping_add(((v300.wrapping_add(8u32).wrapping_add(v330) as u64))) as u64)) as *const u8).read_unaligned();
																							v336 = (v335 as u32);
																							v337 = i826d0b81e65cd030(cx, fp.wrapping_add(6144), v124, v146, v330, v113, v105);
																							v338 = (v336 == v337);
																							if v130 {
																								v352 = v330.wrapping_add(1u32);
																								if v130 {
																									'b218: {
																										v355 = (v352 < v246);
																										if v355 {
																											v358 = if any(&v124) { v338 } else { v355 };
																											v361 = v358;
																											break 'b218;
																										} else {
																											v361 = v355;
																											break 'b218;
																										}
																									}
																									if v361 {
																										v330 = v352;
																										continue 'l202;
																									} else {
																										v340 = v338;
																										break 'b188;
																									}
																								} else {
																									v340 = v338;
																									break 'b188;
																								}
																							} else {
																								v340 = v338;
																								break 'b188;
																							}
																						}
																					} else {
																						v340 = v328;
																						break 'b188;
																					}
																				} else {
																					v340 = v328;
																					break 'b188;
																				}
																			}
																			if v130 {
																				v365 = v298.wrapping_add(1u32);
																				if v130 {
																					'b209: {
																						v368 = (v365 < v128);
																						if v368 {
																							v372 = if any(&v124) { ((!v340)) } else { v368 };
																							v375 = v372;
																							break 'b209;
																						} else {
																							v375 = v368;
																							break 'b209;
																						}
																					}
																					if v375 {
																						v298 = v365;
																						continue 'l166;
																					} else {
																						v307 = v340;
																						break 'b151;
																					}
																				} else {
																					v307 = v340;
																					break 'b151;
																				}
																			} else {
																				v307 = v340;
																				break 'b151;
																			}
																		}
																	} else {
																		v307 = v273;
																		break 'b151;
																	}
																} else {
																	v307 = v273;
																	break 'b151;
																}
															}
															if v307 {
																(v217, v218, v219, v220, v221) = (v125, v228, v229, v128, v129);
																break 'b74;
															} else {
																if v130 {
																	'b173: {
																		if ((v128 == 4u32)) {
																			break 'b173;
																		} else {
																			if ((v246 > 8u32)) {
																				break 'b173;
																			} else {
																				if v130 {
																					'b191: {
																						v392 = 64u32.wrapping_add(v128.wrapping_mul(16u32));
																						(((a3.wrapping_add(((v392 as u64))) as u64)) as *mut u32).write_unaligned(1u32);
																						(((a3.wrapping_add(((v392.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v246);
																						v400 = v392.wrapping_add(8u32);
																						(((a3.wrapping_add(((v400 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																						(((a3.wrapping_add(((v392.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																						if v130 {
																							if ((0u32 < v246)) {
																								v410 = 0u32;
																								'l195: loop {
																									v413 = a3.wrapping_add(((v400.wrapping_add(v410) as u64)));
																									v414 = i826d0b81e65cd030(cx, fp.wrapping_add(6144), v124, v146, v410, v113, v105);
																									(((v413 as u64)) as *mut u8).write_unaligned(((v414 as u8)));
																									if v130 {
																										v426 = v410.wrapping_add(1u32);
																										if v130 {
																											if ((v426 < v246)) {
																												v410 = v426;
																												continue 'l195;
																											} else {
																												break 'b191;
																											}
																										} else {
																											break 'b191;
																										}
																									} else {
																										break 'b191;
																									}
																								}
																							} else {
																								break 'b191;
																							}
																						} else {
																							break 'b191;
																						}
																					}
																					v419 = if any(&v124) { v128.wrapping_add(1u32) } else { v128 };
																					(v217, v218, v219, v220, v221) = (v125, v228, v229, v419, v129);
																					break 'b74;
																				} else {
																					(v217, v218, v219, v220, v221) = (v125, v228, v229, v128, v129);
																					break 'b74;
																				}
																			}
																		}
																	}
																	v384 = if any(&v124) { false } else { v129 };
																	(v217, v218, v219, v220, v221) = (v125, v228, v229, v128, v384);
																	break 'b74;
																} else {
																	(v217, v218, v219, v220, v221) = (v125, v228, v229, v128, v129);
																	break 'b74;
																}
															}
														} else {
															(v217, v218, v219, v220, v221) = (v125, v126, v127, v128, v129);
															break 'b74;
														}
													}
												} else {
													(v217, v218, v219, v220, v221) = (v125, v126, v127, v128, v129);
													break 'b74;
												}
											}
											v222 = bic_r(v124, v217);
											v223 = any(&v222);
											if v223 {
												(v124, v125, v126, v127, v128, v129) = (v222, v217, v218, v219, v220, v221);
												continue 'l46;
											} else {
												(v132, v133) = (v220, v221);
												break 'b47;
											}
										}
									} else {
										(v132, v133) = (v116, v117);
										break 'b47;
									}
								}
								if v33 {
									v436 = v115.wrapping_sub(1u32);
									if v33 {
										if ((v436 >= 1u32)) {
											(v115, v116, v117) = (v436, v132, v133);
											continue 'l40;
										} else {
											(v119, v120) = (v132, v133);
											break 'b41;
										}
									} else {
										(v119, v120) = (v132, v133);
										break 'b41;
									}
								} else {
									(v119, v120) = (v132, v133);
									break 'b41;
								}
							}
						} else {
							(v119, v120) = (v62, true);
							break 'b41;
						}
					}
					if v33 {
						'b56: {
							if v33 {
								if ((v119 < 4u32)) {
									v446 = v119;
									'l62: loop {
										'b76: {
											if v33 {
												v457 = 0u32;
												'l75: loop {
													(((a3.wrapping_add(((64u32.wrapping_add(v446.wrapping_mul(16u32)).wrapping_add(v457) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													if v33 {
														v467 = v457.wrapping_add(4u32);
														if v33 {
															if ((v467 < 16u32)) {
																v457 = v467;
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
										if v33 {
											v475 = v446.wrapping_add(1u32);
											if v33 {
												if ((v475 < 4u32)) {
													v446 = v475;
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
						(((a3.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v119);
						v50 = v120;
						break 'b11;
					} else {
						v50 = v24;
						break 'b11;
					}
				} else {
					v50 = v24;
					break 'b11;
				}
			}
		}
		return v50;
	}
}

/// `drop_parts_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cd8a0a2d5800413(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i3da52405010071fc(cx, fp.wrapping_add(8704), v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `killed_above`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cfd08afd4124d9b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: i32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u32;
	'b5: {
		v2 = k;
		v10 = 0i32;
		v12 = (l64(a0)[first(&v2) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			v20 = add64(a0, mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
			v21 = i7f565ab91fe77d24(cx, fp.wrapping_add(2048), v2, v20, a3);
			v23 = ceq_r(v21, R([vdupq_n_u32(0); 1]));
			v24 = and_r(v2, v23);
			v25 = bic_r(v2, v24);
			v26 = any(&v25);
			if v26 {
				(v34, v35, v36, v37) = (v25, 0u32, splat(if true { u32::MAX } else { 0 }), v24);
				'l6: loop {
					'b11: {
						v38 = any(&v34);
						if v38 {
							v46 = clt_r(splat(v35 as u32), a1);
							v47 = and_r(v34, v46);
							v48 = any(&v47);
							if v48 {
								'b14: {
									v53 = add64(a0, splat64((((v35 as u64)).wrapping_mul(80u64)) as u64));
									v54 = fla((fp as u64).wrapping_add(2048), 80);
									cpy(at((fp as u64).wrapping_add(2048), iota(0), 80), l64(v53), &v47, 80);
									v56 = fla((fp as u64).wrapping_add(4608), 80);
									cpy(at((fp as u64).wrapping_add(4608), iota(0), 80), l64(v20), &v47, 80);
									v58 = fla((fp as u64).wrapping_add(2112), 80);
									v59 = cne_r(ld_u8(((fp as u64).wrapping_add(2112)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
									v60 = v59;
									v61 = and_r(v47, v60);
									v62 = bic_r(v47, v60);
									v63 = any(&v61);
									if v63 {
										v66 = iac2ab0988a7b32f2(cx, fp.wrapping_add(8192), v61, v54, v56, a3);
										v68 = and_r(R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v66.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(1));
										v71 = v68;
										break 'b14;
									} else {
										v71 = splat(v10 as u32);
										break 'b14;
									}
								}
								'b17: {
									v72 = any(&v62);
									if v72 {
										v74 = i68442815802460aa(cx, fp.wrapping_add(8192), v62, v54, a2, a3);
										v76 = bsl_r(v62, and_r(v74, splat(1)), v71);
										v79 = v76;
										break 'b17;
									} else {
										v79 = v71;
										break 'b17;
									}
								}
								v81 = cne_r(v79, R([vdupq_n_u32(0); 1]));
								v82 = and_r(v47, v81);
								v83 = bsl_r(v82, splat(if true { u32::MAX } else { 0 }), v36);
								v84 = orr_r(v37, v82);
								v85 = bic_r(v47, v84);
								v86 = any(&v85);
								if v86 {
									v88 = v35.wrapping_add(1u32);
									(v34, v35, v36, v37) = (v85, v88, v83, v84);
									continue 'l6;
								} else {
									(v40, v41) = (v84, v83);
									break 'b11;
								}
							} else {
								(v40, v41) = (v37, v36);
								break 'b11;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b11;
						}
					}
					v42 = bic_r(v25, v40);
					v43 = bsl_r(v42, splat(if false { u32::MAX } else { 0 }), v41);
					v30 = v43;
					break 'b5;
				}
			} else {
				v30 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v28 = ibccd34ca8799dc3a(cx, fp.wrapping_add(0), v2, v12, a1, a2, a3);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d0728b001849c48(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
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
			v29 = i6e736ad61a2f86df(cx, fp.wrapping_add(9216), v15, v19, v28, a2);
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
			v39 = i87b975794be8ea85(cx, fp.wrapping_add(10752), v16, v35, add_r(v37, splat(40u32 as u32)), a1, a2);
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

/// `consolidate_digests_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d12678fa3639e74(cx: Cx) {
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
	i18781cf06cd86bda(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `choice_const`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d1adebf2919b2fd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: i64) {
	let mut v3: R<1>;
	let mut v17: u64;
	v3 = k;
	v17 = (fp as u64).wrapping_add(2560);
	(((v17.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(a0);
	(((v17.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned(a1);
	(((v17.wrapping_add(32u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v17.wrapping_add(40u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v17.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(1u64);
	(((v17.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(0u64);
	return ;
}

/// `ch_pv_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d3dd329df8c608d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v13: i64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v36: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v13 = 0i64;
		v19 = ceq_r(a3, splat(4294967294u32 as u32));
		v20 = and_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			v24 = lda_u32(add64(a2, splat64(24u64 as u64)), v20);
			v26 = lda_u32(add64(a2, splat64(32u64 as u64)), v20);
			v30 = lda_u32_o(add64(a1, cat_w(add_r(v26, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v20);
			v32 = orr_r(splat(2147483648u32 as u32), R([{ let r = 0usize; vshlq_u32(v24.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
			v36 = cat_w(orr_r(v32, add_r(mul_r(splat(4u32 as u32), v30), splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
			(v39, v40) = (v20, v36);
			break 'b3;
		} else {
			(v39, v40) = (v6, splat64(v13 as u64));
			break 'b3;
		}
	}
	'b8: {
		v41 = bic_r(v0, v39);
		v42 = any(&v41);
		if v42 {
			'b9: {
				v44 = i6ee8e5f83e7e6523(cx, fp.wrapping_add(10240), v41, a0, a1, a2, a3);
				v46 = cne_r(v44, splat(4294967295u32 as u32));
				v47 = and_r(v41, v46);
				v48 = any(&v47);
				if v48 {
					v54 = lda_u32(add64(a2, splat64(24u64 as u64)), v47);
					v58 = lda_u32_o(add64(a1, cat_w(add_r(v44, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
					v60 = orr_r(splat(2147483648u32 as u32), R([{ let r = 0usize; vshlq_u32(v54.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
					v65 = bsl_w(v47, cat_w(orr_r(v60, add_r(mul_r(splat(4u32 as u32), v58), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), v40);
					v66 = orr_r(v39, v47);
					(v69, v70) = (v66, v65);
					break 'b9;
				} else {
					(v69, v70) = (v39, v40);
					break 'b9;
				}
			}
			v71 = bic_r(v41, v69);
			v72 = any(&v71);
			if v72 {
				v75 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v71);
				v76 = i5e26d8fc3071de6e(cx, fp.wrapping_add(10240), v71, a0, v75, a3, splat(5u32 as u32));
				v77 = bsl_w(v71, v76, v70);
				v51 = v77;
				break 'b8;
			} else {
				v51 = v70;
				break 'b8;
			}
		} else {
			v51 = v40;
			break 'b8;
		}
	}
	return v51;
}

/// `chains_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d5703f7579196eb(cx: Cx) {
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
	ic2537ac08f15ea1e(cx, fp.wrapping_add(8192), v1, splat64(v5 as u64), v64, v65);
	return;
}

/// `phase_pstarts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d91bfc6800550e6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v8 = lda_u64(a1, v0);
		v10 = lda_u32(add64(a1, splat64(52u64 as u64)), v0);
		v14 = add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i4cdfd3bc231b28ae(cx, fp.wrapping_add(9728), v17, a0, a1, a2);
			v22 = i4cdfd3bc231b28ae(cx, fp.wrapping_add(9728), v17, a0, a1, sub_r(a2, splat(1u32 as u32)));
			v24 = bsl_r(v17, ne64(v20, v22), v15);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v15;
			break 'b3;
		}
	}
	v28 = v27;
	v29 = bic_r(v0, v28);
	sta_u32_o(v14, v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)));
	return ;
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5dea47f065ff2a96(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = (l64(a1)[first(&v0) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v0) & 7] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v0, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v32 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v34 = ceq_r(v32, splat(17u32 as u32));
				v35 = and_r(v0, v34);
				v36 = any(&v35);
				if v36 {
					v42 = i5662cc0c6eb3fcbe(cx, fp.wrapping_add(3072), v35, a0, a1, a2, a3);
					v47 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v35);
					v49 = clt_r(v42, v47);
					v50 = bic_r(v35, v49);
					v51 = bsl_r(v50, v47, v42);
					(v54, v55) = (v35, v51);
					break 'b6;
				} else {
					(v54, v55) = (v5, splat(v11 as u32));
					break 'b6;
				}
			}
			v56 = bic_r(v0, v54);
			v57 = any(&v56);
			if v57 {
				v59 = i057d01864ef328c8(cx, fp.wrapping_add(3072), v56, a0, a1, a2, a3);
				v64 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v56);
				v66 = clt_r(v59, v64);
				v67 = bic_r(v56, v66);
				v69 = bsl_r(v56, bsl_r(v67, v64, v59), v55);
				v40 = v69;
				break 'b5;
			} else {
				v40 = v55;
				break 'b5;
			}
		} else {
			v38 = ifaa9e9f9191dce5e(cx, fp.wrapping_add(0), v0, v12, v16, v21, a3);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `sk_group_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e126422366b4b6d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: R<1>, a7: u32, a8: u64) {
	let mut v8: R<1>;
	let mut v30: u32;
	let mut v34: u32;
	let mut v39: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: u64;
	let mut v56: u32;
	let mut v59: u32;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v86: R<1>;
	let mut v89: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v97: R<1>;
	let mut v98: u64;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v108: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v136: R<1>;
	let mut v152: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: u64;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: R<1>;
	let mut v176: R<1>;
	v8 = k;
	v30 = a4.wrapping_add(40u32);
	v34 = (((a3.wrapping_add(((v30.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((v34 == 0u32)) {
		return ;
	} else {
		v39 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		if ((v39 != 3u64)) {
			'b9: {
				v43 = ceq_r(a6, splat(0u32 as u32));
				v44 = and_r(v8, v43);
				v45 = any(&v44);
				if v45 {
					icaf9757928eaf28a(cx, fp.wrapping_add(9728), v44, a0, a1, a2, a3, a4, a5, 0u32, v34);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			return ;
		} else {
			'b10: {
				v47 = (((a0 as u64)) as *const u64).read_unaligned();
				if ((v47 < ((v34 as u64)))) {
					v56 = (v47 as u32);
					v59 = v56;
					break 'b10;
				} else {
					v59 = v34;
					break 'b10;
				}
			}
			(v61, v62) = (v8, a6);
			'l11: loop {
				'b16: {
					v63 = any(&v61);
					if v63 {
						v72 = clt_r(v62, splat(v59 as u32));
						v73 = and_r(v61, v72);
						v74 = any(&v73);
						if v74 {
							v77 = i9956ea2efa0fd20d(cx, fp.wrapping_add(11264), v73, a3, splat(v30 as u32), v62, splat(1u32 as u32));
							v80 = idb9865bd633de4df(cx, fp.wrapping_add(9728), v73, a1, a2, (lo::<1, 2>(v77)), a5);
							v82 = i020a3a000bdafbcf(cx, fp.wrapping_add(10752), v73, 0u64, 0u32, v80);
							v83 = a0.wrapping_add(336u64);
							v86 = lo::<1, 2>(and_r(shr64(v82, (8u64 as u32) % 64), splat64(255u64 as u64)));
							v89 = add64(splat64(v83 as u64), mul64(cat_w(v86, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v92 = eq64(and_r(v82, splat64(1u64 as u64)), splat64(0u64 as u64));
							v93 = bic_r(v73, v92);
							{ let mut b = bits(&v73); if b != 0 { let _ix = words1(v86); let _ab: u64 = 0u64.wrapping_add((v83 as u64)); let xs = words1(sub_r(R([vdupq_n_u32(0); 1]), bsl_r(v93, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32))));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
							v98 = a0.wrapping_add(51536u64);
							v100 = lo::<1, 2>(shr64(v82, (56u64 as u32) % 64));
							v102 = orr_r(shl64(v82, (8u64 as u32) % 64), splat64(128u64 as u64));
							(v105, v106, v107) = (v73, v102, splat(0u32 as u32));
							'l17: loop {
								'b25: {
									v108 = any(&v105);
									if v108 {
										v125 = eq64(and_r(v106, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
										v126 = and_r(v105, v125);
										v127 = any(&v126);
										if v127 {
											v131 = bsl_w(v126, shl64(v106, (1u64 as u32) % 64), v106);
											v133 = bsl_r(v126, add_r(v107, splat(1u32 as u32)), v107);
											(v105, v106, v107) = (v126, v131, v133);
											continue 'l17;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v110 = add_r(v107, splat(1u32 as u32));
								v111 = mul_r(v100, splat(32u32 as u32));
								v113 = clt_r(v110, splat(32u32 as u32));
								v114 = bic_r(v73, v113);
								if5262d6812da011b(cx, fp.wrapping_add(9728), v73, add64(splat64(v98 as u64), mul64(cat_w(sub_r(add_r(v111, bsl_r(v114, splat(32u32 as u32), v110)), splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))));
								if v74 {
									v136 = add_r(v62, splat(a7 as u32));
									(v61, v62) = (v73, v136);
									continue 'l11;
								} else {
									break 'b16;
								}
							}
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				'b22: {
					v67 = ceq_r(a6, splat(0u32 as u32));
					v68 = and_r(v8, v67);
					v69 = any(&v68);
					if v69 {
						(((a0 as u64)) as *mut u64).write_unaligned(v47.wrapping_sub(((v59 as u64))));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				'b31: {
					if ((v59 != 0u32)) {
						(v150, v151) = (v8, a6);
						'l30: loop {
							v152 = any(&v150);
							if v152 {
								v155 = clt_r(v151, splat(256u32 as u32));
								v156 = and_r(v150, v155);
								v157 = any(&v156);
								if v157 {
									'b38: {
										v160 = a0.wrapping_add(80u64);
										v162 = add64(splat64(v160 as u64), cat_w(v151, R([vdupq_n_u32(0); 1])));
										v163 = ld_u8((0u64.wrapping_add((v160 as u64))) as *const u8, ix_on(v156, v151), 1);
										v166 = cle_r(v163, splat(32u32 as u32));
										v167 = and_r(v156, v166);
										v168 = any(&v167);
										if v168 {
											v171 = ic009bfc4a651411c(cx, fp.wrapping_add(9728), v167, a0, v151);
											{ let i = words1(v151); stj_u8(v167, v171, |j| ((0u64.wrapping_add((v160 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b38;
										} else {
											break 'b38;
										}
									}
									if v157 {
										v176 = add_r(v151, splat(a7 as u32));
										(v150, v151) = (v156, v176);
										continue 'l30;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							} else {
								break 'b31;
							}
						}
					} else {
						break 'b31;
					}
				}
				return ;
			}
		}
	}
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e26d8fc3071de6e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<1>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = i415a1aaab041f22b(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
				v12 = fla((fp as u64).wrapping_add(6400), 80);
				if v9 {
					i67f34db48a07113d(cx, fp.wrapping_add(9728), v0, a0, v11);
					v19 = fla((fp as u64).wrapping_add(18432), 80);
					cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v0, 80);
					break 'b6;
				} else {
					i2323ea177c2f3b7b(cx, fp.wrapping_add(9728), v0, v5, v11);
					v23 = fla((fp as u64).wrapping_add(18432), 80);
					cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v0, 80);
					break 'b6;
				}
			}
			v26 = iaeac84f1e04a0895(cx, fp.wrapping_add(9728), v0, v12, a2, a3);
			v16 = v26;
			break 'b5;
		} else {
			v14 = i961ab401b74f7098(cx, fp.wrapping_add(0), v0, v5, a1, a2, a3);
			v16 = v14;
			break 'b5;
		}
	}
	return v16;
}

/// `wv_lost`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e5edd52f1441a0b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: u32;
	let mut v25: bool;
	let mut v28: bool;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = i85118b03b86c3e8d(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3, a4);
			v25 = (v24 == 4294967295u32);
			v28 = v25;
			break 'b3;
		} else {
			v28 = v22;
			break 'b3;
		}
	}
	return v28;
}

/// `consolidate_enc_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e76f4a6e1654d57(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i6cf0a261713fa63a(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `anti_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e859d8f8e591377(cx: Cx) {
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
	i4f03ee5dc294da49(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_places_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ea1e2f2536f5809(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v128: R<2>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: R<2>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v214: R<2>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v223: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v231: R<2>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(128000), v6);
	v59 = (fp as u64).wrapping_add(144896);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i1589d6829c219f01(cx, fp.wrapping_add(128000), v6, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i31c96e1c255d59d3(cx, fp.wrapping_add(128000), v6, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 216);
					v109 = fla((fp as u64).wrapping_add(26880), 216);
					id2a2c330a1b58875(cx, fp.wrapping_add(128000), v105, v56, v70, v73, false);
					v111 = fla((fp as u64).wrapping_add(147968), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(147968), &v105, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v105, 216);
					v115 = ld_u64(((fp as u64).wrapping_add(26880).wrapping_add(184u64)) as *const u8, iota(0), 216);
					v117 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v118 = fla((fp as u64).wrapping_add(33792), 64);
					v119 = v70.wrapping_add(4u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = i3da52405010071fc(cx, fp.wrapping_add(128000), v105, v56, v120);
					v122 = fla((fp as u64).wrapping_add(35840), 64);
					id73a473afb4cb312(cx, fp.wrapping_add(128000), v105, v121, v117);
					v124 = fla((fp as u64).wrapping_add(131072), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(131072), &v105, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v105, 64);
					v128 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v129 = (((v119 as u64)) as *const u32).read_unaligned();
					v130 = i3da52405010071fc(cx, fp.wrapping_add(128000), v105, v56, v129);
					v131 = fla((fp as u64).wrapping_add(38144), 104);
					v133 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v134 = i3da52405010071fc(cx, fp.wrapping_add(128000), v105, v56, v133);
					v135 = fla((fp as u64).wrapping_add(128000), 64);
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v137 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v139 = lda_u32_o(add64(v137, splat64(4u64 as u64)), v105);
					v140 = fla((fp as u64).wrapping_add(41472), 104);
					ia9d46fb9902e031a(cx, fp.wrapping_add(128000), v105, splat64(v134 as u64), v108, v139);
					v142 = fla((fp as u64).wrapping_add(154112), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(154112), &v105, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v105, 104);
					v146 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v148 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v150 = lda_u32_o(add64(v128, splat64(36u64 as u64)), v105);
					v152 = cne_r(v150, splat(0u32 as u32));
					v153 = bic_r(v105, v152);
					v154 = bsl_r(v153, v146, v148);
					v155 = ia19822c13d985bf6(cx, fp.wrapping_add(128000), v105, v115);
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v157 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v159 = lda_u32_o(add64(v157, splat64(4u64 as u64)), v105);
					v162 = clt_r(v96, mul_r(v155, v159));
					v163 = and_r(v105, v162);
					v164 = any(&v163);
					if v164 {
						v167 = fla((fp as u64).wrapping_add(45056), 480);
						ieb1a9c7b20691bf6(cx, fp.wrapping_add(128000), v163, v108, splat64(v130 as u64));
						v169 = fla((fp as u64).wrapping_add(165376), 480);
						cpyb((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(165376), &v163, 480);
						ia698c1b746b89fdc(cx, fp.wrapping_add(128000), v163, v108, splat64(v130 as u64), v167, v96);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v175 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v177 = lda_u32_o(add64(v175, splat64(0u64 as u64)), v105);
					v179 = clt_r(v96, v177);
					v180 = and_r(v105, v179);
					v181 = any(&v180);
					if v181 {
						icb33145c010f1f85(cx, fp.wrapping_add(128000), v180, v108, v118, splat64(v130 as u64), v96);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v186 = fla((fp as u64).wrapping_add(60416), 216);
					i538abe46fb2bd718(cx, fp.wrapping_add(128000), v105, v108);
					v188 = fla((fp as u64).wrapping_add(143872), 216);
					cpyb((fp as u64).wrapping_add(60416), (fp as u64).wrapping_add(143872), &v105, 216);
					v190 = ld_u32(((fp as u64).wrapping_add(60416)) as *const u8, iota(0), 216);
					v191 = fla((fp as u64).wrapping_add(67328), 216);
					i538abe46fb2bd718(cx, fp.wrapping_add(128000), v105, v108);
					cpyb((fp as u64).wrapping_add(67328), (fp as u64).wrapping_add(143872), &v105, 216);
					v195 = ld_u32(((fp as u64).wrapping_add(67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v196 = add_r(v190, v195);
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v198 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v200 = lda_u32_o(add64(v198, splat64(4u64 as u64)), v105);
					v203 = clt_r(v96, mul_r(v196, v200));
					v204 = and_r(v105, v203);
					v205 = any(&v204);
					if v205 {
						v207 = fla((fp as u64).wrapping_add(74240), 480);
						ieb1a9c7b20691bf6(cx, fp.wrapping_add(128000), v204, v108, splat64(v130 as u64));
						v209 = fla((fp as u64).wrapping_add(165376), 480);
						cpyb((fp as u64).wrapping_add(74240), (fp as u64).wrapping_add(165376), &v204, 480);
						ic33a497c8982a633(cx, fp.wrapping_add(128000), v204, splat64(v130 as u64), v131, v207, v154, v96);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v214 = fla((fp as u64).wrapping_add(89600), 216);
				i538abe46fb2bd718(cx, fp.wrapping_add(128000), v105, v108);
				cpyb((fp as u64).wrapping_add(89600), (fp as u64).wrapping_add(143872), &v105, 216);
				v217 = ld_u32(((fp as u64).wrapping_add(89600)) as *const u8, iota(0), 216);
				v218 = fla((fp as u64).wrapping_add(96512), 480);
				ieb1a9c7b20691bf6(cx, fp.wrapping_add(128000), v105, v108, splat64(v130 as u64));
				v220 = fla((fp as u64).wrapping_add(165376), 480);
				cpyb((fp as u64).wrapping_add(96512), (fp as u64).wrapping_add(165376), &v105, 480);
				v223 = ld_u32(((fp as u64).wrapping_add(96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
				v227 = clt_r(v96, mul_r(v217, add_r(v223, splat(1u32 as u32))));
				v228 = and_r(v105, v227);
				v229 = any(&v228);
				if v229 {
					v231 = fla((fp as u64).wrapping_add(111872), 480);
					ieb1a9c7b20691bf6(cx, fp.wrapping_add(128000), v228, v108, splat64(v130 as u64));
					cpyb((fp as u64).wrapping_add(111872), (fp as u64).wrapping_add(165376), &v228, 480);
					i137b528c1f37e80e(cx, fp.wrapping_add(128000), v228, splat64(v130 as u64), v131, v231, v154, v96);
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

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f3c8c840cfa6b27(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) {
	let mut v2: R<1>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	'b3: {
		v2 = k;
		v29 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = clt_r(a1, splat(v29 as u32));
		v42 = bic_r(v2, v41);
		v45 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
		v46 = bic_r(v42, v45);
		v48 = bsl_r(v42, bsl_r(v46, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v49 = any(&v42);
		if v49 {
			v51 = sub_r(a1, splat(v29 as u32));
			v54 = bsl_r(v42, bsl_r(v46, sub_r(v51, splat(v31 as u32)), v51), splat(0u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = (v33 == 2u32);
		if v58 {
			v60 = R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))) }]);
			v63 = v60;
			break 'b6;
		} else {
			v63 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		if v58 {
			v65 = sub_r(splat(v35 as u32), v63);
			v67 = clt_r(splat(4096u32 as u32), v65);
			v68 = bic_r(v2, v67);
			v69 = bsl_r(v68, v65, splat(4096u32 as u32));
			v72 = v69;
			break 'b9;
		} else {
			v72 = splat(v35 as u32);
			break 'b9;
		}
	}
	v73 = R([{ let r = 0usize; vshlq_u32(v63.0[r], vdupq_n_s32(-7)) }]);
	v79 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), v73), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v80 = fla((fp as u64).wrapping_add(5120), 4);
	{ let v = v48; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = splat(a2 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v57; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v63; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v72; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v79; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = splat(384u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	return ;
}

/// `po_arity`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f7d302ab302023b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	v0 = k;
	v5 = (((a1 as u64)) as *const u64).read_unaligned();
	v6 = a1.wrapping_add(72u64);
	v7 = i81dfbfaba41ecd97(cx, fp.wrapping_add(11776), v0, a0, v5, v6, a2);
	v8 = i2c0acda017309fc5(cx, fp.wrapping_add(11776), v0, splat64(a0 as u64), v5, v6, v7);
	return v8;
}

/// `ukl_stc_window`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5f904caf982d3e3f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32) {
	let mut v3: R<1>;
	let mut v13: R<2>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	'b3: {
		v3 = k;
		v13 = add64(a0, a1);
		v17 = lo::<1, 2>(and_r(add64(a0, a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 1])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 1]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<1, 2>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<1, 2>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 1]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<1, 2>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<1, 2>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `house_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6012ca756c0c0636(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i3da52405010071fc(cx, fp.wrapping_add(8704), v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `wv_own_set_chain`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i601e4051ebb31477(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	'b3: {
		v3 = k;
		v21 = add64(a0, splat64(192u64 as u64));
		v22 = lda_u64(v21, v3);
		v23 = lda_u64(v21, v3);
		v25 = lda_u32(add64(a0, splat64(200u64 as u64)), v3);
		v27 = lda_u32_o(add64(v23, splat64(324u64 as u64)), v3);
		v34 = lda_u32_o(add64(v22, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v27, v25), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v3);
		v35 = add64(a0, splat64(176u64 as u64));
		v36 = lda_u64(v35, v3);
		v37 = lda_u64(v35, v3);
		v38 = lda_u64(v35, v3);
		v40 = lda_u32_o(add64(v38, splat64(520u64 as u64)), v3);
		v45 = lda_u32_o(add64(v38, cat_w(add_r(v40, mul_r(splat(4u32 as u32), v34)), R([vdupq_n_u32(0); 1]))), v3);
		v49 = lda_u32_o(add64(v37, cat_w(add_r(v45, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		v50 = i0f9c3232aff60ed5(cx, fp.wrapping_add(10752), v3, v36, v34, v49);
		v51 = lda_u64(v35, v3);
		v54 = lda_u32_o(add64(v51, cat_w(v50, R([vdupq_n_u32(0); 1]))), v3);
		v55 = cne_r(v54, splat(6u32 as u32));
		v56 = v55;
		v57 = bic_r(v3, v56);
		v58 = any(&v57);
		if v58 {
			v60 = lda_u64(v35, v57);
			v64 = lda_u32_o(add64(v60, cat_w(add_r(v50, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v57);
			v67 = bsl_r(v57, cne_r(and_r(v64, splat(16777216u32 as u32)), splat(0u32 as u32)), v55);
			v70 = v67;
			break 'b3;
		} else {
			v70 = v55;
			break 'b3;
		}
	}
	'b8: {
		v71 = v70;
		v72 = and_r(v3, v71);
		v73 = bic_r(v3, v72);
		v74 = any(&v73);
		if v74 {
			'b9: {
				v76 = add64(a0, splat64(184u64 as u64));
				v77 = lda_u64(v76, v73);
				v78 = lda_u64(v35, v73);
				v82 = lda_u32_o(add64(v78, cat_w(add_r(v50, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v73);
				v83 = idebbd5fad8a1e61e(cx, fp.wrapping_add(10752), v73, v77, v82);
				v85 = ceq_r(v83, splat(4294967295u32 as u32));
				v86 = bic_r(v73, v85);
				v87 = any(&v86);
				if v87 {
					v92 = lda_u64(v76, v86);
					v94 = i06eb4fff08c6e271(cx, fp.wrapping_add(10752), v86, v92, add64(a0, splat64(208u64 as u64)), v83);
					v95 = bsl_r(v86, v94, splat(4294967295u32 as u32));
					v98 = v95;
					break 'b9;
				} else {
					v98 = splat(4294967295u32 as u32);
					break 'b9;
				}
			}
			'b12: {
				v99 = cne_r(v98, splat(4294967295u32 as u32));
				v100 = v99;
				v101 = and_r(v73, v100);
				v102 = any(&v101);
				if v102 {
					v104 = lda_u64(v76, v101);
					v106 = lda_u32(add64(a0, splat64(244u64 as u64)), v101);
					v108 = add_r(mul_r(v106, splat(8u32 as u32)), v98);
					v110 = lda_u32_o(add64(v104, splat64(324u64 as u64)), v101);
					v116 = lda_u32_o(add64(v104, cat_w(add_r(add_r(v110, mul_r(splat(128u32 as u32), v108)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v101);
					v118 = bsl_r(v101, cne_r(v116, splat(0u32 as u32)), v99);
					v121 = v118;
					break 'b12;
				} else {
					v121 = v99;
					break 'b12;
				}
			}
			v122 = bsl_r(v73, v121, splat(if false { u32::MAX } else { 0 }));
			v90 = v122;
			break 'b8;
		} else {
			v90 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v90;
}

/// `ch_fn_entries`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60462584b62be695(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: u32;
	let mut v49: R<1>;
	'b4: {
		v0 = k;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v19 = add_r(splat(1232u32 as u32), mul_r(splat(16u32 as u32), a1));
			v23 = lda_u32_o(add64(a0, cat_w(add_r(v19, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			v25 = and_r(R([{ let r = 0usize; vshlq_u32(v23.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
			(v31, v32) = (1u32, v25);
			'l3: loop {
				'b9: {
					v38 = lda_u32(add64(a0, cat_w(add_r(v19, splat(4u32.wrapping_mul(1u32.wrapping_add(v31)) as u32)), R([vdupq_n_u32(0); 1]))), v0);
					v39 = cne_r(v38, splat(0u32 as u32));
					v41 = and_r(R([{ let r = 0usize; vshlq_u32(v38.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(15u32 as u32));
					v44 = and_r(v39, cgt_r(v41, v32));
					v45 = and_r(v0, v44);
					v46 = bsl_r(v45, v41, v32);
					v47 = any(&v0);
					if v47 {
						v51 = v31.wrapping_add(1u32);
						if v47 {
							if ((v51 < 3u32)) {
								(v31, v32) = (v51, v46);
								continue 'l3;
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
				v49 = add_r(v46, splat(1u32 as u32));
				v29 = v49;
				break 'b4;
			}
		} else {
			v27 = i79100ffa0369a26d(cx, fp.wrapping_add(0), v0, v12, a1);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `ungiven_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i606703828bb489eb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u64, a6: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v27: u32;
	let mut v31: R<1>;
	let mut v35: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v42: u64;
	let mut v48: i32;
	let mut v49: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v86: R<1>;
	let mut v73: u32;
	let mut v88: u32;
	let mut v93: u64;
	let mut v89: R<2>;
	let mut v107: u32;
	'b5: {
		v4 = k;
		v17 = i4e91cc6c67bf4487(cx, fp.wrapping_add(8192), v4, a0, a1, a2);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 1]));
		v20 = and_r(v4, v19);
		v21 = bic_r(v4, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v25 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v27 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v25 < v27)) {
					v35 = v25;
					break 'b6;
				} else {
					v35 = v27;
					break 'b6;
				}
			}
			'b11: {
				if v22 {
					if ((0u32 < v35)) {
						(v37, v38, v39, v40) = (v21, 0u32, splat(0u32 as u32), v20);
						'l12: loop {
							'b19: {
								v42 = (((base_on(&v37, (a3.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
								v48 = (((base_on(&v37, (a3.wrapping_add(((v42.wrapping_add(4u64.wrapping_mul(((v38 as u64)))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
								v49 = (v48 > (0i64 as i32));
								if v49 {
									v61 = i0abdd4f2b05428e3(cx, fp.wrapping_add(8192), v37, a0, a1, a2, a3, v38, a4);
									v62 = bsl_r(v37, v61, splat(if v49 { u32::MAX } else { 0 }));
									v65 = v62;
									break 'b19;
								} else {
									v65 = splat(if v49 { u32::MAX } else { 0 });
									break 'b19;
								}
							}
							v66 = v65;
							v67 = and_r(v37, v66);
							v68 = bsl_r(v67, splat(0u32 as u32), v39);
							v69 = orr_r(v40, v67);
							v70 = bic_r(v37, v69);
							v71 = any(&v70);
							if v71 {
								v73 = v38.wrapping_add(1u32);
								if v71 {
									if ((v73 < v35)) {
										(v37, v38, v39, v40) = (v70, v73, v68, v69);
										continue 'l12;
									} else {
										(v51, v52) = (v69, v68);
										break 'b11;
									}
								} else {
									(v51, v52) = (v69, v68);
									break 'b11;
								}
							} else {
								(v51, v52) = (v69, v68);
								break 'b11;
							}
						}
					} else {
						(v51, v52) = (v20, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v51, v52) = (v20, splat(0u32 as u32));
					break 'b11;
				}
			}
			v53 = bic_r(v21, v51);
			v54 = any(&v53);
			if v54 {
				'b22: {
					if ((a5 != 0u64)) {
						'b27: {
							if v54 {
								if ((0u32 < a4)) {
									v88 = 0u32;
									'l30: loop {
										v89 = idb9865bd633de4df(cx, fp.wrapping_add(8192), v53, a0, a1, a2, v88);
										ie150bb04ba8a920f(cx, fp.wrapping_add(8192), v53, a5, a6, v88, v89);
										if v54 {
											v107 = v88.wrapping_add(1u32);
											if v54 {
												if ((v107 < a4)) {
													v88 = v107;
													continue 'l30;
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v93 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
						(((a5.wrapping_add(((v93.wrapping_add(4u64.wrapping_mul(((a6 as u64)))) as u64))) as u64)) as *mut i32).write_unaligned((-1i64 as i32));
						i61612b4301d2d4e6(cx, fp.wrapping_add(9728), v53, a5, a6, (-1i64 as i32));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				v86 = bsl_r(v53, splat(1u32 as u32), v52);
				v31 = v86;
				break 'b5;
			} else {
				v31 = v52;
				break 'b5;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v31;
}

/// `merge_enc_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6068354ac6be5c8e(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = iae90cd54205ecb76(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_rowsout_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60eca043a08100fd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v67: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v82: u32;
	let mut v86: u32;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: u32;
	'b3: {
		v2 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(14336);
		ief93e876a038bd56(cx, fp.wrapping_add(39936), v2, a0, a1, a2, true);
		v19 = (fp as u64).wrapping_add(59904);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 216);
		v23 = (((v17.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v17.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v26 = (fp as u64).wrapping_add(21248);
		v27 = a1.wrapping_add(4u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		v29 = i3da52405010071fc(cx, fp.wrapping_add(39936), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(39936), v2, v29, v25);
		v32 = (fp as u64).wrapping_add(43008);
		core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		core::ptr::copy((v30 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v36 = i3da52405010071fc(cx, fp.wrapping_add(39936), v2, a0, v35);
		v37 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v67 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = (fp as u64).wrapping_add(25600);
				i51982775fbd0472d(cx, fp.wrapping_add(39936), v2, v16);
				v51 = (fp as u64).wrapping_add(55808);
				core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 216);
				v53 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = (fp as u64).wrapping_add(32512);
				i51982775fbd0472d(cx, fp.wrapping_add(39936), v2, v16);
				core::ptr::copy((v51 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v59 = v53.wrapping_add(v58);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v61 = (((v37 as u64)) as *const u64).read_unaligned();
				v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v64 = v59.wrapping_mul(v63);
				if ((v48 > v64)) {
					v71 = v48;
					break 'b6;
				} else {
					v71 = v64;
					break 'b6;
				}
			}
			'b10: {
				v72 = i82a11ea577231726(cx, fp.wrapping_add(39936), v2, v23);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v74 = (((v37 as u64)) as *const u64).read_unaligned();
				v76 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v79 = v76.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v79)) {
					v82 = 1u32;
					'l9: loop {
						v83 = v82.wrapping_mul(2u32);
						v84 = any(&v2);
						if v84 {
							if ((v83 < v79)) {
								v82 = v83;
								continue 'l9;
							} else {
								v86 = v83;
								break 'b10;
							}
						} else {
							v86 = v83;
							break 'b10;
						}
					}
				} else {
					v86 = 1u32;
					break 'b10;
				}
			}
			v87 = v72.wrapping_mul(v86);
			if ((v71 > v87)) {
				v67 = v71;
				break 'b3;
			} else {
				v67 = v87;
				break 'b3;
			}
		}
	}
	return v67;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6100915f0eef2848(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v43: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<1>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v43 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((fp as u64).wrapping_add(8192), 384);
			v22 = fla((fp as u64).wrapping_add(40704), 384);
			v23 = (fp as u64).wrapping_add(52992);
			id0afc91fcb6081b4(cx, fp.wrapping_add(77824), v1, a0, v17);
			v25 = (fp as u64).wrapping_add(96256);
			core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 384);
			cpy(at((fp as u64).wrapping_add(40704), iota(0), 384), [(v23 as u64); 8], &v1, 384);
			v28 = fla((fp as u64).wrapping_add(41008), 384);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(41008)).wrapping_add(j as u64 * 384)) as *mut u8);
			v30 = fla((fp as u64).wrapping_add(40984), 384);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40984)).wrapping_add(j as u64 * 384)) as *mut u8);
			v32 = fla((fp as u64).wrapping_add(40968), 384);
			stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(40968)).wrapping_add(j as u64 * 384)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(40976), 384);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(40976)).wrapping_add(j as u64 * 384)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(65536), 384);
			cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(40704), &v1, 384);
			v38 = fla((fp as u64).wrapping_add(20480), 384);
			cpyb((fp as u64).wrapping_add(20480), (fp as u64).wrapping_add(65536), &v1, 384);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20480), &v1, 384);
			v41 = i0b1bc66fcea5ab1c(cx, fp.wrapping_add(33792), v1, v21);
			(v45, v46, v47, v48) = (v1, v41, splat(v15 as u32), v10);
			'l4: loop {
				'b9: {
					v49 = any(&v45);
					if v49 {
						v57 = cne_r(v46, splat(4294967295u32 as u32));
						v58 = and_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v62 = i961ab401b74f7098(cx, fp.wrapping_add(33792), v58, a0, splat(v17 as u32), v46, splat(2u32 as u32));
								v63 = eq64(v62, a3);
								v64 = v63;
								v65 = and_r(v58, v64);
								v66 = any(&v65);
								if v66 {
									v69 = i961ab401b74f7098(cx, fp.wrapping_add(33792), v65, a0, splat(v17 as u32), v46, splat(3u32 as u32));
									v71 = bsl_r(v65, eq64(v69, a4), v63);
									v74 = v71;
									break 'b12;
								} else {
									v74 = v63;
									break 'b12;
								}
							}
							'b15: {
								v75 = v74;
								v76 = and_r(v58, v75);
								v77 = any(&v76);
								if v77 {
									v79 = i961ab401b74f7098(cx, fp.wrapping_add(33792), v76, a0, splat(v17 as u32), v46, splat(4u32 as u32));
									v81 = bsl_r(v76, eq64(v79, a5), v74);
									v84 = v81;
									break 'b15;
								} else {
									v84 = v74;
									break 'b15;
								}
							}
							'b18: {
								v85 = v84;
								v86 = and_r(v58, v85);
								v87 = any(&v86);
								if v87 {
									v89 = i961ab401b74f7098(cx, fp.wrapping_add(33792), v86, a0, splat(v17 as u32), v46, splat(5u32 as u32));
									v91 = bsl_r(v86, (lo::<1, 2>(v89)), v47);
									v92 = orr_r(v48, v86);
									(v95, v96) = (v92, v91);
									break 'b18;
								} else {
									(v95, v96) = (v48, v47);
									break 'b18;
								}
							}
							v97 = bic_r(v58, v95);
							v98 = any(&v97);
							if v98 {
								v100 = i0b1bc66fcea5ab1c(cx, fp.wrapping_add(33792), v97, v21);
								(v45, v46, v47, v48) = (v97, v100, v96, v95);
								continue 'l4;
							} else {
								(v51, v52) = (v95, v96);
								break 'b9;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b9;
						}
					} else {
						(v51, v52) = (v48, v47);
						break 'b9;
					}
				}
				v53 = bic_r(v1, v51);
				v54 = bsl_r(v53, splat(4294967295u32 as u32), v52);
				v43 = v54;
				break 'b3;
			}
		}
	}
	return v43;
}

/// `rr_counted`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i612a28acdb7d7cab(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	'b3: {
		v0 = k;
		v7 = i67b927e6df86a410(cx, fp.wrapping_add(2048), v0, a0, a1);
		v10 = ceq_r(cne_r(and_r(v7, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = i67b927e6df86a410(cx, fp.wrapping_add(2048), v12, a0, a1);
			v18 = bsl_r(v12, clt_r(and_r(v15, splat(65535u32 as u32)), splat(51u32 as u32)), v10);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v10;
			break 'b3;
		}
	}
	return v21;
}

