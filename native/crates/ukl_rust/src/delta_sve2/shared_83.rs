//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `consolidate_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if549a433d971e642(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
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
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = ia215259217eebe44(cx, fp.wrapping_add(20480), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v5, v55);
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
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v102 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v103 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v98, v48, v102);
				i8dd811d9ea268d05(cx, fp.wrapping_add(20480), v98, v103, v66.wrapping_add(0u64), 1u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wn_rebuild`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if55507c5f5b4ff23(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v44: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v95: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v85: R<2>;
	let mut v98: bool;
	let mut v86: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v100: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v101: R<2>;
	let mut v126: u32;
	let mut v92: u32;
	'b3: {
		v1 = k;
		v13 = (l64(a0)[first(&v1) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = (fp as u64).wrapping_add(1792);
			v20 = (fp as u64).wrapping_add(5632);
			i86a946f3624ad50a(cx, fp.wrapping_add(4608), v1, a0, a3, a4, v19.wrapping_sub(v20));
			break 'b3;
		} else {
			v24 = (fp as u64).wrapping_add(1792);
			v25 = (fp as u64).wrapping_add(5632);
			i6e0136715591cd3b(cx, fp.wrapping_add(4608), v1, v13, a3, a4, v24.wrapping_sub(v25));
			break 'b3;
		}
	}
	v29 = add_r(a3, splat(8u32 as u32));
	v30 = add64(a0, splat64(384u64 as u64));
	v31 = lda_u32(v30, v1);
	v37 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v29, mul_r(splat(8u32 as u32), v31)), splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
	(v39, v40, v41) = (v1, 0u32, splat(0u32 as u32));
	'l4: loop {
		'b9: {
			v42 = any(&v39);
			if v42 {
				v47 = clt_r(splat(v40 as u32), v37);
				v48 = and_r(v39, v47);
				v49 = any(&v48);
				if v49 {
					'b13: {
						v52 = fla((fp as u64).wrapping_add(1792), 8);
						v53 = ld_u32(((fp as u64).wrapping_add(1792)) as *const u8, iota(0), 8);
						v58 = lda_u64(add64(a0, cat_w(add_r(v53, splat(8u32.wrapping_mul(v40) as u32)), R([vdupq_n_u32(0); 2]))), v48);
						v59 = ib397a9139a9b6fc3(cx, fp.wrapping_add(4608), v48, a0, splat64(a1 as u64), a2, a5, a6, v58);
						v60 = add_r(v59, splat(8u32 as u32));
						v61 = lda_u32(v30, v48);
						v67 = lda_u32(add64(a0, cat_w(add_r(v60, mul_r(splat(8u32 as u32), add_r(v61, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v48);
						v69 = cgt_r(v67, splat(0u32 as u32));
						v70 = and_r(v48, v69);
						v71 = bic_r(v48, v69);
						v72 = any(&v70);
						if v72 {
							v75 = ld_u32(((fp as u64).wrapping_add(1792)) as *const u8, iota(0), 8);
							v77 = bsl_r(v70, add_r(v41, splat(1u32 as u32)), v41);
							sta_u64(add64(a0, cat_w(add_r(v75, mul_r(splat(8u32 as u32), v41)), R([vdupq_n_u32(0); 2]))), v70, v58);
							v85 = v77;
							break 'b13;
						} else {
							v85 = v41;
							break 'b13;
						}
					}
					'b21: {
						v86 = any(&v71);
						if v86 {
							ibb59c1ed480ff12f(cx, fp.wrapping_add(4608), v71, a0, v59);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					if v49 {
						v92 = v40.wrapping_add(1u32);
						(v39, v40, v41) = (v48, v92, v85);
						continue 'l4;
					} else {
						v44 = v85;
						break 'b9;
					}
				} else {
					v44 = v41;
					break 'b9;
				}
			} else {
				v44 = v41;
				break 'b9;
			}
		}
		(v95, v96, v97) = (v1, 0u32, splat(0u32 as u32));
		'l12: loop {
			'b20: {
				v98 = any(&v95);
				if v98 {
					v110 = clt_r(splat(v96 as u32), v44);
					v111 = and_r(v95, v110);
					v112 = any(&v111);
					if v112 {
						v115 = fla((fp as u64).wrapping_add(1792), 8);
						v116 = ld_u32(((fp as u64).wrapping_add(1792)) as *const u8, iota(0), 8);
						v121 = lda_u64(add64(a0, cat_w(add_r(v116, splat(8u32.wrapping_mul(v96) as u32)), R([vdupq_n_u32(0); 2]))), v111);
						v122 = i9d1f0ac7c0ba9b57(cx, fp.wrapping_add(4608), v111, a0, v115, v97, v121);
						v123 = bsl_r(v111, v122, v97);
						if v112 {
							v126 = v96.wrapping_add(1u32);
							(v95, v96, v97) = (v111, v126, v123);
							continue 'l12;
						} else {
							v100 = v123;
							break 'b20;
						}
					} else {
						v100 = v97;
						break 'b20;
					}
				} else {
					v100 = v97;
					break 'b20;
				}
			}
			v101 = lda_u32(v30, v1);
			sta_u32_o(add64(a0, cat_w(add_r(add_r(v29, mul_r(splat(8u32 as u32), v101)), splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v1, v100);
			return v100;
		}
	}
}

/// `wv_add64s`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if59751c74ea8ceab(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) {
	let mut v2: R<2>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	v2 = k;
	v8 = a2;
	v9 = lo::<2, 4>(v8);
	v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
	v12 = { let mut b = bits(&v2); let mut o = [0; 8]; if b != 0 { let _ix = words2(a1); let _ab: u64 = 0u64.wrapping_add((a0 as u64)); let xs = words2(v9);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
	v14 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v17 = clt_r(add_r(v12, v9), v12);
	v18 = bic_r(v2, v17);
	v20 = add_r(v14, bsl_r(v18, splat(0u32 as u32), splat(1u32 as u32)));
	v22 = cne_r(v20, splat(0u32 as u32));
	v23 = and_r(v2, v22);
	v24 = any(&v23);
	if v24 {
		{ let mut b = bits(&v23); if b != 0 { let _ix = words2(a1); let _ab: u64 = 0u64.wrapping_add((a0 as u64)).wrapping_add(4u64); let xs = words2(v20);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
		return ;
	} else {
		return ;
	}
}

/// `plan_order_order_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if5ac25c11cafe0a2(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	icbae761144e6b82e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_doc`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if5d1c5db3e2feaeb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: u64, a5: u64) {
	let mut v0: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: R<2>;
	let mut v29: R<4>;
	let mut v32: R<2>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	'b3: {
		v0 = k;
		v15 = mul_r(splat(8u32 as u32), a2);
		v18 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32))));
		v21 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v18), 1);
		v23 = ie57194e366189d18(cx, fp.wrapping_add(24576), v0, a0, (lo::<2, 4>(v21)));
		v26 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32))));
		v29 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v26), 1);
		v32 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32))));
		v35 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v32), 1);
		v37 = ie57194e366189d18(cx, fp.wrapping_add(24576), v0, a0, (lo::<2, 4>(v35)));
		v40 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32))));
		v43 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v40), 1);
		v46 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32))));
		v49 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v46), 1);
		v52 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32))));
		v55 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v52), 1);
		v57 = ie57194e366189d18(cx, fp.wrapping_add(24576), v0, a0, (lo::<2, 4>(v55)));
		v58 = (l64(v23)[first(&v0) & 7] as u64);
		v60 = eq64(v23, splat64(v58 as u64));
		v61 = bic_r(v0, v60);
		v62 = (l64(v37)[first(&v0) & 7] as u64);
		v64 = eq64(v37, splat64(v62 as u64));
		v65 = bic_r(v0, v64);
		v66 = orr_r(v61, v65);
		v67 = (l64(v57)[first(&v0) & 7] as u64);
		v69 = eq64(v57, splat64(v67 as u64));
		v70 = bic_r(v0, v69);
		v71 = orr_r(v66, v70);
		v72 = any(&v71);
		if v72 {
			v74 = (fp as u64).wrapping_add(6656);
			v75 = (fp as u64).wrapping_add(32256);
			i8e69dc28d55a2785(cx, fp.wrapping_add(24576), v0, v23, v29, v37, v43, v49, v57, splat64(a3 as u64), v74.wrapping_sub(v75));
			break 'b3;
		} else {
			v79 = (fp as u64).wrapping_add(6656);
			v80 = (fp as u64).wrapping_add(32256);
			i7e43c054f71d18e5(cx, fp.wrapping_add(24576), v0, v58, v29, v62, v43, v49, v67, a3, v79.wrapping_sub(v80));
			break 'b3;
		}
	}
	v84 = fla((fp as u64).wrapping_add(6688), 184);
	stj_u64(v0, splat64(a4 as u64), |j| (((fp as u64).wrapping_add(6688)).wrapping_add(j as u64 * 184)) as *mut u8);
	v86 = fla((fp as u64).wrapping_add(6656), 184);
	v87 = fla((fp as u64).wrapping_add(18432), 184);
	cpyb((fp as u64).wrapping_add(18432).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(6656), &v0, 184);
	return ;
}

/// `own_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if5f4ed1c868e3c41(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v23: u64;
	let mut v28: u32;
	let mut v29: i64;
	let mut v35: i64;
	let mut v32: u64;
	let mut v33: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v13 != 0u32)) {
			v23 = a0.wrapping_add(32u64);
			v28 = (((v15.wrapping_add(((v17.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = ia5c0713b475aa37a(cx, fp.wrapping_add(9216), v0, v23, v28, a2);
			v35 = v29;
			break 'b3;
		} else {
			v32 = ia45bb2e4c66d1757(cx, fp.wrapping_add(10752), v0, v18, v20.wrapping_add(40u32), a1, a2);
			v33 = (v32 as i64);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `intern_hash_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if5f8bedd539c87e3(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v8: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: R<4>;
	let mut v62: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: u64;
	let mut v113: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v133: R<4>;
	let mut v136: R<4>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: R<4>;
	v8 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(54784);
	i9c8e94a77e689ade(cx, fp.wrapping_add(37888), v8, v57.wrapping_sub(v58));
	v61 = fla((fp as u64).wrapping_add(7936), 176);
	v62 = (l64(v61)[first(&v8) & 7] as u64);
	core::ptr::copy((v62 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = ia215259217eebe44(cx, fp.wrapping_add(37888), v8, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = i6506bd37c82c5674(cx, fp.wrapping_add(37888), v8, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v55) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v98 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v103 = (((v82.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v105 = cge_r(v98, splat(v103 as u32));
			v106 = and_r(v8, v105);
			v107 = bic_r(v8, v106);
			v108 = any(&v107);
			if v108 {
				'b12: {
					v110 = fla((fp as u64).wrapping_add(19968), 184);
					v111 = fla((fp as u64).wrapping_add(25856), 184);
					v112 = (fp as u64).wrapping_add(25856);
					v113 = (fp as u64).wrapping_add(51200);
					i11d2cfd29bbc35e5(cx, fp.wrapping_add(37888), v107, v57, v72, v75, v112.wrapping_sub(v113));
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(25856), &v107, 184);
					v118 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v119 = if4d177b29973b08b(cx, fp.wrapping_add(37888), v107, v57, v118);
					v120 = (fp as u64).wrapping_add(31744);
					core::ptr::write_bytes((v120 as u64) as *mut u8, 0, 16);
					(((v120 as u64)) as *mut u64).write_unaligned(v119);
					v123 = (fp as u64).wrapping_add(31752);
					v125 = (((v119.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v123 as u64)) as *mut u32).write_unaligned(v125);
					v127 = fla((fp as u64).wrapping_add(32768), 56);
					v128 = fla((fp as u64).wrapping_add(34560), 56);
					v129 = (fp as u64).wrapping_add(34560);
					v130 = (fp as u64).wrapping_add(41472);
					i88ca21b096d1484a(cx, fp.wrapping_add(37888), v107, v110, v98, v129.wrapping_sub(v130));
					v133 = add64(v127, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(32768).wrapping_add(0u64), iota(0), 56), at((fp as u64).wrapping_add(34560).wrapping_add(0u64), iota(0), 56), &v107, 24);
					v136 = add64(v127, splat64(24u64 as u64));
					cpy(at((fp as u64).wrapping_add(32768).wrapping_add(24u64), iota(0), 56), at((fp as u64).wrapping_add(34560).wrapping_add(24u64), iota(0), 56), &v107, 24);
					v140 = cne_r(ld_u8(((fp as u64).wrapping_add(34560).wrapping_add(48u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v142 = cne_r(ld_u8(((fp as u64).wrapping_add(34560).wrapping_add(49u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v144 = cne_r(ld_u8(((fp as u64).wrapping_add(34560).wrapping_add(50u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v145 = v140;
					v146 = and_r(v107, v145);
					v147 = any(&v146);
					if v147 {
						v150 = ie4504e3ce4e16011(cx, fp.wrapping_add(37888), v146, v127);
						v151 = i504c2a2d6c7ada4a(cx, fp.wrapping_add(37888), v146, splat64(v120 as u64), v127, v150);
						v152 = bsl_r(v146, v151, splat(0u32 as u32));
						v154 = ceq_r(v152, splat(4294967295u32 as u32));
						v155 = and_r(v146, v154);
						v156 = v142;
						v157 = bic_r(v155, v156);
						v159 = bsl_r(v155, bsl_r(v157, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v152);
						v162 = v159;
						break 'b12;
					} else {
						v162 = splat(0u32 as u32);
						break 'b12;
					}
				}
				'b15: {
					v163 = v144;
					v164 = and_r(v107, v163);
					v165 = any(&v164);
					if v165 {
						v167 = ie4504e3ce4e16011(cx, fp.wrapping_add(37888), v164, v136);
						v168 = i504c2a2d6c7ada4a(cx, fp.wrapping_add(37888), v164, splat64(v120 as u64), v136, v167);
						v169 = bsl_r(v164, v168, splat(0u32 as u32));
						v171 = ceq_r(v169, splat(4294967295u32 as u32));
						v172 = and_r(v164, v171);
						v173 = bsl_r(v172, splat(4294967295u32 as u32), v169);
						v176 = v173;
						break 'b15;
					} else {
						v176 = splat(0u32 as u32);
						break 'b15;
					}
				}
				v178 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v179 = if4d177b29973b08b(cx, fp.wrapping_add(37888), v107, v57, v178);
				v182 = add64(splat64(328u64 as u64), mul64(splat64(8u64 as u64), cat_w(v98, R([vdupq_n_u32(0); 2]))));
				sta_u32_o(add64(splat64(v179 as u64), v182), v107, v162);
				sta_u32_o(add64(splat64(v179 as u64), add64(v182, splat64(4u64 as u64))), v107, v176);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `k0_term`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if5fec0920a881760(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v17: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: i64;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: u64;
	let mut v56: u64;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v52: R<2>;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v72: bool;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v83: i64;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v87: R<2>;
	let mut v99: R<4>;
	let mut v148: u64;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v122: i64;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v136: i64;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	'b3: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v26 = ica2b692c3d245730(cx, fp.wrapping_add(3072), v3, a0, a2);
		v27 = and_r(v26, splat(65535u32 as u32));
		v29 = ceq_r(v27, splat(42u32 as u32));
		v30 = and_r(v3, v29);
		v31 = bic_r(v3, v29);
		v32 = any(&v30);
		if v32 {
			v35 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
			v36 = cat_w(a2, R([vdupq_n_u32(0); 2]));
			v37 = i078397e47a53f448(cx, fp.wrapping_add(2048), v30, a0, a2);
			i24605fd51cb7f234(cx, fp.wrapping_add(2048), v30, a1, 3u32, splat64(v35 as u64), v36, v37, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b8: {
		v41 = any(&v31);
		if v41 {
			'b11: {
				v44 = ceq_r(v27, splat(46u32 as u32));
				v45 = and_r(v31, v44);
				v46 = bic_r(v31, v44);
				v47 = any(&v45);
				if v47 {
					'b12: {
						v55 = a0.wrapping_add(16u64);
						v56 = (((v55 as u64)) as *const u64).read_unaligned();
						v61 = add64(add64(splat64(328u64 as u64), mul64(splat64(8u64 as u64), cat_w(a2, R([vdupq_n_u32(0); 2])))), splat64(4u64 as u64));
						v63 = lda_u32(add64(splat64(v56 as u64), v61), v45);
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v45, v65);
						v67 = any(&v66);
						if v67 {
							(((a3 as u64)) as *mut u32).write_unaligned((words2(a2)[last(&v66)] as u32));
							(v77, v78) = (v66, 0u32);
							break 'b12;
						} else {
							(v77, v78) = (v8, v17);
							break 'b12;
						}
					}
					v79 = bic_r(v45, v77);
					v80 = any(&v79);
					if v80 {
						v83 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
						v84 = cat_w(a2, R([vdupq_n_u32(0); 2]));
						v85 = (((v55 as u64)) as *const u64).read_unaligned();
						v87 = lda_u32(add64(splat64(v85 as u64), v61), v79);
						i24605fd51cb7f234(cx, fp.wrapping_add(2048), v79, a1, 4u32, splat64(v83 as u64), v84, cat_w(v87, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
						(v70, v71) = (v78, v77);
						break 'b11;
					} else {
						(v70, v71) = (v78, v77);
						break 'b11;
					}
				} else {
					(v70, v71) = (v17, v8);
					break 'b11;
				}
			}
			v72 = any(&v46);
			if v72 {
				'b21: {
					v93 = ceq_r(v27, splat(44u32 as u32));
					v94 = and_r(v46, v93);
					v95 = bic_r(v46, v93);
					v96 = any(&v94);
					if v96 {
						'b22: {
							v99 = fla((fp as u64).wrapping_add(1280), 4);
							v148 = (fp as u64).wrapping_add(1280);
							v100 = i515f7cd558a2dab8(cx, fp.wrapping_add(2048), v94, splat64(a0 as u64), a2, v148);
							v102 = ceq_r(v100, R([vdupq_n_u32(0); 2]));
							v103 = and_r(v94, v102);
							v104 = any(&v103);
							if v104 {
								(((a3 as u64)) as *mut u32).write_unaligned((words2(a2)[last(&v103)] as u32));
								v112 = bsl_r(v103, splat(1u32 as u32), splat(v70 as u32));
								v113 = orr_r(v71, v103);
								(v116, v117) = (v113, v112);
								break 'b22;
							} else {
								(v116, v117) = (v71, splat(v70 as u32));
								break 'b22;
							}
						}
						v118 = bic_r(v94, v116);
						v119 = any(&v118);
						if v119 {
							v122 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
							v123 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v124 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							i24605fd51cb7f234(cx, fp.wrapping_add(2048), v118, a1, 5u32, splat64(v122 as u64), v123, v124, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
							(v107, v108) = (v117, v116);
							break 'b21;
						} else {
							(v107, v108) = (v117, v116);
							break 'b21;
						}
					} else {
						(v107, v108) = (splat(v70 as u32), v71);
						break 'b21;
					}
				}
				v109 = any(&v95);
				if v109 {
					'b29: {
						v129 = ceq_r(v27, splat(43u32 as u32));
						v130 = and_r(v95, v129);
						v131 = bic_r(v95, v129);
						v132 = any(&v130);
						if v132 {
							v136 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
							i24605fd51cb7f234(cx, fp.wrapping_add(2048), v130, a1, 6u32, splat64(v136 as u64), cat_w(a2, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v141 = any(&v131);
					if v141 {
						(((a3 as u64)) as *mut u32).write_unaligned((words2(a2)[last(&v131)] as u32));
						v144 = bsl_r(v131, splat(2u32 as u32), v107);
						v145 = orr_r(v108, v131);
						(v50, v51) = (v145, v144);
						break 'b8;
					} else {
						(v50, v51) = (v108, v107);
						break 'b8;
					}
				} else {
					(v50, v51) = (v108, v107);
					break 'b8;
				}
			} else {
				(v50, v51) = (v71, splat(v70 as u32));
				break 'b8;
			}
		} else {
			(v50, v51) = (v8, splat(v17 as u32));
			break 'b8;
		}
	}
	v52 = bic_r(v3, v50);
	return bsl_r(v52, splat(4294967295u32 as u32), v51);
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if65189b54b0a9627(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v20: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v67: R<4>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64_o(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32_o(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 2]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16_o(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 2]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8_o(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 2]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 2])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<2, 4>(cat_w(v49, R([vdupq_n_u32(0); 2]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<2, 4>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 2]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

/// `k0_walk`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if682591894f20247(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v156: R<4>;
	let mut v295: u64;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v252: R<4>;
	let mut v296: u64;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v292: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v32 = i93906a48d9c22733(cx, fp.wrapping_add(4096), v1, a0, a2);
		v33 = v32;
		v34 = and_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			v37 = iabab5d953a3085f7(cx, fp.wrapping_add(4096), v34, a0, a1, a2, a3);
			(v40, v41) = (v34, v37);
			break 'b3;
		} else {
			(v40, v41) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v42 = bic_r(v1, v40);
		v43 = any(&v42);
		if v43 {
			'b9: {
				v45 = i78121c91448209e2(cx, fp.wrapping_add(5120), v42, a0, a2);
				v48 = cne_r(and_r(v45, splat(65535u32 as u32)), splat(21u32 as u32));
				v49 = and_r(v42, v48);
				v50 = any(&v49);
				if v50 {
					sta_u32(a3, v49, a2);
					v56 = bsl_r(v49, splat(4u32 as u32), v41);
					v57 = orr_r(v40, v49);
					(v60, v61) = (v57, v56);
					break 'b9;
				} else {
					(v60, v61) = (v40, v41);
					break 'b9;
				}
			}
			v62 = bic_r(v42, v60);
			v63 = any(&v62);
			if v63 {
				v65 = add64(a0, splat64(8u64 as u64));
				v66 = lda_u64(v65, v62);
				v67 = add64(a0, splat64(40u64 as u64));
				v68 = lda_u64(v65, v62);
				v69 = icd8d686c3b7d3440(cx, fp.wrapping_add(5120), v62, v66, v67, v68, a2);
				(v72, v73, v74, v75) = (v62, v69, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v76 = any(&v72);
						if v76 {
							v86 = cne_r(v73, splat(4294967295u32 as u32));
							v87 = and_r(v72, v86);
							v88 = any(&v87);
							if v88 {
								v91 = i78121c91448209e2(cx, fp.wrapping_add(5120), v87, a0, v73);
								v96 = ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v91, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(26u32 as u32));
								v97 = and_r(v87, v96);
								v99 = ceq_r(v74, splat(0u32 as u32));
								v100 = bic_r(v97, v99);
								v102 = bsl_r(v97, bsl_r(v100, v75, v73), v75);
								v104 = bsl_r(v97, add_r(v74, splat(1u32 as u32)), v74);
								v105 = bic_r(v87, v60);
								v106 = any(&v105);
								if v106 {
									v109 = i9fc75b5a315f360d(cx, fp.wrapping_add(4096), v105, a0, a2, v73);
									(v72, v73, v74, v75) = (v105, v109, v104, v102);
									continue 'l12;
								} else {
									(v78, v79) = (v104, v102);
									break 'b17;
								}
							} else {
								(v78, v79) = (v74, v75);
								break 'b17;
							}
						} else {
							(v78, v79) = (v74, v75);
							break 'b17;
						}
					}
					'b22: {
						v81 = cne_r(v78, splat(1u32 as u32));
						v82 = and_r(v62, v81);
						v83 = any(&v82);
						if v83 {
							sta_u32(a3, v82, a2);
							v113 = bsl_r(v82, splat(5u32 as u32), v61);
							v114 = orr_r(v60, v82);
							(v117, v118) = (v114, v113);
							break 'b22;
						} else {
							(v117, v118) = (v60, v61);
							break 'b22;
						}
					}
					v119 = bic_r(v62, v117);
					v120 = any(&v119);
					if v120 {
						'b27: {
							v122 = icc95f7001b3f88ae(cx, fp.wrapping_add(4096), v119, a0, v79, 29u32);
							v124 = cne_r(v122, splat(4294967295u32 as u32));
							v125 = and_r(v119, v124);
							v126 = any(&v125);
							if v126 {
								sta_u32(a3, v125, v79);
								v130 = bsl_r(v125, splat(6u32 as u32), v118);
								v131 = orr_r(v117, v125);
								(v134, v135) = (v131, v130);
								break 'b27;
							} else {
								(v134, v135) = (v117, v118);
								break 'b27;
							}
						}
						v136 = bic_r(v119, v134);
						v137 = any(&v136);
						if v137 {
							'b32: {
								v139 = icc95f7001b3f88ae(cx, fp.wrapping_add(4096), v136, a0, a2, 28u32);
								v141 = cne_r(v139, splat(4294967295u32 as u32));
								v142 = and_r(v136, v141);
								v143 = any(&v142);
								if v143 {
									sta_u32(a3, v142, a2);
									v147 = bsl_r(v142, splat(7u32 as u32), v135);
									v148 = orr_r(v134, v142);
									(v151, v152) = (v148, v147);
									break 'b32;
								} else {
									(v151, v152) = (v134, v135);
									break 'b32;
								}
							}
							v153 = bic_r(v136, v151);
							v154 = any(&v153);
							if v154 {
								v156 = fla((fp as u64).wrapping_add(1792), 4);
								v295 = (fp as u64).wrapping_add(1792);
								v157 = ie64c1c34835fc762(cx, fp.wrapping_add(4096), v153, a0, v79, v295, a3);
								v159 = cne_r(v157, splat(4294967295u32 as u32));
								v160 = and_r(v153, v159);
								v161 = bsl_r(v160, v157, v152);
								v162 = orr_r(v151, v160);
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									'b39: {
										v168 = lda_u64(add64(a0, splat64(184u64 as u64)), v163);
										v169 = cat_w(a2, R([vdupq_n_u32(0); 2]));
										v170 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
										i11e79093f911fcb1(cx, fp.wrapping_add(4096), v163, a1, 0u32, v168, v169, v170, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v172 = icc95f7001b3f88ae(cx, fp.wrapping_add(4096), v163, a0, v79, 30u32);
										v174 = cne_r(v172, splat(4294967295u32 as u32));
										v175 = and_r(v163, v174);
										v176 = any(&v175);
										if v176 {
											v179 = i8773c92998b60e9b(cx, fp.wrapping_add(4096), v175, a0, a1, a2, splat((-1i64 as i32) as u32), splat((-1i64 as i32) as u32), v172, a3);
											v181 = cne_r(v179, splat(4294967295u32 as u32));
											v182 = and_r(v175, v181);
											v183 = bsl_r(v182, v179, v161);
											v184 = orr_r(v162, v182);
											(v187, v188) = (v184, v183);
											break 'b39;
										} else {
											(v187, v188) = (v162, v161);
											break 'b39;
										}
									}
									v189 = bic_r(v163, v187);
									v190 = any(&v189);
									if v190 {
										v192 = icc95f7001b3f88ae(cx, fp.wrapping_add(4096), v189, a0, a2, 27u32);
										v194 = ceq_r(v192, splat(4294967295u32 as u32));
										v195 = and_r(v189, v194);
										v196 = bsl_r(v195, splat(4294967295u32 as u32), v188);
										v197 = orr_r(v187, v195);
										v198 = bic_r(v189, v197);
										v199 = any(&v198);
										if v199 {
											'b46: {
												v202 = i78121c91448209e2(cx, fp.wrapping_add(5120), v198, a0, v192);
												v205 = cne_r(and_r(v202, splat(65535u32 as u32)), splat(23u32 as u32));
												v206 = and_r(v198, v205);
												v207 = any(&v206);
												if v207 {
													sta_u32(a3, v206, v192);
													v211 = bsl_r(v206, splat(8u32 as u32), v196);
													v212 = orr_r(v197, v206);
													(v215, v216) = (v212, v211);
													break 'b46;
												} else {
													(v215, v216) = (v197, v196);
													break 'b46;
												}
											}
											v217 = bic_r(v198, v215);
											v218 = any(&v217);
											if v218 {
												v220 = lda_u64(v65, v217);
												v221 = lda_u64(v65, v217);
												v222 = icd8d686c3b7d3440(cx, fp.wrapping_add(5120), v217, v220, v67, v221, v192);
												(v225, v226, v227, v228, v229) = (v217, v222, v215, splat((0i64 as i32) as u32), v216);
												'l49: loop {
													'b54: {
														v230 = any(&v225);
														if v230 {
															v238 = cne_r(v226, splat(4294967295u32 as u32));
															v239 = and_r(v225, v238);
															v240 = any(&v239);
															if v240 {
																'b59: {
																	v243 = i0a4b918f70906f80(cx, fp.wrapping_add(4096), v239, a0, v226);
																	v245 = ceq_r(v243, R([vdupq_n_u32(0); 2]));
																	v246 = and_r(v239, v245);
																	v247 = bic_r(v239, v246);
																	v248 = bic_r(v247, v227);
																	v249 = any(&v248);
																	if v249 {
																		v252 = fla((fp as u64).wrapping_add(3072), 4);
																		v296 = (fp as u64).wrapping_add(3072);
																		v253 = i6a27a623751ff6c0(cx, fp.wrapping_add(4096), v248, a0, a1, a2, v228, splat((-1i64 as i32) as u32), v226, v296, a3);
																		v255 = cne_r(v253, splat(4294967295u32 as u32));
																		v256 = and_r(v248, v255);
																		v257 = bsl_r(v256, v253, v229);
																		v258 = orr_r(v227, v256);
																		v259 = bic_r(v248, v258);
																		v260 = any(&v259);
																		if v260 {
																			'b64: {
																				v269 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																				v271 = cne_r(v269, splat(4294967295u32 as u32));
																				v272 = and_r(v259, v271);
																				v273 = any(&v272);
																				if v273 {
																					v276 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																					v277 = id1f33af7585b22fd(cx, fp.wrapping_add(4096), v272, a0, a1, a2, v228, v276, a3);
																					v279 = cne_r(v277, splat(4294967295u32 as u32));
																					v280 = and_r(v272, v279);
																					v281 = bsl_r(v280, v277, v257);
																					v282 = orr_r(v258, v280);
																					(v285, v286) = (v282, v281);
																					break 'b64;
																				} else {
																					(v285, v286) = (v258, v257);
																					break 'b64;
																				}
																			}
																			v287 = bic_r(v259, v246);
																			v288 = bic_r(v287, v285);
																			v290 = bsl_r(v288, add_r(v228, splat((1i64 as i32) as u32)), v228);
																			(v263, v264, v265) = (v285, v290, v286);
																			break 'b59;
																		} else {
																			(v263, v264, v265) = (v258, v228, v257);
																			break 'b59;
																		}
																	} else {
																		(v263, v264, v265) = (v227, v228, v229);
																		break 'b59;
																	}
																}
																v266 = bic_r(v239, v263);
																v267 = any(&v266);
																if v267 {
																	v292 = i9fc75b5a315f360d(cx, fp.wrapping_add(4096), v266, a0, v192, v226);
																	(v225, v226, v227, v228, v229) = (v266, v292, v263, v264, v265);
																	continue 'l49;
																} else {
																	(v232, v233) = (v263, v265);
																	break 'b54;
																}
															} else {
																(v232, v233) = (v227, v229);
																break 'b54;
															}
														} else {
															(v232, v233) = (v227, v229);
															break 'b54;
														}
													}
													v234 = bic_r(v217, v232);
													v235 = bsl_r(v234, splat(4294967295u32 as u32), v233);
													v53 = v235;
													break 'b8;
												}
											} else {
												v53 = v216;
												break 'b8;
											}
										} else {
											v53 = v196;
											break 'b8;
										}
									} else {
										v53 = v188;
										break 'b8;
									}
								} else {
									v53 = v161;
									break 'b8;
								}
							} else {
								v53 = v152;
								break 'b8;
							}
						} else {
							v53 = v135;
							break 'b8;
						}
					} else {
						v53 = v118;
						break 'b8;
					}
				}
			} else {
				v53 = v61;
				break 'b8;
			}
		} else {
			v53 = v41;
			break 'b8;
		}
	}
	return v53;
}

/// `wv_win`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if6e45e584afa5ca3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32, a5: u32, a6: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v38: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v116: R<4>;
	let mut v120: R<2>;
	let mut v125: R<4>;
	let mut v128: R<2>;
	let mut v132: R<4>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	'b3: {
		v5 = k;
		v38 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v5);
		v45 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v38, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v5);
		v46 = ia3072332fb79b6bf(cx, fp.wrapping_add(4096), v5, a0, v45, splat(a4 as u32));
		v47 = i75361b1309177e88(cx, fp.wrapping_add(4096), v5, a0, v46);
		v48 = ceq_r(v47, R([vdupq_n_u32(0); 2]));
		v49 = v48;
		v50 = bic_r(v5, v49);
		v51 = any(&v50);
		if v51 {
			v53 = i8aebd8cb7b6b32e1(cx, fp.wrapping_add(4096), v50, a0, v45);
			v55 = bsl_r(v50, ceq_r(v53, splat(0u32 as u32)), v48);
			v58 = v55;
			break 'b3;
		} else {
			v58 = v48;
			break 'b3;
		}
	}
	'b8: {
		v59 = v58;
		v60 = and_r(v5, v59);
		v61 = bic_r(v5, v60);
		v62 = any(&v61);
		if v62 {
			v64 = iefd02bc9d04c7d43(cx, fp.wrapping_add(4096), v61, a0, a1, a2, a3, a4, a5);
			v65 = cne_r(v64, splat(4294967295u32 as u32));
			v67 = and_r(v65, cne_r(v64, splat(4294967294u32 as u32)));
			v69 = and_r(v67, cne_r(v64, splat(4294967293u32 as u32)));
			v73 = ceq_r(and_r(v69, cne_r(v64, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
			v74 = and_r(v61, v73);
			v75 = orr_r(v60, v74);
			v76 = bic_r(v61, v75);
			v77 = any(&v76);
			if v77 {
				v83 = lda_u32(add64(a0, splat64(520u64 as u64)), v76);
				v88 = lda_u32_o(add64(a0, cat_w(add_r(v83, mul_r(splat(4u32 as u32), v45)), R([vdupq_n_u32(0); 2]))), v76);
				v92 = lda_u32_o(add64(a0, cat_w(add_r(v88, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v76);
				v96 = lda_u32_o(add64(a0, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v76);
				v98 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v96, splat(255u32 as u32)).0[r], vdupq_n_s32(-2)); r += 1; } R(_o) };
				v100 = lda_u32(add64(a0, splat64(584u64 as u64)), v76);
				v106 = lda_u32_o(add64(a0, cat_w(add_r(add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v92)), splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v76);
				v108 = add_r(v100, mul_r(splat(184u32 as u32), v106));
				v112 = lda_u32_o(add64(a0, cat_w(add_r(v46, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v76);
				sta_u32(a6, v76, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v112, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v116 = add64(a6, splat64(4u64 as u64));
				v120 = lda_u32_o(add64(a0, cat_w(add_r(v46, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v76);
				sta_u32(v116, v76, sub_r(v120, splat(1u32 as u32)));
				sta_u32(add64(a6, splat64(8u64 as u64)), v76, v96);
				v125 = add64(a6, splat64(12u64 as u64));
				v128 = i7baeab61bf5819cd(cx, fp.wrapping_add(4096), v76, a1, add_r(sub_r(v96, splat(1u32 as u32)), splat(0u32 as u32)));
				sta_u32(v125, v76, v128);
				sta_u32(add64(a6, splat64(16u64 as u64)), v76, v64);
				v132 = add64(a6, splat64(20u64 as u64));
				v138 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v108, mul_r(splat(184u32 as u32), v98)), splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v76);
				sta_u32(v132, v76, v138);
				v140 = bsl_r(v76, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v80 = v140;
				break 'b8;
			} else {
				v80 = splat(if false { u32::MAX } else { 0 });
				break 'b8;
			}
		} else {
			v80 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v80;
}

/// `merge_seal_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if6fb30552db0d321(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	idd1814c06c020112(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `hp_up_near`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if71d02bab7f05ab5(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v79: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	(v12, v13, v14) = (v0, a2, v4);
	'l1: loop {
		v15 = any(&v12);
		if v15 {
			v19 = cgt_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v13.0[r], vdupq_n_s32(-1)); r += 1; } R(_o) }), splat(0u32 as u32));
			v20 = and_r(v12, v19);
			v21 = any(&v20);
			if v21 {
				v27 = mul_r(splat(2u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v13.0[r], vdupq_n_s32(-1)); r += 1; } R(_o) }), splat(1u32 as u32)).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) }));
				v29 = lda_u32(add64(a1, splat64(4u64 as u64)), v20);
				v30 = lda_u32(a1, v20);
				v31 = mul_r(splat(8u32 as u32), v13);
				v35 = lda_u64(add64(a0, cat_w(add_r(v30, v31), R([vdupq_n_u32(0); 2]))), v20);
				v36 = lda_u32(a1, v20);
				v37 = mul_r(splat(8u32 as u32), v27);
				v41 = lda_u64(add64(a0, cat_w(add_r(v36, v37), R([vdupq_n_u32(0); 2]))), v20);
				v43 = ceq_r(v29, splat(3u32 as u32));
				v44 = bic_r(v20, v43);
				v46 = and_r(lt64s(v35, v41), splat(1));
				v52 = ceq_r(cne_r(bsl_r(v44, and_r(lt64s(v41, v35), splat(1)), v46), R([vdupq_n_u32(0); 2])), R([vdupq_n_u32(0); 2]));
				v53 = and_r(v20, v52);
				v54 = orr_r(v14, v53);
				v55 = bic_r(v20, v54);
				v56 = any(&v55);
				if v56 {
					v59 = lda_u32(a1, v55);
					v63 = lda_u64(add64(a0, cat_w(add_r(v59, v31), R([vdupq_n_u32(0); 2]))), v55);
					v64 = lda_u32(a1, v55);
					v67 = add64(a0, cat_w(add_r(v64, v31), R([vdupq_n_u32(0); 2])));
					v68 = lda_u32(a1, v55);
					v72 = lda_u64(add64(a0, cat_w(add_r(v68, v37), R([vdupq_n_u32(0); 2]))), v55);
					sta_u64(v67, v55, v72);
					v74 = lda_u32(a1, v55);
					sta_u64(add64(a0, cat_w(add_r(v74, v37), R([vdupq_n_u32(0); 2]))), v55, v63);
					v79 = bsl_r(v55, v27, v13);
					(v12, v13, v14) = (v55, v79, v54);
					continue 'l1;
				} else {
					(v12, v13, v14) = (v55, v13, v54);
					continue 'l1;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if724ef0aeba2bf12(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v20: u32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v39: u64;
	let mut v40: u32;
	let mut v41: bool;
	let mut v46: bool;
	let mut v44: bool;
	let mut v53: u32;
	let mut v50: u32;
	let mut v56: bool;
	let mut v58: u32;
	let mut v65: u32;
	let mut v68: u32;
	let mut v72: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v94: u32;
	let mut v99: u32;
	let mut v103: u32;
	let mut v112: R<2>;
	let mut v113: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v108: u32;
	let mut v109: u32;
	let mut v86: u32;
	let mut v116: bool;
	let mut v124: u64;
	let mut v125: u32;
	let mut v90: u32;
	let mut v129: u32;
	let mut v134: u32;
	let mut v148: u32;
	let mut v153: u32;
	let mut v154: bool;
	let mut v161: bool;
	let mut v159: bool;
	let mut v214: u32;
	let mut v167: bool;
	let mut v165: bool;
	let mut v173: bool;
	let mut v171: bool;
	let mut v179: bool;
	let mut v177: bool;
	let mut v188: u32;
	let mut v202: u32;
	let mut v200: u32;
	let mut v205: u32;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v29 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v29.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v37 = if309c8e2ef9f6961(cx, fp.wrapping_add(3584), v2, a0, v36, a4);
		v39 = a0.wrapping_add(((v37 as u64)));
		v40 = (((v39 as u64)) as *const u32).read_unaligned();
		v41 = (v40 == 6u32);
		if v41 {
			v46 = v41;
			break 'b3;
		} else {
			v44 = (v40 == 8u32);
			v46 = v44;
			break 'b3;
		}
	}
	'b6: {
		if ((!v46)) {
			v53 = 4294967295u32;
			break 'b6;
		} else {
			v50 = (((v39 as u64)) as *const u32).read_unaligned();
			if ((v50 == 8u32)) {
				v53 = 4294967294u32;
				break 'b6;
			} else {
				'b13: {
					v56 = i0a9cefb81ca4c027(cx, fp.wrapping_add(3584), v2, a0, v37);
					if v56 {
						v58 = id8ab8ec48109f12a(cx, fp.wrapping_add(3584), v2, a0, v36);
						if ((v58 != 0u32)) {
							v65 = (((a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v68 = if353219815566b76(cx, fp.wrapping_add(3584), v2, a1, v65.wrapping_sub(1u32).wrapping_add(0u32));
							if ((v68 == 4294967295u32)) {
								v53 = 4294967293u32;
								break 'b6;
							} else {
								v81 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v68).wrapping_add(4u32))) as u64)));
								v82 = (((v81 as u64)) as *const u32).read_unaligned();
								if ((v82 == 4294967295u32)) {
									v53 = 4294967293u32;
									break 'b6;
								} else {
									v86 = (((v81 as u64)) as *const u32).read_unaligned();
									if ((v86.checked_div(8u32).unwrap_or(0) == a5)) {
										v90 = v86.checked_rem(8u32).unwrap_or(0);
										v53 = v90;
										break 'b6;
									} else {
										v53 = 4294967295u32;
										break 'b6;
									}
								}
							}
						} else {
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b20: {
					v72 = id8ab8ec48109f12a(cx, fp.wrapping_add(3584), v2, a0, v36);
					if ((v72 == 0u32)) {
						v94 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
						v99 = (((a0.wrapping_add(((v94.wrapping_add(4u32.wrapping_mul(v36)) as u64))) as u64)) as *const u32).read_unaligned();
						v103 = (((a0.wrapping_add(((v99.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
						(v112, v113, v114, v115) = (v2, v103, v20, 4294967295u32);
						break 'b20;
					} else {
						v108 = (((a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v109 = if353219815566b76(cx, fp.wrapping_add(3584), v2, a1, v108);
						if ((v109 == 4294967295u32)) {
							(v112, v113, v114, v115) = (v10, v20, 4294967293u32, v109);
							break 'b20;
						} else {
							v124 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v109).wrapping_add(4u32))) as u64)));
							v125 = (((v124 as u64)) as *const u32).read_unaligned();
							if ((v125 == 4294967295u32)) {
								(v112, v113, v114, v115) = (v10, v20, 4294967293u32, v109);
								break 'b20;
							} else {
								v129 = (((v124 as u64)) as *const u32).read_unaligned();
								(v112, v113, v114, v115) = (v2, v129, v20, v109);
								break 'b20;
							}
						}
					}
				}
				v116 = any(&v112);
				if v116 {
					'b31: {
						if ((v113 == 4294967295u32)) {
							break 'b31;
						} else {
							if ((v113.checked_div(8u32).unwrap_or(0) != a5)) {
								break 'b31;
							} else {
								if v116 {
									'b40: {
										if ((v115 != 4294967295u32)) {
											v148 = (((a0.wrapping_add(((v37.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											if ((((v148 & 16777216u32)) != 0u32)) {
												'b45: {
													v153 = id8ab8ec48109f12a(cx, fp.wrapping_add(5120), v112, a0, v36);
													v154 = (v153 == 0u32);
													if v154 {
														v161 = v154;
														break 'b45;
													} else {
														v159 = if any(&v112) { ((v153 == 5u32)) } else { v154 };
														v161 = v159;
														break 'b45;
													}
												}
												'b48: {
													if v161 {
														v167 = v161;
														break 'b48;
													} else {
														v165 = if any(&v112) { ((v153 == 6u32)) } else { v161 };
														v167 = v165;
														break 'b48;
													}
												}
												'b51: {
													if v167 {
														v173 = v167;
														break 'b51;
													} else {
														v171 = if any(&v112) { ((v153 == 10u32)) } else { v167 };
														v173 = v171;
														break 'b51;
													}
												}
												'b54: {
													if v173 {
														v179 = v173;
														break 'b54;
													} else {
														v177 = if any(&v112) { ((v153 == 11u32)) } else { v173 };
														v179 = v177;
														break 'b54;
													}
												}
												if ((!v179)) {
													'b59: {
														v188 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v115).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v188 == 4294967295u32)) {
															v202 = 4294967295u32;
															break 'b59;
														} else {
															v200 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v188).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v202 = v200;
															break 'b59;
														}
													}
													'b62: {
														if ((v202 == 4294967295u32)) {
															break 'b62;
														} else {
															if ((v202.checked_div(8u32).unwrap_or(0) != a5)) {
																break 'b62;
															} else {
																break 'b40;
															}
														}
													}
													v205 = if any(&v112) { 4294967292u32 } else { v114 };
													v53 = v205;
													break 'b6;
												} else {
													break 'b40;
												}
											} else {
												break 'b40;
											}
										} else {
											break 'b40;
										}
									}
									if v116 {
										v214 = if any(&v112) { v113.checked_rem(8u32).unwrap_or(0) } else { v114 };
										v53 = v214;
										break 'b6;
									} else {
										v53 = v114;
										break 'b6;
									}
								} else {
									v53 = v114;
									break 'b6;
								}
							}
						}
					}
					v134 = if any(&v112) { 4294967295u32 } else { v114 };
					v53 = v134;
					break 'b6;
				} else {
					v53 = v114;
					break 'b6;
				}
			}
		}
	}
	return v53;
}

