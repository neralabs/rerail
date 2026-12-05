//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_map_entry`, called.
pub(super) unsafe fn i0701626d1286f218(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<4>, a5: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v75: R<4>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	'b5: {
		v1 = k;
		v16 = (l64(a0)[first(&v1) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = (l64(a1)[first(&v1) & 7] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a2)[first(&v1) & 7] as u64);
		v27 = eq64(a2, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a4)[first(&v1) & 7] as u64);
		v32 = eq64(a4, splat64(v30 as u64));
		v33 = bic_r(v1, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			v38 = lda_u64(add64(a2, splat64(8u64 as u64)), v1);
			v40 = lda_u32(add64(v38, splat64(360u64 as u64)), v1);
			v42 = ceq_r(v40, splat(0u32 as u32));
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v43);
			v45 = any(&v44);
			if v45 {
				v51 = sub_r(v40, splat(1u32 as u32));
				v52 = i3add04a5f640410b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v44, a3, a4, a5);
				v53 = and_r(v52, v51);
				(v56, v57, v58, v59, v60) = (v44, splat(0u32 as u32), v53, splat(0u32 as u32), v43);
				'l6: loop {
					'b11: {
						v61 = any(&v56);
						if v61 {
							v69 = cle_r(v57, v51);
							v70 = and_r(v56, v69);
							v71 = any(&v70);
							if v71 {
								'b16: {
									v75 = lda_u64(add64(a2, splat64(16u64 as u64)), v70);
									v80 = lda_u32(add64(v75, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v58)), R([vdupq_n_u32(0); 2]))), v70);
									v82 = ceq_r(v80, splat(0u32 as u32));
									v83 = and_r(v70, v82);
									v84 = bsl_r(v83, splat(0u32 as u32), v59);
									v85 = orr_r(v60, v83);
									v86 = bic_r(v70, v85);
									v87 = any(&v86);
									if v87 {
										'b17: {
											v92 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v80.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a3);
											v93 = v92;
											v94 = and_r(v86, v93);
											v95 = any(&v94);
											if v95 {
												v104 = i669be9c574fd49c2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v94, a0, a1, a2, a3, v80, a4, a5);
												v105 = bsl_r(v94, v104, v92);
												v108 = v105;
												break 'b17;
											} else {
												v108 = v92;
												break 'b17;
											}
										}
										v109 = v108;
										v110 = and_r(v86, v109);
										v111 = bsl_r(v110, v80, v84);
										v112 = orr_r(v85, v110);
										v113 = bic_r(v86, v112);
										v116 = bsl_r(v113, and_r(add_r(v58, splat(1u32 as u32)), v51), v58);
										(v98, v99, v100) = (v112, v116, v111);
										break 'b16;
									} else {
										(v98, v99, v100) = (v85, v58, v84);
										break 'b16;
									}
								}
								v101 = bic_r(v70, v98);
								v102 = any(&v101);
								if v102 {
									v119 = bsl_r(v101, add_r(v57, splat(1u32 as u32)), v57);
									(v56, v57, v58, v59, v60) = (v101, v119, v99, v100, v98);
									continue 'l6;
								} else {
									(v63, v64) = (v98, v100);
									break 'b11;
								}
							} else {
								(v63, v64) = (v60, v59);
								break 'b11;
							}
						} else {
							(v63, v64) = (v60, v59);
							break 'b11;
						}
					}
					v65 = bic_r(v44, v63);
					v66 = bsl_r(v65, splat(0u32 as u32), v64);
					v49 = v66;
					break 'b5;
				}
			} else {
				v49 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v47 = i99e77a62e77c9e03(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, v20, v25, a3, v30, a5);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `wave_gate_gate_items`'s chunk of every lane.
pub(super) unsafe fn i07b0e5f49ee661f4(cx: Cx) {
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
	iacd5e4ae8117b861(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_docs`'s chunk of every lane.
pub(super) unsafe fn i07c7de4c34e66258(cx: Cx) {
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
	id46dfbbfe26240e9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `merge_seal_items`'s chunk of every lane.
pub(super) unsafe fn i07e73dc07dc1e17d(cx: Cx) {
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
	i8cd3cd3512278bbc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `reach`, called.
pub(super) unsafe fn i083530d138557cc3(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v26: bool;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	let mut v32: R<2>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 <= ((v15 as u64)))) {
			v26 = true;
			break 'b3;
		} else {
			'b6: {
				v23 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
				if ((a2 > 4294967295u64)) {
					v31 = 4294967295u32;
					break 'b6;
				} else {
					v29 = (a2 as u32);
					v31 = v29;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let xs = words2(splat(v31 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v23 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v26 = false;
			break 'b3;
		}
	}
	return v26;
}

/// `clif_rows_get`, called.
pub(super) unsafe fn i08408ede27728d16(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<4>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = i8f710e8b2f2947a3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, mul_r(a3, splat(776u32 as u32))), v12, a2);
	return v25;
}

/// `probe_of`, called.
pub(super) unsafe fn i0840bdd4a08c360f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(6400), 368);
	v7 = fla((cx.fp as u64).wrapping_add(18176), 368);
	ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v0, a0, a1);
	v9 = fla((cx.fp as u64).wrapping_add(59904), 368);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(59904), &v0, 368);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v0, 368);
	v12 = fla((cx.fp as u64).wrapping_add(6704), 368);
	{ let i = words2(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(6704)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v14 = fla((cx.fp as u64).wrapping_add(6680), 368);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(6680)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6664), 368);
	{ let i = words2(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(6664)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(30208), 368);
	cpyb((cx.fp as u64).wrapping_add(30208), (cx.fp as u64).wrapping_add(6400), &v0, 368);
	return ;
}

/// `wave_retract_write_items`'s chunk of every lane.
pub(super) unsafe fn i089afee811389f53(cx: Cx) {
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
	i5d058251f0ae2ecc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_tape_end_of`, called.
pub(super) unsafe fn i089cb100b364259b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i3c73b21868cd192b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ia56c482eb3fa8363(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `ch_rules`, called.
pub(super) unsafe fn i091bf1ae9ad426a1(cx: Cx, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v7: bool;
	let mut v12: u32;
	let mut v10: u32;
	let mut v17: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	'b3: {
		v0 = k;
		v6 = (((a1 as u64)) as *const u64).read_unaligned();
		v7 = (v6 == 18446744073709551615u64);
		if v7 {
			v12 = 4294967295u32;
			break 'b3;
		} else {
			v10 = (v6 as u32);
			v12 = v10;
			break 'b3;
		}
	}
	'b6: {
		if ((v12 == 4294967295u32)) {
			v17 = 0u32;
			break 'b6;
		} else {
			'b9: {
				if v7 {
					v22 = 4294967295u32;
					break 'b9;
				} else {
					v20 = (v6 as u32);
					v22 = v20;
					break 'b9;
				}
			}
			v23 = i0b344741079f111c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, a0, v22);
			v17 = v23;
			break 'b6;
		}
	}
	return v17;
}

