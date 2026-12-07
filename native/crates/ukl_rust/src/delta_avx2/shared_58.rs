//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ch_insert_patterns`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb91816e976a488a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v4: R<1>;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v51: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v48: u32;
	let mut v55: u32;
	let mut v59: bool;
	let mut v56: bool;
	let mut v61: bool;
	let mut v64: bool;
	let mut v326: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v74: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v89: u32;
	let mut v96: u32;
	let mut v103: u32;
	let mut v113: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v83: u32;
	let mut v118: u32;
	let mut v122: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v130: u32;
	let mut v134: u32;
	let mut v84: bool;
	let mut v154: u32;
	let mut v318: u32;
	let mut v146: u32;
	let mut v147: u32;
	let mut v151: u32;
	let mut v157: u32;
	let mut v158: u32;
	let mut v159: u32;
	let mut v155: bool;
	let mut v160: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v168: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v175: u32;
	let mut v242: u32;
	let mut v183: u32;
	let mut v187: u32;
	let mut v190: bool;
	let mut v310: u32;
	let mut v193: u32;
	let mut v200: u32;
	let mut v204: u32;
	let mut v205: bool;
	let mut v255: u32;
	let mut v207: u32;
	let mut v244: u32;
	let mut v245: u32;
	let mut v236: bool;
	let mut v252: u32;
	let mut v304: u32;
	let mut v239: u32;
	let mut v308: u32;
	let mut v264: u32;
	let mut v274: u32;
	let mut v298: bool;
	let mut v276: u32;
	let mut v301: u32;
	'b4: {
		v4 = k;
		v27 = (((a0.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < a1)) {
			(v34, v35) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v37 = 2784u32.wrapping_add(16u32.wrapping_mul(v34));
					v40 = (((a0.wrapping_add(((v37 as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v48 = (((a0.wrapping_add(((v37.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v48 != 0u32)) {
						v55 = v35;
						break 'b7;
					} else {
						'b12: {
							v59 = (v44 > 0u32);
							if v59 {
								v61 = iad2f6a1cd1e7ca2d(cx, fp.wrapping_add(7168), v4, a0, v31, v34);
								v64 = v61;
								break 'b12;
							} else {
								v64 = v59;
								break 'b12;
							}
						}
						if ((0u32 < v44)) {
							(v67, v68) = (0u32, v35);
							'l19: loop {
								'b35: {
									'b24: {
										v74 = (((a0.wrapping_add(((v31.wrapping_add(4u32.wrapping_mul(v40.wrapping_add(v67))) as u64))) as u64)) as *const u32).read_unaligned();
										v78 = (((a0.wrapping_add(((v74.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
										v79 = v74.wrapping_add(48u32);
										if v64 {
											'b25: {
												v89 = (((a0.wrapping_add(((v74.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												if ((v89 == 0u32)) {
													v96 = 0u32;
													break 'b25;
												} else {
													if ((v89 == 2u32)) {
														v96 = 3u32;
														break 'b25;
													} else {
														v103 = (((a0.wrapping_add(((v74.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v103 == 4294967295u32)) {
															v96 = 1u32;
															break 'b25;
														} else {
															v96 = 2u32;
															break 'b25;
														}
													}
												}
											}
											if ((v96 == 3u32)) {
												v83 = v68;
												break 'b35;
											} else {
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
									i26ebb48e3b1737c3(cx, fp.wrapping_add(7168), v4, a0, v74);
									if ((0u32 < v78)) {
										(v113, v114, v115) = (v79, v68, 0u32);
										'l34: loop {
											'b42: {
												v118 = (((a0.wrapping_add(((v113 as u64))) as u64)) as *const u32).read_unaligned();
												v122 = (((a0.wrapping_add(((v113.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												v125 = a0.wrapping_add(((v113.wrapping_add(8u32) as u64)));
												v126 = (((v125 as u64)) as *const u32).read_unaligned();
												v130 = (((a0.wrapping_add(((v113.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
												v134 = (((a0.wrapping_add(((v113.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
												if ((v118 == 2u32)) {
													if ((((v130 & 33423360u32)) != 0u32)) {
														v146 = (((a0.wrapping_add(((v113.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
														v147 = (((v125 as u64)) as *const u32).read_unaligned();
														v151 = v113.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v147))));
														(v157, v158, v159) = (0u32, v151, v114);
														'l45: loop {
															'b57: {
																v160 = 17u32.wrapping_add(v157);
																if ((((v130.wrapping_shr(v160 as u32) & 1u32)) != 0u32)) {
																	v168 = (((a0.wrapping_add(((v158.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v169 = i11e95ec8f1589f33(cx, fp.wrapping_add(7168), v4, a0, v158, v146, 1u32);
																	v171 = (v168 & ((!v169)));
																	if ((v171 != 0u32)) {
																		v183 = (((a0.wrapping_add(((v158.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																		v187 = (((a0.wrapping_add(((v158.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																		v190 = i49853207d3e41fe8(cx, fp.wrapping_add(7168), v4, a0, v27, v29, v183, ((v187 | v171.wrapping_shl(16u32 as u32))));
																		if v190 {
																			v193 = v159.wrapping_add(1u32);
																			v175 = v193;
																			break 'b57;
																		} else {
																			v175 = v159;
																			break 'b57;
																		}
																	} else {
																		v175 = v159;
																		break 'b57;
																	}
																} else {
																	v175 = v159;
																	break 'b57;
																}
															}
															if ((v130.wrapping_shr(v160.wrapping_add(1u32) as u32) == 0u32)) {
																v154 = v175;
																break 'b42;
															} else {
																v200 = (((a0.wrapping_add(((v158.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v204 = v158.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v200))));
																v205 = any(&v4);
																if v205 {
																	v207 = v157.wrapping_add(1u32);
																	if v205 {
																		if ((v207 < 8u32)) {
																			(v157, v158, v159) = (v207, v204, v175);
																			continue 'l45;
																		} else {
																			v154 = v175;
																			break 'b42;
																		}
																	} else {
																		v154 = v175;
																		break 'b42;
																	}
																} else {
																	v154 = v175;
																	break 'b42;
																}
															}
														}
													} else {
														v154 = v114;
														break 'b42;
													}
												} else {
													v154 = v114;
													break 'b42;
												}
											}
											'b54: {
												v155 = any(&v4);
												if v155 {
													'b60: {
														if ((v118 != 5u32)) {
															if ((v118 != 7u32)) {
																if ((v118 != 9u32)) {
																	if ((((v130 & 255u32)) == 255u32)) {
																		if ((v134 != 0u32)) {
																			v236 = i49853207d3e41fe8(cx, fp.wrapping_add(7168), v4, a0, v27, v29, v122, ((v126 | v134.wrapping_shl(16u32 as u32))));
																			if v236 {
																				v239 = v154.wrapping_add(1u32);
																				v242 = v239;
																				break 'b60;
																			} else {
																				v242 = v154;
																				break 'b60;
																			}
																		} else {
																			v242 = v154;
																			break 'b60;
																		}
																	} else {
																		v242 = v154;
																		break 'b60;
																	}
																} else {
																	v242 = v154;
																	break 'b60;
																}
															} else {
																v242 = v154;
																break 'b60;
															}
														} else {
															v242 = v154;
															break 'b60;
														}
													}
													'b79: {
														if v155 {
															if ((0u32 < v126)) {
																(v244, v245) = (0u32, 0u32);
																'l86: loop {
																	'b103: {
																		'b98: {
																			v252 = (((a0.wrapping_add(((v113.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v244)))) as u64))) as u64)) as *const u32).read_unaligned();
																			if ((v252 == 1u32)) {
																				break 'b98;
																			} else {
																				if ((v252 == 4u32)) {
																					break 'b98;
																				} else {
																					if ((v252 == 5u32)) {
																						break 'b98;
																					} else {
																						v274 = v245;
																						break 'b103;
																					}
																				}
																			}
																		}
																		v264 = (v245 | 1u32.wrapping_shl(v244 as u32));
																		v274 = v264;
																		break 'b103;
																	}
																	if v155 {
																		v276 = v244.wrapping_add(1u32);
																		if v155 {
																			if ((v276 < v126)) {
																				(v244, v245) = (v276, v274);
																				continue 'l86;
																			} else {
																				v255 = v274;
																				break 'b79;
																			}
																		} else {
																			v255 = v274;
																			break 'b79;
																		}
																	} else {
																		v255 = v274;
																		break 'b79;
																	}
																}
															} else {
																v255 = 0u32;
																break 'b79;
															}
														} else {
															v255 = 0u32;
															break 'b79;
														}
													}
													'b97: {
														if ((v118 == 1u32)) {
															if ((((v130.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
																if ((((v130 & 255u32)) == 255u32)) {
																	if ((v255 != 0u32)) {
																		v298 = i49853207d3e41fe8(cx, fp.wrapping_add(7168), v4, a0, v27, v29, v122, ((v126 | v255.wrapping_shl(16u32 as u32))));
																		if v298 {
																			v301 = v242.wrapping_add(1u32);
																			v304 = v301;
																			break 'b97;
																		} else {
																			v304 = v242;
																			break 'b97;
																		}
																	} else {
																		v304 = v242;
																		break 'b97;
																	}
																} else {
																	v304 = v242;
																	break 'b97;
																}
															} else {
																v304 = v242;
																break 'b97;
															}
														} else {
															v304 = v242;
															break 'b97;
														}
													}
													v308 = v113.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v126))));
													(v218, v219) = (v308, v304);
													break 'b54;
												} else {
													(v218, v219) = (v113, v154);
													break 'b54;
												}
											}
											if v155 {
												v310 = v115.wrapping_add(1u32);
												if v155 {
													if ((v310 < v78)) {
														(v113, v114, v115) = (v218, v219, v310);
														continue 'l34;
													} else {
														v83 = v219;
														break 'b35;
													}
												} else {
													v83 = v219;
													break 'b35;
												}
											} else {
												v83 = v219;
												break 'b35;
											}
										}
									} else {
										v83 = v68;
										break 'b35;
									}
								}
								v84 = any(&v4);
								if v84 {
									v318 = v67.wrapping_add(1u32);
									if v84 {
										if ((v318 < v44)) {
											(v67, v68) = (v318, v83);
											continue 'l19;
										} else {
											v55 = v83;
											break 'b7;
										}
									} else {
										v55 = v83;
										break 'b7;
									}
								} else {
									v55 = v83;
									break 'b7;
								}
							}
						} else {
							v55 = v35;
							break 'b7;
						}
					}
				}
				v56 = any(&v4);
				if v56 {
					v326 = v34.wrapping_add(1u32);
					if v56 {
						if ((v326 < a1)) {
							(v34, v35) = (v326, v55);
							continue 'l3;
						} else {
							v51 = v55;
							break 'b4;
						}
					} else {
						v51 = v55;
						break 'b4;
					}
				} else {
					v51 = v55;
					break 'b4;
				}
			}
		} else {
			v51 = 0u32;
			break 'b4;
		}
	}
	return v51;
}

/// `rr_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc16babfbcb67873(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v21: bool;
	let mut v22: u32;
	let mut v39: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v36: u32;
	let mut v37: bool;
	let mut v43: u8;
	let mut v45: bool;
	let mut v48: bool;
	let mut v53: u64;
	let mut v54: u8;
	let mut v66: u32;
	let mut v60: u8;
	let mut v50: u32;
	let mut v73: u64;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v87: R<1>;
	let mut v88: u64;
	let mut v89: bool;
	let mut v82: u8;
	let mut v84: u32;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v98: u64;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v108: u64;
	let mut v109: bool;
	let mut v105: u64;
	let mut v125: i64;
	let mut v129: i64;
	let mut v127: i64;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v131: bool;
	let mut v114: u32;
	'b3: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v21 = false;
		v22 = i3fb0740618ec27bf(cx, fp.wrapping_add(5120), v5, a0, a1);
		if ((((v22 & 65535u32)) != 44u32)) {
			v39 = false;
			break 'b3;
		} else {
			'b6: {
				v27 = (fp as u64).wrapping_add(1536);
				v28 = (fp as u64).wrapping_add(5632);
				id706cc209a3b9c5c(cx, fp.wrapping_add(4096), v5, a0, a1, v27.wrapping_sub(v28));
				v32 = (((v27.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v34 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v36 = (((v27.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v37 = (v34 < v36);
				if v37 {
					v43 = (((v32.wrapping_add(((v34 as u64))) as u64)) as *const u8).read_unaligned();
					v45 = (((v43 as i32)) == (45i64 as i32));
					v48 = v45;
					break 'b6;
				} else {
					v48 = v37;
					break 'b6;
				}
			}
			'b11: {
				if v37 {
					'b12: {
						v53 = v32.wrapping_add(((v34 as u64)));
						v54 = (((v53 as u64)) as *const u8).read_unaligned();
						if ((((v54 as i32)) == (45i64 as i32))) {
							break 'b12;
						} else {
							v60 = (((v53 as u64)) as *const u8).read_unaligned();
							if ((((v60 as i32)) == (43i64 as i32))) {
								break 'b12;
							} else {
								v66 = v34;
								break 'b11;
							}
						}
					}
					v50 = v34.wrapping_add(1u32);
					v66 = v50;
					break 'b11;
				} else {
					v66 = v34;
					break 'b11;
				}
			}
			if ((v66 == v36)) {
				v39 = false;
				break 'b3;
			} else {
				'b19: {
					if v48 {
						v73 = 9223372036854775808u64;
						break 'b19;
					} else {
						v73 = 9223372036854775807u64;
						break 'b19;
					}
				}
				'b23: {
					if ((v66 < v36)) {
						(v76, v77, v78, v79) = (v66, 0u64, v9, v21);
						'l22: loop {
							'b33: {
								'b28: {
									v82 = (((v32.wrapping_add(((v76 as u64))) as u64)) as *const u8).read_unaligned();
									v84 = ((v82 as u32)).wrapping_sub(48u32);
									if ((v84 > 9u32)) {
										break 'b28;
									} else {
										v98 = (v84 as u64);
										if ((v77 > v73.wrapping_sub(v98).checked_div(10u64).unwrap_or(0))) {
											break 'b28;
										} else {
											v105 = v77.wrapping_mul(10u64).wrapping_add(v98);
											(v107, v108, v109) = (v78, v105, v79);
											break 'b33;
										}
									}
								}
								v95 = orr_r(v78, v5);
								(v107, v108, v109) = (v95, v77, false);
								break 'b33;
							}
							v110 = bic_r(v5, v107);
							v111 = any(&v110);
							if v111 {
								v114 = if any(&v110) { v76.wrapping_add(1u32) } else { v76 };
								if v111 {
									if ((v114 < v36)) {
										(v76, v77, v78, v79) = (v114, v108, v107, v109);
										continue 'l22;
									} else {
										(v87, v88, v89) = (v107, v108, v109);
										break 'b23;
									}
								} else {
									(v87, v88, v89) = (v107, v108, v109);
									break 'b23;
								}
							} else {
								(v87, v88, v89) = (v107, v108, v109);
								break 'b23;
							}
						}
					} else {
						(v87, v88, v89) = (v9, 0u64, v21);
						break 'b23;
					}
				}
				v90 = bic_r(v5, v87);
				v91 = any(&v90);
				if v91 {
					'b34: {
						if v48 {
							v125 = (0u64.wrapping_sub(v88) as i64);
							v129 = v125;
							break 'b34;
						} else {
							v127 = (v88 as i64);
							v129 = v127;
							break 'b34;
						}
					}
					(((a2 as u64)) as *mut i64).write_unaligned(v129);
					v131 = if any(&v90) { true } else { v89 };
					v39 = v131;
					break 'b3;
				} else {
					v39 = v89;
					break 'b3;
				}
			}
		}
	}
	return v39;
}

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc4f241b1fa28d5a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v53: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(52736);
		i1a24eaf414c40895(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(35840);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(32768), v2, v20, v17, v21.wrapping_sub(v22));
		v25 = (((v18 as u64)) as *const u32).read_unaligned();
		v26 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v25);
		v28 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v29 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v35 = (fp as u64).wrapping_add(28928);
		v36 = (fp as u64).wrapping_add(46592);
		i6f16174e505e7481(cx, fp.wrapping_add(32768), v2, v29, v12, v34, v35.wrapping_sub(v36));
		v40 = (((v35.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v35.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v44 = (((v30 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v53 = 0u32;
			break 'b3;
		} else {
			v51 = v42.wrapping_mul(v40).wrapping_mul(6u32);
			v53 = v51;
			break 'b3;
		}
	}
	return v53;
}

/// `plan_order_order_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc6bf28e957886a6(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v11: R<1>;
	let mut v49: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v73: u64;
	let mut v75: u64;
	let mut v88: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v101: u32;
	let mut v102: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v129: R<1>;
	let mut v134: u64;
	let mut v135: u32;
	let mut v140: R<1>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v149: u64;
	let mut v152: u64;
	let mut v156: u32;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v158: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v172: u32;
	let mut v175: u32;
	v11 = k;
	v49 = 0u32;
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7680);
	v58 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v11, v57.wrapping_sub(v58));
	v61 = fla((fp as u64).wrapping_add(7680), 176);
	v62 = (l64(v61)[first(&v11) & 7] as u64);
	core::ptr::copy((v62 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v65 = cne_r(a27, splat(0u32 as u32));
	v66 = and_r(v11, v65);
	v67 = bic_r(v11, v66);
	v68 = any(&v67);
	if v68 {
		'b7: {
			if ((v50 == 0u32)) {
				v73 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v57 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
				v75 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v67, v73);
				if ((v75 != 0u64)) {
					(((v75.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v75.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v75.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v68 {
				if ((0u32 < v52)) {
					v88 = 0u32;
					'l13: loop {
						'b18: {
							v94 = ((v88.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v95 = a4.wrapping_add(v94);
							v96 = a5.wrapping_add(v94);
							v101 = (((v95.wrapping_add((((32u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								'b19: {
									v112 = (((v96.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v113 = (v112 != 0u32);
									if v113 {
										v127 = splat(if v113 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v96.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v67, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v113 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v129 = bsl_r(v67, ceq_r(v127, R([vdupq_n_u32(0); 1])), splat(if v102 { u32::MAX } else { 0 }));
								v116 = v129;
								break 'b18;
							} else {
								v116 = splat(if v102 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v117 = v116;
							v118 = and_r(v67, v117);
							v119 = any(&v118);
							if v119 {
								v134 = v95.wrapping_add((((160u32.wrapping_add(v50) as u64)).wrapping_mul(4u64)));
								v135 = (((v134 as u64)) as *const u32).read_unaligned();
								(((v134 as u64)) as *mut u32).write_unaligned(v135.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v140 = bic_r(v67, v117);
							if v119 {
								v145 = a1.wrapping_add((((v88.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
								v148 = a2.wrapping_add(((v88.wrapping_mul(v56) as u64)));
								v149 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v57 as u64) as *const u8, (v149 as u64) as *mut u8, 176);
								v152 = (((v148.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
								if ((v152 != 0u64)) {
									v162 = (((v145.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
									v163 = i3da52405010071fc(cx, fp.wrapping_add(28672), v118, v149, v162);
									v165 = (((v163.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v156 = v165;
									break 'b27;
								} else {
									if v119 {
										v169 = (((v145.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
										v170 = i3da52405010071fc(cx, fp.wrapping_add(28672), v118, v149, v169);
										v172 = (((v170.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
										v156 = v172;
										break 'b27;
									} else {
										v156 = v49;
										break 'b27;
									}
								}
							} else {
								v156 = v49;
								break 'b27;
							}
						}
						v158 = (words1(bsl_r(v140, splat(0u32 as u32), splat(v156 as u32)))[first(&v67) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v67, v95, v158);
						if v68 {
							v175 = v88.wrapping_add(1u32);
							if v68 {
								if ((v175 < v52)) {
									v88 = v175;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v67);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_encwords_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcbcef514af63f83(cx: &Cx, fp: *mut u8, k: R<1>, a3: R<2>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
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
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: u32;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: u64;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: u64;
	let mut v152: u64;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u64;
	v5 = k;
	v43 = (fp as u64).wrapping_add(7936);
	v44 = (fp as u64).wrapping_add(73728);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(56832), v5, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7936), 176);
	v48 = (l64(v47)[first(&v5) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = if873a0907899c359(cx, fp.wrapping_add(56832), v5, a3, a27);
	v52 = ceq_r(v50, splat(4294967295u32 as u32));
	v53 = and_r(v5, v52);
	v54 = bic_r(v5, v53);
	v55 = any(&v54);
	if v55 {
		v57 = (words1(v50)[first(&v54) & 7] as u32);
		v58 = i27891ce86ca6cef4(cx, fp.wrapping_add(56832), v54, a3, v57);
		v60 = lda_u32(add64(a3, splat64(12u64 as u64)), v54);
		v61 = mul_r(v50, v60);
		v64 = add64(splat64(a1 as u64), mul64(cat_w(v61, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v66 = lda_u32(add64(a3, splat64(16u64 as u64)), v54);
		v69 = add64(splat64(a2 as u64), cat_w(mul_r(v50, v66), R([vdupq_n_u32(0); 1])));
		v73 = mul_r(v50, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
		v75 = mul64(cat_w(v73, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v76 = add64(splat64(a4 as u64), v75);
		v77 = add64(splat64(a5 as u64), v75);
		v79 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u32, v73.0[r], v54.0[r]) }]);
		v80 = cne_r(v79, splat(0u32 as u32));
		v81 = v80;
		v82 = bic_r(v54, v81);
		v84 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)) as *const u32, v73.0[r], v82.0[r]) }]);
		v87 = orr_r(v80, cne_r(v84, splat(0u32 as u32)));
		v88 = and_r(v54, v87);
		v89 = orr_r(v53, v88);
		v90 = bic_r(v54, v89);
		v91 = any(&v90);
		if v91 {
			v96 = add_r(mul_r(sub_r(splat(a27 as u32), v58), splat(8u32 as u32)), a28);
			v97 = lda_u32(a3, v90);
			v102 = lda_u32_o(add64(v76, mul64(cat_w(add_r(splat(0u32 as u32), v97), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v90);
			v104 = cge_r(v96, v102);
			v105 = and_r(v90, v104);
			v106 = orr_r(v89, v105);
			v107 = bic_r(v90, v106);
			v108 = any(&v107);
			if v108 {
				'b9: {
					v111 = fla((fp as u64).wrapping_add(19968), 216);
					v112 = (l64(v64)[first(&v107) & 7] as u64);
					v113 = (l64(v69)[first(&v107) & 7] as u64);
					v114 = (fp as u64).wrapping_add(19968);
					v115 = (fp as u64).wrapping_add(76800);
					i141ad6184d17b940(cx, fp.wrapping_add(56832), v107, v43, v112, v113, true, v114.wrapping_sub(v115));
					v119 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v120 = add64(v64, splat64(4u64 as u64));
					v121 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u32, v61.0[r], v107.0[r]) }]);
					v122 = i6c2029adf23c09f0(cx, fp.wrapping_add(56832), v107, v43, v121);
					v123 = (l64(v122)[first(&v107) & 7] as u64);
					v125 = eq64(v122, splat64(v123 as u64));
					v126 = bic_r(v107, v125);
					v127 = any(&v126);
					if v127 {
						v130 = (fp as u64).wrapping_add(33792);
						v131 = (fp as u64).wrapping_add(59904);
						ic40d464542a5e34a(cx, fp.wrapping_add(56832), v107, v122, v119, v130.wrapping_sub(v131));
						break 'b9;
					} else {
						v135 = (fp as u64).wrapping_add(33792);
						v136 = (fp as u64).wrapping_add(59904);
						i4cdf4086ec01e68d(cx, fp.wrapping_add(56832), v107, v123, v119, v135.wrapping_sub(v136));
						break 'b9;
					}
				}
				v140 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u32, v61.0[r], v107.0[r]) }]);
				v141 = i6c2029adf23c09f0(cx, fp.wrapping_add(56832), v107, v43, v140);
				v143 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(12u64)) as *const u32, v61.0[r], v107.0[r]) }]);
				v144 = i6c2029adf23c09f0(cx, fp.wrapping_add(56832), v107, v43, v143);
				v145 = fla((fp as u64).wrapping_add(33792), 64);
				v146 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v107, 64);
				v148 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v150 = lda_u32_o(add64(v148, splat64(4u64 as u64)), v107);
				v151 = (fp as u64).wrapping_add(38144);
				v152 = (fp as u64).wrapping_add(70656);
				ib3774b2d662f427b(cx, fp.wrapping_add(56832), v107, v144, v111, v150, v151.wrapping_sub(v152));
				v155 = fla((fp as u64).wrapping_add(38144), 104);
				v156 = fla((fp as u64).wrapping_add(44800), 360);
				v157 = (fp as u64).wrapping_add(44800);
				v158 = (fp as u64).wrapping_add(89088);
				ic77230b1a267c3bd(cx, fp.wrapping_add(56832), v107, v111, v145, v141, v155, v157.wrapping_sub(v158));
				ia1b1afb689b5e30f(cx, fp.wrapping_add(56832), v107, v156, v141, v96);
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

/// `po_waits_on`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcc03911981b5745(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: bool, a5: R<1>, a6: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v28: R<1>;
	let mut v44: u64;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v134: u32;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v137: u64;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: u32;
	v4 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v18 = false;
	(v20, v21, v22, v23) = (v4, 0u32, v13, splat(if v18 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v32 = lda_u32(add64(a1, splat64(52u64 as u64)), v20);
				v34 = clt_r(splat(v21 as u32), v32);
				v35 = and_r(v20, v34);
				v36 = any(&v35);
				if v36 {
					'b9: {
						v39 = ceq_r(splat(v21 as u32), a2);
						v40 = v39;
						v41 = bic_r(v35, v40);
						if a4 {
							v44 = (v21 as u64);
							v48 = bsl_r(v41, eq64(and_r(shr64(a3, (v44 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if a4 { u32::MAX } else { 0 }));
							v51 = v48;
							break 'b9;
						} else {
							v51 = splat(if a4 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					'b12: {
						v52 = orr_r(v39, v51);
						v53 = v52;
						v54 = bic_r(v35, v53);
						v55 = any(&v54);
						if v55 {
							v57 = ibd42cc8bc9026950(cx, fp.wrapping_add(11776), v54, a0, a1, splat(v21 as u32));
							v59 = bsl_r(v54, ceq_r(v57, R([vdupq_n_u32(0); 1])), v52);
							v62 = v59;
							break 'b12;
						} else {
							v62 = v52;
							break 'b12;
						}
					}
					'b17: {
						v63 = v62;
						v64 = and_r(v35, v63);
						v65 = bic_r(v35, v64);
						v66 = bic_r(v65, v22);
						v67 = any(&v66);
						if v67 {
							'b18: {
								v69 = a5;
								v70 = and_r(v66, v69);
								v71 = any(&v70);
								if v71 {
									v80 = lda_u32(add64(a0, splat64(180u64 as u64)), v70);
									v81 = i0f16be80a719991b(cx, fp.wrapping_add(21504), v70, a0, a1, splat(v21 as u32));
									v82 = id8d8d095ff8afe34(cx, fp.wrapping_add(21504), v70, a0, v80, v81, splat(5u32 as u32));
									v84 = eq64(v82, a6);
									v85 = and_r(v70, v84);
									v86 = bsl_r(v85, splat(if true { u32::MAX } else { 0 }), v23);
									v87 = orr_r(v22, v85);
									v88 = bic_r(v70, v64);
									v89 = bic_r(v88, v87);
									v90 = orr_r(v64, v89);
									(v93, v94, v95) = (v90, v87, v86);
									break 'b18;
								} else {
									(v93, v94, v95) = (v64, v22, v23);
									break 'b18;
								}
							}
							v96 = bic_r(v66, v93);
							v97 = bic_r(v96, v94);
							v98 = any(&v97);
							if v98 {
								v100 = i328ce8402443cf09(cx, fp.wrapping_add(11776), v97, a0, a1, splat(v21 as u32));
								(v103, v104, v105, v106) = (v97, 0u32, v95, v94);
								'l23: loop {
									v107 = any(&v103);
									if v107 {
										v110 = clt_r(splat(v104 as u32), v100);
										v111 = and_r(v103, v110);
										v112 = any(&v111);
										if v112 {
											v115 = fla((fp as u64).wrapping_add(11008), 4);
											v137 = (fp as u64).wrapping_add(11008);
											v116 = i9e04e26323589a81(cx, fp.wrapping_add(11776), v111, a0, a1, splat(v21 as u32), v104, v137);
											v117 = ceq_r(v116, splat(1u32 as u32));
											v118 = v117;
											v119 = and_r(v111, v118);
											v120 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v123 = and_r(v117, eq64(v120, a6));
											v124 = and_r(v111, v123);
											v125 = bsl_r(v124, splat(if true { u32::MAX } else { 0 }), v105);
											v126 = orr_r(v106, v124);
											v127 = bic_r(v111, v126);
											v128 = any(&v127);
											if v128 {
												v131 = v104.wrapping_add(1u32);
												(v103, v104, v105, v106) = (v127, v131, v125, v126);
												continue 'l23;
											} else {
												(v74, v75) = (v126, v125);
												break 'b17;
											}
										} else {
											(v74, v75) = (v106, v105);
											break 'b17;
										}
									} else {
										(v74, v75) = (v106, v105);
										break 'b17;
									}
								}
							} else {
								(v74, v75) = (v94, v95);
								break 'b17;
							}
						} else {
							(v74, v75) = (v22, v23);
							break 'b17;
						}
					}
					v76 = bic_r(v35, v74);
					v77 = any(&v76);
					if v77 {
						v134 = v21.wrapping_add(1u32);
						(v20, v21, v22, v23) = (v76, v134, v74, v75);
						continue 'l1;
					} else {
						(v26, v27) = (v74, v75);
						break 'b6;
					}
				} else {
					(v26, v27) = (v22, v23);
					break 'b6;
				}
			} else {
				(v26, v27) = (v22, v23);
				break 'b6;
			}
		}
		v28 = bic_r(v4, v26);
		return bsl_r(v28, splat(if false { u32::MAX } else { 0 }), v27);
	}
}

/// `rel_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibce6b91299f86e6a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: bool) -> R<1> {
	let mut v4: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: u32;
	let mut v79: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v94: u32;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v113: R<1>;
	let mut v119: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v121: R<1>;
	let mut v140: u32;
	'b3: {
		v4 = k;
		v21 = add_r(a3, splat(0u32 as u32));
		v24 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v21), 1);
		v26 = cgt_r(v24, splat(1u32 as u32));
		v27 = bic_r(v4, v26);
		v28 = bsl_r(v27, splat(1u32 as u32), v24);
		if ((a4 > 16u32)) {
			v33 = a4;
			break 'b3;
		} else {
			v33 = 16u32;
			break 'b3;
		}
	}
	'b7: {
		v35 = i8d6c040f147dd6f1(cx, fp.wrapping_add(4096), v4, a1, a2, mul_r(splat(16u32 as u32), v28), 8u32);
		v36 = 120u32.wrapping_mul(v33);
		v37 = ife913d4da3a26e43(cx, fp.wrapping_add(4096), v4, a1, a2, v36, 8u32);
		v38 = ceq_r(v35, splat(4294967295u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(4294967295u32 as u32)));
		v42 = and_r(v4, v41);
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			(v50, v51) = (v43, 0u32);
			'l6: loop {
				'b12: {
					v52 = any(&v50);
					if v52 {
						v56 = clt_r(splat(v51 as u32), v24);
						v57 = and_r(v50, v56);
						v58 = any(&v57);
						if v58 {
							v61 = 16u32.wrapping_mul(v51);
							v62 = add_r(v35, splat(v61 as u32));
							{ let i = words1(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v71 = bic_r(v57, v42);
							v72 = any(&v71);
							if v72 {
								v75 = v51.wrapping_add(1u32);
								(v50, v51) = (v71, v75);
								continue 'l6;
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
				'b19: {
					if v44 {
						if ((0u32 < v36)) {
							v78 = 0u32;
							'l20: loop {
								v79 = add_r(v37, splat(v78 as u32));
								{ let i = words1(v79); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v44 {
									v94 = v78.wrapping_add(8u32);
									if v44 {
										if ((v94 < v36)) {
											v78 = v94;
											continue 'l20;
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
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				'b27: {
					i12d48645c2592f78(cx, fp.wrapping_add(4096), v43, a0, add_r(a3, splat(120u32 as u32)), v35, v24, 8u32);
					i5dbd6bd7318d838e(cx, fp.wrapping_add(4096), v43, a0, add_r(a3, splat(112u32 as u32)), v37, v33, 8u32);
					if a5 {
						v103 = i8d6c040f147dd6f1(cx, fp.wrapping_add(4096), v43, a1, a2, mul_r(splat(8u32 as u32), v28), 8u32);
						v105 = ceq_r(v103, splat(4294967295u32 as u32));
						v106 = and_r(v43, v105);
						v107 = orr_r(v42, v106);
						v108 = bic_r(v43, v107);
						v109 = any(&v108);
						if v109 {
							(v117, v118) = (v108, 0u32);
							'l30: loop {
								'b37: {
									v119 = any(&v117);
									if v119 {
										v126 = clt_r(splat(v118 as u32), v28);
										v127 = and_r(v117, v126);
										v128 = any(&v127);
										if v128 {
											v131 = 8u32.wrapping_mul(v118);
											v132 = add_r(v103, splat(v131 as u32));
											{ let i = words1(v132); stj_u64(v127, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v136 = bic_r(v127, v107);
											v137 = any(&v136);
											if v137 {
												v140 = v118.wrapping_add(1u32);
												(v117, v118) = (v136, v140);
												continue 'l30;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								}
								v121 = add_r(a3, splat(216u32 as u32));
								i12d48645c2592f78(cx, fp.wrapping_add(4096), v108, a0, v121, v103, mul_r(splat(8u32 as u32), v24), 1u32);
								v112 = v108;
								break 'b27;
							}
						} else {
							v112 = v108;
							break 'b27;
						}
					} else {
						v112 = v43;
						break 'b27;
					}
				}
				v113 = bsl_r(v112, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v48 = v113;
				break 'b7;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v48;
}

/// `po_joins`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd42cc8bc9026950(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	'b3: {
		v3 = k;
		v10 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v3);
		v11 = i0f16be80a719991b(cx, fp.wrapping_add(19968), v3, a0, a1, a2);
		v12 = id8d8d095ff8afe34(cx, fp.wrapping_add(19968), v3, a0, v10, v11, splat(4u32 as u32));
		v13 = lda_u64(a1, v3);
		v15 = lda_u32_o(add64(v13, splat64(436u64 as u64)), v3);
		v17 = ne64(v12, cat_w(v15, R([vdupq_n_u32(0); 1])));
		v18 = v17;
		v19 = and_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v22 = lda_u64(a1, v19);
			v24 = lda_u32_o(add64(v22, splat64(432u64 as u64)), v19);
			v27 = bsl_r(v19, ne64(v12, cat_w(v24, R([vdupq_n_u32(0); 1]))), v17);
			v30 = v27;
			break 'b3;
		} else {
			v30 = v17;
			break 'b3;
		}
	}
	'b6: {
		v31 = v30;
		v32 = and_r(v3, v31);
		v33 = any(&v32);
		if v33 {
			v35 = lda_u64(a1, v32);
			v37 = lda_u32_o(add64(v35, splat64(440u64 as u64)), v32);
			v40 = bsl_r(v32, ne64(v12, cat_w(v37, R([vdupq_n_u32(0); 1]))), v30);
			v43 = v40;
			break 'b6;
		} else {
			v43 = v30;
			break 'b6;
		}
	}
	return v43;
}

/// `extra_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd49fffc166f3d3b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v30: R<1>;
	let mut v35: u32;
	let mut v47: R<1>;
	let mut v48: u32;
	let mut v49: u32;
	let mut v42: u8;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: u32;
	let mut v56: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (0u32, a1, v5, v11);
			'l3: loop {
				'b9: {
					v21 = 64u32.wrapping_add(v16.wrapping_mul(16u32));
					v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v24 == 32u32)) {
						v35 = v17.wrapping_sub(1u32);
						if ((v17 == 0u32)) {
							v42 = (((a0.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u8).read_unaligned();
							v43 = (v42 as u32);
							v44 = orr_r(v18, v1);
							(v47, v48, v49) = (v44, v35, v43);
							break 'b9;
						} else {
							(v47, v48, v49) = (v18, v35, v19);
							break 'b9;
						}
					} else {
						(v47, v48, v49) = (v18, v17, v19);
						break 'b9;
					}
				}
				v50 = bic_r(v1, v47);
				v51 = any(&v50);
				if v51 {
					v53 = v16.wrapping_add(1u32);
					if v51 {
						v56 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v53 < v56)) {
							(v16, v17, v18, v19) = (v53, v48, v47, v49);
							continue 'l3;
						} else {
							(v27, v28, v29) = (v47, v48, v49);
							break 'b4;
						}
					} else {
						(v27, v28, v29) = (v47, v48, v49);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v47, v48, v49);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v5, a1, v11);
			break 'b4;
		}
	}
	v30 = bic_r(v1, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `merge_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd4ca96e732c1fe6(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v52: i32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: R<2>;
	let mut v63: u64;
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
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v134: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v140: u64;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v125: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: u32;
	let mut v184: u32;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: u32;
	let mut v190: u32;
	let mut v191: bool;
	let mut v193: u32;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u32;
	let mut v208: u32;
	v5 = k;
	v52 = 0i32;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(8704);
	v59 = (fp as u64).wrapping_add(57856);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(40960), v5, v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(8704), 176);
	v63 = (l64(v62)[first(&v5) & 7] as u64);
	core::ptr::copy((v63 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v65 = i1589d6829c219f01(cx, fp.wrapping_add(40960), v5, a29);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v69 = i31c96e1c255d59d3(cx, fp.wrapping_add(40960), v5, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v56) as u64)));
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
					v96 = (((v83.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
			v128 = fla((fp as u64).wrapping_add(27904), 216);
			v129 = (fp as u64).wrapping_add(27904);
			v130 = (fp as u64).wrapping_add(60928);
			i141ad6184d17b940(cx, fp.wrapping_add(40960), v5, v58, v73, v76, false, v129.wrapping_sub(v130));
			v134 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v135 = v73.wrapping_add(4u64);
			v136 = (((v135 as u64)) as *const u32).read_unaligned();
			v137 = i3da52405010071fc(cx, fp.wrapping_add(40960), v5, v58, v136);
			v138 = fla((fp as u64).wrapping_add(36864), 64);
			v139 = (fp as u64).wrapping_add(36864);
			v140 = (fp as u64).wrapping_add(44032);
			i4cdf4086ec01e68d(cx, fp.wrapping_add(40960), v5, v137, v134, v139.wrapping_sub(v140));
			v144 = ld_u64(((fp as u64).wrapping_add(36864).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v146 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(24u64)) as *const u8, iota(0), 64);
			v148 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(28u64)) as *const u8, iota(0), 64);
			v150 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(32u64)) as *const u8, iota(0), 64);
			v151 = (((v135 as u64)) as *const u32).read_unaligned();
			v152 = i3da52405010071fc(cx, fp.wrapping_add(40960), v5, v58, v151);
			(v154, v155, v156) = (0u32, 0u32, 0u32);
			'l14: loop {
				'b17: {
					v159 = add_r(splat(v85.wrapping_mul(64u32).wrapping_add(v154) as u32), a30);
					v161 = clt_r(add_r(splat(v154 as u32), a30), splat(64u32 as u32));
					v164 = and_r(v161, clt_r(v159, v134));
					v165 = and_r(v5, v164);
					v166 = bic_r(v5, v164);
					v167 = any(&v165);
					if v167 {
						v174 = lda_u32(add64(v144, cat_w(add_r(v146, mul_r(splat(4u32 as u32), v159)), R([vdupq_n_u32(0); 1]))), v165);
						v177 = v174;
						break 'b17;
					} else {
						v177 = splat(v52 as u32);
						break 'b17;
					}
				}
				'b22: {
					v178 = bsl_r(v166, splat((0i64 as i32) as u32), v177);
					v180 = cne_r(v178, splat((0i64 as i32) as u32));
					v181 = bic_r(v5, v180);
					v183 = i8e40625a592b06d0(cx, fp.wrapping_add(40960), v5, bsl_r(v181, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v184 = v155.wrapping_add(v183);
					v186 = R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v178.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
					v187 = bic_r(v5, v186);
					v189 = i8e40625a592b06d0(cx, fp.wrapping_add(40960), v5, bsl_r(v187, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v190 = v156.wrapping_add(v189);
					v191 = any(&v5);
					if v191 {
						v193 = v154.wrapping_add(a31);
						if v191 {
							if ((v193 < 64u32)) {
								(v154, v155, v156) = (v193, v184, v190);
								continue 'l14;
							} else {
								break 'b22;
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				if v89 {
					v201 = (((fp as u64).wrapping_add(36864).wrapping_add(0u64).wrapping_add(first(&v88) as u64 * 64)) as *const u64).read_unaligned();
					v202 = (((fp as u64).wrapping_add(36864).wrapping_add(28u64).wrapping_add(first(&v88) as u64 * 64)) as *const u32).read_unaligned();
					v203 = 4u32.wrapping_mul(v85);
					(((v201.wrapping_add(((v202.wrapping_add(v203) as u64))) as u64)) as *mut u32).write_unaligned(v184);
					v208 = (((fp as u64).wrapping_add(36864).wrapping_add(32u64).wrapping_add(first(&v88) as u64 * 64)) as *const u32).read_unaligned();
					(((v201.wrapping_add(((v208.wrapping_add(v203) as u64))) as u64)) as *mut u32).write_unaligned(v190);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `merge_ixplaces_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd530c1231a91e7d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v60: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v52: u32;
	let mut v53: u32;
	let mut v55: u64;
	let mut v57: u32;
	let mut v58: u32;
	'b3: {
		v1 = k;
		v9 = (fp as u64).wrapping_add(7424);
		v10 = (fp as u64).wrapping_add(54272);
		i1a24eaf414c40895(cx, fp.wrapping_add(34304), v1, a0, a1, a2, false, v9.wrapping_sub(v10));
		v14 = (((v9.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i3da52405010071fc(cx, fp.wrapping_add(34304), v1, a0, v16);
		v18 = (fp as u64).wrapping_add(21248);
		v19 = (fp as u64).wrapping_add(37376);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(34304), v1, v17, v14, v18.wrapping_sub(v19));
		v22 = (((v15 as u64)) as *const u32).read_unaligned();
		v23 = i3da52405010071fc(cx, fp.wrapping_add(34304), v1, a0, v22);
		v25 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v26 = i3da52405010071fc(cx, fp.wrapping_add(34304), v1, a0, v25);
		v27 = (fp as u64).wrapping_add(34304);
		core::ptr::copy((v18 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v32 = (fp as u64).wrapping_add(25600);
		v33 = (fp as u64).wrapping_add(48128);
		i6f16174e505e7481(cx, fp.wrapping_add(34304), v1, v26, v9, v31, v32.wrapping_sub(v33));
		core::ptr::copy((v18 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v37 = (((v27 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v39 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			v43 = (fp as u64).wrapping_add(32256);
			v44 = (fp as u64).wrapping_add(44032);
			i12390aa907de7a8b(cx, fp.wrapping_add(34304), v1, v9, v43.wrapping_sub(v44));
			v47 = (((v43 as u64)) as *const u32).read_unaligned();
			v48 = (fp as u64).wrapping_add(33024);
			i12390aa907de7a8b(cx, fp.wrapping_add(34304), v1, v9, v48.wrapping_sub(v44));
			v52 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v53 = v47.wrapping_add(v52);
			core::ptr::copy((v18 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
			v55 = (((v27 as u64)) as *const u64).read_unaligned();
			v57 = (((v55.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v58 = v53.wrapping_mul(v57);
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `wave_head_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd8d9c3c27b588e8(cx: Cx) {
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
	iaf6f7340aa863392(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe1c5121231d1c8c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	v0 = k;
	v7 = add_r(a3, a4);
	v8 = add_r(a3, splat(1u32 as u32));
	v10 = clt_r(v7, v8);
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, v8);
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, v8);
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, v8);
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe226fcfcf4d0489(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = ie250cbed1a946b99(cx, fp.wrapping_add(3584), v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i4779da3d6f952a06(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i23bc78215341d52d(cx, fp.wrapping_add(3584), v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i8e5a24ed11d3b0f9(cx, fp.wrapping_add(3584), v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe49e441a01edb89(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u32;
	let mut v31: bool;
	let mut v25: u32;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v36: u64;
	let mut v40: u16;
	let mut v41: u32;
	let mut v45: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: u32;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v17 = a0.wrapping_add(((a1 as u64)));
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		if ((v18 != a2)) {
			v31 = false;
			break 'b3;
		} else {
			v25 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 != a3)) {
				v31 = false;
				break 'b3;
			} else {
				'b9: {
					if ((0u32 < a3)) {
						(v33, v34, v35) = (0u32, v10, v15);
						'l8: loop {
							'b12: {
								v36 = v17.wrapping_add(8u64);
								v40 = (((v36.wrapping_add(((2u32.wrapping_mul(v33) as u64))) as u64)) as *const u16).read_unaligned();
								v41 = (v40 as u32);
								v45 = (((a4.wrapping_add((((v33 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 != v45)) {
									v55 = orr_r(v34, v3);
									(v58, v59) = (v55, false);
									break 'b12;
								} else {
									(v58, v59) = (v34, v35);
									break 'b12;
								}
							}
							v60 = bic_r(v3, v58);
							v61 = any(&v60);
							if v61 {
								v63 = v33.wrapping_add(1u32);
								if v61 {
									if ((v63 < a3)) {
										(v33, v34, v35) = (v63, v58, v59);
										continue 'l8;
									} else {
										(v48, v49) = (v58, v59);
										break 'b9;
									}
								} else {
									(v48, v49) = (v58, v59);
									break 'b9;
								}
							} else {
								(v48, v49) = (v58, v59);
								break 'b9;
							}
						}
					} else {
						(v48, v49) = (v10, v15);
						break 'b9;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = if any(&v50) { true } else { v49 };
				v31 = v51;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `phase_encsum`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe4a149c0f82c44f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: u64;
	let mut v34: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	v0 = k;
	v8 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)) % ((w1[j] as u32))) as u32); j += 1; } _o }) };
	v9 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)) / ((w1[j] as u32))) as u32); j += 1; } _o }) };
	v10 = add64(a0, splat64(344u64 as u64));
	v11 = lda_u32(v10, v0);
	v12 = { let w0 = words1(v9); let w1 = words1(v11); let mut _o = [0u32; 8]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
	v13 = lda_u32(v10, v0);
	v14 = { let w0 = words1(v9); let w1 = words1(v13); let mut _o = [0u32; 8]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
	v15 = add64(a0, splat64(248u64 as u64));
	v17 = lda_u64(add64(a0, splat64(216u64 as u64)), v0);
	v18 = i2f5668afb1ce3602(cx, fp.wrapping_add(14336), v0, v15, v17, v14);
	v20 = cge_r(v8, v18);
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v21);
	v23 = any(&v22);
	if v23 {
		'b5: {
			v25 = fla((fp as u64).wrapping_add(12544), 32);
			v26 = (l64(v15)[first(&v22) & 7] as u64);
			v28 = eq64(v15, splat64(v26 as u64));
			v29 = bic_r(v22, v28);
			v30 = any(&v29);
			if v30 {
				v33 = (fp as u64).wrapping_add(12544);
				v34 = (fp as u64).wrapping_add(19456);
				i743e075e3447cc28(cx, fp.wrapping_add(14336), v22, v15, v14, v8, v12, v33.wrapping_sub(v34));
				break 'b5;
			} else {
				v38 = (fp as u64).wrapping_add(12544);
				v39 = (fp as u64).wrapping_add(19456);
				i7a44642e3afb9b4d(cx, fp.wrapping_add(14336), v22, v26, v14, v8, v12, v38.wrapping_sub(v39));
				break 'b5;
			}
		}
		v43 = fla((fp as u64).wrapping_add(14336), 104);
		cpy(at((fp as u64).wrapping_add(14336), iota(0), 104), l64(v15), &v22, 104);
		v45 = fla((fp as u64).wrapping_add(14376), 104);
		v46 = ld_u32(((fp as u64).wrapping_add(14376)) as *const u8, iota(0), 104);
		v47 = fla((fp as u64).wrapping_add(14432), 104);
		v48 = ld_u32(((fp as u64).wrapping_add(14432)) as *const u8, iota(0), 104);
		iecdb02748e455e8c(cx, fp.wrapping_add(14336), v22, a0, v25, add_r(v46, mul_r(add_r(mul_r(add_r(mul_r(v14, v48), v12), splat(6u32 as u32)), v8), splat(128u32 as u32))));
		return ;
	} else {
		return ;
	}
}

/// `plan_lines_list_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe5349c0fe791335(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v10: R<1>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u32;
	let mut v112: u32;
	let mut v125: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	v10 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(38912);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(22016), v10, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v10) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i1589d6829c219f01(cx, fp.wrapping_add(22016), v10, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i31c96e1c255d59d3(cx, fp.wrapping_add(22016), v10, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v74 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v10, v98);
			v100 = bic_r(v10, v99);
			v101 = any(&v100);
			if v101 {
				'b14: {
					v104 = (((v68.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v105 = i3da52405010071fc(cx, fp.wrapping_add(22016), v100, v53, v104);
					v107 = (((v68.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v108 = i3da52405010071fc(cx, fp.wrapping_add(22016), v100, v53, v107);
					v110 = (((v105.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
					v112 = 336u32.wrapping_add(4480u32.wrapping_mul(v110));
					if v101 {
						if ((0u32 < v110)) {
							(v115, v116) = (0u32, 0u32);
							'l15: loop {
								'b18: {
									v122 = (((v108.wrapping_add(((336u32.wrapping_add(4480u32.wrapping_mul(v115)).wrapping_add(416u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v122 != 0u32)) {
										(((v108.wrapping_add(((v112.wrapping_add(4u32.wrapping_mul(v116)) as u64))) as u64)) as *mut u32).write_unaligned(v115);
										v143 = v116.wrapping_add(1u32);
										v146 = v143;
										break 'b18;
									} else {
										v146 = v116;
										break 'b18;
									}
								}
								if v101 {
									v148 = v115.wrapping_add(1u32);
									if v101 {
										if ((v148 < v110)) {
											(v115, v116) = (v148, v146);
											continue 'l15;
										} else {
											v125 = v146;
											break 'b14;
										}
									} else {
										v125 = v146;
										break 'b14;
									}
								} else {
									v125 = v146;
									break 'b14;
								}
							}
						} else {
							v125 = 0u32;
							break 'b14;
						}
					} else {
						v125 = 0u32;
						break 'b14;
					}
				}
				(((v108.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v125);
				(((v108.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v108.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v110);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe78dd4dfd13c9a5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i0a5683c6abff36bc(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i7e42c064712dd78e(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `ukl_sg_shuffle_up_u64`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe82f90df80a5566(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<2>;
	v1 = k;
	v4 = lo::<1, 2>(a0);
	v5 = { let (_d, _v, _k) = ((a1) as u32, v4, v1); match _d { 1 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) } }]), _v), 2 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) } }]), _v), 4 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up4_first_u32(_k.0[0]) } else { vshuf_up4_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up4_first_u32(_v.0[0]) } else { vshuf_up4_u32(_v.0[r - 1], _v.0[r]) } }]), _v), _ => { let v = words1(_v); let b = bits(&_k); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<1, 2>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let (_d, _v, _k) = ((a1) as u32, v12, v1); match _d { 1 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) } }]), _v), 2 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) } }]), _v), 4 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up4_first_u32(_k.0[0]) } else { vshuf_up4_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up4_first_u32(_v.0[0]) } else { vshuf_up4_u32(_v.0[r - 1], _v.0[r]) } }]), _v), _ => { let v = words1(_v); let b = bits(&_k); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 1])));
}

/// `merge_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibecbfd3c9f4e2f5d(cx: Cx) {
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
	ifcd938e2b3e518a1(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_map_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibef233758586ce27(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v31: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v52: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v95: u32;
	'b4: {
		v1 = k;
		v17 = lda_u64(add64(a2, splat64(8u64 as u64)), v1);
		v19 = lda_u32_o(add64(v17, splat64(360u64 as u64)), v1);
		v21 = ceq_r(v19, splat(0u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = sub_r(v19, splat(1u32 as u32));
			v27 = i1e9cef0f8b145824(cx, fp.wrapping_add(10240), v23, a3, a4, a5);
			v28 = and_r(v27, v26);
			(v33, v34, v35, v36, v37) = (v23, 0u32, v28, splat(0u32 as u32), v22);
			'l3: loop {
				'b9: {
					v38 = any(&v33);
					if v38 {
						v46 = cle_r(splat(v34 as u32), v26);
						v47 = and_r(v33, v46);
						v48 = any(&v47);
						if v48 {
							'b14: {
								v52 = lda_u64(add64(a2, splat64(16u64 as u64)), v47);
								v57 = lda_u32(add64(v52, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v35)), R([vdupq_n_u32(0); 1]))), v47);
								v59 = ceq_r(v57, splat(0u32 as u32));
								v60 = and_r(v47, v59);
								v61 = bsl_r(v60, splat(0u32 as u32), v36);
								v62 = orr_r(v37, v60);
								v63 = bic_r(v47, v62);
								v64 = any(&v63);
								if v64 {
									'b15: {
										v69 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v57.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(7u32 as u32)), a3);
										v70 = v69;
										v71 = and_r(v63, v70);
										v72 = any(&v71);
										if v72 {
											v81 = i5d1e07e9a3c9ea72(cx, fp.wrapping_add(10240), v71, a0, a1, a2, a3, v57, a4, a5);
											v82 = bsl_r(v71, v81, v69);
											v85 = v82;
											break 'b15;
										} else {
											v85 = v69;
											break 'b15;
										}
									}
									v86 = v85;
									v87 = and_r(v63, v86);
									v88 = bsl_r(v87, v57, v61);
									v89 = orr_r(v62, v87);
									v90 = bic_r(v63, v89);
									v93 = bsl_r(v90, and_r(add_r(v35, splat(1u32 as u32)), v26), v35);
									(v75, v76, v77) = (v89, v93, v88);
									break 'b14;
								} else {
									(v75, v76, v77) = (v62, v35, v61);
									break 'b14;
								}
							}
							v78 = bic_r(v47, v75);
							v79 = any(&v78);
							if v79 {
								v95 = v34.wrapping_add(1u32);
								(v33, v34, v35, v36, v37) = (v78, v95, v76, v77, v75);
								continue 'l3;
							} else {
								(v40, v41) = (v75, v77);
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
				v42 = bic_r(v23, v40);
				v43 = bsl_r(v42, splat(0u32 as u32), v41);
				v31 = v43;
				break 'b4;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `kill_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf28bab5cc5fd86d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	'b3: {
		v0 = k;
		v7 = (((a0 as u64)) as *const u64).read_unaligned();
		v9 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v12 = mul_r(splat(4u32 as u32), a1);
		v13 = add_r(splat(v9 as u32), v12);
		v16 = ldg_u32_o((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v13), 1);
		v17 = mul_r(splat(4u32 as u32), a2);
		v18 = add_r(splat(v9 as u32), v17);
		v21 = ldg_u32_o((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v18), 1);
		v23 = cne_r(v16, v21);
		v24 = and_r(v0, v23);
		v25 = clt_r(v16, v21);
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = add_r(splat(v11 as u32), v12);
			v32 = ldg_u32_o((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v26, v29), 1);
			v33 = add_r(splat(v11 as u32), v17);
			v36 = ldg_u32_o((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v26, v33), 1);
			v38 = cne_r(v32, v36);
			v39 = and_r(v26, v38);
			v41 = bsl_r(v39, clt_r(v32, v36), v25);
			v42 = orr_r(v24, v39);
			v43 = bic_r(v26, v42);
			v45 = bsl_r(v43, clt_r(a1, a2), v41);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v25;
			break 'b3;
		}
	}
	return v48;
}

/// `wave_join_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf33256cefee9bcc(cx: Cx) {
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
	i3c4fe17640e65f69(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `enc_form`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf6580e0c5fcbb01(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = sar64(a1, ((18i64 as i64) as u32) % 64);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = and_r(a1, splat64((262143i64 as i64) as u64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = a1;
						v29 = sub64(v26, a2);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = sar64(a1, ((18i64 as i64) as u32) % 64);
							v38 = sub64(v34, sar64(a2, ((18i64 as i64) as u32) % 64));
							v16 = v38;
							break 'b3;
						} else {
							v40 = and_r(a1, splat64((262143i64 as i64) as u64));
							v42 = sub64(v40, and_r(a2, splat64((262143i64 as i64) as u64)));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `merge_xpasses_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf7469956c437456(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: u64;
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
	let mut v109: u64;
	let mut v110: u64;
	let mut v114: R<1>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: R<2>;
	let mut v119: u64;
	let mut v120: u64;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v185: R<1>;
	let mut v186: u32;
	let mut v190: bool;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: R<2>;
	let mut v198: u64;
	let mut v199: u64;
	let mut v202: R<2>;
	let mut v203: u64;
	let mut v204: u64;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v209: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v216: R<2>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(7936);
	v56 = (fp as u64).wrapping_add(82944);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(66048), v5, v55.wrapping_sub(v56));
	v59 = fla((fp as u64).wrapping_add(7936), 176);
	v60 = (l64(v59)[first(&v5) & 7] as u64);
	core::ptr::copy((v60 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v62 = i1589d6829c219f01(cx, fp.wrapping_add(66048), v5, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i31c96e1c255d59d3(cx, fp.wrapping_add(66048), v5, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v53) as u64)));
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
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v5, v103);
			v105 = bic_r(v5, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 216);
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(86016);
					i141ad6184d17b940(cx, fp.wrapping_add(66048), v105, v55, v70, v73, false, v109.wrapping_sub(v110));
					v114 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v115 = v70.wrapping_add(4u64);
					v116 = (((v115 as u64)) as *const u32).read_unaligned();
					v117 = i3da52405010071fc(cx, fp.wrapping_add(66048), v105, v55, v116);
					v118 = fla((fp as u64).wrapping_add(33792), 64);
					v119 = (fp as u64).wrapping_add(33792);
					v120 = (fp as u64).wrapping_add(69120);
					i4cdf4086ec01e68d(cx, fp.wrapping_add(66048), v105, v117, v114, v119.wrapping_sub(v120));
					v124 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v126 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v128 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(20u64)) as *const u8, iota(0), 64);
					v129 = (((v115 as u64)) as *const u32).read_unaligned();
					v130 = i3da52405010071fc(cx, fp.wrapping_add(66048), v105, v55, v129);
					v132 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v133 = i3da52405010071fc(cx, fp.wrapping_add(66048), v105, v55, v132);
					v134 = fla((fp as u64).wrapping_add(66048), 64);
					cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v105, 64);
					v136 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v138 = lda_u32_o(add64(v136, splat64(4u64 as u64)), v105);
					v139 = fla((fp as u64).wrapping_add(38144), 104);
					v140 = (fp as u64).wrapping_add(38144);
					v141 = (fp as u64).wrapping_add(79872);
					ib3774b2d662f427b(cx, fp.wrapping_add(66048), v105, splat64(v133 as u64), v108, v138, v140.wrapping_sub(v141));
					v145 = ld_u64(((fp as u64).wrapping_add(38144).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v147 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v149 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v105, 64);
					v151 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v153 = lda_u32_o(add64(v151, splat64(0u64 as u64)), v105);
					v155 = lda_u32_o(add64(v124, splat64(24u64 as u64)), v105);
					v157 = clt_r(v155, v153);
					v158 = bic_r(v105, v157);
					v159 = bsl_r(v158, splat(0u32 as u32), v153);
					v161 = clt_r(v96, v159);
					v162 = and_r(v105, v161);
					v163 = bic_r(v105, v161);
					v164 = any(&v162);
					if v164 {
						cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v162, 64);
						v168 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
						v169 = fla((fp as u64).wrapping_add(66072), 64);
						v170 = ld_u32(((fp as u64).wrapping_add(66072)) as *const u8, iota(0), 64);
						v171 = fla((fp as u64).wrapping_add(66092), 64);
						v172 = ld_u32(((fp as u64).wrapping_add(66092)) as *const u8, iota(0), 64);
						v173 = fla((fp as u64).wrapping_add(68608), 16);
						stj_u64(v162, v168, |j| (((fp as u64).wrapping_add(68608).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v162, v170, |j| (((fp as u64).wrapping_add(68608).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v162, v172, |j| (((fp as u64).wrapping_add(68608).wrapping_add(12u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						v180 = fla((fp as u64).wrapping_add(45056), 16);
						cpyb((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(68608), &v162, 16);
						cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v162, 64);
						v183 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
						v185 = lda_u32_o(add64(v183, splat64(0u64 as u64)), v162);
						v186 = (((fp as u64).wrapping_add(33792).wrapping_add(16u64).wrapping_add(first(&v162) as u64 * 64)) as *const u32).read_unaligned();
						icdce0108aecac6ab(cx, fp.wrapping_add(66048), v162, v180, v124, 24u32, v124, v186, v128, v185, v96);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v190 = any(&v163);
				if v190 {
					v192 = fla((fp as u64).wrapping_add(54784), 288);
					v193 = (fp as u64).wrapping_add(54784);
					v194 = (fp as u64).wrapping_add(91136);
					i7ad71fba7295f190(cx, fp.wrapping_add(66048), v163, v108, splat64(v130 as u64), v193.wrapping_sub(v194));
					v197 = fla((fp as u64).wrapping_add(45568), 288);
					v198 = (fp as u64).wrapping_add(45568);
					v199 = (fp as u64).wrapping_add(88064);
					ie6f33e72848d5d5b(cx, fp.wrapping_add(66048), v163, v139, v192, splat64(v130 as u64), v198.wrapping_sub(v199));
					v202 = fla((fp as u64).wrapping_add(64000), 20);
					v203 = (fp as u64).wrapping_add(64000);
					v204 = (fp as u64).wrapping_add(75776);
					if99bbad6d82e66d7(cx, fp.wrapping_add(66048), v163, v108, v203.wrapping_sub(v204));
					v207 = ld_u32(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 20);
					v208 = fla((fp as u64).wrapping_add(64768), 20);
					v209 = (fp as u64).wrapping_add(64768);
					if99bbad6d82e66d7(cx, fp.wrapping_add(66048), v163, v108, v209.wrapping_sub(v204));
					v213 = ld_u32(((fp as u64).wrapping_add(64768).wrapping_add(8u64)) as *const u8, iota(0), 20);
					v214 = add_r(v207, v213);
					cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v163, 64);
					v216 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v218 = lda_u32_o(add64(v216, splat64(4u64 as u64)), v163);
					v219 = mul_r(v214, v218);
					i7397fe6e3c24e9fb(cx, fp.wrapping_add(66048), v163, v197, v124, 32u32, v145, v147, v149, v219, sub_r(v96, v159));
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

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf7ce170656f7dc3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: u32;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = (if true { AtomicU32::from_ptr((v8.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v12 as i32));
}

/// `pl_kf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf9ae94d8f0d1c22(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v0: R<1>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v48: u32;
	let mut v46: u32;
	let mut v54: u32;
	let mut v52: u32;
	let mut v60: u32;
	let mut v58: u32;
	let mut v66: u32;
	let mut v64: u32;
	let mut v72: u32;
	let mut v70: u32;
	let mut v78: u32;
	let mut v76: u32;
	let mut v84: u32;
	let mut v82: u32;
	let mut v90: u32;
	let mut v88: u32;
	let mut v96: u32;
	let mut v94: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	'b3: {
		v0 = k;
		v24 = (((a1 as u64)) as *const u64).read_unaligned();
		v26 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v32 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v40 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v41 = (fp as u64).wrapping_add(8192);
		core::ptr::copy((a0 as u64) as *const u8, (v41 as u64) as *mut u8, 176);
		if ((v24 == 18446744073709551615u64)) {
			v48 = 4294967295u32;
			break 'b3;
		} else {
			v46 = (v24 as u32);
			v48 = v46;
			break 'b3;
		}
	}
	'b6: {
		if ((v26 == 18446744073709551615u64)) {
			v54 = 4294967295u32;
			break 'b6;
		} else {
			v52 = (v26 as u32);
			v54 = v52;
			break 'b6;
		}
	}
	'b9: {
		if ((v28 == 18446744073709551615u64)) {
			v60 = 4294967295u32;
			break 'b9;
		} else {
			v58 = (v28 as u32);
			v60 = v58;
			break 'b9;
		}
	}
	'b12: {
		if ((v30 == 18446744073709551615u64)) {
			v66 = 4294967295u32;
			break 'b12;
		} else {
			v64 = (v30 as u32);
			v66 = v64;
			break 'b12;
		}
	}
	'b15: {
		if ((v32 == 18446744073709551615u64)) {
			v72 = 4294967295u32;
			break 'b15;
		} else {
			v70 = (v32 as u32);
			v72 = v70;
			break 'b15;
		}
	}
	'b18: {
		if ((v34 == 18446744073709551615u64)) {
			v78 = 4294967295u32;
			break 'b18;
		} else {
			v76 = (v34 as u32);
			v78 = v76;
			break 'b18;
		}
	}
	'b21: {
		if ((v36 == 18446744073709551615u64)) {
			v84 = 4294967295u32;
			break 'b21;
		} else {
			v82 = (v36 as u32);
			v84 = v82;
			break 'b21;
		}
	}
	'b24: {
		if ((v38 == 18446744073709551615u64)) {
			v90 = 4294967295u32;
			break 'b24;
		} else {
			v88 = (v38 as u32);
			v90 = v88;
			break 'b24;
		}
	}
	'b27: {
		if ((v40 == 18446744073709551615u64)) {
			v96 = 4294967295u32;
			break 'b27;
		} else {
			v94 = (v40 as u32);
			v96 = v94;
			break 'b27;
		}
	}
	v97 = fla((fp as u64).wrapping_add(15360), 216);
	v98 = add64(splat64(a2 as u64), v97);
	v99 = add64(v98, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 216), [(v41.wrapping_add(0u64) as u64); 8], &v0, 176);
	stj_u32(v0, splat(v48 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v54 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(180u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v60 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v66 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(188u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v72 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v78 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(196u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v84 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v90 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v96 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	return ;
}

