//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `sk_sat_mul`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22c8d78a84e7e239(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_shr(32u64 as u32);
		v8 = (a0 & 4294967295u64);
		v9 = shr64(a1, (32u64 as u32) % 64);
		v10 = and_r(a1, splat64(4294967295u64 as u64));
		v11 = (v7 != 0u64);
		if v11 {
			v13 = ne64(v9, splat64(0u64 as u64));
			v16 = v13;
			break 'b3;
		} else {
			v16 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	'b6: {
		v17 = v16;
		v18 = and_r(v2, v17);
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = mul64(splat64(v7 as u64), v10);
			v24 = add64(v22, mul64(splat64(v8 as u64), v9));
			v26 = lt64(splat64(4294967295u64 as u64), v24);
			v27 = and_r(v19, v26);
			v28 = orr_r(v18, v27);
			v29 = bic_r(v19, v28);
			v30 = mul64(splat64(v8 as u64), v10);
			v32 = add64(v30, shl64(v24, (32u64 as u32) % 64));
			v34 = lt64(v32, v30);
			v35 = bic_r(v29, v34);
			v37 = bsl_w(v29, bsl_w(v35, v32, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
			v40 = v37;
			break 'b6;
		} else {
			v40 = splat64(18446744073709551615u64 as u64);
			break 'b6;
		}
	}
	return v40;
}

