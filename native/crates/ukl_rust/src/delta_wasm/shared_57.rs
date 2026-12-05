//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_semi_count`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibdcaa88188e0d1ea(cx: Cx) {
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
	i85af069d112979da(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_px_first`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibddd4909f02604b6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> bool {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v21: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v22: u32;
	let mut v24: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: bool;
	let mut v38: R<2>;
	let mut v55: bool;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v58: bool;
	let mut v61: bool;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v67: bool;
	let mut v65: bool;
	let mut v103: u32;
	let mut v68: bool;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: bool;
	let mut v46: R<2>;
	let mut v47: u32;
	let mut v72: bool;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v82: u32;
	let mut v85: bool;
	let mut v88: bool;
	let mut v91: bool;
	let mut v97: bool;
	let mut v95: bool;
	let mut v98: bool;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v15 = false;
		if ((0u32 <= a3)) {
			(v18, v19, v20, v21) = (v3, 0u32, v15, v11);
			'l3: loop {
				'b9: {
					v22 = ib17655f8dc0064e3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, v19);
					v24 = (((base_on(&v18, (a0.wrapping_add(488u64) as u64)) as u64)) as *const u32).read_unaligned();
					v29 = (((base_on(&v18, (a0.wrapping_add(((v24.wrapping_add(4u32.wrapping_mul(v22)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v33 = (((base_on(&v18, (a0.wrapping_add(((v29.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v34 = any(&v18);
					if v34 {
						'b12: {
							v55 = (1u32 < v33);
							if v55 {
								'b15: {
									v58 = (v19 < a3);
									if v58 {
										v67 = v58;
										break 'b15;
									} else {
										v65 = if any(&v18) { ((1u32 < a4)) } else { v58 };
										v67 = v65;
										break 'b15;
									}
								}
								v68 = if any(&v18) { v67 } else { v55 };
								v61 = v68;
								break 'b12;
							} else {
								v61 = v55;
								break 'b12;
							}
						}
						if v61 {
							(v43, v44, v45, v46) = (v18, 1u32, v20, v21);
							'l20: loop {
								'b25: {
									v47 = id507bba03b538481(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, a0, a1, a2, v19, v44);
									if ((v47 == a5)) {
										v72 = if any(&v43) { false } else { v45 };
										v73 = orr_r(v46, v43);
										(v76, v77) = (v73, v72);
										break 'b25;
									} else {
										(v76, v77) = (v46, v45);
										break 'b25;
									}
								}
								v78 = bic_r(v43, v76);
								v79 = any(&v78);
								if v79 {
									v82 = if any(&v78) { v44.wrapping_add(1u32) } else { v44 };
									if v79 {
										'b34: {
											v85 = (v82 < v33);
											if v85 {
												'b35: {
													v88 = (v19 < a3);
													if v88 {
														v97 = v88;
														break 'b35;
													} else {
														v95 = if any(&v78) { ((v82 < a4)) } else { v88 };
														v97 = v95;
														break 'b35;
													}
												}
												v98 = if any(&v78) { v97 } else { v85 };
												v91 = v98;
												break 'b34;
											} else {
												v91 = v85;
												break 'b34;
											}
										}
										if v91 {
											(v43, v44, v45, v46) = (v78, v82, v77, v76);
											continue 'l20;
										} else {
											(v50, v51) = (v76, v77);
											break 'b9;
										}
									} else {
										(v50, v51) = (v76, v77);
										break 'b9;
									}
								} else {
									(v50, v51) = (v76, v77);
									break 'b9;
								}
							}
						} else {
							(v50, v51) = (v21, v20);
							break 'b9;
						}
					} else {
						(v50, v51) = (v21, v20);
						break 'b9;
					}
				}
				v52 = bic_r(v18, v50);
				v53 = any(&v52);
				if v53 {
					v103 = if any(&v52) { v19.wrapping_add(1u32) } else { v19 };
					if v53 {
						if ((v103 <= a3)) {
							(v18, v19, v20, v21) = (v52, v103, v51, v50);
							continue 'l3;
						} else {
							(v36, v37) = (v50, v51);
							break 'b4;
						}
					} else {
						(v36, v37) = (v50, v51);
						break 'b4;
					}
				} else {
					(v36, v37) = (v50, v51);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v11, v15);
			break 'b4;
		}
	}
	v38 = bic_r(v3, v36);
	return (if any(&v38) { true } else { v37 });
}

/// `ch_arity`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibde36c9263b7f173(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: i64, a3: i64, a4: i64) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v25: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v25 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v18 = (cx.fp as u64).wrapping_add(19968);
			ibb008a732c028f64(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v13, 0u32, a1, 1u32, a2);
			v20 = (cx.fp as u64).wrapping_add(63488);
			core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 368);
			cpy(at((cx.fp as u64).wrapping_add(8192), iota(0), 368), [(v18 as u64); 8], &v0, 368);
			v23 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v17);
			(v27, v28, v29) = (v0, v23, splat(0u32 as u32));
			'l4: loop {
				v30 = any(&v27);
				if v30 {
					v33 = cne_r(v28, splat(4294967295u32 as u32));
					v34 = and_r(v27, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v34, a0, v13, v28);
							v39 = fla((cx.fp as u64).wrapping_add(39168), 80);
							i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v34, a0, v38);
							v41 = fla((cx.fp as u64).wrapping_add(51200), 80);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v34, 80);
							v43 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v34, v39, v28, splat(2u32 as u32));
							v44 = eq64(v43, splat64(a3 as u64));
							v45 = v44;
							v46 = and_r(v34, v45);
							v47 = any(&v46);
							if v47 {
								v50 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v46, a0, v13, v28);
								i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v46, a0, v50);
								cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v46, 80);
								v53 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v46, v39, v28, splat(3u32 as u32));
								v55 = bsl_r(v46, eq64(v53, splat64(a4 as u64)), v44);
								v58 = v55;
								break 'b11;
							} else {
								v58 = v44;
								break 'b11;
							}
						}
						v59 = v58;
						v60 = and_r(v34, v59);
						v62 = bsl_r(v60, add_r(v29, splat(1u32 as u32)), v29);
						if v35 {
							v64 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v34, v17);
							v65 = bsl_r(v34, v64, v28);
							(v27, v28, v29) = (v34, v65, v62);
							continue 'l4;
						} else {
							v25 = v62;
							break 'b3;
						}
					} else {
						v25 = v29;
						break 'b3;
					}
				} else {
					v25 = v29;
					break 'b3;
				}
			}
		}
	}
	return v25;
}

/// `ch_reaches`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibdfad9ffa371dc18(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v2: R<2>;
	let mut v15: bool;
	let mut v16: bool;
	let mut v18: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v28: bool;
	let mut v40: bool;
	let mut v32: u32;
	let mut v53: bool;
	let mut v43: u32;
	let mut v44: bool;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v64: u32;
	let mut v65: bool;
	let mut v68: bool;
	let mut v176: bool;
	let mut v59: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v178: u32;
	let mut v179: bool;
	let mut v162: u32;
	let mut v83: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v181: u32;
	let mut v184: u64;
	let mut v185: u32;
	let mut v195: u32;
	let mut v200: u32;
	let mut v204: u32;
	let mut v210: bool;
	let mut v95: u32;
	let mut v211: u32;
	let mut v97: u32;
	let mut v101: u32;
	let mut v102: bool;
	let mut v216: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v119: bool;
	let mut v125: u32;
	let mut v130: u32;
	let mut v134: u32;
	let mut v140: u32;
	let mut v154: u32;
	let mut v109: bool;
	let mut v149: u32;
	'b4: {
		v2 = k;
		v15 = false;
		v16 = (0u32 < a1);
		if v16 {
			v18 = 0u32;
			'l3: loop {
				v23 = a0.wrapping_add(((2656u32.wrapping_add(16u32.wrapping_mul(v18)).wrapping_add(8u32) as u64)));
				v24 = (((v23 as u64)) as *const u32).read_unaligned();
				(((v23 as u64)) as *mut u32).write_unaligned(((v24 & ((!4u32)))));
				v28 = any(&v2);
				if v28 {
					v32 = v18.wrapping_add(1u32);
					if v28 {
						if ((v32 < a1)) {
							v18 = v32;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v40 = any(&v2);
			if v40 {
				if v16 {
					(v43, v44) = (0u32, false);
					'l16: loop {
						'b24: {
							v46 = 2656u32.wrapping_add(16u32.wrapping_mul(v43));
							v50 = (((a0.wrapping_add(((v46.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v51 = (v50 == 0u32);
							if v51 {
								v64 = (((a0.wrapping_add(((v46.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v65 = (v64 > 0u32);
								v68 = v65;
								break 'b24;
							} else {
								v68 = v51;
								break 'b24;
							}
						}
						'b32: {
							if ((!v68)) {
								v59 = v44;
								break 'b32;
							} else {
								v74 = a0.wrapping_add(((v46.wrapping_add(8u32) as u64)));
								v75 = (((v74 as u64)) as *const u32).read_unaligned();
								if ((((v75 & 4u32)) != 0u32)) {
									v59 = v44;
									break 'b32;
								} else {
									if v40 {
										v83 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
										v88 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v83)) as u64))) as u64)) as *const u32).read_unaligned();
										v92 = (((a0.wrapping_add(((v88.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if v40 {
											if v16 {
												v95 = 0u32;
												'l55: loop {
													'b62: {
														v97 = 2656u32.wrapping_add(16u32.wrapping_mul(v95));
														v101 = (((a0.wrapping_add(((v97.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v102 = (v101 == 0u32);
														if v102 {
															v115 = (((a0.wrapping_add(((v97.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v116 = (v115 > 0u32);
															v119 = v116;
															break 'b62;
														} else {
															v119 = v102;
															break 'b62;
														}
													}
													'b67: {
														if ((!v119)) {
															break 'b67;
														} else {
															'b74: {
																v125 = (((a0.wrapping_add(((v97 as u64))) as u64)) as *const u32).read_unaligned();
																v130 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v125)) as u64))) as u64)) as *const u32).read_unaligned();
																v134 = (((a0.wrapping_add(((v130.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																if ((v134 != a3)) {
																	v140 = (((a0.wrapping_add(((v97.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((((v140 & 4u32)) == 0u32)) {
																		break 'b67;
																	} else {
																		break 'b74;
																	}
																} else {
																	break 'b74;
																}
															}
															v109 = i4e664a4b9e209047(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2, v95, v92);
															if ((!v109)) {
																break 'b67;
															} else {
																if v40 {
																	v149 = (((v74 as u64)) as *const u32).read_unaligned();
																	(((v74 as u64)) as *mut u32).write_unaligned(((v149 | 4u32)));
																	v59 = true;
																	break 'b32;
																} else {
																	break 'b67;
																}
															}
														}
													}
													if v40 {
														v154 = v95.wrapping_add(1u32);
														if v40 {
															if ((v154 < a1)) {
																v95 = v154;
																continue 'l55;
															} else {
																v59 = v44;
																break 'b32;
															}
														} else {
															v59 = v44;
															break 'b32;
														}
													} else {
														v59 = v44;
														break 'b32;
													}
												}
											} else {
												v59 = v44;
												break 'b32;
											}
										} else {
											v59 = v44;
											break 'b32;
										}
									} else {
										v59 = v44;
										break 'b32;
									}
								}
							}
						}
						if v40 {
							v162 = v43.wrapping_add(1u32);
							if v40 {
								if ((v162 < a1)) {
									(v43, v44) = (v162, v59);
									continue 'l16;
								} else {
									v53 = v59;
									break 'b13;
								}
							} else {
								v53 = v59;
								break 'b13;
							}
						} else {
							v53 = v59;
							break 'b13;
						}
					}
				} else {
					v53 = false;
					break 'b13;
				}
			} else {
				v53 = false;
				break 'b13;
			}
		}
		'b23: {
			if v40 {
				if v53 {
					continue 'l4;
				} else {
					break 'b23;
				}
			} else {
				break 'b23;
			}
		}
		'b31: {
			if v40 {
				if v40 {
					if v16 {
						(v178, v179) = (0u32, false);
						'l41: loop {
							'b54: {
								v181 = 2656u32.wrapping_add(16u32.wrapping_mul(v178));
								v184 = a0.wrapping_add(((v181.wrapping_add(8u32) as u64)));
								v185 = (((v184 as u64)) as *const u32).read_unaligned();
								if ((((v185 & 4u32)) != 0u32)) {
									v195 = (((a0.wrapping_add(((v181 as u64))) as u64)) as *const u32).read_unaligned();
									v200 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v195)) as u64))) as u64)) as *const u32).read_unaligned();
									v204 = (((a0.wrapping_add(((v200.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v204 == a4)) {
										v210 = true;
										break 'b54;
									} else {
										v210 = v179;
										break 'b54;
									}
								} else {
									v210 = v179;
									break 'b54;
								}
							}
							v211 = (((v184 as u64)) as *const u32).read_unaligned();
							(((v184 as u64)) as *mut u32).write_unaligned(((v211 & ((!4u32)))));
							if v40 {
								v216 = v178.wrapping_add(1u32);
								if v40 {
									if ((v216 < a1)) {
										(v178, v179) = (v216, v210);
										continue 'l41;
									} else {
										v176 = v210;
										break 'b31;
									}
								} else {
									v176 = v210;
									break 'b31;
								}
							} else {
								v176 = v210;
								break 'b31;
							}
						}
					} else {
						v176 = false;
						break 'b31;
					}
				} else {
					v176 = false;
					break 'b31;
				}
			} else {
				v176 = v15;
				break 'b31;
			}
		}
		return v176;
	}
}

/// `part_at`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibe91db9c8b42fe7f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v15: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v25: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	v0 = k;
	v7 = fla((cx.fp as u64).wrapping_add(2304), 24);
	v8 = lda_u64(a0, v0);
	v9 = add64(a0, splat64(56u64 as u64));
	v10 = lda_u32(v9, v0);
	v15 = lda_u32(add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64).wrapping_add(2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(2308), 24);
	v18 = lda_u64(a0, v0);
	v19 = lda_u32(v9, v0);
	v25 = lda_u32(add64(v18, cat_w(add_r(v19, mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64).wrapping_add(2308)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(2312), 24);
	v28 = lda_u64(a0, v0);
	v29 = add64(a0, splat64(48u64 as u64));
	v30 = lda_u32(v29, v0);
	v31 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v36 = lda_u32(add64(v28, cat_w(add_r(v30, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 2]))), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v36, |j| (((cx.fp as u64).wrapping_add(2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(2316), 24);
	v39 = lda_u64(a0, v0);
	v40 = lda_u32(v29, v0);
	v41 = ld_u32(((cx.fp as u64).wrapping_add(2308)) as *const u8, iota(0), 24);
	v46 = lda_u32(add64(v39, cat_w(add_r(v40, mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 2]))), v0);
	v47 = ld_u32(((cx.fp as u64).wrapping_add(2312)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u32(v0, sub_r(v46, v47), |j| (((cx.fp as u64).wrapping_add(2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v50 = fla((cx.fp as u64).wrapping_add(2320), 24);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(2308)) as *const u8, iota(0), 24);
	v52 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v53 = sub_r(v51, v52);
	v54 = ld_u32(((cx.fp as u64).wrapping_add(2316)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u32(v0, sub_r(v53, v54), |j| (((cx.fp as u64).wrapping_add(2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v57 = fla((cx.fp as u64).wrapping_add(2324), 24);
	v58 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v59 = ld_u32(((cx.fp as u64).wrapping_add(2312)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u32(v0, sub_r(v58, v59), |j| (((cx.fp as u64).wrapping_add(2324)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(3072), 24);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(2304), &v0, 24);
	return ;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibef39a2ccd949ddf(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v22: u32;
	let mut v38: u32;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v14 = ie10b97a32ef36d61(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, a3.wrapping_shr(10u32 as u32));
		v16 = i185960f8fc1070ab(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, ((a3 & 1023u32)), 1u32);
		v17 = (v16 as u32);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 < v22)) {
			v38 = v17;
			break 'b3;
		} else {
			v26 = if386a559d1b7bae3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, a3);
			v27 = (v26 as u32);
			v28 = v17.wrapping_sub(v22);
			v33 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v36 = v22.wrapping_add(v28.wrapping_mul(v33)).wrapping_add(v27);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibef59de6936855bd(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<2>;
	let mut v64: R<4>;
	let mut v65: u64;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v91: R<4>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v119: R<4>;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v121: R<2>;
	let mut v137: R<2>;
	'b5: {
		v8 = k;
		v23 = (l64(a0)[first(&v8) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v8, v25);
		v27 = (l64(a1)[first(&v8) & 7] as u64);
		v29 = eq64(a1, splat64(v27 as u64));
		v30 = bic_r(v8, v29);
		v31 = orr_r(v26, v30);
		v32 = (l64(a2)[first(&v8) & 7] as u64);
		v34 = eq64(a2, splat64(v32 as u64));
		v35 = bic_r(v8, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			v39 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
			v40 = i61e655eb1e92b75e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v39);
			v41 = mul_r(v39, splat(8u32 as u32));
			v42 = sub_r(a3, v41);
			v44 = ceq_r(v42, splat(0u32 as u32));
			v45 = and_r(v8, v44);
			v46 = lo::<2, 4>(v40);
			v47 = bic_r(v8, v45);
			v48 = any(&v47);
			if v48 {
				'b10: {
					v54 = i0dc7683d82c4ca85(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v47, a0, a1, a2, 1u32);
					v56 = ceq_r(v54, splat(1u32 as u32));
					v57 = and_r(v47, v56);
					v58 = any(&v57);
					if v58 {
						v62 = i0783f3ab1680bdc3(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v57, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v64 = i922ac44491f9db11(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v57, a0, v62, and_r(v41, splat(1023u32 as u32)), 8u32);
						v65 = (!0u64);
						v69 = shrv64(splat64(v65 as u64), and_r(lo::<2, 4>(cat_w(mul_r(sub_r(splat(7u32 as u32), v42), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
						v71 = and_r(v69, splat64(((!255u64)) as u64));
						v72 = and_r(v64, v71);
						v73 = mvn_r(v72);
						v81 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v73, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v73)), splat64(9259542123273814144u64 as u64)), v71), splat64(0u64 as u64));
						v82 = and_r(v57, v81);
						v83 = any(&v82);
						if v83 {
							v91 = and_r(v72, splat64(71777214294589695u64 as u64));
							v95 = bsl_w(v82, add64(v91, and_r(shr64(v72, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v72);
							v96 = and_r(v95, splat64(281470681808895u64 as u64));
							v100 = bsl_w(v82, add64(v96, and_r(shr64(v95, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v72);
							v101 = and_r(v100, splat64(4294967295u64 as u64));
							v107 = bsl_r(v82, (lo::<2, 4>(add64(v40, bsl_w(v82, add64(v101, shr64(v100, (32u64 as u32) % 64)), v72)))), v46);
							v108 = orr_r(v45, v82);
							(v86, v87) = (v108, v107);
							break 'b10;
						} else {
							(v86, v87) = (v45, v46);
							break 'b10;
						}
					} else {
						(v86, v87) = (v45, v46);
						break 'b10;
					}
				}
				v88 = bic_r(v47, v86);
				v89 = any(&v88);
				if v89 {
					v111 = add_r(v41, splat(1u32 as u32));
					(v114, v115, v116) = (v88, v111, v40);
					'l13: loop {
						'b18: {
							v117 = any(&v114);
							if v117 {
								v124 = cle_r(v115, a3);
								v125 = and_r(v114, v124);
								v126 = any(&v125);
								if v126 {
									v129 = iee53156ff1379430(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v125, a0, a1, a2, 1u32, v115);
									v131 = bsl_w(v125, add64(v116, v129), v116);
									v132 = bic_r(v125, v86);
									v133 = any(&v132);
									if v133 {
										v137 = bsl_r(v132, add_r(v115, splat(1u32 as u32)), v115);
										(v114, v115, v116) = (v132, v137, v131);
										continue 'l13;
									} else {
										v119 = v131;
										break 'b18;
									}
								} else {
									v119 = v116;
									break 'b18;
								}
							} else {
								v119 = v116;
								break 'b18;
							}
						}
						v121 = bsl_r(v88, (lo::<2, 4>(v119)), v87);
						v52 = v121;
						break 'b5;
					}
				} else {
					v52 = v87;
					break 'b5;
				}
			} else {
				v52 = v46;
				break 'b5;
			}
		} else {
			v50 = i07543c3c76a4c613(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v23, v27, v32, a3);
			v52 = v50;
			break 'b5;
		}
	}
	return v52;
}

/// `probe_may`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibf0536a030bd3bf2(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v22: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v55: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v36: R<2>;
	let mut v74: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v112: R<2>;
	let mut v115: i64;
	let mut v116: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v127: R<4>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v148: u32;
	let mut v144: R<4>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v164: R<2>;
	let mut v138: R<4>;
	let mut v139: u32;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v140: i64;
	let mut v142: R<4>;
	let mut v154: u32;
	let mut v157: u32;
	v8 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v22 = false;
	v23 = i24a3dd8a6cb40ccb(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
	v24 = add64(v23, splat64(432u64 as u64));
	v26 = lda_u32(add64(v24, splat64(24u64 as u64)), v8);
	(v28, v29, v30, v31) = (v8, splat(0u32 as u32), v12, splat(if v22 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(v29, v26);
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v46 = add_r(splat(64u32 as u32), mul_r(v29, splat(16u32 as u32)));
					v50 = lda_u32(add64(v24, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v41);
					v55 = lda_u64(add64(v23, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v29)), R([vdupq_n_u32(0); 2]))), v41);
					v58 = lda_u32(add64(v24, cat_w(v46, R([vdupq_n_u32(0); 2]))), v41);
					v60 = cne_r(and_r(v58, splat(16u32 as u32)), splat(0u32 as u32));
					v61 = v60;
					v62 = and_r(v41, v61);
					v63 = a0.wrapping_add(304u64);
					v64 = (((base_on(&v62, (v63 as u64)) as u64)) as *const u32).read_unaligned();
					v66 = and_r(v60, ceq_r(v50, splat(v64 as u32)));
					v68 = and_r(v66, ne64(v55, splat64(0u64 as u64)));
					(v71, v72, v73) = (v41, splat(0u32 as u32), v68);
					'l7: loop {
						'b12: {
							v74 = any(&v71);
							if v74 {
								v87 = and_r(clt_r(v72, v50), v73);
								v88 = and_r(v71, v87);
								v89 = any(&v88);
								if v89 {
									v96 = lda_u8(add64(v24, cat_w(add_r(add_r(v46, splat(8u32 as u32)), v72), R([vdupq_n_u32(0); 2]))), v88);
									v97 = v96;
									v99 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v106 = bsl_r(v88, ceq_r(v97, and_r((lo::<2, 4>(shrv64(splat64(v99 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v72), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v73);
									v107 = bic_r(v88, v30);
									v108 = any(&v107);
									if v108 {
										v112 = bsl_r(v107, add_r(v72, splat(1u32 as u32)), v72);
										(v71, v72, v73) = (v107, v112, v106);
										continue 'l7;
									} else {
										v76 = v106;
										break 'b12;
									}
								} else {
									v76 = v73;
									break 'b12;
								}
							} else {
								v76 = v73;
								break 'b12;
							}
						}
						'b19: {
							v77 = bic_r(v41, v30);
							v79 = ceq_r(v76, R([vdupq_n_u32(0); 2]));
							v80 = and_r(v77, v79);
							v81 = bic_r(v77, v80);
							v82 = bic_r(v81, v30);
							v83 = any(&v82);
							if v83 {
								'b22: {
									v115 = i951e916a019b7f22(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, a0, 0u32);
									v116 = (((v63 as u64)) as *const u32).read_unaligned();
									if ((v116 > 1u32)) {
										'b27: {
											if v83 {
												v148 = (((v63 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v148)) {
													(v138, v139) = (splat64(2611923443488327891u64 as u64), 0u32);
													'l28: loop {
														v140 = i951e916a019b7f22(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, a0, v139);
														v142 = id5365e1a4c6299fc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v138, ((v140 as u64)));
														if v83 {
															v154 = v139.wrapping_add(1u32);
															if v83 {
																v157 = (((v63 as u64)) as *const u32).read_unaligned();
																if ((v154 < v157)) {
																	(v138, v139) = (v142, v154);
																	continue 'l28;
																} else {
																	v144 = v142;
																	break 'b27;
																}
															} else {
																v144 = v142;
																break 'b27;
															}
														} else {
															v144 = v142;
															break 'b27;
														}
													}
												} else {
													v144 = splat64(2611923443488327891u64 as u64);
													break 'b27;
												}
											} else {
												v144 = splat64(2611923443488327891u64 as u64);
												break 'b27;
											}
										}
										v145 = id5365e1a4c6299fc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v144, 24301u64);
										v146 = v145;
										v127 = v146;
										break 'b22;
									} else {
										v127 = splat64(v115 as u64);
										break 'b22;
									}
								}
								v128 = lo::<2, 4>(v55);
								v130 = iac931384489f5fc6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v127);
								v131 = i47ac5759187fb97f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, v23, v128, v130);
								v133 = ceq_r(v131, splat(0u32 as u32));
								v134 = and_r(v82, v133);
								v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v31);
								v136 = orr_r(v30, v134);
								(v120, v121) = (v136, v135);
								break 'b19;
							} else {
								(v120, v121) = (v30, v31);
								break 'b19;
							}
						}
						v122 = bic_r(v41, v120);
						v123 = any(&v122);
						if v123 {
							v164 = bsl_r(v122, add_r(v29, splat(1u32 as u32)), v29);
							(v28, v29, v30, v31) = (v122, v164, v120, v121);
							continue 'l1;
						} else {
							(v34, v35) = (v120, v121);
							break 'b6;
						}
					}
				} else {
					(v34, v35) = (v30, v31);
					break 'b6;
				}
			} else {
				(v34, v35) = (v30, v31);
				break 'b6;
			}
		}
		v36 = bic_r(v8, v34);
		return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
	}
}

/// `consolidate_encruns_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibf0b76d2c7ca9ed9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<4>;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	'b3: {
		v3 = k;
		v10 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v11 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v13 = fla((cx.fp as u64).wrapping_add(52736), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(52736), &v3, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v3, 216);
		v16 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v18);
		v20 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v21 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v22 = fla((cx.fp as u64).wrapping_add(23296), 64);
		ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v19, v21);
		v24 = fla((cx.fp as u64).wrapping_add(35840), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35840), &v3, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v3, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v27);
		v29 = fla((cx.fp as u64).wrapping_add(25600), 104);
		v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v32 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v31);
		v33 = fla((cx.fp as u64).wrapping_add(32768), 64);
		cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v3, 64);
		v35 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
		v37 = lda_u32(add64(v35, splat64(4u64 as u64)), v3);
		v38 = fla((cx.fp as u64).wrapping_add(28928), 104);
		i1a16796d905d1a2f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v32 as u64), v10, v37);
		v40 = fla((cx.fp as u64).wrapping_add(58880), 104);
		cpyb((cx.fp as u64).wrapping_add(28928), (cx.fp as u64).wrapping_add(58880), &v3, 104);
		cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(28928), &v3, 104);
		cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v3, 64);
		v44 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
		v46 = lda_u32(add64(v44, splat64(8u64 as u64)), v3);
		v48 = cne_r(v46, splat(0u32 as u32));
		v49 = bic_r(v3, v48);
		v50 = any(&v49);
		if v50 {
			v52 = fla((cx.fp as u64).wrapping_add(25680), 104);
			v53 = ld_u32(((cx.fp as u64).wrapping_add(25680)) as *const u8, iota(0), 104);
			v54 = fla((cx.fp as u64).wrapping_add(25688), 104);
			v55 = ld_u32(((cx.fp as u64).wrapping_add(25688)) as *const u8, iota(0), 104);
			v57 = cgt_r(v55, splat(1u32 as u32));
			v58 = and_r(v49, v57);
			v59 = bic_r(v49, v57);
			v60 = ld_u32(((cx.fp as u64).wrapping_add(25688)) as *const u8, iota(0), 104);
			v63 = bsl_r(v49, mul_r(v53, bsl_r(v59, splat(1u32 as u32), v60)), splat(0u32 as u32));
			v66 = v63;
			break 'b3;
		} else {
			v66 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v66;
}

