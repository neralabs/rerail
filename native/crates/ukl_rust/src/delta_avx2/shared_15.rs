//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `semi_change_semi`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27aa22faf0b08d7d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i430f2c6eb726f407(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wave_head_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27aa94f764bcc0c0(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	ic5c496799697ea32(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `state_layers`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27b736c2ce422903(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v16: R<1>;
	let mut v27: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v56: R<1>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(a1 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v18 = cne_r(v12, splat(4294967295u32 as u32));
				v21 = and_r(v18, clt_r(v13, splat(65u32 as u32)));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v27 = bsl_r(v22, add_r(v13, splat(1u32 as u32)), v13);
						v30 = add64(a2, mul64(cat_w(v13, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
						v31 = fla((fp as u64).wrapping_add(6656), 80);
						v32 = (l64(a0)[first(&v22) & 7] as u64);
						v34 = eq64(a0, splat64(v32 as u64));
						v35 = bic_r(v22, v34);
						v36 = any(&v35);
						if v36 {
							v39 = (fp as u64).wrapping_add(6656);
							v40 = (fp as u64).wrapping_add(18432);
							i84ce7911960dc407(cx, fp.wrapping_add(9728), v22, a0, v12, v39.wrapping_sub(v40));
							break 'b9;
						} else {
							v44 = (fp as u64).wrapping_add(6656);
							v45 = (fp as u64).wrapping_add(18432);
							ib98c7d81f1ec0611(cx, fp.wrapping_add(9728), v22, v32, v12, v44.wrapping_sub(v45));
							break 'b9;
						}
					}
					cpy(l64(v30), at((fp as u64).wrapping_add(6656), iota(0), 80), &v22, 80);
					if v23 {
						v56 = lda_u32(add64(add64(a2, mul64(cat_w(sub_r(v27, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(80u64 as u64))), splat64(52u64 as u64)), v22);
						(v11, v12, v13) = (v22, v56, v27);
						continue 'l1;
					} else {
						v16 = v27;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `wv_settled`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27c99973788cb645(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v91: R<1>;
	'b5: {
		v0 = k;
		v13 = 0u32;
		v18 = mul_r(splat(8u32 as u32), a2);
		v21 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(0u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v21), 1);
		v28 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v24), splat(4u32 as u32))));
		v31 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
		v34 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32))));
		v37 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v34), 1);
		v38 = ceq_r(v31, splat(4294967295u32 as u32));
		v39 = v38;
		v40 = bic_r(v0, v39);
		v44 = orr_r(v38, cne_r(R([{ let r = 0usize; vshlq_u32(v31.0[r], vdupq_n_s32(-3)) }]), splat(a3 as u32)));
		v45 = and_r(v0, v44);
		v46 = bic_r(v0, v45);
		v47 = any(&v46);
		if v47 {
			'b6: {
				if ((a4 == 4u32)) {
					v54 = ceq_r(v37, splat(5u32 as u32));
					v56 = orr_r(v54, ceq_r(v37, splat(6u32 as u32)));
					v59 = and_r(orr_r(v56, ceq_r(v37, splat(7u32 as u32))), splat(1));
					v63 = v59;
					break 'b6;
				} else {
					'b11: {
						v61 = (a4 == 3u32);
						if v61 {
							v70 = ceq_r(v37, splat(0u32 as u32));
							v73 = v70;
							break 'b11;
						} else {
							v73 = splat(if v61 { u32::MAX } else { 0 });
							break 'b11;
						}
					}
					v74 = v73;
					v75 = and_r(v46, v74);
					v78 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
					v81 = ldg_u32_o(base_on(&v75, 0u64.wrapping_add((a1 as u64))), ix_on(v75, v78), 1);
					v84 = and_r(and_r(v73, ceq_r(v81, splat(0u32 as u32))), splat(1));
					v63 = v84;
					break 'b6;
				}
			}
			'b12: {
				v65 = cne_r(v63, R([vdupq_n_u32(0); 1]));
				v66 = and_r(v46, v65);
				v67 = bic_r(v46, v65);
				v68 = any(&v66);
				if v68 {
					v86 = and_r(v31, splat(7));
					v89 = v86;
					break 'b12;
				} else {
					v89 = splat(v13 as u32);
					break 'b12;
				}
			}
			v91 = bsl_r(v46, bsl_r(v67, splat(4294967295u32 as u32), v89), splat(4294967295u32 as u32));
			v52 = v91;
			break 'b5;
		} else {
			v52 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v52;
}

/// `wv_formed`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27d1e92749145678(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v73: u32;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	'b5: {
		v3 = k;
		v25 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		v27 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), a1));
		v30 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v27), 1);
		v31 = add_r(v30, splat(20u32 as u32));
		v34 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v31), 1);
		v35 = ceq_r(v34, splat(4u32 as u32));
		v37 = orr_r(v35, ceq_r(v34, splat(6u32 as u32)));
		v38 = ceq_r(v34, splat(8u32 as u32));
		v40 = orr_r(v38, ceq_r(v34, splat(9u32 as u32)));
		v42 = orr_r(v40, ceq_r(v34, splat(10u32 as u32)));
		v44 = orr_r(v42, ceq_r(v34, splat(11u32 as u32)));
		v45 = ceq_r(v37, R([vdupq_n_u32(0); 1]));
		v48 = and_r(v45, ceq_r(v44, R([vdupq_n_u32(0); 1])));
		v49 = and_r(v3, v48);
		v50 = bic_r(v3, v49);
		v51 = any(&v50);
		if v51 {
			v53 = add_r(v30, splat(8u32 as u32));
			v56 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v50, v53), 1);
			v57 = add_r(v30, splat(36u32 as u32));
			v60 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v50, v57), 1);
			v63 = ceq_r(and_r(v56, splat(2147483648u32 as u32)), splat(0u32 as u32));
			v64 = and_r(v50, v63);
			v65 = orr_r(v49, v64);
			v66 = bic_r(v50, v65);
			v67 = any(&v66);
			if v67 {
				'b8: {
					v73 = (((a0.wrapping_add(584u64) as u64)) as *const u32).read_unaligned();
					v76 = add_r(add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v60)), splat(20u32 as u32));
					v79 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v66, v76), 1);
					v85 = add_r(add_r(splat(v73 as u32), mul_r(splat(184u32 as u32), add_r(v79, R([{ let r = 0usize; vshlq_u32(and_r(v56, splat(255u32 as u32)).0[r], vdupq_n_s32(-2)) }])))), splat(48u32 as u32));
					v88 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v66, v85), 1);
					v89 = ceq_r(v88, splat(1u32 as u32));
					v90 = and_r(v89, splat(1));
					v91 = v44;
					v92 = bic_r(v66, v91);
					v93 = any(&v92);
					if v93 {
						v96 = ceq_r(v89, R([vdupq_n_u32(0); 1]));
						v97 = v96;
						v98 = bic_r(v92, v97);
						v99 = add_r(v30, splat(16u32 as u32));
						v102 = ldg_u32_o(base_on(&v98, 0u64.wrapping_add((a0 as u64))), ix_on(v98, v99), 1);
						v106 = bsl_r(v92, and_r(orr_r(v96, cne_r(v102, splat(4294967295u32 as u32))), splat(1)), v90);
						v109 = v106;
						break 'b8;
					} else {
						v109 = v90;
						break 'b8;
					}
				}
				v111 = bsl_r(v66, cne_r(v109, R([vdupq_n_u32(0); 1])), splat(if true { u32::MAX } else { 0 }));
				v70 = v111;
				break 'b5;
			} else {
				v70 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v70 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v70;
}

