//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_first`, called.
pub(super) unsafe fn ida715cf302824fec(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b5: {
		v0 = k;
		v12 = ceq_r(a1, splat(1u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = ceq_r(a1, splat(2u32 as u32));
				v19 = and_r(v14, v18);
				v20 = any(&v19);
				if v20 {
					v25 = a0.wrapping_add(8u64);
					v26 = (((v25 as u64)) as *const u64).read_unaligned();
					v27 = a0.wrapping_add(32u64);
					v28 = (((v25 as u64)) as *const u64).read_unaligned();
					v29 = i34f11e61ee891e47(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v19, v26, v27, v28, a2);
					v30 = bsl_r(v19, v29, a2);
					v31 = orr_r(v13, v19);
					(v34, v35) = (v31, v30);
					break 'b6;
				} else {
					(v34, v35) = (v13, a2);
					break 'b6;
				}
			}
			v36 = bic_r(v14, v34);
			v38 = ceq_r(a1, splat(3u32 as u32));
			v39 = and_r(v36, v38);
			v40 = bsl_r(v39, splat(0u32 as u32), v35);
			v41 = orr_r(v34, v39);
			v42 = bic_r(v36, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v40);
			v23 = v43;
			break 'b5;
		} else {
			v23 = a2;
			break 'b5;
		}
	}
	return v23;
}

