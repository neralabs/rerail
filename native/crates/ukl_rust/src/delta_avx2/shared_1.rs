//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_enc_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0008e5745450402a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v52: u32;
	let mut v50: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(52736);
		i1a24eaf414c40895(cx, fp.wrapping_add(32768), v3, a0, a1, a2, true, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(35840);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(32768), v3, v20, v17, v21.wrapping_sub(v22));
		v25 = (((v18 as u64)) as *const u32).read_unaligned();
		v26 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v25);
		v28 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v29 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v28);
		v30 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v35 = (fp as u64).wrapping_add(28928);
		v36 = (fp as u64).wrapping_add(46592);
		i6f16174e505e7481(cx, fp.wrapping_add(32768), v3, v29, v12, v34, v35.wrapping_sub(v36));
		v40 = (((v35.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v35.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v44 = (((v30 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v52 = 0u32;
			break 'b3;
		} else {
			v50 = v42.wrapping_mul(v40);
			v52 = v50;
			break 'b3;
		}
	}
	return v52;
}

/// `rl_cell`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00200d32d9083017(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = id7ac07b92e2cca31(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i4145d414ea34cd4f(cx, fp.wrapping_add(9216), v23, a0, a3, a4, v20);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla((fp as u64).wrapping_add(7168), 32);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v42 = add64(v39, splat64(v41 as u64));
						v44 = i096c3b317d3598f7(cx, fp.wrapping_add(9216), v31, a0, a3, a4, 11u32.wrapping_add(v38));
						stj_u64(v31, v44, |j| (((fp as u64).wrapping_add(7168).wrapping_add((v41 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
									continue 'l9;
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
				} else {
					break 'b10;
				}
			}
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v31, v50), 1);
			v54 = fla((fp as u64).wrapping_add(7168), 32);
			v55 = fla((fp as u64).wrapping_add(8192), 12);
			v56 = ib1adca0378b9a875(cx, fp.wrapping_add(9216), v31, splat64(a0 as u64), v53, v54, v55);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = ld_u32(((fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v76 = i6c2029adf23c09f0(cx, fp.wrapping_add(9216), v62, a0, v75);
				v77 = fla((fp as u64).wrapping_add(8196), 12);
				v78 = ld_u32(((fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v82 = lda_u32_o(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 1])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

/// `chg_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i002423e5ccfb5acb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: u32;
	let mut v38: u32;
	let mut v41: R<1>;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v48: u32;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v61: u32;
	v0 = k;
	v3 = R([vdupq_n_u32(0); 1]);
	v14 = 0u32;
	v16 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0 as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v22 = ((a1 ^ a1.wrapping_shr(16u32 as u32))).wrapping_mul(2146121005u32);
	v24 = (v22 ^ v22.wrapping_shr(15u32 as u32));
	v25 = v16.wrapping_sub(1u32);
	v26 = (v24 & v25);
	(v28, v29, v30) = (v26, v3, v14);
	'l1: loop {
		'b4: {
			v31 = 2u32.wrapping_mul(v28);
			v38 = (((v17.wrapping_add(((v19.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v31.wrapping_add(1u32)))) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 == 0u32)) {
				v41 = orr_r(v29, v0);
				(v51, v52) = (v41, 4294967295u32);
				break 'b4;
			} else {
				v48 = (((v17.wrapping_add(((v19.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v31))) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v48 == a1)) {
					v56 = v38.wrapping_sub(1u32);
					v57 = orr_r(v29, v0);
					(v51, v52) = (v57, v56);
					break 'b4;
				} else {
					(v51, v52) = (v29, v30);
					break 'b4;
				}
			}
		}
		v53 = bic_r(v0, v51);
		v54 = any(&v53);
		if v54 {
			v61 = (v28.wrapping_add(1u32) & v25);
			if v54 {
				(v28, v29, v30) = (v61, v51, v52);
				continue 'l1;
			} else {
				return v52;
			}
		} else {
			return v52;
		}
	}
}

/// `semi_change_semi`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i003d2278579c4b9d(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i2a4f28c99baacd46(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `po_free`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0040de0fd3c1be7c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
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
	let mut v36: u64;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: u32;
	v1 = k;
	v8 = i1c2f339e56961b12(cx, fp.wrapping_add(10752), v1, a0, a1, a2);
	(v10, v11, v12) = (v1, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(splat(v11 as u32), v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((fp as u64).wrapping_add(9984), 4);
					v36 = (fp as u64).wrapping_add(9984);
					{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v20, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v20, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
					v26 = i04c69aa2b5badc1c(cx, fp.wrapping_add(10752), v20, a0, a1, a2, v11, v36);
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

/// `px_insert`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0060d3e856252c5c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v56: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v78: R<1>;
	let mut v87: u32;
	v0 = k;
	v15 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = lda_u32_o(add64(a0, cat_w(v15, R([vdupq_n_u32(0); 1]))), v0);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v30 = add_r(v15, splat(4u32 as u32));
					v31 = 5u32.wrapping_mul(v21);
					v37 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 1]))), v26);
					v39 = cne_r(v37, a2);
					v40 = and_r(v26, v39);
					v41 = bic_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 1]))), v41);
						v56 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 1]))), v41);
						v62 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 1]))), v41);
						v63 = i20f2e4993f7a118f(cx, fp.wrapping_add(3584), v41, a3, a4, a2, v50);
						v70 = add64(a0, cat_w(add_r(v62, mul_r(splat(4u32 as u32), and_r(and_r(v63, sub_r(v56, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 1])));
						v72 = { let mut b = bits(&v41); let mut o = [0; 8]; if b != 0 { let a = l64(v70); let xs = words1(add_r(a4, splat(1u32 as u32)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						v78 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(4u32)) as u32)), R([vdupq_n_u32(0); 1]))), v41);
						sta_u32(add64(a0, cat_w(add_r(v78, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v41, v72);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				if v27 {
					v87 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v87);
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

/// `layer_kills`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00a18648aa58b193(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v76: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v101: R<1>;
	'b5: {
		v3 = k;
		v16 = (l64(a0)[first(&v3) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v22 = id0d98293c94d3a42(cx, fp.wrapping_add(5120), v3, a0, a1);
			v24 = ceq_r(v22, splat(4294967295u32 as u32));
			v25 = and_r(v3, v24);
			v26 = bic_r(v3, v25);
			v27 = any(&v26);
			if v27 {
				v33 = add64(a0, splat64(16u64 as u64));
				v34 = lda_u64(v33, v26);
				v36 = lda_u32_o(add64(v34, splat64(8u64 as u64)), v26);
				v37 = add64(a0, splat64(8u64 as u64));
				v38 = lda_u64(v37, v26);
				v39 = i35979185d866a8a7(cx, fp.wrapping_add(6656), v26, v38, 0u32, v22, splat(5u32 as u32), 0u64);
				v42 = add_r(v36, (lo::<1, 2>(v39)));
				v43 = lda_u64(v37, v26);
				v44 = i35979185d866a8a7(cx, fp.wrapping_add(6656), v26, v43, 0u32, v22, splat(3u32 as u32), 0u64);
				v47 = add_r(v42, (lo::<1, 2>(v44)));
				(v50, v51, v52) = (v26, v42, v47);
				'l6: loop {
					'b11: {
						v53 = any(&v50);
						if v53 {
							v61 = clt_r(v51, v52);
							v62 = and_r(v50, v61);
							v63 = any(&v62);
							if v63 {
								'b16: {
									v67 = R([{ let r = 0usize; vshlq_u32(add_r(v51, v52).0[r], vdupq_n_s32(-1)) }]);
									v69 = lda_u64(add64(a0, splat64(72u64 as u64)), v62);
									v71 = ne64(v69, splat64(0u64 as u64));
									v72 = and_r(v62, v71);
									v73 = any(&v72);
									if v73 {
										{ let mut b = bits(&v72); if b != 0 { let a = l64(v69); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
										break 'b16;
									} else {
										break 'b16;
									}
								}
								v79 = lda_u64(v33, v62);
								v80 = i35979185d866a8a7(cx, fp.wrapping_add(6656), v62, v79, 0u32, v67, splat(1u32 as u32), 0u64);
								v84 = clt_r((lo::<1, 2>(v80)), a2);
								v85 = and_r(v62, v84);
								v86 = bic_r(v62, v84);
								v88 = bsl_r(v85, add_r(v67, splat(1u32 as u32)), v51);
								v89 = bsl_r(v86, v67, v52);
								v90 = bic_r(v62, v25);
								(v50, v51, v52) = (v90, v88, v89);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b17: {
						v55 = clt_r(v51, v47);
						v56 = v55;
						v57 = and_r(v26, v56);
						v58 = any(&v57);
						if v58 {
							v92 = lda_u64(v33, v57);
							v93 = i35979185d866a8a7(cx, fp.wrapping_add(6656), v57, v92, 0u32, v51, splat(1u32 as u32), 0u64);
							v97 = bsl_r(v57, ceq_r((lo::<1, 2>(v93)), a2), v55);
							v100 = v97;
							break 'b17;
						} else {
							v100 = v55;
							break 'b17;
						}
					}
					v101 = bsl_r(v26, v100, splat(if false { u32::MAX } else { 0 }));
					v31 = v101;
					break 'b5;
				}
			} else {
				v31 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v29 = i3ac720949f6f5758(cx, fp.wrapping_add(0), v3, v16, a1, a2);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `merge_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00ccf8b20bc53969(cx: Cx) {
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
	i9f3432ad18a92c1f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_passes_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i00dc1c9fc1aae560(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		v11 = (fp as u64).wrapping_add(46080);
		i1a24eaf414c40895(cx, fp.wrapping_add(26112), v2, a0, a1, a2, false, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(23296);
		v20 = (fp as u64).wrapping_add(29184);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(26112), v2, v18, v15, v19.wrapping_sub(v20));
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

/// `fx_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i012cb8e6f104af88(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: u32, a5: u32, a6: R<2>, a7: u64) {
	let mut v3: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	v3 = k;
	v23 = lda_u32(add64(a1, splat64(352u64 as u64)), v3);
	v25 = lda_u32(add64(a1, splat64(364u64 as u64)), v3);
	v27 = lda_u32(add64(a1, splat64(368u64 as u64)), v3);
	v28 = fla((fp as u64).wrapping_add(3584), 56);
	v29 = add64(splat64(a7 as u64), v28);
	stj_u64(v3, splat64(a0 as u64), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u64(v3, a1, |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u64(v3, a2, |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u64(v3, a6, |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(a3 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(a4 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(36u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, v23, |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, v25, |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, v27, |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(a5 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	return ;
}

/// `house_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0137dbfd183eefa1(cx: Cx) {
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
	i73183337c23c600f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_map_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i013d2b4f8baed03b(cx: Cx) {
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
	i814b917bbcffb885(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01667877b2b53005(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = ib67a88eb05344cc2(cx, fp.wrapping_add(2048), v2, a0, add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `plan_lines_fold_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01733ad0a694efe6(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v8: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(44544);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(27648), v8, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i1589d6829c219f01(cx, fp.wrapping_add(27648), v8, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i31c96e1c255d59d3(cx, fp.wrapping_add(27648), v8, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				v107 = (((v71.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				if ((v107 != 0u64)) {
					v112 = (((v68.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v113 = i3da52405010071fc(cx, fp.wrapping_add(27648), v103, v53, v112);
					ia55a5d7a8b2c156f(cx, fp.wrapping_add(27648), v103, v113, add_r(splat(336u32 as u32), mul_r(splat(4480u32 as u32), v94)));
					return ;
				} else {
					if v104 {
						v119 = (fp as u64).wrapping_add(19968);
						v120 = (fp as u64).wrapping_add(43008);
						ibf9ae94d8f0d1c22(cx, fp.wrapping_add(27648), v103, v53, v71, v119.wrapping_sub(v120));
						v123 = fla((fp as u64).wrapping_add(19968), 216);
						v124 = (l64(v123)[first(&v103) & 7] as u64);
						core::ptr::copy((v124 as u64) as *const u8, (v119 as u64) as *mut u8, 216);
						v127 = (((v68.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v128 = i3da52405010071fc(cx, fp.wrapping_add(27648), v103, v53, v127);
						v130 = (((v68.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v131 = i3da52405010071fc(cx, fp.wrapping_add(27648), v103, v53, v130);
						v133 = (((v68.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						v134 = i3da52405010071fc(cx, fp.wrapping_add(27648), v103, v53, v133);
						i5539b484c848ffbe(cx, fp.wrapping_add(27648), v103, v119, v128, v131, v134, v94);
						return ;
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

/// `merge_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0189bf5edd6abb9f(cx: Cx) {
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
	i3cc2cce2c96a6375(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `text_ok`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i019f785d66a69733(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v8 = 0u32;
	v9 = false;
	v10 = fla((fp as u64).wrapping_add(768), 4);
	v12 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v2);
	{ let p = ((fp as u64).wrapping_add(768)) as *mut u32; let v: R<1> = v12; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v2.0[r], v.0[r], o)); } }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla((fp as u64).wrapping_add(1024), 4);
				v25 = i409deee3acdcbf1a(cx, fp.wrapping_add(2048), v15, a0, v10, v24);
				v26 = bsl_r(v15, v25, v16);
				v28 = cne_r(v25, splat(0u32 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v34 = ceq_r(v26, splat(4294967295u32 as u32));
					v35 = and_r(v29, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v17);
					v37 = orr_r(v18, v35);
					v38 = bic_r(v29, v37);
					(v15, v16, v17, v18) = (v38, v26, v36, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v2, v18);
		return bsl_r(v21, splat(if true { u32::MAX } else { 0 }), v17);
	}
}

/// `rr_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01a2d4bcfe8745e1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v26: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(8u64 as u64));
			v14 = lda_u64(v13, v0);
			v15 = add64(a0, splat64(40u64 as u64));
			v16 = lda_u64(v13, v0);
			v17 = i6fcea323499bbf24(cx, fp.wrapping_add(1536), v0, v14, v15, v16, a2);
			v18 = lda_u64(v13, v0);
			v19 = lda_u64(v13, v0);
			v20 = i6fcea323499bbf24(cx, fp.wrapping_add(1536), v0, v18, v15, v19, a1);
			v22 = clt_r(v17, v20);
			v23 = bic_r(v0, v22);
			v24 = bsl_r(v23, splat(4294967295u32 as u32), v17);
			v28 = v24;
			break 'b3;
		} else {
			v26 = ic7cffc1bc0392afa(cx, fp.wrapping_add(0), v0, v7, a1, a2);
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `clif_f17_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01d4abe374af24b9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v13: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v8 = i033c0e38fedcced6(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
		v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v8 < v13)) {
			v18 = v8;
			break 'b3;
		} else {
			v18 = v13;
			break 'b3;
		}
	}
	return v18;
}

/// `own_print`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01e5fb4384355471(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v22: R<2>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v47: u32;
	v2 = k;
	v15 = lda_u32_o(add64(a2, cat_w(add_r(a3, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
	(v17, v18, v19) = (v2, 0u32, splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v27 = clt_r(splat(v18 as u32), v15);
				v28 = and_r(v17, v27);
				v29 = any(&v28);
				if v29 {
					v34 = add64(add64(a2, cat_w(a3, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
					v38 = lda_u16(add64(v34, splat64(((2u32.wrapping_mul(v18) as u64)) as u64)), v28);
					v40 = i64c94e20f621c1a5(cx, fp.wrapping_add(10240), v28, a0, a1, v38);
					v44 = bsl_w(v28, mul64(eor_r(v19, v40), splat64(15485907386658061715u64 as u64)), v19);
					if v29 {
						v47 = v18.wrapping_add(1u32);
						(v17, v18, v19) = (v28, v47, v44);
						continue 'l1;
					} else {
						v22 = v44;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return (lo::<1, 2>(shr64(v22, (56u64 as u32) % 64)));
	}
}

/// `delta_runs_cap`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02022e96ee656df0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v23: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v29: u64;
	let mut v33: bool;
	'b4: {
		v5 = k;
		v9 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u64 < a1)) {
			(v12, v13) = (0u64, a1);
			'l3: loop {
				'b7: {
					v17 = v12.wrapping_add(v13.wrapping_sub(v12).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
					v18 = iea2c393bacd332ba(cx, fp.wrapping_add(2048), v5, a0, v9, v17);
					if ((320u64.wrapping_add(v18.wrapping_sub(320u64)) <= a1)) {
						(v31, v32) = (v17, v13);
						break 'b7;
					} else {
						v29 = v17.wrapping_sub(1u64);
						(v31, v32) = (v12, v29);
						break 'b7;
					}
				}
				v33 = any(&v5);
				if v33 {
					if ((v31 < v32)) {
						(v12, v13) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return ((v23 as u32));
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i020a3a000bdafbcf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	v9 = lo::<1, 2>(a2);
	v11 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v14 = eor_r(v9, mul_r(v11, splat(((18446744072069020081u64 as u32)) as u32)));
	v16 = eor_r(v14, R([{ let r = 0usize; vshlq_u32(v14.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
	v18 = mul_r(v16, splat(((18446744071661406827u64 as u32)) as u32));
	v20 = eor_r(v18, R([{ let r = 0usize; vshlq_u32(v18.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))) }]));
	v22 = mul_r(v20, splat(((18446744072681074229u64 as u32)) as u32));
	v24 = eor_r(v22, R([{ let r = 0usize; vshlq_u32(v22.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
	v25 = mul_r(v24, splat(668265263u32 as u32));
	v27 = eor_r(v25, R([{ let r = 0usize; vshlq_u32(v25.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
	v28 = cat_w(v24, R([vdupq_n_u32(0); 1]));
	return orr_r(shl64(cat_w(v27, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v28);
}

/// `packed_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i028ee403d80374fc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v16: i64;
	let mut v18: R<1>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v29: R<2>;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v16 = (((32u32 & ((!7u32)))) as i64);
			v18 = lda_u32_o(add64(a0, splat64(32u64 as u64)), v3);
			v24 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v16 as u64), mul64(sx64(v18), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v27 = add64(v24, cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 1])));
			v31 = v27;
			break 'b3;
		} else {
			v29 = i937c3b6e478ed294(cx, fp.wrapping_add(0), v3, v8, a1);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `clif_col_sealed`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i02b6579441fe76fb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u64 {
	let mut v8: R<1>;
	let mut v32: u64;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v44: u64;
	let mut v48: u64;
	let mut v55: u64;
	let mut v75: u64;
	let mut v61: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v101: u64;
	let mut v110: u64;
	let mut v114: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: u64;
	let mut v124: i32;
	let mut v125: u64;
	let mut v157: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v138: u32;
	let mut v141: u64;
	let mut v145: u64;
	let mut v148: u64;
	let mut v149: u64;
	let mut v155: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v170: u64;
	let mut v160: u64;
	let mut v181: u64;
	let mut v279: u32;
	let mut v280: u64;
	let mut v284: u64;
	let mut v292: u32;
	let mut v293: u64;
	let mut v297: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u32;
	let mut v190: u32;
	let mut v192: u32;
	let mut v193: u32;
	let mut v195: u32;
	let mut v197: u64;
	let mut v198: u64;
	let mut v304: u64;
	let mut v366: u64;
	let mut v199: u64;
	let mut v305: u64;
	let mut v307: u32;
	let mut v309: u32;
	let mut v311: u32;
	let mut v314: u64;
	let mut v318: u64;
	let mut v321: u64;
	let mut v322: u64;
	let mut v328: u64;
	let mut v329: u32;
	let mut v332: u32;
	let mut v334: u32;
	let mut v335: u32;
	let mut v337: u32;
	let mut v338: u64;
	let mut v340: u32;
	let mut v342: u32;
	let mut v344: u32;
	let mut v347: u64;
	let mut v351: u64;
	let mut v354: u64;
	let mut v355: u64;
	let mut v362: u64;
	let mut v370: u32;
	let mut v371: u64;
	let mut v372: u32;
	let mut v375: u32;
	let mut v377: u32;
	let mut v378: u32;
	let mut v380: u32;
	let mut v385: u64;
	let mut v386: u64;
	let mut v387: u64;
	let mut v389: u32;
	let mut v391: u32;
	let mut v393: u32;
	let mut v396: u64;
	let mut v400: u64;
	let mut v403: u64;
	let mut v404: u64;
	let mut v410: u64;
	let mut v412: u64;
	let mut v414: u32;
	let mut v416: u32;
	let mut v418: u32;
	let mut v421: u64;
	let mut v425: u64;
	let mut v428: u64;
	let mut v429: u64;
	let mut v435: u64;
	let mut v436: u64;
	let mut v437: u64;
	let mut v440: u64;
	let mut v445: u64;
	let mut v208: u64;
	let mut v209: u64;
	let mut v211: u32;
	let mut v213: u32;
	let mut v215: u32;
	let mut v218: u64;
	let mut v222: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v235: bool;
	let mut v204: u64;
	let mut v452: u64;
	let mut v240: u64;
	let mut v205: bool;
	let mut v454: u32;
	let mut v456: u32;
	let mut v458: u32;
	let mut v461: u64;
	let mut v465: u64;
	let mut v468: u64;
	let mut v469: u64;
	let mut v475: u64;
	let mut v477: u64;
	let mut v249: u64;
	let mut v251: u32;
	let mut v253: u32;
	let mut v255: u32;
	let mut v258: u64;
	let mut v262: u64;
	let mut v265: u64;
	let mut v266: u64;
	let mut v273: u64;
	let mut v244: u64;
	let mut v245: bool;
	'b3: {
		v8 = k;
		v32 = (a2 as u64);
		v35 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = (v39 as u64);
		v44 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u64).read_unaligned();
		v48 = 1u64.wrapping_shl(((((v39 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
		if ((((((v40 >= 64u64)) as i32)) != (0i64 as i32))) {
			v55 = 18446744073709551615u64;
			break 'b3;
		} else {
			v55 = v48;
			break 'b3;
		}
	}
	'b6: {
		if ((((((v35 == 0u32)) as i32)) != (0i64 as i32))) {
			v75 = v44;
			break 'b6;
		} else {
			v61 = a1.wrapping_add(48u32);
			v64 = (((a0.wrapping_add(((v61 as u64))) as u64)) as *const u32).read_unaligned();
			v66 = (((v64 as i32)) as u32);
			v67 = (18446744073709551608u64 as u32);
			v68 = (v61 & v67);
			v70 = v68.wrapping_add(v66.wrapping_mul(8u32));
			if ((((((v35 == 1u32)) as i32)) != (0i64 as i32))) {
				v77 = v32.wrapping_mul(v40);
				v79 = (v77.wrapping_shr(6u64 as u32) as u32);
				v81 = (((v77 as u32)) & 63u32);
				v83 = v70.wrapping_add(v79.wrapping_shl(3u32 as u32));
				v86 = (((a0.wrapping_add(((v83 as u64))) as u64)) as *const u64).read_unaligned();
				v90 = (((a0.wrapping_add(((v83.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
				v93 = v86.wrapping_shr(((((v81 & 63u32)) as u64)) as u32);
				v94 = v90.wrapping_shl(1u64 as u32);
				v101 = v44.wrapping_add(((((v93 | v94.wrapping_shl(((((63u32.wrapping_sub(v81) & 63u32)) as u64)) as u32))) & v55)));
				v75 = v101;
				break 'b6;
			} else {
				if ((((((v35 == 3u32)) as i32)) != (0i64 as i32))) {
					'b15: {
						v110 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
						v114 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const u64).read_unaligned();
						v117 = ((((v110 as i64)).wrapping_shr((16i64 as i64) as u32)) as u64);
						v118 = (v110 & 65535u64);
						v119 = v32.wrapping_mul(v117);
						v122 = v119.wrapping_add(v32.wrapping_mul(v118).wrapping_shr(16u64 as u32));
						v124 = (((v40 == 0u64)) as i32);
						v125 = v32.wrapping_mul(v40);
						if ((v124 != (0i64 as i32))) {
							v157 = 0u64;
							break 'b15;
						} else {
							v134 = (v125.wrapping_shr(6u64 as u32) as u32);
							v136 = (((v125 as u32)) & 63u32);
							v138 = v70.wrapping_add(v134.wrapping_shl(3u32 as u32));
							v141 = (((a0.wrapping_add(((v138 as u64))) as u64)) as *const u64).read_unaligned();
							v145 = (((a0.wrapping_add(((v138.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v148 = v141.wrapping_shr(((((v136 & 63u32)) as u64)) as u32);
							v149 = v145.wrapping_shl(1u64 as u32);
							v155 = (((v148 | v149.wrapping_shl(((((63u32.wrapping_sub(v136) & 63u32)) as u64)) as u32))) & v55);
							v157 = v155;
							break 'b15;
						}
					}
					v160 = v44.wrapping_add(v122).wrapping_add(v114).wrapping_add(v157);
					v75 = v160;
					break 'b6;
				} else {
					if ((((((v35 == 2u32)) as i32)) != (0i64 as i32))) {
						'b20: {
							v165 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v166 = (v165 as u64);
							v170 = 1u64.wrapping_shl(((((v165 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
							if ((((((v166 >= 64u64)) as i32)) != (0i64 as i32))) {
								v181 = 18446744073709551615u64;
								break 'b20;
							} else {
								v181 = v170;
								break 'b20;
							}
						}
						v185 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
						v186 = (v185 as u64);
						v187 = a1.wrapping_add(56u32);
						v190 = (((a0.wrapping_add(((v187 as u64))) as u64)) as *const u32).read_unaligned();
						v192 = (((v190 as i32)) as u32);
						v193 = (v187 & v67);
						v195 = v193.wrapping_add(v192.wrapping_mul(8u32));
						(v197, v198) = (v186, 0u64);
						'l25: loop {
							'b34: {
								v199 = v197.wrapping_sub(v198);
								if ((((((v199 > 1u64)) as i32)) != (0i64 as i32))) {
									'b36: {
										v208 = v198.wrapping_add(v199.wrapping_shr(1u64 as u32));
										v209 = v208.wrapping_mul(v166);
										v211 = (v209.wrapping_shr(6u64 as u32) as u32);
										v213 = (((v209 as u32)) & 63u32);
										v215 = v195.wrapping_add(v211.wrapping_shl(3u32 as u32));
										v218 = (((a0.wrapping_add(((v215 as u64))) as u64)) as *const u64).read_unaligned();
										v222 = (((a0.wrapping_add(((v215.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v225 = v218.wrapping_shr(((((v213 & 63u32)) as u64)) as u32);
										v226 = v222.wrapping_shl(1u64 as u32);
										v235 = (((((((((v225 | v226.wrapping_shl(((((63u32.wrapping_sub(v213) & 63u32)) as u64)) as u32))) & v181)) <= v32)) as i32)) != (0i64 as i32));
										if v235 {
											v240 = v208;
											break 'b36;
										} else {
											v240 = v198;
											break 'b36;
										}
									}
									'b41: {
										if v235 {
											v244 = v197;
											break 'b41;
										} else {
											v244 = v208;
											break 'b41;
										}
									}
									v245 = any(&v8);
									if v245 {
										(v197, v198) = (v244, v240);
										continue 'l25;
									} else {
										v204 = 0u64;
										break 'b34;
									}
								} else {
									v204 = v198;
									break 'b34;
								}
							}
							v205 = any(&v8);
							if v205 {
								v249 = v204.wrapping_mul(v40);
								v251 = (v249.wrapping_shr(6u64 as u32) as u32);
								v253 = (((v249 as u32)) & 63u32);
								v255 = v70.wrapping_add(v251.wrapping_shl(3u32 as u32));
								v258 = (((a0.wrapping_add(((v255 as u64))) as u64)) as *const u64).read_unaligned();
								v262 = (((a0.wrapping_add(((v255.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v265 = v258.wrapping_shr(((((v253 & 63u32)) as u64)) as u32);
								v266 = v262.wrapping_shl(1u64 as u32);
								v273 = v44.wrapping_add(((((v265 | v266.wrapping_shl(((((63u32.wrapping_sub(v253) & 63u32)) as u64)) as u32))) & v55)));
								v75 = v273;
								break 'b6;
							} else {
								v75 = 0u64;
								break 'b6;
							}
						}
					} else {
						if ((((((v35 == 5u32)) as i32)) != (0i64 as i32))) {
							'b26: {
								v279 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
								v280 = (v279 as u64);
								v284 = 1u64.wrapping_shl(((((v279 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
								if ((((((v280 >= 64u64)) as i32)) != (0i64 as i32))) {
									v304 = 18446744073709551615u64;
									break 'b26;
								} else {
									v304 = v284;
									break 'b26;
								}
							}
							v305 = v32.wrapping_mul(v280);
							v307 = (v305.wrapping_shr(6u64 as u32) as u32);
							v309 = (((v305 as u32)) & 63u32);
							v311 = v70.wrapping_add(v307.wrapping_shl(3u32 as u32));
							v314 = (((a0.wrapping_add(((v311 as u64))) as u64)) as *const u64).read_unaligned();
							v318 = (((a0.wrapping_add(((v311.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v321 = v314.wrapping_shr(((((v309 & 63u32)) as u64)) as u32);
							v322 = v318.wrapping_shl(1u64 as u32);
							v328 = (((v321 | v322.wrapping_shl(((((63u32.wrapping_sub(v309) & 63u32)) as u64)) as u32))) & v304);
							v329 = a1.wrapping_add(56u32);
							v332 = (((a0.wrapping_add(((v329 as u64))) as u64)) as *const u32).read_unaligned();
							v334 = (((v332 as i32)) as u32);
							v335 = (v329 & v67);
							v337 = v335.wrapping_add(v334.wrapping_mul(8u32));
							v338 = v328.wrapping_mul(v40);
							v340 = (v338.wrapping_shr(6u64 as u32) as u32);
							v342 = (((v338 as u32)) & 63u32);
							v344 = v337.wrapping_add(v340.wrapping_shl(3u32 as u32));
							v347 = (((a0.wrapping_add(((v344 as u64))) as u64)) as *const u64).read_unaligned();
							v351 = (((a0.wrapping_add(((v344.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v354 = v347.wrapping_shr(((((v342 & 63u32)) as u64)) as u32);
							v355 = v351.wrapping_shl(1u64 as u32);
							v362 = v44.wrapping_add(((((v354 | v355.wrapping_shl(((((63u32.wrapping_sub(v342) & 63u32)) as u64)) as u32))) & v55)));
							v75 = v362;
							break 'b6;
						} else {
							'b27: {
								v292 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
								v293 = (v292 as u64);
								v297 = 1u64.wrapping_shl(((((v292 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
								if ((((((v293 >= 64u64)) as i32)) != (0i64 as i32))) {
									v366 = 18446744073709551615u64;
									break 'b27;
								} else {
									v366 = v297;
									break 'b27;
								}
							}
							'b35: {
								v370 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
								v371 = (v370 as u64);
								v372 = a1.wrapping_add(56u32);
								v375 = (((a0.wrapping_add(((v372 as u64))) as u64)) as *const u32).read_unaligned();
								v377 = (((v375 as i32)) as u32);
								v378 = (v372 & v67);
								v380 = v378.wrapping_add(v377.wrapping_mul(8u32));
								v385 = v371.wrapping_mul(v40).wrapping_add(63u64).wrapping_shr(6u64 as u32).wrapping_add(1u64).wrapping_shl(6u64 as u32);
								v386 = v32.wrapping_shr(7u64 as u32);
								v387 = v386.wrapping_mul(v40);
								v389 = (v387.wrapping_shr(6u64 as u32) as u32);
								v391 = (((v387 as u32)) & 63u32);
								v393 = v380.wrapping_add(v389.wrapping_shl(3u32 as u32));
								v396 = (((a0.wrapping_add(((v393 as u64))) as u64)) as *const u64).read_unaligned();
								v400 = (((a0.wrapping_add(((v393.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v403 = v396.wrapping_shr(((((v391 & 63u32)) as u64)) as u32);
								v404 = v400.wrapping_shl(1u64 as u32);
								v410 = (((v403 | v404.wrapping_shl(((((63u32.wrapping_sub(v391) & 63u32)) as u64)) as u32))) & v55);
								v412 = v385.wrapping_add(v386.wrapping_mul(v293));
								v414 = (v412.wrapping_shr(6u64 as u32) as u32);
								v416 = (((v412 as u32)) & 63u32);
								v418 = v380.wrapping_add(v414.wrapping_shl(3u32 as u32));
								v421 = (((a0.wrapping_add(((v418 as u64))) as u64)) as *const u64).read_unaligned();
								v425 = (((a0.wrapping_add(((v418.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v428 = v421.wrapping_shr(((((v416 & 63u32)) as u64)) as u32);
								v429 = v425.wrapping_shl(1u64 as u32);
								v435 = (((v428 | v429.wrapping_shl(((((63u32.wrapping_sub(v416) & 63u32)) as u64)) as u32))) & v366);
								v436 = (v435 & 127u64);
								v437 = v435.wrapping_shr(7u64 as u32);
								v440 = v437.wrapping_add((((v32 & 127u64)).wrapping_mul(v436)));
								v445 = 1u64.wrapping_shl(((((((v436 as u32)) & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
								if ((((((v436 >= 64u64)) as i32)) != (0i64 as i32))) {
									v452 = 18446744073709551615u64;
									break 'b35;
								} else {
									v452 = v445;
									break 'b35;
								}
							}
							v454 = (v440.wrapping_shr(6u64 as u32) as u32);
							v456 = (((v440 as u32)) & 63u32);
							v458 = v70.wrapping_add(v454.wrapping_shl(3u32 as u32));
							v461 = (((a0.wrapping_add(((v458 as u64))) as u64)) as *const u64).read_unaligned();
							v465 = (((a0.wrapping_add(((v458.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v468 = v461.wrapping_shr(((((v456 & 63u32)) as u64)) as u32);
							v469 = v465.wrapping_shl(1u64 as u32);
							v475 = (((v468 | v469.wrapping_shl(((((63u32.wrapping_sub(v456) & 63u32)) as u64)) as u32))) & v452);
							v477 = v44.wrapping_add(v410).wrapping_add(v475);
							v75 = v477;
							break 'b6;
						}
					}
				}
			}
		}
	}
	return v75;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i033c0e38fedcced6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v26: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v30: u32;
	'b4: {
		v1 = k;
		v10 = icd8f8c4988549fc4(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3);
		v12 = (v10.wrapping_shr(32u64 as u32) as u32);
		v13 = (v10 as u32);
		v14 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(3072), v1, a0, v12, 0u32, 4u32);
		v15 = (v14 as u32);
		if ((1u32 <= v13)) {
			(v18, v19) = (1u32, v15);
			'l3: loop {
				v22 = idb9bd1453dcfa4a1(cx, fp.wrapping_add(3072), v1, a0, a1, a2, v12, v18, 1u32, 2u32, a3.wrapping_sub(v13).wrapping_add(v18));
				v23 = v19.wrapping_add(v22);
				v24 = any(&v1);
				if v24 {
					v30 = v18.wrapping_add(1u32);
					if v24 {
						if ((v30 <= v13)) {
							(v18, v19) = (v30, v23);
							continue 'l3;
						} else {
							v26 = v23;
							break 'b4;
						}
					} else {
						v26 = v23;
						break 'b4;
					}
				} else {
					v26 = v23;
					break 'b4;
				}
			}
		} else {
			v26 = v15;
			break 'b4;
		}
	}
	return v26;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0347c448acfabbe0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19) = (v15, v7, v10);
	'l1: loop {
		'b4: {
			v21 = v17.wrapping_add(a3).wrapping_sub(1u32);
			v24 = (v21 & ((!a3.wrapping_sub(1u32))));
			v25 = (v24 as u64);
			v28 = i420471b791297785(cx, fp.wrapping_add(2560), v1, a0, a1, v25.wrapping_add(((a2 as u64))));
			if ((!v28)) {
				v31 = orr_r(v18, v1);
				(v38, v39, v40) = (v31, v17, 4294967295u32);
				break 'b4;
			} else {
				v34 = { let mut b = bits(&v1); let mut o = [0; 8]; if b != 0 { let a = [(v14 as u64); 8]; let xs = words1(splat(v17 as u32)); let ys = words1(splat(v24.wrapping_add(a2) as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v35 = (words1(v34)[first(&v1) & 7] as u32);
				if ((v35 == v17)) {
					v44 = orr_r(v18, v1);
					(v38, v39, v40) = (v44, v17, v24);
					break 'b4;
				} else {
					(v38, v39, v40) = (v18, v35, v19);
					break 'b4;
				}
			}
		}
		v41 = bic_r(v1, v38);
		v42 = any(&v41);
		if v42 {
			(v17, v18, v19) = (v39, v38, v40);
			continue 'l1;
		} else {
			return v40;
		}
	}
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i037b9050ba8c5cd8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v4: R<1>;
	let mut v17: u32;
	let mut v50: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v44: u64;
	'b3: {
		v4 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v17 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v50 = 1u32;
			break 'b3;
		} else {
			v25 = (a2.wrapping_shr(32u64 as u32) as u32);
			v28 = (v25 & v17.wrapping_add(((18446744073709551615u64 as u32))));
			v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (((v31 as i32)) as u32);
			v34 = a1.wrapping_add(0u32);
			v36 = (v34 & ((18446744073709551608u64 as u32)));
			v38 = v36.wrapping_add(v33.wrapping_mul(8u32));
			v43 = (((a0.wrapping_add(((v38.wrapping_add(v28.wrapping_shl(3u32 as u32)) as u64))) as u64)) as *const u64).read_unaligned();
			v44 = i75437aae14c30e74(cx, fp.wrapping_add(7680), v4, a0, splat(a1 as u32), a2);
			if ((((((((v43 & v44)) == v44)) as i32)) != (0i64 as i32))) {
				v50 = 1u32;
				break 'b3;
			} else {
				v50 = 0u32;
				break 'b3;
			}
		}
	}
	return v50;
}

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03b0c6e547881bbf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v17: u32;
	let mut v23: u32;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 != 1u32)) {
			v23 = a2;
			break 'b3;
		} else {
			if ((a2 == 0u32)) {
				v23 = 0u32;
				break 'b3;
			} else {
				if ((a2 == 1u32)) {
					v23 = 1u32;
					break 'b3;
				} else {
					v23 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v23;
}

/// `seq_b`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i03ee536b39f7a95c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u64) {
	let mut v0: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	v0 = k;
	v27 = ceq_r(a2, splat(0u32 as u32));
	v28 = bic_r(v0, v27);
	v29 = bsl_r(v28, splat(4u32 as u32), splat(3u32 as u32));
	v30 = lda_u64(a0, v0);
	v32 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v33 = add_r(v32, a1);
	v35 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v37 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v47 = lda_u32_o(add64(v30, cat_w(add_r(add_r(v35, mul_r(add_r(mul_r(add_r(mul_r(v33, v37), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
	v48 = add_r(v47, a2);
	v50 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v52 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v54 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	v58 = add_r(v50, mul_r(add_r(mul_r(v52, v54), splat(0u32 as u32)), splat(64u32 as u32)));
	v59 = fla((fp as u64).wrapping_add(5120), 32);
	v60 = add64(splat64(a3 as u64), v59);
	stj_u32(v0, v29, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a2, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, v48, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, v58, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i041b8de5167ba023(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v8: R<1>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v53: i64;
	let mut v74: i64;
	let mut v55: u32;
	let mut v59: i64;
	let mut v64: i64;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v72: i64;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = a1.wrapping_shr(12u32 as u32);
		v45 = (a1 & 4095u32);
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = if0d75ac059785aa6(cx, fp.wrapping_add(3072), v8, v43.wrapping_add(((v44.wrapping_mul(64u32) as u64))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44);
			v59 = if0d75ac059785aa6(cx, fp.wrapping_add(3072), v8, v43.wrapping_add(((v55.wrapping_mul(64u32) as u64))), v45);
			v64 = if0d75ac059785aa6(cx, fp.wrapping_add(3072), v8, v43.wrapping_add(((v55.wrapping_add(1u32).wrapping_mul(64u32) as u64))), v45);
			v65 = (v59 as u64);
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v69 = v65.wrapping_shl(((v67 as u64)) as u32);
			v72 = (((v69 | ((v64 as u64)))) as i64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `i128_max`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i045b1c6ce03408cd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v0: R<1>;
	let mut v7: i64;
	let mut v9: i64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: bool;
	let mut v17: bool;
	let mut v15: bool;
	let mut v19: bool;
	let mut v24: u64;
	let mut v28: i64;
	let mut v29: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v37: u64;
	'b3: {
		v0 = k;
		v7 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v9 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v10 = (((a0 as u64)) as *const u64).read_unaligned();
		v11 = (((a1 as u64)) as *const u64).read_unaligned();
		v12 = (v7 < v9);
		if v12 {
			v17 = v12;
			break 'b3;
		} else {
			v15 = (v7 == v9);
			if v15 {
				v19 = (v10 < v11);
				v17 = v19;
				break 'b3;
			} else {
				v17 = v15;
				break 'b3;
			}
		}
	}
	'b8: {
		if v17 {
			v24 = v11;
			break 'b8;
		} else {
			v24 = v10;
			break 'b8;
		}
	}
	'b11: {
		if v17 {
			v28 = v9;
			break 'b11;
		} else {
			v28 = v7;
			break 'b11;
		}
	}
	v29 = (fp as u64).wrapping_add(4096);
	(((v29.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v24);
	(((v29.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v28);
	v34 = (fp as u64).wrapping_add(1024);
	v36 = (fp as u64).wrapping_add(1536);
	v37 = a2.wrapping_add(v36);
	core::ptr::copy((v29 as u64) as *const u8, (v37 as u64) as *mut u8, 16);
	return ;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i04821a6bf2a71b98(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: u32, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v20: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v37: R<1>;
	let mut v46: bool;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v66: R<1>;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: u64;
	let mut v143: u64;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v165: bool;
	let mut v107: bool;
	let mut v137: u32;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v167: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v168: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v190: R<1>;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v186: R<1>;
	let mut v193: bool;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v195: R<1>;
	let mut v289: R<1>;
	let mut v213: u32;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v232: R<2>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v249: R<1>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v272: bool;
	let mut v286: u32;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v283: R<1>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = ceq_r(a6, splat(4294967295u32 as u32));
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43, v44, v45) = (v32, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v46 = any(&v39);
					if v46 {
						v54 = add_r(a2, splat(8u32 as u32));
						v57 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v39, v54), 1);
						v58 = clt_r(splat(v40 as u32), v57);
						v61 = and_r(v58, clt_r(v41, splat(2u32 as u32)));
						v62 = and_r(v39, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v66 = i1fbf4fccf61dfe87(cx, fp.wrapping_add(37376), v62, v28, a3, v40);
								v69 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v40)));
								v70 = add_r(a2, splat(v69 as u32));
								v73 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v62, v70), 1);
								v74 = ceq_r(v66, splat(4294967295u32 as u32));
								v75 = cne_r(v73, splat(1u32 as u32));
								v77 = and_r(v75, cne_r(v73, splat(4u32 as u32)));
								v81 = orr_r(v74, and_r(v77, cne_r(v73, splat(5u32 as u32))));
								v82 = and_r(v62, v81);
								v83 = bic_r(v62, v82);
								v84 = bic_r(v83, v31);
								v85 = any(&v84);
								if v85 {
									'b18: {
										v89 = ceq_r(v73, splat(1u32 as u32));
										v90 = and_r(v84, v89);
										v91 = bic_r(v84, v89);
										v92 = any(&v90);
										if v92 {
											v103 = i66d02683df6f6c02(cx, fp.wrapping_add(37376), v90, a0, v28, a3, a4, a5, v40);
											v106 = v103;
											break 'b18;
										} else {
											v106 = splat64(v20 as u64);
											break 'b18;
										}
									}
									'b28: {
										v107 = any(&v91);
										if v107 {
											v109 = add_r(v70, splat(8u32 as u32));
											v112 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v109), 1);
											v113 = cat_w(v112, R([vdupq_n_u32(0); 1]));
											v114 = add_r(v70, splat(12u32 as u32));
											v117 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v114), 1);
											v122 = bsl_w(v91, orr_r(v113, shl64(cat_w(v117, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v106);
											v125 = v122;
											break 'b28;
										} else {
											v125 = v106;
											break 'b28;
										}
									}
									v127 = ceq_r(v41, splat(0u32 as u32));
									v128 = and_r(v84, v127);
									v129 = bic_r(v84, v127);
									v130 = bsl_r(v128, v66, v42);
									v131 = bsl_w(v128, v125, v43);
									v132 = bsl_r(v129, v66, v44);
									v133 = bsl_w(v129, v125, v45);
									v135 = bsl_r(v84, add_r(v41, splat(1u32 as u32)), v41);
									(v95, v96, v97, v98, v99) = (v135, v130, v131, v132, v133);
									break 'b16;
								} else {
									(v95, v96, v97, v98, v99) = (v41, v42, v43, v44, v45);
									break 'b16;
								}
							}
							v100 = bic_r(v62, v31);
							v101 = any(&v100);
							if v101 {
								v137 = v40.wrapping_add(1u32);
								(v39, v40, v41, v42, v43, v44, v45) = (v100, v137, v95, v96, v97, v98, v99);
								continue 'l3;
							} else {
								(v48, v49, v50, v51, v52) = (v95, v96, v98, v97, v99);
								break 'b9;
							}
						} else {
							(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
							break 'b9;
						}
					} else {
						(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
						break 'b9;
					}
				}
				if v33 {
					v140 = fla((fp as u64).wrapping_add(11776), 368);
					v141 = fla((fp as u64).wrapping_add(23552), 368);
					v142 = (fp as u64).wrapping_add(23552);
					v143 = (fp as u64).wrapping_add(55296);
					ia4566d0e3873dd41(cx, fp.wrapping_add(37376), v32, a0, a6, v142.wrapping_sub(v143));
					cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23552), &v32, 368);
					v147 = fla((fp as u64).wrapping_add(12080), 368);
					stj_u32(v32, v48, |j| (((fp as u64).wrapping_add(12080)).wrapping_add(j as u64 * 368)) as *mut u8);
					v149 = fla((fp as u64).wrapping_add(12056), 368);
					v150 = cat_w(v49, R([vdupq_n_u32(0); 1]));
					stj_u64(v32, orr_r(v150, shl64(cat_w(v50, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12056)).wrapping_add(j as u64 * 368)) as *mut u8);
					v155 = fla((fp as u64).wrapping_add(12040), 368);
					stj_u64(v32, v51, |j| (((fp as u64).wrapping_add(12040)).wrapping_add(j as u64 * 368)) as *mut u8);
					v157 = fla((fp as u64).wrapping_add(12048), 368);
					stj_u64(v32, v52, |j| (((fp as u64).wrapping_add(12048)).wrapping_add(j as u64 * 368)) as *mut u8);
					v159 = ic5e51a3651354bbb(cx, fp.wrapping_add(37376), v32, v140);
					(v162, v163, v164) = (v32, v159, splat(4294967295u32 as u32));
					'l17: loop {
						'b27: {
							v165 = any(&v162);
							if v165 {
								v171 = cne_r(v163, splat(4294967295u32 as u32));
								v172 = and_r(v162, v171);
								v173 = any(&v172);
								if v173 {
									'b32: {
										v177 = cge_r(v163, v164);
										v178 = and_r(v172, v177);
										v179 = bic_r(v172, v178);
										v180 = bic_r(v179, v31);
										v181 = any(&v180);
										if v181 {
											(v190, v191, v192) = (v180, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l31: loop {
												'b39: {
													v193 = any(&v190);
													if v193 {
														v200 = add_r(a2, splat(8u32 as u32));
														v203 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v190, v200), 1);
														v206 = and_r(clt_r(splat(v191 as u32), v203), v192);
														v207 = and_r(v190, v206);
														v208 = any(&v207);
														if v208 {
															'b42: {
																v213 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v191)));
																v214 = add_r(a2, splat(v213 as u32));
																v217 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v207, v214), 1);
																v219 = ceq_r(v217, splat(3u32 as u32));
																v220 = and_r(v207, v219);
																v221 = bic_r(v207, v219);
																v222 = any(&v220);
																if v222 {
																	v225 = i86b5f4761f014467(cx, fp.wrapping_add(37376), v220, a0, v28, a3, a6, v163, v191);
																	v226 = add_r(v214, splat(4u32 as u32));
																	v229 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v220, v226), 1);
																	v232 = i00200d32d9083017(cx, fp.wrapping_add(37376), v220, a0, v28, a3, a6, v163, and_r(R([{ let r = 0usize; vshlq_u32(v229.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)));
																	v234 = bsl_r(v220, eq64(v225, v232), v192);
																	v237 = v234;
																	break 'b42;
																} else {
																	v237 = v192;
																	break 'b42;
																}
															}
															'b47: {
																v238 = any(&v221);
																if v238 {
																	'b48: {
																		v240 = ceq_r(v217, splat(4u32 as u32));
																		v243 = orr_r(v240, ceq_r(v217, splat(5u32 as u32)));
																		v244 = and_r(v221, v243);
																		v245 = bic_r(v221, v243);
																		v246 = any(&v244);
																		if v246 {
																			v253 = i86b5f4761f014467(cx, fp.wrapping_add(37376), v244, a0, v28, a3, a6, v163, v191);
																			v254 = add_r(v214, splat(8u32 as u32));
																			v257 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v254), 1);
																			v258 = cat_w(v257, R([vdupq_n_u32(0); 1]));
																			v259 = add_r(v214, splat(12u32 as u32));
																			v262 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v259), 1);
																			v268 = bsl_r(v244, eq64(v253, orr_r(v258, shl64(cat_w(v262, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v237);
																			v271 = v268;
																			break 'b48;
																		} else {
																			v271 = v237;
																			break 'b48;
																		}
																	}
																	v272 = any(&v245);
																	if v272 {
																		v275 = ceq_r(v217, splat(1u32 as u32));
																		v276 = and_r(v245, v275);
																		v277 = any(&v276);
																		if v277 {
																			v280 = i86b5f4761f014467(cx, fp.wrapping_add(37376), v276, a0, v28, a3, a6, v163, v191);
																			v281 = i66d02683df6f6c02(cx, fp.wrapping_add(37376), v276, a0, v28, a3, a4, a5, v191);
																			v283 = bsl_r(v276, eq64(v280, v281), v271);
																			v249 = v283;
																			break 'b47;
																		} else {
																			v249 = v271;
																			break 'b47;
																		}
																	} else {
																		v249 = v271;
																		break 'b47;
																	}
																} else {
																	v249 = v237;
																	break 'b47;
																}
															}
															v250 = bic_r(v207, v31);
															v251 = any(&v250);
															if v251 {
																v286 = v191.wrapping_add(1u32);
																(v190, v191, v192) = (v250, v286, v249);
																continue 'l31;
															} else {
																v195 = v249;
																break 'b39;
															}
														} else {
															v195 = v192;
															break 'b39;
														}
													} else {
														v195 = v192;
														break 'b39;
													}
												}
												v196 = v195;
												v197 = and_r(v180, v196);
												v198 = bsl_r(v197, v163, v164);
												v186 = v198;
												break 'b32;
											}
										} else {
											v186 = v164;
											break 'b32;
										}
									}
									v187 = bic_r(v172, v31);
									v188 = any(&v187);
									if v188 {
										v289 = ic5e51a3651354bbb(cx, fp.wrapping_add(37376), v187, v140);
										(v162, v163, v164) = (v187, v289, v186);
										continue 'l17;
									} else {
										v167 = v186;
										break 'b27;
									}
								} else {
									v167 = v164;
									break 'b27;
								}
							} else {
								v167 = v164;
								break 'b27;
							}
						}
						v168 = bsl_r(v32, v167, splat(4294967295u32 as u32));
						v37 = v168;
						break 'b4;
					}
				} else {
					v37 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

