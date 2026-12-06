//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `chains_names_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8f593eda7ae2841(cx: Cx) {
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
	i8bd5a05efbae994e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_terms_from`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic90bf8de41a56c29(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: bool;
	let mut v18: u32;
	let mut v19: bool;
	let mut v21: u32;
	let mut v24: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: bool;
	let mut v48: bool;
	let mut v50: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v60: bool;
	let mut v63: u32;
	let mut v66: u32;
	v5 = k;
	v15 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v16 = (v15 == 1u32);
	(v18, v19) = (0u32, true);
	'l1: loop {
		'b4: {
			v21 = 384u32.wrapping_add(8u32.wrapping_mul(v18));
			v24 = (((a1.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
			if v16 {
				v34 = (((a1.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v18)) as u64))) as u64)) as *const u32).read_unaligned();
				v37 = v34;
				break 'b4;
			} else {
				v37 = 0u32;
				break 'b4;
			}
		}
		'b7: {
			v38 = v24.wrapping_add(v37);
			v42 = (((a1.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 < v42)) {
				v47 = false;
				break 'b7;
			} else {
				v47 = v19;
				break 'b7;
			}
		}
		'b12: {
			v48 = any(&v5);
			if v48 {
				v50 = v18.wrapping_add(1u32);
				if v48 {
					if ((v50 < 8u32)) {
						(v18, v19) = (v50, v47);
						continue 'l1;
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
		'b17: {
			v27 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 == 1u32);
			if v28 {
				v60 = v28;
				break 'b17;
			} else {
				v60 = v47;
				break 'b17;
			}
		}
		'b20: {
			if v60 {
				v63 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
				v66 = v63;
				break 'b20;
			} else {
				v66 = 0u32;
				break 'b20;
			}
		}
		return v66;
	}
}

/// `wv_px_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic93b2b0a69b868da(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> bool {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v21: u32;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v53: bool;
	let mut v56: bool;
	let mut v59: bool;
	let mut v42: u32;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v45: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v91: u32;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: u32;
	let mut v74: bool;
	let mut v77: bool;
	let mut v80: bool;
	let mut v86: bool;
	let mut v84: bool;
	let mut v87: bool;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		if ((0u32 <= a3)) {
			(v18, v19, v20) = (0u32, v11, v15);
			'l3: loop {
				'b9: {
					v21 = i6fd46db680ba43a1(cx, fp.wrapping_add(3072), v3, a0, v18);
					v23 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v28 = (((a0.wrapping_add(((v23.wrapping_add(4u32.wrapping_mul(v21)) as u64))) as u64)) as *const u32).read_unaligned();
					v32 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					v33 = (1u32 < v32);
					if v33 {
						v53 = (v18 < a3);
						if v53 {
							v56 = v53;
							break 'b9;
						} else {
							v59 = (1u32 < a4);
							v56 = v59;
							break 'b9;
						}
					} else {
						v56 = v33;
						break 'b9;
					}
				}
				'b13: {
					if v56 {
						(v42, v43, v44) = (1u32, v19, v20);
						'l12: loop {
							'b18: {
								v45 = ia538e8ccf4ae0d83(cx, fp.wrapping_add(3072), v3, a0, a1, a2, v18, v42);
								if ((v45 == a5)) {
									v63 = orr_r(v43, v3);
									(v66, v67) = (v63, false);
									break 'b18;
								} else {
									(v66, v67) = (v43, v44);
									break 'b18;
								}
							}
							v68 = bic_r(v3, v66);
							v69 = any(&v68);
							if v69 {
								v71 = v42.wrapping_add(1u32);
								if v69 {
									'b31: {
										v74 = (v71 < v32);
										if v74 {
											'b32: {
												v77 = (v18 < a3);
												if v77 {
													v86 = v77;
													break 'b32;
												} else {
													v84 = if any(&v68) { ((v71 < a4)) } else { v77 };
													v86 = v84;
													break 'b32;
												}
											}
											v87 = if any(&v68) { v86 } else { v74 };
											v80 = v87;
											break 'b31;
										} else {
											v80 = v74;
											break 'b31;
										}
									}
									if v80 {
										(v42, v43, v44) = (v71, v66, v67);
										continue 'l12;
									} else {
										(v48, v49) = (v66, v67);
										break 'b13;
									}
								} else {
									(v48, v49) = (v66, v67);
									break 'b13;
								}
							} else {
								(v48, v49) = (v66, v67);
								break 'b13;
							}
						}
					} else {
						(v48, v49) = (v19, v20);
						break 'b13;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = any(&v50);
				if v51 {
					v91 = v18.wrapping_add(1u32);
					if v51 {
						if ((v91 <= a3)) {
							(v18, v19, v20) = (v91, v48, v49);
							continue 'l3;
						} else {
							(v35, v36) = (v48, v49);
							break 'b4;
						}
					} else {
						(v35, v36) = (v48, v49);
						break 'b4;
					}
				} else {
					(v35, v36) = (v48, v49);
					break 'b4;
				}
			}
		} else {
			(v35, v36) = (v11, v15);
			break 'b4;
		}
	}
	v37 = bic_r(v3, v35);
	return (if any(&v37) { true } else { v36 });
}

/// `ch_reads_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic974b4208501f764(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	'b5: {
		v2 = k;
		v5 = (l64(a0)[first(&v2) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v2, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u32(add64(a0, splat64(436u64 as u64)), v2);
			v14 = eq64(a1, cat_w(v12, R([vdupq_n_u32(0); 1])));
			v15 = v14;
			v16 = bic_r(v2, v15);
			v17 = any(&v16);
			if v17 {
				v24 = lda_u32(add64(a0, splat64(440u64 as u64)), v16);
				v27 = bsl_r(v16, eq64(a1, cat_w(v24, R([vdupq_n_u32(0); 1]))), v14);
				v21 = v27;
				break 'b5;
			} else {
				v21 = v14;
				break 'b5;
			}
		} else {
			v19 = i52b4a07ff3b4ea73(cx, fp.wrapping_add(0), v2, v5, a1);
			v21 = v19;
			break 'b5;
		}
	}
	return v21;
}

