//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `uglycl_op`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i14a31df07a060a30(cx: &Cx, fp: *mut u8, k: R<2>, a0: u32, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v5: u32;
	let mut v71: u32;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v59: R<2>;
	let mut v60: u32;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v13: bool;
	let mut v17: bool;
	let mut v21: bool;
	let mut v25: bool;
	let mut v29: bool;
	let mut v33: bool;
	let mut v37: bool;
	let mut v41: bool;
	let mut v45: bool;
	let mut v49: bool;
	let mut v53: bool;
	let mut v57: bool;
	let mut v61: bool;
	let mut v65: bool;
	let mut v69: bool;
	let mut v89: u32;
	let mut v9: u32;
	let mut v93: u32;
	let mut v185: bool;
	let mut v199: bool;
	let mut v213: u32;
	let mut v102: u32;
	let mut v100: u32;
	let mut v113: u32;
	let mut v109: u32;
	let mut v126: u32;
	let mut v134: u32;
	let mut v142: u32;
	let mut v150: u32;
	let mut v158: u32;
	let mut v166: u32;
	let mut v174: u32;
	let mut v182: u32;
	let mut v189: bool;
	let mut v192: bool;
	let mut v206: bool;
	let mut v204: bool;
	let mut v103: u32;
	let mut v114: u32;
	let mut v118: u32;
	let mut v127: u32;
	let mut v135: u32;
	let mut v143: u32;
	let mut v151: u32;
	let mut v159: u32;
	let mut v167: u32;
	let mut v175: u32;
	let mut v183: u32;
	let mut v119: u32;
	let mut v196: u32;
	let mut v210: u32;
	let mut v197: u32;
	let mut v211: u32;
	'b62: {
		'b31: {
			'b30: {
				'b29: {
					'b28: {
						'b27: {
							'b26: {
								'b25: {
									'b24: {
										'b23: {
											'b22: {
												'b21: {
													'b20: {
														'b19: {
															'b18: {
																'b17: {
																	v0 = k;
																	v4 = R([vdupq_n_u32(0); 2]);
																	v5 = 0u32;
																	match a0 {
																		4u32 => {
																			v71 = a1.wrapping_add(a2);
																			(v11, v12) = (v4, v71);
																			break 'b17;
																		}
																		5u32 => {
																			(v11, v12) = (v0, v5);
																			break 'b17;
																		}
																		6u32 => {
																			(v15, v16) = (v0, v5);
																			break 'b18;
																		}
																		7u32 => {
																			(v19, v20) = (v0, v5);
																			break 'b19;
																		}
																		8u32 => {
																			(v23, v24) = (v0, v5);
																			break 'b20;
																		}
																		9u32 => {
																			(v27, v28) = (v0, v5);
																			break 'b21;
																		}
																		10u32 => {
																			(v31, v32) = (v0, v5);
																			break 'b22;
																		}
																		11u32 => {
																			(v35, v36) = (v0, v5);
																			break 'b23;
																		}
																		12u32 => {
																			(v39, v40) = (v0, v5);
																			break 'b24;
																		}
																		13u32 => {
																			(v43, v44) = (v0, v5);
																			break 'b25;
																		}
																		14u32 => {
																			(v47, v48) = (v0, v5);
																			break 'b26;
																		}
																		15u32 => {
																			(v51, v52) = (v0, v5);
																			break 'b27;
																		}
																		16u32 => {
																			(v55, v56) = (v0, v5);
																			break 'b28;
																		}
																		17u32 => {
																			(v59, v60) = (v0, v5);
																			break 'b29;
																		}
																		18u32 => {
																			(v63, v64) = (v0, v5);
																			break 'b30;
																		}
																		_ => {
																			(v67, v68) = (v0, v5);
																			break 'b31;
																		}
																	}
																}
																v13 = any(&v11);
																if v13 {
																	v89 = if any(&v11) { a1.wrapping_sub(a2) } else { v12 };
																	(v15, v16) = (v4, v89);
																	break 'b18;
																} else {
																	v9 = v12;
																	break 'b62;
																}
															}
															v17 = any(&v15);
															if v17 {
																v93 = if any(&v15) { a1.wrapping_mul(a2) } else { v16 };
																(v19, v20) = (v4, v93);
																break 'b19;
															} else {
																v9 = v16;
																break 'b62;
															}
														}
														v21 = any(&v19);
														if v21 {
															'b87: {
																if ((a2 == 0u32)) {
																	v102 = 0u32;
																	break 'b87;
																} else {
																	v100 = a1.checked_div(a2).unwrap_or(0);
																	v102 = v100;
																	break 'b87;
																}
															}
															v103 = if any(&v19) { v102 } else { v20 };
															(v23, v24) = (v4, v103);
															break 'b20;
														} else {
															v9 = v20;
															break 'b62;
														}
													}
													v25 = any(&v23);
													if v25 {
														'b88: {
															if ((a2 == 0u32)) {
																v113 = 0u32;
																break 'b88;
															} else {
																'b101: {
																	v109 = a1.checked_div(a2).unwrap_or(0);
																	if ((a1.checked_rem(a2).unwrap_or(0) != 0u32)) {
																		v118 = 1u32;
																		break 'b101;
																	} else {
																		v118 = 0u32;
																		break 'b101;
																	}
																}
																v119 = v109.wrapping_add(v118);
																v113 = v119;
																break 'b88;
															}
														}
														v114 = if any(&v23) { v113 } else { v24 };
														(v27, v28) = (v4, v114);
														break 'b21;
													} else {
														v9 = v24;
														break 'b62;
													}
												}
												v29 = any(&v27);
												if v29 {
													'b91: {
														if ((a1 < a2)) {
															v126 = a1;
															break 'b91;
														} else {
															v126 = a2;
															break 'b91;
														}
													}
													v127 = if any(&v27) { v126 } else { v28 };
													(v31, v32) = (v4, v127);
													break 'b22;
												} else {
													v9 = v28;
													break 'b62;
												}
											}
											v33 = any(&v31);
											if v33 {
												'b92: {
													if ((a1 > a2)) {
														v134 = a1;
														break 'b92;
													} else {
														v134 = a2;
														break 'b92;
													}
												}
												v135 = if any(&v31) { v134 } else { v32 };
												(v35, v36) = (v4, v135);
												break 'b23;
											} else {
												v9 = v32;
												break 'b62;
											}
										}
										v37 = any(&v35);
										if v37 {
											'b93: {
												if ((a1 < a2)) {
													v142 = 1u32;
													break 'b93;
												} else {
													v142 = 0u32;
													break 'b93;
												}
											}
											v143 = if any(&v35) { v142 } else { v36 };
											(v39, v40) = (v4, v143);
											break 'b24;
										} else {
											v9 = v36;
											break 'b62;
										}
									}
									v41 = any(&v39);
									if v41 {
										'b94: {
											if ((a1 <= a2)) {
												v150 = 1u32;
												break 'b94;
											} else {
												v150 = 0u32;
												break 'b94;
											}
										}
										v151 = if any(&v39) { v150 } else { v40 };
										(v43, v44) = (v4, v151);
										break 'b25;
									} else {
										v9 = v40;
										break 'b62;
									}
								}
								v45 = any(&v43);
								if v45 {
									'b95: {
										if ((a1 == a2)) {
											v158 = 1u32;
											break 'b95;
										} else {
											v158 = 0u32;
											break 'b95;
										}
									}
									v159 = if any(&v43) { v158 } else { v44 };
									(v47, v48) = (v4, v159);
									break 'b26;
								} else {
									v9 = v44;
									break 'b62;
								}
							}
							v49 = any(&v47);
							if v49 {
								'b96: {
									if ((a1 != a2)) {
										v166 = 1u32;
										break 'b96;
									} else {
										v166 = 0u32;
										break 'b96;
									}
								}
								v167 = if any(&v47) { v166 } else { v48 };
								(v51, v52) = (v4, v167);
								break 'b27;
							} else {
								v9 = v48;
								break 'b62;
							}
						}
						v53 = any(&v51);
						if v53 {
							'b97: {
								if ((a1 > a2)) {
									v174 = 1u32;
									break 'b97;
								} else {
									v174 = 0u32;
									break 'b97;
								}
							}
							v175 = if any(&v51) { v174 } else { v52 };
							(v55, v56) = (v4, v175);
							break 'b28;
						} else {
							v9 = v52;
							break 'b62;
						}
					}
					v57 = any(&v55);
					if v57 {
						'b98: {
							if ((a1 >= a2)) {
								v182 = 1u32;
								break 'b98;
							} else {
								v182 = 0u32;
								break 'b98;
							}
						}
						v183 = if any(&v55) { v182 } else { v56 };
						(v59, v60) = (v4, v183);
						break 'b29;
					} else {
						v9 = v56;
						break 'b62;
					}
				}
				v61 = any(&v59);
				if v61 {
					'b99: {
						v185 = (a1 != 0u32);
						if v185 {
							v189 = if any(&v59) { ((a2 != 0u32)) } else { v185 };
							v192 = v189;
							break 'b99;
						} else {
							v192 = v185;
							break 'b99;
						}
					}
					'b106: {
						if v192 {
							v196 = 1u32;
							break 'b106;
						} else {
							v196 = 0u32;
							break 'b106;
						}
					}
					v197 = if any(&v59) { v196 } else { v60 };
					(v63, v64) = (v4, v197);
					break 'b30;
				} else {
					v9 = v60;
					break 'b62;
				}
			}
			v65 = any(&v63);
			if v65 {
				'b100: {
					v199 = (a1 != 0u32);
					if v199 {
						v206 = v199;
						break 'b100;
					} else {
						v204 = if any(&v63) { ((a2 != 0u32)) } else { v199 };
						v206 = v204;
						break 'b100;
					}
				}
				'b107: {
					if v206 {
						v210 = 1u32;
						break 'b107;
					} else {
						v210 = 0u32;
						break 'b107;
					}
				}
				v211 = if any(&v63) { v210 } else { v64 };
				(v67, v68) = (v4, v211);
				break 'b31;
			} else {
				v9 = v64;
				break 'b62;
			}
		}
		v69 = any(&v67);
		if v69 {
			v213 = if any(&v67) { 0u32 } else { v68 };
			v9 = v213;
			break 'b62;
		} else {
			v9 = v68;
			break 'b62;
		}
	}
	return v9;
}

