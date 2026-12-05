//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `rr_entry`, called.
pub(super) unsafe fn ic75b03427a55b49a(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(24u64 as u64)), v0);
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v0);
			v18 = add64(a0, splat64(32u64 as u64));
			v19 = lda_u64(v16, v0);
			v20 = i7e044f5b4ab15ea7(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v17, v18, v19, a1);
			v25 = lda_u32(add64(v15, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v20)), R([vdupq_n_u32(0); 2]))), v0);
			v29 = v25;
			break 'b3;
		} else {
			v27 = i7525e0fed5e173fa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `consolidate_encsum_items_n`, called.
pub(super) unsafe fn ic77ced6d7c3dd100(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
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
	let mut v24: R<4>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<4>;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	v3 = k;
	v10 = fla((cx.fp as u64).wrapping_add(7424), 216);
	v11 = fla((cx.fp as u64).wrapping_add(14336), 216);
	i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
	v13 = fla((cx.fp as u64).wrapping_add(52736), 216);
	cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(52736), &v3, 216);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v3, 216);
	v16 = fla((cx.fp as u64).wrapping_add(21248), 64);
	v17 = a1.wrapping_add(4u64);
	v18 = (((v17 as u64)) as *const u32).read_unaligned();
	v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v18);
	v20 = fla((cx.fp as u64).wrapping_add(7636), 216);
	v21 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
	v22 = fla((cx.fp as u64).wrapping_add(23296), 64);
	if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v19, v21);
	v24 = fla((cx.fp as u64).wrapping_add(35840), 64);
	cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35840), &v3, 64);
	cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v3, 64);
	v27 = (((v17 as u64)) as *const u32).read_unaligned();
	v28 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v27);
	v29 = fla((cx.fp as u64).wrapping_add(25600), 104);
	v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v32 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v31);
	v33 = fla((cx.fp as u64).wrapping_add(32768), 64);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v3, 64);
	v35 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v37 = lda_u32(add64(v35, splat64(4u64 as u64)), v3);
	v38 = fla((cx.fp as u64).wrapping_add(28928), 104);
	i00c8dd84ede31406(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v32 as u64), v10, v37);
	v40 = fla((cx.fp as u64).wrapping_add(58880), 104);
	cpyb((cx.fp as u64).wrapping_add(28928), (cx.fp as u64).wrapping_add(58880), &v3, 104);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(28928), &v3, 104);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v3, 64);
	v44 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v46 = lda_u32(add64(v44, splat64(8u64 as u64)), v3);
	v48 = cne_r(v46, splat(0u32 as u32));
	v49 = bic_r(v3, v48);
	v50 = fla((cx.fp as u64).wrapping_add(25700), 104);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(25700)) as *const u8, iota(0), 104);
	v52 = fla((cx.fp as u64).wrapping_add(25696), 104);
	v53 = ld_u32(((cx.fp as u64).wrapping_add(25696)) as *const u8, iota(0), 104);
	return bsl_r(v49, mul_r(mul_r(v51, v53), splat(6u32 as u32)), splat(0u32 as u32));
}

