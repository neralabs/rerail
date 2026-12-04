//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `enc_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief176fbfc70de1e9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v23: R<2>;
	'b3: {
		v1 = k;
		v8 = 0i64;
		v9 = (((a1 as u64)) as *const u32).read_unaligned();
		v11 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v14 = and_r(a3, splat(if ((v9 == 0u32)) { u32::MAX } else { 0 }));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v14);
		v17 = any(&v15);
		if v17 {
			v20 = i1b0d1bee31a6c0a1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v15, a0, add_r(splat(v11 as u32), a2), 0u32);
			v23 = v20;
			break 'b3;
		} else {
			v23 = splat64(v8 as u64);
			break 'b3;
		}
	}
	return bsl_w(v16, splat64((0i64 as i64) as u64), v23);
}

/// `clif_f17_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief709f31211f362a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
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
	let mut v29: R<2>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v58: R<2>;
	'b3: {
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
			v29 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v34 = lda_u32(add64(a1, splat64((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v38 = lo::<1, 2>(shr64(mul64(v29, cat_w(v34, R([vdupq_n_u32(0); 1]))), (35u64 as u32) % 64));
			v43 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v47 = shl64(cat_w(add_r(v43, mul_r(v38, splat(64u32 as u32))), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
			v52 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v56 = orr_r(v47, cat_w(sub_r(a3, mul_r(v38, v52)), R([vdupq_n_u32(0); 1])));
			v60 = v56;
			break 'b3;
		} else {
			v58 = icb311cbd66d6183c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, v17, v22, a3);
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief814ff520c789c3(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: i64;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<1, 2>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	{ let i = words1(a1); stj_u32(v0, v29, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v31 = add_r(a1, splat(4u32 as u32));
	{ let i = words1(v31); stj_u32(v0, a3, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `wave_head_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefb97c48e4c45023(cx: Cx) {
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
	i2f807048c8697e68(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_place_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefcf86f82f272ef8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i7a335fafbb1a6f6a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieff710029ae68919(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v28: i64;
	let mut v30: i64;
	let mut v33: i64;
	let mut v36: i64;
	'b5: {
		v2 = k;
		v12 = a0.wrapping_add(176u64);
		v13 = (((v12 as u64)) as *const u64).read_unaligned();
		if ((v13 == 0u64)) {
			if ((a1 == 0u32)) {
				v33 = (((a0.wrapping_add(264u64) as u64)) as *const i64).read_unaligned();
				v30 = v33;
				break 'b5;
			} else {
				v36 = (((a0.wrapping_add(272u64) as u64)) as *const i64).read_unaligned();
				v30 = v36;
				break 'b5;
			}
		} else {
			v18 = (((v12 as u64)) as *const u64).read_unaligned();
			v20 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
			v22 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
			v28 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v2, v18, v20, ((((v22.wrapping_shr(((4u32.wrapping_mul(a1) as u64)) as u32) as u32)) & 15u32)));
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if01f7442eb293703(cx: Cx) {
	let mut v18: R<1>;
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
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v66: i64;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v81: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v95: u32;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u32;
	let mut v99: u32;
	let mut v104: u32;
	let mut v122: u32;
	let mut v126: u64;
	let mut v129: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: u64;
	let mut v148: u32;
	let mut v149: bool;
	let mut v163: R<1>;
	let mut v160: u32;
	let mut v161: bool;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: bool;
	let mut v164: bool;
	let mut v172: R<1>;
	let mut v168: u32;
	let mut v170: R<1>;
	let mut v185: u32;
	let mut v186: u64;
	let mut v188: u64;
	let mut v180: u32;
	let mut v174: i32;
	let mut v176: R<1>;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v269: R<1>;
	let mut v203: u32;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v274: u32;
	let mut v211: i64;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: u32;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v244: R<1>;
	let mut v246: R<2>;
	let mut v247: u64;
	let mut v248: u64;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v288: u32;
	let mut v255: u32;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v258: u64;
	let mut v260: R<1>;
	let mut v262: bool;
	let mut v296: u64;
	let mut v298: u64;
	let mut v300: u64;
	let mut v302: u64;
	let mut v303: u32;
	let mut v308: u32;
	let mut v324: u32;
	let mut v311: u32;
	let mut v312: R<2>;
	let mut v313: R<1>;
	let mut v314: u32;
	let mut v315: u32;
	let mut v316: u32;
	let mut v317: u32;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v336: R<1>;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v343: R<1>;
	let mut v345: R<1>;
	let mut v348: R<1>;
	let mut v349: R<2>;
	let mut v428: u32;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: u32;
	let mut v431: u32;
	let mut v432: R<1>;
	let mut v435: R<1>;
	let mut v360: u32;
	let mut v361: u32;
	let mut v364: u32;
	let mut v365: u32;
	let mut v366: u32;
	let mut v367: u32;
	let mut v369: u32;
	let mut v370: u32;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v416: u32;
	let mut v441: u32;
	let mut v443: u32;
	let mut v444: u64;
	let mut v445: u64;
	let mut v446: u32;
	let mut v384: R<2>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v455: u32;
	let mut v453: u32;
	let mut v389: bool;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v459: u32;
	let mut v462: u32;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v391: R<1>;
	let mut v392: u32;
	let mut v393: u32;
	let mut v395: u32;
	let mut v463: u64;
	let mut v464: u64;
	let mut v465: u64;
	let mut v467: u64;
	let mut v468: u32;
	let mut v472: bool;
	let mut v413: R<1>;
	let mut v476: u32;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: u32;
	let mut v480: bool;
	let mut v482: u32;
	let mut v485: u32;
	let mut v487: u32;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v543: u32;
	let mut v501: R<2>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v552: u64;
	let mut v554: u32;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v521: R<2>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v509: R<1>;
	let mut v510: u32;
	let mut v563: bool;
	let mut v557: u64;
	let mut v559: u32;
	let mut v536: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v573: u32;
	let mut v575: R<1>;
	let mut v677: u32;
	let mut v678: R<2>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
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
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: u32;
	let mut v709: u32;
	let mut v710: u32;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: u32;
	let mut v582: R<1>;
	let mut v586: u64;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v1413: u64;
	let mut v1414: u64;
	let mut v596: u32;
	let mut v729: R<1>;
	let mut v732: R<2>;
	let mut v734: R<2>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v740: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<2>;
	let mut v597: u64;
	let mut v611: u32;
	let mut v752: R<1>;
	let mut v753: R<2>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v758: R<1>;
	let mut v624: u32;
	let mut v760: R<2>;
	let mut v632: u32;
	let mut v764: R<1>;
	let mut v765: u32;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v831: R<2>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v636: u32;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v790: R<1>;
	let mut v791: R<2>;
	let mut v794: R<2>;
	let mut v795: R<1>;
	let mut v796: u32;
	let mut v798: R<2>;
	let mut v834: R<1>;
	let mut v835: u32;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v829: R<2>;
	let mut v647: u32;
	let mut v803: u32;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v851: R<1>;
	let mut v856: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: bool;
	let mut v1000: R<2>;
	let mut v865: u32;
	let mut v875: R<2>;
	let mut v876: R<1>;
	let mut v1004: R<1>;
	let mut v1005: u32;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1069: R<2>;
	let mut v1050: R<1>;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1053: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v657: u32;
	let mut v661: u32;
	let mut v662: u32;
	let mut v664: u32;
	let mut v667: u32;
	let mut v669: u32;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1015: R<1>;
	let mut v1016: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1021: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<2>;
	let mut v1034: R<2>;
	let mut v1035: R<1>;
	let mut v1036: u32;
	let mut v1072: R<1>;
	let mut v1073: u32;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1064: R<2>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v890: R<1>;
	let mut v892: R<1>;
	let mut v1042: u32;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1081: R<1>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1089: R<1>;
	let mut v1094: R<1>;
	let mut v1097: R<1>;
	let mut v1098: R<1>;
	let mut v1099: bool;
	let mut v1237: u32;
	let mut v1238: R<2>;
	let mut v1239: R<1>;
	let mut v1240: u32;
	let mut v1243: u32;
	let mut v1245: u32;
	let mut v1246: u32;
	let mut v906: R<1>;
	let mut v907: u32;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v1103: u32;
	let mut v1113: R<2>;
	let mut v1114: R<1>;
	let mut v1248: u32;
	let mut v1254: u32;
	let mut v1250: R<1>;
	let mut v1251: u32;
	let mut v1252: u32;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v923: R<1>;
	let mut v928: R<1>;
	let mut v929: R<2>;
	let mut v930: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v938: R<2>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v981: u32;
	let mut v956: R<2>;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v965: R<2>;
	let mut v969: u32;
	let mut v1255: u32;
	let mut v945: u32;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v972: u32;
	let mut v973: u32;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: R<1>;
	let mut v1128: R<1>;
	let mut v1130: R<1>;
	let mut v976: u64;
	let mut v977: u32;
	let mut v979: u32;
	let mut v1143: R<1>;
	let mut v1144: u32;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1162: R<1>;
	let mut v1163: R<1>;
	let mut v1164: R<1>;
	let mut v1261: R<1>;
	let mut v1262: R<1>;
	let mut v1296: R<1>;
	let mut v1297: R<1>;
	let mut v1299: R<1>;
	let mut v1300: R<1>;
	let mut v1301: R<1>;
	let mut v1302: R<1>;
	let mut v1304: R<1>;
	let mut v1305: R<1>;
	let mut v1306: R<1>;
	let mut v1307: R<1>;
	let mut v1308: R<1>;
	let mut v1312: R<1>;
	let mut v1313: R<1>;
	let mut v1317: R<1>;
	let mut v1318: R<1>;
	let mut v1319: R<1>;
	let mut v1320: R<1>;
	let mut v1321: R<1>;
	let mut v1327: R<1>;
	let mut v1328: R<1>;
	let mut v992: u32;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v1154: R<1>;
	let mut v1155: R<1>;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1160: R<1>;
	let mut v1165: R<1>;
	let mut v1166: R<2>;
	let mut v1167: R<1>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1175: R<2>;
	let mut v1176: R<1>;
	let mut v1177: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1218: u32;
	let mut v1193: R<2>;
	let mut v1197: R<1>;
	let mut v1198: R<1>;
	let mut v1202: R<2>;
	let mut v1206: u32;
	let mut v1263: u64;
	let mut v1264: u64;
	let mut v1265: u32;
	let mut v1266: u32;
	let mut v1275: u32;
	let mut v1278: R<1>;
	let mut v1279: bool;
	let mut v1339: R<1>;
	let mut v1340: R<1>;
	let mut v1329: R<2>;
	let mut v1330: R<1>;
	let mut v1331: u32;
	let mut v1332: u32;
	let mut v1333: R<2>;
	let mut v1334: R<1>;
	let mut v1335: u32;
	let mut v1336: u32;
	let mut v1182: u32;
	let mut v1140: R<2>;
	let mut v1209: u32;
	let mut v1210: u32;
	let mut v1287: R<1>;
	let mut v1343: R<2>;
	let mut v1348: R<1>;
	let mut v1349: bool;
	let mut v1351: R<1>;
	let mut v1352: R<1>;
	let mut v1356: R<1>;
	let mut v1360: bool;
	let mut v1405: u32;
	let mut v1213: u64;
	let mut v1214: u32;
	let mut v1216: u32;
	let mut v1290: u32;
	let mut v1365: R<1>;
	let mut v1374: u32;
	let mut v1229: u32;
	let mut v1368: u32;
	let mut v1375: R<1>;
	let mut v1376: u32;
	let mut v1377: R<1>;
	let mut v1379: R<2>;
	let mut v1381: R<1>;
	let mut v1382: R<1>;
	let mut v1389: R<1>;
	let mut v1390: bool;
	let mut v1394: u32;
	'b5: {
		v18 = R([vdupq_n_u32(u32::MAX); 1]);
		v19 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(3) as u64);
		v23 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v45 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v46 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v47 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v51 = R([vdupq_n_u32(0); 1]);
		v52 = (cx.tg as u64 + 0);
		v53 = (cx.tg as u64 + 272);
		v54 = 0u32;
		v66 = 0i64;
		v75 = (((v22.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v77 = (((v22.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v78 = (((v22 as u64)) as *const u32).read_unaligned();
		if ((v46 != 0)) {
			v81 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v85 = (((v46.wrapping_add((((v47 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v81 >= v85)) {
				return;
			} else {
				v90 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v95 = (((v46.wrapping_add((((v47.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v90 >= v95)) {
					return;
				} else {
					v99 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v104 = (((v46.wrapping_add((((v47.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v99 >= v104)) {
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
	v109 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v110 = iota(cx.lid0);
	v111 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v112 = (cx.fp as u64 + 16896);
	v113 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v19, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45);
	v115 = (cx.fp as u64 + 54784);
	{ let f = [(v115 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v113 as u64) as *mut u8, 176); }
	{ let f = [(v113 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v112 as u64) as *mut u8, 176); }
	v118 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v24, v22, v109);
	if ((v118 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v122 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v24, v22, v118);
			v126 = v20.wrapping_add((((v118.wrapping_mul(v75) as u64)).wrapping_mul(4u64)));
			v129 = v21.wrapping_add(((v118.wrapping_mul(v77) as u64)));
			v135 = ((v118.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v136 = v23.wrapping_add(v135);
			v137 = v24.wrapping_add(v135);
			v138 = v109.wrapping_sub(v122);
			v140 = ceq_r(v110, splat(0u32 as u32));
			v141 = any(&v140);
			if v141 {
				'b17: {
					v143 = v52.wrapping_add(0u64);
					v148 = (((v136.wrapping_add((((0u32.wrapping_add(v78) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v149 = (v138 >= v148);
					if v149 {
						v163 = splat(if v149 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v160 = (((v137.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v161 = (v160 != 0u32);
							if v161 {
								v172 = splat(if v161 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v168 = (((v137.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v170 = bsl_r(v140, splat(if ((v168 != 0u32)) { u32::MAX } else { 0 }), splat(if v161 { u32::MAX } else { 0 }));
								v172 = v170;
								break 'b24;
							}
						}
						v174 = (words1(and_r(v172, splat(1)))[first(&v140)] as i32);
						v176 = bsl_r(v140, splat(if ((v174 != 0)) { u32::MAX } else { 0 }), splat(if v149 { u32::MAX } else { 0 }));
						v163 = v176;
						break 'b17;
					}
				}
				'b27: {
					v164 = (words1(v163)[first(&v140)] != 0);
					if v164 {
						v180 = 1u32;
						break 'b27;
					} else {
						v180 = 0u32;
						break 'b27;
					}
				}
				(((v143 as u64)) as *mut u32).write_unaligned(v180);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v153 = v52.wrapping_add(0u64);
		v154 = (((v153 as u64)) as *const u32).read_unaligned();
		v155 = (v154 != 0u32);
		if v155 {
			return;
		} else {
			v185 = (((v126.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v186 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v112, v185);
			v188 = (((v186.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v188 != 18446744073709551615u64)) {
				return;
			} else {
				'b32: {
					v193 = (((v126.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v194 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v112, v193);
					v196 = (((v126.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v197 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v18, v112, v196);
					if v141 {
						if v141 {
							v232 = v197.wrapping_add(328u64);
							v233 = (((v232 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v233 as u32)))) {
								(v203, v204, v205, v206) = (0u32, splat64(v66 as u64), splat(v54 as u32), splat(v54 as u32));
								'l36: loop {
									'b42: {
										v211 = (((v197.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v203)) as u64))) as u64)) as *const i64).read_unaligned();
										v212 = bsl_w(v140, splat64(v211 as u64), v204);
										v213 = lo::<1, 2>(v212);
										v214 = fla(cx.fp as u64 + 38400, 16);
										zrob((cx.fp as u64 + 38400), &v140, 16);
										{ let i = words1(iota(0)); stj_u32(v140, splat(0u32 as u32), |j| (((cx.fp as u64 + 38400)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v217 = fla(cx.fp as u64 + 38404, 16);
										{ let i = words1(iota(0)); stj_u32(v140, splat(0u32 as u32), |j| (((cx.fp as u64 + 38404)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v219 = fla(cx.fp as u64 + 38408, 16);
										{ let i = words1(iota(0)); stj_u32(v140, splat(0u32 as u32), |j| (((cx.fp as u64 + 38408)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v221 = fla(cx.fp as u64 + 38412, 16);
										{ let i = words1(iota(0)); stj_u32(v140, splat(0u32 as u32), |j| (((cx.fp as u64 + 38412)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v223 = (words1(v213)[first(&v140)] as u32);
										v224 = ib5371e5676834e6b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v140, v194, splat(v223 as u32), 0u32, v214);
										v225 = bsl_r(v140, v224, v205);
										v227 = ceq_r(v225, splat(4294967295u32 as u32));
										v228 = and_r(v140, v227);
										v229 = bic_r(v140, v228);
										v230 = any(&v229);
										if v230 {
											{ let i = words1(v225); stj_u32(v229, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v244 = add_r(v225, splat(8u32 as u32));
											v246 = add64(splat64(v194 as u64), cat_w(v244, R([vdupq_n_u32(0); 1])));
											v247 = v194.wrapping_add(376u64);
											v248 = (((v247 as u64)) as *const u64).read_unaligned();
											{ let i = words1(v244); stj_u32(v229, splat(((v248 as u32)) as u32), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											(((v247 as u64)) as *mut u64).write_unaligned((l64(cat_w(v225, R([vdupq_n_u32(0); 1])))[last(&v229)] as u64));
											break 'b42;
										} else {
											break 'b42;
										}
									}
									if v141 {
										v255 = v203.wrapping_add(1u32);
										if v141 {
											v258 = (((v232 as u64)) as *const u64).read_unaligned();
											v260 = bsl_r(v140, splat(((v258 as u32)) as u32), v206);
											v262 = (words1(clt_r(splat(v255 as u32), v260))[first(&v140)] != 0);
											if v262 {
												(v203, v204, v205, v206) = (v255, v212, v225, v260);
												continue 'l36;
											} else {
												break 'b32;
											}
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								}
							} else {
								break 'b32;
							}
						} else {
							break 'b32;
						}
					} else {
						break 'b32;
					}
				}
				(v267, v268, v269) = (v18, 0u32, v51);
				'l35: loop {
					'b41: {
						v274 = (((base_on(&v267, (v186.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v268)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						if ((v274 == 4294967295u32)) {
							v280 = orr_r(v269, v267);
							v283 = v280;
							break 'b41;
						} else {
							v283 = v269;
							break 'b41;
						}
					}
					'b49: {
						v284 = bic_r(v267, v283);
						v285 = any(&v284);
						if v285 {
							v288 = if any(&v284) { v268.wrapping_add(1u32) } else { v268 };
							if v285 {
								if ((v288 < 8u32)) {
									(v267, v268, v269) = (v284, v288, v283);
									continue 'l35;
								} else {
									break 'b49;
								}
							} else {
								break 'b49;
							}
						} else {
							break 'b49;
						}
					}
					v277 = bic_r(v18, v283);
					v278 = any(&v277);
					if v278 {
						'b62: {
							v296 = (cx.fp as u64 + 37888);
							{ let f = [(v112 as u64); 16]; core::ptr::copy(f[first(&v277)] as *const u8, (v296 as u64) as *mut u8, 176); }
							v298 = (((v129 as u64)) as *const u64).read_unaligned();
							v300 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v277, v296, ((v298 as u32)));
							v302 = (((v300.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v303 = (v302 as u32);
							v308 = (((v186.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v303)) as u64))) as u64)) as *const u32).read_unaligned();
							if v278 {
								if ((0u32 < v303)) {
									(v311, v312, v313, v314, v315, v316, v317) = (0u32, splat64(v66 as u64), splat(v54 as u32), v54, v54, v54, 0u32);
									'l63: loop {
										'b69: {
											v318 = add_r(splat(v311 as u32), v110);
											v319 = clt_r(v318, splat(v303 as u32));
											v320 = v319;
											v321 = and_r(v277, v320);
											v322 = any(&v321);
											if v322 {
												v336 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v318), splat(0u32 as u32))));
												v339 = ld_u64((0u64.wrapping_add((v300 as u64))) as *const u8, ix_on(v321, v336), 1);
												v341 = bsl_w(v321, v339, v312);
												v343 = id869b839ddb2bd80(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v321, v194, (lo::<1, 2>(v341)));
												v345 = bsl_r(v321, ceq_r(v343, splat(4294967295u32 as u32)), v319);
												(v348, v349) = (v345, v341);
												break 'b69;
											} else {
												(v348, v349) = (v319, v312);
												break 'b69;
											}
										}
										'b75: {
											v350 = v348;
											v351 = and_r(v277, v350);
											v352 = bic_r(v277, v350);
											v354 = bsl_r(v352, splat(0u32 as u32), bsl_r(v351, splat(1u32 as u32), v313));
											v355 = and_r(v110, splat(15));
											v356 = R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-4))));
											v357 = v111.checked_div(16u32).unwrap_or(0);
											if ((v357 <= 1u32)) {
												v360 = { let v = words1(v354); let b = bits(&v277); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
												v361 = if any(&v277) { v360 } else { v314 };
												(v364, v365, v366) = (v361, v315, v316);
												break 'b75;
											} else {
												if v278 {
													'b87: {
														v369 = { let v = words1(v354); let b = bits(&v277); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v370 = if any(&v277) { v369 } else { v315 };
														v372 = ceq_r(v355, splat(0u32 as u32));
														v373 = and_r(v277, v372);
														v374 = any(&v373);
														if v374 {
															{ let i = words1(v356); stj_u32(v373, splat(v370 as u32), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b87;
														} else {
															break 'b87;
														}
													}
													v384 = fla(cx.fp as u64 + 39936, 4);
													{ let i = words1(iota(0)); stj_u32(v277, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													(v387, v388) = (v277, v355);
													'l92: loop {
														'b100: {
															v389 = any(&v387);
															if v389 {
																v398 = clt_r(v388, splat(v357 as u32));
																v399 = and_r(v387, v398);
																v400 = any(&v399);
																if v400 {
																	v406 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v399, v388), 4);
																	v407 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v399, add_r(v407, v406), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	if v400 {
																		v413 = bsl_r(v399, add_r(v388, splat(16u32 as u32)), v388);
																		(v387, v388) = (v399, v413);
																		continue 'l92;
																	} else {
																		break 'b100;
																	}
																} else {
																	break 'b100;
																}
															} else {
																break 'b100;
															}
														}
														v391 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
														v392 = { let v = words1(v391); let b = bits(&v277); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
														v393 = if any(&v277) { v392 } else { v316 };
														v395 = if any(&v277) { v393 } else { v314 };
														(v364, v365, v366) = (v395, v370, v393);
														break 'b75;
													}
												} else {
													(v364, v365, v366) = (v314, v315, v316);
													break 'b75;
												}
											}
										}
										v367 = v317.wrapping_add(v364);
										if v278 {
											v416 = v311.wrapping_add(v111);
											if v278 {
												if ((v416 < v303)) {
													(v311, v312, v313, v314, v315, v316, v317) = (v416, v349, v354, v364, v365, v366, v367);
													continue 'l63;
												} else {
													v324 = v367;
													break 'b62;
												}
											} else {
												v324 = v367;
												break 'b62;
											}
										} else {
											v324 = v367;
											break 'b62;
										}
									}
								} else {
									v324 = 0u32;
									break 'b62;
								}
							} else {
								v324 = 0u32;
								break 'b62;
							}
						}
						'b68: {
							v325 = and_r(v277, v140);
							v326 = any(&v325);
							if v326 {
								(((v153 as u64)) as *mut u32).write_unaligned(v324);
								break 'b68;
							} else {
								break 'b68;
							}
						}
						'b74: {
							v428 = (((v153 as u64)) as *const u32).read_unaligned();
							if v326 {
								v431 = i43897a8d6c32ca87(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v325, v194, v428);
								v432 = bsl_r(v325, splat(v431 as u32), splat(0u32 as u32));
								v435 = v432;
								break 'b74;
							} else {
								v435 = splat(0u32 as u32);
								break 'b74;
							}
						}
						'b84: {
							if v326 {
								(((v153 as u64)) as *mut u32).write_unaligned((words1(v435)[last(&v325)] as u32));
								break 'b84;
							} else {
								break 'b84;
							}
						}
						'b93: {
							v441 = (((v153 as u64)) as *const u32).read_unaligned();
							v443 = i2518f02a26a37d22(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v277, v194, v428);
							v444 = v194.wrapping_add(360u64);
							v445 = (((v444 as u64)) as *const u64).read_unaligned();
							v446 = (v445 as u32);
							if ((v446 == 0u32)) {
								v455 = 0u32;
								break 'b93;
							} else {
								v453 = (((v194.wrapping_add(((v446.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v455 = v453;
								break 'b93;
							}
						}
						'b101: {
							if ((v443 != v455)) {
								v459 = 32u32.wrapping_add(4u32.wrapping_mul(v443));
								v462 = v459;
								break 'b101;
							} else {
								v462 = 0u32;
								break 'b101;
							}
						}
						'b106: {
							v463 = v194.wrapping_add(352u64);
							v464 = (((v463 as u64)) as *const u64).read_unaligned();
							v465 = 384u64.wrapping_add(v464);
							v467 = v465.wrapping_add(((v462 as u64)));
							v468 = v428.wrapping_sub(v441);
							v472 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v277, v137, 12u32, v467.wrapping_add((((v468 as u64)).wrapping_mul(64u64))));
							if v472 {
								v476 = 1u32;
								break 'b106;
							} else {
								v476 = 0u32;
								break 'b106;
							}
						}
						'b109: {
							v477 = and_r(v110, splat(15));
							v478 = R(core::array::from_fn(|r| vshlq_u32(v110.0[r], vdupq_n_s32(-4))));
							v479 = v111.checked_div(16u32).unwrap_or(0);
							v480 = (v479 <= 1u32);
							if v480 {
								v482 = { let v = words1(splat(v476 as u32)); let b = bits(&v277); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v485 = v482;
								break 'b109;
							} else {
								if v278 {
									'b117: {
										v487 = { let v = words1(splat(v476 as u32)); let b = bits(&v277); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
										v489 = ceq_r(v477, splat(0u32 as u32));
										v490 = and_r(v277, v489);
										v491 = any(&v490);
										if v491 {
											{ let i = words1(v478); stj_u32(v490, splat(v487 as u32), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b117;
										} else {
											break 'b117;
										}
									}
									v501 = fla(cx.fp as u64 + 39936, 4);
									{ let i = words1(iota(0)); stj_u32(v277, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									(v504, v505, v506) = (v277, v477, splat(v54 as u32));
									'l120: loop {
										'b129: {
											v507 = any(&v504);
											if v507 {
												v514 = clt_r(v505, splat(v479 as u32));
												v515 = and_r(v504, v514);
												v516 = any(&v515);
												if v516 {
													v521 = add64(splat64(v52 as u64), mul64(cat_w(v505, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v522 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v515, v505), 4);
													v523 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
													v525 = clt_r(v522, v523);
													v526 = and_r(v515, v525);
													v527 = bic_r(v515, v525);
													v528 = ld_u32(base_on(&v526, 0u64.wrapping_add((v52 as u64))), ix_on(v526, v505), 4);
													v529 = bsl_r(v526, v528, v506);
													v530 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
													v531 = bsl_r(v527, v530, v529);
													{ let i = words1(iota(0)); stj_u32(v515, v531, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													if v516 {
														v536 = bsl_r(v515, add_r(v505, splat(16u32 as u32)), v505);
														(v504, v505, v506) = (v515, v536, v531);
														continue 'l120;
													} else {
														break 'b129;
													}
												} else {
													break 'b129;
												}
											} else {
												break 'b129;
											}
										}
										v509 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
										v510 = { let v = words1(v509); let b = bits(&v277); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
										v485 = v510;
										break 'b109;
									}
								} else {
									v485 = v54;
									break 'b109;
								}
							}
						}
						'b116: {
							if v326 {
								(((v153 as u64)) as *mut u32).write_unaligned(v485);
								break 'b116;
							} else {
								break 'b116;
							}
						}
						v543 = (((v153 as u64)) as *const u32).read_unaligned();
						if ((v543 == 0u32)) {
							return;
						} else {
							if v278 {
								'b131: {
									if ((v462 != 0u32)) {
										v552 = (((v463 as u64)) as *const u64).read_unaligned();
										v554 = 384u32.wrapping_add(((v552 as u32)));
										(v561, v562) = (v277, v110);
										'l130: loop {
											'b140: {
												v563 = any(&v561);
												if v563 {
													v568 = clt_r(v562, splat(v443 as u32));
													v569 = and_r(v561, v568);
													v570 = any(&v569);
													if v570 {
														v573 = v554.wrapping_add(32u32);
														v575 = add_r(splat(v573 as u32), mul_r(splat(4u32 as u32), v562));
														{ let i = words1(v575); stj_u32(v569, splat(0u32 as u32), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														if v570 {
															v582 = bsl_r(v569, add_r(v562, splat(v111 as u32)), v562);
															(v561, v562) = (v569, v582);
															continue 'l130;
														} else {
															break 'b140;
														}
													} else {
														break 'b140;
													}
												} else {
													break 'b140;
												}
											}
											'b153: {
												if v326 {
													'b159: {
														v586 = v194.wrapping_add(((v554 as u64)));
														(((v586 as u64)) as *mut u32).write_unaligned(0u32);
														(((v194.wrapping_add(((v554.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
														if v326 {
															v596 = 0u32;
															'l158: loop {
																v597 = v586.wrapping_add(8u64);
																(((v597.wrapping_add(((2u32.wrapping_mul(v596) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
																if v326 {
																	v624 = v596.wrapping_add(1u32);
																	if v326 {
																		if ((v624 < 4u32)) {
																			v596 = v624;
																			continue 'l158;
																		} else {
																			break 'b159;
																		}
																	} else {
																		break 'b159;
																	}
																} else {
																	break 'b159;
																}
															}
														} else {
															break 'b159;
														}
													}
													(((v194.wrapping_add(((v554.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v443);
													(((v194.wrapping_add(((v554.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													v611 = v554.wrapping_add(32u32);
													(((v463 as u64)) as *mut u64).write_unaligned(((v611.wrapping_add(4u32.wrapping_mul(v443)).wrapping_sub(384u32) as u64)));
													(((v444 as u64)) as *mut u64).write_unaligned(((v554 as u64)));
													(((v194.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
													if v326 {
														if ((384u32 < v554)) {
															v632 = 384u32;
															'l177: loop {
																'b193: {
																	v636 = (((v194.wrapping_add(((v632.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v636 <= 4u32)) {
																		v647 = (((v194.wrapping_add(((v632 as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v647 != 4294967295u32)) {
																			id199b45ac830ff2e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v325, v194, v632);
																			break 'b193;
																		} else {
																			break 'b193;
																		}
																	} else {
																		break 'b193;
																	}
																}
																if v326 {
																	v657 = (((v194.wrapping_add(((v632.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v661 = (((v194.wrapping_add(((v632.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v662 = v632.wrapping_add(32u32);
																	v664 = 4u32.wrapping_mul(v657).wrapping_add(7u32);
																	v667 = v662.wrapping_add(((v664 & ((!7u32)))));
																	v669 = v667.wrapping_add(8u32.wrapping_mul(v661));
																	if v326 {
																		if ((v669 < v554)) {
																			v632 = v669;
																			continue 'l177;
																		} else {
																			break 'b153;
																		}
																	} else {
																		break 'b153;
																	}
																} else {
																	break 'b153;
																}
															}
														} else {
															break 'b153;
														}
													} else {
														break 'b153;
													}
												} else {
													break 'b153;
												}
											}
											break 'b131;
										}
									} else {
										break 'b131;
									}
								}
								'b143: {
									v557 = (((v463 as u64)) as *const u64).read_unaligned();
									v559 = 384u32.wrapping_add(((v557 as u32)));
									if v278 {
										if ((0u32 < v303)) {
											(v677, v678, v679, v680, v681, v682, v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713) = (0u32, splat64(v66 as u64), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), 0u32, v54, v54, splat(v54 as u32), splat(v54 as u32), 0u32);
											'l148: loop {
												'b160: {
													v714 = add_r(splat(v677 as u32), v110);
													v715 = clt_r(v714, splat(v303 as u32));
													v716 = v715;
													v717 = and_r(v277, v716);
													v718 = any(&v717);
													if v718 {
														v729 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v714), splat(0u32 as u32))));
														v732 = ld_u64((0u64.wrapping_add((v300 as u64))) as *const u8, ix_on(v717, v729), 1);
														v734 = bsl_w(v717, v732, v678);
														v736 = bsl_r(v717, (lo::<1, 2>(v734)), splat(0u32 as u32));
														v737 = id869b839ddb2bd80(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v717, v194, v736);
														v738 = bsl_r(v717, v737, splat(4294967295u32 as u32));
														v740 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v714));
														v743 = ld_u32((0u64.wrapping_add((v186 as u64))) as *const u8, ix_on(v717, v740), 1);
														v744 = bsl_r(v717, v743, splat(0u32 as u32));
														(v747, v748, v749, v750) = (v738, v744, v736, v734);
														break 'b160;
													} else {
														(v747, v748, v749, v750) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v678);
														break 'b160;
													}
												}
												'b182: {
													v752 = and_r(v715, ceq_r(v747, splat(4294967295u32 as u32)));
													v753 = fla(cx.fp as u64 + 34816, 8);
													v754 = v752;
													v755 = and_r(v277, v754);
													v756 = bic_r(v277, v754);
													v758 = bsl_r(v756, splat(0u32 as u32), bsl_r(v755, splat(1u32 as u32), v679));
													if v480 {
														'b179: {
															v760 = fla(cx.fp as u64 + 39936, 4);
															{ let i = words1(iota(0)); stj_u32(v277, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v278 {
																(v764, v765, v766, v767) = (v758, 1u32, v680, v681);
																'l178: loop {
																	v768 = { let v = words1(v764); let l = words1(splat(v765 as u32)); let b = bits(&v277); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v769 = iota(cx.lid0 % 32);
																	v771 = cge_r(v769, splat(v765 as u32));
																	v772 = and_r(v277, v771);
																	v773 = bic_r(v277, v771);
																	v775 = bsl_r(v773, v764, bsl_r(v772, v768, v766));
																	v776 = bsl_r(v277, v775, v767);
																	v778 = cge_r(v477, splat(v765 as u32));
																	v779 = and_r(v277, v778);
																	v781 = bsl_r(v779, add_r(v764, v776), v764);
																	if v278 {
																		v803 = v765.wrapping_shl(1u32 as u32);
																		if v278 {
																			if ((v803 < 16u32)) {
																				(v764, v765, v766, v767) = (v781, v803, v775, v776);
																				continue 'l178;
																			} else {
																				(v783, v784, v785) = (v781, v775, v776);
																				break 'b179;
																			}
																		} else {
																			(v783, v784, v785) = (v781, v775, v776);
																			break 'b179;
																		}
																	} else {
																		(v783, v784, v785) = (v781, v775, v776);
																		break 'b179;
																	}
																}
															} else {
																(v783, v784, v785) = (v758, v680, v681);
																break 'b179;
															}
														}
														v786 = bsl_r(v277, v783, v682);
														v787 = { let v = words1(v786); let l = words1(splat(15u32 as u32)); let b = bits(&v277); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v788 = bsl_r(v277, v787, v683);
														{ let i = words1(iota(0)); stj_u32(v277, v788, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v790 = bsl_r(v277, v783, v684);
														v791 = fla(cx.fp as u64 + 39680, 8);
														{ let i = words1(iota(0)); stj_u32(v277, sub_r(v790, v758), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v794 = fla(cx.fp as u64 + 39684, 8);
														v795 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
														v796 = (((cx.fp as u64 + 39936).wrapping_add(first(&v277) as u64 * 4)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stj_u32(v277, splat(v796 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v798 = fla(cx.fp as u64 + 40960, 8);
														cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 39680), &v277, 8);
														(v811, v812, v813, v814, v815, v816, v817, v818, v819, v820, v821, v822, v823, v824) = (v784, v785, v786, v788, v790, v685, v686, v687, v688, v689, v690, v691, v692, v693);
														break 'b182;
													} else {
														if v278 {
															'b188: {
																v831 = fla(cx.fp as u64 + 39936, 4);
																if v278 {
																	(v834, v835, v836, v837) = (v758, 1u32, v685, v686);
																	'l187: loop {
																		v838 = { let v = words1(v834); let l = words1(splat(v835 as u32)); let b = bits(&v277); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v839 = iota(cx.lid0 % 32);
																		v841 = cge_r(v839, splat(v835 as u32));
																		v842 = and_r(v277, v841);
																		v843 = bic_r(v277, v841);
																		v845 = bsl_r(v843, v834, bsl_r(v842, v838, v836));
																		v846 = bsl_r(v277, v845, v837);
																		v848 = cge_r(v477, splat(v835 as u32));
																		v849 = and_r(v277, v848);
																		v851 = bsl_r(v849, add_r(v834, v846), v834);
																		if v278 {
																			v865 = v835.wrapping_shl(1u32 as u32);
																			if v278 {
																				if ((v865 < 16u32)) {
																					(v834, v835, v836, v837) = (v851, v865, v845, v846);
																					continue 'l187;
																				} else {
																					(v853, v854, v855) = (v851, v845, v846);
																					break 'b188;
																				}
																			} else {
																				(v853, v854, v855) = (v851, v845, v846);
																				break 'b188;
																			}
																		} else {
																			(v853, v854, v855) = (v851, v845, v846);
																			break 'b188;
																		}
																	}
																} else {
																	(v853, v854, v855) = (v758, v685, v686);
																	break 'b188;
																}
															}
															'b210: {
																v856 = bsl_r(v277, v853, v687);
																{ let i = words1(iota(0)); stj_u32(v277, v856, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																v859 = ceq_r(v477, splat(15u32 as u32));
																v860 = and_r(v277, v859);
																v861 = any(&v860);
																if v861 {
																	v875 = add64(splat64(v52 as u64), mul64(cat_w(v478, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v876 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(v478); stj_u32(v860, v876, |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b210;
																} else {
																	break 'b210;
																}
															}
															'b258: {
																if ((v479 <= 16u32)) {
																	'b244: {
																		v884 = clt_r(v477, splat(v479 as u32));
																		v885 = and_r(v277, v884);
																		v886 = bic_r(v277, v884);
																		v890 = ld_u32(base_on(&v885, 0u64.wrapping_add((v52 as u64))), ix_on(v885, v477), 4);
																		v892 = bsl_r(v886, splat(0u32 as u32), bsl_r(v885, v890, v688));
																		if v278 {
																			(v906, v907, v908, v909) = (v892, 1u32, v689, v690);
																			'l243: loop {
																				v910 = { let v = words1(v906); let l = words1(splat(v907 as u32)); let b = bits(&v277); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																				v911 = iota(cx.lid0 % 32);
																				v913 = cge_r(v911, splat(v907 as u32));
																				v914 = and_r(v277, v913);
																				v915 = bic_r(v277, v913);
																				v917 = bsl_r(v915, v906, bsl_r(v914, v910, v908));
																				v918 = bsl_r(v277, v917, v909);
																				v920 = cge_r(v477, splat(v907 as u32));
																				v921 = and_r(v277, v920);
																				v923 = bsl_r(v921, add_r(v906, v918), v906);
																				if v278 {
																					v945 = v907.wrapping_shl(1u32 as u32);
																					if v278 {
																						if ((v945 < 16u32)) {
																							(v906, v907, v908, v909) = (v923, v945, v917, v918);
																							continue 'l243;
																						} else {
																							(v925, v926, v927) = (v923, v917, v918);
																							break 'b244;
																						}
																					} else {
																						(v925, v926, v927) = (v923, v917, v918);
																						break 'b244;
																					}
																				} else {
																					(v925, v926, v927) = (v923, v917, v918);
																					break 'b244;
																				}
																			}
																		} else {
																			(v925, v926, v927) = (v892, v689, v690);
																			break 'b244;
																		}
																	}
																	v928 = bsl_r(v277, v925, v691);
																	v929 = fla(cx.fp as u64 + 39680, 8);
																	v930 = sub_r(v928, v892);
																	v932 = { let v = words1(v930); let l = words1(and_r(v478, splat(15u32 as u32))); let b = bits(&v277); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v933 = bsl_r(v277, v932, v692);
																	v934 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v277, sub_r(add_r(v933, v934), v758), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v938 = fla(cx.fp as u64 + 39684, 8);
																	v939 = { let v = words1(v928); let l = words1(splat(15u32 as u32)); let b = bits(&v277); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v940 = bsl_r(v277, v939, v693);
																	{ let i = words1(iota(0)); stj_u32(v277, v940, |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v895, v896, v897, v898, v899, v900) = (v892, v926, v927, v928, v933, v940);
																	break 'b258;
																} else {
																	'b247: {
																		if v326 {
																			'b261: {
																				if v326 {
																					if ((0u32 < v479)) {
																						(v972, v973) = (0u32, 0u32);
																						'l271: loop {
																							v976 = v52.wrapping_add((((v972 as u64)).wrapping_mul(4u64)));
																							v977 = (((v976 as u64)) as *const u32).read_unaligned();
																							(((v976 as u64)) as *mut u32).write_unaligned(v973);
																							v979 = v973.wrapping_add(v977);
																							if v326 {
																								v992 = v972.wrapping_add(1u32);
																								if v326 {
																									if ((v992 < v479)) {
																										(v972, v973) = (v992, v979);
																										continue 'l271;
																									} else {
																										v981 = v979;
																										break 'b261;
																									}
																								} else {
																									v981 = v979;
																									break 'b261;
																								}
																							} else {
																								v981 = v979;
																								break 'b261;
																							}
																						}
																					} else {
																						v981 = 0u32;
																						break 'b261;
																					}
																				} else {
																					v981 = 0u32;
																					break 'b261;
																				}
																			}
																			(((v52.wrapping_add((((v479 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v981);
																			break 'b247;
																		} else {
																			break 'b247;
																		}
																	}
																	v956 = fla(cx.fp as u64 + 39680, 8);
																	v960 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v277, v478), 4);
																	v961 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v277, sub_r(add_r(v960, v961), v758), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v965 = fla(cx.fp as u64 + 39684, 8);
																	v969 = (((v52.wrapping_add((((v479 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stj_u32(v277, splat(v969 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v895, v896, v897, v898, v899, v900) = (v688, v689, v690, v691, v692, v693);
																	break 'b258;
																}
															}
															v902 = fla(cx.fp as u64 + 39680, 8);
															v903 = fla(cx.fp as u64 + 40960, 8);
															cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 39680), &v277, 8);
															(v811, v812, v813, v814, v815, v816, v817, v818, v819, v820, v821, v822, v823, v824) = (v680, v681, v682, v683, v684, v854, v855, v856, v895, v896, v897, v898, v899, v900);
															break 'b182;
														} else {
															(v811, v812, v813, v814, v815, v816, v817, v818, v819, v820, v821, v822, v823, v824) = (v680, v681, v682, v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693);
															break 'b182;
														}
													}
												}
												'b215: {
													v825 = fla(cx.fp as u64 + 40960, 8);
													v826 = fla(cx.fp as u64 + 35072, 8);
													cpyb((cx.fp as u64 + 35072), (cx.fp as u64 + 40960), &v277, 8);
													cpyb((cx.fp as u64 + 34816), (cx.fp as u64 + 35072), &v277, 8);
													v829 = fla(cx.fp as u64 + 35328, 8);
													if v480 {
														'b212: {
															v1000 = fla(cx.fp as u64 + 39936, 4);
															{ let i = words1(iota(0)); stj_u32(v277, splat(0u32 as u32), |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															if v278 {
																(v1004, v1005, v1006, v1007) = (v748, 1u32, v694, v695);
																'l211: loop {
																	v1008 = { let v = words1(v1004); let l = words1(splat(v1005 as u32)); let b = bits(&v277); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																	v1009 = iota(cx.lid0 % 32);
																	v1011 = cge_r(v1009, splat(v1005 as u32));
																	v1012 = and_r(v277, v1011);
																	v1013 = bic_r(v277, v1011);
																	v1015 = bsl_r(v1013, v1004, bsl_r(v1012, v1008, v1006));
																	v1016 = bsl_r(v277, v1015, v1007);
																	v1018 = cge_r(v477, splat(v1005 as u32));
																	v1019 = and_r(v277, v1018);
																	v1021 = bsl_r(v1019, add_r(v1004, v1016), v1004);
																	if v278 {
																		v1042 = v1005.wrapping_shl(1u32 as u32);
																		if v278 {
																			if ((v1042 < 16u32)) {
																				(v1004, v1005, v1006, v1007) = (v1021, v1042, v1015, v1016);
																				continue 'l211;
																			} else {
																				(v1023, v1024, v1025) = (v1021, v1015, v1016);
																				break 'b212;
																			}
																		} else {
																			(v1023, v1024, v1025) = (v1021, v1015, v1016);
																			break 'b212;
																		}
																	} else {
																		(v1023, v1024, v1025) = (v1021, v1015, v1016);
																		break 'b212;
																	}
																}
															} else {
																(v1023, v1024, v1025) = (v748, v694, v695);
																break 'b212;
															}
														}
														v1026 = bsl_r(v277, v1023, v696);
														v1027 = { let v = words1(v1026); let l = words1(splat(15u32 as u32)); let b = bits(&v277); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v1028 = bsl_r(v277, v1027, v697);
														{ let i = words1(iota(0)); stj_u32(v277, v1028, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v1030 = bsl_r(v277, v1023, v698);
														v1031 = fla(cx.fp as u64 + 39680, 8);
														{ let i = words1(iota(0)); stj_u32(v277, sub_r(v1030, v748), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v1034 = fla(cx.fp as u64 + 39684, 8);
														v1035 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
														v1036 = (((cx.fp as u64 + 39936).wrapping_add(first(&v277) as u64 * 4)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stj_u32(v277, splat(v1036 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 39680), &v277, 8);
														(v1050, v1051, v1052, v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063) = (v1024, v1025, v1026, v1028, v1030, v699, v700, v701, v702, v703, v704, v705, v706, v707);
														break 'b215;
													} else {
														if v278 {
															'b225: {
																v1069 = fla(cx.fp as u64 + 39936, 4);
																if v278 {
																	(v1072, v1073, v1074, v1075) = (v748, 1u32, v699, v700);
																	'l224: loop {
																		v1076 = { let v = words1(v1072); let l = words1(splat(v1073 as u32)); let b = bits(&v277); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v1077 = iota(cx.lid0 % 32);
																		v1079 = cge_r(v1077, splat(v1073 as u32));
																		v1080 = and_r(v277, v1079);
																		v1081 = bic_r(v277, v1079);
																		v1083 = bsl_r(v1081, v1072, bsl_r(v1080, v1076, v1074));
																		v1084 = bsl_r(v277, v1083, v1075);
																		v1086 = cge_r(v477, splat(v1073 as u32));
																		v1087 = and_r(v277, v1086);
																		v1089 = bsl_r(v1087, add_r(v1072, v1084), v1072);
																		if v278 {
																			v1103 = v1073.wrapping_shl(1u32 as u32);
																			if v278 {
																				if ((v1103 < 16u32)) {
																					(v1072, v1073, v1074, v1075) = (v1089, v1103, v1083, v1084);
																					continue 'l224;
																				} else {
																					(v1091, v1092, v1093) = (v1089, v1083, v1084);
																					break 'b225;
																				}
																			} else {
																				(v1091, v1092, v1093) = (v1089, v1083, v1084);
																				break 'b225;
																			}
																		} else {
																			(v1091, v1092, v1093) = (v1089, v1083, v1084);
																			break 'b225;
																		}
																	}
																} else {
																	(v1091, v1092, v1093) = (v748, v699, v700);
																	break 'b225;
																}
															}
															'b252: {
																v1094 = bsl_r(v277, v1091, v701);
																{ let i = words1(iota(0)); stj_u32(v277, v1094, |j| (((cx.fp as u64 + 39936)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																v1097 = ceq_r(v477, splat(15u32 as u32));
																v1098 = and_r(v277, v1097);
																v1099 = any(&v1098);
																if v1099 {
																	v1113 = add64(splat64(v52 as u64), mul64(cat_w(v478, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v1114 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(v478); stj_u32(v1098, v1114, |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	break 'b252;
																} else {
																	break 'b252;
																}
															}
															'b297: {
																if ((v479 <= 16u32)) {
																	'b285: {
																		v1122 = clt_r(v477, splat(v479 as u32));
																		v1123 = and_r(v277, v1122);
																		v1124 = bic_r(v277, v1122);
																		v1128 = ld_u32(base_on(&v1123, 0u64.wrapping_add((v52 as u64))), ix_on(v1123, v477), 4);
																		v1130 = bsl_r(v1124, splat(0u32 as u32), bsl_r(v1123, v1128, v702));
																		if v278 {
																			(v1143, v1144, v1145, v1146) = (v1130, 1u32, v703, v704);
																			'l284: loop {
																				v1147 = { let v = words1(v1143); let l = words1(splat(v1144 as u32)); let b = bits(&v277); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																				v1148 = iota(cx.lid0 % 32);
																				v1150 = cge_r(v1148, splat(v1144 as u32));
																				v1151 = and_r(v277, v1150);
																				v1152 = bic_r(v277, v1150);
																				v1154 = bsl_r(v1152, v1143, bsl_r(v1151, v1147, v1145));
																				v1155 = bsl_r(v277, v1154, v1146);
																				v1157 = cge_r(v477, splat(v1144 as u32));
																				v1158 = and_r(v277, v1157);
																				v1160 = bsl_r(v1158, add_r(v1143, v1155), v1143);
																				if v278 {
																					v1182 = v1144.wrapping_shl(1u32 as u32);
																					if v278 {
																						if ((v1182 < 16u32)) {
																							(v1143, v1144, v1145, v1146) = (v1160, v1182, v1154, v1155);
																							continue 'l284;
																						} else {
																							(v1162, v1163, v1164) = (v1160, v1154, v1155);
																							break 'b285;
																						}
																					} else {
																						(v1162, v1163, v1164) = (v1160, v1154, v1155);
																						break 'b285;
																					}
																				} else {
																					(v1162, v1163, v1164) = (v1160, v1154, v1155);
																					break 'b285;
																				}
																			}
																		} else {
																			(v1162, v1163, v1164) = (v1130, v703, v704);
																			break 'b285;
																		}
																	}
																	v1165 = bsl_r(v277, v1162, v705);
																	v1166 = fla(cx.fp as u64 + 39680, 8);
																	v1167 = sub_r(v1165, v1130);
																	v1169 = { let v = words1(v1167); let l = words1(and_r(v478, splat(15u32 as u32))); let b = bits(&v277); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1170 = bsl_r(v277, v1169, v706);
																	v1171 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v277, sub_r(add_r(v1170, v1171), v748), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1175 = fla(cx.fp as u64 + 39684, 8);
																	v1176 = { let v = words1(v1165); let l = words1(splat(15u32 as u32)); let b = bits(&v277); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1177 = bsl_r(v277, v1176, v707);
																	{ let i = words1(iota(0)); stj_u32(v277, v1177, |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1133, v1134, v1135, v1136, v1137, v1138) = (v1130, v1163, v1164, v1165, v1170, v1177);
																	break 'b297;
																} else {
																	'b288: {
																		if v326 {
																			'b300: {
																				if v326 {
																					if ((0u32 < v479)) {
																						(v1209, v1210) = (0u32, 0u32);
																						'l311: loop {
																							v1213 = v52.wrapping_add((((v1209 as u64)).wrapping_mul(4u64)));
																							v1214 = (((v1213 as u64)) as *const u32).read_unaligned();
																							(((v1213 as u64)) as *mut u32).write_unaligned(v1210);
																							v1216 = v1210.wrapping_add(v1214);
																							if v326 {
																								v1229 = v1209.wrapping_add(1u32);
																								if v326 {
																									if ((v1229 < v479)) {
																										(v1209, v1210) = (v1229, v1216);
																										continue 'l311;
																									} else {
																										v1218 = v1216;
																										break 'b300;
																									}
																								} else {
																									v1218 = v1216;
																									break 'b300;
																								}
																							} else {
																								v1218 = v1216;
																								break 'b300;
																							}
																						}
																					} else {
																						v1218 = 0u32;
																						break 'b300;
																					}
																				} else {
																					v1218 = 0u32;
																					break 'b300;
																				}
																			}
																			(((v52.wrapping_add((((v479 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1218);
																			break 'b288;
																		} else {
																			break 'b288;
																		}
																	}
																	v1193 = fla(cx.fp as u64 + 39680, 8);
																	v1197 = ld_u32((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v277, v478), 4);
																	v1198 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 39936)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stj_u32(v277, sub_r(add_r(v1197, v1198), v748), |j| (((cx.fp as u64 + 39680)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1202 = fla(cx.fp as u64 + 39684, 8);
																	v1206 = (((v52.wrapping_add((((v479 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	{ let i = words1(iota(0)); stj_u32(v277, splat(v1206 as u32), |j| (((cx.fp as u64 + 39684)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	(v1133, v1134, v1135, v1136, v1137, v1138) = (v702, v703, v704, v705, v706, v707);
																	break 'b297;
																}
															}
															v1140 = fla(cx.fp as u64 + 39680, 8);
															cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 39680), &v277, 8);
															(v1050, v1051, v1052, v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063) = (v694, v695, v696, v697, v698, v1092, v1093, v1094, v1133, v1134, v1135, v1136, v1137, v1138);
															break 'b215;
														} else {
															(v1050, v1051, v1052, v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063) = (v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707);
															break 'b215;
														}
													}
												}
												'b242: {
													v1064 = fla(cx.fp as u64 + 35584, 8);
													cpyb((cx.fp as u64 + 35584), (cx.fp as u64 + 40960), &v277, 8);
													cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 35584), &v277, 8);
													if ((v708 < v441)) {
														'b253: {
															v1237 = v441.wrapping_sub(v708);
															v1238 = fla(cx.fp as u64 + 34820, 8);
															v1239 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
															v1240 = (((cx.fp as u64 + 34820).wrapping_add(first(&v277) as u64 * 8)) as *const u32).read_unaligned();
															if ((v1237 < v1240)) {
																v1248 = if any(&v277) { v1237 } else { v709 };
																v1254 = v1248;
																break 'b253;
															} else {
																v1250 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
																v1251 = (((cx.fp as u64 + 34820).wrapping_add(first(&v277) as u64 * 8)) as *const u32).read_unaligned();
																v1252 = if any(&v277) { v1251 } else { v709 };
																v1254 = v1252;
																break 'b253;
															}
														}
														v1255 = if any(&v277) { v1254 } else { v710 };
														(v1245, v1246) = (v1255, v1254);
														break 'b242;
													} else {
														v1243 = if any(&v277) { 0u32 } else { v710 };
														(v1245, v1246) = (v1243, v709);
														break 'b242;
													}
												}
												'b268: {
													if v326 {
														if v326 {
															if ((0u32 < v1245)) {
																(v1261, v1262) = (v325, splat(0u32 as u32));
																'l289: loop {
																	v1263 = v194.wrapping_add(376u64);
																	v1264 = (((base_on(&v1261, (v1263 as u64)) as u64)) as *const u64).read_unaligned();
																	v1265 = (v1264 as u32);
																	v1266 = (words1(v1262)[first(&v1261)] as u32);
																	if any(&v1261) { (((v53.wrapping_add((((1u32.wrapping_add(v1266) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1265); }
																	v1275 = (((base_on(&v1261, (v194.wrapping_add(((v1265.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	if any(&v1261) { (((v1263 as u64)) as *mut u64).write_unaligned(((v1275 as u64))); }
																	v1278 = bic_r(v1261, v283);
																	v1279 = any(&v1278);
																	if v1279 {
																		v1287 = bsl_r(v1278, add_r(v1262, splat(1u32 as u32)), v1262);
																		if v1279 {
																			v1290 = (words1(v1287)[first(&v1278)] as u32);
																			if ((v1290 < v1245)) {
																				(v1261, v1262) = (v1278, v1287);
																				continue 'l289;
																			} else {
																				break 'b268;
																			}
																		} else {
																			break 'b268;
																		}
																	} else {
																		break 'b268;
																	}
																}
															} else {
																break 'b268;
															}
														} else {
															break 'b268;
														}
													} else {
														break 'b268;
													}
												}
												'b292: {
													if v718 {
														'b304: {
															v1296 = ld_u32(((cx.fp as u64 + 34816)) as *const u8, iota(0), 8);
															v1297 = add_r(splat(v708 as u32), v1296);
															v1299 = cne_r(v747, splat(4294967295u32 as u32));
															v1300 = and_r(v717, v1299);
															v1301 = bic_r(v717, v1299);
															v1302 = bsl_r(v1300, v747, v711);
															v1304 = clt_r(v1297, splat(v441 as u32));
															v1305 = and_r(v1301, v1304);
															v1306 = bic_r(v1301, v1304);
															v1307 = ld_u32(((cx.fp as u64 + 34816)) as *const u8, iota(0), 8);
															v1308 = add_r(splat(1u32 as u32), v1307);
															v1312 = ld_u32(base_on(&v1305, 0u64.wrapping_add((v53 as u64))), ix_on(v1305, v1308), 4);
															v1313 = bsl_r(v1305, v1312, v712);
															v1317 = bsl_r(v1306, add_r(splat(v559 as u32), mul_r(sub_r(v1297, splat(v441 as u32)), splat(64u32 as u32))), v1313);
															v1318 = bsl_r(v1301, v1317, v1302);
															v1319 = ld_u32(((cx.fp as u64 + 35328)) as *const u8, iota(0), 8);
															v1320 = add_r(splat(v713 as u32), v1319);
															v1321 = add_r(v1318, splat(4u32 as u32));
															{ let i = words1(v1321); stj_u32(v717, splat(0u32 as u32), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v718 {
																(v1339, v1340) = (v717, splat(0u32 as u32));
																'l303: loop {
																	v1343 = add64(add64(splat64(v194 as u64), cat_w(v1318, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	sta_u16(add64(v1343, cat_w(mul_r(splat(2u32 as u32), v1340), R([vdupq_n_u32(0); 1]))), v1339, splat(0u16 as u32));
																	v1348 = bic_r(v1339, v283);
																	v1349 = any(&v1348);
																	if v1349 {
																		v1365 = bsl_r(v1348, add_r(v1340, splat(1u32 as u32)), v1340);
																		if v1349 {
																			v1368 = (words1(v1365)[first(&v1348)] as u32);
																			if ((v1368 < 4u32)) {
																				(v1339, v1340) = (v1348, v1365);
																				continue 'l303;
																			} else {
																				break 'b304;
																			}
																		} else {
																			break 'b304;
																		}
																	} else {
																		break 'b304;
																	}
																}
															} else {
																break 'b304;
															}
														}
														'b329: {
															v1351 = bic_r(v717, v283);
															v1352 = add_r(v1318, splat(24u32 as u32));
															{ let i = words1(v1352); stj_u32(v1351, splat(8u32 as u32), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1356 = add_r(v1318, splat(28u32 as u32));
															{ let i = words1(v1356); stj_u32(v1351, splat(0u32 as u32), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1360 = any(&v1351);
															if v1360 {
																v1374 = 0u32;
																'l328: loop {
																	v1375 = add_r(v1318, splat(32u32 as u32));
																	v1376 = 4u32.wrapping_mul(v1374);
																	v1377 = add_r(v1375, splat(v1376 as u32));
																	v1379 = add64(splat64(v194 as u64), cat_w(v1377, R([vdupq_n_u32(0); 1])));
																	v1381 = i6061c1cb429bb71e(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1351, v186, v303, v308, add_r(v1320, v748), v1374);
																	v1382 = i6061c1cb429bb71e(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1351, v186, v303, v308, v1320, v1374);
																	{ let i = words1(v1377); stj_u32(v1351, sub_r(v1381, v1382), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v1360 {
																		v1394 = v1374.wrapping_add(1u32);
																		if v1360 {
																			if ((v1394 < 8u32)) {
																				v1374 = v1394;
																				continue 'l328;
																			} else {
																				break 'b329;
																			}
																		} else {
																			break 'b329;
																		}
																	} else {
																		break 'b329;
																	}
																}
															} else {
																break 'b329;
															}
														}
														{ let i = words1(v1318); stj_u32(v1351, v749, |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1389 = and_r(v1351, v754);
														v1390 = any(&v1389);
														if v1390 {
															i95a25f1dbb6b3f04(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v1389, v194, v1318);
															(v1327, v1328) = (v1318, v1317);
															break 'b292;
														} else {
															(v1327, v1328) = (v1318, v1317);
															break 'b292;
														}
													} else {
														(v1327, v1328) = (v711, v712);
														break 'b292;
													}
												}
												v1329 = fla(cx.fp as u64 + 34820, 8);
												v1330 = ld_u32(((cx.fp as u64 + 34820)) as *const u8, iota(0), 8);
												v1331 = (((cx.fp as u64 + 34820).wrapping_add(first(&v277) as u64 * 8)) as *const u32).read_unaligned();
												v1332 = v708.wrapping_add(v1331);
												v1333 = fla(cx.fp as u64 + 35332, 8);
												v1334 = ld_u32(((cx.fp as u64 + 35332)) as *const u8, iota(0), 8);
												v1335 = (((cx.fp as u64 + 35332).wrapping_add(first(&v277) as u64 * 8)) as *const u32).read_unaligned();
												v1336 = v713.wrapping_add(v1335);
												if v278 {
													v1405 = v677.wrapping_add(v111);
													if v278 {
														if ((v1405 < v303)) {
															(v677, v678, v679, v680, v681, v682, v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713) = (v1405, v750, v758, v811, v812, v813, v814, v815, v816, v817, v818, v819, v820, v821, v822, v823, v824, v1050, v1051, v1052, v1053, v1054, v1055, v1056, v1057, v1058, v1059, v1060, v1061, v1062, v1063, v1332, v1246, v1245, v1327, v1328, v1336);
															continue 'l148;
														} else {
															break 'b143;
														}
													} else {
														break 'b143;
													}
												} else {
													break 'b143;
												}
											}
										} else {
											break 'b143;
										}
									} else {
										break 'b143;
									}
								}
								if v326 {
									v1413 = v194.wrapping_add(368u64);
									v1414 = (((v1413 as u64)) as *const u64).read_unaligned();
									(((v1413 as u64)) as *mut u64).write_unaligned(v1414.wrapping_add(((v428 as u64))));
									if ((v428 > v441)) {
										(((v463 as u64)) as *mut u64).write_unaligned(((v559.wrapping_add(v468.wrapping_mul(64u32)).wrapping_sub(384u32) as u64)));
										return;
									} else {
										return;
									}
								} else {
									return;
								}
							} else {
								return;
							}
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `consolidate_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if029f043cafa67c5(cx: Cx) {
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
	i8d9b4597414ba77a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_xoutputs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if03984ccd53f4245(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v11: R<1>;
	let mut v13: u32;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v98: R<2>;
	let mut v102: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<1>;
	let mut v190: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v123: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v150: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v166: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	'b5: {
		v5 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v28 = (l64(a0)[first(&v5)] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v5, v30);
		v32 = (l64(a1)[first(&v5)] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v5, v34);
		v36 = orr_r(v31, v35);
		v37 = (l64(a3)[first(&v5)] as u64);
		v39 = eq64(a3, splat64(v37 as u64));
		v40 = bic_r(v5, v39);
		v41 = orr_r(v36, v40);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v44 = add64(a0, splat64(176u64 as u64));
				v45 = lda_u64(v44, v5);
				v48 = lda_u32(add64(v45, cat_w(a2, R([vdupq_n_u32(0); 1]))), v5);
				v49 = ceq_r(v48, splat(1u32 as u32));
				v52 = orr_r(v49, ceq_r(v48, splat(2u32 as u32)));
				v53 = and_r(v5, v52);
				v54 = any(&v53);
				if v54 {
					v60 = ifea8f4fc5e62fa30(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v53, a0, a2, false, a3, a4);
					(v63, v64) = (v53, v60);
					break 'b6;
				} else {
					(v63, v64) = (v11, splat(v13 as u32));
					break 'b6;
				}
			}
			v65 = bic_r(v5, v63);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v69 = ceq_r(v48, splat(7u32 as u32));
					v70 = and_r(v65, v69);
					v71 = bic_r(v65, v69);
					v72 = any(&v70);
					if v72 {
						v75 = ib54cbc28504418f9(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v70, a0, a1, a2);
						v76 = v75;
						v77 = bic_r(v70, v76);
						v78 = bsl_r(v77, splat(0u32 as u32), splat(1u32 as u32));
						v81 = v78;
						break 'b11;
					} else {
						v81 = splat(v13 as u32);
						break 'b11;
					}
				}
				'b16: {
					v82 = any(&v71);
					if v82 {
						'b17: {
							v84 = ceq_r(v48, splat(4u32 as u32));
							v85 = v84;
							v86 = and_r(v71, v85);
							v87 = any(&v86);
							if v87 {
								v98 = lda_u64(v44, v86);
								v102 = lda_u32(add64(v98, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
								v106 = bsl_r(v86, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v102.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32)), v84);
								v109 = v106;
								break 'b17;
							} else {
								v109 = v84;
								break 'b17;
							}
						}
						'b25: {
							v110 = v109;
							v111 = and_r(v71, v110);
							v112 = bic_r(v71, v110);
							v113 = any(&v111);
							if v113 {
								'b26: {
									v115 = i9260a2d54f503fc6(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v111, a0, a2, 0u32);
									v116 = ceq_r(v115, R([vdupq_n_u32(0); 1]));
									v117 = v116;
									v118 = and_r(v111, v117);
									v119 = any(&v118);
									if v119 {
										v125 = i9260a2d54f503fc6(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v118, a0, a2, 1u32);
										v127 = bsl_r(v118, ceq_r(v125, R([vdupq_n_u32(0); 1])), v116);
										v130 = v127;
										break 'b26;
									} else {
										v130 = v116;
										break 'b26;
									}
								}
								v131 = v130;
								v132 = bic_r(v111, v131);
								v134 = bsl_r(v111, bsl_r(v132, splat(0u32 as u32), splat(1u32 as u32)), v81);
								v122 = v134;
								break 'b25;
							} else {
								v122 = v81;
								break 'b25;
							}
						}
						v123 = any(&v112);
						if v123 {
							'b31: {
								v138 = orr_r(ceq_r(v48, splat(3u32 as u32)), v84);
								v139 = and_r(v112, v138);
								v140 = bic_r(v112, v138);
								v141 = any(&v139);
								if v141 {
									v144 = ifea8f4fc5e62fa30(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v139, a0, a2, true, splat64(0u64 as u64), splat(0u32 as u32));
									v145 = cgt_r(v144, splat(0u32 as u32));
									v146 = lda_u64(v44, v139);
									v150 = lda_u32(add64(v146, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v139);
									v154 = and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v150.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
									v157 = cne_r(and_r(v145, splat(1)), v154);
									v158 = bic_r(v139, v157);
									v160 = bsl_r(v139, bsl_r(v158, splat(0u32 as u32), splat(1u32 as u32)), v122);
									v163 = v160;
									break 'b31;
								} else {
									v163 = v122;
									break 'b31;
								}
							}
							v164 = any(&v140);
							if v164 {
								v166 = lda_u64(v44, v140);
								v170 = lda_u32(add64(v166, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v140);
								v171 = and_r(v170, splat(255u32 as u32));
								v173 = i83f36e53dcee6859(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v140, a0, add_r(a2, splat(32u32 as u32)));
								v175 = i83f36e53dcee6859(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v140, a0, add_r(a2, splat(48u32 as u32)));
								v176 = ie13c8f74e202566a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v140, v171, v173, v175);
								v177 = v176;
								v178 = bic_r(v140, v177);
								v180 = bsl_r(v140, bsl_r(v178, splat(0u32 as u32), splat(1u32 as u32)), v163);
								v90 = v180;
								break 'b16;
							} else {
								v90 = v163;
								break 'b16;
							}
						} else {
							v90 = v122;
							break 'b16;
						}
					} else {
						v90 = v81;
						break 'b16;
					}
				}
				'b22: {
					v91 = ceq_r(v90, splat(1u32 as u32));
					v94 = and_r(v91, ne64(a3, splat64(0u64 as u64)));
					v95 = and_r(v65, v94);
					v96 = any(&v95);
					if v96 {
						v184 = lda_u64(add64(a0, splat64(192u64 as u64)), v95);
						v186 = lda_u32(add64(a0, splat64(200u64 as u64)), v95);
						ieaf3097a8430c6e1(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v95, v184, v186, a3, a4, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				v190 = bsl_r(v65, v90, v64);
				v58 = v190;
				break 'b5;
			} else {
				v58 = v64;
				break 'b5;
			}
		} else {
			v56 = ia6064dda7f6206f8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v28, v32, a2, v37, a4);
			v58 = v56;
			break 'b5;
		}
	}
	return v58;
}

/// `anti_rows_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if04958a2ba4ba7b3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = id84c601eb9a688f4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i1357927324a321c4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `layer_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if04cad934be4a327(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v47: R<2>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	v1 = k;
	v8 = 0i64;
	v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v13 = (((v11.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v14 = ia474086ddcad27ba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v11);
	(v16, v17, v18, v19) = (v1, splat(v13 as u32), splat(v14 as u32), splat64(v8 as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v18);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = R(core::array::from_fn(|r| vshlq_u32(add_r(v17, v18).0[r], vdupq_n_s32(-1))));
					v35 = ib4d5cdf535c2f234(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, v11, 0u32, v34, 0u32, 0u64);
					v37 = bsl_w(v29, v35, v19);
					v39 = lt64s(v37, a1);
					v40 = and_r(v29, v39);
					v41 = bic_r(v29, v39);
					v43 = bsl_r(v40, add_r(v34, splat(1u32 as u32)), v17);
					v44 = bsl_r(v41, v34, v18);
					(v16, v17, v18, v19) = (v29, v43, v44, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v22 = clt_r(v17, splat(v14 as u32));
			v23 = v22;
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v47 = ib4d5cdf535c2f234(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v24, v11, 0u32, v17, 0u32, 0u64);
				v50 = bsl_r(v24, eq64(v47, a1), v22);
				v53 = v50;
				break 'b9;
			} else {
				v53 = v22;
				break 'b9;
			}
		}
		v54 = v53;
		v55 = bic_r(v1, v54);
		return bsl_r(v55, splat(4294967295u32 as u32), v17);
	}
}

/// `runs_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if04dad1af271f43a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<1>;
	let mut v26: R<2>;
	let mut v36: R<2>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ld_u64((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

