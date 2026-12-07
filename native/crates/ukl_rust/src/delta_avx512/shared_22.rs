//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_encwords_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i462443486a9ff8a3(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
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
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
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
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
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
				v69 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v61, v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = ie3f976b532ffa564(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4667f93b8adff843(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0) & 15] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = (l64(a2)[first(&v0) & 15] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = if1870fda7050dd44(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v25 = cgt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v0, v25);
			v28 = bsl_r(v26, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v32 = v28;
			break 'b3;
		} else {
			v30 = ib93c1591f0fad4d0(cx, fp.wrapping_add(0), v0, v7, v11, v16, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `uglycl_gate_run_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i466d92f786c8895d(cx: Cx) {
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
	i0477c7dc339ca996(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `member_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i467d30f9014f38d9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: i64, a3: u32) -> bool {
	let mut v0: R<1>;
	let mut v8: bool;
	let mut v10: i32;
	let mut v12: i32;
	let mut v17: i32;
	let mut v14: bool;
	let mut v15: i32;
	'b3: {
		v0 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		if v8 {
			v10 = ice167520b1c1bc0e(cx, fp.wrapping_add(6144), v0, a0, a1, a3);
			v12 = (((v10 < (0i64 as i32))) as i32);
			v17 = v12;
			break 'b3;
		} else {
			v14 = ieac51729e795f9c6(cx, fp.wrapping_add(6144), v0, a0, a2, a3);
			v15 = (v14 as i32);
			v17 = v15;
			break 'b3;
		}
	}
	return ((v17 != 0));
}

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46855362e4159c32(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64, a4: u32) -> bool {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v13: bool;
	let mut v15: u32;
	let mut v16: bool;
	let mut v22: bool;
	let mut v27: i64;
	let mut v25: i64;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v33: u64;
	let mut v34: u64;
	let mut v38: u32;
	let mut v39: bool;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v53: bool;
	let mut v54: R<1>;
	let mut v55: bool;
	'b3: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v15 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v16 = ice05e868449b0571(cx, fp.wrapping_add(15360), v3, a3, a4);
		if ((!v16)) {
			v22 = false;
			break 'b3;
		} else {
			'b6: {
				if ((v15 == 4294967295u32)) {
					v27 = (0i64 as i64);
					break 'b6;
				} else {
					v25 = ib9834cd95bba65e3(cx, fp.wrapping_add(18944), v3, a3, a4, v15);
					v27 = v25;
					break 'b6;
				}
			}
			'b10: {
				if ((a1 != a2)) {
					(v30, v31, v32) = (a1, v9, v13);
					'l9: loop {
						'b13: {
							v33 = (fp as u64).wrapping_add(9472);
							v34 = (fp as u64).wrapping_add(24064);
							ib53f3e6dc353d263(cx, fp.wrapping_add(15360), v3, a0, v30, v33.wrapping_sub(v34));
							v38 = (((v33.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
							v39 = i467d30f9014f38d9(cx, fp.wrapping_add(15360), v3, v33, a3, v27, a4);
							if v39 {
								v48 = orr_r(v31, v3);
								(v51, v52, v53) = (v48, v30, false);
								break 'b13;
							} else {
								(v51, v52, v53) = (v31, v38, v32);
								break 'b13;
							}
						}
						v54 = bic_r(v3, v51);
						v55 = any(&v54);
						if v55 {
							if ((v52 != a2)) {
								(v30, v31, v32) = (v52, v51, v53);
								continue 'l9;
							} else {
								(v41, v42) = (v51, v53);
								break 'b10;
							}
						} else {
							(v41, v42) = (v51, v53);
							break 'b10;
						}
					}
				} else {
					(v41, v42) = (v9, v13);
					break 'b10;
				}
			}
			v43 = bic_r(v3, v41);
			v44 = if any(&v43) { true } else { v42 };
			v22 = v44;
			break 'b3;
		}
	}
	return v22;
}