/// `po_bound`, called.
pub(super) unsafe fn i09bf5a884b709220(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v17: bool;
	let mut v20: u32;
	let mut v22: i64;
	let mut v24: i64;
	let mut v26: u32;
	let mut v29: i64;
	let mut v30: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v42: bool;
	let mut v36: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v89: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v46: R<2>;
	let mut v95: bool;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v84: R<2>;
	let mut v119: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v131: bool;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v161: R<2>;
	let mut v139: R<4>;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v157: R<2>;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v20 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v24 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v26 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v29 = ((-1i64 as i32) as i64);
			v30 = ifc7d6995d0e40316(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v4, a0, v22, v24, v29, v29);
			(v38, v39, v40, v41) = (v4, splat(0u32 as u32), splat(if v17 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v42 = any(&v38);
					if v42 {
						v49 = clt_r(v39, v30);
						v50 = and_r(v38, v49);
						v51 = any(&v50);
						if v51 {
							'b18: {
								v55 = ic43cf1de6d2a612b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v50, a0, v22, v24, v29, v29, cat_w(v39, R([vdupq_n_u32(0); 2])));
								v56 = cne_r(v55, splat(4294967295u32 as u32));
								v57 = v56;
								v58 = and_r(v50, v57);
								v59 = any(&v58);
								if v59 {
									v62 = cat_w(v55, R([vdupq_n_u32(0); 2]));
									v63 = fla((cx.fp as u64).wrapping_add(10240), 8);
									v64 = i4515d7d834329d36(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v58, splat64(a0 as u64), splat64(v22 as u64), v62, v63);
									v66 = bsl_r(v58, ceq_r(v64, splat(1u32 as u32)), v56);
									v69 = v66;
									break 'b18;
								} else {
									v69 = v56;
									break 'b18;
								}
							}
							v70 = v69;
							v71 = and_r(v50, v70);
							v72 = fla((cx.fp as u64).wrapping_add(10240), 8);
							v73 = ld64n((cx.fp as u64).wrapping_add(10240) as u64);
							v76 = and_r(v69, eq64(v73, a2));
							v77 = and_r(v50, v76);
							v78 = bsl_r(v77, splat(if true { u32::MAX } else { 0 }), v40);
							v79 = orr_r(v41, v77);
							v80 = bic_r(v50, v79);
							v81 = any(&v80);
							if v81 {
								v84 = bsl_r(v80, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40, v41) = (v80, v84, v78, v79);
								continue 'l3;
							} else {
								(v44, v45) = (v79, v78);
								break 'b11;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b11;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b11;
					}
				}
				v46 = bic_r(v4, v44);
				(v33, v34, v35) = (v46, v44, v45);
				break 'b4;
			}
		} else {
			(v33, v34, v35) = (v4, v14, splat(if v17 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b13: {
		v36 = any(&v33);
		if v36 {
			(v91, v92, v93, v94) = (v33, splat(0u32 as u32), v34, v35);
			'l12: loop {
				'b21: {
					v95 = any(&v91);
					if v95 {
						v103 = clt_r(v92, splat(v26 as u32));
						v104 = and_r(v91, v103);
						v105 = any(&v104);
						if v105 {
							'b27: {
								v112 = eq64(and_r(shrv64(a3, and_r(lo::<2, 4>(cat_w(v92, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
								v113 = and_r(v104, v112);
								v114 = bic_r(v104, v113);
								v115 = bic_r(v114, v93);
								v116 = any(&v115);
								if v116 {
									v119 = i62206ba70cb6719e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v115, a0, a1, v92);
									(v127, v128, v129, v130) = (v115, splat(0u32 as u32), v94, v93);
									'l26: loop {
										v131 = any(&v127);
										if v131 {
											v134 = clt_r(v128, v119);
											v135 = and_r(v127, v134);
											v136 = any(&v135);
											if v136 {
												v139 = fla((cx.fp as u64).wrapping_add(10240), 8);
												v140 = (words2(v128)[first(&v135) & 7] as u32);
												v141 = id662a9712fc125ce(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v135, splat64(a0 as u64), splat64(a1 as u64), v92, v140, v139);
												v142 = ceq_r(v141, splat(1u32 as u32));
												v143 = v142;
												v144 = and_r(v135, v143);
												v145 = ld64n((cx.fp as u64).wrapping_add(10240) as u64);
												v148 = and_r(v142, eq64(v145, a2));
												v149 = and_r(v135, v148);
												v150 = bsl_r(v149, splat(if true { u32::MAX } else { 0 }), v129);
												v151 = orr_r(v130, v149);
												v152 = bic_r(v135, v151);
												v153 = any(&v152);
												if v153 {
													v157 = bsl_r(v152, add_r(v128, splat(1u32 as u32)), v128);
													(v127, v128, v129, v130) = (v152, v157, v150, v151);
													continue 'l26;
												} else {
													(v122, v123) = (v151, v150);
													break 'b27;
												}
											} else {
												(v122, v123) = (v130, v129);
												break 'b27;
											}
										} else {
											(v122, v123) = (v130, v129);
											break 'b27;
										}
									}
								} else {
									(v122, v123) = (v93, v94);
									break 'b27;
								}
							}
							v124 = bic_r(v104, v122);
							v125 = any(&v124);
							if v125 {
								v161 = bsl_r(v124, add_r(v92, splat(1u32 as u32)), v92);
								(v91, v92, v93, v94) = (v124, v161, v122, v123);
								continue 'l12;
							} else {
								(v97, v98) = (v122, v123);
								break 'b21;
							}
						} else {
							(v97, v98) = (v93, v94);
							break 'b21;
						}
					} else {
						(v97, v98) = (v93, v94);
						break 'b21;
					}
				}
				v99 = bic_r(v33, v97);
				v100 = bsl_r(v99, splat(if false { u32::MAX } else { 0 }), v98);
				v89 = v100;
				break 'b13;
			}
		} else {
			v89 = v35;
			break 'b13;
		}
	}
	return v89;
}

/// `wv_xown`, called.
pub(super) unsafe fn i09c40568645186d5(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v16 = add_r(a1, splat(4u32 as u32));
		v19 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v16), 1);
		v20 = i71431aa99c991e87(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v13, v19);
		v21 = ceq_r(v20, splat(4294967295u32 as u32));
		v22 = v21;
		v23 = bic_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v26 = add_r(a1, splat(12u32 as u32));
			v29 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v23, v26), 1);
			v33 = bsl_r(v23, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v21);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v21;
			break 'b3;
		}
	}
	'b6: {
		v37 = v36;
		v38 = bic_r(v0, v37);
		v39 = any(&v38);
		if v39 {
			v42 = ie094b41c1a91b6e4(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v38, v13, a0.wrapping_add(208u64), v20);
			v44 = bsl_r(v38, cne_r(v42, splat(4294967295u32 as u32)), v36);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v36;
			break 'b6;
		}
	}
	return v47;
}