/// `consolidate_seal_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibf0ba32660ecb541(cx: Cx) {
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
	i3844997094e9ffdc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_key_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibf3585cdf9974774(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: i64, a3: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v18: R<2>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	v3 = k;
	v11 = idba3e241d524708e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v13, v14, v15) = (v3, splat(0u32 as u32), v11);
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v20 = clt_r(v14, splat(a3 as u32));
				v23 = and_r(v20, cne_r(v15, splat(4294967295u32 as u32)));
				v24 = and_r(v13, v23);
				v25 = any(&v24);
				if v25 {
					v28 = i6617463adf54605e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v24, a0, v15);
					v29 = id3896f58612c2134(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v24, a0, v15);
					v30 = ia8aad9b42f1c623a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v24, a0, a1, a2, false, v28, v29);
					v31 = bsl_r(v24, v30, v15);
					if v25 {
						v35 = bsl_r(v24, add_r(v14, splat(1u32 as u32)), v14);
						(v13, v14, v15) = (v24, v35, v31);
						continue 'l1;
					} else {
						v18 = v31;
						break 'b6;
					}
				} else {
					v18 = v15;
					break 'b6;
				}
			} else {
				v18 = v15;
				break 'b6;
			}
		}
		return v18;
	}
}

/// `sk_label_grow`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibf3c7d0a64575e61(cx: Cx, k: R<2>, a0: u64) {
	let mut v4: R<2>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v35: bool;
	let mut v37: u32;
	let mut v38: bool;
	let mut v40: u32;
	let mut v48: u32;
	let mut v93: u32;
	let mut v49: u64;
	let mut v52: u64;
	let mut v56: i64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u64;
	let mut v70: u64;
	let mut v94: u64;
	let mut v97: u64;
	let mut v102: bool;
	let mut v77: u32;
	let mut v85: u32;
	let mut v108: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v128: u32;
	let mut v132: i64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v143: u32;
	let mut v148: u64;
	let mut v156: bool;
	let mut v153: bool;
	let mut v158: u32;
	let mut v159: u64;
	let mut v162: u64;
	let mut v165: u64;
	let mut v168: u64;
	let mut v173: u32;
	v4 = k;
	v21 = a0.wrapping_add(48u64);
	v22 = (((v21 as u64)) as *const u64).read_unaligned();
	v23 = (v22 as u32);
	v24 = a0.wrapping_add(56u64);
	v25 = (((v24 as u64)) as *const u64).read_unaligned();
	if ((2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32))) <= v23)) {
		return ;
	} else {
		if ((v23 >= 2048u32)) {
			return ;
		} else {
			'b8: {
				v35 = (0u32 < v23);
				if v35 {
					v37 = 0u32;
					'l7: loop {
						'b14: {
							v38 = any(&v4);
							if v38 {
								v48 = 0u32;
								'l13: loop {
									v49 = a0.wrapping_add(18768u64);
									v52 = v49.wrapping_add((((v37 as u64)).wrapping_mul(16u64)));
									v56 = (((v52.wrapping_add((((v48 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
									v57 = (v56 as u64);
									v58 = a0.wrapping_add(51536u64);
									v59 = 4u32.wrapping_mul(v37);
									v61 = v59.wrapping_add(2u32.wrapping_mul(v48));
									v64 = v58.wrapping_add((((v61 as u64)).wrapping_mul(4u64)));
									(((v64 as u64)) as *mut u32).write_unaligned(((v57 as u32)));
									v70 = v58.wrapping_add((((v61.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									(((v70 as u64)) as *mut u32).write_unaligned(((v57.wrapping_shr(32u64 as u32) as u32)));
									if v38 {
										v77 = v48.wrapping_add(1u32);
										if v38 {
											if ((v77 < 2u32)) {
												v48 = v77;
												continue 'l13;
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
						}
						if v38 {
							v85 = v37.wrapping_add(1u32);
							if v38 {
								if ((v85 < v23)) {
									v37 = v85;
									continue 'l7;
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						} else {
							break 'b8;
						}
					}
				} else {
					break 'b8;
				}
			}
			'b16: {
				v40 = 2u32.wrapping_mul(v23);
				(((v21 as u64)) as *mut u64).write_unaligned(((v40 as u64)));
				if ((0u32 < v40)) {
					v93 = 0u32;
					'l15: loop {
						v94 = a0.wrapping_add(18768u64);
						v97 = v94.wrapping_add((((v93 as u64)).wrapping_mul(16u64)));
						(((v97.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
						(((v97.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
						v102 = any(&v4);
						if v102 {
							v108 = v93.wrapping_add(1u32);
							if v102 {
								if ((v108 < v40)) {
									v93 = v108;
									continue 'l15;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
				} else {
					break 'b16;
				}
			}
			(((v24 as u64)) as *mut u64).write_unaligned(0u64);
			if v35 {
				v116 = 0u32;
				'l31: loop {
					'b40: {
						v117 = a0.wrapping_add(51536u64);
						v118 = 4u32.wrapping_mul(v116);
						v122 = (((v117.wrapping_add((((v118 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v123 = (v122 as u64);
						v128 = (((v117.wrapping_add((((v118.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v132 = (((v123 | (((v128 as u64)).wrapping_shl(32u64 as u32)))) as i64);
						v137 = (((v117.wrapping_add((((v118.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v138 = (v137 as u64);
						v143 = (((v117.wrapping_add((((v118.wrapping_add(3u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v148 = (((((v138 | (((v143 as u64)).wrapping_shl(32u64 as u32)))) as i64)) as u64);
						if ((v132 == (-1i64 as i64))) {
							break 'b40;
						} else {
							v156 = any(&v4);
							if v156 {
								v158 = i05f1bc95d8effd0a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, v132);
								v159 = a0.wrapping_add(18768u64);
								v162 = v159.wrapping_add((((v158 as u64)).wrapping_mul(16u64)));
								(((v162.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v132);
								v165 = v162.wrapping_add(8u64);
								(((v165 as u64)) as *mut i64).write_unaligned(((v148 as i64)));
								v168 = (((v24 as u64)) as *const u64).read_unaligned();
								(((v24 as u64)) as *mut u64).write_unaligned(v168.wrapping_add(1u64));
								break 'b40;
							} else {
								break 'b40;
							}
						}
					}
					v153 = any(&v4);
					if v153 {
						v173 = v116.wrapping_add(1u32);
						if v153 {
							if ((v173 < v23)) {
								v116 = v173;
								continue 'l31;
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
	}
}

/// `wv_lost`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibf4b971d53e659de(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = i35676141fc7d7c47(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
			v25 = ceq_r(v24, splat(4294967295u32 as u32));
			v28 = v25;
			break 'b3;
		} else {
			v28 = splat(if v22 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v28;
}

/// `wv_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibf8be0eb7ba92b5d(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: i32, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v66: R<2>;
	let mut v57: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v80: R<2>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	{ let i = words2(v34); stj_u32(v2, mul_r(v44, splat(a4 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words2(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `item_digest`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibf91a70004ac28f8(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v27: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v29: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v30: R<4>;
	let mut v45: R<2>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u64(add64(a0, splat64(184u64 as u64)), v2);
			v18 = lda_u32(add64(v16, splat64(0u64 as u64)), v2);
			(v24, v25, v26) = (v2, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v27 = any(&v24);
					if v27 {
						v33 = clt_r(v25, v18);
						v34 = and_r(v24, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i748f21cf8c9fab23(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v34, a0, a1, v25);
							v40 = i6707d5b2d76dc0e7(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v34, 0u64, 0u32, v26, v38);
							v41 = bsl_w(v34, v40, v26);
							if v35 {
								v45 = bsl_r(v34, add_r(v25, splat(1u32 as u32)), v25);
								(v24, v25, v26) = (v34, v45, v41);
								continue 'l3;
							} else {
								v29 = v41;
								break 'b9;
							}
						} else {
							v29 = v26;
							break 'b9;
						}
					} else {
						v29 = v26;
						break 'b9;
					}
				}
				v30 = id5365e1a4c6299fc(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, 0u64, 0u32, v29, 24301u64);
				v22 = v30;
				break 'b4;
			}
		} else {
			v20 = i7280b9682213e8fb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `order_passes`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibf9496563a6ad8e7(cx: Cx) {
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
	i47eb0211599e7c4d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `po_waits_on`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibfd3103a7a948e7e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: bool, a5: R<2>, a6: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v26: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v132: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: R<4>;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: R<2>;
	v4 = k;
	v13 = R([vdupq_n_u32(0); 2]);
	v16 = false;
	(v18, v19, v20, v21) = (v4, splat(0u32 as u32), v13, splat(if v16 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = lda_u32(add64(a1, splat64(52u64 as u64)), v18);
				v32 = clt_r(v19, v30);
				v33 = and_r(v18, v32);
				v34 = any(&v33);
				if v34 {
					'b9: {
						v37 = ceq_r(v19, a2);
						v38 = v37;
						v39 = bic_r(v33, v38);
						if a4 {
							v46 = bsl_r(v39, eq64(and_r(shrv64(a3, and_r(lo::<2, 4>(cat_w(v19, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if a4 { u32::MAX } else { 0 }));
							v49 = v46;
							break 'b9;
						} else {
							v49 = splat(if a4 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					'b12: {
						v50 = orr_r(v37, v49);
						v51 = v50;
						v52 = bic_r(v33, v51);
						v53 = any(&v52);
						if v53 {
							v55 = if98fb5378ce75d9d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v52, a0, a1, v19);
							v57 = bsl_r(v52, ceq_r(v55, R([vdupq_n_u32(0); 2])), v50);
							v60 = v57;
							break 'b12;
						} else {
							v60 = v50;
							break 'b12;
						}
					}
					'b17: {
						v61 = v60;
						v62 = and_r(v33, v61);
						v63 = bic_r(v33, v62);
						v64 = bic_r(v63, v20);
						v65 = any(&v64);
						if v65 {
							'b18: {
								v67 = a5;
								v68 = and_r(v64, v67);
								v69 = any(&v68);
								if v69 {
									v77 = id57848db434f4ec2(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v68, a0, a1, v19);
									v79 = eq64(v77, a6);
									v80 = and_r(v68, v79);
									v81 = bsl_r(v80, splat(if true { u32::MAX } else { 0 }), v21);
									v82 = orr_r(v20, v80);
									v83 = bic_r(v68, v62);
									v84 = bic_r(v83, v82);
									v85 = orr_r(v62, v84);
									(v88, v89, v90) = (v85, v82, v81);
									break 'b18;
								} else {
									(v88, v89, v90) = (v62, v20, v21);
									break 'b18;
								}
							}
							v91 = bic_r(v64, v88);
							v92 = bic_r(v91, v89);
							v93 = any(&v92);
							if v93 {
								v95 = i8e9ea459c9c177ed(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v92, a0, a1, v19);
								(v98, v99, v100, v101) = (v92, splat(0u32 as u32), v90, v89);
								'l23: loop {
									v102 = any(&v98);
									if v102 {
										v105 = clt_r(v99, v95);
										v106 = and_r(v98, v105);
										v107 = any(&v106);
										if v107 {
											v110 = fla((cx.fp as u64).wrapping_add(11008), 8);
											v111 = (words2(v99)[first(&v106) & 7] as u32);
											v112 = i09b23338485d6462(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v106, a0, a1, v19, v111, v110);
											v113 = ceq_r(v112, splat(1u32 as u32));
											v114 = v113;
											v115 = and_r(v106, v114);
											v116 = ld64n((cx.fp as u64).wrapping_add(11008) as u64);
											v119 = and_r(v113, eq64(v116, a6));
											v120 = and_r(v106, v119);
											v121 = bsl_r(v120, splat(if true { u32::MAX } else { 0 }), v100);
											v122 = orr_r(v101, v120);
											v123 = bic_r(v106, v122);
											v124 = any(&v123);
											if v124 {
												v128 = bsl_r(v123, add_r(v99, splat(1u32 as u32)), v99);
												(v98, v99, v100, v101) = (v123, v128, v121, v122);
												continue 'l23;
											} else {
												(v72, v73) = (v122, v121);
												break 'b17;
											}
										} else {
											(v72, v73) = (v101, v100);
											break 'b17;
										}
									} else {
										(v72, v73) = (v101, v100);
										break 'b17;
									}
								}
							} else {
								(v72, v73) = (v89, v90);
								break 'b17;
							}
						} else {
							(v72, v73) = (v20, v21);
							break 'b17;
						}
					}
					v74 = bic_r(v33, v72);
					v75 = any(&v74);
					if v75 {
						v132 = bsl_r(v74, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21) = (v74, v132, v72, v73);
						continue 'l1;
					} else {
						(v24, v25) = (v72, v73);
						break 'b6;
					}
				} else {
					(v24, v25) = (v20, v21);
					break 'b6;
				}
			} else {
				(v24, v25) = (v20, v21);
				break 'b6;
			}
		}
		v26 = bic_r(v4, v24);
		return bsl_r(v26, splat(if false { u32::MAX } else { 0 }), v25);
	}
}

/// `rr_leaf`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibff8cbc191e2b7d6(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v14 = iaf93b3bcaf8815ef(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
			v17 = ceq_r(cne_r(and_r(v14, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
			v18 = v17;
			v19 = and_r(v0, v18);
			v20 = any(&v19);
			if v20 {
				v26 = add64(a0, splat64(8u64 as u64));
				v27 = lda_u64(v26, v19);
				v28 = add64(a0, splat64(40u64 as u64));
				v29 = lda_u64(v26, v19);
				v30 = ide03b1b798ac6e78(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v19, v27, v28, v29, a1);
				v32 = bsl_r(v19, ceq_r(v30, splat(4294967295u32 as u32)), v17);
				v24 = v32;
				break 'b5;
			} else {
				v24 = v17;
				break 'b5;
			}
		} else {
			v22 = i6417874b18d58fa8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `enc_join`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic074f491444128ec(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<2>;
	let mut v33: u64;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v43: i64;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v49: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<4>;
	let mut v63: u64;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v74: u32;
	let mut v75: bool;
	let mut v82: bool;
	let mut v77: u32;
	let mut v79: u32;
	let mut v83: R<4>;
	let mut v84: bool;
	let mut v90: u32;
	let mut v202: R<4>;
	let mut v200: R<4>;
	let mut v93: i64;
	let mut v97: i64;
	let mut v98: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v108: i64;
	let mut v110: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: i64;
	let mut v125: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v162: R<4>;
	let mut v166: u32;
	let mut v167: R<2>;
	let mut v170: u64;
	let mut v171: u64;
	let mut v174: u64;
	let mut v178: u64;
	let mut v179: R<4>;
	let mut v204: R<4>;
	let mut v187: bool;
	let mut v185: bool;
	let mut v212: R<4>;
	let mut v207: R<4>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v188: bool;
	let mut v215: u64;
	let mut v216: R<4>;
	let mut v220: u64;
	let mut v221: R<4>;
	let mut v225: u64;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v231: u64;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v237: u64;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v243: u64;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v249: u64;
	let mut v250: R<4>;
	let mut v254: u64;
	let mut v255: R<2>;
	let mut v259: u64;
	let mut v260: R<2>;
	let mut v264: u64;
	let mut v265: R<4>;
	let mut v269: u64;
	let mut v270: R<4>;
	let mut v274: u64;
	let mut v275: R<4>;
	let mut v279: u64;
	let mut v190: u32;
	let mut v283: u32;
	'b4: {
		v4 = k;
		v33 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v40 = fla((cx.fp as u64).wrapping_add(13056), 88);
		{ let i = words2(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v42 = fla((cx.fp as u64).wrapping_add(13064), 88);
		v43 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words2(iota(0)); stj_u64(v4, splat64(v43 as u64), |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v45 = fla((cx.fp as u64).wrapping_add(13072), 88);
		v46 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
		{ let i = words2(iota(0)); stj_u64(v4, v46, |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v48 = add64(v40, splat64(40u64 as u64));
		v49 = (cx.fp as u64).wrapping_add(21504);
		(((v49 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v52 = (cx.fp as u64).wrapping_add(21512);
		(((v52 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v54 = (cx.fp as u64).wrapping_add(22016);
		core::ptr::copy((v49 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
		v56 = (cx.fp as u64).wrapping_add(15872);
		core::ptr::copy((v54 as u64) as *const u8, (v56 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), [(v56 as u64); 8], &v4, 16);
		v59 = add64(v40, splat64(56u64 as u64));
		(((v49 as u64)) as *mut u64).write_unaligned(0u64);
		(((v52 as u64)) as *mut i64).write_unaligned(v43);
		core::ptr::copy((v49 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
		v63 = (cx.fp as u64).wrapping_add(16384);
		core::ptr::copy((v54 as u64) as *const u8, (v63 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), [(v63 as u64); 8], &v4, 16);
		v66 = fla((cx.fp as u64).wrapping_add(13128), 88);
		{ let i = words2(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v68 = fla((cx.fp as u64).wrapping_add(13136), 88);
		{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v70 = fla((cx.fp as u64).wrapping_add(13140), 88);
		{ let i = words2(iota(0)); stj_u32(v4, splat(v35 as u32), |j| (((cx.fp as u64).wrapping_add(13140)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		if ((0u32 < v35)) {
			(v74, v75) = (0u32, false);
			'l3: loop {
				'b9: {
					v77 = v37.wrapping_add(v74.wrapping_mul(v39));
					v79 = v35.wrapping_sub(v74.wrapping_mul(128u32));
					if ((128u32 < v79)) {
						v90 = 128u32;
						break 'b9;
					} else {
						v90 = v79;
						break 'b9;
					}
				}
				'b15: {
					v93 = (((v33.wrapping_add(((v77 as u64))) as u64)) as *const i64).read_unaligned();
					v97 = (((v33.wrapping_add(((v77.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
					v98 = (cx.fp as u64).wrapping_add(18432);
					v102 = (((v33.wrapping_add(((v77.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v98 as u64)) as *mut u64).write_unaligned(v102);
					v104 = (cx.fp as u64).wrapping_add(18440);
					v108 = (((v33.wrapping_add(((v77.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v104 as u64)) as *mut i64).write_unaligned(v108);
					v110 = (cx.fp as u64).wrapping_add(18944);
					v114 = (((v33.wrapping_add(((v77.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v110 as u64)) as *mut u64).write_unaligned(v114);
					v116 = (cx.fp as u64).wrapping_add(18952);
					v120 = (((v33.wrapping_add(((v77.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v116 as u64)) as *mut i64).write_unaligned(v120);
					v125 = (((v33.wrapping_add(((v77.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
					v128 = v33.wrapping_add(((v77.wrapping_add(48u32) as u64)));
					v129 = ld_u64(((cx.fp as u64).wrapping_add(13128)) as *const u8, iota(0), 88);
					(((v128 as u64)) as *mut u64).write_unaligned((l64(v129)[last(&v4)] as u64));
					v133 = v33.wrapping_add(((v77.wrapping_add(60u32) as u64)));
					v134 = ld_u32(((cx.fp as u64).wrapping_add(13136)) as *const u8, iota(0), 88);
					(((v133 as u64)) as *mut u32).write_unaligned((words2(v134)[last(&v4)] as u32));
					v136 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 88);
					v138 = lt64s(splat64(v93 as u64), v136);
					v139 = bic_r(v4, v138);
					v140 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v4, bsl_w(v139, v140, splat64(v93 as u64)), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v143 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
					v145 = lt64s(v143, splat64(v97 as u64));
					v146 = bic_r(v4, v145);
					v147 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v4, bsl_w(v146, v147, splat64(v97 as u64)), |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v150 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 88);
					v152 = lt64s(v150, splat64(v93 as u64));
					v153 = bic_r(v4, v152);
					v154 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v4, bsl_w(v153, v154, splat64(v93 as u64)), |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v157 = fla((cx.fp as u64).wrapping_add(19712), 16);
					i03c065b3183d2f67(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v48, splat64(v98 as u64));
					v159 = fla((cx.fp as u64).wrapping_add(23040), 16);
					cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(23040), &v4, 16);
					cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64).wrapping_add(19712), iota(0), 16), &v4, 16);
					v162 = fla((cx.fp as u64).wrapping_add(20224), 16);
					ieb11ef3804b5602b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v59, splat64(v110 as u64));
					cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(23040), &v4, 16);
					cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64).wrapping_add(20224), iota(0), 16), &v4, 16);
					v166 = (v125 & 65535u32);
					v167 = ld_u32(((cx.fp as u64).wrapping_add(13136)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u32(v4, add_r(v167, splat(v166 as u32)), |j| (((cx.fp as u64).wrapping_add(13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v170 = (v90 as u64);
					v171 = (v97 as u64);
					v174 = (v171.wrapping_sub(((v93 as u64))).leading_zeros() as u64);
					v178 = v170.wrapping_mul(((64u32.wrapping_sub(((v174 as u32))) as u64)));
					v179 = ld_u64(((cx.fp as u64).wrapping_add(13128)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v4, add64(v179, splat64(v178 as u64)), |j| (((cx.fp as u64).wrapping_add(13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					if v75 {
						v187 = v75;
						break 'b15;
					} else {
						v185 = (v125.wrapping_shr(16u32 as u32) != 0u32);
						v187 = v185;
						break 'b15;
					}
				}
				v188 = any(&v4);
				if v188 {
					v190 = v74.wrapping_add(1u32);
					if v188 {
						if ((v190.wrapping_mul(128u32) < v35)) {
							(v74, v75) = (v190, v187);
							continue 'l3;
						} else {
							v82 = v187;
							break 'b4;
						}
					} else {
						v82 = v187;
						break 'b4;
					}
				} else {
					v82 = v187;
					break 'b4;
				}
			}
		} else {
			v82 = false;
			break 'b4;
		}
	}
	'b10: {
		v83 = fla((cx.fp as u64).wrapping_add(13080), 88);
		v84 = (v35 == 0u32);
		if v84 {
			v202 = splat64((0i64 as i64) as u64);
			break 'b10;
		} else {
			v200 = icf0e32ebaf69cbd9(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, a1, splat(0u32 as u32));
			v202 = v200;
			break 'b10;
		}
	}
	'b16: {
		{ let i = words2(iota(0)); stj_u64(v4, v202, |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v204 = fla((cx.fp as u64).wrapping_add(13088), 88);
		if v84 {
			v212 = splat64((0i64 as i64) as u64);
			break 'b16;
		} else {
			v207 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 88);
			v209 = icf0e32ebaf69cbd9(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, a1, splat(v35.wrapping_sub(1u32) as u32));
			v210 = i2fd3b6484b37c108(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, v207, v209, splat(v35 as u32));
			v212 = v210;
			break 'b16;
		}
	}
	'b23: {
		{ let i = words2(iota(0)); stj_u64(v4, v212, |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v215 = v33.wrapping_add(((a2 as u64)));
		v216 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 88);
		(((v215 as u64)) as *mut i64).write_unaligned((l64(v216)[last(&v4)] as i64));
		v220 = v33.wrapping_add(((a2.wrapping_add(8u32) as u64)));
		v221 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
		(((v220 as u64)) as *mut i64).write_unaligned((l64(v221)[last(&v4)] as i64));
		v225 = v33.wrapping_add(((a2.wrapping_add(16u32) as u64)));
		v226 = fla((cx.fp as u64).wrapping_add(13096), 88);
		v227 = ld_u64(((cx.fp as u64).wrapping_add(13096)) as *const u8, iota(0), 88);
		(((v225 as u64)) as *mut u64).write_unaligned((l64(v227)[last(&v4)] as u64));
		v231 = v33.wrapping_add(((a2.wrapping_add(24u32) as u64)));
		v232 = fla((cx.fp as u64).wrapping_add(13104), 88);
		v233 = ld_u64(((cx.fp as u64).wrapping_add(13104)) as *const u8, iota(0), 88);
		(((v231 as u64)) as *mut i64).write_unaligned((l64(v233)[last(&v4)] as i64));
		v237 = v33.wrapping_add(((a2.wrapping_add(32u32) as u64)));
		v238 = fla((cx.fp as u64).wrapping_add(13112), 88);
		v239 = ld_u64(((cx.fp as u64).wrapping_add(13112)) as *const u8, iota(0), 88);
		(((v237 as u64)) as *mut u64).write_unaligned((l64(v239)[last(&v4)] as u64));
		v243 = v33.wrapping_add(((a2.wrapping_add(40u32) as u64)));
		v244 = fla((cx.fp as u64).wrapping_add(13120), 88);
		v245 = ld_u64(((cx.fp as u64).wrapping_add(13120)) as *const u8, iota(0), 88);
		(((v243 as u64)) as *mut i64).write_unaligned((l64(v245)[last(&v4)] as i64));
		v249 = v33.wrapping_add(((a2.wrapping_add(48u32) as u64)));
		v250 = ld_u64(((cx.fp as u64).wrapping_add(13128)) as *const u8, iota(0), 88);
		(((v249 as u64)) as *mut u64).write_unaligned((l64(v250)[last(&v4)] as u64));
		v254 = v33.wrapping_add(((a2.wrapping_add(56u32) as u64)));
		v255 = ld_u32(((cx.fp as u64).wrapping_add(13136)) as *const u8, iota(0), 88);
		(((v254 as u64)) as *mut u32).write_unaligned((words2(v255)[last(&v4)] as u32));
		v259 = v33.wrapping_add(((a2.wrapping_add(60u32) as u64)));
		v260 = ld_u32(((cx.fp as u64).wrapping_add(13140)) as *const u8, iota(0), 88);
		(((v259 as u64)) as *mut u32).write_unaligned((words2(v260)[last(&v4)] as u32));
		v264 = v33.wrapping_add(((a2.wrapping_add(64u32) as u64)));
		v265 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 88);
		(((v264 as u64)) as *mut i64).write_unaligned((l64(v265)[last(&v4)] as i64));
		v269 = v33.wrapping_add(((a2.wrapping_add(72u32) as u64)));
		v270 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 88);
		(((v269 as u64)) as *mut i64).write_unaligned((l64(v270)[last(&v4)] as i64));
		v274 = v33.wrapping_add(((a2.wrapping_add(80u32) as u64)));
		v275 = ld_u64(((cx.fp as u64).wrapping_add(13088)) as *const u8, iota(0), 88);
		(((v274 as u64)) as *mut i64).write_unaligned((l64(v275)[last(&v4)] as i64));
		v279 = v33.wrapping_add(((a2.wrapping_add(88u32) as u64)));
		if v82 {
			v283 = 1u32;
			break 'b23;
		} else {
			v283 = 0u32;
			break 'b23;
		}
	}
	(((v279 as u64)) as *mut u32).write_unaligned(v283);
	return ;
}

/// `state_layers`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic0aefde46a61d16f(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: bool;
	let mut v30: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v26: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: bool;
	let mut v39: u32;
	let mut v42: bool;
	let mut v45: bool;
	let mut v48: bool;
	'b3: {
		v2 = k;
		v11 = (a1 != 4294967295u32);
		if v11 {
			v30 = true;
			break 'b3;
		} else {
			v30 = v11;
			break 'b3;
		}
	}
	'b7: {
		if v30 {
			(v13, v14) = (0u32, a1);
			'l6: loop {
				v15 = v13.wrapping_add(1u32);
				v18 = a2.wrapping_add((((v13 as u64)).wrapping_mul(80u64)));
				v19 = fla((cx.fp as u64).wrapping_add(6656), 80);
				ibb01a748e291a2df(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v2, a0, v14);
				v21 = fla((cx.fp as u64).wrapping_add(18432), 80);
				cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v2, 80);
				{ let f = at((cx.fp as u64).wrapping_add(6656), iota(0), 80); core::ptr::copy(f[first(&v2) & 7] as *const u8, (v18 as u64) as *mut u8, 80); }
				v24 = any(&v2);
				if v24 {
					v39 = (((a2.wrapping_add((((v15.wrapping_sub(1u32) as u64)).wrapping_mul(80u64))).wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v42 = (v39 != 4294967295u32);
							if v42 {
								v45 = (v15 < 65u32);
								v48 = v45;
								break 'b14;
							} else {
								v48 = v42;
								break 'b14;
							}
						}
						if v48 {
							(v13, v14) = (v15, v39);
							continue 'l6;
						} else {
							v26 = v15;
							break 'b7;
						}
					} else {
						v26 = v15;
						break 'b7;
					}
				} else {
					v26 = v15;
					break 'b7;
				}
			}
		} else {
			v26 = 0u32;
			break 'b7;
		}
	}
	return v26;
}

/// `intern_made_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic0d929b18965714f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_stats_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic0d9c7c17f08371a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v6: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v126: R<4>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v117: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(72704);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v6, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words2(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v121 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v6, v51, v65, v68, true);
			v123 = fla((cx.fp as u64).wrapping_add(75776), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(75776), &v6, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v6, 216);
			v126 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v127 = v65.wrapping_add(4u64);
			v128 = (((v127 as u64)) as *const u32).read_unaligned();
			v129 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v6, v51, v128);
			v130 = fla((cx.fp as u64).wrapping_add(21204), 216);
			v131 = ld_u32(((cx.fp as u64).wrapping_add(21204)) as *const u8, iota(0), 216);
			v132 = fla((cx.fp as u64).wrapping_add(36864), 64);
			ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v6, v129, v131);
			v134 = fla((cx.fp as u64).wrapping_add(58880), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(58880), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v6, 64);
			v137 = (((v127 as u64)) as *const u32).read_unaligned();
			v138 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v6, v51, v137);
			v139 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v141 = (((v65.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v6, v51, v141);
			v143 = fla((cx.fp as u64).wrapping_add(55808), 64);
			cpyb((cx.fp as u64).wrapping_add(55808), (cx.fp as u64).wrapping_add(34816), &v6, 64);
			v145 = ld_u64(((cx.fp as u64).wrapping_add(55808)) as *const u8, iota(0), 64);
			v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v6);
			v148 = fla((cx.fp as u64).wrapping_add(42496), 104);
			i1a16796d905d1a2f(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v6, splat64(v142 as u64), v120, v147);
			v150 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(81920), &v6, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v6, 104);
			v153 = fla((cx.fp as u64).wrapping_add(45824), 288);
			i4f7198cbb9c7c7ec(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v6, v120, splat64(v138 as u64));
			v155 = fla((cx.fp as u64).wrapping_add(80896), 288);
			cpyb((cx.fp as u64).wrapping_add(45824), (cx.fp as u64).wrapping_add(80896), &v6, 288);
			ia45b6b8042d9432d(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v6, splat64(v138 as u64), v139, v153, v77, a30, a31, a28);
			return ;
		}
	}
}

/// `wv_rfits`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic0f6efdf052cd0f3(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v39: bool;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	'b4: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v19 = (l64(a0)[first(&v2) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = (l64(a2)[first(&v2) & 7] as u64);
		v25 = eq64(a2, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			(v35, v36, v37, v38) = (v2, splat(0u32 as u32), splat(if v17 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				'b9: {
					v39 = any(&v35);
					if v39 {
						v46 = add64(a0, splat64(176u64 as u64));
						v47 = lda_u64(v46, v35);
						v51 = lda_u32(add64(v47, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v35);
						v53 = clt_r(v36, v51);
						v54 = and_r(v35, v53);
						v55 = any(&v54);
						if v55 {
							'b12: {
								v61 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v36))));
								v62 = lda_u64(v46, v54);
								v63 = cat_w(v61, R([vdupq_n_u32(0); 2]));
								v65 = lda_u32(add64(v62, v63), v54);
								v67 = ceq_r(v65, splat(3u32 as u32));
								v68 = and_r(v54, v67);
								v69 = bic_r(v54, v67);
								v70 = any(&v68);
								if v70 {
									v73 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v68, a2, a3, v36);
									v74 = lda_u64(v46, v68);
									v78 = lda_u32(add64(v74, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v68);
									v81 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v68, a2, a3, and_r(R(core::array::from_fn(|r| vshlq_u32(v78.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v83 = ne64(v73, v81);
									v84 = and_r(v68, v83);
									v85 = bsl_r(v84, splat(if false { u32::MAX } else { 0 }), v37);
									v86 = orr_r(v38, v84);
									(v89, v90) = (v85, v86);
									break 'b12;
								} else {
									(v89, v90) = (v37, v38);
									break 'b12;
								}
							}
							'b17: {
								v91 = any(&v69);
								if v91 {
									'b18: {
										v93 = lda_u64(v46, v69);
										v95 = lda_u32(add64(v93, v63), v69);
										v96 = ceq_r(v95, splat(2u32 as u32));
										v98 = orr_r(v96, ceq_r(v95, splat(4u32 as u32)));
										v100 = orr_r(v98, ceq_r(v95, splat(5u32 as u32)));
										v101 = v100;
										v102 = and_r(v69, v101);
										v103 = any(&v102);
										if v103 {
											v111 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, a2, a3, v36);
											v112 = ib2957e88444d3abb(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, a0, v61);
											v114 = bsl_r(v102, ne64(v111, v112), v100);
											v117 = v114;
											break 'b18;
										} else {
											v117 = v100;
											break 'b18;
										}
									}
									v118 = v117;
									v119 = and_r(v69, v118);
									v120 = bsl_r(v119, splat(if false { u32::MAX } else { 0 }), v89);
									v121 = orr_r(v90, v119);
									(v106, v107) = (v121, v120);
									break 'b17;
								} else {
									(v106, v107) = (v90, v89);
									break 'b17;
								}
							}
							v108 = bic_r(v54, v106);
							v109 = any(&v108);
							if v109 {
								v124 = bsl_r(v108, add_r(v36, splat(1u32 as u32)), v36);
								(v35, v36, v37, v38) = (v108, v124, v107, v106);
								continue 'l3;
							} else {
								(v41, v42) = (v106, v107);
								break 'b9;
							}
						} else {
							(v41, v42) = (v38, v37);
							break 'b9;
						}
					} else {
						(v41, v42) = (v38, v37);
						break 'b9;
					}
				}
				v43 = bic_r(v2, v41);
				v44 = bsl_r(v43, splat(if true { u32::MAX } else { 0 }), v42);
				v33 = v44;
				break 'b4;
			}
		} else {
			v31 = i21100e0f0bbaddde(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v19, a1, v23, a3);
			v33 = v31;
			break 'b4;
		}
	}
	return v33;
}

/// `chains_place`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic101b7f2f912c70a(cx: Cx) {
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
	i4de2c19776cadf72(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_forms`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic11ee0a3906b7373(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v14 = (l64(a0)[first(&v0) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v25 = add64(a0, splat64(68u64 as u64));
				v26 = lda_u32(v25, v0);
				v28 = clt_r(a2, v26);
				v29 = and_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					v37 = lda_u32(add64(a0, splat64(72u64 as u64)), v29);
					v39 = cne_r(v37, splat(1u32 as u32));
					v40 = bic_r(v29, v39);
					v41 = any(&v40);
					if v41 {
						v49 = lda_u32(v25, v40);
						v50 = ib44420aaf42c5850(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v40, a1, v49, a2);
						v52 = cne_r(v50, splat(0u32 as u32));
						v53 = bic_r(v40, v52);
						v55 = bsl_r(v40, bsl_r(v53, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
						(v44, v45) = (v29, v55);
						break 'b8;
					} else {
						(v44, v45) = (v29, splat(1u32 as u32));
						break 'b8;
					}
				} else {
					(v44, v45) = (v4, splat(v8 as u32));
					break 'b8;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v58 = lda_u32(v25, v46);
				v59 = add64(a0, splat64(80u64 as u64));
				v60 = lda_u32(v59, v46);
				v62 = cge_r(a2, add_r(v58, v60));
				v63 = v62;
				v64 = and_r(v46, v63);
				v65 = lda_u32(v25, v64);
				v66 = sub_r(a2, v65);
				v67 = lda_u32(v59, v64);
				v68 = sub_r(v66, v67);
				v70 = lda_u32(add64(a0, splat64(76u64 as u64)), v64);
				v73 = and_r(v62, cge_r(v68, v70));
				v74 = and_r(v46, v73);
				v75 = bsl_r(v74, splat(0u32 as u32), v45);
				v76 = orr_r(v44, v74);
				v77 = bic_r(v46, v76);
				v78 = bsl_r(v77, splat(1u32 as u32), v75);
				v34 = v78;
				break 'b5;
			} else {
				v34 = v45;
				break 'b5;
			}
		} else {
			v32 = iaea26b62d7e1399b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, a2);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `wv_same`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1519620d7cb4f37(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: u32;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v53: R<2>;
	let mut v66: u32;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v74: R<2>;
	'b3: {
		v1 = k;
		v21 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v21 as u32), a10), splat(0u32 as u32))));
		v28 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v25), 1);
		v29 = i01dd816b2143d297(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a1, v28, a11);
		v30 = i0d5912574873ef8d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a1, a4, a6, a10, a11, a12);
		v31 = ceq_r(v30, a9);
		v32 = v31;
		v33 = and_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = add_r(v29, splat(8u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v36), 1);
			v40 = add_r(a8, splat(8u32 as u32));
			v43 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v40), 1);
			v45 = bsl_r(v33, ceq_r(v39, v43), v31);
			(v48, v49, v50) = (v1, splat(0u32 as u32), v45);
			break 'b3;
		} else {
			(v48, v49, v50) = (v1, splat(0u32 as u32), v31);
			break 'b3;
		}
	}
	'l3: loop {
		'b8: {
			v51 = any(&v48);
			if v51 {
				v55 = add_r(a8, splat(8u32 as u32));
				v58 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v48, v55), 1);
				v61 = and_r(clt_r(v49, v58), v50);
				v62 = and_r(v48, v61);
				v63 = any(&v62);
				if v63 {
					v66 = (words2(v49)[first(&v62) & 7] as u32);
					v67 = i67459dc28d63977d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v62, a0, a1, a2, a3, a4, a5, a6, a7, a8, v66);
					v68 = i67459dc28d63977d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v62, a0, a1, a2, a3, a4, a5, a6, a10, v29, v66);
					v70 = bsl_r(v62, eq64(v67, v68), v50);
					if v63 {
						v74 = bsl_r(v62, add_r(v49, splat(1u32 as u32)), v49);
						(v48, v49, v50) = (v62, v74, v70);
						continue 'l3;
					} else {
						v53 = v70;
						break 'b8;
					}
				} else {
					v53 = v50;
					break 'b8;
				}
			} else {
				v53 = v50;
				break 'b8;
			}
		}
		return v53;
	}
}

/// `consolidate_count_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic151e1ef71ea1831(cx: Cx) {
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
	iec77c322edb83fb6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

