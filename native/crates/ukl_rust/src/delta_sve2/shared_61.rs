//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `ch_mark_groups`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib5e7f86acfb77c16(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v1: R<2>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v56: bool;
	let mut v67: u32;
	let mut v209: u32;
	let mut v79: u32;
	let mut v111: u32;
	let mut v112: bool;
	let mut v83: u32;
	let mut v86: u32;
	let mut v203: u32;
	let mut v87: bool;
	let mut v107: u32;
	let mut v89: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v120: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v128: u32;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v184: u32;
	let mut v188: u32;
	let mut v192: u32;
	let mut v194: u32;
	let mut v167: bool;
	let mut v174: u32;
	let mut v181: u32;
	v1 = k;
	v23 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	v24 = a1.wrapping_add(48u32);
	if ((0u32 < v23)) {
		(v27, v28) = (v24, 0u32);
		'l3: loop {
			'b8: {
				v31 = a0.wrapping_add(((v27.wrapping_add(8u32) as u64)));
				v32 = (((v31 as u64)) as *const u32).read_unaligned();
				v36 = v27.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v32))));
				v39 = (((a0.wrapping_add(((v27 as u64))) as u64)) as *const u32).read_unaligned();
				if ((v39 == 2u32)) {
					'b10: {
						v44 = (((v31 as u64)) as *const u32).read_unaligned();
						v47 = a0.wrapping_add(((v27.wrapping_add(12u32) as u64)));
						v48 = (((v47 as u64)) as *const u32).read_unaligned();
						v52 = (((a0.wrapping_add(((v27.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((0u32 < v44)) {
							(v58, v59, v60) = (0u32, 0u32, 0u32);
							'l9: loop {
								'b19: {
									v67 = (((a0.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v58)))) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v67 == 6u32)) {
										v79 = 1u32;
										break 'b19;
									} else {
										v79 = v60;
										break 'b19;
									}
								}
								'b31: {
									if ((v67 == 1u32)) {
										v83 = (v59 | 1u32.wrapping_shl(v58 as u32));
										v86 = v83;
										break 'b31;
									} else {
										v86 = v59;
										break 'b31;
									}
								}
								v87 = any(&v1);
								if v87 {
									v89 = v58.wrapping_add(1u32);
									if v87 {
										if ((v89 < v44)) {
											(v58, v59, v60) = (v89, v86, v79);
											continue 'l9;
										} else {
											(v70, v71) = (v79, v86);
											break 'b10;
										}
									} else {
										(v70, v71) = (v79, v86);
										break 'b10;
									}
								} else {
									(v70, v71) = (v79, v86);
									break 'b10;
								}
							}
						} else {
							(v70, v71) = (0u32, 0u32);
							break 'b10;
						}
					}
					'b22: {
						if ((((v48 & 255u32)) == 255u32)) {
							if ((v70 == 0u32)) {
								if ((v71 != 0u32)) {
									if ((v52 != 4294967295u32)) {
										'b40: {
											v107 = v23.wrapping_sub(1u32).wrapping_sub(v28);
											if ((v107 < 8u32)) {
												v116 = v107;
												break 'b40;
											} else {
												v116 = 8u32;
												break 'b40;
											}
										}
										v117 = any(&v1);
										if v117 {
											if ((1u32 <= v116)) {
												(v119, v120, v121) = (v36, 1u32, 0u32);
												'l47: loop {
													'b52: {
														v124 = (((a0.wrapping_add(((v119 as u64))) as u64)) as *const u32).read_unaligned();
														v128 = (((a0.wrapping_add(((v119.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v124 != 3u32)) {
															if ((v124 != 4u32)) {
																if ((v124 != 5u32)) {
																	v111 = v121;
																	break 'b22;
																} else {
																	break 'b52;
																}
															} else {
																break 'b52;
															}
														} else {
															break 'b52;
														}
													}
													'b59: {
														if v117 {
															'b62: {
																v148 = (((a0.wrapping_add(((v119.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																v149 = i36c279f0dc7aa54a(cx, fp.wrapping_add(5120), v1, a0, v119, v52, 1u32);
																v151 = (v148 & ((!v149)));
																if ((v124 == 3u32)) {
																	if ((((v128.wrapping_shr(16u32 as u32) & 1u32)) == 0u32)) {
																		if ((((v128 & 255u32)) == 255u32)) {
																			v167 = i02d0f9bf9012e49f(cx, fp.wrapping_add(5120), v1, a0, v119);
																			if ((!v167)) {
																				if ((v151 != 0u32)) {
																					v174 = i36c279f0dc7aa54a(cx, fp.wrapping_add(5120), v1, a0, v119, v52, 0u32);
																					if ((((v174 & v71)) == v71)) {
																						v181 = (v121 | 1u32.wrapping_shl(v120.wrapping_sub(1u32) as u32));
																						v184 = v181;
																						break 'b62;
																					} else {
																						v184 = v121;
																						break 'b62;
																					}
																				} else {
																					v184 = v121;
																					break 'b62;
																				}
																			} else {
																				v184 = v121;
																				break 'b62;
																			}
																		} else {
																			v184 = v121;
																			break 'b62;
																		}
																	} else {
																		v184 = v121;
																		break 'b62;
																	}
																} else {
																	v184 = v121;
																	break 'b62;
																}
															}
															v188 = (((a0.wrapping_add(((v119.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v192 = v119.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v188))));
															(v155, v156) = (v192, v184);
															break 'b59;
														} else {
															(v155, v156) = (v119, v121);
															break 'b59;
														}
													}
													if v117 {
														v194 = v120.wrapping_add(1u32);
														if v117 {
															if ((v194 <= v116)) {
																(v119, v120, v121) = (v155, v194, v156);
																continue 'l47;
															} else {
																v111 = v156;
																break 'b22;
															}
														} else {
															v111 = v156;
															break 'b22;
														}
													} else {
														v111 = v156;
														break 'b22;
													}
												}
											} else {
												v111 = 0u32;
												break 'b22;
											}
										} else {
											v111 = 0u32;
											break 'b22;
										}
									} else {
										v111 = 0u32;
										break 'b22;
									}
								} else {
									v111 = 0u32;
									break 'b22;
								}
							} else {
								v111 = 0u32;
								break 'b22;
							}
						} else {
							v111 = 0u32;
							break 'b22;
						}
					}
					v112 = any(&v1);
					if v112 {
						v203 = (v48 & ((!33423360u32)));
						(((v47 as u64)) as *mut u32).write_unaligned(((v203 | v111.wrapping_shl(17u32 as u32))));
						break 'b8;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v56 = any(&v1);
			if v56 {
				v209 = v28.wrapping_add(1u32);
				if v56 {
					if ((v209 < v23)) {
						(v27, v28) = (v36, v209);
						continue 'l3;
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
}

/// `wv_row_hash`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib645f8f5db081c11(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v27: R<2>;
	let mut v46: u64;
	let mut v47: u64;
	let mut v50: R<4>;
	let mut v51: u64;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	let mut v70: u32;
	v1 = k;
	v20 = eor_r(splat(2654435769u32 as u32), a9);
	(v22, v23, v24) = (v1, 0u32, v20);
	'l1: loop {
		'b6: {
			v25 = any(&v22);
			if v25 {
				v31 = add_r(a8, splat(8u32 as u32));
				v34 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v22, v31), 1);
				v35 = i50c276257e92f9f4(cx, fp.wrapping_add(11776), v22, a1, a8);
				v36 = v35;
				v37 = bic_r(v22, v36);
				v41 = clt_r(splat(v23 as u32), sub_r(v34, bsl_r(v37, splat(0u32 as u32), splat(1u32 as u32))));
				v42 = and_r(v22, v41);
				v43 = any(&v42);
				if v43 {
					v46 = (fp as u64).wrapping_add(20224);
					v47 = (fp as u64).wrapping_add(57856);
					i32ac44ef0875a4aa(cx, fp.wrapping_add(30208), v42, a0, a1, a2, a3, a4, a5, a6, v46.wrapping_sub(v47));
					v50 = fla((fp as u64).wrapping_add(20224), 296);
					v51 = (l64(v50)[first(&v42) & 7] as u64);
					core::ptr::copy((v51 as u64) as *const u8, (v46 as u64) as *mut u8, 296);
					v57 = i50659ddda3f6bcc1(cx, fp.wrapping_add(30208), v42, v46, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v23))) as u32)));
					v58 = v57;
					v62 = bsl_r(v42, mul_r(eor_r(v24, (lo::<2, 4>(v58))), splat(2246822519u32 as u32)), v24);
					v67 = bsl_r(v42, mul_r(eor_r(v62, (lo::<2, 4>(shr64(v58, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v24);
					if v43 {
						v70 = v23.wrapping_add(1u32);
						(v22, v23, v24) = (v42, v70, v67);
						continue 'l1;
					} else {
						v27 = v67;
						break 'b6;
					}
				} else {
					v27 = v24;
					break 'b6;
				}
			} else {
				v27 = v24;
				break 'b6;
			}
		}
		return eor_r(v27, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v27.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	}
}

/// `probe_cmp`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib6545e7525839dfd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: i32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v22: u64;
	let mut v28: R<4>;
	let mut v29: i64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v49: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19, v20) = (v1, 0u32, splat(v12 as u32), v7);
			'l3: loop {
				v22 = (((base_on(&v17, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
				v28 = i44e643b17bd4521f(cx, fp.wrapping_add(4608), v17, a1, a2, ((((v22.wrapping_shr(((4u32.wrapping_mul(v18) as u64)) as u32) as u32)) & 15u32)));
				v29 = i3cd7e2ab2c26ab51(cx, fp.wrapping_add(4608), v17, a0, v18);
				v31 = ne64(v28, splat64(v29 as u64));
				v32 = and_r(v17, v31);
				v34 = lt64s(v28, splat64(v29 as u64));
				v35 = bic_r(v32, v34);
				v37 = bsl_r(v32, bsl_r(v35, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v19);
				v38 = orr_r(v20, v32);
				v39 = bic_r(v17, v38);
				v40 = any(&v39);
				if v40 {
					v49 = v18.wrapping_add(1u32);
					if v40 {
						if ((v49 < a3)) {
							(v17, v18, v19, v20) = (v39, v49, v37, v38);
							continue 'l3;
						} else {
							(v42, v43) = (v38, v37);
							break 'b4;
						}
					} else {
						(v42, v43) = (v38, v37);
						break 'b4;
					}
				} else {
					(v42, v43) = (v38, v37);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v7, splat(v12 as u32));
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return bsl_r(v44, splat((0i64 as i32) as u32), v43);
}

/// `wv_xdoc`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib654b25a740d184b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u32;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: u64;
	let mut v38: u64;
	let mut v45: R<2>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	v1 = k;
	v17 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
	v21 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
	v23 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
	v25 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v31 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v27 as u32), a1), splat(1u32 as u32))));
	v34 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v31), 1);
	v35 = fla((fp as u64).wrapping_add(10240), 184);
	v36 = fla((fp as u64).wrapping_add(16128), 184);
	v37 = (fp as u64).wrapping_add(16128);
	v38 = (fp as u64).wrapping_add(40960);
	if5d1c5db3e2feaeb(cx, fp.wrapping_add(22528), v1, a0, v19, v34, v21, v23, v37.wrapping_sub(v38));
	cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(16128), &v1, 184);
	v45 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v34), splat(0u32 as u32))));
	v48 = ldg_u64_o((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v1, v45), 1);
	v50 = iab74c82b74c01e8e(cx, fp.wrapping_add(22528), v1, splat64(v25 as u64), v35, v48, splat64(v17 as u64), a1, a2);
	return v50;
}

