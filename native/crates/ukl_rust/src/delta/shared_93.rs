//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `order_open_items`'s chunk of every lane.
pub(super) unsafe fn ie1712e1818f2912d(cx: Cx) {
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
	i4f5ecc3dfe0ec84c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_get`, called.
#[inline(never)]
pub(super) unsafe fn ie19e363f98a3cd67(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<4>;
	let mut v41: R<4>;
	'b3: {
		v4 = k;
		v12 = 0u64;
		v13 = ibf19862febecc379(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3);
		v14 = 1u32.wrapping_add(a3);
		v16 = ib8e5b1b4eced0d51(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v14, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		if ((v13 >= 8u32)) {
			v19 = (!0u64);
			v26 = v19;
			break 'b3;
		} else {
			v24 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		v29 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v16, mul_r(and_r(a4, splat(1023u32 as u32)), splat(v13 as u32)), 8u32);
		v30 = and_r(v29, splat64(v26 as u64));
		v32 = eq64(v30, splat64(v26 as u64));
		v33 = and_r(v4, v32);
		v34 = bic_r(v4, v32);
		v35 = any(&v33);
		if v35 {
			v38 = i70e369c92b7d8dde(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v33, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v41 = v38;
			break 'b6;
		} else {
			v41 = splat64(v12 as u64);
			break 'b6;
		}
	}
	return bsl_w(v34, v30, v41);
}

/// `k0_item`, called.
pub(super) unsafe fn ie1f619b94487dd55(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<2> {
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
	let mut v55: u32;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<4>;
	let mut v71: R<4>;
	let mut v75: u64;
	let mut v76: u32;
	let mut v83: u64;
	let mut v86: u64;
	let mut v88: u32;
	let mut v91: u64;
	let mut v93: u32;
	let mut v96: u64;
	let mut v98: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v106: R<2>;
	let mut v109: R<2>;
	'b3: {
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
		(((a5 as u64)) as *mut u32).write_unaligned((words2(v53)[last(&v8)] as u32));
		v55 = (((a5 as u64)) as *const u32).read_unaligned();
		v56 = fla(cx.fp as u64 + 7936, 168);
		v58 = splat(if ((v30 == v30)) { u32::MAX } else { 0 });
		v59 = bic_r(v8, v58);
		v61 = splat(if ((v33 == v33)) { u32::MAX } else { 0 });
		v62 = bic_r(v8, v61);
		v63 = orr_r(v59, v62);
		v64 = any(&v63);
		if v64 {
			ie70b6eb1e960f57d(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, splat64(a0 as u64), splat64(v30 as u64), splat64(v33 as u64), splat(v55 as u32));
			v67 = fla(cx.fp as u64 + 25600, 168);
			cpy(at((cx.fp as u64 + 7936), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v8, 168);
			break 'b3;
		} else {
			i66f303ba4375c33f(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v30, v33, v55);
			v71 = fla(cx.fp as u64 + 25600, 168);
			cpy(at((cx.fp as u64 + 7936), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v8, 168);
			break 'b3;
		}
	}
	{ let f = at((cx.fp as u64 + 7936), iota(0), 168); core::ptr::copy(f[first(&v8)] as *const u8, (a4 as u64) as *mut u8, 168); }
	v75 = a4.wrapping_add(168u64);
	v76 = (((a5 as u64)) as *const u32).read_unaligned();
	v83 = (((v30.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v76).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v75 as u64)) as *mut i64).write_unaligned(((v83 as i64)));
	v86 = a4.wrapping_add(176u64);
	v88 = (((v27.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
	(((v86 as u64)) as *mut i64).write_unaligned(((v88 as i64)));
	v91 = a4.wrapping_add(184u64);
	v93 = (((v27.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v91 as u64)) as *mut i64).write_unaligned(((v93 as i64)));
	v96 = a4.wrapping_add(192u64);
	v98 = (((v27.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v96 as u64)) as *mut i64).write_unaligned(((v98 as i64)));
	v101 = (((v43 as u64)) as *const u32).read_unaligned();
	v103 = v39.wrapping_add(32u32.wrapping_mul(v101));
	v106 = add_r(splat(v103 as u32), mul_r(splat(4u32 as u32), add_r(v47, splat(1u32 as u32))));
	v109 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v8, v106), 1);
	return v109;
}

/// `probe_cmp`, called.
pub(super) unsafe fn ie234bb2793f9fd8d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v8: u32;
	let mut v14: i32;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v38: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v52: R<4>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: u32;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v78: R<2>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v14 = 0i32;
		v16 = (l64(a0)[first(&v1)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = (l64(a1)[first(&v1)] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			(v32, v33, v34, v35, v36, v37) = (v1, splat(0u32 as u32), splat(v8 as u32), splat(v14 as u32), splat(v14 as u32), v6);
			'l3: loop {
				'b9: {
					v38 = any(&v32);
					if v38 {
						v46 = clt_r(v33, a3);
						v47 = and_r(v32, v46);
						v48 = any(&v47);
						if v48 {
							v52 = lda_u64(add64(a0, splat64(280u64 as u64)), v47);
							v58 = bsl_r(v47, and_r((lo::<2, 4>(shrv64(v52, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v33), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v34);
							v59 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v47, a1, a2, v58);
							v60 = (words2(v33)[first(&v47)] as u32);
							v61 = iaedc779769513f5e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v47, a0, v60);
							v63 = ne64(v59, v61);
							v64 = and_r(v47, v63);
							v66 = lt64s(v59, v61);
							v67 = and_r(v64, v66);
							v68 = bic_r(v64, v66);
							v70 = bsl_r(v68, splat((1i64 as i32) as u32), bsl_r(v67, splat((-1i64 as i32) as u32), v35));
							v71 = bsl_r(v64, v70, v36);
							v72 = orr_r(v37, v64);
							v73 = bic_r(v47, v72);
							v74 = any(&v73);
							if v74 {
								v78 = bsl_r(v73, add_r(v33, splat(1u32 as u32)), v33);
								(v32, v33, v34, v35, v36, v37) = (v73, v78, v58, v70, v71, v72);
								continue 'l3;
							} else {
								(v40, v41) = (v72, v71);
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
				v43 = bsl_r(v42, splat((0i64 as i32) as u32), v41);
				v30 = v43;
				break 'b4;
			}
		} else {
			v28 = if998b216ebc2160c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, v20, a2, a3);
			v30 = v28;
			break 'b4;
		}
	}
	return v30;
}

/// `drop_parts_clear_items_inner`, called.
pub(super) unsafe fn ie2a9284e0695d2f5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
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
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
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
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i45628324a5af6835(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		icc9f9dca3e6cda0c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `rl_col`, called.
pub(super) unsafe fn ie2ceaedc25d7e5f6(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v0 = k;
	v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `wv_owner`, called.
pub(super) unsafe fn ie3181095266de55a(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	'b5: {
		v0 = k;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v17 = add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2])));
			v18 = lda_u32(v17, v0);
			v19 = ceq_r(v18, splat(6u32 as u32));
			v22 = orr_r(v19, ceq_r(v18, splat(8u32 as u32)));
			v23 = bic_r(v0, v22);
			v24 = any(&v23);
			if v24 {
				v30 = lda_u32(v17, v23);
				v32 = ceq_r(v30, splat(4u32 as u32));
				v33 = bic_r(v23, v32);
				v35 = ceq_r(v30, splat(7u32 as u32));
				v36 = bic_r(v33, v35);
				v38 = ceq_r(v30, splat(8u32 as u32));
				v39 = bic_r(v36, v38);
				v43 = bsl_r(v23, bsl_r(v33, bsl_r(v36, bsl_r(v39, v30, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
				v28 = v43;
				break 'b5;
			} else {
				v28 = splat(5u32 as u32);
				break 'b5;
			}
		} else {
			v26 = i2598ec7b571f82f5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `consolidate_passes_items_inner`, called.
pub(super) unsafe fn ie3272000d2cf0f07(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v145 = i36572ed9f7e8a2e6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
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

/// `docs_of_docs_of`'s chunk of every lane.
pub(super) unsafe fn ie32780c14be1b949(cx: Cx) {
	let mut v15: R<2>;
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
	let mut v44: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v64: i32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v101: u32;
	let mut v102: R<2>;
	let mut v103: u32;
	let mut v104: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v110: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v114: u32;
	let mut v118: u64;
	let mut v121: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v135: u64;
	let mut v140: u32;
	let mut v141: bool;
	let mut v155: R<2>;
	let mut v152: u32;
	let mut v153: bool;
	let mut v146: u32;
	let mut v147: bool;
	let mut v156: bool;
	let mut v164: R<2>;
	let mut v160: u32;
	let mut v162: R<2>;
	let mut v176: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v187: u32;
	let mut v189: u32;
	let mut v172: u32;
	let mut v166: i32;
	let mut v168: R<2>;
	let mut v194: u32;
	let mut v197: u32;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: u32;
	let mut v207: R<2>;
	let mut v208: u32;
	let mut v209: u32;
	let mut v215: u32;
	let mut v216: u32;
	let mut v217: u32;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v227: u64;
	let mut v228: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v656: u64;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v660: u64;
	let mut v661: u32;
	let mut v662: i64;
	let mut v666: i64;
	let mut v664: i64;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: u64;
	let mut v250: u32;
	let mut v251: R<4>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v668: u64;
	let mut v670: u32;
	let mut v673: u64;
	let mut v676: u64;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: u32;
	let mut v272: bool;
	let mut v274: R<4>;
	let mut v279: R<2>;
	let mut v280: u32;
	let mut v281: R<2>;
	let mut v277: R<4>;
	let mut v324: R<2>;
	let mut v325: u32;
	let mut v326: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: u32;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v338: u32;
	let mut v297: R<2>;
	let mut v299: R<4>;
	let mut v302: R<4>;
	let mut v303: R<2>;
	let mut v304: u32;
	let mut v306: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v349: R<4>;
	let mut v350: R<2>;
	let mut v451: u32;
	let mut v458: u32;
	let mut v459: R<2>;
	let mut v453: u32;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v375: R<2>;
	let mut v376: u32;
	let mut v377: R<2>;
	let mut v510: u32;
	let mut v469: R<4>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v385: R<2>;
	let mut v387: R<2>;
	let mut v388: u32;
	let mut v511: bool;
	let mut v475: bool;
	let mut v392: R<4>;
	let mut v393: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v400: R<4>;
	let mut v401: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v432: u32;
	let mut v407: R<4>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v416: R<4>;
	let mut v420: u32;
	let mut v513: R<4>;
	let mut v514: R<2>;
	let mut v516: R<2>;
	let mut v519: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v477: R<2>;
	let mut v371: R<4>;
	let mut v372: R<4>;
	let mut v423: u32;
	let mut v424: u32;
	let mut v520: R<2>;
	let mut v490: R<4>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v478: R<2>;
	let mut v479: u32;
	let mut v427: u64;
	let mut v428: u32;
	let mut v430: u32;
	let mut v522: u32;
	let mut v529: u32;
	let mut v524: u32;
	let mut v526: R<2>;
	let mut v527: bool;
	let mut v505: R<2>;
	let mut v443: u32;
	let mut v530: u32;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v574: R<2>;
	let mut v576: R<4>;
	let mut v577: u64;
	let mut v578: u32;
	let mut v579: R<4>;
	let mut v584: R<2>;
	let mut v586: R<4>;
	let mut v587: R<4>;
	let mut v588: R<2>;
	let mut v593: R<2>;
	let mut v595: R<4>;
	let mut v596: R<4>;
	let mut v597: R<2>;
	let mut v602: R<2>;
	let mut v604: R<4>;
	let mut v605: R<4>;
	let mut v606: R<2>;
	let mut v611: R<2>;
	let mut v613: R<4>;
	let mut v614: R<4>;
	let mut v615: R<2>;
	let mut v620: R<2>;
	let mut v622: R<4>;
	let mut v623: R<4>;
	let mut v624: R<2>;
	let mut v629: R<2>;
	let mut v631: R<4>;
	let mut v632: R<4>;
	let mut v633: R<2>;
	let mut v638: R<2>;
	let mut v640: R<4>;
	let mut v641: R<4>;
	let mut v642: R<2>;
	let mut v539: R<4>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v647: R<4>;
	let mut v648: R<2>;
	let mut v649: u32;
	let mut v650: u32;
	let mut v651: u32;
	let mut v544: bool;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: bool;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v546: R<2>;
	let mut v547: u32;
	let mut v566: R<2>;
	'b5: {
		v15 = R([vdupq_n_u32(u32::MAX); 2]);
		v16 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(3) as u64);
		v20 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v49 = (cx.tg as u64 + 0);
		v50 = 0u32;
		v64 = 0i32;
		v67 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v19.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((v43 != 0)) {
			v73 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v77 = (((v43.wrapping_add((((v44 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v73 >= v77)) {
				return;
			} else {
				v82 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v87 = (((v43.wrapping_add((((v44.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v82 >= v87)) {
					return;
				} else {
					v91 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v96 = (((v43.wrapping_add((((v44.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v91 >= v96)) {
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
	v101 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v102 = iota(cx.lid0);
	v103 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v104 = (cx.fp as u64 + 16896);
	v105 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v16, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42);
	v107 = (cx.fp as u64 + 52736);
	{ let f = [(v107 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v105 as u64) as *mut u8, 176); }
	{ let f = [(v105 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v104 as u64) as *mut u8, 176); }
	v110 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v101);
	if ((v110 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v114 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v110);
			v118 = v17.wrapping_add((((v110.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
			v121 = v18.wrapping_add(((v110.wrapping_mul(v69) as u64)));
			v127 = ((v110.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v128 = v20.wrapping_add(v127);
			v129 = v21.wrapping_add(v127);
			v130 = v101.wrapping_sub(v114);
			v132 = ceq_r(v102, splat(0u32 as u32));
			v133 = any(&v132);
			if v133 {
				'b17: {
					v135 = v49.wrapping_add(0u64);
					v140 = (((v128.wrapping_add((((0u32.wrapping_add(v70) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v141 = (v130 >= v140);
					if v141 {
						v155 = splat(if v141 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v152 = (((v129.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v153 = (v152 != 0u32);
							if v153 {
								v164 = splat(if v153 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v160 = (((v129.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v162 = bsl_r(v132, splat(if ((v160 != 0u32)) { u32::MAX } else { 0 }), splat(if v153 { u32::MAX } else { 0 }));
								v164 = v162;
								break 'b24;
							}
						}
						v166 = (words2(and_r(v164, splat(1)))[first(&v132)] as i32);
						v168 = bsl_r(v132, splat(if ((v166 != 0)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
						v155 = v168;
						break 'b17;
					}
				}
				'b27: {
					v156 = (words2(v155)[first(&v132)] != 0);
					if v156 {
						v172 = 1u32;
						break 'b27;
					} else {
						v172 = 0u32;
						break 'b27;
					}
				}
				(((v135 as u64)) as *mut u32).write_unaligned(v172);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v146 = (((v49.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v147 = (v146 != 0u32);
		if v147 {
			return;
		} else {
			'b28: {
				v176 = (cx.fp as u64 + 29184);
				{ let f = [(v121 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v176 as u64) as *mut u8, 24); }
				v179 = (((v118.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v180 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v104, v179);
				v182 = (((v118.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v104, v182);
				v184 = (((v176 as u64)) as *const u64).read_unaligned();
				v185 = (v184 as u32);
				v187 = (((v180.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v189 = (((v180.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v187 < v189)) {
					v194 = v187;
					break 'b28;
				} else {
					v194 = v189;
					break 'b28;
				}
			}
			'b32: {
				if ((0u32 < v194)) {
					(v197, v198, v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209) = (0u32, splat(v64 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), 4294967295u32, splat(v50 as u32), 0u32, 0u32);
					'l31: loop {
						'b37: {
							v210 = add_r(splat(v197 as u32), v102);
							v211 = clt_r(v210, splat(v194 as u32));
							v212 = v211;
							v213 = any(&v212);
							if v213 {
								v227 = (((v180.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v228 = mul_r(splat(4u32 as u32), v210);
								v233 = ld_u32((0u64.wrapping_add((v227 as u64)).wrapping_add((v180 as u64))) as *const u8, ix_on(v212, v228), 1);
								v234 = bsl_r(v212, v233, v198);
								v236 = bsl_r(v212, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v234.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v211);
								(v239, v240) = (v236, v234);
								break 'b37;
							} else {
								(v239, v240) = (v211, v198);
								break 'b37;
							}
						}
						'b43: {
							v241 = v239;
							v242 = any(&v241);
							if v242 {
								v244 = (cx.fp as u64 + 29196);
								v245 = (((v244 as u64)) as *const u32).read_unaligned();
								v246 = fla(cx.fp as u64 + 32256, 12);
								v247 = i9a0927ba5f608dae(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v241, splat64(v104 as u64), v185, v180, v210, v245, v246);
								v248 = bsl_r(v241, v247, splat(if false { u32::MAX } else { 0 }));
								v249 = (cx.fp as u64 + 29200);
								v250 = (((v249 as u64)) as *const u32).read_unaligned();
								v251 = fla(cx.fp as u64 + 32768, 12);
								v252 = i9a0927ba5f608dae(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v241, splat64(v104 as u64), v185, v180, v210, v250, v251);
								v254 = bsl_r(v241, and_r(v252, v248), splat(if false { u32::MAX } else { 0 }));
								v255 = (cx.fp as u64 + 29204);
								v256 = (((v255 as u64)) as *const u32).read_unaligned();
								v257 = fla(cx.fp as u64 + 33280, 12);
								v258 = i9a0927ba5f608dae(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v241, splat64(v104 as u64), v185, v180, v210, v256, v257);
								v260 = bsl_r(v241, and_r(v258, v254), splat(if false { u32::MAX } else { 0 }));
								v263 = v260;
								break 'b43;
							} else {
								v263 = splat(if false { u32::MAX } else { 0 });
								break 'b43;
							}
						}
						'b52: {
							v264 = fla(cx.fp as u64 + 34304, 8);
							v265 = v263;
							v266 = bic_r(v15, v265);
							v268 = bsl_r(v266, splat(0u32 as u32), bsl_r(v265, splat(1u32 as u32), v199));
							v269 = and_r(v102, splat(7));
							v270 = R(core::array::from_fn(|r| vshlq_u32(v102.0[r], vdupq_n_s32(-3))));
							v271 = v103.checked_div(8u32).unwrap_or(0);
							v272 = (v271 <= 1u32);
							if v272 {
								v274 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(4 * r), v.0[r]); } }
								(v279, v280, v281) = (v268, 1u32, v200);
								'l46: loop {
									v282 = { let v = words2(v279); let l = words2(splat(v280 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v283 = iota(cx.lid0 % 32);
									v285 = cge_r(v283, splat(v280 as u32));
									v286 = bic_r(v15, v285);
									v288 = bsl_r(v286, v279, bsl_r(v285, v282, v281));
									v290 = cge_r(v269, splat(v280 as u32));
									v292 = bsl_r(v290, add_r(v279, v288), v279);
									v293 = v280.wrapping_shl(1u32 as u32);
									if ((v293 < 8u32)) {
										(v279, v280, v281) = (v292, v293, v288);
										continue 'l46;
									} else {
										v297 = { let v = words2(v292); let l = words2(splat(7u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v297; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(4 * r), v.0[r]); } }
										v299 = fla(cx.fp as u64 + 37632, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v292, v268), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v302 = fla(cx.fp as u64 + 37636, 8);
										v303 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
										v304 = (((cx.fp as u64 + 37888).wrapping_add(first(&v15) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v304 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v306 = fla(cx.fp as u64 + 38912, 8);
										cpy(at((cx.fp as u64 + 38912), iota(0), 8), at((cx.fp as u64 + 37632), iota(0), 8), &v15, 8);
										(v309, v310, v311, v312) = (v288, v201, v202, v203);
										break 'b52;
									}
								}
							} else {
								v277 = fla(cx.fp as u64 + 37888, 4);
								(v324, v325, v326) = (v268, 1u32, v201);
								'l47: loop {
									v327 = { let v = words2(v324); let l = words2(splat(v325 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v328 = iota(cx.lid0 % 32);
									v330 = cge_r(v328, splat(v325 as u32));
									v331 = bic_r(v15, v330);
									v333 = bsl_r(v331, v324, bsl_r(v330, v327, v326));
									v335 = cge_r(v269, splat(v325 as u32));
									v337 = bsl_r(v335, add_r(v324, v333), v324);
									v338 = v325.wrapping_shl(1u32 as u32);
									if ((v338 < 8u32)) {
										(v324, v325, v326) = (v337, v338, v333);
										continue 'l47;
									} else {
										'b57: {
											{ let v: R<2> = v337; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(4 * r), v.0[r]); } }
											v344 = ceq_r(v269, splat(7u32 as u32));
											v345 = any(&v344);
											if v345 {
												v349 = add64(splat64(v49 as u64), mul64(cat_w(v270, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v350 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
												{ let i = words2(v270); stj_u32(v344, v350, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b80: {
											if ((v271 <= 8u32)) {
												v358 = clt_r(v269, splat(v271 as u32));
												v359 = bic_r(v15, v358);
												v363 = ld_u32(base_on(&v358, 0u64.wrapping_add((v49 as u64))), ix_on(v358, v269), 4);
												v365 = bsl_r(v359, splat(0u32 as u32), bsl_r(v358, v363, v202));
												(v375, v376, v377) = (v365, 1u32, v203);
												'l66: loop {
													v378 = { let v = words2(v375); let l = words2(splat(v376 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v380 = cge_r(v328, splat(v376 as u32));
													v381 = bic_r(v15, v380);
													v383 = bsl_r(v381, v375, bsl_r(v380, v378, v377));
													v385 = cge_r(v269, splat(v376 as u32));
													v387 = bsl_r(v385, add_r(v375, v383), v375);
													v388 = v376.wrapping_shl(1u32 as u32);
													if ((v388 < 8u32)) {
														(v375, v376, v377) = (v387, v388, v383);
														continue 'l66;
													} else {
														v392 = fla(cx.fp as u64 + 37632, 8);
														v393 = sub_r(v387, v365);
														v395 = { let v = words2(v393); let l = words2(and_r(v270, splat(7u32 as u32))); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v396 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v395, v396), v268), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v400 = fla(cx.fp as u64 + 37636, 8);
														v401 = { let v = words2(v387); let l = words2(splat(7u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v401, |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v368, v369) = (v365, v383);
														break 'b80;
													}
												}
											} else {
												'b75: {
													if v133 {
														'b83: {
															if v133 {
																if ((0u32 < v271)) {
																	(v423, v424) = (0u32, 0u32);
																	'l88: loop {
																		v427 = v49.wrapping_add((((v423 as u64)).wrapping_mul(4u64)));
																		v428 = (((v427 as u64)) as *const u32).read_unaligned();
																		(((v427 as u64)) as *mut u32).write_unaligned(v424);
																		v430 = v424.wrapping_add(v428);
																		if v133 {
																			v443 = v423.wrapping_add(1u32);
																			if v133 {
																				if ((v443 < v271)) {
																					(v423, v424) = (v443, v430);
																					continue 'l88;
																				} else {
																					v432 = v430;
																					break 'b83;
																				}
																			} else {
																				v432 = v430;
																				break 'b83;
																			}
																		} else {
																			v432 = v430;
																			break 'b83;
																		}
																	}
																} else {
																	v432 = 0u32;
																	break 'b83;
																}
															} else {
																v432 = 0u32;
																break 'b83;
															}
														}
														(((v49.wrapping_add((((v271 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v432);
														break 'b75;
													} else {
														break 'b75;
													}
												}
												v407 = fla(cx.fp as u64 + 37632, 8);
												v411 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, v270, 4);
												v412 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v411, v412), v268), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v416 = fla(cx.fp as u64 + 37636, 8);
												v420 = (((v49.wrapping_add((((v271 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v420 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v368, v369) = (v202, v203);
												break 'b80;
											}
										}
										v371 = fla(cx.fp as u64 + 37632, 8);
										v372 = fla(cx.fp as u64 + 38912, 8);
										cpy(at((cx.fp as u64 + 38912), iota(0), 8), at((cx.fp as u64 + 37632), iota(0), 8), &v15, 8);
										(v309, v310, v311, v312) = (v200, v333, v368, v369);
										break 'b52;
									}
								}
							}
						}
						'b58: {
							v313 = fla(cx.fp as u64 + 38912, 8);
							v314 = fla(cx.fp as u64 + 34560, 8);
							cpy(at((cx.fp as u64 + 34560), iota(0), 8), at((cx.fp as u64 + 38912), iota(0), 8), &v15, 8);
							cpy(at((cx.fp as u64 + 34304), iota(0), 8), at((cx.fp as u64 + 34560), iota(0), 8), &v15, 8);
							v319 = and_r(v239, ceq_r(v263, R([vdupq_n_u32(0); 2])));
							v320 = bic_r(v15, v319);
							v322 = bsl_r(v320, splat(4294967295u32 as u32), bsl_r(v319, v210, v204));
							if v272 {
								v451 = { let v = words2(v322); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								(v458, v459) = (v451, v205);
								break 'b58;
							} else {
								'b65: {
									v453 = { let v = words2(v322); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v455 = ceq_r(v269, splat(0u32 as u32));
									v456 = any(&v455);
									if v456 {
										{ let i = words2(v270); stj_u32(v455, splat(v453 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								v469 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(4 * r), v.0[r]); } }
								(v472, v473, v474) = (v15, v269, v205);
								'l70: loop {
									'b87: {
										v475 = any(&v472);
										if v475 {
											v483 = clt_r(v473, splat(v271 as u32));
											v484 = and_r(v472, v483);
											v485 = any(&v484);
											if v485 {
												v490 = add64(splat64(v49 as u64), mul64(cat_w(v473, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v491 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v484, v473), 4);
												v492 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
												v494 = clt_r(v491, v492);
												v495 = and_r(v484, v494);
												v496 = bic_r(v484, v494);
												v497 = ld_u32(base_on(&v495, 0u64.wrapping_add((v49 as u64))), ix_on(v495, v473), 4);
												v498 = bsl_r(v495, v497, v474);
												v499 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
												v500 = bsl_r(v496, v499, v498);
												{ let i = words2(iota(0)); stj_u32(v484, v500, |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v485 {
													v505 = bsl_r(v484, add_r(v473, splat(8u32 as u32)), v473);
													(v472, v473, v474) = (v484, v505, v500);
													continue 'l70;
												} else {
													v477 = v500;
													break 'b87;
												}
											} else {
												v477 = v474;
												break 'b87;
											}
										} else {
											v477 = v474;
											break 'b87;
										}
									}
									v478 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
									v479 = { let v = words2(v478); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									(v458, v459) = (v479, v477);
									break 'b58;
								}
							}
						}
						'b69: {
							if ((v458 < v206)) {
								v510 = v458;
								break 'b69;
							} else {
								v510 = v206;
								break 'b69;
							}
						}
						'b84: {
							v511 = any(&v265);
							if v511 {
								v513 = fla(cx.fp as u64 + 33288, 12);
								v514 = ld_u32(((cx.fp as u64 + 33288)) as *const u8, iota(0), 12);
								v516 = bsl_r(v265, R(core::array::from_fn(|r| vshlq_u32(v514.0[r], vdupq_n_s32(-3)))), v207);
								v519 = v516;
								break 'b84;
							} else {
								v519 = v207;
								break 'b84;
							}
						}
						'b95: {
							v520 = bsl_r(v266, splat(0u32 as u32), v519);
							if v272 {
								v522 = { let v = words2(v520); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v529 = v522;
								break 'b95;
							} else {
								'b102: {
									v524 = { let v = words2(v520); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v526 = ceq_r(v269, splat(0u32 as u32));
									v527 = any(&v526);
									if v527 {
										{ let i = words2(v270); stj_u32(v526, splat(v524 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b102;
									} else {
										break 'b102;
									}
								}
								v539 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(4 * r), v.0[r]); } }
								(v542, v543) = (v15, v269);
								'l106: loop {
									'b113: {
										v544 = any(&v542);
										if v544 {
											v551 = clt_r(v543, splat(v271 as u32));
											v552 = and_r(v542, v551);
											v553 = any(&v552);
											if v553 {
												v559 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v552, v543), 4);
												v560 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stj_u32(v552, add_r(v560, v559), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v553 {
													v566 = bsl_r(v552, add_r(v543, splat(8u32 as u32)), v543);
													(v542, v543) = (v552, v566);
													continue 'l106;
												} else {
													break 'b113;
												}
											} else {
												break 'b113;
											}
										} else {
											break 'b113;
										}
									}
									v546 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
									v547 = { let v = words2(v546); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v529 = v547;
									break 'b95;
								}
							}
						}
						'b105: {
							v530 = v208.wrapping_add(v529);
							if v511 {
								v569 = ld_u32(((cx.fp as u64 + 34304)) as *const u8, iota(0), 8);
								v571 = mul_r(splat(8u32 as u32), add_r(splat(v209 as u32), v569));
								v574 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(0u32 as u32))));
								v576 = add64(splat64(v183 as u64), cat_w(v574, R([vdupq_n_u32(0); 2])));
								v577 = (cx.fp as u64 + 29192);
								v578 = (((v577 as u64)) as *const u32).read_unaligned();
								v579 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v265, v180, v210, v578);
								{ let i = words2(v574); stj_u64(v265, v579, |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v584 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(1u32 as u32))));
								v586 = add64(splat64(v183 as u64), cat_w(v584, R([vdupq_n_u32(0); 2])));
								v587 = fla(cx.fp as u64 + 32256, 12);
								v588 = ld_u32(((cx.fp as u64 + 32256)) as *const u8, iota(0), 12);
								{ let i = words2(v584); stj_u64(v265, cat_w(v588, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v593 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(2u32 as u32))));
								v595 = add64(splat64(v183 as u64), cat_w(v593, R([vdupq_n_u32(0); 2])));
								v596 = fla(cx.fp as u64 + 32768, 12);
								v597 = ld_u32(((cx.fp as u64 + 32768)) as *const u8, iota(0), 12);
								{ let i = words2(v593); stj_u64(v265, cat_w(v597, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v602 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(3u32 as u32))));
								v604 = add64(splat64(v183 as u64), cat_w(v602, R([vdupq_n_u32(0); 2])));
								v605 = fla(cx.fp as u64 + 33280, 12);
								v606 = ld_u32(((cx.fp as u64 + 33280)) as *const u8, iota(0), 12);
								{ let i = words2(v602); stj_u64(v265, cat_w(v606, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v611 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(4u32 as u32))));
								v613 = add64(splat64(v183 as u64), cat_w(v611, R([vdupq_n_u32(0); 2])));
								v614 = fla(cx.fp as u64 + 32260, 12);
								v615 = ld_u32(((cx.fp as u64 + 32260)) as *const u8, iota(0), 12);
								{ let i = words2(v611); stj_u64(v265, cat_w(v615, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v620 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(5u32 as u32))));
								v622 = add64(splat64(v183 as u64), cat_w(v620, R([vdupq_n_u32(0); 2])));
								v623 = fla(cx.fp as u64 + 32264, 12);
								v624 = ld_u32(((cx.fp as u64 + 32264)) as *const u8, iota(0), 12);
								{ let i = words2(v620); stj_u64(v265, cat_w(v624, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v629 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(6u32 as u32))));
								v631 = add64(splat64(v183 as u64), cat_w(v629, R([vdupq_n_u32(0); 2])));
								v632 = fla(cx.fp as u64 + 32772, 12);
								v633 = ld_u32(((cx.fp as u64 + 32772)) as *const u8, iota(0), 12);
								{ let i = words2(v629); stj_u64(v265, cat_w(v633, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v638 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v571, splat(7u32 as u32))));
								v640 = add64(splat64(v183 as u64), cat_w(v638, R([vdupq_n_u32(0); 2])));
								v641 = fla(cx.fp as u64 + 32776, 12);
								v642 = ld_u32(((cx.fp as u64 + 32776)) as *const u8, iota(0), 12);
								{ let i = words2(v638); stj_u64(v265, cat_w(v642, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v183 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b105;
							} else {
								break 'b105;
							}
						}
						v647 = fla(cx.fp as u64 + 34308, 8);
						v648 = ld_u32(((cx.fp as u64 + 34308)) as *const u8, iota(0), 8);
						v649 = (((cx.fp as u64 + 34308).wrapping_add(first(&v15) as u64 * 8)) as *const u32).read_unaligned();
						v650 = v209.wrapping_add(v649);
						v651 = v197.wrapping_add(v103);
						if ((v651 < v194)) {
							(v197, v198, v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209) = (v651, v240, v268, v309, v310, v311, v312, v322, v459, v510, v520, v530, v650);
							continue 'l31;
						} else {
							(v215, v216, v217) = (v510, v650, v530);
							break 'b32;
						}
					}
				} else {
					(v215, v216, v217) = (4294967295u32, 0u32, 0u32);
					break 'b32;
				}
			}
			v220 = cne_r(v102, splat(0u32 as u32));
			v221 = bic_r(v15, v220);
			v222 = any(&v221);
			if v222 {
				'b42: {
					v656 = v183.wrapping_add(336u64);
					if ((v215 != 4294967295u32)) {
						v660 = (cx.fp as u64 + 29192);
						v661 = (((v660 as u64)) as *const u32).read_unaligned();
						v662 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v221, v180, v215, v661);
						v666 = v662;
						break 'b42;
					} else {
						v664 = (9223372036854775808u64 as i64);
						v666 = v664;
						break 'b42;
					}
				}
				(((v656 as u64)) as *mut i64).write_unaligned(v666);
				v668 = v183.wrapping_add(320u64);
				v670 = 32u32.wrapping_add(64u32.wrapping_mul(v216));
				(((v668 as u64)) as *mut u64).write_unaligned(((v670 as u64)));
				v673 = v183.wrapping_add(328u64);
				(((v673 as u64)) as *mut u64).write_unaligned(((v216 as u64)));
				v676 = v183.wrapping_add(344u64);
				(((v676 as u64)) as *mut u64).write_unaligned(((v217 as u64)));
				(((v129.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(v670);
				return;
			} else {
				return;
			}
		}
	}
}

/// `wv_end`, called.
pub(super) unsafe fn ie33df322426dc27b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v24: u32;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	'b5: {
		v2 = k;
		v12 = 0u32;
		v24 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v28 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v24 as u32), a3), splat(0u32 as u32))));
		v31 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v28), 1);
		v32 = i54dbd0ecaeca633f(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v31, a4);
		v34 = add64(splat64(a0 as u64), cat_w(v32, R([vdupq_n_u32(0); 2])));
		v35 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v32), 1);
		v36 = ceq_r(v35, splat(6u32 as u32));
		v40 = ceq_r(orr_r(v36, ceq_r(v35, splat(8u32 as u32))), R([vdupq_n_u32(0); 2]));
		v41 = and_r(v2, v40);
		v42 = bic_r(v2, v41);
		v43 = any(&v42);
		if v43 {
			v45 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v32), 1);
			v47 = ceq_r(v45, splat(8u32 as u32));
			v48 = and_r(v42, v47);
			v49 = bsl_r(v48, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
			v50 = orr_r(v41, v48);
			v51 = bic_r(v42, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = if044ac8f2b96b7b8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v51, a0, v31);
					v59 = ceq_r(v57, splat(0u32 as u32));
					v60 = and_r(v51, v59);
					v61 = bic_r(v51, v59);
					v62 = any(&v60);
					if v62 {
						v66 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
						v68 = add_r(splat(v66 as u32), mul_r(splat(4u32 as u32), v31));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v60, v68), 1);
						v72 = add_r(v71, splat(44u32 as u32));
						v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v60, v72), 1);
						v78 = v75;
						break 'b8;
					} else {
						v78 = splat(v12 as u32);
						break 'b8;
					}
				}
				'b13: {
					v79 = any(&v61);
					if v79 {
						'b14: {
							v81 = add_r(v32, splat(4u32 as u32));
							v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v81), 1);
							v85 = i78fd414b0a711999(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v61, a1, v84);
							v86 = bsl_r(v61, v85, splat(4294967295u32 as u32));
							v87 = ceq_r(v86, splat(4294967295u32 as u32));
							v88 = v87;
							v89 = bic_r(v61, v88);
							v90 = any(&v89);
							if v90 {
								v103 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v86), splat(4u32 as u32))));
								v106 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v89, v103), 1);
								v108 = bsl_r(v89, ceq_r(v106, splat(4294967295u32 as u32)), v87);
								v111 = v108;
								break 'b14;
							} else {
								v111 = v87;
								break 'b14;
							}
						}
						v112 = v111;
						v113 = and_r(v61, v112);
						v114 = bsl_r(v113, splat(4294967293u32 as u32), v49);
						v115 = orr_r(v50, v113);
						v116 = bic_r(v61, v115);
						v117 = any(&v116);
						if v117 {
							v122 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v86), splat(4u32 as u32))));
							v125 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v116, v122), 1);
							v126 = bsl_r(v116, v125, v78);
							(v93, v94, v95, v96) = (v115, v126, v114, v86);
							break 'b13;
						} else {
							(v93, v94, v95, v96) = (v115, v78, v114, v86);
							break 'b13;
						}
					} else {
						(v93, v94, v95, v96) = (v50, v78, v49, splat(4294967295u32 as u32));
						break 'b13;
					}
				}
				v97 = bic_r(v51, v93);
				v98 = any(&v97);
				if v98 {
					v129 = ceq_r(v94, splat(4294967295u32 as u32));
					v130 = v129;
					v131 = bic_r(v97, v130);
					v135 = orr_r(v129, cne_r(R(core::array::from_fn(|r| vshlq_u32(v94.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
					v136 = and_r(v97, v135);
					v137 = bsl_r(v136, splat(4294967295u32 as u32), v95);
					v138 = orr_r(v93, v136);
					v139 = bic_r(v97, v138);
					v140 = any(&v139);
					if v140 {
						'b23: {
							v143 = cne_r(v96, splat(4294967295u32 as u32));
							v144 = v143;
							v145 = and_r(v139, v144);
							v146 = any(&v145);
							if v146 {
								v149 = add_r(v32, splat(12u32 as u32));
								v152 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v145, v149), 1);
								v155 = bsl_r(v145, cne_r(and_r(v152, splat(16777216u32 as u32)), splat(0u32 as u32)), v143);
								v158 = v155;
								break 'b23;
							} else {
								v158 = v143;
								break 'b23;
							}
						}
						'b28: {
							v159 = v158;
							v160 = and_r(v139, v159);
							v161 = any(&v160);
							if v161 {
								'b29: {
									v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v96), splat(7u32 as u32))));
									v169 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v160, v166), 1);
									v171 = ceq_r(v169, splat(4294967295u32 as u32));
									v172 = bic_r(v160, v171);
									v173 = any(&v172);
									if v173 {
										v184 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(4u32 as u32))));
										v187 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v172, v184), 1);
										v188 = bsl_r(v172, v187, splat(4294967295u32 as u32));
										v191 = v188;
										break 'b29;
									} else {
										v191 = splat(4294967295u32 as u32);
										break 'b29;
									}
								}
								v192 = ceq_r(v191, splat(4294967295u32 as u32));
								v193 = v192;
								v194 = bic_r(v160, v193);
								v198 = orr_r(v192, cne_r(R(core::array::from_fn(|r| vshlq_u32(v191.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
								v199 = and_r(v160, v198);
								v200 = bsl_r(v199, splat(4294967292u32 as u32), v137);
								v201 = orr_r(v138, v199);
								(v176, v177) = (v201, v200);
								break 'b28;
							} else {
								(v176, v177) = (v138, v137);
								break 'b28;
							}
						}
						v178 = bic_r(v139, v176);
						v179 = any(&v178);
						if v179 {
							v204 = bsl_r(v178, and_r(v94, splat(7)), v177);
							v55 = v204;
							break 'b5;
						} else {
							v55 = v177;
							break 'b5;
						}
					} else {
						v55 = v137;
						break 'b5;
					}
				} else {
					v55 = v95;
					break 'b5;
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v55;
}

/// `wv_given`, called.
pub(super) unsafe fn ie36b224e09a2f2ae(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v11: u32;
	let mut v27: i64;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v70: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v113: R<4>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v152: bool;
	let mut v159: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v193: R<2>;
	let mut v196: R<4>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<4>;
	let mut v223: R<4>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v229: R<2>;
	let mut v230: R<4>;
	let mut v234: R<2>;
	let mut v239: R<4>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v27 = 0i64;
		v28 = (l64(a0)[first(&v4)] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v4, v30);
		v32 = (l64(a1)[first(&v4)] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v4, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = add64(a0, splat64(184u64 as u64));
				v40 = lda_u64(v39, v4);
				v41 = add64(a0, splat64(176u64 as u64));
				v42 = lda_u64(v41, v4);
				v46 = lda_u32(add64(v42, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
				v47 = i64404c7640935b95(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v4, v40, v46);
				v48 = ceq_r(v47, splat(4294967295u32 as u32));
				v49 = v48;
				v50 = bic_r(v4, v49);
				v51 = any(&v50);
				if v51 {
					v57 = add64(a0, splat64(192u64 as u64));
					v58 = lda_u64(v57, v50);
					v59 = lda_u64(v57, v50);
					v61 = lda_u32(add64(a0, splat64(200u64 as u64)), v50);
					v63 = lda_u32(add64(v59, splat64(324u64 as u64)), v50);
					v70 = lda_u32(add64(v58, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v63, v61), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
					v77 = lda_u32(add64(a1, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v70), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
					v79 = bsl_r(v50, cne_r(v77, v47), v48);
					v82 = v79;
					break 'b6;
				} else {
					v82 = v48;
					break 'b6;
				}
			}
			'b9: {
				v83 = v82;
				v84 = bic_r(v4, v83);
				v85 = any(&v84);
				if v85 {
					v87 = add64(a0, splat64(208u64 as u64));
					v88 = add64(a0, splat64(192u64 as u64));
					v89 = lda_u64(v88, v84);
					v90 = lda_u64(v88, v84);
					v92 = lda_u32(add64(a0, splat64(200u64 as u64)), v84);
					v94 = lda_u32(add64(v90, splat64(324u64 as u64)), v84);
					v101 = lda_u32(add64(v89, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v94, v92), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v84);
					v102 = if5100fc521565f3a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v84, v87, v101);
					v104 = bsl_r(v84, ceq_r(v102, R([vdupq_n_u32(0); 2])), v82);
					v107 = v104;
					break 'b9;
				} else {
					v107 = v82;
					break 'b9;
				}
			}
			v108 = v107;
			v109 = and_r(v4, v108);
			v110 = bic_r(v4, v109);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(v39, v110);
				v120 = lda_u32(add64(v113, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v47), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v110);
				v121 = add64(a0, splat64(192u64 as u64));
				v122 = lda_u64(v121, v110);
				v123 = lda_u64(v121, v110);
				v125 = lda_u32(add64(a0, splat64(200u64 as u64)), v110);
				v127 = lda_u32(add64(v123, splat64(324u64 as u64)), v110);
				v134 = lda_u32(add64(v122, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v127, v125), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v110);
				v136 = ceq_r(v120, splat(4294967295u32 as u32));
				v137 = and_r(v110, v136);
				v138 = orr_r(v109, v137);
				v139 = bic_r(v110, v138);
				v140 = any(&v139);
				if v140 {
					(v145, v146, v147, v148, v149, v150, v151) = (v139, splat(0u32 as u32), splat(v11 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v138, splat64(v27 as u64));
					'l14: loop {
						'b19: {
							v152 = any(&v145);
							if v152 {
								v159 = lda_u64(v41, v145);
								v163 = lda_u32(add64(v159, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v145);
								v164 = bsl_r(v145, v163, v147);
								v166 = clt_r(v146, v164);
								v167 = and_r(v145, v166);
								v168 = any(&v167);
								if v168 {
									'b22: {
										v175 = bsl_r(v167, add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v146)))), v148);
										v176 = lda_u64(v41, v167);
										v179 = lda_u32(add64(v176, cat_w(v175, R([vdupq_n_u32(0); 2]))), v167);
										v180 = ceq_r(v179, splat(3u32 as u32));
										v181 = v180;
										v182 = and_r(v167, v181);
										v183 = any(&v182);
										if v183 {
											v186 = lda_u64(v39, v182);
											v187 = ic273b284abecfae1(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v182, a0, v186, v47, v120, v134, v146);
											v188 = lda_u64(v39, v182);
											v189 = lda_u64(v41, v182);
											v193 = lda_u32(add64(v189, cat_w(add_r(v175, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v182);
											v196 = ic273b284abecfae1(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v182, a0, v188, v47, v120, v134, and_r(R(core::array::from_fn(|r| vshlq_u32(v193.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
											v198 = bsl_r(v182, ne64(v187, v196), v180);
											v201 = v198;
											break 'b22;
										} else {
											v201 = v180;
											break 'b22;
										}
									}
									'b27: {
										v202 = v201;
										v203 = and_r(v167, v202);
										v204 = bsl_r(v203, splat(if false { u32::MAX } else { 0 }), v149);
										v205 = orr_r(v150, v203);
										v206 = bic_r(v167, v205);
										v207 = any(&v206);
										if v207 {
											'b28: {
												v209 = ceq_r(v179, splat(4u32 as u32));
												v211 = orr_r(v209, ceq_r(v179, splat(5u32 as u32)));
												v212 = v211;
												v213 = and_r(v206, v212);
												v214 = any(&v213);
												if v214 {
													v223 = lda_u64(v39, v213);
													v224 = ic273b284abecfae1(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v213, a0, v223, v47, v120, v134, v146);
													v225 = lda_u64(v41, v213);
													v229 = lda_u32(add64(v225, cat_w(add_r(v175, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v213);
													v230 = cat_w(v229, R([vdupq_n_u32(0); 2]));
													v234 = lda_u32(add64(v225, cat_w(add_r(v175, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v213);
													v239 = bsl_w(v213, orr_r(v230, shl64(cat_w(v234, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v151);
													v241 = bsl_r(v213, ne64(v224, v239), v211);
													(v244, v245) = (v241, v239);
													break 'b28;
												} else {
													(v244, v245) = (v211, v151);
													break 'b28;
												}
											}
											v246 = v244;
											v247 = and_r(v206, v246);
											v248 = bsl_r(v247, splat(if false { u32::MAX } else { 0 }), v204);
											v249 = orr_r(v205, v247);
											(v217, v218, v219) = (v249, v248, v245);
											break 'b27;
										} else {
											(v217, v218, v219) = (v205, v204, v151);
											break 'b27;
										}
									}
									v220 = bic_r(v167, v217);
									v221 = any(&v220);
									if v221 {
										v252 = bsl_r(v220, add_r(v146, splat(1u32 as u32)), v146);
										(v145, v146, v147, v148, v149, v150, v151) = (v220, v252, v164, v175, v218, v217, v219);
										continue 'l14;
									} else {
										(v154, v155) = (v217, v218);
										break 'b19;
									}
								} else {
									(v154, v155) = (v150, v149);
									break 'b19;
								}
							} else {
								(v154, v155) = (v150, v149);
								break 'b19;
							}
						}
						v156 = bic_r(v139, v154);
						v157 = bsl_r(v156, splat(if true { u32::MAX } else { 0 }), v155);
						v55 = v157;
						break 'b5;
					}
				} else {
					v55 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v55 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = ifd12f106034f5026(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v28, v32, a2);
			v55 = v53;
			break 'b5;
		}
	}
	return v55;
}

/// `clif_col_sealed`, called.
#[inline(never)]
pub(super) unsafe fn ie36c7355d874ba1f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<4>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v53: R<4>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: bool;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<4>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v122: R<4>;
	let mut v125: R<4>;
	let mut v126: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<4>;
	let mut v143: R<4>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<4>;
	let mut v138: R<4>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v179: R<4>;
	let mut v183: R<4>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v194: R<4>;
	let mut v197: R<4>;
	let mut v169: bool;
	let mut v201: R<4>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v212: R<4>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v225: R<4>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v232: R<4>;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v251: R<4>;
	let mut v213: R<4>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v273: R<4>;
	let mut v252: bool;
	let mut v264: R<4>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v367: R<4>;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v289: R<4>;
	let mut v293: R<4>;
	let mut v296: R<4>;
	let mut v297: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v311: R<4>;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v318: R<4>;
	let mut v319: R<4>;
	let mut v320: R<2>;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v330: R<4>;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v339: R<4>;
	let mut v343: R<4>;
	let mut v346: R<4>;
	let mut v347: R<4>;
	let mut v355: R<4>;
	let mut v373: R<2>;
	let mut v374: R<4>;
	let mut v378: R<4>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v391: R<2>;
	let mut v394: R<4>;
	let mut v398: R<4>;
	let mut v401: R<4>;
	let mut v402: R<4>;
	let mut v408: R<4>;
	let mut v409: R<2>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v418: R<4>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v427: R<4>;
	let mut v431: R<4>;
	let mut v434: R<4>;
	let mut v435: R<4>;
	let mut v443: R<4>;
	let mut v446: R<4>;
	let mut v368: R<4>;
	let mut v323: R<4>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v447: bool;
	let mut v452: R<2>;
	let mut v453: R<4>;
	let mut v457: R<4>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<4>;
	let mut v467: R<2>;
	let mut v468: R<4>;
	let mut v469: R<2>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v477: R<2>;
	let mut v482: R<4>;
	let mut v483: R<4>;
	let mut v484: R<4>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v493: R<4>;
	let mut v497: R<4>;
	let mut v500: R<4>;
	let mut v501: R<4>;
	let mut v507: R<4>;
	let mut v509: R<4>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v515: R<2>;
	let mut v518: R<4>;
	let mut v522: R<4>;
	let mut v525: R<4>;
	let mut v526: R<4>;
	let mut v532: R<4>;
	let mut v533: R<4>;
	let mut v534: R<4>;
	let mut v537: R<4>;
	let mut v542: R<4>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<4>;
	let mut v550: R<2>;
	let mut v552: R<2>;
	let mut v554: R<2>;
	let mut v557: R<4>;
	let mut v561: R<4>;
	let mut v564: R<4>;
	let mut v565: R<4>;
	let mut v571: R<4>;
	let mut v574: R<4>;
	let mut v577: R<4>;
	let mut v578: R<4>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v15 = 0u64;
		v35 = (l64(a0)[first(&v8)] as u64);
		v37 = eq64(a0, splat64(v35 as u64));
		v38 = bic_r(v8, v37);
		v39 = any(&v38);
		if v39 {
			v41 = cat_w(a2, R([vdupq_n_u32(0); 2]));
			v44 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v8);
			v48 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v49 = cat_w(v48, R([vdupq_n_u32(0); 2]));
			v53 = lda_u64(add64(a0, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
			v57 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v48, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
			v61 = cne_r(and_r(ge64(v49, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v62 = bic_r(v8, v61);
			v63 = bsl_w(v62, v57, splat64(18446744073709551615u64 as u64));
			v67 = cne_r(and_r(ceq_r(v44, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
			v68 = and_r(v8, v67);
			v69 = bic_r(v8, v67);
			v70 = bsl_w(v68, v53, splat64(0u64 as u64));
			v71 = any(&v69);
			if v71 {
				'b8: {
					v77 = add_r(a1, splat(48u32 as u32));
					v80 = lda_u32(add64(a0, cat_w(v77, R([vdupq_n_u32(0); 2]))), v69);
					v82 = v80;
					v83 = (18446744073709551608u64 as u32);
					v84 = and_r(v77, splat(v83 as u32));
					v87 = bsl_r(v69, add_r(v84, mul_r(v82, splat(8u32 as u32))), splat(0u32 as u32));
					v91 = cne_r(and_r(ceq_r(v44, splat(1u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
					v92 = and_r(v69, v91);
					v93 = bic_r(v69, v91);
					v94 = any(&v92);
					if v94 {
						v97 = mul64(v41, v49);
						v99 = lo::<2, 4>(shr64(v97, (6u64 as u32) % 64));
						v101 = and_r((lo::<2, 4>(v97)), splat(63u32 as u32));
						v103 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v99.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
						v106 = lda_u64(add64(a0, cat_w(v103, R([vdupq_n_u32(0); 2]))), v92);
						v110 = lda_u64(add64(a0, cat_w(add_r(v103, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
						v113 = shrv64(v106, and_r(lo::<2, 4>(cat_w(and_r(v101, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
						v114 = shl64(v110, (1u64 as u32) % 64);
						v122 = bsl_w(v92, add64(v53, and_r(orr_r(v113, shlv64(v114, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v101), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v63)), splat64(0u64 as u64));
						v125 = v122;
						break 'b8;
					} else {
						v125 = splat64(0u64 as u64);
						break 'b8;
					}
				}
				'b13: {
					v126 = any(&v93);
					if v126 {
						'b16: {
							v131 = cne_r(and_r(ceq_r(v44, splat(3u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
							v132 = and_r(v93, v131);
							v133 = bic_r(v93, v131);
							v134 = any(&v132);
							if v134 {
								'b17: {
									v143 = lda_u64(add64(a0, cat_w(add_r(a1, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v132);
									v147 = lda_u64(add64(a0, cat_w(add_r(a1, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v132);
									v148 = bsl_w(v132, v147, splat64(0u64 as u64));
									v151 = sar64(v143, ((16i64 as i64) as u32) % 64);
									v152 = and_r(v143, splat64(65535u64 as u64));
									v153 = mul64(v41, v151);
									v157 = bsl_w(v132, add64(v153, shr64(mul64(v41, v152), (16u64 as u32) % 64)), splat64(0u64 as u64));
									v159 = and_r(eq64(v49, splat64(0u64 as u64)), splat(1));
									v161 = bsl_w(v132, mul64(v41, v49), splat64(0u64 as u64));
									v163 = cne_r(v159, splat((0i64 as i32) as u32));
									v164 = bic_r(v132, v163);
									v165 = any(&v164);
									if v165 {
										v172 = lo::<2, 4>(shr64(v161, (6u64 as u32) % 64));
										v174 = and_r((lo::<2, 4>(v161)), splat(63u32 as u32));
										v176 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
										v179 = lda_u64(add64(a0, cat_w(v176, R([vdupq_n_u32(0); 2]))), v164);
										v183 = lda_u64(add64(a0, cat_w(add_r(v176, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v164);
										v186 = shrv64(v179, and_r(lo::<2, 4>(cat_w(and_r(v174, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
										v187 = shl64(v183, (1u64 as u32) % 64);
										v194 = bsl_w(v164, and_r(orr_r(v186, shlv64(v187, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v174), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v63), splat64(0u64 as u64));
										v197 = v194;
										break 'b17;
									} else {
										v197 = splat64(0u64 as u64);
										break 'b17;
									}
								}
								v201 = bsl_w(v132, add64(add64(add64(v53, v157), v148), v197), splat64(0u64 as u64));
								v168 = v201;
								break 'b16;
							} else {
								v168 = splat64(0u64 as u64);
								break 'b16;
							}
						}
						'b22: {
							v169 = any(&v133);
							if v169 {
								'b25: {
									v206 = cne_r(and_r(ceq_r(v44, splat(2u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
									v207 = and_r(v133, v206);
									v208 = bic_r(v133, v206);
									v209 = any(&v207);
									if v209 {
										'b27: {
											v218 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v207);
											v220 = bsl_w(v207, cat_w(v218, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
											v225 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v220)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v229 = cne_r(and_r(ge64(v220, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v230 = bic_r(v207, v229);
											v232 = bsl_w(v207, bsl_w(v230, v225, splat64(18446744073709551615u64 as u64)), splat64(0u64 as u64));
											v236 = lda_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v207);
											v237 = cat_w(v236, R([vdupq_n_u32(0); 2]));
											v238 = add_r(a1, splat(56u32 as u32));
											v241 = lda_u32(add64(a0, cat_w(v238, R([vdupq_n_u32(0); 2]))), v207);
											v243 = v241;
											v244 = and_r(v238, splat(v83 as u32));
											v247 = bsl_r(v207, add_r(v244, mul_r(v243, splat(8u32 as u32))), splat(0u32 as u32));
											v248 = bsl_w(v207, v237, splat64(0u64 as u64));
											if v209 {
												(v254, v255, v256, v257, v258, v259, v260, v261, v262) = (v207, v248, splat64(0u64 as u64), splat64(0u64 as u64), splat(v14 as u32), splat64(v15 as u64), splat64(v15 as u64), splat64(0u64 as u64), v12);
												'l26: loop {
													'b37: {
														v264 = bsl_w(v254, sub64(v255, v256), v257);
														v268 = cne_r(and_r(lt64(splat64(1u64 as u64), v264), splat(1)), splat((0i64 as i32) as u32));
														v269 = and_r(v254, v268);
														v270 = bic_r(v254, v268);
														v271 = any(&v269);
														if v271 {
															v278 = add64(v256, shr64(v264, (1u64 as u32) % 64));
															v279 = mul64(v278, v220);
															v281 = lo::<2, 4>(shr64(v279, (6u64 as u32) % 64));
															v283 = and_r((lo::<2, 4>(v279)), splat(63u32 as u32));
															v285 = bsl_r(v269, R(core::array::from_fn(|r| vshlq_u32(v281.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v258);
															v286 = add_r(v247, v285);
															v289 = lda_u64(add64(a0, cat_w(v286, R([vdupq_n_u32(0); 2]))), v269);
															v293 = lda_u64(add64(a0, cat_w(add_r(v286, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v269);
															v296 = shrv64(v289, and_r(lo::<2, 4>(cat_w(and_r(v283, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
															v297 = shl64(v293, (1u64 as u32) % 64);
															v307 = cne_r(and_r(ge64(v41, and_r(orr_r(v296, shlv64(v297, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v283), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v232)), splat(1)), splat((0i64 as i32) as u32));
															v308 = and_r(v269, v307);
															v309 = bic_r(v269, v307);
															v311 = bsl_w(v309, v256, bsl_w(v308, v278, v259));
															v313 = bsl_w(v309, v278, bsl_w(v308, v255, v260));
															v314 = bsl_w(v269, v311, v256);
															v315 = bsl_w(v269, v313, v255);
															(v318, v319, v320, v321, v322) = (v314, v315, v285, v311, v313);
															break 'b37;
														} else {
															(v318, v319, v320, v321, v322) = (v256, v255, v258, v259, v260);
															break 'b37;
														}
													}
													v323 = bsl_w(v270, v318, v261);
													v324 = orr_r(v262, v270);
													v325 = bic_r(v254, v324);
													v326 = any(&v325);
													if v326 {
														(v254, v255, v256, v257, v258, v259, v260, v261, v262) = (v325, v319, v318, v264, v320, v321, v322, v323, v324);
														continue 'l26;
													} else {
														v273 = v323;
														break 'b27;
													}
												}
											} else {
												v273 = splat64(0u64 as u64);
												break 'b27;
											}
										}
										if v209 {
											v330 = mul64(v273, v49);
											v332 = lo::<2, 4>(shr64(v330, (6u64 as u32) % 64));
											v334 = and_r((lo::<2, 4>(v330)), splat(63u32 as u32));
											v336 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v332.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v339 = lda_u64(add64(a0, cat_w(v336, R([vdupq_n_u32(0); 2]))), v207);
											v343 = lda_u64(add64(a0, cat_w(add_r(v336, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v207);
											v346 = shrv64(v339, and_r(lo::<2, 4>(cat_w(and_r(v334, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v347 = shl64(v343, (1u64 as u32) % 64);
											v355 = bsl_w(v207, add64(v53, and_r(orr_r(v346, shlv64(v347, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v334), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v63)), splat64(0u64 as u64));
											v251 = v355;
											break 'b25;
										} else {
											v251 = splat64(0u64 as u64);
											break 'b25;
										}
									} else {
										v251 = splat64(0u64 as u64);
										break 'b25;
									}
								}
								'b36: {
									v252 = any(&v208);
									if v252 {
										'b38: {
											v361 = cne_r(and_r(ceq_r(v44, splat(5u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
											v362 = and_r(v208, v361);
											v363 = bic_r(v208, v361);
											v364 = any(&v362);
											if v364 {
												v373 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v362);
												v374 = cat_w(v373, R([vdupq_n_u32(0); 2]));
												v378 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v373, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v382 = cne_r(and_r(ge64(v374, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v383 = bic_r(v362, v382);
												v384 = bsl_w(v383, v378, splat64(18446744073709551615u64 as u64));
												v385 = mul64(v41, v374);
												v387 = lo::<2, 4>(shr64(v385, (6u64 as u32) % 64));
												v389 = and_r((lo::<2, 4>(v385)), splat(63u32 as u32));
												v391 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v387.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v394 = lda_u64(add64(a0, cat_w(v391, R([vdupq_n_u32(0); 2]))), v362);
												v398 = lda_u64(add64(a0, cat_w(add_r(v391, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v362);
												v401 = shrv64(v394, and_r(lo::<2, 4>(cat_w(and_r(v389, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v402 = shl64(v398, (1u64 as u32) % 64);
												v408 = and_r(orr_r(v401, shlv64(v402, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v389), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v384);
												v409 = add_r(a1, splat(56u32 as u32));
												v412 = lda_u32(add64(a0, cat_w(v409, R([vdupq_n_u32(0); 2]))), v362);
												v414 = v412;
												v415 = and_r(v409, splat(v83 as u32));
												v417 = add_r(v415, mul_r(v414, splat(8u32 as u32)));
												v418 = mul64(v408, v49);
												v420 = lo::<2, 4>(shr64(v418, (6u64 as u32) % 64));
												v422 = and_r((lo::<2, 4>(v418)), splat(63u32 as u32));
												v424 = add_r(v417, R(core::array::from_fn(|r| vshlq_u32(v420.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v427 = lda_u64(add64(a0, cat_w(v424, R([vdupq_n_u32(0); 2]))), v362);
												v431 = lda_u64(add64(a0, cat_w(add_r(v424, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v362);
												v434 = shrv64(v427, and_r(lo::<2, 4>(cat_w(and_r(v422, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v435 = shl64(v431, (1u64 as u32) % 64);
												v443 = bsl_w(v362, add64(v53, and_r(orr_r(v434, shlv64(v435, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v422), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v63)), splat64(0u64 as u64));
												v446 = v443;
												break 'b38;
											} else {
												v446 = splat64(0u64 as u64);
												break 'b38;
											}
										}
										'b43: {
											v447 = any(&v363);
											if v447 {
												v452 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v363);
												v453 = cat_w(v452, R([vdupq_n_u32(0); 2]));
												v457 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v452, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v461 = cne_r(and_r(ge64(v453, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v462 = bic_r(v363, v461);
												v463 = bsl_w(v462, v457, splat64(18446744073709551615u64 as u64));
												v467 = lda_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v363);
												v468 = cat_w(v467, R([vdupq_n_u32(0); 2]));
												v469 = add_r(a1, splat(56u32 as u32));
												v472 = lda_u32(add64(a0, cat_w(v469, R([vdupq_n_u32(0); 2]))), v363);
												v474 = v472;
												v475 = and_r(v469, splat(v83 as u32));
												v477 = add_r(v475, mul_r(v474, splat(8u32 as u32)));
												v482 = shl64(add64(shr64(add64(mul64(v468, v49), splat64(63u64 as u64)), (6u64 as u32) % 64), splat64(1u64 as u64)), (6u64 as u32) % 64);
												v483 = shr64(v41, (7u64 as u32) % 64);
												v484 = mul64(v483, v49);
												v486 = lo::<2, 4>(shr64(v484, (6u64 as u32) % 64));
												v488 = and_r((lo::<2, 4>(v484)), splat(63u32 as u32));
												v490 = add_r(v477, R(core::array::from_fn(|r| vshlq_u32(v486.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v493 = lda_u64(add64(a0, cat_w(v490, R([vdupq_n_u32(0); 2]))), v363);
												v497 = lda_u64(add64(a0, cat_w(add_r(v490, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v363);
												v500 = shrv64(v493, and_r(lo::<2, 4>(cat_w(and_r(v488, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v501 = shl64(v497, (1u64 as u32) % 64);
												v507 = and_r(orr_r(v500, shlv64(v501, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v488), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v63);
												v509 = add64(v482, mul64(v483, v453));
												v511 = lo::<2, 4>(shr64(v509, (6u64 as u32) % 64));
												v513 = and_r((lo::<2, 4>(v509)), splat(63u32 as u32));
												v515 = add_r(v477, R(core::array::from_fn(|r| vshlq_u32(v511.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v518 = lda_u64(add64(a0, cat_w(v515, R([vdupq_n_u32(0); 2]))), v363);
												v522 = lda_u64(add64(a0, cat_w(add_r(v515, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v363);
												v525 = shrv64(v518, and_r(lo::<2, 4>(cat_w(and_r(v513, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v526 = shl64(v522, (1u64 as u32) % 64);
												v532 = and_r(orr_r(v525, shlv64(v526, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v513), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v463);
												v533 = and_r(v532, splat64(127u64 as u64));
												v534 = shr64(v532, (7u64 as u32) % 64);
												v537 = add64(v534, mul64(and_r(v41, splat64(127u64 as u64)), v533));
												v542 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v533)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v546 = cne_r(and_r(ge64(v533, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v547 = bic_r(v363, v546);
												v548 = bsl_w(v547, v542, splat64(18446744073709551615u64 as u64));
												v550 = lo::<2, 4>(shr64(v537, (6u64 as u32) % 64));
												v552 = and_r((lo::<2, 4>(v537)), splat(63u32 as u32));
												v554 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v550.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v557 = lda_u64(add64(a0, cat_w(v554, R([vdupq_n_u32(0); 2]))), v363);
												v561 = lda_u64(add64(a0, cat_w(add_r(v554, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v363);
												v564 = shrv64(v557, and_r(lo::<2, 4>(cat_w(and_r(v552, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
												v565 = shl64(v561, (1u64 as u32) % 64);
												v571 = and_r(orr_r(v564, shlv64(v565, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v552), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v548);
												v574 = bsl_w(v363, add64(add64(v53, v507), v571), v446);
												v577 = v574;
												break 'b43;
											} else {
												v577 = v446;
												break 'b43;
											}
										}
										v578 = bsl_w(v208, v577, v251);
										v367 = v578;
										break 'b36;
									} else {
										v367 = v251;
										break 'b36;
									}
								}
								v368 = bsl_w(v133, v367, v168);
								v212 = v368;
								break 'b22;
							} else {
								v212 = v168;
								break 'b22;
							}
						}
						v213 = bsl_w(v93, v212, v125);
						v137 = v213;
						break 'b13;
					} else {
						v137 = v125;
						break 'b13;
					}
				}
				v138 = bsl_w(v69, v137, v70);
				v75 = v138;
				break 'b5;
			} else {
				v75 = v70;
				break 'b5;
			}
		} else {
			v73 = i89f6d1db711224bf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v35, a1, a2);
			v75 = v73;
			break 'b5;
		}
	}
	return v75;
}

/// `bloom_word_at`, called.
pub(super) unsafe fn ie38042e4df409e50(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	v2 = k;
	v10 = ie7a688e623432f08(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])));
	v12 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10));
	v15 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v12), 1);
	v16 = lo::<2, 4>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v16), 1);
	v26 = lo::<2, 4>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
}

/// `ch_rules`, called.
pub(super) unsafe fn ie3a1eb750193272e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0)] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = any(&v14);
		if v15 {
			v17 = lda_u64(a1, v0);
			v19 = eq64(v17, splat64(18446744073709551615u64 as u64));
			v20 = bic_r(v0, v19);
			v24 = ceq_r(bsl_r(v20, (lo::<2, 4>(v17)), splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
			v25 = bic_r(v0, v24);
			v26 = any(&v25);
			if v26 {
				v32 = lda_u64(a1, v25);
				v34 = eq64(v32, splat64(18446744073709551615u64 as u64));
				v35 = bic_r(v25, v34);
				v38 = i027ba29acc579c15(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v25, a0, bsl_r(v35, (lo::<2, 4>(v32)), splat(4294967295u32 as u32)));
				v39 = bsl_r(v25, v38, splat(0u32 as u32));
				v30 = v39;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = icca004235c4bb5cf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