/// `merge_encplan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46bcca37b6560eb5(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: u64;
	let mut v111: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v137: u64;
	let mut v138: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(73728);
	ic086693179f2f1dc(cx, fp.wrapping_add(56832), v6, v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7936), 176);
	v54 = (l64(v53)[first(&v6) & 15] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = if762121b01fc084b(cx, fp.wrapping_add(56832), v6, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = id2ad57e00e046617(cx, fp.wrapping_add(56832), v6, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v47) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v6, v97);
			v99 = bic_r(v6, v98);
			v100 = any(&v99);
			if v100 {
				v103 = cne_r(v90, splat(0u32 as u32));
				v104 = and_r(v99, v103);
				v105 = orr_r(v98, v104);
				v106 = bic_r(v99, v105);
				v107 = any(&v106);
				if v107 {
					v110 = (fp as u64).wrapping_add(19968);
					v111 = (fp as u64).wrapping_add(76800);
					i4d5034dab9246b1a(cx, fp.wrapping_add(56832), v106, v49, v64, v67, false, v110.wrapping_sub(v111));
					v115 = (((v110.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v116 = v64.wrapping_add(4u64);
					v117 = (((v116 as u64)) as *const u32).read_unaligned();
					v118 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v106, v49, v117);
					v119 = (fp as u64).wrapping_add(33792);
					v120 = (fp as u64).wrapping_add(59904);
					i46e847efe76c9464(cx, fp.wrapping_add(56832), v106, v118, v115, v119.wrapping_sub(v120));
					v123 = (((v116 as u64)) as *const u32).read_unaligned();
					v124 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v106, v49, v123);
					v126 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v127 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v106, v49, v126);
					v128 = (fp as u64).wrapping_add(56832);
					core::ptr::copy((v119 as u64) as *const u8, (v128 as u64) as *mut u8, 64);
					v130 = (((v128 as u64)) as *const u64).read_unaligned();
					v132 = (((v130.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v133 = (fp as u64).wrapping_add(38144);
					v134 = (fp as u64).wrapping_add(82944);
					id775736b67063a49(cx, fp.wrapping_add(56832), v106, v127, v110, v132, v133.wrapping_sub(v134));
					v137 = (fp as u64).wrapping_add(44800);
					v138 = (fp as u64).wrapping_add(89088);
					i3cd749e3132a98ef(cx, fp.wrapping_add(56832), v106, v110, v119, v124, v133, v137.wrapping_sub(v138));
					i5d71bb7b3fe76238(cx, fp.wrapping_add(56832), v106, v137, v124, v75);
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

/// `clif_t_hop`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46dc1d54174799ea(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v8: u32;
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
	v7 = add_r(splat(a3 as u32), a4);
	v8 = a3.wrapping_add(1u32);
	v10 = clt_r(v7, splat(v8 as u32));
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, splat(v8 as u32));
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, splat(v8 as u32));
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, splat(v8 as u32));
}

/// `consolidate_sort`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46df5d0c033a3cbd(cx: Cx) {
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
	ia689931bec9e6a65(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `work_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46e847efe76c9464(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v1: R<1>;
	let mut v24: u32;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	v1 = k;
	v24 = (!63u32);
	v27 = a0.wrapping_add(((((623u32 & v24)) as u64)));
	v30 = a1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	v31 = 4u32.wrapping_mul(a1);
	v34 = (64u32.wrapping_add(v31).wrapping_add(63u32) & v24);
	v37 = (v34.wrapping_add(v31).wrapping_add(63u32) & v24);
	v40 = (v37.wrapping_add(v31).wrapping_add(63u32) & v24);
	v42 = 4u32.wrapping_mul(v30.wrapping_add(1u32));
	v45 = (v40.wrapping_add(v42).wrapping_add(63u32) & v24);
	v48 = (v45.wrapping_add(v42).wrapping_add(63u32) & v24);
	v51 = (v48.wrapping_add(v31).wrapping_add(63u32) & v24);
	v54 = (v51.wrapping_add(v31).wrapping_add(63u32) & v24);
	v57 = (v54.wrapping_add(v31).wrapping_add(63u32) & v24);
	v59 = 4u32.wrapping_mul(a1.wrapping_add(1u32));
	v62 = (v57.wrapping_add(v59).wrapping_add(63u32) & v24);
	v65 = (v62.wrapping_add(v31).wrapping_add(63u32) & v24);
	v68 = (v65.wrapping_add(v59).wrapping_add(63u32) & v24);
	v69 = (fp as u64).wrapping_add(3072);
	v70 = a2.wrapping_add(v69);
	(((v70.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v27);
	(((v70.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v70.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v30);
	(((v70.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(64u32);
	(((v70.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v34);
	(((v70.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v37);
	(((v70.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(v40);
	(((v70.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v45);
	(((v70.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(v48);
	(((v70.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v51);
	(((v70.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v54);
	(((v70.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v57);
	(((v70.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v62);
	(((v70.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v65);
	(((v70.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v68);
	return ;
}

/// `i128_sub`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i470905e4ec0d3ddc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: i64;
	let mut v13: i64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v26: u64;
	let mut v27: u64;
	'b3: {
		v0 = k;
		v8 = (((a0 as u64)) as *const u64).read_unaligned();
		v9 = (((a1 as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v14 = v8.wrapping_sub(v9);
		v15 = (v11 as u64);
		v17 = v15.wrapping_sub(((v13 as u64)));
		if ((v8 < v9)) {
			v22 = 1u32;
			break 'b3;
		} else {
			v22 = 0u32;
			break 'b3;
		}
	}
	v25 = (v17.wrapping_sub(((v22 as u64))) as i64);
	v26 = (fp as u64).wrapping_add(1536);
	v27 = a2.wrapping_add(v26);
	(((v27.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v14);
	(((v27.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v25);
	return ;
}

/// `clif_f17_length`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i470bc82bf665c3bf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: u32;
	v1 = k;
	v8 = icb54d0dec0cf0364(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3);
	v10 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = ibce73014d3c74c9a(cx, fp.wrapping_add(2048), v1, a0, a1, a2, v10, ((v8 as u32)), 2u32, 3u32, a3);
	return v12;
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i472fed44f170ae1a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v13: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v135: u32;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v156: u32;
	let mut v163: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v196: u32;
	let mut v184: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v207: u32;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: u32;
	let mut v192: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v212: u32;
	let mut v213: u32;
	let mut v218: u64;
	let mut v219: bool;
	let mut v228: u64;
	let mut v229: bool;
	let mut v236: u32;
	let mut v237: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v249: R<1>;
	let mut v250: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v264: u64;
	let mut v265: u32;
	let mut v272: u32;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v282: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v327: u64;
	let mut v328: R<2>;
	let mut v329: u64;
	let mut v290: u32;
	let mut v296: u64;
	let mut v301: R<1>;
	let mut v303: u32;
	let mut v309: u64;
	let mut v314: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v316: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(41984);
	ic086693179f2f1dc(cx, fp.wrapping_add(25088), v13, v63.wrapping_sub(v64));
	v67 = fla((fp as u64).wrapping_add(7936), 176);
	v68 = (l64(v67)[first(&v13) & 15] as u64);
	core::ptr::copy((v68 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v70 = if762121b01fc084b(cx, fp.wrapping_add(25088), v13, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = id2ad57e00e046617(cx, fp.wrapping_add(25088), v13, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v61) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v13, v111);
			v113 = bic_r(v13, v112);
			v114 = any(&v113);
			if v114 {
				v117 = cne_r(v104, splat(0u32 as u32));
				v118 = and_r(v113, v117);
				v119 = orr_r(v112, v118);
				v120 = bic_r(v113, v119);
				v121 = any(&v120);
				if v121 {
					v125 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v126 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v120, v63, v125);
					v128 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v129 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v120, v63, v128);
					v131 = (((v129.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v133 = (((v126.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v134 = 4u32.wrapping_add(v133);
					v135 = (((v81 as u64)) as *const u32).read_unaligned();
					(v138, v139, v140, v141, v142) = (v120, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v143 = any(&v138);
							if v143 {
								v150 = splat(if ((v139 < v131)) { u32::MAX } else { 0 });
								v151 = and_r(v138, v150);
								v152 = any(&v151);
								if v152 {
									'b24: {
										v156 = (((v129.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v163 = (((v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v156.wrapping_mul(v139).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v166 = splat(if ((v163.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
										v167 = and_r(v151, v166);
										v168 = bic_r(v151, v167);
										v169 = bic_r(v168, v119);
										v170 = any(&v169);
										if v170 {
											v173 = i4cb16c497be59a5a(cx, fp.wrapping_add(25088), v169, v126, v129, v139, v135);
											if v173 {
												v184 = bsl_r(v169, add_r(v140, splat(((v163 & 268435455u32)) as u32)), v140);
												(v176, v177, v178) = (v184, v141, v142);
												break 'b24;
											} else {
												v188 = bsl_r(v169, add_r(v141, splat(((v163 & 268435455u32)) as u32)), v141);
												v190 = bsl_r(v169, add_r(v142, splat(1u32 as u32)), v142);
												(v176, v177, v178) = (v140, v188, v190);
												break 'b24;
											}
										} else {
											(v176, v177, v178) = (v140, v141, v142);
											break 'b24;
										}
									}
									v179 = bic_r(v151, v119);
									v180 = any(&v179);
									if v180 {
										v192 = v139.wrapping_add(1u32);
										(v138, v139, v140, v141, v142) = (v179, v192, v176, v177, v178);
										continue 'l12;
									} else {
										(v145, v146, v147) = (v177, v176, v178);
										break 'b17;
									}
								} else {
									(v145, v146, v147) = (v141, v140, v142);
									break 'b17;
								}
							} else {
								(v145, v146, v147) = (v141, v140, v142);
								break 'b17;
							}
						}
						if v121 {
							'b29: {
								v196 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v196 != 0u32)) {
									v207 = 0u32;
									break 'b29;
								} else {
									v202 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v203 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v120, v63, v202);
									v205 = (((v203.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v207 = v205;
									break 'b29;
								}
							}
							v208 = v78.wrapping_add(28u64);
							v209 = (((v208 as u64)) as *const u32).read_unaligned();
							v210 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v120, v63, v209);
							v212 = (((v210.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v213 = 4u32.wrapping_mul(v134);
							v218 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v207 as u32), v145))), R([vdupq_n_u32(0); 1])))[first(&v120) & 15] as u64);
							v219 = i413b360c1f28e939(cx, fp.wrapping_add(25088), v120, v89, 4u32, v218);
							if ((!v219)) {
								return ;
							} else {
								if v121 {
									v228 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v212 as u32), v146))), R([vdupq_n_u32(0); 1])))[first(&v120) & 15] as u64);
									v229 = i413b360c1f28e939(cx, fp.wrapping_add(25088), v120, v89, 7u32, v228);
									if ((!v229)) {
										return ;
									} else {
										if v121 {
											v236 = (((v78.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v237 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v120, v63, v236);
											i4f1a9dd10109769c(cx, fp.wrapping_add(25088), v120, v126, v129, v237, v131, v135, 2u32);
											v240 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v241 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v120, v63, v240);
											v242 = (((v208 as u64)) as *const u32).read_unaligned();
											v243 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v120, v63, v242);
											v245 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v246 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v120, v63, v245);
											(v249, v250, v251, v252) = (v120, 0u32, splat(v212 as u32), splat(v207 as u32));
											'l38: loop {
												'b43: {
													v253 = any(&v249);
													if v253 {
														v259 = splat(if ((v250 < v131)) { u32::MAX } else { 0 });
														v260 = and_r(v249, v259);
														v261 = any(&v260);
														if v261 {
															'b50: {
																v264 = v129.wrapping_add(324u64);
																v265 = (((v264 as u64)) as *const u32).read_unaligned();
																v272 = (((v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v265.wrapping_mul(v250).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v275 = splat(if ((v272.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
																v276 = and_r(v260, v275);
																v277 = bic_r(v260, v276);
																v278 = bic_r(v277, v119);
																v279 = any(&v278);
																if v279 {
																	v282 = i4cb16c497be59a5a(cx, fp.wrapping_add(25088), v278, v126, v129, v250, v135);
																	if v282 {
																		v290 = (((v264 as u64)) as *const u32).read_unaligned();
																		v296 = v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v290.wrapping_mul(v250).wrapping_add(3u32))) as u64)));
																		(((v296 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(536870912u32 as u32), v251))[last(&v278)] as u32));
																		v301 = bsl_r(v278, add_r(v251, splat(((v272 & 268435455u32)) as u32)), v251);
																		(v285, v286) = (v301, v252);
																		break 'b50;
																	} else {
																		v303 = (((v264 as u64)) as *const u32).read_unaligned();
																		v309 = v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v303.wrapping_mul(v250).wrapping_add(3u32))) as u64)));
																		(((v309 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(536870912u32 as u32), v252))[last(&v278)] as u32));
																		v314 = bsl_r(v278, add_r(v252, splat(((v272 & 268435455u32)) as u32)), v252);
																		(v285, v286) = (v251, v314);
																		break 'b50;
																	}
																} else {
																	(v285, v286) = (v251, v252);
																	break 'b50;
																}
															}
															v287 = bic_r(v260, v119);
															v288 = any(&v287);
															if v288 {
																v316 = v250.wrapping_add(1u32);
																(v249, v250, v251, v252) = (v287, v316, v285, v286);
																continue 'l38;
															} else {
																(v255, v256) = (v286, v285);
																break 'b43;
															}
														} else {
															(v255, v256) = (v252, v251);
															break 'b43;
														}
													} else {
														(v255, v256) = (v252, v251);
														break 'b43;
													}
												}
												if v121 {
													(((v241.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v255)[last(&v120)] as u32));
													(((v241.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v134);
													(((v243.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v256)[last(&v120)] as u32));
													(((v243.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v134);
													v327 = v246.wrapping_add(336u64);
													v328 = cat_w(v147, R([vdupq_n_u32(0); 1]));
													v329 = (((v327 as u64)) as *const u64).read_unaligned();
													(((v327 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v329 as u64), v328))[last(&v120)] as u64));
													return ;
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								} else {
									return ;
								}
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

/// `wv_head_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i473b2e2fb53a82e0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v20: i64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v66: R<2>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u32;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v92: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v20 = 0i64;
		v25 = (((a5.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v26 = a6.wrapping_add(324u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		v31 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v27 as u32), a7), splat(0u32 as u32))));
		v34 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v2, v31), 1);
		v36 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v38 = add_r(splat(v36 as u32), mul_r(splat(4u32 as u32), v34));
		v41 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v38), 1);
		v42 = add_r(v41, splat(20u32 as u32));
		v45 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v42), 1);
		v47 = cne_r(v45, splat(0u32 as u32));
		v48 = and_r(v2, v47);
		v49 = any(&v48);
		if v49 {
			v51 = (fp as u64).wrapping_add(38912);
			v52 = (fp as u64).wrapping_add(76288);
			i2470114e5faf3696(cx, fp.wrapping_add(57344), v48, a0, a1, a4, a6, a5, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v51.wrapping_sub(v52));
			v55 = fla((fp as u64).wrapping_add(38912), 280);
			v56 = (l64(v55)[first(&v48) & 15] as u64);
			core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 280);
			v58 = (fp as u64).wrapping_add(48128);
			v60 = (fp as u64).wrapping_add(9472);
			core::ptr::copy((v51 as u64) as *const u8, (v60 as u64) as *mut u8, 280);
			v66 = i9a8195e367761452(cx, fp.wrapping_add(30720), v48, v60, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			(v69, v70) = (v48, v66);
			break 'b3;
		} else {
			(v69, v70) = (v14, splat64(v20 as u64));
			break 'b3;
		}
	}
	'b6: {
		v71 = bic_r(v2, v69);
		v72 = any(&v71);
		if v72 {
			v74 = (((v26 as u64)) as *const u32).read_unaligned();
			v78 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v74 as u32), a7), splat(1u32 as u32))));
			v81 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v71, v78), 1);
			v82 = fla((fp as u64).wrapping_add(18688), 176);
			v83 = fla((fp as u64).wrapping_add(24320), 176);
			v84 = (fp as u64).wrapping_add(24320);
			v85 = (fp as u64).wrapping_add(48640);
			i045b1a405b14236f(cx, fp.wrapping_add(30720), v71, a0, a2, v81, a3, v25, v84.wrapping_sub(v85));
			cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(24320), &v71, 176);
			v92 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v81), splat(0u32 as u32))));
			v95 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v71, v92), 1);
			v96 = v95;
			v101 = i0e95a37eb25be75f(cx, fp.wrapping_add(30720), v71, splat64(a1 as u64), v82, v96, splat64(a6 as u64), a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			v102 = bsl_w(v71, v101, v70);
			v105 = v102;
			break 'b6;
		} else {
			v105 = v70;
			break 'b6;
		}
	}
	return v105;
}