/// `phase_dscan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic975790a7a411b5a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: u64) {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v43: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v87: R<2>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	let mut v106: R<2>;
	let mut v93: R<2>;
	let mut v95: u32;
	v2 = k;
	v13 = 0u64;
	v16 = (l64(a0)[first(&v2) & 7] as u64);
	v18 = eq64(a0, splat64(v16 as u64));
	v19 = bic_r(v2, v18);
	v20 = (l64(a1)[first(&v2) & 7] as u64);
	v22 = eq64(a1, splat64(v20 as u64));
	v23 = bic_r(v2, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		v27 = lda_u64(a0, v2);
		v29 = lda_u32_o(add64(v27, splat64(0u64 as u64)), v2);
		v32 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v29, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
		(v36, v37, v38, v39, v40) = (v2, 0u32, splat64(v13 as u64), splat64(v13 as u64), splat64(0u64 as u64));
		'l3: loop {
			'b8: {
				v41 = any(&v36);
				if v41 {
					v51 = clt_r(splat(v37 as u32), v32);
					v52 = and_r(v36, v51);
					v53 = any(&v52);
					if v53 {
						'b13: {
							v56 = add_r(splat(v37 as u32), a2);
							v58 = clt_r(v56, v32);
							v59 = and_r(v52, v58);
							v60 = bic_r(v52, v58);
							v61 = lda_u64(a1, v59);
							v62 = add64(a1, splat64(12u64 as u64));
							v63 = lda_u32(v62, v59);
							v64 = mul_r(splat(8u32 as u32), v56);
							v68 = lda_u64(add64(v61, cat_w(add_r(v63, v64), R([vdupq_n_u32(0); 1]))), v59);
							v69 = bsl_w(v60, splat64(0u64 as u64), v68);
							v70 = fla((fp as u64).wrapping_add(7936), 4);
							i39c8aefea44b8d9d(cx, fp.wrapping_add(9216), v52, v69, a2, a3, a4);
							v72 = fla((fp as u64).wrapping_add(12288), 4);
							cpyw((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(12288), &v52, 16);
							v75 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
							v77 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
							v78 = bsl_w(v52, v75, v38);
							v79 = bsl_w(v52, v77, v39);
							v80 = any(&v59);
							if v80 {
								v83 = lda_u64(a1, v59);
								v84 = lda_u32(v62, v59);
								v87 = add64(v83, cat_w(add_r(v84, v64), R([vdupq_n_u32(0); 1])));
								sta_u64(v87, v59, add64(v40, v78));
								break 'b13;
							} else {
								break 'b13;
							}
						}
						v93 = bsl_w(v52, add64(v40, v79), v40);
						if v53 {
							v95 = v37.wrapping_add(a3);
							(v36, v37, v38, v39, v40) = (v52, v95, v78, v79, v93);
							continue 'l3;
						} else {
							v43 = v93;
							break 'b8;
						}
					} else {
						v43 = v40;
						break 'b8;
					}
				} else {
					v43 = v40;
					break 'b8;
				}
			}
			v45 = cne_r(a2, splat(0u32 as u32));
			v46 = and_r(v2, v45);
			v47 = bic_r(v2, v46);
			v48 = any(&v47);
			if v48 {
				v98 = lda_u64(a1, v47);
				v100 = lda_u32(add64(a1, splat64(12u64 as u64)), v47);
				sta_u64_o(add64(v98, cat_w(add_r(v100, mul_r(splat(8u32 as u32), v32)), R([vdupq_n_u32(0); 1]))), v47, v43);
				v106 = lda_u64(a0, v47);
				sta_u64_o(add64(v106, splat64(40u64 as u64)), v47, v43);
				return ;
			} else {
				return ;
			}
		}
	} else {
		if8b448bff87a12c1(cx, fp.wrapping_add(0), v2, v16, v20, a2, a3, a4);
		return ;
	}
}