/// `merge_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22cf50557e844694(cx: Cx) {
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
	iebb740ad7cda99df(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `due_to_merge`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22d5da511fc548f1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: u32;
	let mut v24: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u64;
	let mut v36: u32;
	let mut v37: bool;
	'b4: {
		v2 = k;
		if ((a1 != 4294967295u32)) {
			(v12, v13, v14) = (a1, a2, 1u32);
			'l3: loop {
				v15 = if157af20bb01d583(cx, fp.wrapping_add(10752), v2, a0, v12);
				v17 = (((v15.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
				v19 = (((v15.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v20 = v17.wrapping_add(v19);
				if ((v13 <= v20.checked_div(2u32).unwrap_or(0))) {
					v24 = v14;
					break 'b4;
				} else {
					v29 = v13.wrapping_add(v20);
					v30 = v14.wrapping_add(1u32);
					v31 = (fp as u64).wrapping_add(7424);
					i884e77aa3c4c70b9(cx, fp.wrapping_add(10752), v2, a0, v12);
					v33 = (fp as u64).wrapping_add(19456);
					core::ptr::copy((v33 as u64) as *const u8, (v31 as u64) as *mut u8, 80);
					v36 = (((v31.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v37 = any(&v2);
					if v37 {
						if ((v36 != 4294967295u32)) {
							(v12, v13, v14) = (v36, v29, v30);
							continue 'l3;
						} else {
							v24 = v30;
							break 'b4;
						}
					} else {
						v24 = v30;
						break 'b4;
					}
				}
			}
		} else {
			v24 = 1u32;
			break 'b4;
		}
	}
	return v24;
}

/// `px_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22f81556ba729471(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v56: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v78: R<1>;
	let mut v87: u32;
	v0 = k;
	v15 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = lda_u32_o(add64(a0, cat_w(v15, R([vdupq_n_u32(0); 1]))), v0);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v30 = add_r(v15, splat(4u32 as u32));
					v31 = 5u32.wrapping_mul(v21);
					v37 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 1]))), v26);
					v39 = cne_r(v37, a2);
					v40 = and_r(v26, v39);
					v41 = bic_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 1]))), v41);
						v56 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 1]))), v41);
						v62 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 1]))), v41);
						v63 = i604464c446be6233(cx, fp.wrapping_add(3584), v41, a3, a4, a2, v50);
						v70 = add64(a0, cat_w(add_r(v62, mul_r(splat(4u32 as u32), and_r(and_r(v63, sub_r(v56, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 1])));
						v72 = { let mut b = bits(&v41); let mut o = [0; 16]; if b != 0 { let a = l64(v70); let xs = words1(add_r(a4, splat(1u32 as u32)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						v78 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(4u32)) as u32)), R([vdupq_n_u32(0); 1]))), v41);
						sta_u32(add64(a0, cat_w(add_r(v78, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v41, v72);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				if v27 {
					v87 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v87);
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

/// `consolidate_encsum_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2337cece38b70151(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	ia85c20f27f0a73a0(cx, fp.wrapping_add(56832), v5);
	v51 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = iaa5f307f01ec3341(cx, fp.wrapping_add(56832), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = id1ba8af78dbc54b1(cx, fp.wrapping_add(56832), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 216);
				v101 = fla((fp as u64).wrapping_add(26880), 216);
				ic6a5475b0c9c1c51(cx, fp.wrapping_add(56832), v97, v48, v62, v65, true);
				v103 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v97, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v97, 216);
				v107 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = fla((fp as u64).wrapping_add(33792), 64);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = if157af20bb01d583(cx, fp.wrapping_add(56832), v97, v48, v110);
				v112 = fla((fp as u64).wrapping_add(35840), 64);
				i1219f4e163914fc0(cx, fp.wrapping_add(56832), v97, v111, v107);
				v114 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v97, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v97, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = if157af20bb01d583(cx, fp.wrapping_add(56832), v97, v48, v117);
				v119 = fla((fp as u64).wrapping_add(38144), 104);
				v121 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v122 = if157af20bb01d583(cx, fp.wrapping_add(56832), v97, v48, v121);
				v123 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v97, 64);
				v125 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v127 = lda_u32_o(add64(v125, splat64(4u64 as u64)), v97);
				v128 = fla((fp as u64).wrapping_add(41472), 104);
				iea6c90fe3d9a016d(cx, fp.wrapping_add(56832), v97, splat64(v122 as u64), v100, v127);
				v130 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(82944), &v97, 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v97, 104);
				v133 = fla((fp as u64).wrapping_add(44800), 360);
				iaf200d877c5cef32(cx, fp.wrapping_add(56832), v97, v100, v108, splat64(v118 as u64), v119);
				v135 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v97, 360);
				ib0d4c6bc7d2baa24(cx, fp.wrapping_add(56832), v97, v133, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `sk_rank_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i233de985ca919ea7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v6: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<1>;
	v6 = k;
	v17 = i2c64bfe8a08053a5(cx, fp.wrapping_add(2560), v6, 0u64, 0u32, a1);
	v18 = a0.wrapping_add(51536u64);
	v20 = lo::<1, 2>(shr64(v17, (56u64 as u32) % 64));
	v22 = orr_r(shl64(v17, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v24, v25, v26) = (v6, v22, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v47 = eq64(and_r(v25, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v48 = and_r(v24, v47);
				v49 = any(&v48);
				if v49 {
					v53 = bsl_w(v48, shl64(v25, (1u64 as u32) % 64), v25);
					v55 = bsl_r(v48, add_r(v26, splat(1u32 as u32)), v26);
					(v24, v25, v26) = (v48, v53, v55);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v29 = add_r(v26, splat(1u32 as u32));
		v30 = mul_r(v20, splat(32u32 as u32));
		v32 = clt_r(v29, splat(32u32 as u32));
		v33 = bic_r(v6, v32);
		v36 = sub_r(add_r(v30, bsl_r(v33, splat(32u32 as u32), v29)), splat(1u32 as u32));
		v39 = add64(splat64(v18 as u64), mul64(cat_w(v36, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v40 = (a2 as u32);
		v41 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v18 as u64))) as *const u32, v36.0[r], v6.0[r]) }]);
		{ let (v, ix, km): (R<1>, R<1>, R<1>) = (add_r(v41, splat(v40 as u32)), v36, v6); for r in 0..1 { scatter_u32((0u64.wrapping_add((v18 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
		return ;
	}
}

/// `merge_encsum`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i238126c448cdf572(cx: Cx) {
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
	if7eb714b5f4c65f5(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2396c7b44d56350e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	'b3: {
		v16 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v38 = i0b84bdd3a2245e88(cx, fp.wrapping_add(11264), v16, a0, a1);
		v39 = i4cbf9e5a828a700a(cx, fp.wrapping_add(11264), v16, a0);
		v41 = lda_u32(add64(v38, splat64(328u64 as u64)), v16);
		v43 = ceq_r(v41, splat(810440018u32 as u32));
		v44 = and_r(v16, v43);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(v38, splat64(64u64 as u64)), v44);
			v49 = ceq_r(v48, splat(809911634u32 as u32));
			v50 = v49;
			v51 = and_r(v44, v50);
			v53 = lda_u32(add64(v38, splat64(68u64 as u64)), v51);
			v56 = and_r(v49, cgt_r(v53, splat(0u32 as u32)));
			v57 = and_r(v44, v56);
			v58 = bic_r(v44, v56);
			v60 = lda_u32(add64(v38, splat64(72u64 as u64)), v57);
			v61 = bsl_r(v58, splat(4294967295u32 as u32), v60);
			v62 = iaaaa365cca1b5627(cx, fp.wrapping_add(11264), v44, a0, v61);
			v64 = lda_u32(add64(v38, splat64(336u64 as u64)), v44);
			v66 = lda_u32(add64(v38, splat64(332u64 as u64)), v44);
			v68 = clt_r(v64, v66);
			v69 = bic_r(v44, v68);
			v71 = add_r(v62, bsl_r(v69, v66, v64));
			v72 = add64(v38, splat64(344u64 as u64));
			v73 = lda_u32(v72, v44);
			v75 = lda_u32(add64(v38, splat64(348u64 as u64)), v44);
			v76 = add64(v72, splat64(48u64 as u64));
			v77 = fla((fp as u64).wrapping_add(8704), 80);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v76, |j| (((fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v62, |j| (((fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v71, |j| (((fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v61, |j| (((fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v73, |j| (((fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v75, |j| (((fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u8(v44, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, splat64(v39 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			v106 = v44;
			break 'b3;
		} else {
			v106 = v19;
			break 'b3;
		}
	}
	v107 = bic_r(v16, v106);
	v108 = any(&v107);
	if v108 {
		v111 = lda_u64(add64(v38, splat64(336u64 as u64)), v107);
		v113 = add64(v38, v111);
		v115 = lda_u64(add64(v38, splat64(344u64 as u64)), v107);
		v117 = add64(v38, v115);
		v119 = lda_u64(add64(v38, splat64(352u64 as u64)), v107);
		v121 = add64(v38, v119);
		v123 = lda_u32(add64(v113, splat64(8u64 as u64)), v107);
		v125 = lda_u32(add64(v38, splat64(444u64 as u64)), v107);
		v126 = cne_r(v125, splat(0u32 as u32));
		v127 = v126;
		v128 = and_r(v107, v127);
		v129 = add64(v38, splat64(392u64 as u64));
		v130 = lda_u64(v129, v128);
		v133 = and_r(v126, ne64(v130, splat64(0u64 as u64)));
		v134 = and_r(v107, v133);
		v135 = bic_r(v107, v133);
		v136 = lda_u64(v129, v134);
		v139 = bsl_w(v135, splat64(0u64 as u64), add64(v38, v136));
		v140 = i0b2193af1fc4d275(cx, fp.wrapping_add(11264), v107, v38);
		v142 = lda_u32(add64(v113, splat64(4u64 as u64)), v107);
		v145 = cne_r(and_r(v142, splat(64u32 as u32)), splat(0u32 as u32));
		v146 = and_r(v107, v145);
		v147 = bic_r(v107, v145);
		v149 = lda_u32(add64(v113, splat64(208u64 as u64)), v146);
		v150 = bsl_r(v147, splat(4294967295u32 as u32), v149);
		v151 = add64(v38, splat64(432u64 as u64));
		v152 = lda_u32(v151, v107);
		v154 = lda_u32(add64(v38, splat64(436u64 as u64)), v107);
		v155 = add64(v151, splat64(48u64 as u64));
		v156 = fla((fp as u64).wrapping_add(8704), 80);
		stj_u64(v107, v113, |j| (((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v117, |j| (((fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v121, |j| (((fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v155, |j| (((fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v139, |j| (((fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v125, |j| (((fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v123, |j| (((fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v140, |j| (((fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v150, |j| (((fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v152, |j| (((fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v154, |j| (((fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, splat64(v39 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	} else {
		return ;
	}
}

/// `po_line_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23d377dd4fe0ecbc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: R<1>) {
	let mut v3: R<1>;
	let mut v31: u32;
	let mut v33: u32;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v50: R<1>;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v83: R<1>;
	let mut v111: R<1>;
	let mut v84: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	'b3: {
		v3 = k;
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v36 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, a5), 1);
		v38 = sx64(v36);
		v39 = add_r(a5, splat(4u32 as u32));
		v42 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v39), 1);
		v44 = sx64(v42);
		if ((v31 == 4294967295u32)) {
			v50 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v48 = i7578688c1a1c0bea(cx, fp.wrapping_add(12800), v3, a0, v31, v38, v44);
			v50 = v48;
			break 'b3;
		}
	}
	'b6: {
		v52 = ceq_r(v50, splat(4294967295u32 as u32));
		v53 = bic_r(v3, v52);
		v54 = any(&v53);
		if v54 {
			v56 = ia1004872f846412e(cx, fp.wrapping_add(22528), v53, a0, splat(v31 as u32), v50);
			v57 = fla((fp as u64).wrapping_add(19200), 80);
			i2396c7b44d56350e(cx, fp.wrapping_add(22528), v53, a0, v56);
			v59 = fla((fp as u64).wrapping_add(31232), 80);
			cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(31232), &v53, 80);
			v61 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(22528), v53, v57, v50, splat(2u32 as u32));
			v62 = bsl_w(v53, v61, splat64((0i64 as i64) as u64));
			v65 = v62;
			break 'b6;
		} else {
			v65 = splat64((0i64 as i64) as u64);
			break 'b6;
		}
	}
	v66 = add_r(a5, splat(20u32 as u32));
	v69 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v66), 1);
	v71 = ceq_r(v69, splat(2u32 as u32));
	v72 = bic_r(v3, v71);
	v73 = bsl_r(v72, splat(0u32 as u32), splat(1u32 as u32));
	v75 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v76 = i7327b663bccee9be(cx, fp.wrapping_add(12800), v3, a0, v38, v44, true, (0i64 as i64), (0i64 as i64));
	(v78, v79, v80) = (v3, v76, splat(0u32 as u32));
	'l7: loop {
		'b12: {
			v81 = any(&v78);
			if v81 {
				v105 = cne_r(v79, splat(4294967295u32 as u32));
				v106 = and_r(v78, v105);
				v107 = any(&v106);
				if v107 {
					v111 = bsl_r(v106, add_r(v80, splat(1u32 as u32)), v80);
					if v107 {
						v114 = ia1004872f846412e(cx, fp.wrapping_add(30208), v106, a0, splat(v33 as u32), v79);
						v115 = fla((fp as u64).wrapping_add(26880), 80);
						i2396c7b44d56350e(cx, fp.wrapping_add(30208), v106, a0, v114);
						v117 = fla((fp as u64).wrapping_add(38912), 80);
						cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v106, 80);
						v119 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(30208), v106, v115, v79, splat(2u32 as u32));
						v120 = ia1004872f846412e(cx, fp.wrapping_add(30208), v106, a0, splat(v33 as u32), v79);
						i2396c7b44d56350e(cx, fp.wrapping_add(30208), v106, a0, v120);
						cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v106, 80);
						v123 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(30208), v106, v115, v79, splat(3u32 as u32));
						v124 = ifc602a9740f3b305(cx, fp.wrapping_add(12800), v106, a0, v38, v44, splat(if false { u32::MAX } else { 0 }), v119, v123);
						(v78, v79, v80) = (v106, v124, v111);
						continue 'l7;
					} else {
						v83 = v111;
						break 'b12;
					}
				} else {
					v83 = v80;
					break 'b12;
				}
			} else {
				v83 = v80;
				break 'b12;
			}
		}
		v84 = fla((fp as u64).wrapping_add(10752), 64);
		stj_u64(v3, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add(0u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u64(v3, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add(8u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u64(v3, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(10752).wrapping_add(16u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u64(v3, v38, |j| (((fp as u64).wrapping_add(10752).wrapping_add(24u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u64(v3, v44, |j| (((fp as u64).wrapping_add(10752).wrapping_add(32u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u64(v3, v65, |j| (((fp as u64).wrapping_add(10752).wrapping_add(40u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u32(v3, v73, |j| (((fp as u64).wrapping_add(10752).wrapping_add(48u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u32(v3, v83, |j| (((fp as u64).wrapping_add(10752).wrapping_add(52u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		stj_u32(v3, v75, |j| (((fp as u64).wrapping_add(10752).wrapping_add(56u64)).wrapping_add(j as u64 * 64)) as *mut u8);
		return ;
	}
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i240a3f99c336652d(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v14: R<1>;
	let mut v57: u32;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v85: u32;
	let mut v89: u32;
	let mut v93: u64;
	let mut v96: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v106: u32;
	let mut v107: bool;
	let mut v114: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v119: R<1>;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v150: u32;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: u32;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u64;
	let mut v213: u64;
	let mut v217: u32;
	let mut v219: R<1>;
	let mut v221: u32;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v274: R<1>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v297: R<1>;
	let mut v298: u32;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v299: bool;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v444: u32;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v339: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v352: R<1>;
	let mut v353: R<2>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v312: R<2>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v368: R<1>;
	let mut v369: u32;
	let mut v362: R<1>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v318: u32;
	let mut v321: R<2>;
	let mut v370: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v473: u32;
	let mut v474: u64;
	let mut v475: u64;
	let mut v477: R<1>;
	let mut v480: R<1>;
	let mut v482: R<2>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v488: R<1>;
	let mut v494: R<1>;
	let mut v500: R<1>;
	let mut v506: R<1>;
	let mut v512: R<1>;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v520: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<2>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v405: R<1>;
	let mut v406: u32;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v538: R<2>;
	let mut v539: R<1>;
	let mut v542: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v392: R<2>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v372: R<1>;
	let mut v375: R<2>;
	let mut v384: R<1>;
	let mut v407: bool;
	let mut v403: R<1>;
	let mut v547: R<1>;
	let mut v549: R<2>;
	let mut v554: R<1>;
	let mut v560: R<1>;
	let mut v577: R<1>;
	let mut v581: R<1>;
	let mut v582: R<2>;
	let mut v585: R<1>;
	let mut v586: u32;
	let mut v398: u32;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v565: u32;
	let mut v566: u64;
	let mut v567: R<2>;
	let mut v569: R<1>;
	let mut v587: bool;
	let mut v427: R<2>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v409: R<1>;
	let mut v412: R<2>;
	let mut v575: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: bool;
	let mut v433: u32;
	let mut v599: R<2>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: bool;
	let mut v605: u32;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v621: R<2>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v632: u32;
	let mut v633: u64;
	let mut v634: R<2>;
	let mut v635: u64;
	let mut v640: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: bool;
	let mut v658: u32;
	let mut v659: u64;
	let mut v660: u32;
	let mut v661: u64;
	let mut v663: u32;
	v14 = k;
	v57 = 0u32;
	v75 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3 as u64)) as *const u32).read_unaligned();
	v79 = (fp as u64).wrapping_add(7936);
	v80 = (fp as u64).wrapping_add(13568);
	ia85c20f27f0a73a0(cx, fp.wrapping_add(33280), v14);
	v82 = (fp as u64).wrapping_add(50176);
	core::ptr::copy((v82 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	core::ptr::copy((v80 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	v85 = iaa5f307f01ec3341(cx, fp.wrapping_add(33280), v14, a27);
	if ((v85 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v89 = id1ba8af78dbc54b1(cx, fp.wrapping_add(33280), v14, v85);
			v93 = a1.wrapping_add((((v85.wrapping_mul(v75) as u64)).wrapping_mul(4u64)));
			v96 = a2.wrapping_add(((v85.wrapping_mul(v77) as u64)));
			v102 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v103 = a4.wrapping_add(v102);
			v104 = a5.wrapping_add(v102);
			v106 = (((v104.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v107 = (v106 != 0u32);
			if v107 {
				v114 = v107;
				break 'b5;
			} else {
				v111 = (((v104.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v112 = (v111 != 0u32);
				v114 = v112;
				break 'b5;
			}
		}
		if v114 {
			return ;
		} else {
			v119 = add_r(splat(a27.wrapping_sub(v89).wrapping_mul(16u32) as u32), a28);
			v124 = (((v103.wrapping_add((((0u32.wrapping_add(v78) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v126 = cge_r(v119, splat(v124 as u32));
			v127 = and_r(v14, v126);
			v128 = bic_r(v14, v127);
			v129 = any(&v128);
			if v129 {
				v132 = (((v93.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v133 = if157af20bb01d583(cx, fp.wrapping_add(33280), v128, v79, v132);
				v135 = (((v93.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v136 = if157af20bb01d583(cx, fp.wrapping_add(33280), v128, v79, v135);
				v138 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v139 = if157af20bb01d583(cx, fp.wrapping_add(33280), v128, v79, v138);
				v141 = (((v93.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v142 = if157af20bb01d583(cx, fp.wrapping_add(33280), v128, v79, v141);
				v144 = (((v93.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v145 = if157af20bb01d583(cx, fp.wrapping_add(33280), v128, v79, v144);
				v147 = (((v93.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v148 = if157af20bb01d583(cx, fp.wrapping_add(33280), v128, v79, v147);
				v149 = v145.wrapping_add(324u64);
				v150 = (((v149 as u64)) as *const u32).read_unaligned();
				v154 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v150 as u32), v119), splat(3u32 as u32))));
				v157 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v128, v154), 1);
				v160 = cne_r(R([{ let r = 0usize; vshlq_u32(v157.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(6u32 as u32));
				v161 = and_r(v128, v160);
				v162 = orr_r(v127, v161);
				v163 = bic_r(v128, v162);
				v164 = any(&v163);
				if v164 {
					v167 = (((v96 as u64)) as *const u32).read_unaligned();
					v169 = (((v96.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v170 = i125c112105e79c55(cx, fp.wrapping_add(33280), v163, v133, v142, v145, v119, v167);
					v171 = i1504e7d70a0439ed(cx, fp.wrapping_add(33280), v163, v133, v142, v145, v119, v167, v169);
					v172 = cne_r(v171, splat(4294967295u32 as u32));
					v174 = and_r(v172, cne_r(v171, splat(4294967294u32 as u32)));
					v176 = and_r(v174, cne_r(v171, splat(4294967293u32 as u32)));
					v180 = ceq_r(and_r(v176, cne_r(v171, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
					v181 = and_r(v163, v180);
					v182 = orr_r(v162, v181);
					v183 = bic_r(v163, v182);
					v184 = any(&v183);
					if v184 {
						'b18: {
							v187 = (((v149 as u64)) as *const u32).read_unaligned();
							v191 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v187 as u32), v119), splat(0u32 as u32))));
							v194 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v183, v191), 1);
							v195 = icb3a7474af1c4043(cx, fp.wrapping_add(33280), v183, v133, v194, v167);
							v196 = and_r(v157, splat(268435455u32 as u32));
							v197 = add_r(v195, splat(8u32 as u32));
							v200 = ldg_u32_o((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v183, v197), 1);
							v201 = (fp as u64).wrapping_add(23552);
							v202 = v93.wrapping_add(56u64);
							v203 = (((v202 as u64)) as *const u32).read_unaligned();
							v204 = if157af20bb01d583(cx, fp.wrapping_add(33280), v183, v79, v203);
							v205 = v93.wrapping_add(60u64);
							v206 = (((v205 as u64)) as *const u32).read_unaligned();
							v207 = if157af20bb01d583(cx, fp.wrapping_add(33280), v183, v79, v206);
							v209 = (((v93.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v210 = if157af20bb01d583(cx, fp.wrapping_add(33280), v183, v79, v209);
							v211 = (fp as u64).wrapping_add(25344);
							i6424614b7686e908(cx, fp.wrapping_add(33280), v183, v93, v204, v207, 5u32, v169, 2u32, v210);
							v213 = (fp as u64).wrapping_add(36864);
							core::ptr::copy((v213 as u64) as *const u8, (v211 as u64) as *mut u8, 56);
							core::ptr::copy((v211 as u64) as *const u8, (v201 as u64) as *mut u8, 56);
							v217 = (((v211.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v219 = add_r(splat(v169.wrapping_mul(8u32) as u32), v171);
							v221 = (((v142.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v224 = add_r(add_r(splat(v221 as u32), mul_r(splat(128u32 as u32), v219)), splat(8u32 as u32));
							v227 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v183, v224), 1);
							v228 = cne_r(v227, splat(0u32 as u32));
							v229 = i178169222efc7fcd(cx, fp.wrapping_add(33280), v183, v133, v142, v145, v119, v167);
							v231 = cne_r(v229, splat(4294967295u32 as u32));
							v232 = and_r(v183, v231);
							v233 = any(&v232);
							if v233 {
								v236 = i27ecc015c1c1fa94(cx, fp.wrapping_add(33280), v232, splat64(v79 as u64), v133, v136, v139, v142, v201, v145, v148, v119, v167, v169);
								v238 = ceq_r(v236, splat(4294967295u32 as u32));
								v239 = and_r(v232, v238);
								v240 = orr_r(v182, v239);
								v241 = bic_r(v232, v240);
								v242 = any(&v241);
								if v242 {
									'b24: {
										v249 = mul_r(splat(4u32 as u32), v236);
										v252 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(2u32 as u32))));
										v255 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v241, v252), 1);
										v256 = cat_w(v255, R([vdupq_n_u32(0); 1]));
										v259 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(1u32 as u32))));
										v262 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v241, v259), 1);
										v265 = add64(v256, sx64(v262));
										v266 = cne_r(v196, splat(268435455u32 as u32));
										v269 = and_r(v266, cne_r(v196, splat(268435454u32 as u32)));
										v270 = and_r(v241, v269);
										v271 = any(&v270);
										if v271 {
											v274 = add_r(splat(5u32 as u32), v171);
											v278 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v93 as u64))) as *const u32, v274.0[r], v270.0[r]) }]);
											v279 = i0b84bdd3a2245e88(cx, fp.wrapping_add(33280), v270, v79, v278);
											(v297, v298) = (v270, 0u32);
											'l23: loop {
												'b35: {
													v299 = any(&v297);
													if v299 {
														v307 = clt_r(splat(v298 as u32), v200);
														v308 = and_r(v297, v307);
														v309 = any(&v308);
														if v309 {
															v312 = i5db69cb26416265b(cx, fp.wrapping_add(33280), v308, v79, v133, v136, v139, v142, v201, v145, v119, v195, v298);
															i5271e44582bfb828(cx, fp.wrapping_add(33280), v308, v279, v196, splat(v298 as u32), v312);
															v314 = bic_r(v308, v240);
															v315 = any(&v314);
															if v315 {
																v318 = v298.wrapping_add(1u32);
																(v297, v298) = (v314, v318);
																continue 'l23;
															} else {
																break 'b35;
															}
														} else {
															break 'b35;
														}
													} else {
														break 'b35;
													}
												}
												'b47: {
													v301 = bic_r(v270, v240);
													v302 = v228;
													v303 = and_r(v301, v302);
													v304 = any(&v303);
													if v304 {
														v321 = ia01e08e1d8b2c6b5(cx, fp.wrapping_add(33280), v303, v79, v133, v142, v201, v145, v119);
														i5271e44582bfb828(cx, fp.wrapping_add(33280), v303, v279, v196, v200, v321);
														break 'b47;
													} else {
														break 'b47;
													}
												}
												v326 = eq64(v256, splat64((0i64 as i64) as u64));
												v327 = bic_r(v301, v326);
												v328 = bsl_r(v327, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v330 = lda_u64_o(add64(v279, splat64(600u64 as u64)), v301);
												sta_u32_o(add64(v279, add64(v330, cat_w(mul_r(splat(4u32 as u32), v196), R([vdupq_n_u32(0); 1])))), v301, v328);
												icdbcbe2b1d0a1998(cx, fp.wrapping_add(34816), v301, v279, v196, v328);
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
									v284 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(3u32 as u32))));
									v287 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v241, v284), 1);
									v288 = eq64(v256, v265);
									v291 = orr_r(v288, ceq_r(v287, splat(268435455u32 as u32)));
									v292 = and_r(v241, v291);
									v293 = orr_r(v240, v292);
									v294 = bic_r(v241, v293);
									v295 = any(&v294);
									if v295 {
										'b44: {
											v339 = i178169222efc7fcd(cx, fp.wrapping_add(35328), v294, v133, v142, v145, v119, v167);
											v343 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v339), splat(4u32 as u32))));
											v346 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v294, v343), 1);
											v348 = add_r(splat(5u32 as u32), and_r(v346, splat(7)));
											v352 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v93 as u64))) as *const u32, v348.0[r], v294.0[r]) }]);
											v353 = i0b84bdd3a2245e88(cx, fp.wrapping_add(33280), v294, v79, v352);
											v355 = lt64s(splat64((0i64 as i64) as u64), v256);
											v356 = and_r(v294, v355);
											v357 = any(&v356);
											if v357 {
												(v368, v369) = (v356, 0u32);
												'l43: loop {
													'b57: {
														v370 = any(&v368);
														if v370 {
															v387 = clt_r(splat(v369 as u32), v200);
															v388 = and_r(v368, v387);
															v389 = any(&v388);
															if v389 {
																v392 = i5db69cb26416265b(cx, fp.wrapping_add(33280), v388, v79, v133, v136, v139, v142, v201, v145, v119, v195, v369);
																i5271e44582bfb828(cx, fp.wrapping_add(33280), v388, v353, v287, splat(v369 as u32), v392);
																v394 = bic_r(v388, v293);
																v395 = any(&v394);
																if v395 {
																	v398 = v369.wrapping_add(1u32);
																	(v368, v369) = (v394, v398);
																	continue 'l43;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														} else {
															break 'b57;
														}
													}
													v372 = bic_r(v356, v293);
													i5271e44582bfb828(cx, fp.wrapping_add(33280), v372, v353, v287, v200, v256);
													v375 = lda_u64(add64(v353, splat64(600u64 as u64)), v372);
													sta_u32_o(add64(v353, add64(v375, cat_w(mul_r(splat(4u32 as u32), v287), R([vdupq_n_u32(0); 1])))), v372, splat((-1i64 as i32) as u32));
													icdbcbe2b1d0a1998(cx, fp.wrapping_add(34816), v372, v353, v287, splat((-1i64 as i32) as u32));
													v384 = bsl_r(v372, add_r(v287, splat(1u32 as u32)), v287);
													v362 = v384;
													break 'b44;
												}
											} else {
												v362 = v287;
												break 'b44;
											}
										}
										'b59: {
											v364 = lt64s(splat64((0i64 as i64) as u64), v265);
											v365 = and_r(v294, v364);
											v366 = any(&v365);
											if v366 {
												(v405, v406) = (v365, 0u32);
												'l58: loop {
													'b72: {
														v407 = any(&v405);
														if v407 {
															v422 = clt_r(splat(v406 as u32), v200);
															v423 = and_r(v405, v422);
															v424 = any(&v423);
															if v424 {
																v427 = i5db69cb26416265b(cx, fp.wrapping_add(33280), v423, v79, v133, v136, v139, v142, v201, v145, v119, v195, v406);
																i5271e44582bfb828(cx, fp.wrapping_add(33280), v423, v353, v362, splat(v406 as u32), v427);
																v429 = bic_r(v423, v293);
																v430 = any(&v429);
																if v430 {
																	v433 = v406.wrapping_add(1u32);
																	(v405, v406) = (v429, v433);
																	continue 'l58;
																} else {
																	break 'b72;
																}
															} else {
																break 'b72;
															}
														} else {
															break 'b72;
														}
													}
													v409 = bic_r(v365, v293);
													i5271e44582bfb828(cx, fp.wrapping_add(33280), v409, v353, v362, v200, v265);
													v412 = lda_u64(add64(v353, splat64(600u64 as u64)), v409);
													sta_u32_o(add64(v353, add64(v412, cat_w(mul_r(splat(4u32 as u32), v362), R([vdupq_n_u32(0); 1])))), v409, splat((1i64 as i32) as u32));
													icdbcbe2b1d0a1998(cx, fp.wrapping_add(34816), v409, v353, v362, splat((1i64 as i32) as u32));
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
										v403 = orr_r(v293, v294);
										v245 = v403;
										break 'b18;
									} else {
										v245 = v293;
										break 'b18;
									}
								} else {
									v245 = v240;
									break 'b18;
								}
							} else {
								v245 = v182;
								break 'b18;
							}
						}
						v246 = bic_r(v183, v245);
						v247 = any(&v246);
						if v247 {
							v437 = ceq_r(v196, splat(268435455u32 as u32));
							v438 = and_r(v246, v437);
							v439 = orr_r(v245, v438);
							v440 = bic_r(v246, v439);
							v441 = any(&v440);
							if v441 {
								'b38: {
									v444 = (((v149 as u64)) as *const u32).read_unaligned();
									v448 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v444 as u32), v119), splat(2u32 as u32))));
									v451 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v440, v448), 1);
									v453 = v451;
									v454 = ic7ff6b4a36b5dcb7(cx, fp.wrapping_add(33280), v440, v133, v142, v145, v119, v167, v169);
									v455 = ief77b96bf8a493d7(cx, fp.wrapping_add(33280), v440, v79, v133, v136, v139, v142, v201, v145, v148, v119, v195, v454, v167, v169);
									v457 = and_r(v228, splat(if ((v217 != 0u32)) { u32::MAX } else { 0 }));
									v458 = v457;
									v459 = and_r(v440, v458);
									v460 = any(&v459);
									if v460 {
										v463 = fla((fp as u64).wrapping_add(28160), 128);
										v464 = i622fdb4a3f27bc0c(cx, fp.wrapping_add(33280), v459, splat64(v79 as u64), splat64(v133 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v201 as u64), splat64(v145 as u64), v119, v195, v463);
										break 'b38;
									} else {
										break 'b38;
									}
								}
								'b54: {
									v467 = v453;
									v469 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v467.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v470 = and_r(v440, v469);
									v471 = any(&v470);
									if v471 {
										'b60: {
											v473 = (((v202 as u64)) as *const u32).read_unaligned();
											v474 = if157af20bb01d583(cx, fp.wrapping_add(33280), v470, v79, v473);
											v475 = (fp as u64).wrapping_add(33280);
											core::ptr::copy((v79 as u64) as *const u8, (v475 as u64) as *mut u8, 176);
											v477 = mul_r(splat(8u32 as u32), v170);
											v480 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v477, splat(2u32 as u32))));
											v482 = add64(splat64(v142 as u64), cat_w(v480, R([vdupq_n_u32(0); 1])));
											v483 = ld_u32((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v470, v480), 1);
											v484 = i7b9e89f6d9c877be(cx, fp.wrapping_add(40960), v470, v475, v148, v455, v200, v483);
											v485 = mul_r(splat(8u32 as u32), v196);
											v488 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v485, splat(0u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v474 as u64))) as *mut u8, v488, 1, v470, v170);
											v494 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v485, splat(1u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v474 as u64))) as *mut u8, v494, 1, v470, v484);
											v500 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v485, splat(2u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v474 as u64))) as *mut u8, v500, 1, v470, splat(0u32 as u32));
											v506 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v485, splat(3u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v474 as u64))) as *mut u8, v506, 1, v470, splat(268435455u32 as u32));
											v512 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v485, splat(4u32 as u32))));
											v514 = add64(splat64(v474 as u64), cat_w(v512, R([vdupq_n_u32(0); 1])));
											v515 = and_r(v470, v458);
											v516 = bic_r(v470, v458);
											v517 = any(&v515);
											if v517 {
												v524 = ld_u32((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v515, v480), 1);
												v527 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v477, splat(1u32 as u32))));
												v530 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v515, v527), 1);
												v531 = sub_r(v530, splat(1u32 as u32));
												core::ptr::copy((v79 as u64) as *const u8, (v475 as u64) as *mut u8, 176);
												v533 = ia1004872f846412e(cx, fp.wrapping_add(43008), v515, v475, v524, v484);
												v534 = fla((fp as u64).wrapping_add(39680), 80);
												i2396c7b44d56350e(cx, fp.wrapping_add(43008), v515, v475, v533);
												v536 = fla((fp as u64).wrapping_add(51712), 80);
												cpyb((fp as u64).wrapping_add(39680), (fp as u64).wrapping_add(51712), &v515, 80);
												v538 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(43008), v515, v534, v484, v531);
												v539 = lo::<1, 2>(v538);
												v542 = v539;
												break 'b60;
											} else {
												v542 = splat(v57 as u32);
												break 'b60;
											}
										}
										'b73: {
											stg_u32_o((0u64.wrapping_add((v474 as u64))) as *mut u8, v512, 1, v470, bsl_r(v516, splat(0u32 as u32), v542));
											v547 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v485, splat(5u32 as u32))));
											v549 = add64(splat64(v474 as u64), cat_w(v547, R([vdupq_n_u32(0); 1])));
											stg_u32_o((0u64.wrapping_add((v474 as u64))) as *mut u8, v547, 1, v470, bsl_r(v516, splat(0u32 as u32), splat(1u32 as u32)));
											v554 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v485, splat(6u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v474 as u64))) as *mut u8, v554, 1, v470, splat(0u32 as u32));
											v560 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v485, splat(7u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v474 as u64))) as *mut u8, v560, 1, v470, splat(0u32 as u32));
											if v517 {
												v565 = (((v205 as u64)) as *const u32).read_unaligned();
												v566 = if157af20bb01d583(cx, fp.wrapping_add(33280), v515, v79, v565);
												v567 = fla((fp as u64).wrapping_add(28160), 128);
												v569 = orr_r(splat(2147483648u32 as u32), R([{ let r = 0usize; vshlq_u32(v171.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))) }]));
												i43a1a219ccea267c(cx, fp.wrapping_add(33280), v515, splat64(v79 as u64), splat64(v142 as u64), splat64(v201 as u64), splat64(v566 as u64), v171, v567, v200, splat(if false { u32::MAX } else { 0 }), orr_r(v569, add_r(v196, splat(1u32 as u32))));
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v575 = orr_r(v439, v470);
										v520 = v575;
										break 'b54;
									} else {
										v520 = v439;
										break 'b54;
									}
								}
								v521 = bic_r(v440, v520);
								v522 = any(&v521);
								if v522 {
									v577 = add_r(splat(5u32 as u32), v171);
									v581 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v93 as u64))) as *const u32, v577.0[r], v521.0[r]) }]);
									v582 = i0b84bdd3a2245e88(cx, fp.wrapping_add(33280), v521, v79, v581);
									(v585, v586) = (v521, 0u32);
									'l69: loop {
										'b80: {
											v587 = any(&v585);
											if v587 {
												v594 = clt_r(splat(v586 as u32), v200);
												v595 = and_r(v585, v594);
												v596 = any(&v595);
												if v596 {
													v599 = i5db69cb26416265b(cx, fp.wrapping_add(33280), v595, v79, v133, v136, v139, v142, v201, v145, v119, v195, v586);
													i5271e44582bfb828(cx, fp.wrapping_add(33280), v595, v582, v196, splat(v586 as u32), v599);
													v601 = bic_r(v595, v520);
													v602 = any(&v601);
													if v602 {
														v605 = v586.wrapping_add(1u32);
														(v585, v586) = (v601, v605);
														continue 'l69;
													} else {
														break 'b80;
													}
												} else {
													break 'b80;
												}
											} else {
												break 'b80;
											}
										}
										'b85: {
											v589 = v228;
											v590 = and_r(v521, v589);
											v591 = any(&v590);
											if v591 {
												v611 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v455), splat(2u32 as u32))));
												v614 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v590, v611), 1);
												i5271e44582bfb828(cx, fp.wrapping_add(33280), v590, v582, v196, v200, cat_w(sub_r(splat(4294967295u32 as u32), v614), R([vdupq_n_u32(0); 1])));
												break 'b85;
											} else {
												break 'b85;
											}
										}
										'b88: {
											v621 = lda_u64_o(add64(v582, splat64(600u64 as u64)), v521);
											sta_u32_o(add64(v582, add64(v621, cat_w(mul_r(splat(4u32 as u32), v196), R([vdupq_n_u32(0); 1])))), v521, v467);
											icdbcbe2b1d0a1998(cx, fp.wrapping_add(34816), v521, v582, v196, v467);
											v629 = and_r(v521, v458);
											v630 = any(&v629);
											if v630 {
												v632 = (((v205 as u64)) as *const u32).read_unaligned();
												v633 = if157af20bb01d583(cx, fp.wrapping_add(33280), v629, v79, v632);
												v634 = fla((fp as u64).wrapping_add(28160), 128);
												v635 = (fp as u64).wrapping_add(33280);
												core::ptr::copy((v79 as u64) as *const u8, (v635 as u64) as *mut u8, 176);
												v640 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v170), splat(2u32 as u32))));
												v643 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v629, v640), 1);
												v644 = i7b9e89f6d9c877be(cx, fp.wrapping_add(40960), v629, v635, v148, v455, v200, v643);
												v645 = cne_r(v644, splat(4294967295u32 as u32));
												v646 = R([{ let r = 0usize; vshlq_u32(v171.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))) }]);
												i43a1a219ccea267c(cx, fp.wrapping_add(33280), v629, splat64(v79 as u64), splat64(v142 as u64), splat64(v201 as u64), splat64(v633 as u64), v171, v634, v200, v645, orr_r(v646, add_r(v196, splat(1u32 as u32))));
												break 'b88;
											} else {
												break 'b88;
											}
										}
										v654 = and_r(v457, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v467.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
										v655 = and_r(v521, v654);
										v656 = any(&v655);
										if v656 {
											v658 = (((v205 as u64)) as *const u32).read_unaligned();
											v659 = if157af20bb01d583(cx, fp.wrapping_add(33280), v655, v79, v658);
											v660 = (((v202 as u64)) as *const u32).read_unaligned();
											v661 = if157af20bb01d583(cx, fp.wrapping_add(33280), v655, v79, v660);
											v663 = (((v661.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
											i22f81556ba729471(cx, fp.wrapping_add(33280), v655, splat64(v659 as u64), splat(v663 as u32), v171, v582, v196);
											return ;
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `merge_passes_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2422c1a89f436118(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	ia85c20f27f0a73a0(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i4cbf9e5a828a700a(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i919d7ab70ae2a98d(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2425f55a47db95f0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 15] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 15] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = id45e1cdf9de5dd45(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = if720c53ec9b073ea(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = idd3b4f10d8a5b7da(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wv_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2444d651a422c0d0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v14 = ceq_r(a1, splat(2u32 as u32));
		v15 = and_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = i9b4b3f9e34d9e902(cx, fp.wrapping_add(1536), v15, a0, a2, a3);
			(v21, v22) = (v15, v18);
			break 'b3;
		} else {
			(v21, v22) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v23 = bic_r(v0, v21);
		v24 = any(&v23);
		if v24 {
			'b9: {
				v27 = ceq_r(a1, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v34 = add_r(a3, splat(1u32 as u32));
					v37 = (((a0.wrapping_add(40u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v39 = clt_r(v34, splat(v37 as u32));
					v40 = bic_r(v28, v39);
					v42 = bsl_r(v28, bsl_r(v40, splat(4294967295u32 as u32), v34), v22);
					v43 = orr_r(v21, v28);
					(v46, v47) = (v43, v42);
					break 'b9;
				} else {
					(v46, v47) = (v21, v22);
					break 'b9;
				}
			}
			v48 = bic_r(v23, v46);
			v49 = bsl_r(v48, splat(4294967295u32 as u32), v47);
			v32 = v49;
			break 'b8;
		} else {
			v32 = v22;
			break 'b8;
		}
	}
	return v32;
}

/// `ord_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2451ffe39feca98b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	'b4: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v16 = and_r(a2, splat(((!63u32)) as u32));
			v17 = add_r(v16, splat(64u32 as u32));
			v19 = clt_r(v17, splat(a1 as u32));
			v20 = bic_r(v1, v19);
			v21 = bsl_r(v20, splat(a1 as u32), v17);
			(v27, v28, v29) = (v1, v16, v16);
			'l3: loop {
				v30 = any(&v27);
				if v30 {
					v33 = clt_r(v28, v21);
					v34 = and_r(v27, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = cne_r(v28, a2);
							v39 = v38;
							v40 = and_r(v34, v39);
							v41 = any(&v40);
							if v41 {
								v44 = add64(a0, splat64(44u64 as u64));
								v45 = lda_u32(v44, v40);
								v46 = add_r(v45, v28);
								v47 = lda_u32(v44, v40);
								v49 = i09fdf9d573842731(cx, fp.wrapping_add(10240), v40, a0, v46, add_r(v47, a2));
								v50 = bsl_r(v40, v49, v38);
								v53 = v50;
								break 'b11;
							} else {
								v53 = v38;
								break 'b11;
							}
						}
						v54 = v53;
						v55 = bic_r(v34, v54);
						v58 = bsl_r(v34, add_r(v29, bsl_r(v55, splat(0u32 as u32), splat(1u32 as u32))), v29);
						if v35 {
							v60 = add_r(v28, splat(1u32 as u32));
							(v27, v28, v29) = (v34, v60, v58);
							continue 'l3;
						} else {
							v25 = v58;
							break 'b4;
						}
					} else {
						v25 = v29;
						break 'b4;
					}
				} else {
					v25 = v29;
					break 'b4;
				}
			}
		} else {
			v23 = id8a8bcead0d230b4(cx, fp.wrapping_add(0), v1, v9, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `wv_flips`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24d53dba6c67f04b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v55: u32;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	'b5: {
		v1 = k;
		v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v24 = add_r(a1, splat(12u32 as u32));
		v27 = ldg_u32_o((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1, v24), 1);
		v32 = ceq_r(cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v33 = and_r(v1, v32);
		v34 = bic_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32))));
				v51 = ldg_u32_o((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v48), 1);
				if v37 {
					v55 = 2u32;
					break 'b9;
				} else {
					v55 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v55 as u32))));
				v61 = ldg_u32_o((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v58), 1);
				v62 = iedff7e36406b0978(cx, fp.wrapping_add(11264), v34, a0, a1, a2, v51, a3, v61);
				v63 = ceq_r(v62, splat(4294967295u32 as u32));
				v64 = v63;
				v65 = and_r(v34, v64);
				v66 = any(&v65);
				if v66 {
					v68 = iedff7e36406b0978(cx, fp.wrapping_add(11264), v65, a0, a1, a2, v51, a3, v51);
					v70 = bsl_r(v65, ceq_r(v68, a3), v63);
					v73 = v70;
					break 'b12;
				} else {
					v73 = v63;
					break 'b12;
				}
			}
			v74 = bsl_r(v34, v73, splat(if true { u32::MAX } else { 0 }));
			v40 = v74;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25337882d7f2227e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<1>;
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
			v27 = i0db5ff669b31849e(cx, fp.wrapping_add(9216), v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i84a132d2d98250bd(cx, fp.wrapping_add(10752), v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = (v30 as i64);
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `wave_head_settle_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i257458616a243044(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	ia85c20f27f0a73a0(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i4cbf9e5a828a700a(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = if157af20bb01d583(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_place`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i259a2e3e59c7969b(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i16acb17f7c686c59(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `k0_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i259c99a0b2eabbde(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v17: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: i64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v52: R<1>;
	let mut v77: R<1>;
	let mut v78: u32;
	let mut v72: bool;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v83: i64;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v99: R<2>;
	let mut v148: u64;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v122: i64;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v136: i64;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v26 = i6960f3051328fa9a(cx, fp.wrapping_add(3072), v2, a0, a2);
		v27 = and_r(v26, splat(65535u32 as u32));
		v29 = ceq_r(v27, splat(42u32 as u32));
		v30 = and_r(v2, v29);
		v31 = bic_r(v2, v29);
		v32 = any(&v30);
		if v32 {
			v35 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
			v36 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v37 = i18a24dac955b3652(cx, fp.wrapping_add(2048), v30, a0, a2);
			i8e7c9dbf288f4365(cx, fp.wrapping_add(2048), v30, a1, 3u32, splat64(v35 as u64), v36, v37, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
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
						v58 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
						v61 = add64(cat_w(v58, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v63 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v56 as u64))) as *const u8, ix_on(v45, v58), 1);
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v45, v65);
						v67 = any(&v66);
						if v67 {
							(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v66)] as u32));
							(v77, v78) = (v66, 0u32);
							break 'b12;
						} else {
							(v77, v78) = (v7, v17);
							break 'b12;
						}
					}
					v79 = bic_r(v45, v77);
					v80 = any(&v79);
					if v80 {
						v83 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
						v84 = cat_w(a2, R([vdupq_n_u32(0); 1]));
						v85 = (((v55 as u64)) as *const u64).read_unaligned();
						v87 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v85 as u64))) as *const u8, ix_on(v79, v58), 1);
						i8e7c9dbf288f4365(cx, fp.wrapping_add(2048), v79, a1, 4u32, splat64(v83 as u64), v84, cat_w(v87, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
						(v70, v71) = (v78, v77);
						break 'b11;
					} else {
						(v70, v71) = (v78, v77);
						break 'b11;
					}
				} else {
					(v70, v71) = (v17, v7);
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
							v100 = i3d7451b3e4fabef0(cx, fp.wrapping_add(2048), v94, splat64(a0 as u64), a2, v148);
							v102 = ceq_r(v100, R([vdupq_n_u32(0); 1]));
							v103 = and_r(v94, v102);
							v104 = any(&v103);
							if v104 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v103)] as u32));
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
							v122 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
							v123 = cat_w(a2, R([vdupq_n_u32(0); 1]));
							v124 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							i8e7c9dbf288f4365(cx, fp.wrapping_add(2048), v118, a1, 5u32, splat64(v122 as u64), v123, v124, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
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
							v136 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
							i8e7c9dbf288f4365(cx, fp.wrapping_add(2048), v130, a1, 6u32, splat64(v136 as u64), cat_w(a2, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v141 = any(&v131);
					if v141 {
						(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v131)] as u32));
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
			(v50, v51) = (v7, splat(v17 as u32));
			break 'b8;
		}
	}
	v52 = bic_r(v2, v50);
	return bsl_r(v52, splat(4294967295u32 as u32), v51);
}

/// `merge_ranges_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25c32068bc58e273(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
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
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: R<2>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(13568);
	ia85c20f27f0a73a0(cx, fp.wrapping_add(83968), v6);
	v57 = (fp as u64).wrapping_add(100864);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = iaa5f307f01ec3341(cx, fp.wrapping_add(83968), v6, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = id1ba8af78dbc54b1(cx, fp.wrapping_add(83968), v6, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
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
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(16u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v106 = fla((fp as u64).wrapping_add(19968), 216);
					v107 = fla((fp as u64).wrapping_add(26880), 216);
					ic6a5475b0c9c1c51(cx, fp.wrapping_add(83968), v103, v54, v68, v71, false);
					v109 = fla((fp as u64).wrapping_add(103936), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(103936), &v103, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v103, 216);
					v113 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v114 = fla((fp as u64).wrapping_add(33792), 64);
					v115 = v68.wrapping_add(4u64);
					v116 = (((v115 as u64)) as *const u32).read_unaligned();
					v117 = if157af20bb01d583(cx, fp.wrapping_add(83968), v103, v54, v116);
					v118 = fla((fp as u64).wrapping_add(35840), 64);
					i1219f4e163914fc0(cx, fp.wrapping_add(83968), v103, v117, v113);
					v120 = fla((fp as u64).wrapping_add(87040), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(87040), &v103, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v103, 64);
					v124 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v125 = (((v115 as u64)) as *const u32).read_unaligned();
					v126 = if157af20bb01d583(cx, fp.wrapping_add(83968), v103, v54, v125);
					v127 = fla((fp as u64).wrapping_add(38144), 104);
					v129 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v130 = if157af20bb01d583(cx, fp.wrapping_add(83968), v103, v54, v129);
					v131 = fla((fp as u64).wrapping_add(83968), 64);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v103, 64);
					v133 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
					v135 = lda_u32_o(add64(v133, splat64(4u64 as u64)), v103);
					v136 = fla((fp as u64).wrapping_add(41472), 104);
					iea6c90fe3d9a016d(cx, fp.wrapping_add(83968), v103, splat64(v130 as u64), v106, v135);
					v138 = fla((fp as u64).wrapping_add(110080), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(110080), &v103, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v103, 104);
					v142 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v144 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v145 = fla((fp as u64).wrapping_add(83968), 216);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(19968), &v103, 216);
					v147 = fla((fp as u64).wrapping_add(84152), 216);
					v148 = ld_u64(((fp as u64).wrapping_add(84152)) as *const u8, iota(0), 216);
					v150 = lda_u32_o(add64(v148, splat64(0u64 as u64)), v103);
					v153 = clt_r(v94, add_r(v150, splat(8u32 as u32)));
					v154 = and_r(v103, v153);
					v155 = any(&v154);
					if v155 {
						v158 = fla((fp as u64).wrapping_add(44800), 288);
						ic3792330800eb53d(cx, fp.wrapping_add(83968), v154, v106, splat64(v126 as u64));
						v160 = fla((fp as u64).wrapping_add(109056), 288);
						cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(109056), &v154, 288);
						ic30d8fb8d47d2694(cx, fp.wrapping_add(83968), v154, splat64(v126 as u64), v127, v158, v94);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v165 = fla((fp as u64).wrapping_add(54016), 216);
				i9d38344f4e17ca70(cx, fp.wrapping_add(83968), v103, v106);
				v167 = fla((fp as u64).wrapping_add(99840), 216);
				cpyb((fp as u64).wrapping_add(54016), (fp as u64).wrapping_add(99840), &v103, 216);
				v169 = ld_u32(((fp as u64).wrapping_add(54016)) as *const u8, iota(0), 216);
				v170 = fla((fp as u64).wrapping_add(60928), 216);
				i9d38344f4e17ca70(cx, fp.wrapping_add(83968), v103, v106);
				cpyb((fp as u64).wrapping_add(60928), (fp as u64).wrapping_add(99840), &v103, 216);
				v174 = ld_u32(((fp as u64).wrapping_add(60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v175 = add_r(v169, v174);
				cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v103, 64);
				v177 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
				v179 = lda_u32_o(add64(v177, splat64(4u64 as u64)), v103);
				v182 = clt_r(v94, mul_r(v175, v179));
				v183 = and_r(v103, v182);
				v184 = any(&v183);
				if v184 {
					v186 = fla((fp as u64).wrapping_add(67840), 480);
					ic6a4336c1106e023(cx, fp.wrapping_add(83968), v183, v106, splat64(v126 as u64));
					v188 = fla((fp as u64).wrapping_add(121344), 480);
					cpyb((fp as u64).wrapping_add(67840), (fp as u64).wrapping_add(121344), &v183, 480);
					v191 = lda_u32_o(add64(v124, splat64(36u64 as u64)), v183);
					v193 = cne_r(v191, splat(0u32 as u32));
					v194 = bic_r(v183, v193);
					iac06719e16715694(cx, fp.wrapping_add(83968), v183, splat64(v126 as u64), v127, v186, bsl_r(v194, v142, v144), v94);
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

