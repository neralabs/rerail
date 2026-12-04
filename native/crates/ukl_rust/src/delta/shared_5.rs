//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_encwords_items_n`, called.
pub(super) unsafe fn i0a7340053b39812f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<4>;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v37);
		v39 = fla(cx.fp as u64 + 25600, 104);
		v41 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v42 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v41);
		v43 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v45 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(4u64 as u64)), v3);
		v48 = fla(cx.fp as u64 + 28928, 104);
		v50 = splat(if ((v42 == v42)) { u32::MAX } else { 0 });
		v51 = bic_r(v3, v50);
		v52 = (l64(v10)[first(&v3)] as u64);
		v54 = eq64(v10, splat64(v52 as u64));
		v55 = bic_r(v3, v54);
		v56 = orr_r(v51, v55);
		v57 = any(&v56);
		if v57 {
			i8e00af3957d9e6cb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v42 as u64), v10, v47);
			v60 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
			break 'b6;
		} else {
			ic0b26129d5253967(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v42, v52, v47);
			v64 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
			break 'b6;
		}
	}
	'b9: {
		cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v3, 104);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v69 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v71 = lda_u32(add64(v69, splat64(8u64 as u64)), v3);
		v73 = cne_r(v71, splat(0u32 as u32));
		v74 = bic_r(v3, v73);
		v75 = any(&v74);
		if v75 {
			v77 = fla(cx.fp as u64 + 25700, 104);
			v78 = ld_u32(((cx.fp as u64 + 25700)) as *const u8, iota(0), 104);
			v80 = cne_r(v78, splat(0u32 as u32));
			v81 = and_r(v74, v80);
			v82 = bic_r(v74, v80);
			v83 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 104);
			v84 = fla(cx.fp as u64 + 25660, 104);
			v85 = ld_u32(((cx.fp as u64 + 25660)) as *const u8, iota(0), 104);
			v89 = lda_u32(add64(v83, cat_w(add_r(v85, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v81);
			v91 = bsl_r(v74, bsl_r(v82, splat(0u32 as u32), v89), splat(0u32 as u32));
			v94 = v91;
			break 'b9;
		} else {
			v94 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return v94;
}

/// `state_reading`, called.
pub(super) unsafe fn i0a9a3ca1880b6308(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v50: R<4>;
	let mut v54: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v83: R<2>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 2]);
	v10 = (l64(a0)[first(&v1)] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v1, v12);
	v14 = (l64(a3)[first(&v1)] as u64);
	v16 = eq64(a3, splat64(v14 as u64));
	v17 = bic_r(v1, v16);
	v18 = orr_r(v13, v17);
	v19 = any(&v18);
	if v19 {
		sta_u64(a3, v1, splat64(0u64 as u64));
		v22 = add64(a3, splat64(8u64 as u64));
		sta_u64(v22, v1, splat64(0u64 as u64));
		v24 = add64(a3, splat64(16u64 as u64));
		sta_u64(v24, v1, splat64(0u64 as u64));
		(v29, v30, v31) = (v1, a1, v6);
		'l3: loop {
			v32 = any(&v29);
			if v32 {
				v35 = cne_r(v30, splat(4294967295u32 as u32));
				v36 = and_r(v29, v35);
				v37 = any(&v36);
				if v37 {
					'b10: {
						v40 = fla(cx.fp as u64 + 6656, 80);
						v41 = fla(cx.fp as u64 + 9216, 80);
						v42 = (l64(a0)[first(&v36)] as u64);
						v44 = eq64(a0, splat64(v42 as u64));
						v45 = bic_r(v36, v44);
						v46 = any(&v45);
						if v46 {
							iabb93d5334a46cc7(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v36, a0, v30);
							v50 = fla(cx.fp as u64 + 20992, 80);
							cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v36, 80);
							break 'b10;
						} else {
							ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v36, v42, v30);
							v54 = fla(cx.fp as u64 + 20992, 80);
							cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v36, 80);
							break 'b10;
						}
					}
					'b15: {
						cpy(at((cx.fp as u64 + 6656), iota(0), 80), at((cx.fp as u64 + 9216), iota(0), 80), &v36, 80);
						v58 = fla(cx.fp as u64 + 6720, 80);
						v59 = cne_r(ld_u8(((cx.fp as u64 + 6720)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
						v61 = ceq_r(v59, R([vdupq_n_u32(0); 2]));
						v62 = and_r(v36, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v65 = ic4dcd56bc724483b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v62, v40, a2, a3);
								v67 = ceq_r(v65, R([vdupq_n_u32(0); 2]));
								v68 = and_r(v62, v67);
								v69 = any(&v68);
								if v69 {
									sta_u64(a3, v68, splat64(0u64 as u64));
									sta_u64(v22, v68, splat64(0u64 as u64));
									sta_u64(v24, v68, splat64(0u64 as u64));
									break 'b16;
								} else {
									break 'b16;
								}
							}
							v83 = orr_r(v31, v62);
							v72 = v83;
							break 'b15;
						} else {
							v72 = v31;
							break 'b15;
						}
					}
					v73 = bic_r(v36, v72);
					v74 = fla(cx.fp as u64 + 6708, 80);
					v75 = ld_u32(((cx.fp as u64 + 6708)) as *const u8, iota(0), 80);
					v76 = bsl_r(v73, v75, v30);
					(v29, v30, v31) = (v73, v76, v72);
					continue 'l3;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	} else {
		i1fafaf27b7aab6b4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, a2, v14);
		return ;
	}
}