/// `wave_head_claim_items_inner`, called.
pub(super) unsafe fn i09ca6943ddf16a58(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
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
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v65 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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

/// `phase_digests`, called.
pub(super) unsafe fn i09ced909a92dcd74(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: u32, a6: u64) {
	let mut v2: R<2>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v23: u32;
	let mut v24: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: bool;
	let mut v91: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v99: R<4>;
	let mut v101: R<2>;
	v2 = k;
	v19 = lda_u64(a1, v2);
	v21 = lda_u32(add64(v19, splat64(0u64 as u64)), v2);
	(v23, v24) = (0u32, splat64(0u64 as u64));
	'l1: loop {
		'b4: {
			v27 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v23) as u32), a4);
			v29 = clt_r(add_r(splat(v23 as u32), a4), splat(64u32 as u32));
			v32 = and_r(v29, clt_r(v27, v21));
			v33 = and_r(v2, v32);
			v34 = any(&v33);
			if v34 {
				v41 = lda_u64(a1, v33);
				v43 = lda_u32(add64(a1, splat64(36u64 as u64)), v33);
				v44 = mul_r(splat(4u32 as u32), v27);
				v48 = lda_u32(add64(v41, cat_w(add_r(v43, v44), R([vdupq_n_u32(0); 2]))), v33);
				v49 = if89f540076670c8e(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v33, a0, v48);
				v50 = bsl_w(v33, v49, splat64(0u64 as u64));
				v51 = lda_u64(a1, v33);
				v53 = lda_u32(add64(a1, splat64(40u64 as u64)), v33);
				v57 = lda_u32(add64(v51, cat_w(add_r(v53, v44), R([vdupq_n_u32(0); 2]))), v33);
				v59 = ceq_r(v57, splat(1u32 as u32));
				v60 = bic_r(v33, v59);
				v63 = bsl_w(v33, bsl_w(v60, sub64(splat64(0u64 as u64), v50), v50), splat64(0u64 as u64));
				v66 = v63;
				break 'b4;
			} else {
				v66 = splat64(0u64 as u64);
				break 'b4;
			}
		}
		'b7: {
			v67 = fla((cx.fp as u64).wrapping_add(14848), 16);
			v68 = fla((cx.fp as u64).wrapping_add(15360), 16);
			if6b0f0434468c804(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v2, v66, a4, a5, a6);
			v70 = fla((cx.fp as u64).wrapping_add(19456), 16);
			cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(19456), &v2, 16);
			cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(15360), &v2, 16);
			if v34 {
				v74 = lda_u64(a2, v33);
				v76 = lda_u32(add64(a2, splat64(8u64 as u64)), v33);
				v80 = add64(v74, cat_w(add_r(v76, mul_r(splat(8u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
				v81 = ld_u64(((cx.fp as u64).wrapping_add(14848)) as *const u8, iota(0), 16);
				sta_u64(v80, v33, add64(v24, v81));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		'b12: {
			v86 = fla((cx.fp as u64).wrapping_add(14856), 16);
			v87 = ld_u64(((cx.fp as u64).wrapping_add(14856)) as *const u8, iota(0), 16);
			v88 = add64(v24, v87);
			v89 = any(&v2);
			if v89 {
				v91 = v23.wrapping_add(a5);
				if v89 {
					if ((v91 < 64u32)) {
						(v23, v24) = (v91, v88);
						continue 'l1;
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
		v37 = ceq_r(a4, splat(0u32 as u32));
		v38 = and_r(v2, v37);
		v39 = any(&v38);
		if v39 {
			v99 = lda_u64(a2, v38);
			v101 = lda_u32(add64(a2, splat64(12u64 as u64)), v38);
			sta_u64(add64(v99, cat_w(add_r(v101, splat(8u32.wrapping_mul(a3) as u32)), R([vdupq_n_u32(0); 2]))), v38, v88);
			return ;
		} else {
			return ;
		}
	}
}

/// `layer_serves`, called.
pub(super) unsafe fn i09e8847cfbe10c27(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v7: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v39: R<2>;
	let mut v55: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<4>;
	let mut v96: R<4>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v136: u32;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v160: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v162: R<2>;
	let mut v178: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v196: R<2>;
	let mut v200: R<2>;
	'b4: {
		v7 = k;
		v22 = ceq_r(a2, splat(0u32 as u32));
		v23 = and_r(v7, v22);
		v24 = bic_r(v7, v23);
		v25 = any(&v24);
		if v25 {
			v28 = lda_u32(add64(a0, splat64(56u64 as u64)), v24);
			v29 = cle_r(a2, v28);
			(v34, v35, v36) = (v24, splat(0u32 as u32), v29);
			'l3: loop {
				'b9: {
					v37 = any(&v34);
					if v37 {
						v49 = and_r(clt_r(v35, a2), v36);
						v50 = and_r(v34, v49);
						v51 = any(&v50);
						if v51 {
							v55 = lda_u64(add64(a0, splat64(24u64 as u64)), v50);
							v58 = lda_u8(add64(v55, cat_w(v35, R([vdupq_n_u32(0); 2]))), v50);
							v59 = v58;
							v66 = bsl_r(v50, ceq_r(v59, and_r((lo::<2, 4>(shrv64(a1, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v35), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v36);
							v67 = bic_r(v50, v23);
							v68 = any(&v67);
							if v68 {
								v72 = bsl_r(v67, add_r(v35, splat(1u32 as u32)), v35);
								(v34, v35, v36) = (v67, v72, v66);
								continue 'l3;
							} else {
								v39 = v66;
								break 'b9;
							}
						} else {
							v39 = v36;
							break 'b9;
						}
					} else {
						v39 = v36;
						break 'b9;
					}
				}
				v40 = v39;
				v41 = and_r(v24, v40);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v43 = orr_r(v23, v41);
				v44 = bic_r(v24, v43);
				v45 = any(&v44);
				if v45 {
					'b16: {
						v75 = ceq_r(a2, splat(1u32 as u32));
						v76 = v75;
						v77 = and_r(v44, v76);
						v78 = add64(a0, splat64(32u64 as u64));
						v79 = lda_u64(v78, v77);
						v81 = and_r(v75, ne64(v79, splat64(0u64 as u64)));
						v82 = v81;
						v83 = and_r(v44, v82);
						v85 = lda_u32(add64(a0, splat64(40u64 as u64)), v83);
						v87 = and_r(v81, cne_r(v85, splat(2u32 as u32)));
						v88 = v87;
						v89 = and_r(v44, v88);
						v90 = any(&v89);
						if v90 {
							v93 = lda_u64(v78, v89);
							v96 = ibe85655c711fee99(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v89, v93, and_r((lo::<2, 4>(a1)), splat(15u32 as u32)));
							v98 = bsl_r(v89, ne64(v96, splat64(0u64 as u64)), v87);
							v101 = v98;
							break 'b16;
						} else {
							v101 = v87;
							break 'b16;
						}
					}
					v102 = v101;
					v103 = and_r(v44, v102);
					v104 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), v42);
					v105 = orr_r(v43, v103);
					v106 = bic_r(v44, v105);
					v107 = any(&v106);
					if v107 {
						v110 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v106), R([vdupq_n_u32(0); 2]));
						v111 = v110;
						v112 = bic_r(v106, v111);
						v113 = lda_u64(a0, v112);
						v115 = lda_u32(add64(v113, splat64(36u64 as u64)), v112);
						v116 = bsl_r(v112, v115, splat(0u32 as u32));
						(v119, v120, v121, v122) = (v106, splat(0u32 as u32), v105, v104);
						'l19: loop {
							'b24: {
								v123 = any(&v119);
								if v123 {
									v131 = clt_r(v120, v116);
									v132 = and_r(v119, v131);
									v133 = any(&v132);
									if v133 {
										v136 = (words2(v120)[first(&v132) & 7] as u32);
										v137 = i4ad48a693a569d99(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v132, a0, v136);
										v139 = lda_u32(add64(v137, splat64(0u64 as u64)), v132);
										v141 = lda_u32(add64(v137, splat64(4u64 as u64)), v132);
										v142 = ceq_r(v141, splat(2u32 as u32));
										v145 = orr_r(v142, ceq_r(v141, splat(3u32 as u32)));
										v146 = bic_r(v132, v145);
										v148 = and_r(cge_r(v139, a2), splat(1));
										v149 = ceq_r(v141, splat(0u32 as u32));
										v154 = cne_r(bsl_r(v146, and_r(and_r(v149, ceq_r(v139, a2)), splat(1)), v148), R([vdupq_n_u32(0); 2]));
										(v157, v158, v159) = (v132, splat(0u32 as u32), v154);
										'l25: loop {
											'b30: {
												v160 = any(&v157);
												if v160 {
													v173 = and_r(clt_r(v158, a2), v159);
													v174 = and_r(v157, v173);
													v175 = any(&v174);
													if v175 {
														v178 = add64(v137, splat64(8u64 as u64));
														v182 = lda_u16(add64(v178, cat_w(mul_r(splat(2u32 as u32), v158), R([vdupq_n_u32(0); 2]))), v174);
														v183 = v182;
														v190 = bsl_r(v174, ceq_r(v183, and_r((lo::<2, 4>(shrv64(a1, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v158), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v159);
														v191 = bic_r(v174, v121);
														v192 = any(&v191);
														if v192 {
															v196 = bsl_r(v191, add_r(v158, splat(1u32 as u32)), v158);
															(v157, v158, v159) = (v191, v196, v190);
															continue 'l25;
														} else {
															v162 = v190;
															break 'b30;
														}
													} else {
														v162 = v159;
														break 'b30;
													}
												} else {
													v162 = v159;
													break 'b30;
												}
											}
											v163 = bic_r(v132, v121);
											v164 = v162;
											v165 = and_r(v163, v164);
											v166 = bsl_r(v165, splat(if true { u32::MAX } else { 0 }), v122);
											v167 = orr_r(v121, v165);
											v168 = bic_r(v132, v167);
											v169 = any(&v168);
											if v169 {
												v200 = bsl_r(v168, add_r(v120, splat(1u32 as u32)), v120);
												(v119, v120, v121, v122) = (v168, v200, v167, v166);
												continue 'l19;
											} else {
												(v125, v126) = (v167, v166);
												break 'b24;
											}
										}
									} else {
										(v125, v126) = (v121, v122);
										break 'b24;
									}
								} else {
									(v125, v126) = (v121, v122);
									break 'b24;
								}
							}
							v127 = bic_r(v106, v125);
							v128 = bsl_r(v127, splat(if false { u32::MAX } else { 0 }), v126);
							v32 = v128;
							break 'b4;
						}
					} else {
						v32 = v104;
						break 'b4;
					}
				} else {
					v32 = v42;
					break 'b4;
				}
			}
		} else {
			v32 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v32;
}

/// `uglycl_op`, called.
pub(super) unsafe fn i09fb556f5acf3d7f(cx: Cx, k: R<2>, a0: u32, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v5: u32;
	let mut v71: u32;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v59: R<2>;
	let mut v60: u32;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v13: bool;
	let mut v17: bool;
	let mut v21: bool;
	let mut v25: bool;
	let mut v29: bool;
	let mut v33: bool;
	let mut v37: bool;
	let mut v41: bool;
	let mut v45: bool;
	let mut v49: bool;
	let mut v53: bool;
	let mut v57: bool;
	let mut v61: bool;
	let mut v65: bool;
	let mut v69: bool;
	let mut v89: u32;
	let mut v9: u32;
	let mut v93: u32;
	let mut v185: bool;
	let mut v199: bool;
	let mut v213: u32;
	let mut v102: u32;
	let mut v100: u32;
	let mut v113: u32;
	let mut v109: u32;
	let mut v126: u32;
	let mut v134: u32;
	let mut v142: u32;
	let mut v150: u32;
	let mut v158: u32;
	let mut v166: u32;
	let mut v174: u32;
	let mut v182: u32;
	let mut v189: bool;
	let mut v192: bool;
	let mut v206: bool;
	let mut v204: bool;
	let mut v103: u32;
	let mut v114: u32;
	let mut v118: u32;
	let mut v127: u32;
	let mut v135: u32;
	let mut v143: u32;
	let mut v151: u32;
	let mut v159: u32;
	let mut v167: u32;
	let mut v175: u32;
	let mut v183: u32;
	let mut v119: u32;
	let mut v196: u32;
	let mut v210: u32;
	let mut v197: u32;
	let mut v211: u32;
	'b62: {
		'b31: {
			'b30: {
				'b29: {
					'b28: {
						'b27: {
							'b26: {
								'b25: {
									'b24: {
										'b23: {
											'b22: {
												'b21: {
													'b20: {
														'b19: {
															'b18: {
																'b17: {
																	v0 = k;
																	v4 = R([vdupq_n_u32(0); 2]);
																	v5 = 0u32;
																	match a0 {
																		4u32 => {
																			v71 = a1.wrapping_add(a2);
																			(v11, v12) = (v4, v71);
																			break 'b17;
																		}
																		5u32 => {
																			(v11, v12) = (v0, v5);
																			break 'b17;
																		}
																		6u32 => {
																			(v15, v16) = (v0, v5);
																			break 'b18;
																		}
																		7u32 => {
																			(v19, v20) = (v0, v5);
																			break 'b19;
																		}
																		8u32 => {
																			(v23, v24) = (v0, v5);
																			break 'b20;
																		}
																		9u32 => {
																			(v27, v28) = (v0, v5);
																			break 'b21;
																		}
																		10u32 => {
																			(v31, v32) = (v0, v5);
																			break 'b22;
																		}
																		11u32 => {
																			(v35, v36) = (v0, v5);
																			break 'b23;
																		}
																		12u32 => {
																			(v39, v40) = (v0, v5);
																			break 'b24;
																		}
																		13u32 => {
																			(v43, v44) = (v0, v5);
																			break 'b25;
																		}
																		14u32 => {
																			(v47, v48) = (v0, v5);
																			break 'b26;
																		}
																		15u32 => {
																			(v51, v52) = (v0, v5);
																			break 'b27;
																		}
																		16u32 => {
																			(v55, v56) = (v0, v5);
																			break 'b28;
																		}
																		17u32 => {
																			(v59, v60) = (v0, v5);
																			break 'b29;
																		}
																		18u32 => {
																			(v63, v64) = (v0, v5);
																			break 'b30;
																		}
																		_ => {
																			(v67, v68) = (v0, v5);
																			break 'b31;
																		}
																	}
																}
																v13 = any(&v11);
																if v13 {
																	v89 = if any(&v11) { a1.wrapping_sub(a2) } else { v12 };
																	(v15, v16) = (v4, v89);
																	break 'b18;
																} else {
																	v9 = v12;
																	break 'b62;
																}
															}
															v17 = any(&v15);
															if v17 {
																v93 = if any(&v15) { a1.wrapping_mul(a2) } else { v16 };
																(v19, v20) = (v4, v93);
																break 'b19;
															} else {
																v9 = v16;
																break 'b62;
															}
														}
														v21 = any(&v19);
														if v21 {
															'b87: {
																if ((a2 == 0u32)) {
																	v102 = 0u32;
																	break 'b87;
																} else {
																	v100 = a1.checked_div(a2).unwrap_or(0);
																	v102 = v100;
																	break 'b87;
																}
															}
															v103 = if any(&v19) { v102 } else { v20 };
															(v23, v24) = (v4, v103);
															break 'b20;
														} else {
															v9 = v20;
															break 'b62;
														}
													}
													v25 = any(&v23);
													if v25 {
														'b88: {
															if ((a2 == 0u32)) {
																v113 = 0u32;
																break 'b88;
															} else {
																'b101: {
																	v109 = a1.checked_div(a2).unwrap_or(0);
																	if ((a1.checked_rem(a2).unwrap_or(0) != 0u32)) {
																		v118 = 1u32;
																		break 'b101;
																	} else {
																		v118 = 0u32;
																		break 'b101;
																	}
																}
																v119 = v109.wrapping_add(v118);
																v113 = v119;
																break 'b88;
															}
														}
														v114 = if any(&v23) { v113 } else { v24 };
														(v27, v28) = (v4, v114);
														break 'b21;
													} else {
														v9 = v24;
														break 'b62;
													}
												}
												v29 = any(&v27);
												if v29 {
													'b91: {
														if ((a1 < a2)) {
															v126 = a1;
															break 'b91;
														} else {
															v126 = a2;
															break 'b91;
														}
													}
													v127 = if any(&v27) { v126 } else { v28 };
													(v31, v32) = (v4, v127);
													break 'b22;
												} else {
													v9 = v28;
													break 'b62;
												}
											}
											v33 = any(&v31);
											if v33 {
												'b92: {
													if ((a1 > a2)) {
														v134 = a1;
														break 'b92;
													} else {
														v134 = a2;
														break 'b92;
													}
												}
												v135 = if any(&v31) { v134 } else { v32 };
												(v35, v36) = (v4, v135);
												break 'b23;
											} else {
												v9 = v32;
												break 'b62;
											}
										}
										v37 = any(&v35);
										if v37 {
											'b93: {
												if ((a1 < a2)) {
													v142 = 1u32;
													break 'b93;
												} else {
													v142 = 0u32;
													break 'b93;
												}
											}
											v143 = if any(&v35) { v142 } else { v36 };
											(v39, v40) = (v4, v143);
											break 'b24;
										} else {
											v9 = v36;
											break 'b62;
										}
									}
									v41 = any(&v39);
									if v41 {
										'b94: {
											if ((a1 <= a2)) {
												v150 = 1u32;
												break 'b94;
											} else {
												v150 = 0u32;
												break 'b94;
											}
										}
										v151 = if any(&v39) { v150 } else { v40 };
										(v43, v44) = (v4, v151);
										break 'b25;
									} else {
										v9 = v40;
										break 'b62;
									}
								}
								v45 = any(&v43);
								if v45 {
									'b95: {
										if ((a1 == a2)) {
											v158 = 1u32;
											break 'b95;
										} else {
											v158 = 0u32;
											break 'b95;
										}
									}
									v159 = if any(&v43) { v158 } else { v44 };
									(v47, v48) = (v4, v159);
									break 'b26;
								} else {
									v9 = v44;
									break 'b62;
								}
							}
							v49 = any(&v47);
							if v49 {
								'b96: {
									if ((a1 != a2)) {
										v166 = 1u32;
										break 'b96;
									} else {
										v166 = 0u32;
										break 'b96;
									}
								}
								v167 = if any(&v47) { v166 } else { v48 };
								(v51, v52) = (v4, v167);
								break 'b27;
							} else {
								v9 = v48;
								break 'b62;
							}
						}
						v53 = any(&v51);
						if v53 {
							'b97: {
								if ((a1 > a2)) {
									v174 = 1u32;
									break 'b97;
								} else {
									v174 = 0u32;
									break 'b97;
								}
							}
							v175 = if any(&v51) { v174 } else { v52 };
							(v55, v56) = (v4, v175);
							break 'b28;
						} else {
							v9 = v52;
							break 'b62;
						}
					}
					v57 = any(&v55);
					if v57 {
						'b98: {
							if ((a1 >= a2)) {
								v182 = 1u32;
								break 'b98;
							} else {
								v182 = 0u32;
								break 'b98;
							}
						}
						v183 = if any(&v55) { v182 } else { v56 };
						(v59, v60) = (v4, v183);
						break 'b29;
					} else {
						v9 = v56;
						break 'b62;
					}
				}
				v61 = any(&v59);
				if v61 {
					'b99: {
						v185 = (a1 != 0u32);
						if v185 {
							v189 = if any(&v59) { ((a2 != 0u32)) } else { v185 };
							v192 = v189;
							break 'b99;
						} else {
							v192 = v185;
							break 'b99;
						}
					}
					'b106: {
						if v192 {
							v196 = 1u32;
							break 'b106;
						} else {
							v196 = 0u32;
							break 'b106;
						}
					}
					v197 = if any(&v59) { v196 } else { v60 };
					(v63, v64) = (v4, v197);
					break 'b30;
				} else {
					v9 = v60;
					break 'b62;
				}
			}
			v65 = any(&v63);
			if v65 {
				'b100: {
					v199 = (a1 != 0u32);
					if v199 {
						v206 = v199;
						break 'b100;
					} else {
						v204 = if any(&v63) { ((a2 != 0u32)) } else { v199 };
						v206 = v204;
						break 'b100;
					}
				}
				'b107: {
					if v206 {
						v210 = 1u32;
						break 'b107;
					} else {
						v210 = 0u32;
						break 'b107;
					}
				}
				v211 = if any(&v63) { v210 } else { v64 };
				(v67, v68) = (v4, v211);
				break 'b31;
			} else {
				v9 = v64;
				break 'b62;
			}
		}
		v69 = any(&v67);
		if v69 {
			v213 = if any(&v67) { 0u32 } else { v68 };
			v9 = v213;
			break 'b62;
		} else {
			v9 = v68;
			break 'b62;
		}
	}
	return v9;
}