/// `wave_head_size_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i14b22be378ef069f(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i96b3ddb7ccee481c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rr_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i14eb426e5b661a00(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v21: u32;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: u32;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = a0.wrapping_add(8u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = a0.wrapping_add(40u64);
		v14 = (((v11 as u64)) as *const u64).read_unaligned();
		v15 = ic570e5a543cefc2e(cx, fp.wrapping_add(2560), v0, v12, v13, v14, a1);
		if ((v15 != 4294967295u32)) {
			(v18, v19, v20) = (v15, v4, v10);
			'l3: loop {
				'b7: {
					v21 = i19442801eb76b750(cx, fp.wrapping_add(2560), v0, a0, v18);
					if (((((v21 & ((!2147483648u32)))).wrapping_shr(16u32 as u32)) == a2)) {
						v34 = orr_r(v19, v0);
						(v37, v38) = (v34, v18);
						break 'b7;
					} else {
						(v37, v38) = (v19, v20);
						break 'b7;
					}
				}
				v39 = bic_r(v0, v37);
				v40 = any(&v39);
				if v40 {
					v42 = ia0950a6df811ed92(cx, fp.wrapping_add(1536), v39, a0, a1, v18);
					if v40 {
						if ((v42 != 4294967295u32)) {
							(v18, v19, v20) = (v42, v37, v38);
							continue 'l3;
						} else {
							(v27, v28) = (v37, v38);
							break 'b4;
						}
					} else {
						(v27, v28) = (v37, v38);
						break 'b4;
					}
				} else {
					(v27, v28) = (v37, v38);
					break 'b4;
				}
			}
		} else {
			(v27, v28) = (v4, v10);
			break 'b4;
		}
	}
	v29 = bic_r(v0, v27);
	return (if any(&v29) { 4294967295u32 } else { v28 });
}

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i14f5864a397ee499(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64, a6: R<2>, a7: R<2>, a8: bool) -> R<2> {
	let mut v24: R<2>;
	let mut v35: R<2>;
	let mut v37: u32;
	let mut v43: i64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v77: u32;
	let mut v78: i64;
	let mut v80: u32;
	let mut v81: i64;
	let mut v83: u32;
	let mut v84: i64;
	let mut v85: R<4>;
	let mut v1552: u64;
	let mut v86: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v90: R<2>;
	let mut v100: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: i64;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v168: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v192: R<4>;
	let mut v193: R<2>;
	let mut v197: R<2>;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v233: R<2>;
	let mut v237: R<2>;
	let mut v241: R<2>;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v253: R<2>;
	let mut v257: R<2>;
	let mut v270: R<2>;
	let mut v271: u32;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v228: R<4>;
	let mut v230: R<2>;
	let mut v275: bool;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v413: R<2>;
	let mut v414: u32;
	let mut v415: R<4>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v422: bool;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v1551: u64;
	let mut v302: R<2>;
	let mut v304: u32;
	let mut v305: u32;
	let mut v306: R<2>;
	let mut v308: R<4>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v399: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v323: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v436: bool;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v358: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v396: u32;
	let mut v440: R<2>;
	let mut v443: R<2>;
	let mut v1313: R<2>;
	let mut v1314: bool;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v368: R<2>;
	let mut v371: u32;
	let mut v372: R<2>;
	let mut v377: u32;
	let mut v378: R<2>;
	let mut v380: R<4>;
	let mut v381: R<4>;
	let mut v385: u32;
	let mut v386: R<2>;
	let mut v388: R<4>;
	let mut v389: R<4>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v1318: R<2>;
	let mut v1324: R<2>;
	let mut v1330: R<2>;
	let mut v1336: R<2>;
	let mut v1342: R<2>;
	let mut v1348: R<2>;
	let mut v1354: R<2>;
	let mut v1360: R<2>;
	let mut v1364: R<2>;
	let mut v1366: R<2>;
	let mut v1367: R<2>;
	let mut v1370: R<2>;
	let mut v1371: R<2>;
	let mut v450: bool;
	let mut v453: R<2>;
	let mut v1372: R<2>;
	let mut v1373: bool;
	let mut v475: R<2>;
	let mut v473: R<2>;
	let mut v457: R<4>;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v1376: R<2>;
	let mut v1382: R<2>;
	let mut v1388: R<2>;
	let mut v1394: R<2>;
	let mut v1400: R<2>;
	let mut v1406: R<2>;
	let mut v1412: R<2>;
	let mut v1418: R<2>;
	let mut v1419: u32;
	let mut v1420: R<2>;
	let mut v1421: R<2>;
	let mut v1422: R<2>;
	let mut v476: R<2>;
	let mut v478: R<2>;
	let mut v479: u32;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v703: R<2>;
	let mut v1423: bool;
	let mut v482: bool;
	let mut v704: R<4>;
	let mut v705: R<4>;
	let mut v707: R<4>;
	let mut v708: R<4>;
	let mut v709: R<4>;
	let mut v710: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: bool;
	let mut v1432: R<2>;
	let mut v1433: R<2>;
	let mut v1434: bool;
	let mut v1425: R<2>;
	let mut v1426: R<2>;
	let mut v1427: R<2>;
	let mut v488: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: bool;
	let mut v484: R<2>;
	let mut v716: R<4>;
	let mut v1553: u64;
	let mut v718: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v1438: R<2>;
	let mut v1440: R<2>;
	let mut v1441: R<2>;
	let mut v1442: R<2>;
	let mut v1443: R<2>;
	let mut v1444: R<2>;
	let mut v1445: bool;
	let mut v1428: R<2>;
	let mut v1429: bool;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: bool;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v560: R<2>;
	let mut v561: u32;
	let mut v562: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: bool;
	let mut v1448: R<4>;
	let mut v1449: R<4>;
	let mut v1557: u64;
	let mut v1450: R<2>;
	let mut v1451: R<2>;
	let mut v1453: R<2>;
	let mut v1455: R<2>;
	let mut v1456: R<2>;
	let mut v1457: R<2>;
	let mut v1458: bool;
	let mut v1461: R<2>;
	let mut v1462: R<2>;
	let mut v1463: R<2>;
	let mut v1542: R<2>;
	let mut v1546: R<2>;
	let mut v1548: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: u32;
	let mut v510: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v517: R<2>;
	let mut v563: bool;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v1467: R<4>;
	let mut v1468: R<2>;
	let mut v1470: R<2>;
	let mut v1471: R<2>;
	let mut v1472: R<2>;
	let mut v1473: R<2>;
	let mut v1474: R<2>;
	let mut v1475: R<2>;
	let mut v1478: R<2>;
	let mut v1481: R<2>;
	let mut v1482: R<2>;
	let mut v1485: R<2>;
	let mut v1486: R<2>;
	let mut v1487: R<2>;
	let mut v1488: R<2>;
	let mut v1464: R<2>;
	let mut v1465: bool;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v518: bool;
	let mut v574: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v565: R<2>;
	let mut v749: R<2>;
	let mut v752: R<2>;
	let mut v745: R<2>;
	let mut v746: bool;
	let mut v1490: R<2>;
	let mut v1491: R<2>;
	let mut v1492: R<2>;
	let mut v1493: R<2>;
	let mut v1494: R<2>;
	let mut v1496: R<2>;
	let mut v1497: R<2>;
	let mut v1498: R<2>;
	let mut v1499: R<2>;
	let mut v1500: R<2>;
	let mut v1501: bool;
	let mut v1537: u32;
	let mut v527: R<2>;
	let mut v582: u64;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v567: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v765: R<2>;
	let mut v767: R<2>;
	let mut v768: u32;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v1310: u32;
	let mut v1505: R<2>;
	let mut v1507: R<2>;
	let mut v1513: R<2>;
	let mut v1519: R<2>;
	let mut v1521: R<4>;
	let mut v1522: R<4>;
	let mut v1527: R<2>;
	let mut v1529: R<4>;
	let mut v1530: R<4>;
	let mut v537: R<2>;
	let mut v543: R<2>;
	let mut v539: R<4>;
	let mut v540: R<4>;
	let mut v541: R<2>;
	let mut v528: R<2>;
	let mut v529: u64;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: bool;
	let mut v593: u32;
	let mut v596: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v603: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v774: bool;
	let mut v544: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v550: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v614: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: bool;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: bool;
	let mut v615: R<4>;
	let mut v616: R<2>;
	let mut v618: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v790: R<4>;
	let mut v1554: u64;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: bool;
	let mut v781: R<2>;
	let mut v782: bool;
	let mut v557: u32;
	let mut v625: R<2>;
	let mut v628: R<2>;
	let mut v629: u32;
	let mut v630: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: bool;
	let mut v631: bool;
	let mut v812: R<4>;
	let mut v813: R<2>;
	let mut v815: R<2>;
	let mut v818: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v839: R<2>;
	let mut v633: bool;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v827: u32;
	let mut v840: R<2>;
	let mut v841: bool;
	let mut v637: R<2>;
	let mut v640: R<2>;
	let mut v850: R<2>;
	let mut v851: u32;
	let mut v852: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: bool;
	let mut v853: bool;
	let mut v645: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: bool;
	let mut v874: bool;
	let mut v855: R<2>;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: bool;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v923: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v663: R<2>;
	let mut v666: R<2>;
	let mut v667: bool;
	let mut v670: R<4>;
	let mut v878: R<2>;
	let mut v881: R<2>;
	let mut v856: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: R<2>;
	let mut v938: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: bool;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v693: R<2>;
	let mut v671: R<4>;
	let mut v676: R<2>;
	let mut v678: R<2>;
	let mut v680: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: bool;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: bool;
	let mut v952: bool;
	let mut v1000: R<2>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v1005: bool;
	let mut v694: R<4>;
	let mut v696: u32;
	let mut v890: u64;
	let mut v891: u32;
	let mut v893: bool;
	let mut v954: R<2>;
	let mut v957: R<2>;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v960: bool;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: bool;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v896: u32;
	let mut v899: R<2>;
	let mut v902: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: bool;
	let mut v968: R<2>;
	let mut v1067: R<2>;
	let mut v1068: R<2>;
	let mut v1070: R<2>;
	let mut v1071: R<2>;
	let mut v1073: R<2>;
	let mut v1074: R<2>;
	let mut v1078: R<2>;
	let mut v1081: R<2>;
	let mut v1017: R<2>;
	let mut v1023: R<2>;
	let mut v1025: R<4>;
	let mut v1030: R<2>;
	let mut v1036: R<2>;
	let mut v1038: R<4>;
	let mut v1040: R<2>;
	let mut v1046: R<2>;
	let mut v1048: R<4>;
	let mut v1049: R<4>;
	let mut v1054: R<2>;
	let mut v1056: R<4>;
	let mut v1061: R<2>;
	let mut v1169: R<2>;
	let mut v1170: u32;
	let mut v1171: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: bool;
	let mut v984: R<2>;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v987: bool;
	let mut v990: R<2>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v977: R<2>;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v982: R<2>;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1085: bool;
	let mut v1172: bool;
	let mut v909: u32;
	let mut v993: R<2>;
	let mut v994: R<2>;
	let mut v997: R<2>;
	let mut v991: R<2>;
	let mut v1087: R<4>;
	let mut v1555: u64;
	let mut v1088: R<2>;
	let mut v1090: R<2>;
	let mut v1091: R<2>;
	let mut v1092: bool;
	let mut v1095: R<2>;
	let mut v1191: R<2>;
	let mut v1192: R<2>;
	let mut v1193: bool;
	let mut v1174: R<2>;
	let mut v998: R<2>;
	let mut v1102: R<4>;
	let mut v1103: R<2>;
	let mut v1105: R<2>;
	let mut v1106: R<2>;
	let mut v1107: bool;
	let mut v1097: R<2>;
	let mut v1098: R<2>;
	let mut v1099: R<2>;
	let mut v1100: bool;
	let mut v1196: R<4>;
	let mut v1556: u64;
	let mut v1197: R<2>;
	let mut v1198: R<2>;
	let mut v1200: R<2>;
	let mut v1202: R<2>;
	let mut v1204: R<4>;
	let mut v1207: R<2>;
	let mut v1208: R<2>;
	let mut v1209: bool;
	let mut v1177: R<2>;
	let mut v1184: R<2>;
	let mut v1186: R<2>;
	let mut v1187: R<2>;
	let mut v1188: R<2>;
	let mut v1112: R<2>;
	let mut v1115: R<2>;
	let mut v1117: R<2>;
	let mut v1118: R<2>;
	let mut v1119: R<2>;
	let mut v1120: R<2>;
	let mut v1121: bool;
	let mut v1148: R<2>;
	let mut v1151: R<2>;
	let mut v1212: R<4>;
	let mut v1213: R<2>;
	let mut v1214: R<2>;
	let mut v1217: R<2>;
	let mut v1218: R<2>;
	let mut v1219: R<2>;
	let mut v1220: R<2>;
	let mut v1223: R<2>;
	let mut v1225: R<4>;
	let mut v1226: R<2>;
	let mut v1227: R<2>;
	let mut v1228: bool;
	let mut v1231: R<2>;
	let mut v1232: R<2>;
	let mut v1125: R<2>;
	let mut v1127: R<2>;
	let mut v1128: R<2>;
	let mut v1130: R<2>;
	let mut v1131: R<2>;
	let mut v1133: R<2>;
	let mut v1134: R<2>;
	let mut v1139: R<2>;
	let mut v1142: R<2>;
	let mut v1152: bool;
	let mut v1271: R<2>;
	let mut v1272: R<2>;
	let mut v1273: R<2>;
	let mut v1274: R<2>;
	let mut v1275: R<2>;
	let mut v1276: R<2>;
	let mut v1277: bool;
	let mut v1233: R<2>;
	let mut v1235: R<2>;
	let mut v1238: R<2>;
	let mut v1239: R<2>;
	let mut v1242: R<2>;
	let mut v1246: R<2>;
	let mut v1252: R<2>;
	let mut v1254: R<4>;
	let mut v1255: R<4>;
	let mut v1260: R<2>;
	let mut v1262: R<4>;
	let mut v1263: R<4>;
	let mut v1268: R<2>;
	let mut v1269: bool;
	let mut v1143: R<2>;
	let mut v1144: R<2>;
	let mut v1145: R<2>;
	let mut v1158: R<2>;
	let mut v1159: R<2>;
	let mut v1160: R<2>;
	let mut v1161: R<2>;
	let mut v1162: R<2>;
	let mut v1163: R<2>;
	let mut v1164: R<2>;
	let mut v1281: R<2>;
	let mut v1284: R<2>;
	let mut v1285: R<2>;
	let mut v1286: R<2>;
	let mut v1287: bool;
	let mut v1307: u32;
	let mut v1290: R<2>;
	let mut v1293: R<2>;
	let mut v1294: bool;
	let mut v1297: R<2>;
	let mut v1298: R<2>;
	let mut v1301: R<2>;
	let mut v1304: R<2>;
	'b4: {
		v24 = k;
		v35 = R([vdupq_n_u32(0); 2]);
		v37 = 0u32;
		v43 = 0i64;
		v60 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v65 = ic05bd93c3584d67c(cx, fp.wrapping_add(20480), v24, a0, a2);
		v67 = ceq_r(v65, splat(4294967295u32 as u32));
		v68 = and_r(v24, v67);
		v69 = bic_r(v24, v68);
		v70 = any(&v69);
		if v70 {
			v72 = i42e89271ff32c68a(cx, fp.wrapping_add(20480), v69, a0, v60, a2, 0u32);
			v73 = i42e89271ff32c68a(cx, fp.wrapping_add(20480), v69, a0, v60, a2, 1u32);
			v74 = i42e89271ff32c68a(cx, fp.wrapping_add(20480), v69, a0, v60, a2, 2u32);
			v75 = i0fe68ddd229b6537(cx, fp.wrapping_add(20480), v69, a0, a1, v72, v73);
			v77 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 as i64);
			v80 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 as i64);
			v83 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 as i64);
			v85 = fla((fp as u64).wrapping_add(12544), 4);
			v1552 = (fp as u64).wrapping_add(12544);
			v86 = i39e26a8f80c78f2b(cx, fp.wrapping_add(20480), v69, a0, v72, v73, true, (0i64 as i64), (0i64 as i64));
			{ let v = v86; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v69, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			(v92, v93, v94, v95, v96, v97, v98, v99) = (v69, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v100 = any(&v92);
					if v100 {
						v132 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v134 = cne_r(v132, splat(4294967295u32 as u32));
						v135 = and_r(v92, v134);
						v136 = any(&v135);
						if v136 {
							v139 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v140 = i0aabe32a6f3f66e6(cx, fp.wrapping_add(28160), v135, a0, splat(v62 as u32), v139, splat(2u32 as u32));
							v141 = bsl_w(v135, v140, v93);
							v142 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v143 = i0aabe32a6f3f66e6(cx, fp.wrapping_add(28160), v135, a0, splat(v62 as u32), v142, splat(3u32 as u32));
							v144 = bsl_w(v135, v143, v94);
							v145 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v95);
							v146 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v147 = i0aabe32a6f3f66e6(cx, fp.wrapping_add(20480), v135, a0, splat(v62 as u32), v146, splat(4u32 as u32));
							v148 = idff7c0156381402a(cx, fp.wrapping_add(20480), v135, a1, v147);
							v150 = ceq_r(v148, R([vdupq_n_u32(0); 2]));
							v151 = and_r(v135, v150);
							v153 = bsl_r(v151, add_r(v96, splat(1u32 as u32)), v96);
							v154 = cgt_r(a3, splat(0u32 as u32));
							v157 = and_r(v154, ceq_r(v153, a3));
							v158 = and_r(v151, v157);
							v159 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v160 = bsl_r(v158, v159, v97);
							v161 = bsl_r(v158, v98, v99);
							v163 = bsl_r(v135, add_r(v98, splat(1u32 as u32)), v98);
							v164 = bic_r(v135, v68);
							v165 = any(&v164);
							if v165 {
								v168 = icce6c7f6a3a13cae(cx, fp.wrapping_add(20480), v164, a0, v72, v73, v145, v141, v144);
								{ let v = v168; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v164, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								(v92, v93, v94, v95, v96, v97, v98, v99) = (v164, v141, v144, v145, v153, v160, v163, v161);
								continue 'l3;
							} else {
								(v102, v103, v104, v105) = (v153, v161, v163, v160);
								break 'b9;
							}
						} else {
							(v102, v103, v104, v105) = (v96, v99, v98, v97);
							break 'b9;
						}
					} else {
						(v102, v103, v104, v105) = (v96, v99, v98, v97);
						break 'b9;
					}
				}
				'b14: {
					v106 = ceq_r(v75, R([vdupq_n_u32(0); 2]));
					v109 = and_r(v106, ceq_r(a3, add_r(v102, splat(1u32 as u32))));
					v110 = ((-1i64 as i32) as i64);
					v111 = ia0ef8213c1ef6ea9(cx, fp.wrapping_add(20480), v69, a0, v72, v73, v110, v110);
					v112 = add_r(a4, splat(0u32 as u32));
					v114 = add64(splat64(a1 as u64), cat_w(v112, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v112, 1, v69, (lo::<2, 4>(v72)));
					v117 = add_r(a4, splat(4u32 as u32));
					v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v117, 1, v69, (lo::<2, 4>(v73)));
					v122 = add_r(a4, splat(8u32 as u32));
					v124 = add64(splat64(a1 as u64), cat_w(v122, R([vdupq_n_u32(0); 2])));
					v125 = lo::<2, 4>(v74);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v122, 1, v69, v125);
					v127 = add_r(a4, splat(12u32 as u32));
					v129 = add64(splat64(a1 as u64), cat_w(v127, R([vdupq_n_u32(0); 2])));
					if ((v64 == 4294967295u32)) {
						v174 = splat(4294967295u32 as u32);
						break 'b14;
					} else {
						if v70 {
							v221 = i4e4ee44a09102e1e(cx, fp.wrapping_add(28672), v69, splat64(a0 as u64), v64, 0u32, v72);
							v223 = ceq_r(v221, splat(4294967295u32 as u32));
							v224 = bic_r(v69, v223);
							v225 = any(&v224);
							if v225 {
								v228 = i42e89271ff32c68a(cx, fp.wrapping_add(28672), v224, a0, v64, v221, 1u32);
								v230 = bsl_r(v224, (lo::<2, 4>(v228)), splat(4294967295u32 as u32));
								v174 = v230;
								break 'b14;
							} else {
								v174 = splat(4294967295u32 as u32);
								break 'b14;
							}
						} else {
							v174 = splat(v37 as u32);
							break 'b14;
						}
					}
				}
				'b22: {
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v127, 1, v69, v174);
					v176 = add_r(a4, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v176, 1, v69, v103);
					v180 = add_r(a4, splat(20u32 as u32));
					v182 = add64(splat64(a1 as u64), cat_w(v180, R([vdupq_n_u32(0); 2])));
					v183 = v75;
					v184 = bic_r(v69, v183);
					v185 = v109;
					v186 = bic_r(v184, v185);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v180, 1, v69, bsl_r(v184, bsl_r(v186, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
					v190 = add_r(a4, splat(24u32 as u32));
					v192 = add64(splat64(a1 as u64), cat_w(v190, R([vdupq_n_u32(0); 2])));
					v193 = bic_r(v69, v185);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v190, 1, v69, add_r(v104, bsl_r(v193, splat(0u32 as u32), splat(1u32 as u32))));
					v197 = add_r(a4, splat(28u32 as u32));
					v199 = add64(splat64(a1 as u64), cat_w(v197, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v197); stj_u32(v69, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v201 = add_r(a4, splat(32u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v201, 1, v69, v111);
					v205 = add_r(a4, splat(36u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v205, 1, v69, a2);
					v209 = add_r(a4, splat(40u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v209, 1, v69, a3);
					v213 = add_r(a4, splat(44u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v213, 1, v69, splat(0u32 as u32));
					{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v69, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v218 = and_r(v69, v185);
					v219 = any(&v218);
					if v219 {
						v233 = add_r(a4, splat(48u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v233, 1, v218, splat(7u32 as u32));
						v237 = add_r(a4, splat(52u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v237, 1, v218, v125);
						v241 = add_r(a4, splat(56u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v241, 1, v218, v111);
						v245 = add_r(a4, splat(60u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v245, 1, v218, splat(511u32 as u32));
						v249 = add_r(a4, splat(64u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v249, 1, v218, splat(4294967295u32 as u32));
						v253 = add_r(a4, splat(68u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v253, 1, v218, splat(4294967295u32 as u32));
						v257 = add_r(a4, splat(72u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v257, 1, v218, splat(0u32 as u32));
						(v270, v271, v272, v273, v274) = (v218, 0u32, splat(0u32 as u32), v68, splat(0u32 as u32));
						'l21: loop {
							'b29: {
								v275 = any(&v270);
								if v275 {
									v284 = clt_r(splat(v271 as u32), v111);
									v285 = and_r(v270, v284);
									v286 = any(&v285);
									if v286 {
										'b39: {
											v290 = i57823360d8615c82(cx, fp.wrapping_add(20480), v285, a0, v72, v73, v110, v110, ((v271 as i64)));
											v292 = ceq_r(v290, splat(4294967295u32 as u32));
											v293 = and_r(v285, v292);
											v294 = bsl_r(v293, splat(8u32 as u32), v272);
											v295 = orr_r(v273, v293);
											v296 = bic_r(v285, v295);
											v297 = any(&v296);
											if v297 {
												'b45: {
													v300 = cat_w(v290, R([vdupq_n_u32(0); 2]));
													v301 = fla((fp as u64).wrapping_add(14080), 4);
													v1551 = (fp as u64).wrapping_add(14080);
													v302 = id54bcabb7458bdd2(cx, fp.wrapping_add(20480), v296, splat64(a0 as u64), v72, v300, v1551);
													v304 = 20u32.wrapping_add(4u32.wrapping_mul(v271));
													v305 = 4u32.wrapping_mul(v304);
													v306 = add_r(a4, splat(v305 as u32));
													v308 = add64(splat64(a1 as u64), cat_w(v306, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v306); stj_u32(v296, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v311 = ceq_r(v302, splat(1u32 as u32));
													v312 = and_r(v296, v311);
													v313 = bic_r(v296, v311);
													v314 = any(&v312);
													if v314 {
														v323 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
														v324 = ibf9ea962ff9eab33(cx, fp.wrapping_add(20480), v312, a1, a4, splat(v304 as u32), v323);
														v326 = cne_r(v324, splat(4294967295u32 as u32));
														v327 = and_r(v312, v326);
														v328 = bic_r(v312, v326);
														v329 = bsl_r(v327, splat(3u32 as u32), v302);
														v332 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v324, splat(1u32 as u32))));
														v335 = ld_u32(base_on(&v327, 0u64.wrapping_add((a1 as u64))), ix_on(v327, v332), 1);
														v336 = bsl_r(v327, v335, splat(0u32 as u32));
														v337 = any(&v328);
														if v337 {
															v358 = bsl_r(v328, splat(((65024u32 | v271.wrapping_shl(16u32 as u32))) as u32), v336);
															(v340, v341) = (v329, v358);
															break 'b45;
														} else {
															(v340, v341) = (v329, v336);
															break 'b45;
														}
													} else {
														(v340, v341) = (v302, splat(0u32 as u32));
														break 'b45;
													}
												}
												v343 = ceq_r(v340, splat(6u32 as u32));
												v344 = and_r(v313, v343);
												v345 = bic_r(v313, v343);
												v346 = bsl_r(v344, splat(6u32 as u32), v294);
												v347 = orr_r(v295, v344);
												v349 = ceq_r(v340, splat(0u32 as u32));
												v350 = and_r(v345, v349);
												v351 = bsl_r(v350, splat(8u32 as u32), v346);
												v352 = orr_r(v347, v350);
												v353 = bic_r(v296, v352);
												v354 = any(&v353);
												if v354 {
													v361 = ceq_r(v340, splat(4u32 as u32));
													v364 = orr_r(v361, ceq_r(v340, splat(5u32 as u32)));
													v365 = and_r(v353, v364);
													v368 = bsl_r(v365, orr_r(v274, splat(1u32.wrapping_shl(v271 as u32) as u32)), v274);
													{ let i = words2(v306); stj_u32(v353, v340, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v371 = 4u32.wrapping_mul(v304.wrapping_add(1u32));
													v372 = add_r(a4, splat(v371 as u32));
													{ let i = words2(v372); stj_u32(v353, v341, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v377 = 4u32.wrapping_mul(v304.wrapping_add(2u32));
													v378 = add_r(a4, splat(v377 as u32));
													v380 = add64(splat64(a1 as u64), cat_w(v378, R([vdupq_n_u32(0); 2])));
													v381 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													{ let i = words2(v378); stj_u32(v353, (lo::<2, 4>(v381)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v385 = 4u32.wrapping_mul(v304.wrapping_add(3u32));
													v386 = add_r(a4, splat(v385 as u32));
													v388 = add64(splat64(a1 as u64), cat_w(v386, R([vdupq_n_u32(0); 2])));
													v389 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													{ let i = words2(v386); stj_u32(v353, (lo::<2, 4>(shr64(v389, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v317, v318, v319) = (v352, v351, v368);
													break 'b39;
												} else {
													(v317, v318, v319) = (v352, v351, v274);
													break 'b39;
												}
											} else {
												(v317, v318, v319) = (v295, v294, v274);
												break 'b39;
											}
										}
										v320 = bic_r(v285, v317);
										v321 = any(&v320);
										if v321 {
											v396 = v271.wrapping_add(1u32);
											(v270, v271, v272, v273, v274) = (v320, v396, v318, v317, v319);
											continue 'l21;
										} else {
											(v277, v278, v279) = (v317, v319, v318);
											break 'b29;
										}
									} else {
										(v277, v278, v279) = (v273, v274, v272);
										break 'b29;
									}
								} else {
									(v277, v278, v279) = (v273, v274, v272);
									break 'b29;
								}
							}
							v280 = bic_r(v218, v277);
							v281 = any(&v280);
							if v281 {
								v399 = add_r(a4, splat(76u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v399, 1, v280, v278);
								v406 = bsl_r(v280, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v111))), splat(12u32 as u32));
								{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v280, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v408 = bsl_r(v280, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v263, v264, v265, v266) = (v277, v406, v279, v408);
								break 'b22;
							} else {
								(v263, v264, v265, v266) = (v277, splat(12u32 as u32), v279, splat(if true { u32::MAX } else { 0 }));
								break 'b22;
							}
						}
					} else {
						(v263, v264, v265, v266) = (v68, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b22;
					}
				}
				v267 = bic_r(v69, v263);
				v268 = any(&v267);
				if v268 {
					(v413, v414, v415, v416, v417, v418, v419, v420, v421) = (v267, 0u32, splat64(0u64 as u64), v264, v263, v265, splat(v37 as u32), splat(v37 as u32), v266);
					'l30: loop {
						'b42: {
							v422 = any(&v413);
							if v422 {
								v431 = clt_r(splat(v414 as u32), v104);
								v432 = and_r(v413, v431);
								v433 = any(&v432);
								if v433 {
									'b54: {
										v436 = (v414 == 0u32);
										if v436 {
											v440 = bsl_r(v432, cne_r(v105, splat(4294967295u32 as u32)), splat(if v436 { u32::MAX } else { 0 }));
											v443 = v440;
											break 'b54;
										} else {
											v443 = splat(if v436 { u32::MAX } else { 0 });
											break 'b54;
										}
									}
									'b62: {
										v444 = v443;
										v445 = and_r(v432, v444);
										v446 = bic_r(v432, v444);
										v447 = bsl_r(v445, v103, splat(4294967295u32 as u32));
										v448 = any(&v446);
										if v448 {
											'b65: {
												v450 = (v414 > 0u32);
												if v450 {
													v475 = splat(if v450 { u32::MAX } else { 0 });
													break 'b65;
												} else {
													v473 = bsl_r(v446, cne_r(v105, splat(4294967295u32 as u32)), splat(if v450 { u32::MAX } else { 0 }));
													v475 = v473;
													break 'b65;
												}
											}
											v476 = orr_r(v475, v109);
											(v478, v479, v480, v481) = (v446, 0u32, v447, splat(4294967295u32 as u32));
											'l69: loop {
												'b82: {
													v482 = any(&v478);
													if v482 {
														v488 = clt_r(splat(v479 as u32), v104);
														v492 = and_r(and_r(v488, ceq_r(v480, splat(4294967295u32 as u32))), v476);
														v493 = and_r(v478, v492);
														v494 = any(&v493);
														if v494 {
															'b98: {
																v497 = cne_r(a7, splat(4294967295u32 as u32));
																v498 = v497;
																v499 = and_r(v493, v498);
																v500 = bic_r(v493, v498);
																v501 = any(&v499);
																if v501 {
																	v506 = and_r(v497, splat(if ((v479 < 64u32)) { u32::MAX } else { 0 }));
																	v507 = and_r(v499, v506);
																	v508 = bic_r(v499, v506);
																	v509 = 4u32.wrapping_mul(v479);
																	v510 = add_r(a7, splat(v509 as u32));
																	v513 = ld_u32(base_on(&v507, 0u64.wrapping_add((a5 as u64))), ix_on(v507, v510), 1);
																	v514 = any(&v508);
																	if v514 {
																		v520 = i6f10f9a45b6c9ea4(cx, fp.wrapping_add(29184), v508, a0, v72, v73, splat(v479 as u32));
																		v521 = bsl_r(v508, v520, v513);
																		v517 = v521;
																		break 'b98;
																	} else {
																		v517 = v513;
																		break 'b98;
																	}
																} else {
																	v517 = splat(v37 as u32);
																	break 'b98;
																}
															}
															'b119: {
																v518 = any(&v500);
																if v518 {
																	'b125: {
																		if ((v479 == 0u32)) {
																			v537 = i39e26a8f80c78f2b(cx, fp.wrapping_add(20480), v500, a0, v72, v73, true, (0i64 as i64), (0i64 as i64));
																			v543 = v537;
																			break 'b125;
																		} else {
																			v539 = i0aabe32a6f3f66e6(cx, fp.wrapping_add(28160), v500, a0, splat(v62 as u32), v481, splat(2u32 as u32));
																			v540 = i0aabe32a6f3f66e6(cx, fp.wrapping_add(28160), v500, a0, splat(v62 as u32), v481, splat(3u32 as u32));
																			v541 = ifa8adde8c26edb5b(cx, fp.wrapping_add(20480), v500, a0, v72, v73, false, v539, v540);
																			v543 = v541;
																			break 'b125;
																		}
																	}
																	v544 = bsl_r(v500, v543, v517);
																	v527 = v544;
																	break 'b119;
																} else {
																	v527 = v517;
																	break 'b119;
																}
															}
															'b132: {
																v528 = bsl_r(v493, v527, v481);
																v529 = (v479 as u64);
																v532 = eq64(and_r(shr64(v415, (v529 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v533 = v532;
																v534 = and_r(v493, v533);
																v535 = any(&v534);
																if v535 {
																	v546 = icb943c490b87b5d1(cx, fp.wrapping_add(20480), v534, a0, a1, a4, v416, v72, v73, a5, a7, v479, v528, v75, v109, v74);
																	v547 = bsl_r(v534, v546, v532);
																	v550 = v547;
																	break 'b132;
																} else {
																	v550 = v532;
																	break 'b132;
																}
															}
															v551 = v550;
															v552 = and_r(v493, v551);
															v553 = bsl_r(v552, splat(v479 as u32), v480);
															v554 = bic_r(v493, v417);
															v555 = any(&v554);
															if v555 {
																v557 = v479.wrapping_add(1u32);
																(v478, v479, v480, v481) = (v554, v557, v553, v528);
																continue 'l69;
															} else {
																v484 = v553;
																break 'b82;
															}
														} else {
															v484 = v480;
															break 'b82;
														}
													} else {
														v484 = v480;
														break 'b82;
													}
												}
												v485 = bic_r(v446, v417);
												v486 = cne_r(v484, splat(4294967295u32 as u32));
												(v560, v561, v562) = (v485, 0u32, v484);
												'l90: loop {
													'b111: {
														v563 = any(&v560);
														if v563 {
															v574 = clt_r(splat(v561 as u32), v104);
															v577 = and_r(v574, ceq_r(v562, splat(4294967295u32 as u32)));
															v578 = and_r(v560, v577);
															v579 = any(&v578);
															if v579 {
																v582 = (v561 as u64);
																v586 = eq64(and_r(shr64(v415, (v582 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v587 = and_r(v578, v586);
																v588 = bsl_r(v587, splat(v561 as u32), v562);
																v589 = bic_r(v578, v417);
																v590 = any(&v589);
																if v590 {
																	v593 = v561.wrapping_add(1u32);
																	(v560, v561, v562) = (v589, v593, v588);
																	continue 'l90;
																} else {
																	v565 = v588;
																	break 'b111;
																}
															} else {
																v565 = v562;
																break 'b111;
															}
														} else {
															v565 = v562;
															break 'b111;
														}
													}
													v567 = and_r(cne_r(v565, splat(4294967295u32 as u32)), splat(if a8 { u32::MAX } else { 0 }));
													v570 = and_r(v567, ceq_r(v486, R([vdupq_n_u32(0); 2])));
													v571 = and_r(v485, v570);
													v572 = any(&v571);
													if v572 {
														'b133: {
															v596 = cne_r(a7, splat(4294967295u32 as u32));
															v599 = and_r(v596, clt_r(v565, splat(64u32 as u32)));
															v600 = and_r(v571, v599);
															v601 = bic_r(v571, v599);
															v603 = add_r(a7, mul_r(splat(4u32 as u32), v565));
															v606 = ld_u32(base_on(&v600, 0u64.wrapping_add((a5 as u64))), ix_on(v600, v603), 1);
															v607 = any(&v601);
															if v607 {
																v610 = i6f10f9a45b6c9ea4(cx, fp.wrapping_add(29184), v601, a0, v72, v73, v565);
																v611 = bsl_r(v601, v610, v606);
																v614 = v611;
																break 'b133;
															} else {
																v614 = v606;
																break 'b133;
															}
														}
														v615 = i8bf015b9c08b57c6(cx, fp.wrapping_add(20480), v571, a0, a5, a7, v565, v614);
														v616 = ne64(v615, splat64(v78 as u64));
														v618 = and_r(v616, ne64(v615, splat64(v81 as u64)));
														v621 = and_r(v618, ne64(v615, splat64(v84 as u64)));
														v622 = and_r(v571, v621);
														v623 = any(&v622);
														if v623 {
															v625 = bsl_r(v622, splat(4294967295u32 as u32), v565);
															(v628, v629, v630) = (v622, 0u32, v625);
															'l145: loop {
																v631 = any(&v628);
																if v631 {
																	'b161: {
																		v633 = (v629 < 64u32);
																		if v633 {
																			v637 = bsl_r(v628, ceq_r(v630, splat(4294967295u32 as u32)), splat(if v633 { u32::MAX } else { 0 }));
																			v640 = v637;
																			break 'b161;
																		} else {
																			v640 = splat(if v633 { u32::MAX } else { 0 });
																			break 'b161;
																		}
																	}
																	v641 = v640;
																	v642 = and_r(v628, v641);
																	v643 = any(&v642);
																	if v643 {
																		'b180: {
																			v645 = add_r(a6, splat(v629 as u32));
																			v648 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v642, v645), 1);
																			v649 = v648;
																			v650 = clt_r(v649, v104);
																			v651 = v650;
																			v652 = and_r(v642, v651);
																			v653 = bic_r(v642, v651);
																			v654 = any(&v652);
																			if v654 {
																				'b185: {
																					v659 = and_r(v596, clt_r(v649, splat(64u32 as u32)));
																					v660 = and_r(v652, v659);
																					v661 = bic_r(v652, v659);
																					v663 = add_r(a7, mul_r(splat(4u32 as u32), v649));
																					v666 = ld_u32(base_on(&v660, 0u64.wrapping_add((a5 as u64))), ix_on(v660, v663), 1);
																					v667 = any(&v661);
																					if v667 {
																						v689 = i6f10f9a45b6c9ea4(cx, fp.wrapping_add(29184), v661, a0, v72, v73, v649);
																						v690 = bsl_r(v661, v689, v666);
																						v693 = v690;
																						break 'b185;
																					} else {
																						v693 = v666;
																						break 'b185;
																					}
																				}
																				v694 = i8bf015b9c08b57c6(cx, fp.wrapping_add(20480), v652, a0, a5, a7, v649, v693);
																				v670 = v694;
																				break 'b180;
																			} else {
																				v670 = splat64(v43 as u64);
																				break 'b180;
																			}
																		}
																		v671 = bsl_w(v653, splat64(v78 as u64), v670);
																		v676 = and_r(v650, eq64(and_r(shrv64(v415, and_r(lo::<2, 4>(cat_w(v648, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v678 = and_r(v676, ne64(v671, splat64(v78 as u64)));
																		v680 = and_r(v678, ne64(v671, splat64(v81 as u64)));
																		v683 = and_r(v680, ne64(v671, splat64(v84 as u64)));
																		v684 = and_r(v642, v683);
																		v685 = bsl_r(v684, v649, v630);
																		v686 = bic_r(v642, v417);
																		v687 = any(&v686);
																		if v687 {
																			v696 = v629.wrapping_add(1u32);
																			(v628, v629, v630) = (v686, v696, v685);
																			continue 'l145;
																		} else {
																			v453 = v685;
																			break 'b62;
																		}
																	} else {
																		v453 = v630;
																		break 'b62;
																	}
																} else {
																	v453 = v630;
																	break 'b62;
																}
															}
														} else {
															v453 = v565;
															break 'b62;
														}
													} else {
														v453 = v565;
														break 'b62;
													}
												}
											}
										} else {
											v453 = v447;
											break 'b62;
										}
									}
									'b70: {
										v457 = bsl_w(v432, orr_r(v415, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v453, R([vdupq_n_u32(0); 2]))), splat(63)))), v415);
										v458 = cne_r(a7, splat(4294967295u32 as u32));
										v461 = and_r(v458, clt_r(v453, splat(64u32 as u32)));
										v462 = and_r(v432, v461);
										v463 = bic_r(v432, v461);
										v465 = add_r(a7, mul_r(splat(4u32 as u32), v453));
										v468 = ld_u32(base_on(&v462, 0u64.wrapping_add((a5 as u64))), ix_on(v462, v465), 1);
										v469 = any(&v463);
										if v469 {
											v699 = i6f10f9a45b6c9ea4(cx, fp.wrapping_add(29184), v463, a0, v72, v73, v453);
											v700 = bsl_r(v463, v699, v468);
											v703 = v700;
											break 'b70;
										} else {
											v703 = v468;
											break 'b70;
										}
									}
									'b83: {
										v704 = fla((fp as u64).wrapping_add(14080), 4);
										v705 = i0aabe32a6f3f66e6(cx, fp.wrapping_add(28160), v432, a0, splat(v62 as u32), v703, splat(2u32 as u32));
										{ let v: R<4> = v705; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v432, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v432, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
										v707 = i0aabe32a6f3f66e6(cx, fp.wrapping_add(28160), v432, a0, splat(v62 as u32), v703, splat(3u32 as u32));
										v708 = i8bf015b9c08b57c6(cx, fp.wrapping_add(20480), v432, a0, a5, a7, v453, v703);
										v709 = i93ca8cd26b929d99(cx, fp.wrapping_add(20480), v432, a0, a5, a7, v453, v703);
										v710 = i751a0a8561a4e976(cx, fp.wrapping_add(20480), v432, splat64(a0 as u64), v72, v73, a5, a7, v453, v703);
										v712 = eq64(v708, splat64(v84 as u64));
										v713 = and_r(v432, v712);
										v714 = any(&v713);
										if v714 {
											v716 = fla((fp as u64).wrapping_add(15360), 4);
											v1553 = (fp as u64).wrapping_add(15360);
											{ let v = v416; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v713, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v718 = i3f82c883b1b4804a(cx, fp.wrapping_add(20480), v713, splat64(a0 as u64), splat64(a1 as u64), a4, v416, v72, v73, splat64(a5 as u64), a7, v453, v703, v1552, v1553);
											v720 = cne_r(v718, splat(0u32 as u32));
											v721 = and_r(v713, v720);
											v722 = bsl_r(v721, v718, v418);
											v723 = orr_r(v417, v721);
											v724 = bic_r(v713, v723);
											v725 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											v726 = bsl_r(v724, v725, v416);
											(v729, v730, v731, v732) = (v724, v723, v726, v722);
											break 'b83;
										} else {
											(v729, v730, v731, v732) = (v35, v417, v416, v418);
											break 'b83;
										}
									}
									'b103: {
										v733 = bic_r(v432, v729);
										v734 = bic_r(v733, v730);
										v735 = any(&v734);
										if v735 {
											'b112: {
												if v436 {
													v749 = bsl_r(v734, cne_r(v105, splat(4294967295u32 as u32)), splat(if v436 { u32::MAX } else { 0 }));
													v752 = v749;
													break 'b112;
												} else {
													v752 = splat(if v436 { u32::MAX } else { 0 });
													break 'b112;
												}
											}
											v753 = ceq_r(v105, splat(4294967295u32 as u32));
											v754 = eq64(v708, splat64(v78 as u64));
											v756 = orr_r(v753, v754);
											v757 = bic_r(v734, v756);
											v758 = v752;
											v759 = bic_r(v757, v758);
											v761 = clt_r(v453, v103);
											v762 = bic_r(v759, v761);
											v765 = bsl_r(v757, bsl_r(v759, bsl_r(v762, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v767, v768, v769, v770, v771, v772, v773) = (v734, 0u32, v732, v730, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v420);
											'l124: loop {
												'b136: {
													v774 = any(&v767);
													if v774 {
														v785 = clt_r(splat(v768 as u32), v710);
														v786 = and_r(v767, v785);
														v787 = any(&v786);
														if v787 {
															'b148: {
																v790 = fla((fp as u64).wrapping_add(16640), 4);
																v1554 = (fp as u64).wrapping_add(16640);
																v791 = i5d85693c4aa9d98f(cx, fp.wrapping_add(20480), v786, splat64(a0 as u64), splat64(a1 as u64), v72, v73, splat64(a5 as u64), a7, v453, v703, splat(v768 as u32), v1554);
																v792 = ceq_r(v791, splat(0u32 as u32));
																v795 = orr_r(v792, ceq_r(v791, splat(254u32 as u32)));
																v796 = and_r(v786, v795);
																v797 = bsl_r(v796, splat(8u32 as u32), v769);
																v798 = orr_r(v770, v796);
																v799 = bic_r(v786, v798);
																v800 = any(&v799);
																if v800 {
																	'b153: {
																		v803 = ceq_r(v791, splat(1u32 as u32));
																		v804 = v803;
																		v805 = and_r(v799, v804);
																		v806 = any(&v805);
																		if v806 {
																			v812 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																			v813 = ibf9ea962ff9eab33(cx, fp.wrapping_add(20480), v805, a1, a4, v731, v812);
																			v815 = bsl_r(v805, ceq_r(v813, splat(4294967295u32 as u32)), v803);
																			v818 = v815;
																			break 'b153;
																		} else {
																			v818 = v803;
																			break 'b153;
																		}
																	}
																	v819 = v818;
																	v820 = and_r(v799, v819);
																	v821 = bsl_r(v820, splat(if true { u32::MAX } else { 0 }), v771);
																	v823 = ceq_r(v791, splat(6u32 as u32));
																	v824 = and_r(v799, v823);
																	v825 = bsl_r(v824, splat(if true { u32::MAX } else { 0 }), v772);
																	(v809, v810) = (v821, v825);
																	break 'b148;
																} else {
																	(v809, v810) = (v771, v772);
																	break 'b148;
																}
															}
															if v800 {
																v827 = v768.wrapping_add(1u32);
																(v767, v768, v769, v770, v771, v772, v773) = (v799, v827, v797, v798, v809, v810, v791);
																continue 'l124;
															} else {
																(v776, v777, v778, v779, v780) = (v798, v797, v809, v810, v791);
																break 'b136;
															}
														} else {
															(v776, v777, v778, v779, v780) = (v770, v769, v771, v772, v773);
															break 'b136;
														}
													} else {
														(v776, v777, v778, v779, v780) = (v770, v769, v771, v772, v773);
														break 'b136;
													}
												}
												v781 = bic_r(v734, v776);
												v782 = any(&v781);
												if v782 {
													'b156: {
														v830 = v754;
														v831 = bic_r(v781, v830);
														v832 = any(&v831);
														if v832 {
															v835 = i6cff221b3d515d62(cx, fp.wrapping_add(20480), v831, a1, v709, v710);
															v836 = bsl_r(v831, v835, splat(4294967295u32 as u32));
															v839 = v836;
															break 'b156;
														} else {
															v839 = splat(4294967295u32 as u32);
															break 'b156;
														}
													}
													'b163: {
														v840 = and_r(v781, v830);
														v841 = any(&v840);
														if v841 {
															(v850, v851, v852) = (v840, 0u32, splat(4294967295u32 as u32));
															'l162: loop {
																'b174: {
																	v853 = any(&v850);
																	if v853 {
																		'b181: {
																			v874 = (v851 < 6u32);
																			if v874 {
																				v878 = bsl_r(v850, ceq_r(v852, splat(4294967295u32 as u32)), splat(if v874 { u32::MAX } else { 0 }));
																				v881 = v878;
																				break 'b181;
																			} else {
																				v881 = splat(if v874 { u32::MAX } else { 0 });
																				break 'b181;
																			}
																		}
																		v882 = v881;
																		v883 = and_r(v850, v882);
																		v884 = any(&v883);
																		if v884 {
																			'b201: {
																				v890 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v851))) as u64)));
																				v891 = (((v890 as u64)) as *const u32).read_unaligned();
																				v893 = (((v891 as i64)) != (0i64 as i64));
																				if v893 {
																					v896 = (((v890 as u64)) as *const u32).read_unaligned();
																					v899 = bsl_r(v883, eq64(splat64(((v896 as i64)) as u64), v709), splat(if v893 { u32::MAX } else { 0 }));
																					v902 = v899;
																					break 'b201;
																				} else {
																					v902 = splat(if v893 { u32::MAX } else { 0 });
																					break 'b201;
																				}
																			}
																			v903 = v902;
																			v904 = and_r(v883, v903);
																			v905 = bsl_r(v904, splat(v851 as u32), v852);
																			v906 = bic_r(v883, v776);
																			v907 = any(&v906);
																			if v907 {
																				v909 = v851.wrapping_add(1u32);
																				(v850, v851, v852) = (v906, v909, v905);
																				continue 'l162;
																			} else {
																				v855 = v905;
																				break 'b174;
																			}
																		} else {
																			v855 = v852;
																			break 'b174;
																		}
																	} else {
																		v855 = v852;
																		break 'b174;
																	}
																}
																v856 = bic_r(v840, v776);
																v858 = ceq_r(v855, splat(4294967295u32 as u32));
																v859 = and_r(v856, v858);
																v860 = bsl_r(v859, splat(7u32 as u32), v777);
																v861 = orr_r(v776, v859);
																v862 = bic_r(v856, v729);
																v863 = bic_r(v862, v861);
																v865 = orr_r(v778, v779);
																v866 = and_r(v863, v865);
																v867 = bsl_r(v866, splat(5u32 as u32), v860);
																v868 = orr_r(v861, v866);
																v869 = bic_r(v863, v729);
																v870 = bic_r(v869, v868);
																v871 = bsl_r(v870, splat(5u32 as u32), v419);
																v872 = bsl_r(v870, v855, v780);
																(v845, v846, v847, v848) = (v867, v868, v871, v872);
																break 'b163;
															}
														} else {
															(v845, v846, v847, v848) = (v777, v776, v419, v780);
															break 'b163;
														}
													}
													'b177: {
														if v832 {
															'b182: {
																v913 = eq64(v708, splat64(v81 as u64));
																v914 = and_r(v831, v913);
																v915 = bic_r(v831, v913);
																v916 = any(&v914);
																if v916 {
																	v930 = and_r(ceq_r(v752, R([vdupq_n_u32(0); 2])), v778);
																	v931 = and_r(v914, v930);
																	v932 = bsl_r(v931, splat(4u32 as u32), v845);
																	v933 = orr_r(v846, v931);
																	v934 = bic_r(v914, v729);
																	v935 = bic_r(v934, v933);
																	v936 = bic_r(v935, v758);
																	v938 = bsl_r(v935, bsl_r(v936, splat(4u32 as u32), splat(1u32 as u32)), v847);
																	v940 = ceq_r(v839, splat(4294967295u32 as u32));
																	v941 = bic_r(v935, v940);
																	v943 = bsl_r(v935, bsl_r(v941, v839, splat(255u32 as u32)), v848);
																	v944 = bsl_r(v935, splat(1u32 as u32), splat(0u32 as u32));
																	(v947, v948, v949, v950, v951) = (v938, v943, v933, v944, v932);
																	break 'b182;
																} else {
																	(v947, v948, v949, v950, v951) = (v847, v848, v846, splat(0u32 as u32), v845);
																	break 'b182;
																}
															}
															v952 = any(&v915);
															if v952 {
																'b204: {
																	v954 = and_r(v779, v106);
																	v957 = orr_r(v778, and_r(v954, ceq_r(v109, R([vdupq_n_u32(0); 2]))));
																	v958 = v957;
																	v959 = bic_r(v915, v958);
																	v960 = any(&v959);
																	if v960 {
																		'b211: {
																			v963 = v106;
																			v964 = and_r(v959, v963);
																			v965 = any(&v964);
																			if v965 {
																				'b216: {
																					v984 = eq64(v709, v74);
																					v985 = v984;
																					v986 = bic_r(v964, v985);
																					v987 = any(&v986);
																					if v987 {
																						v993 = i0f21f37b2eafdbfd(cx, fp.wrapping_add(20480), v986, a0, a5, a7, v453, v709);
																						v994 = bsl_r(v986, v993, v984);
																						v997 = v994;
																						break 'b216;
																					} else {
																						v997 = v984;
																						break 'b216;
																					}
																				}
																				v998 = bsl_r(v964, v997, v106);
																				v990 = v998;
																				break 'b211;
																			} else {
																				v990 = v106;
																				break 'b211;
																			}
																		}
																		v991 = bsl_r(v959, v990, v957);
																		v968 = v991;
																		break 'b204;
																	} else {
																		v968 = v957;
																		break 'b204;
																	}
																}
																v971 = orr_r(v752, and_r(v968, v421));
																v972 = bic_r(v915, v971);
																v973 = v968;
																v974 = bic_r(v972, v973);
																v977 = bsl_r(v915, bsl_r(v972, bsl_r(v974, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v947);
																v979 = ceq_r(v839, splat(4294967295u32 as u32));
																v980 = bic_r(v915, v979);
																v982 = bsl_r(v915, bsl_r(v980, v839, splat(255u32 as u32)), v948);
																(v919, v920, v921, v922, v923) = (v949, v977, v982, v950, v951);
																break 'b177;
															} else {
																(v919, v920, v921, v922, v923) = (v949, v947, v948, v950, v951);
																break 'b177;
															}
														} else {
															(v919, v920, v921, v922, v923) = (v846, v847, v848, splat(0u32 as u32), v845);
															break 'b177;
														}
													}
													v924 = bic_r(v781, v729);
													v925 = bic_r(v924, v919);
													v926 = any(&v925);
													if v926 {
														'b200: {
															v1000 = ceq_r(v920, splat(1u32 as u32));
															v1003 = orr_r(v1000, ceq_r(v920, splat(2u32 as u32)));
															v1004 = and_r(v925, v1003);
															v1005 = any(&v1004);
															if v1005 {
																'b205: {
																	v1009 = ceq_r(v839, splat(4294967295u32 as u32));
																	v1010 = bic_r(v1004, v1009);
																	v1011 = any(&v1010);
																	if v1011 {
																		v1067 = ceq_r(v839, splat(2u32 as u32));
																		v1068 = bic_r(v1010, v1067);
																		v1070 = ceq_r(v839, splat(3u32 as u32));
																		v1071 = bic_r(v1068, v1070);
																		v1073 = ceq_r(v839, splat(6u32 as u32));
																		v1074 = bic_r(v1071, v1073);
																		v1078 = bsl_r(v1010, bsl_r(v1068, bsl_r(v1071, bsl_r(v1074, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1081 = v1078;
																		break 'b205;
																	} else {
																		v1081 = splat(4294967295u32 as u32);
																		break 'b205;
																	}
																}
																'b219: {
																	v1083 = cne_r(v1081, splat(4294967295u32 as u32));
																	v1084 = and_r(v1004, v1083);
																	v1085 = any(&v1084);
																	if v1085 {
																		v1087 = fla((fp as u64).wrapping_add(18432), 4);
																		v1555 = (fp as u64).wrapping_add(18432);
																		v1088 = i5d85693c4aa9d98f(cx, fp.wrapping_add(20480), v1084, splat64(a0 as u64), splat64(a1 as u64), v72, v73, splat64(a5 as u64), a7, v453, v703, v1081, v1555);
																		v1090 = ceq_r(v1088, splat(1u32 as u32));
																		v1091 = and_r(v1084, v1090);
																		v1092 = any(&v1091);
																		if v1092 {
																			v1102 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																			v1103 = ibf9ea962ff9eab33(cx, fp.wrapping_add(20480), v1091, a1, a4, v731, v1102);
																			v1105 = cne_r(v1103, splat(4294967295u32 as u32));
																			v1106 = and_r(v1091, v1105);
																			v1107 = any(&v1106);
																			if v1107 {
																				'b235: {
																					v1112 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1103, splat(1u32 as u32))));
																					v1115 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1106, v1112), 1);
																					v1117 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1115.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																					v1118 = clt_r(v1117, splat(6u32 as u32));
																					v1119 = v1118;
																					v1120 = and_r(v1106, v1119);
																					v1121 = any(&v1120);
																					if v1121 {
																						v1125 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1115.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																						v1127 = ceq_r(v1117, splat(2u32 as u32));
																						v1128 = bic_r(v1120, v1127);
																						v1130 = ceq_r(v1117, splat(3u32 as u32));
																						v1131 = bic_r(v1128, v1130);
																						v1133 = ceq_r(v1117, splat(6u32 as u32));
																						v1134 = bic_r(v1131, v1133);
																						v1139 = bsl_r(v1120, ceq_r(v1125, bsl_r(v1128, bsl_r(v1131, bsl_r(v1134, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1118);
																						v1142 = v1139;
																						break 'b235;
																					} else {
																						v1142 = v1118;
																						break 'b235;
																					}
																				}
																				v1143 = v1142;
																				v1144 = and_r(v1106, v1143);
																				v1145 = bsl_r(v1144, v1115, splat(4294967295u32 as u32));
																				v1095 = v1145;
																				break 'b219;
																			} else {
																				v1095 = splat(4294967295u32 as u32);
																				break 'b219;
																			}
																		} else {
																			v1095 = splat(4294967295u32 as u32);
																			break 'b219;
																		}
																	} else {
																		v1095 = splat(4294967295u32 as u32);
																		break 'b219;
																	}
																}
																'b231: {
																	v1097 = cne_r(v1095, splat(4294967295u32 as u32));
																	v1098 = and_r(v1004, v1097);
																	v1099 = bic_r(v1004, v1097);
																	v1100 = any(&v1098);
																	if v1100 {
																		v1148 = bsl_r(v1098, and_r(v1095, splat(255u32 as u32)), splat(255u32 as u32));
																		v1151 = v1148;
																		break 'b231;
																	} else {
																		v1151 = splat(255u32 as u32);
																		break 'b231;
																	}
																}
																v1152 = any(&v1099);
																if v1152 {
																	v1158 = orr_r(ceq_r(and_r(v75, ceq_r(v839, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v752);
																	v1159 = and_r(v1099, v1158);
																	v1160 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1161 = bsl_r(v1159, v1160, splat(4294967295u32 as u32));
																	v1162 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1163 = bsl_r(v1159, v1162, v1151);
																	v1164 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	{ let v = add_r(v1164, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1159, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	(v1014, v1015) = (v1161, v1163);
																	break 'b200;
																} else {
																	(v1014, v1015) = (splat(4294967295u32 as u32), v1151);
																	break 'b200;
																}
															} else {
																(v1014, v1015) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b200;
															}
														}
														v1017 = add_r(a4, mul_r(splat(4u32 as u32), v731));
														{ let i = words2(v1017); stj_u32(v925, v920, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1023 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v731, splat(1u32 as u32))));
														v1025 = add64(splat64(a1 as u64), cat_w(v1023, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v1023); stj_u32(v925, (lo::<2, 4>(v709)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1030 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v731, splat(2u32 as u32))));
														{ let i = words2(v1030); stj_u32(v925, v710, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1036 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v731, splat(3u32 as u32))));
														v1038 = add64(splat64(a1 as u64), cat_w(v1036, R([vdupq_n_u32(0); 2])));
														v1040 = orr_r(v921, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v765.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
														{ let i = words2(v1036); stj_u32(v925, orr_r(v1040, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v922.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1046 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v731, splat(4u32 as u32))));
														v1048 = add64(splat64(a1 as u64), cat_w(v1046, R([vdupq_n_u32(0); 2])));
														v1049 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
														{ let i = words2(v1046); stj_u32(v925, (lo::<2, 4>(v1049)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1054 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v731, splat(5u32 as u32))));
														v1056 = add64(splat64(a1 as u64), cat_w(v1054, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v1054); stj_u32(v925, (lo::<2, 4>(v707)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1061 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v731, splat(6u32 as u32))));
														{ let i = words2(v1061); stj_u32(v925, v1014, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1169, v1170, v1171) = (v925, 0u32, splat(0u32 as u32));
														'l206: loop {
															'b222: {
																v1172 = any(&v1169);
																if v1172 {
																	v1191 = clt_r(splat(v1170 as u32), v710);
																	v1192 = and_r(v1169, v1191);
																	v1193 = any(&v1192);
																	if v1193 {
																		'b234: {
																			v1196 = fla((fp as u64).wrapping_add(18432), 4);
																			v1556 = (fp as u64).wrapping_add(18432);
																			v1197 = i5d85693c4aa9d98f(cx, fp.wrapping_add(20480), v1192, splat64(a0 as u64), splat64(a1 as u64), v72, v73, splat64(a5 as u64), a7, v453, v703, splat(v1170 as u32), v1556);
																			v1198 = add_r(v731, splat(8u32 as u32));
																			v1200 = add_r(v1198, splat(4u32.wrapping_mul(v1170) as u32));
																			v1202 = add_r(a4, mul_r(splat(4u32 as u32), v1200));
																			v1204 = add64(splat64(a1 as u64), cat_w(v1202, R([vdupq_n_u32(0); 2])));
																			{ let i = words2(v1202); stj_u32(v1192, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1207 = ceq_r(v1197, splat(1u32 as u32));
																			v1208 = and_r(v1192, v1207);
																			v1209 = any(&v1208);
																			if v1209 {
																				v1212 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																				v1213 = ibf9ea962ff9eab33(cx, fp.wrapping_add(20480), v1208, a1, a4, v1200, v1212);
																				v1214 = cne_r(v1213, splat(4294967295u32 as u32));
																				v1217 = and_r(v1214, cge_r(v1213, v731));
																				v1218 = and_r(v1208, v1217);
																				v1219 = bic_r(v1208, v1217);
																				v1220 = bsl_r(v1218, splat(3u32 as u32), v1197);
																				v1223 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1213, splat(1u32 as u32))));
																				v1225 = add64(splat64(a1 as u64), cat_w(v1223, R([vdupq_n_u32(0); 2])));
																				v1226 = ld_u32(base_on(&v1218, 0u64.wrapping_add((a1 as u64))), ix_on(v1218, v1223), 1);
																				v1227 = bsl_r(v1218, v1226, splat(0u32 as u32));
																				v1228 = any(&v1219);
																				if v1228 {
																					v1271 = v1214;
																					v1272 = and_r(v1219, v1271);
																					v1273 = bic_r(v1219, v1271);
																					v1274 = bsl_r(v1272, splat(2u32 as u32), v1220);
																					v1275 = ld_u32(base_on(&v1272, 0u64.wrapping_add((a1 as u64))), ix_on(v1272, v1223), 1);
																					v1276 = bsl_r(v1272, v1275, v1227);
																					v1277 = any(&v1273);
																					if v1277 {
																						'b244: {
																							v1281 = and_r(v75, cne_r(v839, splat(4294967295u32 as u32)));
																							v1284 = and_r(v1281, splat(if ((v1170 == 0u32)) { u32::MAX } else { 0 }));
																							v1285 = and_r(v1273, v1284);
																							v1286 = bic_r(v1273, v1284);
																							v1287 = any(&v1285);
																							if v1287 {
																								v1290 = bsl_r(v1285, splat(65535u32 as u32), v1276);
																								v1293 = v1290;
																								break 'b244;
																							} else {
																								v1293 = v1276;
																								break 'b244;
																							}
																						}
																						v1294 = any(&v1286);
																						if v1294 {
																							v1297 = ceq_r(v839, splat(4294967295u32 as u32));
																							v1298 = bic_r(v1286, v1297);
																							v1301 = orr_r(v1015, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(bsl_r(v1298, v839, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																							v1304 = bsl_r(v1286, orr_r(v1301, splat(v1170.wrapping_shl(16u32 as u32) as u32)), v1293);
																							(v1231, v1232) = (v1274, v1304);
																							break 'b234;
																						} else {
																							(v1231, v1232) = (v1274, v1293);
																							break 'b234;
																						}
																					} else {
																						(v1231, v1232) = (v1274, v1276);
																						break 'b234;
																					}
																				} else {
																					(v1231, v1232) = (v1220, v1227);
																					break 'b234;
																				}
																			} else {
																				(v1231, v1232) = (v1197, splat(0u32 as u32));
																				break 'b234;
																			}
																		}
																		v1233 = ceq_r(v1231, splat(2u32 as u32));
																		v1235 = orr_r(v1233, ceq_r(v1231, splat(4u32 as u32)));
																		v1238 = orr_r(v1235, ceq_r(v1231, splat(5u32 as u32)));
																		v1239 = and_r(v1192, v1238);
																		v1242 = bsl_r(v1239, orr_r(v1171, splat(1u32.wrapping_shl(v1170 as u32) as u32)), v1171);
																		{ let i = words2(v1202); stj_u32(v1192, v1231, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1246 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1200, splat(1u32 as u32))));
																		{ let i = words2(v1246); stj_u32(v1192, v1232, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1252 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1200, splat(2u32 as u32))));
																		v1254 = add64(splat64(a1 as u64), cat_w(v1252, R([vdupq_n_u32(0); 2])));
																		v1255 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																		{ let i = words2(v1252); stj_u32(v1192, (lo::<2, 4>(v1255)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1260 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1200, splat(3u32 as u32))));
																		v1262 = add64(splat64(a1 as u64), cat_w(v1260, R([vdupq_n_u32(0); 2])));
																		v1263 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																		{ let i = words2(v1260); stj_u32(v1192, (lo::<2, 4>(shr64(v1263, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1268 = bic_r(v1192, v919);
																		v1269 = any(&v1268);
																		if v1269 {
																			v1307 = v1170.wrapping_add(1u32);
																			(v1169, v1170, v1171) = (v1268, v1307, v1242);
																			continue 'l206;
																		} else {
																			v1174 = v1242;
																			break 'b222;
																		}
																	} else {
																		v1174 = v1171;
																		break 'b222;
																	}
																} else {
																	v1174 = v1171;
																	break 'b222;
																}
															}
															v1177 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v731, splat(7u32 as u32))));
															{ let i = words2(v1177); stj_u32(v925, v1174, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1184 = bsl_r(v925, add_r(v731, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v710))), v731);
															v1186 = ne64(v708, splat64(v78 as u64));
															v1187 = and_r(v925, v1186);
															v1188 = bsl_r(v1187, splat(if false { u32::MAX } else { 0 }), v421);
															(v739, v740, v741, v742, v743, v744) = (v919, v1184, v923, v920, v921, v1188);
															break 'b103;
														}
													} else {
														(v739, v740, v741, v742, v743, v744) = (v919, v731, v923, v920, v921, v421);
														break 'b103;
													}
												} else {
													(v739, v740, v741, v742, v743, v744) = (v776, v731, v777, v419, v780, v421);
													break 'b103;
												}
											}
										} else {
											(v739, v740, v741, v742, v743, v744) = (v730, v731, v732, v419, v420, v421);
											break 'b103;
										}
									}
									v745 = bic_r(v432, v739);
									v746 = any(&v745);
									if v746 {
										v1310 = v414.wrapping_add(1u32);
										(v413, v414, v415, v416, v417, v418, v419, v420, v421) = (v745, v1310, v457, v740, v739, v741, v742, v743, v744);
										continue 'l30;
									} else {
										(v424, v425, v426) = (v739, v740, v741);
										break 'b42;
									}
								} else {
									(v424, v425, v426) = (v417, v416, v418);
									break 'b42;
								}
							} else {
								(v424, v425, v426) = (v417, v416, v418);
								break 'b42;
							}
						}
						v427 = bic_r(v267, v424);
						v428 = any(&v427);
						if v428 {
							'b59: {
								v1313 = and_r(v427, v185);
								v1314 = any(&v1313);
								if v1314 {
									v1318 = add_r(a4, mul_r(splat(4u32 as u32), v425));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1318, 1, v1313, splat(8u32 as u32));
									v1324 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(1u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1324, 1, v1313, v125);
									v1330 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(2u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1330, 1, v1313, splat(0u32 as u32));
									v1336 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1336, 1, v1313, splat(255u32 as u32));
									v1342 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(4u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1342, 1, v1313, splat(4294967295u32 as u32));
									v1348 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(5u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1348, 1, v1313, splat(4294967295u32 as u32));
									v1354 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(6u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1354, 1, v1313, splat(4294967295u32 as u32));
									v1360 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(7u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1360, 1, v1313, splat(0u32 as u32));
									v1364 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let i = words2(v197); stj_u32(v1313, v1364, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1366 = bsl_r(v1313, splat(0u32 as u32), v426);
									v1367 = orr_r(v424, v1313);
									(v1370, v1371) = (v1367, v1366);
									break 'b59;
								} else {
									(v1370, v1371) = (v424, v426);
									break 'b59;
								}
							}
							v1372 = bic_r(v427, v1370);
							v1373 = any(&v1372);
							if v1373 {
								v1376 = add_r(a4, mul_r(splat(4u32 as u32), v425));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1376, 1, v1372, splat(6u32 as u32));
								v1382 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(1u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1382, 1, v1372, v125);
								v1388 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(2u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1388, 1, v1372, v111);
								v1394 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1394, 1, v1372, splat(255u32 as u32));
								v1400 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(4u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1400, 1, v1372, splat(4294967295u32 as u32));
								v1406 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(5u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1406, 1, v1372, splat(4294967295u32 as u32));
								v1412 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(6u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1412, 1, v1372, splat(4294967295u32 as u32));
								(v1418, v1419, v1420, v1421, v1422) = (v1372, 0u32, v1371, v1370, splat(0u32 as u32));
								'l68: loop {
									'b79: {
										v1423 = any(&v1418);
										if v1423 {
											v1432 = clt_r(splat(v1419 as u32), v111);
											v1433 = and_r(v1418, v1432);
											v1434 = any(&v1433);
											if v1434 {
												'b95: {
													v1438 = i57823360d8615c82(cx, fp.wrapping_add(20480), v1433, a0, v72, v73, v110, v110, ((v1419 as i64)));
													v1440 = ceq_r(v1438, splat(4294967295u32 as u32));
													v1441 = and_r(v1433, v1440);
													v1442 = bsl_r(v1441, splat(8u32 as u32), v1420);
													v1443 = orr_r(v1421, v1441);
													v1444 = bic_r(v1433, v1443);
													v1445 = any(&v1444);
													if v1445 {
														'b104: {
															v1448 = cat_w(v1438, R([vdupq_n_u32(0); 2]));
															v1449 = fla((fp as u64).wrapping_add(14080), 4);
															v1557 = (fp as u64).wrapping_add(14080);
															v1450 = id54bcabb7458bdd2(cx, fp.wrapping_add(20480), v1444, splat64(a0 as u64), v72, v1448, v1557);
															v1451 = add_r(v425, splat(8u32 as u32));
															v1453 = add_r(v1451, splat(4u32.wrapping_mul(v1419) as u32));
															v1455 = ceq_r(v1450, splat(1u32 as u32));
															v1456 = and_r(v1444, v1455);
															v1457 = bic_r(v1444, v1455);
															v1458 = any(&v1456);
															if v1458 {
																v1467 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																v1468 = ibf9ea962ff9eab33(cx, fp.wrapping_add(20480), v1456, a1, a4, v425, v1467);
																v1470 = ceq_r(v1468, splat(4294967295u32 as u32));
																v1471 = and_r(v1456, v1470);
																v1472 = bsl_r(v1471, splat(6u32 as u32), v1442);
																v1473 = orr_r(v1443, v1471);
																v1474 = bic_r(v1456, v1473);
																v1475 = bsl_r(v1474, splat(2u32 as u32), v1450);
																v1478 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1468, splat(1u32 as u32))));
																v1481 = ld_u32(base_on(&v1474, 0u64.wrapping_add((a1 as u64))), ix_on(v1474, v1478), 1);
																v1482 = bsl_r(v1474, v1481, splat(0u32 as u32));
																(v1485, v1486, v1487, v1488) = (v1475, v1472, v1473, v1482);
																break 'b104;
															} else {
																(v1485, v1486, v1487, v1488) = (v1450, v1442, v1443, splat(0u32 as u32));
																break 'b104;
															}
														}
														v1490 = ceq_r(v1485, splat(6u32 as u32));
														v1491 = and_r(v1457, v1490);
														v1492 = bic_r(v1457, v1490);
														v1493 = bsl_r(v1491, splat(6u32 as u32), v1486);
														v1494 = orr_r(v1487, v1491);
														v1496 = ceq_r(v1485, splat(0u32 as u32));
														v1497 = and_r(v1492, v1496);
														v1498 = bsl_r(v1497, splat(8u32 as u32), v1493);
														v1499 = orr_r(v1494, v1497);
														v1500 = bic_r(v1444, v1499);
														v1501 = any(&v1500);
														if v1501 {
															v1505 = bsl_r(v1500, orr_r(v1422, splat(1u32.wrapping_shl(v1419 as u32) as u32)), v1422);
															v1507 = add_r(a4, mul_r(splat(4u32 as u32), v1453));
															{ let i = words2(v1507); stj_u32(v1500, v1485, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1513 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1453, splat(1u32 as u32))));
															{ let i = words2(v1513); stj_u32(v1500, v1488, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1519 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1453, splat(2u32 as u32))));
															v1521 = add64(splat64(a1 as u64), cat_w(v1519, R([vdupq_n_u32(0); 2])));
															v1522 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
															{ let i = words2(v1519); stj_u32(v1500, (lo::<2, 4>(v1522)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1527 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1453, splat(3u32 as u32))));
															v1529 = add64(splat64(a1 as u64), cat_w(v1527, R([vdupq_n_u32(0); 2])));
															v1530 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
															{ let i = words2(v1527); stj_u32(v1500, (lo::<2, 4>(shr64(v1530, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1461, v1462, v1463) = (v1499, v1498, v1505);
															break 'b95;
														} else {
															(v1461, v1462, v1463) = (v1499, v1498, v1422);
															break 'b95;
														}
													} else {
														(v1461, v1462, v1463) = (v1443, v1442, v1422);
														break 'b95;
													}
												}
												v1464 = bic_r(v1433, v1461);
												v1465 = any(&v1464);
												if v1465 {
													v1537 = v1419.wrapping_add(1u32);
													(v1418, v1419, v1420, v1421, v1422) = (v1464, v1537, v1462, v1461, v1463);
													continue 'l68;
												} else {
													(v1425, v1426, v1427) = (v1461, v1463, v1462);
													break 'b79;
												}
											} else {
												(v1425, v1426, v1427) = (v1421, v1422, v1420);
												break 'b79;
											}
										} else {
											(v1425, v1426, v1427) = (v1421, v1422, v1420);
											break 'b79;
										}
									}
									v1428 = bic_r(v1372, v1425);
									v1429 = any(&v1428);
									if v1429 {
										v1542 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v425, splat(7u32 as u32))));
										stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1542, 1, v1428, v1426);
										v1546 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										{ let i = words2(v197); stj_u32(v1428, v1546, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1548 = bsl_r(v1428, splat(0u32 as u32), v1427);
										v90 = v1548;
										break 'b4;
									} else {
										v90 = v1427;
										break 'b4;
									}
								}
							} else {
								v90 = v1371;
								break 'b4;
							}
						} else {
							v90 = v426;
							break 'b4;
						}
					}
				} else {
					v90 = v265;
					break 'b4;
				}
			}
		} else {
			v90 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v90;
}