/// `layer_part_rows`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if74762012ff6997a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u64) {
	let mut v1: R<2>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	v1 = k;
	v14 = fla((fp as u64).wrapping_add(2816), 8);
	zrob((fp as u64).wrapping_add(2816), &v1, 8);
	v16 = add64(a0, splat64(44u64 as u64));
	v17 = lda_u32(v16, v1);
	stj_u32(v1, v17, |j| (((fp as u64).wrapping_add(2816)).wrapping_add(j as u64 * 8)) as *mut u8);
	v19 = fla((fp as u64).wrapping_add(2820), 8);
	v20 = add64(a0, splat64(48u64 as u64));
	v21 = lda_u32(v20, v1);
	stj_u32(v1, v21, |j| (((fp as u64).wrapping_add(2820)).wrapping_add(j as u64 * 8)) as *mut u8);
	v24 = lda_u32(add64(a0, splat64(60u64 as u64)), v1);
	v25 = ceq_r(v24, splat(4294967295u32 as u32));
	v26 = v25;
	v27 = bic_r(v1, v26);
	v29 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v27), R([vdupq_n_u32(0); 2]));
	v31 = orr_r(v25, v29);
	v32 = and_r(v1, v31);
	v33 = fla((fp as u64).wrapping_add(4096), 8);
	v34 = add64(splat64(a2 as u64), v33);
	cpyb((fp as u64).wrapping_add(4096).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(2816), &v32, 8);
	v36 = bic_r(v1, v32);
	v37 = any(&v36);
	if v37 {
		'b5: {
			v39 = i58ccd01620835eba(cx, fp.wrapping_add(4608), v36, a0, a1);
			v41 = ceq_r(v39, splat(4294967295u32 as u32));
			v42 = and_r(v36, v41);
			v43 = any(&v42);
			if v43 {
				v46 = ld_u32(((fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				stj_u32(v42, v46, |j| (((fp as u64).wrapping_add(2820)).wrapping_add(j as u64 * 8)) as *mut u8);
				cpyb((fp as u64).wrapping_add(4096).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(2816), &v42, 8);
				v49 = orr_r(v32, v42);
				v52 = v49;
				break 'b5;
			} else {
				v52 = v32;
				break 'b5;
			}
		}
		v53 = bic_r(v36, v52);
		v54 = any(&v53);
		if v54 {
			v56 = lda_u32(v16, v53);
			v57 = cat_w(v56, R([vdupq_n_u32(0); 2]));
			v58 = add64(a0, splat64(8u64 as u64));
			v59 = lda_u64(v58, v53);
			v60 = ifba5b53509c3280e(cx, fp.wrapping_add(6144), v53, v59, 0u32, v39, splat(4u32 as u32), 0u64);
			v64 = add64(v57, cat_w((lo::<2, 4>(v60)), R([vdupq_n_u32(0); 2])));
			v65 = lda_u64(v58, v53);
			v66 = ifba5b53509c3280e(cx, fp.wrapping_add(6144), v53, v65, 0u32, v39, splat(2u32 as u32), 0u64);
			v70 = add64(v64, cat_w((lo::<2, 4>(v66)), R([vdupq_n_u32(0); 2])));
			v71 = lda_u32(v20, v53);
			v74 = lt64(cat_w(v71, R([vdupq_n_u32(0); 2])), v64);
			v75 = and_r(v53, v74);
			v76 = lda_u32(v20, v75);
			v78 = bsl_w(v75, cat_w(v76, R([vdupq_n_u32(0); 2])), v64);
			v79 = lda_u32(v20, v53);
			v82 = lt64(cat_w(v79, R([vdupq_n_u32(0); 2])), v70);
			v83 = and_r(v53, v82);
			v84 = lda_u32(v20, v83);
			v86 = bsl_w(v83, cat_w(v84, R([vdupq_n_u32(0); 2])), v70);
			stj_u32(v53, (lo::<2, 4>(v78)), |j| (((fp as u64).wrapping_add(2816)).wrapping_add(j as u64 * 8)) as *mut u8);
			stj_u32(v53, (lo::<2, 4>(v86)), |j| (((fp as u64).wrapping_add(2820)).wrapping_add(j as u64 * 8)) as *mut u8);
			cpyb((fp as u64).wrapping_add(4096).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(2816), &v53, 8);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `drop_parts_clear_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if763e28fae80c802(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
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
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v125: u32;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v8, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = ia215259217eebe44(cx, fp.wrapping_add(20480), v8, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v8, v60);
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
				'b12: {
					v107 = (((v71.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					if ((((v107.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v114 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v115 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v103, v53, v114);
						v117 = (((v115.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v118 = 320u32.wrapping_add(v117);
						v120 = (((v115.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v122 = v118.wrapping_sub(v120).checked_div(4u32).unwrap_or(0);
						v125 = v122;
						break 'b12;
					} else {
						v125 = 0u32;
						break 'b12;
					}
				}
				v127 = clt_r(v94, splat(v125 as u32));
				v128 = and_r(v103, v127);
				v129 = any(&v128);
				if v129 {
					v131 = v68.wrapping_add(8u64);
					v132 = (((v131 as u64)) as *const u32).read_unaligned();
					v133 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v128, v53, v132);
					v134 = (((v131 as u64)) as *const u32).read_unaligned();
					v135 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v128, v53, v134);
					v137 = (((v135.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = add_r(splat(v137 as u32), mul_r(splat(4u32 as u32), v94));
					stg_u32_o((0u64.wrapping_add((v133 as u64))) as *mut u8, v139, 1, v128, splat(0u32 as u32));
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

/// `probe_cmp_at`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if76e00b3fb1e73fa(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u32;
	let mut v15: u32;
	let mut v16: R<2>;
	v0 = k;
	v7 = a0.wrapping_add(184u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
	v15 = (((v8.wrapping_add(((v10.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v16 = i2cb47c007693320f(cx, fp.wrapping_add(1536), v0, a0, v7, v15, a2);
	return v16;
}

/// `ch_binds_var`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if776bd3d55b763bb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: i64, a3: i64, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v17: bool;
	let mut v19: u32;
	let mut v20: R<4>;
	let mut v22: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v60: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	'b5: {
		v2 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v19 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v20 = i99e1724416cc1857(cx, fp.wrapping_add(9728), v2, a0, v19, a4, 4u32);
		v22 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
		v25 = eq64(v20, splat64(((v22 as i64)) as u64));
		v26 = and_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i99e1724416cc1857(cx, fp.wrapping_add(17408), v26, a0, v19, a4, 2u32);
				v30 = i99e1724416cc1857(cx, fp.wrapping_add(17408), v26, a0, v19, a4, 3u32);
				v32 = i996fd6975afa2d7c(cx, fp.wrapping_add(9728), v26, a0, a2, a3, v29, v30, (((-1i64 as i32) as i64)));
				v33 = cne_r(v32, splat(4294967295u32 as u32));
				v34 = v33;
				v35 = and_r(v26, v34);
				v36 = any(&v35);
				if v36 {
					v44 = cat_w(v32, R([vdupq_n_u32(0); 2]));
					v45 = fla((fp as u64).wrapping_add(8448), 8);
					v46 = ibdb0f2399798f81b(cx, fp.wrapping_add(9728), v35, splat64(a0 as u64), splat64(a2 as u64), v44, v45);
					v48 = bsl_r(v35, ceq_r(v46, splat(1u32 as u32)), v33);
					v51 = v48;
					break 'b6;
				} else {
					v51 = v33;
					break 'b6;
				}
			}
			v52 = v51;
			v53 = and_r(v26, v52);
			v54 = fla((fp as u64).wrapping_add(8448), 8);
			v55 = ld64n((fp as u64).wrapping_add(8448) as u64);
			v57 = and_r(v51, eq64(v55, a5));
			(v39, v40) = (v26, v57);
			break 'b5;
		} else {
			(v39, v40) = (v11, splat(if v17 { u32::MAX } else { 0 }));
			break 'b5;
		}
	}
	'b11: {
		v41 = bic_r(v2, v39);
		v42 = any(&v41);
		if v42 {
			'b12: {
				v60 = (((a1.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
				v62 = eq64(v20, splat64(((v60 as i64)) as u64));
				v63 = v62;
				v64 = and_r(v41, v63);
				v65 = any(&v64);
				if v65 {
					v70 = i5025287393a7feb9(cx, fp.wrapping_add(9728), v64, a0, a1, a2, a3, a4, a5);
					v71 = bsl_r(v64, v70, v62);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v62;
					break 'b12;
				}
			}
			v75 = bsl_r(v41, v74, v40);
			v68 = v75;
			break 'b11;
		} else {
			v68 = v40;
			break 'b11;
		}
	}
	return v68;
}

/// `house_hash_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if7854f34da3b32ea(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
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
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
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
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = ia6b887c55e73efbf(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `rr_text`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if7a9f5b176f5aaf8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u64) {
	let mut v1: R<2>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	v1 = k;
	v7 = fla((fp as u64).wrapping_add(512), 24);
	zrob((fp as u64).wrapping_add(512), &v1, 24);
	v9 = lda_u64(a0, v1);
	stj_u64(v1, v9, |j| (((fp as u64).wrapping_add(512)).wrapping_add(j as u64 * 24)) as *mut u8);
	v11 = fla((fp as u64).wrapping_add(520), 24);
	v12 = add64(a0, splat64(8u64 as u64));
	v13 = lda_u64(v12, v1);
	v14 = add64(a0, splat64(40u64 as u64));
	v15 = lda_u64(v12, v1);
	v16 = i816ba1c96a7d1ee4(cx, fp.wrapping_add(2560), v1, v13, v14, v15, a1);
	stj_u32(v1, v16, |j| (((fp as u64).wrapping_add(520)).wrapping_add(j as u64 * 24)) as *mut u8);
	v18 = fla((fp as u64).wrapping_add(524), 24);
	v19 = lda_u64(v12, v1);
	v20 = lda_u64(v12, v1);
	v21 = i91b0862719a8d221(cx, fp.wrapping_add(2560), v1, v19, v14, v20, a1);
	stj_u32(v1, v21, |j| (((fp as u64).wrapping_add(524)).wrapping_add(j as u64 * 24)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(528), 24);
	stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(528)).wrapping_add(j as u64 * 24)) as *mut u8);
	v25 = fla((fp as u64).wrapping_add(1536), 24);
	cpyb((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `wave_head_groups_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if7adf7c8875a033b(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i47954778b055359c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