/// `rr_text`, called.
pub(super) unsafe fn i09fca59333c93440(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v6: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	v1 = k;
	v6 = fla((cx.fp as u64).wrapping_add(512), 24);
	zrob((cx.fp as u64).wrapping_add(512), &v1, 24);
	v8 = lda_u64(a0, v1);
	{ let i = words2(iota(0)); stj_u64(v1, v8, |j| (((cx.fp as u64).wrapping_add(512)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla((cx.fp as u64).wrapping_add(520), 24);
	v11 = add64(a0, splat64(8u64 as u64));
	v12 = lda_u64(v11, v1);
	v13 = add64(a0, splat64(40u64 as u64));
	v14 = lda_u64(v11, v1);
	v15 = ia3fd3b67369d143b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v12, v13, v14, a1);
	{ let i = words2(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(520)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(524), 24);
	v18 = lda_u64(v11, v1);
	v19 = lda_u64(v11, v1);
	v20 = i0ff0b7592c34c840(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v18, v13, v19, a1);
	{ let i = words2(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64).wrapping_add(524)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(528), 24);
	{ let i = words2(iota(0)); stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(528)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(1536), 24);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `runs_same`, called.
pub(super) unsafe fn i0a3c009a254365c0(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v22: R<2>;
	let mut v43: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v10 = false;
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(v14, v15, v16, v17) = (v3, splat(0u32 as u32), splat(if v10 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(v15, splat(v12 as u32));
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, a0, a1, v15);
					v32 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, a0, a2, v15);
					v34 = ne64(v31, v32);
					v35 = and_r(v27, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v16);
					v37 = orr_r(v17, v35);
					v38 = bic_r(v27, v37);
					v39 = any(&v38);
					if v39 {
						v43 = bsl_r(v38, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16, v17) = (v38, v43, v36, v37);
						continue 'l1;
					} else {
						(v20, v21) = (v37, v36);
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
		return bsl_r(v22, splat(if true { u32::MAX } else { 0 }), v21);
	}
}

/// `wv_run_walk`, called.
pub(super) unsafe fn i0a5bd42c825bad00(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: u64, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v63: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v128: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v150: R<4>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	'b5: {
		v3 = k;
		v24 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(256u64) as u64)) as *const u32).read_unaligned();
		v27 = a0.wrapping_add(208u64);
		v28 = fla((cx.fp as u64).wrapping_add(13824), 56);
		cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 56), [(v27 as u64); 8], &v3, 56);
		v30 = fla((cx.fp as u64).wrapping_add(13876), 56);
		v31 = ld_u32(((cx.fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
		v32 = ceq_r(v31, splat(2u32 as u32));
		v33 = v32;
		v34 = and_r(v3, v33);
		v35 = fla((cx.fp as u64).wrapping_add(13868), 56);
		v36 = ld_u32(((cx.fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
		v38 = and_r(v32, ceq_r(v36, splat(1u32 as u32)));
		v39 = v38;
		v40 = and_r(v3, v39);
		v41 = fla((cx.fp as u64).wrapping_add(13864), 56);
		v42 = ld_u32(((cx.fp as u64).wrapping_add(13864)) as *const u8, iota(0), 56);
		v45 = and_r(v38, cne_r(v42, splat(0u32 as u32)));
		v46 = and_r(v3, v45);
		v47 = bic_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			v50 = fla((cx.fp as u64).wrapping_add(10752), 4);
			{ let i = words2(iota(0)); stj_u32(v47, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v52 = i0e6e27015b4e5ad2(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v47, splat64(a0 as u64), a1, a2, v50);
			v54 = ceq_r(v52, splat(4294967295u32 as u32));
			v55 = and_r(v47, v54);
			v56 = orr_r(v46, v55);
			v57 = bic_r(v47, v56);
			v58 = any(&v57);
			if v58 {
				v63 = (cx.fp as u64).wrapping_add(19456);
				core::ptr::copy((v27 as u64) as *const u8, (v63 as u64) as *mut u8, 56);
				v65 = (((v63 as u64)) as *const u64).read_unaligned();
				v66 = (cx.fp as u64).wrapping_add(19488);
				v67 = (((v66 as u64)) as *const u32).read_unaligned();
				v68 = add_r(splat(v67 as u32), a2);
				v72 = ld_u32((0u64.wrapping_add((v65 as u64))) as *const u8, ix_on(v57, v68), 4);
				v73 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v57, a0, v72);
				v75 = lda_u32(add64(v73, splat64(344u64 as u64)), v57);
				v76 = sub_r(v75, splat(1u32 as u32));
				v77 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v57, a0);
				v80 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v57, v52), 1);
				(v83, v84, v85, v86, v87) = (v57, v80, v56, a6, a6);
				'l6: loop {
					'b11: {
						v88 = any(&v83);
						if v88 {
							v97 = cne_r(v84, splat(0u32 as u32));
							v98 = and_r(v83, v97);
							v99 = any(&v98);
							if v99 {
								'b16: {
									v102 = sub_r(v84, splat(1u32 as u32));
									v103 = ic378ea87ccefceef(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v98, splat64(a0 as u64), a1, v73, v102);
									v104 = v103;
									v105 = and_r(v98, v104);
									v106 = any(&v105);
									if v106 {
										if ((v77 != 0u64)) {
											{ let b = bits(&v105); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v77.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
											break 'b16;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
								'b21: {
									v113 = lda_u64(add64(v73, splat64(600u64 as u64)), v98);
									v114 = mul_r(splat(4u32 as u32), v102);
									v119 = lda_u32(add64(v73, add64(v113, cat_w(v114, R([vdupq_n_u32(0); 2])))), v98);
									v121 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v119.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v122 = and_r(v98, v121);
									v123 = bic_r(v98, v122);
									v124 = bic_r(v123, v85);
									v125 = any(&v124);
									if v125 {
										'b22: {
											cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 56), [(v27 as u64); 8], &v124, 56);
											v132 = ld_u32(((cx.fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
											v133 = ceq_r(v132, splat(4u32 as u32));
											v134 = v133;
											v135 = and_r(v124, v134);
											v136 = ld_u32(((cx.fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
											v138 = and_r(v133, ceq_r(v136, splat(1u32 as u32)));
											v139 = v138;
											v140 = and_r(v124, v139);
											v141 = any(&v140);
											if v141 {
												v150 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v140, v73, v102, v76);
												v153 = bsl_r(v140, lt64s(splat64(((v26 as i64)) as u64), v150), v138);
												v156 = v153;
												break 'b22;
											} else {
												v156 = v138;
												break 'b22;
											}
										}
										v157 = v156;
										v158 = and_r(v124, v157);
										v159 = orr_r(v122, v158);
										v160 = bic_r(v124, v159);
										v161 = bic_r(v160, v85);
										v162 = any(&v161);
										if v162 {
											v164 = i8d758ab8a3c853d3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v161, splat64(a0 as u64), a1, v73, v102);
											v166 = ceq_r(v164, R([vdupq_n_u32(0); 2]));
											v167 = and_r(v161, v166);
											v168 = orr_r(v159, v167);
											v169 = bic_r(v161, v168);
											v170 = bic_r(v169, v85);
											v171 = any(&v170);
											if v171 {
												v175 = i2adc7c8a75c02368(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v170, a0, a1, orr_r(v102, splat(2147483648u32 as u32)), (1i64 as i32), a4, a5, v86);
												v176 = bsl_r(v170, v175, v86);
												if a3 {
													v179 = bsl_r(v170, v175, v87);
													v180 = orr_r(v85, v170);
													(v144, v145, v146) = (v180, v176, v179);
													break 'b21;
												} else {
													(v144, v145, v146) = (v85, v176, v87);
													break 'b21;
												}
											} else {
												(v144, v145, v146) = (v85, v86, v87);
												break 'b21;
											}
										} else {
											(v144, v145, v146) = (v85, v86, v87);
											break 'b21;
										}
									} else {
										(v144, v145, v146) = (v85, v86, v87);
										break 'b21;
									}
								}
								v147 = bic_r(v98, v144);
								v148 = any(&v147);
								if v148 {
									v183 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
									v184 = add_r(v183, v114);
									v187 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v147, v184), 1);
									v188 = bsl_r(v147, v187, v84);
									(v83, v84, v85, v86, v87) = (v147, v188, v144, v145, v146);
									continue 'l6;
								} else {
									(v90, v91, v92) = (v144, v145, v146);
									break 'b11;
								}
							} else {
								(v90, v91, v92) = (v85, v86, v87);
								break 'b11;
							}
						} else {
							(v90, v91, v92) = (v85, v86, v87);
							break 'b11;
						}
					}
					v93 = bic_r(v57, v90);
					v94 = bsl_r(v93, v91, v92);
					v61 = v94;
					break 'b5;
				}
			} else {
				v61 = a6;
				break 'b5;
			}
		} else {
			v61 = a6;
			break 'b5;
		}
	}
	return v61;
}

/// `wv_xbound`, called.
pub(super) unsafe fn i0a8c38b8ccc4cce8(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v74: bool;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v212: R<4>;
	let mut v213: R<2>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v230: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v168: R<4>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v264: R<4>;
	let mut v265: R<4>;
	let mut v266: u64;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v274: R<4>;
	let mut v278: R<4>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: u64;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v198: R<4>;
	let mut v202: R<4>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v331: R<4>;
	let mut v332: u64;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v340: R<4>;
	let mut v344: R<4>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v357: bool;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v367: R<4>;
	let mut v368: R<4>;
	let mut v369: u64;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v359: R<2>;
	let mut v377: R<4>;
	let mut v381: R<4>;
	let mut v385: R<2>;
	let mut v387: R<2>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	'b5: {
		v1 = k;
		v12 = 0u32;
		v24 = (l64(a0)[first(&v1) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add64(a0, splat64(184u64 as u64));
			v31 = lda_u64(v30, v1);
			v32 = add64(a0, splat64(176u64 as u64));
			v33 = lda_u64(v32, v1);
			v37 = lda_u32(add64(v33, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v38 = i1cd38c58c7b913f5(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v1, v31, v37);
			v39 = lda_u64(v32, v1);
			v41 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
			v43 = lda_u32(add64(v39, v41), v1);
			v45 = and_r(R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v47 = ceq_r(v38, splat(4294967295u32 as u32));
			v48 = and_r(v1, v47);
			v49 = bic_r(v1, v48);
			v50 = any(&v49);
			if v50 {
				'b10: {
					v57 = ceq_r(v45, splat(2u32 as u32));
					v58 = and_r(v49, v57);
					v59 = bic_r(v49, v57);
					v60 = any(&v58);
					if v60 {
						'b11: {
							v63 = lda_u64(v30, v58);
							v64 = add64(a0, splat64(208u64 as u64));
							v65 = id30f4e7ee48f685f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v58, v63, v64, v38);
							v67 = cne_r(v65, splat(4294967295u32 as u32));
							v68 = and_r(v58, v67);
							v69 = any(&v68);
							if v69 {
								v76 = fla((cx.fp as u64).wrapping_add(35840), 56);
								cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 56), l64(v64), &v68, 56);
								v78 = fla((cx.fp as u64).wrapping_add(35848), 56);
								v79 = ld_u64(((cx.fp as u64).wrapping_add(35848)) as *const u8, iota(0), 56);
								v84 = lda_u32(add64(v79, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v65)), R([vdupq_n_u32(0); 2]))), v68);
								v85 = ifd3ed5aeb193c749(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v68, v64, v65);
								v87 = clt_r(v84, v85);
								v88 = bic_r(v68, v87);
								v91 = bsl_r(v68, bsl_r(v88, splat(0u32 as u32), sub_r(v85, v84)), splat(0u32 as u32));
								v92 = orr_r(v48, v68);
								(v95, v96) = (v92, v91);
								break 'b11;
							} else {
								(v95, v96) = (v48, splat(0u32 as u32));
								break 'b11;
							}
						}
						v97 = bic_r(v58, v95);
						v98 = any(&v97);
						if v98 {
							v100 = fla((cx.fp as u64).wrapping_add(35840), 56);
							cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 56), l64(v64), &v97, 56);
							v102 = fla((cx.fp as u64).wrapping_add(35880), 56);
							v103 = ld_u32(((cx.fp as u64).wrapping_add(35880)) as *const u8, iota(0), 56);
							v104 = cle_r(v103, splat(1u32 as u32));
							v105 = v104;
							v106 = bic_r(v97, v105);
							v107 = fla((cx.fp as u64).wrapping_add(35884), 56);
							v108 = ld_u32(((cx.fp as u64).wrapping_add(35884)) as *const u8, iota(0), 56);
							v112 = ceq_r(orr_r(v104, ceq_r(v108, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
							v113 = and_r(v97, v112);
							v114 = bsl_r(v113, splat(0u32 as u32), v96);
							v115 = orr_r(v95, v113);
							(v72, v73) = (v114, v115);
							break 'b10;
						} else {
							(v72, v73) = (v96, v95);
							break 'b10;
						}
					} else {
						(v72, v73) = (splat(0u32 as u32), v48);
						break 'b10;
					}
				}
				'b18: {
					v74 = any(&v59);
					if v74 {
						'b19: {
							v118 = add64(a0, splat64(192u64 as u64));
							v119 = lda_u64(v118, v59);
							v120 = lda_u64(v118, v59);
							v122 = lda_u32(add64(a0, splat64(200u64 as u64)), v59);
							v124 = lda_u32(add64(v120, splat64(324u64 as u64)), v59);
							v131 = lda_u32(add64(v119, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v124, v122), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v59);
							v133 = i85e66bd2296e7fa7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v59, a0, v38, v45, v131);
							v134 = lda_u64(v30, v59);
							v136 = iaa0b81d7e871c17c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v59, v134, add64(a0, splat64(208u64 as u64)), v38);
							v138 = cne_r(v136, splat(4294967295u32 as u32));
							v139 = and_r(v59, v138);
							v140 = bic_r(v59, v138);
							v141 = any(&v139);
							if v141 {
								v149 = i982279bda0000dc9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v139, a0, a1, v136);
								v152 = v149;
								break 'b19;
							} else {
								v152 = splat(v12 as u32);
								break 'b19;
							}
						}
						v153 = bsl_r(v140, splat(0u32 as u32), v152);
						v155 = ceq_r(v133, splat(4294967295u32 as u32));
						v156 = and_r(v59, v155);
						v157 = bsl_r(v156, v153, v72);
						v158 = orr_r(v73, v156);
						v159 = bic_r(v59, v158);
						v160 = any(&v159);
						if v160 {
							'b31: {
								v162 = ceq_r(v45, splat(4u32 as u32));
								v163 = v162;
								v164 = and_r(v159, v163);
								v165 = any(&v164);
								if v165 {
									v168 = lda_u64(v30, v164);
									v175 = lda_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v38), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v164);
									v177 = bsl_r(v164, ceq_r(v175, splat(4294967295u32 as u32)), v162);
									v180 = v177;
									break 'b31;
								} else {
									v180 = v162;
									break 'b31;
								}
							}
							v181 = v180;
							v182 = and_r(v159, v181);
							v183 = bsl_r(v182, splat(0u32 as u32), v157);
							v184 = orr_r(v158, v182);
							v185 = bic_r(v159, v184);
							v186 = any(&v185);
							if v186 {
								'b44: {
									v188 = fla((cx.fp as u64).wrapping_add(10752), 368);
									v189 = fla((cx.fp as u64).wrapping_add(22528), 368);
									v190 = (l64(a0)[first(&v185) & 7] as u64);
									v192 = eq64(a0, splat64(v190 as u64));
									v193 = bic_r(v185, v192);
									v194 = any(&v193);
									if v194 {
										ic62c1389a5429b64(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, a0, a1, v38, v133);
										v198 = fla((cx.fp as u64).wrapping_add(70656), 368);
										cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(70656), &v185, 368);
										break 'b44;
									} else {
										i9e2d2ee1afa77603(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, v190, a1, v38, v133);
										v202 = fla((cx.fp as u64).wrapping_add(70656), 368);
										cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(70656), &v185, 368);
										break 'b44;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(22528), &v185, 368);
								idd3a5cf378cf6e22(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, a0, v188, v38, v136);
								v207 = i53da41001cc52009(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, v188);
								v209 = bsl_r(v185, add_r(v207, v153), v183);
								v210 = orr_r(v184, v185);
								(v144, v145) = (v210, v209);
								break 'b18;
							} else {
								(v144, v145) = (v184, v183);
								break 'b18;
							}
						} else {
							(v144, v145) = (v158, v157);
							break 'b18;
						}
					} else {
						(v144, v145) = (v73, v72);
						break 'b18;
					}
				}
				v146 = bic_r(v49, v144);
				v147 = any(&v146);
				if v147 {
					'b30: {
						v212 = lda_u64(v30, v146);
						v213 = mul_r(splat(8u32 as u32), v38);
						v219 = lda_u32(add64(v212, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v213, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v146);
						v220 = lda_u64(v30, v146);
						v226 = lda_u32(add64(v220, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v213, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v146);
						v227 = i4b6eb9013c3f6507(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, a0, v219);
						v228 = lda_u64(v32, v146);
						v230 = lda_u32(add64(v228, v41), v146);
						v234 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v230.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
						v235 = bic_r(v146, v234);
						v236 = bsl_r(v235, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
						v237 = i1b81b7bff436b951(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, a0);
						v238 = add64(a0, splat64(208u64 as u64));
						v239 = i2421a989b706fef3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, v238, v236, v237);
						v241 = i2421a989b706fef3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, v238, sub_r(R([vdupq_n_u32(0); 2]), v236), v237);
						v243 = ceq_r(v226, splat(4294967295u32 as u32));
						v244 = and_r(v146, v243);
						v245 = any(&v244);
						if v245 {
							v248 = ceq_r(v219, splat(4294967295u32 as u32));
							v251 = orr_r(v248, ceq_r(v241, R([vdupq_n_u32(0); 2])));
							v252 = and_r(v244, v251);
							v253 = bsl_r(v252, splat(0u32 as u32), v145);
							v254 = orr_r(v144, v252);
							v255 = bic_r(v244, v254);
							v256 = any(&v255);
							if v256 {
								'b38: {
									v264 = fla((cx.fp as u64).wrapping_add(11776), 368);
									v265 = fla((cx.fp as u64).wrapping_add(23552), 368);
									v266 = (l64(a0)[first(&v255) & 7] as u64);
									v268 = eq64(a0, splat64(v266 as u64));
									v269 = bic_r(v255, v268);
									v270 = any(&v269);
									if v270 {
										i57dd984754dfcd06(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, a0, v219);
										v274 = fla((cx.fp as u64).wrapping_add(53760), 368);
										cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(53760), &v255, 368);
										break 'b38;
									} else {
										ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, v266, v219);
										v278 = fla((cx.fp as u64).wrapping_add(53760), 368);
										cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(53760), &v255, 368);
										break 'b38;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23552), &v255, 368);
								v282 = i53da41001cc52009(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, v264);
								v283 = bsl_r(v255, v282, v253);
								v284 = orr_r(v254, v255);
								(v259, v260) = (v284, v283);
								break 'b30;
							} else {
								(v259, v260) = (v254, v253);
								break 'b30;
							}
						} else {
							(v259, v260) = (v144, v145);
							break 'b30;
						}
					}
					v261 = bic_r(v146, v259);
					v262 = any(&v261);
					if v262 {
						'b43: {
							v286 = v239;
							v287 = and_r(v261, v286);
							v288 = bic_r(v261, v286);
							v289 = any(&v287);
							if v289 {
								v292 = i4b6eb9013c3f6507(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v287, a0, v226);
								v293 = sub_r(v292, v227);
								v296 = v293;
								break 'b43;
							} else {
								v296 = splat(v12 as u32);
								break 'b43;
							}
						}
						v297 = bsl_r(v288, splat(0u32 as u32), v296);
						v298 = ceq_r(v219, splat(4294967295u32 as u32));
						v301 = orr_r(v298, ceq_r(v241, R([vdupq_n_u32(0); 2])));
						v302 = and_r(v261, v301);
						v303 = bsl_r(v302, v297, v260);
						v304 = orr_r(v259, v302);
						v305 = bic_r(v261, v304);
						v306 = any(&v305);
						if v306 {
							(v310, v311) = (v305, v226);
							'l47: loop {
								'b52: {
									v312 = any(&v310);
									if v312 {
										v323 = cne_r(v311, splat(4294967295u32 as u32));
										v326 = and_r(v323, cne_r(v311, v219));
										v327 = and_r(v310, v326);
										v328 = any(&v327);
										if v328 {
											'b57: {
												v331 = fla((cx.fp as u64).wrapping_add(12288), 80);
												v332 = (l64(a0)[first(&v327) & 7] as u64);
												v334 = eq64(a0, splat64(v332 as u64));
												v335 = bic_r(v327, v334);
												v336 = any(&v335);
												if v336 {
													i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v327, a0, v311);
													v340 = fla((cx.fp as u64).wrapping_add(44544), 80);
													cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(44544), &v327, 80);
													break 'b57;
												} else {
													ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v327, v332, v311);
													v344 = fla((cx.fp as u64).wrapping_add(44544), 80);
													cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(44544), &v327, 80);
													break 'b57;
												}
											}
											v348 = ld_u32(((cx.fp as u64).wrapping_add(12288).wrapping_add(52u64)) as *const u8, iota(0), 80);
											v349 = bsl_r(v327, v348, v311);
											v350 = bic_r(v327, v304);
											(v310, v311) = (v350, v349);
											continue 'l47;
										} else {
											break 'b52;
										}
									} else {
										break 'b52;
									}
								}
								v315 = cne_r(v311, v219);
								v316 = and_r(v305, v315);
								v318 = bsl_r(v316, add_r(v297, v227), v303);
								v319 = orr_r(v304, v316);
								v320 = bic_r(v305, v319);
								v321 = any(&v320);
								if v321 {
									(v354, v355, v356) = (v320, v226, v297);
									'l58: loop {
										'b63: {
											v357 = any(&v354);
											if v357 {
												v362 = cne_r(v355, v219);
												v363 = and_r(v354, v362);
												v364 = any(&v363);
												if v364 {
													'b66: {
														v367 = fla((cx.fp as u64).wrapping_add(12288), 80);
														v368 = fla((cx.fp as u64).wrapping_add(14848), 80);
														v369 = (l64(a0)[first(&v363) & 7] as u64);
														v371 = eq64(a0, splat64(v369 as u64));
														v372 = bic_r(v363, v371);
														v373 = any(&v372);
														if v373 {
															i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v363, a0, v355);
															v377 = fla((cx.fp as u64).wrapping_add(44544), 80);
															cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(44544), &v363, 80);
															break 'b66;
														} else {
															ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v363, v369, v355);
															v381 = fla((cx.fp as u64).wrapping_add(44544), 80);
															cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(44544), &v363, 80);
															break 'b66;
														}
													}
													cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(14848), &v363, 80);
													v385 = i8c76468a2734a887(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v363, v367);
													v387 = bsl_r(v363, add_r(v356, v385), v356);
													v388 = fla((cx.fp as u64).wrapping_add(12340), 80);
													v389 = ld_u32(((cx.fp as u64).wrapping_add(12340)) as *const u8, iota(0), 80);
													v390 = bsl_r(v363, v389, v355);
													v391 = bic_r(v363, v319);
													(v354, v355, v356) = (v391, v390, v387);
													continue 'l58;
												} else {
													break 'b63;
												}
											} else {
												break 'b63;
											}
										}
										v359 = bsl_r(v320, v356, v318);
										v54 = v359;
										break 'b5;
									}
								} else {
									v54 = v318;
									break 'b5;
								}
							}
						} else {
							v54 = v303;
							break 'b5;
						}
					} else {
						v54 = v260;
						break 'b5;
					}
				} else {
					v54 = v145;
					break 'b5;
				}
			} else {
				v54 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v52 = id3f735f85760fb63(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `rx_feed`, called.
pub(super) unsafe fn i0aca759c46c8aa3f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64) {
	let mut v9: R<2>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u32;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: bool;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v75: bool;
	let mut v83: R<2>;
	let mut v81: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v94: bool;
	let mut v106: bool;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v125: bool;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v145: u64;
	let mut v147: bool;
	let mut v149: bool;
	let mut v151: i32;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: bool;
	let mut v176: i32;
	let mut v174: bool;
	let mut v180: u64;
	let mut v181: u32;
	let mut v190: u64;
	let mut v191: u32;
	let mut v186: u32;
	let mut v198: u64;
	let mut v199: bool;
	let mut v201: bool;
	let mut v203: i32;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v225: bool;
	let mut v233: R<2>;
	let mut v231: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v244: bool;
	v9 = k;
	v32 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v33 = a0.wrapping_add(40u64);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	if ((v34 == 0u32)) {
		ib944c62153c88f1e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v9, a0, a1);
		return ;
	} else {
		if ((v34 == 1u32)) {
			(((v33 as u64)) as *mut u32).write_unaligned(0u32);
			return ;
		} else {
			'b7: {
				v43 = (v34 == 2u32);
				if v43 {
					v45 = ceq_r(a1, splat(63u32 as u32));
					v48 = v45;
					break 'b7;
				} else {
					v48 = splat(if v43 { u32::MAX } else { 0 });
					break 'b7;
				}
			}
			'b10: {
				v49 = v48;
				v50 = and_r(v9, v49);
				v51 = bic_r(v9, v49);
				v52 = any(&v50);
				if v52 {
					(((v33 as u64)) as *mut u32).write_unaligned(3u32);
					break 'b10;
				} else {
					break 'b10;
				}
			}
			v57 = any(&v51);
			if v57 {
				'b15: {
					v59 = (v34 == 3u32);
					if v59 {
						v63 = bsl_r(v51, ceq_r(a1, splat(80u32 as u32)), splat(if v59 { u32::MAX } else { 0 }));
						v66 = v63;
						break 'b15;
					} else {
						v66 = splat(if v59 { u32::MAX } else { 0 });
						break 'b15;
					}
				}
				'b18: {
					v67 = v66;
					v68 = and_r(v51, v67);
					v69 = bic_r(v51, v67);
					v70 = any(&v68);
					if v70 {
						(((v33 as u64)) as *mut u32).write_unaligned(4u32);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v75 = any(&v69);
				if v75 {
					'b23: {
						if v59 {
							v83 = splat(if v59 { u32::MAX } else { 0 });
							break 'b23;
						} else {
							v81 = bsl_r(v69, splat(if ((v34 == 4u32)) { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }));
							v83 = v81;
							break 'b23;
						}
					}
					'b26: {
						v86 = and_r(v83, ceq_r(a1, splat(60u32 as u32)));
						v87 = and_r(v69, v86);
						v88 = bic_r(v69, v86);
						v89 = any(&v87);
						if v89 {
							(((v33 as u64)) as *mut u32).write_unaligned(5u32);
							break 'b26;
						} else {
							break 'b26;
						}
					}
					v94 = any(&v88);
					if v94 {
						'b31: {
							if v43 {
								break 'b31;
							} else {
								if v59 {
									break 'b31;
								} else {
									if ((v34 == 4u32)) {
										break 'b31;
									} else {
										'b38: {
											v106 = (v34 == 5u32);
											if v106 {
												v108 = ceq_r(a1, splat(61u32 as u32));
												v110 = orr_r(v108, ceq_r(a1, splat(33u32 as u32)));
												v113 = bsl_r(v88, orr_r(v110, ceq_r(a1, splat(62u32 as u32))), splat(if v106 { u32::MAX } else { 0 }));
												v116 = v113;
												break 'b38;
											} else {
												v116 = splat(if v106 { u32::MAX } else { 0 });
												break 'b38;
											}
										}
										'b41: {
											v117 = v116;
											v118 = and_r(v88, v117);
											v119 = bic_r(v88, v117);
											v120 = any(&v118);
											if v120 {
												(((v33 as u64)) as *mut u32).write_unaligned(0u32);
												break 'b41;
											} else {
												break 'b41;
											}
										}
										v125 = any(&v119);
										if v125 {
											if v106 {
												'b50: {
													(((v33 as u64)) as *mut u32).write_unaligned(6u32);
													v130 = fla((cx.fp as u64).wrapping_add(4352), 40);
													cpy(at((cx.fp as u64).wrapping_add(4352), iota(0), 40), [(a2 as u64); 8], &v119, 24);
													v132 = fla((cx.fp as u64).wrapping_add(4376), 40);
													{ let i = words2(iota(0)); stj_u32(v119, splat(v32 as u32), |j| (((cx.fp as u64).wrapping_add(4376)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
													v134 = fla((cx.fp as u64).wrapping_add(4380), 40);
													{ let i = words2(iota(0)); stj_u32(v119, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(4380)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
													v136 = fla((cx.fp as u64).wrapping_add(4384), 40);
													{ let i = words2(iota(0)); stj_u32(v119, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(4384)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
													v138 = fla((cx.fp as u64).wrapping_add(4388), 40);
													{ let i = words2(iota(0)); stj_u32(v119, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(4388)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
													v140 = fla((cx.fp as u64).wrapping_add(5632), 40);
													cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(4352), &v119, 40);
													v142 = fla((cx.fp as u64).wrapping_add(1536), 40);
													cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v119, 40);
													{ let f = at((cx.fp as u64).wrapping_add(1536), iota(0), 40); core::ptr::copy(f[first(&v119) & 7] as *const u8, (a0 as u64) as *mut u8, 40); }
													v145 = a0.wrapping_add(56u64);
													(((v145 as u64)) as *mut u8).write_unaligned((true as u8));
													v147 = ((((v145 as u64)) as *const u8).read_unaligned() != 0);
													if v147 {
														v151 = i7f02332ffb62eced(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v119, a0);
														v154 = bsl_r(v119, ceq_r(splat(v151 as u32), a1), splat(if v147 { u32::MAX } else { 0 }));
														v157 = v154;
														break 'b50;
													} else {
														v157 = splat(if v147 { u32::MAX } else { 0 });
														break 'b50;
													}
												}
												(((v145 as u64)) as *mut u8).write_unaligned(((words2(v157)[last(&v119)] != 0) as u8));
												return ;
											} else {
												'b51: {
													v149 = (v34 == 6u32);
													if v149 {
														v161 = bsl_r(v119, ceq_r(a1, splat(62u32 as u32)), splat(if v149 { u32::MAX } else { 0 }));
														v164 = v161;
														break 'b51;
													} else {
														v164 = splat(if v149 { u32::MAX } else { 0 });
														break 'b51;
													}
												}
												'b56: {
													v165 = v164;
													v166 = and_r(v119, v165);
													v167 = bic_r(v119, v165);
													v168 = any(&v166);
													if v168 {
														'b59: {
															v171 = ((((a0.wrapping_add(56u64) as u64)) as *const u8).read_unaligned() != 0);
															if v171 {
																v176 = i7f02332ffb62eced(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v166, a0);
																if ((v176 == (-1i64 as i32))) {
																	v180 = a0.wrapping_add(52u64);
																	v181 = (((v180 as u64)) as *const u32).read_unaligned();
																	if ((v181 == 4294967295u32)) {
																		v186 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																		(((v180 as u64)) as *mut u32).write_unaligned(v186);
																		break 'b59;
																	} else {
																		break 'b59;
																	}
																} else {
																	break 'b59;
																}
															} else {
																break 'b59;
															}
														}
														v190 = a0.wrapping_add(48u64);
														v191 = (((v190 as u64)) as *const u32).read_unaligned();
														(((v190 as u64)) as *mut u32).write_unaligned(v191.wrapping_add(1u32));
														(((v33 as u64)) as *mut u32).write_unaligned(0u32);
														break 'b56;
													} else {
														break 'b56;
													}
												}
												v174 = any(&v167);
												if v174 {
													if v149 {
														'b70: {
															v198 = a0.wrapping_add(56u64);
															v199 = ((((v198 as u64)) as *const u8).read_unaligned() != 0);
															if v199 {
																v203 = i7f02332ffb62eced(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v167, a0);
																v206 = bsl_r(v167, ceq_r(splat(v203 as u32), a1), splat(if v199 { u32::MAX } else { 0 }));
																v209 = v206;
																break 'b70;
															} else {
																v209 = splat(if v199 { u32::MAX } else { 0 });
																break 'b70;
															}
														}
														(((v198 as u64)) as *mut u8).write_unaligned(((words2(v209)[last(&v167)] != 0) as u8));
														return ;
													} else {
														'b71: {
															v201 = (v34 == 7u32);
															if v201 {
																v213 = bsl_r(v167, ceq_r(a1, splat(94u32 as u32)), splat(if v201 { u32::MAX } else { 0 }));
																v216 = v213;
																break 'b71;
															} else {
																v216 = splat(if v201 { u32::MAX } else { 0 });
																break 'b71;
															}
														}
														'b74: {
															v217 = v216;
															v218 = and_r(v167, v217);
															v219 = bic_r(v167, v217);
															v220 = any(&v218);
															if v220 {
																(((v33 as u64)) as *mut u32).write_unaligned(8u32);
																break 'b74;
															} else {
																break 'b74;
															}
														}
														v225 = any(&v219);
														if v225 {
															'b79: {
																if v201 {
																	v233 = splat(if v201 { u32::MAX } else { 0 });
																	break 'b79;
																} else {
																	v231 = bsl_r(v219, splat(if ((v34 == 8u32)) { u32::MAX } else { 0 }), splat(if v201 { u32::MAX } else { 0 }));
																	v233 = v231;
																	break 'b79;
																}
															}
															'b82: {
																v236 = and_r(v233, ceq_r(a1, splat(93u32 as u32)));
																v237 = and_r(v219, v236);
																v238 = bic_r(v219, v236);
																v239 = any(&v237);
																if v239 {
																	(((v33 as u64)) as *mut u32).write_unaligned(9u32);
																	break 'b82;
																} else {
																	break 'b82;
																}
															}
															v244 = any(&v238);
															if v244 {
																if ((v34 == 10u32)) {
																	(((v33 as u64)) as *mut u32).write_unaligned(9u32);
																	return ;
																} else {
																	i1e0afe6966a2c915(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v238, a0, a1);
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
											}
										} else {
											return ;
										}
									}
								}
							}
						}
						ib944c62153c88f1e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v88, a0, a1);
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
	}
}