/// `po_holds`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib67148634b6b2502(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v11: bool;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v22: R<2>;
	let mut v48: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v11 = false;
	v12 = ic5ec5aaf8a144fc5(cx, fp.wrapping_add(12800), v3, a0, a1, a2);
	(v14, v15, v16, v17) = (v3, 0u32, splat(if v11 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(splat(v15 as u32), v12);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = fla((fp as u64).wrapping_add(12032), 8);
					{ let o = ld64n((fp as u64).wrapping_add(12032) as u64); st64n((fp as u64).wrapping_add(12032) as u64, bsl_w(v27, splat64((0i64 as i64) as u64), o)); }
					v33 = iece8f6b2681c14f8(cx, fp.wrapping_add(12800), v27, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v15, v31);
					v34 = ceq_r(v33, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v27, v35);
					v37 = ld64n((fp as u64).wrapping_add(12032) as u64);
					v40 = and_r(v34, eq64(v37, a3));
					v41 = and_r(v27, v40);
					v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v16);
					v43 = orr_r(v17, v41);
					v44 = bic_r(v27, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v15.wrapping_add(1u32);
						(v14, v15, v16, v17) = (v44, v48, v42, v43);
						continue 'l1;
					} else {
						(v20, v21) = (v43, v42);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v3, v20);
		return bsl_r(v22, splat(if false { u32::MAX } else { 0 }), v21);
	}
}

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib689e3736b39a599(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v16: R<2>;
	let mut v50: R<2>;
	let mut v60: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<4>;
	let mut v81: u64;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: u64;
	let mut v114: u32;
	let mut v115: bool;
	let mut v129: R<2>;
	let mut v126: u32;
	let mut v127: bool;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: u32;
	let mut v142: R<2>;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u64;
	let mut v143: R<2>;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v185: u64;
	let mut v186: u64;
	let mut v163: bool;
	let mut v165: u32;
	let mut v170: i64;
	let mut v171: u32;
	let mut v172: R<4>;
	let mut v175: R<4>;
	let mut v177: R<4>;
	let mut v179: R<4>;
	let mut v181: u64;
	let mut v182: u32;
	let mut v223: R<2>;
	let mut v224: u32;
	let mut v225: R<2>;
	let mut v233: R<2>;
	let mut v230: u32;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: u64;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v254: u64;
	let mut v256: u64;
	let mut v258: u64;
	let mut v260: u64;
	let mut v261: u32;
	let mut v266: u32;
	let mut v269: u32;
	let mut v210: u32;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v280: u32;
	let mut v213: u64;
	let mut v246: u32;
	let mut v272: u32;
	let mut v273: u32;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v292: R<2>;
	let mut v295: R<4>;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v322: u32;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: u32;
	let mut v308: u32;
	let mut v325: u32;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v310: u32;
	let mut v335: u32;
	let mut v337: u32;
	let mut v339: u64;
	let mut v340: u32;
	let mut v349: u32;
	let mut v347: u32;
	let mut v353: u32;
	let mut v356: u32;
	let mut v357: u64;
	let mut v358: u64;
	let mut v359: u64;
	let mut v361: u64;
	let mut v362: u32;
	let mut v363: u64;
	let mut v367: bool;
	let mut v371: u32;
	let mut v372: u32;
	let mut v378: u32;
	let mut v390: u64;
	let mut v392: u32;
	let mut v394: u32;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v613: u64;
	let mut v614: u64;
	let mut v412: R<2>;
	let mut v415: R<4>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: u64;
	let mut v438: u64;
	let mut v441: u64;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v450: R<2>;
	let mut v451: R<4>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v467: R<2>;
	let mut v468: u32;
	let mut v469: bool;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v498: R<4>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v477: u64;
	let mut v478: u64;
	let mut v479: u32;
	let mut v488: u32;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v524: R<2>;
	let mut v529: R<2>;
	let mut v532: R<2>;
	let mut v507: R<4>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<4>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v495: u32;
	let mut v533: R<4>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v605: u32;
	let mut v541: R<2>;
	let mut v542: u32;
	let mut v545: R<4>;
	let mut v547: u64;
	let mut v550: R<2>;
	let mut v551: bool;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v558: R<2>;
	let mut v562: bool;
	let mut v566: u32;
	let mut v574: u32;
	let mut v575: R<2>;
	let mut v576: u32;
	let mut v577: R<2>;
	let mut v579: R<4>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v594: u32;
	v16 = k;
	v50 = R([vdupq_n_u32(0); 2]);
	v60 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (fp as u64).wrapping_add(8704);
	v77 = (fp as u64).wrapping_add(46592);
	i9c8e94a77e689ade(cx, fp.wrapping_add(29696), v16, v76.wrapping_sub(v77));
	v80 = fla((fp as u64).wrapping_add(8704), 176);
	v81 = (l64(v80)[first(&v16) & 7] as u64);
	core::ptr::copy((v81 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v83 = ia215259217eebe44(cx, fp.wrapping_add(29696), v16, a29);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v87 = i6506bd37c82c5674(cx, fp.wrapping_add(29696), v16, v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v94 = a2.wrapping_add(((v83.wrapping_mul(v74) as u64)));
			v100 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v101 = a4.wrapping_add(v100);
			v102 = a5.wrapping_add(v100);
			v103 = a29.wrapping_sub(v87);
			v105 = ceq_r(a30, splat(0u32 as u32));
			v106 = and_r(v16, v105);
			v107 = any(&v106);
			if v107 {
				'b8: {
					v109 = a27.wrapping_add(0u64);
					v114 = (((v101.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v115 = (v103 >= v114);
					if v115 {
						v129 = splat(if v115 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v126 = (((v102.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v127 = (v126 != 0u32);
							if v127 {
								v142 = splat(if v127 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v138 = (((v102.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v140 = bsl_r(v106, splat(if ((v138 != 0u32)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
								v142 = v140;
								break 'b13;
							}
						}
						v143 = bsl_r(v106, v142, splat(if v115 { u32::MAX } else { 0 }));
						v129 = v143;
						break 'b8;
					}
				}
				v130 = v129;
				v131 = bic_r(v106, v130);
				v133 = (words2(bsl_r(v131, splat(0u32 as u32), splat(1u32 as u32)))[first(&v106) & 7] as u32);
				(((v109 as u64)) as *mut u32).write_unaligned(v133);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v119 = a27.wrapping_add(0u64);
		v120 = (((v119 as u64)) as *const u32).read_unaligned();
		v121 = (v120 != 0u32);
		if v121 {
			return ;
		} else {
			v147 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v148 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v16, v76, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v150 != 18446744073709551615u64)) {
				return ;
			} else {
				'b20: {
					v155 = (((v91.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v156 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v16, v76, v155);
					v158 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v159 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v16, v76, v158);
					if v107 {
						if v107 {
							v185 = v159.wrapping_add(328u64);
							v186 = (((v185 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v186 as u32)))) {
								v165 = 0u32;
								'l25: loop {
									'b32: {
										v170 = (((v159.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v165)) as u64))) as u64)) as *const i64).read_unaligned();
										v171 = (v170 as u32);
										v172 = fla((fp as u64).wrapping_add(30208), 16);
										zrob((fp as u64).wrapping_add(30208), &v106, 16);
										stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30208)).wrapping_add(j as u64 * 16)) as *mut u8);
										v175 = fla((fp as u64).wrapping_add(30212), 16);
										stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30212)).wrapping_add(j as u64 * 16)) as *mut u8);
										v177 = fla((fp as u64).wrapping_add(30216), 16);
										stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30216)).wrapping_add(j as u64 * 16)) as *mut u8);
										v179 = fla((fp as u64).wrapping_add(30220), 16);
										stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30220)).wrapping_add(j as u64 * 16)) as *mut u8);
										v181 = (l64(v172)[first(&v106) & 7] as u64);
										v182 = i566a1a07055cf406(cx, fp.wrapping_add(31232), v106, v156, v171, 0u32, v181);
										if ((v182 == 4294967295u32)) {
											break 'b32;
										} else {
											if v107 {
												(((v156.wrapping_add(((v182 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
												v201 = v156.wrapping_add(((v182.wrapping_add(8u32) as u64)));
												v202 = v156.wrapping_add(376u64);
												v203 = (((v202 as u64)) as *const u64).read_unaligned();
												(((v201 as u64)) as *mut u32).write_unaligned(((v203 as u32)));
												(((v202 as u64)) as *mut u64).write_unaligned(((v182 as u64)));
												break 'b32;
											} else {
												break 'b32;
											}
										}
									}
									if v107 {
										v210 = v165.wrapping_add(1u32);
										if v107 {
											v213 = (((v185 as u64)) as *const u64).read_unaligned();
											if ((v210 < ((v213 as u32)))) {
												v165 = v210;
												continue 'l25;
											} else {
												break 'b20;
											}
										} else {
											break 'b20;
										}
									} else {
										break 'b20;
									}
								}
							} else {
								break 'b20;
							}
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				}
				v163 = any(&v16);
				if v163 {
					'b31: {
						if v163 {
							(v223, v224, v225) = (v16, 0u32, v50);
							'l30: loop {
								'b41: {
									v230 = (((base_on(&v223, (v148.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v224)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v230 == 4294967295u32)) {
										v239 = orr_r(v225, v223);
										v242 = v239;
										break 'b41;
									} else {
										v242 = v225;
										break 'b41;
									}
								}
								v243 = bic_r(v223, v242);
								v244 = any(&v243);
								if v244 {
									v246 = v224.wrapping_add(1u32);
									if v244 {
										if ((v246 < 9u32)) {
											(v223, v224, v225) = (v243, v246, v242);
											continue 'l30;
										} else {
											v233 = v242;
											break 'b31;
										}
									} else {
										v233 = v242;
										break 'b31;
									}
								} else {
									v233 = v242;
									break 'b31;
								}
							}
						} else {
							v233 = v50;
							break 'b31;
						}
					}
					v234 = bic_r(v16, v233);
					v235 = any(&v234);
					if v235 {
						'b50: {
							v254 = (fp as u64).wrapping_add(29696);
							core::ptr::copy((v76 as u64) as *const u8, (v254 as u64) as *mut u8, 176);
							v256 = (((v94 as u64)) as *const u64).read_unaligned();
							v258 = if4d177b29973b08b(cx, fp.wrapping_add(36352), v234, v254, ((v256 as u32)));
							v260 = (((v258.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v261 = (v260 as u32);
							v266 = (((v148.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v261)) as u64))) as u64)) as *const u32).read_unaligned();
							v269 = 32u32.wrapping_add(((43u32 & ((!7u32)))));
							if v235 {
								if ((0u32 < v261)) {
									(v272, v273) = (0u32, 0u32);
									'l55: loop {
										'b63: {
											v274 = add_r(splat(v272 as u32), a30);
											v275 = clt_r(v274, splat(v261 as u32));
											v276 = v275;
											v277 = and_r(v234, v276);
											v278 = any(&v277);
											if v278 {
												v292 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v274), splat(0u32 as u32))));
												v295 = ld_u64((0u64.wrapping_add((v258 as u64))) as *const u8, ix_on(v277, v292), 1);
												v298 = ieb088fa89f8a8a86(cx, fp.wrapping_add(29696), v277, v156, (lo::<2, 4>(v295)));
												v300 = bsl_r(v277, ceq_r(v298, splat(4294967295u32 as u32)), v275);
												v303 = v300;
												break 'b63;
											} else {
												v303 = v275;
												break 'b63;
											}
										}
										v304 = v303;
										v305 = bic_r(v234, v304);
										v307 = i461b9ce87551112e(cx, fp.wrapping_add(29696), v234, bsl_r(v305, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
										v308 = v273.wrapping_add(v307);
										if v235 {
											v310 = v272.wrapping_add(a31);
											if v235 {
												if ((v310 < v261)) {
													(v272, v273) = (v310, v308);
													continue 'l55;
												} else {
													v280 = v308;
													break 'b50;
												}
											} else {
												v280 = v308;
												break 'b50;
											}
										} else {
											v280 = v308;
											break 'b50;
										}
									}
								} else {
									v280 = 0u32;
									break 'b50;
								}
							} else {
								v280 = 0u32;
								break 'b50;
							}
						}
						'b62: {
							v281 = and_r(v234, v105);
							v282 = any(&v281);
							if v282 {
								(((v119 as u64)) as *mut u32).write_unaligned(v280);
								break 'b62;
							} else {
								break 'b62;
							}
						}
						'b68: {
							v322 = (((v119 as u64)) as *const u32).read_unaligned();
							if v282 {
								v325 = i5524bd7429f976f6(cx, fp.wrapping_add(29696), v281, v156, v322);
								v326 = bsl_r(v281, splat(v325 as u32), splat(0u32 as u32));
								v329 = v326;
								break 'b68;
							} else {
								v329 = splat(0u32 as u32);
								break 'b68;
							}
						}
						'b75: {
							if v282 {
								(((v119 as u64)) as *mut u32).write_unaligned((words2(v329)[last(&v281)] as u32));
								break 'b75;
							} else {
								break 'b75;
							}
						}
						'b78: {
							v335 = (((v119 as u64)) as *const u32).read_unaligned();
							v337 = ibec33a6a7cf1b580(cx, fp.wrapping_add(29696), v234, v156, v322);
							v339 = (((v156.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
							v340 = (v339 as u32);
							if ((v340 == 0u32)) {
								v349 = 0u32;
								break 'b78;
							} else {
								v347 = (((v156.wrapping_add(((v340.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v349 = v347;
								break 'b78;
							}
						}
						'b81: {
							if ((v337 != v349)) {
								v353 = 32u32.wrapping_add(4u32.wrapping_mul(v337));
								v356 = v353;
								break 'b81;
							} else {
								v356 = 0u32;
								break 'b81;
							}
						}
						'b84: {
							v357 = v156.wrapping_add(352u64);
							v358 = (((v357 as u64)) as *const u64).read_unaligned();
							v359 = 384u64.wrapping_add(v358);
							v361 = v359.wrapping_add(((v356 as u64)));
							v362 = v322.wrapping_sub(v335);
							v363 = (v362 as u64);
							v367 = i82b155760a7a5560(cx, fp.wrapping_add(29696), v234, v102, 13u32, v361.wrapping_add(v363.wrapping_mul(((v269 as u64)))));
							if v367 {
								v371 = 1u32;
								break 'b84;
							} else {
								v371 = 0u32;
								break 'b84;
							}
						}
						'b87: {
							v372 = idae94c1b3613e8b3(cx, fp.wrapping_add(29696), v234, v371, a30, a31, a27);
							if v282 {
								(((v119 as u64)) as *mut u32).write_unaligned(v372);
								break 'b87;
							} else {
								break 'b87;
							}
						}
						v378 = (((v119 as u64)) as *const u32).read_unaligned();
						if ((v378 == 0u32)) {
							return ;
						} else {
							if v235 {
								'b94: {
									if ((v356 != 0u32)) {
										i6045171d28e64f0b(cx, fp.wrapping_add(29696), v234, v156, v337, a30, a31);
										break 'b94;
									} else {
										break 'b94;
									}
								}
								'b99: {
									v390 = (((v357 as u64)) as *const u64).read_unaligned();
									v392 = 384u32.wrapping_add(((v390 as u32)));
									if v235 {
										if ((0u32 < v261)) {
											(v394, v395, v396) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
											'l100: loop {
												'b107: {
													v397 = add_r(splat(v394 as u32), a30);
													v398 = clt_r(v397, splat(v261 as u32));
													v399 = v398;
													v400 = and_r(v234, v399);
													v401 = any(&v400);
													if v401 {
														v412 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v397), splat(0u32 as u32))));
														v415 = ld_u64((0u64.wrapping_add((v258 as u64))) as *const u8, ix_on(v400, v412), 1);
														v418 = bsl_r(v400, (lo::<2, 4>(v415)), splat(0u32 as u32));
														v419 = ieb088fa89f8a8a86(cx, fp.wrapping_add(29696), v400, v156, v418);
														v420 = bsl_r(v400, v419, splat(4294967295u32 as u32));
														v422 = add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), v397));
														v425 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v400, v422), 1);
														v426 = bsl_r(v400, v425, splat(0u32 as u32));
														(v429, v430, v431) = (v420, v426, v418);
														break 'b107;
													} else {
														(v429, v430, v431) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b107;
													}
												}
												'b110: {
													v434 = and_r(v398, ceq_r(v429, splat(4294967295u32 as u32)));
													v435 = bic_r(v234, v434);
													v436 = bsl_r(v435, splat(0u32 as u32), splat(1u32 as u32));
													v437 = (fp as u64).wrapping_add(26624);
													v438 = (fp as u64).wrapping_add(32768);
													i3781a9c4516f6cdc(cx, fp.wrapping_add(29696), v234, v436, a30, a31, a27, v437.wrapping_sub(v438));
													v441 = (fp as u64).wrapping_add(27136);
													i3781a9c4516f6cdc(cx, fp.wrapping_add(29696), v234, v430, a30, a31, a27, v441.wrapping_sub(v438));
													v445 = clt_r(v395, splat(v335 as u32));
													v446 = and_r(v234, v445);
													v447 = bic_r(v234, v445);
													v448 = any(&v446);
													if v448 {
														v450 = sub_r(splat(v335 as u32), v395);
														v451 = fla((fp as u64).wrapping_add(26628), 8);
														v452 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v454 = clt_r(v450, v452);
														v455 = bic_r(v446, v454);
														v456 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v457 = bsl_r(v455, v456, v450);
														v460 = v457;
														break 'b110;
													} else {
														v460 = splat(v60 as u32);
														break 'b110;
													}
												}
												'b114: {
													v461 = bsl_r(v447, splat(0u32 as u32), v460);
													if v282 {
														(v467, v468) = (v281, 0u32);
														'l113: loop {
															v469 = any(&v467);
															if v469 {
																v472 = clt_r(splat(v468 as u32), v461);
																v473 = and_r(v467, v472);
																v474 = any(&v473);
																if v474 {
																	v477 = v156.wrapping_add(376u64);
																	v478 = (((v477 as u64)) as *const u64).read_unaligned();
																	v479 = (v478 as u32);
																	(((a28.wrapping_add((((1u32.wrapping_add(v468) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v479);
																	v488 = (((v156.wrapping_add(((v479.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(((v477 as u64)) as *mut u64).write_unaligned(((v488 as u64)));
																	v491 = bic_r(v473, v233);
																	v492 = any(&v491);
																	if v492 {
																		v495 = v468.wrapping_add(1u32);
																		(v467, v468) = (v491, v495);
																		continue 'l113;
																	} else {
																		break 'b114;
																	}
																} else {
																	break 'b114;
																}
															} else {
																break 'b114;
															}
														}
													} else {
														break 'b114;
													}
												}
												'b123: {
													if v401 {
														'b126: {
															v498 = fla((fp as u64).wrapping_add(26624), 8);
															v499 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v500 = add_r(v395, v499);
															v502 = cne_r(v429, splat(4294967295u32 as u32));
															v503 = bic_r(v400, v502);
															v504 = any(&v503);
															if v504 {
																v516 = clt_r(v500, splat(v335 as u32));
																v517 = and_r(v503, v516);
																v518 = bic_r(v503, v516);
																v519 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
																v520 = add_r(splat(1u32 as u32), v519);
																v524 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a28 as u64))) as *const u32, v520.0[r], v517.0[r]); r += 1; } R(_o) };
																v529 = bsl_r(v503, bsl_r(v518, add_r(splat(v392 as u32), mul_r(sub_r(v500, splat(v335 as u32)), splat(v269 as u32))), v524), v429);
																v532 = v529;
																break 'b126;
															} else {
																v532 = v429;
																break 'b126;
															}
														}
														'b134: {
															v533 = fla((fp as u64).wrapping_add(27136), 8);
															v534 = ld_u32(((fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v535 = add_r(v396, v534);
															v536 = add_r(v532, splat(4u32 as u32));
															{ let i = words2(v536); stj_u32(v400, splat(0u32 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v401 {
																(v541, v542) = (v400, 0u32);
																'l133: loop {
																	v545 = add64(add64(splat64(v156 as u64), cat_w(v532, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
																	v547 = (2u32.wrapping_mul(v542) as u64);
																	{ let i = words2(v532); stj_u16(v541, splat(0u16 as u32), |j| ((0u64.wrapping_add((v156 as u64)).wrapping_add(8u64).wrapping_add((v547 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v550 = bic_r(v541, v233);
																	v551 = any(&v550);
																	if v551 {
																		v566 = v542.wrapping_add(1u32);
																		if v551 {
																			if ((v566 < 4u32)) {
																				(v541, v542) = (v550, v566);
																				continue 'l133;
																			} else {
																				break 'b134;
																			}
																		} else {
																			break 'b134;
																		}
																	} else {
																		break 'b134;
																	}
																}
															} else {
																break 'b134;
															}
														}
														'b144: {
															v553 = bic_r(v400, v233);
															v554 = add_r(v532, splat(24u32 as u32));
															{ let i = words2(v554); stj_u32(v553, splat(9u32 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v558 = add_r(v532, splat(28u32 as u32));
															{ let i = words2(v558); stj_u32(v553, splat(0u32 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v562 = any(&v553);
															if v562 {
																v574 = 0u32;
																'l143: loop {
																	v575 = add_r(v532, splat(32u32 as u32));
																	v576 = 4u32.wrapping_mul(v574);
																	v577 = add_r(v575, splat(v576 as u32));
																	v579 = add64(splat64(v156 as u64), cat_w(v577, R([vdupq_n_u32(0); 2])));
																	v581 = i4c31e512dde94bf3(cx, fp.wrapping_add(29696), v553, v148, v261, v266, add_r(v535, v430), v574);
																	v582 = i4c31e512dde94bf3(cx, fp.wrapping_add(29696), v553, v148, v261, v266, v535, v574);
																	{ let i = words2(v577); stj_u32(v553, sub_r(v581, v582), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v562 {
																		v594 = v574.wrapping_add(1u32);
																		if v562 {
																			if ((v594 < 9u32)) {
																				v574 = v594;
																				continue 'l143;
																			} else {
																				break 'b144;
																			}
																		} else {
																			break 'b144;
																		}
																	} else {
																		break 'b144;
																	}
																}
															} else {
																break 'b144;
															}
														}
														{ let i = words2(v532); stj_u32(v553, v431, |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v589 = and_r(v553, v434);
														v590 = any(&v589);
														if v590 {
															if20dfb64cdc02143(cx, fp.wrapping_add(29696), v589, v156, v532);
															break 'b123;
														} else {
															break 'b123;
														}
													} else {
														break 'b123;
													}
												}
												v507 = fla((fp as u64).wrapping_add(26628), 8);
												v508 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
												v509 = add_r(v395, v508);
												v510 = fla((fp as u64).wrapping_add(27140), 8);
												v511 = ld_u32(((fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
												v512 = add_r(v396, v511);
												if v235 {
													v605 = v394.wrapping_add(a31);
													if v235 {
														if ((v605 < v261)) {
															(v394, v395, v396) = (v605, v509, v512);
															continue 'l100;
														} else {
															break 'b99;
														}
													} else {
														break 'b99;
													}
												} else {
													break 'b99;
												}
											}
										} else {
											break 'b99;
										}
									} else {
										break 'b99;
									}
								}
								if v282 {
									v613 = v156.wrapping_add(368u64);
									v614 = (((v613 as u64)) as *const u64).read_unaligned();
									(((v613 as u64)) as *mut u64).write_unaligned(v614.wrapping_add(((v322 as u64))));
									if ((v322 > v335)) {
										(((v357 as u64)) as *mut u64).write_unaligned(((v392.wrapping_add(v362.wrapping_mul(v269)).wrapping_sub(384u32) as u64)));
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
					} else {
						return ;
					}
				} else {
					return ;
				}
			}
		}
	}
}

/// `text_ascii`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib69c444c51d17979(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v22: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v54: R<2>;
	'b4: {
		v0 = k;
		v9 = cge_r(a1, a2);
		v10 = and_r(v0, v9);
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v14 = sub_r(a2, a1);
			v16 = clt_r(splat(a3 as u32), v14);
			v17 = bic_r(v11, v16);
			v19 = add_r(a1, bsl_r(v17, v14, splat(a3 as u32)));
			(v24, v25, v26, v27) = (v11, a1, a1, v10);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(v25, v19);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v43 = lda_u8(add64(a0, cat_w(v25, R([vdupq_n_u32(0); 2]))), v37);
							v46 = cge_r(v43, splat(128u32 as u32));
							v47 = and_r(v37, v46);
							v48 = bsl_r(v47, splat(4294967295u32 as u32), v26);
							v49 = orr_r(v27, v47);
							v50 = bic_r(v37, v49);
							v51 = any(&v50);
							if v51 {
								v54 = add_r(v25, splat(1u32 as u32));
								(v24, v25, v26, v27) = (v50, v54, v48, v49);
								continue 'l3;
							} else {
								(v30, v31) = (v49, v48);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v11, v30);
				v33 = bsl_r(v32, v19, v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v22 = a1;
			break 'b4;
		}
	}
	return v22;
}

/// `text_same`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib6a43fa0e54f340f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v14: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v44: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v14 = false;
	v15 = fla((fp as u64).wrapping_add(1536), 40);
	v16 = fla((fp as u64).wrapping_add(8448), 40);
	cpy(at((fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v1, 24);
	v19 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v1);
	v20 = fla((fp as u64).wrapping_add(9728), 40);
	v21 = add64(v20, splat64(0u64 as u64));
	v22 = add64(v16, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v1, 24);
	v24 = add64(v20, splat64(24u64 as u64));
	stj_u32(v1, v19, |j| (((fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v26 = add64(v20, splat64(28u64 as u64));
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v28 = add64(v20, splat64(32u64 as u64));
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v30 = add64(v20, splat64(36u64 as u64));
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v32 = fla((fp as u64).wrapping_add(2816), 4);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(9728), &v1, 40);
	v35 = fla((fp as u64).wrapping_add(4096), 40);
	cpy(at((fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v38 = lda_u32_o(add64(a1, splat64(8u64 as u64)), v1);
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v1, 24);
	stj_u32(v1, v38, |j| (((fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v44 = fla((fp as u64).wrapping_add(5376), 4);
	cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(9728), &v1, 40);
	(v48, v49, v50) = (v1, splat(if v14 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v51 = ia2419e39a47c747b(cx, fp.wrapping_add(7680), v48, v15);
		v52 = ia2419e39a47c747b(cx, fp.wrapping_add(7680), v48, v35);
		v54 = cne_r(v51, v52);
		v55 = and_r(v48, v54);
		v56 = bsl_r(v55, splat(if false { u32::MAX } else { 0 }), v49);
		v57 = orr_r(v50, v55);
		v58 = bic_r(v48, v57);
		v60 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v51.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
		v61 = and_r(v58, v60);
		v63 = bsl_r(v61, ceq_r(v51, splat((-1i64 as i32) as u32)), v56);
		v64 = orr_r(v57, v61);
		v65 = bic_r(v48, v64);
		v66 = any(&v65);
		if v66 {
			(v48, v49, v50) = (v65, v63, v64);
			continue 'l1;
		} else {
			return v63;
		}
	}
}

/// `ch_rangeable`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib6a95c2c99f09a6b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v28: bool;
	let mut v26: bool;
	let mut v31: bool;
	let mut v34: bool;
	let mut v38: bool;
	let mut v41: bool;
	let mut v45: bool;
	let mut v48: bool;
	let mut v51: bool;
	let mut v54: bool;
	let mut v56: u32;
	let mut v57: bool;
	let mut v60: bool;
	'b3: {
		v0 = k;
		v14 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((a1.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (v14 == 2u32);
		if v23 {
			v28 = v23;
			break 'b3;
		} else {
			v26 = (v14 == 1u32);
			v28 = v26;
			break 'b3;
		}
	}
	'b6: {
		if v28 {
			v31 = (((v18 & 255u32)) == 255u32);
			v34 = v31;
			break 'b6;
		} else {
			v34 = v28;
			break 'b6;
		}
	}
	'b9: {
		if v34 {
			v38 = (((v18.wrapping_shr(8u32 as u32) & 255u32)) != 2u32);
			v41 = v38;
			break 'b9;
		} else {
			v41 = v34;
			break 'b9;
		}
	}
	'b12: {
		if v41 {
			v45 = (((v18.wrapping_shr(16u32 as u32) & 1u32)) == 0u32);
			v48 = v45;
			break 'b12;
		} else {
			v48 = v41;
			break 'b12;
		}
	}
	'b15: {
		if v48 {
			v51 = (((v18 & 536870912u32)) == 0u32);
			v54 = v51;
			break 'b15;
		} else {
			v54 = v48;
			break 'b15;
		}
	}
	'b18: {
		if v54 {
			v56 = (v22.count_ones() as u32);
			v57 = (v56 <= 2u32);
			v60 = v57;
			break 'b18;
		} else {
			v60 = v54;
			break 'b18;
		}
	}
	return v60;
}

/// `wave_gate_lowest_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib6e0e3cde2219269(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: bool;
	let mut v20: u32;
	let mut v21: bool;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: bool;
	let mut v32: u32;
	let mut v33: bool;
	let mut v37: bool;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = if4d177b29973b08b(cx, fp.wrapping_add(8704), v4, a0, v13);
		v16 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v17 = (v16 != 0u32);
		if v17 {
			v20 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v21 = (v20 == 0u32);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v17;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v27 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 == 1u32);
			v31 = v28;
			break 'b6;
		} else {
			v31 = v24;
			break 'b6;
		}
	}
	'b9: {
		v32 = (((a2 as u64)) as *const u32).read_unaligned();
		v33 = (v32 == 4u32);
		if v33 {
			v37 = v31;
			break 'b9;
		} else {
			v37 = v33;
			break 'b9;
		}
	}
	'b12: {
		if v37 {
			v40 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v43 = v40;
			break 'b12;
		} else {
			v43 = 0u32;
			break 'b12;
		}
	}
	return v43;
}

/// `chains_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib7185e64d001c202(cx: Cx) {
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
	i6604454f862e9280(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wn_claim`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib71ad82b3eb4ed86(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: u64, a4: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v149: R<4>;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: R<4>;
	let mut v7: R<2>;
	let mut v15: u32;
	let mut v23: bool;
	let mut v27: u32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v55: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v101: bool;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v146: u32;
	let mut v113: R<2>;
	let mut v117: R<4>;
	let mut v119: u64;
	let mut v154: u64;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v127: u32;
	let mut v132: u32;
	let mut v135: R<2>;
	let mut v139: u32;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	'b3: {
		v1 = k;
		v149 = fla((fp as u64).wrapping_add(0), 4);
		v150 = (fp as u64).wrapping_add(0);
		v151 = a3.wrapping_sub(v150);
		v152 = add64(v149, splat64(v151 as u64));
		v7 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v23 = (a1 == 0u32);
		if v23 {
			v27 = 4u32;
			break 'b3;
		} else {
			v27 = 16u32;
			break 'b3;
		}
	}
	'b6: {
		v31 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(v27) as u64)) as u64)), v1);
		v32 = sub_r(v31, splat(1u32 as u32));
		if v23 {
			v36 = 28u32;
			break 'b6;
		} else {
			v36 = 32u32;
			break 'b6;
		}
	}
	v40 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(v36) as u64)) as u64)), v1);
	v41 = add_r(splat(384u32 as u32), v40);
	v42 = ib551af4794f6bb14(cx, fp.wrapping_add(4096), v1, a0, a1);
	v43 = i349e95c4f7aa6be7(cx, fp.wrapping_add(4096), v1, a2, a3, a4);
	v44 = and_r(v43, v32);
	(v46, v47, v48, v49, v50) = (v1, 0u32, v44, v7, splat(v15 as u32));
	'l7: loop {
		'b12: {
			v51 = any(&v46);
			if v51 {
				v59 = cle_r(splat(v47 as u32), v32);
				v60 = and_r(v46, v59);
				v61 = any(&v60);
				if v61 {
					'b15: {
						v65 = add_r(v41, mul_r(v48, v42));
						v67 = add64(a0, cat_w(v65, R([vdupq_n_u32(0); 2])));
						v68 = { let mut b = bits(&v60); let mut o = [0; 8]; if b != 0 { let a = l64(v67);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
						v69 = ceq_r(v68, splat(0u32 as u32));
						v70 = v69;
						v71 = and_r(v60, v70);
						v72 = any(&v71);
						if v72 {
							v75 = { let mut b = bits(&v71); let mut o = [0; 8]; if b != 0 { let a = l64(v67); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
							v77 = bsl_r(v71, ceq_r(v75, splat(0u32 as u32)), v69);
							v80 = v77;
							break 'b15;
						} else {
							v80 = v69;
							break 'b15;
						}
					}
					'b19: {
						v81 = v80;
						v82 = and_r(v60, v81);
						v83 = any(&v82);
						if v83 {
							sta_u32(add64(a0, cat_w(add_r(v65, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v82, a2);
							(v99, v100) = (v82, 0u32);
							'l18: loop {
								'b26: {
									v101 = any(&v99);
									if v101 {
										v108 = clt_r(splat(v100 as u32), a4);
										v109 = and_r(v99, v108);
										v110 = any(&v109);
										if v110 {
											v113 = add_r(v65, splat(8u32 as u32));
											v117 = add64(a0, cat_w(add_r(v113, splat(8u32.wrapping_mul(v100) as u32)), R([vdupq_n_u32(0); 2])));
											v119 = ((v100 as u64)).wrapping_mul(8u64);
											v154 = v119.wrapping_shl(5u64 as u32);
											v121 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v151 as u64)).wrapping_add((v154 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v151 as u64)).wrapping_add((v154 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											sta_u64(v117, v109, v121);
											v123 = bic_r(v109, v49);
											v124 = any(&v123);
											if v124 {
												v127 = v100.wrapping_add(1u32);
												(v99, v100) = (v123, v127);
												continue 'l18;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
								'b31: {
									v103 = bic_r(v82, v49);
									{ let mut b = bits(&v103); if b != 0 { let a = l64(v67); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed); } } }
									v105 = add64(a0, splat64(384u64 as u64));
									if v23 {
										v132 = 8u32;
										break 'b31;
									} else {
										v132 = 20u32;
										break 'b31;
									}
								}
								'b34: {
									{ let mut b = bits(&v103); if b != 0 { let a = l64(add64(v105, splat64(((v132 as u64)) as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
									if v23 {
										v139 = 12u32;
										break 'b34;
									} else {
										v139 = 24u32;
										break 'b34;
									}
								}
								{ let mut b = bits(&v103); if b != 0 { let a = l64(add64(v105, splat64(((v139 as u64)) as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
								v143 = bsl_r(v103, v65, v50);
								v144 = orr_r(v49, v103);
								(v91, v92) = (v144, v143);
								break 'b19;
							}
						} else {
							(v91, v92) = (v49, v50);
							break 'b19;
						}
					}
					v93 = bic_r(v60, v91);
					v96 = bsl_r(v93, and_r(add_r(v48, splat(1u32 as u32)), v32), v48);
					v97 = any(&v93);
					if v97 {
						v146 = v47.wrapping_add(1u32);
						(v46, v47, v48, v49, v50) = (v93, v146, v96, v91, v92);
						continue 'l7;
					} else {
						(v53, v54) = (v91, v92);
						break 'b12;
					}
				} else {
					(v53, v54) = (v49, v50);
					break 'b12;
				}
			} else {
				(v53, v54) = (v49, v50);
				break 'b12;
			}
		}
		v55 = bic_r(v1, v53);
		return bsl_r(v55, splat(4294967295u32 as u32), v54);
	}
}

/// `clif_f16_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib72c0257d2d69920(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<4>;
	let mut v25: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v37: u32;
	'b3: {
		v0 = k;
		v9 = ibee258c25cccd63c(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
		v10 = (words2(v9)[first(&v0) & 7] as u32);
		v14 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v10 < v15)) {
			v20 = v10;
			break 'b3;
		} else {
			v20 = v15;
			break 'b3;
		}
	}
	'b6: {
		v21 = ibee258c25cccd63c(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
		v22 = (words2(v21)[first(&v0) & 7] as u32);
		v23 = iec9cd846c58d9fbf(cx, fp.wrapping_add(5120), v0, a0, a1, a2, 2u32, a3);
		v25 = (words2((lo::<2, 4>(v23)))[first(&v0) & 7] as u32);
		v26 = v22.wrapping_add(v25);
		if ((v26 < v20)) {
			v31 = v20;
			break 'b6;
		} else {
			v31 = v26;
			break 'b6;
		}
	}
	'b9: {
		v32 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v31 < v32)) {
			v37 = v31;
			break 'b9;
		} else {
			v37 = v32;
			break 'b9;
		}
	}
	return v37;
}

/// `uglycl_gate_run`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib75fdde94c2a2724(cx: Cx) {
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
	ic1b1de64edc404b6(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_ent_next`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib770d676fbd796e7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v27: R<4>;
	v3 = k;
	v11 = sub_r(a1, splat(1u32 as u32));
	v13 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
	v15 = 384u32.wrapping_add(16u32.wrapping_mul(v13));
	v17 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v18 = 8u32.wrapping_mul(v17);
	v20 = add_r(splat(v15 as u32), mul_r(splat(v18 as u32), v11));
	v24 = add_r(v20, mul_r(splat(8u32 as u32), add_r(add_r(a2, splat(1u32 as u32)), splat(0u32 as u32))));
	v27 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v24), 1);
	return (lo::<2, 4>(v27));
}

/// `delta_runs_shape_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib780295b9106046b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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
}

/// `wv_xval`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib79b2dacd2ff5399(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: R<4>;
	let mut v37: R<4>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v35: i64;
	'b3: {
		v1 = k;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v14 = (((v11.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 2u32)) {
			v20 = (((v11.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = i74f70ccc22f02e0e(cx, fp.wrapping_add(10752), v1, a0, splat(a1 as u32), splat(v20 as u32));
			v37 = v21;
			break 'b3;
		} else {
			v26 = (((v11.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = (v26 as u64);
			v31 = (((v11.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = (((v27 | (((v31 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v37 = splat64(v35 as u64);
			break 'b3;
		}
	}
	return v37;
}

/// `phase_pstarts`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib7b541cb67273741(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a2));
		v14 = add64(splat64(v8 as u64), cat_w(v12, R([vdupq_n_u32(0); 2])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ia6a856efed77efb5(cx, fp.wrapping_add(9728), v17, a0, a1, a2);
			v22 = ia6a856efed77efb5(cx, fp.wrapping_add(9728), v17, a0, a1, sub_r(a2, splat(1u32 as u32)));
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
	stg_u32_o((0u64.wrapping_add((v8 as u64))) as *mut u8, v12, 1, v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)));
	return ;
}

/// `merge_digests_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib855990929e9b578(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i594ed543f85dcf7b(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `po_waits`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib85be81117dbe0b4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v35: R<2>;
	let mut v41: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v76: R<2>;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v80: bool;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v118: u32;
	let mut v90: R<2>;
	let mut v91: u64;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v115: u32;
	'b4: {
		v4 = k;
		v16 = i2b9673a429ed4da8(cx, fp.wrapping_add(13824), v4, a0, a1, a2);
		v17 = lda_u64(a1, v4);
		v18 = add64(a1, splat64(72u64 as u64));
		v19 = i4acf0664672a4745(cx, fp.wrapping_add(13824), v4, a0, v17, v18, v16);
		v21 = ceq_r(v19, R([vdupq_n_u32(0); 2]));
		v22 = and_r(v4, v21);
		v23 = bic_r(v4, v22);
		v24 = any(&v23);
		if v24 {
			v26 = lda_u64(a1, v23);
			v27 = i11b411027c17c0e0(cx, fp.wrapping_add(13824), v23, a0, v26, v18, v16);
			v28 = lda_u64(a1, v23);
			v32 = lda_u32_o(add64(v28, cat_w(add_r(v27, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v23);
			(v37, v38, v39, v40) = (v23, 0u32, v22, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v41 = any(&v37);
					if v41 {
						v49 = clt_r(splat(v38 as u32), v32);
						v50 = and_r(v37, v49);
						v51 = any(&v50);
						if v51 {
							'b13: {
								v54 = lda_u64(a1, v50);
								v55 = add_r(v27, splat(56u32 as u32));
								v60 = lda_u64(add64(v54, cat_w(add_r(v55, splat(8u32.wrapping_mul(v38) as u32)), R([vdupq_n_u32(0); 2]))), v50);
								v61 = ie09a9eb9b7efb7ca(cx, fp.wrapping_add(13824), v50, a0, a1, v60, a3);
								v62 = v61;
								v63 = and_r(v50, v62);
								v64 = bic_r(v50, v63);
								v65 = bic_r(v64, v39);
								v66 = any(&v65);
								if v66 {
									(v76, v77, v78, v79) = (v65, 0u32, v40, v39);
									'l12: loop {
										v80 = any(&v76);
										if v80 {
											v83 = lda_u32(add64(a1, splat64(52u64 as u64)), v76);
											v85 = clt_r(splat(v77 as u32), v83);
											v86 = and_r(v76, v85);
											v87 = any(&v86);
											if v87 {
												'b22: {
													v90 = cne_r(splat(v77 as u32), a2);
													v91 = (v77 as u64);
													v95 = and_r(v90, eq64(and_r(shr64(a3, (v91 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
													v96 = v95;
													v97 = and_r(v86, v96);
													v98 = any(&v97);
													if v98 {
														v101 = lda_u64(a1, v97);
														v102 = i2b9673a429ed4da8(cx, fp.wrapping_add(13824), v97, a0, a1, splat(v77 as u32));
														v103 = iaae5b86f3b74efc6(cx, fp.wrapping_add(13824), v97, a0, v101, v18, v102, v60);
														v104 = bsl_r(v97, v103, v95);
														v107 = v104;
														break 'b22;
													} else {
														v107 = v95;
														break 'b22;
													}
												}
												v108 = v107;
												v109 = and_r(v86, v108);
												v110 = bsl_r(v109, splat(if true { u32::MAX } else { 0 }), v78);
												v111 = orr_r(v79, v109);
												v112 = bic_r(v86, v111);
												v113 = any(&v112);
												if v113 {
													v115 = v77.wrapping_add(1u32);
													(v76, v77, v78, v79) = (v112, v115, v110, v111);
													continue 'l12;
												} else {
													(v71, v72) = (v111, v110);
													break 'b13;
												}
											} else {
												(v71, v72) = (v79, v78);
												break 'b13;
											}
										} else {
											(v71, v72) = (v79, v78);
											break 'b13;
										}
									}
								} else {
									(v71, v72) = (v39, v40);
									break 'b13;
								}
							}
							v73 = bic_r(v50, v71);
							v74 = any(&v73);
							if v74 {
								v118 = v38.wrapping_add(1u32);
								(v37, v38, v39, v40) = (v73, v118, v71, v72);
								continue 'l3;
							} else {
								(v43, v44) = (v71, v72);
								break 'b9;
							}
						} else {
							(v43, v44) = (v39, v40);
							break 'b9;
						}
					} else {
						(v43, v44) = (v39, v40);
						break 'b9;
					}
				}
				v45 = bic_r(v23, v43);
				v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v44);
				v35 = v46;
				break 'b4;
			}
		} else {
			v35 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v35;
}

/// `merge_sketch`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib8606028548f3c96(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i73c3e4d4801ce8a2(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `delta_start`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib86c589e068acd62(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v7: R<2>;
	let mut v11: R<2>;
	let mut v17: u32;
	let mut v18: bool;
	let mut v39: bool;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v33: u32;
	let mut v25: u64;
	let mut v27: u32;
	let mut v34: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v53: R<2>;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: u32;
	let mut v79: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: bool;
	let mut v82: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v86: bool;
	let mut v89: bool;
	let mut v76: u32;
	'b3: {
		v7 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v18 = (a1 != 4294967295u32);
		if v18 {
			v39 = true;
			break 'b3;
		} else {
			v39 = v18;
			break 'b3;
		}
	}
	'b7: {
		if v39 {
			(v20, v21, v22, v23, v24) = (a1, 0u32, v11, 0u32, v17);
			'l6: loop {
				'b10: {
					v25 = if4d177b29973b08b(cx, fp.wrapping_add(7680), v7, a0, v20);
					v27 = (((v25.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
					if ((!((v27 == 810440018u32)))) {
						v43 = ie2f227ac5a57882d(cx, fp.wrapping_add(7680), v7, v25);
						v44 = v21.wrapping_add(v43);
						v45 = orr_r(v22, v7);
						(v53, v54, v55, v56) = (v45, v20, v21, v44);
						break 'b10;
					} else {
						'b15: {
							v48 = (((v25.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
							v50 = (((v25.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							if ((v48 < v50)) {
								v62 = v48;
								break 'b15;
							} else {
								v62 = v50;
								break 'b15;
							}
						}
						'b22: {
							v63 = v21.wrapping_add(v62);
							v65 = (((v25.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v66 = (v65 == 809911634u32);
							if v66 {
								v69 = (((v25.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
								v70 = (v69 > 0u32);
								v73 = v70;
								break 'b22;
							} else {
								v73 = v66;
								break 'b22;
							}
						}
						if v73 {
							v76 = (((v25.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							(v53, v54, v55, v56) = (v22, v76, v63, v24);
							break 'b10;
						} else {
							(v53, v54, v55, v56) = (v22, 4294967295u32, v63, v24);
							break 'b10;
						}
					}
				}
				v57 = bic_r(v7, v53);
				v58 = any(&v57);
				if v58 {
					v79 = v23.wrapping_add(1u32);
					if v58 {
						'b23: {
							v82 = (v54 != 4294967295u32);
							if v82 {
								v86 = if any(&v57) { ((v79 < 65u32)) } else { v82 };
								v89 = v86;
								break 'b23;
							} else {
								v89 = v82;
								break 'b23;
							}
						}
						if v89 {
							(v20, v21, v22, v23, v24) = (v54, v55, v53, v79, v56);
							continue 'l6;
						} else {
							(v31, v32, v33) = (v53, v55, v56);
							break 'b7;
						}
					} else {
						(v31, v32, v33) = (v53, v55, v56);
						break 'b7;
					}
				} else {
					(v31, v32, v33) = (v53, v55, v56);
					break 'b7;
				}
			}
		} else {
			(v31, v32, v33) = (v11, 0u32, v17);
			break 'b7;
		}
	}
	v34 = bic_r(v7, v31);
	return (if any(&v34) { v32 } else { v33 });
}

/// `ix_place_pass`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib892d0bcd13bd77d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, a4, a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, a4);
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i0250ec1e5fd1d9b9(cx, fp.wrapping_add(12288), v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32_o(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32_o(v31, v0, v36);
	return ;
}

/// `wn_vadd`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib909cf4be5977f31(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v12: R<4>;
	let mut v25: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	v2 = k;
	v12 = fla((fp as u64).wrapping_add(1792), 4);
	v25 = (fp as u64).wrapping_add(1792);
	v13 = i21e7e2b11cba1b98(cx, fp.wrapping_add(7168), v2, a0, splat64(a1 as u64), a2, a4, true, a5, v25);
	v14 = ib71ad82b3eb4ed86(cx, fp.wrapping_add(7168), v2, a0, 1u32, a3, v25, v13);
	v15 = add_r(v14, splat(8u32 as u32));
	v17 = lda_u32_o(add64(a0, splat64(384u64 as u64)), v2);
	sta_u32_o(add64(a0, cat_w(add_r(v15, mul_r(splat(8u32 as u32), add_r(v17, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2, a6);
	return ;
}

/// `consolidate_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib935f46dd42dba4b(cx: Cx) {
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
	icb00cdf62b0f111d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `intern_made_scan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib93a977a8d75cf11(cx: Cx) {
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
	i86a796388cb89a4d(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `sw_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib9499d5681ff19f1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) {
	let mut v7: R<2>;
	let mut v53: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v92: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v100: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v108: u32;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: bool;
	let mut v116: u32;
	let mut v119: u32;
	let mut v126: u32;
	let mut v124: u32;
	let mut v129: u32;
	let mut v135: u32;
	let mut v131: u32;
	let mut v133: u32;
	let mut v140: u32;
	let mut v145: u32;
	let mut v150: u32;
	let mut v154: u32;
	let mut v155: u32;
	let mut v160: u32;
	let mut v165: u32;
	let mut v166: u32;
	let mut v170: u32;
	let mut v171: R<4>;
	let mut v172: R<4>;
	'b3: {
		v7 = k;
		v53 = (((a1.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a1.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v56 = (fp as u64).wrapping_add(11520);
		v57 = (fp as u64).wrapping_add(27136);
		i617a369256cc3906(cx, fp.wrapping_add(17408), v7, a1, v56.wrapping_sub(v57));
		v60 = fla((fp as u64).wrapping_add(11520), 20);
		v61 = (l64(v60)[first(&v7) & 7] as u64);
		core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 20);
		v64 = (((v56.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v56.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v56.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v70 = v64.wrapping_add(v66).wrapping_mul(a2);
		v71 = (!63u32);
		v73 = ((383u32 & v71)).wrapping_add(4194304u32);
		v76 = v53.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
		v80 = (v73.wrapping_add(8u32.wrapping_mul(v53)).wrapping_add(63u32) & v71);
		v85 = (v80.wrapping_add(8u32.wrapping_mul(v76.wrapping_add(1u32))).wrapping_add(63u32) & v71);
		v92 = (v85.wrapping_add(16u32.wrapping_mul(24u32.wrapping_mul(v53.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32)))).wrapping_add(63u32) & v71);
		v96 = (v92.wrapping_add(8u32.wrapping_mul(v70)).wrapping_add(63u32) & v71);
		v97 = 4u32.wrapping_mul(v70);
		v100 = (v96.wrapping_add(v97).wrapping_add(63u32) & v71);
		v103 = (v100.wrapping_add(v97).wrapping_add(63u32) & v71);
		v105 = (((v55.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v107 = (((v55.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v108 = a2.wrapping_add(128u32);
		v110 = v108.wrapping_sub(1u32).checked_div(128u32).unwrap_or(0);
		v111 = v108.checked_div(128u32).unwrap_or(0);
		v112 = (v107 == 2u32);
		if v112 {
			v116 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
			v119 = v116;
			break 'b3;
		} else {
			v119 = 1u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v107 == 0u32)) {
			v126 = 0u32;
			break 'b6;
		} else {
			v124 = v105.wrapping_add(2u32.wrapping_mul(v66));
			v126 = v124;
			break 'b6;
		}
	}
	'b9: {
		if v112 {
			v129 = 2u32.wrapping_mul(v105).wrapping_mul(v119);
			v135 = v129;
			break 'b9;
		} else {
			v131 = 4u32.wrapping_mul(v105);
			v133 = v131.wrapping_add(6u32.wrapping_mul(v68));
			v135 = v133;
			break 'b9;
		}
	}
	v140 = (v103.wrapping_add(384u32.wrapping_mul(v126).wrapping_mul(v110)).wrapping_add(63u32) & v71);
	v145 = (v140.wrapping_add(768u32.wrapping_mul(v126).wrapping_mul(v119)).wrapping_add(63u32) & v71);
	v150 = (v145.wrapping_add(128u32.wrapping_mul(v68).wrapping_mul(v111)).wrapping_add(63u32) & v71);
	v154 = (v150.wrapping_add(256u32.wrapping_mul(v68)).wrapping_add(63u32) & v71);
	v155 = 4u32.wrapping_mul(v66);
	v160 = (v154.wrapping_add(v155.wrapping_mul(a2.wrapping_add(1u32))).wrapping_add(63u32) & v71);
	v165 = (v160.wrapping_add(8u32.wrapping_mul(v66).wrapping_mul(a2)).wrapping_add(63u32) & v71);
	v166 = v165.wrapping_add(64u32);
	v170 = (v166.wrapping_add(32u32.wrapping_mul(v135)).wrapping_add(63u32) & v71);
	v171 = fla((fp as u64).wrapping_add(13824), 104);
	v172 = add64(splat64(a3 as u64), v171);
	stj_u64(v7, splat64(a0 as u64), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v73 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v80 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v85 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v92 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v96 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v100 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v170 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v103 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(36u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v140 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v145 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v150 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v154 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v160 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v165 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(a2 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v105 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(68u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v107 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v68 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(76u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v66 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(80u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v64 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(84u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v110 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(88u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v111 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(92u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v119 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(96u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v126 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(100u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	return ;
}