/// `src_item`, called.
pub(super) unsafe fn ic7bd6a0b383620dd(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v12: u32;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<4>;
	let mut v28: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v82: R<2>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: u64;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v105: R<4>;
	let mut v109: R<4>;
	let mut v114: R<2>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v13 = fla((cx.fp as u64).wrapping_add(7680), 80);
		v15 = lda_u32(add64(a0, splat64(200u64 as u64)), v2);
		v16 = fla((cx.fp as u64).wrapping_add(10240), 80);
		v17 = (l64(a0)[first(&v2) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v15);
			v24 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(27648), &v2, 80);
			break 'b3;
		} else {
			ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, v17, v15);
			v28 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(27648), &v2, 80);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(10240), &v2, 80);
	(v33, v34, v35, v36) = (v2, a1, splat(0u32 as u32), v8);
	'l4: loop {
		'b9: {
			v37 = fla((cx.fp as u64).wrapping_add(7728), 80);
			v38 = ld_u32(((cx.fp as u64).wrapping_add(7728)) as *const u8, iota(0), 80);
			v39 = fla((cx.fp as u64).wrapping_add(7724), 80);
			v40 = ld_u32(((cx.fp as u64).wrapping_add(7724)) as *const u8, iota(0), 80);
			v41 = sub_r(v38, v40);
			v42 = ib1f84f8a683b9341(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v33, v13);
			v43 = add_r(v41, v42);
			v44 = clt_r(v34, v43);
			v45 = v44;
			v46 = bic_r(v33, v45);
			v47 = add_r(v35, splat(1u32 as u32));
			v49 = lda_u32(add64(a0, splat64(204u64 as u64)), v46);
			v52 = orr_r(v44, ceq_r(v47, v49));
			v53 = and_r(v33, v52);
			v54 = any(&v53);
			if v54 {
				'b10: {
					sta_u8(a3, v53, and_r(cge_r(v34, v41), splat(1)));
					v58 = cne_r(lda_u8(a3, v53), R([vdupq_n_u32(0); 2]));
					v59 = v58;
					v60 = and_r(v53, v59);
					v61 = bic_r(v53, v59);
					v62 = any(&v60);
					if v62 {
						v69 = fla((cx.fp as u64).wrapping_add(7696), 80);
						v70 = ld_u64(((cx.fp as u64).wrapping_add(7696)) as *const u8, iota(0), 80);
						v71 = ld_u64(((cx.fp as u64).wrapping_add(7696)) as *const u8, iota(0), 80);
						v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v60);
						v76 = i49729403a07e9f07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v70, 0u32, sub_r(add_r(v73, v34), v41), splat(1u32 as u32), 0u64);
						v78 = lo::<2, 4>(v76);
						v81 = v78;
						break 'b10;
					} else {
						v81 = splat(v12 as u32);
						break 'b10;
					}
				}
				v82 = ld_u32(((cx.fp as u64).wrapping_add(7724)) as *const u8, iota(0), 80);
				sta_u32(a2, v53, bsl_r(v61, add_r(v82, v34), v81));
				v86 = fla((cx.fp as u64).wrapping_add(16384), 80);
				cpyb((cx.fp as u64).wrapping_add(16384), (cx.fp as u64).wrapping_add(7680), &v53, 80);
				v88 = orr_r(v36, v53);
				v65 = v88;
				break 'b9;
			} else {
				v65 = v36;
				break 'b9;
			}
		}
		'b15: {
			v66 = bic_r(v33, v65);
			v67 = any(&v66);
			if v67 {
				'b16: {
					v91 = bsl_r(v66, sub_r(v34, v43), v34);
					v92 = fla((cx.fp as u64).wrapping_add(7732), 80);
					v93 = ld_u32(((cx.fp as u64).wrapping_add(7732)) as *const u8, iota(0), 80);
					v94 = fla((cx.fp as u64).wrapping_add(13568), 80);
					v95 = (l64(a0)[first(&v66) & 7] as u64);
					v97 = eq64(a0, splat64(v95 as u64));
					v98 = bic_r(v66, v97);
					v99 = any(&v98);
					if v99 {
						i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v66, a0, v93);
						v105 = fla((cx.fp as u64).wrapping_add(27648), 80);
						cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(27648), &v66, 80);
						break 'b16;
					} else {
						ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v66, v95, v93);
						v109 = fla((cx.fp as u64).wrapping_add(27648), 80);
						cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(27648), &v66, 80);
						break 'b16;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(13568), &v66, 80);
				v102 = v91;
				break 'b15;
			} else {
				v102 = v34;
				break 'b15;
			}
		}
		if v67 {
			v114 = bsl_r(v66, v47, v35);
			if v67 {
				(v33, v34, v35, v36) = (v66, v102, v114, v65);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `plan_order_patterns`'s chunk of every lane.
pub(super) unsafe fn ic831f2fdcb680eb4(cx: Cx) {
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
	i54c1ea368ee1fab2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cands_of`, called.
pub(super) unsafe fn ic887e4191bc74a4d(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v26: R<4>;
	let mut v27: bool;
	let mut v54: R<2>;
	let mut v52: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v81: R<4>;
	v0 = k;
	v6 = 0u32;
	v7 = (((a1 as u64)) as *const u32).read_unaligned();
	v9 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v10 = fla((cx.fp as u64).wrapping_add(5888), 24);
	{ let i = words2(iota(0)); stj_u32(v0, splat(v7 as u32), |j| (((cx.fp as u64).wrapping_add(5888)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v12 = fla((cx.fp as u64).wrapping_add(5892), 24);
	{ let i = words2(iota(0)); stj_u32(v0, splat(v9 as u32), |j| (((cx.fp as u64).wrapping_add(5892)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v14 = fla((cx.fp as u64).wrapping_add(5896), 24);
	v15 = ia28861ce82a7fdd3(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v7);
	{ let i = words2(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64).wrapping_add(5896)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(5900), 24);
	v18 = ia28861ce82a7fdd3(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v9);
	{ let i = words2(iota(0)); stj_u32(v0, v18, |j| (((cx.fp as u64).wrapping_add(5900)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	(v21, v22, v23) = (v0, splat(v9 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v29 = cne_r(v22, splat(4294967295u32 as u32));
				v32 = and_r(v29, cne_r(v22, splat(v7 as u32)));
				v33 = and_r(v21, v32);
				v34 = any(&v33);
				if v34 {
					v37 = fla((cx.fp as u64).wrapping_add(7168), 80);
					v38 = fla((cx.fp as u64).wrapping_add(9728), 80);
					ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, a0, v22);
					v40 = fla((cx.fp as u64).wrapping_add(22016), 80);
					cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(22016), &v33, 80);
					cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(9728), &v33, 80);
					v43 = i8c76468a2734a887(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, v37);
					v45 = bsl_r(v33, add_r(v23, v43), v23);
					v46 = fla((cx.fp as u64).wrapping_add(7220), 80);
					v47 = ld_u32(((cx.fp as u64).wrapping_add(7220)) as *const u8, iota(0), 80);
					v48 = bsl_r(v33, v47, v22);
					(v21, v22, v23) = (v33, v48, v45);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v26 = fla((cx.fp as u64).wrapping_add(5908), 24);
			v27 = (v7 == 4294967295u32);
			if v27 {
				v54 = splat(if v27 { u32::MAX } else { 0 });
				break 'b9;
			} else {
				v52 = cne_r(v22, splat(v7 as u32));
				v54 = v52;
				break 'b9;
			}
		}
		'b12: {
			{ let i = words2(iota(0)); stj_u8(v0, and_r(v54, splat(1)), |j| (((cx.fp as u64).wrapping_add(5908)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v56 = fla((cx.fp as u64).wrapping_add(5904), 24);
			v57 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(5908)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
			v58 = v57;
			v59 = and_r(v0, v58);
			v60 = bic_r(v0, v58);
			v61 = any(&v59);
			if v61 {
				v63 = ld_u32(((cx.fp as u64).wrapping_add(5896)) as *const u8, iota(0), 24);
				v64 = ld_u32(((cx.fp as u64).wrapping_add(5900)) as *const u8, iota(0), 24);
				v66 = cgt_r(v63, v64);
				v67 = and_r(v59, v66);
				v68 = bic_r(v59, v66);
				v69 = ld_u32(((cx.fp as u64).wrapping_add(5896)) as *const u8, iota(0), 24);
				v70 = ld_u32(((cx.fp as u64).wrapping_add(5900)) as *const u8, iota(0), 24);
				v71 = bsl_r(v68, v70, v69);
				v74 = v71;
				break 'b12;
			} else {
				v74 = splat(v6 as u32);
				break 'b12;
			}
		}
		v75 = ld_u32(((cx.fp as u64).wrapping_add(5900)) as *const u8, iota(0), 24);
		v76 = ld_u32(((cx.fp as u64).wrapping_add(5896)) as *const u8, iota(0), 24);
		{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v60, add_r(sub_r(v75, v76), v23), v74), |j| (((cx.fp as u64).wrapping_add(5904)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v81 = fla((cx.fp as u64).wrapping_add(12288), 24);
		cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(5888), &v0, 24);
		return ;
	}
}

/// `seq_val`, called.
pub(super) unsafe fn ic8b1138b2e8f039c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v7: i64;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	'b5: {
		v0 = k;
		v7 = 0i64;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = i8df10c72552638ed(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, a0, a1, a2);
				v20 = lda_u32(a1, v0);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v0, v22);
				v24 = bic_r(v0, v22);
				v25 = any(&v23);
				if v25 {
					v31 = add64(a1, splat64(8u64 as u64));
					v32 = lda_u32(v31, v23);
					v33 = lda_u32(v31, v23);
					v35 = ib13d432105be6e87(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v23, a0, a1, a2, cge_r(v33, splat(3u32 as u32)));
					v36 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v23, v32, v19, v35);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v40 = bsl_w(v24, v19, v39);
			v29 = v40;
			break 'b5;
		} else {
			v27 = i21054b928f317910(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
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

/// `probe_open_below`, called.
pub(super) unsafe fn ic8e0b9254de75a89(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v9: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v101: R<4>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v141: bool;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v245: bool;
	let mut v169: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v258: u32;
	let mut v259: R<4>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v274: R<4>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v196: bool;
	let mut v288: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v290: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v306: R<4>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v313: R<4>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v326: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v346: bool;
	let mut v423: R<2>;
	let mut v348: R<4>;
	let mut v349: R<4>;
	let mut v351: R<4>;
	let mut v353: R<2>;
	let mut v354: R<4>;
	let mut v355: R<2>;
	let mut v358: R<4>;
	let mut v361: R<2>;
	let mut v369: R<4>;
	let mut v373: R<2>;
	let mut v378: R<2>;
	let mut v379: R<4>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: bool;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: bool;
	let mut v398: R<2>;
	let mut v400: R<4>;
	let mut v402: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<4>;
	let mut v411: R<4>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	'b5: {
		v9 = k;
		v35 = (l64(a0)[first(&v9) & 7] as u64);
		v37 = eq64(a0, splat64(v35 as u64));
		v38 = bic_r(v9, v37);
		v39 = (l64(a1)[first(&v9) & 7] as u64);
		v41 = eq64(a1, splat64(v39 as u64));
		v42 = bic_r(v9, v41);
		v43 = orr_r(v38, v42);
		v44 = any(&v43);
		if v44 {
			v46 = add64(a0, splat64(352u64 as u64));
			v47 = lda_u32(v46, v9);
			v49 = ceq_r(v47, splat(4294967295u32 as u32));
			v50 = and_r(v9, v49);
			v51 = bic_r(v9, v50);
			v52 = any(&v51);
			if v52 {
				v59 = lda_u32(add64(a0, splat64(304u64 as u64)), v51);
				(v62, v63) = (v51, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v64 = any(&v62);
						if v64 {
							'b12: {
								v88 = clt_r(v63, v59);
								v89 = v88;
								v90 = and_r(v62, v89);
								v92 = lda_u32(add64(a1, splat64(56u64 as u64)), v90);
								v94 = and_r(v88, clt_r(v63, v92));
								v95 = v94;
								v96 = and_r(v62, v95);
								v97 = any(&v96);
								if v97 {
									v101 = lda_u64(add64(a1, splat64(24u64 as u64)), v96);
									v104 = lda_u8(add64(v101, cat_w(v63, R([vdupq_n_u32(0); 2]))), v96);
									v105 = v104;
									v107 = lda_u64(add64(a0, splat64(280u64 as u64)), v96);
									v114 = bsl_r(v96, ceq_r(v105, and_r((lo::<2, 4>(shrv64(v107, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v63), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v94);
									v117 = v114;
									break 'b12;
								} else {
									v117 = v94;
									break 'b12;
								}
							}
							v118 = v117;
							v119 = and_r(v62, v118);
							v120 = any(&v119);
							if v120 {
								v123 = bsl_r(v119, add_r(v63, splat(1u32 as u32)), v63);
								v124 = bic_r(v119, v50);
								(v62, v63) = (v124, v123);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v66 = ceq_r(v63, v59);
						v67 = v66;
						v68 = and_r(v51, v67);
						v70 = lda_u32(add64(a1, splat64(56u64 as u64)), v68);
						v72 = and_r(v66, clt_r(v59, v70));
						v73 = v72;
						v74 = and_r(v51, v73);
						v76 = lda_u64(add64(a1, splat64(24u64 as u64)), v74);
						v79 = lda_u8(add64(v76, cat_w(v59, R([vdupq_n_u32(0); 2]))), v74);
						v80 = v79;
						v81 = lda_u32(v46, v74);
						v84 = and_r(v72, ceq_r(v80, v81));
						v85 = and_r(v51, v84);
						v86 = any(&v85);
						if v86 {
							v128 = lda_u32(add64(a1, splat64(44u64 as u64)), v85);
							v129 = add64(a1, splat64(48u64 as u64));
							v130 = lda_u32(v129, v85);
							(v138, v139, v140) = (v85, v128, v130);
							'l17: loop {
								'b25: {
									v141 = any(&v138);
									if v141 {
										v148 = clt_r(v139, v140);
										v149 = and_r(v138, v148);
										v150 = any(&v149);
										if v150 {
											v154 = R(core::array::from_fn(|r| vshlq_u32(add_r(v139, v140).0[r], vdupq_n_s32(-1))));
											v155 = i9b6d21aad25f8d32(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v149, a0, a1, v154, v59);
											v157 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v155.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v158 = and_r(v149, v157);
											v159 = bic_r(v149, v157);
											v161 = bsl_r(v158, add_r(v154, splat(1u32 as u32)), v139);
											v162 = bsl_r(v159, v154, v140);
											v163 = bic_r(v149, v50);
											(v138, v139, v140) = (v163, v161, v162);
											continue 'l17;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v143 = bic_r(v85, v50);
								v144 = lda_u32(v129, v143);
								v145 = bsl_r(v143, v144, v140);
								(v166, v167, v168) = (v143, v139, v145);
								'l27: loop {
									'b37: {
										v169 = any(&v166);
										if v169 {
											v175 = clt_r(v167, v168);
											v176 = and_r(v166, v175);
											v177 = any(&v176);
											if v177 {
												v181 = R(core::array::from_fn(|r| vshlq_u32(add_r(v167, v168).0[r], vdupq_n_s32(-1))));
												v182 = i9b6d21aad25f8d32(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v176, a0, a1, v181, v59);
												v184 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v182.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v185 = and_r(v176, v184);
												v186 = bic_r(v176, v184);
												v188 = bsl_r(v185, add_r(v181, splat(1u32 as u32)), v167);
												v189 = bsl_r(v186, v181, v168);
												v190 = bic_r(v176, v50);
												(v166, v167, v168) = (v190, v188, v189);
												continue 'l27;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									}
									v171 = bsl_r(v143, v139, v167);
									v172 = bsl_r(v143, v167, v168);
									(v193, v194, v195) = (v143, v171, v172);
									'l40: loop {
										'b48: {
											v196 = any(&v193);
											if v196 {
												v210 = clt_r(v194, v195);
												v211 = and_r(v193, v210);
												v212 = any(&v211);
												if v212 {
													v216 = R(core::array::from_fn(|r| vshlq_u32(add_r(v194, v195).0[r], vdupq_n_s32(-1))));
													v217 = lda_u32(v46, v211);
													v218 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v211, a1, v216, v217);
													v220 = lda_u64(add64(a0, splat64(360u64 as u64)), v211);
													v222 = lt64s(v218, v220);
													v223 = and_r(v211, v222);
													v224 = bic_r(v211, v222);
													v226 = bsl_r(v223, add_r(v216, splat(1u32 as u32)), v194);
													v227 = bsl_r(v224, v216, v195);
													v228 = bic_r(v211, v50);
													(v193, v194, v195) = (v228, v226, v227);
													continue 'l40;
												} else {
													break 'b48;
												}
											} else {
												break 'b48;
											}
										}
										sta_u32(add64(a0, splat64(320u64 as u64)), v143, splat(0u32 as u32));
										sta_u32(add64(a0, splat64(336u64 as u64)), v143, v59);
										sta_u32(add64(a0, splat64(328u64 as u64)), v143, v139);
										sta_u32(add64(a0, splat64(332u64 as u64)), v143, v194);
										v206 = bsl_r(v143, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										v207 = orr_r(v50, v143);
										(v133, v134) = (v207, v206);
										break 'b18;
									}
								}
							}
						} else {
							(v133, v134) = (v50, splat(if false { u32::MAX } else { 0 }));
							break 'b18;
						}
					}
					v135 = bic_r(v51, v133);
					v136 = any(&v135);
					if v136 {
						v232 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v135), R([vdupq_n_u32(0); 2]));
						v233 = v232;
						v234 = bic_r(v135, v233);
						v235 = lda_u64(a1, v234);
						v237 = lda_u32(add64(v235, splat64(36u64 as u64)), v234);
						v238 = bsl_r(v234, v237, splat(0u32 as u32));
						(v241, v242, v243, v244) = (v135, splat(0u32 as u32), v133, v134);
						'l26: loop {
							'b34: {
								v245 = any(&v241);
								if v245 {
									v253 = clt_r(v242, v238);
									v254 = and_r(v241, v253);
									v255 = any(&v254);
									if v255 {
										'b41: {
											v258 = (words2(v242)[first(&v254) & 7] as u32);
											v259 = i4ad48a693a569d99(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v254, a1, v258);
											v261 = lda_u32(add64(v259, splat64(4u64 as u64)), v254);
											v262 = ceq_r(v261, splat(2u32 as u32));
											v263 = v262;
											v264 = and_r(v254, v263);
											v266 = lda_u32(add64(v259, splat64(0u64 as u64)), v264);
											v268 = and_r(v262, cgt_r(v266, v59));
											v269 = v268;
											v270 = and_r(v254, v269);
											v271 = any(&v270);
											if v271 {
												v274 = add64(v259, splat64(8u64 as u64));
												v278 = lda_u16(add64(v274, cat_w(mul_r(splat(2u32 as u32), v59), R([vdupq_n_u32(0); 2]))), v270);
												v279 = v278;
												v280 = lda_u32(v46, v270);
												v282 = bsl_r(v270, ceq_r(v279, v280), v268);
												(v285, v286, v287) = (v254, splat(0u32 as u32), v282);
												break 'b41;
											} else {
												(v285, v286, v287) = (v254, splat(0u32 as u32), v268);
												break 'b41;
											}
										}
										'l41: loop {
											'b51: {
												v288 = any(&v285);
												if v288 {
													v301 = and_r(clt_r(v286, v59), v287);
													v302 = and_r(v285, v301);
													v303 = any(&v302);
													if v303 {
														v306 = add64(v259, splat64(8u64 as u64));
														v310 = lda_u16(add64(v306, cat_w(mul_r(splat(2u32 as u32), v286), R([vdupq_n_u32(0); 2]))), v302);
														v311 = v310;
														v313 = lda_u64(add64(a0, splat64(280u64 as u64)), v302);
														v320 = bsl_r(v302, ceq_r(v311, and_r((lo::<2, 4>(shrv64(v313, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v286), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v287);
														v321 = bic_r(v302, v243);
														v322 = any(&v321);
														if v322 {
															v326 = bsl_r(v321, add_r(v286, splat(1u32 as u32)), v286);
															(v285, v286, v287) = (v321, v326, v320);
															continue 'l41;
														} else {
															v290 = v320;
															break 'b51;
														}
													} else {
														v290 = v287;
														break 'b51;
													}
												} else {
													v290 = v287;
													break 'b51;
												}
											}
											'b58: {
												v291 = bic_r(v254, v243);
												v293 = ceq_r(v290, R([vdupq_n_u32(0); 2]));
												v294 = and_r(v291, v293);
												v295 = bic_r(v291, v294);
												v296 = bic_r(v295, v243);
												v297 = any(&v296);
												if v297 {
													'b59: {
														sta_u32(add64(a0, splat64(320u64 as u64)), v296, splat(4u32 as u32));
														v332 = cne_r(v59, splat(0u32 as u32));
														v333 = and_r(v296, v332);
														v334 = bic_r(v296, v332);
														v335 = any(&v333);
														if v335 {
															i5e65e7ad03410ddc(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v333, a0, v259);
															break 'b59;
														} else {
															break 'b59;
														}
													}
													'b64: {
														v346 = any(&v334);
														if v346 {
															v348 = lda_u64(a1, v334);
															v349 = v259;
															v351 = sub64(v349, v348);
															v353 = lo::<2, 4>(({ let w0 = l64(v351); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }));
															v354 = add64(a0, splat64(340u64 as u64));
															v355 = add_r(v353, splat(40u32 as u32));
															v358 = cat_w(and_r(v355, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
															v361 = lda_u32(add64(v348, cat_w(v355, R([vdupq_n_u32(0); 2]))), v334);
															sta_u32(v354, v334, (lo::<2, 4>(add64(v358, mul64(sx64(v361), splat64((4i64 as i64) as u64))))));
															sta_u32(add64(a0, splat64(328u64 as u64)), v334, splat(0u32 as u32));
															v369 = add64(a0, splat64(332u64 as u64));
															v373 = lda_u32(add64(v348, cat_w(add_r(v355, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v334);
															sta_u32(v369, v334, v373);
															break 'b64;
														} else {
															break 'b64;
														}
													}
													v378 = lda_u32(add64(a0, splat64(328u64 as u64)), v296);
													v379 = add64(a0, splat64(332u64 as u64));
													v380 = lda_u32(v379, v296);
													(v382, v383, v384) = (v296, v378, v380);
													'l65: loop {
														'b70: {
															v385 = any(&v382);
															if v385 {
																v392 = clt_r(v383, v384);
																v393 = and_r(v382, v392);
																v394 = any(&v393);
																if v394 {
																	v398 = R(core::array::from_fn(|r| vshlq_u32(add_r(v383, v384).0[r], vdupq_n_s32(-1))));
																	v400 = lda_u64(add64(a0, splat64(184u64 as u64)), v393);
																	v402 = lda_u32(add64(a0, splat64(340u64 as u64)), v393);
																	v407 = lda_u32(add64(v400, cat_w(add_r(v402, mul_r(splat(4u32 as u32), v398)), R([vdupq_n_u32(0); 2]))), v393);
																	v408 = lda_u32(v46, v393);
																	v409 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v393, a1, v407, v408);
																	v411 = lda_u64(add64(a0, splat64(360u64 as u64)), v393);
																	v413 = lt64s(v409, v411);
																	v414 = and_r(v393, v413);
																	v415 = bic_r(v393, v413);
																	v417 = bsl_r(v414, add_r(v398, splat(1u32 as u32)), v383);
																	v418 = bsl_r(v415, v398, v384);
																	v419 = bic_r(v393, v243);
																	(v382, v383, v384) = (v419, v417, v418);
																	continue 'l65;
																} else {
																	break 'b70;
																}
															} else {
																break 'b70;
															}
														}
														sta_u32(v379, v296, v383);
														v388 = bsl_r(v296, splat(if true { u32::MAX } else { 0 }), v244);
														v389 = orr_r(v243, v296);
														(v338, v339) = (v389, v388);
														break 'b58;
													}
												} else {
													(v338, v339) = (v243, v244);
													break 'b58;
												}
											}
											v340 = bic_r(v254, v338);
											v341 = any(&v340);
											if v341 {
												v423 = bsl_r(v340, add_r(v242, splat(1u32 as u32)), v242);
												(v241, v242, v243, v244) = (v340, v423, v338, v339);
												continue 'l26;
											} else {
												(v247, v248) = (v338, v339);
												break 'b34;
											}
										}
									} else {
										(v247, v248) = (v243, v244);
										break 'b34;
									}
								} else {
									(v247, v248) = (v243, v244);
									break 'b34;
								}
							}
							v249 = bic_r(v135, v247);
							v250 = bsl_r(v249, splat(if false { u32::MAX } else { 0 }), v248);
							v56 = v250;
							break 'b5;
						}
					} else {
						v56 = v134;
						break 'b5;
					}
				}
			} else {
				v56 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v54 = ifdf03f62f93abb58(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v9, v35, v39);
			v56 = splat(if v54 { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v56;
}

/// `consolidate_pscan_items`'s chunk of every lane.
pub(super) unsafe fn ic8ff014b449da39d(cx: Cx) {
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
	i6e7db01452e646c1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_map_entry`, called.
pub(super) unsafe fn ic91a5afc071a7275(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<4>, a5: R<2>) -> R<2> {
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
												v104 = i3226355038e9fda1(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v94, a0, a1, a2, a3, v80, a4, a5);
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
			v47 = i1d8a7cc36005563d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, v20, v25, a3, v30, a5);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `merge_encplan_items_inner`, called.
pub(super) unsafe fn ic93d93b0216869dd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v142: R<2>;
	let mut v145: R<2>;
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = if1cf557008c8b5f7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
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

/// `house_hash_inner`, called.
pub(super) unsafe fn ic952cc0c66c5d191(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v142: u32;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v193: u32;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v184: u32;
	let mut v185: u64;
	let mut v200: R<2>;
	let mut v203: u32;
	let mut v208: u32;
	let mut v210: R<2>;
	let mut v211: u32;
	let mut v213: R<2>;
	let mut v215: R<4>;
	let mut v217: u64;
	let mut v219: R<2>;
	let mut v221: u32;
	let mut v228: u32;
	let mut v236: u32;
	v7 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(7936);
	v67 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(40448);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v7, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v7, v111);
		v113 = bic_r(v7, v112);
		v114 = any(&v113);
		if v114 {
			'b13: {
				v125 = (cx.fp as u64).wrapping_add(23808);
				core::ptr::copy((v66 as u64) as *const u8, (v125 as u64) as *mut u8, 176);
				v128 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v113, v125, v128);
				v130 = (((v83 as u64)) as *const u64).read_unaligned();
				v132 = v129.wrapping_add(((v130 as u64)));
				v134 = (((v132.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v136 = (((v132.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v134 < v136)) {
					v142 = v134;
					break 'b13;
				} else {
					v142 = v136;
					break 'b13;
				}
			}
			v144 = cge_r(v94, splat(v142 as u32));
			v145 = and_r(v113, v144);
			v146 = orr_r(v112, v145);
			v147 = bic_r(v113, v146);
			v148 = any(&v147);
			if v148 {
				v150 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v132, v94, 0u32);
				v152 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v66, (lo::<2, 4>(v150)));
				v153 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v132, v94, 1u32);
				v154 = lo::<2, 4>(v153);
				v155 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v132, v94, 2u32);
				v156 = lo::<2, 4>(v155);
				v157 = fla((cx.fp as u64).wrapping_add(20992), 32);
				zrob((cx.fp as u64).wrapping_add(20992), &v147, 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(1779033703u32 as u32), |j| (((cx.fp as u64).wrapping_add(20992)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v160 = fla((cx.fp as u64).wrapping_add(20996), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(3144134277u32 as u32), |j| (((cx.fp as u64).wrapping_add(20996)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v162 = fla((cx.fp as u64).wrapping_add(21000), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(1013904242u32 as u32), |j| (((cx.fp as u64).wrapping_add(21000)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v164 = fla((cx.fp as u64).wrapping_add(21004), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(2773480762u32 as u32), |j| (((cx.fp as u64).wrapping_add(21004)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v166 = fla((cx.fp as u64).wrapping_add(21008), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(1359893119u32 as u32), |j| (((cx.fp as u64).wrapping_add(21008)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v168 = fla((cx.fp as u64).wrapping_add(21012), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(2600822924u32 as u32), |j| (((cx.fp as u64).wrapping_add(21012)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v170 = fla((cx.fp as u64).wrapping_add(21016), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(528734635u32 as u32), |j| (((cx.fp as u64).wrapping_add(21016)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v172 = fla((cx.fp as u64).wrapping_add(21020), 32);
				{ let i = words2(iota(0)); stj_u32(v147, splat(1541459225u32 as u32), |j| (((cx.fp as u64).wrapping_add(21020)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v176 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(v156, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v179, v180) = (v147, splat(0u32 as u32));
				'l16: loop {
					'b21: {
						v181 = any(&v179);
						if v181 {
							v188 = clt_r(v180, v176);
							v189 = and_r(v179, v188);
							v190 = any(&v189);
							if v190 {
								v193 = (words2(v180)[first(&v189) & 7] as u32);
								i1e269995fe57bfda(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v189, v157, v152, v154, v156, v193);
								v195 = bic_r(v189, v146);
								v196 = any(&v195);
								if v196 {
									v200 = bsl_r(v195, add_r(v180, splat(1u32 as u32)), v180);
									(v179, v180) = (v195, v200);
									continue 'l16;
								} else {
									break 'b21;
								}
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					}
					v184 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v185 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v66, v184);
					if v148 {
						v203 = 0u32;
						'l26: loop {
							'b30: {
								if v148 {
									v208 = 0u32;
									'l29: loop {
										v210 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v94));
										v211 = 4u32.wrapping_mul(v203);
										v213 = add_r(add_r(v210, splat(v211 as u32)), splat(v208 as u32));
										v215 = add64(splat64(v185 as u64), cat_w(v213, R([vdupq_n_u32(0); 2])));
										v217 = ((v203 as u64)).wrapping_mul(4u64);
										v219 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add((v217 as u64))) as *const u8, iota(0), 32);
										v221 = 24u32.wrapping_sub(8u32.wrapping_mul(v208));
										{ let i = words2(v213); stj_u8(v147, and_r(R(core::array::from_fn(|r| vshlq_u32(v219.0[r], vdupq_n_s32(-(((v221 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v148 {
											v228 = v208.wrapping_add(1u32);
											if v148 {
												if ((v228 < 4u32)) {
													v208 = v228;
													continue 'l29;
												} else {
													break 'b30;
												}
											} else {
												break 'b30;
											}
										} else {
											break 'b30;
										}
									}
								} else {
									break 'b30;
								}
							}
							if v148 {
								v236 = v203.wrapping_add(1u32);
								if v148 {
									if ((v236 < 8u32)) {
										v203 = v236;
										continue 'l26;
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
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ranged_get`, called.
pub(super) unsafe fn ic95c4482e3d84ee1(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v13: R<2>;
	let mut v19: i64;
	let mut v23: i64;
	let mut v25: i32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v37: i64;
	let mut v39: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v70: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v80: R<4>;
	let mut v84: R<4>;
	let mut v87: R<4>;
	'b3: {
		v8 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v19 = 0i64;
		v23 = (((8u32 & ((!3u32)))) as i64);
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v31 = a0.wrapping_add(((((v23.wrapping_add((((v25 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = mul_r(a2, splat(24u32 as u32));
		v34 = add64(splat64(v31 as u64), cat_w(v32, R([vdupq_n_u32(0); 2])));
		v37 = (((16u32 & ((!7u32)))) as i64);
		v39 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v8, v32), 1);
		v45 = add64(v34, cat_w((lo::<2, 4>(add64(splat64(v37 as u64), mul64(sx64(v39), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
		v46 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v47 = and_r(a1, splat(4095u32 as u32));
		v49 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v32), 1);
		v51 = ceq_r(v49, splat(1u32 as u32));
		v52 = and_r(v8, v51);
		v53 = any(&v52);
		if v53 {
			v58 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v52, add64(v45, cat_w(mul_r(v46, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			(v61, v62) = (v52, v58);
			break 'b3;
		} else {
			(v61, v62) = (v13, splat64(v19 as u64));
			break 'b3;
		}
	}
	'b6: {
		v63 = bic_r(v8, v61);
		v64 = any(&v63);
		if v64 {
			v66 = mul_r(splat(2u32 as u32), v46);
			v70 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v63, add64(v45, cat_w(mul_r(v66, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			v75 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v63, add64(v45, cat_w(mul_r(add_r(v66, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			v76 = v70;
			v78 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v63, v32), 1);
			v80 = shlv64(v76, and_r(lo::<2, 4>(cat_w(v78, R([vdupq_n_u32(0); 2]))), splat(63)));
			v84 = bsl_w(v63, orr_r(v80, v75), v62);
			v87 = v84;
			break 'b6;
		} else {
			v87 = v62;
			break 'b6;
		}
	}
	return v87;
}

/// `order_open_items`'s chunk of every lane.
pub(super) unsafe fn ic962e5c778421f5e(cx: Cx) {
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
	i6900bfa43729f467(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_none`, called.
pub(super) unsafe fn ic978fda851c43683(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v3: R<2>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	v3 = k;
	v9 = fla((cx.fp as u64).wrapping_add(5888), 368);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 368), [(a0 as u64); 8], &v3, 176);
	v11 = fla((cx.fp as u64).wrapping_add(6196), 368);
	{ let i = words2(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v13 = fla((cx.fp as u64).wrapping_add(6200), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6204), 368);
	{ let i = words2(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6192), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(6208), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(6212), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6212)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(6216), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6220), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6220)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(6224), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6224)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(6228), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6228)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6232), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6232)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6240), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6240)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(6248), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6248)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(6064), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6064)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(6184), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(6188), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(6152), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(6160), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v47 = fla((cx.fp as u64).wrapping_add(6168), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v49 = fla((cx.fp as u64).wrapping_add(6176), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v51 = fla((cx.fp as u64).wrapping_add(17920), 368);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(5888), &v3, 368);
	return ;
}

/// `rel_seal`, called.
pub(super) unsafe fn ic988518b04cff925(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) {
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v26: u64;
	let mut v30: u32;
	let mut v38: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	'b3: {
		v1 = k;
		v16 = a0.wrapping_add(((a1 as u64))).wrapping_add(16u64);
		v17 = (a2 == 4294967295u32);
		if v17 {
			v21 = 0u32;
			break 'b3;
		} else {
			v21 = a2;
			break 'b3;
		}
	}
	'b6: {
		(((v16 as u64)) as *mut u16).write_unaligned(((v21 as u16)));
		v26 = a0.wrapping_add(((a1.wrapping_add(32u32) as u64)));
		if v17 {
			v30 = 0u32;
			break 'b6;
		} else {
			v30 = 1u32;
			break 'b6;
		}
	}
	(((v26 as u64)) as *mut u32).write_unaligned(v30);
	(((a0.wrapping_add(((a1.wrapping_add(36u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	v38 = a0.wrapping_add(((a1.wrapping_add(12u32) as u64)));
	v43 = (((a0.wrapping_add(((a1.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v43);
	v47 = a0.wrapping_add(((a1.wrapping_add(4u32) as u64)));
	v48 = (((v47 as u64)) as *const u32).read_unaligned();
	(((v47 as u64)) as *mut u32).write_unaligned(((v48 | 1u32)));
	return ;
}

/// `state_serves`, called.
pub(super) unsafe fn ic9aa862de4848c64(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v10: bool;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = false;
		if ((a3 == 0u32)) {
			v15 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			(v17, v18, v19, v20) = (v2, splat(a1 as u32), splat(if v10 { u32::MAX } else { 0 }), v8);
			'l4: loop {
				'b9: {
					v21 = any(&v17);
					if v21 {
						v27 = cne_r(v18, splat(4294967295u32 as u32));
						v28 = and_r(v17, v27);
						v29 = any(&v28);
						if v29 {
							v32 = fla((cx.fp as u64).wrapping_add(6656), 80);
							v33 = fla((cx.fp as u64).wrapping_add(9216), 80);
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v28, a0, v18);
							v35 = fla((cx.fp as u64).wrapping_add(20992), 80);
							cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v28, 80);
							cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(9216), &v28, 80);
							v38 = if19ca3f7cfb7ab7d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v28, v32, splat64(a2 as u64), splat(a3 as u32));
							v40 = ceq_r(v38, R([vdupq_n_u32(0); 2]));
							v41 = and_r(v28, v40);
							v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v19);
							v43 = orr_r(v20, v41);
							v44 = bic_r(v28, v43);
							v45 = fla((cx.fp as u64).wrapping_add(6708), 80);
							v46 = ld_u32(((cx.fp as u64).wrapping_add(6708)) as *const u8, iota(0), 80);
							v47 = bsl_r(v44, v46, v18);
							(v17, v18, v19, v20) = (v44, v47, v42, v43);
							continue 'l4;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v23 = bic_r(v2, v20);
				v24 = bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v19);
				v15 = v24;
				break 'b3;
			}
		}
	}
	return v15;
}

/// `wave_head_claim_inner`, called.
pub(super) unsafe fn ic9e2bf69df1409f4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v17: R<2>;
	let mut v48: R<2>;
	let mut v60: bool;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v102: R<2>;
	let mut v107: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v130: R<2>;
	let mut v126: u32;
	let mut v128: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v131: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u32;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: u32;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v173: u32;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v183: u32;
	let mut v184: u32;
	let mut v185: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v197: u32;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v229: u64;
	let mut v230: R<2>;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v328: u64;
	let mut v331: R<2>;
	let mut v333: R<4>;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v251: R<2>;
	let mut v252: u32;
	let mut v254: u32;
	let mut v256: u32;
	let mut v257: u32;
	let mut v259: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v339: bool;
	let mut v270: bool;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v345: u32;
	let mut v348: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v358: R<2>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v364: u64;
	let mut v367: R<2>;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v373: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v286: R<2>;
	let mut v288: R<4>;
	let mut v289: u32;
	let mut v290: R<4>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: bool;
	let mut v509: u32;
	let mut v513: R<2>;
	let mut v297: R<2>;
	let mut v319: R<2>;
	let mut v383: R<2>;
	let mut v384: u64;
	let mut v385: u32;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v394: R<4>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v406: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v407: bool;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v421: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v424: R<4>;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v422: bool;
	let mut v484: R<2>;
	let mut v487: R<2>;
	let mut v488: R<4>;
	let mut v493: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v503: R<2>;
	let mut v506: R<2>;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v507: R<2>;
	let mut v448: R<4>;
	let mut v450: R<4>;
	let mut v452: R<4>;
	let mut v453: R<4>;
	let mut v454: R<2>;
	let mut v459: R<2>;
	let mut v460: R<4>;
	let mut v462: R<2>;
	let mut v464: R<4>;
	let mut v470: R<2>;
	let mut v472: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v60 = false;
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (cx.fp as u64).wrapping_add(7936);
	v75 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v77 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v77 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	core::ptr::copy((v75 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	v80 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, a27);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v84 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v72) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v102 = add_r(splat(a27.wrapping_sub(v84).wrapping_mul(8u32) as u32), a28);
			v107 = (((v98.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v108 = cge_r(v102, splat(v107 as u32));
			v109 = v108;
			v110 = bic_r(v17, v109);
			v111 = any(&v110);
			if v111 {
				'b8: {
					v114 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v115 = (v114 != 0u32);
					if v115 {
						v130 = splat(if v115 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v126 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v128 = bsl_r(v110, splat(if ((v126 != 0u32)) { u32::MAX } else { 0 }), splat(if v115 { u32::MAX } else { 0 }));
						v130 = v128;
						break 'b8;
					}
				}
				v131 = bsl_r(v110, v130, v108);
				v118 = v131;
				break 'b7;
			} else {
				v118 = v108;
				break 'b7;
			}
		}
		v119 = v118;
		v120 = and_r(v17, v119);
		v121 = bic_r(v17, v120);
		v122 = any(&v121);
		if v122 {
			v134 = (((v88.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v134);
			v137 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v137);
			v140 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v140);
			v143 = (((v88.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v144 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v143);
			v146 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v147 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v146);
			v149 = (((v88.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v150 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v149);
			v151 = v147.wrapping_add(324u64);
			v152 = (((v151 as u64)) as *const u32).read_unaligned();
			v156 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v152 as u32), v102), splat(3u32 as u32))));
			v159 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v121, v156), 1);
			v162 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v159.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v163 = and_r(v121, v162);
			v164 = orr_r(v120, v163);
			v165 = bic_r(v121, v164);
			v166 = any(&v165);
			if v166 {
				v169 = (((v91 as u64)) as *const u32).read_unaligned();
				v171 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v172 = ifedf7b5c010cf527(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v135, v144, v147, v102, v169);
				v173 = (((v151 as u64)) as *const u32).read_unaligned();
				v177 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v173 as u32), v102), splat(0u32 as u32))));
				v180 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v165, v177), 1);
				v181 = i54dbd0ecaeca633f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v135, v180, v169);
				v182 = v150.wrapping_add(320u64);
				v183 = (((v182 as u64)) as *const u32).read_unaligned();
				v184 = v183.wrapping_sub(1u32);
				v185 = (cx.fp as u64).wrapping_add(22784);
				v187 = (((v88.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v188 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v74, v187);
				v190 = (((v88.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				v191 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v74, v190);
				v192 = (cx.fp as u64).wrapping_add(24320);
				i5cb6d132dbf65f77(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v88, v188, v191, 5u32, v171, 2u32);
				v194 = (cx.fp as u64).wrapping_add(36352);
				core::ptr::copy((v194 as u64) as *const u8, (v192 as u64) as *mut u8, 48);
				core::ptr::copy((v192 as u64) as *const u8, (v185 as u64) as *mut u8, 48);
				v197 = (((v151 as u64)) as *const u32).read_unaligned();
				v201 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v197 as u32), v102), splat(2u32 as u32))));
				v204 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v165, v201), 1);
				v205 = v204;
				v206 = i96547ff8d674253c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v135, v144, v147, v102, v169);
				v207 = cne_r(v206, splat(4294967295u32 as u32));
				v208 = i3e5145232f5ae181(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v135, v144, v147, v102, v169, v171);
				v209 = i5ff1ca25aee303ce(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v74, v135, v138, v141, v144, v185, v147, v102, v181, v208);
				v210 = and_r(v209, splat(v184 as u32));
				(v213, v214, v215, v216, v217) = (v165, splat(0u32 as u32), v210, splat(if false { u32::MAX } else { 0 }), v48);
				'l13: loop {
					'b18: {
						v218 = any(&v213);
						if v218 {
							v224 = cle_r(v214, splat(v184 as u32));
							v225 = and_r(v213, v224);
							v226 = any(&v225);
							if v226 {
								'b23: {
									v229 = v150.wrapping_add(384u64);
									v230 = mul_r(splat(16u32 as u32), v215);
									v232 = add64(splat64(v229 as u64), cat_w(v230, R([vdupq_n_u32(0); 2])));
									v233 = { let a = at(0u64.wrapping_add((v229 as u64)), v230, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v225); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v235 = ceq_r(v233, splat(0u32 as u32));
									v236 = and_r(v225, v235);
									v237 = any(&v236);
									if v237 {
										v241 = { let a = at(0u64.wrapping_add((v229 as u64)), v230, 1); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v102, splat(1u32 as u32))); let b = bits(&v236); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
										v242 = bsl_r(v236, v241, v233);
										v245 = v242;
										break 'b23;
									} else {
										v245 = v233;
										break 'b23;
									}
								}
								'b30: {
									v247 = ceq_r(v245, splat(0u32 as u32));
									v248 = and_r(v225, v247);
									v249 = any(&v248);
									if v249 {
										v251 = bsl_r(v248, splat(if true { u32::MAX } else { 0 }), v216);
										v252 = (((v182 as u64)) as *const u32).read_unaligned();
										v254 = 384u32.wrapping_add(16u32.wrapping_mul(v252));
										v256 = (((v150.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v257 = 8u32.wrapping_mul(v256);
										v259 = add_r(splat(v254 as u32), mul_r(splat(v257 as u32), v215));
										(v268, v269) = (v248, splat(0u32 as u32));
										'l29: loop {
											'b42: {
												v270 = any(&v268);
												if v270 {
													v275 = add_r(v181, splat(8u32 as u32));
													v278 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v268, v275), 1);
													v280 = clt_r(v269, v278);
													v281 = and_r(v268, v280);
													v282 = any(&v281);
													if v282 {
														v286 = add_r(v259, mul_r(splat(8u32 as u32), v269));
														v288 = add64(splat64(v150 as u64), cat_w(v286, R([vdupq_n_u32(0); 2])));
														v289 = (words2(v269)[first(&v281) & 7] as u32);
														v290 = i36d1210723ce58e8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v281, v74, v135, v138, v141, v144, v185, v147, v102, v181, v289);
														{ let i = words2(v286); stj_u64(v281, v290, |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v292 = bic_r(v281, v164);
														v293 = any(&v292);
														if v293 {
															v297 = bsl_r(v292, add_r(v269, splat(1u32 as u32)), v269);
															(v268, v269) = (v292, v297);
															continue 'l29;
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
											v272 = bic_r(v248, v164);
											v273 = orr_r(v217, v272);
											(v262, v263) = (v273, v251);
											break 'b30;
										}
									} else {
										(v262, v263) = (v217, v216);
										break 'b30;
									}
								}
								'b43: {
									v264 = bic_r(v225, v262);
									v265 = bic_r(v264, v164);
									v266 = any(&v265);
									if v266 {
										v301 = i76f37b75eea44e09(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v265, v74, v135, v138, v141, v144, v185, v147, v102, v181, v208, sub_r(v245, splat(1u32 as u32)), v169, v171);
										v302 = v301;
										v303 = and_r(v265, v302);
										v304 = orr_r(v262, v303);
										v305 = bic_r(v265, v304);
										v306 = bic_r(v305, v164);
										v309 = bsl_r(v306, and_r(add_r(v215, splat(1u32 as u32)), splat(v184 as u32)), v215);
										(v312, v313) = (v304, v309);
										break 'b43;
									} else {
										(v312, v313) = (v262, v215);
										break 'b43;
									}
								}
								v314 = bic_r(v225, v312);
								v315 = bic_r(v314, v164);
								v316 = any(&v315);
								if v316 {
									v319 = bsl_r(v315, add_r(v214, splat(1u32 as u32)), v214);
									(v213, v214, v215, v216, v217) = (v315, v319, v313, v263, v312);
									continue 'l13;
								} else {
									(v220, v221) = (v313, v263);
									break 'b18;
								}
							} else {
								(v220, v221) = (v215, v216);
								break 'b18;
							}
						} else {
							(v220, v221) = (v215, v216);
							break 'b18;
						}
					}
					if v166 {
						'b28: {
							v322 = v207;
							v323 = and_r(v165, v322);
							v324 = bic_r(v165, v322);
							v325 = any(&v323);
							if v325 {
								v328 = v150.wrapping_add(384u64);
								v331 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v220), splat(1u32 as u32)));
								v333 = add64(splat64(v328 as u64), cat_w(v331, R([vdupq_n_u32(0); 2])));
								{ let a = at(0u64.wrapping_add((v328 as u64)), v331, 1); let xs = words2(v205); let ys = [0; 8]; let b = bits(&v323); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v338 = v221;
								break 'b28;
							} else {
								v338 = splat(if v60 { u32::MAX } else { 0 });
								break 'b28;
							}
						}
						'b39: {
							v339 = any(&v324);
							if v339 {
								'b44: {
									v341 = and_r(v208, splat(2147483647u32 as u32));
									v343 = add_r(splat(v171.wrapping_mul(8u32) as u32), v341);
									v345 = (((v144.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v348 = add_r(add_r(splat(v345 as u32), mul_r(splat(128u32 as u32), v343)), splat(8u32 as u32));
									v351 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v324, v348), 1);
									v352 = cne_r(v351, splat(0u32 as u32));
									v353 = v352;
									v354 = and_r(v324, v353);
									v355 = any(&v354);
									if v355 {
										v364 = v150.wrapping_add(384u64);
										v367 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v220), splat(2u32 as u32)));
										v369 = add64(splat64(v364 as u64), cat_w(v367, R([vdupq_n_u32(0); 2])));
										v370 = ibcd0494530fb49b8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v354, v74, v135, v144, v185, v147, v102);
										{ let a = at(0u64.wrapping_add((v364 as u64)), v367, 1); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v370)))); let ys = [0; 8]; let b = bits(&v354); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										break 'b44;
									} else {
										break 'b44;
									}
								}
								v377 = ceq_r(v221, R([vdupq_n_u32(0); 2]));
								v378 = and_r(v324, v377);
								v379 = bic_r(v324, v377);
								v380 = bsl_r(v378, splat(if false { u32::MAX } else { 0 }), v338);
								v381 = any(&v379);
								if v381 {
									'b57: {
										v383 = and_r(v379, v353);
										v384 = (cx.fp as u64).wrapping_add(22816);
										v385 = (((base_on(&v383, (v384 as u64)) as u64)) as *const u32).read_unaligned();
										v388 = and_r(v352, splat(if ((v385 != 0u32)) { u32::MAX } else { 0 }));
										v389 = and_r(v379, v388);
										v390 = bic_r(v379, v388);
										v391 = any(&v389);
										if v391 {
											v394 = fla((cx.fp as u64).wrapping_add(27904), 128);
											v395 = id1cd54be2208816d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v389, splat64(v74 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v185 as u64), splat64(v147 as u64), v102, v181, v394);
											v396 = ic91a5afc071a7275(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v389, splat64(v74 as u64), splat64(v144 as u64), splat64(v185 as u64), v341, v394, v395);
											v398 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v205.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v399 = and_r(v389, v398);
											v400 = bic_r(v389, v398);
											v401 = ceq_r(v396, splat(0u32 as u32));
											v402 = bsl_r(v399, v401, v380);
											v403 = any(&v400);
											if v403 {
												'b64: {
													v409 = v401;
													v410 = and_r(v400, v409);
													v411 = bic_r(v400, v409);
													v412 = any(&v410);
													if v412 {
														'b67: {
															v415 = ceq_r(v172, splat(4294967295u32 as u32));
															v416 = v415;
															v417 = bic_r(v410, v416);
															v418 = any(&v417);
															if v418 {
																v424 = fla((cx.fp as u64).wrapping_add(33280), 176);
																cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v74 as u64); 8], &v417, 176);
																v429 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
																v432 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v417, v429), 1);
																v433 = i8c9ab57e3e8e212d(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v417, v424, splat64(v150 as u64), v220, v395, v432);
																v435 = bsl_r(v417, ceq_r(v433, splat(4294967295u32 as u32)), v415);
																v438 = v435;
																break 'b67;
															} else {
																v438 = v415;
																break 'b67;
															}
														}
														v439 = bsl_r(v410, v438, v402);
														v421 = v439;
														break 'b64;
													} else {
														v421 = v402;
														break 'b64;
													}
												}
												v422 = any(&v411);
												if v422 {
													'b73: {
														v442 = ceq_r(and_r(v396, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v443 = v442;
														v444 = and_r(v411, v443);
														v445 = any(&v444);
														if v445 {
															v448 = fla((cx.fp as u64).wrapping_add(33280), 176);
															cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v74 as u64); 8], &v444, 176);
															v450 = fla((cx.fp as u64).wrapping_add(38912), 48);
															cpy(at((cx.fp as u64).wrapping_add(38912), iota(0), 48), [(v185 as u64); 8], &v444, 48);
															v452 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 48);
															v453 = fla((cx.fp as u64).wrapping_add(38936), 48);
															v454 = ld_u32(((cx.fp as u64).wrapping_add(38936)) as *const u8, iota(0), 48);
															v459 = lda_u32(add64(v452, mul64(cat_w(add_r(v454, v341), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v444);
															v460 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v444, v448, v459);
															v462 = sub_r(and_r(v396, splat(268435455u32 as u32)), splat(1u32 as u32));
															v464 = lda_u64(add64(v460, splat64(600u64 as u64)), v444);
															v470 = lda_u32(add64(v460, add64(v464, cat_w(mul_r(splat(4u32 as u32), v462), R([vdupq_n_u32(0); 2])))), v444);
															v472 = bsl_r(v444, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v470.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v442);
															v475 = v472;
															break 'b73;
														} else {
															v475 = v442;
															break 'b73;
														}
													}
													v476 = bsl_r(v411, v475, v421);
													v406 = v476;
													break 'b57;
												} else {
													v406 = v421;
													break 'b57;
												}
											} else {
												v406 = v402;
												break 'b57;
											}
										} else {
											v406 = v380;
											break 'b57;
										}
									}
									v407 = any(&v390);
									if v407 {
										'b70: {
											v478 = ceq_r(v172, splat(4294967295u32 as u32));
											v479 = v478;
											v480 = bic_r(v390, v479);
											v481 = any(&v480);
											if v481 {
												v484 = add_r(v181, splat(8u32 as u32));
												v487 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v480, v484), 1);
												v488 = fla((cx.fp as u64).wrapping_add(33280), 176);
												cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v74 as u64); 8], &v480, 176);
												v493 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
												v496 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v480, v493), 1);
												v497 = i8c9ab57e3e8e212d(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v480, v488, splat64(v150 as u64), v220, v487, v496);
												v498 = cne_r(v497, splat(4294967295u32 as u32));
												v499 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v205.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v500 = and_r(v498, splat(1));
												v503 = bsl_r(v480, ceq_r(v500, and_r(v499, splat(1))), v478);
												v506 = v503;
												break 'b70;
											} else {
												v506 = v478;
												break 'b70;
											}
										}
										v507 = bsl_r(v390, v506, v406);
										v358 = v507;
										break 'b39;
									} else {
										v358 = v406;
										break 'b39;
									}
								} else {
									v358 = v380;
									break 'b39;
								}
							} else {
								v358 = v338;
								break 'b39;
							}
						}
						v360 = ceq_r(v358, R([vdupq_n_u32(0); 2]));
						v361 = and_r(v165, v360);
						v362 = any(&v361);
						if v362 {
							v509 = (((v151 as u64)) as *const u32).read_unaligned();
							v513 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v509 as u32), v102), splat(3u32 as u32))));
							{ let i = words2(v513); stj_u32(v361, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
		} else {
			return ;
		}
	}
}