/// `consolidate_encruns`'s chunk of every lane.
pub(super) unsafe fn ida75d22b24704408(cx: Cx) {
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
	i27b129677150f405(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_gate_lowest_inner`, called.
pub(super) unsafe fn idabc9ac21c19a1cb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v74: R<4>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<4>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	v5 = k;
	v45 = (l64(a3)[first(&v5)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v5, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7936);
		v52 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37888);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v57 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v5, a5, a3, a27);
		v59 = ceq_r(v57, splat(4294967295u32 as u32));
		v60 = and_r(v5, v59);
		v61 = bic_r(v5, v60);
		v62 = any(&v61);
		if v62 {
			'b7: {
				v66 = (words2(v57)[first(&v61)] as u32);
				v67 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v61, a5, a3, v66);
				v69 = lda_u32(add64(a3, splat64(12u64 as u64)), v61);
				v74 = bsl_w(v61, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v57, v69), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = mul64(cat_w(mul_r(v57, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v82 = bsl_w(v61, add64(splat64(a4 as u64), v80), splat64(a4 as u64));
				v84 = bsl_w(v61, add64(splat64(a5 as u64), v80), splat64(a5 as u64));
				v87 = add_r(mul_r(sub_r(splat(a27 as u32), v67), splat(8u32 as u32)), a28);
				v88 = lda_u32(a3, v61);
				v93 = lda_u32(add64(v82, mul64(cat_w(add_r(splat(0u32 as u32), v88), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v61);
				v94 = cge_r(v87, v93);
				v95 = v94;
				v96 = bic_r(v61, v95);
				v97 = any(&v96);
				if v97 {
					v101 = lda_u32(add64(v84, splat64(360u64 as u64)), v96);
					v102 = cne_r(v101, splat(0u32 as u32));
					v103 = v102;
					v104 = bic_r(v96, v103);
					v106 = lda_u32(add64(v84, splat64(364u64 as u64)), v104);
					v109 = bsl_r(v96, orr_r(v102, cne_r(v106, splat(0u32 as u32))), v94);
					v112 = v109;
					break 'b7;
				} else {
					v112 = v94;
					break 'b7;
				}
			}
			v113 = v112;
			v114 = and_r(v61, v113);
			v115 = orr_r(v60, v114);
			v116 = bic_r(v61, v115);
			v117 = any(&v116);
			if v117 {
				v120 = lda_u32(add64(v74, splat64(4u64 as u64)), v116);
				v121 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v51, v120);
				v122 = mul_r(splat(8u32 as u32), v87);
				v128 = lda_u32(add64(v121, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v122, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v116);
				v130 = ceq_r(v128, splat(1u32 as u32));
				v131 = and_r(v116, v130);
				v132 = any(&v131);
				if v132 {
					v135 = add64(v121, splat64(372u64 as u64));
					v141 = lda_u32(add64(v121, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v122, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v131);
					{ let a = l64(v135); let xs = words2(sub_r(splat(4294967295u32 as u32), v141)); let ys = [0; 8]; let b = bits(&v131); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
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
	} else {
		i7a6cf9569d4c0ef8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_sort_items_n`, called.
pub(super) unsafe fn idad1e42003fff86e(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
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
	let mut v40: R<4>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<4>;
	let mut v58: R<4>;
	let mut v62: u32;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v68: u32;
	let mut v69: R<4>;
	let mut v71: u32;
	let mut v72: R<4>;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: bool;
	'b5: {
		v3 = k;
		v12 = (l64(a0)[first(&v3)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = (l64(a3)[first(&v3)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 216);
				v24 = fla(cx.fp as u64 + 14336, 216);
				v25 = any(&v15);
				if v25 {
					i8b684ae52a7876f5(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, a1, a2, true);
					v32 = fla(cx.fp as u64 + 46592, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46592), iota(0), 216), &v3, 216);
					break 'b6;
				} else {
					ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v12, a1, a2, true);
					v36 = fla(cx.fp as u64 + 46592, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46592), iota(0), 216), &v3, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
				v40 = fla(cx.fp as u64 + 21248, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7636, 216);
				v45 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v46 = fla(cx.fp as u64 + 23296, 64);
				v47 = (l64(v43)[first(&v3)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v3, v49);
				v51 = any(&v50);
				if v51 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v43, v45);
					v54 = fla(cx.fp as u64 + 29696, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29696), iota(0), 64), &v3, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v47, v45);
					v58 = fla(cx.fp as u64 + 29696, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29696), iota(0), 64), &v3, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
			v62 = (((v41 as u64)) as *const u32).read_unaligned();
			v63 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, splat(v62 as u32));
			v64 = i6039b3dc8c58490d(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v23, v40, a5);
			v65 = fla(cx.fp as u64 + 7616, 216);
			v66 = ld_u64(((cx.fp as u64 + 7616)) as *const u8, iota(0), 216);
			v68 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v69 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, splat(v68 as u32));
			v71 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v72 = add64(v63, splat64(432u64 as u64));
			v73 = (((cx.fp as u64 + 7616).wrapping_add(first(&v3) as u64 * 216)) as *const u64).read_unaligned();
			v74 = (l64(v69)[first(&v3)] as u64);
			v75 = (l64(v72)[first(&v3)] as u64);
			v76 = iacb4a8913bef66fa(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v73, v74, v71, v75);
			v29 = v64;
			break 'b5;
		} else {
			v27 = ic8610561f94dcb4a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `consolidate_passes_again_inner`, called.
pub(super) unsafe fn idb014b275323b256(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v5: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v137: R<4>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v196: R<2>;
	let mut v173: R<2>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v181: R<4>;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: u32;
	v5 = k;
	v34 = R([vdupq_n_u32(0); 2]);
	v36 = 0u32;
	v44 = (l64(a3)[first(&v5)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v5, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7680);
		v51 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v57 = cne_r(a27, splat(0u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			(v66, v67, v68, v69) = (v59, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
			'l5: loop {
				'b10: {
					v70 = any(&v66);
					if v70 {
						v74 = lda_u32(add64(a3, splat64(8u64 as u64)), v66);
						v76 = clt_r(v67, v74);
						v77 = and_r(v66, v76);
						v78 = any(&v77);
						if v78 {
							'b15: {
								v84 = mul_r(v67, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v86 = mul64(cat_w(v84, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v87 = add64(splat64(a4 as u64), v86);
								v88 = add64(splat64(a5 as u64), v86);
								v89 = lda_u32(a3, v77);
								v94 = lda_u32(add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v89), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v77);
								v95 = ceq_r(v94, splat(0u32 as u32));
								v96 = v95;
								v97 = bic_r(v77, v96);
								v98 = any(&v97);
								if v98 {
									v102 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v97, v84), 4);
									v103 = cne_r(v102, splat(0u32 as u32));
									v104 = v103;
									v105 = bic_r(v97, v104);
									v107 = ld_u32(base_on(&v105, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v105, v84), 4);
									v110 = bsl_r(v97, orr_r(v103, cne_r(v107, splat(0u32 as u32))), v95);
									v113 = v110;
									break 'b15;
								} else {
									v113 = v95;
									break 'b15;
								}
							}
							'b18: {
								v114 = v113;
								v115 = and_r(v77, v114);
								v116 = any(&v115);
								if v116 {
									v118 = (l64(v87)[first(&v115)] as u64);
									ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v115, v118, a3, 0u32);
									v122 = v115;
									break 'b18;
								} else {
									v122 = v34;
									break 'b18;
								}
							}
							'b23: {
								v123 = bic_r(v77, v122);
								v124 = bic_r(v123, v58);
								v125 = any(&v124);
								if v125 {
									'b24: {
										v127 = add64(a3, splat64(12u64 as u64));
										v128 = lda_u32(v127, v124);
										v132 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v128), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v133 = add64(a3, splat64(16u64 as u64));
										v134 = lda_u32(v133, v124);
										v137 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v134), R([vdupq_n_u32(0); 2])));
										v138 = (l64(v132)[first(&v124)] as u64);
										v139 = (l64(v137)[first(&v124)] as u64);
										v140 = (l64(v87)[first(&v124)] as u64);
										v141 = (l64(v88)[first(&v124)] as u64);
										v142 = i88bb22ebbd9e82a0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, splat64(v50 as u64), v138, v139, a3, v140, v141);
										v143 = lda_u32(a3, v124);
										v147 = add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v143), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v148 = v142;
										v149 = and_r(v124, v148);
										v150 = bic_r(v124, v148);
										v152 = bsl_r(v150, splat(0u32 as u32), bsl_r(v149, splat(1u32 as u32), v68));
										sta_u32(v147, v124, v152);
										v154 = any(&v149);
										if v154 {
											v162 = lda_u32(a3, v149);
											v166 = add64(v87, mul64(cat_w(add_r(splat(160u32 as u32), v162), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v167 = lda_u32(v166, v149);
											sta_u32(v166, v149, add_r(v167, splat(1u32 as u32)));
											break 'b24;
										} else {
											break 'b24;
										}
									}
									'b29: {
										if v154 {
											v173 = lda_u32(v127, v149);
											v177 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v173), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v178 = lda_u32(v133, v149);
											v181 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v178), R([vdupq_n_u32(0); 2])));
											v182 = (l64(v177)[first(&v149)] as u64);
											v183 = (l64(v181)[first(&v149)] as u64);
											v184 = (l64(v87)[first(&v149)] as u64);
											v185 = (l64(v88)[first(&v149)] as u64);
											v186 = i6c4dc064eb606c02(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v149, splat64(v50 as u64), v182, v183, a3, v184, v185);
											v187 = bsl_r(v149, v186, v69);
											v190 = v187;
											break 'b29;
										} else {
											v190 = v69;
											break 'b29;
										}
									}
									v191 = bsl_r(v150, splat(0u32 as u32), v190);
									v192 = (words2(v191)[first(&v124)] as u32);
									ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, v140, a3, v192);
									(v157, v158) = (v152, v191);
									break 'b23;
								} else {
									(v157, v158) = (v68, v69);
									break 'b23;
								}
							}
							v159 = bic_r(v77, v58);
							v160 = any(&v159);
							if v160 {
								v196 = bsl_r(v159, add_r(v67, splat(1u32 as u32)), v67);
								(v66, v67, v68, v69) = (v159, v196, v157, v158);
								continue 'l5;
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
				if v60 {
					i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		i8701c04f4de42e1b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `clif_tape_number`, called.
pub(super) unsafe fn idb156b0e1a278a0e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i80d3cac610327a0f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i5481569c92cd442b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `merge_rowsout_items_n`, called.
pub(super) unsafe fn idb30d9d4aa91742a(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<4>;
	let mut v41: R<4>;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<4>;
	let mut v63: R<4>;
	let mut v67: u32;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v80: R<4>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: u64;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v92: R<4>;
	let mut v96: R<4>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v103: R<4>;
	let mut v107: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v126: R<4>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v151: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	'b5: {
		v2 = k;
		v17 = (l64(a0)[first(&v2)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = (l64(a3)[first(&v2)] as u64);
		v23 = eq64(a3, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = fla(cx.fp as u64 + 7424, 216);
				v29 = fla(cx.fp as u64 + 14336, 216);
				v30 = any(&v20);
				if v30 {
					i8b684ae52a7876f5(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, false);
					v37 = fla(cx.fp as u64 + 59904, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v2, 216);
					break 'b6;
				} else {
					ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v17, a1, a2, false);
					v41 = fla(cx.fp as u64 + 59904, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v2, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
				v45 = fla(cx.fp as u64 + 21248, 64);
				v46 = a1.wrapping_add(4u64);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, splat(v47 as u32));
				v49 = fla(cx.fp as u64 + 7636, 216);
				v50 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v51 = fla(cx.fp as u64 + 23296, 64);
				v52 = (l64(v48)[first(&v2)] as u64);
				v54 = eq64(v48, splat64(v52 as u64));
				v55 = bic_r(v2, v54);
				v56 = any(&v55);
				if v56 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v48, v50);
					v59 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v52, v50);
					v63 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
			v67 = (((v46 as u64)) as *const u32).read_unaligned();
			v68 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, splat(v67 as u32));
			v69 = fla(cx.fp as u64 + 39936, 64);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
			v71 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v2);
			v75 = cne_r(v73, splat(0u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = any(&v76);
			if v77 {
				'b14: {
					cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v76, 64);
					v80 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
					v82 = lda_u32(add64(v80, splat64(0u64 as u64)), v76);
					v83 = fla(cx.fp as u64 + 25600, 216);
					v84 = (l64(v28)[first(&v76)] as u64);
					v86 = eq64(v28, splat64(v84 as u64));
					v87 = bic_r(v76, v86);
					v88 = any(&v87);
					if v88 {
						i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v28);
						v92 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v76, 216);
						break 'b14;
					} else {
						i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v84);
						v96 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v76, 216);
						break 'b14;
					}
				}
				'b17: {
					v99 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
					v100 = fla(cx.fp as u64 + 32512, 216);
					if v88 {
						i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v28);
						v103 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v76, 216);
						break 'b17;
					} else {
						i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v84);
						v107 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v76, 216);
						break 'b17;
					}
				}
				v111 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v112 = add_r(v99, v111);
				cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v76, 64);
				v114 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
				v116 = lda_u32(add64(v114, splat64(4u64 as u64)), v76);
				v117 = mul_r(v112, v116);
				v119 = cgt_r(v82, v117);
				v120 = bic_r(v76, v119);
				v121 = bsl_r(v120, v117, v82);
				v122 = fla(cx.fp as u64 + 7608, 216);
				v123 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 216);
				v124 = i7df0cbc09f811e47(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v123);
				cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v76, 64);
				v126 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
				v128 = lda_u32(add64(v126, splat64(4u64 as u64)), v76);
				v131 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v128, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v133, v134) = (v76, splat(1u32 as u32));
				'l18: loop {
					'b23: {
						v135 = any(&v133);
						if v135 {
							v145 = clt_r(v134, v131);
							v146 = and_r(v133, v145);
							v147 = any(&v146);
							if v147 {
								v151 = bsl_r(v146, mul_r(v134, splat(2u32 as u32)), v134);
								(v133, v134) = (v146, v151);
								continue 'l18;
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
					v137 = mul_r(v124, v134);
					v139 = cgt_r(v121, v137);
					v140 = bic_r(v76, v139);
					v142 = bsl_r(v76, bsl_r(v140, v137, v121), splat(0u32 as u32));
					v34 = v142;
					break 'b5;
				}
			} else {
				v34 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v32 = ib841bfc1d8b83595(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v17, a1, a2, v21, a4, a5);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `layer_part`, called.
pub(super) unsafe fn idb3abdeec941cbcd(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: i64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v31: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	'b4: {
		v1 = k;
		v8 = 0i64;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v1);
			v19 = lda_u32(add64(v17, splat64(8u64 as u64)), v1);
			v20 = lda_u64(v16, v1);
			v21 = i219cdbd088e2bff7(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v20);
			(v27, v28, v29, v30) = (v1, v19, v21, splat64(v8 as u64));
			'l3: loop {
				'b9: {
					v31 = any(&v27);
					if v31 {
						v39 = clt_r(v28, v29);
						v40 = and_r(v27, v39);
						v41 = any(&v40);
						if v41 {
							v45 = R(core::array::from_fn(|r| vshlq_u32(add_r(v28, v29).0[r], vdupq_n_s32(-1))));
							v46 = lda_u64(v16, v40);
							v47 = i45efb9cffd04edce(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v40, v46, 0u32, v45, splat(0u32 as u32), 0u64);
							v49 = bsl_w(v40, v47, v30);
							v51 = lt64s(v49, a1);
							v52 = and_r(v40, v51);
							v53 = bic_r(v40, v51);
							v55 = bsl_r(v52, add_r(v45, splat(1u32 as u32)), v28);
							v56 = bsl_r(v53, v45, v29);
							(v27, v28, v29, v30) = (v40, v55, v56, v49);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v33 = clt_r(v28, v21);
					v34 = v33;
					v35 = and_r(v1, v34);
					v36 = any(&v35);
					if v36 {
						v59 = lda_u64(v16, v35);
						v60 = i45efb9cffd04edce(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v35, v59, 0u32, v28, splat(0u32 as u32), 0u64);
						v63 = bsl_r(v35, eq64(v60, a1), v33);
						v66 = v63;
						break 'b12;
					} else {
						v66 = v33;
						break 'b12;
					}
				}
				v67 = v66;
				v68 = bic_r(v1, v67);
				v69 = bsl_r(v68, splat(4294967295u32 as u32), v28);
				v25 = v69;
				break 'b4;
			}
		} else {
			v23 = ic2bd5be335be9a57(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `consolidate_xpasses_items_n`, called.
pub(super) unsafe fn idb699ef035a863f1(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v64: u32;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: u64;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v97: R<4>;
	let mut v101: R<4>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v108: R<4>;
	let mut v112: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = (l64(a3)[first(&v4)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla(cx.fp as u64 + 7424, 216);
				v26 = fla(cx.fp as u64 + 14336, 216);
				v27 = any(&v17);
				if v27 {
					i8b684ae52a7876f5(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, a1, a2, true);
					v34 = fla(cx.fp as u64 + 59904, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v4, 216);
					break 'b6;
				} else {
					ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, v14, a1, a2, true);
					v38 = fla(cx.fp as u64 + 59904, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v4, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v4, 216);
				v42 = fla(cx.fp as u64 + 21248, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7636, 216);
				v47 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v48 = fla(cx.fp as u64 + 23296, 64);
				v49 = (l64(v45)[first(&v4)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v4, v51);
				v53 = any(&v52);
				if v53 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, v45, v47);
					v56 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v4, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, v49, v47);
					v60 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v4, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v4, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v4, a0, splat(v64 as u32));
			v66 = fla(cx.fp as u64 + 39936, 64);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v4, 64);
			v68 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v4);
			v72 = cne_r(v70, splat(0u32 as u32));
			v73 = bic_r(v4, v72);
			v74 = any(&v73);
			if v74 {
				'b14: {
					v76 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v73, 64);
					v78 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
					v80 = lda_u32(add64(v78, splat64(0u64 as u64)), v73);
					v82 = lda_u32(add64(v76, splat64(24u64 as u64)), v73);
					v84 = clt_r(v82, v80);
					v85 = bic_r(v73, v84);
					v86 = bsl_r(v85, splat(0u32 as u32), v80);
					v87 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
					v88 = fla(cx.fp as u64 + 25600, 216);
					v89 = (l64(v25)[first(&v73)] as u64);
					v91 = eq64(v25, splat64(v89 as u64));
					v92 = bic_r(v73, v91);
					v93 = any(&v92);
					if v93 {
						i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v73, v25);
						v97 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v73, 216);
						break 'b14;
					} else {
						i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v73, v89);
						v101 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v73, 216);
						break 'b14;
					}
				}
				'b17: {
					v104 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
					v105 = fla(cx.fp as u64 + 32512, 216);
					if v93 {
						i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v73, v25);
						v108 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v73, 216);
						break 'b17;
					} else {
						i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v73, v89);
						v112 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v73, 216);
						break 'b17;
					}
				}
				v116 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v117 = add_r(v104, v116);
				cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v73, 64);
				v119 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
				v121 = lda_u32(add64(v119, splat64(4u64 as u64)), v73);
				v122 = mul_r(v117, v121);
				v124 = lda_u32(add64(v87, splat64(32u64 as u64)), v73);
				v126 = clt_r(v124, v122);
				v127 = bic_r(v73, v126);
				v130 = bsl_r(v73, add_r(v86, bsl_r(v127, splat(0u32 as u32), v122)), splat(0u32 as u32));
				v31 = v130;
				break 'b5;
			} else {
				v31 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v29 = icb3a924709618719(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `sk_reading`, called.
pub(super) unsafe fn idb69e6c10c38497a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64) -> R<2> {
	let mut v8: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v20: i64;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v82: u32;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v94: u32;
	let mut v122: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<4>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v134: u32;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v160: bool;
	let mut v169: bool;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v220: R<4>;
	let mut v229: R<2>;
	let mut v230: R<4>;
	let mut v231: R<4>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<4>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<4>;
	let mut v194: R<4>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v235: bool;
	let mut v227: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v203: R<4>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v444: u64;
	let mut v449: R<2>;
	let mut v254: R<4>;
	let mut v256: R<4>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v240: R<2>;
	let mut v242: R<4>;
	let mut v297: R<2>;
	let mut v298: R<4>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<4>;
	let mut v302: R<4>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v270: R<4>;
	let mut v273: R<4>;
	let mut v276: R<4>;
	let mut v303: bool;
	let mut v295: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v279: R<4>;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v340: R<4>;
	let mut v343: R<4>;
	let mut v344: bool;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v367: R<2>;
	let mut v368: R<4>;
	let mut v369: R<4>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<4>;
	let mut v363: R<4>;
	let mut v348: R<4>;
	let mut v372: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v389: R<4>;
	let mut v391: R<4>;
	let mut v392: R<2>;
	let mut v394: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: bool;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v405: R<4>;
	let mut v413: R<4>;
	let mut v415: R<4>;
	let mut v416: R<4>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v425: R<4>;
	let mut v410: R<4>;
	'b5: {
		v8 = k;
		v14 = 0u32;
		v15 = 0u64;
		v20 = 0i64;
		v27 = fla(cx.fp as u64 + 1024, 24);
		{ let i = words2(iota(0)); stj_u64(v8, splat64(a0 as u64), |j| (((cx.fp as u64 + 1024)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v29 = fla(cx.fp as u64 + 1032, 24);
		{ let i = words2(iota(0)); stj_u32(v8, a1, |j| (((cx.fp as u64 + 1032)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v31 = fla(cx.fp as u64 + 1036, 24);
		{ let i = words2(iota(0)); stj_u32(v8, a2, |j| (((cx.fp as u64 + 1036)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v33 = fla(cx.fp as u64 + 1040, 24);
		{ let i = words2(iota(0)); stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1040)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v35 = i0ddc3080b22ea4b3(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v8, v27);
		v38 = cne_r(v35, splat(1u32 as u32));
		v39 = and_r(v8, v38);
		v40 = bic_r(v8, v39);
		v41 = any(&v40);
		if v41 {
			'b7: {
				v43 = i0ddc3080b22ea4b3(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, v27);
				v44 = v43;
				v45 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, v27);
				if v41 {
					(v50, v51, v52, v53, v54, v55) = (splat64(v15 as u64), splat64(v15 as u64), splat64(0u64 as u64), splat(v14 as u32), splat(0u32 as u32), 0u32);
					'l6: loop {
						v56 = i0ddc3080b22ea4b3(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, v27);
						v57 = v56;
						v59 = cgt_r(v57, splat(40u32 as u32));
						v60 = and_r(v40, v59);
						v61 = bic_r(v40, v59);
						v62 = bsl_w(v60, splat64(0u64 as u64), v50);
						v66 = bsl_w(v61, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(splat(40u32 as u32), v57), R([vdupq_n_u32(0); 2]))), splat(63))), v62);
						v67 = bsl_w(v40, v66, v51);
						v68 = add64(v52, v67);
						v70 = ceq_r(v57, splat(0u32 as u32));
						v71 = and_r(v40, v70);
						v72 = bic_r(v40, v70);
						v74 = bsl_r(v72, splat(0u32 as u32), bsl_r(v71, splat(1u32 as u32), v53));
						v75 = add_r(v54, v74);
						if v41 {
							v82 = v55.wrapping_add(1u32);
							if v41 {
								if ((v82 < 256u32)) {
									(v50, v51, v52, v53, v54, v55) = (v66, v67, v68, v74, v75, v82);
									continue 'l6;
								} else {
									(v77, v78) = (v68, v75);
									break 'b7;
								}
							} else {
								(v77, v78) = (v68, v75);
								break 'b7;
							}
						} else {
							(v77, v78) = (v68, v75);
							break 'b7;
						}
					}
				} else {
					(v77, v78) = (splat64(0u64 as u64), splat(0u32 as u32));
					break 'b7;
				}
			}
			'b15: {
				if v41 {
					(v90, v91, v92, v93, v94) = (splat64(v20 as u64), splat64(v20 as u64), splat64(0u64 as u64), splat64(v15 as u64), 0u32);
					'l14: loop {
						v95 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, v27);
						v97 = shr64(v95, (1u64 as u32) % 64);
						v102 = bsl_w(v40, eor_r(v97, sub64(R([vdupq_n_u32(0); 4]), and_r(v95, splat64(1u64 as u64)))), v90);
						v104 = sx64((lo::<2, 4>(v102)));
						v106 = lt64s(v104, splat64((0i64 as i64) as u64));
						v107 = and_r(v40, v106);
						v108 = bic_r(v40, v106);
						v111 = bsl_w(v108, v104, bsl_w(v107, sub64(R([vdupq_n_u32(0); 4]), v104), v91));
						v112 = v111;
						v114 = add64(v92, mul64(v112, v112));
						v116 = lt64(v114, v92);
						v117 = and_r(v40, v116);
						v118 = bic_r(v40, v116);
						v120 = bsl_w(v118, v114, bsl_w(v117, splat64(18446744073709551615u64 as u64), v93));
						if v41 {
							v134 = v94.wrapping_add(1u32);
							if v41 {
								if ((v134 < 256u32)) {
									(v90, v91, v92, v93, v94) = (v102, v111, v120, v120, v134);
									continue 'l14;
								} else {
									v122 = v120;
									break 'b15;
								}
							} else {
								v122 = v120;
								break 'b15;
							}
						} else {
							v122 = v120;
							break 'b15;
						}
					}
				} else {
					v122 = splat64(0u64 as u64);
					break 'b15;
				}
			}
			v123 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, v27);
			v124 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
			v126 = ceq_r(v124, R([vdupq_n_u32(0); 2]));
			v127 = and_r(v40, v126);
			v128 = orr_r(v39, v127);
			v129 = bic_r(v40, v128);
			v130 = any(&v129);
			if v130 {
				'b30: {
					v143 = ceq_r(v44, splat(0u32 as u32));
					v144 = and_r(v129, v143);
					v145 = bic_r(v129, v143);
					v146 = any(&v144);
					if v146 {
						v150 = lt64(splat64(64u64 as u64), v123);
						v151 = and_r(v144, v150);
						v152 = orr_r(v128, v151);
						v153 = bic_r(v144, v152);
						v154 = any(&v153);
						if v154 {
							(v164, v165, v166, v167, v168) = (v153, splat64(0u64 as u64), splat(v14 as u32), splat64((0i64 as i64) as u64), splat64(0u64 as u64));
							'l31: loop {
								v169 = any(&v164);
								if v169 {
									v171 = lt64(v165, v123);
									v172 = v171;
									v173 = and_r(v164, v172);
									v174 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
									v176 = and_r(v171, v174);
									v177 = and_r(v164, v176);
									v178 = any(&v177);
									if v178 {
										v181 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v177, v27);
										v182 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v177, v27);
										v185 = lt64s(splat64((0i64 as i64) as u64), v182);
										v186 = and_r(v177, v185);
										v187 = bic_r(v177, v185);
										v189 = bsl_r(v187, splat(0u32 as u32), bsl_r(v186, splat(1u32 as u32), v166));
										v190 = cat_w(v189, R([vdupq_n_u32(0); 2]));
										v194 = bsl_w(v177, add64(v167, v190), v167);
										v197 = bsl_w(v177, add64(v168, mul64(v182, v182)), v168);
										v198 = bic_r(v177, v152);
										v199 = any(&v198);
										if v199 {
											v203 = bsl_w(v198, add64(v165, splat64(1u64 as u64)), v165);
											(v164, v165, v166, v167, v168) = (v198, v203, v189, v194, v197);
											continue 'l31;
										} else {
											(v157, v158, v159) = (v152, v197, v194);
											break 'b30;
										}
									} else {
										(v157, v158, v159) = (v152, v168, v167);
										break 'b30;
									}
								} else {
									(v157, v158, v159) = (v152, v168, v167);
									break 'b30;
								}
							}
						} else {
							(v157, v158, v159) = (v152, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b30;
						}
					} else {
						(v157, v158, v159) = (v128, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
						break 'b30;
					}
				}
				'b38: {
					v160 = any(&v145);
					if v160 {
						'b42: {
							v207 = ceq_r(v44, splat(1u32 as u32));
							v208 = and_r(v145, v207);
							v209 = bic_r(v145, v207);
							v210 = any(&v208);
							if v210 {
								v220 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v208, v27);
								(v229, v230, v231, v232, v233, v234) = (v208, splat64(0u64 as u64), splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v157, v158);
								'l41: loop {
									'b55: {
										v235 = any(&v229);
										if v235 {
											v244 = lt64(v230, v123);
											v245 = v244;
											v246 = and_r(v229, v245);
											v247 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
											v249 = and_r(v244, v247);
											v250 = and_r(v229, v249);
											v251 = any(&v250);
											if v251 {
												'b62: {
													v254 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v250, v27);
													v256 = bsl_w(v250, add64(v231, v254), v231);
													v257 = lt64(splat64(0u64 as u64), v230);
													v259 = and_r(v257, eq64(v254, splat64(0u64 as u64)));
													v262 = orr_r(v259, ge64(v256, splat64(4096u64 as u64)));
													v263 = and_r(v250, v262);
													v264 = bsl_r(v263, splat(if false { u32::MAX } else { 0 }), v232);
													v265 = orr_r(v233, v263);
													v266 = bic_r(v250, v265);
													v267 = any(&v266);
													if v267 {
														v270 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v266, v27);
														v273 = bsl_w(v266, add64(v234, mul64(v270, v270)), v234);
														v276 = v273;
														break 'b62;
													} else {
														v276 = v234;
														break 'b62;
													}
												}
												if v267 {
													v279 = bsl_w(v266, add64(v230, splat64(1u64 as u64)), v230);
													(v229, v230, v231, v232, v233, v234) = (v266, v279, v256, v264, v265, v276);
													continue 'l41;
												} else {
													(v237, v238, v239) = (v265, v264, v276);
													break 'b55;
												}
											} else {
												(v237, v238, v239) = (v233, v232, v234);
												break 'b55;
											}
										} else {
											(v237, v238, v239) = (v233, v232, v234);
											break 'b55;
										}
									}
									v240 = bic_r(v208, v237);
									v242 = bsl_w(v240, v123, v159);
									(v223, v224, v225, v226) = (v238, v237, v242, v239);
									break 'b42;
								}
							} else {
								(v223, v224, v225, v226) = (splat(if false { u32::MAX } else { 0 }), v157, v159, v158);
								break 'b42;
							}
						}
						v227 = any(&v209);
						if v227 {
							'b61: {
								v283 = ceq_r(v44, splat(2u32 as u32));
								v284 = and_r(v209, v283);
								v285 = bic_r(v209, v283);
								v286 = any(&v284);
								if v286 {
									(v297, v298, v299, v300, v301, v302) = (v284, splat64(0u64 as u64), v223, v224, v225, v226);
									'l60: loop {
										'b71: {
											v303 = any(&v297);
											if v303 {
												v316 = lt64(v298, v123);
												v317 = v316;
												v318 = and_r(v297, v317);
												v319 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
												v321 = and_r(v316, v319);
												v322 = and_r(v297, v321);
												v323 = any(&v322);
												if v323 {
													v326 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v322, v27);
													v327 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v322, v27);
													v329 = ge64(v326, splat64(4294967296u64 as u64));
													v330 = and_r(v322, v329);
													v331 = bsl_r(v330, splat(if false { u32::MAX } else { 0 }), v299);
													v332 = orr_r(v300, v330);
													v333 = bic_r(v322, v332);
													v335 = lt64(splat64(0u64 as u64), v327);
													v336 = and_r(v333, v335);
													v340 = bsl_w(v336, add64(v301, splat64(1u64 as u64)), v301);
													v343 = bsl_w(v336, add64(v302, mul64(v327, v327)), v302);
													v344 = any(&v333);
													if v344 {
														v348 = bsl_w(v333, add64(v298, splat64(1u64 as u64)), v298);
														(v297, v298, v299, v300, v301, v302) = (v333, v348, v331, v332, v340, v343);
														continue 'l60;
													} else {
														(v305, v306, v307, v308) = (v332, v331, v340, v343);
														break 'b71;
													}
												} else {
													(v305, v306, v307, v308) = (v300, v299, v301, v302);
													break 'b71;
												}
											} else {
												(v305, v306, v307, v308) = (v300, v299, v301, v302);
												break 'b71;
											}
										}
										v309 = bic_r(v284, v305);
										v311 = lt64(splat64(1024u64 as u64), v123);
										v312 = and_r(v309, v311);
										v313 = bsl_r(v312, splat(if false { u32::MAX } else { 0 }), v306);
										v314 = orr_r(v305, v312);
										(v291, v292, v293, v294) = (v313, v314, v307, v308);
										break 'b61;
									}
								} else {
									(v291, v292, v293, v294) = (v223, v224, v225, v226);
									break 'b61;
								}
							}
							v295 = any(&v285);
							if v295 {
								'b77: {
									v352 = ceq_r(v44, splat(3u32 as u32));
									v353 = and_r(v285, v352);
									v354 = bic_r(v285, v352);
									v355 = any(&v353);
									if v355 {
										(v367, v368, v369, v370, v371) = (v353, splat64(0u64 as u64), splat64(0u64 as u64), v291, v292);
										'l76: loop {
											'b82: {
												v372 = any(&v367);
												if v372 {
													v379 = lt64(v368, v123);
													v380 = v379;
													v381 = and_r(v367, v380);
													v382 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
													v384 = and_r(v379, v382);
													v385 = and_r(v367, v384);
													v386 = any(&v385);
													if v386 {
														'b87: {
															v389 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v385, v27);
															v391 = bsl_w(v385, add64(v369, v389), v369);
															v392 = lt64(splat64(0u64 as u64), v368);
															v394 = and_r(v392, eq64(v389, splat64(0u64 as u64)));
															v397 = orr_r(v394, ge64(v391, splat64(8192u64 as u64)));
															v398 = and_r(v385, v397);
															v399 = bsl_r(v398, splat(if false { u32::MAX } else { 0 }), v370);
															v400 = orr_r(v371, v398);
															v401 = bic_r(v385, v400);
															v402 = any(&v401);
															if v402 {
																v405 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v401, v27);
																break 'b87;
															} else {
																break 'b87;
															}
														}
														if v402 {
															v410 = bsl_w(v401, add64(v368, splat64(1u64 as u64)), v368);
															(v367, v368, v369, v370, v371) = (v401, v410, v391, v399, v400);
															continue 'l76;
														} else {
															(v374, v375) = (v400, v399);
															break 'b82;
														}
													} else {
														(v374, v375) = (v371, v370);
														break 'b82;
													}
												} else {
													(v374, v375) = (v371, v370);
													break 'b82;
												}
											}
											v376 = bic_r(v353, v374);
											v377 = any(&v376);
											if v377 {
												v413 = i2b0d8bde26a6041b(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v376, v77, v78, v45);
												v415 = bsl_w(v376, v413, v293);
												v416 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v376, v45, v45);
												v418 = lt64(v122, v45);
												v419 = bic_r(v376, v418);
												v421 = lt64(v416, v122);
												v422 = bic_r(v419, v421);
												v425 = bsl_w(v376, bsl_w(v419, bsl_w(v422, v122, v416), v45), v294);
												(v360, v361, v362, v363) = (v375, v374, v415, v425);
												break 'b77;
											} else {
												(v360, v361, v362, v363) = (v375, v374, v293, v294);
												break 'b77;
											}
										}
									} else {
										(v360, v361, v362, v363) = (v291, v292, v293, v294);
										break 'b77;
									}
								}
								v364 = bsl_r(v354, splat(if false { u32::MAX } else { 0 }), v360);
								v365 = orr_r(v361, v354);
								(v213, v214, v215, v216) = (v365, v364, v362, v363);
								break 'b38;
							} else {
								(v213, v214, v215, v216) = (v292, v291, v293, v294);
								break 'b38;
							}
						} else {
							(v213, v214, v215, v216) = (v224, v223, v225, v226);
							break 'b38;
						}
					} else {
						(v213, v214, v215, v216) = (v157, splat(if false { u32::MAX } else { 0 }), v159, v158);
						break 'b38;
					}
				}
				v217 = bic_r(v129, v213);
				v218 = any(&v217);
				if v218 {
					v428 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
					v429 = ceq_r(v428, R([vdupq_n_u32(0); 2]));
					v430 = v429;
					v431 = bic_r(v217, v430);
					v432 = ld_u32(((cx.fp as u64 + 1032)) as *const u8, iota(0), 24);
					v435 = orr_r(v429, cne_r(v432, a2));
					v436 = and_r(v217, v435);
					v437 = bsl_r(v436, splat(if false { u32::MAX } else { 0 }), v214);
					v438 = orr_r(v213, v436);
					v439 = bic_r(v217, v438);
					v440 = any(&v439);
					if v440 {
						(((a3 as u64)) as *mut u64).write_unaligned((l64(v45)[last(&v439)] as u64));
						v444 = a3.wrapping_add(8u64);
						(((v444 as u64)) as *mut u64).write_unaligned((l64(v215)[last(&v439)] as u64));
						(((a3.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned((l64(v216)[last(&v439)] as u64));
						v449 = bsl_r(v439, splat(if true { u32::MAX } else { 0 }), v437);
						v48 = v449;
						break 'b5;
					} else {
						v48 = v437;
						break 'b5;
					}
				} else {
					v48 = v214;
					break 'b5;
				}
			} else {
				v48 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v48;
}

/// `wv_xown`, called.
pub(super) unsafe fn idb7947ad86c0bb69(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = add64(a0, splat64(184u64 as u64));
				v19 = lda_u64(v18, v0);
				v20 = add64(a0, splat64(176u64 as u64));
				v21 = lda_u64(v20, v0);
				v25 = lda_u32(add64(v21, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
				v26 = i64404c7640935b95(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v19, v25);
				v27 = ceq_r(v26, splat(4294967295u32 as u32));
				v28 = v27;
				v29 = bic_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					v36 = lda_u64(v20, v29);
					v40 = lda_u32(add64(v36, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v29);
					v44 = bsl_r(v29, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v27);
					v47 = v44;
					break 'b6;
				} else {
					v47 = v27;
					break 'b6;
				}
			}
			v48 = v47;
			v49 = bic_r(v0, v48);
			v50 = any(&v49);
			if v50 {
				v52 = lda_u64(v18, v49);
				v54 = i0a3ab903eff28b43(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v49, v52, add64(a0, splat64(208u64 as u64)), v26);
				v56 = bsl_r(v49, cne_r(v54, splat(4294967295u32 as u32)), v47);
				v34 = v56;
				break 'b5;
			} else {
				v34 = v47;
				break 'b5;
			}
		} else {
			v32 = i49c5fb796135cf87(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `clif_f17_end`, called.
pub(super) unsafe fn idb91bed16771763d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	v0 = k;
	v8 = iab66e2cb36d8caed(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v9 = i71186cf65daee9a6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `consolidate_place`'s chunk of every lane.
pub(super) unsafe fn idc04cf70d72e4805(cx: Cx) {
	let mut v8: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v53: i32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v98: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v102: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: u64;
	let mut v128: u32;
	let mut v129: bool;
	let mut v143: R<2>;
	let mut v140: u32;
	let mut v141: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v144: bool;
	let mut v152: R<2>;
	let mut v148: u32;
	let mut v150: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v167: R<4>;
	let mut v170: R<4>;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v160: u32;
	let mut v154: i32;
	let mut v156: R<2>;
	let mut v183: R<4>;
	let mut v187: R<4>;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v200: u32;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v211: R<2>;
	let mut v213: u32;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<4>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: u32;
	let mut v263: bool;
	let mut v265: R<4>;
	let mut v270: R<2>;
	let mut v271: u32;
	let mut v272: R<2>;
	let mut v268: R<4>;
	let mut v315: R<2>;
	let mut v316: u32;
	let mut v317: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: u32;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v329: u32;
	let mut v288: R<2>;
	let mut v290: R<4>;
	let mut v293: R<4>;
	let mut v294: R<2>;
	let mut v295: u32;
	let mut v297: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v308: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v340: R<4>;
	let mut v341: R<2>;
	let mut v442: R<4>;
	let mut v447: R<2>;
	let mut v448: u32;
	let mut v449: R<2>;
	let mut v445: R<4>;
	let mut v485: R<2>;
	let mut v486: u32;
	let mut v487: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v458: R<2>;
	let mut v460: R<2>;
	let mut v461: u32;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v499: u32;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v366: R<2>;
	let mut v367: u32;
	let mut v368: R<2>;
	let mut v465: R<2>;
	let mut v467: R<4>;
	let mut v470: R<4>;
	let mut v471: R<2>;
	let mut v472: u32;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v379: u32;
	let mut v480: R<4>;
	let mut v483: bool;
	let mut v510: R<4>;
	let mut v511: R<2>;
	let mut v383: R<4>;
	let mut v384: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v391: R<4>;
	let mut v392: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v423: u32;
	let mut v398: R<4>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v407: R<4>;
	let mut v411: u32;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<4>;
	let mut v616: R<4>;
	let mut v617: R<4>;
	let mut v618: R<2>;
	let mut v619: u32;
	let mut v620: R<4>;
	let mut v621: R<2>;
	let mut v623: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v634: R<2>;
	let mut v635: R<4>;
	let mut v636: R<4>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v643: R<4>;
	let mut v644: R<4>;
	let mut v645: R<2>;
	let mut v648: R<4>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v652: R<2>;
	let mut v654: R<4>;
	let mut v655: R<4>;
	let mut v656: R<2>;
	let mut v661: R<4>;
	let mut v662: R<4>;
	let mut v664: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: bool;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v362: R<4>;
	let mut v363: R<4>;
	let mut v414: u32;
	let mut v415: u32;
	let mut v689: R<4>;
	let mut v690: R<4>;
	let mut v691: R<2>;
	let mut v678: R<4>;
	let mut v679: R<2>;
	let mut v680: u32;
	let mut v681: R<2>;
	let mut v682: R<4>;
	let mut v683: R<2>;
	let mut v684: u32;
	let mut v685: R<2>;
	let mut v686: u32;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v524: R<2>;
	let mut v526: R<2>;
	let mut v535: R<2>;
	let mut v536: u32;
	let mut v537: R<2>;
	let mut v418: u64;
	let mut v419: u32;
	let mut v421: u32;
	let mut v699: bool;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v548: u32;
	let mut v434: u32;
	let mut v701: R<2>;
	let mut v702: bool;
	let mut v552: R<4>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v560: R<4>;
	let mut v561: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v592: u32;
	let mut v567: R<4>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v576: R<4>;
	let mut v580: u32;
	let mut v705: R<4>;
	let mut v707: R<4>;
	let mut v708: R<4>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v532: R<4>;
	let mut v583: u32;
	let mut v584: u32;
	let mut v717: bool;
	let mut v587: u64;
	let mut v588: u32;
	let mut v590: u32;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: bool;
	let mut v603: u32;
	let mut v726: u64;
	let mut v728: R<2>;
	let mut v729: u32;
	let mut v730: R<4>;
	let mut v731: R<2>;
	let mut v733: R<2>;
	let mut v737: R<2>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 2]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = 0u32;
		v53 = 0i32;
		v55 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v79 >= v84)) {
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
	v89 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v90 = iota(cx.lid0);
	v91 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v92 = (cx.fp as u64 + 16896);
	v93 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v95 = (cx.fp as u64 + 65024);
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v93 as u64) as *mut u8, 176); }
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v92 as u64) as *mut u8, 176); }
	v98 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v14, v12, v89);
	if ((v98 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v102 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v14, v12, v98);
			v106 = v10.wrapping_add((((v98.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v109 = v11.wrapping_add(((v98.wrapping_mul(v57) as u64)));
			v115 = ((v98.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v116 = v13.wrapping_add(v115);
			v117 = v14.wrapping_add(v115);
			v118 = v89.wrapping_sub(v102);
			v120 = ceq_r(v90, splat(0u32 as u32));
			v121 = any(&v120);
			if v121 {
				'b17: {
					v123 = v42.wrapping_add(0u64);
					v128 = (((v116.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v129 = (v118 >= v128);
					if v129 {
						v143 = splat(if v129 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v140 = (((v117.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v141 = (v140 != 0u32);
							if v141 {
								v152 = splat(if v141 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v148 = (((v117.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v150 = bsl_r(v120, splat(if ((v148 != 0u32)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
								v152 = v150;
								break 'b24;
							}
						}
						v154 = (words2(and_r(v152, splat(1)))[first(&v120)] as i32);
						v156 = bsl_r(v120, splat(if ((v154 != 0)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v143 = v156;
						break 'b17;
					}
				}
				'b27: {
					v144 = (words2(v143)[first(&v120)] != 0);
					if v144 {
						v160 = 1u32;
						break 'b27;
					} else {
						v160 = 0u32;
						break 'b27;
					}
				}
				(((v123 as u64)) as *mut u32).write_unaligned(v160);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v134 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v135 = (v134 != 0u32);
		if v135 {
			return;
		} else {
			'b28: {
				v164 = fla(cx.fp as u64 + 29184, 216);
				v165 = fla(cx.fp as u64 + 36096, 216);
				ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v92, v106, v109, true);
				v167 = fla(cx.fp as u64 + 68096, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 68096), iota(0), 216), &v8, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v8, 216);
				v170 = fla(cx.fp as u64 + 43008, 64);
				v171 = v106.wrapping_add(4u64);
				v172 = (((v171 as u64)) as *const u32).read_unaligned();
				v173 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v92, v172);
				v174 = fla(cx.fp as u64 + 29396, 216);
				v175 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v176 = fla(cx.fp as u64 + 45056, 64);
				v178 = splat(if ((v173 == v173)) { u32::MAX } else { 0 });
				v179 = bic_r(v8, v178);
				v180 = any(&v179);
				if v180 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, splat64(v173 as u64), v175);
					v183 = fla(cx.fp as u64 + 51200, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 51200), iota(0), 64), &v8, 64);
					break 'b28;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v173, v175);
					v187 = fla(cx.fp as u64 + 51200, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 51200), iota(0), 64), &v8, 64);
					break 'b28;
				}
			}
			cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v8, 64);
			v191 = (((v171 as u64)) as *const u32).read_unaligned();
			v192 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v92, v191);
			v193 = fla(cx.fp as u64 + 48128, 216);
			cpy(at((cx.fp as u64 + 48128), iota(0), 216), at((cx.fp as u64 + 29184), iota(0), 216), &v8, 216);
			v195 = fla(cx.fp as u64 + 55040, 64);
			cpy(at((cx.fp as u64 + 55040), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v8, 64);
			v197 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
			v198 = fla(cx.fp as u64 + 55068, 64);
			v199 = ld_u32(((cx.fp as u64 + 55068)) as *const u8, iota(0), 64);
			v200 = 4u32.wrapping_mul(v118);
			v204 = lda_u32(add64(v197, cat_w(add_r(v199, splat(v200 as u32)), R([vdupq_n_u32(0); 2]))), R([vdupq_n_u32(u32::MAX); 2]));
			v205 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
			v206 = fla(cx.fp as u64 + 55072, 64);
			v207 = ld_u32(((cx.fp as u64 + 55072)) as *const u8, iota(0), 64);
			v211 = lda_u32(add64(v205, cat_w(add_r(v207, splat(v200 as u32)), R([vdupq_n_u32(0); 2]))), R([vdupq_n_u32(u32::MAX); 2]));
			(v213, v214, v215, v216, v217, v218, v219, v220, v221, v222, v223, v224, v225, v226, v227, v228, v229, v230, v231) = (0u32, splat(v53 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), v204, v211, splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32));
			'l29: loop {
				'b38: {
					v234 = add_r(splat(v118.wrapping_mul(64u32).wrapping_add(v213) as u32), v90);
					v236 = clt_r(add_r(splat(v213 as u32), v90), splat(64u32 as u32));
					v237 = v236;
					v238 = fla(cx.fp as u64 + 48340, 216);
					v239 = ld_u32(((cx.fp as u64 + 48340)) as *const u8, iota(0), 216);
					v242 = and_r(v236, clt_r(v234, v239));
					v243 = bic_r(v8, v242);
					v244 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
					v245 = fla(cx.fp as u64 + 55064, 64);
					v246 = ld_u32(((cx.fp as u64 + 55064)) as *const u8, iota(0), 64);
					v247 = mul_r(splat(4u32 as u32), v234);
					v251 = lda_u32(add64(v244, cat_w(add_r(v246, v247), R([vdupq_n_u32(0); 2]))), v242);
					v253 = bsl_r(v243, splat((0i64 as i32) as u32), bsl_r(v242, v251, v214));
					v254 = fla(cx.fp as u64 + 59648, 8);
					v256 = cne_r(v253, splat((0i64 as i32) as u32));
					v257 = bic_r(v8, v256);
					v259 = bsl_r(v257, splat(0u32 as u32), bsl_r(v256, splat(1u32 as u32), v215));
					v260 = and_r(v90, splat(7));
					v261 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-3))));
					v262 = v91.checked_div(8u32).unwrap_or(0);
					v263 = (v262 <= 1u32);
					if v263 {
						v265 = fla(cx.fp as u64 + 64512, 4);
						{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
						(v270, v271, v272) = (v259, 1u32, v216);
						'l32: loop {
							v273 = { let v = words2(v270); let l = words2(splat(v271 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v274 = iota(cx.lid0 % 32);
							v276 = cge_r(v274, splat(v271 as u32));
							v277 = bic_r(v8, v276);
							v279 = bsl_r(v277, v270, bsl_r(v276, v273, v272));
							v281 = cge_r(v260, splat(v271 as u32));
							v283 = bsl_r(v281, add_r(v270, v279), v270);
							v284 = v271.wrapping_shl(1u32 as u32);
							if ((v284 < 8u32)) {
								(v270, v271, v272) = (v283, v284, v279);
								continue 'l32;
							} else {
								v288 = { let v = words2(v283); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								{ let v: R<2> = v288; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
								v290 = fla(cx.fp as u64 + 64256, 8);
								{ let i = words2(iota(0)); stjf_u32(sub_r(v283, v259), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v293 = fla(cx.fp as u64 + 64260, 8);
								v294 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
								v295 = (((cx.fp as u64 + 64512).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words2(iota(0)); stjf_u32(splat(v295 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v297 = fla(cx.fp as u64 + 65536, 8);
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								(v300, v301, v302, v303) = (v279, v217, v218, v219);
								break 'b38;
							}
						}
					} else {
						v268 = fla(cx.fp as u64 + 64512, 4);
						(v315, v316, v317) = (v259, 1u32, v217);
						'l33: loop {
							v318 = { let v = words2(v315); let l = words2(splat(v316 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v319 = iota(cx.lid0 % 32);
							v321 = cge_r(v319, splat(v316 as u32));
							v322 = bic_r(v8, v321);
							v324 = bsl_r(v322, v315, bsl_r(v321, v318, v317));
							v326 = cge_r(v260, splat(v316 as u32));
							v328 = bsl_r(v326, add_r(v315, v324), v315);
							v329 = v316.wrapping_shl(1u32 as u32);
							if ((v329 < 8u32)) {
								(v315, v316, v317) = (v328, v329, v324);
								continue 'l33;
							} else {
								'b43: {
									{ let v: R<2> = v328; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
									v335 = ceq_r(v260, splat(7u32 as u32));
									v336 = any(&v335);
									if v336 {
										v340 = add64(splat64(v42 as u64), mul64(cat_w(v261, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v341 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
										{ let i = words2(v261); stj_u32(v335, v341, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b43;
									} else {
										break 'b43;
									}
								}
								'b66: {
									if ((v262 <= 8u32)) {
										v349 = clt_r(v260, splat(v262 as u32));
										v350 = bic_r(v8, v349);
										v354 = ld_u32(base_on(&v349, 0u64.wrapping_add((v42 as u64))), ix_on(v349, v260), 4);
										v356 = bsl_r(v350, splat(0u32 as u32), bsl_r(v349, v354, v218));
										(v366, v367, v368) = (v356, 1u32, v219);
										'l52: loop {
											v369 = { let v = words2(v366); let l = words2(splat(v367 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
											v371 = cge_r(v319, splat(v367 as u32));
											v372 = bic_r(v8, v371);
											v374 = bsl_r(v372, v366, bsl_r(v371, v369, v368));
											v376 = cge_r(v260, splat(v367 as u32));
											v378 = bsl_r(v376, add_r(v366, v374), v366);
											v379 = v367.wrapping_shl(1u32 as u32);
											if ((v379 < 8u32)) {
												(v366, v367, v368) = (v378, v379, v374);
												continue 'l52;
											} else {
												v383 = fla(cx.fp as u64 + 64256, 8);
												v384 = sub_r(v378, v356);
												v386 = { let v = words2(v384); let l = words2(and_r(v261, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												v387 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v386, v387), v259), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v391 = fla(cx.fp as u64 + 64260, 8);
												v392 = { let v = words2(v378); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												{ let i = words2(iota(0)); stjf_u32(v392, |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v359, v360) = (v356, v374);
												break 'b66;
											}
										}
									} else {
										'b62: {
											if v121 {
												'b69: {
													if v121 {
														if ((0u32 < v262)) {
															(v414, v415) = (0u32, 0u32);
															'l75: loop {
																v418 = v42.wrapping_add((((v414 as u64)).wrapping_mul(4u64)));
																v419 = (((v418 as u64)) as *const u32).read_unaligned();
																(((v418 as u64)) as *mut u32).write_unaligned(v415);
																v421 = v415.wrapping_add(v419);
																if v121 {
																	v434 = v414.wrapping_add(1u32);
																	if v121 {
																		if ((v434 < v262)) {
																			(v414, v415) = (v434, v421);
																			continue 'l75;
																		} else {
																			v423 = v421;
																			break 'b69;
																		}
																	} else {
																		v423 = v421;
																		break 'b69;
																	}
																} else {
																	v423 = v421;
																	break 'b69;
																}
															}
														} else {
															v423 = 0u32;
															break 'b69;
														}
													} else {
														v423 = 0u32;
														break 'b69;
													}
												}
												(((v42.wrapping_add((((v262 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v423);
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v398 = fla(cx.fp as u64 + 64256, 8);
										v402 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v261, 4);
										v403 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
										{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v402, v403), v259), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v407 = fla(cx.fp as u64 + 64260, 8);
										v411 = (((v42.wrapping_add((((v262 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v411 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										(v359, v360) = (v218, v219);
										break 'b66;
									}
								}
								v362 = fla(cx.fp as u64 + 64256, 8);
								v363 = fla(cx.fp as u64 + 65536, 8);
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								(v300, v301, v302, v303) = (v216, v324, v359, v360);
								break 'b38;
							}
						}
					}
				}
				'b55: {
					v304 = fla(cx.fp as u64 + 65536, 8);
					v305 = fla(cx.fp as u64 + 59904, 8);
					cpy(at((cx.fp as u64 + 59904), iota(0), 8), at((cx.fp as u64 + 65536), iota(0), 8), &v8, 8);
					cpy(at((cx.fp as u64 + 59648), iota(0), 8), at((cx.fp as u64 + 59904), iota(0), 8), &v8, 8);
					v308 = fla(cx.fp as u64 + 60160, 8);
					v309 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v253.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v310 = v309;
					v311 = bic_r(v8, v310);
					v313 = bsl_r(v311, splat(0u32 as u32), bsl_r(v310, splat(1u32 as u32), v220));
					if v263 {
						v442 = fla(cx.fp as u64 + 64512, 4);
						{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
						(v447, v448, v449) = (v313, 1u32, v221);
						'l44: loop {
							v450 = { let v = words2(v447); let l = words2(splat(v448 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v451 = iota(cx.lid0 % 32);
							v453 = cge_r(v451, splat(v448 as u32));
							v454 = bic_r(v8, v453);
							v456 = bsl_r(v454, v447, bsl_r(v453, v450, v449));
							v458 = cge_r(v260, splat(v448 as u32));
							v460 = bsl_r(v458, add_r(v447, v456), v447);
							v461 = v448.wrapping_shl(1u32 as u32);
							if ((v461 < 8u32)) {
								(v447, v448, v449) = (v460, v461, v456);
								continue 'l44;
							} else {
								v465 = { let v = words2(v460); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								{ let v: R<2> = v465; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
								v467 = fla(cx.fp as u64 + 64256, 8);
								{ let i = words2(iota(0)); stjf_u32(sub_r(v460, v313), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v470 = fla(cx.fp as u64 + 64260, 8);
								v471 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
								v472 = (((cx.fp as u64 + 64512).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words2(iota(0)); stjf_u32(splat(v472 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								(v476, v477, v478, v479) = (v456, v222, v223, v224);
								break 'b55;
							}
						}
					} else {
						v445 = fla(cx.fp as u64 + 64512, 4);
						(v485, v486, v487) = (v313, 1u32, v222);
						'l45: loop {
							v488 = { let v = words2(v485); let l = words2(splat(v486 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v489 = iota(cx.lid0 % 32);
							v491 = cge_r(v489, splat(v486 as u32));
							v492 = bic_r(v8, v491);
							v494 = bsl_r(v492, v485, bsl_r(v491, v488, v487));
							v496 = cge_r(v260, splat(v486 as u32));
							v498 = bsl_r(v496, add_r(v485, v494), v485);
							v499 = v486.wrapping_shl(1u32 as u32);
							if ((v499 < 8u32)) {
								(v485, v486, v487) = (v498, v499, v494);
								continue 'l45;
							} else {
								'b65: {
									{ let v: R<2> = v498; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
									v505 = ceq_r(v260, splat(7u32 as u32));
									v506 = any(&v505);
									if v506 {
										v510 = add64(splat64(v42 as u64), mul64(cat_w(v261, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v511 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
										{ let i = words2(v261); stj_u32(v505, v511, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								'b95: {
									if ((v262 <= 8u32)) {
										v519 = clt_r(v260, splat(v262 as u32));
										v520 = bic_r(v8, v519);
										v524 = ld_u32(base_on(&v519, 0u64.wrapping_add((v42 as u64))), ix_on(v519, v260), 4);
										v526 = bsl_r(v520, splat(0u32 as u32), bsl_r(v519, v524, v223));
										(v535, v536, v537) = (v526, 1u32, v224);
										'l79: loop {
											v538 = { let v = words2(v535); let l = words2(splat(v536 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
											v540 = cge_r(v489, splat(v536 as u32));
											v541 = bic_r(v8, v540);
											v543 = bsl_r(v541, v535, bsl_r(v540, v538, v537));
											v545 = cge_r(v260, splat(v536 as u32));
											v547 = bsl_r(v545, add_r(v535, v543), v535);
											v548 = v536.wrapping_shl(1u32 as u32);
											if ((v548 < 8u32)) {
												(v535, v536, v537) = (v547, v548, v543);
												continue 'l79;
											} else {
												v552 = fla(cx.fp as u64 + 64256, 8);
												v553 = sub_r(v547, v526);
												v555 = { let v = words2(v553); let l = words2(and_r(v261, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												v556 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v555, v556), v313), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v560 = fla(cx.fp as u64 + 64260, 8);
												v561 = { let v = words2(v547); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												{ let i = words2(iota(0)); stjf_u32(v561, |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v529, v530) = (v526, v543);
												break 'b95;
											}
										}
									} else {
										'b90: {
											if v121 {
												'b98: {
													if v121 {
														if ((0u32 < v262)) {
															(v583, v584) = (0u32, 0u32);
															'l102: loop {
																v587 = v42.wrapping_add((((v583 as u64)).wrapping_mul(4u64)));
																v588 = (((v587 as u64)) as *const u32).read_unaligned();
																(((v587 as u64)) as *mut u32).write_unaligned(v584);
																v590 = v584.wrapping_add(v588);
																if v121 {
																	v603 = v583.wrapping_add(1u32);
																	if v121 {
																		if ((v603 < v262)) {
																			(v583, v584) = (v603, v590);
																			continue 'l102;
																		} else {
																			v592 = v590;
																			break 'b98;
																		}
																	} else {
																		v592 = v590;
																		break 'b98;
																	}
																} else {
																	v592 = v590;
																	break 'b98;
																}
															}
														} else {
															v592 = 0u32;
															break 'b98;
														}
													} else {
														v592 = 0u32;
														break 'b98;
													}
												}
												(((v42.wrapping_add((((v262 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v592);
												break 'b90;
											} else {
												break 'b90;
											}
										}
										v567 = fla(cx.fp as u64 + 64256, 8);
										v571 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v261, 4);
										v572 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
										{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v571, v572), v313), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v576 = fla(cx.fp as u64 + 64260, 8);
										v580 = (((v42.wrapping_add((((v262 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v580 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										(v529, v530) = (v223, v224);
										break 'b95;
									}
								}
								v532 = fla(cx.fp as u64 + 64256, 8);
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								(v476, v477, v478, v479) = (v221, v494, v529, v530);
								break 'b55;
							}
						}
					}
				}
				'b72: {
					v480 = fla(cx.fp as u64 + 60416, 8);
					cpy(at((cx.fp as u64 + 60416), iota(0), 8), at((cx.fp as u64 + 65536), iota(0), 8), &v8, 8);
					cpy(at((cx.fp as u64 + 60160), iota(0), 8), at((cx.fp as u64 + 60416), iota(0), 8), &v8, 8);
					v483 = any(&v256);
					if v483 {
						'b76: {
							v611 = ld_u32(((cx.fp as u64 + 59648)) as *const u8, iota(0), 8);
							v612 = add_r(v225, v611);
							v613 = ld_u32(((cx.fp as u64 + 60160)) as *const u8, iota(0), 8);
							v614 = add_r(v226, v613);
							v615 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v616 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v617 = fla(cx.fp as u64 + 55056, 64);
							v618 = ld_u32(((cx.fp as u64 + 55056)) as *const u8, iota(0), 64);
							v619 = (((cx.fp as u64 + 55056).wrapping_add(first(&v256) as u64 * 64)) as *const u32).read_unaligned();
							v620 = fla(cx.fp as u64 + 55060, 64);
							v621 = ld_u32(((cx.fp as u64 + 55060)) as *const u8, iota(0), 64);
							v623 = lda_u32(add64(v616, splat64(16u64 as u64)), v256);
							v625 = cne_r(v623, splat(0u32 as u32));
							v626 = and_r(v256, v625);
							v627 = bic_r(v256, v625);
							v629 = bsl_r(v627, splat(v619 as u32), bsl_r(v626, v621, v227));
							v630 = bsl_r(v256, v629, v228);
							v634 = lda_u32(add64(v615, cat_w(add_r(v630, v247), R([vdupq_n_u32(0); 2]))), v256);
							v635 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v636 = fla(cx.fp as u64 + 55076, 64);
							v637 = ld_u32(((cx.fp as u64 + 55076)) as *const u8, iota(0), 64);
							v638 = mul_r(splat(4u32 as u32), v612);
							sta_u32(add64(v635, cat_w(add_r(v637, v638), R([vdupq_n_u32(0); 2]))), v256, v634);
							v643 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v644 = fla(cx.fp as u64 + 55080, 64);
							v645 = ld_u32(((cx.fp as u64 + 55080)) as *const u8, iota(0), 64);
							v648 = add64(v643, cat_w(add_r(v645, v638), R([vdupq_n_u32(0); 2])));
							v649 = and_r(v256, v310);
							v650 = bic_r(v256, v310);
							v652 = bsl_r(v650, splat(4294967295u32 as u32), bsl_r(v649, splat(1u32 as u32), v229));
							sta_u32(v648, v256, v652);
							v654 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v655 = fla(cx.fp as u64 + 55088, 64);
							v656 = ld_u32(((cx.fp as u64 + 55088)) as *const u8, iota(0), 64);
							sta_u32(add64(v654, cat_w(add_r(v656, v638), R([vdupq_n_u32(0); 2]))), v256, v614);
							v661 = fla(cx.fp as u64 + 48312, 216);
							v662 = ld_u64(((cx.fp as u64 + 48312)) as *const u8, iota(0), 216);
							v664 = lda_u32(add64(v662, splat64(12u64 as u64)), v649);
							v667 = and_r(v309, cne_r(v664, splat(0u32 as u32)));
							v668 = and_r(v256, v667);
							v669 = bic_r(v256, v667);
							v670 = any(&v668);
							if v670 {
								v689 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
								v690 = fla(cx.fp as u64 + 55100, 64);
								v691 = ld_u32(((cx.fp as u64 + 55100)) as *const u8, iota(0), 64);
								sta_u32(add64(v689, cat_w(add_r(v691, mul_r(splat(4u32 as u32), v614)), R([vdupq_n_u32(0); 2]))), v668, v634);
								break 'b76;
							} else {
								break 'b76;
							}
						}
						v699 = any(&v669);
						if v699 {
							v701 = and_r(v669, v310);
							v702 = any(&v701);
							if v702 {
								v705 = fla(cx.fp as u64 + 62464, 216);
								cpy(at((cx.fp as u64 + 62464), iota(0), 216), at((cx.fp as u64 + 48128), iota(0), 216), &v701, 216);
								v707 = fla(cx.fp as u64 + 62648, 216);
								v708 = ld_u64(((cx.fp as u64 + 62648)) as *const u8, iota(0), 216);
								v710 = lda_u32(add64(v708, splat64(0u64 as u64)), v701);
								v711 = bsl_r(v701, v710, v230);
								(v714, v715, v716) = (v701, splat(0u32 as u32), v231);
								'l101: loop {
									v717 = any(&v714);
									if v717 {
										v720 = clt_r(v715, v711);
										v721 = and_r(v714, v720);
										v722 = any(&v721);
										if v722 {
											v726 = (((v192.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
											v728 = bsl_r(v721, splat(((v726 as u32)) as u32), v716);
											v729 = (words2(v715)[first(&v721)] as u32);
											v730 = ice3e2252cffdc5ee(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v721, v193, v634, splat(v729 as u32));
											v731 = add_r(v728, splat(40u32 as u32));
											v733 = i6586bd1b54651b82(Cx { fp: cx.fp.wrapping_add(64512), ..cx }, v721, splat64(v192 as u64), v731, v614, v729, v730);
											if v722 {
												v737 = bsl_r(v721, add_r(v715, splat(1u32 as u32)), v715);
												(v714, v715, v716) = (v721, v737, v728);
												continue 'l101;
											} else {
												(v673, v674, v675, v676, v677) = (v629, v630, v652, v711, v728);
												break 'b72;
											}
										} else {
											(v673, v674, v675, v676, v677) = (v629, v630, v652, v711, v716);
											break 'b72;
										}
									} else {
										(v673, v674, v675, v676, v677) = (v629, v630, v652, v711, v716);
										break 'b72;
									}
								}
							} else {
								(v673, v674, v675, v676, v677) = (v629, v630, v652, v230, v231);
								break 'b72;
							}
						} else {
							(v673, v674, v675, v676, v677) = (v629, v630, v652, v230, v231);
							break 'b72;
						}
					} else {
						(v673, v674, v675, v676, v677) = (v227, v228, v229, v230, v231);
						break 'b72;
					}
				}
				v678 = fla(cx.fp as u64 + 59652, 8);
				v679 = ld_u32(((cx.fp as u64 + 59652)) as *const u8, iota(0), 8);
				v680 = (((cx.fp as u64 + 59652).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
				v681 = add_r(v225, splat(v680 as u32));
				v682 = fla(cx.fp as u64 + 60164, 8);
				v683 = ld_u32(((cx.fp as u64 + 60164)) as *const u8, iota(0), 8);
				v684 = (((cx.fp as u64 + 60164).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
				v685 = add_r(v226, splat(v684 as u32));
				v686 = v213.wrapping_add(v91);
				if ((v686 < 64u32)) {
					(v213, v214, v215, v216, v217, v218, v219, v220, v221, v222, v223, v224, v225, v226, v227, v228, v229, v230, v231) = (v686, v253, v259, v300, v301, v302, v303, v313, v476, v477, v478, v479, v681, v685, v673, v674, v675, v676, v677);
					continue 'l29;
				} else {
					return;
				}
			}
		}
	}
}

/// `ch_next_step`, called.
pub(super) unsafe fn idc152417c7b95c92(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: i64, a3: bool, a4: i64, a5: i64) -> R<2> {
	let mut v1: R<2>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v28: R<2>;
	let mut v20: R<4>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	'b3: {
		v1 = k;
		v14 = false;
		v16 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v16 == 4294967295u32)) {
			v28 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v20 = fla(cx.fp as u64 + 8960, 368);
			v21 = (cx.fp as u64 + 20736);
			id4c4d36638eb6c39(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, a0, v16, 0u32, a1, 1u32, a2);
			v23 = (cx.fp as u64 + 64512);
			{ let f = [(v23 as u64); 8]; core::ptr::copy(f[first(&v1)] as *const u8, (v21 as u64) as *mut u8, 368); }
			cpy(at((cx.fp as u64 + 8960), iota(0), 368), [(v21 as u64); 8], &v1, 368);
			v26 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, v20);
			(v30, v31, v32, v33, v34, v35) = (v1, v26, splat(if v14 { u32::MAX } else { 0 }), splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v36 = any(&v30);
				if v36 {
					v39 = cne_r(v31, splat(4294967295u32 as u32));
					v40 = and_r(v30, v39);
					v41 = any(&v40);
					if v41 {
						'b11: {
							v44 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v40, a0, v16, v31, 2u32);
							v45 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v40, a0, v16, v31, 3u32);
							v46 = (!a3);
							if v46 {
								v49 = lt64s(splat64(a4 as u64), v44);
								v50 = eq64(splat64(a4 as u64), v44);
								v54 = bsl_r(v40, orr_r(v49, and_r(v50, lt64s(splat64(a5 as u64), v45))), v32);
								v56 = bsl_r(v40, ceq_r(v54, R([vdupq_n_u32(0); 2])), splat(if v46 { u32::MAX } else { 0 }));
								(v59, v60) = (v56, v54);
								break 'b11;
							} else {
								(v59, v60) = (splat(if v46 { u32::MAX } else { 0 }), v32);
								break 'b11;
							}
						}
						'b16: {
							v61 = v59;
							v62 = and_r(v40, v61);
							v63 = bic_r(v40, v62);
							v64 = any(&v63);
							if v64 {
								'b17: {
									v66 = ceq_r(v33, splat(4294967295u32 as u32));
									v67 = v66;
									v68 = bic_r(v63, v67);
									v69 = any(&v68);
									if v69 {
										v76 = lt64s(v44, v34);
										v77 = eq64(v44, v34);
										v81 = bsl_r(v68, orr_r(v76, and_r(v77, lt64s(v45, v35))), v66);
										v84 = v81;
										break 'b17;
									} else {
										v84 = v66;
										break 'b17;
									}
								}
								v85 = v84;
								v86 = and_r(v63, v85);
								v87 = bsl_r(v86, v31, v33);
								v88 = bsl_w(v86, v44, v34);
								v89 = bsl_w(v86, v45, v35);
								(v72, v73, v74) = (v87, v88, v89);
								break 'b16;
							} else {
								(v72, v73, v74) = (v33, v34, v35);
								break 'b16;
							}
						}
						if v41 {
							v91 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v40, v20);
							v92 = bsl_r(v40, v91, v31);
							(v30, v31, v32, v33, v34, v35) = (v40, v92, v60, v72, v73, v74);
							continue 'l4;
						} else {
							v28 = v72;
							break 'b3;
						}
					} else {
						v28 = v33;
						break 'b3;
					}
				} else {
					v28 = v33;
					break 'b3;
				}
			}
		}
	}
	return v28;
}

/// `state_owner`, called.
pub(super) unsafe fn idc2c909f7834b5db(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v5: u32;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v23: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v5 = 0u32;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20, v21, v22) = (v0, a1, splat(v5 as u32), splat(v5 as u32), v4);
			'l3: loop {
				'b9: {
					v23 = any(&v18);
					if v23 {
						v29 = cne_r(v19, splat(4294967295u32 as u32));
						v30 = and_r(v18, v29);
						v31 = any(&v30);
						if v31 {
							'b12: {
								v34 = fla(cx.fp as u64 + 6400, 80);
								v35 = fla(cx.fp as u64 + 8960, 80);
								v36 = (l64(a0)[first(&v30)] as u64);
								v38 = eq64(a0, splat64(v36 as u64));
								v39 = bic_r(v30, v38);
								v40 = any(&v39);
								if v40 {
									iabb93d5334a46cc7(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v30, a0, v19);
									v44 = fla(cx.fp as u64 + 20992, 80);
									cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v30, 80);
									break 'b12;
								} else {
									ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v30, v36, v19);
									v48 = fla(cx.fp as u64 + 20992, 80);
									cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v30, 80);
									break 'b12;
								}
							}
							cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 8960), iota(0), 80), &v30, 80);
							v52 = fla(cx.fp as u64 + 6444, 80);
							v53 = ld_u32(((cx.fp as u64 + 6444)) as *const u8, iota(0), 80);
							v55 = cge_r(a2, v53);
							v56 = and_r(v30, v55);
							v57 = fla(cx.fp as u64 + 6448, 80);
							v58 = ld_u32(((cx.fp as u64 + 6448)) as *const u8, iota(0), 80);
							v60 = clt_r(a2, v58);
							v61 = and_r(v56, v60);
							v62 = bic_r(v56, v60);
							v64 = bsl_r(v62, splat(4294967295u32 as u32), bsl_r(v61, v19, v20));
							v65 = bsl_r(v56, v64, v21);
							v66 = orr_r(v22, v56);
							v67 = bic_r(v30, v66);
							v68 = fla(cx.fp as u64 + 6452, 80);
							v69 = ld_u32(((cx.fp as u64 + 6452)) as *const u8, iota(0), 80);
							v70 = bsl_r(v67, v69, v19);
							(v18, v19, v20, v21, v22) = (v67, v70, v64, v65, v66);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v25 = bic_r(v0, v22);
				v26 = bsl_r(v25, splat(4294967295u32 as u32), v21);
				v16 = v26;
				break 'b4;
			}
		} else {
			v14 = i2532ae07d07d8912(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v16 = v14;
			break 'b4;
		}
	}
	return v16;
}