/// `probe_built`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27d7adf8b37408c2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v17: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v34: R<2>;
	let mut v43: bool;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v45: R<2>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v46: R<2>;
	let mut v64: u64;
	let mut v65: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: u32;
	'b3: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v17 = 0u32;
		sta_u64(a4, v2, splat64(0u64 as u64));
		v20 = ceq_r(a3, splat(0u32 as u32));
		v21 = and_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i790850b12d86e07b(cx, fp.wrapping_add(13312), v21, a0, a1, a2, a3);
			(v27, v28) = (v21, v24);
			break 'b3;
		} else {
			(v27, v28) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b7: {
		v29 = bic_r(v2, v27);
		v30 = any(&v29);
		if v30 {
			(v36, v37, v38, v39, v40, v41, v42) = (v29, a1, 0u32, splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), splat64(0u64 as u64));
			'l6: loop {
				'b12: {
					v43 = any(&v36);
					if v43 {
						v48 = cne_r(v37, splat(4294967295u32 as u32));
						v51 = and_r(v48, splat(if ((v38 < 65u32)) { u32::MAX } else { 0 }));
						v52 = and_r(v36, v51);
						v53 = any(&v52);
						if v53 {
							'b15: {
								v56 = fla((fp as u64).wrapping_add(7424), 80);
								v57 = (l64(a0)[first(&v52) & 7] as u64);
								v59 = eq64(a0, splat64(v57 as u64));
								v60 = bic_r(v52, v59);
								v61 = any(&v60);
								if v61 {
									v64 = (fp as u64).wrapping_add(7424);
									v65 = (fp as u64).wrapping_add(22016);
									i84ce7911960dc407(cx, fp.wrapping_add(13312), v52, a0, v37, v64.wrapping_sub(v65));
									break 'b15;
								} else {
									v69 = (fp as u64).wrapping_add(7424);
									v70 = (fp as u64).wrapping_add(22016);
									ib98c7d81f1ec0611(cx, fp.wrapping_add(13312), v52, v57, v37, v69.wrapping_sub(v70));
									break 'b15;
								}
							}
							'b18: {
								v75 = ld_u32(((fp as u64).wrapping_add(7424).wrapping_add(44u64)) as *const u8, iota(0), 80);
								v77 = ld_u32(((fp as u64).wrapping_add(7424).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v79 = ld_u32(((fp as u64).wrapping_add(7424).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v80 = bsl_r(v52, v75, v39);
								v81 = bsl_r(v52, v77, v40);
								v82 = bsl_r(v52, v79, v41);
								v84 = bsl_w(v52, add64(v42, splat64(1u64 as u64)), v42);
								v85 = id45a0549dfa137e6(cx, fp.wrapping_add(13312), v52, v56, a2, a3);
								v87 = ceq_r(v85, R([vdupq_n_u32(0); 1]));
								v88 = and_r(v52, v87);
								v89 = any(&v88);
								if v89 {
									v92 = cat_w(sub_r(v81, v80), R([vdupq_n_u32(0); 1]));
									v93 = lda_u64(a4, v88);
									sta_u64(a4, v88, add64(v93, v92));
									break 'b18;
								} else {
									break 'b18;
								}
							}
							v98 = bic_r(v52, v27);
							v99 = any(&v98);
							if v99 {
								v101 = v38.wrapping_add(1u32);
								(v36, v37, v38, v39, v40, v41, v42) = (v98, v82, v101, v80, v81, v82, v84);
								continue 'l6;
							} else {
								v45 = v84;
								break 'b12;
							}
						} else {
							v45 = v42;
							break 'b12;
						}
					} else {
						v45 = v42;
						break 'b12;
					}
				}
				v46 = bsl_w(v29, v45, v28);
				v34 = v46;
				break 'b7;
			}
		} else {
			v34 = v28;
			break 'b7;
		}
	}
	return v34;
}

