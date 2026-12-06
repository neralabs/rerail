//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `semi_change_semi_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i989e107db44fda19(cx: Cx) {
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
	ic0acdef4af57a123(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `src_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i992bb707b3c7e12d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: R<2>;
	let mut v30: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v49: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = ie250cbed1a946b99(cx, fp.wrapping_add(13824), v1, v9, a1, a2);
			v30 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = fla((fp as u64).wrapping_add(7936), 80);
				v17 = fla((fp as u64).wrapping_add(7424), 4);
				v49 = (fp as u64).wrapping_add(7424);
				v18 = fla((fp as u64).wrapping_add(7680), 1);
				v19 = fla((fp as u64).wrapping_add(10496), 80);
				i1c9fbb7d72c8c976(cx, fp.wrapping_add(13824), v1, splat64(a0 as u64), a1, v49, v18);
				v21 = fla((fp as u64).wrapping_add(30208), 80);
				cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(30208), &v1, 80);
				cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(10496), &v1, 80);
				v24 = cne_r(ld_u8(((fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
				v25 = v24;
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v32 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v33 = i77115a5978a56782(cx, fp.wrapping_add(23552), v26, a0, v11, v32);
					v34 = fla((fp as u64).wrapping_add(20224), 80);
					i9cb7ffde911b880e(cx, fp.wrapping_add(23552), v26, a0, v33);
					v36 = fla((fp as u64).wrapping_add(32256), 80);
					cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(32256), &v26, 80);
					v38 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(23552), v26, v34, v32, splat(a2 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v42 = any(&v27);
			if v42 {
				v44 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v45 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(13824), v27, v16, v44, splat(a2 as u32));
				v46 = bsl_w(v27, v45, v41);
				v30 = v46;
				break 'b3;
			} else {
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9956ea2efa0fd20d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v42: R<1>;
	v1 = k;
	v9 = 0u64;
	v10 = add_r(a1, splat(8u32 as u32));
	v13 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v10), 1);
	v14 = add_r(a1, splat(24u32 as u32));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v14), 1);
	v19 = v17;
	v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
	v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
	v25 = add_r(v23, mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(v25)[first(&v36) & 7] as u32);
			v38 = (words1(v13)[first(&v36) & 7] as u32);
			v39 = (words1(a2)[first(&v36) & 7] as u32);
			v40 = i30d46f862dc6f224(cx, fp.wrapping_add(3072), v36, a0, v37, v38, v39);
			v41 = bsl_w(v36, splat64(v40 as u64), v29);
			v42 = bic_r(v27, v36);
			(v27, v28, v29) = (v42, v36, v41);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `semi_change_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i995c1a924bcf9398(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = id8df326d953993b2(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `rr_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i998e6ff0ff3598fc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(24u64 as u64)), v0);
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v0);
			v18 = add64(a0, splat64(40u64 as u64));
			v19 = lda_u64(v16, v0);
			v20 = i5440c980e722c5d5(cx, fp.wrapping_add(1024), v0, v17, v18, v19, a1);
			v25 = lda_u32_o(add64(v15, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v20)), R([vdupq_n_u32(0); 1]))), v0);
			v29 = v25;
			break 'b3;
		} else {
			v27 = ifd89d7f4b90916b7(cx, fp.wrapping_add(0), v0, v8, a1);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `consolidate_sort_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99d691f44acab706(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
				v68 = id8df326d953993b2(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i231d25ae21316905(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `order_seal_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99d6935b0f86992e(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v41: bool;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v68: u64;
	let mut v70: u64;
	let mut v83: u32;
	let mut v84: R<1>;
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
	let mut v144: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v152: bool;
	let mut v153: R<1>;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: bool;
	let mut v160: u32;
	let mut v161: R<1>;
	let mut v163: u32;
	let mut v168: u32;
	v6 = k;
	v41 = false;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v6, v60);
	v62 = bic_r(v6, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
				v70 = id8df326d953993b2(cx, fp.wrapping_add(27136), v62, v68);
				if ((v70 != 0u64)) {
					(((v70.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v83, v84) = (0u32, splat(if v41 { u32::MAX } else { 0 }));
					'l13: loop {
						'b18: {
							v90 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v121 = bsl_r(v62, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v62, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v62, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v136 = bic_r(v62, v113);
							if v115 {
								v141 = a1.wrapping_add((((v83.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v144 = a2.wrapping_add(((v83.wrapping_mul(v52) as u64)));
								v145 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v145 as u64) as *mut u8, 176);
								v147 = (fp as u64).wrapping_add(32512);
								ia76d93580c7018cb(cx, fp.wrapping_add(37888), v114, v145, v141, v144);
								v149 = (fp as u64).wrapping_add(52224);
								core::ptr::copy((v149 as u64) as *const u8, (v147 as u64) as *mut u8, 144);
								v152 = ((((v147.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
								v153 = bsl_r(v114, splat(if v152 { u32::MAX } else { 0 }), v84);
								v155 = (((v141.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v156 = i66e97e4abdc83e73(cx, fp.wrapping_add(37888), v114, v145, v155);
								v157 = v152;
								if v157 {
									(v160, v161) = (0u32, v153);
									break 'b27;
								} else {
									(v160, v161) = (1u32, v153);
									break 'b27;
								}
							} else {
								(v160, v161) = (v45, v84);
								break 'b27;
							}
						}
						v163 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v160 as u32)))[first(&v62) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v62, v91, v163);
						if v63 {
							v168 = v83.wrapping_add(1u32);
							if v63 {
								if ((v168 < v48)) {
									(v83, v84) = (v168, v161);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v62);
		return ;
	} else {
		return ;
	}
}

/// `po_free`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a12562e94aa155b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v15: R<1>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: u32;
	v1 = k;
	v8 = i0a407e0c91a7c286(cx, fp.wrapping_add(10752), v1, a0, a1, a2);
	(v10, v11, v12) = (v1, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(splat(v11 as u32), v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((fp as u64).wrapping_add(9984), 8);
					{ let o = ld64n((fp as u64).wrapping_add(9984) as u64); st64n((fp as u64).wrapping_add(9984) as u64, bsl_w(v20, splat64((0i64 as i64) as u64), o)); }
					v26 = ic392363b1fd74049(cx, fp.wrapping_add(10752), v20, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v11, v24);
					v28 = ceq_r(v26, splat(6u32 as u32));
					v29 = and_r(v20, v28);
					v30 = bsl_r(v29, splat(1u32 as u32), v12);
					if v21 {
						v33 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v20, v33, v30);
						continue 'l1;
					} else {
						v15 = v30;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a3e481a69398d33(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	'b4: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i4c6a4ddfdf41267b(cx, fp.wrapping_add(5120), v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v19)).wrapping_add(a4), 1u32);
		v24 = lo::<1, 2>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v14 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words1(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words1(a7)[first(&v43) & 7] as u32);
					v45 = i75292d8800a24250(cx, fp.wrapping_add(3072), v43, a0, a1, a2, a6, v44);
					v46 = bsl_r(v43, splat(v45 as u32), v36);
					v47 = bic_r(v34, v43);
					(v34, v35, v36) = (v47, v43, v46);
					continue 'l3;
				} else {
					v49 = bsl_r(v27, v36, v24);
					v32 = v49;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `names_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a4956ef191234ef(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v47: R<1>;
	'b5: {
		v0 = k;
		v8 = ifd89d7f4b90916b7(cx, fp.wrapping_add(6656), v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla((fp as u64).wrapping_add(768), 56);
		v11 = fla((fp as u64).wrapping_add(2560), 24);
		i344c5cfff8f84cba(cx, fp.wrapping_add(5632), v0, a0, a1);
		v13 = fla((fp as u64).wrapping_add(7168), 24);
		cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(7168), &v0, 24);
		cpy(at((fp as u64).wrapping_add(768), iota(0), 56), at((fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v16 = fla((fp as u64).wrapping_add(817), 56);
		v17 = ceq_r(v9, splat(41u32 as u32));
		stj_u8(v0, and_r(orr_r(v17, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(816), 56);
		v22 = cne_r(ld_u8(((fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v23 = v22;
		v24 = bic_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = cge_r(v9, splat(51u32 as u32));
				v28 = v27;
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					v42 = ie3a57973a4fb894a(cx, fp.wrapping_add(5632), v29, a0, a1);
					v43 = bsl_r(v29, v42, v27);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v27;
					break 'b6;
				}
			}
			v47 = bsl_r(v24, v46, v22);
			v33 = v47;
			break 'b5;
		} else {
			v33 = v22;
			break 'b5;
		}
	}
	stj_u8(v0, and_r(v33, splat(1)), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v35 = fla((fp as u64).wrapping_add(818), 56);
	v37 = ib7a6a050937f0adc(cx, fp.wrapping_add(5632), v0, splat64(a0 as u64), a1, add64(v10, splat64(24u64 as u64)));
	stj_u8(v0, and_r(v37, splat(1)), |j| (((fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v39 = fla((fp as u64).wrapping_add(3584), 56);
	cpyb((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a4f1d9cdef57dc8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v12: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v16 = (l64(a0)[first(&v0) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(184u64 as u64));
				v23 = lda_u64(v22, v0);
				v24 = mul_r(splat(8u32 as u32), a1);
				v30 = lda_u32_o(add64(v23, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v32 = cne_r(v30, splat(4294967295u32 as u32));
				v33 = and_r(v0, v32);
				v34 = any(&v33);
				if v34 {
					v40 = lda_u64(v22, v33);
					v46 = lda_u32_o(add64(v40, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v33);
					(v49, v50) = (v33, v46);
					break 'b6;
				} else {
					(v49, v50) = (v5, splat(v12 as u32));
					break 'b6;
				}
			}
			v51 = bic_r(v0, v49);
			v52 = any(&v51);
			if v52 {
				'b11: {
					v54 = add64(a0, splat64(208u64 as u64));
					v55 = fla((fp as u64).wrapping_add(10752), 56);
					cpy(at((fp as u64).wrapping_add(10752), iota(0), 56), l64(v54), &v51, 56);
					v57 = fla((fp as u64).wrapping_add(10792), 56);
					v58 = ld_u32(((fp as u64).wrapping_add(10792)) as *const u8, iota(0), 56);
					v59 = cle_r(v58, splat(1u32 as u32));
					v60 = v59;
					v61 = bic_r(v51, v60);
					v62 = fla((fp as u64).wrapping_add(10796), 56);
					v63 = ld_u32(((fp as u64).wrapping_add(10796)) as *const u8, iota(0), 56);
					v67 = ceq_r(orr_r(v59, ceq_r(v63, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v68 = and_r(v51, v67);
					v69 = any(&v68);
					if v69 {
						v72 = lda_u64(v22, v68);
						v78 = lda_u32_o(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v68);
						v79 = bsl_r(v68, v78, v50);
						v80 = orr_r(v49, v68);
						(v83, v84) = (v80, v79);
						break 'b11;
					} else {
						(v83, v84) = (v49, v50);
						break 'b11;
					}
				}
				v85 = bic_r(v51, v83);
				v86 = any(&v85);
				if v86 {
					v88 = lda_u64(v22, v85);
					v89 = i55624f5f73792db5(cx, fp.wrapping_add(10752), v85, v88, a1, a2, a3);
					v90 = bsl_r(v85, v89, v84);
					v38 = v90;
					break 'b5;
				} else {
					v38 = v84;
					break 'b5;
				}
			} else {
				v38 = v50;
				break 'b5;
			}
		} else {
			v36 = i8fe0e50bcf31f49f(cx, fp.wrapping_add(0), v0, v16, a1, a2, a3);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `intern_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a874fc8d6fa5078(cx: Cx) {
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
	i8c3c1a8d8e893f61(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `work_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ac0c9ef3dcc80fd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v23: u32;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	v1 = k;
	v23 = (!63u32);
	v26 = add64(a0, splat64(((((623u32 & v23)) as u64)) as u64));
	v29 = R([{ let r = 0usize; vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)) }]);
	v30 = mul_r(splat(4u32 as u32), a1);
	v33 = and_r(add_r(add_r(splat(64u32 as u32), v30), splat(63u32 as u32)), splat(v23 as u32));
	v36 = and_r(add_r(add_r(v33, v30), splat(63u32 as u32)), splat(v23 as u32));
	v39 = and_r(add_r(add_r(v36, v30), splat(63u32 as u32)), splat(v23 as u32));
	v41 = mul_r(splat(4u32 as u32), add_r(v29, splat(1u32 as u32)));
	v44 = and_r(add_r(add_r(v39, v41), splat(63u32 as u32)), splat(v23 as u32));
	v47 = and_r(add_r(add_r(v44, v41), splat(63u32 as u32)), splat(v23 as u32));
	v50 = and_r(add_r(add_r(v47, v30), splat(63u32 as u32)), splat(v23 as u32));
	v53 = and_r(add_r(add_r(v50, v30), splat(63u32 as u32)), splat(v23 as u32));
	v56 = and_r(add_r(add_r(v53, v30), splat(63u32 as u32)), splat(v23 as u32));
	v58 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v61 = and_r(add_r(add_r(v56, v58), splat(63u32 as u32)), splat(v23 as u32));
	v64 = and_r(add_r(add_r(v61, v30), splat(63u32 as u32)), splat(v23 as u32));
	v67 = and_r(add_r(add_r(v64, v58), splat(63u32 as u32)), splat(v23 as u32));
	v68 = fla((fp as u64).wrapping_add(3072), 64);
	stj_u64(v1, v26, |j| (((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, a1, |j| (((fp as u64).wrapping_add(3072).wrapping_add(8u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v29, |j| (((fp as u64).wrapping_add(3072).wrapping_add(12u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add(16u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v33, |j| (((fp as u64).wrapping_add(3072).wrapping_add(20u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v36, |j| (((fp as u64).wrapping_add(3072).wrapping_add(24u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v39, |j| (((fp as u64).wrapping_add(3072).wrapping_add(28u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v44, |j| (((fp as u64).wrapping_add(3072).wrapping_add(32u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v47, |j| (((fp as u64).wrapping_add(3072).wrapping_add(36u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v50, |j| (((fp as u64).wrapping_add(3072).wrapping_add(40u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v53, |j| (((fp as u64).wrapping_add(3072).wrapping_add(44u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v56, |j| (((fp as u64).wrapping_add(3072).wrapping_add(48u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v61, |j| (((fp as u64).wrapping_add(3072).wrapping_add(52u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v64, |j| (((fp as u64).wrapping_add(3072).wrapping_add(56u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v67, |j| (((fp as u64).wrapping_add(3072).wrapping_add(60u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	return ;
}

/// `wave_gate_gate_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b363478d81c1b38(cx: Cx) {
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
	i413f51573924ada4(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `atoms_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b920510d7364bb0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v17 = 0u32;
	v18 = lda_u64(a0, v3);
	v19 = add64(a0, splat64(8u64 as u64));
	v20 = lda_u32(v19, v3);
	v24 = lda_u32_o(add64(v18, cat_w(add_r(v20, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v25 = lda_u64(a0, v3);
	v26 = lda_u32(v19, v3);
	v30 = lda_u32_o(add64(v25, cat_w(add_r(v26, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v31 = add_r(v24, v30);
	v32 = lda_u64(a0, v3);
	v33 = lda_u32(v19, v3);
	v37 = lda_u32_o(add64(v32, cat_w(add_r(v33, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v38 = lda_u32(v19, v3);
	v39 = add_r(v38, splat(80u32 as u32));
	v42 = and_r(v39, splat(((!7u32)) as u32));
	v43 = lda_u64(a0, v3);
	v46 = lda_u32_o(add64(v43, cat_w(v39, R([vdupq_n_u32(0); 1]))), v3);
	v49 = add_r(v42, mul_r(v46, splat((8i64 as i32) as u32)));
	v51 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v53 = and_r((lo::<1, 2>(a2)), v37);
	(v55, v56, v57, v58) = (v3, v53, splat(v17 as u32), v8);
	'l1: loop {
		'b6: {
			v59 = lda_u64(a0, v55);
			v61 = add_r(v49, mul_r(splat(8u32 as u32), v56));
			v64 = lda_u32(add64(v59, cat_w(v61, R([vdupq_n_u32(0); 1]))), v55);
			v66 = ceq_r(v64, splat(0u32 as u32));
			v67 = and_r(v55, v66);
			v68 = bsl_r(v67, splat(4294967295u32 as u32), v57);
			v69 = orr_r(v58, v67);
			v70 = bic_r(v55, v69);
			v71 = any(&v70);
			if v71 {
				'b7: {
					v73 = sub_r(v64, splat(1u32 as u32));
					v74 = lda_u64(a0, v70);
					v78 = lda_u32(add64(v74, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
					v79 = ceq_r(v78, v51);
					v81 = and_r(v79, cge_r(v73, v24));
					v83 = and_r(v81, clt_r(v73, v31));
					v84 = v83;
					v85 = and_r(v70, v84);
					v86 = any(&v85);
					if v86 {
						v95 = i7aed316518a411cd(cx, fp.wrapping_add(4096), v85, a0, sub_r(v73, v24), a1);
						v96 = bsl_r(v85, v95, v83);
						v99 = v96;
						break 'b7;
					} else {
						v99 = v83;
						break 'b7;
					}
				}
				v100 = v99;
				v101 = and_r(v70, v100);
				v102 = bsl_r(v101, v73, v68);
				v103 = orr_r(v69, v101);
				(v89, v90) = (v103, v102);
				break 'b6;
			} else {
				(v89, v90) = (v69, v68);
				break 'b6;
			}
		}
		v91 = bic_r(v55, v89);
		v92 = any(&v91);
		if v92 {
			v106 = and_r(add_r(v56, splat(1u32 as u32)), v37);
			if v92 {
				(v55, v56, v57, v58) = (v91, v106, v90, v89);
				continue 'l1;
			} else {
				return v90;
			}
		} else {
			return v90;
		}
	}
}

/// `merge_enckeys_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ba325b696654241(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	i55014eab7f2cb483(cx, fp.wrapping_add(56832), v6);
	v52 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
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
				i96fa3e764ea88003(cx, fp.wrapping_add(56832), v98, v49, v63, v66, false);
				v104 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v98, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v98, 216);
				v108 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = fla((fp as u64).wrapping_add(33792), 64);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = i66e97e4abdc83e73(cx, fp.wrapping_add(56832), v98, v49, v111);
				v113 = fla((fp as u64).wrapping_add(35840), 64);
				id73a473afb4cb312(cx, fp.wrapping_add(56832), v98, v112, v108);
				v115 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v98, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v98, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = i66e97e4abdc83e73(cx, fp.wrapping_add(56832), v98, v49, v118);
				v120 = fla((fp as u64).wrapping_add(38144), 104);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = i66e97e4abdc83e73(cx, fp.wrapping_add(56832), v98, v49, v122);
				v124 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v126 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v128 = lda_u32_o(add64(v126, splat64(4u64 as u64)), v98);
				v129 = fla((fp as u64).wrapping_add(41472), 104);
				ia9d46fb9902e031a(cx, fp.wrapping_add(56832), v98, splat64(v123 as u64), v101, v128);
				v131 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(82944), &v98, 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v98, 104);
				v134 = fla((fp as u64).wrapping_add(44800), 360);
				i7029cacd1fd5d046(cx, fp.wrapping_add(56832), v98, v101, v109, splat64(v119 as u64), v120);
				v136 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v98, 360);
				i90fcebb5ed4b5dc5(cx, fp.wrapping_add(56832), v98, v134, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `merge_digests_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c23d81afab5692c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v45: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(14336);
		i7031be93a97dc2ea(cx, fp.wrapping_add(26112), v3, a0, a1, a2, false);
		v14 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = (fp as u64).wrapping_add(21248);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = i66e97e4abdc83e73(cx, fp.wrapping_add(26112), v3, a0, v20);
		v22 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(26112), v3, v21, v17);
		v24 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = i66e97e4abdc83e73(cx, fp.wrapping_add(26112), v3, a0, v27);
		v29 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v45 = 0u32;
			break 'b3;
		} else {
			core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
			v38 = (((v29 as u64)) as *const u64).read_unaligned();
			v40 = (((v38.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v43 = v40.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			v45 = v43;
			break 'b3;
		}
	}
	return v45;
}

/// `layer_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c9cf7b41b73505c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	'b3: {
		v16 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v38 = i63bb587d3ebcccd9(cx, fp.wrapping_add(11264), v16, a0, a1);
		v39 = ibb9ec128a73c3016(cx, fp.wrapping_add(11264), v16, a0);
		v41 = lda_u32(add64(v38, splat64(328u64 as u64)), v16);
		v43 = ceq_r(v41, splat(810440018u32 as u32));
		v44 = and_r(v16, v43);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(v38, splat64(64u64 as u64)), v44);
			v49 = ceq_r(v48, splat(809911634u32 as u32));
			v50 = v49;
			v51 = and_r(v44, v50);
			v53 = lda_u32(add64(v38, splat64(68u64 as u64)), v51);
			v56 = and_r(v49, cgt_r(v53, splat(0u32 as u32)));
			v57 = and_r(v44, v56);
			v58 = bic_r(v44, v56);
			v60 = lda_u32(add64(v38, splat64(72u64 as u64)), v57);
			v61 = bsl_r(v58, splat(4294967295u32 as u32), v60);
			v62 = i88aa1a231dfee996(cx, fp.wrapping_add(11264), v44, a0, v61);
			v64 = lda_u32(add64(v38, splat64(336u64 as u64)), v44);
			v66 = lda_u32(add64(v38, splat64(332u64 as u64)), v44);
			v68 = clt_r(v64, v66);
			v69 = bic_r(v44, v68);
			v71 = add_r(v62, bsl_r(v69, v66, v64));
			v72 = add64(v38, splat64(344u64 as u64));
			v73 = lda_u32(v72, v44);
			v75 = lda_u32(add64(v38, splat64(348u64 as u64)), v44);
			v76 = add64(v72, splat64(48u64 as u64));
			v77 = fla((fp as u64).wrapping_add(8704), 80);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v76, |j| (((fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v62, |j| (((fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v71, |j| (((fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v61, |j| (((fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v73, |j| (((fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v75, |j| (((fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u8(v44, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			v106 = v44;
			break 'b3;
		} else {
			v106 = v19;
			break 'b3;
		}
	}
	v107 = bic_r(v16, v106);
	v108 = any(&v107);
	if v108 {
		v111 = lda_u64(add64(v38, splat64(336u64 as u64)), v107);
		v113 = add64(v38, v111);
		v115 = lda_u64(add64(v38, splat64(344u64 as u64)), v107);
		v117 = add64(v38, v115);
		v119 = lda_u64(add64(v38, splat64(352u64 as u64)), v107);
		v121 = add64(v38, v119);
		v123 = lda_u32(add64(v113, splat64(8u64 as u64)), v107);
		v125 = lda_u32(add64(v38, splat64(444u64 as u64)), v107);
		v126 = cne_r(v125, splat(0u32 as u32));
		v127 = v126;
		v128 = and_r(v107, v127);
		v129 = add64(v38, splat64(392u64 as u64));
		v130 = lda_u64(v129, v128);
		v133 = and_r(v126, ne64(v130, splat64(0u64 as u64)));
		v134 = and_r(v107, v133);
		v135 = bic_r(v107, v133);
		v136 = lda_u64(v129, v134);
		v139 = bsl_w(v135, splat64(0u64 as u64), add64(v38, v136));
		v140 = i7acbdd3063e0bc19(cx, fp.wrapping_add(11264), v107, v38);
		v142 = lda_u32(add64(v113, splat64(4u64 as u64)), v107);
		v145 = cne_r(and_r(v142, splat(64u32 as u32)), splat(0u32 as u32));
		v146 = and_r(v107, v145);
		v147 = bic_r(v107, v145);
		v149 = lda_u32(add64(v113, splat64(208u64 as u64)), v146);
		v150 = bsl_r(v147, splat(4294967295u32 as u32), v149);
		v151 = add64(v38, splat64(432u64 as u64));
		v152 = lda_u32(v151, v107);
		v154 = lda_u32(add64(v38, splat64(436u64 as u64)), v107);
		v155 = add64(v151, splat64(48u64 as u64));
		v156 = fla((fp as u64).wrapping_add(8704), 80);
		stj_u64(v107, v113, |j| (((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v117, |j| (((fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v121, |j| (((fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v155, |j| (((fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v139, |j| (((fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v125, |j| (((fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v123, |j| (((fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v140, |j| (((fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v150, |j| (((fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v152, |j| (((fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v154, |j| (((fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	} else {
		return ;
	}
}

/// `layer_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9cb7ffde911b880e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	'b3: {
		v16 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v38 = ibd0f33ec5571a22b(cx, fp.wrapping_add(11264), v16, a0, a1);
		v39 = id8df326d953993b2(cx, fp.wrapping_add(11264), v16, a0);
		v41 = lda_u32(add64(v38, splat64(328u64 as u64)), v16);
		v43 = ceq_r(v41, splat(810440018u32 as u32));
		v44 = and_r(v16, v43);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(v38, splat64(64u64 as u64)), v44);
			v49 = ceq_r(v48, splat(809911634u32 as u32));
			v50 = v49;
			v51 = and_r(v44, v50);
			v53 = lda_u32(add64(v38, splat64(68u64 as u64)), v51);
			v56 = and_r(v49, cgt_r(v53, splat(0u32 as u32)));
			v57 = and_r(v44, v56);
			v58 = bic_r(v44, v56);
			v60 = lda_u32(add64(v38, splat64(72u64 as u64)), v57);
			v61 = bsl_r(v58, splat(4294967295u32 as u32), v60);
			v62 = i03d09e54e82ffc5d(cx, fp.wrapping_add(11264), v44, a0, v61);
			v64 = lda_u32(add64(v38, splat64(336u64 as u64)), v44);
			v66 = lda_u32(add64(v38, splat64(332u64 as u64)), v44);
			v68 = clt_r(v64, v66);
			v69 = bic_r(v44, v68);
			v71 = add_r(v62, bsl_r(v69, v66, v64));
			v72 = add64(v38, splat64(344u64 as u64));
			v73 = lda_u32(v72, v44);
			v75 = lda_u32(add64(v38, splat64(348u64 as u64)), v44);
			v76 = add64(v72, splat64(48u64 as u64));
			v77 = fla((fp as u64).wrapping_add(8704), 80);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v76, |j| (((fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v62, |j| (((fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v71, |j| (((fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v61, |j| (((fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v73, |j| (((fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v75, |j| (((fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u8(v44, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, splat64(v39 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			v106 = v44;
			break 'b3;
		} else {
			v106 = v19;
			break 'b3;
		}
	}
	v107 = bic_r(v16, v106);
	v108 = any(&v107);
	if v108 {
		v111 = lda_u64(add64(v38, splat64(336u64 as u64)), v107);
		v113 = add64(v38, v111);
		v115 = lda_u64(add64(v38, splat64(344u64 as u64)), v107);
		v117 = add64(v38, v115);
		v119 = lda_u64(add64(v38, splat64(352u64 as u64)), v107);
		v121 = add64(v38, v119);
		v123 = lda_u32(add64(v113, splat64(8u64 as u64)), v107);
		v125 = lda_u32(add64(v38, splat64(444u64 as u64)), v107);
		v126 = cne_r(v125, splat(0u32 as u32));
		v127 = v126;
		v128 = and_r(v107, v127);
		v129 = add64(v38, splat64(392u64 as u64));
		v130 = lda_u64(v129, v128);
		v133 = and_r(v126, ne64(v130, splat64(0u64 as u64)));
		v134 = and_r(v107, v133);
		v135 = bic_r(v107, v133);
		v136 = lda_u64(v129, v134);
		v139 = bsl_w(v135, splat64(0u64 as u64), add64(v38, v136));
		v140 = i7acbdd3063e0bc19(cx, fp.wrapping_add(11264), v107, v38);
		v142 = lda_u32(add64(v113, splat64(4u64 as u64)), v107);
		v145 = cne_r(and_r(v142, splat(64u32 as u32)), splat(0u32 as u32));
		v146 = and_r(v107, v145);
		v147 = bic_r(v107, v145);
		v149 = lda_u32(add64(v113, splat64(208u64 as u64)), v146);
		v150 = bsl_r(v147, splat(4294967295u32 as u32), v149);
		v151 = add64(v38, splat64(432u64 as u64));
		v152 = lda_u32(v151, v107);
		v154 = lda_u32(add64(v38, splat64(436u64 as u64)), v107);
		v155 = add64(v151, splat64(48u64 as u64));
		v156 = fla((fp as u64).wrapping_add(8704), 80);
		stj_u64(v107, v113, |j| (((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v117, |j| (((fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v121, |j| (((fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v155, |j| (((fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v139, |j| (((fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v125, |j| (((fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v123, |j| (((fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v140, |j| (((fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v150, |j| (((fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v152, |j| (((fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v154, |j| (((fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, splat64(v39 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_encsum_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9cc1fd2964562a95(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u64;
	let mut v51: u32;
	let mut v58: u32;
	let mut v56: u32;
	'b3: {
		v3 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14336);
		i7031be93a97dc2ea(cx, fp.wrapping_add(32768), v3, a0, a1, a2, true);
		v16 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i66e97e4abdc83e73(cx, fp.wrapping_add(32768), v3, a0, v23);
		v25 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(32768), v3, v24, v20);
		v27 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = i66e97e4abdc83e73(cx, fp.wrapping_add(32768), v3, a0, v30);
		v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = i66e97e4abdc83e73(cx, fp.wrapping_add(32768), v3, a0, v33);
		v35 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (fp as u64).wrapping_add(28928);
		i336bede90e51d071(cx, fp.wrapping_add(32768), v3, v34, v13, v39);
		v42 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v49 = (((v35 as u64)) as *const u64).read_unaligned();
		v51 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v51 != 0u32)) {
			v58 = 0u32;
			break 'b3;
		} else {
			v56 = v47.wrapping_mul(v45).wrapping_mul(6u32);
			v58 = v56;
			break 'b3;
		}
	}
	return v58;
}

/// `wave_head_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ccb2691f2fae0ed(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = id8df326d953993b2(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = i66e97e4abdc83e73(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `state_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d596cfa17f5f51b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<2>;
	let mut v25: u64;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			'b6: {
				v12 = fla((fp as u64).wrapping_add(6400), 368);
				v13 = fla((fp as u64).wrapping_add(37120), 368);
				v14 = fla((fp as u64).wrapping_add(48896), 368);
				if v10 {
					i12b1d164e3362e19(cx, fp.wrapping_add(72704), v0, a0, splat(a1 as u32));
					v21 = fla((fp as u64).wrapping_add(90624), 368);
					cpyb((fp as u64).wrapping_add(48896), (fp as u64).wrapping_add(90624), &v0, 368);
					break 'b6;
				} else {
					i5b811087219a0c20(cx, fp.wrapping_add(72704), v0, v6, a1);
					v25 = (fp as u64).wrapping_add(90624);
					cpy(at((fp as u64).wrapping_add(48896), iota(0), 368), [(v25 as u64); 8], &v0, 368);
					break 'b6;
				}
			}
			cpyb((fp as u64).wrapping_add(37120), (fp as u64).wrapping_add(48896), &v0, 368);
			v29 = fla((fp as u64).wrapping_add(37424), 368);
			stj_u32(v0, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(37424)).wrapping_add(j as u64 * 368)) as *mut u8);
			v31 = fla((fp as u64).wrapping_add(37400), 368);
			stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((fp as u64).wrapping_add(37400)).wrapping_add(j as u64 * 368)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(37384), 368);
			stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(37384)).wrapping_add(j as u64 * 368)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(60928), 368);
			cpyb((fp as u64).wrapping_add(60928), (fp as u64).wrapping_add(37120), &v0, 368);
			v38 = fla((fp as u64).wrapping_add(18176), 368);
			cpyb((fp as u64).wrapping_add(18176), (fp as u64).wrapping_add(60928), &v0, 368);
			cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18176), &v0, 368);
			v41 = if2a50d87eb3bf7f7(cx, fp.wrapping_add(30720), v0, v12);
			v18 = v41;
			break 'b5;
		} else {
			v16 = if29a0540d9ccc763(cx, fp.wrapping_add(0), v0, v6, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `wv_adder`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d60bd5d5efefd39(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v65: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v19 = lda_u32_o(add64(a0, splat64(488u64 as u64)), v1);
			v24 = lda_u32_o(add64(a0, cat_w(add_r(v19, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
			v28 = lda_u32_o(add64(a0, cat_w(add_r(v24, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			(v34, v35, v36, v37) = (v1, 0u32, splat(v9 as u32), v5);
			'l3: loop {
				'b9: {
					v38 = any(&v34);
					if v38 {
						v46 = cle_r(splat(v35 as u32), v28);
						v47 = and_r(v34, v46);
						v48 = any(&v47);
						if v48 {
							v51 = i175e70350fa30a40(cx, fp.wrapping_add(2048), v47, a0, a1, splat(v35 as u32));
							v55 = lda_u32(add64(a0, cat_w(add_r(v51, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
							v57 = ceq_r(v55, a2);
							v58 = and_r(v47, v57);
							v59 = bsl_r(v58, v51, v36);
							v60 = orr_r(v37, v58);
							v61 = bic_r(v47, v60);
							v62 = any(&v61);
							if v62 {
								v65 = v35.wrapping_add(1u32);
								(v34, v35, v36, v37) = (v61, v65, v59, v60);
								continue 'l3;
							} else {
								(v40, v41) = (v60, v59);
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
				v42 = bic_r(v1, v40);
				v43 = bsl_r(v42, splat(4294967295u32 as u32), v41);
				v32 = v43;
				break 'b4;
			}
		} else {
			v30 = i29cadce66a8818aa(cx, fp.wrapping_add(0), v1, v12, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `atom_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e4cf7b9e9a3c6b6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v44: R<1>;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v93: R<2>;
	let mut v57: R<1>;
	let mut v58: u32;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: u32;
	let mut v84: R<1>;
	v2 = k;
	v12 = 0u32;
	v13 = fla((fp as u64).wrapping_add(1280), 4);
	v15 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v2);
	{ let p = ((fp as u64).wrapping_add(1280)) as *mut u32; let v: R<1> = v15; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v2.0[r], v.0[r], o)); } }
	(v18, v19, v20, v21, v22) = (v2, splat(v12 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla((fp as u64).wrapping_add(1536), 4);
				v32 = id83ded0312ae407d(cx, fp.wrapping_add(3072), v18, a0, v13, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, 0u32, v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(splat(v45 as u32), v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536)) as *const u32).add(8 * r)) }]);
									v58 = 8u32.wrapping_mul(v45);
									v61 = cat_w(and_r(R([{ let r = 0usize; vshlq_u32(v57.0[r], vdupq_n_s32(-(((v58 as u32) % 32) as i32))) }]), splat(255u32 as u32)), R([vdupq_n_u32(0); 1]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 1]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = i6d9471bc24792f2c(cx, fp.wrapping_add(4096), v70, 0u64, 0u32, v48, v67);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v82 = v45.wrapping_add(1u32);
									v84 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v82, v84, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v87 = i6d9471bc24792f2c(cx, fp.wrapping_add(4096), v28, 0u64, 0u32, v22, v21);
				v88 = bsl_w(v28, v87, v22);
				v91 = v88;
				break 'b12;
			} else {
				v91 = v22;
				break 'b12;
			}
		}
		v93 = i6d9471bc24792f2c(cx, fp.wrapping_add(4096), v2, 0u64, 0u32, v91, cat_w(v20, R([vdupq_n_u32(0); 1])));
		return v93;
	}
}

/// `sk_decode_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e6d65072bb96fb5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> bool {
	let mut v11: R<1>;
	let mut v18: R<1>;
	let mut v36: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u8;
	let mut v59: bool;
	let mut v53: u8;
	let mut v54: u32;
	let mut v56: u64;
	let mut v61: u32;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u8;
	let mut v67: bool;
	let mut v69: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: i64;
	let mut v96: u32;
	let mut v92: u64;
	let mut v93: bool;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: i64;
	let mut v113: bool;
	let mut v118: u32;
	let mut v171: u32;
	let mut v245: u64;
	let mut v247: bool;
	let mut v395: u32;
	let mut v397: bool;
	let mut v400: bool;
	let mut v119: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: i64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v172: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v251: R<1>;
	let mut v252: u64;
	let mut v253: bool;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v401: bool;
	let mut v178: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v254: u64;
	let mut v255: i64;
	let mut v256: u64;
	let mut v257: bool;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v328: u32;
	let mut v190: u64;
	let mut v191: u64;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v267: bool;
	let mut v270: bool;
	let mut v329: u64;
	let mut v295: bool;
	let mut v335: u32;
	let mut v343: u64;
	let mut v344: u64;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v292: bool;
	let mut v347: u64;
	let mut v348: u64;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v201: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v211: u64;
	let mut v212: u64;
	let mut v215: u64;
	let mut v218: u64;
	let mut v221: u64;
	let mut v222: u64;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v281: u64;
	let mut v231: u64;
	let mut v303: u64;
	let mut v358: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v368: u64;
	let mut v371: u64;
	let mut v372: u64;
	let mut v304: u64;
	let mut v305: i64;
	let mut v306: u64;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v313: u64;
	let mut v381: u64;
	'b3: {
		v11 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v36 = false;
		v39 = (fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v39 as u64) as *mut u8, 0, 24);
		(((v39 as u64)) as *mut u64).write_unaligned(a1);
		v42 = (fp as u64).wrapping_add(1288);
		(((v42 as u64)) as *mut u32).write_unaligned(a2);
		v44 = (fp as u64).wrapping_add(1292);
		(((v44 as u64)) as *mut u32).write_unaligned(a3);
		v46 = (fp as u64).wrapping_add(1296);
		(((v46 as u64)) as *mut u8).write_unaligned((true as u8));
		v48 = ifd717be49adcad80(cx, fp.wrapping_add(4608), v11, v39);
		if ((((v48 as u32)) != 1u32)) {
			v59 = false;
			break 'b3;
		} else {
			v53 = ifd717be49adcad80(cx, fp.wrapping_add(4608), v11, v39);
			v54 = (v53 as u32);
			icea522d4621e4407(cx, fp.wrapping_add(4608), v11, a0);
			v56 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
			(((a0 as u64)) as *mut u64).write_unaligned(v56);
			v61 = 0u32;
			'l4: loop {
				'b9: {
					v62 = a0.wrapping_add(80u64);
					v64 = v62.wrapping_add(((v61 as u64)));
					v65 = ifd717be49adcad80(cx, fp.wrapping_add(4608), v11, v39);
					(((v64 as u64)) as *mut u8).write_unaligned(v65);
					v67 = any(&v11);
					if v67 {
						v69 = v61.wrapping_add(1u32);
						if v67 {
							if ((v69 < 256u32)) {
								v61 = v69;
								continue 'l4;
							} else {
								v77 = 0u32;
								break 'b9;
							}
						} else {
							v77 = 0u32;
							break 'b9;
						}
					} else {
						v77 = 0u32;
						break 'b9;
					}
				}
				'l9: loop {
					'b16: {
						v78 = a0.wrapping_add(336u64);
						v81 = v78.wrapping_add((((v77 as u64)).wrapping_mul(4u64)));
						v82 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
						v84 = (v82.wrapping_shr(1u64 as u32) as i64);
						(((v81 as u64)) as *mut i32).write_unaligned(((((v84 ^ (((((v82 & 1u64)) as i64)).wrapping_neg()))) as i32)));
						if v67 {
							v96 = v77.wrapping_add(1u32);
							if v67 {
								if ((v96 < 256u32)) {
									v77 = v96;
									continue 'l9;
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
					v92 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
					v93 = ((((v46 as u64)) as *const u8).read_unaligned() != 0);
					if ((!v93)) {
						v59 = false;
						break 'b3;
					} else {
						'b27: {
							if ((v54 == 0u32)) {
								if ((v92 > 64u64)) {
									(v111, v112) = (v18, false);
									break 'b27;
								} else {
									if ((0u64 < v92)) {
										v118 = 0u32;
										'l36: loop {
											v119 = a0.wrapping_add(1360u64);
											v122 = v119.wrapping_add((((v118 as u64)).wrapping_mul(16u64)));
											v123 = v122.wrapping_add(0u64);
											v124 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
											v126 = (v124.wrapping_shr(1u64 as u32) as i64);
											(((v123 as u64)) as *mut i64).write_unaligned(((v126 ^ (((((v124 & 1u64)) as i64)).wrapping_neg()))));
											v132 = v122.wrapping_add(8u64);
											v133 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
											(((v132 as u64)) as *mut i64).write_unaligned(((v133 as i64)));
											v136 = a0.wrapping_add(16u64);
											v137 = v118.wrapping_add(1u32);
											v138 = (v137 as u64);
											(((v136 as u64)) as *mut u64).write_unaligned(v138);
											if v67 {
												if v67 {
													if ((v138 < v92)) {
														v118 = v137;
														continue 'l36;
													} else {
														(v111, v112) = (v11, v36);
														break 'b27;
													}
												} else {
													(v111, v112) = (v11, v36);
													break 'b27;
												}
											} else {
												(v111, v112) = (v11, v36);
												break 'b27;
											}
										}
									} else {
										(v111, v112) = (v11, v36);
										break 'b27;
									}
								}
							} else {
								if ((v54 == 1u32)) {
									'b38: {
										v150 = a0.wrapping_add(24u64);
										v151 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
										v153 = (v151.wrapping_shr(1u64 as u32) as i64);
										(((v150 as u64)) as *mut i64).write_unaligned(((v153 ^ (((((v151 & 1u64)) as i64)).wrapping_neg()))));
										if ((!a4)) {
											v171 = 0u32;
											'l37: loop {
												v172 = a0.wrapping_add(2384u64);
												(((v172.wrapping_add((((v171 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
												if v67 {
													v178 = v171.wrapping_add(1u32);
													if v67 {
														if ((v178 < 4096u32)) {
															v171 = v178;
															continue 'l37;
														} else {
															break 'b38;
														}
													} else {
														break 'b38;
													}
												} else {
													break 'b38;
												}
											}
										} else {
											break 'b38;
										}
									}
									'b59: {
										v165 = a0.wrapping_add(32u64);
										v166 = a0.wrapping_add(40u64);
										(((v166 as u64)) as *mut u64).write_unaligned(0u64);
										(((v165 as u64)) as *mut u64).write_unaligned(0u64);
										if ((0u64 < v92)) {
											(v186, v187, v188, v189) = (0u64, 0u64, v18, v36);
											'l58: loop {
												'b105: {
													'b93: {
														'b83: {
															v190 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
															v191 = v186.wrapping_add(v190);
															if ((v187 > 0u64)) {
																if ((v190 == 0u64)) {
																	break 'b93;
																} else {
																	break 'b83;
																}
															} else {
																break 'b83;
															}
														}
														if ((v191 >= 4096u64)) {
															break 'b93;
														} else {
															v211 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
															v212 = a0.wrapping_add(2384u64);
															v215 = v212.wrapping_add((((v191 as u64)).wrapping_mul(4u64)));
															(((v215 as u64)) as *mut u32).write_unaligned(((v211 as u32)));
															v218 = (((v165 as u64)) as *const u64).read_unaligned();
															(((v165 as u64)) as *mut u64).write_unaligned(v218.wrapping_add(1u64));
															v221 = v211.wrapping_mul(v211);
															v222 = (((v166 as u64)) as *const u64).read_unaligned();
															(((v166 as u64)) as *mut u64).write_unaligned(v222.wrapping_add(v221));
															(v226, v227) = (v188, v189);
															break 'b105;
														}
													}
													v201 = orr_r(v188, v11);
													(v226, v227) = (v201, false);
													break 'b105;
												}
												v228 = bic_r(v11, v226);
												v229 = any(&v228);
												if v229 {
													v231 = v187.wrapping_add(1u64);
													if v229 {
														if ((v231 < v92)) {
															(v186, v187, v188, v189) = (v191, v231, v226, v227);
															continue 'l58;
														} else {
															(v194, v195) = (v226, v227);
															break 'b59;
														}
													} else {
														(v194, v195) = (v226, v227);
														break 'b59;
													}
												} else {
													(v194, v195) = (v226, v227);
													break 'b59;
												}
											}
										} else {
											(v194, v195) = (v18, v36);
											break 'b59;
										}
									}
									v196 = bic_r(v11, v194);
									v197 = any(&v196);
									if v197 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v111, v112) = (v196, v195);
										break 'b27;
									} else {
										(v111, v112) = (v196, v195);
										break 'b27;
									}
								} else {
									if ((v54 == 2u32)) {
										'b51: {
											v245 = (fp as u64).wrapping_add(2560);
											core::ptr::copy((v39 as u64) as *const u8, (v245 as u64) as *mut u8, 24);
											v247 = (0u64 < v92);
											if v247 {
												(v251, v252, v253) = (v18, 0u64, v36);
												'l50: loop {
													'b74: {
														v254 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
														v255 = (v254 as i64);
														v256 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
														v257 = (v255 >= (0i64 as i64));
														if v257 {
															v267 = (((v255 as u64)) < 4294967296u64);
															v270 = v267;
															break 'b74;
														} else {
															v270 = v257;
															break 'b74;
														}
													}
													'b96: {
														if ((!v270)) {
															v273 = orr_r(v251, v11);
															(v276, v277) = (v273, false);
															break 'b96;
														} else {
															(v276, v277) = (v251, v253);
															break 'b96;
														}
													}
													v278 = bic_r(v11, v276);
													v279 = any(&v278);
													if v279 {
														v281 = v252.wrapping_add(1u64);
														if v279 {
															if ((v281 < v92)) {
																(v251, v252, v253) = (v276, v281, v277);
																continue 'l50;
															} else {
																(v259, v260) = (v276, v277);
																break 'b51;
															}
														} else {
															(v259, v260) = (v276, v277);
															break 'b51;
														}
													} else {
														(v259, v260) = (v276, v277);
														break 'b51;
													}
												}
											} else {
												(v259, v260) = (v18, v36);
												break 'b51;
											}
										}
										v261 = bic_r(v11, v259);
										v262 = any(&v261);
										if v262 {
											'b86: {
												if ((v92 > 1024u64)) {
													break 'b86;
												} else {
													v295 = ((((v46 as u64)) as *const u8).read_unaligned() != 0);
													if ((!v295)) {
														break 'b86;
													} else {
														if v262 {
															i04c34db089ef8fd6(cx, fp.wrapping_add(4608), v261, a0);
															if v262 {
																if v247 {
																	v303 = 0u64;
																	'l126: loop {
																		v304 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v261, v245);
																		v305 = (v304 as i64);
																		v306 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v261, v245);
																		i40a2cc387650efb4(cx, fp.wrapping_add(4608), v261, a0, v305, v306);
																		if v262 {
																			v313 = v303.wrapping_add(1u64);
																			if v262 {
																				if ((v313 < v92)) {
																					v303 = v313;
																					continue 'l126;
																				} else {
																					(v111, v112) = (v261, v260);
																					break 'b27;
																				}
																			} else {
																				(v111, v112) = (v261, v260);
																				break 'b27;
																			}
																		} else {
																			(v111, v112) = (v261, v260);
																			break 'b27;
																		}
																	}
																} else {
																	(v111, v112) = (v261, v260);
																	break 'b27;
																}
															} else {
																(v111, v112) = (v261, v260);
																break 'b27;
															}
														} else {
															(v111, v112) = (v261, v260);
															break 'b27;
														}
													}
												}
											}
											v292 = if any(&v261) { false } else { v260 };
											(v111, v112) = (v18, v292);
											break 'b27;
										} else {
											(v111, v112) = (v261, v260);
											break 'b27;
										}
									} else {
										if ((v54 == 3u32)) {
											'b65: {
												if ((!a4)) {
													v328 = 0u32;
													'l64: loop {
														v329 = a0.wrapping_add(51536u64);
														(((v329.wrapping_add((((v328 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v67 {
															v335 = v328.wrapping_add(1u32);
															if v67 {
																if ((v335 < 8192u32)) {
																	v328 = v335;
																	continue 'l64;
																} else {
																	break 'b65;
																}
															} else {
																break 'b65;
															}
														} else {
															break 'b65;
														}
													}
												} else {
													break 'b65;
												}
											}
											'b92: {
												if ((0u64 < v92)) {
													(v343, v344, v345, v346) = (0u64, 0u64, v18, v36);
													'l91: loop {
														'b127: {
															'b119: {
																'b112: {
																	v347 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
																	v348 = v343.wrapping_add(v347);
																	if ((v344 > 0u64)) {
																		if ((v347 == 0u64)) {
																			break 'b119;
																		} else {
																			break 'b112;
																		}
																	} else {
																		break 'b112;
																	}
																}
																if ((v348 >= 8192u64)) {
																	break 'b119;
																} else {
																	v368 = a0.wrapping_add(51536u64);
																	v371 = v368.wrapping_add((((v348 as u64)).wrapping_mul(4u64)));
																	v372 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
																	(((v371 as u64)) as *mut u32).write_unaligned(((v372 as u32)));
																	(v376, v377) = (v345, v346);
																	break 'b127;
																}
															}
															v358 = orr_r(v345, v11);
															(v376, v377) = (v358, false);
															break 'b127;
														}
														v378 = bic_r(v11, v376);
														v379 = any(&v378);
														if v379 {
															v381 = v344.wrapping_add(1u64);
															if v379 {
																if ((v381 < v92)) {
																	(v343, v344, v345, v346) = (v348, v381, v376, v377);
																	continue 'l91;
																} else {
																	(v351, v352) = (v376, v377);
																	break 'b92;
																}
															} else {
																(v351, v352) = (v376, v377);
																break 'b92;
															}
														} else {
															(v351, v352) = (v376, v377);
															break 'b92;
														}
													}
												} else {
													(v351, v352) = (v18, v36);
													break 'b92;
												}
											}
											v353 = bic_r(v11, v351);
											v354 = any(&v353);
											if v354 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v111, v112) = (v353, v352);
												break 'b27;
											} else {
												(v111, v112) = (v353, v352);
												break 'b27;
											}
										} else {
											v59 = false;
											break 'b3;
										}
									}
								}
							}
						}
						'b43: {
							v113 = ((((base_on(&v111, (v46 as u64)) as u64)) as *const u8).read_unaligned() != 0);
							if v113 {
								v395 = (((base_on(&v111, (v42 as u64)) as u64)) as *const u32).read_unaligned();
								v397 = if any(&v111) { ((v395 == a3)) } else { v113 };
								v400 = v397;
								break 'b43;
							} else {
								v400 = v113;
								break 'b43;
							}
						}
						v401 = if any(&v111) { v400 } else { v112 };
						v59 = v401;
						break 'b3;
					}
				}
			}
		}
	}
	return v59;
}