/// `rr_text`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9a1c84b0bea8351(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u64;
	v1 = k;
	v6 = (fp as u64).wrapping_add(512);
	core::ptr::write_bytes((v6 as u64) as *mut u8, 0, 24);
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	(((v6 as u64)) as *mut u64).write_unaligned(v8);
	v10 = (fp as u64).wrapping_add(520);
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = i27a79448dd31c05f(cx, fp.wrapping_add(2560), v1, v12, v13, v14, a1);
	(((v10 as u64)) as *mut u32).write_unaligned(v15);
	v17 = (fp as u64).wrapping_add(524);
	v18 = (((v11 as u64)) as *const u64).read_unaligned();
	v19 = (((v11 as u64)) as *const u64).read_unaligned();
	v20 = iceb63499b91fb815(cx, fp.wrapping_add(2560), v1, v18, v13, v19, a1);
	(((v17 as u64)) as *mut u32).write_unaligned(v20);
	v22 = (fp as u64).wrapping_add(528);
	(((v22 as u64)) as *mut u8).write_unaligned((false as u8));
	v24 = (fp as u64).wrapping_add(1536);
	core::ptr::copy((v6 as u64) as *const u8, (v24 as u64) as *mut u8, 24);
	return ;
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9bcfaa097c0933e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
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
					v41 = id360ee0b8b092c13(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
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
				v49 = i146dacbb2c373e3e(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = idaf6bc66bea4a3f2(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `merge_encsum_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9cdaf5b175536a6(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(56832), v6);
	v52 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(56832), v6, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(56832), v6, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = fla((fp as u64).wrapping_add(26880), 216);
				ic2e5853667289005(cx, fp.wrapping_add(56832), v98, v49, v63, v66, false);
				v104 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v98, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(76800), &v98, 216);
				v108 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = fla((fp as u64).wrapping_add(33792), 64);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v49, v111);
				v113 = fla((fp as u64).wrapping_add(35840), 4);
				i111923976bd307b7(cx, fp.wrapping_add(56832), v98, v112, v108);
				v115 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(59904), &v98, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v49, v118);
				v120 = fla((fp as u64).wrapping_add(38144), 104);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v49, v122);
				v124 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v126 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v128 = lda_u32_o(add64(v126, splat64(4u64 as u64)), v98);
				v129 = fla((fp as u64).wrapping_add(41472), 4);
				i790cf73dd786f7c2(cx, fp.wrapping_add(56832), v98, splat64(v123 as u64), v101, v128);
				v131 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(82944), &v98, 104);
				v134 = fla((fp as u64).wrapping_add(44800), 360);
				i53ed730835d0a8fd(cx, fp.wrapping_add(56832), v98, v101, v109, splat64(v119 as u64), v120);
				v136 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v98, 360);
				i876a2f1a118ab7f1(cx, fp.wrapping_add(56832), v98, v134, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica071c308dd8474e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	'b4: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v17 = (a4 as u32);
		v21 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v21 != 0u64)) as i32)) != (0i64 as i32))) {
			(v37, v38, v39, v40, v41, v42) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v12);
			'l3: loop {
				'b7: {
					v43 = add_r(v38, splat(8u32 as u32));
					v46 = ld_u32(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v43), 1);
					v47 = add_r(v38, splat(144u32 as u32));
					v50 = ld_u64(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v47), 1);
					v51 = bsl_w(v37, v50, v39);
					v53 = and_r(clt_r(a2, v46), splat(1));
					v60 = cne_r(and_r(and_r(v53, and_r(ne64(v51, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v61 = and_r(v37, v60);
					v62 = bic_r(v37, v60);
					v63 = any(&v61);
					if v63 {
						v65 = add_r(v38, splat(4u32 as u32));
						v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
						v71 = cne_r(and_r(v68, splat(64u32 as u32)), splat(0u32 as u32));
						v72 = bic_r(v61, v71);
						v73 = bsl_r(v72, v38, splat(v17 as u32));
						v75 = add_r(v73, (lo::<1, 2>(v51)));
						v76 = add_r(v38, splat(152u32 as u32));
						v79 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v76), 1);
						v80 = add_r(v38, splat(160u32 as u32));
						v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v80), 1);
						v85 = and_r(ne64(v79, splat64(0u64 as u64)), splat(1));
						v89 = and_r(and_r(v85, and_r(clt_r(a2, v83), splat(1))), splat(0xff));
						v91 = add_r(v38, (lo::<1, 2>(v79)));
						v94 = cne_r(v89, splat((0i64 as i32) as u32));
						v95 = bic_r(v61, v94);
						v97 = bsl_r(v61, bsl_r(v95, v75, v91), v38);
						v100 = v97;
						break 'b7;
					} else {
						v100 = v38;
						break 'b7;
					}
				}
				v101 = bsl_r(v62, v100, v40);
				v102 = bsl_r(v62, v46, v41);
				v103 = orr_r(v42, v62);
				v104 = bic_r(v37, v103);
				v105 = any(&v104);
				if v105 {
					(v37, v38, v39, v40, v41, v42) = (v104, v100, v51, v101, v102, v103);
					continue 'l3;
				} else {
					v108 = sub_r(a2, v102);
					v110 = i9956ea2efa0fd20d(cx, fp.wrapping_add(8704), v3, a0, add_r(v101, splat(40u32 as u32)), v108, a3);
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = i7d75390afe33e9a3(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v31, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `wave_join_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica3c2ee6221e5dac(cx: Cx) {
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
	i337b3c33e693e2e0(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica7f1b1a514bb6ad(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v13: u32;
	'b3: {
		v0 = k;
		v7 = iaadc88d09790bfe9(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
		if ((v7 > 1u32)) {
			v10 = a3.wrapping_add(1u32);
			v13 = v10;
			break 'b3;
		} else {
			v13 = 4294967295u32;
			break 'b3;
		}
	}
	return v13;
}

/// `ic_runs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icab006c3ae76c5e8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i366e7bb7bec26e91(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `intern_made_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb118261358ad8d3(cx: Cx) {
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
	ie3d54776d3fa83a8(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_passes_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb1878784a27fd6a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		ic8dff97a8b583b75(cx, fp.wrapping_add(26112), v2, a0, a1, a2, true);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(26112), v2, v18, v15);
		v21 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v25);
		v28 = (((v24.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v28 < v15)) {
			v33 = v15;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	return v33;
}

/// `rx_feed`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb3e600fd3e3bb5c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) {
	let mut v10: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v69: bool;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v97: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v112: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v125: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v152: R<2>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v180: bool;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v208: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v227: R<1>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v251: bool;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v275: bool;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v290: bool;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v299: R<2>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v310: bool;
	'b3: {
		v10 = k;
		v38 = add64(a0, splat64(40u64 as u64));
		v39 = lda_u32(v38, v10);
		v41 = ceq_r(v39, splat(0u32 as u32));
		v42 = and_r(v10, v41);
		v43 = bic_r(v10, v41);
		v44 = any(&v42);
		if v44 {
			ifb98385c3873ea35(cx, fp.wrapping_add(3584), v42, a0, a1);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v49 = any(&v43);
	if v49 {
		'b8: {
			v52 = ceq_r(v39, splat(1u32 as u32));
			v53 = and_r(v43, v52);
			v54 = bic_r(v43, v52);
			v55 = any(&v53);
			if v55 {
				v58 = add64(a0, splat64(56u64 as u64));
				v59 = cge_r(a1, splat(48u32 as u32));
				v62 = and_r(and_r(v59, cle_r(a1, splat(57u32 as u32))), splat(1));
				v63 = lda_u32(v58, v53);
				sta_u32(v58, v53, orr_r(v63, v62));
				sta_u32(v38, v53, splat(0u32 as u32));
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v69 = any(&v54);
		if v69 {
			'b13: {
				v71 = ceq_r(v39, splat(2u32 as u32));
				v74 = and_r(v71, ceq_r(a1, splat(63u32 as u32)));
				v75 = and_r(v54, v74);
				v76 = bic_r(v54, v74);
				v77 = any(&v75);
				if v77 {
					sta_u32(v38, v75, splat(3u32 as u32));
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v83 = any(&v76);
			if v83 {
				'b18: {
					v85 = ceq_r(v39, splat(3u32 as u32));
					v88 = and_r(v85, ceq_r(a1, splat(80u32 as u32)));
					v89 = and_r(v76, v88);
					v90 = bic_r(v76, v88);
					v91 = any(&v89);
					if v91 {
						sta_u32(v38, v89, splat(4u32 as u32));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v97 = any(&v90);
				if v97 {
					'b23: {
						v99 = ceq_r(v39, splat(4u32 as u32));
						v100 = orr_r(v85, v99);
						v103 = and_r(v100, ceq_r(a1, splat(60u32 as u32)));
						v104 = and_r(v90, v103);
						v105 = bic_r(v90, v103);
						v106 = any(&v104);
						if v106 {
							sta_u32(v38, v104, splat(5u32 as u32));
							break 'b23;
						} else {
							break 'b23;
						}
					}
					v112 = any(&v105);
					if v112 {
						'b28: {
							v116 = orr_r(orr_r(v71, v85), v99);
							v117 = and_r(v105, v116);
							v118 = bic_r(v105, v116);
							v119 = any(&v117);
							if v119 {
								ifb98385c3873ea35(cx, fp.wrapping_add(3584), v117, a0, a1);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						v125 = any(&v118);
						if v125 {
							'b33: {
								v127 = ceq_r(v39, splat(5u32 as u32));
								v128 = ceq_r(a1, splat(61u32 as u32));
								v130 = orr_r(v128, ceq_r(a1, splat(33u32 as u32)));
								v131 = ceq_r(a1, splat(62u32 as u32));
								v134 = and_r(v127, orr_r(v130, v131));
								v135 = and_r(v118, v134);
								v136 = bic_r(v118, v134);
								v137 = any(&v135);
								if v137 {
									sta_u32(v38, v135, splat(0u32 as u32));
									break 'b33;
								} else {
									break 'b33;
								}
							}
							v143 = any(&v136);
							if v143 {
								'b40: {
									v145 = v127;
									v146 = and_r(v136, v145);
									v147 = bic_r(v136, v145);
									v148 = any(&v146);
									if v148 {
										'b41: {
											sta_u32(v38, v146, splat(6u32 as u32));
											v152 = fla((fp as u64).wrapping_add(4352), 40);
											cpy(at((fp as u64).wrapping_add(4352), iota(0), 40), l64(a2), &v146, 24);
											v155 = lda_u32_o(add64(a2, splat64(8u64 as u64)), v146);
											v156 = fla((fp as u64).wrapping_add(5632), 40);
											v157 = add64(v156, splat64(0u64 as u64));
											cpy(at((fp as u64).wrapping_add(5632).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(4352).wrapping_add(0u64), iota(0), 40), &v146, 24);
											stj_u32(v146, v155, |j| (((fp as u64).wrapping_add(5632).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
											stj_u32(v146, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5632).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
											stj_u32(v146, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5632).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
											stj_u32(v146, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5632).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
											v168 = fla((fp as u64).wrapping_add(1536), 4);
											cpy(l64(a0), at((fp as u64).wrapping_add(5632), iota(0), 40), &v146, 40);
											v171 = add64(a0, splat64(60u64 as u64));
											sta_u32(v171, v146, splat(1u32 as u32));
											v173 = lda_u32(v171, v146);
											v174 = cne_r(v173, splat(0u32 as u32));
											v175 = v174;
											v176 = and_r(v146, v175);
											v177 = any(&v176);
											if v177 {
												v182 = i9643aaa64b0aae7e(cx, fp.wrapping_add(4608), v176, a0);
												v185 = bsl_r(v176, ceq_r(v182, a1), v174);
												v188 = v185;
												break 'b41;
											} else {
												v188 = v174;
												break 'b41;
											}
										}
										sta_u32(v171, v146, and_r(v188, splat(1)));
										break 'b40;
									} else {
										break 'b40;
									}
								}
								v180 = any(&v147);
								if v180 {
									'b48: {
										v192 = ceq_r(v39, splat(6u32 as u32));
										v194 = and_r(v192, v131);
										v195 = and_r(v147, v194);
										v196 = bic_r(v147, v194);
										v197 = any(&v195);
										if v197 {
											'b49: {
												v201 = lda_u32(add64(a0, splat64(60u64 as u64)), v195);
												v202 = cne_r(v201, splat(0u32 as u32));
												v203 = v202;
												v204 = and_r(v195, v203);
												v205 = any(&v204);
												if v205 {
													v210 = i9643aaa64b0aae7e(cx, fp.wrapping_add(3584), v204, a0);
													v212 = bsl_r(v204, ceq_r(v210, splat((-1i64 as i32) as u32)), v202);
													v215 = v212;
													break 'b49;
												} else {
													v215 = v202;
													break 'b49;
												}
											}
											'b56: {
												v216 = v215;
												v217 = and_r(v195, v216);
												v218 = add64(a0, splat64(52u64 as u64));
												v219 = lda_u32(v218, v217);
												v222 = and_r(v215, ceq_r(v219, splat(4294967295u32 as u32)));
												v223 = and_r(v195, v222);
												v224 = any(&v223);
												if v224 {
													v227 = lda_u32(add64(a0, splat64(48u64 as u64)), v223);
													sta_u32(v218, v223, v227);
													break 'b56;
												} else {
													break 'b56;
												}
											}
											v231 = add64(a0, splat64(48u64 as u64));
											v232 = lda_u32(v231, v195);
											sta_u32(v231, v195, add_r(v232, splat(1u32 as u32)));
											sta_u32(v38, v195, splat(0u32 as u32));
											break 'b48;
										} else {
											break 'b48;
										}
									}
									v208 = any(&v196);
									if v208 {
										'b59: {
											v237 = v192;
											v238 = and_r(v196, v237);
											v239 = bic_r(v196, v237);
											v240 = any(&v238);
											if v240 {
												'b60: {
													v243 = add64(a0, splat64(60u64 as u64));
													v244 = lda_u32(v243, v238);
													v245 = cne_r(v244, splat(0u32 as u32));
													v246 = v245;
													v247 = and_r(v238, v246);
													v248 = any(&v247);
													if v248 {
														v253 = i9643aaa64b0aae7e(cx, fp.wrapping_add(4608), v247, a0);
														v256 = bsl_r(v247, ceq_r(v253, a1), v245);
														v259 = v256;
														break 'b60;
													} else {
														v259 = v245;
														break 'b60;
													}
												}
												sta_u32(v243, v238, and_r(v259, splat(1)));
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v251 = any(&v239);
										if v251 {
											'b65: {
												v263 = ceq_r(v39, splat(7u32 as u32));
												v266 = and_r(v263, ceq_r(a1, splat(94u32 as u32)));
												v267 = and_r(v239, v266);
												v268 = bic_r(v239, v266);
												v269 = any(&v267);
												if v269 {
													sta_u32(v38, v267, splat(8u32 as u32));
													break 'b65;
												} else {
													break 'b65;
												}
											}
											v275 = any(&v268);
											if v275 {
												'b70: {
													v278 = orr_r(v263, ceq_r(v39, splat(8u32 as u32)));
													v281 = and_r(v278, ceq_r(a1, splat(93u32 as u32)));
													v282 = and_r(v268, v281);
													v283 = bic_r(v268, v281);
													v284 = any(&v282);
													if v284 {
														sta_u32(v38, v282, splat(9u32 as u32));
														break 'b70;
													} else {
														break 'b70;
													}
												}
												v290 = any(&v283);
												if v290 {
													'b75: {
														v293 = ceq_r(v39, splat(10u32 as u32));
														v294 = and_r(v283, v293);
														v295 = bic_r(v283, v293);
														v296 = any(&v294);
														if v296 {
															v299 = add64(a0, splat64(56u64 as u64));
															v300 = cge_r(a1, splat(48u32 as u32));
															v303 = and_r(and_r(v300, cle_r(a1, splat(57u32 as u32))), splat(1));
															v304 = lda_u32(v299, v294);
															sta_u32(v299, v294, orr_r(v304, v303));
															sta_u32(v38, v294, splat(9u32 as u32));
															break 'b75;
														} else {
															break 'b75;
														}
													}
													v310 = any(&v295);
													if v310 {
														i765ba445de5abb68(cx, fp.wrapping_add(3584), v295, a0, a1);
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
	} else {
		return ;
	}
}

/// `blob_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb5e49af80fc89d6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) -> bool {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: i64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v52: u32;
	let mut v47: R<1>;
	let mut v53: i64;
	let mut v57: i64;
	let mut v58: bool;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v67: bool;
	let mut v70: bool;
	let mut v73: bool;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: i64;
	let mut v87: u64;
	let mut v88: i64;
	let mut v91: u64;
	let mut v92: i64;
	let mut v95: bool;
	let mut v96: R<1>;
	let mut v99: u32;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = (fp as u64).wrapping_add(6400);
		v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
		v21 = (fp as u64).wrapping_add(37632);
		v22 = (fp as u64).wrapping_add(49408);
		i5b811087219a0c20(cx, fp.wrapping_add(73216), v4, a0, a1);
		v24 = (fp as u64).wrapping_add(91136);
		core::ptr::copy((v24 as u64) as *const u8, (v21 as u64) as *mut u8, 368);
		v27 = (fp as u64).wrapping_add(37936);
		(((v27 as u64)) as *mut u32).write_unaligned(1u32);
		v29 = (fp as u64).wrapping_add(37912);
		(((v29 as u64)) as *mut u64).write_unaligned(0u64);
		v31 = (fp as u64).wrapping_add(37896);
		(((v31 as u64)) as *mut i64).write_unaligned(v20);
		v33 = (fp as u64).wrapping_add(61440);
		v35 = (fp as u64).wrapping_add(18176);
		core::ptr::copy((v21 as u64) as *const u8, (v18 as u64) as *mut u8, 368);
		v38 = i193e67d304009007(cx, fp.wrapping_add(31232), v4, v18);
		if ((v38 != 4294967295u32)) {
			(v41, v42, v43) = (v38, v10, v17);
			'l3: loop {
				v52 = 1u32;
				'l5: loop {
					'b10: {
						v53 = i5806d272adc688ee(cx, fp.wrapping_add(31232), v4, a0, a1, v41, v52);
						v57 = (((a2.wrapping_add((((v52 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
						v58 = (v53 == v57);
						v59 = bic_r(v4, v42);
						v60 = any(&v59);
						if v60 {
							v64 = v52.wrapping_add(1u32);
							if v60 {
								'b15: {
									v67 = (v64 < 4u32);
									if v67 {
										v70 = if any(&v59) { v58 } else { v67 };
										v73 = v70;
										break 'b15;
									} else {
										v73 = v67;
										break 'b15;
									}
								}
								if v73 {
									v52 = v64;
									continue 'l5;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b16: {
						if ((!v58)) {
							(v79, v80) = (v42, v43);
							break 'b16;
						} else {
							if v60 {
								v84 = i5806d272adc688ee(cx, fp.wrapping_add(31232), v59, a0, a1, v41, 4u32);
								(((a3 as u64)) as *mut u32).write_unaligned(((v84 as u32)));
								v87 = a3.wrapping_add(4u64);
								v88 = i5806d272adc688ee(cx, fp.wrapping_add(31232), v59, a0, a1, v41, 5u32);
								(((v87 as u64)) as *mut u32).write_unaligned(((v88 as u32)));
								v91 = a3.wrapping_add(8u64);
								v92 = i5806d272adc688ee(cx, fp.wrapping_add(31232), v59, a0, a1, v41, 6u32);
								(((v91 as u64)) as *mut u32).write_unaligned(((v92 as u32)));
								v95 = if any(&v59) { true } else { v43 };
								v96 = orr_r(v42, v59);
								(v79, v80) = (v96, v95);
								break 'b16;
							} else {
								(v79, v80) = (v42, v43);
								break 'b16;
							}
						}
					}
					v81 = bic_r(v4, v79);
					v82 = any(&v81);
					if v82 {
						v99 = i193e67d304009007(cx, fp.wrapping_add(31232), v81, v18);
						if v82 {
							if ((v99 != 4294967295u32)) {
								(v41, v42, v43) = (v99, v79, v80);
								continue 'l3;
							} else {
								(v45, v46) = (v79, v80);
								break 'b4;
							}
						} else {
							(v45, v46) = (v79, v80);
							break 'b4;
						}
					} else {
						(v45, v46) = (v79, v80);
						break 'b4;
					}
				}
			}
		} else {
			(v45, v46) = (v10, v17);
			break 'b4;
		}
	}
	v47 = bic_r(v4, v45);
	return (if any(&v47) { false } else { v46 });
}

/// `phase_sketch`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb6e3b27ac5f813b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: u32, a4: R<1>, a5: u32, a6: u64, a7: u64, a8: u64) {
	let mut v6: R<1>;
	let mut v28: u64;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v59: R<1>;
	let mut v60: u32;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u32;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v149: R<1>;
	let mut v132: R<2>;
	let mut v133: u64;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v163: R<2>;
	let mut v167: u64;
	let mut v157: R<1>;
	let mut v171: R<1>;
	let mut v172: u32;
	let mut v174: R<1>;
	let mut v176: u64;
	let mut v177: R<1>;
	let mut v183: u32;
	let mut v187: R<1>;
	let mut v189: u32;
	let mut v192: i64;
	let mut v195: i32;
	let mut v199: u32;
	'b5: {
		v6 = k;
		v28 = a2.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
		v31 = v28.wrapping_add(((a3.wrapping_mul(84352u32) as u64)));
		v32 = add64(a0, splat64(208u64 as u64));
		v33 = lda_u32(v32, v6);
		v35 = cne_r(v33, splat(4294967295u32 as u32));
		v36 = and_r(v6, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = lda_u32(v32, v36);
				v40 = idc409084c52b5dc6(cx, fp.wrapping_add(19456), v36, a0, v39);
				v41 = bsl_w(v36, v40, splat64(0u64 as u64));
				v43 = lda_u64_o(add64(v41, splat64(336u64 as u64)), v36);
				v45 = add_r((lo::<1, 2>(v43)), splat(216u32 as u32));
				v46 = (!0u32);
				v48 = cat_w(and_r(v45, splat(v46 as u32)), R([vdupq_n_u32(0); 1]));
				v51 = lda_u32_o(add64(v41, cat_w(v45, R([vdupq_n_u32(0); 1]))), v36);
				v55 = lo::<1, 2>(add64(v48, mul64(sx64(v51), splat64((1i64 as i64) as u64))));
				v59 = lda_u32_o(add64(v41, cat_w(add_r(v45, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v36);
				v60 = 8u32.wrapping_mul(a3);
				v61 = cgt_r(v59, splat(v60 as u32));
				v62 = v61;
				v63 = and_r(v36, v62);
				v64 = any(&v63);
				if v64 {
					v79 = lda_u32_o(add64(v41, cat_w(add_r(add_r(v55, splat(v60 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v63);
					v81 = bsl_r(v63, cgt_r(v79, splat(0u32 as u32)), v61);
					v84 = v81;
					break 'b6;
				} else {
					v84 = v61;
					break 'b6;
				}
			}
			v85 = v84;
			v86 = and_r(v36, v85);
			v87 = any(&v86);
			if v87 {
				v89 = add_r(v55, splat(v60 as u32));
				v91 = cat_w(and_r(v89, splat(v46 as u32)), R([vdupq_n_u32(0); 1]));
				v94 = lda_u32_o(add64(v41, cat_w(v89, R([vdupq_n_u32(0); 1]))), v86);
				v99 = bsl_r(v86, (lo::<1, 2>(add64(v91, mul64(sx64(v94), splat64((1i64 as i64) as u64))))), splat(4294967295u32 as u32));
				v103 = lda_u32_o(add64(v41, cat_w(add_r(v89, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
				v105 = bsl_r(v86, add_r(v99, v103), splat(0u32 as u32));
				(v67, v68, v69) = (v99, v41, v105);
				break 'b5;
			} else {
				(v67, v68, v69) = (splat(4294967295u32 as u32), v41, splat(0u32 as u32));
				break 'b5;
			}
		} else {
			(v67, v68, v69) = (splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			break 'b5;
		}
	}
	'b11: {
		v70 = cne_r(v67, splat(4294967295u32 as u32));
		v71 = v70;
		v72 = and_r(v6, v71);
		v73 = any(&v72);
		if v73 {
			v108 = (l64(v68)[first(&v72) & 7] as u64);
			v109 = (words1(v67)[first(&v72) & 7] as u32);
			v110 = (words1(v69)[first(&v72) & 7] as u32);
			i3b6bd7693e6af70d(cx, fp.wrapping_add(19456), v72, v31, v108, v109, v110, a4, a5);
			break 'b11;
		} else {
			break 'b11;
		}
	}
	'b16: {
		v116 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v117 = (v116 as u32);
		v119 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v120 = (v119 as u32);
		v122 = ceq_r(a4, splat(0u32 as u32));
		v123 = and_r(v6, v122);
		v124 = any(&v123);
		if v124 {
			'b19: {
				icea522d4621e4407(cx, fp.wrapping_add(19456), v123, v31);
				v127 = and_r(v123, v71);
				v128 = any(&v127);
				if v128 {
					'b22: {
						v139 = (l64(v68)[first(&v127) & 7] as u64);
						v140 = (words1(v67)[first(&v127) & 7] as u32);
						v141 = (words1(v69)[first(&v127) & 7] as u32);
						v142 = i0e63ec10a839d21b(cx, fp.wrapping_add(21504), v127, v31, v139, v140, v141, true);
						v143 = ceq_r(v142, R([vdupq_n_u32(0); 1]));
						v144 = v143;
						v145 = and_r(v127, v144);
						v146 = any(&v145);
						if v146 {
							icea522d4621e4407(cx, fp.wrapping_add(21504), v145, v31);
							break 'b22;
						} else {
							break 'b22;
						}
					}
					v157 = bsl_r(v127, v143, v70);
					v149 = v157;
					break 'b19;
				} else {
					v149 = v70;
					break 'b19;
				}
			}
			v150 = v149;
			v151 = and_r(v123, v150);
			v152 = any(&v151);
			if v152 {
				icea522d4621e4407(cx, fp.wrapping_add(19456), v151, v31);
				break 'b16;
			} else {
				break 'b16;
			}
		} else {
			break 'b16;
		}
	}
	'b25: {
		v132 = fla((fp as u64).wrapping_add(10496), 248);
		v133 = (l64(a0)[first(&v6) & 7] as u64);
		v135 = eq64(a0, splat64(v133 as u64));
		v136 = bic_r(v6, v135);
		v137 = any(&v136);
		if v137 {
			i1882d4a14ca38db1(cx, fp.wrapping_add(19456), v6, a0, splat64(a1 as u64));
			v163 = fla((fp as u64).wrapping_add(36864), 248);
			cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(36864), &v6, 248);
			break 'b25;
		} else {
			ic4c402d89b242fcc(cx, fp.wrapping_add(19456), v6, v133, a1);
			v167 = (fp as u64).wrapping_add(36864);
			cpy(at((fp as u64).wrapping_add(10496), iota(0), 248), [(v167 as u64); 8], &v6, 248);
			break 'b25;
		}
	}
	'b28: {
		ie34424a2c2e74c4e(cx, fp.wrapping_add(19456), v6, v31, v132, a3, a4, a5, a6);
		v171 = lda_u32(v32, v6);
		v172 = (words1(v171)[first(&v6) & 7] as u32);
		i1253d7167942cfcf(cx, fp.wrapping_add(19456), v6, v31, a0, v172, a1, v120, a3, a4, a5, a6);
		v174 = i3d8a4fd0724a1b8a(cx, fp.wrapping_add(19456), v6, v31, 0u64, 0u32, a4, a5, a6);
		if v124 {
			v176 = a7.wrapping_add(0u64);
			v177 = i26f9a707f54db9a2(cx, fp.wrapping_add(19456), v123, a8, 1u32, v174, 8u32);
			(((v176 as u64)) as *mut u32).write_unaligned((words1(v177)[last(&v123)] as u32));
			break 'b28;
		} else {
			break 'b28;
		}
	}
	v183 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	if ((v183 == 4294967295u32)) {
		return ;
	} else {
		v187 = i3d8a4fd0724a1b8a(cx, fp.wrapping_add(19456), v6, v31, a1, v183, a4, a5, a6);
		if v124 {
			v189 = v117.wrapping_add(216u32);
			v192 = (((v189 & ((!0u32)))) as i64);
			v195 = (((a1.wrapping_add(((v189 as u64))) as u64)) as *const i32).read_unaligned();
			v199 = (v192.wrapping_add((((v195 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			i29dc4b77cafe65ea(cx, fp.wrapping_add(19456), v123, a1, v199.wrapping_add(8u32.wrapping_mul(a3)), splat(v183 as u32), v174, 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_ranges_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb9faf7b969a8f4d(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v123: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(83968), v6);
	v56 = (fp as u64).wrapping_add(100864);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i1589d6829c219f01(cx, fp.wrapping_add(83968), v6, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i31c96e1c255d59d3(cx, fp.wrapping_add(83968), v6, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v105 = fla((fp as u64).wrapping_add(19968), 216);
					v106 = fla((fp as u64).wrapping_add(26880), 216);
					ic2e5853667289005(cx, fp.wrapping_add(83968), v102, v53, v67, v70, false);
					v108 = fla((fp as u64).wrapping_add(103936), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(103936), &v102, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(103936), &v102, 216);
					v112 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = fla((fp as u64).wrapping_add(33792), 64);
					v114 = v67.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = i3da52405010071fc(cx, fp.wrapping_add(83968), v102, v53, v115);
					v117 = fla((fp as u64).wrapping_add(35840), 64);
					i111923976bd307b7(cx, fp.wrapping_add(83968), v102, v116, v112);
					v119 = fla((fp as u64).wrapping_add(87040), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(87040), &v102, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(87040), &v102, 64);
					v123 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v124 = (((v114 as u64)) as *const u32).read_unaligned();
					v125 = i3da52405010071fc(cx, fp.wrapping_add(83968), v102, v53, v124);
					v126 = fla((fp as u64).wrapping_add(38144), 104);
					v128 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v129 = i3da52405010071fc(cx, fp.wrapping_add(83968), v102, v53, v128);
					v130 = fla((fp as u64).wrapping_add(83968), 64);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v102, 64);
					v132 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
					v134 = lda_u32_o(add64(v132, splat64(4u64 as u64)), v102);
					v135 = fla((fp as u64).wrapping_add(41472), 104);
					i790cf73dd786f7c2(cx, fp.wrapping_add(83968), v102, splat64(v129 as u64), v105, v134);
					v137 = fla((fp as u64).wrapping_add(110080), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(110080), &v102, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(110080), &v102, 104);
					v141 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v143 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v144 = fla((fp as u64).wrapping_add(83968), 216);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(19968), &v102, 216);
					v146 = fla((fp as u64).wrapping_add(84152), 216);
					v147 = ld_u64(((fp as u64).wrapping_add(84152)) as *const u8, iota(0), 216);
					v149 = lda_u32_o(add64(v147, splat64(0u64 as u64)), v102);
					v152 = clt_r(v93, add_r(v149, splat(8u32 as u32)));
					v153 = and_r(v102, v152);
					v154 = any(&v153);
					if v154 {
						v157 = fla((fp as u64).wrapping_add(44800), 288);
						i58d976a7192004c9(cx, fp.wrapping_add(83968), v153, v105, splat64(v125 as u64));
						v159 = fla((fp as u64).wrapping_add(109056), 288);
						cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(109056), &v153, 288);
						i1960afc58d6632c4(cx, fp.wrapping_add(83968), v153, splat64(v125 as u64), v126, v157, v93);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v164 = fla((fp as u64).wrapping_add(54016), 216);
				i538abe46fb2bd718(cx, fp.wrapping_add(83968), v102, v105);
				v166 = fla((fp as u64).wrapping_add(99840), 216);
				cpyb((fp as u64).wrapping_add(54016), (fp as u64).wrapping_add(99840), &v102, 216);
				v168 = ld_u32(((fp as u64).wrapping_add(54016)) as *const u8, iota(0), 216);
				v169 = fla((fp as u64).wrapping_add(60928), 216);
				i538abe46fb2bd718(cx, fp.wrapping_add(83968), v102, v105);
				cpyb((fp as u64).wrapping_add(60928), (fp as u64).wrapping_add(99840), &v102, 216);
				v173 = ld_u32(((fp as u64).wrapping_add(60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v174 = add_r(v168, v173);
				cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v102, 64);
				v176 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
				v178 = lda_u32_o(add64(v176, splat64(4u64 as u64)), v102);
				v181 = clt_r(v93, mul_r(v174, v178));
				v182 = and_r(v102, v181);
				v183 = any(&v182);
				if v183 {
					v185 = fla((fp as u64).wrapping_add(67840), 480);
					i92b7fc07d52d5fc7(cx, fp.wrapping_add(83968), v182, v105, splat64(v125 as u64));
					v187 = fla((fp as u64).wrapping_add(121344), 480);
					cpyb((fp as u64).wrapping_add(67840), (fp as u64).wrapping_add(121344), &v182, 480);
					v190 = lda_u32_o(add64(v123, splat64(36u64 as u64)), v182);
					v192 = cne_r(v190, splat(0u32 as u32));
					v193 = bic_r(v182, v192);
					i0a52e1909791f8ee(cx, fp.wrapping_add(83968), v182, splat64(v125 as u64), v126, v185, bsl_r(v193, v141, v143), v93);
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

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icba35018836c7875(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v119: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v135: u32;
	let mut v143: u32;
	let mut v138: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v156: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v184: u32;
	let mut v188: u32;
	let mut v170: u32;
	let mut v196: u32;
	let mut v191: u32;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: u32;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v209: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: u64;
	let mut v231: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v235: u32;
	let mut v237: u32;
	let mut v241: u32;
	let mut v223: u32;
	let mut v249: u32;
	let mut v244: u32;
	let mut v251: u32;
	let mut v252: u64;
	let mut v253: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v262: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v271: u64;
	let mut v284: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v288: u32;
	let mut v290: u32;
	let mut v294: u32;
	let mut v276: u32;
	let mut v302: u32;
	let mut v297: u32;
	let mut v304: u32;
	let mut v305: u64;
	let mut v306: u32;
	let mut v309: u64;
	let mut v310: u32;
	let mut v311: u64;
	let mut v315: u32;
	let mut v318: u64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v321: u32;
	let mut v322: u64;
	let mut v324: u64;
	let mut v337: u64;
	let mut v338: u32;
	let mut v339: u64;
	let mut v341: u32;
	let mut v343: u32;
	let mut v347: u32;
	let mut v329: u32;
	let mut v355: u32;
	let mut v350: u32;
	let mut v357: u32;
	let mut v358: u64;
	let mut v359: u32;
	let mut v362: u64;
	let mut v363: u32;
	let mut v364: u64;
	let mut v368: u32;
	let mut v371: u64;
	let mut v372: u32;
	let mut v373: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v377: u64;
	let mut v390: u64;
	let mut v391: u32;
	let mut v392: u64;
	let mut v394: u32;
	let mut v396: u32;
	let mut v400: u32;
	let mut v382: u32;
	let mut v408: u32;
	let mut v403: u32;
	let mut v410: u32;
	let mut v411: u64;
	let mut v412: u32;
	let mut v415: u64;
	let mut v416: u32;
	let mut v417: u64;
	let mut v421: u32;
	let mut v424: u64;
	let mut v425: u32;
	let mut v426: u64;
	let mut v427: u32;
	let mut v428: u64;
	let mut v430: u64;
	let mut v443: u64;
	let mut v444: u32;
	let mut v445: u64;
	let mut v447: u32;
	let mut v449: u32;
	let mut v453: u32;
	let mut v435: u32;
	let mut v461: u32;
	let mut v456: u32;
	let mut v463: u32;
	let mut v464: u64;
	let mut v465: u32;
	let mut v468: u64;
	let mut v469: u32;
	let mut v470: u64;
	let mut v474: u32;
	let mut v477: u64;
	let mut v478: u32;
	let mut v479: u64;
	let mut v480: u32;
	let mut v481: u64;
	let mut v483: u64;
	let mut v496: u64;
	let mut v497: u32;
	let mut v498: u64;
	let mut v500: u32;
	let mut v502: u32;
	let mut v506: u32;
	let mut v488: u32;
	let mut v509: u32;
	let mut v511: u32;
	let mut v512: u64;
	let mut v513: u32;
	let mut v516: u64;
	let mut v517: u32;
	let mut v518: u64;
	let mut v522: u32;
	let mut v525: u64;
	let mut v526: u32;
	let mut v527: u64;
	let mut v528: u32;
	let mut v529: u64;
	let mut v531: u64;
	let mut v536: u32;
	v10 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(20992), v10);
	v67 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v71 = (((v65.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v72 = i1589d6829c219f01(cx, fp.wrapping_add(20992), v10, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i31c96e1c255d59d3(cx, fp.wrapping_add(20992), v10, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v62) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v10, v113);
			v115 = bic_r(v10, v114);
			v116 = any(&v115);
			if v116 {
				'b14: {
					v118 = v83.wrapping_add(16u64);
					v119 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v119.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v125 = v80.wrapping_add(0u64);
							v126 = (((v125 as u64)) as *const u32).read_unaligned();
							v127 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v126);
							v129 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v131 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v135 = v129.wrapping_add(128u32.wrapping_mul(v131.wrapping_mul(8u32).wrapping_add(0u32)));
							if v116 {
								v143 = 0u32;
								'l15: loop {
									v145 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
									v146 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v145);
									v147 = 4u32.wrapping_mul(v143);
									v150 = v146.wrapping_add(((344u32.wrapping_add(v147) as u64)));
									v151 = (((v125 as u64)) as *const u32).read_unaligned();
									v152 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v151);
									v156 = (((v152.wrapping_add(((v135.wrapping_add(v147) as u64))) as u64)) as *const u32).read_unaligned();
									(((v150 as u64)) as *mut u32).write_unaligned(v156);
									if v116 {
										v170 = v143.wrapping_add(1u32);
										if v116 {
											if ((v170 < 32u32)) {
												v143 = v170;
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
						v159 = v80.wrapping_add(8u64);
						v160 = (((v159 as u64)) as *const u32).read_unaligned();
						v161 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v160);
						v162 = (((v159 as u64)) as *const u32).read_unaligned();
						v163 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v115, v71, v162);
						v165 = (((v163.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v115, v161, v165);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v138 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v138.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v178 = v80.wrapping_add(0u64);
							v179 = (((v178 as u64)) as *const u32).read_unaligned();
							v180 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v179);
							v182 = (((v180.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v184 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v188 = v182.wrapping_add(128u32.wrapping_mul(v184.wrapping_mul(8u32).wrapping_add(1u32)));
							if v116 {
								v196 = 0u32;
								'l26: loop {
									v198 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v199 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v198);
									v200 = 4u32.wrapping_mul(v196);
									v203 = v199.wrapping_add(((344u32.wrapping_add(v200) as u64)));
									v204 = (((v178 as u64)) as *const u32).read_unaligned();
									v205 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v204);
									v209 = (((v205.wrapping_add(((v188.wrapping_add(v200) as u64))) as u64)) as *const u32).read_unaligned();
									(((v203 as u64)) as *mut u32).write_unaligned(v209);
									if v116 {
										v223 = v196.wrapping_add(1u32);
										if v116 {
											if ((v223 < 32u32)) {
												v196 = v223;
												continue 'l26;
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
						}
						v212 = v80.wrapping_add(12u64);
						v213 = (((v212 as u64)) as *const u32).read_unaligned();
						v214 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v213);
						v215 = (((v212 as u64)) as *const u32).read_unaligned();
						v216 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v115, v71, v215);
						v218 = (((v216.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v115, v214, v218);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v191 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v191.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v231 = v80.wrapping_add(0u64);
							v232 = (((v231 as u64)) as *const u32).read_unaligned();
							v233 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v232);
							v235 = (((v233.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v237 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v241 = v235.wrapping_add(128u32.wrapping_mul(v237.wrapping_mul(8u32).wrapping_add(2u32)));
							if v116 {
								v249 = 0u32;
								'l39: loop {
									v251 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v252 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v251);
									v253 = 4u32.wrapping_mul(v249);
									v256 = v252.wrapping_add(((344u32.wrapping_add(v253) as u64)));
									v257 = (((v231 as u64)) as *const u32).read_unaligned();
									v258 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v257);
									v262 = (((v258.wrapping_add(((v241.wrapping_add(v253) as u64))) as u64)) as *const u32).read_unaligned();
									(((v256 as u64)) as *mut u32).write_unaligned(v262);
									if v116 {
										v276 = v249.wrapping_add(1u32);
										if v116 {
											if ((v276 < 32u32)) {
												v249 = v276;
												continue 'l39;
											} else {
												break 'b40;
											}
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								}
							} else {
								break 'b40;
							}
						}
						v265 = v80.wrapping_add(16u64);
						v266 = (((v265 as u64)) as *const u32).read_unaligned();
						v267 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v266);
						v268 = (((v265 as u64)) as *const u32).read_unaligned();
						v269 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v115, v71, v268);
						v271 = (((v269.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v115, v267, v271);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v244 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v244.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v284 = v80.wrapping_add(0u64);
							v285 = (((v284 as u64)) as *const u32).read_unaligned();
							v286 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v285);
							v288 = (((v286.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v290 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v294 = v288.wrapping_add(128u32.wrapping_mul(v290.wrapping_mul(8u32).wrapping_add(3u32)));
							if v116 {
								v302 = 0u32;
								'l52: loop {
									v304 = (((v80.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v305 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v304);
									v306 = 4u32.wrapping_mul(v302);
									v309 = v305.wrapping_add(((344u32.wrapping_add(v306) as u64)));
									v310 = (((v284 as u64)) as *const u32).read_unaligned();
									v311 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v310);
									v315 = (((v311.wrapping_add(((v294.wrapping_add(v306) as u64))) as u64)) as *const u32).read_unaligned();
									(((v309 as u64)) as *mut u32).write_unaligned(v315);
									if v116 {
										v329 = v302.wrapping_add(1u32);
										if v116 {
											if ((v329 < 32u32)) {
												v302 = v329;
												continue 'l52;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								}
							} else {
								break 'b53;
							}
						}
						v318 = v80.wrapping_add(20u64);
						v319 = (((v318 as u64)) as *const u32).read_unaligned();
						v320 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v319);
						v321 = (((v318 as u64)) as *const u32).read_unaligned();
						v322 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v115, v71, v321);
						v324 = (((v322.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v115, v320, v324);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v297 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v297.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v337 = v80.wrapping_add(0u64);
							v338 = (((v337 as u64)) as *const u32).read_unaligned();
							v339 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v338);
							v341 = (((v339.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v343 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v347 = v341.wrapping_add(128u32.wrapping_mul(v343.wrapping_mul(8u32).wrapping_add(4u32)));
							if v116 {
								v355 = 0u32;
								'l65: loop {
									v357 = (((v80.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v358 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v357);
									v359 = 4u32.wrapping_mul(v355);
									v362 = v358.wrapping_add(((344u32.wrapping_add(v359) as u64)));
									v363 = (((v337 as u64)) as *const u32).read_unaligned();
									v364 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v363);
									v368 = (((v364.wrapping_add(((v347.wrapping_add(v359) as u64))) as u64)) as *const u32).read_unaligned();
									(((v362 as u64)) as *mut u32).write_unaligned(v368);
									if v116 {
										v382 = v355.wrapping_add(1u32);
										if v116 {
											if ((v382 < 32u32)) {
												v355 = v382;
												continue 'l65;
											} else {
												break 'b66;
											}
										} else {
											break 'b66;
										}
									} else {
										break 'b66;
									}
								}
							} else {
								break 'b66;
							}
						}
						v371 = v80.wrapping_add(24u64);
						v372 = (((v371 as u64)) as *const u32).read_unaligned();
						v373 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v372);
						v374 = (((v371 as u64)) as *const u32).read_unaligned();
						v375 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v115, v71, v374);
						v377 = (((v375.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v115, v373, v377);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v350 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v350.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v390 = v80.wrapping_add(0u64);
							v391 = (((v390 as u64)) as *const u32).read_unaligned();
							v392 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v391);
							v394 = (((v392.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v396 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v400 = v394.wrapping_add(128u32.wrapping_mul(v396.wrapping_mul(8u32).wrapping_add(5u32)));
							if v116 {
								v408 = 0u32;
								'l78: loop {
									v410 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v411 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v410);
									v412 = 4u32.wrapping_mul(v408);
									v415 = v411.wrapping_add(((344u32.wrapping_add(v412) as u64)));
									v416 = (((v390 as u64)) as *const u32).read_unaligned();
									v417 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v416);
									v421 = (((v417.wrapping_add(((v400.wrapping_add(v412) as u64))) as u64)) as *const u32).read_unaligned();
									(((v415 as u64)) as *mut u32).write_unaligned(v421);
									if v116 {
										v435 = v408.wrapping_add(1u32);
										if v116 {
											if ((v435 < 32u32)) {
												v408 = v435;
												continue 'l78;
											} else {
												break 'b79;
											}
										} else {
											break 'b79;
										}
									} else {
										break 'b79;
									}
								}
							} else {
								break 'b79;
							}
						}
						v424 = v80.wrapping_add(28u64);
						v425 = (((v424 as u64)) as *const u32).read_unaligned();
						v426 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v425);
						v427 = (((v424 as u64)) as *const u32).read_unaligned();
						v428 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v115, v71, v427);
						v430 = (((v428.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v115, v426, v430);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v403 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v403.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v443 = v80.wrapping_add(0u64);
							v444 = (((v443 as u64)) as *const u32).read_unaligned();
							v445 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v444);
							v447 = (((v445.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v449 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v453 = v447.wrapping_add(128u32.wrapping_mul(v449.wrapping_mul(8u32).wrapping_add(6u32)));
							if v116 {
								v461 = 0u32;
								'l91: loop {
									v463 = (((v80.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v464 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v463);
									v465 = 4u32.wrapping_mul(v461);
									v468 = v464.wrapping_add(((344u32.wrapping_add(v465) as u64)));
									v469 = (((v443 as u64)) as *const u32).read_unaligned();
									v470 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v469);
									v474 = (((v470.wrapping_add(((v453.wrapping_add(v465) as u64))) as u64)) as *const u32).read_unaligned();
									(((v468 as u64)) as *mut u32).write_unaligned(v474);
									if v116 {
										v488 = v461.wrapping_add(1u32);
										if v116 {
											if ((v488 < 32u32)) {
												v461 = v488;
												continue 'l91;
											} else {
												break 'b92;
											}
										} else {
											break 'b92;
										}
									} else {
										break 'b92;
									}
								}
							} else {
								break 'b92;
							}
						}
						v477 = v80.wrapping_add(32u64);
						v478 = (((v477 as u64)) as *const u32).read_unaligned();
						v479 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v478);
						v480 = (((v477 as u64)) as *const u32).read_unaligned();
						v481 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v115, v71, v480);
						v483 = (((v481.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i768f3e9b3b350051(cx, fp.wrapping_add(20992), v115, v479, v483);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v456 = (((v118 as u64)) as *const u32).read_unaligned();
				if ((((v456.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v496 = v80.wrapping_add(0u64);
						v497 = (((v496 as u64)) as *const u32).read_unaligned();
						v498 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v497);
						v500 = (((v498.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v502 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v506 = v500.wrapping_add(128u32.wrapping_mul(v502.wrapping_mul(8u32).wrapping_add(7u32)));
						if v116 {
							v509 = 0u32;
							'l103: loop {
								v511 = (((v80.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v512 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v511);
								v513 = 4u32.wrapping_mul(v509);
								v516 = v512.wrapping_add(((344u32.wrapping_add(v513) as u64)));
								v517 = (((v496 as u64)) as *const u32).read_unaligned();
								v518 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v517);
								v522 = (((v518.wrapping_add(((v506.wrapping_add(v513) as u64))) as u64)) as *const u32).read_unaligned();
								(((v516 as u64)) as *mut u32).write_unaligned(v522);
								if v116 {
									v536 = v509.wrapping_add(1u32);
									if v116 {
										if ((v536 < 32u32)) {
											v509 = v536;
											continue 'l103;
										} else {
											break 'b104;
										}
									} else {
										break 'b104;
									}
								} else {
									break 'b104;
								}
							}
						} else {
							break 'b104;
						}
					}
					v525 = v80.wrapping_add(36u64);
					v526 = (((v525 as u64)) as *const u32).read_unaligned();
					v527 = i3da52405010071fc(cx, fp.wrapping_add(20992), v115, v64, v526);
					v528 = (((v525 as u64)) as *const u32).read_unaligned();
					v529 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20992), v115, v71, v528);
					v531 = (((v529.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i768f3e9b3b350051(cx, fp.wrapping_add(20992), v115, v527, v531);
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

/// `fx_checked_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbb0410afcbb56a9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v16 = add64(a0, splat64(8u64 as u64));
		v17 = lda_u64(v16, v0);
		v18 = mul_r(splat(8u32 as u32), a1);
		v24 = lda_u32_o(add64(v17, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v25 = add64(a0, splat64(52u64 as u64));
		v26 = lda_u32(v25, v0);
		v27 = ceq_r(v26, splat(4u32 as u32));
		v28 = v27;
		v29 = and_r(v0, v28);
		v31 = lda_u32(add64(a0, splat64(44u64 as u64)), v29);
		v34 = and_r(v27, ceq_r(v31, splat(1u32 as u32)));
		v35 = and_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			v38 = ceq_r(v24, splat(1u32 as u32));
			v39 = v38;
			v40 = and_r(v35, v39);
			v41 = lda_u64(v16, v40);
			v47 = lda_u32_o(add64(v41, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v40);
			v49 = lda_u32(add64(a0, splat64(48u64 as u64)), v40);
			v51 = and_r(v38, ceq_r(v47, v49));
			(v54, v55) = (v35, v51);
			break 'b3;
		} else {
			(v54, v55) = (v9, splat(if v13 { u32::MAX } else { 0 }));
			break 'b3;
		}
	}
	v56 = bic_r(v0, v54);
	v57 = lda_u32(v25, v56);
	v59 = ceq_r(v57, splat(4u32 as u32));
	v60 = and_r(v56, v59);
	v62 = bsl_r(v60, ceq_r(v24, splat(3u32 as u32)), v55);
	v63 = orr_r(v54, v60);
	v64 = bic_r(v56, v63);
	return bsl_r(v64, ceq_r(v24, splat(0u32 as u32)), v62);
}

/// `wave_filter_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbdcfb9234081fbc(cx: Cx) {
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
	ia98b5c96e98ef0a3(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_sort_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbe59783ef706e2c(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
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
								v142 = i4fbf006c9ab57338(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `merge_enc_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbfafa971fa138a3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v55: u32;
	let mut v53: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(14336);
		ic8dff97a8b583b75(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false);
		v14 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		v18 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = (fp as u64).wrapping_add(21248);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v21);
		v23 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(32768), v2, v22, v18);
		v25 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v25 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v28 = (((v20 as u64)) as *const u32).read_unaligned();
		v29 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v28);
		v31 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v31);
		v33 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v38 = (fp as u64).wrapping_add(28928);
		i336bede90e51d071(cx, fp.wrapping_add(32768), v2, v32, v11, v37);
		v40 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v40 as u64) as *const u8, (v38 as u64) as *mut u8, 104);
		v43 = (((v38.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v45 = (((v38.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v47 = (((v33 as u64)) as *const u64).read_unaligned();
		v49 = (((v47.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v49 != 0u32)) {
			v55 = 0u32;
			break 'b3;
		} else {
			v53 = v45.wrapping_mul(v43);
			v55 = v53;
			break 'b3;
		}
	}
	return v55;
}

