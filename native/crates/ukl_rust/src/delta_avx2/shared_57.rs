//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `anti_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia97e5fb59e995292(cx: Cx) {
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
	ic226b5b92a9fbe20(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_sort_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia99837d1970a0348(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	let mut v34: u32;
	let mut v36: bool;
	v3 = k;
	v12 = (fp as u64).wrapping_add(7424);
	v13 = (fp as u64).wrapping_add(46592);
	ic1330ad1bec6ca81(cx, fp.wrapping_add(26624), v3, a0, a1, a2, true, v12.wrapping_sub(v13));
	v17 = (((v12.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v19 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v20 = a1.wrapping_add(4u64);
	v21 = (((v20 as u64)) as *const u32).read_unaligned();
	v22 = i3da52405010071fc(cx, fp.wrapping_add(26624), v3, a0, v21);
	v23 = (fp as u64).wrapping_add(21248);
	v24 = (fp as u64).wrapping_add(29696);
	i7e58f0dc5a9ddae0(cx, fp.wrapping_add(26624), v3, v22, v19, v23.wrapping_sub(v24));
	v27 = (((v20 as u64)) as *const u32).read_unaligned();
	v28 = i3da52405010071fc(cx, fp.wrapping_add(26624), v3, a0, v27);
	v29 = i96348c3230af5f4b(cx, fp.wrapping_add(26624), v3, v12, v23, a5);
	v31 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v32 = i3da52405010071fc(cx, fp.wrapping_add(26624), v3, a0, v31);
	v34 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v36 = i67161d2263f8d011(cx, fp.wrapping_add(26624), v3, v17, v32, v34, v28.wrapping_add(432u64));
	return v29;
}

/// `ic_data`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9a5453c250ede59(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i7250e5a171c370d9(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `anti_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9bfdc3a54fe401d(cx: Cx) {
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
	ic30cc225ff48ff89(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_gfind`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9c3b931e0fda8f9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32, a13: u32) -> u32 {
	let mut v1: R<1>;
	let mut v18: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: u32;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v32: u32;
	let mut v35: u32;
	let mut v40: R<1>;
	let mut v45: R<1>;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v48: bool;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	'b4: {
		v1 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v22 = (((a7.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v23 = v22.wrapping_sub(1u32);
		v24 = iab955cf99712189c(cx, fp.wrapping_add(12288), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, a11);
		v25 = (v24 & v23);
		if ((0u32 <= v23)) {
			(v28, v29, v30, v31) = (v25, v18, 0u32, v20);
			'l3: loop {
				'b7: {
					v32 = i68f4b0d507fe160d(cx, fp.wrapping_add(12288), v1, a7, v28, 0u32);
					v35 = (((a7.wrapping_add(((v32 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 == 0u32)) {
						v45 = orr_r(v29, v1);
						(v50, v51, v52) = (v45, v28, 4294967295u32);
						break 'b7;
					} else {
						v48 = i01052b9ae0651a1a(cx, fp.wrapping_add(12288), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, a11, v35.wrapping_sub(1u32), a12, a13);
						if v48 {
							v56 = orr_r(v29, v1);
							(v50, v51, v52) = (v56, v28, v28);
							break 'b7;
						} else {
							v59 = (v28.wrapping_add(1u32) & v23);
							(v50, v51, v52) = (v29, v59, v31);
							break 'b7;
						}
					}
				}
				v53 = bic_r(v1, v50);
				v54 = any(&v53);
				if v54 {
					v61 = v30.wrapping_add(1u32);
					if v54 {
						if ((v61 <= v23)) {
							(v28, v29, v30, v31) = (v51, v50, v61, v52);
							continue 'l3;
						} else {
							(v38, v39) = (v50, v52);
							break 'b4;
						}
					} else {
						(v38, v39) = (v50, v52);
						break 'b4;
					}
				} else {
					(v38, v39) = (v50, v52);
					break 'b4;
				}
			}
		} else {
			(v38, v39) = (v18, v20);
			break 'b4;
		}
	}
	v40 = bic_r(v1, v38);
	return (if any(&v40) { 4294967295u32 } else { v39 });
}

/// `consolidate_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9de16178ce40374(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v69: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v125: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v127: R<1>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<1>;
	let mut v143: u64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v150: u64;
	let mut v154: u32;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u64;
	let mut v165: u32;
	let mut v166: R<1>;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u32;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: u32;
	let mut v179: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v7, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7680), 176);
	v58 = (l64(v57)[first(&v7) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v61 = cne_r(a27, splat(0u32 as u32));
	v62 = and_r(v7, v61);
	v63 = bic_r(v7, v62);
	v64 = any(&v63);
	if v64 {
		'b7: {
			if ((v46 == 0u32)) {
				v69 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
				v71 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v63, v69);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v64 {
				if ((0u32 < v48)) {
					(v84, v85, v86) = (0u32, splat(v45 as u32), splat(v45 as u32));
					'l13: loop {
						'b18: {
							v92 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v93 = a4.wrapping_add(v92);
							v94 = a5.wrapping_add(v92);
							v99 = (((v93.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v100 = (v99 != 0u32);
							if v100 {
								'b19: {
									v110 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v111 = (v110 != 0u32);
									if v111 {
										v125 = splat(if v111 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v121 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v123 = bsl_r(v63, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v111 { u32::MAX } else { 0 }));
										v125 = v123;
										break 'b19;
									}
								}
								v127 = bsl_r(v63, ceq_r(v125, R([vdupq_n_u32(0); 1])), splat(if v100 { u32::MAX } else { 0 }));
								v114 = v127;
								break 'b18;
							} else {
								v114 = splat(if v100 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v115 = v114;
							v116 = and_r(v63, v115);
							v117 = any(&v116);
							if v117 {
								v132 = v93.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v138 = bic_r(v63, v115);
							if v117 {
								v143 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v146 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v147 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v147 as u64) as *mut u8, 176);
								v149 = (fp as u64).wrapping_add(34816);
								v150 = (fp as u64).wrapping_add(66560);
								ic1330ad1bec6ca81(cx, fp.wrapping_add(46592), v116, v147, v143, v146, true, v149.wrapping_sub(v150));
								v154 = (((v149.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
								v155 = bsl_r(v116, splat(v154 as u32), v85);
								v156 = v143.wrapping_add(4u64);
								v157 = (((v156 as u64)) as *const u32).read_unaligned();
								v158 = i3da52405010071fc(cx, fp.wrapping_add(46592), v116, v147, v157);
								v159 = v154;
								v160 = (fp as u64).wrapping_add(43776);
								v161 = (fp as u64).wrapping_add(49664);
								i7e58f0dc5a9ddae0(cx, fp.wrapping_add(46592), v116, v158, v159, v160.wrapping_sub(v161));
								v165 = (((v160.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v166 = bsl_r(v116, splat(v165 as u32), v86);
								v167 = (((v156 as u64)) as *const u32).read_unaligned();
								v168 = i3da52405010071fc(cx, fp.wrapping_add(46592), v116, v147, v167);
								v169 = v165;
								(v172, v173, v174) = (v169, v155, v166);
								break 'b25;
							} else {
								(v172, v173, v174) = (v45, v85, v86);
								break 'b25;
							}
						}
						v176 = (words1(bsl_r(v138, splat(0u32 as u32), splat(v172 as u32)))[first(&v63) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v63, v93, v176);
						if v64 {
							v179 = v84.wrapping_add(1u32);
							if v64 {
								if ((v179 < v48)) {
									(v84, v85, v86) = (v179, v173, v174);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v63);
		return ;
	} else {
		return ;
	}
}

/// `own_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9e484bd86d2cbdb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v3: R<1>;
	let mut v20: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v35: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	'b3: {
		v3 = k;
		v20 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v26 = a1.wrapping_add(((((623u32 & ((!63u32)))) as u64)));
		v28 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v29 = (v28 as u32);
		v30 = (fp as u64).wrapping_add(15104);
		v31 = (fp as u64).wrapping_add(28672);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(25600), v3, a1, v20, v30.wrapping_sub(v31));
		v35 = (((v30.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v37 = (((v22.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v42 = 1u32;
			break 'b3;
		} else {
			v42 = 0u32;
			break 'b3;
		}
	}
	v43 = (fp as u64).wrapping_add(7168);
	v44 = v43.wrapping_add(32u64);
	core::ptr::copy((a0 as u64) as *const u8, (v44 as u64) as *mut u8, 216);
	v46 = (fp as u64).wrapping_add(17408);
	v47 = a2.wrapping_add(v46);
	v48 = v47.wrapping_add(32u64);
	core::ptr::copy((a0 as u64) as *const u8, (v48 as u64) as *mut u8, 216);
	(((v47.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v47.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v26);
	(((v47.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v29);
	(((v47.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v35);
	(((v47.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v42);
	return ;
}

/// `src_cmp`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9fd2a26a2119b17(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v10: i32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v27: R<1>;
	let mut v57: u32;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v10 = 0i32;
	v14 = add64(a0, splat64(184u64 as u64));
	v15 = lda_u64(v14, v1);
	v17 = lda_u32_o(add64(v15, splat64(0u64 as u64)), v1);
	(v19, v20, v21, v22) = (v1, 0u32, splat(v10 as u32), v6);
	'l1: loop {
		'b6: {
			v23 = any(&v19);
			if v23 {
				v31 = clt_r(splat(v20 as u32), v17);
				v32 = and_r(v19, v31);
				v33 = any(&v32);
				if v33 {
					v36 = lda_u64(v14, v32);
					v40 = lda_u8(add64(v36, splat64(((48u32.wrapping_add(v20) as u64)) as u64)), v32);
					v41 = v40;
					v42 = ifca807dd15447cd6(cx, fp.wrapping_add(9216), v32, a0, a1, v41);
					v43 = ifca807dd15447cd6(cx, fp.wrapping_add(9216), v32, a0, a2, v41);
					v45 = ne64(v42, v43);
					v46 = and_r(v32, v45);
					v48 = lt64s(v42, v43);
					v49 = bic_r(v46, v48);
					v51 = bsl_r(v46, bsl_r(v49, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v21);
					v52 = orr_r(v22, v46);
					v53 = bic_r(v32, v52);
					v54 = any(&v53);
					if v54 {
						v57 = v20.wrapping_add(1u32);
						(v19, v20, v21, v22) = (v53, v57, v51, v52);
						continue 'l1;
					} else {
						(v25, v26) = (v52, v51);
						break 'b6;
					}
				} else {
					(v25, v26) = (v22, v21);
					break 'b6;
				}
			} else {
				(v25, v26) = (v22, v21);
				break 'b6;
			}
		}
		v27 = bic_r(v1, v25);
		return bsl_r(v27, splat((0i64 as i32) as u32), v26);
	}
}

/// `phase_pscan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaabbb0e780d88b5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: u32, a4: u64, a5: u64) {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v26: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v113: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v58: R<1>;
	let mut v59: u64;
	let mut v60: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v102: u32;
	v3 = k;
	v13 = 0u32;
	v17 = lda_u64(a0, v3);
	v19 = lda_u32_o(add64(v17, splat64(0u64 as u64)), v3);
	(v21, v22, v23) = (v3, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v34 = clt_r(splat(v22 as u32), v19);
				v35 = and_r(v21, v34);
				v36 = any(&v35);
				if v36 {
					'b11: {
						v39 = add_r(splat(v22 as u32), a2);
						v41 = clt_r(v39, v19);
						v42 = and_r(v35, v41);
						v43 = bic_r(v35, v41);
						v44 = any(&v42);
						if v44 {
							v47 = lda_u64(a0, v42);
							v49 = lda_u32(add64(a0, splat64(52u64 as u64)), v42);
							v54 = lda_u32(add64(v47, cat_w(add_r(v49, mul_r(splat(4u32 as u32), v39)), R([vdupq_n_u32(0); 1]))), v42);
							v57 = v54;
							break 'b11;
						} else {
							v57 = splat(v13 as u32);
							break 'b11;
						}
					}
					'b16: {
						v58 = bsl_r(v43, splat(0u32 as u32), v57);
						v59 = (fp as u64).wrapping_add(4608);
						v60 = (fp as u64).wrapping_add(8704);
						icabe9f72f5ce9c33(cx, fp.wrapping_add(5632), v35, v58, a2, a3, a4, v59.wrapping_sub(v60));
						if v44 {
							'b17: {
								v65 = cne_r(v58, splat(0u32 as u32));
								v66 = and_r(v42, v65);
								v67 = any(&v66);
								if v67 {
									v75 = lda_u64(a0, v66);
									v77 = lda_u32(add64(a0, splat64(56u64 as u64)), v66);
									v78 = fla((fp as u64).wrapping_add(4608), 8);
									v79 = ld_u32(((fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
									sta_u32(add64(v75, cat_w(add_r(v77, mul_r(splat(4u32 as u32), add_r(v23, v79))), R([vdupq_n_u32(0); 1]))), v66, v39);
									break 'b17;
								} else {
									break 'b17;
								}
							}
							v88 = lda_u64(a0, v42);
							v90 = lda_u32(add64(a0, splat64(24u64 as u64)), v42);
							v94 = add64(v88, cat_w(add_r(v90, mul_r(splat(4u32 as u32), v39)), R([vdupq_n_u32(0); 1])));
							v95 = fla((fp as u64).wrapping_add(4608), 8);
							v96 = ld_u32(((fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
							sta_u32(v94, v42, sub_r(add_r(add_r(v23, v96), v58), splat(1u32 as u32)));
							break 'b16;
						} else {
							break 'b16;
						}
					}
					v70 = fla((fp as u64).wrapping_add(4612), 8);
					v71 = ld_u32(((fp as u64).wrapping_add(4612)) as *const u8, iota(0), 8);
					v73 = bsl_r(v35, add_r(v23, v71), v23);
					if v36 {
						v102 = v22.wrapping_add(a3);
						(v21, v22, v23) = (v35, v102, v73);
						continue 'l1;
					} else {
						v26 = v73;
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
		v28 = cne_r(a2, splat(0u32 as u32));
		v29 = and_r(v3, v28);
		v30 = bic_r(v3, v29);
		v31 = any(&v30);
		if v31 {
			v105 = lda_u64(a0, v30);
			v107 = lda_u32(add64(a0, splat64(56u64 as u64)), v30);
			sta_u32_o(add64(v105, cat_w(add_r(v107, mul_r(splat(4u32 as u32), v26)), R([vdupq_n_u32(0); 1]))), v30, v19);
			v113 = lda_u64(a0, v30);
			sta_u32_o(add64(v113, splat64(20u64 as u64)), v30, v26);
			v117 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v118 = (v117 as u32);
			v119 = (words1(v26)[first(&v30) & 7] as u32);
			v120 = ib8f6464cb4dd691d(cx, fp.wrapping_add(5632), v30, a1, a5, 1u32, v118, v119);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_ranks_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab41ba5ad3ff2f91(cx: Cx) {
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
	idfc1c3b865ed2e3f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_pass_docs`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab94e7678f00efae(cx: Cx) {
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
	if9590fc88eff9ac3(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wv_xhash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab955cf99712189c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32, a10: u32) -> u32 {
	let mut v1: R<1>;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v47: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: u32;
	let mut v39: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v53: u32;
	'b4: {
		v1 = k;
		v21 = (2654435769u32 ^ a10);
		if ((0u32 < a9)) {
			(v24, v25) = (0u32, v21);
			'l3: loop {
				v26 = (fp as u64).wrapping_add(20736);
				v27 = (fp as u64).wrapping_add(58368);
				ia8f5cfdb48a20aa8(cx, fp.wrapping_add(30720), v1, a0, a1, a2, a3, a4, a5, a6, v26.wrapping_sub(v27));
				v34 = i9ece6268f2e27497(cx, fp.wrapping_add(30720), v1, v26, a7, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v24)))));
				v35 = v34;
				v37 = (words1((lo::<1, 2>(v35)))[first(&v1) & 7] as u32);
				v39 = ((v25 ^ v37)).wrapping_mul(2246822519u32);
				v42 = (words1((lo::<1, 2>(shr64(v35, (32u64 as u32) % 64))))[first(&v1) & 7] as u32);
				v44 = ((v39 ^ v42)).wrapping_mul(3266489917u32);
				v45 = any(&v1);
				if v45 {
					v53 = v24.wrapping_add(1u32);
					if v45 {
						if ((v53 < a9)) {
							(v24, v25) = (v53, v44);
							continue 'l3;
						} else {
							v47 = v44;
							break 'b4;
						}
					} else {
						v47 = v44;
						break 'b4;
					}
				} else {
					v47 = v44;
					break 'b4;
				}
			}
		} else {
			v47 = v21;
			break 'b4;
		}
	}
	return ((v47 ^ v47.wrapping_shr(15u32 as u32)));
}

/// `wv_map_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaba69ae2c2668034(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>) {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v60: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: u32;
	v2 = k;
	v15 = R([vdupq_n_u32(0); 1]);
	v21 = lda_u64_o(add64(a2, splat64(8u64 as u64)), v2);
	v23 = lda_u32_o(add64(v21, splat64(360u64 as u64)), v2);
	v24 = sub_r(v23, splat(1u32 as u32));
	v25 = i1e9cef0f8b145824(cx, fp.wrapping_add(11264), v2, a4, a5, a6);
	v26 = and_r(v25, v24);
	(v28, v29, v30, v31) = (v2, 0u32, v26, v15);
	'l1: loop {
		v32 = any(&v28);
		if v32 {
			v35 = cle_r(splat(v29 as u32), v24);
			v36 = and_r(v28, v35);
			v37 = any(&v36);
			if v37 {
				'b10: {
					v40 = add64(a3, splat64(328u64 as u64));
					v43 = add64(v40, cat_w(mul_r(splat(4u32 as u32), v30), R([vdupq_n_u32(0); 1])));
					v44 = a7;
					v45 = and_r(v36, v44);
					v46 = bic_r(v36, v44);
					v47 = any(&v45);
					if v47 {
						'b11: {
							v50 = { let mut b = bits(&v45); let mut o = [0; 8]; if b != 0 { let a = l64(v43);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
							v53 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v50.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(7u32 as u32)), a4);
							v54 = v53;
							v55 = and_r(v45, v54);
							v56 = any(&v55);
							if v56 {
								v62 = i3508fba008ca320f(cx, fp.wrapping_add(11264), v55, a0, a1, a2, a4, v50, a5, a6);
								v63 = bsl_r(v55, v62, v53);
								v66 = v63;
								break 'b11;
							} else {
								v66 = v53;
								break 'b11;
							}
						}
						v67 = v66;
						v68 = and_r(v45, v67);
						v69 = any(&v68);
						if v69 {
							{ let mut b = bits(&v68); if b != 0 { let a = l64(v43); let xs = words1(a8);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed); } } }
							v72 = orr_r(v31, v68);
							v59 = v72;
							break 'b10;
						} else {
							v59 = v31;
							break 'b10;
						}
					} else {
						v59 = v31;
						break 'b10;
					}
				}
				'b16: {
					v60 = any(&v46);
					if v60 {
						v75 = { let mut b = bits(&v46); let mut o = [0; 8]; if b != 0 { let a = l64(v43); let xs = words1(splat(0u32 as u32)); let ys = words1(a8); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v77 = ceq_r(v75, splat(4294967295u32 as u32));
						v78 = and_r(v46, v77);
						v79 = bic_r(v46, v78);
						v80 = bic_r(v79, v59);
						v82 = ceq_r(v75, splat(0u32 as u32));
						v83 = and_r(v80, v82);
						v84 = orr_r(v59, v83);
						(v87, v88) = (v78, v84);
						break 'b16;
					} else {
						(v87, v88) = (v15, v59);
						break 'b16;
					}
				}
				v89 = bic_r(v36, v87);
				v90 = bic_r(v89, v88);
				v93 = bsl_r(v90, and_r(add_r(v30, splat(1u32 as u32)), v24), v30);
				v94 = bic_r(v36, v88);
				v95 = any(&v94);
				if v95 {
					v97 = v29.wrapping_add(1u32);
					(v28, v29, v30, v31) = (v94, v97, v93, v88);
					continue 'l1;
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

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabcda407a94cc947(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v11: R<1>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: u32;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v122: u64;
	let mut v123: u64;
	let mut v180: u32;
	let mut v181: bool;
	let mut v130: u64;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v150: R<1>;
	let mut v152: u64;
	let mut v161: i64;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v193: u32;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v210: u32;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v222: u32;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v256: R<1>;
	let mut v257: u32;
	let mut v258: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v236: u64;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v259: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v265: bool;
	let mut v261: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v268: u32;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v278: bool;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v281: u32;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v515: bool;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v296: u64;
	let mut v300: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v307: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v311: i64;
	let mut v312: u64;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v319: u64;
	let mut v320: u64;
	let mut v324: u64;
	let mut v325: u64;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<2>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v362: R<1>;
	let mut v363: u32;
	let mut v364: R<1>;
	let mut v358: R<1>;
	let mut v330: u64;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v341: R<2>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v365: bool;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v499: u32;
	let mut v373: R<2>;
	let mut v375: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: u32;
	let mut v387: R<1>;
	let mut v397: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: u32;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v400: R<1>;
	let mut v401: u32;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v414: u32;
	let mut v415: bool;
	let mut v405: R<1>;
	let mut v418: R<1>;
	let mut v421: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v450: R<1>;
	let mut v426: R<2>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v433: u64;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v456: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v445: u32;
	let mut v496: u32;
	let mut v481: u32;
	let mut v467: R<2>;
	let mut v461: R<2>;
	let mut v462: u32;
	let mut v468: R<2>;
	let mut v475: u32;
	let mut v479: R<1>;
	let mut v463: i64;
	let mut v465: R<2>;
	let mut v487: u32;
	let mut v490: u32;
	'b3: {
		v11 = k;
		v51 = fla((fp as u64).wrapping_add(512), 80);
		v52 = (fp as u64).wrapping_add(512);
		v53 = (fp as u64).wrapping_add(17920);
		ib98c7d81f1ec0611(cx, fp.wrapping_add(9216), v11, a0, a1, v52.wrapping_sub(v53));
		v57 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(0u64)) as *const u8, iota(0), 80);
		v59 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(24u64)) as *const u8, iota(0), 80);
		v61 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(32u64)) as *const u8, iota(0), 80);
		v63 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(40u64)) as *const u8, iota(0), 80);
		v65 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(44u64)) as *const u8, iota(0), 80);
		v67 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(48u64)) as *const u8, iota(0), 80);
		v69 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(52u64)) as *const u8, iota(0), 80);
		v71 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(56u64)) as *const u8, iota(0), 80);
		v73 = cne_r(ld_u8(((fp as u64).wrapping_add(512).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
		v74 = a0.wrapping_add(184u64);
		{ let f = at((fp as u64).wrapping_add(512), iota(0), 80); core::ptr::copy(f[first(&v11) & 7] as *const u8, (v74 as u64) as *mut u8, 80); }
		(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v11)] as u32));
		(((a0.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned((words1(v69)[last(&v11)] as u32));
		v80 = a0.wrapping_add(328u64);
		(((v80 as u64)) as *mut u32).write_unaligned((words1(v65)[last(&v11)] as u32));
		v82 = a0.wrapping_add(332u64);
		(((v82 as u64)) as *mut u32).write_unaligned((words1(v67)[last(&v11)] as u32));
		v84 = a0.wrapping_add(320u64);
		(((v84 as u64)) as *mut u32).write_unaligned(2u32);
		v86 = ceq_r(v67, v65);
		v87 = v86;
		v88 = bic_r(v11, v87);
		v89 = a0.wrapping_add(304u64);
		v90 = (((base_on(&v88, (v89 as u64)) as u64)) as *const u32).read_unaligned();
		v91 = (v90 == 0u32);
		if v91 {
			v94 = (((base_on(&v88, (a0.wrapping_add(360u64) as u64)) as u64)) as *const u32).read_unaligned();
			v96 = bsl_r(v88, splat(if ((v94 == 4294967295u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
			v99 = v96;
			break 'b3;
		} else {
			v99 = splat(if v91 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v101 = orr_r(v86, v99);
	v102 = and_r(v11, v101);
	v103 = bic_r(v11, v102);
	v104 = any(&v103);
	if v104 {
		'b10: {
			v106 = v73;
			v107 = and_r(v103, v106);
			v108 = any(&v107);
			if v108 {
				v111 = (((v89 as u64)) as *const u32).read_unaligned();
				if ((v111 == 0u32)) {
					v119 = orr_r(v102, v107);
					v115 = v119;
					break 'b10;
				} else {
					if v108 {
						'b19: {
							v122 = a0.wrapping_add(280u64);
							v123 = (((v122 as u64)) as *const u64).read_unaligned();
							if ((((((v123.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
								v130 = (((v122 as u64)) as *const u64).read_unaligned();
								v138 = lda_u64(add64(v57, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v130.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v107);
								v141 = v138;
								break 'b19;
							} else {
								v141 = splat64(0u64 as u64);
								break 'b19;
							}
						}
						v143 = eq64(v141, splat64(0u64 as u64));
						v144 = and_r(v107, v143);
						v145 = orr_r(v102, v144);
						v146 = bic_r(v107, v145);
						v147 = any(&v146);
						if v147 {
							v150 = lda_u32(add64(v57, splat64(632u64 as u64)), v146);
							(((v84 as u64)) as *mut u32).write_unaligned(3u32);
							v152 = a0.wrapping_add(352u64);
							(((v152 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v141, mul64(splat64(4u64 as u64), add64(cat_w(v150, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v146)] as u64));
							v161 = i924faa1ecbb7d1f6(cx, fp.wrapping_add(9216), v146, a0, 0u32);
							v172 = lda_u32_o(add64(v57, add64(v141, mul64(splat64(4u64 as u64), cat_w(and_r(splat(((((((v161 as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v150), R([vdupq_n_u32(0); 1]))))), v146);
							(((v80 as u64)) as *mut u32).write_unaligned((words1(v172)[last(&v146)] as u32));
							v175 = lda_u32(add64(v57, splat64(332u64 as u64)), v146);
							(((v82 as u64)) as *mut u32).write_unaligned((words1(v175)[last(&v146)] as u32));
							v177 = orr_r(v145, v146);
							v115 = v177;
							break 'b10;
						} else {
							v115 = v145;
							break 'b10;
						}
					} else {
						v115 = v102;
						break 'b10;
					}
				}
			} else {
				v115 = v102;
				break 'b10;
			}
		}
		v116 = bic_r(v103, v115);
		v117 = any(&v116);
		if v117 {
			'b20: {
				v180 = (((v89 as u64)) as *const u32).read_unaligned();
				v181 = (v180 != 0u32);
				if v181 {
					v184 = ie3f57219729fb3ad(cx, fp.wrapping_add(9216), v116, a0, a1);
					v185 = ceq_r(v184, R([vdupq_n_u32(0); 1]));
					v188 = v185;
					break 'b20;
				} else {
					v188 = splat(if v181 { u32::MAX } else { 0 });
					break 'b20;
				}
			}
			'b25: {
				v189 = v188;
				v190 = and_r(v116, v189);
				v191 = any(&v190);
				if v191 {
					v193 = (((v80 as u64)) as *const u32).read_unaligned();
					(((v82 as u64)) as *mut u32).write_unaligned(v193);
					v195 = orr_r(v115, v190);
					v198 = v195;
					break 'b25;
				} else {
					v198 = v115;
					break 'b25;
				}
			}
			v199 = bic_r(v116, v198);
			v200 = any(&v199);
			if v200 {
				v202 = i6e81988321170557(cx, fp.wrapping_add(9216), v199, splat64(a0 as u64), v51);
				v203 = v202;
				v204 = and_r(v199, v203);
				v205 = orr_r(v198, v204);
				v206 = bic_r(v199, v205);
				v207 = any(&v206);
				if v207 {
					v210 = (((v89 as u64)) as *const u32).read_unaligned();
					if ((v210 == 0u32)) {
						return ;
					} else {
						if v207 {
							(v218, v219) = (v206, splat(0u32 as u32));
							'l34: loop {
								'b39: {
									v220 = any(&v218);
									if v220 {
										'b40: {
											v222 = (((v89 as u64)) as *const u32).read_unaligned();
											v223 = clt_r(v219, splat(v222 as u32));
											v225 = and_r(v223, clt_r(v219, v71));
											v226 = v225;
											v227 = and_r(v218, v226);
											v228 = any(&v227);
											if v228 {
												v233 = lda_u8(add64(v59, cat_w(v219, R([vdupq_n_u32(0); 1]))), v227);
												v234 = v233;
												v236 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
												v243 = bsl_r(v227, ceq_r(v234, and_r((lo::<1, 2>(shrv64(splat64(v236 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v219), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v225);
												v246 = v243;
												break 'b40;
											} else {
												v246 = v225;
												break 'b40;
											}
										}
										v247 = v246;
										v248 = and_r(v218, v247);
										v249 = any(&v248);
										if v249 {
											v252 = bsl_r(v248, add_r(v219, splat(1u32 as u32)), v219);
											v253 = bic_r(v248, v205);
											(v218, v219) = (v253, v252);
											continue 'l34;
										} else {
											(v256, v257, v258) = (v206, 0u32, v205);
											break 'b39;
										}
									} else {
										(v256, v257, v258) = (v206, 0u32, v205);
										break 'b39;
									}
								}
								'l39: loop {
									'b47: {
										v259 = any(&v256);
										if v259 {
											'b48: {
												v265 = (v257 < 2u32);
												if v265 {
													v268 = (((v89 as u64)) as *const u32).read_unaligned();
													v270 = bsl_r(v256, clt_r(v219, splat(v268 as u32)), splat(if v265 { u32::MAX } else { 0 }));
													v273 = v270;
													break 'b48;
												} else {
													v273 = splat(if v265 { u32::MAX } else { 0 });
													break 'b48;
												}
											}
											v274 = v273;
											v275 = and_r(v256, v274);
											v276 = any(&v275);
											if v276 {
												'b58: {
													v278 = (v257 == 1u32);
													if v278 {
														v281 = (((v89 as u64)) as *const u32).read_unaligned();
														v283 = bsl_r(v275, splat(if ((v281 == 1u32)) { u32::MAX } else { 0 }), splat(if v278 { u32::MAX } else { 0 }));
														v286 = v283;
														break 'b58;
													} else {
														v286 = splat(if v278 { u32::MAX } else { 0 });
														break 'b58;
													}
												}
												'b68: {
													v288 = and_r(v286, ne64(v61, splat64(0u64 as u64)));
													v291 = and_r(v288, cne_r(v63, splat(2u32 as u32)));
													v292 = and_r(v275, v291);
													v293 = any(&v292);
													if v293 {
														v296 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v300 = i5a70367540d01442(cx, fp.wrapping_add(9216), v292, v61, splat(((((v296.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
														v302 = ne64(v300, splat64(0u64 as u64));
														v303 = and_r(v292, v302);
														v304 = any(&v303);
														if v304 {
															'b73: {
																v311 = i924faa1ecbb7d1f6(cx, fp.wrapping_add(9216), v303, a0, 0u32);
																v312 = (l64(v300)[first(&v303) & 7] as u64);
																v314 = eq64(v300, splat64(v312 as u64));
																v315 = bic_r(v303, v314);
																v316 = any(&v315);
																if v316 {
																	v319 = (fp as u64).wrapping_add(6400);
																	v320 = (fp as u64).wrapping_add(10752);
																	i859c1d2e76f2f2dd(cx, fp.wrapping_add(9216), v303, v300, splat64(v311 as u64), v319.wrapping_sub(v320));
																	break 'b73;
																} else {
																	v324 = (fp as u64).wrapping_add(6400);
																	v325 = (fp as u64).wrapping_add(10752);
																	i8b46c2958329b24a(cx, fp.wrapping_add(9216), v303, v312, v311, v324.wrapping_sub(v325));
																	break 'b73;
																}
															}
															(((v84 as u64)) as *mut u32).write_unaligned(5u32);
															v330 = a0.wrapping_add(340u64);
															v332 = add64(v300, splat64(136u64 as u64));
															v334 = sub64(v332, v61);
															(((v330 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(({ let w0 = l64(v334); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }))))[last(&v303)] as u32));
															v338 = fla((fp as u64).wrapping_add(6400), 8);
															v339 = ld_u32(((fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
															(((v80 as u64)) as *mut u32).write_unaligned((words1(v339)[last(&v303)] as u32));
															v341 = fla((fp as u64).wrapping_add(6404), 8);
															v342 = ld_u32(((fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
															(((v82 as u64)) as *mut u32).write_unaligned((words1(v342)[last(&v303)] as u32));
															v344 = orr_r(v258, v303);
															v307 = v344;
															break 'b68;
														} else {
															v307 = v258;
															break 'b68;
														}
													} else {
														v307 = v258;
														break 'b68;
													}
												}
												'b75: {
													v308 = bic_r(v275, v307);
													v309 = any(&v308);
													if v309 {
														v346 = fla((fp as u64).wrapping_add(9216), 80);
														cpyb((fp as u64).wrapping_add(9216), (fp as u64).wrapping_add(512), &v308, 80);
														v348 = fla((fp as u64).wrapping_add(9280), 80);
														v349 = cne_r(ld_u8(((fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v350 = v349;
														v351 = bic_r(v308, v350);
														v352 = ld_u64(((fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
														v354 = lda_u32(add64(v352, splat64(36u64 as u64)), v351);
														v355 = bsl_r(v351, v354, splat(0u32 as u32));
														(v362, v363, v364) = (v308, 0u32, v307);
														'l74: loop {
															v365 = any(&v362);
															if v365 {
																v368 = clt_r(splat(v363 as u32), v355);
																v369 = and_r(v362, v368);
																v370 = any(&v369);
																if v370 {
																	'b84: {
																		v373 = i649d2490b33c610e(cx, fp.wrapping_add(9216), v369, v51, v363);
																		v375 = lda_u32(add64(v373, splat64(0u64 as u64)), v369);
																		v377 = lda_u32(add64(v373, splat64(4u64 as u64)), v369);
																		v378 = (v257 == 0u32);
																		if v378 {
																			v381 = ceq_r(v377, splat(2u32 as u32));
																			v382 = v381;
																			v383 = and_r(v369, v382);
																			v384 = (((base_on(&v383, (v89 as u64)) as u64)) as *const u32).read_unaligned();
																			v387 = and_r(and_r(v381, cge_r(v375, splat(v384 as u32))), splat(1));
																			v397 = v387;
																			break 'b84;
																		} else {
																			v389 = ceq_r(v377, splat(0u32 as u32));
																			v390 = v389;
																			v391 = and_r(v369, v390);
																			v392 = (((base_on(&v391, (v89 as u64)) as u64)) as *const u32).read_unaligned();
																			v395 = and_r(and_r(v389, ceq_r(v375, splat(v392 as u32))), splat(1));
																			v397 = v395;
																			break 'b84;
																		}
																	}
																	v398 = cne_r(v397, R([vdupq_n_u32(0); 1]));
																	(v400, v401, v402) = (v369, 0u32, v398);
																	'l85: loop {
																		'b90: {
																			v403 = any(&v400);
																			if v403 {
																				'b91: {
																					v414 = (((v89 as u64)) as *const u32).read_unaligned();
																					v415 = (v401 < v414);
																					if v415 {
																						v418 = bsl_r(v400, v402, splat(if v415 { u32::MAX } else { 0 }));
																						v421 = v418;
																						break 'b91;
																					} else {
																						v421 = splat(if v415 { u32::MAX } else { 0 });
																						break 'b91;
																					}
																				}
																				v422 = v421;
																				v423 = and_r(v400, v422);
																				v424 = any(&v423);
																				if v424 {
																					v426 = add64(v373, splat64(8u64 as u64));
																					v430 = lda_u16(add64(v426, splat64(((2u32.wrapping_mul(v401) as u64)) as u64)), v423);
																					v431 = v430;
																					v433 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																					v440 = bsl_r(v423, ceq_r(v431, splat(((((v433.wrapping_shr(((4u32.wrapping_mul(v401) as u64)) as u32) as u32)) & 15u32)) as u32)), v402);
																					v441 = bic_r(v423, v364);
																					v442 = any(&v441);
																					if v442 {
																						v445 = v401.wrapping_add(1u32);
																						(v400, v401, v402) = (v441, v445, v440);
																						continue 'l85;
																					} else {
																						v405 = v440;
																						break 'b90;
																					}
																				} else {
																					v405 = v402;
																					break 'b90;
																				}
																			} else {
																				v405 = v402;
																				break 'b90;
																			}
																		}
																		'b98: {
																			v406 = bic_r(v369, v364);
																			v408 = ceq_r(v405, R([vdupq_n_u32(0); 1]));
																			v409 = and_r(v406, v408);
																			v410 = bic_r(v406, v409);
																			v411 = bic_r(v410, v364);
																			v412 = any(&v411);
																			if v412 {
																				if v378 {
																					(((v84 as u64)) as *mut u32).write_unaligned(4u32);
																					ifc12c0f5f8be6385(cx, fp.wrapping_add(9216), v411, splat64(a0 as u64), v373);
																					v456 = orr_r(v364, v411);
																					v450 = v456;
																					break 'b98;
																				} else {
																					if v412 {
																						'b109: {
																							if v412 {
																								v481 = (((v89 as u64)) as *const u32).read_unaligned();
																								if ((0u32 < v481)) {
																									(v461, v462) = (splat64(2611923443488327891u64 as u64), 0u32);
																									'l110: loop {
																										v463 = i924faa1ecbb7d1f6(cx, fp.wrapping_add(9216), v411, a0, v462);
																										v465 = i11a3743c438184c4(cx, fp.wrapping_add(9216), v411, v57, 0u32, v461, splat64(((v463 as u64)) as u64));
																										if v412 {
																											v487 = v462.wrapping_add(1u32);
																											if v412 {
																												v490 = (((v89 as u64)) as *const u32).read_unaligned();
																												if ((v487 < v490)) {
																													(v461, v462) = (v465, v487);
																													continue 'l110;
																												} else {
																													v467 = v465;
																													break 'b109;
																												}
																											} else {
																												v467 = v465;
																												break 'b109;
																											}
																										} else {
																											v467 = v465;
																											break 'b109;
																										}
																									}
																								} else {
																									v467 = splat64(2611923443488327891u64 as u64);
																									break 'b109;
																								}
																							} else {
																								v467 = splat64(2611923443488327891u64 as u64);
																								break 'b109;
																							}
																						}
																						v468 = if23ee77c1f628c2b(cx, fp.wrapping_add(9216), v411, v57, 0u32, v363, v467);
																						(((v84 as u64)) as *mut u32).write_unaligned(1u32);
																						(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v363);
																						(((v80 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v468, (32u64 as u32) % 64))))[last(&v411)] as u32));
																						v475 = (((v80 as u64)) as *const u32).read_unaligned();
																						(((v82 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v475 as u32), (lo::<1, 2>(v468))))[last(&v411)] as u32));
																						v479 = orr_r(v364, v411);
																						v450 = v479;
																						break 'b98;
																					} else {
																						v450 = v364;
																						break 'b98;
																					}
																				}
																			} else {
																				v450 = v364;
																				break 'b98;
																			}
																		}
																		v451 = bic_r(v369, v450);
																		v452 = any(&v451);
																		if v452 {
																			v496 = v363.wrapping_add(1u32);
																			(v362, v363, v364) = (v451, v496, v450);
																			continue 'l74;
																		} else {
																			v358 = v450;
																			break 'b75;
																		}
																	}
																} else {
																	v358 = v364;
																	break 'b75;
																}
															} else {
																v358 = v364;
																break 'b75;
															}
														}
													} else {
														v358 = v307;
														break 'b75;
													}
												}
												v359 = bic_r(v275, v358);
												v360 = any(&v359);
												if v360 {
													v499 = v257.wrapping_add(1u32);
													(v256, v257, v258) = (v359, v499, v358);
													continue 'l39;
												} else {
													v261 = v358;
													break 'b47;
												}
											} else {
												v261 = v258;
												break 'b47;
											}
										} else {
											v261 = v258;
											break 'b47;
										}
									}
									v262 = bic_r(v206, v261);
									v263 = any(&v262);
									if v263 {
										v503 = ceq_r(v219, splat(0u32 as u32));
										v504 = and_r(v262, v503);
										v505 = orr_r(v261, v504);
										v506 = bic_r(v262, v505);
										v507 = any(&v506);
										if v507 {
											(v512, v513, v514) = (v506, v65, v67);
											'l57: loop {
												'b65: {
													v515 = any(&v512);
													if v515 {
														v523 = clt_r(v513, v514);
														v524 = and_r(v512, v523);
														v525 = any(&v524);
														if v525 {
															v530 = add_r(v513, R([{ let r = 0usize; vshlq_u32(sub_r(v514, v513).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
															v531 = i26a427403e572dc5(cx, fp.wrapping_add(9216), v524, splat64(a0 as u64), v51, v530, v219);
															v533 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v531.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
															v534 = and_r(v524, v533);
															v535 = bic_r(v524, v533);
															v537 = bsl_r(v534, add_r(v530, splat(1u32 as u32)), v513);
															v538 = bsl_r(v535, v530, v514);
															v539 = bic_r(v524, v505);
															(v512, v513, v514) = (v539, v537, v538);
															continue 'l57;
														} else {
															break 'b65;
														}
													} else {
														break 'b65;
													}
												}
												(((v84 as u64)) as *mut u32).write_unaligned(0u32);
												(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words1(v219)[last(&v506)] as u32));
												(((v80 as u64)) as *mut u32).write_unaligned((words1(v513)[last(&v506)] as u32));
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
	} else {
		return ;
	}
}

/// `merge_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabd18b564886b576(cx: Cx) {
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
	i6e9e8966b15fc961(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_pv_waits_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabf2cd247fb55a73(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<2>, a7: R<1>, a8: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v78: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v100: R<1>;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v104: bool;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v141: u32;
	let mut v114: R<1>;
	let mut v115: u64;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: u32;
	'b5: {
		v4 = k;
		v21 = (l64(a0)[first(&v4) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = (l64(a1)[first(&v4) & 7] as u64);
		v27 = eq64(a1, splat64(v25 as u64));
		v28 = bic_r(v4, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a2)[first(&v4) & 7] as u64);
		v32 = eq64(a2, splat64(v30 as u64));
		v33 = bic_r(v4, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v4) & 7] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v4, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			v42 = ibc4dc3d52e033c26(cx, fp.wrapping_add(12800), v4, a0, a1, a2, a3, a4, a5);
			v43 = i28b0b76ae4fa3fda(cx, fp.wrapping_add(12800), v4, a0, a1, a2, v42);
			v45 = ceq_r(v43, R([vdupq_n_u32(0); 1]));
			v46 = and_r(v4, v45);
			v47 = bic_r(v4, v46);
			v48 = any(&v47);
			if v48 {
				v54 = i3765401ca77e9107(cx, fp.wrapping_add(12800), v47, a0, a1, a2, v42);
				v58 = lda_u32_o(add64(a1, cat_w(add_r(v54, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
				(v61, v62, v63, v64) = (v47, 0u32, v46, splat(if false { u32::MAX } else { 0 }));
				'l6: loop {
					'b11: {
						v65 = any(&v61);
						if v65 {
							v73 = clt_r(splat(v62 as u32), v58);
							v74 = and_r(v61, v73);
							v75 = any(&v74);
							if v75 {
								'b15: {
									v78 = add_r(v54, splat(56u32 as u32));
									v83 = lda_u64(add64(a1, cat_w(add_r(v78, splat(8u32.wrapping_mul(v62) as u32)), R([vdupq_n_u32(0); 1]))), v74);
									v84 = ie20f9b2bb1b6729c(cx, fp.wrapping_add(12800), v74, a1, a7, a8, v83);
									v86 = cne_r(v84, splat(4294967295u32 as u32));
									v87 = and_r(v74, v86);
									v88 = bic_r(v74, v87);
									v89 = bic_r(v88, v63);
									v90 = any(&v89);
									if v90 {
										(v100, v101, v102, v103) = (v89, 0u32, v64, v63);
										'l14: loop {
											v104 = any(&v100);
											if v104 {
												v107 = lda_u32(add64(a2, splat64(48u64 as u64)), v100);
												v109 = clt_r(splat(v101 as u32), v107);
												v110 = and_r(v100, v109);
												v111 = any(&v110);
												if v111 {
													'b24: {
														v114 = cne_r(splat(v101 as u32), a5);
														v115 = (v101 as u64);
														v119 = and_r(v114, eq64(and_r(shr64(a6, (v115 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
														v120 = v119;
														v121 = and_r(v110, v120);
														v122 = any(&v121);
														if v122 {
															v125 = ibc4dc3d52e033c26(cx, fp.wrapping_add(12800), v121, a0, a1, a2, a3, a4, splat(v101 as u32));
															v126 = ifc6d58d67ab09c3c(cx, fp.wrapping_add(12800), v121, a0, a1, a2, v125, v83);
															v127 = bsl_r(v121, v126, v119);
															v130 = v127;
															break 'b24;
														} else {
															v130 = v119;
															break 'b24;
														}
													}
													v131 = v130;
													v132 = and_r(v110, v131);
													v133 = bsl_r(v132, splat(if true { u32::MAX } else { 0 }), v102);
													v134 = orr_r(v103, v132);
													v135 = bic_r(v110, v134);
													v136 = any(&v135);
													if v136 {
														v138 = v101.wrapping_add(1u32);
														(v100, v101, v102, v103) = (v135, v138, v133, v134);
														continue 'l14;
													} else {
														(v95, v96) = (v134, v133);
														break 'b15;
													}
												} else {
													(v95, v96) = (v103, v102);
													break 'b15;
												}
											} else {
												(v95, v96) = (v103, v102);
												break 'b15;
											}
										}
									} else {
										(v95, v96) = (v63, v64);
										break 'b15;
									}
								}
								v97 = bic_r(v74, v95);
								v98 = any(&v97);
								if v98 {
									v141 = v62.wrapping_add(1u32);
									(v61, v62, v63, v64) = (v97, v141, v95, v96);
									continue 'l6;
								} else {
									(v67, v68) = (v95, v96);
									break 'b11;
								}
							} else {
								(v67, v68) = (v63, v64);
								break 'b11;
							}
						} else {
							(v67, v68) = (v63, v64);
							break 'b11;
						}
					}
					v69 = bic_r(v47, v67);
					v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v68);
					v52 = v70;
					break 'b5;
				}
			} else {
				v52 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v50 = i58dec64d2a9866c5(cx, fp.wrapping_add(0), v4, v21, v25, v30, v35, a4, a5, a6, a7, a8);
			v52 = v50;
			break 'b5;
		}
	}
	return v52;
}

/// `po_joins`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac0f32cecaf8fbb5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v7: u64;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v3 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = i7833685b8cd4016d(cx, fp.wrapping_add(12288), v3, a0, a1, a2);
		v10 = (((v7.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
		v12 = ne64(v8, splat64(((v10 as i64)) as u64));
		v13 = v12;
		v14 = and_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = (((v7.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v21 = bsl_r(v14, ne64(v8, splat64(((v18 as i64)) as u64)), v12);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		v25 = v24;
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v30 = (((v7.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v33 = bsl_r(v26, ne64(v8, splat64(((v30 as i64)) as u64)), v24);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v24;
			break 'b6;
		}
	}
	return v36;
}

/// `consolidate_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac40f22e01937d17(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_places`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac56515262be5be7(cx: Cx) {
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
	iae4a7dfc6b18df9b(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `state_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac7738bbd01e82d9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v26: R<1>;
	let mut v65: u32;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v11 = 0u32;
	(v14, v15, v16, v17, v18, v19, v20, v21) = (v0, a1, 0u32, splat(v11 as u32), splat(v11 as u32), splat(v11 as u32), splat(v11 as u32), v5);
	'l1: loop {
		'b6: {
			v22 = any(&v14);
			if v22 {
				v29 = cne_r(v15, splat(4294967295u32 as u32));
				v32 = and_r(v29, splat(if ((v16 < 65u32)) { u32::MAX } else { 0 }));
				v33 = and_r(v14, v32);
				v34 = any(&v33);
				if v34 {
					v37 = fla((fp as u64).wrapping_add(9216), 80);
					v38 = (fp as u64).wrapping_add(9216);
					v39 = (fp as u64).wrapping_add(20992);
					ib98c7d81f1ec0611(cx, fp.wrapping_add(12288), v33, a0, v15, v38.wrapping_sub(v39));
					v43 = ld_u32(((fp as u64).wrapping_add(9216).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v45 = ld_u32(((fp as u64).wrapping_add(9216).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v47 = ld_u32(((fp as u64).wrapping_add(9216).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v48 = bsl_r(v33, v43, v17);
					v49 = bsl_r(v33, v45, v18);
					v50 = bsl_r(v33, v47, v19);
					v52 = cge_r(splat(a2 as u32), v48);
					v53 = and_r(v33, v52);
					v55 = clt_r(splat(a2 as u32), v49);
					v56 = bic_r(v53, v55);
					v58 = bsl_r(v53, bsl_r(v56, splat(4294967295u32 as u32), v15), v20);
					v59 = orr_r(v21, v53);
					v60 = bic_r(v33, v59);
					v61 = bsl_r(v60, v50, v15);
					v62 = any(&v60);
					if v62 {
						v65 = v16.wrapping_add(1u32);
						(v14, v15, v16, v17, v18, v19, v20, v21) = (v60, v61, v65, v48, v49, v50, v58, v59);
						continue 'l1;
					} else {
						(v24, v25) = (v59, v58);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v0, v24);
		return bsl_r(v26, splat(4294967295u32 as u32), v25);
	}
}

/// `atom_is`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac8ae24a55684d6c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u32;
	let mut v22: i64;
	let mut v25: i32;
	let mut v29: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v52: R<1>;
	let mut v59: bool;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v61: R<1>;
	let mut v81: R<1>;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v90: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	'b3: {
		v2 = k;
		v10 = 0u32;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const u64).read_unaligned();
		v18 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v19 = v15.wrapping_add(88u32);
		v22 = (((v19 & ((!0u32)))) as i64);
		v25 = (((v16.wrapping_add(((v19 as u64))) as u64)) as *const i32).read_unaligned();
		v29 = (v22.wrapping_add((((v25 as i64)).wrapping_mul((1i64 as i64)))) as u32);
		v31 = ceq_r(a1, splat(0u32 as u32));
		v32 = bic_r(v2, v31);
		v33 = any(&v32);
		if v33 {
			v36 = i7f443269d13acb74(cx, fp.wrapping_add(4096), v32, a0, sub_r(a1, splat(1u32 as u32)));
			v37 = bsl_r(v32, v36, splat(0u32 as u32));
			v40 = v37;
			break 'b3;
		} else {
			v40 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b7: {
		v41 = i7f443269d13acb74(cx, fp.wrapping_add(4096), v2, a0, a1);
		v43 = clt_r(v41, v40);
		v44 = and_r(v2, v43);
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			v48 = fla((fp as u64).wrapping_add(2304), 4);
			{ let p = ((fp as u64).wrapping_add(2304)) as *mut u32; let v: R<1> = splat(v18 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v45.0[r], v.0[r], o)); } }
			(v54, v55, v56, v57, v58) = (v45, splat(v10 as u32), v40, splat(if false { u32::MAX } else { 0 }), v44);
			'l6: loop {
				'b12: {
					v59 = any(&v54);
					if v59 {
						v68 = fla((fp as u64).wrapping_add(2560), 4);
						v69 = ibb9d0b34fcdb2df8(cx, fp.wrapping_add(4096), v54, splat64(a2 as u64), v48, v68);
						v70 = bsl_r(v54, v69, v55);
						v71 = cne_r(v69, splat(0u32 as u32));
						v74 = and_r(v71, cne_r(v70, splat(4294967295u32 as u32)));
						v75 = and_r(v54, v74);
						v76 = any(&v75);
						if v76 {
							(v81, v82, v83, v84, v85) = (v75, 0u32, v56, v57, v58);
							'l13: loop {
								'b18: {
									v86 = any(&v81);
									if v86 {
										v93 = clt_r(splat(v82 as u32), v70);
										v94 = and_r(v81, v93);
										v95 = any(&v94);
										if v95 {
											v98 = cge_r(v83, v41);
											v99 = v98;
											v100 = bic_r(v94, v99);
											v101 = add_r(splat(v29 as u32), v83);
											v104 = ld_u8(base_on(&v100, 0u64.wrapping_add((v16 as u64))), ix_on(v100, v101), 1);
											v105 = v104;
											v106 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2560)) as *const u32).add(8 * r)) }]);
											v107 = 8u32.wrapping_mul(v82);
											v112 = orr_r(v98, cne_r(v105, and_r(R([{ let r = 0usize; vshlq_u32(v106.0[r], vdupq_n_s32(-(((v107 as u32) % 32) as i32))) }]), splat(255u32 as u32))));
											v113 = and_r(v94, v112);
											v114 = bsl_r(v113, splat(if false { u32::MAX } else { 0 }), v84);
											v115 = orr_r(v85, v113);
											v116 = bic_r(v94, v115);
											v117 = any(&v116);
											if v117 {
												v120 = v82.wrapping_add(1u32);
												v122 = bsl_r(v116, add_r(v83, splat(1u32 as u32)), v83);
												(v81, v82, v83, v84, v85) = (v116, v120, v122, v114, v115);
												continue 'l13;
											} else {
												(v88, v89) = (v115, v114);
												break 'b18;
											}
										} else {
											(v88, v89) = (v85, v84);
											break 'b18;
										}
									} else {
										(v88, v89) = (v85, v84);
										break 'b18;
									}
								}
								v90 = bic_r(v75, v88);
								(v54, v55, v56, v57, v58) = (v90, v70, v83, v89, v88);
								continue 'l6;
							}
						} else {
							v61 = v70;
							break 'b12;
						}
					} else {
						v61 = v55;
						break 'b12;
					}
				}
				v62 = bic_r(v45, v58);
				v63 = ceq_r(v61, splat(0u32 as u32));
				v66 = bsl_r(v62, and_r(v63, ceq_r(v56, v41)), v57);
				v52 = v66;
				break 'b7;
			}
		} else {
			v52 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v52;
}

/// `wv_ezero`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac8d1bdfa7d957ac(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	'b3: {
		v1 = k;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v10 = add_r(a2, splat(8u32 as u32));
		v13 = ldg_u32_o((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v1, v10), 1);
		v14 = sub_r(v13, splat(1u32 as u32));
		v15 = i5009a7f5434c8428(cx, fp.wrapping_add(10752), v1, a0, a1, a2, v14);
		v16 = ceq_r(v15, R([vdupq_n_u32(0); 1]));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i66cf8812ea28942c(cx, fp.wrapping_add(10752), v18, a0, a1, a2, v14);
			v23 = bsl_r(v18, eq64(v21, splat64((0i64 as i64) as u64)), v16);
			v26 = v23;
			break 'b3;
		} else {
			v26 = v16;
			break 'b3;
		}
	}
	return v26;
}

/// `po_close`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac93a157a594ded1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u64, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v172: u64;
	let mut v173: R<2>;
	let mut v10: R<1>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v157: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v151: u64;
	let mut v152: R<2>;
	let mut v155: R<1>;
	v4 = k;
	v162 = fla((fp as u64).wrapping_add(0), 4);
	v163 = (fp as u64).wrapping_add(0);
	v164 = a2.wrapping_sub(v163);
	v165 = add64(v162, splat64(v164 as u64));
	v166 = fla((fp as u64).wrapping_add(0), 4);
	v167 = (fp as u64).wrapping_add(0);
	v168 = a3.wrapping_sub(v167);
	v169 = add64(v166, splat64(v168 as u64));
	v170 = fla((fp as u64).wrapping_add(0), 4);
	v171 = (fp as u64).wrapping_add(0);
	v172 = a4.wrapping_sub(v171);
	v173 = add64(v170, splat64(v172 as u64));
	v10 = R([vdupq_n_u32(0); 1]);
	v18 = 0u64;
	v19 = 0u32;
	v20 = false;
	(v22, v23, v24, v25, v26) = (v4, v10, splat64(v18 as u64), splat(v19 as u32), splat(if v20 { u32::MAX } else { 0 }));
	'l1: loop {
		(v28, v29, v30, v31, v32, v33, v34) = (v22, 0u32, v23, v24, v25, v26, splat(if false { u32::MAX } else { 0 }));
		'l2: loop {
			'b7: {
				v35 = any(&v28);
				if v35 {
					v52 = lda_u32(add64(a1, splat64(52u64 as u64)), v28);
					v54 = clt_r(splat(v29 as u32), v52);
					v55 = and_r(v28, v54);
					v56 = any(&v55);
					if v56 {
						'b14: {
							v59 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							v60 = (v29 as u64);
							v64 = ne64(and_r(shr64(v59, (v60 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
							v65 = and_r(v55, v64);
							v66 = bic_r(v55, v65);
							v67 = bic_r(v66, v30);
							v68 = any(&v67);
							if v68 {
								'b15: {
									v71 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v72 = fla((fp as u64).wrapping_add(12288), 4);
									v73 = i0e28cc999b01852b(cx, fp.wrapping_add(16384), v67, a0, a1, splat(v29 as u32), v71, v72);
									v74 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)) as *const u32).add(8 * r)) }]);
									v75 = ceq_r(v74, splat(0u32 as u32));
									v76 = v75;
									v77 = bic_r(v67, v76);
									v78 = any(&v77);
									if v78 {
										v89 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										v90 = i4e328d201d5f4fa9(cx, fp.wrapping_add(16384), v77, a0, a1, splat(v29 as u32), v89);
										v92 = bsl_r(v77, ceq_r(v90, R([vdupq_n_u32(0); 1])), v75);
										v95 = v92;
										break 'b15;
									} else {
										v95 = v75;
										break 'b15;
									}
								}
								v96 = v95;
								v97 = and_r(v67, v96);
								v98 = orr_r(v65, v97);
								v99 = bic_r(v67, v98);
								v100 = bic_r(v99, v30);
								v101 = any(&v100);
								if v101 {
									v103 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v104 = fla((fp as u64).wrapping_add(12544), 48);
									i0f9589824722ccd4(cx, fp.wrapping_add(31232), v100, a0, a1, splat(v29 as u32), v103, v104);
									v107 = ld_u64(((fp as u64).wrapping_add(12544).wrapping_add(8u64)) as *const u8, iota(0), 48);
									v109 = ld_u32(((fp as u64).wrapping_add(12544).wrapping_add(44u64)) as *const u8, iota(0), 48);
									v110 = bsl_w(v100, v107, v31);
									v111 = bsl_r(v100, v109, v32);
									v113 = ceq_r(v111, splat(0u32 as u32));
									v114 = and_r(v100, v113);
									v115 = bsl_r(v114, splat(if false { u32::MAX } else { 0 }), v33);
									v116 = orr_r(v30, v114);
									v117 = bic_r(v100, v98);
									v118 = bic_r(v117, v116);
									v119 = any(&v118);
									if v119 {
										'b24: {
											v122 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v123 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v124 = ic1376c555f57ce09(cx, fp.wrapping_add(16384), v118, v104, v122, v123);
											{ let v: R<2> = v124; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v118, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v118, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
											v126 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v127 = ge64(splat64(4294967295u64 as u64), v126);
											v130 = and_r(v127, ge64(splat64(4294967295u64 as u64), v110));
											v131 = and_r(v118, v130);
											v133 = shr64(mul64(v126, v110), (16u64 as u32) % 64);
											v134 = bic_r(v118, v98);
											v135 = bic_r(v134, v131);
											v136 = any(&v135);
											if v136 {
												v140 = ge64(v126, v110);
												v141 = bic_r(v135, v140);
												v142 = bsl_w(v141, v110, v126);
												v143 = bsl_w(v141, v126, v110);
												v145 = ia85e6cf51a4b2785(cx, fp.wrapping_add(17920), v135, shr64(v142, (16u64 as u32) % 64), v143);
												v146 = bsl_w(v135, v145, v133);
												v149 = v146;
												break 'b24;
											} else {
												v149 = v133;
												break 'b24;
											}
										}
										{ let v: R<2> = v149; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v118, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v118, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
										v151 = 1u64.wrapping_shl(v60 as u32);
										v152 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										{ let v: R<2> = orr_r(v152, splat64(v151 as u64)); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v118, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v118, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
										v155 = bsl_r(v118, splat(if true { u32::MAX } else { 0 }), v34);
										(v81, v82, v83, v84, v85) = (v116, v110, v111, v115, v155);
										break 'b14;
									} else {
										(v81, v82, v83, v84, v85) = (v116, v110, v111, v115, v34);
										break 'b14;
									}
								} else {
									(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
									break 'b14;
								}
							} else {
								(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
								break 'b14;
							}
						}
						v86 = bic_r(v55, v81);
						v87 = any(&v86);
						if v87 {
							v157 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31, v32, v33, v34) = (v86, v157, v81, v82, v83, v84, v85);
							continue 'l2;
						} else {
							(v37, v38, v39, v40, v41) = (v81, v85, v84, v82, v83);
							break 'b7;
						}
					} else {
						(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
						break 'b7;
					}
				} else {
					(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
					break 'b7;
				}
			}
			v42 = bic_r(v22, v37);
			v44 = ceq_r(v38, R([vdupq_n_u32(0); 1]));
			v45 = and_r(v42, v44);
			v46 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v39);
			v47 = orr_r(v37, v45);
			v48 = bic_r(v22, v47);
			v49 = any(&v48);
			if v49 {
				(v22, v23, v24, v25, v26) = (v48, v47, v40, v41, v46);
				continue 'l1;
			} else {
				return v46;
			}
		}
	}
}

