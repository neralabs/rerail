//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `extra_col`, called.
pub(super) unsafe fn i43a050d0d47108d0(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v28: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v45: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v69: u32;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v1, 0u32, a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v28 = any(&v23);
					if v28 {
						v37 = lda_u32(add64(a0, splat64(24u64 as u64)), v23);
						v39 = clt_r(splat(v24 as u32), v37);
						v40 = and_r(v23, v39);
						v41 = any(&v40);
						if v41 {
							v45 = 64u32.wrapping_add(v24.wrapping_mul(16u32));
							v48 = lda_u32(add64(a0, splat64(((v45 as u64)) as u64)), v40);
							v49 = ceq_r(v48, splat(32u32 as u32));
							v50 = v49;
							v51 = and_r(v40, v50);
							v53 = bsl_r(v51, sub_r(v25, splat(1u32 as u32)), v25);
							v56 = bsl_r(v51, ceq_r(v25, splat(0u32 as u32)), v49);
							v57 = and_r(v40, v56);
							v61 = lda_u8(add64(a0, splat64(((v45.wrapping_add(8u32) as u64)) as u64)), v57);
							v63 = bsl_r(v57, v61, v26);
							v64 = orr_r(v27, v57);
							v65 = bic_r(v40, v64);
							v66 = any(&v65);
							if v66 {
								v69 = v24.wrapping_add(1u32);
								(v23, v24, v25, v26, v27) = (v65, v69, v53, v63, v64);
								continue 'l3;
							} else {
								(v30, v31, v32) = (v64, v53, v63);
								break 'b9;
							}
						} else {
							(v30, v31, v32) = (v27, v25, v26);
							break 'b9;
						}
					} else {
						(v30, v31, v32) = (v27, v25, v26);
						break 'b9;
					}
				}
				v33 = bic_r(v1, v30);
				v34 = bsl_r(v33, v31, v32);
				v21 = v34;
				break 'b4;
			}
		} else {
			v19 = i1e573cde3711dd89(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `runs_get`, called.
pub(super) unsafe fn i43a07b67cb6eb116(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v26: i64;
	let mut v36: i64;
	let mut v33: i32;
	let mut v34: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v26 = (((a0.wrapping_add(((v13.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i64).read_unaligned();
			v36 = v26;
			break 'b3;
		} else {
			v33 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
			v34 = (v33 as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `sk_log2_q30`, called.
pub(super) unsafe fn i43b5140931deb7d4(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v5: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: u32;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: bool;
	let mut v36: u32;
	v5 = k;
	v10 = { let w0 = l64(a0); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v13 = sub64(splat64(63u64 as u64), cat_w((lo::<2, 4>(v10)), R([vdupq_n_u32(0); 2])));
	v15 = shrv64(shl64(a0, (30u64 as u32) % 64), and_r(lo::<2, 4>(v13), splat(63)));
	(v17, v18, v19) = (v15, splat64(0u64 as u64), 0u32);
	'l1: loop {
		'b6: {
			v21 = shr64(mul64(v17, v17), (30u64 as u32) % 64);
			v22 = shl64(v18, (1u64 as u32) % 64);
			v25 = ge64(v21, splat64(1u64.wrapping_shl(31u64 as u32) as u64));
			v26 = and_r(v5, v25);
			v28 = bsl_w(v26, shr64(v21, (1u64 as u32) % 64), v21);
			v30 = bsl_w(v26, orr_r(v22, splat64(1u64 as u64)), v22);
			v31 = any(&v5);
			if v31 {
				v36 = v19.wrapping_add(1u32);
				if v31 {
					if ((v36 < 30u32)) {
						(v17, v18, v19) = (v28, v30, v36);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		return orr_r(shl64(v13, (30u64 as u32) % 64), v30);
	}
}

/// `xctx`, called.
pub(super) unsafe fn i4404d8c95aa171df(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) {
	let mut v2: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<4>;
	let mut v47: R<2>;
	let mut v53: R<4>;
	let mut v56: R<4>;
	v2 = k;
	v13 = fla((cx.fp as u64).wrapping_add(12800), 288);
	v14 = lda_u64(a0, v2);
	{ let i = words2(iota(0)); stj_u64(v2, v14, |j| (((cx.fp as u64).wrapping_add(12800)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v16 = fla((cx.fp as u64).wrapping_add(12808), 288);
	{ let i = words2(iota(0)); stj_u64(v2, a2, |j| (((cx.fp as u64).wrapping_add(12808)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(12816), 288);
	v20 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v20, |j| (((cx.fp as u64).wrapping_add(12816)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(12820), 288);
	v24 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v24, |j| (((cx.fp as u64).wrapping_add(12820)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v26 = fla((cx.fp as u64).wrapping_add(12824), 288);
	v28 = lda_u32(add64(a1, splat64(32u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, sub_r(v28, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12824)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(12828), 288);
	v33 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v33, |j| (((cx.fp as u64).wrapping_add(12828)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(12832), 288);
	v36 = lda_u32(a1, v2);
	{ let i = words2(iota(0)); stj_u32(v2, v36, |j| (((cx.fp as u64).wrapping_add(12832)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(12836), 288);
	v40 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
	v41 = add_r(v40, splat(112u32 as u32));
	v44 = cat_w(and_r(v41, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v47 = lda_u32(add64(a2, cat_w(v41, R([vdupq_n_u32(0); 2]))), v2);
	{ let i = words2(iota(0)); stj_u32(v2, (lo::<2, 4>(add64(v44, mul64(sx64(v47), splat64((8i64 as i64) as u64))))), |j| (((cx.fp as u64).wrapping_add(12836)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v53 = add64(v13, splat64(40u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(40u64), iota(0), 288), l64(add64(a1, splat64(40u64 as u64))), &v2, 248);
	v56 = fla((cx.fp as u64).wrapping_add(22016), 288);
	cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(12800), &v2, 288);
	return ;
}

/// `k0_pass_header`'s chunk of every lane.
pub(super) unsafe fn i44b12b41421db100(cx: Cx) {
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
	ibaa28057c6fed939(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_retract_header`'s chunk of every lane.
pub(super) unsafe fn i44b7ea8eb461f537(cx: Cx) {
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
	iccbe20540041710c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_ranges`'s chunk of every lane.
pub(super) unsafe fn i44cf7b610680ae93(cx: Cx) {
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
	i032515a04a879dc7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, splat64(v5 as u64), v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `rr_number`, called.
pub(super) unsafe fn i44de85c785b2ca6c(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v146: R<4>;
	let mut v147: bool;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v160: R<2>;
	'b5: {
		v5 = k;
		v25 = lda_u64(add64(a0, splat64(24u64 as u64)), v5);
		v26 = add64(a0, splat64(8u64 as u64));
		v27 = lda_u64(v26, v5);
		v28 = add64(a0, splat64(40u64 as u64));
		v29 = lda_u64(v26, v5);
		v30 = idf58a6017ea9248d(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v5, v27, v28, v29, a1);
		v35 = lda_u32(add64(v25, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v30)), R([vdupq_n_u32(0); 2]))), v5);
		v38 = cne_r(and_r(v35, splat(65535u32 as u32)), splat(44u32 as u32));
		v39 = and_r(v5, v38);
		v40 = bic_r(v5, v39);
		v41 = any(&v40);
		if v41 {
			v43 = fla((cx.fp as u64).wrapping_add(4608), 24);
			zrob((cx.fp as u64).wrapping_add(4608), &v40, 24);
			v45 = lda_u64(a0, v40);
			{ let i = words2(iota(0)); stj_u64(v40, v45, |j| (((cx.fp as u64).wrapping_add(4608)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v47 = fla((cx.fp as u64).wrapping_add(4616), 24);
			v48 = lda_u64(v26, v40);
			v49 = lda_u64(v26, v40);
			v50 = i0f7db3c83871c0a9(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v40, v48, v28, v49, a1);
			{ let i = words2(iota(0)); stj_u32(v40, v50, |j| (((cx.fp as u64).wrapping_add(4616)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v52 = fla((cx.fp as u64).wrapping_add(4620), 24);
			v53 = lda_u64(v26, v40);
			v54 = lda_u64(v26, v40);
			v55 = i544144cf62d5d04b(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v40, v53, v28, v54, a1);
			{ let i = words2(iota(0)); stj_u32(v40, v55, |j| (((cx.fp as u64).wrapping_add(4620)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v57 = fla((cx.fp as u64).wrapping_add(4624), 24);
			{ let i = words2(iota(0)); stj_u8(v40, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(4624)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v59 = fla((cx.fp as u64).wrapping_add(5632), 24);
			cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(4608), &v40, 24);
			v61 = fla((cx.fp as u64).wrapping_add(1536), 24);
			cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v40, 24);
			v64 = ld_u64(((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 24);
			v66 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 24);
			v68 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add(12u64)) as *const u8, iota(0), 24);
			v69 = clt_r(v66, v68);
			v70 = v69;
			v71 = and_r(v40, v70);
			v73 = add64(v64, cat_w(v66, R([vdupq_n_u32(0); 2])));
			v74 = lda_u8(v73, v71);
			v77 = and_r(v69, ceq_r(v74, splat((45i64 as i32) as u32)));
			v78 = lda_u8(v73, v71);
			v80 = ceq_r(v78, splat((45i64 as i32) as u32));
			v81 = v80;
			v82 = bic_r(v71, v81);
			v83 = lda_u8(v73, v82);
			v88 = and_r(v69, orr_r(v80, ceq_r(v83, splat((43i64 as i32) as u32))));
			v89 = and_r(v40, v88);
			v91 = bsl_r(v89, add_r(v66, splat(1u32 as u32)), v66);
			v93 = ceq_r(v91, v68);
			v94 = and_r(v40, v93);
			v95 = orr_r(v39, v94);
			v96 = bic_r(v40, v95);
			v97 = any(&v96);
			if v97 {
				v102 = v77;
				v103 = bic_r(v96, v102);
				v104 = bsl_w(v103, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
				(v107, v108, v109, v110, v111) = (v96, v91, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v95);
				'l6: loop {
					'b11: {
						v112 = any(&v107);
						if v112 {
							v121 = clt_r(v108, v68);
							v122 = and_r(v107, v121);
							v123 = any(&v122);
							if v123 {
								v128 = lda_u8(add64(v64, cat_w(v108, R([vdupq_n_u32(0); 2]))), v122);
								v130 = sub_r(v128, splat(48u32 as u32));
								v131 = cgt_r(v130, splat(9u32 as u32));
								v132 = v131;
								v133 = bic_r(v122, v132);
								v134 = cat_w(v130, R([vdupq_n_u32(0); 2]));
								v135 = sub64(v104, v134);
								v139 = orr_r(v131, lt64(({ let w0 = l64(v135); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v109));
								v140 = and_r(v122, v139);
								v141 = bsl_r(v140, splat(if false { u32::MAX } else { 0 }), v110);
								v142 = orr_r(v111, v140);
								v143 = bic_r(v122, v142);
								v146 = bsl_w(v143, add64(mul64(v109, splat64(10u64 as u64)), v134), v109);
								v147 = any(&v143);
								if v147 {
									v151 = bsl_r(v143, add_r(v108, splat(1u32 as u32)), v108);
									(v107, v108, v109, v110, v111) = (v143, v151, v146, v141, v142);
									continue 'l6;
								} else {
									(v114, v115, v116) = (v142, v146, v141);
									break 'b11;
								}
							} else {
								(v114, v115, v116) = (v111, v109, v110);
								break 'b11;
							}
						} else {
							(v114, v115, v116) = (v111, v109, v110);
							break 'b11;
						}
					}
					v117 = bic_r(v96, v114);
					v118 = any(&v117);
					if v118 {
						v154 = bic_r(v117, v102);
						v156 = sub64(splat64(0u64 as u64), v115);
						sta_u64(a2, v117, bsl_w(v154, v115, v156));
						v160 = bsl_r(v117, splat(if true { u32::MAX } else { 0 }), v116);
						v100 = v160;
						break 'b5;
					} else {
						v100 = v116;
						break 'b5;
					}
				}
			} else {
				v100 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v100 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v100;
}

/// `wave_source_count_inner`, called.
pub(super) unsafe fn i4518eece2b4da651(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v167: u32;
	let mut v171: R<2>;
	let mut v173: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v11, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v11, v103);
		v105 = bic_r(v11, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v118);
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v121);
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v124);
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = i10baac677206cb9f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v119, v125, v122, v86, v126, 1u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (cx.fp as u64).wrapping_add(20736);
				v137 = v72.wrapping_add(24u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v138);
				v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v142 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v141);
				v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v148 = (((v72.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v149 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v148);
				v150 = (cx.fp as u64).wrapping_add(22528);
				i61c823f52504b3f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v72, v139, v142, 8u32, v144, v146, v149);
				v152 = (cx.fp as u64).wrapping_add(28672);
				core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 56);
				core::ptr::copy((v150 as u64) as *const u8, (v136 as u64) as *mut u8, 56);
				v156 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v157 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v156);
				v159 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v160 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v159);
				v161 = (((v123 as u64)) as *const u32).read_unaligned();
				v162 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v161);
				v163 = (((v137 as u64)) as *const u32).read_unaligned();
				v164 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v163);
				v165 = i5d179ba5043623ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v119, v157, v160, v162, v164, v136, v122, v86, v127, 1u32);
				v167 = (((v122.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v171 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v167 as u32), v86), splat(3u32 as u32))));
				v173 = add64(splat64(v122 as u64), cat_w(v171, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v171); stj_u32(v132, orr_r(splat(268435456u32 as u32), v165), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_xpasses_inner`, called.
pub(super) unsafe fn i451afcd367ee822c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: R<2>;
	let mut v88: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v99: R<2>;
	let mut v111: R<2>;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: R<2>;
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
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v160: R<4>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v189: R<4>;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v195: u32;
	let mut v199: bool;
	let mut v201: R<4>;
	let mut v203: R<4>;
	let mut v205: R<4>;
	let mut v207: R<4>;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: R<4>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (cx.fp as u64).wrapping_add(7936);
	v56 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(66048), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v58 = (cx.fp as u64).wrapping_add(82944);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(66048), ..cx }, v5, a5, a3, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v65 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(66048), ..cx }, v5, a5, a3, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v83 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(8u32) as u32), a28);
			v88 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v89 = cge_r(v83, splat(v88 as u32));
			v90 = v89;
			v91 = bic_r(v5, v90);
			v92 = any(&v91);
			if v92 {
				'b8: {
					v95 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v96 = (v95 != 0u32);
					if v96 {
						v111 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v107 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v109 = bsl_r(v91, splat(if ((v107 != 0u32)) { u32::MAX } else { 0 }), splat(if v96 { u32::MAX } else { 0 }));
						v111 = v109;
						break 'b8;
					}
				}
				v112 = bsl_r(v91, v111, v89);
				v99 = v112;
				break 'b7;
			} else {
				v99 = v89;
				break 'b7;
			}
		}
		v100 = v99;
		v101 = and_r(v5, v100);
		v102 = bic_r(v5, v101);
		v103 = any(&v102);
		if v103 {
			'b13: {
				v114 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v115 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i98b1f216b959aaa6(Cx { fp: cx.fp.wrapping_add(66048), ..cx }, v102, v55, v69, v72, false);
				v117 = fla((cx.fp as u64).wrapping_add(86016), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(86016), &v102, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v102, 216);
				v121 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v122 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v123 = v69.wrapping_add(4u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				v125 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(66048), ..cx }, v102, v55, v124);
				v126 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(66048), ..cx }, v102, v125, v121);
				v128 = fla((cx.fp as u64).wrapping_add(69120), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(69120), &v102, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v102, 64);
				v132 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v134 = ld_u32(((cx.fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v136 = ld_u32(((cx.fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
				v137 = (((v123 as u64)) as *const u32).read_unaligned();
				v138 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(66048), ..cx }, v102, v55, v137);
				v139 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v141 = (((v69.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v142 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(66048), ..cx }, v102, v55, v141);
				v143 = fla((cx.fp as u64).wrapping_add(66048), 64);
				cpyb((cx.fp as u64).wrapping_add(66048), (cx.fp as u64).wrapping_add(33792), &v102, 64);
				v145 = ld_u64(((cx.fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
				v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v102);
				v148 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i49ce6c95d7eabc51(Cx { fp: cx.fp.wrapping_add(66048), ..cx }, v102, splat64(v142 as u64), v114, v147);
				v150 = fla((cx.fp as u64).wrapping_add(79872), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(79872), &v102, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v102, 104);
				v154 = ld_u64(((cx.fp as u64).wrapping_add(41472).wrapping_add(0u64)) as *const u8, iota(0), 104);
				v156 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v158 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
				cpyb((cx.fp as u64).wrapping_add(66048), (cx.fp as u64).wrapping_add(33792), &v102, 64);
				v160 = ld_u64(((cx.fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
				v162 = lda_u32(add64(v160, splat64(0u64 as u64)), v102);
				v164 = lda_u32(add64(v132, splat64(24u64 as u64)), v102);
				v166 = clt_r(v164, v162);
				v167 = bic_r(v102, v166);
				v168 = bsl_r(v167, splat(0u32 as u32), v162);
				v170 = clt_r(v83, v168);
				v171 = and_r(v102, v170);
				v172 = bic_r(v102, v170);
				v173 = any(&v171);
				if v173 {
					cpyb((cx.fp as u64).wrapping_add(66048), (cx.fp as u64).wrapping_add(33792), &v171, 64);
					v177 = ld_u64(((cx.fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v178 = fla((cx.fp as u64).wrapping_add(66072), 64);
					v179 = ld_u32(((cx.fp as u64).wrapping_add(66072)) as *const u8, iota(0), 64);
					v180 = fla((cx.fp as u64).wrapping_add(66092), 64);
					v181 = ld_u32(((cx.fp as u64).wrapping_add(66092)) as *const u8, iota(0), 64);
					v182 = fla((cx.fp as u64).wrapping_add(68608), 16);
					{ let i = words2(iota(0)); stj_u64(v171, v177, |j| (((cx.fp as u64).wrapping_add(68608).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u32(v171, v179, |j| (((cx.fp as u64).wrapping_add(68608).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u32(v171, v181, |j| (((cx.fp as u64).wrapping_add(68608).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v189 = fla((cx.fp as u64).wrapping_add(45056), 16);
					cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(68608), &v171, 16);
					cpyb((cx.fp as u64).wrapping_add(66048), (cx.fp as u64).wrapping_add(33792), &v171, 64);
					v192 = ld_u64(((cx.fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v194 = lda_u32(add64(v192, splat64(0u64 as u64)), v171);
					v195 = (((cx.fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v171) as u64 * 64)) as *const u32).read_unaligned();
					id726be44ab208c43(Cx { fp: cx.fp.wrapping_add(66048), ..cx }, v171, v189, v132, 24u32, v132, v195, v136, v194, v83);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v199 = any(&v172);
			if v199 {
				v201 = fla((cx.fp as u64).wrapping_add(54784), 288);
				id8cd9be3edb42d58(Cx { fp: cx.fp.wrapping_add(66048), ..cx }, v172, v114, splat64(v138 as u64));
				v203 = fla((cx.fp as u64).wrapping_add(91136), 288);
				cpyb((cx.fp as u64).wrapping_add(54784), (cx.fp as u64).wrapping_add(91136), &v172, 288);
				v205 = fla((cx.fp as u64).wrapping_add(45568), 288);
				i4404d8c95aa171df(Cx { fp: cx.fp.wrapping_add(66048), ..cx }, v172, v139, v201, splat64(v138 as u64));
				v207 = fla((cx.fp as u64).wrapping_add(88064), 288);
				cpyb((cx.fp as u64).wrapping_add(45568), (cx.fp as u64).wrapping_add(88064), &v172, 288);
				v209 = fla((cx.fp as u64).wrapping_add(64000), 20);
				ica776da5b59f3a74(Cx { fp: cx.fp.wrapping_add(66048), ..cx }, v172, v114);
				v211 = fla((cx.fp as u64).wrapping_add(75776), 20);
				cpyb((cx.fp as u64).wrapping_add(64000), (cx.fp as u64).wrapping_add(75776), &v172, 20);
				v213 = ld_u32(((cx.fp as u64).wrapping_add(64000)) as *const u8, iota(0), 20);
				v214 = fla((cx.fp as u64).wrapping_add(64768), 20);
				ica776da5b59f3a74(Cx { fp: cx.fp.wrapping_add(66048), ..cx }, v172, v114);
				cpyb((cx.fp as u64).wrapping_add(64768), (cx.fp as u64).wrapping_add(75776), &v172, 20);
				v218 = ld_u32(((cx.fp as u64).wrapping_add(64768).wrapping_add(8u64)) as *const u8, iota(0), 20);
				v219 = add_r(v213, v218);
				cpyb((cx.fp as u64).wrapping_add(66048), (cx.fp as u64).wrapping_add(33792), &v172, 64);
				v221 = ld_u64(((cx.fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
				v223 = lda_u32(add64(v221, splat64(4u64 as u64)), v172);
				v224 = mul_r(v219, v223);
				ief0768828aef9fef(Cx { fp: cx.fp.wrapping_add(66048), ..cx }, v172, v205, v132, 32u32, v154, v156, v158, v224, sub_r(v83, v168));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `chains_names_items`'s chunk of every lane.
pub(super) unsafe fn i452ad9040cd48679(cx: Cx) {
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
	i9d35d1362b778862(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `seq_b`, called.
pub(super) unsafe fn i452dd629577f90f2(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	v0 = k;
	v25 = (((a0 as u64)) as *const u64).read_unaligned();
	v27 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
	v29 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v31 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
	v33 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v35 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
	v37 = ceq_r(a2, splat(0u32 as u32));
	v38 = bic_r(v0, v37);
	v39 = bsl_r(v38, splat(4u32 as u32), splat(3u32 as u32));
	v47 = add_r(add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(add_r(splat(v27 as u32), a1), splat(v31 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
	v50 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v0, v47), 1);
	v51 = add_r(v50, a2);
	v57 = add_r(splat(v33 as u32), mul_r(add_r(mul_r(add_r(mul_r(splat(2u32 as u32), a1), a2), splat(v35 as u32)), splat(0u32 as u32)), splat(64u32 as u32)));
	v58 = fla((cx.fp as u64).wrapping_add(5120), 32);
	{ let i = words2(iota(0)); stj_u32(v0, v39, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, v51, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, v57, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	return ;
}

/// `rel_claim_rows`, called.
pub(super) unsafe fn i454a8740c42c1a18(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v25: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v62: R<2>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v75: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v95: bool;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v108: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v141: u32;
	let mut v167: R<2>;
	v4 = k;
	v14 = R([vdupq_n_u32(0); 2]);
	v25 = false;
	v26 = add_r(a3, splat(40u32 as u32));
	v27 = add_r(v26, splat(8u32 as u32));
	v30 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v27), 1);
	v31 = add_r(v26, splat(20u32 as u32));
	v34 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v31), 1);
	v35 = add_r(v26, splat(24u32 as u32));
	v38 = cat_w(and_r(v35, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v41 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v35), 1);
	v45 = lo::<2, 4>(add64(v38, mul64(sx64(v41), splat64((8i64 as i64) as u64))));
	v46 = add_r(v26, splat(12u32 as u32));
	v48 = add64(splat64(a0 as u64), cat_w(v46, R([vdupq_n_u32(0); 2])));
	v49 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v46), 1);
	(v51, v52, v53, v54) = (v4, v49, splat(if v25 { u32::MAX } else { 0 }), v14);
	'l1: loop {
		'b6: {
			v55 = any(&v51);
			if v55 {
				v62 = R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-2))));
				v65 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v62, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64));
				v66 = cat_w(v30, R([vdupq_n_u32(0); 2]));
				v67 = shlv64(v65, and_r(lo::<2, 4>(v66), splat(63)));
				v69 = cat_w(and_r(v52, splat(3)), R([vdupq_n_u32(0); 2]));
				v75 = add64(v67, mul64(v69, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v30, v62), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))));
				v78 = lt64(v75, splat64(((a4 as u64)) as u64));
				v79 = and_r(v51, v78);
				v80 = any(&v79);
				if v80 {
					v88 = lo::<2, 4>(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v30, R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-2))))), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
					(v91, v92, v93, v94) = (v79, 0u32, v53, v54);
					'l7: loop {
						'b15: {
							v95 = any(&v91);
							if v95 {
								v103 = clt_r(splat(v92 as u32), v34);
								v104 = and_r(v91, v103);
								v105 = any(&v104);
								if v105 {
									'b20: {
										v108 = v92.wrapping_mul(776u32);
										v109 = add_r(v45, splat(v108 as u32));
										v110 = add_r(v109, splat(0u32 as u32));
										v113 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v104, v110), 1);
										v114 = mul_r(v88, v113);
										v116 = cge_r(v114, splat(16384u32 as u32));
										v117 = bic_r(v104, v116);
										v119 = i6f6e77cf99b2c312(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v104, a1, a2, v114, bsl_r(v117, splat(64u32 as u32), splat(16384u32 as u32)));
										v121 = ceq_r(v119, splat(4294967295u32 as u32));
										v122 = and_r(v104, v121);
										v123 = bsl_r(v122, splat(if false { u32::MAX } else { 0 }), v93);
										v124 = orr_r(v94, v122);
										v125 = bic_r(v104, v124);
										v126 = any(&v125);
										if v126 {
											v129 = add_r(v109, splat(8u32 as u32));
											v131 = add_r(v129, mul_r(splat(8u32 as u32), v52));
											v133 = add64(splat64(a0 as u64), cat_w(v131, R([vdupq_n_u32(0); 2])));
											v134 = cat_w(v119, R([vdupq_n_u32(0); 2]));
											{ let i = words2(v131); stj_u64(v125, sub64(v134, cat_w(v109, R([vdupq_n_u32(0); 2]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b20;
										} else {
											break 'b20;
										}
									}
									if v126 {
										v141 = v92.wrapping_add(1u32);
										(v91, v92, v93, v94) = (v125, v141, v123, v124);
										continue 'l7;
									} else {
										(v97, v98) = (v124, v123);
										break 'b15;
									}
								} else {
									(v97, v98) = (v94, v93);
									break 'b15;
								}
							} else {
								(v97, v98) = (v94, v93);
								break 'b15;
							}
						}
						'b21: {
							v99 = bic_r(v79, v97);
							v100 = any(&v99);
							if v100 {
								v144 = add_r(v52, splat(1u32 as u32));
								{ let i = words2(v46); stj_u32(v99, v144, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v146 = add_r(v26, splat(4u32 as u32));
								v148 = add64(splat64(a0 as u64), cat_w(v146, R([vdupq_n_u32(0); 2])));
								v149 = R(core::array::from_fn(|r| vshlq_u32(v144.0[r], vdupq_n_s32(-2))));
								v153 = shlv64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v149, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), and_r(lo::<2, 4>(v66), splat(63)));
								v155 = cat_w(and_r(v144, splat(3)), R([vdupq_n_u32(0); 2]));
								{ let i = words2(v146); stj_u32(v99, (lo::<2, 4>(add64(v153, mul64(v155, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v30, v149), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))))))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b21;
							} else {
								break 'b21;
							}
						}
						if v100 {
							v167 = add_r(v52, splat(1u32 as u32));
							(v51, v52, v53, v54) = (v99, v167, v98, v97);
							continue 'l1;
						} else {
							(v57, v58) = (v97, v98);
							break 'b6;
						}
					}
				} else {
					(v57, v58) = (v54, v53);
					break 'b6;
				}
			} else {
				(v57, v58) = (v54, v53);
				break 'b6;
			}
		}
		'b12: {
			v59 = bic_r(v4, v57);
			v60 = any(&v59);
			if v60 {
				v170 = add_r(v26, splat(0u32 as u32));
				v172 = add64(splat64(a0 as u64), cat_w(v170, R([vdupq_n_u32(0); 2])));
				v173 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v59, v170), 1);
				{ let i = words2(v170); stj_u32(v59, add_r(v173, splat(a4 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v176 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
				v179 = v176;
				break 'b12;
			} else {
				v179 = v58;
				break 'b12;
			}
		}
		return v179;
	}
}

/// `clif_tape_end_of`, called.
pub(super) unsafe fn i4589c49b4791fa7b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v30: u32;
	let mut v31: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v16 == 17u32)) {
			v19 = if780d15932b1a1ba(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a1, a2, a3);
			v21 = (v19.wrapping_shr(32u64 as u32) as u32);
			v23 = i1027266fdd0f9893(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a1, a2, v21, ((v19 as u32)), 0u32, 1u32, a3);
			v25 = clt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v1, v25);
			v28 = ibfcac2853e825135(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3, bsl_r(v26, v23, splat(1u32 as u32)));
			v33 = v28;
			break 'b3;
		} else {
			v30 = i11c6306118cfe2d6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
			v31 = i3d3cfdbb9e1fe385(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3, v30);
			v33 = splat(v31 as u32);
			break 'b3;
		}
	}
	return v33;
}

/// `clif_tape_first_child`, called.
pub(super) unsafe fn i45c6074e50f72dfb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v27: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	'b3: {
		v0 = k;
		v15 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v15 == 17u32)) {
			v18 = i8e27b01e036c98ba(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v27 = v18;
			break 'b3;
		} else {
			v20 = ia98addaefc84e69f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, a3);
			v22 = cgt_r(v20, splat(1u32 as u32));
			v23 = bic_r(v0, v22);
			v25 = bsl_r(v23, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `replace_rows_header_items_inner`, called.
pub(super) unsafe fn i45d28ad63d58ddb7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_atom`, called.
#[inline(never)]
pub(super) unsafe fn i45d58c4e9c49b432(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: i64, a5: R<2>, a6: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: i64;
	let mut v24: i64;
	let mut v25: R<4>;
	let mut v26: i64;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: i64;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v0 = k;
		v14 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v15 = i1f9708a8fe4b0241(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, splat64(a0 as u64), a5, v14, splat64(a6 as u64));
		v17 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v23 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
			v24 = (a2 as i64);
			v25 = sx64(a3);
			v26 = ((-1i64 as i32) as i64);
			v27 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
			i0ef2a9d5bfc2423b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v19, a1, 1u32, splat64(v23 as u64), splat64(v24 as u64), v25, splat64(v26 as u64), splat64(a4 as u64), v27);
			v29 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
			v31 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
			v33 = ic4fb831af69d2283(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v19, a0, a1, a2, a3, a5, v29, ((a4 == v31)), a6);
			v35 = cne_r(v33, splat(4294967295u32 as u32));
			v36 = and_r(v19, v35);
			v37 = bsl_r(v36, v33, v15);
			v38 = orr_r(v18, v36);
			v39 = bic_r(v19, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v45 = ie488369ed792bdb8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v39, a0, a5, 30u32);
					v47 = ceq_r(v45, splat(4294967295u32 as u32));
					v48 = bic_r(v39, v47);
					v49 = any(&v48);
					if v49 {
						v52 = i8d97d407599e51db(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v48, a0, a1, splat(a2 as u32), a3, v45, a6);
						v53 = bsl_r(v48, v52, splat(4294967295u32 as u32));
						v56 = v53;
						break 'b8;
					} else {
						v56 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v57 = bsl_r(v39, v56, v37);
				v43 = v57;
				break 'b5;
			} else {
				v43 = v37;
				break 'b5;
			}
		} else {
			v43 = v15;
			break 'b5;
		}
	}
	return v43;
}

/// `merge_ranks_items_inner`, called.
pub(super) unsafe fn i45eee0f99616804c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i6d8ae55322c9f6dd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `chains_scan_items_inner`, called.
pub(super) unsafe fn i45fc7781828d0511(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_end_of`, called.
pub(super) unsafe fn i45fd508b403063f6(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v13: u32;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v18 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
		v20 = ceq_r(v18, splat(17u32 as u32));
		v21 = and_r(v1, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i56e7040f14f4d86d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v21, a0, a1, a2, a3);
			v26 = lo::<2, 4>(shr64(v24, (32u64 as u32) % 64));
			v28 = i51f095b3b4dd7418(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v21, a0, a1, a2, v26, (lo::<2, 4>(v24)), 0u32, 1u32, a3);
			v30 = clt_r(v28, splat(1u32 as u32));
			v31 = bic_r(v21, v30);
			v33 = i5d8db046ba0dd723(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v21, a0, a1, a2, a3, bsl_r(v31, v28, splat(1u32 as u32)));
			(v36, v37) = (v21, v33);
			break 'b3;
		} else {
			(v36, v37) = (v10, splat(v13 as u32));
			break 'b3;
		}
	}
	'b6: {
		v38 = bic_r(v1, v36);
		v39 = any(&v38);
		if v39 {
			v41 = i3464a546d5404b74(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v38, a0, a1, a2, a3);
			v42 = i5d8db046ba0dd723(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v38, a0, a1, a2, a3, v41);
			v43 = bsl_r(v38, v42, v37);
			v46 = v43;
			break 'b6;
		} else {
			v46 = v37;
			break 'b6;
		}
	}
	return v46;
}

/// `consolidate_enc_items`'s chunk of every lane.
pub(super) unsafe fn i4608b9ce701d72e6(cx: Cx) {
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
	i0b8608c03620d3ee(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_encsum_items`'s chunk of every lane.
pub(super) unsafe fn i461fb8793969ebd9(cx: Cx) {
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
	i74422c9e7be49acd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_join_scan_items_inner`, called.
pub(super) unsafe fn i4638f2236430d199(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `claim`, called.
pub(super) unsafe fn i46486d674486b062(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19) = (v15, v7, v10);
	'l1: loop {
		'b4: {
			v21 = v17.wrapping_add(a3).wrapping_sub(1u32);
			v24 = (v21 & ((!a3.wrapping_sub(1u32))));
			v25 = (v24 as u64);
			v28 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, v25.wrapping_add(((a2 as u64))));
			if ((!v28)) {
				v31 = orr_r(v18, v1);
				(v38, v39, v40) = (v31, v17, 4294967295u32);
				break 'b4;
			} else {
				v34 = { let a = [(v14 as u64); 8]; let xs = words2(splat(v17 as u32)); let ys = words2(splat(v24.wrapping_add(a2) as u32)); let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v35 = (words2(v34)[first(&v1) & 7] as u32);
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

/// `clif_f16_column`, called.
pub(super) unsafe fn i466888467f4c0d90(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v35: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v39: u32;
	let mut v46: u32;
	let mut v48: u32;
	'b3: {
		v1 = k;
		v15 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v16 = a4.wrapping_mul(v15);
		v21 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = v16.wrapping_add(v21);
		if ((a3 == 0u32)) {
			v35 = v22;
			break 'b3;
		} else {
			'b6: {
				v30 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v32 = v30.wrapping_sub(a4.wrapping_shl(10u32 as u32));
				if ((v32 < 1024u32)) {
					v39 = v32;
					break 'b6;
				} else {
					v39 = 1024u32;
					break 'b6;
				}
			}
			v46 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v48 = v22.wrapping_add(v39.wrapping_mul(v46));
			v35 = v48;
			break 'b3;
		}
	}
	return v35;
}

/// `wave_filter_write_inner`, called.
pub(super) unsafe fn i468c674c4fa3a91c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
	let mut v55: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: u64;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v168: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u64;
	let mut v174: u64;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u64;
	let mut v190: bool;
	let mut v193: u32;
	let mut v194: u64;
	let mut v195: R<4>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: R<2>;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v238: R<2>;
	v11 = k;
	v55 = 0u64;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v11, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v11, v107);
		v109 = bic_r(v11, v108);
		v110 = any(&v109);
		if v110 {
			v122 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v123 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v109, v62, v122);
			v125 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v126 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v109, v62, v125);
			v128 = (((v126.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v132 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v128 as u32), v90), splat(3u32 as u32))));
			v135 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v109, v132), 1);
			v136 = (((v79 as u64)) as *const u32).read_unaligned();
			v139 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v135.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
			v140 = and_r(v109, v139);
			v141 = orr_r(v108, v140);
			v142 = bic_r(v109, v141);
			v143 = any(&v142);
			if v143 {
				v146 = v76.wrapping_add(20u64);
				v147 = (((v146 as u64)) as *const u32).read_unaligned();
				v148 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v142, v62, v147);
				v149 = i10baac677206cb9f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v142, v123, v148, v126, v90, v136, 5u32);
				v151 = ceq_r(v149, splat(4294967295u32 as u32));
				v152 = and_r(v142, v151);
				v153 = orr_r(v141, v152);
				v154 = bic_r(v142, v153);
				v155 = any(&v154);
				if v155 {
					'b17: {
						v158 = (cx.fp as u64).wrapping_add(21248);
						v159 = v76.wrapping_add(24u64);
						v160 = (((v159 as u64)) as *const u32).read_unaligned();
						v161 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v160);
						v163 = (((v76.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v164 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v163);
						v166 = (((v79.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v168 = (((v79.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v170 = (((v76.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v171 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v170);
						v172 = (cx.fp as u64).wrapping_add(23040);
						i61c823f52504b3f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v76, v161, v164, 8u32, v166, v168, v171);
						v174 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v174 as u64) as *const u8, (v172 as u64) as *mut u8, 56);
						core::ptr::copy((v172 as u64) as *const u8, (v158 as u64) as *mut u8, 56);
						v177 = i02122780d1020fc4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v123, v126, v90, v136);
						v178 = v177;
						v179 = and_r(v154, v178);
						v180 = bic_r(v154, v178);
						v181 = any(&v179);
						if v181 {
							v185 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v186 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v179, v62, v185);
							v189 = v186;
							break 'b17;
						} else {
							v189 = v55;
							break 'b17;
						}
					}
					'b20: {
						v190 = any(&v180);
						if v190 {
							v193 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v194 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v180, v62, v193);
							v195 = bsl_w(v180, splat64(v194 as u64), splat64(v189 as u64));
							v198 = v195;
							break 'b20;
						} else {
							v198 = splat64(v189 as u64);
							break 'b20;
						}
					}
					v199 = and_r(v135, splat(268435455u32 as u32));
					v200 = v76.wrapping_add(8u64);
					v201 = (((v200 as u64)) as *const u32).read_unaligned();
					v202 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v201);
					v203 = v76.wrapping_add(12u64);
					v204 = (((v203 as u64)) as *const u32).read_unaligned();
					v205 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v204);
					v206 = (((v146 as u64)) as *const u32).read_unaligned();
					v207 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v206);
					v208 = (((v159 as u64)) as *const u32).read_unaligned();
					v209 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v208);
					v210 = i5d179ba5043623ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v123, v202, v205, v207, v209, v158, v126, v90, v149, 5u32);
					v211 = (((v200 as u64)) as *const u32).read_unaligned();
					v212 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v211);
					v213 = (((v203 as u64)) as *const u32).read_unaligned();
					v214 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v213);
					v215 = (((v146 as u64)) as *const u32).read_unaligned();
					v216 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v215);
					v217 = (((v159 as u64)) as *const u32).read_unaligned();
					v218 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v217);
					v219 = i7a819c910ce4ee2e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, splat64(v62 as u64), splat64(v123 as u64), splat64(v212 as u64), splat64(v214 as u64), splat64(v216 as u64), splat64(v218 as u64), splat64(v158 as u64), splat64(v126 as u64), v90, v149, 5u32, v198, v199);
					v220 = add_r(v199, v219);
					(v222, v223) = (v154, v220);
					'l21: loop {
						v224 = any(&v222);
						if v224 {
							v228 = clt_r(v223, add_r(v199, v210));
							v229 = and_r(v222, v228);
							v230 = any(&v229);
							if v230 {
								icb77ad32ed57b174(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v229, v198, v223);
								v234 = bic_r(v229, v153);
								v235 = any(&v234);
								if v235 {
									v238 = add_r(v223, splat(1u32 as u32));
									(v222, v223) = (v234, v238);
									continue 'l21;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `drop_parts_header_items`'s chunk of every lane.
pub(super) unsafe fn i46be823427f01ea0(cx: Cx) {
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
	ie62459f41bc95f33(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