/// `wv_mode`, called.
pub(super) unsafe fn ic9ec28ea92838842(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: u64;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v184: R<4>;
	'b5: {
		v6 = k;
		v26 = (l64(a0)[first(&v6) & 7] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v6, v28);
		v30 = (l64(a1)[first(&v6) & 7] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v6, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v6) & 7] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v6, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			'b6: {
				v45 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
				v46 = and_r(v45, splat(255u32 as u32));
				v49 = lda_u32(add64(add64(a1, splat64(32u64 as u64)), splat64(4u64 as u64)), v6);
				v50 = add_r(a5, splat(32u32 as u32));
				v53 = lda_u32(add64(a0, cat_w(v50, R([vdupq_n_u32(0); 2]))), v6);
				v54 = ceq_r(v53, splat(2u32 as u32));
				v56 = orr_r(v54, ceq_r(v53, splat(4u32 as u32)));
				v58 = orr_r(v56, ceq_r(v53, splat(5u32 as u32)));
				v59 = v58;
				v60 = and_r(v6, v59);
				v61 = any(&v60);
				if v61 {
					v67 = icb95245a163f5a85(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v60, a0, a1, a2, a3, a4, v50);
					v69 = bsl_r(v60, ne64(v67, a2), v58);
					v72 = v69;
					break 'b6;
				} else {
					v72 = v58;
					break 'b6;
				}
			}
			v73 = v72;
			v74 = and_r(v6, v73);
			v75 = 0u64.wrapping_shl(32u64 as u32);
			v76 = bic_r(v6, v74);
			v77 = any(&v76);
			if v77 {
				v80 = ceq_r(v46, splat(6u32 as u32));
				v81 = and_r(v76, v80);
				v82 = 1u64.wrapping_shl(32u64 as u32);
				v83 = bsl_w(v81, splat64(v82 as u64), splat64(v75 as u64));
				v84 = orr_r(v74, v81);
				v85 = bic_r(v76, v84);
				v86 = any(&v85);
				if v86 {
					'b13: {
						v89 = ceq_r(v46, splat(2u32 as u32));
						v90 = v89;
						v91 = bic_r(v85, v90);
						v92 = ceq_r(v46, splat(3u32 as u32));
						v93 = v92;
						v94 = bic_r(v91, v93);
						v100 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v91, bsl_r(v94, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
						v101 = add_r(a5, splat(48u32 as u32));
						v104 = lda_u32(add64(a0, cat_w(v100, R([vdupq_n_u32(0); 2]))), v85);
						v105 = ceq_r(v104, splat(2u32 as u32));
						v107 = orr_r(v105, ceq_r(v104, splat(4u32 as u32)));
						v110 = orr_r(v107, ceq_r(v104, splat(5u32 as u32)));
						v111 = and_r(v85, v110);
						v112 = any(&v111);
						if v112 {
							v115 = icb95245a163f5a85(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v111, a0, a1, a2, a3, a4, v100);
							v116 = lt64s(v115, splat64((0i64 as i64) as u64));
							v120 = orr_r(v116, ge64s(v115, cat_w(v49, R([vdupq_n_u32(0); 2]))));
							v121 = and_r(v111, v120);
							v122 = bsl_w(v121, splat64(v75 as u64), v83);
							v123 = orr_r(v84, v121);
							v124 = bic_r(v111, v123);
							v127 = bsl_w(v124, orr_r(splat64(v82 as u64), v115), v122);
							v128 = orr_r(v123, v124);
							(v131, v132) = (v128, v127);
							break 'b13;
						} else {
							(v131, v132) = (v84, v83);
							break 'b13;
						}
					}
					v133 = bic_r(v85, v131);
					v134 = any(&v133);
					if v134 {
						'b18: {
							v136 = orr_r(v89, v92);
							v137 = v136;
							v138 = and_r(v133, v137);
							v139 = any(&v138);
							if v139 {
								v144 = lda_u32(add64(a0, cat_w(v101, R([vdupq_n_u32(0); 2]))), v138);
								v145 = ceq_r(v144, splat(2u32 as u32));
								v147 = orr_r(v145, ceq_r(v144, splat(4u32 as u32)));
								v150 = bsl_r(v138, orr_r(v147, ceq_r(v144, splat(5u32 as u32))), v136);
								v153 = v150;
								break 'b18;
							} else {
								v153 = v136;
								break 'b18;
							}
						}
						'b21: {
							v154 = v153;
							v155 = and_r(v133, v154);
							v156 = any(&v155);
							if v156 {
								v158 = icb95245a163f5a85(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v155, a0, a1, a2, a3, a4, v101);
								v159 = lt64s(v158, splat64((0i64 as i64) as u64));
								v163 = orr_r(v159, ge64s(v158, cat_w(v49, R([vdupq_n_u32(0); 2]))));
								v164 = and_r(v155, v163);
								v165 = bsl_w(v164, splat64(v75 as u64), v132);
								v166 = orr_r(v131, v164);
								v167 = bic_r(v155, v166);
								v168 = 2u64.wrapping_shl(32u64 as u32);
								v171 = bsl_w(v167, orr_r(splat64(v168 as u64), v158), v165);
								v172 = orr_r(v166, v167);
								(v175, v176) = (v172, v171);
								break 'b21;
							} else {
								(v175, v176) = (v131, v132);
								break 'b21;
							}
						}
						v177 = bic_r(v133, v175);
						v179 = ceq_r(v49, splat(0u32 as u32));
						v180 = bic_r(v177, v179);
						v184 = bsl_w(v177, shl64(cat_w(bsl_r(v180, splat(3u32 as u32), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v176);
						v65 = v184;
						break 'b5;
					} else {
						v65 = v132;
						break 'b5;
					}
				} else {
					v65 = v83;
					break 'b5;
				}
			} else {
				v65 = splat64(v75 as u64);
				break 'b5;
			}
		} else {
			v63 = iff46e1c4c4a4173c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v26, v30, a2, v35, a4, a5);
			v65 = v63;
			break 'b5;
		}
	}
	return v65;
}

