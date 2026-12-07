//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_xfits`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39202d5c7a6f0da1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v19: bool;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v48: u32;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v33: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: u32;
	v2 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v19 = false;
	v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v23 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v25, v26, v27, v28) = (v2, 0u32, splat(if v19 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v29 = any(&v25);
			if v29 {
				v36 = add_r(a2, splat(8u32 as u32));
				v39 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v25, v36), 1);
				v41 = clt_r(splat(v26 as u32), v39);
				v42 = and_r(v25, v41);
				v43 = any(&v42);
				if v43 {
					'b9: {
						v48 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v26)));
						v49 = add_r(a2, splat(v48 as u32));
						v52 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v42, v49), 1);
						v54 = ceq_r(v52, splat(3u32 as u32));
						v55 = and_r(v42, v54);
						v56 = bic_r(v42, v54);
						v57 = any(&v55);
						if v57 {
							v60 = i2a01775d7c16df3c(cx, fp.wrapping_add(11264), v55, a0, v23, a3, a4, a5, v26);
							v61 = add_r(v49, splat(4u32 as u32));
							v64 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v55, v61), 1);
							v67 = i74db6cd26e93dfc0(cx, fp.wrapping_add(11264), v55, a0, v23, a3, a4, a5, and_r(R([{ let r = 0usize; vshlq_u32(v64.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)));
							v69 = ne64(v60, v67);
							v70 = and_r(v55, v69);
							v71 = bsl_r(v70, splat(if false { u32::MAX } else { 0 }), v27);
							v72 = orr_r(v28, v70);
							(v75, v76) = (v71, v72);
							break 'b9;
						} else {
							(v75, v76) = (v27, v28);
							break 'b9;
						}
					}
					'b14: {
						v77 = any(&v56);
						if v77 {
							'b15: {
								v79 = i37345522af1b0414(cx, fp.wrapping_add(11264), v56, a0, a1, a2, v26);
								v80 = v79;
								v81 = and_r(v56, v80);
								v82 = any(&v81);
								if v82 {
									v90 = i2a01775d7c16df3c(cx, fp.wrapping_add(11264), v81, a0, v23, a3, a4, a5, v26);
									v91 = ibd07ee9ccc8d46b4(cx, fp.wrapping_add(11264), v81, a0, a1, a2, v26);
									v93 = bsl_r(v81, ne64(v90, v91), v79);
									v96 = v93;
									break 'b15;
								} else {
									v96 = v79;
									break 'b15;
								}
							}
							v97 = v96;
							v98 = and_r(v56, v97);
							v99 = bsl_r(v98, splat(if false { u32::MAX } else { 0 }), v75);
							v100 = orr_r(v76, v98);
							(v85, v86) = (v100, v99);
							break 'b14;
						} else {
							(v85, v86) = (v76, v75);
							break 'b14;
						}
					}
					v87 = bic_r(v42, v85);
					v88 = any(&v87);
					if v88 {
						v102 = v26.wrapping_add(1u32);
						(v25, v26, v27, v28) = (v87, v102, v86, v85);
						continue 'l1;
					} else {
						(v31, v32) = (v85, v86);
						break 'b6;
					}
				} else {
					(v31, v32) = (v28, v27);
					break 'b6;
				}
			} else {
				(v31, v32) = (v28, v27);
				break 'b6;
			}
		}
		v33 = bic_r(v2, v31);
		return bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v32);
	}
}

/// `key_len`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i392a39e9ec2be2bc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v25: R<1>;
	let mut v17: R<2>;
	let mut v23: R<1>;
	'b3: {
		v1 = k;
		if ((a1 == 4294967295u32)) {
			v12 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
			v14 = lda_u32_o(add64(v12, splat64(0u64 as u64)), v1);
			v25 = v14;
			break 'b3;
		} else {
			v17 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
			v23 = lda_u32_o(add64(v17, splat64(((64u32.wrapping_add(a1.wrapping_mul(16u32)).wrapping_add(4u32) as u64)) as u64)), v1);
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3930ba5710bd0a1b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v41: R<2>;
	'b3: {
		v4 = k;
		v12 = 0u64;
		v13 = i2b821173200051c5(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
		v14 = 1u32.wrapping_add(a3);
		v16 = i4356ecfdc4708c04(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v14, R([{ let r = 0usize; vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))) }]));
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
		v29 = idaf61db6e1ebc9f5(cx, fp.wrapping_add(5120), v4, a0, v16, mul_r(and_r(a4, splat(1023u32 as u32)), splat(v13 as u32)), 8u32);
		v30 = and_r(v29, splat64(v26 as u64));
		v32 = eq64(v30, splat64(v26 as u64));
		v33 = and_r(v4, v32);
		v34 = bic_r(v4, v32);
		v35 = any(&v33);
		if v35 {
			v38 = ied43cba803c976a9(cx, fp.wrapping_add(3072), v33, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v41 = v38;
			break 'b6;
		} else {
			v41 = splat64(v12 as u64);
			break 'b6;
		}
	}
	return bsl_w(v34, v30, v41);
}

