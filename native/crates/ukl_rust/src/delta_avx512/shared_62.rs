//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `chains_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f3441bfae2efd3c(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	idab76c640d334b5c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `scan_marked`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f58cef3fa178238(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v51: R<1>;
	'b5: {
		v1 = k;
		v13 = (l64(a0)[first(&v1)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = add_r(a2, splat(2u32 as u32));
			v21 = clt_r(a3, v19);
			v22 = and_r(v1, v21);
			v23 = bic_r(v1, v22);
			v24 = any(&v23);
			if v24 {
				v31 = bsl_r(v23, sub_r(a3, v19), a3);
				v34 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-1))))));
				v35 = and_r(v31, splat(1));
				v37 = add_r(v34, mul_r(splat(4u32 as u32), v35));
				v40 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v23, v37), 1);
				v42 = ceq_r(v35, splat(1u32 as u32));
				v43 = bic_r(v23, v42);
				v44 = ceq_r(v40, splat(4294967295u32 as u32));
				v45 = and_r(v44, splat(1));
				v51 = bsl_r(v23, cne_r(bsl_r(v43, and_r(orr_r(v44, ceq_r(v40, splat(4294967294u32 as u32))), splat(1)), v45), R([vdupq_n_u32(0); 1])), splat(if true { u32::MAX } else { 0 }));
				v28 = v51;
				break 'b5;
			} else {
				v28 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v26 = i453341bca809f8fb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, a1, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `plan_lines_list_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f6f50b7fa4ababe(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i5ba6e0d8effac51a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_settled`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f8111d0f1b520d1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v35: R<1>;
	let mut v42: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v74: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v105: R<1>;
	'b5: {
		v0 = k;
		v13 = 0u32;
		v18 = (l64(a0)[first(&v0)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = (l64(a1)[first(&v0)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v0, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = mul_r(splat(8u32 as u32), a2);
			v35 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v29, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
			v42 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v35), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
			v48 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v29, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
			v49 = ceq_r(v42, splat(4294967295u32 as u32));
			v50 = v49;
			v51 = bic_r(v0, v50);
			v55 = orr_r(v49, cne_r(R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32(-3)))), splat(a3 as u32)));
			v56 = and_r(v0, v55);
			v57 = bic_r(v0, v56);
			v58 = any(&v57);
			if v58 {
				'b8: {
					if ((a4 == 4u32)) {
						v67 = ceq_r(v48, splat(5u32 as u32));
						v69 = orr_r(v67, ceq_r(v48, splat(6u32 as u32)));
						v72 = and_r(orr_r(v69, ceq_r(v48, splat(7u32 as u32))), splat(1));
						v76 = v72;
						break 'b8;
					} else {
						'b13: {
							v74 = (a4 == 3u32);
							if v74 {
								v84 = bsl_r(v57, ceq_r(v48, splat(0u32 as u32)), splat(if v74 { u32::MAX } else { 0 }));
								v87 = v84;
								break 'b13;
							} else {
								v87 = splat(if v74 { u32::MAX } else { 0 });
								break 'b13;
							}
						}
						v88 = v87;
						v89 = and_r(v57, v88);
						v95 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v29, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v89);
						v98 = and_r(and_r(v87, ceq_r(v95, splat(0u32 as u32))), splat(1));
						v76 = v98;
						break 'b8;
					}
				}
				'b14: {
					v78 = cne_r(v76, R([vdupq_n_u32(0); 1]));
					v79 = and_r(v57, v78);
					v80 = bic_r(v57, v78);
					v81 = any(&v79);
					if v81 {
						v100 = and_r(v42, splat(7));
						v103 = v100;
						break 'b14;
					} else {
						v103 = splat(v13 as u32);
						break 'b14;
					}
				}
				v105 = bsl_r(v57, bsl_r(v80, splat(4294967295u32 as u32), v103), splat(4294967295u32 as u32));
				v62 = v105;
				break 'b5;
			} else {
				v62 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v60 = ibce8ebca1f76d548(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v18, v22, a2, a3, a4);
			v62 = v60;
			break 'b5;
		}
	}
	return v62;
}