/// `wv_xval`, called.
pub(super) unsafe fn ica09face87d06dc7(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v7: i64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v51: R<2>;
	let mut v56: R<4>;
	'b5: {
		v1 = k;
		v7 = 0i64;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = add64(a0, splat64(176u64 as u64));
				v17 = lda_u64(v16, v1);
				v20 = lda_u32(add64(v17, cat_w(a1, R([vdupq_n_u32(0); 2]))), v1);
				v22 = ceq_r(v20, splat(2u32 as u32));
				v23 = and_r(v1, v22);
				v24 = bic_r(v1, v22);
				v25 = any(&v23);
				if v25 {
					v31 = lda_u64(v16, v23);
					v35 = lda_u32(add64(v31, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v23);
					v36 = i2f3303594bdef51f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, v35);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v40 = any(&v24);
			if v40 {
				v42 = lda_u64(v16, v24);
				v46 = lda_u32(add64(v42, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v24);
				v47 = cat_w(v46, R([vdupq_n_u32(0); 2]));
				v51 = lda_u32(add64(v42, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v24);
				v56 = bsl_w(v24, orr_r(v47, shl64(cat_w(v51, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v39);
				v29 = v56;
				break 'b5;
			} else {
				v29 = v39;
				break 'b5;
			}
		} else {
			v27 = i1376e2de3d476374(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `k0_pass_header`'s chunk of every lane.
pub(super) unsafe fn ica49de6e65660939(cx: Cx) {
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
	i638b198ddcb20c9d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

