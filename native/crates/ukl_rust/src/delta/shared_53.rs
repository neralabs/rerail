//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `intern_hash_items`'s chunk of every lane.
pub(super) unsafe fn ic61585e5231c0ac9(cx: Cx) {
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
	i1407d6d1dc12b4bb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_start_stated`, called.
pub(super) unsafe fn ic6162bb06f19323b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: u32;
	v1 = k;
	v10 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<2, 4>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<2, 4>(v10);
	v14 = ibffddd52e206e1a2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, 0u32, 4u32);
	v15 = lo::<2, 4>(v14);
	(v17, v18, v19) = (v1, 1u32, v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(splat(v18 as u32), v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i9574e44f4b3cbc20(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, a0, a1, a2, v12, v18, 1u32, 2u32, add_r(sub_r(a3, v13), splat(v18 as u32)));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v37 = v18.wrapping_add(1u32);
						(v17, v18, v19) = (v26, v37, v34);
						continue 'l1;
					} else {
						v22 = v34;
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
		return v22;
	}
}

/// `state_get`, called.
#[inline(never)]
pub(super) unsafe fn ic62e24d47daa3c3e(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	v0 = k;
	v5 = i571c76b677f8264c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla((cx.fp as u64).wrapping_add(6400), 80);
	i1dc32ed0aa14eea3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla((cx.fp as u64).wrapping_add(18432), 80);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v0, 80);
	v10 = i9436e2294987fa3c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, splat(a2 as u32), splat(a3 as u32));
	return v10;
}

/// `wv_run_bound`, called.
pub(super) unsafe fn ic6396fbf28c0c6e2(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v71: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v72: R<2>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	'b5: {
		v0 = k;
		v12 = add64(a0, splat64(208u64 as u64));
		v13 = fla((cx.fp as u64).wrapping_add(11776), 56);
		cpy(at((cx.fp as u64).wrapping_add(11776), iota(0), 56), l64(v12), &v0, 56);
		v15 = fla((cx.fp as u64).wrapping_add(11828), 56);
		v16 = ld_u32(((cx.fp as u64).wrapping_add(11828)) as *const u8, iota(0), 56);
		v17 = ceq_r(v16, splat(2u32 as u32));
		v18 = v17;
		v19 = and_r(v0, v18);
		v20 = fla((cx.fp as u64).wrapping_add(11820), 56);
		v21 = ld_u32(((cx.fp as u64).wrapping_add(11820)) as *const u8, iota(0), 56);
		v23 = and_r(v17, ceq_r(v21, splat(1u32 as u32)));
		v24 = v23;
		v25 = and_r(v0, v24);
		v26 = fla((cx.fp as u64).wrapping_add(11816), 56);
		v27 = ld_u32(((cx.fp as u64).wrapping_add(11816)) as *const u8, iota(0), 56);
		v30 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
		v31 = and_r(v0, v30);
		v32 = bic_r(v0, v31);
		v33 = any(&v32);
		if v33 {
			v35 = fla((cx.fp as u64).wrapping_add(9728), 4);
			{ let i = words2(iota(0)); stj_u32(v32, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9728)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v37 = i938ecb45242ab115(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v32, a0, a1, a2, v35);
			v39 = ceq_r(v37, splat(4294967295u32 as u32));
			v40 = and_r(v32, v39);
			v41 = orr_r(v31, v40);
			v42 = bic_r(v32, v41);
			v43 = any(&v42);
			if v43 {
				v48 = fla((cx.fp as u64).wrapping_add(17408), 56);
				cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 56), l64(v12), &v42, 56);
				v50 = ld_u64(((cx.fp as u64).wrapping_add(17408)) as *const u8, iota(0), 56);
				v51 = fla((cx.fp as u64).wrapping_add(17440), 56);
				v52 = ld_u32(((cx.fp as u64).wrapping_add(17440)) as *const u8, iota(0), 56);
				v57 = lda_u32(add64(v50, mul64(cat_w(add_r(v52, a2), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v42);
				v58 = i3bee7927786c9e19(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v42, a0, v57);
				v59 = add64(a0, splat64(224u64 as u64));
				v60 = lda_u64(v59, v42);
				v63 = lda_u32(add64(v60, cat_w(v37, R([vdupq_n_u32(0); 2]))), v42);
				(v66, v67, v68) = (v42, v63, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v69 = any(&v66);
						if v69 {
							v75 = cne_r(v67, splat(0u32 as u32));
							v76 = and_r(v66, v75);
							v77 = any(&v76);
							if v77 {
								v80 = sub_r(v67, splat(1u32 as u32));
								v81 = ic8b48053a400ca6d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v76, a0, a1, v58, v80);
								v82 = v81;
								v83 = and_r(v76, v82);
								v85 = bsl_r(v83, add_r(v68, splat(1u32 as u32)), v68);
								v86 = bic_r(v76, v41);
								v87 = any(&v86);
								if v87 {
									v90 = lda_u64(v59, v86);
									v91 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9728)) as *const u32).add(4 * r))));
									v96 = lda_u32(add64(v90, cat_w(add_r(v91, mul_r(splat(4u32 as u32), v80)), R([vdupq_n_u32(0); 2]))), v86);
									(v66, v67, v68) = (v86, v96, v85);
									continue 'l6;
								} else {
									v71 = v85;
									break 'b11;
								}
							} else {
								v71 = v68;
								break 'b11;
							}
						} else {
							v71 = v68;
							break 'b11;
						}
					}
					v72 = bsl_r(v42, v71, splat(0u32 as u32));
					v46 = v72;
					break 'b5;
				}
			} else {
				v46 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v46 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v46;
}

/// `po_joins`, called.
pub(super) unsafe fn ic6457d95becd5e04(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: R<2>;
	let mut v13: R<4>;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: u32;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: u32;
	let mut v38: R<2>;
	let mut v41: R<2>;
	'b3: {
		v3 = k;
		v10 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a1 as u64)) as *const u64).read_unaligned();
		v12 = i49fa3c15f569dd84(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, a0, a1, a2);
		v13 = ie0f89437ccfcbe23(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, a0, v10, v12, 4u32);
		v15 = (((v11.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v17 = ne64(v13, splat64(((v15 as i64)) as u64));
		v18 = v17;
		v19 = and_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v23 = (((v11.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v26 = bsl_r(v19, ne64(v13, splat64(((v23 as i64)) as u64)), v17);
			v29 = v26;
			break 'b3;
		} else {
			v29 = v17;
			break 'b3;
		}
	}
	'b6: {
		v30 = v29;
		v31 = and_r(v3, v30);
		v32 = any(&v31);
		if v32 {
			v35 = (((v11.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v38 = bsl_r(v31, ne64(v13, splat64(((v35 as i64)) as u64)), v29);
			v41 = v38;
			break 'b6;
		} else {
			v41 = v29;
			break 'b6;
		}
	}
	return v41;
}

/// `ix_entry`, called.
pub(super) unsafe fn ic6515204291ee420(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v17: R<2>;
	let mut v21: R<2>;
	v2 = k;
	v10 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
	v11 = add_r(v10, splat(112u32 as u32));
	v14 = cat_w(and_r(v11, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v17 = lda_u32(add64(a0, cat_w(v11, R([vdupq_n_u32(0); 2]))), v2);
	v21 = lo::<2, 4>(add64(v14, mul64(sx64(v17), splat64((8i64 as i64) as u64))));
	return add_r(v21, mul_r(a2, splat(120u32 as u32)));
}

/// `wv_xvalue`, called.
#[inline(never)]
pub(super) unsafe fn ic678e6c93c29ae38(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v1: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v30: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: u32;
	let mut v54: u64;
	let mut v55: i64;
	let mut v80: i64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v74: u64;
	let mut v75: u32;
	let mut v83: u32;
	let mut v86: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v101: u32;
	let mut v102: u32;
	let mut v109: u32;
	let mut v110: i64;
	let mut v112: u32;
	let mut v119: u32;
	let mut v120: i32;
	let mut v121: u32;
	let mut v126: u32;
	let mut v135: i32;
	let mut v132: i32;
	let mut v136: u32;
	let mut v137: u32;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u32;
	let mut v153: i64;
	let mut v156: u32;
	let mut v159: u32;
	let mut v160: i64;
	'b3: {
		v1 = k;
		v24 = (((a0.wrapping_add(232u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v30 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v32 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v33 = (a1 & 255u32);
		v35 = (a1.wrapping_shr(16u32 as u32) & 255u32);
		if ((((a1.wrapping_shr(8u32 as u32) & 255u32)) == 253u32)) {
			v40 = 4u32.wrapping_add(v33);
			v42 = (((v26.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v49 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v42.wrapping_mul(v28).wrapping_add(v40))) as u64))) as u64)) as *const u32).read_unaligned();
			v54 = (((v24.wrapping_add(((384u32.wrapping_add(16u32.wrapping_mul(v49)) as u64))) as u64)) as *const u64).read_unaligned();
			v55 = (v54 as i64);
			v80 = v55;
			break 'b3;
		} else {
			'b6: {
				v57 = v26.wrapping_add(324u64);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v65 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v58.wrapping_mul(v28).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v66 = ib0df6478f34918e3(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v30, v65, v33);
				v70 = (((v30.wrapping_add(((v66.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v71 = i3ea521a0e95832c9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v32, v70);
				v74 = v30.wrapping_add(((v66.wrapping_add(12u32) as u64)));
				v75 = (((v74 as u64)) as *const u32).read_unaligned();
				if ((((v75.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
					v83 = i99c45c6d5409acb4(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v32, a0.wrapping_add(208u64), v71);
					v86 = v83;
					break 'b6;
				} else {
					v86 = 4294967295u32;
					break 'b6;
				}
			}
			if ((v86 != 4294967295u32)) {
				v89 = a0.wrapping_add(208u64);
				v90 = (cx.fp as u64).wrapping_add(17920);
				core::ptr::copy((v89 as u64) as *const u8, (v90 as u64) as *mut u8, 56);
				v92 = (((v90 as u64)) as *const u64).read_unaligned();
				v93 = (cx.fp as u64).wrapping_add(17952);
				v94 = (((v93 as u64)) as *const u32).read_unaligned();
				v99 = (((v92.wrapping_add((((v94.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v100 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1, a0, v99);
				v101 = 4u32.wrapping_add(v33);
				v102 = (((v57 as u64)) as *const u32).read_unaligned();
				v109 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v102.wrapping_mul(v28).wrapping_add(v101))) as u64))) as u64)) as *const u32).read_unaligned();
				v110 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v100, v109, v35);
				v80 = v110;
				break 'b3;
			} else {
				'b13: {
					v112 = (((v57 as u64)) as *const u32).read_unaligned();
					v119 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v112.wrapping_mul(v28).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v120 = (v119 as i32);
					v121 = (((v74 as u64)) as *const u32).read_unaligned();
					if ((((v121.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
						v126 = (((v74 as u64)) as *const u32).read_unaligned();
						if ((((v126.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							v132 = v120.wrapping_neg();
							v135 = v132;
							break 'b13;
						} else {
							v135 = v120;
							break 'b13;
						}
					} else {
						v135 = v120;
						break 'b13;
					}
				}
				'b18: {
					v136 = 4u32.wrapping_add(v33);
					v137 = (((v57 as u64)) as *const u32).read_unaligned();
					v144 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v137.wrapping_mul(v28).wrapping_add(v136))) as u64))) as u64)) as *const u32).read_unaligned();
					v145 = a0.wrapping_add(208u64);
					v146 = i4cd34a1598cf5bf9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v32, v145, v71);
					if ((((v144 & 2147483648u32)) != 0u32)) {
						if ((v146 != 4294967295u32)) {
							v153 = i1b938f8ef3ea0229(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, a0, v145, v146, v144, v35);
							v80 = v153;
							break 'b3;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				v156 = (((v74 as u64)) as *const u32).read_unaligned();
				v159 = icb199b1ea5b6300b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, a0, v71, ((v156.wrapping_shr(8u32 as u32) & 255u32)), v135);
				v160 = ib32b6d95ef4ac756(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, a0, v32, v71, v159, v144, v35);
				v80 = v160;
				break 'b3;
			}
		}
	}
	return v80;
}

/// `rx_class`, called.
pub(super) unsafe fn ic67d8caf06278dec(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v3: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v62: bool;
	'b3: {
		v3 = k;
		v14 = ceq_r(a1, splat(92u32 as u32));
		v15 = and_r(v3, v14);
		v16 = bic_r(v3, v14);
		v17 = any(&v15);
		if v17 {
			sta_u32(add64(a0, splat64(40u64 as u64)), v15, splat(10u32 as u32));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v23 = any(&v16);
	if v23 {
		'b8: {
			v26 = ceq_r(a1, splat(91u32 as u32));
			v27 = and_r(v16, v26);
			v28 = bic_r(v16, v26);
			v29 = any(&v27);
			if v29 {
				v32 = add64(a0, splat64(44u64 as u64));
				v33 = lda_u32(v32, v27);
				sta_u32(v32, v27, add_r(v33, splat(1u32 as u32)));
				sta_u32(add64(a0, splat64(40u64 as u64)), v27, splat(7u32 as u32));
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v40 = any(&v28);
		if v40 {
			'b13: {
				v43 = ceq_r(a1, splat(93u32 as u32));
				v44 = and_r(v28, v43);
				v45 = bic_r(v28, v43);
				v46 = any(&v44);
				if v46 {
					v49 = add64(a0, splat64(44u64 as u64));
					v50 = lda_u32(v49, v44);
					sta_u32(v49, v44, sub_r(v50, splat(1u32 as u32)));
					v53 = add64(a0, splat64(40u64 as u64));
					v54 = lda_u32(v49, v44);
					v56 = ceq_r(v54, splat(0u32 as u32));
					v57 = bic_r(v44, v56);
					sta_u32(v53, v44, bsl_r(v57, splat(9u32 as u32), splat(0u32 as u32)));
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v62 = any(&v45);
			if v62 {
				sta_u32(add64(a0, splat64(40u64 as u64)), v45, splat(9u32 as u32));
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
}

/// `own_of`, called.
pub(super) unsafe fn ic68440b4e21633e4(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v36: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v45: u32;
	let mut v47: u64;
	let mut v49: u64;
	'b3: {
		v3 = k;
		v14 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v17 = (cx.fp as u64).wrapping_add(7168);
		(((v17 as u64)) as *mut u64).write_unaligned(a1);
		v19 = (cx.fp as u64).wrapping_add(7176);
		(((v19 as u64)) as *mut u64).write_unaligned(a1.wrapping_add(((((623u32 & ((!63u32)))) as u64))));
		v25 = (cx.fp as u64).wrapping_add(7184);
		v27 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
		v30 = (cx.fp as u64).wrapping_add(7188);
		v31 = (cx.fp as u64).wrapping_add(15104);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a1, v14);
		v33 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v33 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v36 = (((v31.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		(((v30 as u64)) as *mut u32).write_unaligned(v36);
		v38 = (cx.fp as u64).wrapping_add(7192);
		v40 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v40 != 0u32)) {
			v45 = 1u32;
			break 'b3;
		} else {
			v45 = 0u32;
			break 'b3;
		}
	}
	(((v38 as u64)) as *mut u32).write_unaligned(v45);
	v47 = v17.wrapping_add(32u64);
	core::ptr::copy((a0 as u64) as *const u8, (v47 as u64) as *mut u8, 216);
	v49 = (cx.fp as u64).wrapping_add(17408);
	core::ptr::copy((v17 as u64) as *const u8, (v49 as u64) as *mut u8, 248);
	return ;
}

/// `rr_lang_name`, called.
pub(super) unsafe fn ic710499a32bcc07a(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v35: u64;
	let mut v40: u32;
	let mut v43: u64;
	let mut v45: u64;
	'b3: {
		v3 = k;
		v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
		v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
		v18 = (cx.fp as u64).wrapping_add(1536);
		core::ptr::write_bytes((v18 as u64) as *mut u8, 0, 24);
		(((v18 as u64)) as *mut u64).write_unaligned(a0);
		v21 = (cx.fp as u64).wrapping_add(1544);
		if ((a1 > 0u32)) {
			v29 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = v29;
			break 'b3;
		} else {
			v32 = 0u32;
			break 'b3;
		}
	}
	(((v21 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v32));
	v35 = (cx.fp as u64).wrapping_add(1548);
	v40 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v35 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v40));
	v43 = (cx.fp as u64).wrapping_add(1552);
	(((v43 as u64)) as *mut u8).write_unaligned((false as u8));
	v45 = (cx.fp as u64).wrapping_add(2560);
	core::ptr::copy((v18 as u64) as *const u8, (v45 as u64) as *mut u8, 24);
	return ;
}

/// `wave_source_count_items_inner`, called.
pub(super) unsafe fn ic7558a335ad05479(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `po_key`, called.
pub(super) unsafe fn ic75e18e440aa9ea0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v13 = clt_r(a2, splat(64u32 as u32));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v13);
		v16 = any(&v14);
		if v16 {
			v19 = lda_u64(add64(a1, splat64(16u64 as u64)), v14);
			v21 = lda_u32(add64(a1, splat64(56u64 as u64)), v14);
			v22 = add_r(v21, splat(1704u32 as u32));
			v27 = lda_u32(add64(v19, cat_w(add_r(v22, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v14);
			v30 = v27;
			break 'b3;
		} else {
			v30 = splat(v9 as u32);
			break 'b3;
		}
	}
	'b6: {
		v31 = any(&v15);
		if v31 {
			v34 = lda_u64(add64(a1, splat64(24u64 as u64)), v15);
			v36 = lda_u64(add64(a1, splat64(32u64 as u64)), v15);
			v37 = i09299849a240311d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v15, a0, v34, v36, a2);
			v38 = bsl_r(v15, v37, v30);
			v41 = v38;
			break 'b6;
		} else {
			v41 = v30;
			break 'b6;
		}
	}
	return v41;
}

/// `wv_row_hash`, called.
pub(super) unsafe fn ic7a8b9fa8169681a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v26: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v45: R<2>;
	let mut v50: R<2>;
	let mut v53: u32;
	v1 = k;
	v19 = eor_r(splat(2654435769u32 as u32), a9);
	(v21, v22, v23) = (v1, 0u32, v19);
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v30 = add_r(a8, splat(8u32 as u32));
				v33 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v21, v30), 1);
				v35 = clt_r(splat(v22 as u32), v33);
				v36 = and_r(v21, v35);
				v37 = any(&v36);
				if v37 {
					v40 = i3d111cf6c0f127cc(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v36, a0, a1, a2, a3, a4, a5, a6, a7, a8, v22);
					v41 = v40;
					v45 = bsl_r(v36, mul_r(eor_r(v23, (lo::<2, 4>(v41))), splat(2246822519u32 as u32)), v23);
					v50 = bsl_r(v36, mul_r(eor_r(v45, (lo::<2, 4>(shr64(v41, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v23);
					if v37 {
						v53 = v22.wrapping_add(1u32);
						(v21, v22, v23) = (v36, v53, v50);
						continue 'l1;
					} else {
						v26 = v50;
						break 'b6;
					}
				} else {
					v26 = v23;
					break 'b6;
				}
			} else {
				v26 = v23;
				break 'b6;
			}
		}
		return eor_r(v26, R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `merge_stats`'s chunk of every lane.
pub(super) unsafe fn ic7db7e715ffc22b6(cx: Cx) {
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
	if59b405d792a2bbf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `house_hash_items_inner`, called.
pub(super) unsafe fn ic83a69dda544184b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v142 = i6341ea7fd0bf655b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `wv_own_set_chain`, called.
pub(super) unsafe fn ic868dd2594054a2f(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<4>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: R<4>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	'b3: {
		v3 = k;
		v21 = add64(a0, splat64(192u64 as u64));
		v22 = lda_u64(v21, v3);
		v23 = lda_u64(v21, v3);
		v25 = lda_u32(add64(a0, splat64(200u64 as u64)), v3);
		v27 = lda_u32(add64(v23, splat64(324u64 as u64)), v3);
		v34 = lda_u32(add64(v22, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v27, v25), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v3);
		v35 = add64(a0, splat64(176u64 as u64));
		v36 = lda_u64(v35, v3);
		v37 = lda_u64(v35, v3);
		v38 = lda_u64(v35, v3);
		v40 = lda_u32(add64(v38, splat64(488u64 as u64)), v3);
		v45 = lda_u32(add64(v38, cat_w(add_r(v40, mul_r(splat(4u32 as u32), v34)), R([vdupq_n_u32(0); 2]))), v3);
		v49 = lda_u32(add64(v37, cat_w(add_r(v45, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v50 = ia6b6c88f51b7cee3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v36, v34, v49);
		v51 = lda_u64(v35, v3);
		v54 = lda_u32(add64(v51, cat_w(v50, R([vdupq_n_u32(0); 2]))), v3);
		v55 = cne_r(v54, splat(6u32 as u32));
		v56 = v55;
		v57 = bic_r(v3, v56);
		v58 = any(&v57);
		if v58 {
			v60 = lda_u64(v35, v57);
			v64 = lda_u32(add64(v60, cat_w(add_r(v50, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v57);
			v67 = bsl_r(v57, cne_r(and_r(v64, splat(16777216u32 as u32)), splat(0u32 as u32)), v55);
			v70 = v67;
			break 'b3;
		} else {
			v70 = v55;
			break 'b3;
		}
	}
	'b8: {
		v71 = v70;
		v72 = and_r(v3, v71);
		v73 = bic_r(v3, v72);
		v74 = any(&v73);
		if v74 {
			'b9: {
				v76 = add64(a0, splat64(184u64 as u64));
				v77 = lda_u64(v76, v73);
				v78 = lda_u64(v35, v73);
				v82 = lda_u32(add64(v78, cat_w(add_r(v50, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v73);
				v83 = i742e79d5191b0b74(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v73, v77, v82);
				v85 = ceq_r(v83, splat(4294967295u32 as u32));
				v86 = bic_r(v73, v85);
				v87 = any(&v86);
				if v87 {
					v92 = lda_u64(v76, v86);
					v94 = id30f4e7ee48f685f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v86, v92, add64(a0, splat64(208u64 as u64)), v83);
					v95 = bsl_r(v86, v94, splat(4294967295u32 as u32));
					v98 = v95;
					break 'b9;
				} else {
					v98 = splat(4294967295u32 as u32);
					break 'b9;
				}
			}
			'b12: {
				v99 = cne_r(v98, splat(4294967295u32 as u32));
				v100 = v99;
				v101 = and_r(v73, v100);
				v102 = any(&v101);
				if v102 {
					v104 = lda_u64(v76, v101);
					v106 = lda_u32(add64(a0, splat64(244u64 as u64)), v101);
					v108 = add_r(mul_r(v106, splat(8u32 as u32)), v98);
					v110 = lda_u32(add64(v104, splat64(324u64 as u64)), v101);
					v116 = lda_u32(add64(v104, cat_w(add_r(add_r(v110, mul_r(splat(128u32 as u32), v108)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v101);
					v118 = bsl_r(v101, cne_r(v116, splat(0u32 as u32)), v99);
					v121 = v118;
					break 'b12;
				} else {
					v121 = v99;
					break 'b12;
				}
			}
			v122 = bsl_r(v73, v121, splat(if false { u32::MAX } else { 0 }));
			v90 = v122;
			break 'b8;
		} else {
			v90 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v90;
}

/// `merge_encruns_items_inner`, called.
pub(super) unsafe fn ic87b3b5ff7e38e19(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v142 = i2fbc22fcd16baeb8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `wv_run_key`, called.
pub(super) unsafe fn ic8b48053a400ca6d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v20: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: u32;
	v1 = k;
	v11 = add64(a0, splat64(176u64 as u64));
	v12 = lda_u64(v11, v1);
	v13 = icfc596e015fc57ce(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v12, a1);
	(v15, v16, v17) = (v1, 0u32, splat(if true { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v18 = any(&v15);
			if v18 {
				v22 = lda_u64(v11, v15);
				v26 = lda_u32(add64(v22, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v15);
				v29 = and_r(clt_r(splat(v16 as u32), v26), v17);
				v30 = and_r(v15, v29);
				v31 = any(&v30);
				if v31 {
					'b9: {
						v37 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-(((v16 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
						v38 = and_r(v30, v37);
						v39 = any(&v38);
						if v39 {
							v42 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a2, a3, splat(v16 as u32));
							v47 = i192557683c2da12f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v16))) as u32)));
							v49 = bsl_r(v38, eq64(v42, v47), v17);
							v52 = v49;
							break 'b9;
						} else {
							v52 = v17;
							break 'b9;
						}
					}
					if v31 {
						v54 = v16.wrapping_add(1u32);
						(v15, v16, v17) = (v30, v54, v52);
						continue 'l1;
					} else {
						v20 = v52;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

/// `chains_finish_inner`, called.
pub(super) unsafe fn ic8c1351cc4b06fdb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v28: R<2>;
	let mut v59: R<2>;
	let mut v87: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v119: R<2>;
	let mut v124: u32;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v147: R<2>;
	let mut v143: u32;
	let mut v145: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: u64;
	let mut v160: u64;
	let mut v163: u32;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v174: R<2>;
	let mut v175: u32;
	let mut v176: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v199: u32;
	let mut v202: u32;
	let mut v206: u32;
	let mut v210: u32;
	let mut v211: bool;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u32;
	let mut v184: u32;
	let mut v185: u64;
	let mut v187: u64;
	let mut v260: R<2>;
	let mut v261: u32;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v262: bool;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v322: R<2>;
	let mut v323: u32;
	let mut v227: u32;
	let mut v231: u32;
	let mut v232: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v238: R<2>;
	let mut v271: u32;
	let mut v274: u64;
	let mut v275: u32;
	let mut v277: bool;
	let mut v324: bool;
	let mut v250: bool;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v241: u64;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v245: u32;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v281: u64;
	let mut v282: u32;
	let mut v287: u32;
	let mut v291: u32;
	let mut v292: u32;
	let mut v297: u32;
	let mut v301: u32;
	let mut v302: bool;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v372: R<2>;
	let mut v373: u32;
	let mut v255: R<2>;
	let mut v257: u32;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v333: u32;
	let mut v337: u32;
	let mut v338: bool;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v344: u32;
	let mut v346: bool;
	let mut v374: bool;
	let mut v311: u32;
	let mut v349: bool;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: bool;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v385: u32;
	let mut v389: u32;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: bool;
	let mut v409: R<2>;
	let mut v410: u32;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v319: u32;
	let mut v360: u64;
	let mut v361: u32;
	let mut v416: bool;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v369: u32;
	let mut v406: u32;
	let mut v431: u32;
	let mut v434: u32;
	let mut v438: u32;
	let mut v442: u32;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v451: bool;
	let mut v462: R<2>;
	let mut v463: u32;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v594: R<2>;
	let mut v596: R<2>;
	let mut v598: R<2>;
	let mut v601: R<2>;
	let mut v602: u32;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v469: bool;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v615: bool;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v590: u32;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: bool;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v482: u32;
	let mut v486: u32;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v500: u32;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v506: u32;
	let mut v632: u32;
	let mut v635: u32;
	let mut v639: u32;
	let mut v643: u32;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: bool;
	let mut v651: R<2>;
	let mut v652: i64;
	let mut v653: i32;
	let mut v654: i64;
	let mut v655: u32;
	let mut v656: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v972: u64;
	let mut v973: u32;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: bool;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: bool;
	let mut v520: R<2>;
	let mut v521: bool;
	let mut v679: bool;
	let mut v693: R<2>;
	let mut v694: u32;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v1014: u64;
	let mut v1015: u32;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v1021: bool;
	let mut v587: u32;
	let mut v527: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v703: bool;
	let mut v690: R<2>;
	let mut v691: bool;
	let mut v1023: u64;
	let mut v535: bool;
	let mut v538: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: bool;
	let mut v969: u32;
	let mut v548: u64;
	let mut v550: u32;
	let mut v551: u64;
	let mut v555: u32;
	let mut v556: u64;
	let mut v560: u32;
	let mut v561: bool;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v567: R<2>;
	let mut v543: R<2>;
	let mut v546: R<2>;
	let mut v711: u32;
	let mut v716: u32;
	let mut v720: u32;
	let mut v721: u32;
	let mut v725: u32;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v739: u32;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v745: u32;
	let mut v573: u64;
	let mut v577: u32;
	let mut v580: bool;
	let mut v581: R<2>;
	let mut v584: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v585: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: bool;
	let mut v766: u64;
	let mut v768: u32;
	let mut v771: R<2>;
	let mut v772: u32;
	let mut v773: R<2>;
	let mut v966: u32;
	let mut v774: bool;
	let mut v802: bool;
	let mut v776: R<2>;
	let mut v806: R<2>;
	let mut v809: R<2>;
	let mut v777: R<2>;
	let mut v782: R<2>;
	let mut v783: bool;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v788: R<2>;
	let mut v791: u64;
	let mut v792: u32;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: u32;
	let mut v797: R<2>;
	let mut v798: u32;
	let mut v800: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: bool;
	let mut v838: R<2>;
	let mut v840: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v814: bool;
	let mut v929: R<2>;
	let mut v930: u32;
	let mut v931: R<2>;
	let mut v854: R<2>;
	let mut v856: R<2>;
	let mut v861: bool;
	let mut v822: u32;
	let mut v824: R<2>;
	let mut v827: R<2>;
	let mut v932: bool;
	let mut v863: u64;
	let mut v865: u64;
	let mut v869: u32;
	let mut v870: u64;
	let mut v872: u32;
	let mut v873: bool;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: bool;
	let mut v879: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: bool;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: bool;
	let mut v934: R<2>;
	let mut v885: u64;
	let mut v889: u32;
	let mut v892: bool;
	let mut v893: R<2>;
	let mut v896: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: bool;
	let mut v834: u32;
	let mut v942: R<2>;
	let mut v945: R<2>;
	let mut v950: R<2>;
	let mut v951: R<2>;
	let mut v952: bool;
	let mut v897: R<2>;
	let mut v900: R<2>;
	let mut v902: R<2>;
	let mut v908: R<2>;
	let mut v955: u32;
	let mut v958: R<2>;
	let mut v960: R<4>;
	let mut v961: R<2>;
	let mut v909: bool;
	let mut v914: R<2>;
	let mut v916: R<2>;
	let mut v922: R<2>;
	let mut v924: R<2>;
	v28 = k;
	v59 = R([vdupq_n_u32(0); 2]);
	v87 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v89 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3 as u64)) as *const u32).read_unaligned();
	v91 = (cx.fp as u64).wrapping_add(7936);
	v92 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v94 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v94 as u64) as *const u8, (v92 as u64) as *mut u8, 176);
	core::ptr::copy((v92 as u64) as *const u8, (v91 as u64) as *mut u8, 176);
	v97 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v28, a5, a3, a27);
	if ((v97 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v101 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v28, a5, a3, v97);
			v105 = a1.wrapping_add((((v97.wrapping_mul(v87) as u64)).wrapping_mul(4u64)));
			v108 = a2.wrapping_add(((v97.wrapping_mul(v89) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = a4.wrapping_add(v114);
			v116 = a5.wrapping_add(v114);
			v119 = add_r(splat(a27.wrapping_sub(v101).wrapping_mul(8u32) as u32), a28);
			v124 = (((v115.wrapping_add((((0u32.wrapping_add(v90) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v119, splat(v124 as u32));
			v126 = v125;
			v127 = bic_r(v28, v126);
			v128 = any(&v127);
			if v128 {
				'b8: {
					v131 = (((v116.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v132 = (v131 != 0u32);
					if v132 {
						v147 = splat(if v132 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v143 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v145 = bsl_r(v127, splat(if ((v143 != 0u32)) { u32::MAX } else { 0 }), splat(if v132 { u32::MAX } else { 0 }));
						v147 = v145;
						break 'b8;
					}
				}
				v148 = bsl_r(v127, v147, v125);
				v135 = v148;
				break 'b7;
			} else {
				v135 = v125;
				break 'b7;
			}
		}
		v136 = v135;
		v137 = and_r(v28, v136);
		v138 = bic_r(v28, v137);
		v139 = any(&v138);
		if v139 {
			v151 = cne_r(v119, splat(0u32 as u32));
			v152 = and_r(v138, v151);
			v153 = orr_r(v137, v152);
			v154 = bic_r(v138, v153);
			v155 = any(&v154);
			if v155 {
				v158 = (cx.fp as u64).wrapping_add(26880);
				if090ee4e42f84352(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v91, v108);
				v160 = (cx.fp as u64).wrapping_add(60928);
				core::ptr::copy((v160 as u64) as *const u8, (v158 as u64) as *mut u8, 216);
				v163 = (((v158.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
				v165 = (((v105.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v166 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v91, v165);
				v167 = i9dbc3be66eec5dc3(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v91, v108);
				v169 = (((v166.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v170 = v166.wrapping_add(504u64);
				v171 = (((v170 as u64)) as *const u32).read_unaligned();
				(v174, v175) = (v154, 0u32);
				'l13: loop {
					'b18: {
						v176 = any(&v174);
						if v176 {
							v193 = splat(if ((v175 < v167)) { u32::MAX } else { 0 });
							v194 = and_r(v174, v193);
							v195 = any(&v194);
							if v195 {
								'b22: {
									v199 = 2784u32.wrapping_add(16u32.wrapping_mul(v175));
									v202 = (((v166.wrapping_add(((v199 as u64))) as u64)) as *const u32).read_unaligned();
									v206 = (((v166.wrapping_add(((v199.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v210 = (((v166.wrapping_add(((v199.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v211 = (v210 == 0u32);
									if v211 {
										v215 = bsl_r(v194, splat(if ((v206 > 0u32)) { u32::MAX } else { 0 }), splat(if v211 { u32::MAX } else { 0 }));
										v218 = v215;
										break 'b22;
									} else {
										v218 = splat(if v211 { u32::MAX } else { 0 });
										break 'b22;
									}
								}
								'b32: {
									v219 = v218;
									v220 = and_r(v194, v219);
									v221 = any(&v220);
									if v221 {
										'b37: {
											v227 = (((v166.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v202)) as u64))) as u64)) as *const u32).read_unaligned();
											v231 = (((v166.wrapping_add(((v227.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v232 = (v231 != 0u32);
											v233 = splat(if v232 { u32::MAX } else { 0 });
											v234 = and_r(v220, v233);
											v235 = any(&v234);
											if v235 {
												v250 = i1114f1cc1a99d2b5(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v234, v166, v227);
												v251 = bsl_r(v234, splat(if v250 { u32::MAX } else { 0 }), splat(if v232 { u32::MAX } else { 0 }));
												v254 = v251;
												break 'b37;
											} else {
												v254 = splat(if v232 { u32::MAX } else { 0 });
												break 'b37;
											}
										}
										v255 = bsl_r(v220, v254, splat(if false { u32::MAX } else { 0 }));
										v238 = v255;
										break 'b32;
									} else {
										v238 = splat(if false { u32::MAX } else { 0 });
										break 'b32;
									}
								}
								v241 = v166.wrapping_add(((v199.wrapping_add(8u32) as u64)));
								v242 = v238;
								v243 = bic_r(v194, v242);
								v245 = (words2(bsl_r(v243, splat(0u32 as u32), splat(1u32 as u32)))[first(&v194) & 7] as u32);
								(((v241 as u64)) as *mut u32).write_unaligned(v245);
								v247 = bic_r(v194, v153);
								v248 = any(&v247);
								if v248 {
									v257 = v175.wrapping_add(1u32);
									(v174, v175) = (v247, v257);
									continue 'l13;
								} else {
									break 'b18;
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					v178 = (cx.fp as u64).wrapping_add(37888);
					v179 = v166.wrapping_add(492u64);
					v180 = (((v179 as u64)) as *const u32).read_unaligned();
					v181 = v180.wrapping_add(7u32);
					v184 = ((v181 & ((!7u32)))).wrapping_add(0u32);
					v185 = (cx.fp as u64).wrapping_add(38656);
					i2988aab4408482f4(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v166, v167, v169, v184);
					v187 = (cx.fp as u64).wrapping_add(49152);
					core::ptr::copy((v187 as u64) as *const u8, (v185 as u64) as *mut u8, 24);
					core::ptr::copy((v185 as u64) as *const u8, (v178 as u64) as *mut u8, 24);
					i371925bfa767984b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v178);
					(v260, v261) = (v154, 0u32);
					'l21: loop {
						'b29: {
							v262 = any(&v260);
							if v262 {
								v265 = splat(if ((v261 < v167)) { u32::MAX } else { 0 });
								v266 = and_r(v260, v265);
								v267 = any(&v266);
								if v267 {
									'b40: {
										v271 = 2784u32.wrapping_add(16u32.wrapping_mul(v261));
										v274 = v166.wrapping_add(((v271.wrapping_add(8u32) as u64)));
										v275 = (((v274 as u64)) as *const u32).read_unaligned();
										v277 = (((v275 & 1u32)) != 0u32);
										if v277 {
											v281 = v166.wrapping_add(((v271 as u64)));
											v282 = (((v281 as u64)) as *const u32).read_unaligned();
											v287 = (((v166.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v282)) as u64))) as u64)) as *const u32).read_unaligned();
											v291 = (((v166.wrapping_add(((v287.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v292 = (((v281 as u64)) as *const u32).read_unaligned();
											v297 = (((v166.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v292)) as u64))) as u64)) as *const u32).read_unaligned();
											v301 = (((v166.wrapping_add(((v297.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v302 = i9d6092c8efbef820(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v266, v178, v291, v301, true);
											v303 = bsl_r(v266, splat(if v302 { u32::MAX } else { 0 }), splat(if v277 { u32::MAX } else { 0 }));
											v306 = v303;
											break 'b40;
										} else {
											v306 = splat(if v277 { u32::MAX } else { 0 });
											break 'b40;
										}
									}
									'b50: {
										v307 = v306;
										v308 = and_r(v266, v307);
										v309 = any(&v308);
										if v309 {
											v311 = (((v274 as u64)) as *const u32).read_unaligned();
											(((v274 as u64)) as *mut u32).write_unaligned(((v311 | 2u32)));
											break 'b50;
										} else {
											break 'b50;
										}
									}
									v316 = bic_r(v266, v153);
									v317 = any(&v316);
									if v317 {
										v319 = v261.wrapping_add(1u32);
										(v260, v261) = (v316, v319);
										continue 'l21;
									} else {
										(v322, v323) = (v154, 0u32);
										break 'b29;
									}
								} else {
									(v322, v323) = (v154, 0u32);
									break 'b29;
								}
							} else {
								(v322, v323) = (v154, 0u32);
								break 'b29;
							}
						}
						'l29: loop {
							'b43: {
								v324 = any(&v322);
								if v324 {
									v327 = splat(if ((v323 < v167)) { u32::MAX } else { 0 });
									v328 = and_r(v322, v327);
									v329 = any(&v328);
									if v329 {
										'b51: {
											v333 = 2784u32.wrapping_add(16u32.wrapping_mul(v323));
											v337 = (((v166.wrapping_add(((v333.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v338 = (v337 == 0u32);
											v339 = splat(if v338 { u32::MAX } else { 0 });
											v340 = and_r(v328, v339);
											v344 = (((base_on(&v340, (v166.wrapping_add(((v333.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v346 = (v338 & ((v344 > 0u32)));
											if v346 {
												v349 = ib9a1f2dbcc36ab42(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v328, v178, v323);
												v350 = bsl_r(v328, splat(if v349 { u32::MAX } else { 0 }), splat(if v346 { u32::MAX } else { 0 }));
												v353 = v350;
												break 'b51;
											} else {
												v353 = splat(if v346 { u32::MAX } else { 0 });
												break 'b51;
											}
										}
										'b62: {
											v354 = v353;
											v355 = and_r(v328, v354);
											v356 = any(&v355);
											if v356 {
												v360 = v166.wrapping_add(((v333.wrapping_add(8u32) as u64)));
												v361 = (((v360 as u64)) as *const u32).read_unaligned();
												(((v360 as u64)) as *mut u32).write_unaligned(((v361 | 8u32)));
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v366 = bic_r(v328, v153);
										v367 = any(&v366);
										if v367 {
											v369 = v323.wrapping_add(1u32);
											(v322, v323) = (v366, v369);
											continue 'l29;
										} else {
											(v372, v373) = (v154, 0u32);
											break 'b43;
										}
									} else {
										(v372, v373) = (v154, 0u32);
										break 'b43;
									}
								} else {
									(v372, v373) = (v154, 0u32);
									break 'b43;
								}
							}
							'l43: loop {
								'b54: {
									v374 = any(&v372);
									if v374 {
										v379 = splat(if ((v373 < v167)) { u32::MAX } else { 0 });
										v380 = and_r(v372, v379);
										v381 = any(&v380);
										if v381 {
											'b63: {
												v385 = 2784u32.wrapping_add(16u32.wrapping_mul(v373));
												v389 = (((v166.wrapping_add(((v385.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v392 = splat(if ((((v389 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
												v393 = and_r(v380, v392);
												v394 = any(&v393);
												if v394 {
													(((v166.wrapping_add(((v385.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v403 = bic_r(v380, v153);
											v404 = any(&v403);
											if v404 {
												v406 = v373.wrapping_add(1u32);
												(v372, v373) = (v403, v406);
												continue 'l43;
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
								i371925bfa767984b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v178);
								(v409, v410, v411, v412, v413, v414, v415) = (v154, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l61: loop {
									'b72: {
										v416 = any(&v409);
										if v416 {
											v425 = splat(if ((v410 < v167)) { u32::MAX } else { 0 });
											v426 = and_r(v409, v425);
											v427 = any(&v426);
											if v427 {
												'b78: {
													v431 = 2784u32.wrapping_add(16u32.wrapping_mul(v410));
													v434 = (((v166.wrapping_add(((v431 as u64))) as u64)) as *const u32).read_unaligned();
													v438 = (((v166.wrapping_add(((v431.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													v442 = (((v166.wrapping_add(((v431.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
													v444 = splat(if ((v442 != 0u32)) { u32::MAX } else { 0 });
													v445 = and_r(v426, v444);
													v446 = bic_r(v426, v445);
													v447 = bic_r(v446, v153);
													v448 = any(&v447);
													if v448 {
														v451 = i0042019939b27807(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v447, v178, v410);
														(v462, v463, v464, v465, v466, v467, v468) = (v447, 0u32, v411, v412, v413, v414, v415);
														'l77: loop {
															v469 = any(&v462);
															if v469 {
																v472 = splat(if ((v463 < v438)) { u32::MAX } else { 0 });
																v473 = and_r(v462, v472);
																v474 = any(&v473);
																if v474 {
																	'b103: {
																		'b99: {
																			v482 = (((v166.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v434.wrapping_add(v463))) as u64))) as u64)) as *const u32).read_unaligned();
																			v486 = (((v166.wrapping_add(((v482.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v488 = splat(if ((v486 == 0u32)) { u32::MAX } else { 0 });
																			v489 = and_r(v473, v488);
																			v490 = bic_r(v473, v489);
																			v492 = splat(if ((v486 == 2u32)) { u32::MAX } else { 0 });
																			v493 = and_r(v490, v492);
																			v494 = bsl_r(v493, splat(3u32 as u32), splat(0u32 as u32));
																			v495 = orr_r(v489, v493);
																			v496 = bic_r(v490, v495);
																			v500 = (((base_on(&v496, (v166.wrapping_add(((v482.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			v502 = splat(if ((v500 == 4294967295u32)) { u32::MAX } else { 0 });
																			v503 = bic_r(v496, v502);
																			v506 = (words2(bsl_r(v496, bsl_r(v503, splat(2u32 as u32), splat(1u32 as u32)), v494))[first(&v473) & 7] as u32);
																			if v451 {
																				if ((v506 == 3u32)) {
																					(v515, v516, v517, v518, v519) = (v464, v465, v466, v467, v468);
																					break 'b103;
																				} else {
																					break 'b99;
																				}
																			} else {
																				break 'b99;
																			}
																		}
																		if v474 {
																			'b117: {
																				if ((v506 == 0u32)) {
																					v527 = bsl_r(v473, add_r(v464, splat(1u32 as u32)), v464);
																					(v531, v532, v533, v534) = (v527, v465, v466, v467);
																					break 'b117;
																				} else {
																					if ((v506 == 1u32)) {
																						v538 = bsl_r(v473, add_r(v465, splat(1u32 as u32)), v465);
																						(v531, v532, v533, v534) = (v464, v538, v466, v467);
																						break 'b117;
																					} else {
																						if ((v506 == 2u32)) {
																							v543 = bsl_r(v473, add_r(v466, splat(1u32 as u32)), v466);
																							(v531, v532, v533, v534) = (v464, v465, v543, v467);
																							break 'b117;
																						} else {
																							v546 = bsl_r(v473, add_r(v467, splat(1u32 as u32)), v467);
																							(v531, v532, v533, v534) = (v464, v465, v466, v546);
																							break 'b117;
																						}
																					}
																				}
																			}
																			'b132: {
																				v535 = (v506 == 2u32);
																				if v535 {
																					'b135: {
																						v548 = (cx.fp as u64).wrapping_add(46080);
																						core::ptr::copy((v178 as u64) as *const u8, (v548 as u64) as *mut u8, 24);
																						v550 = v482.wrapping_add(48u32);
																						v551 = (((v548 as u64)) as *const u64).read_unaligned();
																						v555 = (((v551.wrapping_add(((v550.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v556 = (((v548 as u64)) as *const u64).read_unaligned();
																						v560 = (((v556.wrapping_add(((v482.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v561 = (v555 == v560);
																						v562 = splat(if v561 { u32::MAX } else { 0 });
																						v563 = bic_r(v473, v562);
																						v564 = any(&v563);
																						if v564 {
																							v573 = (((v548 as u64)) as *const u64).read_unaligned();
																							v577 = (((v573.wrapping_add(((v550.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v580 = i9d6092c8efbef820(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v563, v548, v555, v560, ((((v577 & 255u32)) == 255u32)));
																							v581 = bsl_r(v563, splat(if v580 { u32::MAX } else { 0 }), splat(if v561 { u32::MAX } else { 0 }));
																							v584 = v581;
																							break 'b135;
																						} else {
																							v584 = splat(if v561 { u32::MAX } else { 0 });
																							break 'b135;
																						}
																					}
																					v585 = bsl_r(v473, v584, splat(if v535 { u32::MAX } else { 0 }));
																					v567 = v585;
																					break 'b132;
																				} else {
																					v567 = splat(if v535 { u32::MAX } else { 0 });
																					break 'b132;
																				}
																			}
																			v568 = v567;
																			v569 = and_r(v473, v568);
																			v571 = bsl_r(v569, add_r(v468, splat(1u32 as u32)), v468);
																			(v515, v516, v517, v518, v519) = (v531, v532, v533, v534, v571);
																			break 'b103;
																		} else {
																			(v515, v516, v517, v518, v519) = (v464, v465, v466, v467, v468);
																			break 'b103;
																		}
																	}
																	v520 = bic_r(v473, v153);
																	v521 = any(&v520);
																	if v521 {
																		v587 = v463.wrapping_add(1u32);
																		(v462, v463, v464, v465, v466, v467, v468) = (v520, v587, v515, v516, v517, v518, v519);
																		continue 'l77;
																	} else {
																		(v454, v455, v456, v457, v458) = (v515, v516, v517, v518, v519);
																		break 'b78;
																	}
																} else {
																	(v454, v455, v456, v457, v458) = (v464, v465, v466, v467, v468);
																	break 'b78;
																}
															} else {
																(v454, v455, v456, v457, v458) = (v464, v465, v466, v467, v468);
																break 'b78;
															}
														}
													} else {
														(v454, v455, v456, v457, v458) = (v411, v412, v413, v414, v415);
														break 'b78;
													}
												}
												v459 = bic_r(v426, v153);
												v460 = any(&v459);
												if v460 {
													v590 = v410.wrapping_add(1u32);
													(v409, v410, v411, v412, v413, v414, v415) = (v459, v590, v454, v455, v456, v457, v458);
													continue 'l61;
												} else {
													(v418, v419, v420, v421, v422) = (v454, v455, v456, v458, v457);
													break 'b72;
												}
											} else {
												(v418, v419, v420, v421, v422) = (v411, v412, v413, v415, v414);
												break 'b72;
											}
										} else {
											(v418, v419, v420, v421, v422) = (v411, v412, v413, v415, v414);
											break 'b72;
										}
									}
									if v155 {
										v594 = add_r(splat(v171 as u32), mul_r(splat(4u32 as u32), v418));
										v596 = add_r(v594, mul_r(splat(4u32 as u32), v419));
										v598 = add_r(v596, mul_r(splat(4u32 as u32), v420));
										(v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614) = (v154, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v421, splat(0u32 as u32));
										'l79: loop {
											'b90: {
												v615 = any(&v601);
												if v615 {
													v626 = splat(if ((v602 < v167)) { u32::MAX } else { 0 });
													v627 = and_r(v601, v626);
													v628 = any(&v627);
													if v628 {
														'b100: {
															v632 = 2784u32.wrapping_add(16u32.wrapping_mul(v602));
															v635 = (((v166.wrapping_add(((v632 as u64))) as u64)) as *const u32).read_unaligned();
															v639 = (((v166.wrapping_add(((v632.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v643 = (((v166.wrapping_add(((v632.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v645 = splat(if ((v643 != 0u32)) { u32::MAX } else { 0 });
															v646 = and_r(v627, v645);
															v647 = any(&v646);
															if v647 {
																v651 = bsl_r(v646, add_r(v603, splat(1u32 as u32)), v603);
																v652 = ic95e62c6666aa99d(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v646, v91, v163, v602, 0u32);
																v653 = (v652 as i32);
																v654 = ic95e62c6666aa99d(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v646, v91, v163, v602, 1u32);
																v655 = (v654 as u32);
																v656 = ceq_r(v604, splat(0u32 as u32));
																v658 = orr_r(v656, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v653 as u32).0[r]), vreinterpretq_s32_u32(v605.0[r])))));
																v659 = ceq_r(splat(v653 as u32), v605);
																v663 = orr_r(v658, and_r(v659, clt_r(splat(v655 as u32), v606)));
																v664 = and_r(v646, v663);
																v665 = bsl_r(v664, splat(v653 as u32), v605);
																v666 = bsl_r(v664, splat(v655 as u32), v606);
																v667 = bsl_r(v664, splat(v643 as u32), v604);
																(v670, v671, v672, v673, v674) = (v646, v651, v667, v665, v666);
																break 'b100;
															} else {
																(v670, v671, v672, v673, v674) = (v59, v603, v604, v605, v606);
																break 'b100;
															}
														}
														'b114: {
															v675 = bic_r(v627, v670);
															v676 = bic_r(v675, v153);
															v677 = any(&v676);
															if v677 {
																v679 = i0042019939b27807(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v676, v178, v602);
																(v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v676, 0u32, v607, v608, v609, v610, v611, v612, v613, v614);
																'l113: loop {
																	v703 = any(&v693);
																	if v703 {
																		v706 = splat(if ((v694 < v639)) { u32::MAX } else { 0 });
																		v707 = and_r(v693, v706);
																		v708 = any(&v707);
																		if v708 {
																			'b139: {
																				'b138: {
																					v711 = v635.wrapping_add(v694);
																					v716 = (((v166.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v711)) as u64))) as u64)) as *const u32).read_unaligned();
																					v720 = (((v166.wrapping_add(((v716.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v721 = v716.wrapping_add(48u32);
																					v725 = (((v166.wrapping_add(((v716.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v727 = splat(if ((v725 == 0u32)) { u32::MAX } else { 0 });
																					v728 = and_r(v707, v727);
																					v729 = bic_r(v707, v728);
																					v731 = splat(if ((v725 == 2u32)) { u32::MAX } else { 0 });
																					v732 = and_r(v729, v731);
																					v733 = bsl_r(v732, splat(3u32 as u32), splat(0u32 as u32));
																					v734 = orr_r(v728, v732);
																					v735 = bic_r(v729, v734);
																					v739 = (((base_on(&v735, (v166.wrapping_add(((v716.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																					v741 = splat(if ((v739 == 4294967295u32)) { u32::MAX } else { 0 });
																					v742 = bic_r(v735, v741);
																					v745 = (words2(bsl_r(v735, bsl_r(v742, splat(2u32 as u32), splat(1u32 as u32)), v733))[first(&v707) & 7] as u32);
																					if v679 {
																						if ((v745 == 3u32)) {
																							(v754, v755, v756, v757, v758, v759, v760, v761) = (v695, v696, v697, v698, v699, v700, v701, v702);
																							break 'b139;
																						} else {
																							break 'b138;
																						}
																					} else {
																						break 'b138;
																					}
																				}
																				if v708 {
																					v766 = (v716.wrapping_add(8u32) as u64);
																					v768 = (((v166.wrapping_add(v766) as u64)) as *const u32).read_unaligned();
																					(v771, v772, v773) = (v707, 0u32, splat(4294967295u32 as u32));
																					'l144: loop {
																						'b149: {
																							v774 = any(&v771);
																							if v774 {
																								'b150: {
																									v802 = (v772 < 8u32);
																									if v802 {
																										v806 = bsl_r(v771, ceq_r(v773, splat(4294967295u32 as u32)), splat(if v802 { u32::MAX } else { 0 }));
																										v809 = v806;
																										break 'b150;
																									} else {
																										v809 = splat(if v802 { u32::MAX } else { 0 });
																										break 'b150;
																									}
																								}
																								v810 = v809;
																								v811 = and_r(v771, v810);
																								v812 = any(&v811);
																								if v812 {
																									'b163: {
																										v814 = (v768 != 0u32);
																										if v814 {
																											v822 = (((v166.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v772))) as u64))) as u64)) as *const u32).read_unaligned();
																											v824 = bsl_r(v811, splat(if ((v822 == v768)) { u32::MAX } else { 0 }), splat(if v814 { u32::MAX } else { 0 }));
																											v827 = v824;
																											break 'b163;
																										} else {
																											v827 = splat(if v814 { u32::MAX } else { 0 });
																											break 'b163;
																										}
																									}
																									v828 = v827;
																									v829 = and_r(v811, v828);
																									v830 = bsl_r(v829, splat(v772 as u32), v773);
																									v831 = bic_r(v811, v153);
																									v832 = any(&v831);
																									if v832 {
																										v834 = v772.wrapping_add(1u32);
																										(v771, v772, v773) = (v831, v834, v830);
																										continue 'l144;
																									} else {
																										v776 = v830;
																										break 'b149;
																									}
																								} else {
																									v776 = v773;
																									break 'b149;
																								}
																							} else {
																								v776 = v773;
																								break 'b149;
																							}
																						}
																						'b155: {
																							v777 = bic_r(v707, v153);
																							if any(&v777) { (((v166.wrapping_add(((v716.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v776)[last(&v777)] as u32)); }
																							v782 = ceq_r(v776, splat(4294967295u32 as u32));
																							v783 = (v745 == 0u32);
																							v785 = and_r(v782, splat(if v783 { u32::MAX } else { 0 }));
																							v786 = and_r(v777, v785);
																							v788 = bsl_r(v786, add_r(v695, splat(1u32 as u32)), v695);
																							v791 = v166.wrapping_add(((v716.wrapping_add(28u32) as u64)));
																							v792 = (((base_on(&v777, (v791 as u64)) as u64)) as *const u32).read_unaligned();
																							v794 = cgt_r(splat(v792 as u32), v696);
																							v795 = and_r(v777, v794);
																							v796 = (((base_on(&v795, (v791 as u64)) as u64)) as *const u32).read_unaligned();
																							v797 = bsl_r(v795, splat(v796 as u32), v696);
																							v798 = i17df702ad59833b0(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v777, v166, v716);
																							v800 = bsl_r(v777, add_r(v697, splat(v798 as u32)), v697);
																							if v783 {
																								v838 = bsl_r(v777, add_r(v698, splat(1u32 as u32)), v698);
																								v840 = add_r(splat(v171 as u32), mul_r(splat(4u32 as u32), v698));
																								{ let i = words2(v840); stj_u32(v777, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v847, v848, v849, v850, v851) = (v838, v699, v700, v701, v702);
																								break 'b155;
																							} else {
																								if ((v745 == 1u32)) {
																									v854 = bsl_r(v777, add_r(v699, splat(1u32 as u32)), v699);
																									v856 = add_r(v594, mul_r(splat(4u32 as u32), v699));
																									{ let i = words2(v856); stj_u32(v777, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v847, v848, v849, v850, v851) = (v698, v854, v700, v701, v702);
																									break 'b155;
																								} else {
																									'b168: {
																										v861 = (v745 == 2u32);
																										if v861 {
																											'b174: {
																												v863 = (cx.fp as u64).wrapping_add(46080);
																												if any(&v777) { core::ptr::copy((v178 as u64) as *const u8, (v863 as u64) as *mut u8, 24); }
																												v865 = (((base_on(&v777, (v863 as u64)) as u64)) as *const u64).read_unaligned();
																												v869 = (((base_on(&v777, (v865.wrapping_add(((v721.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																												v870 = (((base_on(&v777, (v863 as u64)) as u64)) as *const u64).read_unaligned();
																												v872 = (((base_on(&v777, (v870.wrapping_add(v766) as u64)) as u64)) as *const u32).read_unaligned();
																												v873 = (v869 == v872);
																												v874 = splat(if v873 { u32::MAX } else { 0 });
																												v875 = bic_r(v777, v874);
																												v876 = any(&v875);
																												if v876 {
																													v885 = (((v863 as u64)) as *const u64).read_unaligned();
																													v889 = (((v885.wrapping_add(((v721.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																													v892 = i9d6092c8efbef820(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v875, v863, v869, v872, ((((v889 & 255u32)) == 255u32)));
																													v893 = bsl_r(v875, splat(if v892 { u32::MAX } else { 0 }), splat(if v873 { u32::MAX } else { 0 }));
																													v896 = v893;
																													break 'b174;
																												} else {
																													v896 = splat(if v873 { u32::MAX } else { 0 });
																													break 'b174;
																												}
																											}
																											v897 = bsl_r(v777, v896, splat(if v861 { u32::MAX } else { 0 }));
																											v879 = v897;
																											break 'b168;
																										} else {
																											v879 = splat(if v861 { u32::MAX } else { 0 });
																											break 'b168;
																										}
																									}
																									'b181: {
																										v880 = v879;
																										v881 = and_r(v777, v880);
																										v882 = bic_r(v777, v880);
																										v883 = any(&v881);
																										if v883 {
																											v900 = bsl_r(v881, add_r(v700, splat(1u32 as u32)), v700);
																											v902 = add_r(v596, mul_r(splat(4u32 as u32), v700));
																											{ let i = words2(v902); stj_u32(v881, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v908 = v900;
																											break 'b181;
																										} else {
																											v908 = v700;
																											break 'b181;
																										}
																									}
																									v909 = any(&v882);
																									if v909 {
																										if v861 {
																											v914 = bsl_r(v882, add_r(v701, splat(1u32 as u32)), v701);
																											v916 = add_r(v596, mul_r(splat(4u32 as u32), v701));
																											{ let i = words2(v916); stj_u32(v882, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v847, v848, v849, v850, v851) = (v698, v699, v908, v914, v702);
																											break 'b155;
																										} else {
																											v922 = bsl_r(v882, add_r(v702, splat(1u32 as u32)), v702);
																											v924 = add_r(v598, mul_r(splat(4u32 as u32), v702));
																											{ let i = words2(v924); stj_u32(v882, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v847, v848, v849, v850, v851) = (v698, v699, v908, v701, v922);
																											break 'b155;
																										}
																									} else {
																										(v847, v848, v849, v850, v851) = (v698, v699, v908, v701, v702);
																										break 'b155;
																									}
																								}
																							}
																						}
																						(v929, v930, v931) = (v777, 0u32, splat(v721 as u32));
																						'l160: loop {
																							'b173: {
																								v932 = any(&v929);
																								if v932 {
																									v937 = splat(if ((v930 < v720)) { u32::MAX } else { 0 });
																									v938 = and_r(v929, v937);
																									v939 = any(&v938);
																									if v939 {
																										v942 = add_r(v931, splat(8u32 as u32));
																										v945 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v938, v942), 1);
																										v950 = bsl_r(v938, add_r(v931, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v945)))), v931);
																										v951 = bic_r(v938, v153);
																										v952 = any(&v951);
																										if v952 {
																											v955 = v930.wrapping_add(1u32);
																											(v929, v930, v931) = (v951, v955, v950);
																											continue 'l160;
																										} else {
																											v934 = v950;
																											break 'b173;
																										}
																									} else {
																										v934 = v931;
																										break 'b173;
																									}
																								} else {
																									v934 = v931;
																									break 'b173;
																								}
																							}
																							if v679 {
																								v958 = add_r(v934, splat(12u32 as u32));
																								v960 = add64(splat64(v166 as u64), cat_w(v958, R([vdupq_n_u32(0); 2])));
																								v961 = ld_u32(base_on(&v777, 0u64.wrapping_add((v166 as u64))), ix_on(v777, v958), 1);
																								{ let i = words2(v958); stj_u32(v777, orr_r(v961, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v754, v755, v756, v757, v758, v759, v760, v761) = (v788, v797, v800, v847, v848, v849, v850, v851);
																								break 'b139;
																							} else {
																								(v754, v755, v756, v757, v758, v759, v760, v761) = (v788, v797, v800, v847, v848, v849, v850, v851);
																								break 'b139;
																							}
																						}
																					}
																				} else {
																					(v754, v755, v756, v757, v758, v759, v760, v761) = (v695, v696, v697, v698, v699, v700, v701, v702);
																					break 'b139;
																				}
																			}
																			v762 = bic_r(v707, v153);
																			v763 = any(&v762);
																			if v763 {
																				v966 = v694.wrapping_add(1u32);
																				(v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v762, v966, v754, v755, v756, v757, v758, v759, v760, v761);
																				continue 'l113;
																			} else {
																				(v682, v683, v684, v685, v686, v687, v688, v689) = (v754, v755, v756, v757, v758, v759, v760, v761);
																				break 'b114;
																			}
																		} else {
																			(v682, v683, v684, v685, v686, v687, v688, v689) = (v695, v696, v697, v698, v699, v700, v701, v702);
																			break 'b114;
																		}
																	} else {
																		(v682, v683, v684, v685, v686, v687, v688, v689) = (v695, v696, v697, v698, v699, v700, v701, v702);
																		break 'b114;
																	}
																}
															} else {
																(v682, v683, v684, v685, v686, v687, v688, v689) = (v607, v608, v609, v610, v611, v612, v613, v614);
																break 'b114;
															}
														}
														v690 = bic_r(v627, v153);
														v691 = any(&v690);
														if v691 {
															v969 = v602.wrapping_add(1u32);
															(v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614) = (v690, v969, v671, v672, v673, v674, v682, v683, v684, v685, v686, v687, v688, v689);
															continue 'l79;
														} else {
															(v617, v618, v619, v620, v621, v622, v623) = (v671, v683, v682, v684, v672, v673, v674);
															break 'b90;
														}
													} else {
														(v617, v618, v619, v620, v621, v622, v623) = (v603, v608, v607, v609, v604, v605, v606);
														break 'b90;
													}
												} else {
													(v617, v618, v619, v620, v621, v622, v623) = (v603, v608, v607, v609, v604, v605, v606);
													break 'b90;
												}
											}
											if v155 {
												'b108: {
													v972 = v166.wrapping_add(476u64);
													v973 = if55e88e683dd812e(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v166, v167);
													(((v972 as u64)) as *mut u32).write_unaligned(v973);
													(((v166.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v617)[last(&v154)] as u32));
													(((v166.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v618)[last(&v154)] as u32));
													(((v166.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v418)[last(&v154)] as u32));
													(((v170 as u64)) as *mut u32).write_unaligned(v171);
													(((v166.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v419)[last(&v154)] as u32));
													(((v166.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v594)[last(&v154)] as u32));
													(((v166.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v420)[last(&v154)] as u32));
													(((v166.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v596)[last(&v154)] as u32));
													(((v166.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v422)[last(&v154)] as u32));
													(((v166.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v598)[last(&v154)] as u32));
													(((v166.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v619)[last(&v154)] as u32));
													(((v166.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v154)] as u32));
													(((v166.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v620)[last(&v154)] as u32));
													v1001 = cne_r(v621, splat(0u32 as u32));
													v1002 = and_r(v154, v1001);
													v1003 = any(&v1002);
													if v1003 {
														(((v166.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v621)[last(&v1002)] as u32));
														(((v166.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v622)[last(&v1002)] as i32));
														(((v166.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v623)[last(&v1002)] as u32));
														break 'b108;
													} else {
														break 'b108;
													}
												}
												v1014 = v116.wrapping_add(412u64);
												v1015 = (((v179 as u64)) as *const u32).read_unaligned();
												(((v1014 as u64)) as *mut u32).write_unaligned(v1015.wrapping_sub(320u32));
												v1019 = cne_r(v617, splat(0u32 as u32));
												v1020 = and_r(v154, v1019);
												v1021 = any(&v1020);
												if v1021 {
													v1023 = v116.wrapping_add(360u64);
													(((v1023 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v621))[last(&v1020)] as u32));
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

/// `runs_net`, called.
pub(super) unsafe fn ic8c40edbe40d4550(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v12: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64(add64(a0, splat64(608u64 as u64)), v1);
			v18 = lda_u32(add64(a0, add64(v12, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v1);
			v19 = ic3c4cb46b5a0693f(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v18);
			v23 = v19;
			break 'b3;
		} else {
			v21 = i51b24a23e1d5330a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `rel_end`, called.
pub(super) unsafe fn ic8d575705eb9a92a(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v4: u64;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v18: R<2>;
	let mut v16: u32;
	'b3: {
		v2 = k;
		v4 = (l64(a0)[first(&v2) & 7] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v2, v6);
		v8 = any(&v7);
		if v8 {
			v11 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v13 = lda_u32(add64(a0, splat64(40u64 as u64)), v2);
			v14 = add_r(v11, v13);
			v18 = v14;
			break 'b3;
		} else {
			v16 = id59c7ae05c93466d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v4);
			v18 = splat(v16 as u32);
			break 'b3;
		}
	}
	return v18;
}

/// `delta_runs_end`, called.
pub(super) unsafe fn ic8fc8abff3a457c0(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v6: R<2>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u32;
	let mut v28: u64;
	let mut v24: u8;
	let mut v29: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v45: u32;
	let mut v62: u64;
	let mut v66: u64;
	let mut v51: u64;
	let mut v52: bool;
	let mut v63: u64;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: u64;
	let mut v54: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v88: u64;
	let mut v86: bool;
	let mut v99: u64;
	let mut v102: u64;
	let mut v103: bool;
	let mut v105: u32;
	'b4: {
		v6 = k;
		v16 = 1103u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v17 = (0u32 < a1);
		if v17 {
			(v19, v20) = (v16, 0u32);
			'l3: loop {
				'b9: {
					v24 = (((a0.wrapping_add(((376u32.wrapping_add(v20) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v24 as u32)) == 1u32)) {
						v45 = 8u32;
						break 'b9;
					} else {
						v45 = 4u32;
						break 'b9;
					}
				}
				v51 = v19.wrapping_add((((v45 as u64)).wrapping_mul(a2))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v52 = any(&v6);
				if v52 {
					v54 = v20.wrapping_add(1u32);
					if v52 {
						if ((v54 < a1)) {
							(v19, v20) = (v51, v54);
							continue 'l3;
						} else {
							v28 = v51;
							break 'b4;
						}
					} else {
						v28 = v51;
						break 'b4;
					}
				} else {
					v28 = v51;
					break 'b4;
				}
			}
		} else {
			v28 = v16;
			break 'b4;
		}
	}
	'b11: {
		v29 = 4u64.wrapping_mul(a2);
		v37 = v28.wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v38 = 2u64.wrapping_mul(a2);
		if ((16u64 < v38)) {
			v62 = 16u64;
			'l10: loop {
				v63 = v62.wrapping_mul(2u64);
				v64 = any(&v6);
				if v64 {
					if ((v63 < v38)) {
						v62 = v63;
						continue 'l10;
					} else {
						v66 = v63;
						break 'b11;
					}
				} else {
					v66 = v63;
					break 'b11;
				}
			}
		} else {
			v66 = 16u64;
			break 'b11;
		}
	}
	'b23: {
		v67 = 4u64.wrapping_mul(v66);
		v75 = v37.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		if v17 {
			(v84, v85) = (0u32, v75);
			'l22: loop {
				'b28: {
					v86 = i9905581bb15b74c9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v6, a0, v84);
					if v86 {
						v99 = v85.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
						v102 = v99;
						break 'b28;
					} else {
						v102 = v85;
						break 'b28;
					}
				}
				v103 = any(&v6);
				if v103 {
					v105 = v84.wrapping_add(1u32);
					if v103 {
						if ((v105 < a1)) {
							(v84, v85) = (v105, v102);
							continue 'l22;
						} else {
							v88 = v102;
							break 'b23;
						}
					} else {
						v88 = v102;
						break 'b23;
					}
				} else {
					v88 = v102;
					break 'b23;
				}
			}
		} else {
			v88 = v75;
			break 'b23;
		}
	}
	return v88;
}

/// `phase_encsum`, called.
pub(super) unsafe fn ic9440bd9c6188336(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	v0 = k;
	v8 = { let w0 = words2(a1); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
	v9 = { let w0 = words2(a1); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) / ((w1[j] as u32))) as u32))) };
	v10 = add64(a0, splat64(344u64 as u64));
	v11 = lda_u32(v10, v0);
	v12 = bsl_r(v0, { let w0 = words2(v9); let w1 = words2(v11); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v13 = lda_u32(v10, v0);
	v14 = bsl_r(v0, { let w0 = words2(v9); let w1 = words2(v13); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v15 = add64(a0, splat64(248u64 as u64));
	v17 = lda_u64(add64(a0, splat64(216u64 as u64)), v0);
	v18 = i1b87272c6df557d1(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v0, v15, v17, v14);
	v20 = cge_r(v8, v18);
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v21);
	v23 = any(&v22);
	if v23 {
		'b5: {
			v25 = fla((cx.fp as u64).wrapping_add(12544), 32);
			v26 = (l64(v15)[first(&v22) & 7] as u64);
			v28 = eq64(v15, splat64(v26 as u64));
			v29 = bic_r(v22, v28);
			v30 = any(&v29);
			if v30 {
				i35104cf23de65895(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v22, v15, v14, v8, v12);
				v34 = fla((cx.fp as u64).wrapping_add(19456), 32);
				cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(19456), &v22, 32);
				break 'b5;
			} else {
				ie359d4a8b574b9b8(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v22, v26, v14, v8, v12);
				v38 = fla((cx.fp as u64).wrapping_add(19456), 32);
				cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(19456), &v22, 32);
				break 'b5;
			}
		}
		v41 = fla((cx.fp as u64).wrapping_add(14336), 104);
		cpy(at((cx.fp as u64).wrapping_add(14336), iota(0), 104), l64(v15), &v22, 104);
		v43 = fla((cx.fp as u64).wrapping_add(14376), 104);
		v44 = ld_u32(((cx.fp as u64).wrapping_add(14376)) as *const u8, iota(0), 104);
		v45 = fla((cx.fp as u64).wrapping_add(14432), 104);
		v46 = ld_u32(((cx.fp as u64).wrapping_add(14432)) as *const u8, iota(0), 104);
		ie8725b59cbafed22(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v22, a0, v25, add_r(v44, mul_r(add_r(mul_r(add_r(mul_r(v14, v46), v12), splat(6u32 as u32)), v8), splat(128u32 as u32))));
		return ;
	} else {
		return ;
	}
}