/// `perm_span`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i15601d375c751d4c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: i64, a2: u64) {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: u64;
	let mut v14: u64;
	let mut v17: u32;
	let mut v20: i64;
	let mut v24: i64;
	let mut v28: i64;
	let mut v33: R<4>;
	'b5: {
		v2 = k;
		v8 = a0.wrapping_add(8u64);
		v9 = a0.wrapping_add(72u64);
		v10 = i37819806ecdf8d2f(cx, fp.wrapping_add(2048), v2, v8, a1);
		v11 = (fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v11 as u64) as *mut u8, 0, 8);
		(((v11 as u64)) as *mut u32).write_unaligned(0u32);
		v14 = (fp as u64).wrapping_add(1284);
		(((v14 as u64)) as *mut u32).write_unaligned(0u32);
		v17 = (((v8.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v10 < v17)) {
			v20 = i4d037a79c61a3cfc(cx, fp.wrapping_add(2048), v2, v8, v10);
			if ((v20 == a1)) {
				v24 = i4d037a79c61a3cfc(cx, fp.wrapping_add(2048), v2, v9, v10);
				(((v11 as u64)) as *mut u32).write_unaligned(((v24 as u32)));
				v28 = i4d037a79c61a3cfc(cx, fp.wrapping_add(2048), v2, v9, v10.wrapping_add(1u32));
				(((v14 as u64)) as *mut u32).write_unaligned(((v28 as u32)));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v33 = fla((fp as u64).wrapping_add(1536), 8);
	cpy(at((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), iota(0), 8), [(v11 as u64); 8], &v2, 8);
	return ;
}

/// `merge_ranges`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i157571a5c1c4e8f5(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i21c4d42db706787d(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