/// `sk_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f990487ab26e907(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v11: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v93: R<2>;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v100: i64;
	let mut v102: u64;
	let mut v105: u64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v117: i64;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: u64;
	let mut v120: u32;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v218: u64;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v343: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v122: u64;
	let mut v131: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v230: bool;
	let mut v139: u32;
	let mut v232: i64;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: i64;
	let mut v179: u32;
	let mut v235: u32;
	let mut v255: bool;
	let mut v158: u64;
	let mut v159: i64;
	let mut v180: u64;
	let mut v181: u64;
	let mut v183: u64;
	let mut v184: u8;
	let mut v187: u64;
	let mut v237: u64;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v163: i64;
	let mut v164: i64;
	let mut v195: u32;
	let mut v245: u32;
	let mut v264: u64;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v169: u32;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v172: u64;
	let mut v173: u64;
	let mut v287: i64;
	let mut v290: i64;
	let mut v291: u64;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v311: R<1>;
	let mut v295: bool;
	let mut v306: R<1>;
	let mut v298: i64;
	let mut v300: R<2>;
	let mut v301: u64;
	let mut v316: i64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v321: u64;
	let mut v323: u64;
	let mut v324: u8;
	let mut v327: u64;
	let mut v335: u32;
	v11 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		v37 = a1;
		v38 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v11, 0u64, 0u32, v37);
		v40 = v38;
		v42 = lo::<1, 2>(shr64(v40, (56u64 as u32) % 64));
		v44 = orr_r(shl64(v40, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v46, v47, v48) = (v11, v44, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v49 = any(&v46);
				if v49 {
					v64 = eq64(and_r(v47, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v65 = and_r(v46, v64);
					v66 = any(&v65);
					if v66 {
						v70 = bsl_w(v65, shl64(v47, (1u64 as u32) % 64), v47);
						v72 = bsl_r(v65, add_r(v48, splat(1u32 as u32)), v48);
						(v46, v47, v48) = (v65, v70, v72);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v51 = add_r(v48, splat(1u32 as u32));
				v52 = a0.wrapping_add(80u64);
				v54 = add64(splat64(v52 as u64), cat_w(v42, R([vdupq_n_u32(0); 1])));
				v55 = ld_u8((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v11, v42), 1);
				v58 = cgt_r(v51, v55);
				v59 = and_r(v11, v58);
				v60 = any(&v59);
				if v60 {
					{ let i = words1(v42); stj_u8(v59, and_r(v51, splat(0xff)), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b11;
				} else {
					break 'b11;
				}
			}
			'b14: {
				v79 = a0.wrapping_add(8u64);
				v80 = (((v79 as u64)) as *const u64).read_unaligned();
				if ((v80 == 3u64)) {
					v83 = a0.wrapping_add(51536u64);
					v84 = mul_r(v42, splat(32u32 as u32));
					v86 = clt_r(v51, splat(32u32 as u32));
					v87 = bic_r(v11, v86);
					v90 = sub_r(add_r(v84, bsl_r(v87, splat(32u32 as u32), v51)), splat(1u32 as u32));
					v93 = add64(splat64(v83 as u64), mul64(cat_w(v90, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v94 = (a2 as u32);
					v95 = ld_u32((0u64.wrapping_add((v83 as u64))) as *const u8, ix_on(v11, v90), 4);
					{ let i = words1(v90); stj_u32(v11, add_r(v95, splat(v94 as u32)), |j| ((0u64.wrapping_add((v83 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b14;
				} else {
					break 'b14;
				}
			}
			v100 = (a2 as i64);
			i615acb0875922403(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, v38, v100);
			v102 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v102.wrapping_add(a2));
			v105 = (((v79 as u64)) as *const u64).read_unaligned();
			if ((v105 == 2u64)) {
				v108 = if05b564e4e7d7000(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, a2);
				v109 = v108;
				v110 = and_r(v11, v109);
				v111 = bic_r(v11, v110);
				v112 = any(&v111);
				if v112 {
					'b28: {
						v117 = (a0 as i64);
						if v112 {
							v120 = 0u32;
							'l27: loop {
								v122 = ((v117 as u64)).wrapping_add(51536u64);
								(((v122.wrapping_add((((v120 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v112 {
									v131 = v120.wrapping_add(1u32);
									if v112 {
										if ((v131 < 8192u32)) {
											v120 = v131;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					'b42: {
						if v112 {
							v150 = a0.wrapping_add(48u64);
							v151 = (((v150 as u64)) as *const u64).read_unaligned();
							if ((0u64 < v151)) {
								v139 = 0u32;
								'l47: loop {
									'b62: {
										v140 = a0.wrapping_add(18768u64);
										v143 = v140.wrapping_add((((v139 as u64)).wrapping_mul(16u64)));
										v144 = v143.wrapping_add(0u64);
										v145 = (((v144 as u64)) as *const i64).read_unaligned();
										if ((v145 != (-1i64 as i64))) {
											v158 = v143.wrapping_add(8u64);
											v159 = (((v158 as u64)) as *const i64).read_unaligned();
											if ((v159 > (0i64 as i64))) {
												v163 = (((v144 as u64)) as *const i64).read_unaligned();
												v164 = (((v158 as u64)) as *const i64).read_unaligned();
												i7a3f49b9df624ce5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v111, a0, v163, ((v164 as u64)));
												break 'b62;
											} else {
												break 'b62;
											}
										} else {
											break 'b62;
										}
									}
									if v112 {
										v169 = v139.wrapping_add(1u32);
										if v112 {
											v172 = (v169 as u64);
											v173 = (((v150 as u64)) as *const u64).read_unaligned();
											if ((v172 < v173)) {
												v139 = v169;
												continue 'l47;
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
							} else {
								break 'b42;
							}
						} else {
							break 'b42;
						}
					}
					'b56: {
						i99aa1d748aae770f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v111, a0, a1, a2);
						if v112 {
							v179 = 0u32;
							'l55: loop {
								v180 = (v117 as u64);
								v181 = v180.wrapping_add(80u64);
								v183 = v181.wrapping_add(((v179 as u64)));
								v184 = id159069fb927d55b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v111, v180, v179);
								(((v183 as u64)) as *mut u8).write_unaligned(v184);
								if v112 {
									v195 = v179.wrapping_add(1u32);
									if v112 {
										if ((v195 < 256u32)) {
											v179 = v195;
											continue 'l55;
										} else {
											break 'b56;
										}
									} else {
										break 'b56;
									}
								} else {
									break 'b56;
								}
							}
						} else {
							break 'b56;
						}
					}
					v187 = (v117 as u64);
					(((v187.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
					(((v187.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
					return ;
				} else {
					return ;
				}
			} else {
				v114 = (((v79 as u64)) as *const u64).read_unaligned();
				if ((v114 == 1u64)) {
					v203 = i03434eea15c775fb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, a2);
					v204 = v203;
					v205 = and_r(v11, v204);
					v206 = bic_r(v11, v205);
					v207 = any(&v206);
					if v207 {
						'b37: {
							v212 = ge64s(a1, splat64((0i64 as i64) as u64));
							v214 = and_r(v212, lt64(v37, splat64(4294967296u64 as u64)));
							v215 = v214;
							v216 = and_r(v206, v215);
							v218 = (((base_on(&v216, (a0.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
							v221 = and_r(v214, splat(if ((v218 < 1024u64)) { u32::MAX } else { 0 }));
							v222 = and_r(v206, v221);
							v223 = bic_r(v206, v221);
							v224 = any(&v222);
							if v224 {
								ib9eb7e5df3c8910b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v222, a0);
								break 'b37;
							} else {
								break 'b37;
							}
						}
						'b52: {
							v230 = any(&v223);
							if v230 {
								v232 = (a0 as i64);
								if v230 {
									v235 = 0u32;
									'l57: loop {
										v237 = ((v232 as u64)).wrapping_add(51536u64);
										(((v237.wrapping_add((((v235 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v230 {
											v245 = v235.wrapping_add(1u32);
											if v230 {
												if ((v245 < 8192u32)) {
													v235 = v245;
													continue 'l57;
												} else {
													(v253, v254) = (v206, splat(0u32 as u32));
													break 'b52;
												}
											} else {
												(v253, v254) = (v206, splat(0u32 as u32));
												break 'b52;
											}
										} else {
											(v253, v254) = (v206, splat(0u32 as u32));
											break 'b52;
										}
									}
								} else {
									(v253, v254) = (v206, splat(0u32 as u32));
									break 'b52;
								}
							} else {
								(v253, v254) = (v206, splat(0u32 as u32));
								break 'b52;
							}
						}
						'l52: loop {
							'b69: {
								v255 = any(&v253);
								if v255 {
									v259 = clt_r(v254, splat(4096u32 as u32));
									v260 = and_r(v253, v259);
									v261 = any(&v260);
									if v261 {
										'b88: {
											v264 = a0.wrapping_add(2384u64);
											v268 = ld_u32((0u64.wrapping_add((v264 as u64))) as *const u8, ix_on(v260, v254), 4);
											v269 = cat_w(v268, R([vdupq_n_u32(0); 1]));
											v271 = eq64(v269, splat64(0u64 as u64));
											v272 = and_r(v260, v271);
											v273 = bic_r(v260, v272);
											v274 = bic_r(v273, v205);
											v275 = any(&v274);
											if v275 {
												'b93: {
													v278 = and_r(v274, v221);
													v279 = bic_r(v274, v221);
													v280 = any(&v278);
													if v280 {
														v287 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
														v290 = (l64(add64(splat64(v287 as u64), cat_w(v254, R([vdupq_n_u32(0); 1]))))[first(&v278)] as i64);
														v291 = (l64(v269)[first(&v278)] as u64);
														ief0da7a727b40765(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v278, a0, v290, v291);
														break 'b93;
													} else {
														break 'b93;
													}
												}
												v295 = any(&v279);
												if v295 {
													v298 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
													v300 = add64(splat64(v298 as u64), cat_w(v254, R([vdupq_n_u32(0); 1])));
													v301 = (l64(v269)[first(&v279)] as u64);
													i99aa1d748aae770f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v279, a0, v300, v301);
													break 'b88;
												} else {
													break 'b88;
												}
											} else {
												break 'b88;
											}
										}
										v283 = bic_r(v260, v205);
										v284 = any(&v283);
										if v284 {
											v306 = bsl_r(v283, add_r(v254, splat(1u32 as u32)), v254);
											(v253, v254) = (v283, v306);
											continue 'l52;
										} else {
											break 'b69;
										}
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							if v207 {
								'b96: {
									if v224 {
										v311 = if05b564e4e7d7000(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v222, a0, a1, a2);
										break 'b96;
									} else {
										break 'b96;
									}
								}
								if v230 {
									'b104: {
										i99aa1d748aae770f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v223, a0, a1, a2);
										v316 = (a0 as i64);
										if v230 {
											v319 = 0u32;
											'l103: loop {
												v320 = (v316 as u64);
												v321 = v320.wrapping_add(80u64);
												v323 = v321.wrapping_add(((v319 as u64)));
												v324 = id159069fb927d55b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v223, v320, v319);
												(((v323 as u64)) as *mut u8).write_unaligned(v324);
												if v230 {
													v335 = v319.wrapping_add(1u32);
													if v230 {
														if ((v335 < 256u32)) {
															v319 = v335;
															continue 'l103;
														} else {
															break 'b104;
														}
													} else {
														break 'b104;
													}
												} else {
													break 'b104;
												}
											}
										} else {
											break 'b104;
										}
									}
									v327 = (v316 as u64);
									(((v327.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
									(((v327.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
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
					v209 = (((v79 as u64)) as *const u64).read_unaligned();
					if ((v209 == 0u64)) {
						v343 = ia92de719f444c52f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, v100);
						v345 = ceq_r(v343, R([vdupq_n_u32(0); 1]));
						v346 = and_r(v11, v345);
						v347 = any(&v346);
						if v347 {
							ic4dcfef1a408fc9f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v346, a0, a1, a2);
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
	}
}

/// `consolidate_open`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9fb625ed41d51832(cx: Cx) {
	let mut v7: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v40: u64;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v58: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v95: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: u64;
	let mut v125: u32;
	let mut v126: bool;
	let mut v140: R<1>;
	let mut v137: u32;
	let mut v138: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v141: bool;
	let mut v149: R<1>;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v157: u32;
	let mut v151: i32;
	let mut v153: R<1>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v189: u32;
	let mut v190: u64;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: u64;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: u32;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v200: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v221: u32;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: u32;
	let mut v222: R<2>;
	let mut v223: u64;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v226: u32;
	let mut v227: R<1>;
	let mut v228: u32;
	let mut v233: R<2>;
	let mut v238: R<1>;
	let mut v239: u32;
	let mut v236: R<2>;
	let mut v272: R<1>;
	let mut v273: u32;
	let mut v406: u32;
	let mut v407: u32;
	let mut v424: u32;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: u32;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: u32;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v413: R<1>;
	let mut v415: R<2>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<2>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: u32;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v254: R<1>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: u32;
	let mut v263: R<2>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v432: R<2>;
	let mut v437: R<1>;
	let mut v438: u32;
	let mut v435: R<2>;
	let mut v471: R<1>;
	let mut v472: u32;
	let mut v605: R<2>;
	let mut v606: u64;
	let mut v607: R<1>;
	let mut v608: u32;
	let mut v609: R<1>;
	let mut v610: u32;
	let mut v616: R<2>;
	let mut v617: u64;
	let mut v618: R<1>;
	let mut v619: u32;
	let mut v620: R<1>;
	let mut v621: u32;
	let mut v627: R<2>;
	let mut v628: u64;
	let mut v631: R<2>;
	let mut v632: u64;
	let mut v635: R<2>;
	let mut v636: u64;
	let mut v637: R<2>;
	let mut v638: R<1>;
	let mut v639: u32;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v270: bool;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v446: R<1>;
	let mut v448: R<1>;
	let mut v449: u32;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v480: R<1>;
	let mut v482: R<1>;
	let mut v483: u32;
	let mut v392: R<1>;
	let mut v453: R<1>;
	let mut v455: R<2>;
	let mut v458: R<2>;
	let mut v459: R<1>;
	let mut v460: u32;
	let mut v462: R<2>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v649: R<2>;
	let mut v650: u64;
	let mut v652: u32;
	let mut v654: R<1>;
	let mut v657: R<1>;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v399: u32;
	let mut v400: u32;
	let mut v401: u32;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v318: R<1>;
	let mut v319: u32;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v469: bool;
	let mut v494: R<2>;
	let mut v495: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: bool;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v329: u32;
	let mut v591: R<1>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: u64;
	let mut v666: u32;
	let mut v667: u64;
	let mut v669: u32;
	let mut v671: bool;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v341: R<2>;
	let mut v342: R<1>;
	let mut v373: u32;
	let mut v348: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v357: R<2>;
	let mut v361: u32;
	let mut v596: R<2>;
	let mut v597: R<1>;
	let mut v598: u32;
	let mut v599: u32;
	let mut v600: u32;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v517: R<1>;
	let mut v518: u32;
	let mut v676: R<2>;
	let mut v677: u64;
	let mut v679: R<1>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v364: u32;
	let mut v365: u32;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v527: R<1>;
	let mut v528: u32;
	let mut v682: R<2>;
	let mut v684: u32;
	let mut v685: u64;
	let mut v687: R<2>;
	let mut v688: u64;
	let mut v690: u32;
	let mut v691: R<2>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: u64;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: bool;
	let mut v368: u64;
	let mut v369: u32;
	let mut v371: u32;
	let mut v532: R<2>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v540: R<2>;
	let mut v541: R<1>;
	let mut v572: u32;
	let mut v547: R<2>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v556: R<2>;
	let mut v560: u32;
	let mut v704: R<2>;
	let mut v708: R<2>;
	let mut v384: u32;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v563: u32;
	let mut v564: u32;
	let mut v713: u64;
	let mut v714: u32;
	let mut v715: bool;
	let mut v567: u64;
	let mut v568: u32;
	let mut v570: u32;
	let mut v723: R<1>;
	let mut v719: u32;
	let mut v721: R<1>;
	let mut v583: u32;
	let mut v725: i32;
	let mut v729: R<2>;
	let mut v730: bool;
	let mut v737: R<2>;
	let mut v741: R<2>;
	let mut v733: u32;
	let mut v734: bool;
	let mut v752: R<1>;
	let mut v748: u32;
	let mut v750: R<1>;
	let mut v754: i32;
	let mut v758: R<2>;
	let mut v759: bool;
	let mut v763: R<2>;
	let mut v767: R<2>;
	'b5: {
		v7 = R([vdupq_n_u32(u32::MAX); 1]);
		v8 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as u64);
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v40 = (cx.tg as u64 + 0);
		v52 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v11.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((v35 != 0)) {
			v58 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v62 = (((v35.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 >= v62)) {
				return;
			} else {
				v67 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v72 = (((v35.wrapping_add((((v36.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v67 >= v72)) {
					return;
				} else {
					v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v81 = (((v35.wrapping_add((((v36.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v76 >= v81)) {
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
	v86 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v87 = iota(cx.lid0);
	v88 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v89 = (cx.fp as u64 + 16896);
	v90 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v7, v8, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34);
	v92 = (cx.fp as u64 + 102400);
	{ let f = [(v92 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v90 as u64) as *mut u8, 176); }
	{ let f = [(v90 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v89 as u64) as *mut u8, 176); }
	v95 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v7, v13, v11, v86);
	if ((v95 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v99 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v7, v13, v11, v95);
			v103 = v9.wrapping_add((((v95.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v106 = v10.wrapping_add(((v95.wrapping_mul(v54) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = v12.wrapping_add(v112);
			v114 = v13.wrapping_add(v112);
			v115 = v86.wrapping_sub(v99);
			v117 = ceq_r(v87, splat(0u32 as u32));
			v118 = any(&v117);
			if v118 {
				'b17: {
					v120 = v40.wrapping_add(0u64);
					v125 = (((v113.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v126 = (v115 >= v125);
					if v126 {
						v140 = splat(if v126 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v137 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v138 = (v137 != 0u32);
							if v138 {
								v149 = splat(if v138 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v145 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v117, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v138 { u32::MAX } else { 0 }));
								v149 = v147;
								break 'b24;
							}
						}
						v151 = (words1(and_r(v149, splat(1)))[first(&v117)] as i32);
						v153 = bsl_r(v117, splat(if ((v151 != 0)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
						v140 = v153;
						break 'b17;
					}
				}
				'b27: {
					v141 = (words1(v140)[first(&v117)] != 0);
					if v141 {
						v157 = 1u32;
						break 'b27;
					} else {
						v157 = 0u32;
						break 'b27;
					}
				}
				(((v120 as u64)) as *mut u32).write_unaligned(v157);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v131 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v132 = (v131 != 0u32);
		if v132 {
			return;
		} else {
			'b28: {
				v161 = fla(cx.fp as u64 + 29184, 216);
				v162 = fla(cx.fp as u64 + 36096, 216);
				if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v7, v89, v103, v106, true);
				v164 = fla(cx.fp as u64 + 105472, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 105472), iota(0), 216), &v7, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v7, 216);
				v167 = fla(cx.fp as u64 + 43008, 64);
				v168 = v103.wrapping_add(4u64);
				v169 = (((v168 as u64)) as *const u32).read_unaligned();
				v170 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v7, v89, v169);
				v171 = fla(cx.fp as u64 + 29396, 216);
				v172 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v173 = (((cx.fp as u64 + 29396).wrapping_add(first(&v7) as u64 * 216)) as *const u32).read_unaligned();
				v174 = fla(cx.fp as u64 + 45056, 64);
				v176 = splat(if ((v170 == v170)) { u32::MAX } else { 0 });
				v177 = bic_r(v7, v176);
				v178 = any(&v177);
				if v178 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v7, splat64(v170 as u64), splat(v173 as u32));
					v181 = fla(cx.fp as u64 + 88576, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 88576), iota(0), 64), &v7, 64);
					break 'b28;
				} else {
					ia271358698530942(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v7, v170, v173);
					v185 = fla(cx.fp as u64 + 88576, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 88576), iota(0), 64), &v7, 64);
					break 'b28;
				}
			}
			'b32: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v7, 64);
				v189 = (((v168 as u64)) as *const u32).read_unaligned();
				v190 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v7, v89, v189);
				v191 = fla(cx.fp as u64 + 85504, 64);
				cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v7, 64);
				v193 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
				v194 = (((cx.fp as u64 + 85504).wrapping_add(first(&v7) as u64 * 64)) as *const u64).read_unaligned();
				v195 = fla(cx.fp as u64 + 85532, 64);
				v196 = ld_u32(((cx.fp as u64 + 85532)) as *const u8, iota(0), 64);
				v197 = (((cx.fp as u64 + 85532).wrapping_add(first(&v7) as u64 * 64)) as *const u32).read_unaligned();
				v198 = fla(cx.fp as u64 + 85516, 64);
				v199 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
				v200 = (((cx.fp as u64 + 85516).wrapping_add(first(&v7) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v200)) {
					(v203, v204) = (0u32, 0u32);
					'l31: loop {
						'b49: {
							v205 = add_r(splat(v203 as u32), v87);
							v207 = clt_r(v205, splat(v200 as u32));
							v208 = bic_r(v7, v207);
							v210 = add_r(splat(v197 as u32), mul_r(splat(4u32 as u32), v205));
							v212 = add64(splat64(v194 as u64), cat_w(v210, R([vdupq_n_u32(0); 1])));
							v213 = ld_u32(base_on(&v207, 0u64.wrapping_add((v194 as u64))), ix_on(v207, v210), 1);
							v214 = bsl_r(v208, splat(0u32 as u32), v213);
							v215 = fla(cx.fp as u64 + 92160, 8);
							v216 = and_r(v87, splat(15));
							v217 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-4))));
							v218 = v88.checked_div(16u32).unwrap_or(0);
							if ((v218 <= 1u32)) {
								v233 = fla(cx.fp as u64 + 95232, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(16 * r), v.0[r]); } }
								(v238, v239) = (v214, 1u32);
								'l37: loop {
									v240 = { let v = words1(v238); let l = words1(splat(v239 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v241 = iota(cx.lid0 % 32);
									v243 = cge_r(v241, splat(v239 as u32));
									v244 = bic_r(v7, v243);
									v245 = bsl_r(v244, v238, v240);
									v247 = cge_r(v216, splat(v239 as u32));
									v249 = bsl_r(v247, add_r(v238, v245), v238);
									v250 = v239.wrapping_shl(1u32 as u32);
									if ((v250 < 16u32)) {
										(v238, v239) = (v249, v250);
										continue 'l37;
									} else {
										v254 = { let v = words1(v249); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v254; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(16 * r), v.0[r]); } }
										v256 = fla(cx.fp as u64 + 94976, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v249, v214), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v259 = fla(cx.fp as u64 + 94980, 8);
										v260 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(16 * r))));
										v261 = (((cx.fp as u64 + 95232).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v261 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v263 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v7, 8);
										break 'b49;
									}
								}
							} else {
								v236 = fla(cx.fp as u64 + 95232, 4);
								(v272, v273) = (v214, 1u32);
								'l38: loop {
									v274 = { let v = words1(v272); let l = words1(splat(v273 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v275 = iota(cx.lid0 % 32);
									v277 = cge_r(v275, splat(v273 as u32));
									v278 = bic_r(v7, v277);
									v279 = bsl_r(v278, v272, v274);
									v281 = cge_r(v216, splat(v273 as u32));
									v283 = bsl_r(v281, add_r(v272, v279), v272);
									v284 = v273.wrapping_shl(1u32 as u32);
									if ((v284 < 16u32)) {
										(v272, v273) = (v283, v284);
										continue 'l38;
									} else {
										'b57: {
											{ let v: R<1> = v283; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(16 * r), v.0[r]); } }
											v290 = ceq_r(v216, splat(15u32 as u32));
											v291 = any(&v290);
											if v291 {
												v295 = add64(splat64(v40 as u64), mul64(cat_w(v217, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v296 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(16 * r))));
												{ let i = words1(v217); stj_u32(v290, v296, |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b91: {
											if ((v218 <= 16u32)) {
												v304 = clt_r(v216, splat(v218 as u32));
												v305 = bic_r(v7, v304);
												v309 = ld_u32(base_on(&v304, 0u64.wrapping_add((v40 as u64))), ix_on(v304, v216), 4);
												v310 = bsl_r(v305, splat(0u32 as u32), v309);
												(v318, v319) = (v310, 1u32);
												'l73: loop {
													v320 = { let v = words1(v318); let l = words1(splat(v319 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v322 = cge_r(v275, splat(v319 as u32));
													v323 = bic_r(v7, v322);
													v324 = bsl_r(v323, v318, v320);
													v326 = cge_r(v216, splat(v319 as u32));
													v328 = bsl_r(v326, add_r(v318, v324), v318);
													v329 = v319.wrapping_shl(1u32 as u32);
													if ((v329 < 16u32)) {
														(v318, v319) = (v328, v329);
														continue 'l73;
													} else {
														v333 = fla(cx.fp as u64 + 94976, 8);
														v334 = sub_r(v328, v310);
														v336 = { let v = words1(v334); let l = words1(and_r(v217, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v337 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v336, v337), v214), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v341 = fla(cx.fp as u64 + 94980, 8);
														v342 = { let v = words1(v328); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v342, |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b91;
													}
												}
											} else {
												'b85: {
													if v118 {
														'b94: {
															if v118 {
																if ((0u32 < v218)) {
																	(v364, v365) = (0u32, 0u32);
																	'l102: loop {
																		v368 = v40.wrapping_add((((v364 as u64)).wrapping_mul(4u64)));
																		v369 = (((v368 as u64)) as *const u32).read_unaligned();
																		(((v368 as u64)) as *mut u32).write_unaligned(v365);
																		v371 = v365.wrapping_add(v369);
																		if v118 {
																			v384 = v364.wrapping_add(1u32);
																			if v118 {
																				if ((v384 < v218)) {
																					(v364, v365) = (v384, v371);
																					continue 'l102;
																				} else {
																					v373 = v371;
																					break 'b94;
																				}
																			} else {
																				v373 = v371;
																				break 'b94;
																			}
																		} else {
																			v373 = v371;
																			break 'b94;
																		}
																	}
																} else {
																	v373 = 0u32;
																	break 'b94;
																}
															} else {
																v373 = 0u32;
																break 'b94;
															}
														}
														(((v40.wrapping_add((((v218 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v373);
														break 'b85;
													} else {
														break 'b85;
													}
												}
												v348 = fla(cx.fp as u64 + 94976, 8);
												v352 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, v217, 4);
												v353 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v352, v353), v214), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v357 = fla(cx.fp as u64 + 94980, 8);
												v361 = (((v40.wrapping_add((((v218 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v361 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b91;
											}
										}
										v314 = fla(cx.fp as u64 + 94976, 8);
										v315 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v7, 8);
										break 'b49;
									}
								}
							}
						}
						'b64: {
							v266 = fla(cx.fp as u64 + 96256, 8);
							v267 = fla(cx.fp as u64 + 92416, 8);
							cpy(at((cx.fp as u64 + 92416), iota(0), 8), at((cx.fp as u64 + 96256), iota(0), 8), &v7, 8);
							cpy(at((cx.fp as u64 + 92160), iota(0), 8), at((cx.fp as u64 + 92416), iota(0), 8), &v7, 8);
							v270 = any(&v207);
							if v270 {
								v392 = ld_u32(((cx.fp as u64 + 92160)) as *const u8, iota(0), 8);
								{ let i = words1(v210); stj_u32(v207, add_r(splat(v204 as u32), v392), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b64;
							} else {
								break 'b64;
							}
						}
						v397 = fla(cx.fp as u64 + 92164, 8);
						v398 = ld_u32(((cx.fp as u64 + 92164)) as *const u8, iota(0), 8);
						v399 = (((cx.fp as u64 + 92164).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
						v400 = v204.wrapping_add(v399);
						v401 = v203.wrapping_add(v88);
						if ((v401 < v200)) {
							(v203, v204) = (v401, v400);
							continue 'l31;
						} else {
							v221 = v400;
							break 'b32;
						}
					}
				} else {
					v221 = 0u32;
					break 'b32;
				}
			}
			'b40: {
				v222 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
				v223 = (((cx.fp as u64 + 85504).wrapping_add(first(&v7) as u64 * 64)) as *const u64).read_unaligned();
				v224 = fla(cx.fp as u64 + 85536, 64);
				v225 = ld_u32(((cx.fp as u64 + 85536)) as *const u8, iota(0), 64);
				v226 = (((cx.fp as u64 + 85536).wrapping_add(first(&v7) as u64 * 64)) as *const u32).read_unaligned();
				v227 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
				v228 = (((cx.fp as u64 + 85516).wrapping_add(first(&v7) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v228)) {
					(v406, v407) = (0u32, 0u32);
					'l39: loop {
						'b67: {
							v408 = add_r(splat(v406 as u32), v87);
							v410 = clt_r(v408, splat(v228 as u32));
							v411 = bic_r(v7, v410);
							v413 = add_r(splat(v226 as u32), mul_r(splat(4u32 as u32), v408));
							v415 = add64(splat64(v223 as u64), cat_w(v413, R([vdupq_n_u32(0); 1])));
							v416 = ld_u32(base_on(&v410, 0u64.wrapping_add((v223 as u64))), ix_on(v410, v413), 1);
							v417 = bsl_r(v411, splat(0u32 as u32), v416);
							v418 = fla(cx.fp as u64 + 92160, 8);
							v419 = and_r(v87, splat(15));
							v420 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-4))));
							v421 = v88.checked_div(16u32).unwrap_or(0);
							if ((v421 <= 1u32)) {
								v432 = fla(cx.fp as u64 + 95232, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(16 * r), v.0[r]); } }
								(v437, v438) = (v417, 1u32);
								'l52: loop {
									v439 = { let v = words1(v437); let l = words1(splat(v438 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v440 = iota(cx.lid0 % 32);
									v442 = cge_r(v440, splat(v438 as u32));
									v443 = bic_r(v7, v442);
									v444 = bsl_r(v443, v437, v439);
									v446 = cge_r(v419, splat(v438 as u32));
									v448 = bsl_r(v446, add_r(v437, v444), v437);
									v449 = v438.wrapping_shl(1u32 as u32);
									if ((v449 < 16u32)) {
										(v437, v438) = (v448, v449);
										continue 'l52;
									} else {
										v453 = { let v = words1(v448); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v453; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(16 * r), v.0[r]); } }
										v455 = fla(cx.fp as u64 + 94976, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v448, v417), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v458 = fla(cx.fp as u64 + 94980, 8);
										v459 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(16 * r))));
										v460 = (((cx.fp as u64 + 95232).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v460 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v462 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v7, 8);
										break 'b67;
									}
								}
							} else {
								v435 = fla(cx.fp as u64 + 95232, 4);
								(v471, v472) = (v417, 1u32);
								'l53: loop {
									v473 = { let v = words1(v471); let l = words1(splat(v472 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v474 = iota(cx.lid0 % 32);
									v476 = cge_r(v474, splat(v472 as u32));
									v477 = bic_r(v7, v476);
									v478 = bsl_r(v477, v471, v473);
									v480 = cge_r(v419, splat(v472 as u32));
									v482 = bsl_r(v480, add_r(v471, v478), v471);
									v483 = v472.wrapping_shl(1u32 as u32);
									if ((v483 < 16u32)) {
										(v471, v472) = (v482, v483);
										continue 'l53;
									} else {
										'b78: {
											{ let v: R<1> = v482; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(16 * r), v.0[r]); } }
											v489 = ceq_r(v419, splat(15u32 as u32));
											v490 = any(&v489);
											if v490 {
												v494 = add64(splat64(v40 as u64), mul64(cat_w(v420, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v495 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(16 * r))));
												{ let i = words1(v420); stj_u32(v489, v495, |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b78;
											} else {
												break 'b78;
											}
										}
										'b112: {
											if ((v421 <= 16u32)) {
												v503 = clt_r(v419, splat(v421 as u32));
												v504 = bic_r(v7, v503);
												v508 = ld_u32(base_on(&v503, 0u64.wrapping_add((v40 as u64))), ix_on(v503, v419), 4);
												v509 = bsl_r(v504, splat(0u32 as u32), v508);
												(v517, v518) = (v509, 1u32);
												'l97: loop {
													v519 = { let v = words1(v517); let l = words1(splat(v518 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v521 = cge_r(v474, splat(v518 as u32));
													v522 = bic_r(v7, v521);
													v523 = bsl_r(v522, v517, v519);
													v525 = cge_r(v419, splat(v518 as u32));
													v527 = bsl_r(v525, add_r(v517, v523), v517);
													v528 = v518.wrapping_shl(1u32 as u32);
													if ((v528 < 16u32)) {
														(v517, v518) = (v527, v528);
														continue 'l97;
													} else {
														v532 = fla(cx.fp as u64 + 94976, 8);
														v533 = sub_r(v527, v509);
														v535 = { let v = words1(v533); let l = words1(and_r(v420, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v536 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v535, v536), v417), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v540 = fla(cx.fp as u64 + 94980, 8);
														v541 = { let v = words1(v527); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v541, |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b112;
													}
												}
											} else {
												'b107: {
													if v118 {
														'b115: {
															if v118 {
																if ((0u32 < v421)) {
																	(v563, v564) = (0u32, 0u32);
																	'l119: loop {
																		v567 = v40.wrapping_add((((v563 as u64)).wrapping_mul(4u64)));
																		v568 = (((v567 as u64)) as *const u32).read_unaligned();
																		(((v567 as u64)) as *mut u32).write_unaligned(v564);
																		v570 = v564.wrapping_add(v568);
																		if v118 {
																			v583 = v563.wrapping_add(1u32);
																			if v118 {
																				if ((v583 < v421)) {
																					(v563, v564) = (v583, v570);
																					continue 'l119;
																				} else {
																					v572 = v570;
																					break 'b115;
																				}
																			} else {
																				v572 = v570;
																				break 'b115;
																			}
																		} else {
																			v572 = v570;
																			break 'b115;
																		}
																	}
																} else {
																	v572 = 0u32;
																	break 'b115;
																}
															} else {
																v572 = 0u32;
																break 'b115;
															}
														}
														(((v40.wrapping_add((((v421 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v572);
														break 'b107;
													} else {
														break 'b107;
													}
												}
												v547 = fla(cx.fp as u64 + 94976, 8);
												v551 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, v420, 4);
												v552 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v551, v552), v417), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v556 = fla(cx.fp as u64 + 94980, 8);
												v560 = (((v40.wrapping_add((((v421 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v560 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b112;
											}
										}
										v513 = fla(cx.fp as u64 + 94976, 8);
										v514 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v7, 8);
										break 'b67;
									}
								}
							}
						}
						'b86: {
							v465 = fla(cx.fp as u64 + 96256, 8);
							v466 = fla(cx.fp as u64 + 92416, 8);
							cpy(at((cx.fp as u64 + 92416), iota(0), 8), at((cx.fp as u64 + 96256), iota(0), 8), &v7, 8);
							cpy(at((cx.fp as u64 + 92160), iota(0), 8), at((cx.fp as u64 + 92416), iota(0), 8), &v7, 8);
							v469 = any(&v410);
							if v469 {
								v591 = ld_u32(((cx.fp as u64 + 92160)) as *const u8, iota(0), 8);
								{ let i = words1(v413); stj_u32(v410, add_r(splat(v407 as u32), v591), |j| ((0u64.wrapping_add((v223 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b86;
							} else {
								break 'b86;
							}
						}
						v596 = fla(cx.fp as u64 + 92164, 8);
						v597 = ld_u32(((cx.fp as u64 + 92164)) as *const u8, iota(0), 8);
						v598 = (((cx.fp as u64 + 92164).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
						v599 = v407.wrapping_add(v598);
						v600 = v406.wrapping_add(v88);
						if ((v600 < v228)) {
							(v406, v407) = (v600, v599);
							continue 'l39;
						} else {
							v424 = v599;
							break 'b40;
						}
					}
				} else {
					v424 = 0u32;
					break 'b40;
				}
			}
			'b54: {
				v425 = cne_r(v87, splat(0u32 as u32));
				v426 = v425;
				v427 = bic_r(v7, v426);
				v428 = any(&v427);
				if v428 {
					v605 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v606 = (((cx.fp as u64 + 85504).wrapping_add(first(&v427) as u64 * 64)) as *const u64).read_unaligned();
					v607 = ld_u32(((cx.fp as u64 + 85532)) as *const u8, iota(0), 64);
					v608 = (((cx.fp as u64 + 85532).wrapping_add(first(&v427) as u64 * 64)) as *const u32).read_unaligned();
					v609 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
					v610 = (((cx.fp as u64 + 85516).wrapping_add(first(&v427) as u64 * 64)) as *const u32).read_unaligned();
					(((v606.wrapping_add(((v608.wrapping_add(4u32.wrapping_mul(v610)) as u64))) as u64)) as *mut u32).write_unaligned(v221);
					v616 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v617 = (((cx.fp as u64 + 85504).wrapping_add(first(&v427) as u64 * 64)) as *const u64).read_unaligned();
					v618 = ld_u32(((cx.fp as u64 + 85536)) as *const u8, iota(0), 64);
					v619 = (((cx.fp as u64 + 85536).wrapping_add(first(&v427) as u64 * 64)) as *const u32).read_unaligned();
					v620 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
					v621 = (((cx.fp as u64 + 85516).wrapping_add(first(&v427) as u64 * 64)) as *const u32).read_unaligned();
					(((v617.wrapping_add(((v619.wrapping_add(4u32.wrapping_mul(v621)) as u64))) as u64)) as *mut u32).write_unaligned(v424);
					v627 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v628 = (((cx.fp as u64 + 85504).wrapping_add(first(&v427) as u64 * 64)) as *const u64).read_unaligned();
					(((v628.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v221);
					v631 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v632 = (((cx.fp as u64 + 85504).wrapping_add(first(&v427) as u64 * 64)) as *const u64).read_unaligned();
					(((v632.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v424);
					v635 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v636 = (((cx.fp as u64 + 85504).wrapping_add(first(&v427) as u64 * 64)) as *const u64).read_unaligned();
					v637 = fla(cx.fp as u64 + 85552, 64);
					v638 = ld_u32(((cx.fp as u64 + 85552)) as *const u8, iota(0), 64);
					v639 = (((cx.fp as u64 + 85552).wrapping_add(first(&v427) as u64 * 64)) as *const u32).read_unaligned();
					(((v636.wrapping_add(((v639.wrapping_add(4u32.wrapping_mul(v221)) as u64))) as u64)) as *mut u32).write_unaligned(v424);
					break 'b54;
				} else {
					break 'b54;
				}
			}
			'b70: {
				if v428 {
					cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v427, 64);
					v649 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v650 = (((cx.fp as u64 + 85504).wrapping_add(first(&v427) as u64 * 64)) as *const u64).read_unaligned();
					v652 = (((v650.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v654 = bsl_r(v427, splat(if ((v652 != 0u32)) { u32::MAX } else { 0 }), v425);
					v657 = v654;
					break 'b70;
				} else {
					v657 = v425;
					break 'b70;
				}
			}
			v658 = v657;
			v659 = bic_r(v7, v658);
			v660 = any(&v659);
			if v660 {
				v662 = fla(cx.fp as u64 + 29376, 216);
				v663 = ld_u64(((cx.fp as u64 + 29376)) as *const u8, iota(0), 216);
				v664 = (((cx.fp as u64 + 29376).wrapping_add(first(&v659) as u64 * 216)) as *const u64).read_unaligned();
				v666 = (((v103.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v667 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v89, v666);
				v669 = (((v106.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v671 = ida4ca886a75823a6(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v664, v667, v669, v190.wrapping_add(432u64));
				if ((!v671)) {
					cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v659, 64);
					v676 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v677 = (((cx.fp as u64 + 85504).wrapping_add(first(&v659) as u64 * 64)) as *const u64).read_unaligned();
					{ let a = [(v677.wrapping_add(8u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); let b = bits(&v659); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					return;
				} else {
					if v660 {
						'b116: {
							v682 = fla(cx.fp as u64 + 47360, 104);
							v684 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v685 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v89, v684);
							cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v659, 64);
							v687 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
							v688 = (((cx.fp as u64 + 85504).wrapping_add(first(&v659) as u64 * 64)) as *const u64).read_unaligned();
							v690 = (((v688.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v691 = fla(cx.fp as u64 + 50688, 104);
							v693 = splat(if ((v685 == v685)) { u32::MAX } else { 0 });
							v694 = bic_r(v659, v693);
							v695 = (l64(v161)[first(&v659)] as u64);
							v697 = eq64(v161, splat64(v695 as u64));
							v698 = bic_r(v659, v697);
							v699 = orr_r(v694, v698);
							v700 = any(&v699);
							if v700 {
								ie359246c3897969b(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, splat64(v685 as u64), v161, splat(v690 as u32));
								v704 = fla(cx.fp as u64 + 111616, 104);
								cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 111616), iota(0), 104), &v659, 104);
								break 'b116;
							} else {
								ida7d540a920baf6e(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v685, v695, v690);
								v708 = fla(cx.fp as u64 + 111616, 104);
								cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 111616), iota(0), 104), &v659, 104);
								break 'b116;
							}
						}
						'b126: {
							cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v659, 104);
							i96440600214488c3(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v161, v167, v190, v682, 3u32, v114);
							v713 = v114.wrapping_add(360u64);
							v714 = (((v713 as u64)) as *const u32).read_unaligned();
							v715 = (v714 != 0u32);
							if v715 {
								v723 = splat(if v715 { u32::MAX } else { 0 });
								break 'b126;
							} else {
								v719 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v721 = bsl_r(v659, splat(if ((v719 != 0u32)) { u32::MAX } else { 0 }), splat(if v715 { u32::MAX } else { 0 }));
								v723 = v721;
								break 'b126;
							}
						}
						'b135: {
							v725 = (words1(and_r(v723, splat(1)))[first(&v659)] as i32);
							if ((!((v725 != 0)))) {
								'b136: {
									v729 = fla(cx.fp as u64 + 54016, 480);
									v730 = any(&v698);
									if v730 {
										i6f8362f95eab523c(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v161, splat64(v190 as u64));
										v737 = fla(cx.fp as u64 + 122880, 480);
										cpy(at((cx.fp as u64 + 54016), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v659, 480);
										break 'b136;
									} else {
										i774ba38a857cd829(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v695, v190);
										v741 = fla(cx.fp as u64 + 122880, 480);
										cpy(at((cx.fp as u64 + 54016), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v659, 480);
										break 'b136;
									}
								}
								i119d1533d880df17(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v190, v729, v114);
								break 'b135;
							} else {
								break 'b135;
							}
						}
						'b139: {
							v733 = (((v713 as u64)) as *const u32).read_unaligned();
							v734 = (v733 != 0u32);
							if v734 {
								v752 = splat(if v734 { u32::MAX } else { 0 });
								break 'b139;
							} else {
								v748 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v750 = bsl_r(v659, splat(if ((v748 != 0u32)) { u32::MAX } else { 0 }), splat(if v734 { u32::MAX } else { 0 }));
								v752 = v750;
								break 'b139;
							}
						}
						v754 = (words1(and_r(v752, splat(1)))[first(&v659)] as i32);
						if ((!((v754 != 0)))) {
							'b144: {
								v758 = fla(cx.fp as u64 + 69376, 480);
								v759 = any(&v698);
								if v759 {
									i6f8362f95eab523c(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v161, splat64(v190 as u64));
									v763 = fla(cx.fp as u64 + 122880, 480);
									cpy(at((cx.fp as u64 + 69376), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v659, 480);
									break 'b144;
								} else {
									i774ba38a857cd829(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v695, v190);
									v767 = fla(cx.fp as u64 + 122880, 480);
									cpy(at((cx.fp as u64 + 69376), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v659, 480);
									break 'b144;
								}
							}
							i71c6c4962aaf5dab(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v161, v190, v758, v114);
							return;
						} else {
							return;
						}
					} else {
						return;
					}
				}
			} else {
				return;
			}
		}
	}
}

/// `enc_dict`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ff422664fbbd2ee(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v5: R<1>;
	let mut v18: u32;
	let mut v19: i64;
	let mut v21: bool;
	let mut v23: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v53: R<2>;
	let mut v62: u64;
	let mut v64: u32;
	let mut v65: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v76: u64;
	let mut v80: R<2>;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v94: R<2>;
	'b3: {
		v5 = k;
		v18 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0 as u64)) as *const i64).read_unaligned();
		v21 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v26 = (cx.fp as u64 + 8192);
		v27 = (cx.fp as u64 + 15872);
		(((v27 as u64)) as *mut u32).write_unaligned(0u32);
		v29 = (cx.fp as u64 + 15876);
		(((v29 as u64)) as *mut u32).write_unaligned(0u32);
		v31 = (cx.fp as u64 + 15880);
		(((v31 as u64)) as *mut u32).write_unaligned(0u32);
		v33 = (cx.fp as u64 + 15884);
		(((v33 as u64)) as *mut u32).write_unaligned(0u32);
		v35 = (cx.fp as u64 + 15888);
		(((v35 as u64)) as *mut u32).write_unaligned(v18);
		v37 = (cx.fp as u64 + 15896);
		(((v37 as u64)) as *mut i64).write_unaligned(v19);
		v39 = (cx.fp as u64 + 15904);
		(((v39 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v41 = (cx.fp as u64 + 15912);
		(((v41 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v43 = (cx.fp as u64 + 15920);
		(((v43 as u64)) as *mut u64).write_unaligned(1u64);
		v45 = (cx.fp as u64 + 15928);
		(((v45 as u64)) as *mut u64).write_unaligned(0u64);
		v47 = (cx.fp as u64 + 17920);
		{ let f = [(v27 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 64); }
		v49 = (cx.fp as u64 + 10240);
		{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 64); }
		{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v26 as u64) as *mut u8, 64); }
		if v21 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v62 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v64 = 64u32.wrapping_sub(((v62 as u32)));
				v65 = (v18 as u64);
				v70 = v65.wrapping_mul(((v64 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v71 = (a1 as u64);
				v76 = v71.wrapping_mul(((v23 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v70.wrapping_add(v76) >= v25)) {
					v80 = fla(cx.fp as u64 + 13312, 64);
					cpy(at((cx.fp as u64 + 13312), iota(0), 64), [(v26 as u64); 16], &v5, 64);
					return ;
				} else {
					(((v26 as u64)) as *mut u32).write_unaligned(5u32);
					v84 = (cx.fp as u64 + 8196);
					(((v84 as u64)) as *mut u32).write_unaligned(v23);
					v86 = (cx.fp as u64 + 8200);
					(((v86 as u64)) as *mut u32).write_unaligned(v64);
					v88 = (cx.fp as u64 + 8204);
					(((v88 as u64)) as *mut u32).write_unaligned(a1);
					v90 = (cx.fp as u64 + 8240);
					(((v90 as u64)) as *mut u64).write_unaligned(v70);
					v92 = (cx.fp as u64 + 8248);
					(((v92 as u64)) as *mut u64).write_unaligned(v76);
					v94 = fla(cx.fp as u64 + 13312, 64);
					cpy(at((cx.fp as u64 + 13312), iota(0), 64), [(v26 as u64); 16], &v5, 64);
					return ;
				}
			}
		}
	}
	v53 = fla(cx.fp as u64 + 13312, 64);
	cpy(at((cx.fp as u64 + 13312), iota(0), 64), [(v26 as u64); 16], &v5, 64);
	return ;
}

/// `chains_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0440d4b69bf6ea6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: R<2>;
	let mut v134: u64;
	let mut v138: u32;
	let mut v139: u64;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 44544);
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v5, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v5, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v5, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v5, v95);
		v97 = bic_r(v5, v96);
		v98 = any(&v97);
		if v98 {
			v113 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v97, v75, 11u32, cat_w(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), add_r(v78, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
			v115 = ceq_r(v113, R([vdupq_n_u32(0); 1]));
			v116 = and_r(v97, v115);
			v117 = orr_r(v96, v116);
			v118 = bic_r(v97, v117);
			v119 = any(&v118);
			if v119 {
				'b15: {
					v122 = fla(cx.fp as u64 + 19968, 216);
					v124 = splat(if ((v67 == v67)) { u32::MAX } else { 0 });
					v125 = bic_r(v118, v124);
					v126 = any(&v125);
					if v126 {
						i2e6f59fb60e74fe9(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v118, splat64(v50 as u64), splat64(v67 as u64));
						v130 = fla(cx.fp as u64 + 42496, 216);
						cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 42496), iota(0), 216), &v118, 216);
						break 'b15;
					} else {
						i63b75410a61f6d71(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v118, v50, v67);
						v134 = (cx.fp as u64 + 42496);
						cpy(at((cx.fp as u64 + 19968), iota(0), 216), [(v134 as u64); 16], &v118, 216);
						break 'b15;
					}
				}
				v138 = (((v64.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v118, v50, v138);
				i6a23a485b42182a5(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v118, v122, splat64(v139 as u64), v78);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_head_claim_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia059fac417aedab8(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	ia5cd5cd484a5e6b2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `extra_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia06023fe4ed3e2b5(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v23: R<1>;
	let mut v60: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v8 = 0u32;
	(v13, v14, v15, v16, v17) = (v1, splat(0u32 as u32), a1, splat(v8 as u32), v5);
	'l1: loop {
		'b6: {
			v18 = any(&v13);
			if v18 {
				v27 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				v29 = clt_r(v14, splat(v27 as u32));
				v30 = and_r(v13, v29);
				v31 = any(&v30);
				if v31 {
					v35 = add_r(splat(64u32 as u32), mul_r(v14, splat(16u32 as u32)));
					v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v35), 1);
					v39 = ceq_r(v38, splat(32u32 as u32));
					v40 = v39;
					v41 = and_r(v30, v40);
					v43 = bsl_r(v41, sub_r(v15, splat(1u32 as u32)), v15);
					v46 = bsl_r(v41, ceq_r(v15, splat(0u32 as u32)), v39);
					v47 = and_r(v30, v46);
					v48 = add_r(v35, splat(8u32 as u32));
					v51 = ld_u8(base_on(&v47, 0u64.wrapping_add((a0 as u64))), ix_on(v47, v48), 1);
					v53 = bsl_r(v47, v51, v16);
					v54 = orr_r(v17, v47);
					v55 = bic_r(v30, v54);
					v56 = any(&v55);
					if v56 {
						v60 = bsl_r(v55, add_r(v14, splat(1u32 as u32)), v14);
						(v13, v14, v15, v16, v17) = (v55, v60, v43, v53, v54);
						continue 'l1;
					} else {
						(v20, v21, v22) = (v54, v43, v53);
						break 'b6;
					}
				} else {
					(v20, v21, v22) = (v17, v15, v16);
					break 'b6;
				}
			} else {
				(v20, v21, v22) = (v17, v15, v16);
				break 'b6;
			}
		}
		v23 = bic_r(v1, v20);
		return bsl_r(v23, v21, v22);
	}
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia08e8d4b64d6d2d5(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: i32;
	let mut v20: i64;
	let mut v23: i32;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = (0i64 as i32);
			break 'b3;
		} else {
			v20 = ((a2 as i64)).wrapping_sub(v13);
			v23 = (v20.checked_div(((a4 as i64))).unwrap_or(0) as i32);
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned(v25);
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia09dc5b368dfe6e7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i63fee4b57304bdcd(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i3892b5eef63805cb(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `probe_past`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0a77de13a1ba987(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0)] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a0, splat64(352u64 as u64));
			v19 = lda_u32(v18, v0);
			v20 = cne_r(v19, splat(4294967295u32 as u32));
			v21 = v20;
			v22 = and_r(v0, v21);
			v23 = any(&v22);
			if v23 {
				v29 = lda_u32(v18, v22);
				v30 = i7b6224f18cce7685(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v22, a1, a2, v29);
				v32 = lda_u64(add64(a0, splat64(360u64 as u64)), v22);
				v34 = bsl_r(v22, ge64s(v30, v32), v20);
				v27 = v34;
				break 'b5;
			} else {
				v27 = v20;
				break 'b5;
			}
		} else {
			v25 = i2982ca69dd617dbe(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, v11, a2);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `order_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0f8f4891d6c6a39(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u64;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<1>;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v158: u32;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v136 = bic_r(v60, v113);
							if v115 {
								'b28: {
									v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
									v144 = a2.wrapping_add(((v84.wrapping_mul(v50) as u64)));
									v145 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v114, 176);
									v147 = fla(cx.fp as u64 + 27904, 144);
									v148 = fla(cx.fp as u64 + 32512, 144);
									v149 = (l64(v145)[first(&v114)] as u64);
									v151 = eq64(v145, splat64(v149 as u64));
									v152 = bic_r(v114, v151);
									v153 = any(&v152);
									if v153 {
										i9d9b11dc78aa477f(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v114, v145, v141, v144);
										v162 = fla(cx.fp as u64 + 52224, 144);
										cpy(at((cx.fp as u64 + 32512), iota(0), 144), at((cx.fp as u64 + 52224), iota(0), 144), &v114, 144);
										break 'b28;
									} else {
										i1c71540e53d6baf7(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v114, v149, v141, v144);
										v166 = fla(cx.fp as u64 + 52224, 144);
										cpy(at((cx.fp as u64 + 32512), iota(0), 144), at((cx.fp as u64 + 52224), iota(0), 144), &v114, 144);
										break 'b28;
									}
								}
								cpy(at((cx.fp as u64 + 27904), iota(0), 144), at((cx.fp as u64 + 32512), iota(0), 144), &v114, 144);
								v171 = (((v141.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v172 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v114, v145, splat(v171 as u32));
								v173 = fla(cx.fp as u64 + 28040, 144);
								v174 = cne_r(ld_u8(((cx.fp as u64 + 28040)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
								v175 = v174;
								v176 = bic_r(v114, v175);
								v177 = bsl_r(v176, splat(1u32 as u32), splat(0u32 as u32));
								v156 = v177;
								break 'b27;
							} else {
								v156 = splat(v43 as u32);
								break 'b27;
							}
						}
						v158 = (words1(bsl_r(v136, splat(0u32 as u32), v156))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v158);
						if v61 {
							v179 = v84.wrapping_add(1u32);
							if v61 {
								if ((v179 < v46)) {
									v84 = v179;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_of2`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia11ebbaf5b63f788(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>, a4: u32, a5: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v22: u64;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	'b3: {
		v1 = k;
		v9 = fla(cx.fp as u64 + 6912, 368);
		v10 = fla(cx.fp as u64 + 18688, 368);
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			i0fd7b0dc4b7c3014(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, splat(a1 as u32));
			v18 = fla(cx.fp as u64 + 60416, 368);
			cpy(at((cx.fp as u64 + 18688), iota(0), 368), at((cx.fp as u64 + 60416), iota(0), 368), &v1, 368);
			break 'b3;
		} else {
			iac605dc8f59d0b75(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, v11, a1);
			v22 = (cx.fp as u64 + 60416);
			cpy(at((cx.fp as u64 + 18688), iota(0), 368), [(v22 as u64); 16], &v1, 368);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 6912), iota(0), 368), at((cx.fp as u64 + 18688), iota(0), 368), &v1, 368);
	v26 = fla(cx.fp as u64 + 7216, 368);
	{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 7192, 368);
	v29 = (a2 as u64);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(((v29 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 7176, 368);
	{ let i = words1(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v36 = fla(cx.fp as u64 + 7184, 368);
	{ let i = words1(iota(0)); stj_u64(v1, a5, |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 30720, 368);
	cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6912), iota(0), 368), &v1, 368);
	return ;
}