/// `anti_rows_anti`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2807e3a3c70b1c3c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i0ad33686a12921b6(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `uglycl_gate_run_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28171d8e7be69bb0(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v36: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v110: u32;
	let mut v112: u32;
	let mut v114: u32;
	let mut v116: u32;
	let mut v135: R<1>;
	let mut v122: u32;
	let mut v124: u32;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v142: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v212: bool;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v227: R<1>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v234: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v311: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v279: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v353: R<1>;
	let mut v354: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<1>;
	let mut v361: R<2>;
	let mut v363: R<1>;
	let mut v364: u32;
	let mut v365: u32;
	let mut v366: u32;
	let mut v367: u32;
	let mut v349: R<1>;
	let mut v350: R<1>;
	v5 = k;
	v36 = R([vdupq_n_u32(0); 1]);
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(41984);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(25088), v5, v57.wrapping_sub(v58));
	v61 = fla((fp as u64).wrapping_add(7936), 176);
	v62 = (l64(v61)[first(&v5) & 7] as u64);
	core::ptr::copy((v62 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = i1589d6829c219f01(cx, fp.wrapping_add(25088), v5, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = i31c96e1c255d59d3(cx, fp.wrapping_add(25088), v5, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v55) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v84 = v83.wrapping_add(360u64);
			v85 = (((v84 as u64)) as *const u32).read_unaligned();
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
			v106 = and_r(v5, v105);
			v107 = bic_r(v5, v106);
			v108 = any(&v107);
			if v108 {
				'b12: {
					v110 = (((v75 as u64)) as *const u32).read_unaligned();
					v112 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v114 = 320u32.wrapping_add(4u32.wrapping_mul(v110));
					v116 = (((v83.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v114 > v116)) {
						v135 = splat(4u32 as u32);
						break 'b12;
					} else {
						v122 = 320u32.wrapping_add(4u32.wrapping_mul(v112));
						v124 = (((v83.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						if ((v122 > v124)) {
							v135 = splat(4u32 as u32);
							break 'b12;
						} else {
							v129 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v130 = i3da52405010071fc(cx, fp.wrapping_add(25088), v107, v57, v129);
							v132 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v133 = i3da52405010071fc(cx, fp.wrapping_add(25088), v107, v57, v132);
							(v137, v138, v139, v140, v141) = (v107, splat(0u32 as u32), splat(0u32 as u32), v36, splat(0u32 as u32));
							'l17: loop {
								v142 = any(&v137);
								if v142 {
									v145 = clt_r(v138, splat(v110 as u32));
									v146 = and_r(v137, v145);
									v147 = any(&v146);
									if v147 {
										'b28: {
											v151 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v138));
											v154 = ld_u32((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v146, v151), 1);
											v155 = ceq_r(v154, splat(1u32 as u32));
											v156 = ceq_r(v154, splat(2u32 as u32));
											v157 = orr_r(v155, v156);
											v158 = ceq_r(v154, splat(3u32 as u32));
											v160 = orr_r(v157, v158);
											v161 = and_r(v146, v160);
											v162 = any(&v161);
											if v162 {
												v165 = add_r(v138, splat(1u32 as u32));
												v167 = cge_r(v165, splat(v110 as u32));
												v168 = and_r(v161, v167);
												v169 = bsl_r(v168, splat(2u32 as u32), v139);
												v170 = orr_r(v140, v168);
												v171 = bic_r(v161, v170);
												v172 = bic_r(v171, v106);
												v173 = any(&v172);
												if v173 {
													'b35: {
														v187 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v165));
														v190 = ld_u32((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v172, v187), 1);
														v192 = bsl_r(v172, add_r(v138, splat(2u32 as u32)), v138);
														v193 = v158;
														v194 = and_r(v172, v193);
														v195 = bic_r(v172, v193);
														v196 = any(&v194);
														if v196 {
															v200 = ceq_r(v141, splat(0u32 as u32));
															v201 = and_r(v194, v200);
															v202 = bsl_r(v201, splat(3u32 as u32), v169);
															v203 = orr_r(v170, v201);
															v204 = bic_r(v194, v203);
															v205 = bic_r(v204, v106);
															v206 = any(&v205);
															if v206 {
																v215 = bsl_r(v205, sub_r(v141, splat(1u32 as u32)), v141);
																v217 = cge_r(v190, splat(v112 as u32));
																v218 = and_r(v205, v217);
																v219 = bsl_r(v218, splat(4u32 as u32), v202);
																v220 = orr_r(v203, v218);
																v221 = bic_r(v205, v220);
																v222 = bic_r(v221, v106);
																v223 = any(&v222);
																if v223 {
																	v227 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v190));
																	v229 = add64(splat64(v133 as u64), cat_w(v227, R([vdupq_n_u32(0); 1])));
																	v230 = fla((fp as u64).wrapping_add(21248), 4);
																	v232 = mul64(cat_w(v215, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																	v234 = lda_u32(add64(v230, shl64(v232, (5u64 as u32) % 64)), v222);
																	{ let i = words1(v227); stj_u32(v222, v234, |j| ((0u64.wrapping_add((v133 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	(v209, v210, v211) = (v215, v219, v220);
																	break 'b35;
																} else {
																	(v209, v210, v211) = (v215, v219, v220);
																	break 'b35;
																}
															} else {
																(v209, v210, v211) = (v141, v202, v203);
																break 'b35;
															}
														} else {
															(v209, v210, v211) = (v141, v169, v170);
															break 'b35;
														}
													}
													'b48: {
														v212 = any(&v195);
														if v212 {
															v239 = ceq_r(v209, splat(16u32 as u32));
															v240 = and_r(v195, v239);
															v241 = bsl_r(v240, splat(3u32 as u32), v210);
															v242 = orr_r(v211, v240);
															v243 = bic_r(v195, v242);
															v244 = bic_r(v243, v106);
															v245 = any(&v244);
															if v245 {
																v256 = and_r(v156, cge_r(v190, splat(v112 as u32)));
																v257 = and_r(v244, v256);
																v258 = bsl_r(v257, splat(4u32 as u32), v241);
																v259 = orr_r(v242, v257);
																v260 = bic_r(v244, v259);
																v261 = bic_r(v260, v106);
																v262 = any(&v261);
																if v262 {
																	v265 = fla((fp as u64).wrapping_add(21248), 4);
																	v267 = mul64(cat_w(v209, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																	v268 = add64(v265, shl64(v267, (5u64 as u32) % 64));
																	v269 = v155;
																	v270 = bic_r(v261, v269);
																	v272 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v190));
																	v275 = ld_u32(base_on(&v270, 0u64.wrapping_add((v133 as u64))), ix_on(v270, v272), 1);
																	{ let v = bsl_r(v270, v275, v190); sta_u32(v268, v261, v); }
																	v279 = bsl_r(v261, add_r(v209, splat(1u32 as u32)), v209);
																	(v248, v249, v250) = (v259, v279, v258);
																	break 'b48;
																} else {
																	(v248, v249, v250) = (v259, v209, v258);
																	break 'b48;
																}
															} else {
																(v248, v249, v250) = (v242, v209, v241);
																break 'b48;
															}
														} else {
															(v248, v249, v250) = (v211, v209, v210);
															break 'b48;
														}
													}
													v251 = bic_r(v172, v248);
													v252 = bic_r(v251, v106);
													(v176, v177, v178, v179, v180) = (v248, v252, v192, v249, v250);
													break 'b28;
												} else {
													(v176, v177, v178, v179, v180) = (v170, v36, v138, v141, v169);
													break 'b28;
												}
											} else {
												(v176, v177, v178, v179, v180) = (v140, v36, v138, v141, v139);
												break 'b28;
											}
										}
										'b38: {
											v181 = bic_r(v146, v176);
											v182 = bic_r(v181, v177);
											v183 = bic_r(v182, v106);
											v184 = any(&v183);
											if v184 {
												'b45: {
													v283 = bsl_r(v183, add_r(v178, splat(1u32 as u32)), v178);
													v285 = ceq_r(v154, splat(19u32 as u32));
													v286 = and_r(v183, v285);
													v287 = bic_r(v183, v285);
													v288 = any(&v286);
													if v288 {
														v299 = ceq_r(v179, splat(0u32 as u32));
														v300 = and_r(v286, v299);
														v301 = bsl_r(v300, splat(3u32 as u32), v180);
														v302 = orr_r(v176, v300);
														v303 = bic_r(v286, v302);
														v304 = bic_r(v303, v177);
														v305 = bic_r(v304, v106);
														v306 = any(&v305);
														if v306 {
															v313 = fla((fp as u64).wrapping_add(21248), 4);
															v316 = mul64(cat_w(sub_r(v179, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
															v317 = add64(v313, shl64(v316, (5u64 as u32) % 64));
															v318 = lda_u32(v317, v305);
															v320 = ceq_r(v318, splat(0u32 as u32));
															v321 = bic_r(v305, v320);
															{ let v = bsl_r(v321, splat(0u32 as u32), splat(1u32 as u32)); sta_u32(v317, v305, v); }
															(v309, v310) = (v301, v302);
															break 'b45;
														} else {
															(v309, v310) = (v301, v302);
															break 'b45;
														}
													} else {
														(v309, v310) = (v180, v176);
														break 'b45;
													}
												}
												v311 = any(&v287);
												if v311 {
													'b57: {
														v326 = cge_r(v154, splat(4u32 as u32));
														v329 = and_r(v326, cle_r(v154, splat(18u32 as u32)));
														v330 = and_r(v287, v329);
														v331 = bic_r(v287, v329);
														v332 = any(&v330);
														if v332 {
															v336 = clt_r(v179, splat(2u32 as u32));
															v337 = and_r(v330, v336);
															v338 = bsl_r(v337, splat(3u32 as u32), v309);
															v339 = orr_r(v310, v337);
															v340 = bic_r(v330, v339);
															v341 = bic_r(v340, v177);
															v342 = bic_r(v341, v106);
															v343 = any(&v342);
															if v343 {
																v353 = bsl_r(v342, sub_r(v179, splat(1u32 as u32)), v179);
																v354 = fla((fp as u64).wrapping_add(21248), 4);
																v357 = mul64(cat_w(sub_r(v353, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																v358 = add64(v354, shl64(v357, (5u64 as u32) % 64));
																v359 = lda_u32(v358, v342);
																v361 = mul64(cat_w(v353, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																v363 = lda_u32(add64(v354, shl64(v361, (5u64 as u32) % 64)), v342);
																v364 = (words1(v154)[first(&v342) & 7] as u32);
																v365 = (words1(v359)[first(&v342) & 7] as u32);
																v366 = (words1(v363)[first(&v342) & 7] as u32);
																v367 = ib7be6f6affccec88(cx, fp.wrapping_add(25088), v342, v364, v365, v366);
																{ let v = splat(v367 as u32); sta_u32(v358, v342, v); }
																(v346, v347, v348) = (v338, v339, v353);
																break 'b57;
															} else {
																(v346, v347, v348) = (v338, v339, v179);
																break 'b57;
															}
														} else {
															(v346, v347, v348) = (v309, v310, v179);
															break 'b57;
														}
													}
													v349 = bsl_r(v331, splat(1u32 as u32), v346);
													v350 = orr_r(v347, v331);
													(v291, v292, v293, v294) = (v350, v283, v349, v348);
													break 'b38;
												} else {
													(v291, v292, v293, v294) = (v310, v283, v309, v179);
													break 'b38;
												}
											} else {
												(v291, v292, v293, v294) = (v176, v178, v180, v179);
												break 'b38;
											}
										}
										v295 = bic_r(v146, v291);
										v296 = bic_r(v295, v106);
										(v137, v138, v139, v140, v141) = (v296, v292, v293, v291, v294);
										continue 'l17;
									} else {
										v135 = v139;
										break 'b12;
									}
								} else {
									v135 = v139;
									break 'b12;
								}
							}
						}
					}
				}
				if v108 {
					v372 = cne_r(v135, splat(0u32 as u32));
					v373 = and_r(v107, v372);
					v374 = any(&v373);
					if v374 {
						(((v84 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v135))[last(&v373)] as u32));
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

/// `merge_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i281876e4693b8ca9(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v5: R<1>;
	let mut v52: i32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v91: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v111: R<1>;
	let mut v108: u32;
	let mut v109: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: u32;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v134: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v140: u64;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v125: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: u32;
	let mut v184: u32;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: u32;
	let mut v190: u32;
	let mut v191: bool;
	let mut v193: u32;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u32;
	let mut v208: u32;
	v5 = k;
	v52 = 0i32;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(8704);
	v59 = (fp as u64).wrapping_add(57856);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(40960), v5, v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(8704), 176);
	v63 = (l64(v62)[first(&v5) & 7] as u64);
	core::ptr::copy((v63 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v65 = i1589d6829c219f01(cx, fp.wrapping_add(40960), v5, a29);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v69 = i31c96e1c255d59d3(cx, fp.wrapping_add(40960), v5, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v56) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v85 = a29.wrapping_sub(v69);
			v87 = ceq_r(a30, splat(0u32 as u32));
			v88 = and_r(v5, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v91 = a27.wrapping_add(0u64);
					v96 = (((v83.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v97 = (v85 >= v96);
					if v97 {
						v111 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v108 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v109 = (v108 != 0u32);
							if v109 {
								v124 = splat(if v109 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v120 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v122 = bsl_r(v88, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
								v124 = v122;
								break 'b13;
							}
						}
						v125 = bsl_r(v88, v124, splat(if v97 { u32::MAX } else { 0 }));
						v111 = v125;
						break 'b8;
					}
				}
				v112 = v111;
				v113 = bic_r(v88, v112);
				v115 = (words1(bsl_r(v113, splat(0u32 as u32), splat(1u32 as u32)))[first(&v88) & 7] as u32);
				(((v91 as u64)) as *mut u32).write_unaligned(v115);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v102 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v103 = (v102 != 0u32);
		if v103 {
			return ;
		} else {
			v128 = fla((fp as u64).wrapping_add(27904), 216);
			v129 = (fp as u64).wrapping_add(27904);
			v130 = (fp as u64).wrapping_add(60928);
			ied5c6e6c618b82ff(cx, fp.wrapping_add(40960), v5, v58, v73, v76, false, v129.wrapping_sub(v130));
			v134 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v135 = v73.wrapping_add(4u64);
			v136 = (((v135 as u64)) as *const u32).read_unaligned();
			v137 = i3da52405010071fc(cx, fp.wrapping_add(40960), v5, v58, v136);
			v138 = fla((fp as u64).wrapping_add(36864), 64);
			v139 = (fp as u64).wrapping_add(36864);
			v140 = (fp as u64).wrapping_add(44032);
			i4cdf4086ec01e68d(cx, fp.wrapping_add(40960), v5, v137, v134, v139.wrapping_sub(v140));
			v144 = ld_u64(((fp as u64).wrapping_add(36864).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v146 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(24u64)) as *const u8, iota(0), 64);
			v148 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(28u64)) as *const u8, iota(0), 64);
			v150 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(32u64)) as *const u8, iota(0), 64);
			v151 = (((v135 as u64)) as *const u32).read_unaligned();
			v152 = i3da52405010071fc(cx, fp.wrapping_add(40960), v5, v58, v151);
			(v154, v155, v156) = (0u32, 0u32, 0u32);
			'l14: loop {
				'b17: {
					v159 = add_r(splat(v85.wrapping_mul(64u32).wrapping_add(v154) as u32), a30);
					v161 = clt_r(add_r(splat(v154 as u32), a30), splat(64u32 as u32));
					v164 = and_r(v161, clt_r(v159, v134));
					v165 = and_r(v5, v164);
					v166 = bic_r(v5, v164);
					v167 = any(&v165);
					if v167 {
						v174 = lda_u32(add64(v144, cat_w(add_r(v146, mul_r(splat(4u32 as u32), v159)), R([vdupq_n_u32(0); 1]))), v165);
						v177 = v174;
						break 'b17;
					} else {
						v177 = splat(v52 as u32);
						break 'b17;
					}
				}
				'b22: {
					v178 = bsl_r(v166, splat((0i64 as i32) as u32), v177);
					v180 = cne_r(v178, splat((0i64 as i32) as u32));
					v181 = bic_r(v5, v180);
					v183 = i8e40625a592b06d0(cx, fp.wrapping_add(40960), v5, bsl_r(v181, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v184 = v155.wrapping_add(v183);
					v186 = R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v178.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
					v187 = bic_r(v5, v186);
					v189 = i8e40625a592b06d0(cx, fp.wrapping_add(40960), v5, bsl_r(v187, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v190 = v156.wrapping_add(v189);
					v191 = any(&v5);
					if v191 {
						v193 = v154.wrapping_add(a31);
						if v191 {
							if ((v193 < 64u32)) {
								(v154, v155, v156) = (v193, v184, v190);
								continue 'l14;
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
				if v89 {
					v201 = (((fp as u64).wrapping_add(36864).wrapping_add(0u64).wrapping_add(first(&v88) as u64 * 64)) as *const u64).read_unaligned();
					v202 = (((fp as u64).wrapping_add(36864).wrapping_add(28u64).wrapping_add(first(&v88) as u64 * 64)) as *const u32).read_unaligned();
					v203 = 4u32.wrapping_mul(v85);
					(((v201.wrapping_add(((v202.wrapping_add(v203) as u64))) as u64)) as *mut u32).write_unaligned(v184);
					v208 = (((fp as u64).wrapping_add(36864).wrapping_add(32u64).wrapping_add(first(&v88) as u64 * 64)) as *const u32).read_unaligned();
					(((v201.wrapping_add(((v208.wrapping_add(v203) as u64))) as u64)) as *mut u32).write_unaligned(v190);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `consolidate_enckeys_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i281d4bb2a57fd5ad(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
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
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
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
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = i5234a9ce9d396926(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `rr_text`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2838141e67185565(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64) {
	let mut v1: R<1>;
	let mut v7: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v7 = fla((fp as u64).wrapping_add(512), 24);
	zrob((fp as u64).wrapping_add(512), &v1, 24);
	v9 = (((a0 as u64)) as *const u64).read_unaligned();
	stj_u64(v1, splat64(v9 as u64), |j| (((fp as u64).wrapping_add(512)).wrapping_add(j as u64 * 24)) as *mut u8);
	v11 = fla((fp as u64).wrapping_add(520), 24);
	v12 = a0.wrapping_add(8u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = a0.wrapping_add(40u64);
	v15 = (((v12 as u64)) as *const u64).read_unaligned();
	v16 = ifaa9e9f9191dce5e(cx, fp.wrapping_add(2560), v1, v13, v14, v15, a1);
	stj_u32(v1, v16, |j| (((fp as u64).wrapping_add(520)).wrapping_add(j as u64 * 24)) as *mut u8);
	v18 = fla((fp as u64).wrapping_add(524), 24);
	v19 = (((v12 as u64)) as *const u64).read_unaligned();
	v20 = (((v12 as u64)) as *const u64).read_unaligned();
	v21 = i2b41e3984ba6548a(cx, fp.wrapping_add(2560), v1, v19, v14, v20, a1);
	stj_u32(v1, v21, |j| (((fp as u64).wrapping_add(524)).wrapping_add(j as u64 * 24)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(528), 24);
	stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(528)).wrapping_add(j as u64 * 24)) as *mut u8);
	v25 = fla((fp as u64).wrapping_add(1536), 24);
	cpyb((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `wv_cemit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28a1bdd4f14b172d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: bool, a5: R<1>, a6: R<1>, a7: R<1>, a8: u64, a9: u32, a10: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: R<1>;
	let mut v37: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	'b3: {
		v0 = k;
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		if ((!a4)) {
			v24 = ie26a479735c171ba(cx, fp.wrapping_add(12800), v0, a0, a1, a2, a5, a6, a8, a9, a10);
			v37 = v24;
			break 'b3;
		} else {
			'b6: {
				v26 = add_r(a2, splat(8u32 as u32));
				v29 = ldg_u32_o((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v0, v26), 1);
				v30 = sub_r(v29, splat(1u32 as u32));
				v31 = i5009a7f5434c8428(cx, fp.wrapping_add(12800), v0, a0, a1, a2, v30);
				v32 = ceq_r(v31, R([vdupq_n_u32(0); 1]));
				v33 = v32;
				v34 = bic_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v39 = i51703446e5a1ccb5(cx, fp.wrapping_add(12800), v34, a0, v21, a3, a7, a5, v30);
					v40 = i66cf8812ea28942c(cx, fp.wrapping_add(12800), v34, a0, a1, a2, v30);
					v42 = bsl_r(v34, eq64(v39, v40), v32);
					v45 = v42;
					break 'b6;
				} else {
					v45 = v32;
					break 'b6;
				}
			}
			'b9: {
				v46 = v45;
				v47 = and_r(v0, v46);
				v48 = any(&v47);
				if v48 {
					v50 = ie26a479735c171ba(cx, fp.wrapping_add(12800), v47, a0, a1, a2, a5, a6, a8, a9, a10);
					v51 = bsl_r(v47, v50, a10);
					v54 = v51;
					break 'b9;
				} else {
					v54 = a10;
					break 'b9;
				}
			}
			'b12: {
				v55 = iac8d1bdfa7d957ac(cx, fp.wrapping_add(12800), v0, a0, a1, a2);
				v56 = v55;
				v57 = and_r(v0, v56);
				v58 = any(&v57);
				if v58 {
					v61 = ic29fa4b1e276faa0(cx, fp.wrapping_add(12800), v57, a0, a1, a3, 2u32, sub_r(R([vdupq_n_u32(0); 1]), a6));
					v62 = ib4f92f4c6d367b54(cx, fp.wrapping_add(12800), v57, a0, a1, a2, a3, v61, a7, a5);
					v64 = bsl_r(v57, ceq_r(v62, R([vdupq_n_u32(0); 1])), v55);
					v67 = v64;
					break 'b12;
				} else {
					v67 = v55;
					break 'b12;
				}
			}
			v68 = v67;
			v69 = and_r(v0, v68);
			v70 = any(&v69);
			if v70 {
				v72 = orr_r(a5, splat(1073741824u32 as u32));
				v74 = ie26a479735c171ba(cx, fp.wrapping_add(12800), v69, a0, a1, a2, v72, sub_r(R([vdupq_n_u32(0); 1]), a6), a8, a9, v54);
				v75 = bsl_r(v69, v74, v54);
				v37 = v75;
				break 'b3;
			} else {
				v37 = v54;
				break 'b3;
			}
		}
	}
	return v37;
}

/// `ch_pv_empty`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28b0b76ae4fa3fda(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	'b5: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = i3765401ca77e9107(cx, fp.wrapping_add(10240), v0, a0, a1, a2, a3);
			v26 = cne_r(v25, splat(4294967295u32 as u32));
			v27 = v26;
			v28 = and_r(v0, v27);
			v29 = any(&v28);
			if v29 {
				'b8: {
					v37 = add64(a1, cat_w(add_r(v25, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
					v38 = lda_u32(v37, v28);
					v39 = ceq_r(v38, splat(1u32 as u32));
					v40 = v39;
					v41 = bic_r(v28, v40);
					v42 = any(&v41);
					if v42 {
						v45 = lda_u32(v37, v41);
						v47 = bsl_r(v41, ceq_r(v45, splat(2u32 as u32)), v39);
						v50 = v47;
						break 'b8;
					} else {
						v50 = v39;
						break 'b8;
					}
				}
				v51 = bsl_r(v28, v50, v26);
				v33 = v51;
				break 'b5;
			} else {
				v33 = v26;
				break 'b5;
			}
		} else {
			v31 = i8f00b031ffbad15a(cx, fp.wrapping_add(0), v0, v9, v13, v18, a3);
			v33 = v31;
			break 'b5;
		}
	}
	return v33;
}

/// `merge_segments`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28e3d3e417e3792a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i21b7475e569020d2(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_f17_side`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29128facd1e65433(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v20: u32;
	let mut v21: u64;
	let mut v24: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: bool;
	let mut v46: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: u32;
	let mut v48: u64;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v68: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v89: u32;
	let mut v83: u32;
	let mut v85: u64;
	let mut v94: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v106: u32;
	let mut v107: u64;
	let mut v99: bool;
	let mut v113: u64;
	let mut v114: u32;
	'b6: {
		'b5: {
			v1 = k;
			v20 = (((a1.wrapping_add((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v21 = (v20 as u64);
			v24 = v21.wrapping_add(8u64.wrapping_mul(((a3 as u64))));
			v29 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v30 = (v29 as u64);
			v31 = (v30 != 0u64);
			if v31 {
				if ((v24.wrapping_add(8u64) > v30)) {
					v46 = 0u32;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		'b11: {
			v39 = (v24 as u32);
			v40 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(4608), v1, a0, v39, 0u32, 4u32);
			v41 = (v40 as u32);
			v42 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(4608), v1, a0, v39, 4u32, 4u32);
			v43 = (v42 as u32);
			v44 = a4.checked_div(1024u32).unwrap_or(0);
			if v31 {
				v48 = (v41 as u64);
				if ((v48.wrapping_add(4u64.wrapping_mul(((v44 as u64)))).wrapping_add(8u64) > v30)) {
					v46 = 0u32;
					break 'b6;
				} else {
					break 'b11;
				}
			} else {
				break 'b11;
			}
		}
		v58 = 4u32.wrapping_mul(v44);
		v59 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(4608), v1, a0, v41, v58, 4u32);
		v60 = (v59 as u32);
		v62 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(4608), v1, a0, v41, v58.wrapping_add(4u32), 4u32);
		v63 = (v62 as u32);
		if ((v60 >= v63)) {
			v46 = 0u32;
			break 'b6;
		} else {
			'b18: {
				if v31 {
					v68 = (v43 as u64);
					if ((v68.wrapping_add(8u64.wrapping_mul(((v63 as u64)))) > v30)) {
						v46 = 0u32;
						break 'b6;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			}
			'b22: {
				if ((v60 < v63)) {
					(v79, v80) = (v60, v63);
					'l21: loop {
						'b27: {
							v83 = v79.wrapping_add(v80.wrapping_sub(v79).wrapping_shr(1u32 as u32));
							v85 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(4608), v1, a0, v43, 8u32.wrapping_mul(v83), 4u32);
							if ((((v85 as u32)) < a4)) {
								v94 = v83.wrapping_add(1u32);
								(v97, v98) = (v94, v80);
								break 'b27;
							} else {
								(v97, v98) = (v79, v83);
								break 'b27;
							}
						}
						v99 = any(&v1);
						if v99 {
							if ((v97 < v98)) {
								(v79, v80) = (v97, v98);
								continue 'l21;
							} else {
								v89 = v97;
								break 'b22;
							}
						} else {
							v89 = v97;
							break 'b22;
						}
					}
				} else {
					v89 = v60;
					break 'b22;
				}
			}
			if ((v89 < v63)) {
				v106 = 8u32.wrapping_mul(v89);
				v107 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(4608), v1, a0, v43, v106, 4u32);
				if ((((v107 as u32)) == a4)) {
					v113 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(4608), v1, a0, v43, v106.wrapping_add(4u32), 4u32);
					v114 = (v113 as u32);
					v46 = v114;
					break 'b6;
				} else {
					v46 = 0u32;
					break 'b6;
				}
			} else {
				v46 = 0u32;
				break 'b6;
			}
		}
	}
	return v46;
}

/// `wv_holds_key`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i293374c3b903386d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: u32, a6: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v15: u32;
	let mut v20: i64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v80: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v83: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v95: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v121: u32;
	let mut v122: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v123: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v125: R<1>;
	let mut v141: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v147: R<2>;
	let mut v158: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v155: u32;
	'b5: {
		v4 = k;
		v15 = 0u32;
		v20 = 0i64;
		v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v26 = ceq_r(a4, splat(4294967295u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = add_r(a2, splat(8u32 as u32));
				v34 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v28, v31), 1);
				v35 = sub_r(v34, splat(1u32 as u32));
				v36 = fla((fp as u64).wrapping_add(11264), 384);
				v37 = fla((fp as u64).wrapping_add(23552), 384);
				v38 = (fp as u64).wrapping_add(23552);
				v39 = (fp as u64).wrapping_add(55808);
				if11508a1931ee4d0(cx, fp.wrapping_add(37376), v28, a0, a4, v38.wrapping_sub(v39));
				cpyb((fp as u64).wrapping_add(11264), (fp as u64).wrapping_add(23552), &v28, 384);
				v43 = fla((fp as u64).wrapping_add(11568), 384);
				v45 = clt_r(v35, splat(2u32 as u32));
				v46 = bic_r(v28, v45);
				stj_u32(v28, bsl_r(v46, splat(2u32 as u32), v35), |j| (((fp as u64).wrapping_add(11568)).wrapping_add(j as u64 * 384)) as *mut u8);
				v49 = fla((fp as u64).wrapping_add(11544), 384);
				v50 = i1fbf4fccf61dfe87(cx, fp.wrapping_add(37376), v28, v24, a3, 0u32);
				v51 = cat_w(v50, R([vdupq_n_u32(0); 1]));
				v53 = cgt_r(v35, splat(1u32 as u32));
				v54 = and_r(v28, v53);
				v55 = bic_r(v28, v53);
				v56 = any(&v54);
				if v56 {
					v61 = i1fbf4fccf61dfe87(cx, fp.wrapping_add(37376), v54, v24, a3, 1u32);
					v64 = v61;
					break 'b6;
				} else {
					v64 = splat(v15 as u32);
					break 'b6;
				}
			}
			'b11: {
				stj_u64(v28, orr_r(v51, shl64(cat_w(bsl_r(v55, splat(0u32 as u32), v64), R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 384)) as *mut u8);
				v70 = fla((fp as u64).wrapping_add(11528), 384);
				v72 = cgt_r(v35, splat(0u32 as u32));
				v73 = and_r(v28, v72);
				v74 = bic_r(v28, v72);
				v75 = any(&v73);
				if v75 {
					if ((a6 == 4294967295u32)) {
						v85 = i836b3bacda05bdf1(cx, fp.wrapping_add(49152), v73, a0, a1, a2, 0u32);
						v80 = v85;
						break 'b11;
					} else {
						v87 = i4970816cd86cdea3(cx, fp.wrapping_add(49152), v73, a0, v24, a3, a5, a6, 0u32);
						v80 = v87;
						break 'b11;
					}
				} else {
					v80 = splat64(v20 as u64);
					break 'b11;
				}
			}
			'b16: {
				stj_u64(v28, bsl_w(v74, splat64((0i64 as i64) as u64), v80), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 384)) as *mut u8);
				v83 = fla((fp as u64).wrapping_add(11536), 384);
				if v56 {
					if ((a6 == 4294967295u32)) {
						v97 = i836b3bacda05bdf1(cx, fp.wrapping_add(49152), v54, a0, a1, a2, 1u32);
						v92 = v97;
						break 'b16;
					} else {
						v99 = i4970816cd86cdea3(cx, fp.wrapping_add(49152), v54, a0, v24, a3, a5, a6, 1u32);
						v92 = v99;
						break 'b16;
					}
				} else {
					v92 = splat64(v20 as u64);
					break 'b16;
				}
			}
			stj_u64(v28, bsl_w(v55, splat64((0i64 as i64) as u64), v92), |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 384)) as *mut u8);
			v95 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(37376), v28, v36);
			(v101, v102, v103, v104) = (v28, v95, v27, splat(if false { u32::MAX } else { 0 }));
			'l17: loop {
				'b22: {
					v105 = any(&v101);
					if v105 {
						v113 = cne_r(v102, splat(4294967295u32 as u32));
						v114 = and_r(v101, v113);
						v115 = any(&v114);
						if v115 {
							(v120, v121, v122) = (v114, 2u32, splat(if true { u32::MAX } else { 0 }));
							'l23: loop {
								'b28: {
									v123 = any(&v120);
									if v123 {
										v136 = and_r(clt_r(splat(v121 as u32), v35), v122);
										v137 = and_r(v120, v136);
										v138 = any(&v137);
										if v138 {
											'b33: {
												v141 = i51703446e5a1ccb5(cx, fp.wrapping_add(37376), v137, a0, v24, a3, a4, v102, splat(v121 as u32));
												if ((a6 == 4294967295u32)) {
													v145 = i836b3bacda05bdf1(cx, fp.wrapping_add(49152), v137, a0, a1, a2, v121);
													v149 = v145;
													break 'b33;
												} else {
													v147 = i4970816cd86cdea3(cx, fp.wrapping_add(49152), v137, a0, v24, a3, a5, a6, v121);
													v149 = v147;
													break 'b33;
												}
											}
											v151 = bsl_r(v137, eq64(v141, v149), v122);
											v152 = bic_r(v137, v103);
											v153 = any(&v152);
											if v153 {
												v155 = v121.wrapping_add(1u32);
												(v120, v121, v122) = (v152, v155, v151);
												continue 'l23;
											} else {
												v125 = v151;
												break 'b28;
											}
										} else {
											v125 = v122;
											break 'b28;
										}
									} else {
										v125 = v122;
										break 'b28;
									}
								}
								v126 = bic_r(v114, v103);
								v127 = v125;
								v128 = and_r(v126, v127);
								v129 = bsl_r(v128, splat(if true { u32::MAX } else { 0 }), v104);
								v130 = orr_r(v103, v128);
								v131 = bic_r(v114, v130);
								v132 = any(&v131);
								if v132 {
									v158 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(37376), v131, v36);
									(v101, v102, v103, v104) = (v131, v158, v130, v129);
									continue 'l17;
								} else {
									(v107, v108) = (v130, v129);
									break 'b22;
								}
							}
						} else {
							(v107, v108) = (v103, v104);
							break 'b22;
						}
					} else {
						(v107, v108) = (v103, v104);
						break 'b22;
					}
				}
				v109 = bic_r(v28, v107);
				v110 = bsl_r(v109, splat(if false { u32::MAX } else { 0 }), v108);
				v59 = v110;
				break 'b5;
			}
		} else {
			v59 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v59;
}

