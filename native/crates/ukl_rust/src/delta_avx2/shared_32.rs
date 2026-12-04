//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `room_of_room_of_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i537af8392390b929(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `i128_sub`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53a8d9363bc5c550(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: i64;
	let mut v11: i64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v23: u32;
	let mut v28: u64;
	'b3: {
		v0 = k;
		v6 = (((a0 as u64)) as *const u64).read_unaligned();
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v9 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v11 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v12 = (cx.fp as u64 + 1024);
		(((v12 as u64)) as *mut u64).write_unaligned(v6.wrapping_sub(v7));
		v15 = (cx.fp as u64 + 1032);
		v16 = (v9 as u64);
		v18 = v16.wrapping_sub(((v11 as u64)));
		if ((v6 < v7)) {
			v23 = 1u32;
			break 'b3;
		} else {
			v23 = 0u32;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i64).write_unaligned(((v18.wrapping_sub(((v23 as u64))) as i64)));
	v28 = (cx.fp as u64 + 1536);
	{ let f = [(v12 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v28 as u64) as *mut u8, 16); }
	return ;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53babb6bc41c6b78(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v60: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = i57d3b5f9af46a0a7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
			v32 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v30, and_r(a3, splat(1023u32 as u32)), 1u32);
			v33 = lo::<1, 2>(v32);
			v38 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v40 = clt_r(v33, v38);
			v41 = and_r(v2, v40);
			v42 = bic_r(v2, v41);
			v43 = any(&v42);
			if v43 {
				v49 = i97e5fa354d1ec1db(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v42, a0, a1, a2, 0u32, a3);
				v50 = lo::<1, 2>(v49);
				v51 = sub_r(v33, v38);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v42);
				v60 = bsl_r(v42, add_r(add_r(v38, mul_r(v51, v56)), v50), v33);
				v47 = v60;
				break 'b5;
			} else {
				v47 = v33;
				break 'b5;
			}
		} else {
			v45 = ib26268552c3e093d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, v17, v22, a3);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `anti_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53d6534178ad1c52(cx: Cx) {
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
	i3daee7e58f67408b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i543f776e5a9c0bec(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	'b5: {
		v3 = k;
		v18 = (l64(a0)[first(&v3)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lo::<1, 2>(a3);
			v25 = a1.wrapping_add(112u32);
			v28 = lda_u32(add64(a0, splat64(((v25 as u64)) as u64)), v3);
			v30 = v28;
			v32 = (v25 & ((18446744073709551608u64 as u32)));
			v34 = add_r(splat(v32 as u32), mul_r(v30, splat(8u32 as u32)));
			v36 = add_r(v34, splat(a2.wrapping_mul(120u32) as u32));
			v40 = lda_u32(add64(a0, cat_w(add_r(v36, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v45 = cne_r(and_r(eq64(cat_w(v40, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v46 = bic_r(v3, v45);
			v47 = any(&v46);
			if v47 {
				v56 = lda_u32(add64(a0, cat_w(add_r(v36, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v57 = and_r(v24, v56);
				v58 = add_r(v36, splat(32u32 as u32));
				v61 = lda_u32(add64(a0, cat_w(v58, R([vdupq_n_u32(0); 1]))), v46);
				v63 = v61;
				v65 = and_r(v58, splat(((18446744073709551612u64 as u32)) as u32));
				v67 = add_r(v65, mul_r(v63, splat(4u32 as u32)));
				v69 = add_r(v67, R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
				v72 = lda_u32(add64(a0, cat_w(v69, R([vdupq_n_u32(0); 1]))), v46);
				v76 = lda_u32(add64(a0, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v77 = sub_r(v76, v72);
				v79 = shl64(cat_w(v72, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
				v82 = bsl_w(v46, orr_r(v79, cat_w(v77, R([vdupq_n_u32(0); 1]))), splat64(0u64 as u64));
				v51 = v82;
				break 'b5;
			} else {
				v51 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v49 = i2c82f6b30e64313d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `k0_pass_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54816ade3f81ebb6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = ia7492ef98b4f1ef4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54b2fccccb9b5a54(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v20: i64;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: u64;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v117: bool;
	let mut v149: R<1>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v119: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v128: R<1>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v187: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v189: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v190: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v208: R<1>;
	let mut v215: bool;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v217: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v258: R<1>;
	let mut v261: R<2>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v278: R<1>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v289: R<1>;
	let mut v290: R<2>;
	let mut v294: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v304: bool;
	let mut v322: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v318: R<1>;
	'b5: {
		v4 = k;
		v20 = 0i64;
		v25 = (l64(a0)[first(&v4)] as u64);
		v27 = eq64(a0, splat64(v25 as u64));
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			v32 = ceq_r(a5, splat(4294967295u32 as u32));
			v33 = and_r(v4, v32);
			v34 = bic_r(v4, v33);
			v35 = any(&v34);
			if v35 {
				(v43, v44, v45, v46, v47, v48, v49) = (v34, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
				'l6: loop {
					'b11: {
						v50 = any(&v43);
						if v50 {
							v58 = add64(a0, splat64(176u64 as u64));
							v59 = lda_u64(v58, v43);
							v63 = lda_u32(add64(v59, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v43);
							v64 = clt_r(v44, v63);
							v67 = and_r(v64, clt_r(v45, splat(2u32 as u32)));
							v68 = and_r(v43, v67);
							v69 = any(&v68);
							if v69 {
								'b18: {
									v72 = add64(a0, splat64(184u64 as u64));
									v73 = lda_u64(v72, v68);
									v74 = i6956365a51d6442f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v68, v73, a2, v44);
									v75 = lda_u64(v58, v68);
									v79 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v44))));
									v82 = lda_u32(add64(v75, cat_w(v79, R([vdupq_n_u32(0); 1]))), v68);
									v83 = ceq_r(v74, splat(4294967295u32 as u32));
									v84 = cne_r(v82, splat(1u32 as u32));
									v86 = and_r(v84, cne_r(v82, splat(4u32 as u32)));
									v90 = orr_r(v83, and_r(v86, cne_r(v82, splat(5u32 as u32))));
									v91 = and_r(v68, v90);
									v92 = bic_r(v68, v91);
									v93 = bic_r(v92, v33);
									v94 = any(&v93);
									if v94 {
										'b21: {
											v98 = ceq_r(v82, splat(1u32 as u32));
											v99 = and_r(v93, v98);
											v100 = bic_r(v93, v98);
											v101 = any(&v99);
											if v101 {
												v112 = lda_u64(v72, v99);
												v113 = i43852a35060c2d7d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v99, a0, v112, a2, a3, a4, v44);
												v116 = v113;
												break 'b21;
											} else {
												v116 = splat64(v20 as u64);
												break 'b21;
											}
										}
										'b28: {
											v117 = any(&v100);
											if v117 {
												v119 = lda_u64(v58, v100);
												v123 = lda_u32(add64(v119, cat_w(add_r(v79, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v100);
												v124 = cat_w(v123, R([vdupq_n_u32(0); 1]));
												v128 = lda_u32(add64(v119, cat_w(add_r(v79, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v100);
												v133 = bsl_w(v100, orr_r(v124, shl64(cat_w(v128, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v116);
												v136 = v133;
												break 'b28;
											} else {
												v136 = v116;
												break 'b28;
											}
										}
										v138 = ceq_r(v45, splat(0u32 as u32));
										v139 = and_r(v93, v138);
										v140 = bic_r(v93, v138);
										v141 = bsl_r(v139, v74, v46);
										v142 = bsl_w(v139, v136, v47);
										v143 = bsl_r(v140, v74, v48);
										v144 = bsl_w(v140, v136, v49);
										v146 = bsl_r(v93, add_r(v45, splat(1u32 as u32)), v45);
										(v104, v105, v106, v107, v108) = (v146, v141, v142, v143, v144);
										break 'b18;
									} else {
										(v104, v105, v106, v107, v108) = (v45, v46, v47, v48, v49);
										break 'b18;
									}
								}
								v109 = bic_r(v68, v33);
								v110 = any(&v109);
								if v110 {
									v149 = bsl_r(v109, add_r(v44, splat(1u32 as u32)), v44);
									(v43, v44, v45, v46, v47, v48, v49) = (v109, v149, v104, v105, v106, v107, v108);
									continue 'l6;
								} else {
									(v52, v53, v54, v55, v56) = (v104, v105, v107, v106, v108);
									break 'b11;
								}
							} else {
								(v52, v53, v54, v55, v56) = (v45, v46, v48, v47, v49);
								break 'b11;
							}
						} else {
							(v52, v53, v54, v55, v56) = (v45, v46, v48, v47, v49);
							break 'b11;
						}
					}
					if v35 {
						'b24: {
							v152 = fla(cx.fp as u64 + 11520, 368);
							v153 = fla(cx.fp as u64 + 23296, 368);
							v154 = (l64(a0)[first(&v34)] as u64);
							v156 = eq64(a0, splat64(v154 as u64));
							v157 = bic_r(v34, v156);
							v158 = any(&v157);
							if v158 {
								ica5e9f028ba781f4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v34, a0, a5);
								v162 = fla(cx.fp as u64 + 55296, 368);
								cpy(at((cx.fp as u64 + 23296), iota(0), 368), at((cx.fp as u64 + 55296), iota(0), 368), &v34, 368);
								break 'b24;
							} else {
								ife05b11b020a3d47(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v34, v154, a5);
								v166 = fla(cx.fp as u64 + 55296, 368);
								cpy(at((cx.fp as u64 + 23296), iota(0), 368), at((cx.fp as u64 + 55296), iota(0), 368), &v34, 368);
								break 'b24;
							}
						}
						cpy(at((cx.fp as u64 + 11520), iota(0), 368), at((cx.fp as u64 + 23296), iota(0), 368), &v34, 368);
						v170 = fla(cx.fp as u64 + 11824, 368);
						{ let i = words1(iota(0)); stj_u32(v34, v52, |j| (((cx.fp as u64 + 11824)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v172 = fla(cx.fp as u64 + 11800, 368);
						v173 = cat_w(v53, R([vdupq_n_u32(0); 1]));
						{ let i = words1(iota(0)); stj_u64(v34, orr_r(v173, shl64(cat_w(v54, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64 + 11800)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v178 = fla(cx.fp as u64 + 11784, 368);
						{ let i = words1(iota(0)); stj_u64(v34, v55, |j| (((cx.fp as u64 + 11784)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v180 = fla(cx.fp as u64 + 11792, 368);
						{ let i = words1(iota(0)); stj_u64(v34, v56, |j| (((cx.fp as u64 + 11792)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v182 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v34, v152);
						(v184, v185, v186) = (v34, v182, splat(4294967295u32 as u32));
						'l27: loop {
							'b33: {
								v187 = any(&v184);
								if v187 {
									v193 = cne_r(v185, splat(4294967295u32 as u32));
									v194 = and_r(v184, v193);
									v195 = any(&v194);
									if v195 {
										'b37: {
											v199 = cge_r(v185, v186);
											v200 = and_r(v194, v199);
											v201 = bic_r(v194, v200);
											v202 = bic_r(v201, v33);
											v203 = any(&v202);
											if v203 {
												(v212, v213, v214) = (v202, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
												'l36: loop {
													'b44: {
														v215 = any(&v212);
														if v215 {
															v222 = add64(a0, splat64(176u64 as u64));
															v223 = lda_u64(v222, v212);
															v227 = lda_u32(add64(v223, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v212);
															v230 = and_r(clt_r(v213, v227), v214);
															v231 = and_r(v212, v230);
															v232 = any(&v231);
															if v232 {
																'b47: {
																	v238 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v213))));
																	v239 = lda_u64(v222, v231);
																	v242 = lda_u32(add64(v239, cat_w(v238, R([vdupq_n_u32(0); 1]))), v231);
																	v244 = ceq_r(v242, splat(3u32 as u32));
																	v245 = and_r(v231, v244);
																	v246 = bic_r(v231, v244);
																	v247 = any(&v245);
																	if v247 {
																		v250 = add64(a0, splat64(184u64 as u64));
																		v251 = lda_u64(v250, v245);
																		v252 = i43852a35060c2d7d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v245, a0, v251, a2, a5, v185, v213);
																		v253 = lda_u64(v250, v245);
																		v254 = lda_u64(v222, v245);
																		v258 = lda_u32(add64(v254, cat_w(add_r(v238, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v245);
																		v261 = i43852a35060c2d7d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v245, a0, v253, a2, a5, v185, and_r(R(core::array::from_fn(|r| vshlq_u32(v258.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																		v263 = bsl_r(v245, eq64(v252, v261), v214);
																		v266 = v263;
																		break 'b47;
																	} else {
																		v266 = v214;
																		break 'b47;
																	}
																}
																'b52: {
																	v267 = any(&v246);
																	if v267 {
																		'b53: {
																			v269 = ceq_r(v242, splat(4u32 as u32));
																			v272 = orr_r(v269, ceq_r(v242, splat(5u32 as u32)));
																			v273 = and_r(v246, v272);
																			v274 = bic_r(v246, v272);
																			v275 = any(&v273);
																			if v275 {
																				v283 = lda_u64(add64(a0, splat64(184u64 as u64)), v273);
																				v284 = i43852a35060c2d7d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v273, a0, v283, a2, a5, v185, v213);
																				v285 = lda_u64(v222, v273);
																				v289 = lda_u32(add64(v285, cat_w(add_r(v238, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v273);
																				v290 = cat_w(v289, R([vdupq_n_u32(0); 1]));
																				v294 = lda_u32(add64(v285, cat_w(add_r(v238, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v273);
																				v300 = bsl_r(v273, eq64(v284, orr_r(v290, shl64(cat_w(v294, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v266);
																				v303 = v300;
																				break 'b53;
																			} else {
																				v303 = v266;
																				break 'b53;
																			}
																		}
																		v304 = any(&v274);
																		if v304 {
																			v307 = ceq_r(v242, splat(1u32 as u32));
																			v308 = and_r(v274, v307);
																			v309 = any(&v308);
																			if v309 {
																				v312 = add64(a0, splat64(184u64 as u64));
																				v313 = lda_u64(v312, v308);
																				v314 = i43852a35060c2d7d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v308, a0, v313, a2, a5, v185, v213);
																				v315 = lda_u64(v312, v308);
																				v316 = i43852a35060c2d7d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v308, a0, v315, a2, a3, a4, v213);
																				v318 = bsl_r(v308, eq64(v314, v316), v303);
																				v278 = v318;
																				break 'b52;
																			} else {
																				v278 = v303;
																				break 'b52;
																			}
																		} else {
																			v278 = v303;
																			break 'b52;
																		}
																	} else {
																		v278 = v266;
																		break 'b52;
																	}
																}
																v279 = bic_r(v231, v33);
																v280 = any(&v279);
																if v280 {
																	v322 = bsl_r(v279, add_r(v213, splat(1u32 as u32)), v213);
																	(v212, v213, v214) = (v279, v322, v278);
																	continue 'l36;
																} else {
																	v217 = v278;
																	break 'b44;
																}
															} else {
																v217 = v214;
																break 'b44;
															}
														} else {
															v217 = v214;
															break 'b44;
														}
													}
													v218 = v217;
													v219 = and_r(v202, v218);
													v220 = bsl_r(v219, v185, v186);
													v208 = v220;
													break 'b37;
												}
											} else {
												v208 = v186;
												break 'b37;
											}
										}
										v209 = bic_r(v194, v33);
										v210 = any(&v209);
										if v210 {
											v325 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v209, v152);
											v326 = bsl_r(v209, v325, v185);
											(v184, v185, v186) = (v209, v326, v208);
											continue 'l27;
										} else {
											v189 = v208;
											break 'b33;
										}
									} else {
										v189 = v186;
										break 'b33;
									}
								} else {
									v189 = v186;
									break 'b33;
								}
							}
							v190 = bsl_r(v34, v189, splat(4294967295u32 as u32));
							v39 = v190;
							break 'b5;
						}
					} else {
						v39 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v39 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v37 = if82ff4c1c15c347c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v25, a1, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `ukl_blocks`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54cf223d1e3da623(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64) {
	let mut v0: R<1>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	v0 = k;
	v22 = (cx.fp as u64 + 5376);
	(((v22 as u64)) as *mut u64).write_unaligned(a0);
	v24 = (cx.fp as u64 + 5384);
	(((v24 as u64)) as *mut u64).write_unaligned(a1);
	v26 = (cx.fp as u64 + 5392);
	(((v26 as u64)) as *mut u64).write_unaligned(a2);
	v28 = (cx.fp as u64 + 5400);
	(((v28 as u64)) as *mut u64).write_unaligned(a3);
	v30 = (cx.fp as u64 + 5408);
	(((v30 as u64)) as *mut u64).write_unaligned(a4);
	v32 = (cx.fp as u64 + 5416);
	(((v32 as u64)) as *mut u64).write_unaligned(a5);
	v34 = (cx.fp as u64 + 5424);
	(((v34 as u64)) as *mut u64).write_unaligned(a6);
	v36 = (cx.fp as u64 + 5432);
	(((v36 as u64)) as *mut u64).write_unaligned(a7);
	v38 = (cx.fp as u64 + 5440);
	(((v38 as u64)) as *mut u64).write_unaligned(a8);
	v40 = (cx.fp as u64 + 5448);
	(((v40 as u64)) as *mut u64).write_unaligned(a9);
	v42 = (cx.fp as u64 + 5456);
	(((v42 as u64)) as *mut u64).write_unaligned(a10);
	v44 = (cx.fp as u64 + 5464);
	(((v44 as u64)) as *mut u64).write_unaligned(a11);
	v46 = (cx.fp as u64 + 5472);
	(((v46 as u64)) as *mut u64).write_unaligned(a12);
	v48 = (cx.fp as u64 + 5480);
	(((v48 as u64)) as *mut u64).write_unaligned(a13);
	v50 = (cx.fp as u64 + 5488);
	(((v50 as u64)) as *mut u64).write_unaligned(a14);
	v52 = (cx.fp as u64 + 5496);
	(((v52 as u64)) as *mut u64).write_unaligned(a15);
	v54 = (cx.fp as u64 + 5504);
	(((v54 as u64)) as *mut u64).write_unaligned(a16);
	v56 = (cx.fp as u64 + 5512);
	(((v56 as u64)) as *mut u64).write_unaligned(a17);
	v58 = (cx.fp as u64 + 5520);
	(((v58 as u64)) as *mut u64).write_unaligned(a18);
	v60 = (cx.fp as u64 + 5528);
	(((v60 as u64)) as *mut u64).write_unaligned(a19);
	v62 = (cx.fp as u64 + 5536);
	(((v62 as u64)) as *mut u64).write_unaligned(a20);
	v64 = (cx.fp as u64 + 10752);
	{ let f = [(v22 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v64 as u64) as *mut u8, 168); }
	return ;
}

/// `enc_join`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54d9da26764e5450(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v4: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: i64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: R<2>;
	let mut v68: u64;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v87: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v149: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: u64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v195: R<2>;
	let mut v199: u64;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: u64;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v255: R<2>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v216: R<2>;
	let mut v220: u64;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v243: R<1>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v318: R<2>;
	let mut v319: R<1>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v246: R<1>;
	v4 = k;
	v32 = (l64(a0)[first(&v4)] as u64);
	v34 = eq64(a0, splat64(v32 as u64));
	v35 = bic_r(v4, v34);
	v36 = (l64(a1)[first(&v4)] as u64);
	v38 = eq64(a1, splat64(v36 as u64));
	v39 = bic_r(v4, v38);
	v40 = orr_r(v35, v39);
	v41 = any(&v40);
	if v41 {
		v44 = lda_u64(add64(a0, splat64(248u64 as u64)), v4);
		v45 = fla(cx.fp as u64 + 13056, 88);
		{ let i = words1(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v47 = fla(cx.fp as u64 + 13064, 88);
		v48 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words1(iota(0)); stj_u64(v4, splat64(v48 as u64), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v50 = fla(cx.fp as u64 + 13072, 88);
		v51 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
		{ let i = words1(iota(0)); stj_u64(v4, v51, |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v53 = add64(v45, splat64(40u64 as u64));
		v54 = (cx.fp as u64 + 21504);
		(((v54 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v57 = (cx.fp as u64 + 21512);
		(((v57 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v59 = (cx.fp as u64 + 22016);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v59 as u64) as *mut u8, 16); }
		v61 = (cx.fp as u64 + 15872);
		{ let f = [(v59 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v61 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 13056).wrapping_add(40u64), iota(0), 88), [(v61 as u64); 8], &v4, 16);
		v64 = add64(v45, splat64(56u64 as u64));
		(((v54 as u64)) as *mut u64).write_unaligned(0u64);
		(((v57 as u64)) as *mut i64).write_unaligned(v48);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v59 as u64) as *mut u8, 16); }
		v68 = (cx.fp as u64 + 16384);
		{ let f = [(v59 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v68 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 13056).wrapping_add(56u64), iota(0), 88), [(v68 as u64); 8], &v4, 16);
		v71 = fla(cx.fp as u64 + 13128, 88);
		{ let i = words1(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v73 = fla(cx.fp as u64 + 13136, 88);
		{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v75 = fla(cx.fp as u64 + 13140, 88);
		v76 = add64(a1, splat64(20u64 as u64));
		v77 = lda_u32(v76, v4);
		{ let i = words1(iota(0)); stj_u32(v4, v77, |j| (((cx.fp as u64 + 13140)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		(v82, v83, v84) = (v4, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
		'l3: loop {
			'b8: {
				v85 = any(&v82);
				if v85 {
					v95 = mul_r(v83, splat(128u32 as u32));
					v96 = lda_u32(v76, v82);
					v98 = clt_r(v95, v96);
					v99 = and_r(v82, v98);
					v100 = any(&v99);
					if v100 {
						'b13: {
							v104 = lda_u32(add64(a1, splat64(24u64 as u64)), v99);
							v106 = lda_u32(add64(a1, splat64(28u64 as u64)), v99);
							v108 = add_r(v104, mul_r(v83, v106));
							v109 = lda_u32(v76, v99);
							v110 = sub_r(v109, v95);
							v112 = clt_r(splat(128u32 as u32), v110);
							v113 = bic_r(v99, v112);
							v114 = bsl_r(v113, v110, splat(128u32 as u32));
							v117 = lda_u64(add64(v44, cat_w(v108, R([vdupq_n_u32(0); 1]))), v99);
							v121 = lda_u64(add64(v44, cat_w(add_r(v108, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v99);
							v122 = fla(cx.fp as u64 + 18432, 16);
							v126 = lda_u64(add64(v44, cat_w(add_r(v108, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v99);
							{ let i = words1(iota(0)); stj_u64(v99, v126, |j| (((cx.fp as u64 + 18432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v128 = fla(cx.fp as u64 + 18440, 16);
							v132 = lda_u64(add64(v44, cat_w(add_r(v108, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v99);
							{ let i = words1(iota(0)); stj_u64(v99, v132, |j| (((cx.fp as u64 + 18440)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v134 = fla(cx.fp as u64 + 18944, 16);
							v138 = lda_u64(add64(v44, cat_w(add_r(v108, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v99);
							{ let i = words1(iota(0)); stj_u64(v99, v138, |j| (((cx.fp as u64 + 18944)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v140 = fla(cx.fp as u64 + 18952, 16);
							v144 = lda_u64(add64(v44, cat_w(add_r(v108, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v99);
							{ let i = words1(iota(0)); stj_u64(v99, v144, |j| (((cx.fp as u64 + 18952)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v149 = lda_u32(add64(v44, cat_w(add_r(v108, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v99);
							v152 = add64(v44, cat_w(add_r(v108, splat(48u32 as u32)), R([vdupq_n_u32(0); 1])));
							v153 = ld_u64(((cx.fp as u64 + 13128)) as *const u8, iota(0), 88);
							sta_u64(v152, v99, v153);
							v157 = add64(v44, cat_w(add_r(v108, splat(60u32 as u32)), R([vdupq_n_u32(0); 1])));
							v158 = ld_u32(((cx.fp as u64 + 13136)) as *const u8, iota(0), 88);
							sta_u32(v157, v99, v158);
							v160 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 88);
							v162 = lt64s(v117, v160);
							v163 = bic_r(v99, v162);
							v164 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 88);
							{ let i = words1(iota(0)); stj_u64(v99, bsl_w(v163, v164, v117), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
							v167 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
							v169 = lt64s(v167, v121);
							v170 = bic_r(v99, v169);
							v171 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
							{ let i = words1(iota(0)); stj_u64(v99, bsl_w(v170, v171, v121), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
							v174 = ld_u64(((cx.fp as u64 + 13072)) as *const u8, iota(0), 88);
							v176 = lt64s(v174, v117);
							v177 = bic_r(v99, v176);
							v178 = ld_u64(((cx.fp as u64 + 13072)) as *const u8, iota(0), 88);
							{ let i = words1(iota(0)); stj_u64(v99, bsl_w(v177, v178, v117), |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
							v181 = fla(cx.fp as u64 + 19712, 16);
							v182 = (l64(v53)[first(&v99)] as u64);
							v184 = eq64(v53, splat64(v182 as u64));
							v185 = bic_r(v99, v184);
							v186 = (l64(v122)[first(&v99)] as u64);
							v188 = eq64(v122, splat64(v186 as u64));
							v189 = bic_r(v99, v188);
							v190 = orr_r(v185, v189);
							v191 = any(&v190);
							if v191 {
								ibf2c3c1a4b20636b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v99, v53, v122);
								v195 = fla(cx.fp as u64 + 23040, 16);
								cpy(at((cx.fp as u64 + 19712), iota(0), 16), at((cx.fp as u64 + 23040), iota(0), 16), &v99, 16);
								break 'b13;
							} else {
								i5a4d1206dad91b8f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v99, v182, v186);
								v199 = (cx.fp as u64 + 23040);
								cpy(at((cx.fp as u64 + 19712), iota(0), 16), [(v199 as u64); 8], &v99, 16);
								break 'b13;
							}
						}
						'b19: {
							cpy(at((cx.fp as u64 + 13056).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 19712), iota(0), 16), &v99, 16);
							v203 = fla(cx.fp as u64 + 20224, 16);
							v204 = (l64(v64)[first(&v99)] as u64);
							v206 = eq64(v64, splat64(v204 as u64));
							v207 = bic_r(v99, v206);
							v208 = (l64(v134)[first(&v99)] as u64);
							v210 = eq64(v134, splat64(v208 as u64));
							v211 = bic_r(v99, v210);
							v212 = orr_r(v207, v211);
							v213 = any(&v212);
							if v213 {
								i9e73e10269ec79ab(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v99, v64, v134);
								v216 = fla(cx.fp as u64 + 23040, 16);
								cpy(at((cx.fp as u64 + 20224), iota(0), 16), at((cx.fp as u64 + 23040), iota(0), 16), &v99, 16);
								break 'b19;
							} else {
								i9acdb452637fa50b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v99, v204, v208);
								v220 = (cx.fp as u64 + 23040);
								cpy(at((cx.fp as u64 + 20224), iota(0), 16), [(v220 as u64); 8], &v99, 16);
								break 'b19;
							}
						}
						cpy(at((cx.fp as u64 + 13056).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 20224), iota(0), 16), &v99, 16);
						v224 = and_r(v149, splat(65535u32 as u32));
						v225 = ld_u32(((cx.fp as u64 + 13136)) as *const u8, iota(0), 88);
						{ let i = words1(iota(0)); stj_u32(v99, add_r(v225, v224), |j| (((cx.fp as u64 + 13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
						v228 = cat_w(v114, R([vdupq_n_u32(0); 1]));
						v229 = v121;
						v231 = sub64(v229, v117);
						v232 = { let w0 = l64(v231); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
						v236 = mul64(v228, cat_w(sub_r(splat(64u32 as u32), (lo::<1, 2>(v232))), R([vdupq_n_u32(0); 1])));
						v237 = ld_u64(((cx.fp as u64 + 13128)) as *const u8, iota(0), 88);
						{ let i = words1(iota(0)); stj_u64(v99, add64(v237, v236), |j| (((cx.fp as u64 + 13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
						v243 = bsl_r(v99, orr_r(v84, cne_r(R(core::array::from_fn(|r| vshlq_u32(v149.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32))), v84);
						if v100 {
							v246 = bsl_r(v99, add_r(v83, splat(1u32 as u32)), v83);
							(v82, v83, v84) = (v99, v246, v243);
							continue 'l3;
						} else {
							v87 = v243;
							break 'b8;
						}
					} else {
						v87 = v84;
						break 'b8;
					}
				} else {
					v87 = v84;
					break 'b8;
				}
			}
			'b14: {
				v88 = fla(cx.fp as u64 + 13080, 88);
				v89 = lda_u32(v76, v4);
				v91 = ceq_r(v89, splat(0u32 as u32));
				v92 = bic_r(v4, v91);
				v93 = any(&v92);
				if v93 {
					v249 = i32c0f2caf83a0193(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v92, a0, a1, splat(0u32 as u32));
					v250 = bsl_w(v92, v249, splat64((0i64 as i64) as u64));
					v253 = v250;
					break 'b14;
				} else {
					v253 = splat64((0i64 as i64) as u64);
					break 'b14;
				}
			}
			'b20: {
				{ let i = words1(iota(0)); stj_u64(v4, v253, |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
				v255 = fla(cx.fp as u64 + 13088, 88);
				v256 = lda_u32(v76, v4);
				v258 = ceq_r(v256, splat(0u32 as u32));
				v259 = bic_r(v4, v258);
				v260 = any(&v259);
				if v260 {
					v262 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 88);
					v263 = lda_u32(v76, v259);
					v265 = i32c0f2caf83a0193(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v259, a0, a1, sub_r(v263, splat(1u32 as u32)));
					v266 = lda_u32(v76, v259);
					v267 = ic081386701267437(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v259, v262, v265, v266);
					v268 = bsl_w(v259, v267, splat64((0i64 as i64) as u64));
					v271 = v268;
					break 'b20;
				} else {
					v271 = splat64((0i64 as i64) as u64);
					break 'b20;
				}
			}
			{ let i = words1(iota(0)); stj_u64(v4, v271, |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
			v274 = add64(v44, cat_w(a2, R([vdupq_n_u32(0); 1])));
			v275 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 88);
			sta_u64(v274, v4, v275);
			v279 = add64(v44, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
			v280 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 88);
			sta_u64(v279, v4, v280);
			v284 = add64(v44, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
			v285 = fla(cx.fp as u64 + 13096, 88);
			v286 = ld_u64(((cx.fp as u64 + 13096)) as *const u8, iota(0), 88);
			sta_u64(v284, v4, v286);
			v290 = add64(v44, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
			v291 = fla(cx.fp as u64 + 13104, 88);
			v292 = ld_u64(((cx.fp as u64 + 13104)) as *const u8, iota(0), 88);
			sta_u64(v290, v4, v292);
			v296 = add64(v44, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
			v297 = fla(cx.fp as u64 + 13112, 88);
			v298 = ld_u64(((cx.fp as u64 + 13112)) as *const u8, iota(0), 88);
			sta_u64(v296, v4, v298);
			v302 = add64(v44, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
			v303 = fla(cx.fp as u64 + 13120, 88);
			v304 = ld_u64(((cx.fp as u64 + 13120)) as *const u8, iota(0), 88);
			sta_u64(v302, v4, v304);
			v308 = add64(v44, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 1])));
			v309 = ld_u64(((cx.fp as u64 + 13128)) as *const u8, iota(0), 88);
			sta_u64(v308, v4, v309);
			v313 = add64(v44, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
			v314 = ld_u32(((cx.fp as u64 + 13136)) as *const u8, iota(0), 88);
			sta_u32(v313, v4, v314);
			v318 = add64(v44, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 1])));
			v319 = ld_u32(((cx.fp as u64 + 13140)) as *const u8, iota(0), 88);
			sta_u32(v318, v4, v319);
			v323 = add64(v44, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 1])));
			v324 = ld_u64(((cx.fp as u64 + 13072)) as *const u8, iota(0), 88);
			sta_u64(v323, v4, v324);
			v328 = add64(v44, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 1])));
			v329 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 88);
			sta_u64(v328, v4, v329);
			v333 = add64(v44, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 1])));
			v334 = ld_u64(((cx.fp as u64 + 13088)) as *const u8, iota(0), 88);
			sta_u64(v333, v4, v334);
			v338 = add64(v44, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 1])));
			v339 = v87;
			v340 = bic_r(v4, v339);
			sta_u32(v338, v4, bsl_r(v340, splat(0u32 as u32), splat(1u32 as u32)));
			return ;
		}
	} else {
		i3fe23edc0135f65a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v32, v36, a2);
		return ;
	}
}

/// `part_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i552d040a76ca91f6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b5: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = (l64(a1)[first(&v2)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u64(add64(a0, splat64(184u64 as u64)), v2);
			v24 = lda_u32(add64(v22, splat64(4u64 as u64)), v2);
			v26 = ceq_r(v24, splat(4294967295u32 as u32));
			v27 = bic_r(v2, v26);
			v28 = any(&v27);
			if v28 {
				v34 = lda_u64(a1, v27);
				v36 = lda_u32(add64(a1, splat64(36u64 as u64)), v27);
				v41 = lda_u32(add64(v34, cat_w(add_r(v36, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v27);
				v42 = if04a51433163d3e6(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v27, a0, v41, v24);
				v43 = bsl_w(v27, v42, splat64((0i64 as i64) as u64));
				v32 = v43;
				break 'b5;
			} else {
				v32 = splat64((0i64 as i64) as u64);
				break 'b5;
			}
		} else {
			v30 = ie3e943be904fbf9b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, v14, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `sk_register`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5546521e7800ff11(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: u8;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v23: u32;
	let mut v30: u8;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: u8;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v26: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u8;
	(v12, v13, v14, v15) = (v1, 32u32, v10, v5);
	'l1: loop {
		'b4: {
			v16 = a0.wrapping_add(51536u64);
			v23 = (((base_on(&v12, (v16.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v13).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
			if ((v23 > 0u32)) {
				v30 = if any(&v12) { ((v13 as u8)) } else { v14 };
				v31 = orr_r(v15, v12);
				(v34, v35) = (v31, v30);
				break 'b4;
			} else {
				(v34, v35) = (v15, v14);
				break 'b4;
			}
		}
		'b9: {
			v36 = bic_r(v12, v34);
			v37 = any(&v36);
			if v37 {
				v40 = if any(&v36) { v13.wrapping_sub(1u32) } else { v13 };
				if v37 {
					if ((v40 > 0u32)) {
						(v12, v13, v14, v15) = (v36, v40, v35, v34);
						continue 'l1;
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
		v26 = bic_r(v1, v34);
		return (if any(&v26) { 0u8 } else { v35 });
	}
}

/// `enc_for_reads`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5595bb20da853cc5(cx: Cx, k: R<1>, a0: R<2>, a1: u32) {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v7 = fla(cx.fp as u64 + 3072, 248);
		v8 = fla(cx.fp as u64 + 11008, 248);
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			iec286e9547e74b6a(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, 32u32);
			v16 = fla(cx.fp as u64 + 40960, 248);
			cpy(at((cx.fp as u64 + 11008), iota(0), 248), at((cx.fp as u64 + 40960), iota(0), 248), &v1, 248);
			break 'b3;
		} else {
			i28fdf7ada20d956c(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v9, 32u32);
			v20 = fla(cx.fp as u64 + 40960, 248);
			cpy(at((cx.fp as u64 + 11008), iota(0), 248), at((cx.fp as u64 + 40960), iota(0), 248), &v1, 248);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 3072), iota(0), 248), at((cx.fp as u64 + 11008), iota(0), 248), &v1, 248);
		v24 = i23f07c7096f17f66(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7);
		v25 = ge64(v24, splat64(2u64 as u64));
		v29 = and_r(v25, ge64(v24, splat64(((a1 as u64)) as u64)));
		v30 = and_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			'b9: {
				v33 = fla(cx.fp as u64 + 19200, 64);
				v34 = fla(cx.fp as u64 + 21248, 64);
				v35 = (l64(v7)[first(&v30)] as u64);
				v37 = eq64(v7, splat64(v35 as u64));
				v38 = bic_r(v30, v37);
				v39 = any(&v38);
				if v39 {
					iac463c13862bccd8(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v30, v7, a1);
					v47 = fla(cx.fp as u64 + 38912, 64);
					cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 38912), iota(0), 64), &v30, 64);
					break 'b9;
				} else {
					if53db17f588c59ee(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v30, v35, a1);
					v51 = fla(cx.fp as u64 + 38912, 64);
					cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 38912), iota(0), 64), &v30, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v30, 64);
			v55 = ld_u32(((cx.fp as u64 + 19200)) as *const u8, iota(0), 64);
			v57 = ceq_r(v55, splat(5u32 as u32));
			v58 = and_r(v30, v57);
			v59 = fla(cx.fp as u64 + 23552, 64);
			cpy(at((cx.fp as u64 + 23552), iota(0), 64), at((cx.fp as u64 + 19200), iota(0), 64), &v58, 64);
			v42 = v58;
			break 'b8;
		} else {
			v42 = v5;
			break 'b8;
		}
	}
	v43 = bic_r(v1, v42);
	v44 = any(&v43);
	if v44 {
		'b14: {
			v62 = fla(cx.fp as u64 + 19200, 64);
			v63 = (l64(v7)[first(&v43)] as u64);
			v65 = eq64(v7, splat64(v63 as u64));
			v66 = bic_r(v43, v65);
			v67 = any(&v66);
			if v67 {
				ie197fc9673616e67(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v43, v7);
				v71 = fla(cx.fp as u64 + 38400, 64);
				cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 38400), iota(0), 64), &v43, 64);
				break 'b14;
			} else {
				ib98ac33c8c3aa61b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v43, v63);
				v75 = fla(cx.fp as u64 + 38400, 64);
				cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 38400), iota(0), 64), &v43, 64);
				break 'b14;
			}
		}
		v78 = fla(cx.fp as u64 + 23552, 64);
		cpy(at((cx.fp as u64 + 23552), iota(0), 64), at((cx.fp as u64 + 19200), iota(0), 64), &v43, 64);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56065b87d29229d2(cx: Cx) {
	let mut v8: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v42: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v59: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v96: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v100: u32;
	let mut v104: u64;
	let mut v107: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: u64;
	let mut v126: u32;
	let mut v127: bool;
	let mut v141: R<1>;
	let mut v138: u32;
	let mut v139: bool;
	let mut v132: u32;
	let mut v133: bool;
	let mut v142: bool;
	let mut v150: R<1>;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v158: u32;
	let mut v152: i32;
	let mut v154: R<1>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v189: u32;
	let mut v190: u64;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: u32;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v211: u32;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v243: bool;
	let mut v245: R<2>;
	let mut v250: R<1>;
	let mut v251: u32;
	let mut v248: R<2>;
	let mut v288: R<1>;
	let mut v289: u32;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v262: u32;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v300: u32;
	let mut v266: R<1>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v273: u32;
	let mut v275: R<2>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v311: R<2>;
	let mut v312: R<1>;
	let mut v408: R<2>;
	let mut v413: R<1>;
	let mut v414: u32;
	let mut v411: R<2>;
	let mut v445: R<1>;
	let mut v446: u32;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v425: u32;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v457: u32;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v429: R<1>;
	let mut v431: R<2>;
	let mut v434: R<2>;
	let mut v435: R<1>;
	let mut v436: u32;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v345: u32;
	let mut v440: R<2>;
	let mut v443: bool;
	let mut v468: R<2>;
	let mut v469: R<1>;
	let mut v349: R<2>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v357: R<2>;
	let mut v358: R<1>;
	let mut v389: u32;
	let mut v364: R<2>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v373: R<2>;
	let mut v377: u32;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<1>;
	let mut v572: u32;
	let mut v573: R<2>;
	let mut v574: R<1>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v584: R<1>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<1>;
	let mut v598: R<2>;
	let mut v599: R<1>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<1>;
	let mut v609: R<1>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v613: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: bool;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v380: u32;
	let mut v381: u32;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: R<1>;
	let mut v622: R<2>;
	let mut v623: R<1>;
	let mut v624: u32;
	let mut v625: R<1>;
	let mut v626: R<2>;
	let mut v627: R<1>;
	let mut v628: u32;
	let mut v629: R<1>;
	let mut v630: u32;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v490: R<1>;
	let mut v491: u32;
	let mut v384: u64;
	let mut v385: u32;
	let mut v387: u32;
	let mut v643: bool;
	let mut v492: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v501: u32;
	let mut v400: u32;
	let mut v645: R<1>;
	let mut v646: bool;
	let mut v505: R<2>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v513: R<2>;
	let mut v514: R<1>;
	let mut v545: u32;
	let mut v520: R<2>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v529: R<2>;
	let mut v533: u32;
	let mut v649: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v654: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v487: R<2>;
	let mut v536: u32;
	let mut v537: u32;
	let mut v659: bool;
	let mut v540: u64;
	let mut v541: u32;
	let mut v543: u32;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: bool;
	let mut v556: u32;
	let mut v668: u64;
	let mut v669: u32;
	let mut v670: u32;
	let mut v671: R<2>;
	let mut v672: u32;
	let mut v674: R<1>;
	let mut v678: R<1>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v53 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v59 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v63 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v59 >= v63)) {
				return;
			} else {
				v68 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v73 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v68 >= v73)) {
					return;
				} else {
					v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v82 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v77 >= v82)) {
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
	v87 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v88 = iota(cx.lid0);
	v89 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v90 = (cx.fp as u64 + 16896);
	v91 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v93 = (cx.fp as u64 + 65024);
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v91 as u64) as *mut u8, 176); }
	{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v90 as u64) as *mut u8, 176); }
	v96 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v14, v12, v87);
	if ((v96 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v100 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v14, v12, v96);
			v104 = v10.wrapping_add((((v96.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v107 = v11.wrapping_add(((v96.wrapping_mul(v55) as u64)));
			v113 = ((v96.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v114 = v13.wrapping_add(v113);
			v115 = v14.wrapping_add(v113);
			v116 = v87.wrapping_sub(v100);
			v118 = ceq_r(v88, splat(0u32 as u32));
			v119 = any(&v118);
			if v119 {
				'b17: {
					v121 = v42.wrapping_add(0u64);
					v126 = (((v114.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v127 = (v116 >= v126);
					if v127 {
						v141 = splat(if v127 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v138 = (((v115.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v139 = (v138 != 0u32);
							if v139 {
								v150 = splat(if v139 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v146 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v148 = bsl_r(v118, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v139 { u32::MAX } else { 0 }));
								v150 = v148;
								break 'b24;
							}
						}
						v152 = (words1(and_r(v150, splat(1)))[first(&v118)] as i32);
						v154 = bsl_r(v118, splat(if ((v152 != 0)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v141 = v154;
						break 'b17;
					}
				}
				'b27: {
					v142 = (words1(v141)[first(&v118)] != 0);
					if v142 {
						v158 = 1u32;
						break 'b27;
					} else {
						v158 = 0u32;
						break 'b27;
					}
				}
				(((v121 as u64)) as *mut u32).write_unaligned(v158);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v132 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v133 = (v132 != 0u32);
		if v133 {
			return;
		} else {
			'b28: {
				v162 = fla(cx.fp as u64 + 29184, 216);
				v163 = fla(cx.fp as u64 + 36096, 216);
				if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v90, v104, v107, true);
				v165 = fla(cx.fp as u64 + 68096, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 68096), iota(0), 216), &v8, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v8, 216);
				v168 = fla(cx.fp as u64 + 43008, 64);
				v169 = v104.wrapping_add(4u64);
				v170 = (((v169 as u64)) as *const u32).read_unaligned();
				v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v90, v170);
				v172 = fla(cx.fp as u64 + 29396, 216);
				v173 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v174 = fla(cx.fp as u64 + 45056, 64);
				v176 = splat(if ((v171 == v171)) { u32::MAX } else { 0 });
				v177 = bic_r(v8, v176);
				v178 = any(&v177);
				if v178 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, splat64(v171 as u64), v173);
					v181 = fla(cx.fp as u64 + 51200, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 51200), iota(0), 64), &v8, 64);
					break 'b28;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v171, v173);
					v185 = fla(cx.fp as u64 + 51200, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 51200), iota(0), 64), &v8, 64);
					break 'b28;
				}
			}
			cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v8, 64);
			v189 = (((v169 as u64)) as *const u32).read_unaligned();
			v190 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v90, v189);
			v191 = fla(cx.fp as u64 + 48128, 216);
			cpy(at((cx.fp as u64 + 48128), iota(0), 216), at((cx.fp as u64 + 29184), iota(0), 216), &v8, 216);
			v193 = fla(cx.fp as u64 + 55040, 64);
			cpy(at((cx.fp as u64 + 55040), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v8, 64);
			v195 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
			v196 = fla(cx.fp as u64 + 55068, 64);
			v197 = ld_u32(((cx.fp as u64 + 55068)) as *const u8, iota(0), 64);
			v198 = 4u32.wrapping_mul(v116);
			v202 = lda_u32(add64(v195, cat_w(add_r(v197, splat(v198 as u32)), R([vdupq_n_u32(0); 1]))), R([vdupq_n_u32(u32::MAX); 1]));
			v203 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
			v204 = fla(cx.fp as u64 + 55072, 64);
			v205 = ld_u32(((cx.fp as u64 + 55072)) as *const u8, iota(0), 64);
			v209 = lda_u32(add64(v203, cat_w(add_r(v205, splat(v198 as u32)), R([vdupq_n_u32(0); 1]))), R([vdupq_n_u32(u32::MAX); 1]));
			(v211, v212, v213) = (0u32, v202, v209);
			'l29: loop {
				'b38: {
					v216 = add_r(splat(v116.wrapping_mul(64u32).wrapping_add(v211) as u32), v88);
					v218 = clt_r(add_r(splat(v211 as u32), v88), splat(64u32 as u32));
					v219 = v218;
					v220 = fla(cx.fp as u64 + 48340, 216);
					v221 = ld_u32(((cx.fp as u64 + 48340)) as *const u8, iota(0), 216);
					v224 = and_r(v218, clt_r(v216, v221));
					v225 = bic_r(v8, v224);
					v226 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
					v227 = fla(cx.fp as u64 + 55064, 64);
					v228 = ld_u32(((cx.fp as u64 + 55064)) as *const u8, iota(0), 64);
					v229 = mul_r(splat(4u32 as u32), v216);
					v233 = lda_u32(add64(v226, cat_w(add_r(v228, v229), R([vdupq_n_u32(0); 1]))), v224);
					v234 = bsl_r(v225, splat((0i64 as i32) as u32), v233);
					v235 = fla(cx.fp as u64 + 59648, 8);
					v237 = cne_r(v234, splat((0i64 as i32) as u32));
					v238 = bic_r(v8, v237);
					v239 = bsl_r(v238, splat(0u32 as u32), splat(1u32 as u32));
					v240 = and_r(v88, splat(7));
					v241 = R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32(-3))));
					v242 = v89.checked_div(8u32).unwrap_or(0);
					v243 = (v242 <= 1u32);
					if v243 {
						v245 = fla(cx.fp as u64 + 64512, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(8 * r), v.0[r]); } }
						(v250, v251) = (v239, 1u32);
						'l32: loop {
							v252 = { let v = words1(v250); let l = words1(splat(v251 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v253 = iota(cx.lid0 % 32);
							v255 = cge_r(v253, splat(v251 as u32));
							v256 = bic_r(v8, v255);
							v257 = bsl_r(v256, v250, v252);
							v259 = cge_r(v240, splat(v251 as u32));
							v261 = bsl_r(v259, add_r(v250, v257), v250);
							v262 = v251.wrapping_shl(1u32 as u32);
							if ((v262 < 8u32)) {
								(v250, v251) = (v261, v262);
								continue 'l32;
							} else {
								v266 = { let v = words1(v261); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v266; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(8 * r), v.0[r]); } }
								v268 = fla(cx.fp as u64 + 64256, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v261, v239), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v271 = fla(cx.fp as u64 + 64260, 8);
								v272 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(8 * r))));
								v273 = (((cx.fp as u64 + 64512).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v273 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v275 = fla(cx.fp as u64 + 65536, 8);
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								break 'b38;
							}
						}
					} else {
						v248 = fla(cx.fp as u64 + 64512, 4);
						(v288, v289) = (v239, 1u32);
						'l33: loop {
							v290 = { let v = words1(v288); let l = words1(splat(v289 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v291 = iota(cx.lid0 % 32);
							v293 = cge_r(v291, splat(v289 as u32));
							v294 = bic_r(v8, v293);
							v295 = bsl_r(v294, v288, v290);
							v297 = cge_r(v240, splat(v289 as u32));
							v299 = bsl_r(v297, add_r(v288, v295), v288);
							v300 = v289.wrapping_shl(1u32 as u32);
							if ((v300 < 8u32)) {
								(v288, v289) = (v299, v300);
								continue 'l33;
							} else {
								'b43: {
									{ let v: R<1> = v299; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(8 * r), v.0[r]); } }
									v306 = ceq_r(v240, splat(7u32 as u32));
									v307 = any(&v306);
									if v307 {
										v311 = add64(splat64(v42 as u64), mul64(cat_w(v241, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v312 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(8 * r))));
										{ let i = words1(v241); stj_u32(v306, v312, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b43;
									} else {
										break 'b43;
									}
								}
								'b66: {
									if ((v242 <= 8u32)) {
										v320 = clt_r(v240, splat(v242 as u32));
										v321 = bic_r(v8, v320);
										v325 = ld_u32(base_on(&v320, 0u64.wrapping_add((v42 as u64))), ix_on(v320, v240), 4);
										v326 = bsl_r(v321, splat(0u32 as u32), v325);
										(v334, v335) = (v326, 1u32);
										'l52: loop {
											v336 = { let v = words1(v334); let l = words1(splat(v335 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v338 = cge_r(v291, splat(v335 as u32));
											v339 = bic_r(v8, v338);
											v340 = bsl_r(v339, v334, v336);
											v342 = cge_r(v240, splat(v335 as u32));
											v344 = bsl_r(v342, add_r(v334, v340), v334);
											v345 = v335.wrapping_shl(1u32 as u32);
											if ((v345 < 8u32)) {
												(v334, v335) = (v344, v345);
												continue 'l52;
											} else {
												v349 = fla(cx.fp as u64 + 64256, 8);
												v350 = sub_r(v344, v326);
												v352 = { let v = words1(v350); let l = words1(and_r(v241, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v353 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v352, v353), v239), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v357 = fla(cx.fp as u64 + 64260, 8);
												v358 = { let v = words1(v344); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let i = words1(iota(0)); stjf_u32(v358, |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b66;
											}
										}
									} else {
										'b62: {
											if v119 {
												'b69: {
													if v119 {
														if ((0u32 < v242)) {
															(v380, v381) = (0u32, 0u32);
															'l75: loop {
																v384 = v42.wrapping_add((((v380 as u64)).wrapping_mul(4u64)));
																v385 = (((v384 as u64)) as *const u32).read_unaligned();
																(((v384 as u64)) as *mut u32).write_unaligned(v381);
																v387 = v381.wrapping_add(v385);
																if v119 {
																	v400 = v380.wrapping_add(1u32);
																	if v119 {
																		if ((v400 < v242)) {
																			(v380, v381) = (v400, v387);
																			continue 'l75;
																		} else {
																			v389 = v387;
																			break 'b69;
																		}
																	} else {
																		v389 = v387;
																		break 'b69;
																	}
																} else {
																	v389 = v387;
																	break 'b69;
																}
															}
														} else {
															v389 = 0u32;
															break 'b69;
														}
													} else {
														v389 = 0u32;
														break 'b69;
													}
												}
												(((v42.wrapping_add((((v242 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v389);
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v364 = fla(cx.fp as u64 + 64256, 8);
										v368 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v241, 4);
										v369 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(8 * r))));
										{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v368, v369), v239), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v373 = fla(cx.fp as u64 + 64260, 8);
										v377 = (((v42.wrapping_add((((v242 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v377 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										break 'b66;
									}
								}
								v330 = fla(cx.fp as u64 + 64256, 8);
								v331 = fla(cx.fp as u64 + 65536, 8);
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								break 'b38;
							}
						}
					}
				}
				'b55: {
					v278 = fla(cx.fp as u64 + 65536, 8);
					v279 = fla(cx.fp as u64 + 59904, 8);
					cpy(at((cx.fp as u64 + 59904), iota(0), 8), at((cx.fp as u64 + 65536), iota(0), 8), &v8, 8);
					cpy(at((cx.fp as u64 + 59648), iota(0), 8), at((cx.fp as u64 + 59904), iota(0), 8), &v8, 8);
					v282 = fla(cx.fp as u64 + 60160, 8);
					v283 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v234.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v284 = v283;
					v285 = bic_r(v8, v284);
					v286 = bsl_r(v285, splat(0u32 as u32), splat(1u32 as u32));
					if v243 {
						v408 = fla(cx.fp as u64 + 64512, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(8 * r), v.0[r]); } }
						(v413, v414) = (v286, 1u32);
						'l44: loop {
							v415 = { let v = words1(v413); let l = words1(splat(v414 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v416 = iota(cx.lid0 % 32);
							v418 = cge_r(v416, splat(v414 as u32));
							v419 = bic_r(v8, v418);
							v420 = bsl_r(v419, v413, v415);
							v422 = cge_r(v240, splat(v414 as u32));
							v424 = bsl_r(v422, add_r(v413, v420), v413);
							v425 = v414.wrapping_shl(1u32 as u32);
							if ((v425 < 8u32)) {
								(v413, v414) = (v424, v425);
								continue 'l44;
							} else {
								v429 = { let v = words1(v424); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								{ let v: R<1> = v429; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(8 * r), v.0[r]); } }
								v431 = fla(cx.fp as u64 + 64256, 8);
								{ let i = words1(iota(0)); stjf_u32(sub_r(v424, v286), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v434 = fla(cx.fp as u64 + 64260, 8);
								v435 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(8 * r))));
								v436 = (((cx.fp as u64 + 64512).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words1(iota(0)); stjf_u32(splat(v436 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								break 'b55;
							}
						}
					} else {
						v411 = fla(cx.fp as u64 + 64512, 4);
						(v445, v446) = (v286, 1u32);
						'l45: loop {
							v447 = { let v = words1(v445); let l = words1(splat(v446 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v448 = iota(cx.lid0 % 32);
							v450 = cge_r(v448, splat(v446 as u32));
							v451 = bic_r(v8, v450);
							v452 = bsl_r(v451, v445, v447);
							v454 = cge_r(v240, splat(v446 as u32));
							v456 = bsl_r(v454, add_r(v445, v452), v445);
							v457 = v446.wrapping_shl(1u32 as u32);
							if ((v457 < 8u32)) {
								(v445, v446) = (v456, v457);
								continue 'l45;
							} else {
								'b65: {
									{ let v: R<1> = v456; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(8 * r), v.0[r]); } }
									v463 = ceq_r(v240, splat(7u32 as u32));
									v464 = any(&v463);
									if v464 {
										v468 = add64(splat64(v42 as u64), mul64(cat_w(v241, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v469 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(8 * r))));
										{ let i = words1(v241); stj_u32(v463, v469, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								'b95: {
									if ((v242 <= 8u32)) {
										v477 = clt_r(v240, splat(v242 as u32));
										v478 = bic_r(v8, v477);
										v482 = ld_u32(base_on(&v477, 0u64.wrapping_add((v42 as u64))), ix_on(v477, v240), 4);
										v483 = bsl_r(v478, splat(0u32 as u32), v482);
										(v490, v491) = (v483, 1u32);
										'l79: loop {
											v492 = { let v = words1(v490); let l = words1(splat(v491 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v494 = cge_r(v448, splat(v491 as u32));
											v495 = bic_r(v8, v494);
											v496 = bsl_r(v495, v490, v492);
											v498 = cge_r(v240, splat(v491 as u32));
											v500 = bsl_r(v498, add_r(v490, v496), v490);
											v501 = v491.wrapping_shl(1u32 as u32);
											if ((v501 < 8u32)) {
												(v490, v491) = (v500, v501);
												continue 'l79;
											} else {
												v505 = fla(cx.fp as u64 + 64256, 8);
												v506 = sub_r(v500, v483);
												v508 = { let v = words1(v506); let l = words1(and_r(v241, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v509 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v508, v509), v286), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v513 = fla(cx.fp as u64 + 64260, 8);
												v514 = { let v = words1(v500); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let i = words1(iota(0)); stjf_u32(v514, |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b95;
											}
										}
									} else {
										'b90: {
											if v119 {
												'b98: {
													if v119 {
														if ((0u32 < v242)) {
															(v536, v537) = (0u32, 0u32);
															'l102: loop {
																v540 = v42.wrapping_add((((v536 as u64)).wrapping_mul(4u64)));
																v541 = (((v540 as u64)) as *const u32).read_unaligned();
																(((v540 as u64)) as *mut u32).write_unaligned(v537);
																v543 = v537.wrapping_add(v541);
																if v119 {
																	v556 = v536.wrapping_add(1u32);
																	if v119 {
																		if ((v556 < v242)) {
																			(v536, v537) = (v556, v543);
																			continue 'l102;
																		} else {
																			v545 = v543;
																			break 'b98;
																		}
																	} else {
																		v545 = v543;
																		break 'b98;
																	}
																} else {
																	v545 = v543;
																	break 'b98;
																}
															}
														} else {
															v545 = 0u32;
															break 'b98;
														}
													} else {
														v545 = 0u32;
														break 'b98;
													}
												}
												(((v42.wrapping_add((((v242 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v545);
												break 'b90;
											} else {
												break 'b90;
											}
										}
										v520 = fla(cx.fp as u64 + 64256, 8);
										v524 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v241, 4);
										v525 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(8 * r))));
										{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v524, v525), v286), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v529 = fla(cx.fp as u64 + 64260, 8);
										v533 = (((v42.wrapping_add((((v242 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v533 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										break 'b95;
									}
								}
								v487 = fla(cx.fp as u64 + 64256, 8);
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								break 'b55;
							}
						}
					}
				}
				'b72: {
					v440 = fla(cx.fp as u64 + 60416, 8);
					cpy(at((cx.fp as u64 + 60416), iota(0), 8), at((cx.fp as u64 + 65536), iota(0), 8), &v8, 8);
					cpy(at((cx.fp as u64 + 60160), iota(0), 8), at((cx.fp as u64 + 60416), iota(0), 8), &v8, 8);
					v443 = any(&v237);
					if v443 {
						'b76: {
							v564 = ld_u32(((cx.fp as u64 + 59648)) as *const u8, iota(0), 8);
							v565 = add_r(v212, v564);
							v566 = ld_u32(((cx.fp as u64 + 60160)) as *const u8, iota(0), 8);
							v567 = add_r(v213, v566);
							v568 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v569 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v570 = fla(cx.fp as u64 + 55056, 64);
							v571 = ld_u32(((cx.fp as u64 + 55056)) as *const u8, iota(0), 64);
							v572 = (((cx.fp as u64 + 55056).wrapping_add(first(&v237) as u64 * 64)) as *const u32).read_unaligned();
							v573 = fla(cx.fp as u64 + 55060, 64);
							v574 = ld_u32(((cx.fp as u64 + 55060)) as *const u8, iota(0), 64);
							v576 = lda_u32(add64(v569, splat64(16u64 as u64)), v237);
							v578 = cne_r(v576, splat(0u32 as u32));
							v579 = bic_r(v237, v578);
							v584 = lda_u32(add64(v568, cat_w(add_r(bsl_r(v579, splat(v572 as u32), v574), v229), R([vdupq_n_u32(0); 1]))), v237);
							v585 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v586 = fla(cx.fp as u64 + 55076, 64);
							v587 = ld_u32(((cx.fp as u64 + 55076)) as *const u8, iota(0), 64);
							v588 = mul_r(splat(4u32 as u32), v565);
							sta_u32(add64(v585, cat_w(add_r(v587, v588), R([vdupq_n_u32(0); 1]))), v237, v584);
							v593 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v594 = fla(cx.fp as u64 + 55080, 64);
							v595 = ld_u32(((cx.fp as u64 + 55080)) as *const u8, iota(0), 64);
							v598 = add64(v593, cat_w(add_r(v595, v588), R([vdupq_n_u32(0); 1])));
							v599 = bic_r(v237, v284);
							sta_u32(v598, v237, bsl_r(v599, splat(4294967295u32 as u32), splat(1u32 as u32)));
							v602 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v603 = fla(cx.fp as u64 + 55088, 64);
							v604 = ld_u32(((cx.fp as u64 + 55088)) as *const u8, iota(0), 64);
							sta_u32(add64(v602, cat_w(add_r(v604, v588), R([vdupq_n_u32(0); 1]))), v237, v567);
							v609 = and_r(v237, v284);
							v610 = fla(cx.fp as u64 + 48312, 216);
							v611 = ld_u64(((cx.fp as u64 + 48312)) as *const u8, iota(0), 216);
							v613 = lda_u32(add64(v611, splat64(12u64 as u64)), v609);
							v616 = and_r(v283, cne_r(v613, splat(0u32 as u32)));
							v617 = and_r(v237, v616);
							v618 = bic_r(v237, v616);
							v619 = any(&v617);
							if v619 {
								v633 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
								v634 = fla(cx.fp as u64 + 55100, 64);
								v635 = ld_u32(((cx.fp as u64 + 55100)) as *const u8, iota(0), 64);
								sta_u32(add64(v633, cat_w(add_r(v635, mul_r(splat(4u32 as u32), v567)), R([vdupq_n_u32(0); 1]))), v617, v584);
								break 'b76;
							} else {
								break 'b76;
							}
						}
						v643 = any(&v618);
						if v643 {
							v645 = and_r(v618, v284);
							v646 = any(&v645);
							if v646 {
								v649 = fla(cx.fp as u64 + 62464, 216);
								cpy(at((cx.fp as u64 + 62464), iota(0), 216), at((cx.fp as u64 + 48128), iota(0), 216), &v645, 216);
								v651 = fla(cx.fp as u64 + 62648, 216);
								v652 = ld_u64(((cx.fp as u64 + 62648)) as *const u8, iota(0), 216);
								v654 = lda_u32(add64(v652, splat64(0u64 as u64)), v645);
								(v657, v658) = (v645, splat(0u32 as u32));
								'l101: loop {
									v659 = any(&v657);
									if v659 {
										v662 = clt_r(v658, v654);
										v663 = and_r(v657, v662);
										v664 = any(&v663);
										if v664 {
											v668 = (((v190.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
											v669 = (v668 as u32);
											v670 = (words1(v658)[first(&v663)] as u32);
											v671 = if04a51433163d3e6(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v663, v191, v584, splat(v670 as u32));
											v672 = v669.wrapping_add(40u32);
											v674 = i0d8180343098f7c9(Cx { fp: cx.fp.wrapping_add(64512), ..cx }, v663, splat64(v190 as u64), splat(v672 as u32), v567, v670, v671);
											if v664 {
												v678 = bsl_r(v663, add_r(v658, splat(1u32 as u32)), v658);
												(v657, v658) = (v663, v678);
												continue 'l101;
											} else {
												break 'b72;
											}
										} else {
											break 'b72;
										}
									} else {
										break 'b72;
									}
								}
							} else {
								break 'b72;
							}
						} else {
							break 'b72;
						}
					} else {
						break 'b72;
					}
				}
				v622 = fla(cx.fp as u64 + 59652, 8);
				v623 = ld_u32(((cx.fp as u64 + 59652)) as *const u8, iota(0), 8);
				v624 = (((cx.fp as u64 + 59652).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
				v625 = add_r(v212, splat(v624 as u32));
				v626 = fla(cx.fp as u64 + 60164, 8);
				v627 = ld_u32(((cx.fp as u64 + 60164)) as *const u8, iota(0), 8);
				v628 = (((cx.fp as u64 + 60164).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
				v629 = add_r(v213, splat(v628 as u32));
				v630 = v211.wrapping_add(v89);
				if ((v630 < 64u32)) {
					(v211, v212, v213) = (v630, v625, v629);
					continue 'l29;
				} else {
					return;
				}
			}
		}
	}
}

/// `own_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i563abf29f006d5a2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v15: R<1>;
	let mut v18: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: u64;
	let mut v34: R<1>;
	let mut v31: u32;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v39: i64;
	let mut v41: i32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v51: u32;
	let mut v58: bool;
	let mut v85: u16;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v94: bool;
	let mut v154: R<2>;
	let mut v155: u32;
	let mut v167: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v156: u64;
	let mut v160: u16;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v81: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v118: bool;
	let mut v173: u32;
	let mut v185: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v192: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v214: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	'b3: {
		v8 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v18 = 0u32;
		v23 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a1 as u64)) as *const u64).read_unaligned();
		if ((v23 == v25)) {
			v34 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v31 = (((v26.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			if ((v31 == 0u32)) {
				(v54, v55, v56, v57) = (v8, splat(v25 as u32), splat(v18 as u32), v15);
				'l6: loop {
					'b16: {
						v58 = any(&v54);
						if v58 {
							v66 = clt_r(v55, splat(v23 as u32));
							v67 = and_r(v54, v66);
							v68 = any(&v67);
							if v68 {
								v71 = i82d210aef3800bf9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v67, a0, a1, v55, a2);
								v72 = v71;
								v73 = and_r(v67, v72);
								v74 = bsl_r(v73, v55, v56);
								v75 = orr_r(v57, v73);
								v76 = bic_r(v67, v75);
								v77 = any(&v76);
								if v77 {
									v81 = bsl_r(v76, add_r(v55, splat(1u32 as u32)), v55);
									(v54, v55, v56, v57) = (v76, v81, v74, v75);
									continue 'l6;
								} else {
									(v60, v61) = (v75, v74);
									break 'b16;
								}
							} else {
								(v60, v61) = (v57, v56);
								break 'b16;
							}
						} else {
							(v60, v61) = (v57, v56);
							break 'b16;
						}
					}
					v62 = bic_r(v8, v60);
					v63 = bsl_r(v62, splat(4294967295u32 as u32), v61);
					v34 = v63;
					break 'b3;
				}
			} else {
				v39 = (((112u32 & ((!7u32)))) as i64);
				v41 = (((v26.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
				v47 = v26.wrapping_add(((((v39.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
				v49 = (((v47.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v51 = (((v47.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				if ((v51 != 0u32)) {
					v85 = (((v47.wrapping_add(8u64) as u64)) as *const u16).read_unaligned();
					v86 = (v85 as u32);
					v87 = ie6a2d6f3d54d4404(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v8, a0, a2, v86);
					(v91, v92, v93) = (v8, splat(v25 as u32), splat(v23 as u32));
					'l11: loop {
						'b25: {
							v94 = any(&v91);
							if v94 {
								v97 = clt_r(v92, v93);
								v98 = and_r(v91, v97);
								v99 = any(&v98);
								if v99 {
									v103 = R(core::array::from_fn(|r| vshlq_u32(add_r(v92, v93).0[r], vdupq_n_s32(-1))));
									v104 = i52fde9814d58a8cf(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v98, a1, v103, v86);
									v106 = lt64s(v104, v87);
									v107 = and_r(v98, v106);
									v108 = bic_r(v98, v106);
									v110 = bsl_r(v107, add_r(v103, splat(1u32 as u32)), v92);
									v111 = bsl_r(v108, v103, v93);
									(v91, v92, v93) = (v98, v110, v111);
									continue 'l11;
								} else {
									(v114, v115, v116, v117) = (v8, v92, splat(v18 as u32), v15);
									break 'b25;
								}
							} else {
								(v114, v115, v116, v117) = (v8, v92, splat(v18 as u32), v15);
								break 'b25;
							}
						}
						'l25: loop {
							'b37: {
								v118 = any(&v114);
								if v118 {
									'b43: {
										v125 = clt_r(v115, splat(v23 as u32));
										v126 = v125;
										v127 = and_r(v114, v126);
										v128 = any(&v127);
										if v128 {
											v131 = i52fde9814d58a8cf(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v127, a1, v115, v86);
											v133 = bsl_r(v127, eq64(v131, v87), v125);
											v136 = v133;
											break 'b43;
										} else {
											v136 = v125;
											break 'b43;
										}
									}
									v137 = v136;
									v138 = and_r(v114, v137);
									v139 = any(&v138);
									if v139 {
										v141 = i82d210aef3800bf9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v138, a0, a1, v115, a2);
										v142 = v141;
										v143 = and_r(v138, v142);
										v144 = bsl_r(v143, v115, v116);
										v145 = orr_r(v117, v143);
										v146 = bic_r(v138, v145);
										v147 = any(&v146);
										if v147 {
											v151 = bsl_r(v146, add_r(v115, splat(1u32 as u32)), v115);
											(v114, v115, v116, v117) = (v146, v151, v144, v145);
											continue 'l25;
										} else {
											(v120, v121) = (v145, v144);
											break 'b37;
										}
									} else {
										(v120, v121) = (v117, v116);
										break 'b37;
									}
								} else {
									(v120, v121) = (v117, v116);
									break 'b37;
								}
							}
							v122 = bic_r(v8, v120);
							v123 = bsl_r(v122, splat(4294967295u32 as u32), v121);
							v34 = v123;
							break 'b3;
						}
					}
				} else {
					'b20: {
						if ((0u32 < v49)) {
							(v154, v155) = (splat64(2611923443488327891u64 as u64), 0u32);
							'l19: loop {
								v156 = v47.wrapping_add(8u64);
								v160 = (((v156.wrapping_add(((2u32.wrapping_mul(v155) as u64))) as u64)) as *const u16).read_unaligned();
								v162 = ie6a2d6f3d54d4404(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v8, a0, a2, ((v160 as u32)));
								v164 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v8, v26, 0u32, v154, v162);
								v165 = any(&v8);
								if v165 {
									v173 = v155.wrapping_add(1u32);
									if v165 {
										if ((v173 < v49)) {
											(v154, v155) = (v164, v173);
											continue 'l19;
										} else {
											v167 = v164;
											break 'b20;
										}
									} else {
										v167 = v164;
										break 'b20;
									}
								} else {
									v167 = v164;
									break 'b20;
								}
							}
						} else {
							v167 = splat64(2611923443488327891u64 as u64);
							break 'b20;
						}
					}
					v168 = i2c82f6b30e64313d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v8, v26, 0u32, 0u32, v167);
					v169 = v168;
					(v181, v182, v183, v184) = (v8, splat(0u32 as u32), splat(v18 as u32), v15);
					'l28: loop {
						'b42: {
							v185 = any(&v181);
							if v185 {
								v192 = v169;
								v195 = clt_r(v182, (lo::<1, 2>(v192)));
								v196 = and_r(v181, v195);
								v197 = any(&v196);
								if v197 {
									v203 = i010226af67a2b257(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v196, v26, 0u32, 0u32, add_r((lo::<1, 2>(shr64(v192, (32u64 as u32) % 64))), v182));
									v204 = i82d210aef3800bf9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v196, a0, a1, v203, a2);
									v205 = v204;
									v206 = and_r(v196, v205);
									v207 = bsl_r(v206, v203, v183);
									v208 = orr_r(v184, v206);
									v209 = bic_r(v196, v208);
									v210 = any(&v209);
									if v210 {
										v214 = bsl_r(v209, add_r(v182, splat(1u32 as u32)), v182);
										(v181, v182, v183, v184) = (v209, v214, v207, v208);
										continue 'l28;
									} else {
										(v187, v188) = (v208, v207);
										break 'b42;
									}
								} else {
									(v187, v188) = (v184, v183);
									break 'b42;
								}
							} else {
								(v187, v188) = (v184, v183);
								break 'b42;
							}
						}
						v189 = bic_r(v8, v187);
						v190 = bsl_r(v189, splat(4294967295u32 as u32), v188);
						v34 = v190;
						break 'b3;
					}
				}
			}
		}
	}
	return v34;
}

/// `po_key_order`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i563c9b82344092db(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v30: bool;
	let mut v32: u32;
	v1 = k;
	v12 = 0u32;
	'l1: loop {
		v14 = add_r(add_r(a1, splat(24u32 as u32)), splat(v12 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v14, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v14); stj_u8(v1, splat(((v12 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v20 = add_r(add_r(a1, splat(88u32 as u32)), splat(v12 as u32));
		{ let i = words1(v20); stj_u8(v1, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v24 = add_r(a1, splat(152u32 as u32));
		v25 = 4u32.wrapping_mul(v12);
		v26 = add_r(v24, splat(v25 as u32));
		{ let i = words1(v26); stj_u32(v1, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v30 = any(&v1);
		if v30 {
			v32 = v12.wrapping_add(1u32);
			if v30 {
				if ((v32 < 64u32)) {
					v12 = v32;
					continue 'l1;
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

/// `wv_end_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i564a118471375f25(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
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
	let mut v28: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v1)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v28 = lda_u32(add64(a2, splat64(324u64 as u64)), v1);
			v35 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v28, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
			v36 = i5d834b8bb1a14319(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v35);
			v38 = ceq_r(v36, splat(0u32 as u32));
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				v46 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v39, a0, v35, splat(a4 as u32));
				v50 = lda_u32(add64(a0, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v39);
				v51 = i6b8ec8c2ae574416(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v39, a1, v50);
				v52 = bsl_r(v39, v51, splat(4294967295u32 as u32));
				v44 = v52;
				break 'b5;
			} else {
				v44 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v42 = ie244d9f63a8f3cc2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, v20, a3, a4);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `wv_run_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i565054571764f59c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v32: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(a1, v0);
			v22 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
			v27 = lda_u32(add64(v20, mul64(cat_w(add_r(v22, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v0);
			v28 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v27);
			v30 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v28, and_r(a3, splat(268435455u32 as u32)), a4);
			v34 = v30;
			break 'b3;
		} else {
			v32 = ia8ec64c0e5ff0367(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, a2, a3, a4);
			v34 = v32;
			break 'b3;
		}
	}
	return v34;
}

/// `po_holds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5658a34d8f64cc22(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v11: bool;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v31: R<2>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v22: R<1>;
	let mut v50: R<1>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v11 = false;
	v12 = i0fd0a56d2a2a81dd(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, a0, a1, a2);
	(v14, v15, v16, v17) = (v3, splat(0u32 as u32), splat(if v11 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(v15, v12);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = fla(cx.fp as u64 + 9984, 8);
					{ let i = words1(iota(0)); stj_u64(v27, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 9984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v33 = (words1(v15)[first(&v27)] as u32);
					v34 = i1d78fc713efa0a57(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v27, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v33, v31);
					v35 = ceq_r(v34, splat(1u32 as u32));
					v36 = v35;
					v37 = and_r(v27, v36);
					v38 = ld64n((cx.fp as u64 + 9984) as u64);
					v41 = and_r(v35, eq64(v38, a3));
					v42 = and_r(v27, v41);
					v43 = bsl_r(v42, splat(if true { u32::MAX } else { 0 }), v16);
					v44 = orr_r(v17, v42);
					v45 = bic_r(v27, v44);
					v46 = any(&v45);
					if v46 {
						v50 = bsl_r(v45, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16, v17) = (v45, v50, v43, v44);
						continue 'l1;
					} else {
						(v20, v21) = (v44, v43);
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

