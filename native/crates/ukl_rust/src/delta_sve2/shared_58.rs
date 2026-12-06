//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wv_head_col`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib583915314c1e44c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v58: R<4>;
	let mut v88: R<4>;
	let mut v60: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v80: u64;
	let mut v81: i64;
	let mut v86: i64;
	'b3: {
		v2 = k;
		v23 = (((a5.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v24 = a6.wrapping_add(324u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v32 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v25.wrapping_mul(a7).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = (((a1.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a1.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		v43 = (((a1.wrapping_add(((v39.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v43 != 0u32)) {
			v46 = (fp as u64).wrapping_add(39168);
			i9ac0e1c567772411(cx, fp.wrapping_add(57856), v2, a0, a1, a4, a6, a7, a5, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v48 = (fp as u64).wrapping_add(77312);
			core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 288);
			v50 = (fp as u64).wrapping_add(48640);
			core::ptr::copy((v46 as u64) as *const u8, (v50 as u64) as *mut u8, 288);
			v52 = (fp as u64).wrapping_add(9472);
			core::ptr::copy((v50 as u64) as *const u8, (v52 as u64) as *mut u8, 288);
			v58 = id9312bbcc60c6a6a(cx, fp.wrapping_add(30720), v2, v52, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9)))));
			v88 = v58;
			break 'b3;
		} else {
			v60 = (((v24 as u64)) as *const u32).read_unaligned();
			v67 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v60.wrapping_mul(a7).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v68 = (fp as u64).wrapping_add(18944);
			v69 = (fp as u64).wrapping_add(24576);
			i6c1a22091d719e55(cx, fp.wrapping_add(30720), v2, a0, a2, v67, a3, v23);
			v71 = (fp as u64).wrapping_add(48640);
			core::ptr::copy((v71 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
			core::ptr::copy((v69 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
			v80 = (((a2.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v67).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
			v81 = (v80 as i64);
			v86 = i2f0c0fd8e09aee8e(cx, fp.wrapping_add(30720), v2, a1, v68, v81, a6, a7, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9)))));
			v88 = splat64(v86 as u64);
			break 'b3;
		}
	}
	return v88;
}

/// `ix_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib58a75888912f26c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v1: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v26: u64;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<4>;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v83: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	'b3: {
		v1 = k;
		v13 = fla((fp as u64).wrapping_add(7168), 480);
		v14 = fla((fp as u64).wrapping_add(22528), 216);
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			i9a10bee460ee146e(cx, fp.wrapping_add(52736), v1, a0);
			v22 = fla((fp as u64).wrapping_add(68608), 216);
			cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(68608), &v1, 216);
			break 'b3;
		} else {
			ibe55576298da7a80(cx, fp.wrapping_add(52736), v1, v15);
			v26 = (fp as u64).wrapping_add(68608);
			cpy(at((fp as u64).wrapping_add(22528), iota(0), 216), [(v26 as u64); 8], &v1, 216);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((fp as u64).wrapping_add(7168), iota(0), 480), at((fp as u64).wrapping_add(22528), iota(0), 216), &v1, 216);
		v31 = lda_u64_o(add64(a1, splat64(336u64 as u64)), v1);
		v32 = lo::<2, 4>(v31);
		v33 = add64(v13, splat64(232u64 as u64));
		v34 = fla((fp as u64).wrapping_add(29440), 248);
		v35 = (l64(a1)[first(&v1) & 7] as u64);
		v37 = eq64(a1, splat64(v35 as u64));
		v38 = bic_r(v1, v37);
		v39 = orr_r(v18, v38);
		v40 = any(&v39);
		if v40 {
			i6e3e7fa204140f76(cx, fp.wrapping_add(52736), v1, a0, a1);
			v43 = fla((fp as u64).wrapping_add(70144), 248);
			cpyb((fp as u64).wrapping_add(29440), (fp as u64).wrapping_add(70144), &v1, 248);
			break 'b6;
		} else {
			i9b6f84911272ee9e(cx, fp.wrapping_add(52736), v1, v15, v35);
			v47 = (fp as u64).wrapping_add(70144);
			cpy(at((fp as u64).wrapping_add(29440), iota(0), 248), [(v47 as u64); 8], &v1, 248);
			break 'b6;
		}
	}
	cpy(at((fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), at((fp as u64).wrapping_add(29440), iota(0), 248), &v1, 248);
	v51 = ic6d553f23443df54(cx, fp.wrapping_add(52736), v1, v33);
	v55 = lda_u32_o(add64(a1, cat_w(add_r(v32, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
	(v57, v58) = (v1, splat(1u32 as u32));
	'l7: loop {
		'b12: {
			v59 = any(&v57);
			if v59 {
				v77 = clt_r(v58, v51);
				v78 = and_r(v57, v77);
				v79 = any(&v78);
				if v79 {
					v83 = bsl_r(v78, mul_r(v58, splat(2u32 as u32)), v58);
					(v57, v58) = (v78, v83);
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v61 = fla((fp as u64).wrapping_add(37376), 480);
		v62 = add64(v61, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(37376).wrapping_add(0u64), iota(0), 480), at((fp as u64).wrapping_add(7168).wrapping_add(0u64), iota(0), 480), &v1, 216);
		cpy(at((fp as u64).wrapping_add(37376).wrapping_add(232u64), iota(0), 480), at((fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), &v1, 248);
		stj_u32(v1, v32, |j| (((fp as u64).wrapping_add(37376).wrapping_add(216u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v51, |j| (((fp as u64).wrapping_add(37376).wrapping_add(220u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v55, |j| (((fp as u64).wrapping_add(37376).wrapping_add(224u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v58, |j| (((fp as u64).wrapping_add(37376).wrapping_add(228u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		return ;
	}
}

/// `wv_run_key`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib5b5d36acfc5bdb3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v20: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: u32;
	v1 = k;
	v11 = add64(a0, splat64(176u64 as u64));
	v12 = lda_u64(v11, v1);
	v13 = i54f889aac936aee1(cx, fp.wrapping_add(11264), v1, v12, a1);
	(v15, v16, v17) = (v1, 0u32, splat(if true { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v18 = any(&v15);
			if v18 {
				v22 = lda_u64(v11, v15);
				v26 = lda_u32(add64(v22, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v15);
				v29 = and_r(clt_r(splat(v16 as u32), v26), v17);
				v30 = and_r(v15, v29);
				v31 = any(&v30);
				if v31 {
					'b9: {
						v37 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-(((v16 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
						v38 = and_r(v30, v37);
						v39 = any(&v38);
						if v39 {
							v42 = i76a67fe81132699f(cx, fp.wrapping_add(11264), v38, a2, a3, splat(v16 as u32));
							v47 = i1549e9fa18e5ff51(cx, fp.wrapping_add(11264), v38, a0, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v16))) as u32)));
							v49 = bsl_r(v38, eq64(v42, v47), v17);
							v52 = v49;
							break 'b9;
						} else {
							v52 = v17;
							break 'b9;
						}
					}
					if v31 {
						v54 = v16.wrapping_add(1u32);
						(v15, v16, v17) = (v30, v54, v52);
						continue 'l1;
					} else {
						v20 = v52;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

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

/// `merge_enc_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib60f805c3da14272(cx: Cx) {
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
	idffe9800de8b6036(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_rowsout_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib6166be5327ce116(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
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
		ie53d3025947d15ff(cx, fp.wrapping_add(39936), v2, a0, a1, a2, true);
		v19 = (fp as u64).wrapping_add(59904);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 216);
		v23 = (((v17.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v17.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v26 = (fp as u64).wrapping_add(21248);
		v27 = a1.wrapping_add(4u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		v29 = if4d177b29973b08b(cx, fp.wrapping_add(39936), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(39936), v2, v29, v25);
		v32 = (fp as u64).wrapping_add(43008);
		core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		core::ptr::copy((v30 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v36 = if4d177b29973b08b(cx, fp.wrapping_add(39936), v2, a0, v35);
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
				ibe55576298da7a80(cx, fp.wrapping_add(39936), v2, v16);
				v51 = (fp as u64).wrapping_add(55808);
				core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 216);
				v53 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = (fp as u64).wrapping_add(32512);
				ibe55576298da7a80(cx, fp.wrapping_add(39936), v2, v16);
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
				v72 = i0f34bd395a4e6d7f(cx, fp.wrapping_add(39936), v2, v23);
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

/// `rg_bounds`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib6380d02558ff2cb(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: R<2>, a2: R<4>, a3: R<4>, a4: R<4>) {
	let mut v1: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: i64;
	let mut v25: i64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: bool;
	let mut v64: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v80: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: bool;
	let mut v102: bool;
	v1 = k;
	v13 = (l64(a3)[first(&v1) & 7] as u64);
	v15 = eq64(a3, splat64(v13 as u64));
	v16 = bic_r(v1, v15);
	v17 = (l64(a4)[first(&v1) & 7] as u64);
	v19 = eq64(a4, splat64(v17 as u64));
	v20 = bic_r(v1, v19);
	v21 = orr_r(v16, v20);
	v22 = any(&v21);
	if v22 {
		'b7: {
			v24 = (9223372036854775808u64 as i64);
			v25 = (9223372036854775807u64 as i64);
			v26 = a1;
			v27 = bic_r(v1, v26);
			v29 = ceq_r(a0, splat(2u32 as u32));
			v30 = bic_r(v27, v29);
			v32 = ceq_r(a0, splat(3u32 as u32));
			v33 = bic_r(v30, v32);
			v35 = ceq_r(a0, splat(4u32 as u32));
			v36 = bic_r(v33, v35);
			v40 = bsl_r(v27, bsl_r(v30, bsl_r(v33, bsl_r(v36, splat(3u32 as u32), splat(2u32 as u32)), splat(5u32 as u32)), splat(4u32 as u32)), a0);
			sta_u64(a3, v1, splat64(v24 as u64));
			sta_u64(a4, v1, splat64(v25 as u64));
			v44 = ceq_r(v40, splat(2u32 as u32));
			v45 = and_r(v1, v44);
			v46 = bic_r(v1, v44);
			v47 = any(&v45);
			if v47 {
				'b8: {
					v52 = eq64(a2, splat64(v24 as u64));
					v53 = and_r(v45, v52);
					v54 = bic_r(v45, v52);
					v55 = any(&v53);
					if v55 {
						sta_u64(a3, v53, splat64(v25 as u64));
						sta_u64(a4, v53, splat64(v24 as u64));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				v64 = any(&v54);
				if v64 {
					sta_u64(a4, v54, sub64(a2, splat64((1i64 as i64) as u64)));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		v58 = any(&v46);
		if v58 {
			'b15: {
				v71 = ceq_r(v40, splat(3u32 as u32));
				v72 = and_r(v46, v71);
				v73 = bic_r(v46, v71);
				v74 = any(&v72);
				if v74 {
					sta_u64(a4, v72, a2);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			v80 = any(&v73);
			if v80 {
				'b22: {
					v83 = ceq_r(v40, splat(4u32 as u32));
					v84 = and_r(v73, v83);
					v85 = bic_r(v73, v83);
					v86 = any(&v84);
					if v86 {
						'b23: {
							v90 = eq64(a2, splat64(v25 as u64));
							v91 = and_r(v84, v90);
							v92 = bic_r(v84, v90);
							v93 = any(&v91);
							if v93 {
								sta_u64(a3, v91, splat64(v25 as u64));
								sta_u64(a4, v91, splat64(v24 as u64));
								break 'b23;
							} else {
								break 'b23;
							}
						}
						v102 = any(&v92);
						if v102 {
							sta_u64(a3, v92, add64(a2, splat64((1i64 as i64) as u64)));
							break 'b22;
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				v96 = any(&v85);
				if v96 {
					sta_u64(a3, v85, a2);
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
	} else {
		ib246496cbde026ab(cx, fp.wrapping_add(0), v1, a0, a1, a2, v13, v17);
		return ;
	}
}

/// `docs_of_docs_of`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib662b100afbc84ca(cx: Cx) {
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
	ie7c2d2b6f15dff11(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `rr_child`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib6a52e87ef05766f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v25: R<2>;
	let mut v47: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v11 = add64(a0, splat64(8u64 as u64));
	v12 = lda_u64(v11, v0);
	v13 = add64(a0, splat64(40u64 as u64));
	v14 = lda_u64(v11, v0);
	v15 = i9a2b0a774d236a4a(cx, fp.wrapping_add(2560), v0, v12, v13, v14, a1);
	(v17, v18, v19, v20) = (v0, v15, splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = ie1893b1eb6ea903c(cx, fp.wrapping_add(2560), v30, a0, v18);
					v39 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = ia220797300935bfd(cx, fp.wrapping_add(1536), v43, a0, a1, v18);
						(v17, v18, v19, v20) = (v43, v47, v41, v42);
						continue 'l1;
					} else {
						(v23, v24) = (v42, v41);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v0, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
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

/// `merge_encruns_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib6f3f41ed8211ae4(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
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
				v68 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i2bb05b536d45b48c(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib6f56369c3829864(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v31: R<2>;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: bool;
	let mut v128: bool;
	let mut v125: u32;
	let mut v126: bool;
	let mut v133: R<2>;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: u64;
	let mut v147: u64;
	let mut v150: u32;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v161: u32;
	let mut v163: u32;
	let mut v166: u32;
	let mut v170: u32;
	let mut v174: u32;
	let mut v198: R<2>;
	let mut v219: u32;
	let mut v190: u32;
	let mut v194: u32;
	let mut v195: bool;
	let mut v201: u64;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v221: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v207: bool;
	let mut v208: R<2>;
	let mut v211: u32;
	let mut v238: u32;
	let mut v243: u32;
	let mut v247: u32;
	let mut v248: bool;
	let mut v264: u32;
	let mut v251: u32;
	let mut v266: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v271: bool;
	let mut v256: u32;
	let mut v283: u32;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v351: u32;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v353: u32;
	let mut v356: u64;
	let mut v357: u32;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v293: bool;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v373: u32;
	let mut v391: R<2>;
	let mut v392: u32;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v403: u32;
	let mut v406: u32;
	let mut v410: u32;
	let mut v414: u32;
	let mut v586: R<2>;
	let mut v588: R<2>;
	let mut v590: R<2>;
	let mut v592: R<2>;
	let mut v594: R<2>;
	let mut v596: R<2>;
	let mut v598: R<2>;
	let mut v304: u64;
	let mut v305: u32;
	let mut v383: u32;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v447: bool;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v310: u32;
	let mut v311: bool;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v449: bool;
	let mut v601: R<2>;
	let mut v602: u32;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v316: u32;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v577: u32;
	let mut v620: u32;
	let mut v623: u32;
	let mut v627: u32;
	let mut v631: u32;
	let mut v1001: u64;
	let mut v1002: R<2>;
	let mut v1029: u64;
	let mut v1034: u64;
	let mut v1040: R<2>;
	let mut v1041: R<2>;
	let mut v1042: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v452: R<2>;
	let mut v453: u32;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v669: R<2>;
	let mut v670: R<4>;
	let mut v671: R<2>;
	let mut v672: R<4>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v687: bool;
	let mut v326: bool;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v468: u32;
	let mut v469: u32;
	let mut v665: R<2>;
	let mut v666: bool;
	let mut v689: bool;
	let mut v1053: u64;
	let mut v1055: u32;
	let mut v1059: R<2>;
	let mut v1060: R<2>;
	let mut v1061: bool;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v993: u32;
	let mut v337: u64;
	let mut v338: u32;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v493: bool;
	let mut v692: R<2>;
	let mut v693: u32;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v706: u32;
	let mut v711: u32;
	let mut v715: u32;
	let mut v716: u32;
	let mut v717: u32;
	let mut v343: u32;
	let mut v569: u32;
	let mut v499: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v514: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v744: bool;
	let mut v548: u32;
	let mut v552: u32;
	let mut v553: bool;
	let mut v556: R<2>;
	let mut v519: R<2>;
	let mut v736: R<2>;
	let mut v737: bool;
	let mut v748: u64;
	let mut v749: u32;
	let mut v752: R<2>;
	let mut v753: u32;
	let mut v754: R<2>;
	let mut v566: R<2>;
	let mut v563: bool;
	let mut v564: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v524: R<2>;
	let mut v985: u32;
	let mut v755: bool;
	let mut v567: R<2>;
	let mut v529: R<2>;
	let mut v783: bool;
	let mut v757: R<2>;
	let mut v534: R<2>;
	let mut v787: R<2>;
	let mut v790: R<2>;
	let mut v758: R<2>;
	let mut v763: R<2>;
	let mut v764: bool;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v769: R<2>;
	let mut v772: u64;
	let mut v773: u32;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: u32;
	let mut v778: R<2>;
	let mut v779: u32;
	let mut v781: R<2>;
	let mut v539: R<2>;
	let mut v542: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: bool;
	let mut v818: R<2>;
	let mut v820: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: bool;
	let mut v839: R<2>;
	let mut v841: R<2>;
	let mut v846: bool;
	let mut v803: u32;
	let mut v810: R<2>;
	let mut v951: R<2>;
	let mut v851: u32;
	let mut v852: u32;
	let mut v853: bool;
	let mut v856: R<2>;
	let mut v807: R<2>;
	let mut v811: R<2>;
	let mut v812: bool;
	let mut v939: R<2>;
	let mut v940: u32;
	let mut v866: R<2>;
	let mut v863: bool;
	let mut v864: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: bool;
	let mut v814: u32;
	let mut v941: R<2>;
	let mut v944: R<2>;
	let mut v949: R<2>;
	let mut v867: R<2>;
	let mut v870: R<2>;
	let mut v872: R<2>;
	let mut v878: R<2>;
	let mut v959: u32;
	let mut v879: bool;
	let mut v967: R<2>;
	let mut v969: R<4>;
	let mut v970: R<2>;
	let mut v980: bool;
	let mut v884: R<2>;
	let mut v886: R<2>;
	let mut v894: R<2>;
	let mut v896: R<2>;
	let mut v904: R<2>;
	let mut v906: R<2>;
	let mut v914: R<2>;
	let mut v916: R<2>;
	let mut v924: R<2>;
	let mut v926: R<2>;
	let mut v932: R<2>;
	let mut v934: R<2>;
	v31 = k;
	v89 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v91 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3 as u64)) as *const u32).read_unaligned();
	v93 = (fp as u64).wrapping_add(7936);
	v94 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(47616), v31);
	v96 = (fp as u64).wrapping_add(64512);
	core::ptr::copy((v96 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	core::ptr::copy((v94 as u64) as *const u8, (v93 as u64) as *mut u8, 176);
	v99 = ia215259217eebe44(cx, fp.wrapping_add(47616), v31, a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v103 = i6506bd37c82c5674(cx, fp.wrapping_add(47616), v31, v99);
			v107 = a1.wrapping_add((((v99.wrapping_mul(v89) as u64)).wrapping_mul(4u64)));
			v110 = a2.wrapping_add(((v99.wrapping_mul(v91) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = a4.wrapping_add(v116);
			v118 = a5.wrapping_add(v116);
			v119 = v118.wrapping_add(360u64);
			v120 = (((v119 as u64)) as *const u32).read_unaligned();
			v121 = (v120 != 0u32);
			if v121 {
				v128 = v121;
				break 'b5;
			} else {
				v125 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v126 = (v125 != 0u32);
				v128 = v126;
				break 'b5;
			}
		}
		if v128 {
			return ;
		} else {
			v133 = add_r(splat(a27.wrapping_sub(v103).wrapping_mul(8u32) as u32), a28);
			v138 = (((v117.wrapping_add((((0u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v140 = cge_r(v133, splat(v138 as u32));
			v141 = and_r(v31, v140);
			v142 = bic_r(v31, v141);
			v143 = any(&v142);
			if v143 {
				'b14: {
					v145 = (fp as u64).wrapping_add(26880);
					i42a04ba904ef2a7c(cx, fp.wrapping_add(47616), v142, v93, v110);
					v147 = (fp as u64).wrapping_add(62464);
					core::ptr::copy((v147 as u64) as *const u8, (v145 as u64) as *mut u8, 216);
					v150 = (((v145.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v152 = (((v107.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v153 = if4d177b29973b08b(cx, fp.wrapping_add(47616), v142, v93, v152);
					v154 = iec780672dc8ebec8(cx, fp.wrapping_add(47616), v142, v93, v110);
					v156 = (((v153.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v157 = v153.wrapping_add(536u64);
					v158 = (((v157 as u64)) as *const u32).read_unaligned();
					if v143 {
						if ((0u32 < v154)) {
							v161 = 0u32;
							'l15: loop {
								'b25: {
									v163 = 2560u32.wrapping_add(24u32.wrapping_mul(v161));
									v166 = (((v153.wrapping_add(((v163 as u64))) as u64)) as *const u32).read_unaligned();
									v170 = (((v153.wrapping_add(((v163.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v174 = (((v153.wrapping_add(((v163.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v174 == 0u32)) {
										if ((v170 > 0u32)) {
											v190 = (((v153.wrapping_add(((v156.wrapping_add(4u32.wrapping_mul(v166)) as u64))) as u64)) as *const u32).read_unaligned();
											v194 = (((v153.wrapping_add(((v190.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v195 = (v194 != 0u32);
											if v195 {
												v207 = ia0b503ca5bd77804(cx, fp.wrapping_add(47616), v142, v153, v190);
												v208 = bsl_r(v142, splat(if v207 { u32::MAX } else { 0 }), splat(if v195 { u32::MAX } else { 0 }));
												v198 = v208;
												break 'b25;
											} else {
												v198 = splat(if v195 { u32::MAX } else { 0 });
												break 'b25;
											}
										} else {
											v198 = splat(if false { u32::MAX } else { 0 });
											break 'b25;
										}
									} else {
										v198 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v201 = v153.wrapping_add(((v163.wrapping_add(8u32) as u64)));
								v202 = v198;
								v203 = bic_r(v142, v202);
								(((v201 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v203, splat(0u32 as u32), splat(1u32 as u32)))[last(&v142)] as u32));
								if v143 {
									v211 = v161.wrapping_add(1u32);
									if v143 {
										if ((v211 < v154)) {
											v161 = v211;
											continue 'l15;
										} else {
											break 'b14;
										}
									} else {
										break 'b14;
									}
								} else {
									break 'b14;
								}
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				'b22: {
					if v143 {
						if ((0u32 < v154)) {
							v219 = 0u32;
							'l26: loop {
								'b42: {
									v221 = 2560u32.wrapping_add(24u32.wrapping_mul(v219));
									v224 = v153.wrapping_add(((v221.wrapping_add(8u32) as u64)));
									v225 = (((v224 as u64)) as *const u32).read_unaligned();
									if ((((v225 & 1u32)) != 0u32)) {
										v238 = (((v153.wrapping_add(((v221 as u64))) as u64)) as *const u32).read_unaligned();
										v243 = (((v153.wrapping_add(((v156.wrapping_add(4u32.wrapping_mul(v238)) as u64))) as u64)) as *const u32).read_unaligned();
										v247 = (((v153.wrapping_add(((v243.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v248 = i0c1d066585f8bdbd(cx, fp.wrapping_add(49664), v142, v153, v154, v156, v247, v247);
										if v248 {
											v251 = (((v224 as u64)) as *const u32).read_unaligned();
											(((v224 as u64)) as *mut u32).write_unaligned(((v251 | 2u32)));
											break 'b42;
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
								if v143 {
									v256 = v219.wrapping_add(1u32);
									if v143 {
										if ((v256 < v154)) {
											v219 = v256;
											continue 'l26;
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
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b37: {
					if v143 {
						if ((0u32 < v154)) {
							v264 = 0u32;
							'l43: loop {
								'b57: {
									v266 = 2560u32.wrapping_add(24u32.wrapping_mul(v264));
									v269 = v153.wrapping_add(((v266.wrapping_add(12u32) as u64)));
									v270 = (((v269 as u64)) as *const u32).read_unaligned();
									v271 = (v270 == 0u32);
									if v271 {
										v283 = (((v153.wrapping_add(((v266.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v285 = bsl_r(v142, splat(if ((v283 > 0u32)) { u32::MAX } else { 0 }), splat(if v271 { u32::MAX } else { 0 }));
										v288 = v285;
										break 'b57;
									} else {
										v288 = splat(if v271 { u32::MAX } else { 0 });
										break 'b57;
									}
								}
								'b70: {
									v289 = v288;
									v290 = and_r(v142, v289);
									v291 = any(&v290);
									if v291 {
										v293 = i82ee502eaa09d725(cx, fp.wrapping_add(47616), v290, v153, v154, v156, v264);
										v294 = bsl_r(v290, splat(if v293 { u32::MAX } else { 0 }), v288);
										v297 = v294;
										break 'b70;
									} else {
										v297 = v288;
										break 'b70;
									}
								}
								'b85: {
									v298 = v297;
									v299 = and_r(v142, v298);
									v300 = any(&v299);
									if v300 {
										v304 = v153.wrapping_add(((v266.wrapping_add(8u32) as u64)));
										v305 = (((v304 as u64)) as *const u32).read_unaligned();
										(((v304 as u64)) as *mut u32).write_unaligned(((v305 | 8u32)));
										break 'b85;
									} else {
										break 'b85;
									}
								}
								'b105: {
									v310 = (((v269 as u64)) as *const u32).read_unaligned();
									v311 = (v310 == 0u32);
									if v311 {
										v316 = (((v153.wrapping_add(((v266.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v318 = bsl_r(v142, splat(if ((v316 > 0u32)) { u32::MAX } else { 0 }), splat(if v311 { u32::MAX } else { 0 }));
										v321 = v318;
										break 'b105;
									} else {
										v321 = splat(if v311 { u32::MAX } else { 0 });
										break 'b105;
									}
								}
								'b123: {
									v322 = v321;
									v323 = and_r(v142, v322);
									v324 = any(&v323);
									if v324 {
										v326 = iebe095204e9d4913(cx, fp.wrapping_add(47616), v323, v153, v154, v156, v264);
										v327 = bsl_r(v323, splat(if v326 { u32::MAX } else { 0 }), v321);
										v330 = v327;
										break 'b123;
									} else {
										v330 = v321;
										break 'b123;
									}
								}
								'b141: {
									v331 = v330;
									v332 = and_r(v142, v331);
									v333 = any(&v332);
									if v333 {
										v337 = v153.wrapping_add(((v266.wrapping_add(8u32) as u64)));
										v338 = (((v337 as u64)) as *const u32).read_unaligned();
										(((v337 as u64)) as *mut u32).write_unaligned(((v338 | 16u32)));
										break 'b141;
									} else {
										break 'b141;
									}
								}
								if v143 {
									v343 = v264.wrapping_add(1u32);
									if v143 {
										if ((v343 < v154)) {
											v264 = v343;
											continue 'l43;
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
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				'b54: {
					if v143 {
						if ((0u32 < v154)) {
							v351 = 0u32;
							'l58: loop {
								'b71: {
									v353 = 2560u32.wrapping_add(24u32.wrapping_mul(v351));
									v356 = v153.wrapping_add(((v353.wrapping_add(8u32) as u64)));
									v357 = (((v356 as u64)) as *const u32).read_unaligned();
									if ((((v357 & 8u32)) != 0u32)) {
										(((v153.wrapping_add(((v353.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b71;
									} else {
										v373 = (((v356 as u64)) as *const u32).read_unaligned();
										if ((((v373 & 16u32)) != 0u32)) {
											(((v153.wrapping_add(((v353.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(12u32);
											break 'b71;
										} else {
											break 'b71;
										}
									}
								}
								if v143 {
									v383 = v351.wrapping_add(1u32);
									if v143 {
										if ((v383 < v154)) {
											v351 = v383;
											continue 'l58;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				'b69: {
					if v143 {
						if ((0u32 < v154)) {
							(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401) = (v142, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l74: loop {
								'b88: {
									v403 = 2560u32.wrapping_add(24u32.wrapping_mul(v392));
									v406 = (((base_on(&v391, (v153.wrapping_add(((v403 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v410 = (((base_on(&v391, (v153.wrapping_add(((v403.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v414 = (((base_on(&v391, (v153.wrapping_add(((v403.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v414 != 0u32)) {
										(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v393, v394, v395, v396, v397, v398, v399, v400, v401);
										break 'b88;
									} else {
										v447 = any(&v391);
										if v447 {
											v449 = i34c8e9d26b0ac1c4(cx, fp.wrapping_add(47616), v391, v153, v154, v156, v392);
											if v447 {
												if ((0u32 < v410)) {
													(v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462) = (v391, 0u32, v393, v394, v395, v396, v397, v398, v399, v400, v401);
													'l118: loop {
														'b142: {
															'b136: {
																v468 = (((base_on(&v452, (v153.wrapping_add(((v156.wrapping_add(4u32.wrapping_mul(v406.wrapping_add(v453))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v469 = i2f101c090d7a5ba4(cx, fp.wrapping_add(47616), v452, v153, v468);
																if v449 {
																	if ((v469 == 3u32)) {
																		(v476, v477, v478, v479, v480, v481, v482, v483, v484) = (v454, v455, v456, v457, v458, v459, v460, v461, v462);
																		break 'b142;
																	} else {
																		break 'b136;
																	}
																} else {
																	break 'b136;
																}
															}
															v493 = any(&v452);
															if v493 {
																'b160: {
																	if ((v469 == 0u32)) {
																		v499 = bsl_r(v452, add_r(v454, splat(1u32 as u32)), v454);
																		(v503, v504, v505, v506, v507, v508, v509, v510) = (v499, v455, v456, v457, v458, v459, v460, v461);
																		break 'b160;
																	} else {
																		if ((v469 == 1u32)) {
																			v514 = bsl_r(v452, add_r(v455, splat(1u32 as u32)), v455);
																			(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v514, v456, v457, v458, v459, v460, v461);
																			break 'b160;
																		} else {
																			if ((v469 == 2u32)) {
																				v519 = bsl_r(v452, add_r(v456, splat(1u32 as u32)), v456);
																				(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v519, v457, v458, v459, v460, v461);
																				break 'b160;
																			} else {
																				if ((v469 == 3u32)) {
																					v524 = bsl_r(v452, add_r(v457, splat(1u32 as u32)), v457);
																					(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v524, v458, v459, v460, v461);
																					break 'b160;
																				} else {
																					if ((v469 == 4u32)) {
																						v529 = bsl_r(v452, add_r(v458, splat(1u32 as u32)), v458);
																						(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v457, v529, v459, v460, v461);
																						break 'b160;
																					} else {
																						if ((v469 == 5u32)) {
																							v534 = bsl_r(v452, add_r(v459, splat(1u32 as u32)), v459);
																							(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v457, v458, v534, v460, v461);
																							break 'b160;
																						} else {
																							if ((v469 == 6u32)) {
																								v539 = bsl_r(v452, add_r(v460, splat(1u32 as u32)), v460);
																								(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v457, v458, v459, v539, v461);
																								break 'b160;
																							} else {
																								v542 = bsl_r(v452, add_r(v461, splat(1u32 as u32)), v461);
																								(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v457, v458, v459, v460, v542);
																								break 'b160;
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
																'b179: {
																	v511 = (v469 == 2u32);
																	if v511 {
																		'b185: {
																			v548 = (((v153.wrapping_add(((v468.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v552 = (((v153.wrapping_add(((v468.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v553 = (v548 == v552);
																			if v553 {
																				v566 = splat(if v553 { u32::MAX } else { 0 });
																				break 'b185;
																			} else {
																				v563 = i0c1d066585f8bdbd(cx, fp.wrapping_add(49664), v452, v153, v154, v156, v548, v552);
																				v564 = bsl_r(v452, splat(if v563 { u32::MAX } else { 0 }), splat(if v553 { u32::MAX } else { 0 }));
																				v566 = v564;
																				break 'b185;
																			}
																		}
																		v567 = bsl_r(v452, v566, splat(if v511 { u32::MAX } else { 0 }));
																		v556 = v567;
																		break 'b179;
																	} else {
																		v556 = splat(if v511 { u32::MAX } else { 0 });
																		break 'b179;
																	}
																}
																v557 = v556;
																v558 = and_r(v452, v557);
																v560 = bsl_r(v558, add_r(v462, splat(1u32 as u32)), v462);
																(v476, v477, v478, v479, v480, v481, v482, v483, v484) = (v503, v504, v505, v506, v507, v508, v509, v510, v560);
																break 'b142;
															} else {
																(v476, v477, v478, v479, v480, v481, v482, v483, v484) = (v454, v455, v456, v457, v458, v459, v460, v461, v462);
																break 'b142;
															}
														}
														v485 = bic_r(v452, v141);
														v486 = any(&v485);
														if v486 {
															v569 = v453.wrapping_add(1u32);
															if v486 {
																if ((v569 < v410)) {
																	(v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462) = (v485, v569, v476, v477, v478, v479, v480, v481, v482, v483, v484);
																	continue 'l118;
																} else {
																	(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v476, v477, v478, v479, v480, v481, v482, v483, v484);
																	break 'b88;
																}
															} else {
																(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v476, v477, v478, v479, v480, v481, v482, v483, v484);
																break 'b88;
															}
														} else {
															(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v476, v477, v478, v479, v480, v481, v482, v483, v484);
															break 'b88;
														}
													}
												} else {
													(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v393, v394, v395, v396, v397, v398, v399, v400, v401);
													break 'b88;
												}
											} else {
												(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v393, v394, v395, v396, v397, v398, v399, v400, v401);
												break 'b88;
											}
										} else {
											(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v393, v394, v395, v396, v397, v398, v399, v400, v401);
											break 'b88;
										}
									}
								}
								v443 = bic_r(v391, v141);
								v444 = any(&v443);
								if v444 {
									v577 = v392.wrapping_add(1u32);
									if v444 {
										if ((v577 < v154)) {
											(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401) = (v443, v577, v434, v435, v436, v437, v438, v439, v440, v441, v442);
											continue 'l74;
										} else {
											(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v434, v435, v436, v437, v438, v439, v440, v442, v441);
											break 'b69;
										}
									} else {
										(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v434, v435, v436, v437, v438, v439, v440, v442, v441);
										break 'b69;
									}
								} else {
									(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v434, v435, v436, v437, v438, v439, v440, v442, v441);
									break 'b69;
								}
							}
						} else {
							(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b69;
						}
					} else {
						(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b69;
					}
				}
				v426 = bic_r(v142, v141);
				v427 = any(&v426);
				if v427 {
					'b93: {
						v586 = add_r(splat(v158 as u32), mul_r(splat(4u32 as u32), v417));
						v588 = add_r(v586, mul_r(splat(4u32 as u32), v418));
						v590 = add_r(v588, mul_r(splat(4u32 as u32), v419));
						v592 = add_r(v590, mul_r(splat(4u32 as u32), v420));
						v594 = add_r(v592, mul_r(splat(4u32 as u32), v421));
						v596 = add_r(v594, mul_r(splat(4u32 as u32), v422));
						v598 = add_r(v596, mul_r(splat(4u32 as u32), v423));
						if v427 {
							if ((0u32 < v154)) {
								(v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618) = (v426, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v424, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l102: loop {
									'b119: {
										v620 = 2560u32.wrapping_add(24u32.wrapping_mul(v602));
										v623 = (((base_on(&v601, (v153.wrapping_add(((v620 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v627 = (((base_on(&v601, (v153.wrapping_add(((v620.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v631 = (((base_on(&v601, (v153.wrapping_add(((v620.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v631 != 0u32)) {
											v669 = bsl_r(v601, add_r(v603, splat(1u32 as u32)), v603);
											v670 = ibf69c089c19b898a(cx, fp.wrapping_add(47616), v601, v93, v150, v602, 0u32);
											v671 = lo::<2, 4>(v670);
											v672 = ibf69c089c19b898a(cx, fp.wrapping_add(47616), v601, v93, v150, v602, 1u32);
											v673 = lo::<2, 4>(v672);
											v674 = ceq_r(v604, splat(0u32 as u32));
											v676 = orr_r(v674, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v671.0[r]), vreinterpretq_s32_u32(v605.0[r])))));
											v677 = ceq_r(v671, v605);
											v681 = orr_r(v676, and_r(v677, clt_r(v673, v606)));
											v682 = and_r(v601, v681);
											v683 = bsl_r(v682, v671, v605);
											v684 = bsl_r(v682, v673, v606);
											v685 = bsl_r(v682, splat(v631 as u32), v604);
											(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v669, v685, v683, v684, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
											break 'b119;
										} else {
											v687 = any(&v601);
											if v687 {
												v689 = i34c8e9d26b0ac1c4(cx, fp.wrapping_add(47616), v601, v153, v154, v156, v602);
												if v687 {
													if ((0u32 < v627)) {
														(v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705) = (v601, 0u32, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
														'l147: loop {
															'b174: {
																'b165: {
																	v706 = v623.wrapping_add(v693);
																	v711 = (((base_on(&v692, (v153.wrapping_add(((v156.wrapping_add(4u32.wrapping_mul(v706)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v715 = (((base_on(&v692, (v153.wrapping_add(((v711.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v716 = v711.wrapping_add(48u32);
																	v717 = i2f101c090d7a5ba4(cx, fp.wrapping_add(47616), v692, v153, v711);
																	if v689 {
																		if ((v717 == 3u32)) {
																			(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705);
																			break 'b174;
																		} else {
																			break 'b165;
																		}
																	} else {
																		break 'b165;
																	}
																}
																v744 = any(&v692);
																if v744 {
																	v748 = v153.wrapping_add(((v711.wrapping_add(8u32) as u64)));
																	v749 = (((v748 as u64)) as *const u32).read_unaligned();
																	(v752, v753, v754) = (v692, 0u32, splat(4294967295u32 as u32));
																	'l184: loop {
																		'b198: {
																			v755 = any(&v752);
																			if v755 {
																				'b201: {
																					v783 = (v753 < 8u32);
																					if v783 {
																						v787 = bsl_r(v752, ceq_r(v754, splat(4294967295u32 as u32)), splat(if v783 { u32::MAX } else { 0 }));
																						v790 = v787;
																						break 'b201;
																					} else {
																						v790 = splat(if v783 { u32::MAX } else { 0 });
																						break 'b201;
																					}
																				}
																				v791 = v790;
																				v792 = and_r(v752, v791);
																				v793 = any(&v792);
																				if v793 {
																					'b217: {
																						if ((v749 != 0u32)) {
																							v803 = (((v153.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v753))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v803 == v749)) {
																								v807 = bsl_r(v792, splat(v753 as u32), v754);
																								v810 = v807;
																								break 'b217;
																							} else {
																								v810 = v754;
																								break 'b217;
																							}
																						} else {
																							v810 = v754;
																							break 'b217;
																						}
																					}
																					v811 = bic_r(v792, v141);
																					v812 = any(&v811);
																					if v812 {
																						v814 = v753.wrapping_add(1u32);
																						(v752, v753, v754) = (v811, v814, v810);
																						continue 'l184;
																					} else {
																						v757 = v810;
																						break 'b198;
																					}
																				} else {
																					v757 = v754;
																					break 'b198;
																				}
																			} else {
																				v757 = v754;
																				break 'b198;
																			}
																		}
																		'b206: {
																			v758 = bic_r(v692, v141);
																			if any(&v758) { (((v153.wrapping_add(((v711.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v757)[last(&v758)] as u32)); }
																			v763 = ceq_r(v757, splat(4294967295u32 as u32));
																			v764 = (v717 == 0u32);
																			v766 = and_r(v763, splat(if v764 { u32::MAX } else { 0 }));
																			v767 = and_r(v758, v766);
																			v769 = bsl_r(v767, add_r(v694, splat(1u32 as u32)), v694);
																			v772 = v153.wrapping_add(((v711.wrapping_add(28u32) as u64)));
																			v773 = (((base_on(&v758, (v772 as u64)) as u64)) as *const u32).read_unaligned();
																			v775 = cgt_r(splat(v773 as u32), v695);
																			v776 = and_r(v758, v775);
																			v777 = (((base_on(&v776, (v772 as u64)) as u64)) as *const u32).read_unaligned();
																			v778 = bsl_r(v776, splat(v777 as u32), v695);
																			v779 = i970536bf45044709(cx, fp.wrapping_add(47616), v758, v153, v711);
																			v781 = bsl_r(v758, add_r(v696, splat(v779 as u32)), v696);
																			if v764 {
																				v818 = bsl_r(v758, add_r(v697, splat(1u32 as u32)), v697);
																				v820 = add_r(splat(v158 as u32), mul_r(splat(4u32 as u32), v697));
																				{ let i = words2(v820); stj_u32(v758, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v818, v698, v699, v700, v701, v702, v703, v704, v705);
																				break 'b206;
																			} else {
																				if ((v717 == 1u32)) {
																					v839 = bsl_r(v758, add_r(v698, splat(1u32 as u32)), v698);
																					v841 = add_r(v586, mul_r(splat(4u32 as u32), v698));
																					{ let i = words2(v841); stj_u32(v758, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v839, v699, v700, v701, v702, v703, v704, v705);
																					break 'b206;
																				} else {
																					'b223: {
																						v846 = (v717 == 2u32);
																						if v846 {
																							'b229: {
																								v851 = (((base_on(&v758, (v153.wrapping_add(((v716.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																								v852 = (((base_on(&v758, (v748 as u64)) as u64)) as *const u32).read_unaligned();
																								v853 = (v851 == v852);
																								if v853 {
																									v866 = splat(if v853 { u32::MAX } else { 0 });
																									break 'b229;
																								} else {
																									v863 = i0c1d066585f8bdbd(cx, fp.wrapping_add(49664), v758, v153, v154, v156, v851, v852);
																									v864 = bsl_r(v758, splat(if v863 { u32::MAX } else { 0 }), splat(if v853 { u32::MAX } else { 0 }));
																									v866 = v864;
																									break 'b229;
																								}
																							}
																							v867 = bsl_r(v758, v866, splat(if v846 { u32::MAX } else { 0 }));
																							v856 = v867;
																							break 'b223;
																						} else {
																							v856 = splat(if v846 { u32::MAX } else { 0 });
																							break 'b223;
																						}
																					}
																					'b237: {
																						v857 = v856;
																						v858 = and_r(v758, v857);
																						v859 = bic_r(v758, v857);
																						v860 = any(&v858);
																						if v860 {
																							v870 = bsl_r(v858, add_r(v699, splat(1u32 as u32)), v699);
																							v872 = add_r(v588, mul_r(splat(4u32 as u32), v699));
																							{ let i = words2(v872); stj_u32(v858, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v878 = v870;
																							break 'b237;
																						} else {
																							v878 = v699;
																							break 'b237;
																						}
																					}
																					v879 = any(&v859);
																					if v879 {
																						if v846 {
																							v884 = bsl_r(v859, add_r(v700, splat(1u32 as u32)), v700);
																							v886 = add_r(v588, mul_r(splat(4u32 as u32), v700));
																							{ let i = words2(v886); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v884, v701, v702, v703, v704, v705);
																							break 'b206;
																						} else {
																							if ((v717 == 3u32)) {
																								v894 = bsl_r(v859, add_r(v701, splat(1u32 as u32)), v701);
																								v896 = add_r(v590, mul_r(splat(4u32 as u32), v701));
																								{ let i = words2(v896); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v894, v702, v703, v704, v705);
																								break 'b206;
																							} else {
																								if ((v717 == 4u32)) {
																									v904 = bsl_r(v859, add_r(v702, splat(1u32 as u32)), v702);
																									v906 = add_r(v592, mul_r(splat(4u32 as u32), v702));
																									{ let i = words2(v906); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v904, v703, v704, v705);
																									break 'b206;
																								} else {
																									if ((v717 == 5u32)) {
																										v914 = bsl_r(v859, add_r(v703, splat(1u32 as u32)), v703);
																										v916 = add_r(v594, mul_r(splat(4u32 as u32), v703));
																										{ let i = words2(v916); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v702, v914, v704, v705);
																										break 'b206;
																									} else {
																										if ((v717 == 6u32)) {
																											v924 = bsl_r(v859, add_r(v704, splat(1u32 as u32)), v704);
																											v926 = add_r(v596, mul_r(splat(4u32 as u32), v704));
																											{ let i = words2(v926); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v702, v703, v924, v705);
																											break 'b206;
																										} else {
																											v932 = bsl_r(v859, add_r(v705, splat(1u32 as u32)), v705);
																											v934 = add_r(v598, mul_r(splat(4u32 as u32), v705));
																											{ let i = words2(v934); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v702, v703, v704, v932);
																											break 'b206;
																										}
																									}
																								}
																							}
																						}
																					} else {
																						(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v702, v703, v704, v705);
																						break 'b206;
																					}
																				}
																			}
																		}
																		'b220: {
																			v836 = any(&v758);
																			if v836 {
																				if ((0u32 < v715)) {
																					(v939, v940) = (splat(v716 as u32), 0u32);
																					'l226: loop {
																						v941 = add_r(v939, splat(8u32 as u32));
																						v944 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v758, v941), 1);
																						v949 = bsl_r(v758, add_r(v939, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v944)))), v939);
																						if v836 {
																							v959 = v940.wrapping_add(1u32);
																							if v836 {
																								if ((v959 < v715)) {
																									(v939, v940) = (v949, v959);
																									continue 'l226;
																								} else {
																									v951 = v949;
																									break 'b220;
																								}
																							} else {
																								v951 = v949;
																								break 'b220;
																							}
																						} else {
																							v951 = v949;
																							break 'b220;
																						}
																					}
																				} else {
																					v951 = splat(v716 as u32);
																					break 'b220;
																				}
																			} else {
																				v951 = splat(v716 as u32);
																				break 'b220;
																			}
																		}
																		'b240: {
																			'b236: {
																				if ((v717 < 4u32)) {
																					if v689 {
																						break 'b240;
																					} else {
																						break 'b236;
																					}
																				} else {
																					break 'b236;
																				}
																			}
																			if ((v717 >= 4u32)) {
																				v980 = ib4c7a34c0d1e5999(cx, fp.wrapping_add(47616), v758, v153, v711);
																				if v980 {
																					break 'b240;
																				} else {
																					(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v769, v778, v781, v827, v828, v829, v830, v831, v832, v833, v834, v835);
																					break 'b174;
																				}
																			} else {
																				(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v769, v778, v781, v827, v828, v829, v830, v831, v832, v833, v834, v835);
																				break 'b174;
																			}
																		}
																		v967 = add_r(v951, splat(12u32 as u32));
																		v969 = add64(splat64(v153 as u64), cat_w(v967, R([vdupq_n_u32(0); 2])));
																		v970 = ld_u32(base_on(&v758, 0u64.wrapping_add((v153 as u64))), ix_on(v758, v967), 1);
																		{ let i = words2(v967); stj_u32(v758, orr_r(v970, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v769, v778, v781, v827, v828, v829, v830, v831, v832, v833, v834, v835);
																		break 'b174;
																	}
																} else {
																	(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705);
																	break 'b174;
																}
															}
															v736 = bic_r(v692, v141);
															v737 = any(&v736);
															if v737 {
																v985 = v693.wrapping_add(1u32);
																if v737 {
																	if ((v985 < v627)) {
																		(v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705) = (v736, v985, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735);
																		continue 'l147;
																	} else {
																		(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735);
																		break 'b119;
																	}
																} else {
																	(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735);
																	break 'b119;
																}
															} else {
																(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735);
																break 'b119;
															}
														}
													} else {
														(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
														break 'b119;
													}
												} else {
													(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
													break 'b119;
												}
											} else {
												(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
												break 'b119;
											}
										}
									}
									v665 = bic_r(v601, v141);
									v666 = any(&v665);
									if v666 {
										v993 = v602.wrapping_add(1u32);
										if v666 {
											if ((v993 < v154)) {
												(v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618) = (v665, v993, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664);
												continue 'l102;
											} else {
												(v634, v635, v636, v637, v638, v639, v640) = (v649, v654, v653, v655, v650, v651, v652);
												break 'b93;
											}
										} else {
											(v634, v635, v636, v637, v638, v639, v640) = (v649, v654, v653, v655, v650, v651, v652);
											break 'b93;
										}
									} else {
										(v634, v635, v636, v637, v638, v639, v640) = (v649, v654, v653, v655, v650, v651, v652);
										break 'b93;
									}
								}
							} else {
								(v634, v635, v636, v637, v638, v639, v640) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b93;
							}
						} else {
							(v634, v635, v636, v637, v638, v639, v640) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b93;
						}
					}
					v641 = bic_r(v426, v141);
					v642 = any(&v641);
					if v642 {
						'b122: {
							v1001 = v153.wrapping_add(508u64);
							v1002 = ie384e6843dae1584(cx, fp.wrapping_add(47616), v641, v153, v154);
							(((v1001 as u64)) as *mut u32).write_unaligned((words2(v1002)[last(&v641)] as u32));
							(((v153.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words2(v634)[last(&v641)] as u32));
							(((v153.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v635)[last(&v641)] as u32));
							(((v153.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v417)[last(&v641)] as u32));
							(((v157 as u64)) as *mut u32).write_unaligned(v158);
							(((v153.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned((words2(v418)[last(&v641)] as u32));
							(((v153.wrapping_add(548u64) as u64)) as *mut u32).write_unaligned((words2(v586)[last(&v641)] as u32));
							(((v153.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned((words2(v419)[last(&v641)] as u32));
							(((v153.wrapping_add(556u64) as u64)) as *mut u32).write_unaligned((words2(v588)[last(&v641)] as u32));
							(((v153.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned((words2(v420)[last(&v641)] as u32));
							(((v153.wrapping_add(564u64) as u64)) as *mut u32).write_unaligned((words2(v590)[last(&v641)] as u32));
							(((v153.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v636)[last(&v641)] as u32));
							(((v153.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned((words2(v424)[last(&v641)] as u32));
							(((v153.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned((words2(v637)[last(&v641)] as u32));
							v1029 = v153.wrapping_add(576u64);
							(((v1029 as u64)) as *mut u32).write_unaligned((words2(add_r(v421, v422))[last(&v641)] as u32));
							(((v153.wrapping_add(580u64) as u64)) as *mut u32).write_unaligned((words2(v592)[last(&v641)] as u32));
							v1034 = v153.wrapping_add(592u64);
							(((v1034 as u64)) as *mut u32).write_unaligned((words2(add_r(v423, v425))[last(&v641)] as u32));
							(((v153.wrapping_add(596u64) as u64)) as *mut u32).write_unaligned((words2(v596)[last(&v641)] as u32));
							v1040 = cne_r(v638, splat(0u32 as u32));
							v1041 = and_r(v641, v1040);
							v1042 = any(&v1041);
							if v1042 {
								(((v153.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v638)[last(&v1041)] as u32));
								(((v153.wrapping_add(500u64) as u64)) as *mut i32).write_unaligned((words2(v639)[last(&v1041)] as i32));
								(((v153.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words2(v640)[last(&v1041)] as u32));
								break 'b122;
							} else {
								break 'b122;
							}
						}
						v1053 = v118.wrapping_add(412u64);
						v1055 = (((v153.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
						(((v1053 as u64)) as *mut u32).write_unaligned(v1055.wrapping_sub(320u32));
						v1059 = cne_r(v634, splat(0u32 as u32));
						v1060 = and_r(v641, v1059);
						v1061 = any(&v1060);
						if v1061 {
							(((v119 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v638))[last(&v1060)] as u32));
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
			} else {
				return ;
			}
		}
	}
}

/// `chains_finish_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib7091b8d3469c89f(cx: Cx) {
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
	ia05ae8000b03f5c1(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_pv_head_rel`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib71e1b0509d3c4ee(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<4> {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v75: R<4>;
	'b5: {
		v0 = k;
		v14 = add64(a1, splat64(28u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = ceq_r(v15, splat(0u32 as u32));
		v18 = and_r(v0, v17);
		v20 = lda_u64(add64(a1, splat64(16u64 as u64)), v18);
		v21 = bic_r(v0, v18);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = add64(a1, splat64(32u64 as u64));
				v25 = lda_u32(v24, v21);
				v29 = lda_u32_o(add64(a0, cat_w(add_r(v25, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v21);
				v30 = lda_u32(v24, v21);
				v34 = lda_u32_o(add64(a0, cat_w(add_r(v30, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v21);
				v35 = lda_u32(v14, v21);
				v37 = ceq_r(v35, splat(1u32 as u32));
				v38 = and_r(v21, v37);
				v39 = any(&v38);
				if v39 {
					v45 = lda_u32(add64(a1, splat64(24u64 as u64)), v38);
					v47 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v52 = bsl_w(v38, cat_w(orr_r(v47, add_r(mul_r(splat(4u32 as u32), v29), splat(2u32 as u32))), R([vdupq_n_u32(0); 2])), v20);
					v53 = orr_r(v18, v38);
					(v56, v57) = (v53, v52);
					break 'b6;
				} else {
					(v56, v57) = (v18, v20);
					break 'b6;
				}
			}
			v58 = bic_r(v21, v56);
			v59 = any(&v58);
			if v59 {
				v62 = lda_u32(add64(a1, splat64(24u64 as u64)), v58);
				v63 = ceq_r(v34, splat(3u32 as u32));
				v66 = orr_r(v63, ceq_r(v34, splat(4u32 as u32)));
				v67 = bic_r(v58, v66);
				v68 = bsl_r(v67, splat(0u32 as u32), splat(1u32 as u32));
				v70 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
				v75 = bsl_w(v58, cat_w(orr_r(v70, add_r(mul_r(splat(4u32 as u32), v29), v68)), R([vdupq_n_u32(0); 2])), v57);
				v42 = v75;
				break 'b5;
			} else {
				v42 = v57;
				break 'b5;
			}
		} else {
			v42 = v20;
			break 'b5;
		}
	}
	return v42;
}

/// `sk_byte`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib723d6d4fa0ef4f2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v40: R<4>;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: R<4>;
	let mut v6: R<2>;
	let mut v8: u8;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v23: R<2>;
	let mut v24: u8;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v2 = k;
		v40 = fla((fp as u64).wrapping_add(0), 4);
		v41 = (fp as u64).wrapping_add(0);
		v42 = a0.wrapping_sub(v41);
		v43 = add64(v40, splat64(v42 as u64));
		v6 = R([vdupq_n_u32(0); 2]);
		v8 = 0u8;
		v10 = add64(v43, splat64(256u64 as u64));
		v11 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v42 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r))));
		v13 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v42 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
		v15 = cge_r(v11, v13);
		v16 = and_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			{ let v = and_r(splat(if false { u32::MAX } else { 0 }), splat(1)); stj_u8(v16, v, |j| (((fp as u64).wrapping_add(0).wrapping_add((v42 as u64)).wrapping_add(512u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
			(v23, v24) = (v16, 0u8);
			break 'b3;
		} else {
			(v23, v24) = (v6, v8);
			break 'b3;
		}
	}
	'b6: {
		v25 = bic_r(v2, v23);
		v26 = any(&v25);
		if v26 {
			v28 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v42 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v42 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
			v29 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v42 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r))));
			{ let v = add_r(v29, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v42 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v25, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v42 as u64)).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v34 = lda_u8_o(add64(v28, cat_w(v29, R([vdupq_n_u32(0); 2]))), v25);
			v35 = bsl_r(v25, v34, splat(v24 as u32));
			v38 = v35;
			break 'b6;
		} else {
			v38 = splat(v24 as u32);
			break 'b6;
		}
	}
	return v38;
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib75eac28f01f3d22(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b3: {
		v4 = k;
		v14 = add_r(a1, splat(4u32 as u32));
		v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v14), 1);
		v22 = cne_r(and_r(eq64(cat_w(v17, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v22);
		v25 = bsl_r(v23, splat(1u32 as u32), splat(0u32 as u32));
		v26 = any(&v24);
		if v26 {
			v29 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
			v32 = and_r(v29, add_r(v17, splat(((18446744073709551615u64 as u32)) as u32)));
			v35 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, a1), 1);
			v37 = v35;
			v38 = add_r(a1, splat(0u32 as u32));
			v40 = and_r(v38, splat(((18446744073709551608u64 as u32)) as u32));
			v42 = add_r(v40, mul_r(v37, splat(8u32 as u32)));
			v44 = add_r(v42, R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
			v47 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, v44), 1);
			v48 = i11722694dbd53e5b(cx, fp.wrapping_add(7680), v24, a0, a1, a2);
			v53 = cne_r(and_r(eq64(and_r(v47, v48), v48), splat(1)), splat((0i64 as i32) as u32));
			v54 = bic_r(v24, v53);
			v56 = bsl_r(v24, bsl_r(v54, splat(0u32 as u32), splat(1u32 as u32)), v25);
			v59 = v56;
			break 'b3;
		} else {
			v59 = v25;
			break 'b3;
		}
	}
	return v59;
}

/// `wv_xv`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib7730fa1552bc19e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u32;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v13 = 0i64;
		v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(272u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(276u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(280u64) as u64)) as *const u32).read_unaligned();
		v26 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2)));
		v27 = add_r(a1, splat(v26 as u32));
		v30 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v27), 1);
		v32 = ceq_r(v30, splat(1u32 as u32));
		v33 = and_r(v0, v32);
		v34 = any(&v33);
		if v34 {
			v36 = i544cfae13e0f7bd6(cx, fp.wrapping_add(10752), v33, a0, a2);
			v37 = i0262112fb0702aae(cx, fp.wrapping_add(10752), v33, a0, v17, v19, v21, v23, v36);
			(v40, v41) = (v33, v37);
			break 'b3;
		} else {
			(v40, v41) = (v4, splat64(v13 as u64));
			break 'b3;
		}
	}
	'b6: {
		v42 = bic_r(v0, v40);
		v43 = any(&v42);
		if v43 {
			v45 = i4d69903ba2435863(cx, fp.wrapping_add(10752), v42, a0, v27);
			v46 = bsl_w(v42, v45, v41);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v41;
			break 'b6;
		}
	}
	return v49;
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

/// `consolidate_pscan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib786a3a5ceff150a(cx: Cx) {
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
	i011e7b3f9410b99c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