/// `runs_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i476f27173f0471bc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> bool {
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

/// `delta_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i476f61c3e29224d2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v10: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v23: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	v6 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = 0u32;
	(v16, v17, v18, v19, v20) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v16);
			if v21 {
				v27 = cne_r(v17, splat(4294967295u32 as u32));
				v28 = and_r(v16, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = i67af165203c5a94a(cx, fp.wrapping_add(7168), v28, a0, v17);
						v34 = lda_u32(add64(v32, splat64(328u64 as u64)), v28);
						v37 = ceq_r(ceq_r(v34, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 1]));
						v38 = and_r(v28, v37);
						v39 = any(&v38);
						if v39 {
							v42 = ib3620f85b849fb06(cx, fp.wrapping_add(7168), v38, v32);
							v44 = bsl_r(v38, add_r(v18, v42), v19);
							v45 = orr_r(v20, v38);
							(v48, v49) = (v45, v44);
							break 'b9;
						} else {
							(v48, v49) = (v20, v19);
							break 'b9;
						}
					}
					v50 = bic_r(v28, v48);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(add64(v32, splat64(336u64 as u64)), v50);
						v56 = lda_u32(add64(v32, splat64(332u64 as u64)), v50);
						v58 = clt_r(v54, v56);
						v59 = bic_r(v50, v58);
						v62 = bsl_r(v50, add_r(v18, bsl_r(v59, v56, v54)), v18);
						v64 = lda_u32(add64(v32, splat64(64u64 as u64)), v50);
						v65 = ceq_r(v64, splat(809911634u32 as u32));
						v66 = v65;
						v67 = and_r(v50, v66);
						v69 = lda_u32(add64(v32, splat64(68u64 as u64)), v67);
						v72 = and_r(v65, cgt_r(v69, splat(0u32 as u32)));
						v73 = and_r(v50, v72);
						v74 = bic_r(v50, v72);
						v76 = lda_u32(add64(v32, splat64(72u64 as u64)), v73);
						v78 = bsl_r(v50, bsl_r(v74, splat(4294967295u32 as u32), v76), v17);
						(v16, v17, v18, v19, v20) = (v50, v78, v62, v49, v48);
						continue 'l1;
					} else {
						(v16, v17, v18, v19, v20) = (v50, v17, v18, v49, v48);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v23 = bic_r(v6, v20);
		return bsl_r(v23, v18, v19);
	}
}

