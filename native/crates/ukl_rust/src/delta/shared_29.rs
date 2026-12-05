//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_semi_count`'s chunk of every lane.
pub(super) unsafe fn i6e7b57255060192b(cx: Cx) {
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
	i3d17207e1da2957e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_rows_get`, called.
pub(super) unsafe fn i6e9b1e912b2e5239(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: R<4>;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i30e70c6890259ad1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `probe_of2`, called.
pub(super) unsafe fn i6f676b13c71b1f9a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>, a4: u32, a5: R<4>) {
	let mut v1: R<2>;
	let mut v9: R<4>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	v1 = k;
	v9 = fla((cx.fp as u64).wrapping_add(6912), 352);
	v10 = (cx.fp as u64).wrapping_add(18176);
	ia3ab7151712e9249(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v1, a0, a1);
	v12 = (cx.fp as u64).wrapping_add(58368);
	core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 352);
	cpy(at((cx.fp as u64).wrapping_add(6912), iota(0), 352), [(v10 as u64); 8], &v1, 352);
	v15 = fla((cx.fp as u64).wrapping_add(7212), 352);
	{ let i = words2(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(7192), 352);
	v18 = (a2 as u64);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(7176), 352);
	{ let i = words2(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(7184), 352);
	{ let i = words2(iota(0)); stj_u64(v1, a5, |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(29696), 352);
	cpyb((cx.fp as u64).wrapping_add(29696), (cx.fp as u64).wrapping_add(6912), &v1, 352);
	return ;
}

/// `src_place_pass`, called.
pub(super) unsafe fn i6f997ca2b95b19b4(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = id9a53a1297ab8c43(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

/// `k0_args`, called.
pub(super) unsafe fn i6fe8198e10863d2a(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v48: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: i64;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	'b4: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v17 = (l64(a0)[first(&v0) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = (l64(a1)[first(&v0) & 7] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v0, v23);
		v25 = orr_r(v20, v24);
		v26 = (l64(a5)[first(&v0) & 7] as u64);
		v28 = eq64(a5, splat64(v26 as u64));
		v29 = bic_r(v0, v28);
		v30 = orr_r(v25, v29);
		v31 = any(&v30);
		if v31 {
			v33 = add64(a0, splat64(8u64 as u64));
			v34 = lda_u64(v33, v0);
			v35 = add64(a0, splat64(32u64 as u64));
			v36 = lda_u64(v33, v0);
			v37 = i2f283cc2f3426a8a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v34, v35, v36, a4);
			(v43, v44, v45, v46, v47) = (v0, v37, v7, splat((0i64 as i32) as u32), splat(v11 as u32));
			'l3: loop {
				'b9: {
					v48 = any(&v43);
					if v48 {
						v56 = cne_r(v44, splat(4294967295u32 as u32));
						v57 = and_r(v43, v56);
						v58 = any(&v57);
						if v58 {
							'b12: {
								v61 = i3df88aaf9c62f341(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v57, a0, v44);
								v63 = ceq_r(v61, R([vdupq_n_u32(0); 2]));
								v64 = and_r(v57, v63);
								v65 = bic_r(v57, v64);
								v66 = bic_r(v65, v45);
								v67 = any(&v66);
								if v67 {
									v71 = lda_u64(add64(a0, splat64(168u64 as u64)), v66);
									v72 = cat_w(a2, R([vdupq_n_u32(0); 2]));
									v73 = sx64(a3);
									v74 = ((-1i64 as i32) as i64);
									v76 = bsl_r(v66, add_r(v46, splat((1i64 as i32) as u32)), v46);
									v77 = sx64(v46);
									i384853c7ee1ca2bd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a1, 2u32, v71, v72, v73, v74, v77, cat_w(v44, R([vdupq_n_u32(0); 2])));
									v80 = i0af8947d3c847181(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a0, a1, v44, a5);
									v82 = cne_r(v80, splat(4294967295u32 as u32));
									v83 = and_r(v66, v82);
									v84 = bsl_r(v83, v80, v47);
									v85 = orr_r(v45, v83);
									(v88, v89, v90) = (v85, v76, v84);
									break 'b12;
								} else {
									(v88, v89, v90) = (v45, v46, v47);
									break 'b12;
								}
							}
							v91 = bic_r(v57, v88);
							v92 = any(&v91);
							if v92 {
								v94 = i81ce4490118f28e3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v91, a0, a4, v44);
								v95 = bsl_r(v91, v94, v44);
								(v43, v44, v45, v46, v47) = (v91, v95, v88, v89, v90);
								continue 'l3;
							} else {
								(v50, v51) = (v88, v90);
								break 'b9;
							}
						} else {
							(v50, v51) = (v45, v47);
							break 'b9;
						}
					} else {
						(v50, v51) = (v45, v47);
						break 'b9;
					}
				}
				v52 = bic_r(v0, v50);
				v53 = bsl_r(v52, splat(4294967295u32 as u32), v51);
				v41 = v53;
				break 'b4;
			}
		} else {
			v39 = i312052868eb055de(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v17, v21, a2, a3, a4, v26);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `semi_change_semi`'s chunk of every lane.
pub(super) unsafe fn i6ffb61ce51739f17(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i11d627cc1f00d62a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `ukl_tg_exclusive_sum`, called.
pub(super) unsafe fn i7044de532cdd1abe(cx: Cx, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v107: u32;
	let mut v82: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v91: R<4>;
	let mut v95: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v102: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v118: u32;
	v1 = k;
	v10 = and_r(a1, splat(7));
	v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v12 = a2.checked_div(8u32).unwrap_or(0);
	if ((v12 <= 1u32)) {
		v15 = fla((cx.fp as u64).wrapping_add(2048), 4);
		{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v17 = i37b8a2e1a74c960a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, v10);
		v18 = { let v = words2(v17); let l = words2(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
		{ let i = words2(iota(0)); stj_u32(v1, v18, |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v20 = fla((cx.fp as u64).wrapping_add(1792), 8);
		{ let i = words2(iota(0)); stj_u32(v1, sub_r(v17, a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v23 = fla((cx.fp as u64).wrapping_add(1796), 8);
		v24 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
		{ let i = words2(iota(0)); stj_u32(v1, v24, |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(3072), 8);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	} else {
		'b5: {
			v29 = fla((cx.fp as u64).wrapping_add(2048), 4);
			v30 = i37b8a2e1a74c960a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, a0, v10);
			{ let i = words2(iota(0)); stj_u32(v1, v30, |j| (((cx.fp as u64).wrapping_add(2048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v33 = ceq_r(v10, splat(7u32 as u32));
			v34 = and_r(v1, v33);
			v35 = any(&v34);
			if v35 {
				v39 = add64(splat64(a3 as u64), mul64(cat_w(v11, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v40 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
				{ let i = words2(v11); stj_u32(v34, v40, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			if ((v12 <= 8u32)) {
				v48 = clt_r(v10, splat(v12 as u32));
				v49 = and_r(v1, v48);
				v50 = bic_r(v1, v48);
				v54 = ld_u32(base_on(&v49, 0u64.wrapping_add((a3 as u64))), ix_on(v49, v10), 4);
				v55 = bsl_r(v50, splat(0u32 as u32), v54);
				v56 = i37b8a2e1a74c960a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v55, v10);
				v57 = fla((cx.fp as u64).wrapping_add(1792), 8);
				v58 = sub_r(v56, v55);
				v60 = { let v = words2(v58); let l = words2(and_r(v11, splat(7u32 as u32))); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v61 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
				{ let i = words2(iota(0)); stj_u32(v1, sub_r(add_r(v60, v61), a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v65 = fla((cx.fp as u64).wrapping_add(1796), 8);
				v66 = { let v = words2(v56); let l = words2(splat(7u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				{ let i = words2(iota(0)); stj_u32(v1, v66, |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				break 'b8;
			} else {
				'b13: {
					v70 = ceq_r(a1, splat(0u32 as u32));
					v71 = and_r(v1, v70);
					v72 = any(&v71);
					if v72 {
						'b16: {
							if v72 {
								if ((0u32 < v12)) {
									(v98, v99) = (0u32, 0u32);
									'l17: loop {
										v102 = a3.wrapping_add((((v98 as u64)).wrapping_mul(4u64)));
										v103 = (((v102 as u64)) as *const u32).read_unaligned();
										(((v102 as u64)) as *mut u32).write_unaligned(v99);
										v105 = v99.wrapping_add(v103);
										if v72 {
											v118 = v98.wrapping_add(1u32);
											if v72 {
												if ((v118 < v12)) {
													(v98, v99) = (v118, v105);
													continue 'l17;
												} else {
													v107 = v105;
													break 'b16;
												}
											} else {
												v107 = v105;
												break 'b16;
											}
										} else {
											v107 = v105;
											break 'b16;
										}
									}
								} else {
									v107 = 0u32;
									break 'b16;
								}
							} else {
								v107 = 0u32;
								break 'b16;
							}
						}
						(((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v107);
						break 'b13;
					} else {
						break 'b13;
					}
				}
				v82 = fla((cx.fp as u64).wrapping_add(1792), 8);
				v86 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v1, v11), 4);
				v87 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2048)) as *const u32).add(4 * r))));
				{ let i = words2(iota(0)); stj_u32(v1, sub_r(add_r(v86, v87), a0), |j| (((cx.fp as u64).wrapping_add(1792)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				v91 = fla((cx.fp as u64).wrapping_add(1796), 8);
				v95 = (((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v1, splat(v95 as u32), |j| (((cx.fp as u64).wrapping_add(1796)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				break 'b8;
			}
		}
		v75 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v76 = fla((cx.fp as u64).wrapping_add(3072), 8);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	}
}

/// `chains_scan_inner`, called.
pub(super) unsafe fn i707c2d3a1ba63857(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v189: R<2>;
	let mut v194: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v198: u32;
	let mut v199: u32;
	let mut v200: u32;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v211: u64;
	let mut v212: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v247: R<2>;
	let mut v249: R<4>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v299: bool;
	let mut v262: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v326: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v276: R<2>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v335: R<2>;
	let mut v290: R<2>;
	let mut v294: R<2>;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v131);
				v133 = ia9eec55b8fe0f992(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v80);
				(v136, v137, v138, v139, v140, v141) = (v126, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v142 = any(&v136);
						if v142 {
							v150 = clt_r(v137, splat(v133 as u32));
							v151 = and_r(v136, v150);
							v152 = any(&v151);
							if v152 {
								v156 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v137));
								v157 = add_r(v156, splat(4u32 as u32));
								v160 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v157), 1);
								v161 = add_r(v156, splat(8u32 as u32));
								v164 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v161), 1);
								v166 = bsl_r(v151, add_r(v138, v160), v138);
								v169 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v156), 1);
								v172 = bsl_r(v151, add_r(v139, mul_r(v160, v169)), v139);
								v173 = cgt_r(v160, splat(0u32 as u32));
								v174 = and_r(v164, splat(65535u32 as u32));
								v177 = and_r(v173, cgt_r(v174, v140));
								v178 = and_r(v151, v177);
								v179 = bsl_r(v178, v174, v140);
								v183 = bsl_r(v151, add_r(v141, mul_r(v160, R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))), v141);
								v184 = bic_r(v151, v125);
								v185 = any(&v184);
								if v185 {
									v189 = bsl_r(v184, add_r(v137, splat(1u32 as u32)), v137);
									(v136, v137, v138, v139, v140, v141) = (v184, v189, v166, v172, v179, v183);
									continue 'l13;
								} else {
									(v144, v145, v146, v147) = (v183, v166, v172, v179);
									break 'b18;
								}
							} else {
								(v144, v145, v146, v147) = (v141, v138, v139, v140);
								break 'b18;
							}
						} else {
							(v144, v145, v146, v147) = (v141, v138, v139, v140);
							break 'b18;
						}
					}
					(v192, v193) = (v126, splat(16u32 as u32));
					'l21: loop {
						'b26: {
							v194 = any(&v192);
							if v194 {
								v222 = clt_r(v193, mul_r(splat(2u32 as u32), v144));
								v223 = and_r(v192, v222);
								v224 = any(&v223);
								if v224 {
									v228 = bsl_r(v223, mul_r(v193, splat(2u32 as u32)), v193);
									v229 = bic_r(v223, v125);
									(v192, v193) = (v229, v228);
									continue 'l21;
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						}
						v198 = 1200u32.wrapping_add(16u32.wrapping_mul(v133)).wrapping_add(7u32);
						v199 = (!7u32);
						v200 = (v198 & v199);
						v202 = add_r(splat(v200 as u32), mul_r(splat(8u32 as u32), v193));
						v203 = mul_r(splat(4u32 as u32), v145);
						v204 = add_r(v202, v203);
						v207 = and_r(add_r(add_r(v204, v203), splat(7u32 as u32)), splat(v199 as u32));
						v209 = add_r(v207, mul_r(splat(4u32 as u32), v146));
						v211 = (l64(cat_w(v209, R([vdupq_n_u32(0); 2])))[first(&v126) & 7] as u64);
						v212 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v88, 10u32, v211);
						v214 = splat(if ((!v212)) { u32::MAX } else { 0 });
						v215 = and_r(v126, v214);
						v216 = orr_r(v125, v215);
						v217 = bic_r(v126, v216);
						v218 = any(&v217);
						if v218 {
							(v234, v235, v236, v237) = (v217, splat(0u32 as u32), splat(0u32 as u32), v207);
							'l29: loop {
								'b34: {
									v238 = any(&v234);
									if v238 {
										v241 = clt_r(v235, splat(v133 as u32));
										v242 = and_r(v234, v241);
										v243 = any(&v242);
										if v243 {
											v247 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v235));
											v249 = add64(splat64(v132 as u64), cat_w(v247, R([vdupq_n_u32(0); 2])));
											v250 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v242, v247), 1);
											v251 = add_r(v247, splat(4u32 as u32));
											v254 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v242, v251), 1);
											{ let i = words2(v247); stj_u32(v242, v236, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											(v258, v259, v260, v261) = (v242, splat(0u32 as u32), v236, v237);
											'l35: loop {
												'b45: {
													v262 = any(&v258);
													if v262 {
														v270 = clt_r(v259, v254);
														v271 = and_r(v258, v270);
														v272 = any(&v271);
														if v272 {
															v276 = add_r(v202, mul_r(splat(4u32 as u32), v260));
															{ let i = words2(v276); stj_u32(v271, v261, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v281 = bsl_r(v271, add_r(v260, splat(1u32 as u32)), v260);
															v284 = bsl_r(v271, add_r(v261, mul_r(splat(4u32 as u32), v250)), v261);
															v285 = bic_r(v271, v216);
															v286 = any(&v285);
															if v286 {
																v290 = bsl_r(v285, add_r(v259, splat(1u32 as u32)), v259);
																(v258, v259, v260, v261) = (v285, v290, v281, v284);
																continue 'l35;
															} else {
																(v264, v265) = (v281, v284);
																break 'b45;
															}
														} else {
															(v264, v265) = (v260, v261);
															break 'b45;
														}
													} else {
														(v264, v265) = (v260, v261);
														break 'b45;
													}
												}
												v266 = bic_r(v242, v216);
												v267 = any(&v266);
												if v267 {
													v294 = bsl_r(v266, add_r(v235, splat(1u32 as u32)), v235);
													(v234, v235, v236, v237) = (v266, v294, v264, v265);
													continue 'l29;
												} else {
													(v297, v298) = (v217, splat(0u32 as u32));
													break 'b34;
												}
											}
										} else {
											(v297, v298) = (v217, splat(0u32 as u32));
											break 'b34;
										}
									} else {
										(v297, v298) = (v217, splat(0u32 as u32));
										break 'b34;
									}
								}
								'l34: loop {
									'b42: {
										v299 = any(&v297);
										if v299 {
											v320 = clt_r(v298, mul_r(splat(2u32 as u32), v193));
											v321 = and_r(v297, v320);
											v322 = any(&v321);
											if v322 {
												v326 = add_r(splat(v200 as u32), mul_r(splat(4u32 as u32), v298));
												{ let i = words2(v326); stj_u32(v321, splat(0u32 as u32), |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v330 = bic_r(v321, v216);
												v331 = any(&v330);
												if v331 {
													v335 = bsl_r(v330, add_r(v298, splat(1u32 as u32)), v298);
													(v297, v298) = (v330, v335);
													continue 'l34;
												} else {
													break 'b42;
												}
											} else {
												break 'b42;
											}
										} else {
											break 'b42;
										}
									}
									(((v132.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(v133);
									(((v132.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned((words2(v145)[last(&v217)] as u32));
									(((v132.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned((words2(v147)[last(&v217)] as u32));
									(((v132.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned((words2(v193)[last(&v217)] as u32));
									(((v132.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(v200);
									(((v132.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned((words2(v202)[last(&v217)] as u32));
									(((v132.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words2(v204)[last(&v217)] as u32));
									(((v132.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words2(v209)[last(&v217)] as u32));
									return ;
								}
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
	}
}

/// `consolidate_passes_more`, called.
pub(super) unsafe fn i70a16297f536c445(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	'b3: {
		v4 = k;
		v11 = fla((cx.fp as u64).wrapping_add(7424), 208);
		v12 = fla((cx.fp as u64).wrapping_add(14080), 208);
		i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, a0, a1, a2, true);
		v14 = fla((cx.fp as u64).wrapping_add(45056), 208);
		cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(45056), &v4, 208);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v4, 208);
		v17 = fla((cx.fp as u64).wrapping_add(20736), 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, a0, v19);
		v21 = fla((cx.fp as u64).wrapping_add(7628), 208);
		v22 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
		v23 = fla((cx.fp as u64).wrapping_add(22784), 64);
		if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, v20, v22);
		v25 = fla((cx.fp as u64).wrapping_add(28672), 64);
		cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(28672), &v4, 64);
		cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v4, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, a0, v28);
		v30 = ld_u64(((cx.fp as u64).wrapping_add(20736)) as *const u8, iota(0), 64);
		v31 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
		v32 = add64(v30, splat64(12u64 as u64));
		v33 = lda_u32(v32, v4);
		v35 = cge_r(v33, v31);
		v36 = and_r(v4, v35);
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = mul_r(splat(16u32 as u32), v33);
			sta_u32(v32, v37, v40);
			v42 = add64(v30, splat64(16u64 as u64));
			v43 = lda_u32(v42, v37);
			sta_u32(v42, v37, eor_r(v43, splat(1u32 as u32)));
			v47 = bsl_r(v37, clt_r(v40, v31), splat(if false { u32::MAX } else { 0 }));
			v50 = v47;
			break 'b3;
		} else {
			v50 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v50;
}

/// `probe_may`, called.
pub(super) unsafe fn i70ae1bafc0a6b78e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v13: u32;
	let mut v23: bool;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v44: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v67: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v87: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<4>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v127: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v145: R<4>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v159: bool;
	let mut v146: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v188: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v161: R<4>;
	let mut v174: u32;
	let mut v175: R<4>;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v184: R<2>;
	'b4: {
		v8 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v23 = false;
		v24 = (l64(a0)[first(&v8) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			v30 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
			v31 = add64(v30, splat64(432u64 as u64));
			v33 = lda_u32(add64(v31, splat64(24u64 as u64)), v8);
			(v39, v40, v41, v42, v43) = (v8, splat(0u32 as u32), splat(v13 as u32), v11, splat(if v23 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v44 = any(&v39);
					if v44 {
						v52 = clt_r(v40, v33);
						v53 = and_r(v39, v52);
						v54 = any(&v53);
						if v54 {
							v58 = add_r(splat(64u32 as u32), mul_r(v40, splat(16u32 as u32)));
							v62 = lda_u32(add64(v31, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
							v67 = lda_u64(add64(v30, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v40)), R([vdupq_n_u32(0); 2]))), v53);
							v70 = lda_u32(add64(v31, cat_w(v58, R([vdupq_n_u32(0); 2]))), v53);
							v72 = cne_r(and_r(v70, splat(16u32 as u32)), splat(0u32 as u32));
							v73 = v72;
							v74 = and_r(v53, v73);
							v75 = add64(a0, splat64(300u64 as u64));
							v76 = lda_u32(v75, v74);
							v78 = and_r(v72, ceq_r(v62, v76));
							v80 = and_r(v78, ne64(v67, splat64(0u64 as u64)));
							(v83, v84, v85, v86) = (v53, splat(0u32 as u32), v80, v41);
							'l10: loop {
								'b15: {
									v87 = any(&v83);
									if v87 {
										v101 = and_r(clt_r(v84, v62), v85);
										v102 = and_r(v83, v101);
										v103 = any(&v102);
										if v103 {
											v110 = lda_u8(add64(v31, cat_w(add_r(add_r(v58, splat(8u32 as u32)), v84), R([vdupq_n_u32(0); 2]))), v102);
											v111 = v110;
											v113 = lda_u64(add64(a0, splat64(280u64 as u64)), v102);
											v119 = bsl_r(v102, and_r((lo::<2, 4>(shrv64(v113, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v84), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v86);
											v121 = bsl_r(v102, ceq_r(v111, v119), v85);
											v122 = bic_r(v102, v42);
											v123 = any(&v122);
											if v123 {
												v127 = bsl_r(v122, add_r(v84, splat(1u32 as u32)), v84);
												(v83, v84, v85, v86) = (v122, v127, v121, v119);
												continue 'l10;
											} else {
												(v89, v90) = (v121, v119);
												break 'b15;
											}
										} else {
											(v89, v90) = (v85, v86);
											break 'b15;
										}
									} else {
										(v89, v90) = (v85, v86);
										break 'b15;
									}
								}
								'b22: {
									v91 = bic_r(v53, v42);
									v93 = ceq_r(v89, R([vdupq_n_u32(0); 2]));
									v94 = and_r(v91, v93);
									v95 = bic_r(v91, v94);
									v96 = bic_r(v95, v42);
									v97 = any(&v96);
									if v97 {
										'b24: {
											v130 = i37217a5e4e2ad607(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, a0, 0u32);
											v131 = lda_u32(v75, v96);
											v133 = cgt_r(v131, splat(1u32 as u32));
											v134 = and_r(v96, v133);
											v135 = any(&v134);
											if v135 {
												(v156, v157, v158) = (v134, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
												'l23: loop {
													'b31: {
														v159 = any(&v156);
														if v159 {
															v167 = lda_u32(v75, v156);
															v169 = clt_r(v157, v167);
															v170 = and_r(v156, v169);
															v171 = any(&v170);
															if v171 {
																v174 = (words2(v157)[first(&v170) & 7] as u32);
																v175 = i37217a5e4e2ad607(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v170, a0, v174);
																v177 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v170, 0u64, 0u32, v158, v175);
																v178 = bsl_w(v170, v177, v158);
																v179 = bic_r(v170, v42);
																v180 = any(&v179);
																if v180 {
																	v184 = bsl_r(v179, add_r(v157, splat(1u32 as u32)), v157);
																	(v156, v157, v158) = (v179, v184, v178);
																	continue 'l23;
																} else {
																	v161 = v178;
																	break 'b31;
																}
															} else {
																v161 = v158;
																break 'b31;
															}
														} else {
															v161 = v158;
															break 'b31;
														}
													}
													v162 = bic_r(v134, v42);
													v163 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v162, 0u64, 0u32, v161, 24301u64);
													v165 = bsl_w(v162, v163, v130);
													v145 = v165;
													break 'b24;
												}
											} else {
												v145 = v130;
												break 'b24;
											}
										}
										v146 = lo::<2, 4>(v67);
										v148 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, 0u64, 0u32, v145);
										v149 = i49f235436e51a34f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, v30, v146, v148);
										v151 = ceq_r(v149, splat(0u32 as u32));
										v152 = and_r(v96, v151);
										v153 = bsl_r(v152, splat(if false { u32::MAX } else { 0 }), v43);
										v154 = orr_r(v42, v152);
										(v138, v139) = (v154, v153);
										break 'b22;
									} else {
										(v138, v139) = (v42, v43);
										break 'b22;
									}
								}
								v140 = bic_r(v53, v138);
								v141 = any(&v140);
								if v141 {
									v188 = bsl_r(v140, add_r(v40, splat(1u32 as u32)), v40);
									(v39, v40, v41, v42, v43) = (v140, v188, v90, v138, v139);
									continue 'l3;
								} else {
									(v46, v47) = (v138, v139);
									break 'b9;
								}
							}
						} else {
							(v46, v47) = (v42, v43);
							break 'b9;
						}
					} else {
						(v46, v47) = (v42, v43);
						break 'b9;
					}
				}
				v48 = bic_r(v8, v46);
				v49 = bsl_r(v48, splat(if true { u32::MAX } else { 0 }), v47);
				v37 = v49;
				break 'b4;
			}
		} else {
			v35 = i4e37b59dc3377253(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v24, a1);
			v37 = v35;
			break 'b4;
		}
	}
	return v37;
}

/// `merge_encplan_items_n`, called.
pub(super) unsafe fn i71248b577bbe4d06(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	v2 = k;
	v9 = fla((cx.fp as u64).wrapping_add(7424), 208);
	v10 = fla((cx.fp as u64).wrapping_add(14080), 208);
	i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
	v12 = fla((cx.fp as u64).wrapping_add(51712), 208);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(51712), &v2, 208);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v2, 208);
	v15 = fla((cx.fp as u64).wrapping_add(20736), 64);
	v16 = a1.wrapping_add(4u64);
	v17 = (((v16 as u64)) as *const u32).read_unaligned();
	v18 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
	v19 = fla((cx.fp as u64).wrapping_add(7628), 208);
	v20 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v21 = fla((cx.fp as u64).wrapping_add(22784), 64);
	if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
	v23 = fla((cx.fp as u64).wrapping_add(35328), 64);
	cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(35328), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v2, 64);
	v26 = (((v16 as u64)) as *const u32).read_unaligned();
	v27 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(25088), 104);
	v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v31 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v30);
	v32 = fla((cx.fp as u64).wrapping_add(32256), 64);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v2, 64);
	v34 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
	v36 = lda_u32(add64(v34, splat64(4u64 as u64)), v2);
	v37 = fla((cx.fp as u64).wrapping_add(28416), 104);
	ida86d00ae91b14a1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v31 as u64), v9, v36);
	v39 = fla((cx.fp as u64).wrapping_add(57856), 104);
	cpyb((cx.fp as u64).wrapping_add(28416), (cx.fp as u64).wrapping_add(57856), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(28416), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v2, 64);
	v43 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
	v45 = lda_u32(add64(v43, splat64(8u64 as u64)), v2);
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = bic_r(v2, v47);
	v49 = fla((cx.fp as u64).wrapping_add(25188), 104);
	v50 = ld_u32(((cx.fp as u64).wrapping_add(25188)) as *const u8, iota(0), 104);
	v52 = cne_r(v50, splat(0u32 as u32));
	v53 = bic_r(v48, v52);
	return bsl_r(v48, bsl_r(v53, splat(0u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
}

/// `same_cols`, called.
pub(super) unsafe fn i7148508918561923(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: R<2>, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: i64;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v24: R<2>;
	let mut v51: R<2>;
	v2 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v12 = 0i64;
	v13 = false;
	(v15, v16, v17, v18, v19) = (v2, splat(0u32 as u32), splat64(v12 as u64), splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v20 = any(&v15);
			if v20 {
				v28 = clt_r(v16, splat(a5 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v33 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v29, a0, a1, a2);
					v34 = fla((cx.fp as u64).wrapping_add(14080), 80);
					i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v29, a0, v33);
					v36 = fla((cx.fp as u64).wrapping_add(26112), 80);
					cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v29, 80);
					v38 = ide31c47e9f07b5ab(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v29, v34, a2, v16);
					v39 = bsl_w(v29, v38, v17);
					v40 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v29, splat64(a3 as u64), a4, v16);
					v42 = ne64(v39, v40);
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(if false { u32::MAX } else { 0 }), v18);
					v45 = orr_r(v19, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v51 = bsl_r(v46, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18, v19) = (v46, v51, v39, v44, v45);
						continue 'l1;
					} else {
						(v22, v23) = (v45, v44);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v2, v22);
		return bsl_r(v24, splat(if true { u32::MAX } else { 0 }), v23);
	}
}

/// `merge_segments_items`'s chunk of every lane.
pub(super) unsafe fn i7159e2019b84e2a1(cx: Cx) {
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
	idfa3433fe8f7c17d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `anti_rows_anti`'s chunk of every lane.
pub(super) unsafe fn i718753fa2c21240d(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	ibeb9fa6786c9f783(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `house_hash`'s chunk of every lane.
pub(super) unsafe fn i719a8e3048e4f7e1(cx: Cx) {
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
	i16e7665bce0fce37(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_tape_number`, called.
pub(super) unsafe fn i71c761861dfe6ca0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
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
					v41 = i5e2f52b9c41cd8ec(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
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
				v49 = i76ab3ccbdd860925(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i839df1d1efaaea1c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `ukl_sg_shuffle_up_u64`, called.
pub(super) unsafe fn i71e5eec69972b502(cx: Cx, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<4>;
	v1 = k;
	v4 = lo::<2, 4>(a0);
	v5 = { let v = words2(v4); let l = words2(splat(a1 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<2, 4>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let v = words2(v12); let l = words2(splat(a1 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 2])));
}

/// `wave_join_scan_inner`, called.
pub(super) unsafe fn i727008f6e4c54ba1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v43: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v165: u32;
	let mut v166: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v208: u32;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v219: u32;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v204: R<2>;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v225: u32;
	let mut v230: u64;
	let mut v231: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v243: u64;
	let mut v244: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v254: u32;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v284: u64;
	let mut v285: u32;
	let mut v286: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v369: u64;
	let mut v370: R<4>;
	let mut v371: u64;
	let mut v374: u64;
	let mut v375: R<4>;
	let mut v376: u64;
	let mut v320: u32;
	let mut v321: R<2>;
	let mut v326: R<2>;
	let mut v328: R<4>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v339: bool;
	let mut v358: R<2>;
	let mut v341: u32;
	let mut v342: R<2>;
	let mut v347: R<2>;
	let mut v349: R<4>;
	let mut v354: R<2>;
	v13 = k;
	v43 = 0u32;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v13, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v13, v109);
		v111 = bic_r(v13, v110);
		v112 = any(&v111);
		if v112 {
			v124 = cne_r(v92, splat(0u32 as u32));
			v125 = and_r(v111, v124);
			v126 = orr_r(v110, v125);
			v127 = bic_r(v111, v126);
			v128 = any(&v127);
			if v128 {
				v132 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v133 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v132);
				v135 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v135);
				v138 = (((v136.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v140 = (((v133.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v141 = 4u32.wrapping_add(v140);
				v142 = (((v81 as u64)) as *const u32).read_unaligned();
				(v145, v146, v147, v148, v149, v150, v151) = (v127, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v152 = any(&v145);
						if v152 {
							v159 = clt_r(v146, splat(v138 as u32));
							v160 = and_r(v145, v159);
							v161 = any(&v160);
							if v161 {
								'b23: {
									v165 = (((v136.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v166 = bsl_r(v160, splat(v165 as u32), v147);
									v171 = bsl_r(v160, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v166, v146), splat(3u32 as u32)))), v148);
									v174 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v160, v171), 1);
									v177 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v174.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
									v178 = and_r(v160, v177);
									v179 = bic_r(v160, v178);
									v180 = bic_r(v179, v126);
									v181 = any(&v180);
									if v181 {
										v184 = ibda2e037b0e13991(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v180, splat64(v133 as u64), splat64(v136 as u64), v146, v142);
										v185 = v184;
										v186 = and_r(v180, v185);
										v187 = bic_r(v180, v185);
										v188 = and_r(v174, splat(268435455u32 as u32));
										v190 = bsl_r(v186, add_r(v149, v188), v149);
										v192 = bsl_r(v187, add_r(v150, v188), v150);
										v194 = bsl_r(v187, add_r(v151, splat(1u32 as u32)), v151);
										(v197, v198, v199) = (v190, v192, v194);
										break 'b23;
									} else {
										(v197, v198, v199) = (v149, v150, v151);
										break 'b23;
									}
								}
								v200 = bic_r(v160, v126);
								v201 = any(&v200);
								if v201 {
									v204 = bsl_r(v200, add_r(v146, splat(1u32 as u32)), v146);
									(v145, v146, v147, v148, v149, v150, v151) = (v200, v204, v166, v171, v197, v198, v199);
									continue 'l13;
								} else {
									(v154, v155, v156) = (v198, v197, v199);
									break 'b18;
								}
							} else {
								(v154, v155, v156) = (v150, v149, v151);
								break 'b18;
							}
						} else {
							(v154, v155, v156) = (v150, v149, v151);
							break 'b18;
						}
					}
					if v128 {
						'b28: {
							v208 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v208 != 0u32)) {
								v219 = 0u32;
								break 'b28;
							} else {
								v214 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v214);
								v217 = (((v215.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v219 = v217;
								break 'b28;
							}
						}
						v220 = v78.wrapping_add(28u64);
						v221 = (((v220 as u64)) as *const u32).read_unaligned();
						v222 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v64, v221);
						v224 = (((v222.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v225 = 4u32.wrapping_mul(v141);
						v230 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v225 as u32), add_r(splat(v219 as u32), v154))), R([vdupq_n_u32(0); 2])))[first(&v127) & 7] as u64);
						v231 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v127, v89, 4u32, v230);
						v233 = splat(if ((!v231)) { u32::MAX } else { 0 });
						v234 = and_r(v127, v233);
						v235 = orr_r(v126, v234);
						v236 = bic_r(v127, v235);
						v237 = any(&v236);
						if v237 {
							v243 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v225 as u32), add_r(splat(v224 as u32), v155))), R([vdupq_n_u32(0); 2])))[first(&v236) & 7] as u64);
							v244 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v236, v89, 7u32, v243);
							v246 = splat(if ((!v244)) { u32::MAX } else { 0 });
							v247 = and_r(v236, v246);
							v248 = orr_r(v235, v247);
							v249 = bic_r(v236, v248);
							v250 = any(&v249);
							if v250 {
								v254 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v255 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v249, v64, v254);
								v256 = (((v220 as u64)) as *const u32).read_unaligned();
								v257 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v249, v64, v256);
								v259 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v260 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v249, v64, v259);
								(v263, v264, v265, v266, v267, v268, v269, v270, v271, v272) = (v249, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v224 as u32), splat(v43 as u32), splat(v43 as u32), splat(v219 as u32));
								'l33: loop {
									'b38: {
										v273 = any(&v263);
										if v273 {
											v279 = clt_r(v264, splat(v138 as u32));
											v280 = and_r(v263, v279);
											v281 = any(&v280);
											if v281 {
												'b45: {
													v284 = v136.wrapping_add(324u64);
													v285 = (((v284 as u64)) as *const u32).read_unaligned();
													v286 = bsl_r(v280, splat(v285 as u32), v265);
													v291 = bsl_r(v280, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v286, v264), splat(3u32 as u32)))), v266);
													v294 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v280, v291), 1);
													v297 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v294.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
													v298 = and_r(v280, v297);
													v299 = bic_r(v280, v298);
													v300 = bic_r(v299, v248);
													v301 = any(&v300);
													if v301 {
														'b46: {
															v304 = ibda2e037b0e13991(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v300, splat64(v133 as u64), splat64(v136 as u64), v264, v142);
															v305 = v304;
															v306 = and_r(v300, v305);
															v307 = bic_r(v300, v305);
															v308 = any(&v306);
															if v308 {
																v320 = (((v284 as u64)) as *const u32).read_unaligned();
																v321 = bsl_r(v306, splat(v320 as u32), v267);
																v326 = bsl_r(v306, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v321, v264), splat(3u32 as u32)))), v268);
																v328 = add64(splat64(v136 as u64), cat_w(v326, R([vdupq_n_u32(0); 2])));
																{ let i = words2(v326); stj_u32(v306, orr_r(splat(536870912u32 as u32), v269), |j| ((0u64.wrapping_add((v136 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v333 = bsl_r(v306, add_r(v269, and_r(v294, splat(268435455u32 as u32))), v269);
																(v336, v337, v338) = (v321, v326, v333);
																break 'b46;
															} else {
																(v336, v337, v338) = (v267, v268, v269);
																break 'b46;
															}
														}
														v339 = any(&v307);
														if v339 {
															v341 = (((v284 as u64)) as *const u32).read_unaligned();
															v342 = bsl_r(v307, splat(v341 as u32), v270);
															v347 = bsl_r(v307, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v342, v264), splat(3u32 as u32)))), v271);
															v349 = add64(splat64(v136 as u64), cat_w(v347, R([vdupq_n_u32(0); 2])));
															{ let i = words2(v347); stj_u32(v307, orr_r(splat(536870912u32 as u32), v272), |j| ((0u64.wrapping_add((v136 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v354 = bsl_r(v307, add_r(v272, and_r(v294, splat(268435455u32 as u32))), v272);
															(v311, v312, v313, v314, v315, v316) = (v336, v337, v338, v342, v347, v354);
															break 'b45;
														} else {
															(v311, v312, v313, v314, v315, v316) = (v336, v337, v338, v270, v271, v272);
															break 'b45;
														}
													} else {
														(v311, v312, v313, v314, v315, v316) = (v267, v268, v269, v270, v271, v272);
														break 'b45;
													}
												}
												v317 = bic_r(v280, v248);
												v318 = any(&v317);
												if v318 {
													v358 = bsl_r(v317, add_r(v264, splat(1u32 as u32)), v264);
													(v263, v264, v265, v266, v267, v268, v269, v270, v271, v272) = (v317, v358, v286, v291, v311, v312, v313, v314, v315, v316);
													continue 'l33;
												} else {
													(v275, v276) = (v316, v313);
													break 'b38;
												}
											} else {
												(v275, v276) = (v272, v269);
												break 'b38;
											}
										} else {
											(v275, v276) = (v272, v269);
											break 'b38;
										}
									}
									if v250 {
										(((v255.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v275)[last(&v249)] as u32));
										(((v255.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v141);
										(((v257.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v276)[last(&v249)] as u32));
										(((v257.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v141);
										v369 = v260.wrapping_add(336u64);
										v370 = cat_w(v156, R([vdupq_n_u32(0); 2]));
										v371 = (((v369 as u64)) as *const u64).read_unaligned();
										(((v369 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v371 as u64), v370))[last(&v249)] as u64));
										v374 = v260.wrapping_add(328u64);
										v375 = cat_w(v154, R([vdupq_n_u32(0); 2]));
										v376 = (((v374 as u64)) as *const u64).read_unaligned();
										(((v374 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v376 as u64), v375))[last(&v249)] as u64));
										return ;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `runs_index`, called.
pub(super) unsafe fn i727f0a5d2c07b5ba(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: i32) {
	let mut v18: R<2>;
	let mut v22: u64;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v40: R<4>;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v106: u64;
	let mut v108: u64;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<4>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v189: u32;
	let mut v137: R<2>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v226: u32;
	let mut v194: u64;
	let mut v196: u64;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v158: R<2>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v173: R<4>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v232: u8;
	let mut v234: bool;
	let mut v235: R<4>;
	let mut v237: R<4>;
	let mut v307: u64;
	let mut v309: R<2>;
	let mut v243: R<2>;
	let mut v249: R<2>;
	let mut v247: R<2>;
	let mut v313: R<4>;
	let mut v314: u64;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: u64;
	let mut v326: R<2>;
	let mut v185: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v256: u64;
	let mut v259: u64;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v266: R<2>;
	let mut v269: u64;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v276: R<2>;
	let mut v279: u64;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v286: R<2>;
	let mut v289: u64;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v296: R<2>;
	let mut v241: bool;
	let mut v299: u32;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 2]);
	v24 = 0u32;
	v40 = ic928bc2de82ce6bf(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v42 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v44 = a0.wrapping_add(((v42 as u64)));
	v46 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v48 = and_r((lo::<2, 4>(v40)), splat(v46 as u32));
	(v50, v51, v52, v53, v54) = (v18, v48, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v23);
	'l1: loop {
		'b4: {
			v57 = add64(splat64(v44 as u64), mul64(cat_w(v51, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v58 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v50); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v59 = bsl_r(v50, v58, v52);
			v61 = ceq_r(v59, splat(0u32 as u32));
			v62 = and_r(v50, v61);
			v63 = any(&v62);
			if v63 {
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(a1.wrapping_add(1u32) as u32)); let b = bits(&v62); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v67 = bsl_r(v62, v66, v59);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v62, v69);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v53);
				v72 = orr_r(v54, v70);
				v73 = bic_r(v62, v72);
				v75 = ceq_r(v67, splat(4294967295u32 as u32));
				v76 = and_r(v73, v75);
				(v79, v80, v81, v82) = (v72, v76, v67, v71);
				break 'b4;
			} else {
				(v79, v80, v81, v82) = (v54, v23, v59, v53);
				break 'b4;
			}
		}
		'b7: {
			v83 = bic_r(v50, v79);
			v84 = bic_r(v83, v80);
			v85 = any(&v84);
			if v85 {
				v88 = i181f7f03ff258567(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v84, splat64(a0 as u64), sub_r(v81, splat(1u32 as u32)), splat(a1 as u32));
				v89 = v88;
				v90 = and_r(v84, v89);
				v91 = orr_r(v79, v90);
				v92 = bic_r(v84, v91);
				v93 = bic_r(v92, v80);
				v96 = bsl_r(v93, and_r(add_r(v51, splat(1u32 as u32)), splat(v46 as u32)), v51);
				(v99, v100) = (v91, v96);
				break 'b7;
			} else {
				(v99, v100) = (v79, v51);
				break 'b7;
			}
		}
		v101 = bic_r(v50, v99);
		v102 = any(&v101);
		if v102 {
			(v50, v51, v52, v53, v54) = (v101, v100, v59, v82, v99);
			continue 'l1;
		} else {
			'b13: {
				v106 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v108 = (4u32.wrapping_mul(a1) as u64);
				(((a0.wrapping_add(((v106.wrapping_add(v108) as u64))) as u64)) as *mut u32).write_unaligned((words2(v100)[last(&v18)] as u32));
				v113 = v82;
				v114 = and_r(v18, v113);
				v115 = any(&v114);
				if v115 {
					v118 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					(v123, v124, v125, v126, v127) = (v114, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat64(v22 as u64));
					'l12: loop {
						v128 = any(&v123);
						if v128 {
							v131 = clt_r(v124, splat(v118 as u32));
							v132 = and_r(v123, v131);
							v133 = any(&v132);
							if v133 {
								'b28: {
									v137 = add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v124));
									v140 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v132, v137), 1);
									v142 = eq64(v140, splat64(0u64 as u64));
									v143 = and_r(v132, v142);
									v144 = bic_r(v132, v143);
									v145 = any(&v144);
									if v145 {
										v148 = v140;
										v149 = add64(splat64(a0 as u64), v148);
										v150 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v144, splat64(a0 as u64), splat(a1 as u32), v124);
										v158 = bsl_r(v144, and_r((lo::<2, 4>(shr64(mul64(v150, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v46 as u32)), v125);
										v161 = add64(v149, mul64(cat_w(v158, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v163 = { let a = l64(v161); let xs = words2(splat(a1.wrapping_add(1u32) as u32)); let ys = [0; 8]; let b = bits(&v144); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										v164 = bsl_r(v144, v163, v126);
										v165 = v148;
										v173 = bsl_w(v144, mul64(shr64(add64(add64(v165, splat64(4u64.wrapping_mul((((v46 as u64)).wrapping_add(1u64))) as u64)), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v127);
										sta_u32(add64(splat64(a0 as u64), add64(v173, splat64(v108 as u64))), v144, v164);
										(v180, v181, v182) = (v158, v164, v173);
										break 'b28;
									} else {
										(v180, v181, v182) = (v125, v126, v127);
										break 'b28;
									}
								}
								if v133 {
									v185 = bsl_r(v132, add_r(v124, splat(1u32 as u32)), v124);
									(v123, v124, v125, v126, v127) = (v132, v185, v180, v181, v182);
									continue 'l12;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						} else {
							break 'b13;
						}
					}
				} else {
					break 'b13;
				}
			}
			'b22: {
				if ((a2 > (0i64 as i32))) {
					v189 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v189)) {
						v226 = 0u32;
						'l25: loop {
							'b34: {
								v227 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, splat64(a0 as u64), splat(a1 as u32), splat(v226 as u32));
								v228 = v227;
								v232 = (((a0.wrapping_add(((376u32.wrapping_add(v226) as u64))) as u64)) as *const u8).read_unaligned();
								v234 = (((v232 as u32)) == 1u32);
								v235 = v228;
								v237 = eor_r(v235, splat64(9223372036854775808u64 as u64));
								if v234 {
									v243 = lo::<2, 4>(v237);
									v249 = v243;
									break 'b34;
								} else {
									v247 = eor_r(((lo::<2, 4>(v235))), splat(2147483648u32 as u32));
									v249 = v247;
									break 'b34;
								}
							}
							'b37: {
								if v234 {
									v252 = lo::<2, 4>(shr64(v237, (32u64 as u32) % 64));
									v255 = v252;
									break 'b37;
								} else {
									v255 = splat(0u32 as u32);
									break 'b37;
								}
							}
							'b40: {
								v256 = a0.wrapping_add(776u64);
								v259 = v256.wrapping_add(((16u32.wrapping_mul(v226) as u64)));
								v260 = { let a = [(v259 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v262 = clt_r(v249, v260);
								v263 = and_r(v18, v262);
								v264 = any(&v263);
								if v264 {
									{ let b = bits(&v263); let xs = words2(v249); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v259 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
									break 'b40;
								} else {
									break 'b40;
								}
							}
							'b43: {
								v269 = v259.wrapping_add(4u64);
								v270 = { let a = [(v269 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v272 = cgt_r(v249, v270);
								v273 = and_r(v18, v272);
								v274 = any(&v273);
								if v274 {
									{ let b = bits(&v273); let xs = words2(v249); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v269 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
									break 'b43;
								} else {
									break 'b43;
								}
							}
							'b46: {
								v279 = v259.wrapping_add(8u64);
								v280 = { let a = [(v279 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v282 = clt_r(v255, v280);
								v283 = and_r(v18, v282);
								v284 = any(&v283);
								if v284 {
									{ let b = bits(&v283); let xs = words2(v255); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v279 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
									break 'b46;
								} else {
									break 'b46;
								}
							}
							'b49: {
								v289 = v259.wrapping_add(12u64);
								v290 = { let a = [(v289 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v292 = cgt_r(v255, v290);
								v293 = and_r(v18, v292);
								v294 = any(&v293);
								if v294 {
									{ let b = bits(&v293); let xs = words2(v255); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v289 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
									break 'b49;
								} else {
									break 'b49;
								}
							}
							v241 = any(&v18);
							if v241 {
								v299 = v226.wrapping_add(1u32);
								if v241 {
									if ((v299 < v189)) {
										v226 = v299;
										continue 'l25;
									} else {
										break 'b22;
									}
								} else {
									break 'b22;
								}
							} else {
								break 'b22;
							}
						}
					} else {
						break 'b22;
					}
				} else {
					break 'b22;
				}
			}
			'b31: {
				v194 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
				v196 = a0.wrapping_add(((v194 as u64)));
				v199 = add64(splat64(v196 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v201 = { let a = at(0u64.wrapping_add((v196 as u64)), v100, 4); let xs = words2(splat(((a2 as u32)) as u32)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v204 = v201;
				v205 = ceq_r(v204, splat((0i64 as i32) as u32));
				v208 = and_r(v205, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
				v209 = bic_r(v18, v208);
				v210 = bsl_r(v209, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
				v211 = cne_r(v204, splat((0i64 as i32) as u32));
				v215 = and_r(v211, ceq_r(add_r(v204, splat(a2 as u32)), splat((0i64 as i32) as u32)));
				v216 = bic_r(v18, v215);
				v220 = sub_r(v210, bsl_r(v216, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
				v222 = cne_r(v220, splat((0i64 as i32) as u32));
				v223 = and_r(v18, v222);
				v224 = any(&v223);
				if v224 {
					v307 = a0.wrapping_add(644u64);
					{ let a = [(v307 as u64); 8]; let xs = words2(v220); let ys = [0; 8]; let b = bits(&v223); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v313 = mul64(v40, splat64(((a2 as u64)) as u64));
			v314 = a0.wrapping_add(636u64);
			v315 = lo::<2, 4>(v313);
			v316 = { let a = [(v314 as u64); 8]; let xs = words2(v315); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v319 = clt_r(add_r(v316, v315), v316);
			v320 = bic_r(v18, v319);
			v321 = bsl_r(v320, splat(0u32 as u32), splat(1u32 as u32));
			v322 = a0.wrapping_add(640u64);
			{ let a = [(v322 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v313, (32u64 as u32) % 64))), v321)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			return ;
		}
	}
}

/// `clif_tape_end_of`, called.
pub(super) unsafe fn i728c9547e46de3ae(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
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
					v41 = ifdcd18193836831f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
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
				v49 = ib12a8a8b9b5e5c81(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i7f6a1768851898c2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `merge_enc_items_inner`, called.
pub(super) unsafe fn i72a829a9f165e7e6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i3ab3e6685ffe35ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v145 = i2465abf6bcad5bc7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