/// `wv_ezero`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29940b8a87e8beef(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	'b5: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64_o(add64(a0, splat64(176u64 as u64)), v1);
			v19 = lda_u32_o(add64(v15, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v20 = sub_r(v19, splat(1u32 as u32));
			v21 = id76b2dcb410319af(cx, fp.wrapping_add(10752), v1, a0, a1, a2, v20);
			v22 = ceq_r(v21, R([vdupq_n_u32(0); 1]));
			v23 = v22;
			v24 = bic_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v31 = i3a26cfce9c0d89dd(cx, fp.wrapping_add(10752), v24, a0, a1, a2, v20);
				v33 = bsl_r(v24, eq64(v31, splat64((0i64 as i64) as u64)), v22);
				v29 = v33;
				break 'b5;
			} else {
				v29 = v22;
				break 'b5;
			}
		} else {
			v27 = iac8d1bdfa7d957ac(cx, fp.wrapping_add(0), v1, v8, a1, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `sw_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29caa0197e285564(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) {
	let mut v7: R<1>;
	let mut v53: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v92: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v100: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v108: u32;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: bool;
	let mut v116: u32;
	let mut v119: u32;
	let mut v126: u32;
	let mut v124: u32;
	let mut v129: u32;
	let mut v135: u32;
	let mut v131: u32;
	let mut v133: u32;
	let mut v140: u32;
	let mut v145: u32;
	let mut v150: u32;
	let mut v154: u32;
	let mut v155: u32;
	let mut v160: u32;
	let mut v165: u32;
	let mut v166: u32;
	let mut v170: u32;
	let mut v171: R<2>;
	let mut v172: R<2>;
	'b3: {
		v7 = k;
		v53 = (((a1.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a1.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v56 = (fp as u64).wrapping_add(11520);
		v57 = (fp as u64).wrapping_add(27136);
		i8be99e67e4606fc5(cx, fp.wrapping_add(17408), v7, a1, v56.wrapping_sub(v57));
		v60 = fla((fp as u64).wrapping_add(11520), 20);
		v61 = (l64(v60)[first(&v7) & 7] as u64);
		core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 20);
		v64 = (((v56.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v56.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v56.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v70 = v64.wrapping_add(v66).wrapping_mul(a2);
		v71 = (!63u32);
		v73 = ((383u32 & v71)).wrapping_add(4194304u32);
		v76 = v53.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
		v80 = (v73.wrapping_add(8u32.wrapping_mul(v53)).wrapping_add(63u32) & v71);
		v85 = (v80.wrapping_add(8u32.wrapping_mul(v76.wrapping_add(1u32))).wrapping_add(63u32) & v71);
		v92 = (v85.wrapping_add(16u32.wrapping_mul(24u32.wrapping_mul(v53.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32)))).wrapping_add(63u32) & v71);
		v96 = (v92.wrapping_add(8u32.wrapping_mul(v70)).wrapping_add(63u32) & v71);
		v97 = 4u32.wrapping_mul(v70);
		v100 = (v96.wrapping_add(v97).wrapping_add(63u32) & v71);
		v103 = (v100.wrapping_add(v97).wrapping_add(63u32) & v71);
		v105 = (((v55.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v107 = (((v55.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v108 = a2.wrapping_add(128u32);
		v110 = v108.wrapping_sub(1u32).checked_div(128u32).unwrap_or(0);
		v111 = v108.checked_div(128u32).unwrap_or(0);
		v112 = (v107 == 2u32);
		if v112 {
			v116 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
			v119 = v116;
			break 'b3;
		} else {
			v119 = 1u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v107 == 0u32)) {
			v126 = 0u32;
			break 'b6;
		} else {
			v124 = v105.wrapping_add(2u32.wrapping_mul(v66));
			v126 = v124;
			break 'b6;
		}
	}
	'b9: {
		if v112 {
			v129 = 2u32.wrapping_mul(v105).wrapping_mul(v119);
			v135 = v129;
			break 'b9;
		} else {
			v131 = 4u32.wrapping_mul(v105);
			v133 = v131.wrapping_add(6u32.wrapping_mul(v68));
			v135 = v133;
			break 'b9;
		}
	}
	v140 = (v103.wrapping_add(384u32.wrapping_mul(v126).wrapping_mul(v110)).wrapping_add(63u32) & v71);
	v145 = (v140.wrapping_add(768u32.wrapping_mul(v126).wrapping_mul(v119)).wrapping_add(63u32) & v71);
	v150 = (v145.wrapping_add(128u32.wrapping_mul(v68).wrapping_mul(v111)).wrapping_add(63u32) & v71);
	v154 = (v150.wrapping_add(256u32.wrapping_mul(v68)).wrapping_add(63u32) & v71);
	v155 = 4u32.wrapping_mul(v66);
	v160 = (v154.wrapping_add(v155.wrapping_mul(a2.wrapping_add(1u32))).wrapping_add(63u32) & v71);
	v165 = (v160.wrapping_add(8u32.wrapping_mul(v66).wrapping_mul(a2)).wrapping_add(63u32) & v71);
	v166 = v165.wrapping_add(64u32);
	v170 = (v166.wrapping_add(32u32.wrapping_mul(v135)).wrapping_add(63u32) & v71);
	v171 = fla((fp as u64).wrapping_add(13824), 104);
	v172 = add64(splat64(a3 as u64), v171);
	stj_u64(v7, splat64(a0 as u64), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v73 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v80 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v85 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v92 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v96 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v100 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v170 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v103 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(36u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v140 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v145 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v150 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v154 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v160 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v165 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(a2 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v105 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(68u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v107 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v68 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(76u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v66 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(80u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v64 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(84u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v110 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(88u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v111 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(92u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v119 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(96u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v126 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(100u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	return ;
}

/// `house_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a13220ed931abee(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	iff6dda71071e793c(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_map_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a284df51f2bf10d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v58, v64);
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
			if v59 {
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
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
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
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = i3da52405010071fc(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `house_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a2bef23c484430a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v7: R<1>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u32;
	let mut v130: u32;
	let mut v136: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v236: u64;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v175: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v178: u32;
	let mut v179: u64;
	let mut v192: u32;
	let mut v195: u32;
	let mut v200: u32;
	let mut v202: R<1>;
	let mut v203: u32;
	let mut v205: R<1>;
	let mut v207: R<2>;
	let mut v209: u64;
	let mut v238: u64;
	let mut v211: R<1>;
	let mut v213: u32;
	let mut v220: u32;
	let mut v228: u32;
	v7 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(40448);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(23552), v7, v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(7936), 176);
	v71 = (l64(v70)[first(&v7) & 7] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = i1589d6829c219f01(cx, fp.wrapping_add(23552), v7, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = i31c96e1c255d59d3(cx, fp.wrapping_add(23552), v7, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v64) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v107 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v112 = (((v91.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v107, splat(v112 as u32));
			v115 = and_r(v7, v114);
			v116 = bic_r(v7, v115);
			v117 = any(&v116);
			if v117 {
				'b12: {
					v119 = (fp as u64).wrapping_add(23808);
					core::ptr::copy((v66 as u64) as *const u8, (v119 as u64) as *mut u8, 176);
					v122 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v123 = i3da52405010071fc(cx, fp.wrapping_add(30208), v116, v119, v122);
					v124 = (((v84 as u64)) as *const u64).read_unaligned();
					v126 = v123.wrapping_add(((v124 as u64)));
					v128 = (((v126.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
					v130 = (((v126.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
					if ((v128 < v130)) {
						v136 = v128;
						break 'b12;
					} else {
						v136 = v130;
						break 'b12;
					}
				}
				v138 = cge_r(v107, splat(v136 as u32));
				v139 = and_r(v116, v138);
				v140 = orr_r(v115, v139);
				v141 = bic_r(v116, v140);
				v142 = any(&v141);
				if v142 {
					v144 = i15b604dd42a5bc1a(cx, fp.wrapping_add(23552), v141, v126, v107, 0u32);
					v146 = i6c2029adf23c09f0(cx, fp.wrapping_add(23552), v141, v66, (lo::<1, 2>(v144)));
					v147 = i15b604dd42a5bc1a(cx, fp.wrapping_add(23552), v141, v126, v107, 1u32);
					v148 = lo::<1, 2>(v147);
					v149 = i15b604dd42a5bc1a(cx, fp.wrapping_add(23552), v141, v126, v107, 2u32);
					v150 = lo::<1, 2>(v149);
					v151 = fla((fp as u64).wrapping_add(20992), 4);
					v236 = (fp as u64).wrapping_add(20992);
					zrow((fp as u64).wrapping_add(20992), &v141, 32);
					{ let v = splat(1779033703u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v141, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v154 = fla((fp as u64).wrapping_add(21120), 4);
					{ let v = splat(3144134277u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21120)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v141, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21120)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v156 = fla((fp as u64).wrapping_add(21248), 4);
					{ let v = splat(1013904242u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v141, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v158 = fla((fp as u64).wrapping_add(21376), 4);
					{ let v = splat(2773480762u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21376)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v141, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21376)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v160 = fla((fp as u64).wrapping_add(21504), 4);
					{ let v = splat(1359893119u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v141, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v162 = fla((fp as u64).wrapping_add(21632), 4);
					{ let v = splat(2600822924u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21632)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v141, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21632)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v164 = fla((fp as u64).wrapping_add(21760), 4);
					{ let v = splat(528734635u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v141, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v166 = fla((fp as u64).wrapping_add(21888), 4);
					{ let v = splat(1541459225u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21888)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v141, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21888)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v170 = R([{ let r = 0usize; vshlq_u32(add_r(add_r(v150, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6)) }]);
					(v173, v174) = (v141, 0u32);
					'l15: loop {
						'b20: {
							v175 = any(&v173);
							if v175 {
								v182 = clt_r(splat(v174 as u32), v170);
								v183 = and_r(v173, v182);
								v184 = any(&v183);
								if v184 {
									ic69cb21c1ff7449b(cx, fp.wrapping_add(23552), v183, v236, v146, v148, v150, v174);
									v188 = bic_r(v183, v140);
									v189 = any(&v188);
									if v189 {
										v192 = v174.wrapping_add(1u32);
										(v173, v174) = (v188, v192);
										continue 'l15;
									} else {
										break 'b20;
									}
								} else {
									break 'b20;
								}
							} else {
								break 'b20;
							}
						}
						v178 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v179 = i3da52405010071fc(cx, fp.wrapping_add(23552), v141, v66, v178);
						if v142 {
							v195 = 0u32;
							'l25: loop {
								'b29: {
									if v142 {
										v200 = 0u32;
										'l28: loop {
											v202 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v107));
											v203 = 4u32.wrapping_mul(v195);
											v205 = add_r(add_r(v202, splat(v203 as u32)), splat(v200 as u32));
											v207 = add64(splat64(v179 as u64), cat_w(v205, R([vdupq_n_u32(0); 1])));
											v209 = ((v195 as u64)).wrapping_mul(4u64);
											v238 = v209.wrapping_shl(5u64 as u32);
											v211 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(20992).wrapping_add((v238 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
											v213 = 24u32.wrapping_sub(8u32.wrapping_mul(v200));
											{ let i = words1(v205); stj_u8(v141, and_r(R([{ let r = 0usize; vshlq_u32(v211.0[r], vdupq_n_s32(-(((v213 as u32) % 32) as i32))) }]), splat(0xff)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v142 {
												v220 = v200.wrapping_add(1u32);
												if v142 {
													if ((v220 < 4u32)) {
														v200 = v220;
														continue 'l28;
													} else {
														break 'b29;
													}
												} else {
													break 'b29;
												}
											} else {
												break 'b29;
											}
										}
									} else {
										break 'b29;
									}
								}
								if v142 {
									v228 = v195.wrapping_add(1u32);
									if v142 {
										if ((v228 < 8u32)) {
											v195 = v228;
											continue 'l25;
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
}

/// `enc_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a2cf3681e63f4b9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v106: R<1>;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v120: R<1>;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		i5536264b9f0b3d95(cx, fp.wrapping_add(8704), v2, a0, v88, splat(0u32 as u32), 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		i5536264b9f0b3d95(cx, fp.wrapping_add(8704), v2, a0, v90, splat(0u32 as u32), 0u32, 8u32);
		if ((v33 == 0u32)) {
			v106 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = i9454ca8058c30ca2(cx, fp.wrapping_add(8704), v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			v101 = ceq_r(v99, splat(4294967295u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				i5536264b9f0b3d95(cx, fp.wrapping_add(8704), v103, a0, v88, v99, v95, 8u32);
				i93b53796f203b5e1(cx, fp.wrapping_add(8704), v103, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v113 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v106 = v113;
					break 'b3;
				} else {
					if v104 {
						i5536264b9f0b3d95(cx, fp.wrapping_add(8704), v103, a0, v90, add_r(v99, splat(8u32.wrapping_mul(v95) as u32)), v96, 8u32);
						i93b53796f203b5e1(cx, fp.wrapping_add(8704), v103, a1, a2, v96, 1u32, a4, a5, a6, a7);
						v120 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b3;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b3;
					}
				}
			} else {
				v106 = splat(if false { u32::MAX } else { 0 });
				break 'b3;
			}
		}
	}
	return v106;
}

