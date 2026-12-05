//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_source_count_items`'s chunk of every lane.
pub(super) unsafe fn i667b299caee47e96(cx: Cx) {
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
	if13b770f10df7930(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `src_place_pass`, called.
pub(super) unsafe fn i667f908840230d3d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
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
	v27 = ic9b97b68efa5daa9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

/// `ranged_get`, called.
pub(super) unsafe fn i66889ab5df018d49(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v19: i64;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v29: i64;
	let mut v31: R<2>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v43: i64;
	let mut v45: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v80: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v94: R<4>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v19 = 0i64;
		v21 = (l64(a0)[first(&v8) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v8, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v29 = (((8u32 & ((!3u32)))) as i64);
				v31 = lda_u32(add64(a0, splat64(8u64 as u64)), v8);
				v37 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v29 as u64), mul64(sx64(v31), splat64((4i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
				v40 = add64(v37, cat_w(mul_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
				v43 = (((16u32 & ((!7u32)))) as i64);
				v45 = lda_u32(add64(v40, splat64(16u64 as u64)), v8);
				v51 = add64(v40, cat_w((lo::<2, 4>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
				v52 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v53 = and_r(a1, splat(4095u32 as u32));
				v55 = lda_u32(add64(v40, splat64(8u64 as u64)), v8);
				v57 = ceq_r(v55, splat(1u32 as u32));
				v58 = and_r(v8, v57);
				v59 = any(&v58);
				if v59 {
					v68 = i7b9352c16036c091(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v58, add64(v51, cat_w(mul_r(v52, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
					(v71, v72) = (v58, v68);
					break 'b6;
				} else {
					(v71, v72) = (v12, splat64(v19 as u64));
					break 'b6;
				}
			}
			v73 = bic_r(v8, v71);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(2u32 as u32), v52);
				v80 = i7b9352c16036c091(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(v76, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
				v85 = i7b9352c16036c091(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(add_r(v76, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
				v86 = v80;
				v88 = lda_u32(add64(v40, splat64(4u64 as u64)), v73);
				v90 = shlv64(v86, and_r(lo::<2, 4>(cat_w(v88, R([vdupq_n_u32(0); 2]))), splat(63)));
				v94 = bsl_w(v73, orr_r(v90, v85), v72);
				v63 = v94;
				break 'b5;
			} else {
				v63 = v72;
				break 'b5;
			}
		} else {
			v61 = i888cd11779340c9e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v21, a1, a2);
			v63 = v61;
			break 'b5;
		}
	}
	return v63;
}

/// `delta_batch_in`'s chunk of every lane.
pub(super) unsafe fn i66fbf38f0a95d0bd(cx: Cx) {
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<2>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i0586aa4f98b03d5d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

/// `wave_gate_lowest_inner`, called.
pub(super) unsafe fn i67202110bf354f63(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v72: R<2>;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v100: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v101: R<2>;
	let mut v104: u32;
	let mut v105: u64;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: u64;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	v5 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v67 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v68 = a4.wrapping_add(v67);
			v69 = a5.wrapping_add(v67);
			v72 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v77 = (((v68.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v78 = cge_r(v72, splat(v77 as u32));
			v79 = v78;
			v80 = bic_r(v5, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v84 = (((v69.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v85 = (v84 != 0u32);
					if v85 {
						v100 = splat(if v85 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v96 = (((v69.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v98 = bsl_r(v80, splat(if ((v96 != 0u32)) { u32::MAX } else { 0 }), splat(if v85 { u32::MAX } else { 0 }));
						v100 = v98;
						break 'b8;
					}
				}
				v101 = bsl_r(v80, v100, v78);
				v88 = v101;
				break 'b7;
			} else {
				v88 = v78;
				break 'b7;
			}
		}
		v89 = v88;
		v90 = and_r(v5, v89);
		v91 = bic_r(v5, v90);
		v92 = any(&v91);
		if v92 {
			v104 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v105 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v91, v47, v104);
			v106 = mul_r(splat(8u32 as u32), v72);
			v109 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v106, splat(5u32 as u32))));
			v112 = ld_u32((0u64.wrapping_add((v105 as u64))) as *const u8, ix_on(v91, v109), 1);
			v114 = ceq_r(v112, splat(1u32 as u32));
			v115 = and_r(v91, v114);
			v116 = any(&v115);
			if v116 {
				v119 = v105.wrapping_add(372u64);
				v122 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v106, splat(4u32 as u32))));
				v125 = ld_u32((0u64.wrapping_add((v105 as u64))) as *const u8, ix_on(v115, v122), 1);
				{ let b = bits(&v115); let xs = words2(sub_r(splat(4294967295u32 as u32), v125)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v119 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f17_cell`, called.
pub(super) unsafe fn i6742f808a9883b62(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: u32, a6: u32, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	'b4: {
		v0 = k;
		v12 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v19)) as u32), a4), 1u32);
		v24 = lo::<2, 4>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v12 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words2(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words2(a7)[first(&v43) & 7] as u32);
					v45 = ic4fce85fa540715a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, a0, a1, a2, a6, v44);
					v46 = bsl_r(v43, splat(v45 as u32), v36);
					v47 = bic_r(v34, v43);
					(v34, v35, v36) = (v47, v43, v46);
					continue 'l3;
				} else {
					v49 = bsl_r(v27, v36, v24);
					v32 = v49;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `rl_col`, called.
pub(super) unsafe fn i67798bdb3580b62f(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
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

/// `probe_open`, called.
pub(super) unsafe fn i67bd1347ec98b0aa(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v13: R<2>;
	let mut v25: R<2>;
	let mut v30: u32;
	let mut v42: i32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v50: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v64: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v78: u64;
	let mut v79: bool;
	let mut v81: u64;
	let mut v82: u64;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u64;
	let mut v93: u64;
	let mut v101: u64;
	let mut v104: u64;
	let mut v141: u32;
	let mut v144: u32;
	let mut v145: bool;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: bool;
	let mut v160: bool;
	let mut v108: u64;
	let mut v110: u32;
	let mut v112: u64;
	let mut v114: u64;
	let mut v123: u64;
	let mut v124: i64;
	let mut v137: u32;
	let mut v162: u64;
	let mut v163: u64;
	let mut v165: u8;
	let mut v166: u32;
	let mut v168: u64;
	let mut v172: bool;
	let mut v175: bool;
	let mut v147: u32;
	let mut v151: u32;
	let mut v148: u32;
	let mut v149: bool;
	let mut v152: u32;
	let mut v179: u32;
	let mut v180: bool;
	let mut v210: R<2>;
	let mut v211: u32;
	let mut v212: u32;
	let mut v213: R<2>;
	let mut v214: u32;
	let mut v215: u32;
	let mut v216: i32;
	let mut v217: u32;
	let mut v218: u32;
	let mut v221: R<2>;
	let mut v183: u64;
	let mut v184: u32;
	let mut v185: bool;
	let mut v188: bool;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v227: u32;
	let mut v252: u32;
	let mut v190: u64;
	let mut v191: u64;
	let mut v194: u8;
	let mut v195: u32;
	let mut v197: u64;
	let mut v203: bool;
	let mut v206: bool;
	let mut v231: u64;
	let mut v232: u64;
	let mut v253: bool;
	let mut v236: u64;
	let mut v237: u32;
	let mut v290: u64;
	let mut v292: u64;
	let mut v293: bool;
	let mut v280: R<2>;
	let mut v281: u32;
	let mut v282: u32;
	let mut v283: u32;
	let mut v284: i32;
	let mut v285: u32;
	let mut v286: u32;
	let mut v490: u32;
	let mut v491: u32;
	let mut v241: u64;
	let mut v243: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v296: u32;
	let mut v303: u32;
	let mut v298: u64;
	let mut v300: u32;
	let mut v301: u32;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v501: u32;
	let mut v255: u64;
	let mut v256: i64;
	let mut v257: u64;
	let mut v259: u64;
	let mut v263: u64;
	let mut v265: i64;
	let mut v266: u64;
	let mut v272: u32;
	let mut v274: u64;
	let mut v275: u32;
	let mut v277: R<2>;
	let mut v304: u32;
	let mut v470: u32;
	let mut v494: u32;
	let mut v495: u32;
	let mut v473: bool;
	let mut v497: u32;
	let mut v498: i32;
	let mut v306: R<2>;
	let mut v307: u32;
	let mut v308: i32;
	let mut v309: u32;
	let mut v310: u32;
	let mut v311: R<2>;
	let mut v476: u32;
	let mut v478: bool;
	let mut v481: bool;
	let mut v512: u32;
	let mut v515: u32;
	let mut v516: u32;
	let mut v312: u64;
	let mut v314: u32;
	let mut v316: u32;
	let mut v317: bool;
	let mut v324: bool;
	let mut v326: bool;
	let mut v332: u32;
	let mut v334: bool;
	let mut v337: bool;
	let mut v341: u32;
	let mut v343: bool;
	let mut v346: bool;
	let mut v339: i32;
	let mut v328: i32;
	let mut v348: i32;
	let mut v329: bool;
	let mut v330: bool;
	let mut v381: u32;
	let mut v382: bool;
	let mut v375: bool;
	let mut v376: u32;
	let mut v377: u32;
	let mut v385: bool;
	let mut v388: bool;
	let mut v378: R<2>;
	let mut v410: R<2>;
	let mut v408: bool;
	let mut v350: R<2>;
	let mut v351: u32;
	let mut v352: u32;
	let mut v353: u32;
	let mut v354: bool;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v355: u64;
	let mut v359: u16;
	let mut v361: u32;
	let mut v363: u64;
	let mut v369: u32;
	let mut v371: bool;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v461: u32;
	let mut v418: R<2>;
	let mut v393: u32;
	let mut v396: u32;
	let mut v397: bool;
	let mut v445: u32;
	let mut v430: u64;
	let mut v400: bool;
	let mut v403: bool;
	let mut v423: u64;
	let mut v424: u32;
	let mut v431: u64;
	let mut v432: u64;
	let mut v439: u32;
	let mut v443: R<2>;
	let mut v425: u64;
	let mut v426: i64;
	let mut v428: u64;
	let mut v451: u32;
	let mut v454: u32;
	v13 = k;
	v25 = R([vdupq_n_u32(0); 2]);
	v30 = 0u32;
	v42 = 0i32;
	v44 = (cx.fp as u64).wrapping_add(512);
	v45 = (cx.fp as u64).wrapping_add(3072);
	i71ddea7bf67dc3de(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
	v47 = (cx.fp as u64).wrapping_add(17408);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 80);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 80);
	v50 = a0.wrapping_add(184u64);
	core::ptr::copy((v44 as u64) as *const u8, (v50 as u64) as *mut u8, 80);
	(((a0.wrapping_add(308u64) as u64)) as *mut u32).write_unaligned(a1);
	v54 = a0.wrapping_add(312u64);
	v55 = (cx.fp as u64).wrapping_add(564);
	v56 = (((v55 as u64)) as *const u32).read_unaligned();
	(((v54 as u64)) as *mut u32).write_unaligned(v56);
	v58 = a0.wrapping_add(324u64);
	v59 = (cx.fp as u64).wrapping_add(556);
	v60 = (((v59 as u64)) as *const u32).read_unaligned();
	(((v58 as u64)) as *mut u32).write_unaligned(v60);
	v62 = a0.wrapping_add(328u64);
	v63 = (cx.fp as u64).wrapping_add(560);
	v64 = (((v63 as u64)) as *const u32).read_unaligned();
	(((v62 as u64)) as *mut u32).write_unaligned(v64);
	v66 = a0.wrapping_add(316u64);
	(((v66 as u64)) as *mut u32).write_unaligned(2u32);
	v68 = (((v63 as u64)) as *const u32).read_unaligned();
	v69 = (((v59 as u64)) as *const u32).read_unaligned();
	if ((v68 == v69)) {
		return ;
	} else {
		v73 = a0.wrapping_add(300u64);
		v74 = (((v73 as u64)) as *const u32).read_unaligned();
		if ((v74 == 0u32)) {
			return ;
		} else {
			v78 = (cx.fp as u64).wrapping_add(576);
			v79 = ((((v78 as u64)) as *const u8).read_unaligned() != 0);
			if v79 {
				'b11: {
					v81 = a0.wrapping_add(280u64);
					v82 = (((v81 as u64)) as *const u64).read_unaligned();
					if ((((((v82.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
						v92 = (((v44 as u64)) as *const u64).read_unaligned();
						v93 = (((v81 as u64)) as *const u64).read_unaligned();
						v101 = (((v92.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(((((v93.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64))) as u64)) as *const u64).read_unaligned();
						v104 = v101;
						break 'b11;
					} else {
						v104 = 0u64;
						break 'b11;
					}
				}
				if ((v104 == 0u64)) {
					return ;
				} else {
					v108 = (((v44 as u64)) as *const u64).read_unaligned();
					v110 = (((v108.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
					(((v66 as u64)) as *mut u32).write_unaligned(3u32);
					v112 = a0.wrapping_add(344u64);
					v114 = (((v104 as u64)) as u64);
					(((v112 as u64)) as *mut u64).write_unaligned(v114.wrapping_add(4u64.wrapping_mul((((v110 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64));
					v123 = (((v44 as u64)) as *const u64).read_unaligned();
					v124 = ib977e51696da9d32(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, 0u32);
					v137 = (((v123.wrapping_add(((v104.wrapping_add(((4u32.wrapping_mul(((((((((((((v124 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v110))) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
					(((v58 as u64)) as *mut u32).write_unaligned(v137);
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
					return ;
				}
			} else {
				v88 = iaba30877bd05bbfe(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
				v89 = (words2(v88)[first(&v13) & 7] != 0);
				if ((!v89)) {
					v141 = (((v58 as u64)) as *const u32).read_unaligned();
					(((v62 as u64)) as *mut u32).write_unaligned(v141);
					return ;
				} else {
					'b16: {
						v144 = (((v73 as u64)) as *const u32).read_unaligned();
						v145 = (0u32 < v144);
						if v145 {
							v155 = (cx.fp as u64).wrapping_add(568);
							v156 = (((v155 as u64)) as *const u32).read_unaligned();
							v157 = (0u32 < v156);
							v160 = v157;
							break 'b16;
						} else {
							v160 = v145;
							break 'b16;
						}
					}
					'b19: {
						if v160 {
							v162 = (cx.fp as u64).wrapping_add(536);
							v163 = (((v162 as u64)) as *const u64).read_unaligned();
							v165 = (((v163.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
							v166 = (v165 as u32);
							v168 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
							v172 = (v166 == ((((v168.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
							v175 = v172;
							break 'b19;
						} else {
							v175 = v160;
							break 'b19;
						}
					}
					'b23: {
						if v175 {
							v147 = 0u32;
							'l22: loop {
								v148 = v147.wrapping_add(1u32);
								v149 = any(&v13);
								if v149 {
									'b32: {
										v179 = (((v73 as u64)) as *const u32).read_unaligned();
										v180 = (v148 < v179);
										if v180 {
											v183 = (cx.fp as u64).wrapping_add(568);
											v184 = (((v183 as u64)) as *const u32).read_unaligned();
											v185 = (v148 < v184);
											v188 = v185;
											break 'b32;
										} else {
											v188 = v180;
											break 'b32;
										}
									}
									'b44: {
										if v188 {
											v190 = (cx.fp as u64).wrapping_add(536);
											v191 = (((v190 as u64)) as *const u64).read_unaligned();
											v194 = (((v191.wrapping_add(((v148 as u64))) as u64)) as *const u8).read_unaligned();
											v195 = (v194 as u32);
											v197 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v203 = (v195 == ((((v197.wrapping_shr(((4u32.wrapping_mul(v148) as u64)) as u32) as u32)) & 15u32)));
											v206 = v203;
											break 'b44;
										} else {
											v206 = v188;
											break 'b44;
										}
									}
									if v206 {
										v147 = v148;
										continue 'l22;
									} else {
										v151 = v148;
										break 'b23;
									}
								} else {
									v151 = v148;
									break 'b23;
								}
							}
						} else {
							v151 = 0u32;
							break 'b23;
						}
					}
					'b31: {
						v152 = (((v73 as u64)) as *const u32).read_unaligned();
						if ((v151 < v152)) {
							(v210, v211, v212, v213, v214, v215, v216, v217, v218) = (v13, 0u32, v30, v25, v30, v30, v42, v30, v30);
							'l30: loop {
								'b57: {
									'b41: {
										if ((v211 == 1u32)) {
											v227 = (((base_on(&v210, (v73 as u64)) as u64)) as *const u32).read_unaligned();
											if ((v227 == 1u32)) {
												v231 = (cx.fp as u64).wrapping_add(544);
												v232 = (((base_on(&v210, (v231 as u64)) as u64)) as *const u64).read_unaligned();
												if ((v232 != 0u64)) {
													v236 = (cx.fp as u64).wrapping_add(552);
													v237 = (((base_on(&v210, (v236 as u64)) as u64)) as *const u32).read_unaligned();
													if ((v237 != 2u32)) {
														v241 = (((base_on(&v210, (v231 as u64)) as u64)) as *const u64).read_unaligned();
														v243 = (((base_on(&v210, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
														v247 = if any(&v210) { ((((v243.wrapping_shr(0u64 as u32) as u32)) & 15u32)) } else { v212 };
														v248 = i3bd7f6e6b3500b71(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v210, v241, v247);
														if ((v248 != 0u64)) {
															v255 = (cx.fp as u64).wrapping_add(6400);
															v256 = ib977e51696da9d32(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v210, a0, 0u32);
															v257 = (cx.fp as u64).wrapping_add(6656);
															ibef632d724447238(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v210, v248, v256);
															v259 = (cx.fp as u64).wrapping_add(10240);
															if any(&v210) { core::ptr::copy((v259 as u64) as *const u8, (v257 as u64) as *mut u8, 8); }
															if any(&v210) { core::ptr::copy((v257 as u64) as *const u8, (v255 as u64) as *mut u8, 8); }
															if any(&v210) { (((v66 as u64)) as *mut u32).write_unaligned(5u32); }
															v263 = a0.wrapping_add(336u64);
															v265 = (v248.wrapping_add(136u64) as i64);
															v266 = (((base_on(&v210, (v231 as u64)) as u64)) as *const u64).read_unaligned();
															if any(&v210) { (((v263 as u64)) as *mut u32).write_unaligned(((v265.wrapping_sub(((v266 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32))); }
															v272 = (((base_on(&v210, (v255 as u64)) as u64)) as *const u32).read_unaligned();
															if any(&v210) { (((v58 as u64)) as *mut u32).write_unaligned(v272); }
															v274 = (cx.fp as u64).wrapping_add(6404);
															v275 = (((base_on(&v210, (v274 as u64)) as u64)) as *const u32).read_unaligned();
															if any(&v210) { (((v62 as u64)) as *mut u32).write_unaligned(v275); }
															v277 = orr_r(v213, v210);
															(v280, v281, v282, v283, v284, v285, v286) = (v277, v247, v214, v215, v216, v217, v218);
															break 'b57;
														} else {
															v252 = v247;
															break 'b41;
														}
													} else {
														v252 = v212;
														break 'b41;
													}
												} else {
													v252 = v212;
													break 'b41;
												}
											} else {
												v252 = v212;
												break 'b41;
											}
										} else {
											v252 = v212;
											break 'b41;
										}
									}
									v253 = any(&v210);
									if v253 {
										'b62: {
											v290 = (cx.fp as u64).wrapping_add(8704);
											core::ptr::copy((v44 as u64) as *const u8, (v290 as u64) as *mut u8, 80);
											v292 = (cx.fp as u64).wrapping_add(8768);
											v293 = ((((v292 as u64)) as *const u8).read_unaligned() != 0);
											if v293 {
												v296 = if any(&v210) { 0u32 } else { v214 };
												v303 = v296;
												break 'b62;
											} else {
												v298 = (((v290 as u64)) as *const u64).read_unaligned();
												v300 = (((v298.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
												v301 = if any(&v210) { v300 } else { v214 };
												v303 = v301;
												break 'b62;
											}
										}
										v304 = if any(&v210) { v303 } else { v215 };
										if v253 {
											if ((0u32 < v304)) {
												(v306, v307, v308, v309, v310, v311) = (v210, 0u32, v216, v217, v218, v213);
												'l79: loop {
													'b96: {
														v312 = ife144802480c39d8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v306, v44, v307);
														v314 = (((base_on(&v306, (v312.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
														v316 = (((base_on(&v306, (v312.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
														v317 = (v211 == 0u32);
														if v317 {
															'b94: {
																v324 = (v316 == 2u32);
																if v324 {
																	v332 = (((base_on(&v306, (v73 as u64)) as u64)) as *const u32).read_unaligned();
																	v334 = if any(&v306) { ((v314 >= v332)) } else { v324 };
																	v337 = v334;
																	break 'b94;
																} else {
																	v337 = v324;
																	break 'b94;
																}
															}
															v339 = if any(&v306) { ((v337 as i32)) } else { v308 };
															v328 = v339;
															break 'b96;
														} else {
															'b95: {
																v326 = (v316 == 0u32);
																if v326 {
																	v341 = (((base_on(&v306, (v73 as u64)) as u64)) as *const u32).read_unaligned();
																	v343 = if any(&v306) { ((v314 == v341)) } else { v326 };
																	v346 = v343;
																	break 'b95;
																} else {
																	v346 = v326;
																	break 'b95;
																}
															}
															v348 = if any(&v306) { ((v346 as i32)) } else { v308 };
															v328 = v348;
															break 'b96;
														}
													}
													'b101: {
														v329 = (v328 != 0);
														v330 = any(&v306);
														if v330 {
															'b102: {
																v381 = (((v73 as u64)) as *const u32).read_unaligned();
																v382 = (0u32 < v381);
																if v382 {
																	v385 = if any(&v306) { v329 } else { v382 };
																	v388 = v385;
																	break 'b102;
																} else {
																	v388 = v382;
																	break 'b102;
																}
															}
															if v388 {
																(v350, v351, v352, v353, v354) = (v306, 0u32, v309, v310, v329);
																'l110: loop {
																	v355 = v312.wrapping_add(8u64);
																	v359 = (((base_on(&v350, (v355.wrapping_add(((2u32.wrapping_mul(v351) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
																	v361 = if any(&v350) { ((v359 as u32)) } else { v352 };
																	v363 = (((base_on(&v350, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v369 = if any(&v350) { ((((v363.wrapping_shr(((4u32.wrapping_mul(v351) as u64)) as u32) as u32)) & 15u32)) } else { v353 };
																	v371 = if any(&v350) { ((v361 == v369)) } else { v354 };
																	v372 = bic_r(v350, v311);
																	v373 = any(&v372);
																	if v373 {
																		v393 = if any(&v372) { v351.wrapping_add(1u32) } else { v351 };
																		if v373 {
																			'b132: {
																				v396 = (((v73 as u64)) as *const u32).read_unaligned();
																				v397 = (v393 < v396);
																				if v397 {
																					v400 = if any(&v372) { v371 } else { v397 };
																					v403 = v400;
																					break 'b132;
																				} else {
																					v403 = v397;
																					break 'b132;
																				}
																			}
																			if v403 {
																				(v350, v351, v352, v353, v354) = (v372, v393, v361, v369, v371);
																				continue 'l110;
																			} else {
																				(v375, v376, v377) = (v371, v361, v369);
																				break 'b101;
																			}
																		} else {
																			(v375, v376, v377) = (v371, v361, v369);
																			break 'b101;
																		}
																	} else {
																		(v375, v376, v377) = (v371, v361, v369);
																		break 'b101;
																	}
																}
															} else {
																(v375, v376, v377) = (v329, v309, v310);
																break 'b101;
															}
														} else {
															(v375, v376, v377) = (v329, v309, v310);
															break 'b101;
														}
													}
													'b107: {
														v378 = bic_r(v306, v311);
														if ((!v375)) {
															v410 = v311;
															break 'b107;
														} else {
															v408 = any(&v378);
															if v408 {
																if v317 {
																	(((v66 as u64)) as *mut u32).write_unaligned(4u32);
																	ifc1a5441b8757218(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v378, a0, v312);
																	v418 = orr_r(v311, v378);
																	v410 = v418;
																	break 'b107;
																} else {
																	if v408 {
																		'b131: {
																			if v408 {
																				v445 = (((v73 as u64)) as *const u32).read_unaligned();
																				if ((0u32 < v445)) {
																					(v423, v424) = (2611923443488327891u64, 0u32);
																					'l133: loop {
																						v425 = (((v44 as u64)) as *const u64).read_unaligned();
																						v426 = ib977e51696da9d32(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v378, a0, v424);
																						v428 = i951695fbf460dc20(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v378, v425, 0u32, v423, ((v426 as u64)));
																						if v408 {
																							v451 = v424.wrapping_add(1u32);
																							if v408 {
																								v454 = (((v73 as u64)) as *const u32).read_unaligned();
																								if ((v451 < v454)) {
																									(v423, v424) = (v428, v451);
																									continue 'l133;
																								} else {
																									v430 = v428;
																									break 'b131;
																								}
																							} else {
																								v430 = v428;
																								break 'b131;
																							}
																						} else {
																							v430 = v428;
																							break 'b131;
																						}
																					}
																				} else {
																					v430 = 2611923443488327891u64;
																					break 'b131;
																				}
																			} else {
																				v430 = 2611923443488327891u64;
																				break 'b131;
																			}
																		}
																		v431 = (((v44 as u64)) as *const u64).read_unaligned();
																		v432 = i0a1549e7ad2c7a97(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v378, v431, 0u32, v307, v430);
																		(((v66 as u64)) as *mut u32).write_unaligned(1u32);
																		(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v307);
																		(((v58 as u64)) as *mut u32).write_unaligned(((v432.wrapping_shr(32u64 as u32) as u32)));
																		v439 = (((v58 as u64)) as *const u32).read_unaligned();
																		(((v62 as u64)) as *mut u32).write_unaligned(v439.wrapping_add(((v432 as u32))));
																		v443 = orr_r(v311, v378);
																		v410 = v443;
																		break 'b107;
																	} else {
																		v410 = v311;
																		break 'b107;
																	}
																}
															} else {
																v410 = v311;
																break 'b107;
															}
														}
													}
													v411 = bic_r(v306, v410);
													v412 = any(&v411);
													if v412 {
														v461 = if any(&v411) { v307.wrapping_add(1u32) } else { v307 };
														if v412 {
															if ((v461 < v304)) {
																(v306, v307, v308, v309, v310, v311) = (v411, v461, v328, v376, v377, v410);
																continue 'l79;
															} else {
																(v280, v281, v282, v283, v284, v285, v286) = (v410, v252, v303, v304, v328, v376, v377);
																break 'b57;
															}
														} else {
															(v280, v281, v282, v283, v284, v285, v286) = (v410, v252, v303, v304, v328, v376, v377);
															break 'b57;
														}
													} else {
														(v280, v281, v282, v283, v284, v285, v286) = (v410, v252, v303, v304, v328, v376, v377);
														break 'b57;
													}
												}
											} else {
												(v280, v281, v282, v283, v284, v285, v286) = (v213, v252, v303, v304, v216, v217, v218);
												break 'b57;
											}
										} else {
											(v280, v281, v282, v283, v284, v285, v286) = (v213, v252, v303, v304, v216, v217, v218);
											break 'b57;
										}
									} else {
										(v280, v281, v282, v283, v284, v285, v286) = (v213, v252, v214, v215, v216, v217, v218);
										break 'b57;
									}
								}
								v287 = bic_r(v210, v280);
								v288 = any(&v287);
								if v288 {
									v470 = if any(&v287) { v211.wrapping_add(1u32) } else { v211 };
									if v288 {
										'b80: {
											v473 = (v470 < 2u32);
											if v473 {
												v476 = (((v73 as u64)) as *const u32).read_unaligned();
												v478 = if any(&v287) { ((v151 < v476)) } else { v473 };
												v481 = v478;
												break 'b80;
											} else {
												v481 = v473;
												break 'b80;
											}
										}
										if v481 {
											(v210, v211, v212, v213, v214, v215, v216, v217, v218) = (v287, v470, v281, v280, v282, v283, v284, v285, v286);
											continue 'l30;
										} else {
											v221 = v280;
											break 'b31;
										}
									} else {
										v221 = v280;
										break 'b31;
									}
								} else {
									v221 = v280;
									break 'b31;
								}
							}
						} else {
							v221 = v25;
							break 'b31;
						}
					}
					v222 = bic_r(v13, v221);
					v223 = any(&v222);
					if v223 {
						if ((v151 == 0u32)) {
							return ;
						} else {
							if v223 {
								'b67: {
									v490 = (((v59 as u64)) as *const u32).read_unaligned();
									v491 = (((v63 as u64)) as *const u32).read_unaligned();
									if v223 {
										if ((v490 < v491)) {
											(v494, v495) = (v490, v491);
											'l72: loop {
												'b81: {
													v497 = v494.wrapping_add(v495).checked_div(2u32).unwrap_or(0);
													v498 = idf9bb1d747cdc572(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v222, a0, v44, v497, v151);
													if ((v498 < (0i64 as i32))) {
														v512 = v497.wrapping_add(1u32);
														(v515, v516) = (v512, v495);
														break 'b81;
													} else {
														(v515, v516) = (v494, v497);
														break 'b81;
													}
												}
												if v223 {
													if ((v515 < v516)) {
														(v494, v495) = (v515, v516);
														continue 'l72;
													} else {
														v501 = v515;
														break 'b67;
													}
												} else {
													v501 = v515;
													break 'b67;
												}
											}
										} else {
											v501 = v490;
											break 'b67;
										}
									} else {
										v501 = v490;
										break 'b67;
									}
								}
								(((v66 as u64)) as *mut u32).write_unaligned(0u32);
								(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v151);
								(((v58 as u64)) as *mut u32).write_unaligned(v501);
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
	}
}

/// `k0_item`, called.
pub(super) unsafe fn i67e38734376a172c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<4>, a5: R<4>) -> R<2> {
	let mut v8: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v72: R<4>;
	let mut v74: u32;
	let mut v77: R<4>;
	let mut v79: u32;
	let mut v82: R<4>;
	let mut v84: u32;
	let mut v87: u32;
	let mut v89: u32;
	let mut v92: R<2>;
	let mut v95: R<2>;
	v8 = k;
	v26 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v27 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v26);
	v28 = (((a2 as u64)) as *const u64).read_unaligned();
	v30 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, ((v28 as u32)));
	v32 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v33 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v32);
	v35 = (((v30.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v36 = (v35 as u32);
	v39 = 400u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_add(1u32)));
	v43 = v27.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v36)) as u64)));
	v44 = (((v43 as u64)) as *const u32).read_unaligned();
	v46 = v39.wrapping_add(32u32.wrapping_mul(v44));
	v47 = mul_r(splat(2u32 as u32), a3);
	v50 = add_r(splat(v46 as u32), mul_r(splat(4u32 as u32), add_r(v47, splat(0u32 as u32))));
	v53 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v8, v50), 1);
	sta_u32(a5, v8, v53);
	v55 = lda_u32(a5, v8);
	v56 = fla((cx.fp as u64).wrapping_add(7936), 168);
	i3720ed8657d796e6(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v30, v33, v55);
	v58 = fla((cx.fp as u64).wrapping_add(25600), 168);
	cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(25600), &v8, 168);
	cpy(l64(a4), at((cx.fp as u64).wrapping_add(7936), iota(0), 168), &v8, 168);
	v61 = add64(a4, splat64(168u64 as u64));
	v62 = lda_u32(a5, v8);
	v66 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v62), splat(0u32 as u32))));
	v69 = ld_u64((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v8, v66), 1);
	sta_u64(v61, v8, v69);
	v72 = add64(a4, splat64(176u64 as u64));
	v74 = (((v27.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
	sta_u64(v72, v8, splat64(((v74 as i64)) as u64));
	v77 = add64(a4, splat64(184u64 as u64));
	v79 = (((v27.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	sta_u64(v77, v8, splat64(((v79 as i64)) as u64));
	v82 = add64(a4, splat64(192u64 as u64));
	v84 = (((v27.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	sta_u64(v82, v8, splat64(((v84 as i64)) as u64));
	v87 = (((v43 as u64)) as *const u32).read_unaligned();
	v89 = v39.wrapping_add(32u32.wrapping_mul(v87));
	v92 = add_r(splat(v89 as u32), mul_r(splat(4u32 as u32), add_r(v47, splat(1u32 as u32))));
	v95 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v8, v92), 1);
	return v95;
}

/// `wv_live`, called.
pub(super) unsafe fn i6825ca1c8113a41c(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v97: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			v25 = cle_r(a1, splat(1u32 as u32));
			v26 = and_r(v2, v25);
			v27 = bic_r(v2, v26);
			v28 = any(&v27);
			if v28 {
				'b10: {
					v35 = ceq_r(a1, splat(2u32 as u32));
					v36 = and_r(v27, v35);
					v37 = any(&v36);
					if v37 {
						'b11: {
							v40 = i624b2e832a4fd0ed(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v36, a0, a2);
							v44 = cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v40, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32));
							v45 = v44;
							v46 = and_r(v36, v45);
							v47 = any(&v46);
							if v47 {
								v55 = i560fb4d4328bcde5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v46, a0, a2);
								v57 = bsl_r(v46, cne_r(v55, splat(4294967295u32 as u32)), v44);
								v60 = v57;
								break 'b11;
							} else {
								v60 = v44;
								break 'b11;
							}
						}
						v61 = bsl_r(v36, v60, splat(if true { u32::MAX } else { 0 }));
						v62 = orr_r(v26, v36);
						(v50, v51) = (v62, v61);
						break 'b10;
					} else {
						(v50, v51) = (v26, splat(if true { u32::MAX } else { 0 }));
						break 'b10;
					}
				}
				v52 = bic_r(v27, v50);
				v53 = any(&v52);
				if v53 {
					'b18: {
						v65 = ceq_r(a1, splat(3u32 as u32));
						v66 = and_r(v52, v65);
						v67 = any(&v66);
						if v67 {
							'b19: {
								v70 = i10d6aa4c40bf5021(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v66, a0, a2);
								v71 = v70;
								v72 = and_r(v66, v71);
								v73 = any(&v72);
								if v73 {
									v81 = i560fb4d4328bcde5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v72, a0, a2);
									v83 = bsl_r(v72, cne_r(v81, splat(4294967295u32 as u32)), v70);
									v86 = v83;
									break 'b19;
								} else {
									v86 = v70;
									break 'b19;
								}
							}
							v87 = bsl_r(v66, v86, v51);
							v88 = orr_r(v50, v66);
							(v76, v77) = (v88, v87);
							break 'b18;
						} else {
							(v76, v77) = (v50, v51);
							break 'b18;
						}
					}
					v78 = bic_r(v52, v76);
					v79 = any(&v78);
					if v79 {
						'b24: {
							v91 = ceq_r(a1, splat(4u32 as u32));
							v92 = and_r(v78, v91);
							v93 = any(&v92);
							if v93 {
								v97 = lda_u64(add64(a0, splat64(16u64 as u64)), v92);
								v102 = lda_u32(add64(v97, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v92);
								v104 = bsl_r(v92, cne_r(v102, splat(0u32 as u32)), v77);
								v105 = orr_r(v76, v92);
								(v108, v109) = (v105, v104);
								break 'b24;
							} else {
								(v108, v109) = (v76, v77);
								break 'b24;
							}
						}
						v110 = bic_r(v78, v108);
						v111 = any(&v110);
						if v111 {
							'b31: {
								v114 = ceq_r(a1, splat(5u32 as u32));
								v115 = and_r(v110, v114);
								v116 = any(&v115);
								if v116 {
									'b32: {
										v119 = fla((cx.fp as u64).wrapping_add(768), 8);
										{ let i = words2(iota(0)); stj_u64(v115, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(768)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v121 = i802b15c80616f8c8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, a0, a2, v119);
										v122 = v121;
										v123 = bic_r(v115, v122);
										v124 = any(&v123);
										if v124 {
											v133 = fla((cx.fp as u64).wrapping_add(1024), 24);
											v134 = i0f687f6c63c44ee6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v123, a0, a2, v133);
											v135 = bsl_r(v123, v134, v121);
											v138 = v135;
											break 'b32;
										} else {
											v138 = v121;
											break 'b32;
										}
									}
									v139 = bsl_r(v115, v138, v109);
									v140 = orr_r(v108, v115);
									(v127, v128) = (v140, v139);
									break 'b31;
								} else {
									(v127, v128) = (v108, v109);
									break 'b31;
								}
							}
							v129 = bic_r(v110, v127);
							v131 = bsl_r(v129, ceq_r(a2, splat(0u32 as u32)), v128);
							v32 = v131;
							break 'b5;
						} else {
							v32 = v109;
							break 'b5;
						}
					} else {
						v32 = v77;
						break 'b5;
					}
				} else {
					v32 = v51;
					break 'b5;
				}
			} else {
				v32 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v30 = ie693ce1c40fdab8a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `wv_xoutputs`, called.
pub(super) unsafe fn i6857734dea82c04a(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v5: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v80: R<4>;
	let mut v84: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v172: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v105: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v148: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	'b3: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v5);
		v32 = lda_u32(add64(v29, cat_w(a2, R([vdupq_n_u32(0); 2]))), v5);
		v33 = ceq_r(v32, splat(1u32 as u32));
		v36 = orr_r(v33, ceq_r(v32, splat(2u32 as u32)));
		v37 = and_r(v5, v36);
		v38 = any(&v37);
		if v38 {
			v40 = i35a8cb4027de19d9(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v37, a0, a2, false, a3, a4);
			(v43, v44) = (v37, v40);
			break 'b3;
		} else {
			(v43, v44) = (v12, splat(v13 as u32));
			break 'b3;
		}
	}
	'b8: {
		v45 = bic_r(v5, v43);
		v46 = any(&v45);
		if v46 {
			'b9: {
				v49 = ceq_r(v32, splat(7u32 as u32));
				v50 = and_r(v45, v49);
				v51 = bic_r(v45, v49);
				v52 = any(&v50);
				if v52 {
					v57 = ic780648efd371beb(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v50, a0, a1, a2);
					v58 = v57;
					v59 = bic_r(v50, v58);
					v60 = bsl_r(v59, splat(0u32 as u32), splat(1u32 as u32));
					v63 = v60;
					break 'b9;
				} else {
					v63 = splat(v13 as u32);
					break 'b9;
				}
			}
			'b14: {
				v64 = any(&v51);
				if v64 {
					'b15: {
						v66 = ceq_r(v32, splat(4u32 as u32));
						v67 = v66;
						v68 = and_r(v51, v67);
						v69 = any(&v68);
						if v69 {
							v80 = lda_u64(v28, v68);
							v84 = lda_u32(add64(v80, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v68);
							v88 = bsl_r(v68, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v84.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32)), v66);
							v91 = v88;
							break 'b15;
						} else {
							v91 = v66;
							break 'b15;
						}
					}
					'b23: {
						v92 = v91;
						v93 = and_r(v51, v92);
						v94 = bic_r(v51, v92);
						v95 = any(&v93);
						if v95 {
							'b24: {
								v97 = i8b886e29f25be086(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v93, a0, a2, 0u32);
								v98 = ceq_r(v97, R([vdupq_n_u32(0); 2]));
								v99 = v98;
								v100 = and_r(v93, v99);
								v101 = any(&v100);
								if v101 {
									v107 = i8b886e29f25be086(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v100, a0, a2, 1u32);
									v109 = bsl_r(v100, ceq_r(v107, R([vdupq_n_u32(0); 2])), v98);
									v112 = v109;
									break 'b24;
								} else {
									v112 = v98;
									break 'b24;
								}
							}
							v113 = v112;
							v114 = bic_r(v93, v113);
							v116 = bsl_r(v93, bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)), v63);
							v104 = v116;
							break 'b23;
						} else {
							v104 = v63;
							break 'b23;
						}
					}
					v105 = any(&v94);
					if v105 {
						'b29: {
							v120 = orr_r(ceq_r(v32, splat(3u32 as u32)), v66);
							v121 = and_r(v94, v120);
							v122 = bic_r(v94, v120);
							v123 = any(&v121);
							if v123 {
								v126 = i35a8cb4027de19d9(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v121, a0, a2, true, splat64(0u64 as u64), splat(0u32 as u32));
								v127 = cgt_r(v126, splat(0u32 as u32));
								v128 = lda_u64(v28, v121);
								v132 = lda_u32(add64(v128, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v121);
								v136 = and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
								v139 = cne_r(and_r(v127, splat(1)), v136);
								v140 = bic_r(v121, v139);
								v142 = bsl_r(v121, bsl_r(v140, splat(0u32 as u32), splat(1u32 as u32)), v104);
								v145 = v142;
								break 'b29;
							} else {
								v145 = v104;
								break 'b29;
							}
						}
						v146 = any(&v122);
						if v146 {
							v148 = lda_u64(v28, v122);
							v152 = lda_u32(add64(v148, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v122);
							v153 = and_r(v152, splat(255u32 as u32));
							v155 = iaf0a31a2db0fec6b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v122, a0, add_r(a2, splat(32u32 as u32)));
							v157 = iaf0a31a2db0fec6b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v122, a0, add_r(a2, splat(48u32 as u32)));
							v158 = i666126ce3a9f4857(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v122, v153, v155, v157);
							v159 = v158;
							v160 = bic_r(v122, v159);
							v162 = bsl_r(v122, bsl_r(v160, splat(0u32 as u32), splat(1u32 as u32)), v145);
							v72 = v162;
							break 'b14;
						} else {
							v72 = v145;
							break 'b14;
						}
					} else {
						v72 = v104;
						break 'b14;
					}
				} else {
					v72 = v63;
					break 'b14;
				}
			}
			'b20: {
				v73 = ceq_r(v72, splat(1u32 as u32));
				v76 = and_r(v73, ne64(a3, splat64(0u64 as u64)));
				v77 = and_r(v45, v76);
				v78 = any(&v77);
				if v78 {
					v166 = lda_u64(add64(a0, splat64(192u64 as u64)), v77);
					v168 = lda_u32(add64(a0, splat64(200u64 as u64)), v77);
					i4eb10e303d3ba2be(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v77, v166, v168, a3, a4, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
					break 'b20;
				} else {
					break 'b20;
				}
			}
			v172 = bsl_r(v45, v72, v44);
			v55 = v172;
			break 'b8;
		} else {
			v55 = v44;
			break 'b8;
		}
	}
	return v55;
}

/// `ukl_ld_window`, called.
pub(super) unsafe fn i68b8f5183f51c510(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v75: R<4>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			if ((a2 == 8u32)) {
				v26 = lda_u64(add64(a0, a1), v1);
				v22 = v26;
				break 'b5;
			} else {
				if ((a2 == 4u32)) {
					v32 = lda_u32(add64(a0, a1), v1);
					v33 = cat_w(v32, R([vdupq_n_u32(0); 2]));
					v22 = v33;
					break 'b5;
				} else {
					if ((a2 == 2u32)) {
						v39 = lda_u16(add64(a0, a1), v1);
						v40 = cat_w(v39, R([vdupq_n_u32(0); 2]));
						v22 = v40;
						break 'b5;
					} else {
						if ((a2 == 1u32)) {
							v46 = lda_u8(add64(a0, a1), v1);
							v47 = cat_w(v46, R([vdupq_n_u32(0); 2]));
							v22 = v47;
							break 'b5;
						} else {
							v50 = add64(a0, a1);
							v54 = lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)));
							v56 = sub64(v50, cat_w(v54, R([vdupq_n_u32(0); 2])));
							v57 = mul_r(v54, splat(8u32 as u32));
							v58 = lda_u64(v56, v1);
							v60 = shrv64(v58, and_r(lo::<2, 4>(cat_w(v57, R([vdupq_n_u32(0); 2]))), splat(63)));
							v61 = cne_r(v57, splat(0u32 as u32));
							v66 = and_r(v61, cgt_r(add_r(v57, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
							v67 = and_r(v1, v66);
							v68 = bic_r(v1, v66);
							v70 = lda_u64(add64(v56, splat64(8u64 as u64)), v67);
							v75 = bsl_w(v68, v60, orr_r(v60, shlv64(v70, and_r(lo::<2, 4>(cat_w(sub_r(splat(64u32 as u32), v57), R([vdupq_n_u32(0); 2]))), splat(63)))));
							v22 = v75;
							break 'b5;
						}
					}
				}
			}
		} else {
			v20 = i91d0881b6bd0657c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2);
			v22 = v20;
			break 'b5;
		}
	}
	return v22;
}

/// `house_header_items_inner`, called.
pub(super) unsafe fn i68bbc31ed226b453(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words2(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_count_items_n`, called.
pub(super) unsafe fn i68cf753b1c0dc09c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u32;
	v1 = k;
	v6 = (cx.fp as u64).wrapping_add(7424);
	v7 = (cx.fp as u64).wrapping_add(14080);
	ib2f535bb41f40f6d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
	v9 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v9 as u64) as *const u8, (v7 as u64) as *mut u8, 208);
	core::ptr::copy((v7 as u64) as *const u8, (v6 as u64) as *mut u8, 208);
	v12 = (cx.fp as u64).wrapping_add(20736);
	v13 = a1.wrapping_add(4u64);
	v14 = (((v13 as u64)) as *const u32).read_unaligned();
	v15 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v14);
	v16 = (cx.fp as u64).wrapping_add(7628);
	v17 = (((v16 as u64)) as *const u32).read_unaligned();
	v18 = (cx.fp as u64).wrapping_add(22784);
	id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v15, v17);
	v20 = (cx.fp as u64).wrapping_add(28672);
	core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
	core::ptr::copy((v18 as u64) as *const u8, (v12 as u64) as *mut u8, 64);
	v23 = (((v13 as u64)) as *const u32).read_unaligned();
	v24 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v23);
	v25 = (cx.fp as u64).wrapping_add(20748);
	v26 = (((v25 as u64)) as *const u32).read_unaligned();
	return v26;
}

/// `delta_batch_out_inner`, called.
pub(super) unsafe fn i68d8a375d76611ca(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v7: R<2>;
	let mut v13: u32;
	let mut v21: bool;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: bool;
	let mut v64: R<2>;
	let mut v60: u32;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: u64;
	let mut v69: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v73: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v82: R<2>;
	let mut v86: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v89: u32;
	let mut v101: u32;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v94: R<2>;
	let mut v108: u32;
	let mut v137: u32;
	let mut v120: u64;
	let mut v125: u32;
	let mut v129: u32;
	v7 = k;
	v13 = 0u32;
	v21 = false;
	v22 = (((a0 as u64)) as *const u32).read_unaligned();
	v24 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v30 = cne_r(a3, splat(0u32 as u32));
	v31 = and_r(v7, v30);
	v32 = bic_r(v7, v31);
	v33 = any(&v32);
	if v33 {
		if v33 {
			if ((0u32 < v22)) {
				(v37, v38, v39, v40) = (0u32, splat(if v21 { u32::MAX } else { 0 }), splat(v13 as u32), splat(v13 as u32));
				'l7: loop {
					'b10: {
						v47 = a1.wrapping_add((((v37.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						v48 = v47.wrapping_add(360u64);
						v49 = (((v48 as u64)) as *const u32).read_unaligned();
						v50 = (v49 != 0u32);
						if v50 {
							v64 = splat(if v50 { u32::MAX } else { 0 });
							break 'b10;
						} else {
							v60 = (((v47.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v62 = bsl_r(v32, splat(if ((v60 != 0u32)) { u32::MAX } else { 0 }), splat(if v50 { u32::MAX } else { 0 }));
							v64 = v62;
							break 'b10;
						}
					}
					'b15: {
						v65 = bsl_r(v32, v64, v38);
						v66 = (words2(v65)[first(&v32) & 7] != 0);
						if v66 {
							v68 = a2.wrapping_add(0u64);
							v69 = (((v68 as u64)) as *const u32).read_unaligned();
							if ((v69 == 0u32)) {
								'b20: {
									v73 = a2.wrapping_add(4u64);
									v74 = v24.wrapping_shl(2u32 as u32);
									v75 = (((v48 as u64)) as *const u32).read_unaligned();
									if ((v75 != 0u32)) {
										v82 = bsl_r(v32, splat(1u32 as u32), v39);
										v86 = v82;
										break 'b20;
									} else {
										v84 = bsl_r(v32, splat(0u32 as u32), v39);
										v86 = v84;
										break 'b20;
									}
								}
								'b29: {
									v87 = orr_r(splat(v74 as u32), v86);
									v89 = (((v47.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
									if ((v89 != 0u32)) {
										v92 = bsl_r(v32, splat(2u32 as u32), v40);
										v96 = v92;
										break 'b29;
									} else {
										v94 = bsl_r(v32, splat(0u32 as u32), v40);
										v96 = v94;
										break 'b29;
									}
								}
								(((v73 as u64)) as *mut u32).write_unaligned((words2(orr_r(v87, v96))[last(&v32)] as u32));
								(((v68 as u64)) as *mut u32).write_unaligned(1u32);
								(v79, v80) = (v86, v96);
								break 'b15;
							} else {
								(v79, v80) = (v39, v40);
								break 'b15;
							}
						} else {
							(v79, v80) = (v39, v40);
							break 'b15;
						}
					}
					'b23: {
						if v33 {
							if ((0u32 < v26)) {
								v101 = 0u32;
								'l26: loop {
									'b34: {
										v108 = (((a2.wrapping_add((((v28.wrapping_add(v37.wrapping_mul(v26)).wrapping_add(v101) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v108 != 4294967295u32)) {
											v120 = a2.wrapping_add((((72u32.wrapping_add(v108) as u64)).wrapping_mul(4u64)));
											v125 = (((v47.wrapping_add((((60u32.wrapping_add(v101) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v120 as u64)) as *mut u32).write_unaligned(v125);
											break 'b34;
										} else {
											break 'b34;
										}
									}
									if v33 {
										v129 = v101.wrapping_add(1u32);
										if v33 {
											if ((v129 < v26)) {
												v101 = v129;
												continue 'l26;
											} else {
												break 'b23;
											}
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
					if v33 {
						v137 = v37.wrapping_add(1u32);
						if v33 {
							if ((v137 < v22)) {
								(v37, v38, v39, v40) = (v137, v65, v79, v80);
								continue 'l7;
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

/// `own_get`, called.
pub(super) unsafe fn i692be3a8115e6986(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: i64;
	let mut v33: i64;
	let mut v30: u64;
	let mut v31: i64;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v26 = (((v14.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = ic369691cee9e7efe(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = ic907d815068758ff(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = (v30 as i64);
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `wv_parent`, called.
pub(super) unsafe fn i693ee8b1e9f518d1(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	v0 = k;
	v6 = a0.wrapping_add(8u64);
	v7 = (((v6 as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(32u64);
	v9 = (((v6 as u64)) as *const u64).read_unaligned();
	v10 = ifce338482b46df27(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v7, v8, v9, a1);
	v12 = ceq_r(v10, splat(4294967295u32 as u32));
	v13 = bic_r(v0, v12);
	return bsl_r(v13, v10, splat(4294967295u32 as u32));
}

/// `enc_rel`, called.
pub(super) unsafe fn i6940116a4d157558(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v36: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v77: R<2>;
	'b5: {
		v2 = k;
		v7 = 0u32;
		v12 = (l64(a0)[first(&v2) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			v19 = ceq_r(a2, splat(0u32 as u32));
			v20 = and_r(v2, v19);
			v21 = bic_r(v2, v20);
			v22 = any(&v21);
			if v22 {
				(v30, v31, v32, v33) = (v21, splat(0u32 as u32), splat(v7 as u32), splat(if false { u32::MAX } else { 0 }));
				'l6: loop {
					'b11: {
						v34 = any(&v30);
						if v34 {
							v51 = clt_r(a1, splat(8u32 as u32));
							v52 = and_r(v30, v51);
							v53 = bic_r(v30, v51);
							v55 = bsl_r(v53, splat(8u32 as u32), bsl_r(v52, a1, v32));
							v57 = clt_r(v31, v55);
							v58 = and_r(v30, v57);
							v59 = any(&v58);
							if v59 {
								v62 = v33;
								v63 = bic_r(v58, v62);
								v67 = lda_u8(add64(a0, cat_w(add_r(splat(48u32 as u32), v31), R([vdupq_n_u32(0); 2]))), v63);
								v71 = bsl_r(v58, orr_r(v33, ceq_r(v67, a2)), v33);
								v72 = bic_r(v58, v20);
								v73 = any(&v72);
								if v73 {
									v77 = bsl_r(v72, add_r(v31, splat(1u32 as u32)), v31);
									(v30, v31, v32, v33) = (v72, v77, v55, v71);
									continue 'l6;
								} else {
									v36 = v71;
									break 'b11;
								}
							} else {
								v36 = v33;
								break 'b11;
							}
						} else {
							v36 = v33;
							break 'b11;
						}
					}
					v38 = ceq_r(v36, R([vdupq_n_u32(0); 2]));
					v39 = bic_r(v21, v38);
					v41 = lda_u8(add64(a0, splat64(48u64 as u64)), v39);
					v44 = ceq_r(v41, splat(0u32 as u32));
					v45 = bic_r(v39, v44);
					v48 = bsl_r(v21, bsl_r(v39, bsl_r(v45, splat(0u32 as u32), splat(1u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
					v26 = v48;
					break 'b5;
				}
			} else {
				v26 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v24 = i6bf9a12ce3f51c76(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `consolidate_passes_inner`, called.
pub(super) unsafe fn i697a9be197f243b8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: u32;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v62, v65, true);
			v110 = fla((cx.fp as u64).wrapping_add(57856), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(57856), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v113 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(41472), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(41472), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v124);
			v126 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
			v127 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
			v128 = fla((cx.fp as u64).wrapping_add(33296), 64);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(33296)) as *const u8, iota(0), 64);
			v130 = fla((cx.fp as u64).wrapping_add(33300), 64);
			v131 = ld_u32(((cx.fp as u64).wrapping_add(33300)) as *const u8, iota(0), 64);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v133 = (((cx.fp as u64).wrapping_add(33296).wrapping_add(first(&v95) as u64 * 64)) as *const u32).read_unaligned();
			i667f908840230d3d(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v107, v126, 12u32, v127, v133, v131, v132, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `layer_kills`, called.
pub(super) unsafe fn i699083197bfce489(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: i64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: u32;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v42: R<2>;
	let mut v48: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v66: R<2>;
	let mut v82: R<4>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v90: R<2>;
	'b4: {
		v3 = k;
		v12 = 0i64;
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v23 = ib849bd497736d90f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v3, v25);
		v27 = bic_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			v31 = (((v18.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v32 = ic79fcecd8664911d(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v27, v20, 0u32, v23, 5u32, 0u64);
			v35 = add_r(splat(v31 as u32), (lo::<2, 4>(v32)));
			v36 = ic79fcecd8664911d(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v27, v20, 0u32, v23, 3u32, 0u64);
			v39 = add_r(v35, (lo::<2, 4>(v36)));
			(v44, v45, v46, v47) = (v27, v35, v39, splat64(v12 as u64));
			'l3: loop {
				'b9: {
					v48 = any(&v44);
					if v48 {
						v56 = clt_r(v45, v46);
						v57 = and_r(v44, v56);
						v58 = any(&v57);
						if v58 {
							'b14: {
								v62 = R(core::array::from_fn(|r| vshlq_u32(add_r(v45, v46).0[r], vdupq_n_s32(-1))));
								if ((v22 != 0u64)) {
									{ let b = bits(&v57); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v22 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v69 = ic79fcecd8664911d(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v57, v18, 0u32, v62, 1u32, 0u64);
							v71 = bsl_w(v57, v69, v47);
							v74 = clt_r((lo::<2, 4>(v71)), a2);
							v75 = and_r(v57, v74);
							v76 = bic_r(v57, v74);
							v78 = bsl_r(v75, add_r(v62, splat(1u32 as u32)), v45);
							v79 = bsl_r(v76, v62, v46);
							v80 = bic_r(v57, v26);
							(v44, v45, v46, v47) = (v80, v78, v79, v71);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b15: {
					v50 = clt_r(v45, v39);
					v51 = v50;
					v52 = and_r(v27, v51);
					v53 = any(&v52);
					if v53 {
						v82 = ic79fcecd8664911d(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v52, v18, 0u32, v45, 1u32, 0u64);
						v86 = bsl_r(v52, ceq_r((lo::<2, 4>(v82)), a2), v50);
						v89 = v86;
						break 'b15;
					} else {
						v89 = v50;
						break 'b15;
					}
				}
				v90 = bsl_r(v27, v89, splat(if false { u32::MAX } else { 0 }));
				v42 = v90;
				break 'b4;
			}
		} else {
			v42 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v42;
}

/// `ch_single`, called.
pub(super) unsafe fn i6a0f23ee93f8cb97(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v9: bool;
	let mut v10: i64;
	let mut v11: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v62: u32;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v40: R<2>;
	let mut v73: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	v4 = k;
	v9 = false;
	v10 = 0i64;
	v11 = R([vdupq_n_u32(0); 2]);
	v19 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v20 = i9e5ba1fccc4e2da8(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v4, a0, a2, a3, true, (0i64 as i64), (0i64 as i64));
	(v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34) = (v4, v20, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat64(v10 as u64), splat64(v10 as u64), v11, splat64(v10 as u64), splat(if v9 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v35 = any(&v22);
			if v35 {
				v44 = cne_r(v23, splat(4294967295u32 as u32));
				v45 = and_r(v22, v44);
				v46 = any(&v45);
				if v46 {
					'b11: {
						v49 = i59150e2db05c8431(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v45, a0, v23);
						v50 = bsl_w(v45, v49, v24);
						v51 = ia8470abda9b9db77(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v45, a0, v23);
						v52 = bsl_w(v45, v51, v25);
						v53 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v26);
						v54 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v45, a0, v19, v23);
						v55 = fla((cx.fp as u64).wrapping_add(16640), 80);
						i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v45, a0, v54);
						v57 = fla((cx.fp as u64).wrapping_add(28672), 80);
						cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(28672), &v45, 80);
						v59 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v45, v55, v23, splat(4u32 as u32));
						v60 = bsl_w(v45, v59, v27);
						v62 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
						v64 = bsl_w(v45, splat64(((v62 as i64)) as u64), v28);
						v66 = eq64(v60, v64);
						v67 = and_r(v45, v66);
						v68 = bic_r(v45, v67);
						v69 = bic_r(v68, v29);
						v70 = any(&v69);
						if v70 {
							v73 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v69, a0, v19, v23);
							i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v69, a0, v73);
							cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(28672), &v69, 80);
							v76 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v69, v55, v23, splat(5u32 as u32));
							v77 = bsl_w(v69, v76, v30);
							v78 = id63e1f53f35dcd10(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v69, a0, a2, a3, v50, v52);
							v79 = i2b28bc86a3aba6a6(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v69, a1, v77, v78);
							v81 = ceq_r(v79, splat(4294967295u32 as u32));
							v82 = and_r(v69, v81);
							v83 = bsl_r(v82, splat(if false { u32::MAX } else { 0 }), v31);
							v84 = orr_r(v29, v82);
							v85 = bic_r(v69, v67);
							v86 = bic_r(v85, v84);
							v87 = any(&v86);
							if v87 {
								v99 = ia9ad682418d4b1c3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v86, a0, a2, a3, v50, v52, 0u32);
								v101 = ceq_r(v99, splat(4294967295u32 as u32));
								v102 = and_r(v86, v101);
								v103 = bsl_r(v102, splat(if false { u32::MAX } else { 0 }), v83);
								v104 = orr_r(v84, v102);
								v105 = bic_r(v86, v67);
								v106 = bic_r(v105, v104);
								v107 = any(&v106);
								if v107 {
									v110 = cat_w(v99, R([vdupq_n_u32(0); 2]));
									v111 = fla((cx.fp as u64).wrapping_add(9472), 8);
									v112 = i4d90864b21520db6(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v106, a0, a2, v110, v111);
									v114 = cne_r(v112, splat(1u32 as u32));
									v115 = and_r(v106, v114);
									v116 = bsl_r(v115, splat(if false { u32::MAX } else { 0 }), v103);
									v117 = orr_r(v104, v115);
									v118 = bic_r(v106, v67);
									v119 = bic_r(v118, v117);
									v120 = v32;
									v121 = and_r(v119, v120);
									v122 = ld64n((cx.fp as u64).wrapping_add(9472) as u64);
									v125 = and_r(v32, ne64(v33, v122));
									v126 = and_r(v119, v125);
									v127 = bsl_r(v126, splat(if false { u32::MAX } else { 0 }), v116);
									v128 = orr_r(v117, v126);
									v129 = bic_r(v119, v67);
									v130 = bic_r(v129, v128);
									v131 = bsl_r(v130, splat(if true { u32::MAX } else { 0 }), v34);
									v132 = bsl_r(v130, splat(if true { u32::MAX } else { 0 }), v32);
									v133 = ld64n((cx.fp as u64).wrapping_add(9472) as u64);
									v134 = bsl_w(v130, v133, v33);
									(v90, v91, v92, v93, v94, v95) = (v128, v77, v127, v132, v134, v131);
									break 'b11;
								} else {
									(v90, v91, v92, v93, v94, v95) = (v104, v77, v103, v32, v33, v34);
									break 'b11;
								}
							} else {
								(v90, v91, v92, v93, v94, v95) = (v84, v77, v83, v32, v33, v34);
								break 'b11;
							}
						} else {
							(v90, v91, v92, v93, v94, v95) = (v29, v30, v31, v32, v33, v34);
							break 'b11;
						}
					}
					v96 = bic_r(v45, v90);
					v97 = any(&v96);
					if v97 {
						v137 = i8ab213e539245c59(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v96, a0, a2, a3, v53, v50, v52);
						v138 = bsl_r(v96, v137, v23);
						(v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34) = (v96, v138, v50, v52, v53, v60, v64, v90, v91, v92, v93, v94, v95);
						continue 'l1;
					} else {
						(v37, v38, v39) = (v90, v95, v92);
						break 'b6;
					}
				} else {
					(v37, v38, v39) = (v29, v34, v31);
					break 'b6;
				}
			} else {
				(v37, v38, v39) = (v29, v34, v31);
				break 'b6;
			}
		}
		v40 = bic_r(v4, v37);
		return bsl_r(v40, v38, v39);
	}
}

/// `ukl_ld_window`, called.
pub(super) unsafe fn i6a385537b31c0147(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u64 {
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v31: u16;
	let mut v32: u64;
	let mut v38: u8;
	let mut v39: u64;
	let mut v42: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v52: u64;
	let mut v53: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v63: u64;
	let mut v67: u64;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u64).read_unaligned();
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v25 = (v24 as u64);
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u16).read_unaligned();
					v32 = (v31 as u64);
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
						v39 = (v38 as u64);
						v20 = v39;
						break 'b3;
					} else {
						'b12: {
							v42 = a0.wrapping_add(((a1 as u64)));
							v46 = ((((((a0 as u64)).wrapping_add(a1)) & 7u64)) as u32);
							v48 = v42.wrapping_sub(((v46 as u64)));
							v49 = v46.wrapping_mul(8u32);
							v50 = (((v48 as u64)) as *const u64).read_unaligned();
							v52 = v50.wrapping_shr(((v49 as u64)) as u32);
							v53 = (v49 != 0u32);
							if v53 {
								v57 = (v49.wrapping_add(a2.wrapping_mul(8u32)) > 64u32);
								v60 = v57;
								break 'b12;
							} else {
								v60 = v53;
								break 'b12;
							}
						}
						if v60 {
							v63 = (((v48.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
							v67 = (v52 | v63.wrapping_shl(((64u32.wrapping_sub(v49) as u64)) as u32));
							v20 = v67;
							break 'b3;
						} else {
							v20 = v52;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v20;
}

/// `anti_rows_header_items_inner`, called.
pub(super) unsafe fn i6a6cd07b370fb1c7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words2(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `src_diff`, called.
pub(super) unsafe fn i6a78d1fce7b05d2c(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: i32;
	let mut v11: u64;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v36: R<2>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	'b3: {
		v2 = k;
		v7 = 0i32;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((v11 != 0u64)) {
			v15 = (((v11.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
			v16 = mul_r(splat(4u32 as u32), a1);
			v21 = ld_u32((0u64.wrapping_add((v15 as u64)).wrapping_add((v11 as u64))) as *const u8, ix_on(v2, v16), 1);
			v36 = v21;
			break 'b3;
		} else {
			v23 = fla((cx.fp as u64).wrapping_add(7424), 80);
			v24 = fla((cx.fp as u64).wrapping_add(6912), 4);
			v25 = fla((cx.fp as u64).wrapping_add(7168), 1);
			v26 = fla((cx.fp as u64).wrapping_add(9984), 80);
			i38034171e6f84b06(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v2, splat64(a0 as u64), a1, v24, v25);
			v28 = fla((cx.fp as u64).wrapping_add(29184), 80);
			cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(29184), &v2, 80);
			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(9984), &v2, 80);
			v31 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
			v32 = v31;
			v33 = bic_r(v2, v32);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v38 = fla((cx.fp as u64).wrapping_add(7488), 80);
					v39 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7488)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v40 = v39;
					v41 = and_r(v33, v40);
					v42 = bic_r(v33, v40);
					v43 = any(&v41);
					if v43 {
						v46 = ld_u64(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 80);
						v47 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(6912)) as *const u32).add(4 * r))));
						v48 = fla((cx.fp as u64).wrapping_add(7468), 80);
						v49 = ld_u32(((cx.fp as u64).wrapping_add(7468)) as *const u8, iota(0), 80);
						v50 = sub_r(v47, v49);
						v52 = lda_u64(add64(v46, splat64(600u64 as u64)), v41);
						v58 = lda_u32(add64(v46, add64(v52, cat_w(mul_r(splat(4u32 as u32), v50), R([vdupq_n_u32(0); 2])))), v41);
						v61 = v58;
						break 'b8;
					} else {
						v61 = splat(v7 as u32);
						break 'b8;
					}
				}
				v63 = bsl_r(v33, bsl_r(v42, splat((1i64 as i32) as u32), v61), splat((-1i64 as i32) as u32));
				v36 = v63;
				break 'b3;
			} else {
				v36 = splat((-1i64 as i32) as u32);
				break 'b3;
			}
		}
	}
	return v36;
}

/// `probe_cmp_at`, called.
pub(super) unsafe fn i6afbdd275f597fed(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(184u64 as u64));
			v14 = lda_u64(v13, v0);
			v16 = lda_u32(add64(a0, splat64(336u64 as u64)), v0);
			v21 = lda_u32(add64(v14, cat_w(add_r(v16, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v0);
			v22 = ib6cd1c939d5a74b8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, v13, v21, a2);
			v26 = v22;
			break 'b3;
		} else {
			v24 = if51237fcdcee9221(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `merge_encplan_items`'s chunk of every lane.
pub(super) unsafe fn i6b29f1a3bde860ba(cx: Cx) {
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
	i5d3fc9a745397740(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rel_key_mix`, called.
pub(super) unsafe fn i6b50cbce2504a01b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>) -> R<4> {
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	v8 = eor_r(a2, a3);
	v9 = lo::<2, 4>(v8);
	v11 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v32);
}

/// `ch_rule_row`, called.
pub(super) unsafe fn i6b77ba8312531add(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v7: bool;
	let mut v13: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v7 = (v6 == 4294967295u32);
		if v7 {
			v13 = splat(if v7 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v10 = i31a40b9214f30f1d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v0, a0, v6);
			v11 = cge_r(a1, v10);
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		v14 = v13;
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = ic8ec9a2537188642(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v15, a0, v6, a1);
			v20 = bsl_r(v15, ceq_r(v18, R([vdupq_n_u32(0); 2])), v13);
			v23 = v20;
			break 'b6;
		} else {
			v23 = v13;
			break 'b6;
		}
	}
	v24 = v23;
	v25 = and_r(v0, v24);
	v26 = bic_r(v0, v25);
	return bsl_r(v26, a1, splat(4294967295u32 as u32));
}

/// `consolidate_place_items`'s chunk of every lane.
pub(super) unsafe fn i6b82498b8e2db420(cx: Cx) {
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
	id769e44c40632c13(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

