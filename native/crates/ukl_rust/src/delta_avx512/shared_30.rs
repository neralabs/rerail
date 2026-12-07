//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `kill_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i606559b4f89b7ab8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = lda_u64(a0, v0);
			v14 = add64(a0, splat64(8u64 as u64));
			v15 = lda_u32(v14, v0);
			v16 = mul_r(splat(4u32 as u32), a1);
			v20 = lda_u32_o(add64(v13, cat_w(add_r(v15, v16), R([vdupq_n_u32(0); 1]))), v0);
			v21 = lda_u64(a0, v0);
			v22 = lda_u32(v14, v0);
			v23 = mul_r(splat(4u32 as u32), a2);
			v27 = lda_u32_o(add64(v21, cat_w(add_r(v22, v23), R([vdupq_n_u32(0); 1]))), v0);
			v29 = cne_r(v20, v27);
			v30 = and_r(v0, v29);
			v31 = clt_r(v20, v27);
			v32 = bic_r(v0, v30);
			v33 = any(&v32);
			if v33 {
				v39 = lda_u64(a0, v32);
				v40 = add64(a0, splat64(12u64 as u64));
				v41 = lda_u32(v40, v32);
				v45 = lda_u32_o(add64(v39, cat_w(add_r(v41, v16), R([vdupq_n_u32(0); 1]))), v32);
				v46 = lda_u64(a0, v32);
				v47 = lda_u32(v40, v32);
				v51 = lda_u32_o(add64(v46, cat_w(add_r(v47, v23), R([vdupq_n_u32(0); 1]))), v32);
				v53 = cne_r(v45, v51);
				v54 = and_r(v32, v53);
				v56 = bsl_r(v54, clt_r(v45, v51), v31);
				v57 = orr_r(v30, v54);
				v58 = bic_r(v32, v57);
				v60 = bsl_r(v58, clt_r(a1, a2), v56);
				v37 = v60;
				break 'b5;
			} else {
				v37 = v31;
				break 'b5;
			}
		} else {
			v35 = ibeec072d20b7756d(cx, fp.wrapping_add(0), v0, v7, a1, a2);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `sk_labels_begin`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6067a7b45c07a0ce(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) {
	let mut v5: R<1>;
	let mut v22: u32;
	let mut v23: u64;
	let mut v26: u64;
	let mut v31: bool;
	let mut v44: u32;
	let mut v33: u64;
	let mut v34: u64;
	v5 = k;
	(((a0.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(128u64);
	v22 = 0u32;
	'l1: loop {
		'b6: {
			v23 = a0.wrapping_add(18768u64);
			v26 = v23.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
			(((v26.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
			(((v26.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v31 = any(&v5);
			if v31 {
				v44 = v22.wrapping_add(1u32);
				if v31 {
					if ((v44 < 128u32)) {
						v22 = v44;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v33 = a0.wrapping_add(56u64);
		v34 = a0.wrapping_add(64u64);
		(((a0.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v34 as u64)) as *mut u64).write_unaligned(0u64);
		(((v33 as u64)) as *mut u64).write_unaligned(0u64);
		(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(2u64);
		(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
		return ;
	}
}

/// `atoms_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60a8dabdaff58393(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v35: R<1>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v2);
			v16 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v17 = add_r(v16, splat(64u32 as u32));
			v20 = cat_w(and_r(v17, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v21 = lda_u64(a0, v2);
			v24 = lda_u32_o(add64(v21, cat_w(v17, R([vdupq_n_u32(0); 1]))), v2);
			v28 = lo::<1, 2>(add64(v20, mul64(sx64(v24), splat64((8i64 as i64) as u64))));
			v33 = lda_u32_o(add64(v14, cat_w(add_r(v28, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v2);
			v37 = v33;
			break 'b3;
		} else {
			v35 = i74f3bb3d9c3b3734(cx, fp.wrapping_add(0), v2, v8, a1);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `extra_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60c9e3c19a1fca80(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: u8;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: u32;
	let mut v59: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19, v20) = (v1, 0u32, a1, splat(v8 as u32), v5);
			'l3: loop {
				'b7: {
					v22 = 64u32.wrapping_add(v17.wrapping_mul(16u32));
					v25 = (((base_on(&v16, (a0.wrapping_add(((v22 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v26 = (v25 == 32u32);
					if v26 {
						v37 = bsl_r(v16, sub_r(v18, splat(1u32 as u32)), v18);
						v39 = bsl_r(v16, ceq_r(v18, splat(0u32 as u32)), splat(if v26 { u32::MAX } else { 0 }));
						(v42, v43) = (v39, v37);
						break 'b7;
					} else {
						(v42, v43) = (splat(if v26 { u32::MAX } else { 0 }), v18);
						break 'b7;
					}
				}
				v44 = v42;
				v45 = and_r(v16, v44);
				v49 = (((base_on(&v45, (a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v51 = bsl_r(v45, splat(((v49 as u32)) as u32), v19);
				v52 = orr_r(v20, v45);
				v53 = bic_r(v16, v52);
				v54 = any(&v53);
				if v54 {
					v56 = v17.wrapping_add(1u32);
					if v54 {
						v59 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v56 < v59)) {
							(v16, v17, v18, v19, v20) = (v53, v56, v43, v51, v52);
							continue 'l3;
						} else {
							(v28, v29, v30) = (v52, v43, v51);
							break 'b4;
						}
					} else {
						(v28, v29, v30) = (v52, v43, v51);
						break 'b4;
					}
				} else {
					(v28, v29, v30) = (v52, v43, v51);
					break 'b4;
				}
			}
		} else {
			(v28, v29, v30) = (v5, a1, splat(v8 as u32));
			break 'b4;
		}
	}
	v31 = bic_r(v1, v28);
	return bsl_r(v31, v29, v30);
}

/// `consolidate_ixplaces`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60f0589d0faa9be9(cx: Cx) {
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
	ia683db733aa63963(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_passes_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61209eb989c0e086(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v36: R<1>;
	let mut v47: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: u32;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v100: R<1>;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v111: R<1>;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v117: R<1>;
	let mut v112: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v125: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v136: u32;
	let mut v137: R<1>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v147: u64;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: bool;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v160: u32;
	let mut v179: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v173: u32;
	let mut v176: u32;
	v6 = k;
	v36 = R([vdupq_n_u32(0); 1]);
	v47 = 0u32;
	v48 = 0u64;
	v50 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7680);
	v57 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7680), 176);
	v61 = (l64(v60)[first(&v6) & 15] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v64 = cne_r(a27, splat(0u32 as u32));
	v65 = and_r(v6, v64);
	v66 = bic_r(v6, v65);
	v67 = any(&v66);
	if v67 {
		'b7: {
			if v67 {
				if ((0u32 < v50)) {
					(v71, v72, v73) = (0u32, splat(v47 as u32), splat64(v48 as u64));
					'l8: loop {
						'b13: {
							v79 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v85 = v80.wrapping_add((((32u32.wrapping_add(v51) as u64)).wrapping_mul(4u64)));
							v86 = (((v85 as u64)) as *const u32).read_unaligned();
							v87 = (v86 == 0u32);
							if v87 {
								v100 = splat(if v87 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v111 = splat(if v98 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v107 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v109 = bsl_r(v66, splat(if ((v107 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v111 = v109;
										break 'b18;
									}
								}
								v112 = bsl_r(v66, v111, splat(if v87 { u32::MAX } else { 0 }));
								v100 = v112;
								break 'b13;
							}
						}
						'b19: {
							v101 = v100;
							v102 = and_r(v66, v101);
							v103 = any(&v102);
							if v103 {
								idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v102, v80, 0u32);
								v117 = v102;
								break 'b19;
							} else {
								v117 = v36;
								break 'b19;
							}
						}
						'b24: {
							v118 = bic_r(v66, v117);
							v119 = bic_r(v118, v65);
							v120 = any(&v119);
							if v120 {
								'b25: {
									v125 = a1.wrapping_add((((v71.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
									v128 = a2.wrapping_add(((v71.wrapping_mul(v55) as u64)));
									v129 = (fp as u64).wrapping_add(20480);
									core::ptr::copy((v56 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
									v131 = (fp as u64).wrapping_add(34816);
									v132 = (fp as u64).wrapping_add(66560);
									i1c9e7a3b96f93dcf(cx, fp.wrapping_add(46592), v119, v129, v125, v128, true, v131.wrapping_sub(v132));
									v136 = (((v131.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
									v137 = bsl_r(v119, splat(v136 as u32), v72);
									v138 = v125.wrapping_add(4u64);
									v139 = (((v138 as u64)) as *const u32).read_unaligned();
									v140 = i69bb0c54529c180e(cx, fp.wrapping_add(46592), v119, v129, v139);
									v141 = v136;
									v142 = (fp as u64).wrapping_add(43776);
									v143 = (fp as u64).wrapping_add(49664);
									i3f3bdbd4039de31e(cx, fp.wrapping_add(46592), v119, v140, v141, v142.wrapping_sub(v143));
									v147 = (((v142.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
									v148 = bsl_w(v119, splat64(v147 as u64), v73);
									v149 = (((v138 as u64)) as *const u32).read_unaligned();
									v150 = i69bb0c54529c180e(cx, fp.wrapping_add(46592), v119, v129, v149);
									v151 = v147;
									v152 = id6b1ccbb350d34ed(cx, fp.wrapping_add(46592), v119, v151, 12u32, v141);
									if v152 {
										v160 = 1u32;
										break 'b25;
									} else {
										v160 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v85 as u64)) as *mut u32).write_unaligned(v160);
									if v152 {
										v166 = v80.wrapping_add((((160u32.wrapping_add(v51) as u64)).wrapping_mul(4u64)));
										v167 = (((v166 as u64)) as *const u32).read_unaligned();
										(((v166 as u64)) as *mut u32).write_unaligned(v167.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v152 {
										v173 = i88b85d815bfd29e6(cx, fp.wrapping_add(20480), v119, v56, v125, v128, v80, v81);
										v176 = v173;
										break 'b37;
									} else {
										v176 = 0u32;
										break 'b37;
									}
								}
								idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v119, v80, v176);
								(v155, v156) = (v137, v148);
								break 'b24;
							} else {
								(v155, v156) = (v72, v73);
								break 'b24;
							}
						}
						if v67 {
							v179 = v71.wrapping_add(1u32);
							if v67 {
								if ((v179 < v50)) {
									(v71, v72, v73) = (v179, v155, v156);
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v67 {
			i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v66);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61254c6be92be2d2(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v34: R<1>;
	let mut v94: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v102: R<2>;
	let mut v103: u64;
	let mut v105: u32;
	let mut v109: u32;
	let mut v113: u64;
	let mut v116: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: bool;
	let mut v134: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v139: R<1>;
	let mut v144: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v151: u64;
	let mut v152: u64;
	let mut v155: R<2>;
	let mut v156: u64;
	let mut v159: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v170: u32;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: u64;
	let mut v196: R<2>;
	let mut v197: u64;
	let mut v172: u32;
	let mut v175: u32;
	let mut v179: u32;
	let mut v183: u32;
	let mut v221: R<1>;
	let mut v242: u32;
	let mut v213: u32;
	let mut v217: u32;
	let mut v218: bool;
	let mut v224: u64;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v244: u32;
	let mut v247: u64;
	let mut v248: u32;
	let mut v250: bool;
	let mut v230: bool;
	let mut v231: R<1>;
	let mut v234: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v266: u32;
	let mut v270: u32;
	let mut v271: u32;
	let mut v276: u32;
	let mut v280: u32;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v303: u32;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v305: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: bool;
	let mut v290: u32;
	let mut v322: u32;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v390: u32;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v392: u32;
	let mut v395: u64;
	let mut v396: u32;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v295: u32;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v413: u32;
	let mut v431: R<1>;
	let mut v432: u32;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v444: u32;
	let mut v447: u32;
	let mut v451: u32;
	let mut v455: u32;
	let mut v648: R<1>;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v654: R<1>;
	let mut v656: R<1>;
	let mut v658: R<1>;
	let mut v660: R<1>;
	let mut v662: R<1>;
	let mut v343: u64;
	let mut v344: u32;
	let mut v423: u32;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v490: bool;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v349: u32;
	let mut v350: bool;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v492: bool;
	let mut v665: R<1>;
	let mut v666: u32;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v706: R<1>;
	let mut v707: bool;
	let mut v355: u32;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v639: u32;
	let mut v685: u32;
	let mut v688: u32;
	let mut v692: u32;
	let mut v696: u32;
	let mut v1092: u64;
	let mut v1093: R<1>;
	let mut v1120: u64;
	let mut v1125: u64;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1137: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v495: R<1>;
	let mut v496: u32;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v735: R<1>;
	let mut v736: R<2>;
	let mut v737: R<1>;
	let mut v738: R<2>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v753: bool;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v512: u32;
	let mut v513: u32;
	let mut v731: R<1>;
	let mut v732: bool;
	let mut v755: bool;
	let mut v1148: u64;
	let mut v1149: u32;
	let mut v1153: R<1>;
	let mut v1154: R<1>;
	let mut v1155: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v1084: u32;
	let mut v376: u64;
	let mut v377: u32;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v538: bool;
	let mut v758: R<1>;
	let mut v759: u32;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v773: u32;
	let mut v778: u32;
	let mut v782: u32;
	let mut v783: u32;
	let mut v784: u32;
	let mut v382: u32;
	let mut v631: u32;
	let mut v544: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v560: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v812: bool;
	let mut v595: u64;
	let mut v597: u32;
	let mut v598: u64;
	let mut v602: u32;
	let mut v603: u64;
	let mut v607: u32;
	let mut v608: bool;
	let mut v611: R<1>;
	let mut v565: R<1>;
	let mut v804: R<1>;
	let mut v805: bool;
	let mut v815: u64;
	let mut v817: u32;
	let mut v820: R<1>;
	let mut v821: u32;
	let mut v822: R<1>;
	let mut v628: R<1>;
	let mut v618: u64;
	let mut v622: u32;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v615: R<1>;
	let mut v570: R<1>;
	let mut v1076: u32;
	let mut v823: bool;
	let mut v629: R<1>;
	let mut v575: R<1>;
	let mut v851: bool;
	let mut v825: R<1>;
	let mut v580: R<1>;
	let mut v855: R<1>;
	let mut v858: R<1>;
	let mut v826: R<1>;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v837: R<1>;
	let mut v840: u64;
	let mut v841: u32;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: u32;
	let mut v846: R<1>;
	let mut v847: u32;
	let mut v849: R<1>;
	let mut v585: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: bool;
	let mut v886: R<1>;
	let mut v888: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v590: R<1>;
	let mut v593: R<1>;
	let mut v905: bool;
	let mut v908: R<1>;
	let mut v910: R<1>;
	let mut v915: bool;
	let mut v871: u32;
	let mut v878: R<1>;
	let mut v1042: R<1>;
	let mut v917: u64;
	let mut v919: u64;
	let mut v923: u32;
	let mut v924: u64;
	let mut v926: u32;
	let mut v927: bool;
	let mut v930: R<1>;
	let mut v875: R<1>;
	let mut v879: R<1>;
	let mut v880: bool;
	let mut v1030: R<1>;
	let mut v1031: u32;
	let mut v947: R<1>;
	let mut v937: u64;
	let mut v941: u32;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: bool;
	let mut v882: u32;
	let mut v1032: R<1>;
	let mut v1035: R<1>;
	let mut v1040: R<1>;
	let mut v948: R<1>;
	let mut v951: R<1>;
	let mut v953: R<1>;
	let mut v959: R<1>;
	let mut v1050: u32;
	let mut v960: bool;
	let mut v1058: R<1>;
	let mut v1060: R<2>;
	let mut v1061: R<1>;
	let mut v1071: bool;
	let mut v965: R<1>;
	let mut v967: R<1>;
	let mut v975: R<1>;
	let mut v977: R<1>;
	let mut v985: R<1>;
	let mut v987: R<1>;
	let mut v995: R<1>;
	let mut v997: R<1>;
	let mut v1005: R<1>;
	let mut v1007: R<1>;
	let mut v1015: R<1>;
	let mut v1017: R<1>;
	let mut v1023: R<1>;
	let mut v1025: R<1>;
	v34 = k;
	v94 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v96 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v97 = (((a3 as u64)) as *const u32).read_unaligned();
	v98 = (fp as u64).wrapping_add(7936);
	v99 = (fp as u64).wrapping_add(66560);
	i9698089b3dd3cd53(cx, fp.wrapping_add(49664), v34, v98.wrapping_sub(v99));
	v102 = fla((fp as u64).wrapping_add(7936), 176);
	v103 = (l64(v102)[first(&v34) & 15] as u64);
	core::ptr::copy((v103 as u64) as *const u8, (v98 as u64) as *mut u8, 176);
	v105 = iaa5f307f01ec3341(cx, fp.wrapping_add(49664), v34, a27);
	if ((v105 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v109 = id1ba8af78dbc54b1(cx, fp.wrapping_add(49664), v34, v105);
			v113 = a1.wrapping_add((((v105.wrapping_mul(v94) as u64)).wrapping_mul(4u64)));
			v116 = a2.wrapping_add(((v105.wrapping_mul(v96) as u64)));
			v122 = ((v105.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v123 = a4.wrapping_add(v122);
			v124 = a5.wrapping_add(v122);
			v125 = v124.wrapping_add(360u64);
			v126 = (((v125 as u64)) as *const u32).read_unaligned();
			v127 = (v126 != 0u32);
			if v127 {
				v134 = v127;
				break 'b5;
			} else {
				v131 = (((v124.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v132 = (v131 != 0u32);
				v134 = v132;
				break 'b5;
			}
		}
		if v134 {
			return ;
		} else {
			v139 = add_r(splat(a27.wrapping_sub(v109).wrapping_mul(16u32) as u32), a28);
			v144 = (((v123.wrapping_add((((0u32.wrapping_add(v97) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v146 = cge_r(v139, splat(v144 as u32));
			v147 = and_r(v34, v146);
			v148 = bic_r(v34, v147);
			v149 = any(&v148);
			if v149 {
				'b14: {
					v151 = (fp as u64).wrapping_add(26880);
					v152 = (fp as u64).wrapping_add(64512);
					ib5a443065d472c39(cx, fp.wrapping_add(49664), v148, v98, v116, v151.wrapping_sub(v152));
					v155 = fla((fp as u64).wrapping_add(26880), 216);
					v156 = (l64(v155)[first(&v148) & 15] as u64);
					core::ptr::copy((v156 as u64) as *const u8, (v151 as u64) as *mut u8, 216);
					v159 = (((v151.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v161 = (((v113.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v162 = i69bb0c54529c180e(cx, fp.wrapping_add(49664), v148, v98, v161);
					v163 = i72bb0089d8b35ad9(cx, fp.wrapping_add(49664), v148, v98, v116);
					v165 = (((v162.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v166 = v162.wrapping_add(536u64);
					v167 = (((v166 as u64)) as *const u32).read_unaligned();
					if v149 {
						if ((0u32 < v163)) {
							v170 = 0u32;
							'l15: loop {
								'b25: {
									v172 = 2560u32.wrapping_add(24u32.wrapping_mul(v170));
									v175 = (((v162.wrapping_add(((v172 as u64))) as u64)) as *const u32).read_unaligned();
									v179 = (((v162.wrapping_add(((v172.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v183 = (((v162.wrapping_add(((v172.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v183 == 0u32)) {
										if ((v179 > 0u32)) {
											v213 = (((v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v175)) as u64))) as u64)) as *const u32).read_unaligned();
											v217 = (((v162.wrapping_add(((v213.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v218 = (v217 != 0u32);
											if v218 {
												v230 = i3b442b49b50bbfdd(cx, fp.wrapping_add(49664), v148, v162, v213);
												v231 = bsl_r(v148, splat(if v230 { u32::MAX } else { 0 }), splat(if v218 { u32::MAX } else { 0 }));
												v221 = v231;
												break 'b25;
											} else {
												v221 = splat(if v218 { u32::MAX } else { 0 });
												break 'b25;
											}
										} else {
											v221 = splat(if false { u32::MAX } else { 0 });
											break 'b25;
										}
									} else {
										v221 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v224 = v162.wrapping_add(((v172.wrapping_add(8u32) as u64)));
								v225 = v221;
								v226 = bic_r(v148, v225);
								(((v224 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32)))[last(&v148)] as u32));
								if v149 {
									v234 = v170.wrapping_add(1u32);
									if v149 {
										if ((v234 < v163)) {
											v170 = v234;
											continue 'l15;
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
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				'b22: {
					v186 = v162.wrapping_add(524u64);
					v187 = (((v186 as u64)) as *const u32).read_unaligned();
					v188 = v187.wrapping_add(7u32);
					v191 = ((v188 & ((!7u32)))).wrapping_add(0u32);
					v192 = (fp as u64).wrapping_add(39168);
					v193 = (fp as u64).wrapping_add(52736);
					i186a9cbe104dfc01(cx, fp.wrapping_add(49664), v148, v162, v163, v165, v191, v192.wrapping_sub(v193));
					v196 = fla((fp as u64).wrapping_add(39168), 24);
					v197 = (l64(v196)[first(&v148) & 15] as u64);
					core::ptr::copy((v197 as u64) as *const u8, (v192 as u64) as *mut u8, 24);
					i495c915cd8ff1fe1(cx, fp.wrapping_add(49664), v148, v192);
					if v149 {
						if ((0u32 < v163)) {
							v242 = 0u32;
							'l26: loop {
								'b40: {
									v244 = 2560u32.wrapping_add(24u32.wrapping_mul(v242));
									v247 = v162.wrapping_add(((v244.wrapping_add(8u32) as u64)));
									v248 = (((v247 as u64)) as *const u32).read_unaligned();
									v250 = (((v248 & 1u32)) != 0u32);
									if v250 {
										v260 = v162.wrapping_add(((v244 as u64)));
										v261 = (((v260 as u64)) as *const u32).read_unaligned();
										v266 = (((v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v261)) as u64))) as u64)) as *const u32).read_unaligned();
										v270 = (((v162.wrapping_add(((v266.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v271 = (((v260 as u64)) as *const u32).read_unaligned();
										v276 = (((v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v271)) as u64))) as u64)) as *const u32).read_unaligned();
										v280 = (((v162.wrapping_add(((v276.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v281 = iee4f1b04313f30f0(cx, fp.wrapping_add(49664), v148, v192, v270, v280, true);
										v282 = bsl_r(v148, v281, splat(if v250 { u32::MAX } else { 0 }));
										v285 = v282;
										break 'b40;
									} else {
										v285 = splat(if v250 { u32::MAX } else { 0 });
										break 'b40;
									}
								}
								'b53: {
									v286 = v285;
									v287 = and_r(v148, v286);
									v288 = any(&v287);
									if v288 {
										v290 = (((v247 as u64)) as *const u32).read_unaligned();
										(((v247 as u64)) as *mut u32).write_unaligned(((v290 | 2u32)));
										break 'b53;
									} else {
										break 'b53;
									}
								}
								if v149 {
									v295 = v242.wrapping_add(1u32);
									if v149 {
										if ((v295 < v163)) {
											v242 = v295;
											continue 'l26;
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
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b37: {
					if v149 {
						if ((0u32 < v163)) {
							v303 = 0u32;
							'l41: loop {
								'b54: {
									v305 = 2560u32.wrapping_add(24u32.wrapping_mul(v303));
									v308 = v162.wrapping_add(((v305.wrapping_add(12u32) as u64)));
									v309 = (((v308 as u64)) as *const u32).read_unaligned();
									v310 = (v309 == 0u32);
									if v310 {
										v322 = (((v162.wrapping_add(((v305.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v324 = bsl_r(v148, splat(if ((v322 > 0u32)) { u32::MAX } else { 0 }), splat(if v310 { u32::MAX } else { 0 }));
										v327 = v324;
										break 'b54;
									} else {
										v327 = splat(if v310 { u32::MAX } else { 0 });
										break 'b54;
									}
								}
								'b69: {
									v328 = v327;
									v329 = and_r(v148, v328);
									v330 = any(&v329);
									if v330 {
										v332 = ie579eb6bc61ea3fa(cx, fp.wrapping_add(49664), v329, v192, v303);
										v333 = bsl_r(v329, v332, v327);
										v336 = v333;
										break 'b69;
									} else {
										v336 = v327;
										break 'b69;
									}
								}
								'b86: {
									v337 = v336;
									v338 = and_r(v148, v337);
									v339 = any(&v338);
									if v339 {
										v343 = v162.wrapping_add(((v305.wrapping_add(8u32) as u64)));
										v344 = (((v343 as u64)) as *const u32).read_unaligned();
										(((v343 as u64)) as *mut u32).write_unaligned(((v344 | 8u32)));
										break 'b86;
									} else {
										break 'b86;
									}
								}
								'b106: {
									v349 = (((v308 as u64)) as *const u32).read_unaligned();
									v350 = (v349 == 0u32);
									if v350 {
										v355 = (((v162.wrapping_add(((v305.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v357 = bsl_r(v148, splat(if ((v355 > 0u32)) { u32::MAX } else { 0 }), splat(if v350 { u32::MAX } else { 0 }));
										v360 = v357;
										break 'b106;
									} else {
										v360 = splat(if v350 { u32::MAX } else { 0 });
										break 'b106;
									}
								}
								'b124: {
									v361 = v360;
									v362 = and_r(v148, v361);
									v363 = any(&v362);
									if v363 {
										v365 = i830543d91cb39b0d(cx, fp.wrapping_add(49664), v362, v192, v303);
										v366 = bsl_r(v362, v365, v360);
										v369 = v366;
										break 'b124;
									} else {
										v369 = v360;
										break 'b124;
									}
								}
								'b142: {
									v370 = v369;
									v371 = and_r(v148, v370);
									v372 = any(&v371);
									if v372 {
										v376 = v162.wrapping_add(((v305.wrapping_add(8u32) as u64)));
										v377 = (((v376 as u64)) as *const u32).read_unaligned();
										(((v376 as u64)) as *mut u32).write_unaligned(((v377 | 16u32)));
										break 'b142;
									} else {
										break 'b142;
									}
								}
								if v149 {
									v382 = v303.wrapping_add(1u32);
									if v149 {
										if ((v382 < v163)) {
											v303 = v382;
											continue 'l41;
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				'b52: {
					if v149 {
						if ((0u32 < v163)) {
							v390 = 0u32;
							'l55: loop {
								'b70: {
									v392 = 2560u32.wrapping_add(24u32.wrapping_mul(v390));
									v395 = v162.wrapping_add(((v392.wrapping_add(8u32) as u64)));
									v396 = (((v395 as u64)) as *const u32).read_unaligned();
									if ((((v396 & 8u32)) != 0u32)) {
										(((v162.wrapping_add(((v392.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b70;
									} else {
										v413 = (((v395 as u64)) as *const u32).read_unaligned();
										if ((((v413 & 16u32)) != 0u32)) {
											(((v162.wrapping_add(((v392.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(12u32);
											break 'b70;
										} else {
											break 'b70;
										}
									}
								}
								if v149 {
									v423 = v390.wrapping_add(1u32);
									if v149 {
										if ((v423 < v163)) {
											v390 = v423;
											continue 'l55;
										} else {
											break 'b52;
										}
									} else {
										break 'b52;
									}
								} else {
									break 'b52;
								}
							}
						} else {
							break 'b52;
						}
					} else {
						break 'b52;
					}
				}
				'b66: {
					i495c915cd8ff1fe1(cx, fp.wrapping_add(49664), v148, v192);
					if v149 {
						if ((0u32 < v163)) {
							(v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v148, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l73: loop {
								'b89: {
									v444 = 2560u32.wrapping_add(24u32.wrapping_mul(v432));
									v447 = (((base_on(&v431, (v162.wrapping_add(((v444 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v451 = (((base_on(&v431, (v162.wrapping_add(((v444.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v455 = (((base_on(&v431, (v162.wrapping_add(((v444.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v455 != 0u32)) {
										(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
										break 'b89;
									} else {
										v490 = any(&v431);
										if v490 {
											v492 = i40898caa32f0fdea(cx, fp.wrapping_add(49664), v431, v192, v432);
											if v490 {
												if ((0u32 < v451)) {
													(v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506) = (v431, 0u32, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
													'l119: loop {
														'b143: {
															'b137: {
																v512 = (((base_on(&v495, (v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v447.wrapping_add(v496))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v513 = ied531a178ae3f429(cx, fp.wrapping_add(49664), v495, v162, v512);
																if v492 {
																	if ((v513 == 3u32)) {
																		(v520, v521, v522, v523, v524, v525, v526, v527, v528, v529) = (v497, v498, v499, v500, v501, v502, v503, v504, v505, v506);
																		break 'b143;
																	} else {
																		break 'b137;
																	}
																} else {
																	break 'b137;
																}
															}
															v538 = any(&v495);
															if v538 {
																'b161: {
																	if ((v513 == 0u32)) {
																		v544 = bsl_r(v495, add_r(v497, splat(1u32 as u32)), v497);
																		(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v544, v498, v499, v500, v501, v502, v503, v504, v505);
																		break 'b161;
																	} else {
																		if ((v513 == 1u32)) {
																			v560 = bsl_r(v495, add_r(v498, splat(1u32 as u32)), v498);
																			(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v560, v499, v500, v501, v502, v503, v504, v505);
																			break 'b161;
																		} else {
																			if ((v513 == 2u32)) {
																				v565 = bsl_r(v495, add_r(v499, splat(1u32 as u32)), v499);
																				(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v565, v500, v501, v502, v503, v504, v505);
																				break 'b161;
																			} else {
																				if ((v513 == 3u32)) {
																					v570 = bsl_r(v495, add_r(v500, splat(1u32 as u32)), v500);
																					(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v570, v501, v502, v503, v504, v505);
																					break 'b161;
																				} else {
																					if ((v513 == 4u32)) {
																						v575 = bsl_r(v495, add_r(v501, splat(1u32 as u32)), v501);
																						(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v575, v502, v503, v504, v505);
																						break 'b161;
																					} else {
																						if ((v513 == 5u32)) {
																							v580 = bsl_r(v495, add_r(v502, splat(1u32 as u32)), v502);
																							(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v501, v580, v503, v504, v505);
																							break 'b161;
																						} else {
																							if ((v513 == 6u32)) {
																								v585 = bsl_r(v495, add_r(v503, splat(1u32 as u32)), v503);
																								(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v501, v502, v585, v504, v505);
																								break 'b161;
																							} else {
																								if ((v513 == 7u32)) {
																									v590 = bsl_r(v495, add_r(v504, splat(1u32 as u32)), v504);
																									(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v501, v502, v503, v590, v505);
																									break 'b161;
																								} else {
																									v593 = bsl_r(v495, add_r(v505, splat(1u32 as u32)), v505);
																									(v548, v549, v550, v551, v552, v553, v554, v555, v556) = (v497, v498, v499, v500, v501, v502, v503, v504, v593);
																									break 'b161;
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
																'b180: {
																	v557 = (v513 == 2u32);
																	if v557 {
																		'b186: {
																			v595 = (fp as u64).wrapping_add(49664);
																			core::ptr::copy((v192 as u64) as *const u8, (v595 as u64) as *mut u8, 24);
																			v597 = v512.wrapping_add(48u32);
																			v598 = (((v595 as u64)) as *const u64).read_unaligned();
																			v602 = (((v598.wrapping_add(((v597.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v603 = (((v595 as u64)) as *const u64).read_unaligned();
																			v607 = (((v603.wrapping_add(((v512.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v608 = (v602 == v607);
																			if v608 {
																				v628 = splat(if v608 { u32::MAX } else { 0 });
																				break 'b186;
																			} else {
																				v618 = (((v595 as u64)) as *const u64).read_unaligned();
																				v622 = (((v618.wrapping_add(((v597.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v625 = iee4f1b04313f30f0(cx, fp.wrapping_add(52224), v495, v595, v602, v607, ((((v622 & 255u32)) == 255u32)));
																				v626 = bsl_r(v495, v625, splat(if v608 { u32::MAX } else { 0 }));
																				v628 = v626;
																				break 'b186;
																			}
																		}
																		v629 = bsl_r(v495, v628, splat(if v557 { u32::MAX } else { 0 }));
																		v611 = v629;
																		break 'b180;
																	} else {
																		v611 = splat(if v557 { u32::MAX } else { 0 });
																		break 'b180;
																	}
																}
																v612 = v611;
																v613 = and_r(v495, v612);
																v615 = bsl_r(v613, add_r(v506, splat(1u32 as u32)), v506);
																(v520, v521, v522, v523, v524, v525, v526, v527, v528, v529) = (v548, v549, v550, v551, v552, v553, v554, v555, v556, v615);
																break 'b143;
															} else {
																(v520, v521, v522, v523, v524, v525, v526, v527, v528, v529) = (v497, v498, v499, v500, v501, v502, v503, v504, v505, v506);
																break 'b143;
															}
														}
														v530 = bic_r(v495, v147);
														v531 = any(&v530);
														if v531 {
															v631 = v496.wrapping_add(1u32);
															if v531 {
																if ((v631 < v451)) {
																	(v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506) = (v530, v631, v520, v521, v522, v523, v524, v525, v526, v527, v528, v529);
																	continue 'l119;
																} else {
																	(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v520, v521, v522, v523, v524, v525, v526, v527, v528, v529);
																	break 'b89;
																}
															} else {
																(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v520, v521, v522, v523, v524, v525, v526, v527, v528, v529);
																break 'b89;
															}
														} else {
															(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v520, v521, v522, v523, v524, v525, v526, v527, v528, v529);
															break 'b89;
														}
													}
												} else {
													(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
													break 'b89;
												}
											} else {
												(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
												break 'b89;
											}
										} else {
											(v476, v477, v478, v479, v480, v481, v482, v483, v484, v485) = (v433, v434, v435, v436, v437, v438, v439, v440, v441, v442);
											break 'b89;
										}
									}
								}
								v486 = bic_r(v431, v147);
								v487 = any(&v486);
								if v487 {
									v639 = v432.wrapping_add(1u32);
									if v487 {
										if ((v639 < v163)) {
											(v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v486, v639, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485);
											continue 'l73;
										} else {
											(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v476, v477, v478, v479, v480, v481, v482, v483, v485, v484);
											break 'b66;
										}
									} else {
										(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v476, v477, v478, v479, v480, v481, v482, v483, v485, v484);
										break 'b66;
									}
								} else {
									(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (v476, v477, v478, v479, v480, v481, v482, v483, v485, v484);
									break 'b66;
								}
							}
						} else {
							(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b66;
						}
					} else {
						(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b66;
					}
				}
				v468 = bic_r(v148, v147);
				v469 = any(&v468);
				if v469 {
					'b94: {
						v648 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v458));
						v650 = add_r(v648, mul_r(splat(4u32 as u32), v459));
						v652 = add_r(v650, mul_r(splat(4u32 as u32), v460));
						v654 = add_r(v652, mul_r(splat(4u32 as u32), v461));
						v656 = add_r(v654, mul_r(splat(4u32 as u32), v462));
						v658 = add_r(v656, mul_r(splat(4u32 as u32), v463));
						v660 = add_r(v658, mul_r(splat(4u32 as u32), v464));
						v662 = add_r(v660, mul_r(splat(4u32 as u32), v465));
						if v469 {
							if ((0u32 < v163)) {
								(v665, v666, v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683) = (v468, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v466, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l103: loop {
									'b120: {
										v685 = 2560u32.wrapping_add(24u32.wrapping_mul(v666));
										v688 = (((base_on(&v665, (v162.wrapping_add(((v685 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v692 = (((base_on(&v665, (v162.wrapping_add(((v685.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v696 = (((base_on(&v665, (v162.wrapping_add(((v685.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v696 != 0u32)) {
											v735 = bsl_r(v665, add_r(v667, splat(1u32 as u32)), v667);
											v736 = i50f9b62a55cfc998(cx, fp.wrapping_add(49664), v665, v98, v159, v666, 0u32);
											v737 = lo::<1, 2>(v736);
											v738 = i50f9b62a55cfc998(cx, fp.wrapping_add(49664), v665, v98, v159, v666, 1u32);
											v739 = lo::<1, 2>(v738);
											v740 = ceq_r(v668, splat(0u32 as u32));
											v742 = orr_r(v740, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v737.0[r]), vreinterpretq_s32_u32(v669.0[r])) }]));
											v743 = ceq_r(v737, v669);
											v747 = orr_r(v742, and_r(v743, clt_r(v739, v670)));
											v748 = and_r(v665, v747);
											v749 = bsl_r(v748, v737, v669);
											v750 = bsl_r(v748, v739, v670);
											v751 = bsl_r(v748, splat(v696 as u32), v668);
											(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v735, v751, v749, v750, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
											break 'b120;
										} else {
											v753 = any(&v665);
											if v753 {
												v755 = i40898caa32f0fdea(cx, fp.wrapping_add(49664), v665, v192, v666);
												if v753 {
													if ((0u32 < v692)) {
														(v758, v759, v760, v761, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772) = (v665, 0u32, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
														'l148: loop {
															'b175: {
																'b166: {
																	v773 = v688.wrapping_add(v759);
																	v778 = (((base_on(&v758, (v162.wrapping_add(((v165.wrapping_add(4u32.wrapping_mul(v773)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v782 = (((base_on(&v758, (v162.wrapping_add(((v778.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v783 = v778.wrapping_add(48u32);
																	v784 = ied531a178ae3f429(cx, fp.wrapping_add(49664), v758, v162, v778);
																	if v755 {
																		if ((v784 == 3u32)) {
																			(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v760, v761, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772);
																			break 'b175;
																		} else {
																			break 'b166;
																		}
																	} else {
																		break 'b166;
																	}
																}
																v812 = any(&v758);
																if v812 {
																	v815 = (v778.wrapping_add(8u32) as u64);
																	v817 = (((v162.wrapping_add(v815) as u64)) as *const u32).read_unaligned();
																	(v820, v821, v822) = (v758, 0u32, splat(4294967295u32 as u32));
																	'l185: loop {
																		'b199: {
																			v823 = any(&v820);
																			if v823 {
																				'b202: {
																					v851 = (v821 < 8u32);
																					if v851 {
																						v855 = bsl_r(v820, ceq_r(v822, splat(4294967295u32 as u32)), splat(if v851 { u32::MAX } else { 0 }));
																						v858 = v855;
																						break 'b202;
																					} else {
																						v858 = splat(if v851 { u32::MAX } else { 0 });
																						break 'b202;
																					}
																				}
																				v859 = v858;
																				v860 = and_r(v820, v859);
																				v861 = any(&v860);
																				if v861 {
																					'b220: {
																						if ((v817 != 0u32)) {
																							v871 = (((v162.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v821))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v871 == v817)) {
																								v875 = bsl_r(v860, splat(v821 as u32), v822);
																								v878 = v875;
																								break 'b220;
																							} else {
																								v878 = v822;
																								break 'b220;
																							}
																						} else {
																							v878 = v822;
																							break 'b220;
																						}
																					}
																					v879 = bic_r(v860, v147);
																					v880 = any(&v879);
																					if v880 {
																						v882 = v821.wrapping_add(1u32);
																						(v820, v821, v822) = (v879, v882, v878);
																						continue 'l185;
																					} else {
																						v825 = v878;
																						break 'b199;
																					}
																				} else {
																					v825 = v822;
																					break 'b199;
																				}
																			} else {
																				v825 = v822;
																				break 'b199;
																			}
																		}
																		'b209: {
																			v826 = bic_r(v758, v147);
																			if any(&v826) { (((v162.wrapping_add(((v778.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v825)[last(&v826)] as u32)); }
																			v831 = ceq_r(v825, splat(4294967295u32 as u32));
																			v832 = (v784 == 0u32);
																			v834 = and_r(v831, splat(if v832 { u32::MAX } else { 0 }));
																			v835 = and_r(v826, v834);
																			v837 = bsl_r(v835, add_r(v760, splat(1u32 as u32)), v760);
																			v840 = v162.wrapping_add(((v778.wrapping_add(28u32) as u64)));
																			v841 = (((base_on(&v826, (v840 as u64)) as u64)) as *const u32).read_unaligned();
																			v843 = cgt_r(splat(v841 as u32), v761);
																			v844 = and_r(v826, v843);
																			v845 = (((base_on(&v844, (v840 as u64)) as u64)) as *const u32).read_unaligned();
																			v846 = bsl_r(v844, splat(v845 as u32), v761);
																			v847 = i4d3ada8e43571ba4(cx, fp.wrapping_add(49664), v826, v162, v778);
																			v849 = bsl_r(v826, add_r(v762, splat(v847 as u32)), v762);
																			if v832 {
																				v886 = bsl_r(v826, add_r(v763, splat(1u32 as u32)), v763);
																				v888 = add_r(splat(v167 as u32), mul_r(splat(4u32 as u32), v763));
																				{ let i = words1(v888); stj_u32(v826, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v886, v764, v765, v766, v767, v768, v769, v770, v771, v772);
																				break 'b209;
																			} else {
																				if ((v784 == 1u32)) {
																					v908 = bsl_r(v826, add_r(v764, splat(1u32 as u32)), v764);
																					v910 = add_r(v648, mul_r(splat(4u32 as u32), v764));
																					{ let i = words1(v910); stj_u32(v826, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v908, v765, v766, v767, v768, v769, v770, v771, v772);
																					break 'b209;
																				} else {
																					'b226: {
																						v915 = (v784 == 2u32);
																						if v915 {
																							'b232: {
																								v917 = (fp as u64).wrapping_add(49664);
																								if any(&v826) { core::ptr::copy((v192 as u64) as *const u8, (v917 as u64) as *mut u8, 24); }
																								v919 = (((base_on(&v826, (v917 as u64)) as u64)) as *const u64).read_unaligned();
																								v923 = (((base_on(&v826, (v919.wrapping_add(((v783.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																								v924 = (((base_on(&v826, (v917 as u64)) as u64)) as *const u64).read_unaligned();
																								v926 = (((base_on(&v826, (v924.wrapping_add(v815) as u64)) as u64)) as *const u32).read_unaligned();
																								v927 = (v923 == v926);
																								if v927 {
																									v947 = splat(if v927 { u32::MAX } else { 0 });
																									break 'b232;
																								} else {
																									v937 = (((base_on(&v826, (v917 as u64)) as u64)) as *const u64).read_unaligned();
																									v941 = (((base_on(&v826, (v937.wrapping_add(((v783.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																									v944 = iee4f1b04313f30f0(cx, fp.wrapping_add(52224), v826, v917, v923, v926, ((((v941 & 255u32)) == 255u32)));
																									v945 = bsl_r(v826, v944, splat(if v927 { u32::MAX } else { 0 }));
																									v947 = v945;
																									break 'b232;
																								}
																							}
																							v948 = bsl_r(v826, v947, splat(if v915 { u32::MAX } else { 0 }));
																							v930 = v948;
																							break 'b226;
																						} else {
																							v930 = splat(if v915 { u32::MAX } else { 0 });
																							break 'b226;
																						}
																					}
																					'b240: {
																						v931 = v930;
																						v932 = and_r(v826, v931);
																						v933 = bic_r(v826, v931);
																						v934 = any(&v932);
																						if v934 {
																							v951 = bsl_r(v932, add_r(v765, splat(1u32 as u32)), v765);
																							v953 = add_r(v650, mul_r(splat(4u32 as u32), v765));
																							{ let i = words1(v953); stj_u32(v932, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v959 = v951;
																							break 'b240;
																						} else {
																							v959 = v765;
																							break 'b240;
																						}
																					}
																					v960 = any(&v933);
																					if v960 {
																						if v915 {
																							v965 = bsl_r(v933, add_r(v766, splat(1u32 as u32)), v766);
																							v967 = add_r(v650, mul_r(splat(4u32 as u32), v766));
																							{ let i = words1(v967); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v965, v767, v768, v769, v770, v771, v772);
																							break 'b209;
																						} else {
																							if ((v784 == 3u32)) {
																								v975 = bsl_r(v933, add_r(v767, splat(1u32 as u32)), v767);
																								v977 = add_r(v652, mul_r(splat(4u32 as u32), v767));
																								{ let i = words1(v977); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v975, v768, v769, v770, v771, v772);
																								break 'b209;
																							} else {
																								if ((v784 == 4u32)) {
																									v985 = bsl_r(v933, add_r(v768, splat(1u32 as u32)), v768);
																									v987 = add_r(v654, mul_r(splat(4u32 as u32), v768));
																									{ let i = words1(v987); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v985, v769, v770, v771, v772);
																									break 'b209;
																								} else {
																									if ((v784 == 5u32)) {
																										v995 = bsl_r(v933, add_r(v769, splat(1u32 as u32)), v769);
																										v997 = add_r(v656, mul_r(splat(4u32 as u32), v769));
																										{ let i = words1(v997); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v995, v770, v771, v772);
																										break 'b209;
																									} else {
																										if ((v784 == 6u32)) {
																											v1005 = bsl_r(v933, add_r(v770, splat(1u32 as u32)), v770);
																											v1007 = add_r(v658, mul_r(splat(4u32 as u32), v770));
																											{ let i = words1(v1007); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v769, v1005, v771, v772);
																											break 'b209;
																										} else {
																											if ((v784 == 7u32)) {
																												v1015 = bsl_r(v933, add_r(v771, splat(1u32 as u32)), v771);
																												v1017 = add_r(v660, mul_r(splat(4u32 as u32), v771));
																												{ let i = words1(v1017); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v769, v770, v1015, v772);
																												break 'b209;
																											} else {
																												v1023 = bsl_r(v933, add_r(v772, splat(1u32 as u32)), v772);
																												v1025 = add_r(v662, mul_r(splat(4u32 as u32), v772));
																												{ let i = words1(v1025); stj_u32(v933, splat(v773 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v769, v770, v771, v1023);
																												break 'b209;
																											}
																										}
																									}
																								}
																							}
																						}
																					} else {
																						(v895, v896, v897, v898, v899, v900, v901, v902, v903, v904) = (v763, v764, v959, v766, v767, v768, v769, v770, v771, v772);
																						break 'b209;
																					}
																				}
																			}
																		}
																		'b223: {
																			v905 = any(&v826);
																			if v905 {
																				if ((0u32 < v782)) {
																					(v1030, v1031) = (splat(v783 as u32), 0u32);
																					'l229: loop {
																						v1032 = add_r(v1030, splat(8u32 as u32));
																						v1035 = ld_u32((0u64.wrapping_add((v162 as u64))) as *const u8, ix_on(v826, v1032), 1);
																						v1040 = bsl_r(v826, add_r(v1030, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1035)))), v1030);
																						if v905 {
																							v1050 = v1031.wrapping_add(1u32);
																							if v905 {
																								if ((v1050 < v782)) {
																									(v1030, v1031) = (v1040, v1050);
																									continue 'l229;
																								} else {
																									v1042 = v1040;
																									break 'b223;
																								}
																							} else {
																								v1042 = v1040;
																								break 'b223;
																							}
																						} else {
																							v1042 = v1040;
																							break 'b223;
																						}
																					}
																				} else {
																					v1042 = splat(v783 as u32);
																					break 'b223;
																				}
																			} else {
																				v1042 = splat(v783 as u32);
																				break 'b223;
																			}
																		}
																		'b243: {
																			'b239: {
																				if ((v784 < 4u32)) {
																					if v755 {
																						break 'b243;
																					} else {
																						break 'b239;
																					}
																				} else {
																					break 'b239;
																				}
																			}
																			if ((v784 >= 4u32)) {
																				v1071 = if271fd500b5c7bc8(cx, fp.wrapping_add(49664), v826, v162, v778);
																				if v1071 {
																					break 'b243;
																				} else {
																					(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v837, v846, v849, v895, v896, v897, v898, v899, v900, v901, v902, v903, v904);
																					break 'b175;
																				}
																			} else {
																				(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v837, v846, v849, v895, v896, v897, v898, v899, v900, v901, v902, v903, v904);
																				break 'b175;
																			}
																		}
																		v1058 = add_r(v1042, splat(12u32 as u32));
																		v1060 = add64(splat64(v162 as u64), cat_w(v1058, R([vdupq_n_u32(0); 1])));
																		v1061 = ld_u32(base_on(&v826, 0u64.wrapping_add((v162 as u64))), ix_on(v826, v1058), 1);
																		{ let i = words1(v1058); stj_u32(v826, orr_r(v1061, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v837, v846, v849, v895, v896, v897, v898, v899, v900, v901, v902, v903, v904);
																		break 'b175;
																	}
																} else {
																	(v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803) = (v760, v761, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772);
																	break 'b175;
																}
															}
															v804 = bic_r(v758, v147);
															v805 = any(&v804);
															if v805 {
																v1076 = v759.wrapping_add(1u32);
																if v805 {
																	if ((v1076 < v692)) {
																		(v758, v759, v760, v761, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772) = (v804, v1076, v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803);
																		continue 'l148;
																	} else {
																		(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803);
																		break 'b120;
																	}
																} else {
																	(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803);
																	break 'b120;
																}
															} else {
																(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v791, v792, v793, v794, v795, v796, v797, v798, v799, v800, v801, v802, v803);
																break 'b120;
															}
														}
													} else {
														(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
														break 'b120;
													}
												} else {
													(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
													break 'b120;
												}
											} else {
												(v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730) = (v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683);
												break 'b120;
											}
										}
									}
									v731 = bic_r(v665, v147);
									v732 = any(&v731);
									if v732 {
										v1084 = v666.wrapping_add(1u32);
										if v732 {
											if ((v1084 < v163)) {
												(v665, v666, v667, v668, v669, v670, v671, v672, v673, v674, v675, v676, v677, v678, v679, v680, v681, v682, v683) = (v731, v1084, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729, v730);
												continue 'l103;
											} else {
												(v699, v700, v701, v702, v703, v704, v705) = (v714, v719, v718, v720, v715, v716, v717);
												break 'b94;
											}
										} else {
											(v699, v700, v701, v702, v703, v704, v705) = (v714, v719, v718, v720, v715, v716, v717);
											break 'b94;
										}
									} else {
										(v699, v700, v701, v702, v703, v704, v705) = (v714, v719, v718, v720, v715, v716, v717);
										break 'b94;
									}
								}
							} else {
								(v699, v700, v701, v702, v703, v704, v705) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b94;
							}
						} else {
							(v699, v700, v701, v702, v703, v704, v705) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b94;
						}
					}
					v706 = bic_r(v468, v147);
					v707 = any(&v706);
					if v707 {
						'b123: {
							v1092 = v162.wrapping_add(508u64);
							v1093 = i285db04d97d1a7b4(cx, fp.wrapping_add(49664), v706, v162, v163, true, v192);
							(((v1092 as u64)) as *mut u32).write_unaligned((words1(v1093)[last(&v706)] as u32));
							(((v162.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words1(v699)[last(&v706)] as u32));
							(((v162.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v700)[last(&v706)] as u32));
							(((v162.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v458)[last(&v706)] as u32));
							(((v166 as u64)) as *mut u32).write_unaligned(v167);
							(((v162.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned((words1(v459)[last(&v706)] as u32));
							(((v162.wrapping_add(548u64) as u64)) as *mut u32).write_unaligned((words1(v648)[last(&v706)] as u32));
							(((v162.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned((words1(v460)[last(&v706)] as u32));
							(((v162.wrapping_add(556u64) as u64)) as *mut u32).write_unaligned((words1(v650)[last(&v706)] as u32));
							(((v162.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned((words1(v461)[last(&v706)] as u32));
							(((v162.wrapping_add(564u64) as u64)) as *mut u32).write_unaligned((words1(v652)[last(&v706)] as u32));
							(((v162.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words1(v701)[last(&v706)] as u32));
							(((v162.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned((words1(v466)[last(&v706)] as u32));
							(((v162.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned((words1(v702)[last(&v706)] as u32));
							v1120 = v162.wrapping_add(576u64);
							(((v1120 as u64)) as *mut u32).write_unaligned((words1(add_r(v462, v463))[last(&v706)] as u32));
							(((v162.wrapping_add(580u64) as u64)) as *mut u32).write_unaligned((words1(v654)[last(&v706)] as u32));
							v1125 = v162.wrapping_add(592u64);
							(((v1125 as u64)) as *mut u32).write_unaligned((words1(add_r(v464, v465))[last(&v706)] as u32));
							(((v162.wrapping_add(596u64) as u64)) as *mut u32).write_unaligned((words1(v658)[last(&v706)] as u32));
							(((v162.wrapping_add(600u64) as u64)) as *mut u32).write_unaligned((words1(v467)[last(&v706)] as u32));
							(((v162.wrapping_add(604u64) as u64)) as *mut u32).write_unaligned((words1(v662)[last(&v706)] as u32));
							v1135 = cne_r(v703, splat(0u32 as u32));
							v1136 = and_r(v706, v1135);
							v1137 = any(&v1136);
							if v1137 {
								(((v162.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v703)[last(&v1136)] as u32));
								(((v162.wrapping_add(500u64) as u64)) as *mut i32).write_unaligned((words1(v704)[last(&v1136)] as i32));
								(((v162.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words1(v705)[last(&v1136)] as u32));
								break 'b123;
							} else {
								break 'b123;
							}
						}
						v1148 = v124.wrapping_add(412u64);
						v1149 = (((v186 as u64)) as *const u32).read_unaligned();
						(((v1148 as u64)) as *mut u32).write_unaligned(v1149.wrapping_sub(320u32));
						v1153 = cne_r(v699, splat(0u32 as u32));
						v1154 = and_r(v706, v1153);
						v1155 = any(&v1154);
						if v1155 {
							(((v125 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v703))[last(&v1154)] as u32));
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
				return ;
			}
		}
	}
}

/// `rel_create`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i612676fc2cf89dad(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v98: R<2>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v35: R<1>;
	let mut v37: u32;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v38: R<1>;
	let mut v71: u32;
	let mut v61: u32;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v80: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v86: u64;
	let mut v89: R<1>;
	let mut v93: R<1>;
	'b5: {
		v2 = k;
		v95 = fla((fp as u64).wrapping_add(0), 4);
		v96 = (fp as u64).wrapping_add(0);
		v98 = add64(v95, splat64(a3.wrapping_sub(v96) as u64));
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i78b053b30664297c(cx, fp.wrapping_add(3584), v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				if v31 {
					if ((0u32 < v25)) {
						v37 = 0u32;
						'l9: loop {
							v38 = add_r(v26, splat(v37 as u32));
							{ let i = words1(v38); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v61 = v37.wrapping_add(8u32);
								if v31 {
									if ((v61 < v25)) {
										v37 = v61;
										continue 'l9;
									} else {
										break 'b8;
									}
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b14: {
				v43 = add_r(v26, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v43, 1, v30, splat(a4 as u32));
				v47 = add_r(v26, splat(208u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v47, 1, v30, splat(4294967295u32 as u32));
				v53 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
				v54 = (a5 == 4294967295u32);
				if v54 {
					v71 = 0u32;
					break 'b14;
				} else {
					v71 = a5;
					break 'b14;
				}
			}
			'b21: {
				stg_u16_o((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)) as *mut u8, v26, 1, v30, splat(((v71 as u16)) as u32));
				v74 = add_r(v26, splat(32u32 as u32));
				v76 = add64(splat64(a0 as u64), cat_w(v74, R([vdupq_n_u32(0); 1])));
				if v54 {
					v80 = 0u32;
					break 'b21;
				} else {
					v80 = 1u32;
					break 'b21;
				}
			}
			stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v74, 1, v30, splat(v80 as u32));
			v82 = add_r(v26, splat(40u32 as u32));
			v83 = add_r(v26, splat(256u32 as u32));
			v84 = if2438233898a5a31(cx, fp.wrapping_add(3584), v30, a6);
			i2ecfe53d28f82c5c(cx, fp.wrapping_add(3584), v30, a0, v82, v83, a3, a4, v84);
			v86 = (fp as u64).wrapping_add(2560);
			core::ptr::write_bytes((v86 as u64) as *mut u8, 0, 4);
			(((v86 as u64)) as *mut u32).write_unaligned(4u32);
			v89 = add_r(v26, splat(72u32 as u32));
			ia105cace2fd77174(cx, fp.wrapping_add(3584), v30, a0, v89, add_r(v83, splat(a4.wrapping_mul(776u32) as u32)), v86, 1u32, 6u32);
			v93 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v35 = v93;
			break 'b5;
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `anti_rows_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i612f8c1b55d7110d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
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
				v69 = i87057725da760e23(cx, fp.wrapping_add(27136), v61, v67);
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
								v143 = ieaf0a433574a0940(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61421af29bae1d6b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 15] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 15] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 15] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i7b98405f90da88e1(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v22 = i4f883250c1c0d909(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = iea0c61a83f158902(cx, fp.wrapping_add(0), v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `wv_lost`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i616a8e30c11d728b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: u32;
	let mut v25: bool;
	let mut v28: bool;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = i0d002e70103d940f(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3, a4);
			v25 = (v24 == 4294967295u32);
			v28 = v25;
			break 'b3;
		} else {
			v28 = v22;
			break 'b3;
		}
	}
	return v28;
}

/// `consolidate_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6180f14fa7b23dad(cx: Cx) {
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
	i61209eb989c0e086(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i619b847ead3a3cb2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v78: R<1>;
	'b5: {
		v7 = k;
		v11 = 0u32;
		v15 = (l64(a0)[first(&v7) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v7, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = lda_u32(add64(a0, splat64(12u64 as u64)), v7);
				v24 = lda_u32(add64(a0, splat64(16u64 as u64)), v7);
				v26 = cge_r(a1, v24);
				v27 = and_r(v7, v26);
				v28 = bic_r(v7, v26);
				v29 = any(&v27);
				if v29 {
					v36 = lda_u32(add64(a0, splat64(8u64 as u64)), v27);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat(v11 as u32);
					break 'b6;
				}
			}
			v40 = any(&v28);
			if v40 {
				v42 = i28bc07bbee29c4ca(cx, fp.wrapping_add(1536), v28, a0);
				v43 = cat_w(a1, R([vdupq_n_u32(0); 1]));
				v44 = cat_w(v22, R([vdupq_n_u32(0); 1]));
				v45 = mul64(v43, v44);
				v47 = ceq_r(v22, splat(0u32 as u32));
				v48 = bic_r(v28, v47);
				v50 = cge_r(v22, splat(64u32 as u32));
				v51 = bic_r(v48, v50);
				v52 = (!0u64);
				v56 = bsl_w(v48, bsl_w(v51, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v44), splat(63))), splat64(1u64 as u64)), splat64(v52 as u64)), splat64(0u64 as u64));
				v58 = lo::<1, 2>(shr64(v45, (6u64 as u32) % 64));
				v60 = lo::<1, 2>(and_r(v45, splat64(63u64 as u64)));
				v61 = mul_r(splat(8u32 as u32), v58);
				v64 = lda_u64_o(add64(v42, cat_w(v61, R([vdupq_n_u32(0); 1]))), v28);
				v68 = lda_u64_o(add64(v42, cat_w(add_r(v61, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v28);
				v70 = shrv64(v64, and_r(lo::<1, 2>(cat_w(v60, R([vdupq_n_u32(0); 1]))), splat(63)));
				v71 = shl64(v68, (1u64 as u32) % 64);
				v78 = bsl_r(v28, (lo::<1, 2>(and_r(orr_r(v70, shlv64(v71, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v60), R([vdupq_n_u32(0); 1]))), splat(63)))), v56))), v39);
				v33 = v78;
				break 'b5;
			} else {
				v33 = v39;
				break 'b5;
			}
		} else {
			v31 = i07db4b5fb68b66e9(cx, fp.wrapping_add(0), v7, v15, a1);
			v33 = v31;
			break 'b5;
		}
	}
	return v33;
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61b7942c8abcc2f8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i8826a290274a605c(cx, fp.wrapping_add(3584), v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = id298e38941aafb09(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = if72f5f669a7dce95(cx, fp.wrapping_add(3584), v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i73c3512c0f595f70(cx, fp.wrapping_add(3584), v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61f8bb768ffafca5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: i64;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), splat64(v13 as u64));
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<1, 2>(({ let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); let mut _o = [0u64; 16]; let mut _m = bits(&v18); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64); } r64(_o) }))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words1(v29)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(a3)[last(&v0)] as u32));
	return ;
}

/// `wv_gscan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i620458f73b5a1d84(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v6: R<1>;
	let mut v70: u32;
	let mut v24: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v48: i64;
	let mut v49: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v62: u32;
	let mut v67: i64;
	let mut v77: u32;
	let mut v82: u32;
	let mut v83: u32;
	'b3: {
		v6 = k;
		if ((a3 == 4294967295u32)) {
			v70 = 0u32;
			break 'b3;
		} else {
			v24 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v31 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v24.wrapping_mul(a2).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v31 != 1610612737u32)) {
				v70 = 0u32;
				break 'b3;
			} else {
				v36 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v38 = 384u32.wrapping_add(16u32.wrapping_mul(v36));
				v40 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v43 = v38.wrapping_add(8u32.wrapping_mul(v40).wrapping_mul(a3));
				v48 = (((a0.wrapping_add(((v43.wrapping_add(8u32.wrapping_mul(a4)) as u64))) as u64)) as *const i64).read_unaligned();
				v49 = 4u32.wrapping_mul(a3);
				v55 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v49.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v56 = (v55 as u64);
				v62 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v49.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v67 = v48.wrapping_add(((((v56 | (((v62 as u64)).wrapping_shl(32u64 as u32)))) as i64)));
				if ((v48 == v67)) {
					v70 = 0u32;
					break 'b3;
				} else {
					'b10: {
						if ((v48 != (0i64 as i64))) {
							v77 = 1u32;
							break 'b10;
						} else {
							v77 = 0u32;
							break 'b10;
						}
					}
					'b13: {
						if ((v67 != (0i64 as i64))) {
							v82 = 1u32;
							break 'b13;
						} else {
							v82 = 0u32;
							break 'b13;
						}
					}
					v83 = v77.wrapping_add(v82);
					v70 = v83;
					break 'b3;
				}
			}
		}
	}
	return v70;
}

/// `consolidate_ranges_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i622faf802bc4b4c8(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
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
				v69 = i87057725da760e23(cx, fp.wrapping_add(27136), v61, v67);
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
								v143 = ic4bef82b5e45f5f6(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

