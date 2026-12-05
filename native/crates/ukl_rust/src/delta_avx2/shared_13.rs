//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ow_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28a213217943d97c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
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
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v22: R<1>;
	let mut v48: R<1>;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	(v14, v15, v16, v17) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(v15, a4);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v33 = add64(splat64(a3 as u64), mul64(cat_w(v15, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v34 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v27, v15), 4);
					v35 = ic11a1252513996b9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v27, a0, a1, v34);
					v36 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v27, v15), 4);
					v37 = ic11a1252513996b9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v27, a0, a2, v36);
					v39 = ne64(v35, v37);
					v40 = and_r(v27, v39);
					v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v16);
					v42 = orr_r(v17, v40);
					v43 = bic_r(v27, v42);
					v44 = any(&v43);
					if v44 {
						v48 = bsl_r(v43, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16, v17) = (v43, v48, v41, v42);
						continue 'l1;
					} else {
						(v20, v21) = (v42, v41);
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
		v22 = bic_r(v2, v20);
		return bsl_r(v22, splat(if true { u32::MAX } else { 0 }), v21);
	}
}

/// `merge_rowsout_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28da91af5e04da72(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = ia369fd2f264d0732(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28f00d556427ef80(cx: Cx) {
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
	i5f3168ccb158c42a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `cands_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2922a5638913e37c(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v54: R<1>;
	let mut v52: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v81: R<2>;
	v0 = k;
	v6 = 0u32;
	v7 = (((a1 as u64)) as *const u32).read_unaligned();
	v9 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v10 = fla((cx.fp as u64).wrapping_add(5888), 24);
	{ let i = words1(iota(0)); stj_u32(v0, splat(v7 as u32), |j| (((cx.fp as u64).wrapping_add(5888)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v12 = fla((cx.fp as u64).wrapping_add(5892), 24);
	{ let i = words1(iota(0)); stj_u32(v0, splat(v9 as u32), |j| (((cx.fp as u64).wrapping_add(5892)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v14 = fla((cx.fp as u64).wrapping_add(5896), 24);
	v15 = ic391a25d79920c9b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v7);
	{ let i = words1(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64).wrapping_add(5896)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(5900), 24);
	v18 = ic391a25d79920c9b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v9);
	{ let i = words1(iota(0)); stj_u32(v0, v18, |j| (((cx.fp as u64).wrapping_add(5900)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	(v21, v22, v23) = (v0, splat(v9 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v29 = cne_r(v22, splat(4294967295u32 as u32));
				v32 = and_r(v29, cne_r(v22, splat(v7 as u32)));
				v33 = and_r(v21, v32);
				v34 = any(&v33);
				if v34 {
					v37 = fla((cx.fp as u64).wrapping_add(7168), 80);
					v38 = fla((cx.fp as u64).wrapping_add(9728), 80);
					ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, a0, v22);
					v40 = fla((cx.fp as u64).wrapping_add(22016), 80);
					cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(22016), &v33, 80);
					cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(9728), &v33, 80);
					v43 = i32c571bda306fdb9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, v37);
					v45 = bsl_r(v33, add_r(v23, v43), v23);
					v46 = fla((cx.fp as u64).wrapping_add(7220), 80);
					v47 = ld_u32(((cx.fp as u64).wrapping_add(7220)) as *const u8, iota(0), 80);
					v48 = bsl_r(v33, v47, v22);
					(v21, v22, v23) = (v33, v48, v45);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v26 = fla((cx.fp as u64).wrapping_add(5908), 24);
			v27 = (v7 == 4294967295u32);
			if v27 {
				v54 = splat(if v27 { u32::MAX } else { 0 });
				break 'b9;
			} else {
				v52 = cne_r(v22, splat(v7 as u32));
				v54 = v52;
				break 'b9;
			}
		}
		'b12: {
			{ let i = words1(iota(0)); stj_u8(v0, and_r(v54, splat(1)), |j| (((cx.fp as u64).wrapping_add(5908)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v56 = fla((cx.fp as u64).wrapping_add(5904), 24);
			v57 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(5908)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v58 = v57;
			v59 = and_r(v0, v58);
			v60 = bic_r(v0, v58);
			v61 = any(&v59);
			if v61 {
				v63 = ld_u32(((cx.fp as u64).wrapping_add(5896)) as *const u8, iota(0), 24);
				v64 = ld_u32(((cx.fp as u64).wrapping_add(5900)) as *const u8, iota(0), 24);
				v66 = cgt_r(v63, v64);
				v67 = and_r(v59, v66);
				v68 = bic_r(v59, v66);
				v69 = ld_u32(((cx.fp as u64).wrapping_add(5896)) as *const u8, iota(0), 24);
				v70 = ld_u32(((cx.fp as u64).wrapping_add(5900)) as *const u8, iota(0), 24);
				v71 = bsl_r(v68, v70, v69);
				v74 = v71;
				break 'b12;
			} else {
				v74 = splat(v6 as u32);
				break 'b12;
			}
		}
		v75 = ld_u32(((cx.fp as u64).wrapping_add(5900)) as *const u8, iota(0), 24);
		v76 = ld_u32(((cx.fp as u64).wrapping_add(5896)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v60, add_r(sub_r(v75, v76), v23), v74), |j| (((cx.fp as u64).wrapping_add(5904)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v81 = fla((cx.fp as u64).wrapping_add(12288), 24);
		cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(5888), &v0, 24);
		return ;
	}
}

/// `change_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2938b920d48cf31a(cx: Cx) {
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
	i03dfcf9779dd770c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_gate_gate_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2966845500224178(cx: Cx) {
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
	i6ae2f57e1de6a651(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `drop_parts_drop_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i299506557ef16074(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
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

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29b39a1ba51b11f6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i520b02837de55e6c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i7de819f4235580f4(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `merge_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29cee081c59f95b6(cx: Cx) {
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
	ie90f7a9a34059c34(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_xemit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29f4cec90e5cd9f8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a4)[first(&v1) & 7] as u64);
		v20 = eq64(a4, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v26 = ne64(a4, splat64(0u64 as u64));
				v27 = and_r(v1, v26);
				v28 = any(&v27);
				if v28 {
					v35 = lda_u64(add64(a0, splat64(192u64 as u64)), v27);
					v37 = lda_u32(add64(a0, splat64(200u64 as u64)), v27);
					v38 = add_r(a5, a6);
					v40 = lda_u64(add64(a0, splat64(176u64 as u64)), v27);
					v44 = lda_u32(add64(v40, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v27);
					i18f5f7086d6f8dfa(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v27, v35, v37, a4, v38, a3, v44, a2);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v48 = add_r(a6, splat(1u32 as u32));
			v32 = v48;
			break 'b5;
		} else {
			v30 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2, a3, v18, a5, a6);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a1623903b8ae8b5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v27: R<1>;
	let mut v58: R<1>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: R<1>;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v143: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: u64;
	let mut v155: u64;
	let mut v157: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v241: bool;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v216: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v227: u32;
	let mut v228: bool;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v298: bool;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v274: u32;
	let mut v275: bool;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v353: bool;
	let mut v284: R<1>;
	let mut v326: u32;
	let mut v327: bool;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v394: bool;
	let mut v293: R<1>;
	let mut v336: R<1>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v374: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v409: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v348: R<1>;
	let mut v384: R<1>;
	let mut v429: u32;
	let mut v430: bool;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v448: bool;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v590: bool;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v565: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: bool;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v484: R<1>;
	let mut v607: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v618: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: bool;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v626: R<1>;
	let mut v627: u64;
	let mut v628: u32;
	let mut v629: R<2>;
	let mut v631: R<1>;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v636: R<2>;
	let mut v637: R<1>;
	let mut v638: u32;
	let mut v640: R<1>;
	let mut v643: R<2>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v982: u64;
	let mut v983: u32;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1013: bool;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: bool;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v668: u32;
	let mut v669: bool;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v1024: u64;
	let mut v1026: u32;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: bool;
	let mut v531: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v545: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v693: bool;
	let mut v680: R<1>;
	let mut v681: bool;
	let mut v1034: u64;
	let mut v551: u32;
	let mut v552: u32;
	let mut v553: bool;
	let mut v554: R<1>;
	let mut v557: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v561: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: bool;
	let mut v979: R<1>;
	let mut v558: R<1>;
	let mut v701: R<1>;
	let mut v703: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v715: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v729: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v734: R<1>;
	let mut v738: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: bool;
	let mut v748: R<1>;
	let mut v750: R<2>;
	let mut v751: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v768: bool;
	let mut v762: R<1>;
	let mut v763: bool;
	let mut v800: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: bool;
	let mut v770: R<1>;
	let mut v975: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v813: R<1>;
	let mut v816: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: bool;
	let mut v771: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v784: R<2>;
	let mut v785: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: u32;
	let mut v792: u32;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v827: R<1>;
	let mut v831: R<1>;
	let mut v833: R<1>;
	let mut v839: R<1>;
	let mut v840: bool;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: bool;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v855: R<1>;
	let mut v857: R<1>;
	let mut v863: R<1>;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v864: bool;
	let mut v939: bool;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: bool;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: bool;
	let mut v941: R<1>;
	let mut v872: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: bool;
	let mut v883: R<1>;
	let mut v949: R<1>;
	let mut v952: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: bool;
	let mut v889: u32;
	let mut v890: u32;
	let mut v891: bool;
	let mut v892: R<1>;
	let mut v895: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: bool;
	let mut v963: R<1>;
	let mut v966: R<1>;
	let mut v968: R<2>;
	let mut v969: R<1>;
	let mut v896: R<1>;
	let mut v899: R<1>;
	let mut v901: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: bool;
	let mut v916: R<1>;
	let mut v918: R<1>;
	let mut v924: R<1>;
	let mut v925: bool;
	let mut v928: R<1>;
	let mut v930: R<1>;
	v27 = k;
	v58 = R([vdupq_n_u32(0); 1]);
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(61440);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(8u32) as u32), a28);
			v120 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v115, splat(v120 as u32));
			v122 = v121;
			v123 = bic_r(v27, v122);
			v124 = any(&v123);
			if v124 {
				'b8: {
					v127 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v128 = (v127 != 0u32);
					if v128 {
						v143 = splat(if v128 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v139 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v141 = bsl_r(v123, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v143 = v141;
						break 'b8;
					}
				}
				v144 = bsl_r(v123, v143, v121);
				v131 = v144;
				break 'b7;
			} else {
				v131 = v121;
				break 'b7;
			}
		}
		v132 = v131;
		v133 = and_r(v27, v132);
		v134 = bic_r(v27, v133);
		v135 = any(&v134);
		if v135 {
			v147 = cne_r(v115, splat(0u32 as u32));
			v148 = and_r(v134, v147);
			v149 = orr_r(v133, v148);
			v150 = bic_r(v134, v149);
			v151 = any(&v150);
			if v151 {
				v154 = (cx.fp as u64).wrapping_add(19968);
				v155 = (cx.fp as u64).wrapping_add(26880);
				iaed23c6a15af1a49(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v150, v87, v104);
				v157 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v157 as u64) as *const u8, (v155 as u64) as *mut u8, 216);
				core::ptr::copy((v155 as u64) as *const u8, (v154 as u64) as *mut u8, 216);
				v161 = (((v101.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v162 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v150, v87, v161);
				v163 = i8b6b2fc5c531a87a(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v150, v87, v104);
				v165 = (((v162.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v166 = v162.wrapping_add(504u64);
				v167 = (((v166 as u64)) as *const u32).read_unaligned();
				(v170, v171) = (v150, splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v172 = any(&v170);
						if v172 {
							v175 = clt_r(v171, splat(v163 as u32));
							v176 = and_r(v170, v175);
							v177 = any(&v176);
							if v177 {
								'b25: {
									v181 = add_r(splat(2656u32 as u32), mul_r(splat(16u32 as u32), v171));
									v184 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v176, v181), 1);
									v185 = add_r(v181, splat(4u32 as u32));
									v188 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v176, v185), 1);
									v189 = add_r(v181, splat(12u32 as u32));
									v192 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v176, v189), 1);
									v193 = ceq_r(v192, splat(0u32 as u32));
									v196 = and_r(v193, cgt_r(v188, splat(0u32 as u32)));
									v197 = and_r(v176, v196);
									v198 = any(&v197);
									if v198 {
										'b29: {
											v202 = add_r(splat(v165 as u32), mul_r(splat(4u32 as u32), v184));
											v205 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v197, v202), 1);
											v206 = add_r(v205, splat(20u32 as u32));
											v209 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v197, v206), 1);
											v210 = cne_r(v209, splat(0u32 as u32));
											v211 = v210;
											v212 = and_r(v197, v211);
											v213 = any(&v212);
											if v213 {
												v227 = (words1(v205)[first(&v212) & 7] as u32);
												v228 = i1b7ded1fce87da8c(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v212, v162, v227);
												v229 = bsl_r(v212, splat(if v228 { u32::MAX } else { 0 }), v210);
												v232 = v229;
												break 'b29;
											} else {
												v232 = v210;
												break 'b29;
											}
										}
										v233 = bsl_r(v197, v232, splat(if false { u32::MAX } else { 0 }));
										v216 = v233;
										break 'b25;
									} else {
										v216 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v217 = add_r(v181, splat(8u32 as u32));
								v219 = add64(splat64(v162 as u64), cat_w(v217, R([vdupq_n_u32(0); 1])));
								v220 = v216;
								v221 = bic_r(v176, v220);
								{ let i = words1(v217); stj_u32(v176, bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v224 = bic_r(v176, v149);
								v225 = any(&v224);
								if v225 {
									v236 = bsl_r(v224, add_r(v171, splat(1u32 as u32)), v171);
									(v170, v171) = (v224, v236);
									continue 'l13;
								} else {
									(v239, v240) = (v150, splat(0u32 as u32));
									break 'b18;
								}
							} else {
								(v239, v240) = (v150, splat(0u32 as u32));
								break 'b18;
							}
						} else {
							(v239, v240) = (v150, splat(0u32 as u32));
							break 'b18;
						}
					}
					'l18: loop {
						'b28: {
							v241 = any(&v239);
							if v241 {
								v244 = clt_r(v240, splat(v163 as u32));
								v245 = and_r(v239, v244);
								v246 = any(&v245);
								if v246 {
									'b36: {
										v250 = add_r(splat(2656u32 as u32), mul_r(splat(16u32 as u32), v240));
										v251 = add_r(v250, splat(8u32 as u32));
										v253 = add64(splat64(v162 as u64), cat_w(v251, R([vdupq_n_u32(0); 1])));
										v254 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v245, v251), 1);
										v256 = cne_r(and_r(v254, splat(1u32 as u32)), splat(0u32 as u32));
										v257 = v256;
										v258 = and_r(v245, v257);
										v259 = any(&v258);
										if v259 {
											v264 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v258, v250), 1);
											v266 = add_r(splat(v165 as u32), mul_r(splat(4u32 as u32), v264));
											v269 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v258, v266), 1);
											v270 = add_r(v269, splat(8u32 as u32));
											v273 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v258, v270), 1);
											v274 = (words1(v273)[first(&v258) & 7] as u32);
											v275 = i9e288604b9e80f48(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v258, v162, v163, v165, v274, v274);
											v276 = bsl_r(v258, splat(if v275 { u32::MAX } else { 0 }), v256);
											v279 = v276;
											break 'b36;
										} else {
											v279 = v256;
											break 'b36;
										}
									}
									'b46: {
										v280 = v279;
										v281 = and_r(v245, v280);
										v282 = any(&v281);
										if v282 {
											v284 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v281, v251), 1);
											{ let i = words1(v251); stj_u32(v281, orr_r(v284, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b46;
										} else {
											break 'b46;
										}
									}
									v289 = bic_r(v245, v149);
									v290 = any(&v289);
									if v290 {
										v293 = bsl_r(v289, add_r(v240, splat(1u32 as u32)), v240);
										(v239, v240) = (v289, v293);
										continue 'l18;
									} else {
										(v296, v297) = (v150, splat(0u32 as u32));
										break 'b28;
									}
								} else {
									(v296, v297) = (v150, splat(0u32 as u32));
									break 'b28;
								}
							} else {
								(v296, v297) = (v150, splat(0u32 as u32));
								break 'b28;
							}
						}
						'l28: loop {
							'b39: {
								v298 = any(&v296);
								if v298 {
									v301 = clt_r(v297, splat(v163 as u32));
									v302 = and_r(v296, v301);
									v303 = any(&v302);
									if v303 {
										'b47: {
											v307 = add_r(splat(2656u32 as u32), mul_r(splat(16u32 as u32), v297));
											v308 = add_r(v307, splat(12u32 as u32));
											v311 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v302, v308), 1);
											v312 = ceq_r(v311, splat(0u32 as u32));
											v313 = v312;
											v314 = and_r(v302, v313);
											v315 = add_r(v307, splat(4u32 as u32));
											v318 = ld_u32(base_on(&v314, 0u64.wrapping_add((v162 as u64))), ix_on(v314, v315), 1);
											v320 = and_r(v312, cgt_r(v318, splat(0u32 as u32)));
											v321 = v320;
											v322 = and_r(v302, v321);
											v323 = any(&v322);
											if v323 {
												v326 = (words1(v297)[first(&v322) & 7] as u32);
												v327 = i80dbd7ece3b2124d(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v322, v162, v163, v165, v326);
												v328 = bsl_r(v322, splat(if v327 { u32::MAX } else { 0 }), v320);
												v331 = v328;
												break 'b47;
											} else {
												v331 = v320;
												break 'b47;
											}
										}
										'b59: {
											v332 = v331;
											v333 = and_r(v302, v332);
											v334 = any(&v333);
											if v334 {
												v336 = add_r(v307, splat(8u32 as u32));
												v338 = add64(splat64(v162 as u64), cat_w(v336, R([vdupq_n_u32(0); 1])));
												v339 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v333, v336), 1);
												{ let i = words1(v336); stj_u32(v333, orr_r(v339, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v344 = bic_r(v302, v149);
										v345 = any(&v344);
										if v345 {
											v348 = bsl_r(v344, add_r(v297, splat(1u32 as u32)), v297);
											(v296, v297) = (v344, v348);
											continue 'l28;
										} else {
											(v351, v352) = (v150, splat(0u32 as u32));
											break 'b39;
										}
									} else {
										(v351, v352) = (v150, splat(0u32 as u32));
										break 'b39;
									}
								} else {
									(v351, v352) = (v150, splat(0u32 as u32));
									break 'b39;
								}
							}
							'l39: loop {
								'b50: {
									v353 = any(&v351);
									if v353 {
										v356 = clt_r(v352, splat(v163 as u32));
										v357 = and_r(v351, v356);
										v358 = any(&v357);
										if v358 {
											'b60: {
												v362 = add_r(splat(2656u32 as u32), mul_r(splat(16u32 as u32), v352));
												v363 = add_r(v362, splat(8u32 as u32));
												v366 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v357, v363), 1);
												v369 = cne_r(and_r(v366, splat(8u32 as u32)), splat(0u32 as u32));
												v370 = and_r(v357, v369);
												v371 = any(&v370);
												if v371 {
													v374 = add_r(v362, splat(12u32 as u32));
													{ let i = words1(v374); stj_u32(v370, splat(9u32 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v380 = bic_r(v357, v149);
											v381 = any(&v380);
											if v381 {
												v384 = bsl_r(v380, add_r(v352, splat(1u32 as u32)), v352);
												(v351, v352) = (v380, v384);
												continue 'l39;
											} else {
												(v387, v388, v389, v390, v391, v392, v393) = (v150, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b50;
											}
										} else {
											(v387, v388, v389, v390, v391, v392, v393) = (v150, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b50;
										}
									} else {
										(v387, v388, v389, v390, v391, v392, v393) = (v150, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b50;
									}
								}
								'l50: loop {
									'b63: {
										v394 = any(&v387);
										if v394 {
											v403 = clt_r(v388, splat(v163 as u32));
											v404 = and_r(v387, v403);
											v405 = any(&v404);
											if v405 {
												'b73: {
													v409 = add_r(splat(2656u32 as u32), mul_r(splat(16u32 as u32), v388));
													v412 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v404, v409), 1);
													v413 = add_r(v409, splat(4u32 as u32));
													v416 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v404, v413), 1);
													v417 = add_r(v409, splat(12u32 as u32));
													v420 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v404, v417), 1);
													v422 = cne_r(v420, splat(0u32 as u32));
													v423 = and_r(v404, v422);
													v424 = bic_r(v404, v423);
													v425 = bic_r(v424, v149);
													v426 = any(&v425);
													if v426 {
														v429 = (words1(v388)[first(&v425) & 7] as u32);
														v430 = ic76589188e2280e0(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v425, v162, v163, v165, v429);
														(v441, v442, v443, v444, v445, v446, v447) = (v425, splat(0u32 as u32), v389, v390, v391, v392, v393);
														'l72: loop {
															v448 = any(&v441);
															if v448 {
																v451 = clt_r(v442, v416);
																v452 = and_r(v441, v451);
																v453 = any(&v452);
																if v453 {
																	'b92: {
																		v458 = add_r(splat(v165 as u32), mul_r(splat(4u32 as u32), add_r(v412, v442)));
																		v461 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v452, v458), 1);
																		v462 = add_r(v461, splat(20u32 as u32));
																		v465 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v452, v462), 1);
																		v467 = ceq_r(v465, splat(0u32 as u32));
																		v468 = and_r(v452, v467);
																		v469 = bic_r(v452, v468);
																		v471 = ceq_r(v465, splat(2u32 as u32));
																		v472 = and_r(v469, v471);
																		v473 = bsl_r(v472, splat(3u32 as u32), splat(0u32 as u32));
																		v474 = orr_r(v468, v472);
																		v475 = bic_r(v469, v474);
																		v476 = add_r(v461, splat(16u32 as u32));
																		v479 = ld_u32(base_on(&v475, 0u64.wrapping_add((v162 as u64))), ix_on(v475, v476), 1);
																		v481 = ceq_r(v479, splat(4294967295u32 as u32));
																		v482 = bic_r(v475, v481);
																		v484 = bsl_r(v475, bsl_r(v482, splat(2u32 as u32), splat(1u32 as u32)), v473);
																		if v430 {
																			v488 = bsl_r(v452, ceq_r(v484, splat(3u32 as u32)), splat(if v430 { u32::MAX } else { 0 }));
																			v491 = v488;
																			break 'b92;
																		} else {
																			v491 = splat(if v430 { u32::MAX } else { 0 });
																			break 'b92;
																		}
																	}
																	'b103: {
																		v492 = v491;
																		v493 = and_r(v452, v492);
																		v494 = bic_r(v452, v493);
																		v495 = bic_r(v494, v149);
																		v496 = any(&v495);
																		if v496 {
																			'b110: {
																				v499 = ceq_r(v484, splat(0u32 as u32));
																				v500 = and_r(v495, v499);
																				v501 = bic_r(v495, v499);
																				v503 = bsl_r(v500, add_r(v443, splat(1u32 as u32)), v443);
																				v505 = ceq_r(v484, splat(1u32 as u32));
																				v506 = and_r(v501, v505);
																				v507 = bic_r(v501, v505);
																				v509 = bsl_r(v506, add_r(v444, splat(1u32 as u32)), v444);
																				v510 = ceq_r(v484, splat(2u32 as u32));
																				v511 = v510;
																				v512 = and_r(v507, v511);
																				v513 = bic_r(v507, v511);
																				v515 = bsl_r(v512, add_r(v445, splat(1u32 as u32)), v445);
																				v517 = bsl_r(v513, add_r(v446, splat(1u32 as u32)), v446);
																				v518 = and_r(v495, v511);
																				v519 = any(&v518);
																				if v519 {
																					'b117: {
																						v531 = add_r(add_r(v461, splat(48u32 as u32)), splat(4u32 as u32));
																						v534 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v518, v531), 1);
																						v535 = add_r(v461, splat(8u32 as u32));
																						v538 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v518, v535), 1);
																						v539 = ceq_r(v534, v538);
																						v540 = v539;
																						v541 = bic_r(v518, v540);
																						v542 = any(&v541);
																						if v542 {
																							v551 = (words1(v534)[first(&v541) & 7] as u32);
																							v552 = (words1(v538)[first(&v541) & 7] as u32);
																							v553 = i9e288604b9e80f48(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v541, v162, v163, v165, v551, v552);
																							v554 = bsl_r(v541, splat(if v553 { u32::MAX } else { 0 }), v539);
																							v557 = v554;
																							break 'b117;
																						} else {
																							v557 = v539;
																							break 'b117;
																						}
																					}
																					v558 = bsl_r(v518, v557, v510);
																					v545 = v558;
																					break 'b110;
																				} else {
																					v545 = v510;
																					break 'b110;
																				}
																			}
																			v546 = v545;
																			v547 = and_r(v495, v546);
																			v549 = bsl_r(v547, add_r(v447, splat(1u32 as u32)), v447);
																			(v522, v523, v524, v525, v526) = (v503, v509, v515, v517, v549);
																			break 'b103;
																		} else {
																			(v522, v523, v524, v525, v526) = (v443, v444, v445, v446, v447);
																			break 'b103;
																		}
																	}
																	v527 = bic_r(v452, v149);
																	v528 = any(&v527);
																	if v528 {
																		v561 = bsl_r(v527, add_r(v442, splat(1u32 as u32)), v442);
																		(v441, v442, v443, v444, v445, v446, v447) = (v527, v561, v522, v523, v524, v525, v526);
																		continue 'l72;
																	} else {
																		(v433, v434, v435, v436, v437) = (v522, v523, v524, v525, v526);
																		break 'b73;
																	}
																} else {
																	(v433, v434, v435, v436, v437) = (v443, v444, v445, v446, v447);
																	break 'b73;
																}
															} else {
																(v433, v434, v435, v436, v437) = (v443, v444, v445, v446, v447);
																break 'b73;
															}
														}
													} else {
														(v433, v434, v435, v436, v437) = (v389, v390, v391, v392, v393);
														break 'b73;
													}
												}
												v438 = bic_r(v404, v149);
												v439 = any(&v438);
												if v439 {
													v565 = bsl_r(v438, add_r(v388, splat(1u32 as u32)), v388);
													(v387, v388, v389, v390, v391, v392, v393) = (v438, v565, v433, v434, v435, v436, v437);
													continue 'l50;
												} else {
													(v396, v397, v398, v399, v400) = (v433, v434, v435, v437, v436);
													break 'b63;
												}
											} else {
												(v396, v397, v398, v399, v400) = (v389, v390, v391, v393, v392);
												break 'b63;
											}
										} else {
											(v396, v397, v398, v399, v400) = (v389, v390, v391, v393, v392);
											break 'b63;
										}
									}
									if v151 {
										v569 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v396));
										v571 = add_r(v569, mul_r(splat(4u32 as u32), v397));
										v573 = add_r(v571, mul_r(splat(4u32 as u32), v398));
										(v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589) = (v150, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v399, splat(0u32 as u32));
										'l74: loop {
											'b85: {
												v590 = any(&v576);
												if v590 {
													v601 = clt_r(v577, splat(v163 as u32));
													v602 = and_r(v576, v601);
													v603 = any(&v602);
													if v603 {
														'b93: {
															v607 = add_r(splat(2656u32 as u32), mul_r(splat(16u32 as u32), v577));
															v610 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v602, v607), 1);
															v611 = add_r(v607, splat(4u32 as u32));
															v614 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v602, v611), 1);
															v615 = add_r(v607, splat(12u32 as u32));
															v618 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v602, v615), 1);
															v620 = cne_r(v618, splat(0u32 as u32));
															v621 = and_r(v602, v620);
															v622 = any(&v621);
															if v622 {
																v626 = bsl_r(v621, add_r(v578, splat(1u32 as u32)), v578);
																v627 = (cx.fp as u64).wrapping_add(20144);
																v628 = (((v627 as u64)) as *const u32).read_unaligned();
																v629 = fla((cx.fp as u64).wrapping_add(44544), 176);
																cpy(at((cx.fp as u64).wrapping_add(44544), iota(0), 176), [(v87 as u64); 8], &v621, 176);
																v631 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v629, splat(v628 as u32), v577);
																v632 = fla((cx.fp as u64).wrapping_add(50944), 80);
																if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v629, v631);
																v634 = fla((cx.fp as u64).wrapping_add(62976), 80);
																cpyb((cx.fp as u64).wrapping_add(50944), (cx.fp as u64).wrapping_add(62976), &v621, 80);
																v636 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v632, v577, splat(0u32 as u32));
																v637 = lo::<1, 2>(v636);
																v638 = (((v627 as u64)) as *const u32).read_unaligned();
																cpy(at((cx.fp as u64).wrapping_add(44544), iota(0), 176), [(v87 as u64); 8], &v621, 176);
																v640 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v629, splat(v638 as u32), v577);
																if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v629, v640);
																cpyb((cx.fp as u64).wrapping_add(50944), (cx.fp as u64).wrapping_add(62976), &v621, 80);
																v643 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v621, v632, v577, splat(1u32 as u32));
																v644 = lo::<1, 2>(v643);
																v645 = ceq_r(v579, splat(0u32 as u32));
																v647 = orr_r(v645, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v637.0[r]), vreinterpretq_s32_u32(v580.0[r])))));
																v648 = ceq_r(v637, v580);
																v652 = orr_r(v647, and_r(v648, clt_r(v644, v581)));
																v653 = and_r(v621, v652);
																v654 = bsl_r(v653, v637, v580);
																v655 = bsl_r(v653, v644, v581);
																v656 = bsl_r(v653, v618, v579);
																(v659, v660, v661, v662, v663) = (v621, v626, v656, v654, v655);
																break 'b93;
															} else {
																(v659, v660, v661, v662, v663) = (v58, v578, v579, v580, v581);
																break 'b93;
															}
														}
														'b105: {
															v664 = bic_r(v602, v659);
															v665 = bic_r(v664, v149);
															v666 = any(&v665);
															if v666 {
																v668 = (words1(v577)[first(&v665) & 7] as u32);
																v669 = ic76589188e2280e0(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v665, v162, v163, v165, v668);
																(v683, v684, v685, v686, v687, v688, v689, v690, v691, v692) = (v665, splat(0u32 as u32), v582, v583, v584, v585, v586, v587, v588, v589);
																'l104: loop {
																	v693 = any(&v683);
																	if v693 {
																		v696 = clt_r(v684, v614);
																		v697 = and_r(v683, v696);
																		v698 = any(&v697);
																		if v698 {
																			'b122: {
																				v701 = add_r(v610, v684);
																				v703 = add_r(splat(v165 as u32), mul_r(splat(4u32 as u32), v701));
																				v706 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v697, v703), 1);
																				v707 = add_r(v706, splat(24u32 as u32));
																				v710 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v697, v707), 1);
																				v711 = add_r(v706, splat(48u32 as u32));
																				v712 = add_r(v706, splat(20u32 as u32));
																				v715 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v697, v712), 1);
																				v717 = ceq_r(v715, splat(0u32 as u32));
																				v718 = and_r(v697, v717);
																				v719 = bic_r(v697, v718);
																				v721 = ceq_r(v715, splat(2u32 as u32));
																				v722 = and_r(v719, v721);
																				v723 = bsl_r(v722, splat(3u32 as u32), splat(0u32 as u32));
																				v724 = orr_r(v718, v722);
																				v725 = bic_r(v719, v724);
																				v726 = add_r(v706, splat(16u32 as u32));
																				v729 = ld_u32(base_on(&v725, 0u64.wrapping_add((v162 as u64))), ix_on(v725, v726), 1);
																				v731 = ceq_r(v729, splat(4294967295u32 as u32));
																				v732 = bic_r(v725, v731);
																				v734 = bsl_r(v725, bsl_r(v732, splat(2u32 as u32), splat(1u32 as u32)), v723);
																				if v669 {
																					v738 = bsl_r(v697, ceq_r(v734, splat(3u32 as u32)), splat(if v669 { u32::MAX } else { 0 }));
																					v741 = v738;
																					break 'b122;
																				} else {
																					v741 = splat(if v669 { u32::MAX } else { 0 });
																					break 'b122;
																				}
																			}
																			'b126: {
																				v742 = v741;
																				v743 = and_r(v697, v742);
																				v744 = bic_r(v697, v743);
																				v745 = bic_r(v744, v149);
																				v746 = any(&v745);
																				if v746 {
																					v748 = add_r(v706, splat(8u32 as u32));
																					v750 = add64(splat64(v162 as u64), cat_w(v748, R([vdupq_n_u32(0); 1])));
																					v751 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v745, v748), 1);
																					(v765, v766, v767) = (v745, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l125: loop {
																						'b133: {
																							v768 = any(&v765);
																							if v768 {
																								v800 = clt_r(v766, splat(8u32 as u32));
																								v803 = and_r(v800, ceq_r(v767, splat(4294967295u32 as u32)));
																								v804 = and_r(v765, v803);
																								v805 = any(&v804);
																								if v805 {
																									v808 = cne_r(v751, splat(0u32 as u32));
																									v809 = v808;
																									v810 = and_r(v804, v809);
																									v813 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v766)));
																									v816 = ld_u32(base_on(&v810, 0u64.wrapping_add((v162 as u64))), ix_on(v810, v813), 1);
																									v819 = and_r(v808, ceq_r(v816, v751));
																									v820 = and_r(v804, v819);
																									v821 = bsl_r(v820, v766, v767);
																									v822 = bic_r(v804, v149);
																									v823 = any(&v822);
																									if v823 {
																										v827 = bsl_r(v822, add_r(v766, splat(1u32 as u32)), v766);
																										(v765, v766, v767) = (v822, v827, v821);
																										continue 'l125;
																									} else {
																										v770 = v821;
																										break 'b133;
																									}
																								} else {
																									v770 = v767;
																									break 'b133;
																								}
																							} else {
																								v770 = v767;
																								break 'b133;
																							}
																						}
																						'b138: {
																							v771 = add_r(v706, splat(44u32 as u32));
																							{ let i = words1(v771); stj_u32(v745, v770, |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v775 = ceq_r(v770, splat(4294967295u32 as u32));
																							v776 = ceq_r(v734, splat(0u32 as u32));
																							v778 = and_r(v775, v776);
																							v779 = and_r(v745, v778);
																							v781 = bsl_r(v779, add_r(v685, splat(1u32 as u32)), v685);
																							v782 = add_r(v706, splat(28u32 as u32));
																							v784 = add64(splat64(v162 as u64), cat_w(v782, R([vdupq_n_u32(0); 1])));
																							v785 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v745, v782), 1);
																							v787 = cgt_r(v785, v686);
																							v788 = and_r(v745, v787);
																							v789 = ld_u32(base_on(&v788, 0u64.wrapping_add((v162 as u64))), ix_on(v788, v782), 1);
																							v790 = bsl_r(v788, v789, v686);
																							v791 = (words1(v706)[first(&v745) & 7] as u32);
																							v792 = i4303372a4970c113(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v745, v162, v791);
																							v794 = bsl_r(v745, add_r(v687, splat(v792 as u32)), v687);
																							v795 = v776;
																							v796 = and_r(v745, v795);
																							v797 = bic_r(v745, v795);
																							v798 = any(&v796);
																							if v798 {
																								v831 = bsl_r(v796, add_r(v688, splat(1u32 as u32)), v688);
																								v833 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v688));
																								{ let i = words1(v833); stj_u32(v796, v701, |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v839 = v831;
																								break 'b138;
																							} else {
																								v839 = v688;
																								break 'b138;
																							}
																						}
																						'b143: {
																							v840 = any(&v797);
																							if v840 {
																								'b144: {
																									v843 = ceq_r(v734, splat(1u32 as u32));
																									v844 = and_r(v797, v843);
																									v845 = bic_r(v797, v843);
																									v846 = any(&v844);
																									if v846 {
																										v855 = bsl_r(v844, add_r(v689, splat(1u32 as u32)), v689);
																										v857 = add_r(v569, mul_r(splat(4u32 as u32), v689));
																										{ let i = words1(v857); stj_u32(v844, v701, |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v863 = v855;
																										break 'b144;
																									} else {
																										v863 = v689;
																										break 'b144;
																									}
																								}
																								v864 = any(&v845);
																								if v864 {
																									'b157: {
																										v866 = ceq_r(v734, splat(2u32 as u32));
																										v867 = v866;
																										v868 = and_r(v845, v867);
																										v869 = any(&v868);
																										if v869 {
																											'b162: {
																												v872 = add_r(v711, splat(4u32 as u32));
																												v875 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v868, v872), 1);
																												v876 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v868, v748), 1);
																												v877 = ceq_r(v875, v876);
																												v878 = v877;
																												v879 = bic_r(v868, v878);
																												v880 = any(&v879);
																												if v880 {
																													v889 = (words1(v875)[first(&v879) & 7] as u32);
																													v890 = (words1(v876)[first(&v879) & 7] as u32);
																													v891 = i9e288604b9e80f48(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v879, v162, v163, v165, v889, v890);
																													v892 = bsl_r(v879, splat(if v891 { u32::MAX } else { 0 }), v877);
																													v895 = v892;
																													break 'b162;
																												} else {
																													v895 = v877;
																													break 'b162;
																												}
																											}
																											v896 = bsl_r(v868, v895, v866);
																											v883 = v896;
																											break 'b157;
																										} else {
																											v883 = v866;
																											break 'b157;
																										}
																									}
																									'b165: {
																										v884 = v883;
																										v885 = and_r(v845, v884);
																										v886 = bic_r(v845, v884);
																										v887 = any(&v885);
																										if v887 {
																											v899 = bsl_r(v885, add_r(v690, splat(1u32 as u32)), v690);
																											v901 = add_r(v571, mul_r(splat(4u32 as u32), v690));
																											{ let i = words1(v901); stj_u32(v885, v701, |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v907 = v899;
																											break 'b165;
																										} else {
																											v907 = v690;
																											break 'b165;
																										}
																									}
																									v908 = any(&v886);
																									if v908 {
																										'b170: {
																											v910 = and_r(v886, v867);
																											v911 = bic_r(v886, v867);
																											v912 = any(&v910);
																											if v912 {
																												v916 = bsl_r(v910, add_r(v691, splat(1u32 as u32)), v691);
																												v918 = add_r(v571, mul_r(splat(4u32 as u32), v691));
																												{ let i = words1(v918); stj_u32(v910, v701, |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v924 = v916;
																												break 'b170;
																											} else {
																												v924 = v691;
																												break 'b170;
																											}
																										}
																										v925 = any(&v911);
																										if v925 {
																											v928 = bsl_r(v911, add_r(v692, splat(1u32 as u32)), v692);
																											v930 = add_r(v573, mul_r(splat(4u32 as u32), v692));
																											{ let i = words1(v930); stj_u32(v911, v701, |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v849, v850, v851, v852) = (v863, v907, v924, v928);
																											break 'b143;
																										} else {
																											(v849, v850, v851, v852) = (v863, v907, v924, v692);
																											break 'b143;
																										}
																									} else {
																										(v849, v850, v851, v852) = (v863, v907, v691, v692);
																										break 'b143;
																									}
																								} else {
																									(v849, v850, v851, v852) = (v863, v690, v691, v692);
																									break 'b143;
																								}
																							} else {
																								(v849, v850, v851, v852) = (v689, v690, v691, v692);
																								break 'b143;
																							}
																						}
																						(v936, v937, v938) = (v745, splat(0u32 as u32), v711);
																						'l145: loop {
																							'b154: {
																								v939 = any(&v936);
																								if v939 {
																									v944 = clt_r(v937, v710);
																									v945 = and_r(v936, v944);
																									v946 = any(&v945);
																									if v946 {
																										v949 = add_r(v938, splat(8u32 as u32));
																										v952 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v945, v949), 1);
																										v957 = bsl_r(v945, add_r(v938, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v952)))), v938);
																										v958 = bic_r(v945, v149);
																										v959 = any(&v958);
																										if v959 {
																											v963 = bsl_r(v958, add_r(v937, splat(1u32 as u32)), v937);
																											(v936, v937, v938) = (v958, v963, v957);
																											continue 'l145;
																										} else {
																											v941 = v957;
																											break 'b154;
																										}
																									} else {
																										v941 = v938;
																										break 'b154;
																									}
																								} else {
																									v941 = v938;
																									break 'b154;
																								}
																							}
																							if v669 {
																								v966 = add_r(v941, splat(12u32 as u32));
																								v968 = add64(splat64(v162 as u64), cat_w(v966, R([vdupq_n_u32(0); 1])));
																								v969 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v745, v966), 1);
																								{ let i = words1(v966); stj_u32(v745, orr_r(v969, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v754, v755, v756, v757, v758, v759, v760, v761) = (v781, v790, v794, v839, v849, v850, v851, v852);
																								break 'b126;
																							} else {
																								(v754, v755, v756, v757, v758, v759, v760, v761) = (v781, v790, v794, v839, v849, v850, v851, v852);
																								break 'b126;
																							}
																						}
																					}
																				} else {
																					(v754, v755, v756, v757, v758, v759, v760, v761) = (v685, v686, v687, v688, v689, v690, v691, v692);
																					break 'b126;
																				}
																			}
																			v762 = bic_r(v697, v149);
																			v763 = any(&v762);
																			if v763 {
																				v975 = bsl_r(v762, add_r(v684, splat(1u32 as u32)), v684);
																				(v683, v684, v685, v686, v687, v688, v689, v690, v691, v692) = (v762, v975, v754, v755, v756, v757, v758, v759, v760, v761);
																				continue 'l104;
																			} else {
																				(v672, v673, v674, v675, v676, v677, v678, v679) = (v754, v755, v756, v757, v758, v759, v760, v761);
																				break 'b105;
																			}
																		} else {
																			(v672, v673, v674, v675, v676, v677, v678, v679) = (v685, v686, v687, v688, v689, v690, v691, v692);
																			break 'b105;
																		}
																	} else {
																		(v672, v673, v674, v675, v676, v677, v678, v679) = (v685, v686, v687, v688, v689, v690, v691, v692);
																		break 'b105;
																	}
																}
															} else {
																(v672, v673, v674, v675, v676, v677, v678, v679) = (v582, v583, v584, v585, v586, v587, v588, v589);
																break 'b105;
															}
														}
														v680 = bic_r(v602, v149);
														v681 = any(&v680);
														if v681 {
															v979 = bsl_r(v680, add_r(v577, splat(1u32 as u32)), v577);
															(v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589) = (v680, v979, v660, v661, v662, v663, v672, v673, v674, v675, v676, v677, v678, v679);
															continue 'l74;
														} else {
															(v592, v593, v594, v595, v596, v597, v598) = (v660, v673, v672, v674, v661, v662, v663);
															break 'b85;
														}
													} else {
														(v592, v593, v594, v595, v596, v597, v598) = (v578, v583, v582, v584, v579, v580, v581);
														break 'b85;
													}
												} else {
													(v592, v593, v594, v595, v596, v597, v598) = (v578, v583, v582, v584, v579, v580, v581);
													break 'b85;
												}
											}
											if v151 {
												'b100: {
													v982 = v162.wrapping_add(476u64);
													v983 = iab20adc8d26e0a41(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v150, v162, v163);
													(((v982 as u64)) as *mut u32).write_unaligned(v983);
													(((v162.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v592)[last(&v150)] as u32));
													(((v162.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v593)[last(&v150)] as u32));
													(((v162.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v396)[last(&v150)] as u32));
													(((v166 as u64)) as *mut u32).write_unaligned(v167);
													(((v162.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v397)[last(&v150)] as u32));
													(((v162.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v569)[last(&v150)] as u32));
													(((v162.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v398)[last(&v150)] as u32));
													(((v162.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v571)[last(&v150)] as u32));
													(((v162.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v400)[last(&v150)] as u32));
													(((v162.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v573)[last(&v150)] as u32));
													(((v162.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v594)[last(&v150)] as u32));
													(((v162.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v399)[last(&v150)] as u32));
													(((v162.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words1(v595)[last(&v150)] as u32));
													v1011 = cne_r(v596, splat(0u32 as u32));
													v1012 = and_r(v150, v1011);
													v1013 = any(&v1012);
													if v1013 {
														(((v162.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v596)[last(&v1012)] as u32));
														(((v162.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v597)[last(&v1012)] as i32));
														(((v162.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v598)[last(&v1012)] as u32));
														break 'b100;
													} else {
														break 'b100;
													}
												}
												v1024 = v112.wrapping_add(412u64);
												v1026 = (((v162.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1024 as u64)) as *mut u32).write_unaligned(v1026.wrapping_sub(320u32));
												v1030 = cne_r(v592, splat(0u32 as u32));
												v1031 = and_r(v150, v1030);
												v1032 = any(&v1031);
												if v1032 {
													v1034 = v112.wrapping_add(360u64);
													(((v1034 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v596))[last(&v1031)] as u32));
													return ;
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

/// `clif_f17_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a4fd6f79a352bb9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = ic8d3e4195c69d8a2(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = i9d8bfc0d70f331c7(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i520b02837de55e6c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `ch_sk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a5208dcafdd21d0(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v12 = lda_u32(add64(a0, splat64(180u64 as u64)), v0);
				v13 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v12, a1);
				v14 = fla((cx.fp as u64).wrapping_add(14080), 80);
				if v9 {
					if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
					v21 = fla((cx.fp as u64).wrapping_add(26112), 80);
					cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v0, 80);
					break 'b6;
				} else {
					ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v5, v13);
					v25 = fla((cx.fp as u64).wrapping_add(26112), 80);
					cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v0, 80);
					break 'b6;
				}
			}
			v28 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v14, a1, splat(2u32 as u32));
			v18 = v28;
			break 'b5;
		} else {
			v16 = ibd57bf154af6778e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a806cc7cd8d984c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i6cc15f4fcc289111(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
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
				v49 = i4b07ed6ae7df64b8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i20173d7e6929ab06(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `runs_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ada35ce63eee765(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v19: u32;
	let mut v23: u32;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v23 = (if true { AtomicU32::from_ptr((v11.wrapping_add((((v19 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v23 == a1.wrapping_add(1u32)));
}

/// `merge_xpasses_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ae70ced6c8a3e30(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i1e155dbdba493605(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `sk_rank_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b18bd191b75a4ab(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v6: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v43: R<1>;
	v6 = k;
	v17 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v6, 0u64, 0u32, a1);
	v18 = a0.wrapping_add(51536u64);
	v20 = v17;
	v22 = lo::<1, 2>(shr64(v20, (56u64 as u32) % 64));
	v24 = orr_r(shl64(v20, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v26, v27, v28) = (v6, v24, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v29 = any(&v26);
			if v29 {
				v49 = eq64(and_r(v27, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v50 = and_r(v26, v49);
				v51 = any(&v50);
				if v51 {
					v55 = bsl_w(v50, shl64(v27, (1u64 as u32) % 64), v27);
					v57 = bsl_r(v50, add_r(v28, splat(1u32 as u32)), v28);
					(v26, v27, v28) = (v50, v55, v57);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v31 = add_r(v28, splat(1u32 as u32));
		v32 = mul_r(v22, splat(32u32 as u32));
		v34 = clt_r(v31, splat(32u32 as u32));
		v35 = bic_r(v6, v34);
		v38 = sub_r(add_r(v32, bsl_r(v35, splat(32u32 as u32), v31)), splat(1u32 as u32));
		v41 = add64(splat64(v18 as u64), mul64(cat_w(v38, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v42 = (a2 as u32);
		v43 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v6, v38), 4);
		{ let i = words1(v38); stj_u32(v6, add_r(v43, splat(v42 as u32)), |j| ((0u64.wrapping_add((v18 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return ;
	}
}

/// `intern_made_hash`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b2f89a74a812183(cx: Cx) {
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
	i912a1e81d413fe14(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `layer_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b6aef79b2012656(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: i64;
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
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, a1.wrapping_sub(v20), a2);
			v36 = splat64(v32 as u64);
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i1ae2e1614b6e5737(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = ic92d1696663c95e0(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i4df6ae8d26dda221(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `change_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b7561f2c76d3e5f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v110: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u64;
	v6 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v6, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v6, v95);
		v97 = bic_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			if ((((v110.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v116 = v64.wrapping_add(4u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v117);
				v120 = (((v67.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v122 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, ((v120 as u32)));
				ice7e62389eb2b8cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v118, v122);
				v124 = (((v116 as u64)) as *const u32).read_unaligned();
				v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v124);
				v126 = (((v50 as u64)) as *const u64).read_unaligned();
				v127 = (((v116 as u64)) as *const u32).read_unaligned();
				v128 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v126, v127);
				v130 = (((v128.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				ib38cae38612c5d8d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v125, v130);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `house_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bbc497e8dbb9e37(cx: Cx) {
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
	i777300d5b22eebc3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

