//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie563a2ccff61e560(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v14 = (l64(a0)[first(&v0) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0) & 15] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = (l64(a2)[first(&v0) & 15] as u64);
		v25 = eq64(a2, splat64(v23 as u64));
		v26 = bic_r(v0, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v34 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v38 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(add_r(splat(4u32 as u32), mul_r(splat(a5 as u32), v34)), a4), 1u32);
			v39 = lo::<1, 2>(v38);
			v41 = cne_r(v39, splat(255u32 as u32));
			v42 = bic_r(v0, v41);
			v43 = any(&v42);
			if v43 {
				v49 = i7d132eff407e66f6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v42, a0, a1, a2, a6, a7);
				v50 = bsl_r(v42, v49, v39);
				v47 = v50;
				break 'b5;
			} else {
				v47 = v39;
				break 'b5;
			}
		} else {
			v45 = iab052b3f3eb76406(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, v23, a3, a4, a5, a6, a7);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `perm_span`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie564ac4fb69f97a8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v2: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	'b3: {
		v2 = k;
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = i8b611fdb6faaf0b3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i0ea02c08da40df1b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i0ea02c08da40df1b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = i0ea02c08da40df1b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `change_rows_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie58d1e1a9c96a681(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `xt_full`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5ab5214f6242582(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: u64, a6: u32, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: R<1>) {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v14 = fla((cx.fp as u64).wrapping_add(9984), 288);
	cpy(at((cx.fp as u64).wrapping_add(9984), iota(0), 288), [(a0 as u64); 16], &v0, 176);
	v16 = fla((cx.fp as u64).wrapping_add(10160), 288);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(10160)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(10168), 288);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(10168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(10176), 288);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(10176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(10184), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(10184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), [(a5 as u64); 16], &v0, 56);
	v26 = fla((cx.fp as u64).wrapping_add(10248), 288);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a6 as u32), |j| (((cx.fp as u64).wrapping_add(10248)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(10252), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a7, |j| (((cx.fp as u64).wrapping_add(10252)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(10256), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a8, |j| (((cx.fp as u64).wrapping_add(10256)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(10260), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a9, |j| (((cx.fp as u64).wrapping_add(10260)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(10264), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a10, |j| (((cx.fp as u64).wrapping_add(10264)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(10268), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a11, |j| (((cx.fp as u64).wrapping_add(10268)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(19456), 288);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(9984), &v0, 288);
	return ;
}

/// `k0_relation`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5bcb94567375ef2(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v10 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(((a3 as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v13)] as u32));
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v21, a0, v10);
			(((a2 as u64)) as *mut i64).write_unaligned((l64(v24)[last(&v21)] as i64));
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `drop_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie64565074f0b3fe7(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v83: bool;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v85: R<1>;
	let mut v67: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v209: R<1>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v215: R<1>;
	let mut v217: u64;
	let mut v218: R<1>;
	let mut v242: R<1>;
	'b5: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v20 = (l64(a0)[first(&v3) & 15] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = any(&v23);
		if v24 {
			'b7: {
				if ((0u32 < a1)) {
					v32 = 0u32;
					'l6: loop {
						'b11: {
							v33 = fla((cx.fp as u64).wrapping_add(18944), 8);
							v34 = (v32 as u64);
							v36 = add64(a0, splat64(v34.wrapping_mul(80u64) as u64));
							v37 = fla((cx.fp as u64).wrapping_add(19200), 8);
							v38 = (l64(v36)[first(&v3) & 15] as u64);
							v40 = eq64(v36, splat64(v38 as u64));
							v41 = bic_r(v3, v40);
							v42 = any(&v41);
							if v42 {
								i2decc09ad52d8ebe(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v36, a2);
								v47 = fla((cx.fp as u64).wrapping_add(23552), 8);
								cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
								break 'b11;
							} else {
								i5cca6d7b1ca35a2c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v38, a2);
								v51 = fla((cx.fp as u64).wrapping_add(23552), 8);
								cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
								break 'b11;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19200), &v3, 8);
						v55 = fla((cx.fp as u64).wrapping_add(1536), 260);
						v56 = v34.wrapping_mul(4u64);
						v57 = add64(v55, splat64(v56 as u64));
						v58 = ld_u32(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v3, v58, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add((v56 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
						v60 = fla((cx.fp as u64).wrapping_add(9984), 260);
						v61 = add64(v60, splat64(v56 as u64));
						v62 = fla((cx.fp as u64).wrapping_add(18948), 8);
						v63 = ld_u32(((cx.fp as u64).wrapping_add(18948)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v3, v63, |j| (((cx.fp as u64).wrapping_add(9984).wrapping_add((v56 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
						v65 = any(&v3);
						if v65 {
							v67 = v32.wrapping_add(1u32);
							if v65 {
								if ((v67 < a1)) {
									v32 = v67;
									continue 'l6;
								} else {
									(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
									break 'b7;
								}
							} else {
								(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
								break 'b7;
							}
						} else {
							(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
							break 'b7;
						}
					}
				} else {
					(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
					break 'b7;
				}
			}
			'l7: loop {
				(v80, v81, v82) = (v75, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l10: loop {
					'b18: {
						v83 = any(&v80);
						if v83 {
							v96 = clt_r(v81, splat(a1 as u32));
							v97 = and_r(v80, v96);
							v98 = any(&v97);
							if v98 {
								'b29: {
									v101 = fla((cx.fp as u64).wrapping_add(1536), 260);
									v102 = cat_w(v81, R([vdupq_n_u32(0); 1]));
									v103 = mul64(v102, splat64(4u64 as u64));
									v104 = add64(v101, v103);
									v105 = lda_u32(v104, v97);
									v106 = fla((cx.fp as u64).wrapping_add(9984), 260);
									v108 = lda_u32(add64(v106, v103), v97);
									v109 = clt_r(v105, v108);
									v110 = v109;
									v111 = and_r(v97, v110);
									v112 = any(&v111);
									if v112 {
										'b33: {
											v115 = ceq_r(v82, splat(4294967295u32 as u32));
											v116 = v115;
											v117 = bic_r(v111, v116);
											v118 = any(&v117);
											if v118 {
												v129 = add64(a0, mul64(v102, splat64(80u64 as u64)));
												v130 = lda_u32(v104, v117);
												v131 = cat_w(v82, R([vdupq_n_u32(0); 1]));
												v133 = add64(a0, mul64(v131, splat64(80u64 as u64)));
												v136 = lda_u32(add64(v101, mul64(v131, splat64(4u64 as u64))), v117);
												v137 = iaba1a51d328c658d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v117, v129, v130, v133, v136);
												v138 = bsl_r(v117, v137, v115);
												v141 = v138;
												break 'b33;
											} else {
												v141 = v115;
												break 'b33;
											}
										}
										v142 = bsl_r(v111, v141, v109);
										v121 = v142;
										break 'b29;
									} else {
										v121 = v109;
										break 'b29;
									}
								}
								v122 = v121;
								v123 = and_r(v97, v122);
								v124 = bsl_r(v123, v81, v82);
								v125 = bic_r(v97, v76);
								v126 = any(&v125);
								if v126 {
									v145 = bsl_r(v125, add_r(v81, splat(1u32 as u32)), v81);
									(v80, v81, v82) = (v125, v145, v124);
									continue 'l10;
								} else {
									v85 = v124;
									break 'b18;
								}
							} else {
								v85 = v82;
								break 'b18;
							}
						} else {
							v85 = v82;
							break 'b18;
						}
					}
					'b32: {
						v86 = bic_r(v75, v76);
						v88 = ceq_r(v85, splat(4294967295u32 as u32));
						v89 = and_r(v86, v88);
						v90 = bsl_r(v89, v77, v78);
						v91 = orr_r(v76, v89);
						v92 = bic_r(v86, v91);
						v93 = any(&v92);
						if v93 {
							'b38: {
								v148 = fla((cx.fp as u64).wrapping_add(1536), 260);
								v149 = cat_w(v85, R([vdupq_n_u32(0); 1]));
								v151 = add64(v148, mul64(v149, splat64(4u64 as u64)));
								v152 = lda_u32(v151, v92);
								sta_u32(v151, v92, add_r(v152, splat(1u32 as u32)));
								v156 = add64(a0, mul64(v149, splat64(80u64 as u64)));
								v158 = cne_r(lda_u8(add64(v156, splat64(64u64 as u64)), v92), R([vdupq_n_u32(0); 1]));
								v159 = v158;
								v160 = and_r(v92, v159);
								v161 = any(&v160);
								if v161 {
									'b41: {
										v168 = fla((cx.fp as u64).wrapping_add(19968), 80);
										cpy(at((cx.fp as u64).wrapping_add(19968), iota(0), 80), l64(v156), &v160, 80);
										v170 = fla((cx.fp as u64).wrapping_add(20028), 80);
										v171 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
										v173 = ceq_r(v171, splat(4294967295u32 as u32));
										v174 = bic_r(v160, v173);
										v175 = any(&v174);
										if v175 {
											v185 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
											v186 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v174, v168, v152, v185);
											v187 = bsl_w(v174, v186, splat64((0i64 as i64) as u64));
											v190 = v187;
											break 'b41;
										} else {
											v190 = splat64((0i64 as i64) as u64);
											break 'b41;
										}
									}
									v192 = bsl_r(v160, ne64(v190, a2), v158);
									v178 = v192;
									break 'b38;
								} else {
									v178 = v158;
									break 'b38;
								}
							}
							v179 = v178;
							v180 = and_r(v92, v179);
							v181 = bic_r(v92, v180);
							v182 = bic_r(v181, v91);
							v183 = any(&v182);
							if v183 {
								v194 = i22bdc127ebf27b31(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v182, a0, v85, a2, v152);
								v195 = v194;
								v196 = and_r(v182, v195);
								v197 = orr_r(v180, v196);
								v198 = bic_r(v182, v197);
								v199 = bic_r(v198, v91);
								v200 = any(&v199);
								if v200 {
									'b49: {
										if ((a3 != 0u64)) {
											(v211, v212) = (v199, splat(0u32 as u32));
											'l48: loop {
												'b54: {
													v213 = any(&v211);
													if v213 {
														v227 = lda_u32(add64(v156, splat64(56u64 as u64)), v211);
														v229 = clt_r(v212, v227);
														v230 = and_r(v211, v229);
														v231 = any(&v230);
														if v231 {
															v234 = add_r(a4, v77);
															v235 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, v156, v152, v212);
															i85083f27229e644e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, a3, v234, v212, v235);
															v237 = bic_r(v230, v91);
															v238 = any(&v237);
															if v238 {
																v242 = bsl_r(v237, add_r(v212, splat(1u32 as u32)), v212);
																(v211, v212) = (v237, v242);
																continue 'l48;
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
												v215 = add_r(a4, v77);
												v217 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
												v218 = mul_r(splat(4u32 as u32), v215);
												{ let i = words1(v218); stj_u32(v199, splat(a5 as u32), |j| ((0u64.wrapping_add((v217 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												i7164eb0c55e8eae1(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v199, a3, v215, a5);
												break 'b49;
											}
										} else {
											break 'b49;
										}
									}
									v209 = bsl_r(v199, add_r(v77, splat(1u32 as u32)), v77);
									v164 = v209;
									break 'b32;
								} else {
									v164 = v77;
									break 'b32;
								}
							} else {
								v164 = v77;
								break 'b32;
							}
						} else {
							v164 = v77;
							break 'b32;
						}
					}
					v165 = bic_r(v75, v91);
					v166 = any(&v165);
					if v166 {
						(v75, v76, v77, v78) = (v165, v91, v164, v90);
						continue 'l7;
					} else {
						v30 = v90;
						break 'b5;
					}
				}
			}
		} else {
			v28 = i6d714f006634071d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v20, a1, a2, a3, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie64704991a1a47bf(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v1 = k;
	v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(v8 as u32));
	'l1: loop {
		v13 = any(&v10);
		if v13 {
			v16 = clt_r(v11, v12);
			v17 = and_r(v10, v16);
			v18 = any(&v17);
			if v18 {
				v22 = R(core::array::from_fn(|r| vshlq_u32(add_r(v11, v12).0[r], vdupq_n_s32(-1))));
				v23 = ide34a0ecea19b750(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v17, a0, v22);
				v25 = lt64s(v23, a1);
				v26 = and_r(v17, v25);
				v27 = bic_r(v17, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v11);
				v30 = bsl_r(v27, v22, v12);
				(v10, v11, v12) = (v17, v29, v30);
				continue 'l1;
			} else {
				return v11;
			}
		} else {
			return v11;
		}
	}
}

/// `ch_fn_pattern`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6645973bdc662a9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v87: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v163: R<1>;
	'b5: {
		v0 = k;
		sta_u32(a5, v0, splat(4294967295u32 as u32));
		v18 = ceq_r(a2, splat(0u32 as u32));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			v23 = sub_r(a2, splat(1u32 as u32));
			v24 = ia91f00a3394b1362(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v20, a0, a1, v23);
			sta_u32(a5, v20, v24);
			v26 = lda_u32(a5, v20);
			v28 = ceq_r(v26, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = orr_r(v19, v29);
			v31 = bic_r(v20, v30);
			v32 = any(&v31);
			if v32 {
				v37 = lda_u32(a5, v31);
				v38 = i60209e486a40856e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v31, a0, v37);
				v40 = sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32));
				(v43, v44, v45) = (v31, splat(0u32 as u32), splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v46 = any(&v43);
						if v46 {
							v58 = clt_r(v44, v23);
							v59 = and_r(v43, v58);
							v60 = any(&v59);
							if v60 {
								'b16: {
									v66 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v44.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
									v67 = and_r(v59, v66);
									v68 = any(&v67);
									if v68 {
										v73 = and_r(v38, clt_r(v44, splat(2u32 as u32)));
										v74 = bic_r(v67, v73);
										v79 = bsl_r(v67, orr_r(v45, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(bsl_r(v74, v44, sub_r(splat(1u32 as u32), v44)).0[r], vdupq_n_u32(31))))))), v45);
										v82 = v79;
										break 'b16;
									} else {
										v82 = v45;
										break 'b16;
									}
								}
								v83 = bic_r(v59, v30);
								v84 = any(&v83);
								if v84 {
									v87 = bsl_r(v83, add_r(v44, splat(1u32 as u32)), v44);
									(v43, v44, v45) = (v83, v87, v82);
									continue 'l6;
								} else {
									v48 = v82;
									break 'b11;
								}
							} else {
								v48 = v45;
								break 'b11;
							}
						} else {
							v48 = v45;
							break 'b11;
						}
					}
					v51 = cne_r(and_r(a4, v40), splat(0u32 as u32));
					v52 = and_r(v31, v51);
					v53 = orr_r(v30, v52);
					v54 = bic_r(v31, v53);
					v55 = any(&v54);
					if v55 {
						v90 = and_r(v48, v40);
						v92 = ceq_r(v90, v40);
						v93 = and_r(v54, v92);
						v94 = bsl_r(v93, splat(0u32 as u32), splat(4294967295u32 as u32));
						v95 = orr_r(v53, v93);
						v96 = bic_r(v54, v95);
						v97 = any(&v96);
						if v97 {
							v101 = and_r(v40, mvn_r(v48));
							v104 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
							v109 = orr_r(v104, cne_r(and_r(v101, sub_r(v101, splat(1u32 as u32))), splat(0u32 as u32)));
							v110 = and_r(v96, v109);
							v111 = bsl_r(v110, splat(4294967295u32 as u32), v94);
							v112 = orr_r(v95, v110);
							v113 = bic_r(v96, v112);
							v114 = any(&v113);
							if v114 {
								(v119, v120, v121, v122) = (v113, splat(1u32 as u32), v111, v112);
								'l23: loop {
									'b28: {
										v123 = any(&v119);
										if v123 {
											v131 = clt_r(v120, splat(3u32 as u32));
											v132 = and_r(v119, v131);
											v133 = any(&v132);
											if v133 {
												v136 = lda_u32(a5, v132);
												v137 = add_r(splat(1u32 as u32), v120);
												v139 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v136));
												v144 = lda_u32(add64(a0, cat_w(add_r(v139, mul_r(splat(4u32 as u32), v137)), R([vdupq_n_u32(0); 1]))), v132);
												v145 = cne_r(v144, splat(0u32 as u32));
												v148 = and_r(v145, ceq_r(and_r(v144, splat(15u32 as u32)), v90));
												v154 = and_r(v148, ceq_r(v101, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v144.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32)).0[r], vdupq_n_u32(31))))))));
												v155 = and_r(v132, v154);
												v156 = bsl_r(v155, v120, v121);
												v157 = orr_r(v122, v155);
												v158 = bic_r(v132, v157);
												v159 = any(&v158);
												if v159 {
													v163 = bsl_r(v158, add_r(v120, splat(1u32 as u32)), v120);
													(v119, v120, v121, v122) = (v158, v163, v156, v157);
													continue 'l23;
												} else {
													(v125, v126) = (v157, v156);
													break 'b28;
												}
											} else {
												(v125, v126) = (v122, v121);
												break 'b28;
											}
										} else {
											(v125, v126) = (v122, v121);
											break 'b28;
										}
									}
									v127 = bic_r(v113, v125);
									v128 = bsl_r(v127, splat(4294967295u32 as u32), v126);
									v35 = v128;
									break 'b5;
								}
							} else {
								v35 = v111;
								break 'b5;
							}
						} else {
							v35 = v94;
							break 'b5;
						}
					} else {
						v35 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v35 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `ix_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie67e24860a887d5e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<2>;
	let mut v36: R<1>;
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
	v27 = ic690fbec347eaed6(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 1])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

/// `cache_commit_commit_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7235af14790a980(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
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
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	v8 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v8, v85);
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
		v96 = and_r(v8, v95);
		v97 = bic_r(v8, v96);
		v98 = any(&v97);
		if v98 {
			v110 = cne_r(v78, splat(0u32 as u32));
			v111 = and_r(v97, v110);
			v112 = orr_r(v96, v111);
			v113 = bic_r(v97, v112);
			v114 = any(&v113);
			if v114 {
				v118 = (((v64.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v50, v118);
				v120 = v119.wrapping_add(328u64);
				v121 = (((v67 as u64)) as *const u64).read_unaligned();
				(((v120 as u64)) as *mut u64).write_unaligned(v121);
				(((v119.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie75be8337ef76110(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v6: u32;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v22: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v6 = 0u32;
		v7 = (l64(a0)[first(&v0) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20, v21) = (v0, a1, splat(v6 as u32), v4);
			'l3: loop {
				'b9: {
					v22 = any(&v18);
					if v22 {
						v28 = cne_r(v19, splat(4294967295u32 as u32));
						v29 = and_r(v18, v28);
						v30 = any(&v29);
						if v30 {
							'b12: {
								v33 = fla((cx.fp as u64).wrapping_add(6400), 80);
								v34 = fla((cx.fp as u64).wrapping_add(8960), 80);
								v35 = (l64(a0)[first(&v29) & 15] as u64);
								v37 = eq64(a0, splat64(v35 as u64));
								v38 = bic_r(v29, v37);
								v39 = any(&v38);
								if v39 {
									i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, a0, v19);
									v43 = fla((cx.fp as u64).wrapping_add(20992), 80);
									cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v29, 80);
									break 'b12;
								} else {
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, v35, v19);
									v47 = fla((cx.fp as u64).wrapping_add(20992), 80);
									cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v29, 80);
									break 'b12;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(8960), &v29, 80);
							v51 = fla((cx.fp as u64).wrapping_add(6444), 80);
							v52 = ld_u32(((cx.fp as u64).wrapping_add(6444)) as *const u8, iota(0), 80);
							v54 = cge_r(a2, v52);
							v55 = and_r(v29, v54);
							v56 = fla((cx.fp as u64).wrapping_add(6448), 80);
							v57 = ld_u32(((cx.fp as u64).wrapping_add(6448)) as *const u8, iota(0), 80);
							v59 = clt_r(a2, v57);
							v60 = bic_r(v55, v59);
							v62 = bsl_r(v55, bsl_r(v60, splat(4294967295u32 as u32), v19), v20);
							v63 = orr_r(v21, v55);
							v64 = bic_r(v29, v63);
							v65 = fla((cx.fp as u64).wrapping_add(6452), 80);
							v66 = ld_u32(((cx.fp as u64).wrapping_add(6452)) as *const u8, iota(0), 80);
							v67 = bsl_r(v64, v66, v19);
							(v18, v19, v20, v21) = (v64, v67, v62, v63);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v24 = bic_r(v0, v21);
				v25 = bsl_r(v24, splat(4294967295u32 as u32), v20);
				v16 = v25;
				break 'b4;
			}
		} else {
			v14 = i14b85b64b2729c18(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v16 = v14;
			break 'b4;
		}
	}
	return v16;
}

/// `wv_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7ae27ee368f393c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: i32, a5: R<1>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<1>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v66: R<1>;
	let mut v57: u32;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v80: R<1>;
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
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 1])));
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
				{ let i = words1(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	{ let i = words1(v34); stj_u32(v2, mul_r(v44, splat(a4 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words1(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `wave_source_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7dde4c9abc96548(cx: Cx) {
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
	i1aa5daeeb32176ac(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rl_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8179c99f549c84d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: bool;
	let mut v61: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	'b3: {
		v1 = k;
		v18 = i10f5057578de72d6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		if ((v18 != 4294967295u32)) {
			v21 = idfa19df9f3b7007f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a0, a3, a4);
			v22 = fla((cx.fp as u64).wrapping_add(15616), 80);
			ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a0, v21);
			v24 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v1, 80);
			v26 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, v22, splat(a4 as u32), splat(v18 as u32));
			v29 = v26;
			break 'b3;
		} else {
			v31 = 0u32;
			'l4: loop {
				'b9: {
					v32 = fla((cx.fp as u64).wrapping_add(7168), 32);
					v34 = ((v31 as u64)).wrapping_mul(8u64);
					v35 = add64(v32, splat64(v34 as u64));
					v36 = 11u32.wrapping_add(v31);
					v37 = idfa19df9f3b7007f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a0, a3, a4);
					v38 = fla((cx.fp as u64).wrapping_add(15616), 80);
					ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, a0, v37);
					v40 = fla((cx.fp as u64).wrapping_add(27648), 80);
					cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v1, 80);
					v42 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v1, v38, splat(a4 as u32), splat(v36 as u32));
					{ let i = words1(iota(0)); stj_u64(v1, v42, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v44 = any(&v1);
					if v44 {
						v61 = v31.wrapping_add(1u32);
						if v44 {
							if ((v61 < 4u32)) {
								v31 = v61;
								continue 'l4;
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
				v52 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v53 = fla((cx.fp as u64).wrapping_add(8192), 12);
				v54 = i2da189d061281a6b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, splat64(a0 as u64), splat(v52 as u32), v32, v53);
				v56 = ceq_r(v54, R([vdupq_n_u32(0); 1]));
				v57 = and_r(v1, v56);
				v58 = bic_r(v1, v57);
				v59 = any(&v58);
				if v59 {
					v69 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
					v70 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v58, a0, v69);
					v71 = fla((cx.fp as u64).wrapping_add(8196), 12);
					v72 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
					v76 = lda_u32(add64(v70, cat_w(add_r(v72, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v58);
					v78 = bsl_w(v58, cat_w(v76, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
					v29 = v78;
					break 'b3;
				} else {
					v29 = splat64((0i64 as i64) as u64);
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie83b575fa755051b(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v46: R<1>;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a1.wrapping_add(112u32);
			v21 = lda_u32(add64(a0, splat64(((v18 as u64)) as u64)), v3);
			v23 = v21;
			v25 = (v18 & ((18446744073709551608u64 as u32)));
			v27 = add_r(splat(v25 as u32), mul_r(v23, splat(8u32 as u32)));
			v30 = add_r(add_r(v27, mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
			v33 = lda_u32(add64(a0, cat_w(v30, R([vdupq_n_u32(0); 1]))), v3);
			v35 = v33;
			v37 = and_r(v30, splat(((18446744073709551612u64 as u32)) as u32));
			v39 = add_r(v37, mul_r(v35, splat(4u32 as u32)));
			v44 = lda_u32(add64(a0, cat_w(add_r(v39, mul_r(a3, splat(4u32 as u32))), R([vdupq_n_u32(0); 1]))), v3);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i1cb9e34412f77df3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8ec5aa74f9064a3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v122: R<1>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v154: R<1>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v242: R<2>;
	let mut v282: u32;
	let mut v284: R<2>;
	let mut v289: R<2>;
	let mut v290: i32;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v300: R<2>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v314: u64;
	let mut v315: u64;
	let mut v316: u32;
	let mut v317: u64;
	let mut v318: u64;
	let mut v320: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v331: R<1>;
	let mut v279: R<1>;
	let mut v336: u32;
	let mut v337: u64;
	let mut v339: u32;
	v8 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(49152);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v8, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v8, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(16u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v8, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v8, v110);
		v112 = bic_r(v8, v111);
		v113 = any(&v112);
		if v113 {
			v125 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v112, v65, v125);
			v128 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v112, v65, v128);
			v131 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v133 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v134 = i3c873dd48e3fcda7(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v112, v126, v129, v93, v131, v133);
			v135 = mul_r(splat(8u32 as u32), v93);
			v138 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(3u32 as u32))));
			v141 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v112, v138), 1);
			v142 = ceq_r(v134, splat(4294967295u32 as u32));
			v145 = orr_r(v142, ceq_r(v141, splat(268435455u32 as u32)));
			v146 = and_r(v112, v145);
			v147 = orr_r(v111, v146);
			v148 = bic_r(v112, v147);
			v149 = any(&v148);
			if v149 {
				v154 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(5u32 as u32))));
				v156 = add64(splat64(v129 as u64), cat_w(v154, R([vdupq_n_u32(0); 1])));
				v157 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v148, v154), 1);
				v160 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(0u32 as u32))));
				v163 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v148, v160), 1);
				v164 = mul_r(splat(8u32 as u32), v163);
				v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v164, splat(2u32 as u32))));
				v170 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v148, v167), 1);
				v173 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(1u32 as u32))));
				v176 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v148, v173), 1);
				v179 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v164, splat(1u32 as u32))));
				v182 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v148, v179), 1);
				v183 = cne_r(v157, splat(6u32 as u32));
				v184 = ceq_r(v157, splat(6u32 as u32));
				v185 = ceq_r(v157, splat(7u32 as u32));
				v186 = orr_r(v184, v185);
				v187 = v185;
				v188 = and_r(v148, v187);
				v189 = bic_r(v148, v187);
				v192 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(6u32 as u32))));
				v195 = ld_u32(base_on(&v188, 0u64.wrapping_add((v129 as u64))), ix_on(v188, v192), 1);
				v196 = bsl_r(v189, v141, v195);
				v198 = ceq_r(v196, splat(268435455u32 as u32));
				v199 = and_r(v148, v198);
				v200 = orr_r(v147, v199);
				v201 = bic_r(v148, v200);
				v202 = any(&v201);
				if v202 {
					v205 = add_r(splat(2u32 as u32), v134);
					v209 = ld_u32((0u64.wrapping_add((v79 as u64))) as *const u8, ix_on(v201, v205), 4);
					v210 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v201, v65, v209);
					(v213, v214) = (v201, splat(0u32 as u32));
					'l15: loop {
						'b20: {
							v215 = any(&v213);
							if v215 {
								v222 = clt_r(v214, v182);
								v223 = and_r(v213, v222);
								v224 = any(&v223);
								if v224 {
									'b25: {
										v227 = fla((cx.fp as u64).wrapping_add(32256), 176);
										cpy(at((cx.fp as u64).wrapping_add(32256), iota(0), 176), [(v65 as u64); 16], &v223, 176);
										v229 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v223, v227, v170, v176);
										v230 = fla((cx.fp as u64).wrapping_add(38656), 80);
										i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v223, v227, v229);
										v232 = fla((cx.fp as u64).wrapping_add(50688), 80);
										cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(50688), &v223, 80);
										v234 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v223, v230, v176, v214);
										v235 = add_r(v214, splat(1u32 as u32));
										v237 = clt_r(v235, v182);
										v238 = and_r(v223, v237);
										v239 = any(&v238);
										if v239 {
											v242 = fla((cx.fp as u64).wrapping_add(23808), 128);
											sta_u64(add64(v242, mul64(cat_w(v214, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v238, v234);
											break 'b25;
										} else {
											break 'b25;
										}
									}
									'b31: {
										v249 = v183;
										v250 = and_r(v223, v249);
										v251 = any(&v250);
										if v251 {
											iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v250, v210, v141, v214, v234);
											break 'b31;
										} else {
											break 'b31;
										}
									}
									'b37: {
										v256 = v186;
										v257 = and_r(v223, v256);
										v258 = any(&v257);
										if v258 {
											v261 = ceq_r(v235, v182);
											v262 = and_r(v257, v261);
											v263 = bic_r(v257, v261);
											v266 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(2u32 as u32))));
											v269 = ld_u32(base_on(&v262, 0u64.wrapping_add((v129 as u64))), ix_on(v262, v266), 1);
											iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v257, v210, v196, v214, bsl_w(v263, v234, cat_w(sub_r(splat(4294967295u32 as u32), v269), R([vdupq_n_u32(0); 1]))));
											break 'b37;
										} else {
											break 'b37;
										}
									}
									v276 = bic_r(v223, v200);
									v277 = any(&v276);
									if v277 {
										v279 = bsl_r(v276, v235, v214);
										(v213, v214) = (v276, v279);
										continue 'l15;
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
						'b26: {
							v217 = v183;
							v218 = and_r(v201, v217);
							v219 = any(&v218);
							if v219 {
								v282 = ((-1i64 as i32) as u32);
								v284 = lda_u64(add64(v210, splat64(600u64 as u64)), v218);
								v289 = add64(v210, add64(v284, cat_w(mul_r(splat(4u32 as u32), v141), R([vdupq_n_u32(0); 1]))));
								v290 = (v282 as i32);
								sta_u32(v289, v218, splat(v290 as u32));
								ia506ba1b6d638a13(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v218, v210, v141, splat(v290 as u32));
								break 'b26;
							} else {
								break 'b26;
							}
						}
						'b32: {
							v295 = v186;
							v296 = and_r(v201, v295);
							v297 = any(&v296);
							if v297 {
								v300 = lda_u64(add64(v210, splat64(600u64 as u64)), v296);
								sta_u32(add64(v210, add64(v300, cat_w(mul_r(splat(4u32 as u32), v196), R([vdupq_n_u32(0); 1])))), v296, splat((1i64 as i32) as u32));
								ia506ba1b6d638a13(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v296, v210, v196, splat((1i64 as i32) as u32));
								break 'b32;
							} else {
								break 'b32;
							}
						}
						if ((v133 != 4u32)) {
							return ;
						} else {
							if v202 {
								v314 = (cx.fp as u64).wrapping_add(27904);
								v315 = v79.wrapping_add(40u64);
								v316 = (((v315 as u64)) as *const u32).read_unaligned();
								v317 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v201, v65, v316);
								v318 = (cx.fp as u64).wrapping_add(29696);
								i3380e7ddd8b5b813(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v201, v79, v129, v317, 2u32, v131, v133, 0u64);
								v320 = (cx.fp as u64).wrapping_add(35840);
								core::ptr::copy((v320 as u64) as *const u8, (v318 as u64) as *mut u8, 56);
								core::ptr::copy((v318 as u64) as *const u8, (v314 as u64) as *mut u8, 56);
								v323 = (((v315 as u64)) as *const u32).read_unaligned();
								v324 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v201, v65, v323);
								v325 = fla((cx.fp as u64).wrapping_add(23808), 128);
								v326 = sub_r(v182, splat(1u32 as u32));
								v327 = R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
								i072ffa9335d6eabb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v201, splat64(v65 as u64), splat64(v126 as u64), splat64(v314 as u64), splat64(v324 as u64), v134, v325, v326, splat(if true { u32::MAX } else { 0 }), orr_r(v327, add_r(v196, splat(1u32 as u32))));
								v331 = bic_r(v201, v295);
								{ let i = words1(v154); stj_u32(v201, bsl_r(v331, splat(3u32 as u32), splat(4u32 as u32)), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v297 {
									v336 = (((v315 as u64)) as *const u32).read_unaligned();
									v337 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v296, v65, v336);
									v339 = (((v129.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									ia97c2704ca39e8e3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v296, splat64(v337 as u64), splat(v339 as u32), v134, v210, v196);
									return ;
								} else {
									return ;
								}
							} else {
								return ;
							}
						}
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

/// `sk_reading`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie92d4b179e650f48(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v8: R<1>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v45: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v71: u32;
	let mut v79: R<2>;
	let mut v80: u32;
	let mut v103: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v115: u32;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v141: bool;
	let mut v149: bool;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v198: R<2>;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v213: bool;
	let mut v205: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v181: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v422: R<2>;
	let mut v427: R<1>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v281: bool;
	let mut v273: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v257: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v345: R<1>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v326: R<2>;
	let mut v350: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v383: R<2>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v403: R<2>;
	let mut v388: R<2>;
	'b5: {
		v8 = k;
		v24 = fla((cx.fp as u64).wrapping_add(1024), 24);
		{ let i = words1(iota(0)); stj_u64(v8, a0, |j| (((cx.fp as u64).wrapping_add(1024)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(1032), 24);
		{ let i = words1(iota(0)); stj_u32(v8, a1, |j| (((cx.fp as u64).wrapping_add(1032)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v28 = fla((cx.fp as u64).wrapping_add(1036), 24);
		{ let i = words1(iota(0)); stj_u32(v8, a2, |j| (((cx.fp as u64).wrapping_add(1036)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v30 = fla((cx.fp as u64).wrapping_add(1040), 24);
		{ let i = words1(iota(0)); stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1040)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v32 = ifb657d32b531bdb1(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v8, v24);
		v35 = cne_r(v32, splat(1u32 as u32));
		v36 = and_r(v8, v35);
		v37 = bic_r(v8, v36);
		v38 = any(&v37);
		if v38 {
			'b7: {
				v40 = ifb657d32b531bdb1(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
				v41 = v40;
				v42 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
				if v38 {
					(v47, v48, v49) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
					'l6: loop {
						v50 = ifb657d32b531bdb1(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
						v51 = v50;
						v53 = cgt_r(v51, splat(40u32 as u32));
						v54 = bic_r(v37, v53);
						v59 = add64(v47, bsl_w(v54, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(splat(40u32 as u32), v51), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64)));
						v61 = ceq_r(v51, splat(0u32 as u32));
						v62 = bic_r(v37, v61);
						v64 = add_r(v48, bsl_r(v62, splat(0u32 as u32), splat(1u32 as u32)));
						if v38 {
							v71 = v49.wrapping_add(1u32);
							if v38 {
								if ((v71 < 256u32)) {
									(v47, v48, v49) = (v59, v64, v71);
									continue 'l6;
								} else {
									(v66, v67) = (v59, v64);
									break 'b7;
								}
							} else {
								(v66, v67) = (v59, v64);
								break 'b7;
							}
						} else {
							(v66, v67) = (v59, v64);
							break 'b7;
						}
					}
				} else {
					(v66, v67) = (splat64(0u64 as u64), splat(0u32 as u32));
					break 'b7;
				}
			}
			'b15: {
				if v38 {
					(v79, v80) = (splat64(0u64 as u64), 0u32);
					'l14: loop {
						v81 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
						v83 = shr64(v81, (1u64 as u32) % 64);
						v89 = sx64((lo::<1, 2>(eor_r(v83, sub64(R([vdupq_n_u32(0); 2]), and_r(v81, splat64(1u64 as u64)))))));
						v91 = lt64s(v89, splat64((0i64 as i64) as u64));
						v92 = bic_r(v37, v91);
						v95 = bsl_w(v92, v89, sub64(R([vdupq_n_u32(0); 2]), v89));
						v97 = add64(v79, mul64(v95, v95));
						v99 = lt64(v97, v79);
						v100 = bic_r(v37, v99);
						v101 = bsl_w(v100, v97, splat64(18446744073709551615u64 as u64));
						if v38 {
							v115 = v80.wrapping_add(1u32);
							if v38 {
								if ((v115 < 256u32)) {
									(v79, v80) = (v101, v115);
									continue 'l14;
								} else {
									v103 = v101;
									break 'b15;
								}
							} else {
								v103 = v101;
								break 'b15;
							}
						} else {
							v103 = v101;
							break 'b15;
						}
					}
				} else {
					v103 = splat64(0u64 as u64);
					break 'b15;
				}
			}
			v104 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v37, v24);
			v105 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v107 = ceq_r(v105, R([vdupq_n_u32(0); 1]));
			v108 = and_r(v37, v107);
			v109 = orr_r(v36, v108);
			v110 = bic_r(v37, v109);
			v111 = any(&v110);
			if v111 {
				'b30: {
					v124 = ceq_r(v41, splat(0u32 as u32));
					v125 = and_r(v110, v124);
					v126 = bic_r(v110, v124);
					v127 = any(&v125);
					if v127 {
						v131 = lt64(splat64(64u64 as u64), v104);
						v132 = and_r(v125, v131);
						v133 = orr_r(v109, v132);
						v134 = bic_r(v125, v133);
						v135 = any(&v134);
						if v135 {
							(v145, v146, v147, v148) = (v134, splat64(0u64 as u64), splat64((0i64 as i64) as u64), splat64(0u64 as u64));
							'l31: loop {
								v149 = any(&v145);
								if v149 {
									v151 = lt64(v146, v104);
									v152 = v151;
									v153 = and_r(v145, v152);
									v154 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
									v156 = and_r(v151, v154);
									v157 = and_r(v145, v156);
									v158 = any(&v157);
									if v158 {
										v161 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v157, v24);
										v162 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v157, v24);
										v165 = lt64s(splat64((0i64 as i64) as u64), v162);
										v166 = bic_r(v157, v165);
										v168 = cat_w(bsl_r(v166, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
										v172 = bsl_w(v157, add64(v147, v168), v147);
										v175 = bsl_w(v157, add64(v148, mul64(v162, v162)), v148);
										v176 = bic_r(v157, v133);
										v177 = any(&v176);
										if v177 {
											v181 = bsl_w(v176, add64(v146, splat64(1u64 as u64)), v146);
											(v145, v146, v147, v148) = (v176, v181, v172, v175);
											continue 'l31;
										} else {
											(v138, v139, v140) = (v133, v175, v172);
											break 'b30;
										}
									} else {
										(v138, v139, v140) = (v133, v148, v147);
										break 'b30;
									}
								} else {
									(v138, v139, v140) = (v133, v148, v147);
									break 'b30;
								}
							}
						} else {
							(v138, v139, v140) = (v133, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b30;
						}
					} else {
						(v138, v139, v140) = (v109, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
						break 'b30;
					}
				}
				'b38: {
					v141 = any(&v126);
					if v141 {
						'b42: {
							v185 = ceq_r(v41, splat(1u32 as u32));
							v186 = and_r(v126, v185);
							v187 = bic_r(v126, v185);
							v188 = any(&v186);
							if v188 {
								v198 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v186, v24);
								(v207, v208, v209, v210, v211, v212) = (v186, splat64(0u64 as u64), splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v138, v139);
								'l41: loop {
									'b55: {
										v213 = any(&v207);
										if v213 {
											v222 = lt64(v208, v104);
											v223 = v222;
											v224 = and_r(v207, v223);
											v225 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v227 = and_r(v222, v225);
											v228 = and_r(v207, v227);
											v229 = any(&v228);
											if v229 {
												'b62: {
													v232 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v228, v24);
													v234 = bsl_w(v228, add64(v209, v232), v209);
													v235 = lt64(splat64(0u64 as u64), v208);
													v237 = and_r(v235, eq64(v232, splat64(0u64 as u64)));
													v240 = orr_r(v237, ge64(v234, splat64(4096u64 as u64)));
													v241 = and_r(v228, v240);
													v242 = bsl_r(v241, splat(if false { u32::MAX } else { 0 }), v210);
													v243 = orr_r(v211, v241);
													v244 = bic_r(v228, v243);
													v245 = any(&v244);
													if v245 {
														v248 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v244, v24);
														v251 = bsl_w(v244, add64(v212, mul64(v248, v248)), v212);
														v254 = v251;
														break 'b62;
													} else {
														v254 = v212;
														break 'b62;
													}
												}
												if v245 {
													v257 = bsl_w(v244, add64(v208, splat64(1u64 as u64)), v208);
													(v207, v208, v209, v210, v211, v212) = (v244, v257, v234, v242, v243, v254);
													continue 'l41;
												} else {
													(v215, v216, v217) = (v243, v242, v254);
													break 'b55;
												}
											} else {
												(v215, v216, v217) = (v211, v210, v212);
												break 'b55;
											}
										} else {
											(v215, v216, v217) = (v211, v210, v212);
											break 'b55;
										}
									}
									v218 = bic_r(v186, v215);
									v220 = bsl_w(v218, v104, v140);
									(v201, v202, v203, v204) = (v216, v215, v220, v217);
									break 'b42;
								}
							} else {
								(v201, v202, v203, v204) = (splat(if false { u32::MAX } else { 0 }), v138, v140, v139);
								break 'b42;
							}
						}
						v205 = any(&v187);
						if v205 {
							'b61: {
								v261 = ceq_r(v41, splat(2u32 as u32));
								v262 = and_r(v187, v261);
								v263 = bic_r(v187, v261);
								v264 = any(&v262);
								if v264 {
									(v275, v276, v277, v278, v279, v280) = (v262, splat64(0u64 as u64), v201, v202, v203, v204);
									'l60: loop {
										'b71: {
											v281 = any(&v275);
											if v281 {
												v294 = lt64(v276, v104);
												v295 = v294;
												v296 = and_r(v275, v295);
												v297 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
												v299 = and_r(v294, v297);
												v300 = and_r(v275, v299);
												v301 = any(&v300);
												if v301 {
													v304 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v300, v24);
													v305 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v300, v24);
													v307 = ge64(v304, splat64(4294967296u64 as u64));
													v308 = and_r(v300, v307);
													v309 = bsl_r(v308, splat(if false { u32::MAX } else { 0 }), v277);
													v310 = orr_r(v278, v308);
													v311 = bic_r(v300, v310);
													v313 = lt64(splat64(0u64 as u64), v305);
													v314 = and_r(v311, v313);
													v318 = bsl_w(v314, add64(v279, splat64(1u64 as u64)), v279);
													v321 = bsl_w(v314, add64(v280, mul64(v305, v305)), v280);
													v322 = any(&v311);
													if v322 {
														v326 = bsl_w(v311, add64(v276, splat64(1u64 as u64)), v276);
														(v275, v276, v277, v278, v279, v280) = (v311, v326, v309, v310, v318, v321);
														continue 'l60;
													} else {
														(v283, v284, v285, v286) = (v310, v309, v318, v321);
														break 'b71;
													}
												} else {
													(v283, v284, v285, v286) = (v278, v277, v279, v280);
													break 'b71;
												}
											} else {
												(v283, v284, v285, v286) = (v278, v277, v279, v280);
												break 'b71;
											}
										}
										v287 = bic_r(v262, v283);
										v289 = lt64(splat64(1024u64 as u64), v104);
										v290 = and_r(v287, v289);
										v291 = bsl_r(v290, splat(if false { u32::MAX } else { 0 }), v284);
										v292 = orr_r(v283, v290);
										(v269, v270, v271, v272) = (v291, v292, v285, v286);
										break 'b61;
									}
								} else {
									(v269, v270, v271, v272) = (v201, v202, v203, v204);
									break 'b61;
								}
							}
							v273 = any(&v263);
							if v273 {
								'b77: {
									v330 = ceq_r(v41, splat(3u32 as u32));
									v331 = and_r(v263, v330);
									v332 = bic_r(v263, v330);
									v333 = any(&v331);
									if v333 {
										(v345, v346, v347, v348, v349) = (v331, splat64(0u64 as u64), splat64(0u64 as u64), v269, v270);
										'l76: loop {
											'b82: {
												v350 = any(&v345);
												if v350 {
													v357 = lt64(v346, v104);
													v358 = v357;
													v359 = and_r(v345, v358);
													v360 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
													v362 = and_r(v357, v360);
													v363 = and_r(v345, v362);
													v364 = any(&v363);
													if v364 {
														'b87: {
															v367 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v363, v24);
															v369 = bsl_w(v363, add64(v347, v367), v347);
															v370 = lt64(splat64(0u64 as u64), v346);
															v372 = and_r(v370, eq64(v367, splat64(0u64 as u64)));
															v375 = orr_r(v372, ge64(v369, splat64(8192u64 as u64)));
															v376 = and_r(v363, v375);
															v377 = bsl_r(v376, splat(if false { u32::MAX } else { 0 }), v348);
															v378 = orr_r(v349, v376);
															v379 = bic_r(v363, v378);
															v380 = any(&v379);
															if v380 {
																v383 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v379, v24);
																break 'b87;
															} else {
																break 'b87;
															}
														}
														if v380 {
															v388 = bsl_w(v379, add64(v346, splat64(1u64 as u64)), v346);
															(v345, v346, v347, v348, v349) = (v379, v388, v369, v377, v378);
															continue 'l76;
														} else {
															(v352, v353) = (v378, v377);
															break 'b82;
														}
													} else {
														(v352, v353) = (v349, v348);
														break 'b82;
													}
												} else {
													(v352, v353) = (v349, v348);
													break 'b82;
												}
											}
											v354 = bic_r(v331, v352);
											v355 = any(&v354);
											if v355 {
												v391 = i2a22520c3af79eb6(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v354, v66, v67, v42);
												v393 = bsl_w(v354, v391, v271);
												v394 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v354, v42, v42);
												v396 = lt64(v103, v42);
												v397 = bic_r(v354, v396);
												v399 = lt64(v394, v103);
												v400 = bic_r(v397, v399);
												v403 = bsl_w(v354, bsl_w(v397, bsl_w(v400, v103, v394), v42), v272);
												(v338, v339, v340, v341) = (v353, v352, v393, v403);
												break 'b77;
											} else {
												(v338, v339, v340, v341) = (v353, v352, v271, v272);
												break 'b77;
											}
										}
									} else {
										(v338, v339, v340, v341) = (v269, v270, v271, v272);
										break 'b77;
									}
								}
								v342 = bsl_r(v332, splat(if false { u32::MAX } else { 0 }), v338);
								v343 = orr_r(v339, v332);
								(v191, v192, v193, v194) = (v343, v342, v340, v341);
								break 'b38;
							} else {
								(v191, v192, v193, v194) = (v270, v269, v271, v272);
								break 'b38;
							}
						} else {
							(v191, v192, v193, v194) = (v202, v201, v203, v204);
							break 'b38;
						}
					} else {
						(v191, v192, v193, v194) = (v138, splat(if false { u32::MAX } else { 0 }), v140, v139);
						break 'b38;
					}
				}
				v195 = bic_r(v110, v191);
				v196 = any(&v195);
				if v196 {
					v406 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v407 = ceq_r(v406, R([vdupq_n_u32(0); 1]));
					v408 = v407;
					v409 = bic_r(v195, v408);
					v410 = ld_u32(((cx.fp as u64).wrapping_add(1032)) as *const u8, iota(0), 24);
					v413 = orr_r(v407, cne_r(v410, a2));
					v414 = and_r(v195, v413);
					v415 = bsl_r(v414, splat(if false { u32::MAX } else { 0 }), v192);
					v416 = orr_r(v191, v414);
					v417 = bic_r(v195, v416);
					v418 = any(&v417);
					if v418 {
						sta_u64(a3, v417, v42);
						v422 = add64(a3, splat64(8u64 as u64));
						sta_u64(v422, v417, v193);
						sta_u64(add64(a3, splat64(16u64 as u64)), v417, v194);
						v427 = bsl_r(v417, splat(if true { u32::MAX } else { 0 }), v415);
						v45 = v427;
						break 'b5;
					} else {
						v45 = v415;
						break 'b5;
					}
				} else {
					v45 = v192;
					break 'b5;
				}
			} else {
				v45 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v45 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v45;
}

/// `named_blocks_named_blocks_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9492ddf257ada48(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_adder`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie94ed98b88b735b9(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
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
	let mut v35: R<1>;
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
	let mut v66: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v12 = (l64(a0)[first(&v1) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v19 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v24 = lda_u32(add64(a0, cat_w(add_r(v19, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
			v28 = lda_u32(add64(a0, cat_w(add_r(v24, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			(v34, v35, v36, v37) = (v1, splat(0u32 as u32), splat(v9 as u32), v5);
			'l3: loop {
				'b9: {
					v38 = any(&v34);
					if v38 {
						v46 = cle_r(v35, v28);
						v47 = and_r(v34, v46);
						v48 = any(&v47);
						if v48 {
							v51 = if767742d7f7ac2e8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v47, a0, a1, v35);
							v55 = lda_u32(add64(a0, cat_w(add_r(v51, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
							v57 = ceq_r(v55, a2);
							v58 = and_r(v47, v57);
							v59 = bsl_r(v58, v51, v36);
							v60 = orr_r(v37, v58);
							v61 = bic_r(v47, v60);
							v62 = any(&v61);
							if v62 {
								v66 = bsl_r(v61, add_r(v35, splat(1u32 as u32)), v35);
								(v34, v35, v36, v37) = (v61, v66, v59, v60);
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
			v30 = ifd649cf4984b6f1b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `k0_pass_stmts_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9a3191ac25dc131(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i072a5e70272bd10b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_outputs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9dfdf9b4b5a9256(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v20: R<1>;
	let mut v27: u32;
	let mut v39: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v53: R<1>;
	let mut v54: u32;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v61: u64;
	let mut v62: u32;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v71: u32;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: u32;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v120: R<1>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v148: R<1>;
	let mut v184: R<2>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v149: R<1>;
	let mut v201: bool;
	let mut v166: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v203: R<1>;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v251: R<1>;
	'b5: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 1]);
		v27 = 0u32;
		v39 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v42 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, a9), 1);
		v43 = ceq_r(v42, splat(6u32 as u32));
		v46 = orr_r(v43, ceq_r(v42, splat(8u32 as u32)));
		v47 = and_r(v6, v46);
		v48 = any(&v47);
		if v48 {
			if ((a11 != 0u64)) {
				if5a00f295791f145(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v47, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
				(v53, v54) = (v47, 1u32);
				break 'b5;
			} else {
				(v53, v54) = (v47, 1u32);
				break 'b5;
			}
		} else {
			(v53, v54) = (v20, v27);
			break 'b5;
		}
	}
	'b10: {
		v55 = bic_r(v6, v53);
		v56 = any(&v55);
		if v56 {
			'b11: {
				v61 = a7.wrapping_add(324u64);
				v62 = (((v61 as u64)) as *const u32).read_unaligned();
				v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v62 as u32), a8), splat(0u32 as u32))));
				v69 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v55, v66), 1);
				v71 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v73 = add_r(splat(v71 as u32), mul_r(splat(4u32 as u32), v69));
				v76 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v55, v73), 1);
				v77 = add_r(v76, splat(20u32 as u32));
				v80 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v55, v77), 1);
				v82 = cne_r(v80, splat(0u32 as u32));
				v83 = and_r(v55, v82);
				v84 = any(&v83);
				if v84 {
					v89 = fla((cx.fp as u64).wrapping_add(10240), 288);
					i011241ba9cba4933(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v83, a0, a1, a4, a7, a8, a6);
					v91 = fla((cx.fp as u64).wrapping_add(51200), 288);
					cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(51200), &v83, 288);
					v93 = i581265d3df0b4d60(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v83, v89, splat64(a5 as u64), a9, splat64(a11 as u64), a12);
					v94 = bsl_r(v83, v93, splat(v54 as u32));
					v95 = orr_r(v53, v83);
					(v98, v99) = (v95, v94);
					break 'b11;
				} else {
					(v98, v99) = (v53, splat(v54 as u32));
					break 'b11;
				}
			}
			v100 = bic_r(v55, v98);
			v101 = any(&v100);
			if v101 {
				'b16: {
					v103 = (((v61 as u64)) as *const u32).read_unaligned();
					v107 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v103 as u32), a8), splat(1u32 as u32))));
					v110 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v100, v107), 1);
					v111 = fla((cx.fp as u64).wrapping_add(19712), 176);
					v112 = fla((cx.fp as u64).wrapping_add(25344), 176);
					i873f3ea4b0bae80a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v100, a0, a2, v110, a3, v39);
					v114 = fla((cx.fp as u64).wrapping_add(51200), 176);
					cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(51200), &v100, 176);
					cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(25344), &v100, 176);
					v120 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v110), splat(0u32 as u32))));
					v123 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v100, v120), 1);
					v124 = v123;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v101 {
								'b30: {
									if ((a10 == 3u32)) {
										v184 = i26d4399e81b8a43b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v100, splat64(a1 as u64), v111, v124, splat64(a7 as u64), a8, a9);
										v185 = lo::<1, 2>(v184);
										v187 = lo::<1, 2>(shr64(v184, (32u64 as u32) % 64));
										v188 = i78aac075b115c8ce(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v100, v111, v187, v185);
										(v197, v198, v199, v200) = (v100, v188, splat(if false { u32::MAX } else { 0 }), v20);
										'l29: loop {
											'b42: {
												v201 = any(&v197);
												if v201 {
													v206 = cne_r(v198, splat(4294967295u32 as u32));
													v207 = and_r(v197, v206);
													v208 = any(&v207);
													if v208 {
														v211 = ib91a203d0bb3e8e1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v207, splat64(a1 as u64), v111, v124, splat64(a7 as u64), a8, a9, v198);
														v212 = v211;
														v213 = and_r(v207, v212);
														v214 = bsl_r(v213, splat(if true { u32::MAX } else { 0 }), v199);
														v215 = orr_r(v200, v213);
														v216 = bic_r(v207, v215);
														v217 = bic_r(v216, v98);
														v218 = any(&v217);
														if v218 {
															v221 = if93147525b71a89c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v217, v111, v187, v185, v198);
															v222 = bsl_r(v217, v221, v198);
															(v197, v198, v199, v200) = (v217, v222, v214, v215);
															continue 'l29;
														} else {
															v203 = v214;
															break 'b42;
														}
													} else {
														v203 = v199;
														break 'b42;
													}
												} else {
													v203 = v199;
													break 'b42;
												}
											}
											if v101 {
												v225 = and_r(v203, splat(1));
												v226 = add_r(a9, splat(12u32 as u32));
												v229 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v100, v226), 1);
												v235 = cne_r(v225, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v229.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v236 = bic_r(v100, v235);
												v237 = bsl_r(v236, splat(0u32 as u32), splat(1u32 as u32));
												v195 = v237;
												break 'b30;
											} else {
												v195 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v190 = i9b2b0f80220f7a69(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v100, splat64(a1 as u64), v111, v124, splat64(a7 as u64), a8, a9);
										v191 = v190;
										v192 = bic_r(v100, v191);
										v193 = bsl_r(v192, splat(0u32 as u32), splat(1u32 as u32));
										v195 = v193;
										break 'b30;
									}
								}
								if v101 {
									'b52: {
										v240 = ceq_r(v195, splat(1u32 as u32));
										v243 = and_r(v240, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v244 = and_r(v100, v243);
										v245 = any(&v244);
										if v245 {
											if5a00f295791f145(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v244, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v251 = bsl_r(v100, v195, v99);
									v87 = v251;
									break 'b10;
								} else {
									v87 = v99;
									break 'b10;
								}
							} else {
								v87 = v99;
								break 'b10;
							}
						}
					}
				}
				v128 = add_r(a9, splat(24u32 as u32));
				v131 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v100, v128), 1);
				v132 = i26d4399e81b8a43b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v100, splat64(a1 as u64), v111, v124, splat64(a7 as u64), a8, a9);
				v133 = lo::<1, 2>(v132);
				v135 = lo::<1, 2>(shr64(v132, (32u64 as u32) % 64));
				v136 = i78aac075b115c8ce(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v100, v111, v135, v133);
				(v143, v144, v145) = (v100, v136, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v146 = any(&v143);
						if v146 {
							v152 = cne_r(v144, splat(4294967295u32 as u32));
							v153 = and_r(v143, v152);
							v154 = any(&v153);
							if v154 {
								'b39: {
									v157 = ib91a203d0bb3e8e1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v153, splat64(a1 as u64), v111, v124, splat64(a7 as u64), a8, a9, v144);
									v158 = v157;
									v159 = and_r(v153, v158);
									v160 = any(&v159);
									if v160 {
										'b45: {
											if ((a11 != 0u64)) {
												ie7ae27ee368f393c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v159, a7, a8, a11, add_r(a12, v145), (1i64 as i32), v131, v144);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v175 = bsl_r(v159, add_r(v145, splat(1u32 as u32)), v145);
										v166 = v175;
										break 'b39;
									} else {
										v166 = v145;
										break 'b39;
									}
								}
								v167 = bic_r(v153, v98);
								v168 = any(&v167);
								if v168 {
									v177 = if93147525b71a89c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v167, v111, v135, v133, v144);
									v178 = bsl_r(v167, v177, v144);
									(v143, v144, v145) = (v167, v178, v166);
									continue 'l19;
								} else {
									v148 = v166;
									break 'b28;
								}
							} else {
								v148 = v145;
								break 'b28;
							}
						} else {
							v148 = v145;
							break 'b28;
						}
					}
					v149 = bsl_r(v100, v148, v99);
					v87 = v149;
					break 'b10;
				}
			} else {
				v87 = v99;
				break 'b10;
			}
		} else {
			v87 = splat(v54 as u32);
			break 'b10;
		}
	}
	return v87;
}