/// `drop_parts_clear`'s chunk of every lane.
pub(super) unsafe fn i0ad544ed9ab5286f(cx: Cx) {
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
	i44ccc18589eea32c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_held_before`, called.
#[inline]
pub(super) unsafe fn i0adaee311c3af6d1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	v0 = k;
	v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a5), splat(2u32 as u32))));
	v17 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v14), 1);
	v18 = iaaa3aa97def39081(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v0, a0, a2, a3, a4, v17);
	return v18;
}

/// `docs_of_docs_of_items_inner`, called.
pub(super) unsafe fn i0af4cf9666a414f1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v35: u32;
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
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words2(v141)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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

/// `clif_f16_checkpoint`, called.
pub(super) unsafe fn i0b12af8cc09235ac(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v20: R<4>;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = ibf19862febecc379(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
		v15 = ib8e5b1b4eced0d51(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
		v20 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v15, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), splat(v13 as u32)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return and_r(v20, splat64(v30 as u64));
}

/// `ch_arity`, called.
pub(super) unsafe fn i0b3590fc25a1aeb9(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: i64, a3: i64, a4: i64) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v25: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v25 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla(cx.fp as u64 + 8192, 368);
			v18 = (cx.fp as u64 + 19968);
			id4c4d36638eb6c39(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v13, 0u32, a1, 1u32, a2);
			v20 = (cx.fp as u64 + 63488);
			{ let f = [(v20 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v18 as u64) as *mut u8, 368); }
			cpy(at((cx.fp as u64 + 8192), iota(0), 368), [(v18 as u64); 8], &v0, 368);
			v23 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v17);
			(v27, v28, v29) = (v0, v23, splat(0u32 as u32));
			'l4: loop {
				v30 = any(&v27);
				if v30 {
					v33 = cne_r(v28, splat(4294967295u32 as u32));
					v34 = and_r(v27, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v34, a0, v13, v28, 2u32);
							v39 = eq64(v38, splat64(a3 as u64));
							v40 = v39;
							v41 = and_r(v34, v40);
							v42 = any(&v41);
							if v42 {
								v45 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v41, a0, v13, v28, 3u32);
								v47 = bsl_r(v41, eq64(v45, splat64(a4 as u64)), v39);
								v50 = v47;
								break 'b11;
							} else {
								v50 = v39;
								break 'b11;
							}
						}
						v51 = v50;
						v52 = and_r(v34, v51);
						v54 = bsl_r(v52, add_r(v29, splat(1u32 as u32)), v29);
						if v35 {
							v56 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v34, v17);
							v57 = bsl_r(v34, v56, v28);
							(v27, v28, v29) = (v34, v57, v54);
							continue 'l4;
						} else {
							v25 = v54;
							break 'b3;
						}
					} else {
						v25 = v29;
						break 'b3;
					}
				} else {
					v25 = v29;
					break 'b3;
				}
			}
		}
	}
	return v25;
}

/// `intern_scan_items`'s chunk of every lane.
pub(super) unsafe fn i0b4b36664a69fd94(cx: Cx) {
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
	iea93adf3af1040ba(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ic_data`, called.
#[inline]
pub(super) unsafe fn i0b9b152169375139(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v3: R<2>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((48u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(48u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `names_of`, called.
pub(super) unsafe fn i0badb52197f4731e(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v47: R<2>;
	'b5: {
		v0 = k;
		v8 = i780b44dd83e59cea(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla(cx.fp as u64 + 768, 56);
		v11 = fla(cx.fp as u64 + 2560, 24);
		i884d8cd1c4c8ceb2(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
		v13 = fla(cx.fp as u64 + 7168, 24);
		cpy(at((cx.fp as u64 + 2560), iota(0), 24), at((cx.fp as u64 + 7168), iota(0), 24), &v0, 24);
		cpy(at((cx.fp as u64 + 768), iota(0), 56), at((cx.fp as u64 + 2560), iota(0), 24), &v0, 24);
		v16 = fla(cx.fp as u64 + 817, 56);
		v17 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words2(iota(0)); stj_u8(v0, and_r(orr_r(v17, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64 + 817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v21 = fla(cx.fp as u64 + 816, 56);
		v22 = cne_r(ld_u8(((cx.fp as u64 + 817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v23 = v22;
		v24 = bic_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = cge_r(v9, splat(51u32 as u32));
				v28 = v27;
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					v42 = i90cc753a6a298d12(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v29, a0, a1);
					v43 = bsl_r(v29, v42, v27);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v27;
					break 'b6;
				}
			}
			v47 = bsl_r(v24, v46, v22);
			v33 = v47;
			break 'b5;
		} else {
			v33 = v22;
			break 'b5;
		}
	}
	{ let i = words2(iota(0)); stj_u8(v0, and_r(v33, splat(1)), |j| (((cx.fp as u64 + 816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 818, 56);
	v37 = ib5a161e7a839d431(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, splat64(a0 as u64), a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words2(iota(0)); stj_u8(v0, and_r(v37, splat(1)), |j| (((cx.fp as u64 + 818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 3584, 56);
	cpy(at((cx.fp as u64 + 3584), iota(0), 56), at((cx.fp as u64 + 768), iota(0), 56), &v0, 56);
	return ;
}

/// `merge_encwords_inner`, called.
pub(super) unsafe fn i0bb4900835f51474(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v78: R<4>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: R<4>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: u64;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v146: R<4>;
	let mut v150: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: R<4>;
	let mut v182: R<4>;
	let mut v186: R<4>;
	let mut v187: u64;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: u64;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: u64;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v205: R<4>;
	let mut v209: R<4>;
	v6 = k;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 73728);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v6, v57);
		v59 = bic_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words2(v55)[first(&v59)] as u32);
				v65 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(8u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				'b12: {
					v123 = fla(cx.fp as u64 + 19968, 216);
					v124 = fla(cx.fp as u64 + 26880, 216);
					v125 = (l64(v72)[first(&v120)] as u64);
					v126 = (l64(v78)[first(&v120)] as u64);
					ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v125, v126, false);
					v128 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v120, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v120, 216);
					v131 = fla(cx.fp as u64 + 33792, 64);
					v132 = add64(v72, splat64(4u64 as u64));
					v133 = lda_u32(v132, v120);
					v134 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v133);
					v135 = fla(cx.fp as u64 + 20180, 216);
					v136 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v137 = fla(cx.fp as u64 + 35840, 64);
					v138 = (l64(v134)[first(&v120)] as u64);
					v140 = eq64(v134, splat64(v138 as u64));
					v141 = bic_r(v120, v140);
					v142 = any(&v141);
					if v142 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v134, v136);
						v146 = fla(cx.fp as u64 + 59904, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v120, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v138, v136);
						v150 = fla(cx.fp as u64 + 59904, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v120, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v120, 64);
					v154 = lda_u32(v132, v120);
					v155 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v154);
					v156 = fla(cx.fp as u64 + 38144, 104);
					v158 = lda_u32(add64(v72, splat64(8u64 as u64)), v120);
					v159 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v158);
					v160 = fla(cx.fp as u64 + 56832, 64);
					cpy(at((cx.fp as u64 + 56832), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v120, 64);
					v162 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 64);
					v164 = lda_u32(add64(v162, splat64(4u64 as u64)), v120);
					v165 = fla(cx.fp as u64 + 41472, 104);
					v166 = (l64(v159)[first(&v120)] as u64);
					v168 = eq64(v159, splat64(v166 as u64));
					v169 = bic_r(v120, v168);
					v170 = (l64(v123)[first(&v120)] as u64);
					v172 = eq64(v123, splat64(v170 as u64));
					v173 = bic_r(v120, v172);
					v174 = orr_r(v169, v173);
					v175 = any(&v174);
					if v175 {
						i8e00af3957d9e6cb(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v159, v123, v164);
						v178 = fla(cx.fp as u64 + 82944, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v120, 104);
						break 'b15;
					} else {
						ic0b26129d5253967(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v166, v170, v164);
						v182 = fla(cx.fp as u64 + 82944, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v120, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v120, 104);
					v186 = fla(cx.fp as u64 + 44800, 360);
					v187 = (l64(v131)[first(&v120)] as u64);
					v189 = eq64(v131, splat64(v187 as u64));
					v190 = bic_r(v120, v189);
					v191 = orr_r(v173, v190);
					v192 = (l64(v155)[first(&v120)] as u64);
					v194 = eq64(v155, splat64(v192 as u64));
					v195 = bic_r(v120, v194);
					v196 = orr_r(v191, v195);
					v197 = (l64(v156)[first(&v120)] as u64);
					v199 = eq64(v156, splat64(v197 as u64));
					v200 = bic_r(v120, v199);
					v201 = orr_r(v196, v200);
					v202 = any(&v201);
					if v202 {
						i31a07c89d030b6c1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v123, v131, v155, v156);
						v205 = fla(cx.fp as u64 + 89088, 360);
						cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v120, 360);
						break 'b18;
					} else {
						id6fb7d4026ccd2f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v170, v187, v192, v197);
						v209 = fla(cx.fp as u64 + 89088, 360);
						cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v120, 360);
						break 'b18;
					}
				}
				ia9c1699733d37640(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v186, v155, v91);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i77a4679368ee56c1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `clif_f17_end_of`, called.
pub(super) unsafe fn i0bbbb9317221944a(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0)] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = ia3e2eb3891e28267(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = i37fe3bb7b703ff8c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i870b4e3e08bdcead(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `chains_finish`'s chunk of every lane.
pub(super) unsafe fn i0bbc42e515212309(cx: Cx) {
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
	i221413b0bafbe94e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_region`, called.
pub(super) unsafe fn i0bc5040a13468cb9(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v0: R<2>;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v38: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v66: u32;
	v0 = k;
	v20 = (((a0 as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	v24 = v20.wrapping_add(((v22 as u64)));
	v25 = (((v24 as u64)) as *const u32).read_unaligned();
	v26 = v22.wrapping_add(64u32);
	v28 = v26.wrapping_add(v25.wrapping_mul(32u32));
	(((v20.wrapping_add(((v28 as u64))) as u64)) as *mut u32).write_unaligned(a1);
	(((v20.wrapping_add(((v28.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a2);
	v38 = v20.wrapping_add(((v28.wrapping_add(8u32) as u64)));
	v41 = v20.wrapping_add(((v22.wrapping_add(4u32) as u64)));
	v42 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v42);
	(((v20.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	(((v20.wrapping_add(((v28.wrapping_add(16u32) as u64))) as u64)) as *mut u32).write_unaligned(a4);
	(((v20.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *mut u32).write_unaligned(a5);
	(((v20.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a6);
	(((v20.wrapping_add(((v28.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(a7);
	(((v24 as u64)) as *mut u32).write_unaligned(v25.wrapping_add(1u32));
	v66 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v41 as u64)) as *mut u32).write_unaligned(v66.wrapping_add(a2));
	return ;
}

/// `po_bound`, called.
pub(super) unsafe fn i0c060a7a8e5f9692(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>) -> R<2> {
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
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v88: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v46: R<2>;
	let mut v94: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v83: R<2>;
	let mut v118: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v130: bool;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v160: R<2>;
	let mut v138: R<4>;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v156: R<2>;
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
			v30 = i0b3590fc25a1aeb9(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v4, a0, v22, v24, v29, v29);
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
								v54 = i31ec147be34dee18(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v50, a0, v22, v24, v29, v29, v39);
								v55 = cne_r(v54, splat(4294967295u32 as u32));
								v56 = v55;
								v57 = and_r(v50, v56);
								v58 = any(&v57);
								if v58 {
									v61 = cat_w(v54, R([vdupq_n_u32(0); 2]));
									v62 = fla(cx.fp as u64 + 10240, 8);
									v63 = if78ebcb067d3ab91(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v57, splat64(a0 as u64), splat64(v22 as u64), v61, v62);
									v65 = bsl_r(v57, ceq_r(v63, splat(1u32 as u32)), v55);
									v68 = v65;
									break 'b18;
								} else {
									v68 = v55;
									break 'b18;
								}
							}
							v69 = v68;
							v70 = and_r(v50, v69);
							v71 = fla(cx.fp as u64 + 10240, 8);
							v72 = ld64n((cx.fp as u64 + 10240) as u64);
							v75 = and_r(v68, eq64(v72, a2));
							v76 = and_r(v50, v75);
							v77 = bsl_r(v76, splat(if true { u32::MAX } else { 0 }), v40);
							v78 = orr_r(v41, v76);
							v79 = bic_r(v50, v78);
							v80 = any(&v79);
							if v80 {
								v83 = bsl_r(v79, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40, v41) = (v79, v83, v77, v78);
								continue 'l3;
							} else {
								(v44, v45) = (v78, v77);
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
			(v90, v91, v92, v93) = (v33, splat(0u32 as u32), v34, v35);
			'l12: loop {
				'b21: {
					v94 = any(&v90);
					if v94 {
						v102 = clt_r(v91, splat(v26 as u32));
						v103 = and_r(v90, v102);
						v104 = any(&v103);
						if v104 {
							'b27: {
								v111 = eq64(and_r(shrv64(a3, and_r(lo::<2, 4>(cat_w(v91, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
								v112 = and_r(v103, v111);
								v113 = bic_r(v103, v112);
								v114 = bic_r(v113, v92);
								v115 = any(&v114);
								if v115 {
									v118 = if9316a91147efd6b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v114, a0, a1, v91);
									(v126, v127, v128, v129) = (v114, splat(0u32 as u32), v93, v92);
									'l26: loop {
										v130 = any(&v126);
										if v130 {
											v133 = clt_r(v127, v118);
											v134 = and_r(v126, v133);
											v135 = any(&v134);
											if v135 {
												v138 = fla(cx.fp as u64 + 10240, 8);
												v139 = (words2(v127)[first(&v134)] as u32);
												v140 = ib245c340deb12909(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v134, splat64(a0 as u64), splat64(a1 as u64), v91, v139, v138);
												v141 = ceq_r(v140, splat(1u32 as u32));
												v142 = v141;
												v143 = and_r(v134, v142);
												v144 = ld64n((cx.fp as u64 + 10240) as u64);
												v147 = and_r(v141, eq64(v144, a2));
												v148 = and_r(v134, v147);
												v149 = bsl_r(v148, splat(if true { u32::MAX } else { 0 }), v128);
												v150 = orr_r(v129, v148);
												v151 = bic_r(v134, v150);
												v152 = any(&v151);
												if v152 {
													v156 = bsl_r(v151, add_r(v127, splat(1u32 as u32)), v127);
													(v126, v127, v128, v129) = (v151, v156, v149, v150);
													continue 'l26;
												} else {
													(v121, v122) = (v150, v149);
													break 'b27;
												}
											} else {
												(v121, v122) = (v129, v128);
												break 'b27;
											}
										} else {
											(v121, v122) = (v129, v128);
											break 'b27;
										}
									}
								} else {
									(v121, v122) = (v92, v93);
									break 'b27;
								}
							}
							v123 = bic_r(v103, v121);
							v124 = any(&v123);
							if v124 {
								v160 = bsl_r(v123, add_r(v91, splat(1u32 as u32)), v91);
								(v90, v91, v92, v93) = (v123, v160, v121, v122);
								continue 'l12;
							} else {
								(v96, v97) = (v121, v122);
								break 'b21;
							}
						} else {
							(v96, v97) = (v92, v93);
							break 'b21;
						}
					} else {
						(v96, v97) = (v92, v93);
						break 'b21;
					}
				}
				v98 = bic_r(v33, v96);
				v99 = bsl_r(v98, splat(if false { u32::MAX } else { 0 }), v97);
				v88 = v99;
				break 'b13;
			}
		} else {
			v88 = v35;
			break 'b13;
		}
	}
	return v88;
}

/// `kill_place`, called.
pub(super) unsafe fn i0c1b060b052988c4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v37: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v68: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v97: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v72: R<2>;
	v0 = k;
	v8 = 0u32;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(v12); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(a4); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), a4);
	v18 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v21 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v18), 1);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33, v34) = (v0, v14, splat(v8 as u32), v23);
	'l1: loop {
		'b6: {
			v35 = any(&v31);
			if v35 {
				v40 = clt_r(v32, v29);
				v41 = and_r(v31, v40);
				v42 = any(&v41);
				if v42 {
					'b10: {
						v46 = ceq_r(v32, v16);
						v47 = and_r(v41, v46);
						v48 = bic_r(v41, v47);
						v49 = any(&v48);
						if v49 {
							v54 = clt_r(sub_r(v29, v32), a4);
							v55 = and_r(v48, v54);
							v56 = bic_r(v48, v54);
							v57 = bsl_r(v55, v29, v33);
							v59 = bsl_r(v56, add_r(v32, a4), v57);
							(v65, v66, v67) = (v48, v32, v59);
							'l9: loop {
								'b17: {
									v68 = any(&v65);
									if v68 {
										v75 = clt_r(v66, v67);
										v76 = and_r(v65, v75);
										v77 = any(&v76);
										if v77 {
											v81 = R(core::array::from_fn(|r| vshlq_u32(add_r(v66, v67).0[r], vdupq_n_s32(-1))));
											v83 = add_r(a2, mul_r(splat(4u32 as u32), v81));
											v86 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v76, v83), 1);
											v87 = i62230c9b63899235(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v76, a0, v86, v21);
											v88 = v87;
											v89 = and_r(v76, v88);
											v90 = bic_r(v76, v88);
											v92 = bsl_r(v89, add_r(v81, splat(1u32 as u32)), v66);
											v93 = bsl_r(v90, v81, v67);
											(v65, v66, v67) = (v76, v92, v93);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v72 = bsl_r(v48, add_r(v34, sub_r(v66, v32)), v34);
								(v62, v63) = (v59, v72);
								break 'b10;
							}
						} else {
							(v62, v63) = (v33, v34);
							break 'b10;
						}
					}
					if v42 {
						v97 = bsl_r(v41, add_r(v32, a4), v32);
						(v31, v32, v33, v34) = (v41, v97, v62, v63);
						continue 'l1;
					} else {
						v37 = v63;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `i128_max`, called.
pub(super) unsafe fn i0cba071281cdb38e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v4: R<4>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v4 = add64(a0, splat64(8u64 as u64));
	v5 = lda_u64(v4, v0);
	v6 = add64(a1, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = lt64s(v5, v7);
	v9 = v8;
	v10 = bic_r(v0, v9);
	v11 = lda_u64(v4, v10);
	v12 = lda_u64(v6, v10);
	v13 = eq64(v11, v12);
	v14 = v13;
	v15 = and_r(v10, v14);
	v16 = lda_u64(a0, v15);
	v17 = lda_u64(a1, v15);
	v20 = orr_r(v8, and_r(v13, lt64(v16, v17)));
	v21 = fla(cx.fp as u64 + 3328, 16);
	v22 = v20;
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	{ let i = words2(iota(0)); stj_u64(v0, bsl_w(v24, v26, v25), |j| (((cx.fp as u64 + 3328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 3336, 16);
	v30 = lda_u64(v6, v23);
	v31 = lda_u64(v4, v24);
	{ let i = words2(iota(0)); stj_u64(v0, bsl_w(v24, v31, v30), |j| (((cx.fp as u64 + 3336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 4096, 16);
	cpy(at((cx.fp as u64 + 4096), iota(0), 16), at((cx.fp as u64 + 3328), iota(0), 16), &v0, 16);
	v36 = fla(cx.fp as u64 + 1024, 16);
	cpy(at((cx.fp as u64 + 1024), iota(0), 16), at((cx.fp as u64 + 4096), iota(0), 16), &v0, 16);
	v38 = fla(cx.fp as u64 + 1536, 16);
	cpy(at((cx.fp as u64 + 1536), iota(0), 16), at((cx.fp as u64 + 1024), iota(0), 16), &v0, 16);
	return ;
}

/// `order_passes_more`, called.
pub(super) unsafe fn i0cdc3355d0379ccb(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v41: u32;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a3)[first(&v1)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 144);
				v24 = fla(cx.fp as u64 + 12032, 144);
				v25 = any(&v15);
				if v25 {
					if11b99370ec6e953(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, a1, a2);
					v32 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v1, 144);
					break 'b6;
				} else {
					i5f79f815a7db2ca9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v12, a1, a2);
					v36 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v1, 144);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v1, 144);
			v41 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v42 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, splat(v41 as u32));
			v43 = fla(cx.fp as u64 + 7552, 144);
			v44 = ld_u32(((cx.fp as u64 + 7552)) as *const u8, iota(0), 144);
			v45 = fla(cx.fp as u64 + 7532, 144);
			v46 = ld_u32(((cx.fp as u64 + 7532)) as *const u8, iota(0), 144);
			v48 = add64(v42, cat_w(v44, R([vdupq_n_u32(0); 2])));
			v49 = lda_u32(v48, v1);
			v51 = cge_r(v49, v46);
			v52 = and_r(v1, v51);
			v53 = bic_r(v1, v52);
			v54 = any(&v53);
			if v54 {
				v56 = mul_r(splat(16u32 as u32), v49);
				sta_u32(v48, v53, v56);
				v60 = add64(v42, cat_w(add_r(v44, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
				v61 = lda_u32(v60, v53);
				sta_u32(v60, v53, eor_r(v61, splat(1u32 as u32)));
				v65 = bsl_r(v53, clt_r(v56, v46), splat(if false { u32::MAX } else { 0 }));
				v29 = v65;
				break 'b5;
			} else {
				v29 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v27 = i3d89f0d6a166260e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `xt_of`, called.
pub(super) unsafe fn i0d005b3f023a81e0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) {
	let mut v0: R<2>;
	let mut v9: R<4>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<4>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	'b3: {
		v0 = k;
		v9 = fla(cx.fp as u64 + 8192, 280);
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a2)[first(&v0)] as u64);
		v21 = eq64(a2, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a3)[first(&v0)] as u64);
		v26 = eq64(a3, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a5)[first(&v0)] as u64);
		v31 = eq64(a5, splat64(v29 as u64));
		v32 = bic_r(v0, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			ied80495d42b27efc(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v0, a0, a1, a2, a3, a4, a5, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			v37 = fla(cx.fp as u64 + 45568, 280);
			cpy(at((cx.fp as u64 + 8192), iota(0), 280), at((cx.fp as u64 + 45568), iota(0), 280), &v0, 280);
			break 'b3;
		} else {
			id23599ad4c499e91(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v0, v10, v14, v19, v24, a4, v29, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v41 = fla(cx.fp as u64 + 45568, 280);
			cpy(at((cx.fp as u64 + 8192), iota(0), 280), at((cx.fp as u64 + 45568), iota(0), 280), &v0, 280);
			break 'b3;
		}
	}
	v44 = fla(cx.fp as u64 + 17408, 280);
	cpy(at((cx.fp as u64 + 17408), iota(0), 280), at((cx.fp as u64 + 8192), iota(0), 280), &v0, 280);
	return ;
}

/// `probe_bound`, called.
pub(super) unsafe fn i0d5bacf138649a56(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v12: R<2>;
	let mut v15: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: u64;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v81: R<4>;
	let mut v85: R<4>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v136: R<2>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v238: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v161: R<4>;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v179: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v191: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v193: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v263: R<4>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v194: R<2>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v289: bool;
	let mut v227: R<4>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<4>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v291: R<2>;
	let mut v311: R<4>;
	let mut v312: R<4>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v318: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v336: R<2>;
	let mut v351: bool;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v401: R<4>;
	let mut v403: R<4>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<4>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v353: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v421: bool;
	let mut v376: bool;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v435: u32;
	let mut v436: R<4>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v454: bool;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<4>;
	let mut v518: R<4>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<4>;
	let mut v524: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v465: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v532: R<4>;
	let mut v534: R<4>;
	let mut v538: R<2>;
	let mut v539: R<4>;
	let mut v541: R<4>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: bool;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v473: R<4>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v481: R<4>;
	let mut v487: R<2>;
	let mut v489: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v562: R<4>;
	let mut v563: R<4>;
	let mut v564: R<4>;
	let mut v565: u64;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<4>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v493: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v503: R<2>;
	let mut v573: R<4>;
	let mut v577: R<4>;
	let mut v592: bool;
	let mut v581: R<4>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v585: R<2>;
	let mut v606: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v506: R<2>;
	let mut v614: u32;
	let mut v615: R<4>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v625: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v602: R<2>;
	let mut v604: R<2>;
	let mut v633: bool;
	let mut v644: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v652: R<4>;
	let mut v656: R<2>;
	let mut v658: R<2>;
	let mut v660: R<4>;
	let mut v666: R<2>;
	let mut v668: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v672: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<4>;
	let mut v677: R<2>;
	let mut v682: bool;
	let mut v691: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: bool;
	let mut v684: R<4>;
	let mut v711: R<2>;
	let mut v698: R<4>;
	let mut v699: u32;
	let mut v700: R<4>;
	let mut v702: R<4>;
	let mut v703: R<4>;
	let mut v685: R<4>;
	let mut v686: u32;
	let mut v687: R<4>;
	let mut v689: R<2>;
	let mut v707: R<2>;
	'b4: {
		v12 = k;
		v15 = 0u32;
		v31 = 0u64;
		v32 = (l64(a0)[first(&v12)] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v12, v34);
		v36 = any(&v35);
		if v36 {
			v39 = lda_u32(add64(a0, splat64(308u64 as u64)), v12);
			(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v12, v39, splat(v15 as u32), splat64(v31 as u64), splat(0u32 as u32), splat64(v31 as u64), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32));
			'l3: loop {
				v63 = any(&v45);
				if v63 {
					v66 = cne_r(v46, splat(4294967295u32 as u32));
					v67 = and_r(v45, v66);
					v68 = any(&v67);
					if v68 {
						'b11: {
							v71 = fla(cx.fp as u64 + 768, 80);
							v72 = fla(cx.fp as u64 + 3328, 80);
							v73 = (l64(a0)[first(&v67)] as u64);
							v75 = eq64(a0, splat64(v73 as u64));
							v76 = bic_r(v67, v75);
							v77 = any(&v76);
							if v77 {
								iabb93d5334a46cc7(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v67, a0, v46);
								v81 = fla(cx.fp as u64 + 17920, 80);
								cpy(at((cx.fp as u64 + 3328), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v67, 80);
								break 'b11;
							} else {
								ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v67, v73, v46);
								v85 = fla(cx.fp as u64 + 17920, 80);
								cpy(at((cx.fp as u64 + 3328), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v67, 80);
								break 'b11;
							}
						}
						cpy(at((cx.fp as u64 + 768), iota(0), 80), at((cx.fp as u64 + 3328), iota(0), 80), &v67, 80);
						v89 = fla(cx.fp as u64 + 816, 80);
						v90 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
						v91 = fla(cx.fp as u64 + 812, 80);
						v92 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
						v93 = sub_r(v90, v92);
						v94 = fla(cx.fp as u64 + 820, 80);
						v95 = ld_u32(((cx.fp as u64 + 820)) as *const u8, iota(0), 80);
						v96 = bsl_r(v67, v95, v46);
						cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64 + 768), iota(0), 80), &v67, 80);
						v100 = ceq_r(v93, splat(0u32 as u32));
						v101 = and_r(v67, v100);
						v102 = bic_r(v67, v101);
						v103 = any(&v102);
						if v103 {
							'b18: {
								v105 = fla(cx.fp as u64 + 832, 80);
								v106 = cne_r(ld_u8(((cx.fp as u64 + 832)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
								v107 = v106;
								v108 = and_r(v102, v107);
								v109 = any(&v108);
								if v109 {
									'b19: {
										v112 = add64(a0, splat64(304u64 as u64));
										v113 = lda_u32(v112, v108);
										v115 = cne_r(v113, splat(0u32 as u32));
										v116 = and_r(v108, v115);
										v117 = bic_r(v108, v115);
										v118 = any(&v116);
										if v118 {
											v130 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
											v132 = lda_u64(add64(a0, splat64(280u64 as u64)), v116);
											v136 = bsl_r(v116, and_r((lo::<2, 4>(shr64(v132, (0u64 as u32) % 64))), splat(15u32 as u32)), v47);
											v141 = lda_u64(add64(v130, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v136)), R([vdupq_n_u32(0); 2]))), v116);
											v142 = bsl_w(v116, v141, v48);
											(v145, v146) = (v142, v136);
											break 'b19;
										} else {
											(v145, v146) = (v48, v47);
											break 'b19;
										}
									}
									v147 = bsl_w(v117, splat64(0u64 as u64), v145);
									v149 = eq64(v147, splat64(0u64 as u64));
									v150 = and_r(v108, v149);
									v152 = bsl_r(v150, add_r(v49, v93), v49);
									v153 = orr_r(v101, v150);
									v154 = bic_r(v108, v153);
									v155 = any(&v154);
									if v155 {
										v157 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
										v159 = lda_u32(add64(v157, splat64(632u64 as u64)), v154);
										v161 = v147;
										v169 = bsl_w(v154, mul64(shr64(add64(add64(v161, mul64(splat64(4u64 as u64), add64(cat_w(v159, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v50);
										v170 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
										v171 = id089bf0b1e29a071(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v154, a0, 0u32);
										v179 = bsl_r(v154, and_r((lo::<2, 4>(shr64(mul64(v171, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v159), v51);
										v185 = lda_u32(add64(v170, add64(v147, cat_w(mul_r(splat(4u32 as u32), v179), R([vdupq_n_u32(0); 2])))), v154);
										(v188, v189, v190) = (v154, v185, v152);
										'l26: loop {
											'b34: {
												v191 = any(&v188);
												if v191 {
													v197 = cne_r(v189, splat(0u32 as u32));
													v198 = and_r(v188, v197);
													v199 = any(&v198);
													if v199 {
														'b41: {
															v202 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
															v204 = sub_r(add_r(v202, v189), splat(1u32 as u32));
															v205 = lda_u32(v112, v198);
															v206 = i15a730909b907fa0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v198, a0, v71, v204, v205);
															v207 = ceq_r(v206, splat((0i64 as i32) as u32));
															v208 = v207;
															v209 = and_r(v198, v208);
															v210 = any(&v209);
															if v210 {
																v213 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
																v216 = iaf6ba7895734d37e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v209, a0, v71, sub_r(add_r(v213, v189), splat(1u32 as u32)));
																v218 = bsl_r(v209, ceq_r(v216, R([vdupq_n_u32(0); 2])), v207);
																v221 = v218;
																break 'b41;
															} else {
																v221 = v207;
																break 'b41;
															}
														}
														v222 = v221;
														v223 = and_r(v198, v222);
														v225 = bsl_r(v223, add_r(v190, splat(1u32 as u32)), v190);
														if v199 {
															v227 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
															v234 = lda_u32(add64(v227, add64(v169, cat_w(mul_r(splat(4u32 as u32), sub_r(v189, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])))), v198);
															v235 = bsl_r(v198, v234, v189);
															(v188, v189, v190) = (v198, v235, v225);
															continue 'l26;
														} else {
															v193 = v225;
															break 'b34;
														}
													} else {
														v193 = v190;
														break 'b34;
													}
												} else {
													v193 = v190;
													break 'b34;
												}
											}
											v194 = orr_r(v153, v154);
											(v121, v122, v123, v124, v125, v126) = (v194, v193, v146, v147, v169, v179);
											break 'b18;
										}
									} else {
										(v121, v122, v123, v124, v125, v126) = (v153, v152, v146, v147, v50, v51);
										break 'b18;
									}
								} else {
									(v121, v122, v123, v124, v125, v126) = (v101, v49, v47, v48, v50, v51);
									break 'b18;
								}
							}
							v127 = bic_r(v102, v121);
							v128 = any(&v127);
							if v128 {
								'b27: {
									v238 = add64(a0, splat64(304u64 as u64));
									v239 = lda_u32(v238, v127);
									v240 = cne_r(v239, splat(0u32 as u32));
									v241 = v240;
									v242 = and_r(v127, v241);
									v243 = any(&v242);
									if v243 {
										v246 = i611a7e471f276d01(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v242, a0, v46);
										v248 = bsl_r(v242, ceq_r(v246, R([vdupq_n_u32(0); 2])), v240);
										v251 = v248;
										break 'b27;
									} else {
										v251 = v240;
										break 'b27;
									}
								}
								v252 = v251;
								v253 = and_r(v127, v252);
								v254 = orr_r(v121, v253);
								v255 = bic_r(v127, v254);
								v256 = any(&v255);
								if v256 {
									v258 = iee3393f8c39f80d1(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v255, a0, v71);
									v259 = v258;
									v260 = and_r(v255, v259);
									v261 = add64(a0, splat64(332u64 as u64));
									v262 = lda_u32(v261, v260);
									v263 = add64(a0, splat64(328u64 as u64));
									v264 = lda_u32(v263, v260);
									v267 = bsl_r(v260, add_r(v122, sub_r(v262, v264)), v122);
									v268 = orr_r(v254, v260);
									v269 = bic_r(v255, v268);
									v270 = any(&v269);
									if v270 {
										v273 = lda_u32(v238, v269);
										v275 = ceq_r(v273, splat(0u32 as u32));
										v276 = and_r(v269, v275);
										v278 = bsl_r(v276, add_r(v267, v93), v267);
										v279 = orr_r(v268, v276);
										v280 = bic_r(v269, v279);
										v281 = any(&v280);
										if v281 {
											(v286, v287, v288) = (v280, splat(0u32 as u32), v52);
											'l42: loop {
												'b49: {
													v289 = any(&v286);
													if v289 {
														'b50: {
															v298 = lda_u32(v238, v286);
															v299 = clt_r(v287, v298);
															v300 = v299;
															v301 = and_r(v286, v300);
															v302 = fla(cx.fp as u64 + 824, 80);
															v303 = ld_u32(((cx.fp as u64 + 824)) as *const u8, iota(0), 80);
															v305 = and_r(v299, clt_r(v287, v303));
															v306 = v305;
															v307 = and_r(v286, v306);
															v308 = any(&v307);
															if v308 {
																v311 = fla(cx.fp as u64 + 792, 80);
																v312 = ld_u64(((cx.fp as u64 + 792)) as *const u8, iota(0), 80);
																v315 = lda_u8(add64(v312, cat_w(v287, R([vdupq_n_u32(0); 2]))), v307);
																v316 = v315;
																v318 = lda_u64(add64(a0, splat64(280u64 as u64)), v307);
																v324 = bsl_r(v307, and_r((lo::<2, 4>(shrv64(v318, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v287), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v288);
																v326 = bsl_r(v307, ceq_r(v316, v324), v305);
																(v329, v330) = (v326, v324);
																break 'b50;
															} else {
																(v329, v330) = (v305, v288);
																break 'b50;
															}
														}
														v331 = v329;
														v332 = and_r(v286, v331);
														v333 = any(&v332);
														if v333 {
															v336 = bsl_r(v332, add_r(v287, splat(1u32 as u32)), v287);
															(v286, v287, v288) = (v332, v336, v330);
															continue 'l42;
														} else {
															v291 = v330;
															break 'b49;
														}
													} else {
														v291 = v288;
														break 'b49;
													}
												}
												'b56: {
													v292 = lda_u32(v238, v280);
													v294 = ceq_r(v287, v292);
													v295 = and_r(v280, v294);
													v296 = any(&v295);
													if v296 {
														v339 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
														v340 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
														(v348, v349, v350) = (v295, v339, v340);
														'l55: loop {
															'b63: {
																v351 = any(&v348);
																if v351 {
																	v356 = clt_r(v349, v350);
																	v357 = and_r(v348, v356);
																	v358 = any(&v357);
																	if v358 {
																		v362 = R(core::array::from_fn(|r| vshlq_u32(add_r(v349, v350).0[r], vdupq_n_s32(-1))));
																		v363 = i15a730909b907fa0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v357, a0, v71, v362, v287);
																		v365 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v363.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v366 = and_r(v357, v365);
																		v367 = bic_r(v357, v365);
																		v369 = bsl_r(v366, add_r(v362, splat(1u32 as u32)), v349);
																		v370 = bsl_r(v367, v362, v350);
																		(v348, v349, v350) = (v357, v369, v370);
																		continue 'l55;
																	} else {
																		break 'b63;
																	}
																} else {
																	break 'b63;
																}
															}
															v353 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
															(v373, v374, v375) = (v295, v349, v353);
															'l65: loop {
																'b75: {
																	v376 = any(&v373);
																	if v376 {
																		v384 = clt_r(v374, v375);
																		v385 = and_r(v373, v384);
																		v386 = any(&v385);
																		if v386 {
																			v390 = R(core::array::from_fn(|r| vshlq_u32(add_r(v374, v375).0[r], vdupq_n_s32(-1))));
																			v391 = i15a730909b907fa0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v385, a0, v71, v390, v287);
																			v393 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v391.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																			v394 = and_r(v385, v393);
																			v395 = bic_r(v385, v393);
																			v397 = bsl_r(v394, add_r(v390, splat(1u32 as u32)), v374);
																			v398 = bsl_r(v395, v390, v375);
																			(v373, v374, v375) = (v385, v397, v398);
																			continue 'l65;
																		} else {
																			break 'b75;
																		}
																	} else {
																		break 'b75;
																	}
																}
																v380 = bsl_r(v295, add_r(v278, sub_r(v374, v349)), v278);
																v381 = orr_r(v279, v295);
																(v343, v344) = (v381, v380);
																break 'b56;
															}
														}
													} else {
														(v343, v344) = (v279, v278);
														break 'b56;
													}
												}
												v345 = bic_r(v280, v343);
												v346 = any(&v345);
												if v346 {
													v401 = fla(cx.fp as u64 + 9216, 80);
													cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 768), iota(0), 80), &v345, 80);
													v403 = fla(cx.fp as u64 + 9280, 80);
													v404 = cne_r(ld_u8(((cx.fp as u64 + 9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
													v405 = v404;
													v406 = and_r(v345, v405);
													v407 = bic_r(v345, v405);
													v408 = bsl_r(v406, splat(0u32 as u32), v53);
													v409 = ld_u64(((cx.fp as u64 + 9216)) as *const u8, iota(0), 80);
													v411 = lda_u32(add64(v409, splat64(36u64 as u64)), v407);
													v412 = bsl_r(v407, v411, v408);
													v413 = bsl_r(v345, v412, v54);
													(v416, v417, v418, v419, v420) = (v345, splat(0u32 as u32), splat(4294967295u32 as u32), v55, v56);
													'l64: loop {
														'b72: {
															v421 = any(&v416);
															if v421 {
																v427 = clt_r(v417, v413);
																v430 = and_r(v427, ceq_r(v418, splat(4294967295u32 as u32)));
																v431 = and_r(v416, v430);
																v432 = any(&v431);
																if v432 {
																	v435 = (words2(v417)[first(&v431)] as u32);
																	v436 = ib8659f7e7c6c2fee(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v431, v71, v435);
																	v438 = lda_u32(add64(v436, splat64(4u64 as u64)), v431);
																	v439 = ceq_r(v438, splat(2u32 as u32));
																	v440 = v439;
																	v441 = and_r(v431, v440);
																	v443 = lda_u32(add64(v436, splat64(0u64 as u64)), v441);
																	v444 = lda_u32(v238, v441);
																	v446 = and_r(v439, cge_r(v443, v444));
																	(v449, v450, v451, v452, v453) = (v431, splat(0u32 as u32), v446, v419, v420);
																	'l76: loop {
																		'b85: {
																			v454 = any(&v449);
																			if v454 {
																				v465 = lda_u32(v238, v449);
																				v468 = and_r(clt_r(v450, v465), v451);
																				v469 = and_r(v449, v468);
																				v470 = any(&v469);
																				if v470 {
																					v473 = add64(v436, splat64(8u64 as u64));
																					v477 = lda_u16(add64(v473, cat_w(mul_r(splat(2u32 as u32), v450), R([vdupq_n_u32(0); 2]))), v469);
																					v479 = bsl_r(v469, v477, v452);
																					v481 = lda_u64(add64(a0, splat64(280u64 as u64)), v469);
																					v487 = bsl_r(v469, and_r((lo::<2, 4>(shrv64(v481, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v450), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v453);
																					v489 = bsl_r(v469, ceq_r(v479, v487), v451);
																					if v470 {
																						v493 = bsl_r(v469, add_r(v450, splat(1u32 as u32)), v450);
																						(v449, v450, v451, v452, v453) = (v469, v493, v489, v479, v487);
																						continue 'l76;
																					} else {
																						(v456, v457, v458) = (v489, v479, v487);
																						break 'b85;
																					}
																				} else {
																					(v456, v457, v458) = (v451, v452, v453);
																					break 'b85;
																				}
																			} else {
																				(v456, v457, v458) = (v451, v452, v453);
																				break 'b85;
																			}
																		}
																		'b96: {
																			v460 = ceq_r(v456, R([vdupq_n_u32(0); 2]));
																			v461 = and_r(v431, v460);
																			v462 = bic_r(v431, v461);
																			v463 = any(&v462);
																			if v463 {
																				i2d18b11ba4c1c3d0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v462, a0, v436);
																				v497 = lda_u32(v261, v462);
																				v498 = lda_u32(v263, v462);
																				v500 = bsl_r(v462, sub_r(v497, v498), v418);
																				v503 = v500;
																				break 'b96;
																			} else {
																				v503 = v418;
																				break 'b96;
																			}
																		}
																		if v432 {
																			v506 = bsl_r(v431, add_r(v417, splat(1u32 as u32)), v417);
																			(v416, v417, v418, v419, v420) = (v431, v506, v503, v457, v458);
																			continue 'l64;
																		} else {
																			(v423, v424, v425) = (v503, v457, v458);
																			break 'b72;
																		}
																	}
																} else {
																	(v423, v424, v425) = (v418, v419, v420);
																	break 'b72;
																}
															} else {
																(v423, v424, v425) = (v418, v419, v420);
																break 'b72;
															}
														}
														if v346 {
															'b88: {
																v509 = ceq_r(v423, splat(4294967295u32 as u32));
																v510 = v509;
																v511 = and_r(v345, v510);
																v512 = lda_u32(v238, v511);
																v514 = and_r(v509, ceq_r(v512, splat(1u32 as u32)));
																v515 = v514;
																v516 = and_r(v345, v515);
																v517 = fla(cx.fp as u64 + 800, 80);
																v518 = ld_u64(((cx.fp as u64 + 800)) as *const u8, iota(0), 80);
																v520 = and_r(v514, ne64(v518, splat64(0u64 as u64)));
																v521 = v520;
																v522 = and_r(v345, v521);
																v523 = fla(cx.fp as u64 + 808, 80);
																v524 = ld_u32(((cx.fp as u64 + 808)) as *const u8, iota(0), 80);
																v527 = and_r(v520, cne_r(v524, splat(2u32 as u32)));
																v528 = and_r(v345, v527);
																v529 = any(&v528);
																if v529 {
																	v532 = ld_u64(((cx.fp as u64 + 800)) as *const u8, iota(0), 80);
																	v534 = lda_u64(add64(a0, splat64(280u64 as u64)), v528);
																	v538 = bsl_r(v528, and_r((lo::<2, 4>(shr64(v534, (0u64 as u32) % 64))), splat(15u32 as u32)), v57);
																	v539 = ie683718d4ef0de9e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v528, v532, v538);
																	v541 = v539;
																	v543 = ne64(v541, splat64(0u64 as u64));
																	v544 = and_r(v528, v543);
																	v545 = any(&v544);
																	if v545 {
																		'b97: {
																			v562 = fla(cx.fp as u64 + 7168, 8);
																			v563 = id089bf0b1e29a071(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v544, a0, 0u32);
																			v564 = fla(cx.fp as u64 + 7424, 8);
																			v565 = (l64(v541)[first(&v544)] as u64);
																			v567 = eq64(v541, splat64(v565 as u64));
																			v568 = bic_r(v544, v567);
																			v569 = any(&v568);
																			if v569 {
																				i47258c492e92bd70(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v544, v541, v563);
																				v573 = fla(cx.fp as u64 + 10752, 8);
																				cpy(at((cx.fp as u64 + 7424), iota(0), 8), at((cx.fp as u64 + 10752), iota(0), 8), &v544, 8);
																				break 'b97;
																			} else {
																				ic8983afed1aaf506(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v544, v565, v563);
																				v577 = fla(cx.fp as u64 + 10752, 8);
																				cpy(at((cx.fp as u64 + 7424), iota(0), 8), at((cx.fp as u64 + 10752), iota(0), 8), &v544, 8);
																				break 'b97;
																			}
																		}
																		cpy(at((cx.fp as u64 + 7168), iota(0), 8), at((cx.fp as u64 + 7424), iota(0), 8), &v544, 8);
																		v581 = fla(cx.fp as u64 + 7172, 8);
																		v582 = ld_u32(((cx.fp as u64 + 7172)) as *const u8, iota(0), 8);
																		v583 = ld_u32(((cx.fp as u64 + 7168)) as *const u8, iota(0), 8);
																		v585 = bsl_r(v544, sub_r(v582, v583), v423);
																		(v548, v549) = (v585, v538);
																		break 'b88;
																	} else {
																		(v548, v549) = (v423, v538);
																		break 'b88;
																	}
																} else {
																	(v548, v549) = (v423, v57);
																	break 'b88;
																}
															}
															cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 768), iota(0), 80), &v345, 80);
															v551 = cne_r(ld_u8(((cx.fp as u64 + 9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
															v552 = v551;
															v553 = and_r(v345, v552);
															v554 = bic_r(v345, v552);
															v555 = bsl_r(v553, splat(0u32 as u32), v58);
															v556 = ld_u64(((cx.fp as u64 + 9216)) as *const u8, iota(0), 80);
															v558 = lda_u32(add64(v556, splat64(36u64 as u64)), v554);
															v559 = bsl_r(v554, v558, v555);
															v560 = bsl_r(v345, v559, v59);
															(v587, v588, v589, v590, v591) = (v345, splat(0u32 as u32), v548, v60, v61);
															'l95: loop {
																'b104: {
																	v592 = any(&v587);
																	if v592 {
																		v606 = clt_r(v588, v560);
																		v609 = and_r(v606, ceq_r(v589, splat(4294967295u32 as u32)));
																		v610 = and_r(v587, v609);
																		v611 = any(&v610);
																		if v611 {
																			v614 = (words2(v588)[first(&v610)] as u32);
																			v615 = ib8659f7e7c6c2fee(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v610, v71, v614);
																			v617 = lda_u32(add64(v615, splat64(4u64 as u64)), v610);
																			v618 = ceq_r(v617, splat(0u32 as u32));
																			v619 = v618;
																			v620 = and_r(v610, v619);
																			v622 = lda_u32(add64(v615, splat64(0u64 as u64)), v620);
																			v623 = lda_u32(v238, v620);
																			v625 = and_r(v618, ceq_r(v622, v623));
																			(v628, v629, v630, v631, v632) = (v610, splat(0u32 as u32), v625, v590, v591);
																			'l105: loop {
																				'b110: {
																					v633 = any(&v628);
																					if v633 {
																						v644 = lda_u32(v238, v628);
																						v647 = and_r(clt_r(v629, v644), v630);
																						v648 = and_r(v628, v647);
																						v649 = any(&v648);
																						if v649 {
																							v652 = add64(v615, splat64(8u64 as u64));
																							v656 = lda_u16(add64(v652, cat_w(mul_r(splat(2u32 as u32), v629), R([vdupq_n_u32(0); 2]))), v648);
																							v658 = bsl_r(v648, v656, v631);
																							v660 = lda_u64(add64(a0, splat64(280u64 as u64)), v648);
																							v666 = bsl_r(v648, and_r((lo::<2, 4>(shrv64(v660, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v629), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v632);
																							v668 = bsl_r(v648, ceq_r(v658, v666), v630);
																							if v649 {
																								v672 = bsl_r(v648, add_r(v629, splat(1u32 as u32)), v629);
																								(v628, v629, v630, v631, v632) = (v648, v672, v668, v658, v666);
																								continue 'l105;
																							} else {
																								(v635, v636, v637) = (v668, v658, v666);
																								break 'b110;
																							}
																						} else {
																							(v635, v636, v637) = (v630, v631, v632);
																							break 'b110;
																						}
																					} else {
																						(v635, v636, v637) = (v630, v631, v632);
																						break 'b110;
																					}
																				}
																				'b116: {
																					v639 = ceq_r(v635, R([vdupq_n_u32(0); 2]));
																					v640 = and_r(v610, v639);
																					v641 = bic_r(v610, v640);
																					v642 = any(&v641);
																					if v642 {
																						(v679, v680, v681) = (v641, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
																						'l115: loop {
																							'b123: {
																								v682 = any(&v679);
																								if v682 {
																									v691 = lda_u32(v238, v679);
																									v693 = clt_r(v680, v691);
																									v694 = and_r(v679, v693);
																									v695 = any(&v694);
																									if v695 {
																										v698 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
																										v699 = (words2(v680)[first(&v694)] as u32);
																										v700 = id089bf0b1e29a071(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v694, a0, v699);
																										v702 = ie813978ce3be84b1(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v694, v698, 0u32, v681, v700);
																										v703 = bsl_w(v694, v702, v681);
																										if v695 {
																											v707 = bsl_r(v694, add_r(v680, splat(1u32 as u32)), v680);
																											(v679, v680, v681) = (v694, v707, v703);
																											continue 'l115;
																										} else {
																											v684 = v703;
																											break 'b123;
																										}
																									} else {
																										v684 = v681;
																										break 'b123;
																									}
																								} else {
																									v684 = v681;
																									break 'b123;
																								}
																							}
																							v685 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
																							v686 = (words2(v588)[first(&v641)] as u32);
																							v687 = i60f67929296d798f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v641, v685, 0u32, v686, v684);
																							v689 = bsl_r(v641, (lo::<2, 4>(v687)), v589);
																							v677 = v689;
																							break 'b116;
																						}
																					} else {
																						v677 = v589;
																						break 'b116;
																					}
																				}
																				if v611 {
																					v711 = bsl_r(v610, add_r(v588, splat(1u32 as u32)), v588);
																					(v587, v588, v589, v590, v591) = (v610, v711, v677, v636, v637);
																					continue 'l95;
																				} else {
																					(v594, v595, v596) = (v677, v636, v637);
																					break 'b104;
																				}
																			}
																		} else {
																			(v594, v595, v596) = (v589, v590, v591);
																			break 'b104;
																		}
																	} else {
																		(v594, v595, v596) = (v589, v590, v591);
																		break 'b104;
																	}
																}
																v598 = ceq_r(v594, splat(4294967295u32 as u32));
																v599 = and_r(v345, v598);
																v600 = bic_r(v345, v598);
																v602 = bsl_r(v600, v594, bsl_r(v599, v93, v62));
																v604 = bsl_r(v345, add_r(v344, v602), v344);
																(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v604, v125, v126, v291, v412, v413, v424, v425, v549, v559, v560, v595, v596, v602);
																continue 'l3;
															}
														} else {
															(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v344, v125, v126, v291, v412, v413, v424, v425, v57, v58, v59, v60, v61, v62);
															continue 'l3;
														}
													}
												} else {
													(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v344, v125, v126, v291, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62);
													continue 'l3;
												}
											}
										} else {
											(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v278, v125, v126, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62);
											continue 'l3;
										}
									} else {
										(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v267, v125, v126, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62);
										continue 'l3;
									}
								} else {
									(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v122, v125, v126, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62);
									continue 'l3;
								}
							} else {
								(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v123, v124, v122, v125, v126, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62);
								continue 'l3;
							}
						} else {
							(v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v67, v96, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62);
							continue 'l3;
						}
					} else {
						v43 = v49;
						break 'b4;
					}
				} else {
					v43 = v49;
					break 'b4;
				}
			}
		} else {
			v41 = icb3b68ccbfdf0544(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v12, v32);
			v43 = v41;
			break 'b4;
		}
	}
	return v43;
}

/// `delta_set_grid`, called.
pub(super) unsafe fn i0dbac3a01379c123(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v1: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		(((a0.wrapping_add((((0u32.wrapping_add(v11) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(a2);
		v20 = 64u32.wrapping_add(3u32.wrapping_mul(v11));
		v23 = a0.wrapping_add((((v20 as u64)).wrapping_mul(4u64)));
		if ((v13 != 0u32)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = a2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
			v31 = v29;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v31);
	(((a0.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	(((a0.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