/// `i128_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i393ae52a9a94553c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<2>, a2: u64) {
	let mut v5: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	v5 = k;
	v11 = cat_w(a0, R([vdupq_n_u32(0); 1]));
	v12 = a1;
	v13 = mul64(v11, v12);
	v14 = { let w0 = l64(v11); let w1 = l64(v12); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64); j += 1; } _o }) };
	v16 = lt64s(a1, splat64((0i64 as i64) as u64));
	v17 = bic_r(v5, v16);
	v19 = sub64(v14, bsl_w(v17, splat64(0u64 as u64), v11));
	v20 = shr64(v13, (16u64 as u32) % 64);
	v22 = orr_r(v20, shl64(v19, (48u64 as u32) % 64));
	v24 = sar64(v19, ((16i64 as i64) as u32) % 64);
	v25 = fla((fp as u64).wrapping_add(1536), 16);
	v26 = add64(splat64(a2 as u64), v25);
	stj_u64(v5, v22, |j| (((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	stj_u64(v5, v24, |j| (((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	return ;
}

/// `house_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i393b8186961d0e3b(cx: Cx) {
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
	i9ba07ee01454aa95(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `rel_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i398d144f8e5d48c3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: u64;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: bool;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v16: u32;
	'b3: {
		v2 = k;
		v4 = (l64(a0)[first(&v2) & 15] as u64);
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
			v16 = iab8b2e0983fe5c8b(cx, fp.wrapping_add(0), v2, v4);
			v18 = splat(v16 as u32);
			break 'b3;
		}
	}
	return v18;
}

/// `wv_given`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3992cbefb0d5d9a7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v51: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v124: R<1>;
	let mut v125: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v135: R<2>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v167: R<1>;
	let mut v170: R<2>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v207: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v222: u32;
	'b3: {
		v4 = k;
		v26 = add64(a0, splat64(184u64 as u64));
		v27 = lda_u64(v26, v4);
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v4);
		v33 = lda_u32_o(add64(v29, cat_w(add_r(a3, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
		v34 = i85726ac7d9e6a363(cx, fp.wrapping_add(11776), v4, v27, v33);
		v35 = ceq_r(v34, splat(4294967295u32 as u32));
		v36 = v35;
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = add64(a0, splat64(192u64 as u64));
			v41 = lda_u64(v40, v37);
			v42 = lda_u64(v40, v37);
			v44 = lda_u32_o(add64(v42, splat64(324u64 as u64)), v37);
			v51 = lda_u32_o(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v44, a1), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v37);
			v58 = lda_u32_o(add64(a2, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v51), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v37);
			v60 = bsl_r(v37, cne_r(v58, v34), v35);
			v63 = v60;
			break 'b3;
		} else {
			v63 = v35;
			break 'b3;
		}
	}
	'b6: {
		v64 = v63;
		v65 = bic_r(v4, v64);
		v66 = any(&v65);
		if v66 {
			v68 = add64(a0, splat64(200u64 as u64));
			v69 = add64(a0, splat64(192u64 as u64));
			v70 = lda_u64(v69, v65);
			v71 = lda_u64(v69, v65);
			v73 = lda_u32_o(add64(v71, splat64(324u64 as u64)), v65);
			v80 = lda_u32_o(add64(v70, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v73, a1), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v65);
			v81 = i80f13000e2847632(cx, fp.wrapping_add(11776), v65, v68, v80);
			v83 = bsl_r(v65, ceq_r(v81, R([vdupq_n_u32(0); 1])), v63);
			v86 = v83;
			break 'b6;
		} else {
			v86 = v63;
			break 'b6;
		}
	}
	'b11: {
		v87 = v86;
		v88 = and_r(v4, v87);
		v89 = bic_r(v4, v88);
		v90 = any(&v89);
		if v90 {
			v92 = lda_u64(v26, v89);
			v99 = lda_u32_o(add64(v92, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v34), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v89);
			v100 = add64(a0, splat64(192u64 as u64));
			v101 = lda_u64(v100, v89);
			v102 = lda_u64(v100, v89);
			v104 = lda_u32_o(add64(v102, splat64(324u64 as u64)), v89);
			v111 = lda_u32_o(add64(v101, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v104, a1), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v89);
			v113 = ceq_r(v99, splat(4294967295u32 as u32));
			v114 = and_r(v89, v113);
			v115 = orr_r(v88, v114);
			v116 = bic_r(v89, v115);
			v117 = any(&v116);
			if v117 {
				(v124, v125, v126, v127) = (v116, 0u32, splat(if false { u32::MAX } else { 0 }), v115);
				'l12: loop {
					'b17: {
						v128 = any(&v124);
						if v128 {
							v135 = lda_u64(v28, v124);
							v139 = lda_u32(add64(v135, cat_w(add_r(a3, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v124);
							v141 = clt_r(splat(v125 as u32), v139);
							v142 = and_r(v124, v141);
							v143 = any(&v142);
							if v143 {
								'b20: {
									v149 = add_r(a3, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v125))) as u32));
									v150 = lda_u64(v28, v142);
									v153 = lda_u32(add64(v150, cat_w(v149, R([vdupq_n_u32(0); 1]))), v142);
									v154 = ceq_r(v153, splat(3u32 as u32));
									v155 = v154;
									v156 = and_r(v142, v155);
									v157 = any(&v156);
									if v157 {
										v160 = lda_u64(v26, v156);
										v161 = ib4dca77b43f2879a(cx, fp.wrapping_add(11776), v156, a0, v160, v34, v99, v111, splat(v125 as u32));
										v162 = lda_u64(v26, v156);
										v163 = lda_u64(v28, v156);
										v167 = lda_u32(add64(v163, cat_w(add_r(v149, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v156);
										v170 = ib4dca77b43f2879a(cx, fp.wrapping_add(11776), v156, a0, v162, v34, v99, v111, and_r(R([{ let r = 0usize; vshlq_u32(v167.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)));
										v172 = bsl_r(v156, ne64(v161, v170), v154);
										v175 = v172;
										break 'b20;
									} else {
										v175 = v154;
										break 'b20;
									}
								}
								'b25: {
									v176 = v175;
									v177 = and_r(v142, v176);
									v178 = bsl_r(v177, splat(if false { u32::MAX } else { 0 }), v126);
									v179 = orr_r(v127, v177);
									v180 = bic_r(v142, v179);
									v181 = any(&v180);
									if v181 {
										'b26: {
											v183 = ceq_r(v153, splat(4u32 as u32));
											v185 = orr_r(v183, ceq_r(v153, splat(5u32 as u32)));
											v186 = v185;
											v187 = and_r(v180, v186);
											v188 = any(&v187);
											if v188 {
												v196 = lda_u64(v26, v187);
												v197 = ib4dca77b43f2879a(cx, fp.wrapping_add(11776), v187, a0, v196, v34, v99, v111, splat(v125 as u32));
												v198 = lda_u64(v28, v187);
												v202 = lda_u32(add64(v198, cat_w(add_r(v149, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v187);
												v203 = cat_w(v202, R([vdupq_n_u32(0); 1]));
												v207 = lda_u32(add64(v198, cat_w(add_r(v149, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v187);
												v213 = bsl_r(v187, ne64(v197, orr_r(v203, shl64(cat_w(v207, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v185);
												v216 = v213;
												break 'b26;
											} else {
												v216 = v185;
												break 'b26;
											}
										}
										v217 = v216;
										v218 = and_r(v180, v217);
										v219 = bsl_r(v218, splat(if false { u32::MAX } else { 0 }), v178);
										v220 = orr_r(v179, v218);
										(v191, v192) = (v220, v219);
										break 'b25;
									} else {
										(v191, v192) = (v179, v178);
										break 'b25;
									}
								}
								v193 = bic_r(v142, v191);
								v194 = any(&v193);
								if v194 {
									v222 = v125.wrapping_add(1u32);
									(v124, v125, v126, v127) = (v193, v222, v192, v191);
									continue 'l12;
								} else {
									(v130, v131) = (v191, v192);
									break 'b17;
								}
							} else {
								(v130, v131) = (v127, v126);
								break 'b17;
							}
						} else {
							(v130, v131) = (v127, v126);
							break 'b17;
						}
					}
					v132 = bic_r(v116, v130);
					v133 = bsl_r(v132, splat(if true { u32::MAX } else { 0 }), v131);
					v120 = v133;
					break 'b11;
				}
			} else {
				v120 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v120 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v120;
}

/// `change_rows_change`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39cd8e93e9b88caf(cx: Cx) {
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
	idfb511fb8209e87d(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `ch_free`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39d19da3ee96e668(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v11: bool;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v27: u32;
	let mut v32: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: u32;
	let mut v48: u32;
	'b4: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v14 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v15)) {
			(v18, v19, v20) = (0u32, v6, v11);
			'l3: loop {
				'b7: {
					v27 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v18)))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v27 == 6u32)) {
						v37 = orr_r(v19, v2);
						(v40, v41) = (v37, true);
						break 'b7;
					} else {
						(v40, v41) = (v19, v20);
						break 'b7;
					}
				}
				v42 = bic_r(v2, v40);
				v43 = any(&v42);
				if v43 {
					v45 = v18.wrapping_add(1u32);
					if v43 {
						v48 = (((v14 as u64)) as *const u32).read_unaligned();
						if ((v45 < v48)) {
							(v18, v19, v20) = (v45, v40, v41);
							continue 'l3;
						} else {
							(v30, v31) = (v40, v41);
							break 'b4;
						}
					} else {
						(v30, v31) = (v40, v41);
						break 'b4;
					}
				} else {
					(v30, v31) = (v40, v41);
					break 'b4;
				}
			}
		} else {
			(v30, v31) = (v6, v11);
			break 'b4;
		}
	}
	v32 = bic_r(v2, v30);
	return (if any(&v32) { false } else { v31 });
}

/// `merge_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a1902a3b165352b(cx: Cx) {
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
	i3b3813da45d1efe8(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `order_open`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a3cc039aef64f94(cx: Cx) {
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
	ied8f5164869a6dd4(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a413a61fbfa76f3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64_o(add64(a0, cat_w(add_r(v52, R([{ let r = 0usize; vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }])), R([vdupq_n_u32(0); 1]))), v30);
				v58 = i27027aa65f879306(cx, fp.wrapping_add(7680), v30, a0, a1, a2);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = id4cf9f618bd79831(cx, fp.wrapping_add(0), v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `consolidate_enckeys_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a7c7b35cf1a58a4(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<1>;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: u64;
	let mut v127: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v133: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(73728);
	i9698089b3dd3cd53(cx, fp.wrapping_add(56832), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 15] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = iaa5f307f01ec3341(cx, fp.wrapping_add(56832), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = id1ba8af78dbc54b1(cx, fp.wrapping_add(56832), v5, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(76800);
				i4efe80f14eb920c3(cx, fp.wrapping_add(56832), v98, v48, v63, v66, true, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = i69bb0c54529c180e(cx, fp.wrapping_add(56832), v98, v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(59904);
				i9544cc2ab58bbe17(cx, fp.wrapping_add(56832), v98, v110, v107, v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = i69bb0c54529c180e(cx, fp.wrapping_add(56832), v98, v48, v115);
				v118 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v119 = i69bb0c54529c180e(cx, fp.wrapping_add(56832), v98, v48, v118);
				v120 = fla((fp as u64).wrapping_add(33792), 64);
				v121 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v123 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v125 = lda_u32_o(add64(v123, splat64(4u64 as u64)), v98);
				v126 = (fp as u64).wrapping_add(38144);
				v127 = (fp as u64).wrapping_add(70656);
				i1ddf26122bc9f811(cx, fp.wrapping_add(56832), v98, splat64(v119 as u64), v101, v125, v126.wrapping_sub(v127));
				v130 = fla((fp as u64).wrapping_add(38144), 104);
				v131 = fla((fp as u64).wrapping_add(44800), 360);
				v132 = (fp as u64).wrapping_add(44800);
				v133 = (fp as u64).wrapping_add(89088);
				i4c96f227cfc70ee9(cx, fp.wrapping_add(56832), v98, v101, v120, splat64(v116 as u64), v130, v132.wrapping_sub(v133));
				i58c2a0558d92208c(cx, fp.wrapping_add(56832), v98, v131, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `runs_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ade39fb2924df88(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v124: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v182: u64;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v142: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v154: u64;
	let mut v212: u32;
	let mut v295: u64;
	let mut v297: R<1>;
	let mut v161: u32;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v218: u8;
	let mut v220: bool;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v301: R<2>;
	let mut v302: u64;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: u64;
	let mut v314: R<1>;
	let mut v231: R<1>;
	let mut v237: R<1>;
	let mut v235: R<1>;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: u64;
	let mut v247: u64;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v254: R<1>;
	let mut v257: u64;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v264: R<1>;
	let mut v267: u64;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v274: R<1>;
	let mut v277: u64;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v284: R<1>;
	let mut v287: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 1]);
	v38 = i1e0235fcea1e0a24(cx, fp.wrapping_add(4608), v18, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = and_r((lo::<1, 2>(v38)), splat(v44 as u32));
	(v48, v49, v50, v51) = (v18, v46, splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v55 = { let mut b = bits(&v48); let mut o = [0; 16]; if b != 0 { let _ix = words1(v49); let _ab: u64 = 0u64.wrapping_add((v42 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let mut b = bits(&v58); let mut o = [0; 16]; if b != 0 { let _ix = words1(v49); let _ab: u64 = 0u64.wrapping_add((v42 as u64)); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a1, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v63 = bsl_r(v58, v62, v55);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = bsl_r(v66, splat(if true { u32::MAX } else { 0 }), v50);
				v68 = orr_r(v51, v66);
				v69 = bic_r(v58, v68);
				v71 = ceq_r(v63, splat(4294967295u32 as u32));
				v72 = and_r(v69, v71);
				(v75, v76, v77, v78) = (v68, v72, v63, v67);
				break 'b4;
			} else {
				(v75, v76, v77, v78) = (v51, v22, v55, v50);
				break 'b4;
			}
		}
		'b7: {
			v79 = bic_r(v48, v75);
			v80 = bic_r(v79, v76);
			v81 = any(&v80);
			if v81 {
				v84 = i95ffc43305447d60(cx, fp.wrapping_add(4608), v80, a0, sub_r(v77, splat(1u32 as u32)), a1);
				v85 = v84;
				v86 = and_r(v80, v85);
				v87 = orr_r(v75, v86);
				v88 = bic_r(v80, v87);
				v89 = bic_r(v88, v76);
				v92 = bsl_r(v89, and_r(add_r(v49, splat(1u32 as u32)), splat(v44 as u32)), v49);
				(v95, v96) = (v87, v92);
				break 'b7;
			} else {
				(v95, v96) = (v75, v49);
				break 'b7;
			}
		}
		v97 = bic_r(v48, v95);
		v98 = any(&v97);
		if v98 {
			(v48, v49, v50, v51) = (v97, v96, v78, v95);
			continue 'l1;
		} else {
			'b14: {
				v102 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v103 = mul_r(splat(4u32 as u32), a1);
				v104 = cat_w(v103, R([vdupq_n_u32(0); 1]));
				{ let i = words1(v103); stj_u32(v18, v96, |j| ((0u64.wrapping_add((v102 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v109 = v78;
				v110 = and_r(v18, v109);
				v111 = any(&v110);
				if v111 {
					v114 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v111 {
						if ((0u32 < v114)) {
							v119 = 0u32;
							'l19: loop {
								'b27: {
									v124 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v124 == 0u64)) {
										break 'b27;
									} else {
										if v111 {
											v136 = a0.wrapping_add(((v124 as u64)));
											v137 = ide2349571c0550cb(cx, fp.wrapping_add(4608), v110, a0, a1, v119);
											v142 = and_r((lo::<1, 2>(shr64(mul64(v137, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v44 as u32));
											v145 = add64(splat64(v136 as u64), mul64(cat_w(v142, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v147 = { let mut b = bits(&v110); let mut o = [0; 16]; if b != 0 { let _ix = words1(v142); let _ab: u64 = 0u64.wrapping_add((v136 as u64)); let xs = words1(add_r(a1, splat(1u32 as u32)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											v154 = v124.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
											{ let i = words1(v103); stj_u32(v110, v147, |j| ((0u64.wrapping_add((v154 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b27;
										} else {
											break 'b27;
										}
									}
								}
								if v111 {
									v161 = v119.wrapping_add(1u32);
									if v111 {
										if ((v161 < v114)) {
											v119 = v161;
											continue 'l19;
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
				} else {
					break 'b14;
				}
			}
			v117 = any(&v18);
			if v117 {
				'b26: {
					v170 = R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
					v171 = and_r(v18, v170);
					v172 = any(&v171);
					if v172 {
						v176 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v172 {
							if ((0u32 < v176)) {
								v212 = 0u32;
								'l36: loop {
									'b44: {
										v213 = i4a615e132ca90605(cx, fp.wrapping_add(4608), v171, splat64(a0 as u64), a1, splat(v212 as u32));
										v214 = v213;
										v218 = (((a0.wrapping_add(((376u32.wrapping_add(v212) as u64))) as u64)) as *const u8).read_unaligned();
										v220 = (((v218 as u32)) == 1u32);
										v221 = v214;
										v223 = eor_r(v221, splat64(9223372036854775808u64 as u64));
										if v220 {
											v231 = lo::<1, 2>(v223);
											v237 = v231;
											break 'b44;
										} else {
											v235 = eor_r(((lo::<1, 2>(v221))), splat(2147483648u32 as u32));
											v237 = v235;
											break 'b44;
										}
									}
									'b47: {
										if v220 {
											v240 = lo::<1, 2>(shr64(v223, (32u64 as u32) % 64));
											v243 = v240;
											break 'b47;
										} else {
											v243 = splat(0u32 as u32);
											break 'b47;
										}
									}
									'b50: {
										v244 = a0.wrapping_add(776u64);
										v247 = v244.wrapping_add(((16u32.wrapping_mul(v212) as u64)));
										v248 = { let mut b = bits(&v171); let mut o = [0; 16]; if b != 0 { let a = [(v247 as u64); 16];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v250 = clt_r(v237, v248);
										v251 = and_r(v171, v250);
										v252 = any(&v251);
										if v252 {
											{ let b = bits(&v251); let xs = words1(v237); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.min(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v247 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v257 = v247.wrapping_add(4u64);
										v258 = { let mut b = bits(&v171); let mut o = [0; 16]; if b != 0 { let a = [(v257 as u64); 16];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v260 = cgt_r(v237, v258);
										v261 = and_r(v171, v260);
										v262 = any(&v261);
										if v262 {
											{ let b = bits(&v261); let xs = words1(v237); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v257 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v267 = v247.wrapping_add(8u64);
										v268 = { let mut b = bits(&v171); let mut o = [0; 16]; if b != 0 { let a = [(v267 as u64); 16];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v270 = clt_r(v243, v268);
										v271 = and_r(v171, v270);
										v272 = any(&v271);
										if v272 {
											{ let b = bits(&v271); let xs = words1(v243); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.min(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v267 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v277 = v247.wrapping_add(12u64);
										v278 = { let mut b = bits(&v171); let mut o = [0; 16]; if b != 0 { let a = [(v277 as u64); 16];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v280 = cgt_r(v243, v278);
										v281 = and_r(v171, v280);
										v282 = any(&v281);
										if v282 {
											{ let b = bits(&v281); let xs = words1(v243); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v277 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v172 {
										v287 = v212.wrapping_add(1u32);
										if v172 {
											if ((v287 < v176)) {
												v212 = v287;
												continue 'l36;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
				'b37: {
					v180 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v182 = a0.wrapping_add(((v180 as u64)));
					v185 = add64(splat64(v182 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v187 = { let mut b = bits(&v18); let mut o = [0; 16]; if b != 0 { let _ix = words1(v96); let _ab: u64 = 0u64.wrapping_add((v182 as u64)); let xs = words1(a2);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					v190 = v187;
					v191 = ceq_r(v190, splat((0i64 as i32) as u32));
					v194 = and_r(v191, cne_r(a2, splat((0i64 as i32) as u32)));
					v195 = bic_r(v18, v194);
					v196 = bsl_r(v195, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v197 = cne_r(v190, splat((0i64 as i32) as u32));
					v201 = and_r(v197, ceq_r(add_r(v190, a2), splat((0i64 as i32) as u32)));
					v202 = bic_r(v18, v201);
					v206 = sub_r(v196, bsl_r(v202, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v208 = cne_r(v206, splat((0i64 as i32) as u32));
					v209 = and_r(v18, v208);
					v210 = any(&v209);
					if v210 {
						v295 = a0.wrapping_add(644u64);
						{ let mut b = bits(&v209); if b != 0 { let a = [(v295 as u64); 16]; let xs = words1(v206);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v301 = mul64(v38, sx64(a2));
				v302 = a0.wrapping_add(636u64);
				v303 = lo::<1, 2>(v301);
				v304 = { let mut b = bits(&v18); let mut o = [0; 16]; if b != 0 { let a = [(v302 as u64); 16]; let xs = words1(v303);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v307 = clt_r(add_r(v304, v303), v304);
				v308 = bic_r(v18, v307);
				v309 = bsl_r(v308, splat(0u32 as u32), splat(1u32 as u32));
				v310 = a0.wrapping_add(640u64);
				{ let mut b = bits(&v18); if b != 0 { let a = [(v310 as u64); 16]; let xs = words1(add_r((lo::<1, 2>(shr64(v301, (32u64 as u32) % 64))), v309));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `po_drawn`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ae8ea80b65d2405(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) {
	let mut v4: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v45: bool;
	let mut v47: u32;
	v4 = k;
	i2b08e76f9a7e48fe(cx, fp.wrapping_add(3072), v4, a0, a1);
	v17 = eor_r(splat64(a2 as u64), mul64(cat_w(a3, R([vdupq_n_u32(0); 1])), splat64(11400714819323198485u64 as u64)));
	(v19, v20) = (v17, 63u32);
	'l1: loop {
		v21 = add64(v19, splat64(11400714819323198485u64 as u64));
		v24 = mul64(eor_r(v21, shr64(v21, (30u64 as u32) % 64)), splat64(13787848793156543929u64 as u64));
		v27 = mul64(eor_r(v24, shr64(v24, (27u64 as u32) % 64)), splat64(10723151780598845931u64 as u64));
		v29 = eor_r(v27, shr64(v27, (31u64 as u32) % 64));
		v31 = (v20.wrapping_add(1u32) as u64);
		v33 = lo::<1, 2>(({ let w0 = l64(v29); let w1 = l64(splat64(v31 as u64)); let mut _o = [0u64; 16]; let mut _m = bits(&v4); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
		v34 = add_r(a1, splat(24u32 as u32));
		v35 = add_r(v34, splat(v20 as u32));
		v37 = add64(splat64(a0 as u64), cat_w(v35, R([vdupq_n_u32(0); 1])));
		v38 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v35), 1);
		v39 = add_r(v34, v33);
		v41 = add64(splat64(a0 as u64), cat_w(v39, R([vdupq_n_u32(0); 1])));
		v42 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v39), 1);
		{ let i = words1(v35); stj_u8(v4, v42, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		{ let i = words1(v39); stj_u8(v4, v38, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v45 = any(&v4);
		if v45 {
			v47 = v20.wrapping_sub(1u32);
			if v45 {
				if ((v47 >= 1u32)) {
					(v19, v20) = (v21, v47);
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

/// `enc_field_bits`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3aea57f5899e6e5a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v2 = k;
		v8 = mul64(cat_w(a3, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
		v10 = ge64(a0, add64(v8, splat64(64u64 as u64)));
		v15 = orr_r(v10, ge64(v8, add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1])))));
		v16 = and_r(v2, v15);
		v17 = bic_r(v2, v16);
		v18 = any(&v17);
		if v18 {
			v21 = ge64(a0, v8);
			v22 = bic_r(v17, v21);
			v26 = shlv64(a2, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(a0, v8))), R([vdupq_n_u32(0); 1]))), splat(63)));
			v32 = bsl_w(v17, bsl_w(v22, shrv64(a2, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v8, a0))), R([vdupq_n_u32(0); 1]))), splat(63))), v26), splat64(0u64 as u64));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	return v35;
}

/// `merge_seal_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b3813da45d1efe8(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v8: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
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
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v151: u64;
	let mut v153: u64;
	let mut v159: u64;
	let mut v161: u32;
	let mut v165: u32;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(55808);
	i9698089b3dd3cd53(cx, fp.wrapping_add(38912), v8, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 15] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = iaa5f307f01ec3341(cx, fp.wrapping_add(38912), v8, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = id1ba8af78dbc54b1(cx, fp.wrapping_add(38912), v8, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v80 = v79.wrapping_add(360u64);
			v81 = (((v80 as u64)) as *const u32).read_unaligned();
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
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				v107 = cne_r(v94, splat(0u32 as u32));
				v108 = and_r(v103, v107);
				v109 = orr_r(v102, v108);
				v110 = bic_r(v103, v109);
				v111 = any(&v110);
				if v111 {
					'b14: {
						v114 = (fp as u64).wrapping_add(19968);
						v115 = (fp as u64).wrapping_add(58880);
						i7133b8dc8b2b8d1f(cx, fp.wrapping_add(38912), v110, v53, v68, v71, false, v114.wrapping_sub(v115));
						v119 = (((v114.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
						v120 = v68.wrapping_add(4u64);
						v121 = (((v120 as u64)) as *const u32).read_unaligned();
						v122 = i69bb0c54529c180e(cx, fp.wrapping_add(38912), v110, v53, v121);
						v123 = (fp as u64).wrapping_add(33792);
						v124 = (fp as u64).wrapping_add(41984);
						i3f3bdbd4039de31e(cx, fp.wrapping_add(38912), v110, v122, v119, v123.wrapping_sub(v124));
						v128 = (((v123.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
						v129 = (((v120 as u64)) as *const u32).read_unaligned();
						v130 = i69bb0c54529c180e(cx, fp.wrapping_add(38912), v110, v53, v129);
						v131 = (fp as u64).wrapping_add(38912);
						core::ptr::copy((v123 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
						v133 = (((v131 as u64)) as *const u64).read_unaligned();
						v135 = (((v133.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v135 != 0u32)))) {
							i9dc25aeee11e7bac(cx, fp.wrapping_add(38912), v110, v114, v130);
							break 'b14;
						} else {
							break 'b14;
						}
					}
					'b17: {
						icdb3d186727c86bd(cx, fp.wrapping_add(38912), v110, v114, v123, v130, 0u64);
						core::ptr::copy((v123 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
						v145 = (((v131 as u64)) as *const u64).read_unaligned();
						v147 = (((v145.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v147 != 0u32)))) {
							v151 = v79.wrapping_add(372u64);
							v153 = (((v130.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
							(((v151 as u64)) as *mut u32).write_unaligned(((v153 as u32)));
							break 'b17;
						} else {
							break 'b17;
						}
					}
					core::ptr::copy((v123 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
					v159 = (((v131 as u64)) as *const u64).read_unaligned();
					v161 = (((v159.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((v161 != 0u32)) {
						v165 = (((v128.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						(((v80 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v165)));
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

/// `ch_projects`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b442b49b50bbfdd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v16: bool;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v24: u32;
	let mut v25: u32;
	let mut v36: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: bool;
	let mut v40: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v55: u32;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v58: u32;
	let mut v62: u32;
	let mut v67: R<1>;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v78: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v193: u32;
	let mut v110: u32;
	let mut v100: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v117: bool;
	let mut v185: u32;
	let mut v135: bool;
	let mut v119: u32;
	let mut v129: bool;
	let mut v123: u32;
	let mut v126: u32;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v142: u32;
	let mut v146: u32;
	let mut v147: bool;
	let mut v150: bool;
	let mut v181: bool;
	let mut v182: R<1>;
	let mut v155: u32;
	let mut v159: u32;
	let mut v160: bool;
	let mut v163: bool;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v167: u32;
	let mut v170: bool;
	let mut v174: bool;
	let mut v177: bool;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v16 = false;
		v20 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = a1.wrapping_add(48u32);
		v22 = (0u32 < v20);
		if v22 {
			(v24, v25) = (v21, 0u32);
			'l3: loop {
				v29 = (((a0.wrapping_add(((v24.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v33 = v24.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v29))));
				v34 = any(&v3);
				if v34 {
					v44 = v25.wrapping_add(1u32);
					if v34 {
						if ((v44 < v20)) {
							(v24, v25) = (v33, v44);
							continue 'l3;
						} else {
							v36 = v33;
							break 'b4;
						}
					} else {
						v36 = v33;
						break 'b4;
					}
				} else {
					v36 = v33;
					break 'b4;
				}
			}
		} else {
			v36 = v21;
			break 'b4;
		}
	}
	'b12: {
		v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if v22 {
			(v52, v53, v54, v55) = (v21, v10, v16, 0u32);
			'l11: loop {
				'b18: {
					v58 = (((a0.wrapping_add(((v52 as u64))) as u64)) as *const u32).read_unaligned();
					v62 = (((a0.wrapping_add(((v52.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v62)) {
						(v72, v73, v74) = (0u32, v53, v54);
						'l17: loop {
							'b35: {
								'b25: {
									v78 = v52.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v72))));
									v80 = a0.wrapping_add(((v78 as u64)));
									v81 = (((v80 as u64)) as *const u32).read_unaligned();
									if ((v81 == 6u32)) {
										'b28: {
											if ((v58 == 1u32)) {
												break 'b28;
											} else {
												if ((v58 == 2u32)) {
													break 'b28;
												} else {
													break 'b25;
												}
											}
										}
										v100 = orr_r(v73, v3);
										(v95, v96) = (v100, true);
										break 'b35;
									} else {
										break 'b25;
									}
								}
								v110 = (((v80 as u64)) as *const u32).read_unaligned();
								if ((v110 != 1u32)) {
									(v95, v96) = (v73, v74);
									break 'b35;
								} else {
									if ((v58 == 9u32)) {
										(v95, v96) = (v73, v74);
										break 'b35;
									} else {
										'b44: {
											v117 = (0u32 < v40);
											if v117 {
												v135 = true;
												break 'b44;
											} else {
												v135 = v117;
												break 'b44;
											}
										}
										'b50: {
											if v135 {
												v119 = 0u32;
												'l49: loop {
													'b55: {
														v123 = v36.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v119))));
														v126 = (((a0.wrapping_add(((v123 as u64))) as u64)) as *const u32).read_unaligned();
														v127 = (v126 == 2u32);
														if v127 {
															v142 = (((a0.wrapping_add(((v123.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v146 = (((a0.wrapping_add(((v78.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v147 = (v142 == v146);
															v150 = v147;
															break 'b55;
														} else {
															v150 = v127;
															break 'b55;
														}
													}
													'b58: {
														if v150 {
															v155 = (((a0.wrapping_add(((v123.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v159 = (((a0.wrapping_add(((v78.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v160 = (v155 == v159);
															v163 = v160;
															break 'b58;
														} else {
															v163 = v150;
															break 'b58;
														}
													}
													v164 = bic_r(v3, v73);
													v165 = any(&v164);
													if v165 {
														v167 = v119.wrapping_add(1u32);
														if v165 {
															'b65: {
																v170 = (v167 < v40);
																if v170 {
																	v174 = if any(&v164) { ((!v163)) } else { v170 };
																	v177 = v174;
																	break 'b65;
																} else {
																	v177 = v170;
																	break 'b65;
																}
															}
															if v177 {
																v119 = v167;
																continue 'l49;
															} else {
																v129 = v163;
																break 'b50;
															}
														} else {
															v129 = v163;
															break 'b50;
														}
													} else {
														v129 = v163;
														break 'b50;
													}
												}
											} else {
												v129 = false;
												break 'b50;
											}
										}
										v130 = bic_r(v3, v73);
										if ((!v129)) {
											v181 = if any(&v130) { true } else { v74 };
											v182 = orr_r(v73, v130);
											(v95, v96) = (v182, v181);
											break 'b35;
										} else {
											(v95, v96) = (v73, v74);
											break 'b35;
										}
									}
								}
							}
							v97 = bic_r(v3, v95);
							v98 = any(&v97);
							if v98 {
								v185 = v72.wrapping_add(1u32);
								if v98 {
									if ((v185 < v62)) {
										(v72, v73, v74) = (v185, v95, v96);
										continue 'l17;
									} else {
										(v84, v85) = (v95, v96);
										break 'b18;
									}
								} else {
									(v84, v85) = (v95, v96);
									break 'b18;
								}
							} else {
								(v84, v85) = (v95, v96);
								break 'b18;
							}
						}
					} else {
						(v84, v85) = (v53, v54);
						break 'b18;
					}
				}
				v89 = v52.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v62))));
				v90 = bic_r(v3, v84);
				v91 = any(&v90);
				if v91 {
					v193 = v55.wrapping_add(1u32);
					if v91 {
						if ((v193 < v20)) {
							(v52, v53, v54, v55) = (v89, v84, v85, v193);
							continue 'l11;
						} else {
							(v65, v66) = (v84, v85);
							break 'b12;
						}
					} else {
						(v65, v66) = (v84, v85);
						break 'b12;
					}
				} else {
					(v65, v66) = (v84, v85);
					break 'b12;
				}
			}
		} else {
			(v65, v66) = (v10, v16);
			break 'b12;
		}
	}
	v67 = bic_r(v3, v65);
	return (if any(&v67) { false } else { v66 });
}

/// `phase_enc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c4ecb59d713a3d4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v6: R<1>;
	let mut v20: i64;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v152: R<2>;
	let mut v163: R<1>;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v161: R<2>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: i64;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v286: R<2>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v238: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v254: R<2>;
	let mut v259: R<2>;
	let mut v264: R<2>;
	let mut v269: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v386: bool;
	let mut v309: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v388: u32;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v327: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v332: R<2>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v341: R<2>;
	let mut v342: u64;
	let mut v343: u64;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: u64;
	let mut v349: u64;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: u64;
	let mut v365: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v374: R<1>;
	v6 = k;
	v20 = 0i64;
	v33 = 0u64;
	v34 = add64(a0, splat64(336u64 as u64));
	v35 = lda_u32(v34, v6);
	v36 = { let w0 = words1(a1); let w1 = words1(v35); let mut _o = [0u32; 16]; let mut _m = bits(&v6); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
	v37 = lda_u32(v34, v6);
	v38 = { let w0 = words1(a1); let w1 = words1(v37); let mut _o = [0u32; 16]; let mut _m = bits(&v6); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
	v39 = add64(a0, splat64(248u64 as u64));
	v41 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v42 = i25ac6410c62016d6(cx, fp.wrapping_add(25088), v6, v39, v41, v36);
	v44 = ceq_r(v42, splat(0u32 as u32));
	v45 = and_r(v6, v44);
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		'b5: {
			v50 = lda_u32(add64(a0, splat64(320u64 as u64)), v46);
			v52 = ceq_r(v50, splat(2u32 as u32));
			v53 = bic_r(v46, v52);
			v54 = mul_r(v38, splat(128u32 as u32));
			v56 = bsl_r(v53, splat(0u32 as u32), R([{ let r = 0usize; vshlq_u32(v54.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]));
			v57 = fla((fp as u64).wrapping_add(12544), 32);
			v58 = (l64(v39)[first(&v46) & 15] as u64);
			v60 = eq64(v39, splat64(v58 as u64));
			v61 = bic_r(v46, v60);
			v62 = any(&v61);
			if v62 {
				v65 = (fp as u64).wrapping_add(12544);
				v66 = (fp as u64).wrapping_add(30208);
				i8394d602ce7bd8b8(cx, fp.wrapping_add(25088), v46, v39, v36, splat(0u32 as u32), v56, v65.wrapping_sub(v66));
				break 'b5;
			} else {
				v70 = (fp as u64).wrapping_add(12544);
				v71 = (fp as u64).wrapping_add(30208);
				i967297ffd1c7dbf2(cx, fp.wrapping_add(25088), v46, v58, v36, 0u32, v56, v70.wrapping_sub(v71));
				break 'b5;
			}
		}
		'b8: {
			v76 = ld_u32(((fp as u64).wrapping_add(12544).wrapping_add(16u64)) as *const u8, iota(0), 32);
			v78 = ld_u32(((fp as u64).wrapping_add(12544).wrapping_add(20u64)) as *const u8, iota(0), 32);
			v79 = sub_r(v54, v76);
			v80 = add_r(v79, splat(128u32 as u32));
			v82 = clt_r(v78, v80);
			v83 = bic_r(v46, v82);
			v84 = bsl_r(v83, v80, v78);
			v85 = ceq_r(v42, splat(6u32 as u32));
			v86 = ife1b3eb81e1ae122(cx, fp.wrapping_add(25088), v46, a0, v57, splat(0u32 as u32));
			v87 = fla((fp as u64).wrapping_add(36608), 32);
			cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(12544), &v46, 32);
			v89 = v85;
			v90 = and_r(v46, v89);
			v91 = ld_u32(((fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
			v94 = and_r(v85, ceq_r(v91, splat(0u32 as u32)));
			v95 = and_r(v46, v94);
			v96 = bic_r(v46, v94);
			v97 = any(&v95);
			if v97 {
				v99 = fla((fp as u64).wrapping_add(36624), 32);
				v100 = ld_u32(((fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
				v102 = i46a9245359788d07(cx, fp.wrapping_add(38912), v95, a0, add_r(v100, splat(0u32 as u32)), splat(0u32 as u32));
				v105 = v102;
				break 'b8;
			} else {
				v105 = splat64(v20 as u64);
				break 'b8;
			}
		}
		'b11: {
			v106 = bsl_w(v96, splat64((0i64 as i64) as u64), v105);
			v107 = sub_r(v78, splat(1u32 as u32));
			v108 = ife1b3eb81e1ae122(cx, fp.wrapping_add(25088), v46, a0, v57, v107);
			cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(12544), &v46, 32);
			v110 = ld_u32(((fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
			v113 = and_r(v85, ceq_r(v110, splat(0u32 as u32)));
			v114 = and_r(v46, v113);
			v115 = bic_r(v46, v113);
			v116 = any(&v114);
			if v116 {
				v118 = fla((fp as u64).wrapping_add(36624), 32);
				v119 = ld_u32(((fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
				v121 = i46a9245359788d07(cx, fp.wrapping_add(38912), v114, a0, add_r(v119, v107), splat(0u32 as u32));
				v124 = v121;
				break 'b11;
			} else {
				v124 = splat64(v20 as u64);
				break 'b11;
			}
		}
		'b14: {
			v125 = bsl_w(v115, splat64((0i64 as i64) as u64), v124);
			v126 = cgt_r(v79, splat(0u32 as u32));
			v127 = v126;
			v128 = and_r(v46, v127);
			v129 = bic_r(v46, v127);
			v130 = any(&v128);
			if v130 {
				v133 = ife1b3eb81e1ae122(cx, fp.wrapping_add(25088), v128, a0, v57, sub_r(v79, splat(1u32 as u32)));
				v136 = v133;
				break 'b14;
			} else {
				v136 = splat64(v20 as u64);
				break 'b14;
			}
		}
		'b19: {
			v137 = bsl_w(v129, splat64((0i64 as i64) as u64), v136);
			if v130 {
				'b20: {
					v139 = sub_r(v79, splat(1u32 as u32));
					cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(12544), &v128, 32);
					v141 = and_r(v128, v89);
					v142 = ld_u32(((fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
					v145 = and_r(v85, ceq_r(v142, splat(0u32 as u32)));
					v146 = and_r(v128, v145);
					v147 = bic_r(v128, v145);
					v148 = any(&v146);
					if v148 {
						v154 = fla((fp as u64).wrapping_add(36624), 32);
						v155 = ld_u32(((fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
						v157 = i46a9245359788d07(cx, fp.wrapping_add(38912), v146, a0, add_r(v155, v139), splat(0u32 as u32));
						v160 = v157;
						break 'b20;
					} else {
						v160 = splat64(v20 as u64);
						break 'b20;
					}
				}
				v161 = bsl_w(v147, splat64((0i64 as i64) as u64), v160);
				v151 = v161;
				break 'b19;
			} else {
				v151 = splat64(v20 as u64);
				break 'b19;
			}
		}
		v152 = bsl_w(v129, splat64((0i64 as i64) as u64), v151);
		(v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v46, 0u32, splat64(v33 as u64), splat64(v20 as u64), splat64(v33 as u64), splat64(v20 as u64), splat64(v33 as u64), splat64(v20 as u64), splat(if false { u32::MAX } else { 0 }));
		'l21: loop {
			v172 = any(&v163);
			if v172 {
				v175 = clt_r(splat(v164 as u32), v42);
				v176 = and_r(v163, v175);
				v177 = any(&v176);
				if v177 {
					v180 = i5f1882215d2519df(cx, fp.wrapping_add(25088), v176, v164, v86, v106);
					v181 = i5f1882215d2519df(cx, fp.wrapping_add(25088), v176, v164, v108, v125);
					v182 = i7e5b1879f63e9fc1(cx, fp.wrapping_add(25088), v176, v180, v181, v78);
					v183 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
					v184 = i5f1882215d2519df(cx, fp.wrapping_add(25088), v176, v164, v137, v152);
					v186 = bsl_w(v176, splat64(((!0u64)) as u64), v165);
					v187 = bsl_w(v176, splat64((9223372036854775807i64 as i64) as u64), v166);
					v188 = fla((fp as u64).wrapping_add(18944), 16);
					v189 = add64(v188, splat64(0u64 as u64));
					stj_u64(v176, v186, |j| (((fp as u64).wrapping_add(18944).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
					v191 = add64(v188, splat64(8u64 as u64));
					stj_u64(v176, v187, |j| (((fp as u64).wrapping_add(18944).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
					v193 = ld_u64(((fp as u64).wrapping_add(18944).wrapping_add(0u64)) as *const u8, iota(0), 16);
					v194 = ld_u64(((fp as u64).wrapping_add(18944).wrapping_add(8u64)) as *const u8, iota(0), 16);
					v195 = bsl_w(v176, v193, v167);
					v196 = bsl_w(v176, v194, v168);
					v197 = bsl_w(v176, splat64(0u64 as u64), v165);
					v198 = bsl_w(v176, splat64(v183 as u64), v166);
					v199 = fla((fp as u64).wrapping_add(19968), 16);
					v200 = add64(v199, splat64(0u64 as u64));
					stj_u64(v176, v197, |j| (((fp as u64).wrapping_add(19968).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
					v202 = add64(v199, splat64(8u64 as u64));
					stj_u64(v176, v198, |j| (((fp as u64).wrapping_add(19968).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
					v204 = ld_u64(((fp as u64).wrapping_add(19968).wrapping_add(0u64)) as *const u8, iota(0), 16);
					v205 = ld_u64(((fp as u64).wrapping_add(19968).wrapping_add(8u64)) as *const u8, iota(0), 16);
					v206 = bsl_w(v176, v204, v169);
					v207 = bsl_w(v176, v205, v170);
					(v210, v211, v212, v213, v214, v215, v216, v217, v218, v219, v220, v221) = (v176, v79, v171, splat64((9223372036854775807i64 as i64) as u64), splat64(v183 as u64), v126, v184, splat(0u32 as u32), v195, v196, v206, v207);
					'l26: loop {
						'b31: {
							v222 = any(&v210);
							if v222 {
								v281 = clt_r(v211, v84);
								v282 = and_r(v210, v281);
								v283 = any(&v282);
								if v283 {
									'b36: {
										v286 = ife1b3eb81e1ae122(cx, fp.wrapping_add(25088), v282, a0, v57, v211);
										cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(12544), &v282, 32);
										v288 = and_r(v282, v89);
										v289 = ld_u32(((fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
										v292 = and_r(v85, ceq_r(v289, splat(0u32 as u32)));
										v293 = and_r(v282, v292);
										v294 = bic_r(v282, v292);
										v295 = any(&v293);
										if v295 {
											v298 = fla((fp as u64).wrapping_add(36624), 32);
											v299 = ld_u32(((fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
											v301 = i46a9245359788d07(cx, fp.wrapping_add(38912), v293, a0, add_r(v299, v211), splat(0u32 as u32));
											v304 = v301;
											break 'b36;
										} else {
											v304 = splat64(v20 as u64);
											break 'b36;
										}
									}
									'b42: {
										v305 = bsl_w(v294, splat64((0i64 as i64) as u64), v304);
										v306 = i5f1882215d2519df(cx, fp.wrapping_add(25088), v282, v164, v286, v305);
										if ((v164 == 0u32)) {
											v309 = v286;
											v312 = sub64(v309, v305);
											v313 = eor_r(v286, v305);
											v319 = bsl_r(v282, orr_r(v212, and_r(v85, lt64s(and_r(v313, eor_r(v286, v312)), splat64((0i64 as i64) as u64)))), v212);
											v322 = v319;
											break 'b42;
										} else {
											v322 = v212;
											break 'b42;
										}
									}
									v324 = lt64s(v306, v213);
									v325 = bic_r(v282, v324);
									v327 = bsl_w(v282, bsl_w(v325, v213, v306), v213);
									v329 = lt64s(v214, v306);
									v330 = bic_r(v282, v329);
									v332 = bsl_w(v282, bsl_w(v330, v214, v306), v214);
									v333 = ceq_r(v215, R([vdupq_n_u32(0); 1]));
									v336 = orr_r(v333, ne64(v306, v216));
									v337 = bic_r(v282, v336);
									v340 = bsl_r(v282, add_r(v217, bsl_r(v337, splat(0u32 as u32), splat(1u32 as u32))), v217);
									v341 = bsl_w(v282, v306, v216);
									v342 = (fp as u64).wrapping_add(22528);
									v343 = (fp as u64).wrapping_add(29696);
									i902e9f4677c0ee48(cx, fp.wrapping_add(25088), v282, v306, v180, v211, v182, v342.wrapping_sub(v343));
									v346 = fla((fp as u64).wrapping_add(22528), 16);
									v347 = fla((fp as u64).wrapping_add(23552), 16);
									v348 = (fp as u64).wrapping_add(23552);
									v349 = (fp as u64).wrapping_add(26624);
									if9348ed45395be99(cx, fp.wrapping_add(25088), v282, v188, v346, v348.wrapping_sub(v349));
									cpyb((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(23552), &v282, 16);
									v354 = ld_u64(((fp as u64).wrapping_add(23552).wrapping_add(0u64)) as *const u8, iota(0), 16);
									v356 = ld_u64(((fp as u64).wrapping_add(23552).wrapping_add(8u64)) as *const u8, iota(0), 16);
									v357 = bsl_w(v282, v354, v218);
									v358 = bsl_w(v282, v356, v219);
									v359 = fla((fp as u64).wrapping_add(24064), 16);
									v360 = (fp as u64).wrapping_add(24064);
									i685ca1b233967e99(cx, fp.wrapping_add(25088), v282, v199, v346, v360.wrapping_sub(v349));
									cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(24064), &v282, 16);
									v365 = ld_u64(((fp as u64).wrapping_add(24064).wrapping_add(0u64)) as *const u8, iota(0), 16);
									v367 = ld_u64(((fp as u64).wrapping_add(24064).wrapping_add(8u64)) as *const u8, iota(0), 16);
									v368 = bsl_w(v282, v365, v220);
									v369 = bsl_w(v282, v367, v221);
									v370 = bsl_r(v282, splat(if true { u32::MAX } else { 0 }), v215);
									v371 = bic_r(v282, v45);
									v372 = any(&v371);
									if v372 {
										v374 = add_r(v211, splat(1u32 as u32));
										(v210, v211, v212, v213, v214, v215, v216, v217, v218, v219, v220, v221) = (v371, v374, v322, v327, v332, v370, v341, v340, v357, v358, v368, v369);
										continue 'l26;
									} else {
										(v224, v225, v226, v227, v228, v229, v230, v231) = (v327, v332, v357, v358, v368, v369, v340, v322);
										break 'b31;
									}
								} else {
									(v224, v225, v226, v227, v228, v229, v230, v231) = (v213, v214, v218, v219, v220, v221, v217, v212);
									break 'b31;
								}
							} else {
								(v224, v225, v226, v227, v228, v229, v230, v231) = (v213, v214, v218, v219, v220, v221, v217, v212);
								break 'b31;
							}
						}
						'b37: {
							v232 = bic_r(v176, v45);
							v233 = fla((fp as u64).wrapping_add(25088), 104);
							cpy(at((fp as u64).wrapping_add(25088), iota(0), 104), l64(v39), &v232, 104);
							v235 = fla((fp as u64).wrapping_add(25124), 104);
							v236 = ld_u32(((fp as u64).wrapping_add(25124)) as *const u8, iota(0), 104);
							v237 = fla((fp as u64).wrapping_add(25176), 104);
							v238 = ld_u32(((fp as u64).wrapping_add(25176)) as *const u8, iota(0), 104);
							v244 = add_r(v236, mul_r(add_r(mul_r(add_r(mul_r(v36, v238), v38), splat(6u32 as u32)), splat(v164 as u32)), splat(64u32 as u32)));
							v245 = lda_u64(v39, v232);
							sta_u64(add64(v245, cat_w(v244, R([vdupq_n_u32(0); 1]))), v232, v224);
							v249 = lda_u64(v39, v232);
							sta_u64(add64(v249, cat_w(add_r(v244, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v232, v225);
							v254 = lda_u64(v39, v232);
							sta_u64(add64(v254, cat_w(add_r(v244, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v232, v226);
							v259 = lda_u64(v39, v232);
							sta_u64(add64(v259, cat_w(add_r(v244, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v232, v227);
							v264 = lda_u64(v39, v232);
							sta_u64(add64(v264, cat_w(add_r(v244, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v232, v228);
							v269 = lda_u64(v39, v232);
							sta_u64(add64(v269, cat_w(add_r(v244, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v232, v229);
							v274 = lda_u64(v39, v232);
							v277 = add64(v274, cat_w(add_r(v244, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
							v278 = (v164 == 0u32);
							if v278 {
								v377 = bsl_r(v232, v231, splat(if v278 { u32::MAX } else { 0 }));
								v380 = v377;
								break 'b37;
							} else {
								v380 = splat(if v278 { u32::MAX } else { 0 });
								break 'b37;
							}
						}
						v381 = v380;
						v382 = bic_r(v232, v381);
						sta_u32(v277, v232, orr_r(v230, bsl_r(v382, splat(0u32 as u32), splat(65536u32 as u32))));
						v386 = any(&v232);
						if v386 {
							v388 = v164.wrapping_add(1u32);
							(v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v232, v388, v197, v198, v226, v227, v228, v229, v231);
							continue 'l21;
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
	} else {
		return ;
	}
}

/// `consolidate_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c6e15bafc384f62(cx: Cx) {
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
	i73495156c957556b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_kderived`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c700f3d5b1cc584(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	'b5: {
		v0 = k;
		v10 = (l64(a0)[first(&v0) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 15] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = cne_r(a2, splat(4294967295u32 as u32));
				v24 = and_r(v21, clt_r(a3, splat(64u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = bic_r(v0, v24);
				v31 = lda_u8_o(add64(a1, cat_w(add_r(add_r(a2, splat(2712u32 as u32)), a3), R([vdupq_n_u32(0); 1]))), v25);
				v34 = and_r(cne_r(v31, splat(0u32 as u32)), splat(1));
				v35 = any(&v26);
				if v35 {
					v41 = ida8d96b1318bb928(cx, fp.wrapping_add(8704), v26, a0, a4);
					v43 = bsl_r(v26, and_r(v41, splat(1)), v34);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v34;
					break 'b6;
				}
			}
			v47 = cne_r(v46, R([vdupq_n_u32(0); 1]));
			v39 = v47;
			break 'b5;
		} else {
			v37 = iaf24c189d90753a8(cx, fp.wrapping_add(0), v0, v10, v14, a2, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `enc_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c7678cc9fc461af(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<1> {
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
		i59cc112ca5941336(cx, fp.wrapping_add(8704), v2, a0, v88, splat(0u32 as u32), 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		i59cc112ca5941336(cx, fp.wrapping_add(8704), v2, a0, v90, splat(0u32 as u32), 0u32, 8u32);
		if ((v33 == 0u32)) {
			v106 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = ib623af8fb34bfcf3(cx, fp.wrapping_add(8704), v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			v101 = ceq_r(v99, splat(4294967295u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				i59cc112ca5941336(cx, fp.wrapping_add(8704), v103, a0, v88, v99, v95, 8u32);
				i8ea59e741adc741f(cx, fp.wrapping_add(8704), v103, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v113 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v106 = v113;
					break 'b3;
				} else {
					if v104 {
						i59cc112ca5941336(cx, fp.wrapping_add(8704), v103, a0, v90, add_r(v99, splat(8u32.wrapping_mul(v95) as u32)), v96, 8u32);
						i8ea59e741adc741f(cx, fp.wrapping_add(8704), v103, a1, a2, v96, 1u32, a4, a5, a6, a7);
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

/// `cand_id`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3caf2070122a55a5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v72: u64;
	let mut v73: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	'b5: {
		v0 = k;
		v5 = 0u32;
		v12 = cne_r(lda_u8(add64(a1, splat64(20u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
		v13 = v12;
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a1, splat64(12u64 as u64));
			v19 = lda_u32(v18, v15);
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v15);
			v24 = clt_r(a2, sub_r(v19, v21));
			v25 = and_r(v15, v24);
			v26 = lda_u32(v20, v25);
			v28 = bsl_r(v25, add_r(v26, a2), a2);
			v29 = orr_r(v14, v25);
			v30 = bic_r(v15, v29);
			v31 = any(&v30);
			if v31 {
				v36 = lda_u32(v18, v30);
				v37 = lda_u32(v20, v30);
				v39 = sub_r(a2, sub_r(v36, v37));
				v41 = lda_u32(add64(a1, splat64(4u64 as u64)), v30);
				(v44, v45, v46, v47, v48, v49) = (v30, v41, splat(v5 as u32), v39, v28, v29);
				'l6: loop {
					'b11: {
						v50 = any(&v44);
						if v50 {
							v55 = lda_u32(a1, v44);
							v56 = cne_r(v45, v55);
							v59 = and_r(v56, cne_r(v45, splat(4294967295u32 as u32)));
							v60 = and_r(v44, v59);
							v61 = any(&v60);
							if v61 {
								'b14: {
									v64 = fla((fp as u64).wrapping_add(6912), 80);
									v65 = (l64(a0)[first(&v60) & 15] as u64);
									v67 = eq64(a0, splat64(v65 as u64));
									v68 = bic_r(v60, v67);
									v69 = any(&v68);
									if v69 {
										v72 = (fp as u64).wrapping_add(6912);
										v73 = (fp as u64).wrapping_add(22016);
										i86478f4adad072ea(cx, fp.wrapping_add(13312), v60, a0, v45, v72.wrapping_sub(v73));
										break 'b14;
									} else {
										v77 = (fp as u64).wrapping_add(6912);
										v78 = (fp as u64).wrapping_add(22016);
										ie549eebd2846b22d(cx, fp.wrapping_add(13312), v60, v65, v45, v77.wrapping_sub(v78));
										break 'b14;
									}
								}
								'b17: {
									v83 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(52u64)) as *const u8, iota(0), 80);
									v84 = bsl_r(v60, v83, v46);
									v85 = i317a612b8e3ead77(cx, fp.wrapping_add(13312), v60, v64);
									v87 = clt_r(v47, v85);
									v88 = and_r(v60, v87);
									v89 = any(&v88);
									if v89 {
										v91 = icb2d6fdf8a2ca57e(cx, fp.wrapping_add(13312), v88, a0, v64, v47);
										v92 = lda_u32(v20, v88);
										v94 = clt_r(v91, v92);
										v95 = bic_r(v88, v94);
										v97 = bsl_r(v88, bsl_r(v95, splat(4294967295u32 as u32), v91), v48);
										v98 = orr_r(v49, v88);
										(v101, v102) = (v98, v97);
										break 'b17;
									} else {
										(v101, v102) = (v49, v48);
										break 'b17;
									}
								}
								v103 = bic_r(v60, v101);
								v105 = bsl_r(v103, sub_r(v47, v85), v47);
								v106 = bsl_r(v103, v84, v45);
								(v44, v45, v46, v47, v48, v49) = (v103, v106, v84, v105, v102, v101);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v52 = bic_r(v30, v49);
					v53 = bsl_r(v52, splat(4294967295u32 as u32), v48);
					v34 = v53;
					break 'b5;
				}
			} else {
				v34 = v28;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `merge_places`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cb37035af182a5d(cx: Cx) {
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
	i1c11ca0650f20ee9(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `xt_full`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cb4146fa937f6fa(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u64) {
	let mut v0: R<1>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v0 = k;
	v24 = fla((fp as u64).wrapping_add(9728), 280);
	cpy(at((fp as u64).wrapping_add(9728), iota(0), 280), l64(a0), &v0, 176);
	v26 = add64(v24, splat64(200u64 as u64));
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(200u64), iota(0), 280), l64(a4), &v0, 56);
	v28 = fla((fp as u64).wrapping_add(18944), 280);
	v29 = add64(splat64(a11 as u64), v28);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(0u64), iota(0), 280), at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 280), &v0, 176);
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(200u64), iota(0), 280), at((fp as u64).wrapping_add(9728).wrapping_add(200u64), iota(0), 280), &v0, 56);
	stj_u64(v0, a1, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, a2, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a5, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(256u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a6, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(260u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a7, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a8, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(268u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a9, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	stj_u32(v0, a10, |j| (((fp as u64).wrapping_add(18944).wrapping_add((a11 as u64)).wrapping_add(276u64)).wrapping_add(j as u64 * 280)) as *mut u8);
	return ;
}