/// `change_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47817df741f95c1f(cx: Cx) {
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
	icc0ed80346d33719(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ukl_tg_reduce64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47f73971ddf85958(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: R<2>, a2: R<1>, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v41: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: u32;
	let mut v66: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v85: u32;
	let mut v87: u64;
	let mut v89: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v111: u64;
	let mut v96: u32;
	let mut v101: u32;
	let mut v103: u64;
	let mut v107: u32;
	let mut v109: u64;
	let mut v116: u64;
	let mut v123: u64;
	let mut v118: i64;
	let mut v120: bool;
	let mut v131: u32;
	v3 = k;
	v14 = and_r(a2, splat(15));
	v15 = R([{ let r = 0usize; vshlq_u32(a2.0[r], vdupq_n_s32(-4)) }]);
	v16 = a3.checked_div(16u32).unwrap_or(0);
	(v18, v19) = (a1, 1u32);
	'l1: loop {
		'b4: {
			v20 = lo::<1, 2>(v18);
			v21 = (v19 & 15u32);
			v22 = { let (_d, _v, _k) = ((v21) as u32, v20, v3); match _d { 1 => and_r(R([{ let r = 0usize; vshuf_xor1_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor1_u32(_v.0[r]) }])), 2 => and_r(R([{ let r = 0usize; vshuf_xor2_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor2_u32(_v.0[r]) }])), 4 => and_r(R([{ let r = 0usize; vshuf_xor4_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor4_u32(_v.0[r]) }])), 8 => and_r(R([{ let r = 0usize; vshuf_xor8_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor8_u32(_v.0[r]) }])), _ => { let v = words1(_v); let b = bits(&_k); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = { let s = ((j as u32 ^ _d) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) } } };
			v25 = { let (_d, _v, _k) = ((v21) as u32, (lo::<1, 2>(shr64(v18, (32u64 as u32) % 64))), v3); match _d { 1 => and_r(R([{ let r = 0usize; vshuf_xor1_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor1_u32(_v.0[r]) }])), 2 => and_r(R([{ let r = 0usize; vshuf_xor2_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor2_u32(_v.0[r]) }])), 4 => and_r(R([{ let r = 0usize; vshuf_xor4_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor4_u32(_v.0[r]) }])), 8 => and_r(R([{ let r = 0usize; vshuf_xor8_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor8_u32(_v.0[r]) }])), _ => { let v = words1(_v); let b = bits(&_k); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = { let s = ((j as u32 ^ _d) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) } } };
			v27 = shl64(cat_w(v25, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
			v29 = orr_r(v27, cat_w(v22, R([vdupq_n_u32(0); 1])));
			v30 = (a0 == 0u32);
			if v30 {
				v34 = add64(v18, v29);
				v41 = v34;
				break 'b4;
			} else {
				v36 = v18;
				v38 = lt64s(v36, v29);
				if ((a0 == 1u32)) {
					v44 = v38;
					v45 = bic_r(v3, v44);
					v46 = bsl_w(v45, v29, v18);
					v41 = v46;
					break 'b4;
				} else {
					v48 = v38;
					v49 = bic_r(v3, v48);
					v50 = bsl_w(v49, v18, v29);
					v41 = v50;
					break 'b4;
				}
			}
		}
		'b11: {
			v42 = any(&v3);
			if v42 {
				v52 = v19.wrapping_shl(1u32 as u32);
				if v42 {
					if ((v52 < 16u32)) {
						(v18, v19) = (v41, v52);
						continue 'l1;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			} else {
				break 'b11;
			}
		}
		'b16: {
			if ((v16 <= 1u32)) {
				v66 = v41;
				break 'b16;
			} else {
				'b19: {
					v62 = ceq_r(v14, splat(0u32 as u32));
					v63 = and_r(v3, v62);
					v64 = any(&v63);
					if v64 {
						v68 = mul_r(splat(2u32 as u32), v15);
						v71 = add64(splat64(a4 as u64), mul64(cat_w(v68, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						{ let (v, ix, km): (R<1>, R<1>, R<1>) = ((lo::<1, 2>(v41)), v68, v63); for r in 0..1 { scatter_u32((0u64.wrapping_add((a4 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
						v74 = add_r(v68, splat(1u32 as u32));
						v77 = add64(splat64(a4 as u64), mul64(cat_w(v74, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						{ let (v, ix, km): (R<1>, R<1>, R<1>) = ((lo::<1, 2>(shr64(v41, (32u64 as u32) % 64))), v74, v63); for r in 0..1 { scatter_u32((0u64.wrapping_add((a4 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b23: {
					v85 = (((a4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v87 = ((v85 as u64)).wrapping_shl(32u64 as u32);
					v89 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v91 = (v87 | ((v89 as u64)));
					if ((1u32 < v16)) {
						(v94, v95) = (v91, 1u32);
						'l22: loop {
							'b26: {
								v96 = 2u32.wrapping_mul(v95);
								v101 = (((a4.wrapping_add((((v96.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v103 = ((v101 as u64)).wrapping_shl(32u64 as u32);
								v107 = (((a4.wrapping_add((((v96 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v109 = (v103 | ((v107 as u64)));
								if v30 {
									v116 = v94.wrapping_add(v109);
									v123 = v116;
									break 'b26;
								} else {
									v118 = (v94 as i64);
									v120 = (v118 < ((v109 as i64)));
									if ((a0 == 1u32)) {
										if v120 {
											v123 = v94;
											break 'b26;
										} else {
											v123 = v109;
											break 'b26;
										}
									} else {
										if v120 {
											v123 = v109;
											break 'b26;
										} else {
											v123 = v94;
											break 'b26;
										}
									}
								}
							}
							if v42 {
								v131 = v95.wrapping_add(1u32);
								if v42 {
									if ((v131 < v16)) {
										(v94, v95) = (v123, v131);
										continue 'l22;
									} else {
										v111 = v123;
										break 'b23;
									}
								} else {
									v111 = v123;
									break 'b23;
								}
							} else {
								v111 = v123;
								break 'b23;
							}
						}
					} else {
						v111 = v91;
						break 'b23;
					}
				}
				v66 = splat64(v111 as u64);
				break 'b16;
			}
		}
		return v66;
	}
}

/// `text_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47fbb3695130869a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v71: R<1>;
	let mut v72: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: bool;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v108: u32;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v144: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v175: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v153: bool;
	let mut v157: bool;
	let mut v165: bool;
	let mut v161: bool;
	let mut v169: bool;
	let mut v173: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	'b5: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v22 = lda_u32(a1, v5);
		v23 = add64(a0, splat64(12u64 as u64));
		v24 = lda_u32(v23, v5);
		v26 = cge_r(v22, v24);
		v27 = and_r(v5, v26);
		v28 = bic_r(v5, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u64(a0, v28);
				v32 = lda_u32(a1, v28);
				sta_u32(a1, v28, add_r(v32, splat(1u32 as u32)));
				v37 = lda_u8_o(add64(v31, cat_w(v32, R([vdupq_n_u32(0); 1]))), v28);
				v38 = v37;
				v40 = cne_r(lda_u8(add64(a0, splat64(16u64 as u64)), v28), R([vdupq_n_u32(0); 1]));
				v41 = ceq_r(v40, R([vdupq_n_u32(0); 1]));
				v44 = orr_r(v41, cne_r(v38, splat(92u32 as u32)));
				v45 = and_r(v28, v44);
				v46 = any(&v45);
				if v46 {
					v52 = clt_r(v38, splat(128u32 as u32));
					v53 = bic_r(v45, v52);
					v55 = clt_r(v38, splat(224u32 as u32));
					v56 = bic_r(v53, v55);
					v58 = clt_r(v38, splat(240u32 as u32));
					v59 = bic_r(v56, v58);
					v62 = bsl_r(v53, bsl_r(v56, bsl_r(v59, splat(4u32 as u32), splat(3u32 as u32)), splat(2u32 as u32)), splat(1u32 as u32));
					sta_u32(a2, v45, v38);
					(v71, v72) = (v45, 1u32);
					'l6: loop {
						'b14: {
							v73 = any(&v71);
							if v73 {
								v79 = clt_r(splat(v72 as u32), v62);
								v80 = v79;
								v81 = and_r(v71, v80);
								v82 = lda_u32(a1, v81);
								v83 = lda_u32(v23, v81);
								v86 = and_r(v79, clt_r(v82, v83));
								v87 = and_r(v71, v86);
								v88 = any(&v87);
								if v88 {
									v91 = lda_u64(a0, v87);
									v92 = lda_u32(a1, v87);
									sta_u32(a1, v87, add_r(v92, splat(1u32 as u32)));
									v97 = lda_u8(add64(v91, cat_w(v92, R([vdupq_n_u32(0); 1]))), v87);
									v98 = v97;
									v99 = 8u32.wrapping_mul(v72);
									v100 = R([{ let r = 0usize; vshlq_u32(v98.0[r], vdupq_n_s32((((v99 as u32) % 32) as i32))) }]);
									v101 = lda_u32(a2, v87);
									sta_u32(a2, v87, orr_r(v101, v100));
									v104 = bic_r(v87, v27);
									v105 = any(&v104);
									if v105 {
										v108 = v72.wrapping_add(1u32);
										(v71, v72) = (v104, v108);
										continue 'l6;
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
						v75 = bic_r(v45, v27);
						v76 = bsl_r(v75, v62, splat(0u32 as u32));
						v77 = orr_r(v27, v75);
						(v66, v67) = (v77, v76);
						break 'b7;
					}
				} else {
					(v66, v67) = (v27, splat(0u32 as u32));
					break 'b7;
				}
			}
			v68 = bic_r(v28, v66);
			v69 = any(&v68);
			if v69 {
				'b19: {
					v111 = lda_u32(a1, v68);
					v112 = lda_u32(v23, v68);
					v114 = cge_r(v111, v112);
					v115 = and_r(v68, v114);
					v116 = any(&v115);
					if v116 {
						v119 = ie54de1be73d8dd7c(cx, fp.wrapping_add(2560), v115, splat(92u32 as u32), a2);
						v120 = bsl_r(v115, v119, v67);
						v121 = orr_r(v66, v115);
						(v124, v125) = (v121, v120);
						break 'b19;
					} else {
						(v124, v125) = (v66, v67);
						break 'b19;
					}
				}
				v126 = bic_r(v68, v124);
				v127 = any(&v126);
				if v127 {
					v129 = lda_u64(a0, v126);
					v130 = lda_u32(a1, v126);
					sta_u32(a1, v126, add_r(v130, splat(1u32 as u32)));
					v135 = lda_u8_o(add64(v129, cat_w(v130, R([vdupq_n_u32(0); 1]))), v126);
					v136 = v135;
					(v139, v140, v141) = (v126, v126, v125);
					'l22: loop {
						v142 = any(&v139);
						if v142 {
							'b39: {
								'b38: {
									'b36: {
										'b37: {
											'b35: {
												'b34: {
													v144 = (words1(v136)[first(&v139) & 15] as u32);
													v146 = ceq_r(v136, splat(v144 as u32));
													v147 = and_r(v139, v146);
													v148 = bic_r(v139, v147);
													match v144 {
														34u32 => {
															v175 = any(&v147);
															if v175 {
																v183 = ie54de1be73d8dd7c(cx, fp.wrapping_add(2560), v147, splat(34u32 as u32), a2);
																v184 = bsl_r(v147, v183, v141);
																(v151, v152) = (v10, v184);
																break 'b34;
															} else {
																(v139, v140, v141) = (v148, v147, v141);
																continue 'l22;
															}
														}
														92u32 => {
															(v151, v152) = (v147, v141);
															break 'b34;
														}
														110u32 => {
															(v155, v156) = (v147, v141);
															break 'b35;
														}
														114u32 => {
															(v163, v164) = (v147, v141);
															break 'b36;
														}
														116u32 => {
															(v159, v160) = (v147, v141);
															break 'b37;
														}
														117u32 => {
															(v167, v168) = (v147, v141);
															break 'b38;
														}
														_ => {
															(v171, v172) = (v147, v141);
															break 'b39;
														}
													}
												}
												v153 = any(&v151);
												if v153 {
													v187 = ie54de1be73d8dd7c(cx, fp.wrapping_add(2560), v151, splat(92u32 as u32), a2);
													v188 = bsl_r(v151, v187, v152);
													(v155, v156) = (v10, v188);
													break 'b35;
												} else {
													(v139, v140, v141) = (v148, v151, v152);
													continue 'l22;
												}
											}
											v157 = any(&v155);
											if v157 {
												v191 = ie54de1be73d8dd7c(cx, fp.wrapping_add(2560), v155, splat(10u32 as u32), a2);
												v192 = bsl_r(v155, v191, v156);
												(v159, v160) = (v10, v192);
												break 'b37;
											} else {
												(v139, v140, v141) = (v148, v155, v156);
												continue 'l22;
											}
										}
										v161 = any(&v159);
										if v161 {
											v195 = ie54de1be73d8dd7c(cx, fp.wrapping_add(2560), v159, splat(9u32 as u32), a2);
											v196 = bsl_r(v159, v195, v160);
											(v163, v164) = (v10, v196);
											break 'b36;
										} else {
											(v139, v140, v141) = (v148, v159, v160);
											continue 'l22;
										}
									}
									v165 = any(&v163);
									if v165 {
										v199 = ie54de1be73d8dd7c(cx, fp.wrapping_add(2560), v163, splat(13u32 as u32), a2);
										v200 = bsl_r(v163, v199, v164);
										(v167, v168) = (v10, v200);
										break 'b38;
									} else {
										(v139, v140, v141) = (v148, v163, v164);
										continue 'l22;
									}
								}
								v169 = any(&v167);
								if v169 {
									'b54: {
										v203 = i7aff5c5cc83deff5(cx, fp.wrapping_add(2560), v167, a0, a1);
										v205 = ceq_r(v203, splat(4294967295u32 as u32));
										v206 = bic_r(v167, v205);
										v207 = any(&v206);
										if v207 {
											v210 = ie54de1be73d8dd7c(cx, fp.wrapping_add(2560), v206, v203, a2);
											v211 = bsl_r(v206, v210, splat(4294967295u32 as u32));
											v214 = v211;
											break 'b54;
										} else {
											v214 = splat(4294967295u32 as u32);
											break 'b54;
										}
									}
									v215 = bsl_r(v167, v214, v168);
									(v171, v172) = (v10, v215);
									break 'b39;
								} else {
									(v139, v140, v141) = (v148, v167, v168);
									continue 'l22;
								}
							}
							v173 = any(&v171);
							if v173 {
								v217 = lda_u32(a1, v171);
								sta_u32(a1, v171, sub_r(v217, splat(1u32 as u32)));
								v220 = ie54de1be73d8dd7c(cx, fp.wrapping_add(2560), v171, splat(92u32 as u32), a2);
								v221 = bsl_r(v171, v220, v172);
								(v139, v140, v141) = (v148, v10, v221);
								continue 'l22;
							} else {
								(v139, v140, v141) = (v148, v171, v172);
								continue 'l22;
							}
						} else {
							v49 = v141;
							break 'b5;
						}
					}
				} else {
					v49 = v125;
					break 'b5;
				}
			} else {
				v49 = v67;
				break 'b5;
			}
		} else {
			v49 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v49;
}

/// `blob_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47fcdf996b38e6ef(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v9: R<1>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: u64;
	let mut v44: u64;
	let mut v48: u64;
	let mut v49: u64;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v89: bool;
	let mut v100: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v111: R<2>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v122: u32;
	let mut v145: R<1>;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = (l64(a0)[first(&v4) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = (l64(a2)[first(&v4) & 15] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a3)[first(&v4) & 15] as u64);
		v29 = eq64(a3, splat64(v27 as u64));
		v30 = bic_r(v4, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			'b6: {
				v34 = fla((fp as u64).wrapping_add(6400), 368);
				v36 = lda_u64(add64(a2, splat64(0u64 as u64)), v4);
				v37 = any(&v21);
				if v37 {
					v43 = (fp as u64).wrapping_add(37632);
					v44 = (fp as u64).wrapping_add(91136);
					i3b611f36f0ac92ab(cx, fp.wrapping_add(73216), v4, a0, a1, v43.wrapping_sub(v44));
					break 'b6;
				} else {
					v48 = (fp as u64).wrapping_add(37632);
					v49 = (fp as u64).wrapping_add(91136);
					i71e49366a8f72fa2(cx, fp.wrapping_add(73216), v4, v18, a1, v48.wrapping_sub(v49));
					break 'b6;
				}
			}
			v53 = fla((fp as u64).wrapping_add(37936), 368);
			stj_u32(v4, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(37936)).wrapping_add(j as u64 * 368)) as *mut u8);
			v55 = fla((fp as u64).wrapping_add(37912), 368);
			stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(37912)).wrapping_add(j as u64 * 368)) as *mut u8);
			v57 = fla((fp as u64).wrapping_add(37896), 368);
			stj_u64(v4, v36, |j| (((fp as u64).wrapping_add(37896)).wrapping_add(j as u64 * 368)) as *mut u8);
			v59 = fla((fp as u64).wrapping_add(37632), 368);
			v60 = fla((fp as u64).wrapping_add(61440), 4);
			v62 = fla((fp as u64).wrapping_add(18176), 4);
			cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(37632), &v4, 368);
			v65 = ic972d4fdf4d330e0(cx, fp.wrapping_add(31232), v4, v34);
			(v67, v68, v69, v70) = (v4, v65, v9, splat(if v17 { u32::MAX } else { 0 }));
			'l7: loop {
				'b12: {
					v71 = any(&v67);
					if v71 {
						v79 = cne_r(v68, splat(4294967295u32 as u32));
						v80 = and_r(v67, v79);
						v81 = any(&v80);
						if v81 {
							(v86, v87, v88) = (v80, 1u32, splat(if true { u32::MAX } else { 0 }));
							'l13: loop {
								'b18: {
									v89 = any(&v86);
									if v89 {
										'b19: {
											v100 = (v87 < 4u32);
											if v100 {
												v103 = bsl_r(v86, v88, splat(if v100 { u32::MAX } else { 0 }));
												v106 = v103;
												break 'b19;
											} else {
												v106 = splat(if v100 { u32::MAX } else { 0 });
												break 'b19;
											}
										}
										v107 = v106;
										v108 = and_r(v86, v107);
										v109 = any(&v108);
										if v109 {
											v111 = i8f02bbde5cd7cbc5(cx, fp.wrapping_add(31232), v108, a0, a1, v68, splat(v87 as u32));
											v115 = lda_u64(add64(a2, splat64((((v87 as u64)).wrapping_mul(8u64)) as u64)), v108);
											v117 = bsl_r(v108, eq64(v111, v115), v88);
											v118 = bic_r(v108, v69);
											v119 = any(&v118);
											if v119 {
												v122 = v87.wrapping_add(1u32);
												(v86, v87, v88) = (v118, v122, v117);
												continue 'l13;
											} else {
												v91 = v117;
												break 'b18;
											}
										} else {
											v91 = v88;
											break 'b18;
										}
									} else {
										v91 = v88;
										break 'b18;
									}
								}
								'b24: {
									v92 = bic_r(v80, v69);
									v94 = ceq_r(v91, R([vdupq_n_u32(0); 1]));
									v95 = and_r(v92, v94);
									v96 = bic_r(v92, v95);
									v97 = bic_r(v96, v69);
									v98 = any(&v97);
									if v98 {
										v125 = i8f02bbde5cd7cbc5(cx, fp.wrapping_add(31232), v97, a0, a1, v68, splat(4u32 as u32));
										sta_u32(a3, v97, (lo::<1, 2>(v125)));
										v128 = add64(a3, splat64(4u64 as u64));
										v129 = i8f02bbde5cd7cbc5(cx, fp.wrapping_add(31232), v97, a0, a1, v68, splat(5u32 as u32));
										sta_u32(v128, v97, (lo::<1, 2>(v129)));
										v132 = add64(a3, splat64(8u64 as u64));
										v133 = i8f02bbde5cd7cbc5(cx, fp.wrapping_add(31232), v97, a0, a1, v68, splat(6u32 as u32));
										sta_u32(v132, v97, (lo::<1, 2>(v133)));
										v136 = bsl_r(v97, splat(if true { u32::MAX } else { 0 }), v70);
										v137 = orr_r(v69, v97);
										(v140, v141) = (v137, v136);
										break 'b24;
									} else {
										(v140, v141) = (v69, v70);
										break 'b24;
									}
								}
								v142 = bic_r(v80, v140);
								v143 = any(&v142);
								if v143 {
									v145 = ic972d4fdf4d330e0(cx, fp.wrapping_add(31232), v142, v34);
									(v67, v68, v69, v70) = (v142, v145, v140, v141);
									continue 'l7;
								} else {
									(v73, v74) = (v140, v141);
									break 'b12;
								}
							}
						} else {
							(v73, v74) = (v69, v70);
							break 'b12;
						}
					} else {
						(v73, v74) = (v69, v70);
						break 'b12;
					}
				}
				v75 = bic_r(v4, v73);
				v76 = bsl_r(v75, splat(if false { u32::MAX } else { 0 }), v74);
				v41 = v76;
				break 'b5;
			}
		} else {
			v39 = ibd1a1fcf98b9f85f(cx, fp.wrapping_add(0), v4, v18, a1, v22, v27);
			v41 = v39;
			break 'b5;
		}
	}
	return v41;
}

/// `k0_pass_docs_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47feedca14768e8b(cx: Cx) {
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
	i2b1f7ec68431a266(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_encplan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4817150f2ffe6ded(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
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
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: u64;
	let mut v110: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v137: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(73728);
	ic086693179f2f1dc(cx, fp.wrapping_add(56832), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 15] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = if762121b01fc084b(cx, fp.wrapping_add(56832), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = id2ad57e00e046617(cx, fp.wrapping_add(56832), v5, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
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
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v102 = cne_r(v89, splat(0u32 as u32));
				v103 = and_r(v98, v102);
				v104 = orr_r(v97, v103);
				v105 = bic_r(v98, v104);
				v106 = any(&v105);
				if v106 {
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(76800);
					i4d5034dab9246b1a(cx, fp.wrapping_add(56832), v105, v48, v63, v66, true, v109.wrapping_sub(v110));
					v114 = (((v109.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v115 = v63.wrapping_add(4u64);
					v116 = (((v115 as u64)) as *const u32).read_unaligned();
					v117 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v105, v48, v116);
					v118 = (fp as u64).wrapping_add(33792);
					v119 = (fp as u64).wrapping_add(59904);
					i46e847efe76c9464(cx, fp.wrapping_add(56832), v105, v117, v114, v118.wrapping_sub(v119));
					v122 = (((v115 as u64)) as *const u32).read_unaligned();
					v123 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v105, v48, v122);
					v125 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v126 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v105, v48, v125);
					v127 = (fp as u64).wrapping_add(56832);
					core::ptr::copy((v118 as u64) as *const u8, (v127 as u64) as *mut u8, 64);
					v129 = (((v127 as u64)) as *const u64).read_unaligned();
					v131 = (((v129.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v132 = (fp as u64).wrapping_add(38144);
					v133 = (fp as u64).wrapping_add(82944);
					id775736b67063a49(cx, fp.wrapping_add(56832), v105, v126, v109, v131, v132.wrapping_sub(v133));
					v136 = (fp as u64).wrapping_add(44800);
					v137 = (fp as u64).wrapping_add(89088);
					i3cd749e3132a98ef(cx, fp.wrapping_add(56832), v105, v109, v118, v123, v132, v136.wrapping_sub(v137));
					i5d71bb7b3fe76238(cx, fp.wrapping_add(56832), v105, v136, v123, v74);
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

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i486a90b61bace766(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v8: R<1>;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v34: u32;
	let mut v31: u32;
	let mut v37: u32;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v61: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v73: u32;
	let mut v58: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v82: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: bool;
	let mut v83: u32;
	let mut v87: u32;
	'b3: {
		v8 = k;
		v23 = a3.wrapping_shr(3u32 as u32);
		v24 = i4983ff823be52e26(cx, fp.wrapping_add(3584), v8, a0, a1, a2, v23);
		v25 = v23.wrapping_mul(8u32);
		v26 = a3.wrapping_sub(v25);
		if ((v26 == 0u32)) {
			v29 = (v24 as u32);
			v34 = v29;
			break 'b3;
		} else {
			'b8: {
				v31 = ie18e8bd154b0b15b(cx, fp.wrapping_add(3584), v8, a0, a1, a2, 1u32);
				if ((v31 == 1u32)) {
					v37 = id1f6c4404291d42d(cx, fp.wrapping_add(3584), v8, a0, a1, a2, 2u32, v25.wrapping_shr(10u32 as u32));
					v39 = i6f4b73abca4242f9(cx, fp.wrapping_add(5632), v8, a0, v37, ((v25 & 1023u32)), 8u32);
					v40 = (!0u64);
					v44 = v40.wrapping_shr(((7u32.wrapping_sub(v26).wrapping_mul(8u32) as u64)) as u32);
					v46 = (v44 & ((!255u64)));
					v47 = (v39 & v46);
					v48 = (!v47);
					if ((((((((!(((((v48 & 9187201950435737471u64)).wrapping_add(9187201950435737471u64)) | v48)))) & 9259542123273814144u64)) & v46)) == 0u64)) {
						v61 = (v47 & 71777214294589695u64);
						v64 = v61.wrapping_add(((v47.wrapping_shr(8u64 as u32) & 71777214294589695u64)));
						v65 = (v64 & 281470681808895u64);
						v68 = v65.wrapping_add(((v64.wrapping_shr(16u64 as u32) & 281470681808895u64)));
						v69 = (v68 & 4294967295u64);
						v73 = (v24.wrapping_add(v69.wrapping_add(v68.wrapping_shr(32u64 as u32))) as u32);
						v34 = v73;
						break 'b3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b12: {
				v58 = v25.wrapping_add(1u32);
				if ((v58 <= a3)) {
					(v76, v77) = (v58, v24);
					'l11: loop {
						v78 = i53cf981e1c0d4ab3(cx, fp.wrapping_add(3584), v8, a0, a1, a2, 1u32, v76);
						v79 = v77.wrapping_add(v78);
						v80 = any(&v8);
						if v80 {
							v87 = v76.wrapping_add(1u32);
							if v80 {
								if ((v87 <= a3)) {
									(v76, v77) = (v87, v79);
									continue 'l11;
								} else {
									v82 = v79;
									break 'b12;
								}
							} else {
								v82 = v79;
								break 'b12;
							}
						} else {
							v82 = v79;
							break 'b12;
						}
					}
				} else {
					v82 = v24;
					break 'b12;
				}
			}
			v83 = (v82 as u32);
			v34 = v83;
			break 'b3;
		}
	}
	return v34;
}

/// `merge_sort_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4875847e21f1f165(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	let mut v34: u32;
	let mut v36: bool;
	v3 = k;
	v12 = (fp as u64).wrapping_add(7424);
	v13 = (fp as u64).wrapping_add(46592);
	i4d5034dab9246b1a(cx, fp.wrapping_add(26624), v3, a0, a1, a2, false, v12.wrapping_sub(v13));
	v17 = (((v12.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v19 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v20 = a1.wrapping_add(4u64);
	v21 = (((v20 as u64)) as *const u32).read_unaligned();
	v22 = icf4e1a1928d3c175(cx, fp.wrapping_add(26624), v3, a0, v21);
	v23 = (fp as u64).wrapping_add(21248);
	v24 = (fp as u64).wrapping_add(29696);
	i46e847efe76c9464(cx, fp.wrapping_add(26624), v3, v22, v19, v23.wrapping_sub(v24));
	v27 = (((v20 as u64)) as *const u32).read_unaligned();
	v28 = icf4e1a1928d3c175(cx, fp.wrapping_add(26624), v3, a0, v27);
	v29 = i7f77bdf4831f0f9b(cx, fp.wrapping_add(26624), v3, v12, v23, a5);
	v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v32 = icf4e1a1928d3c175(cx, fp.wrapping_add(26624), v3, a0, v31);
	v34 = (((a2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v36 = i4b71e1bf758964bb(cx, fp.wrapping_add(26624), v3, v17, v32, v34, v28.wrapping_add(432u64));
	return v29;
}

