//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `own_alive`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39176bf16c449726(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v16 = ceq_r(v14, R([vdupq_n_u32(0); 1]));
			v17 = and_r(v1, v16);
			v18 = bic_r(v1, v17);
			v19 = any(&v18);
			if v19 {
				'b8: {
					v26 = lda_u32(add64(a0, splat64(44u64 as u64)), v18);
					v27 = sub_r(a1, v26);
					v28 = lda_u64(a0, v18);
					v29 = i6e5562f3d047e8fb(cx, fp.wrapping_add(3584), v18, v28, v27);
					v30 = v29;
					v31 = and_r(v18, v30);
					v32 = any(&v31);
					if v32 {
						v35 = lda_u64(a0, v31);
						v36 = i3a3ab2160ca445c0(cx, fp.wrapping_add(3584), v31, v35, v27);
						v38 = bsl_r(v31, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v29);
						v41 = v38;
						break 'b8;
					} else {
						v41 = v29;
						break 'b8;
					}
				}
				v42 = bsl_r(v18, v41, splat(if true { u32::MAX } else { 0 }));
				v23 = v42;
				break 'b5;
			} else {
				v23 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v21 = i2c3a2d3318a13d2a(cx, fp.wrapping_add(0), v1, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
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

/// `layer_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i392aebdbef70acc5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v94: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	'b5: {
		v3 = k;
		v15 = (l64(a0)[first(&v3) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i18620385e8963c94(cx, fp.wrapping_add(6144), v3, a0, a1);
			v23 = ceq_r(v21, splat(4294967295u32 as u32));
			v24 = and_r(v3, v23);
			v25 = bic_r(v3, v24);
			v26 = any(&v25);
			if v26 {
				v32 = add64(a0, splat64(16u64 as u64));
				v33 = lda_u64(v32, v25);
				v35 = lda_u32_o(add64(v33, splat64(8u64 as u64)), v25);
				v36 = lda_u64(v32, v25);
				v37 = i398d144f8e5d48c3(cx, fp.wrapping_add(6144), v25, v36);
				v38 = cat_w(v35, R([vdupq_n_u32(0); 1]));
				v39 = add64(a0, splat64(8u64 as u64));
				v40 = lda_u64(v39, v25);
				v41 = i4d7a9cd66337cffc(cx, fp.wrapping_add(7680), v25, v40, 0u32, v21, splat(5u32 as u32), 0u64);
				v45 = add64(v38, cat_w((lo::<1, 2>(v41)), R([vdupq_n_u32(0); 1])));
				v46 = lda_u64(v39, v25);
				v47 = i4d7a9cd66337cffc(cx, fp.wrapping_add(7680), v25, v46, 0u32, v21, splat(3u32 as u32), 0u64);
				v51 = add64(v45, cat_w((lo::<1, 2>(v47)), R([vdupq_n_u32(0); 1])));
				v52 = cat_w(v37, R([vdupq_n_u32(0); 1]));
				v53 = lt64(v52, v45);
				v56 = orr_r(v53, lt64(v52, v51));
				v57 = and_r(v25, v56);
				v58 = orr_r(v24, v57);
				v59 = bic_r(v25, v58);
				v60 = any(&v59);
				if v60 {
					v63 = lo::<1, 2>(v45);
					v64 = lo::<1, 2>(v51);
					(v67, v68, v69) = (v59, v63, v64);
					'l8: loop {
						'b13: {
							v70 = any(&v67);
							if v70 {
								v78 = clt_r(v68, v69);
								v79 = and_r(v67, v78);
								v80 = any(&v79);
								if v80 {
									'b18: {
										v85 = add_r(v68, R([{ let r = 0usize; vshlq_u32(sub_r(v69, v68).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
										v87 = lda_u64(add64(a0, splat64(72u64 as u64)), v79);
										v89 = ne64(v87, splat64(0u64 as u64));
										v90 = and_r(v79, v89);
										v91 = any(&v90);
										if v91 {
											{ let mut b = bits(&v90); if b != 0 { let a = l64(v87); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
											break 'b18;
										} else {
											break 'b18;
										}
									}
									v97 = lda_u64(v32, v79);
									v98 = i4d7a9cd66337cffc(cx, fp.wrapping_add(7680), v79, v97, 0u32, v85, splat(1u32 as u32), 0u64);
									v102 = clt_r((lo::<1, 2>(v98)), a2);
									v103 = and_r(v79, v102);
									v104 = bic_r(v79, v102);
									v106 = bsl_r(v103, add_r(v85, splat(1u32 as u32)), v68);
									v107 = bsl_r(v104, v85, v69);
									v108 = bic_r(v79, v58);
									(v67, v68, v69) = (v108, v106, v107);
									continue 'l8;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
						'b19: {
							v72 = clt_r(v68, v64);
							v73 = v72;
							v74 = and_r(v59, v73);
							v75 = any(&v74);
							if v75 {
								v110 = lda_u64(v32, v74);
								v111 = i4d7a9cd66337cffc(cx, fp.wrapping_add(7680), v74, v110, 0u32, v68, splat(1u32 as u32), 0u64);
								v115 = bsl_r(v74, ceq_r((lo::<1, 2>(v111)), a2), v72);
								v118 = v115;
								break 'b19;
							} else {
								v118 = v72;
								break 'b19;
							}
						}
						v119 = bsl_r(v59, v118, splat(if false { u32::MAX } else { 0 }));
						v30 = v119;
						break 'b5;
					}
				} else {
					v30 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v30 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v28 = i11e22a0bd05bfe14(cx, fp.wrapping_add(0), v3, v15, a1, a2);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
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

/// `po_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3951d6d15627343c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v12 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a1 as u64)) as *const u64).read_unaligned();
		v17 = clt_r(a2, splat(64u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v17);
		v20 = any(&v18);
		if v20 {
			v22 = v14.wrapping_add(1712u32);
			v24 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), a2));
			v27 = ldg_u32_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v18, v24), 1);
			v30 = v27;
			break 'b3;
		} else {
			v30 = splat(v9 as u32);
			break 'b3;
		}
	}
	'b6: {
		v31 = any(&v19);
		if v31 {
			v34 = ibe1a48b89646de52(cx, fp.wrapping_add(11776), v19, a0, v15, a1.wrapping_add(72u64), a2);
			v35 = bsl_r(v19, v34, v30);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v30;
			break 'b6;
		}
	}
	return v38;
}

/// `wv_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3982732bd38ace44(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v15: u32;
	let mut v28: u32;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v161: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	'b5: {
		v2 = k;
		v15 = 0u32;
		v28 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v28 as u32), a3), splat(0u32 as u32))));
		v35 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v32), 1);
		v36 = i8e6c54258fbdf2b2(cx, fp.wrapping_add(3584), v2, a0, v35, a4);
		v38 = add64(splat64(a0 as u64), cat_w(v36, R([vdupq_n_u32(0); 1])));
		v39 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v36), 1);
		v40 = ceq_r(v39, splat(6u32 as u32));
		v44 = ceq_r(orr_r(v40, ceq_r(v39, splat(8u32 as u32))), R([vdupq_n_u32(0); 1]));
		v45 = and_r(v2, v44);
		v46 = bic_r(v2, v45);
		v47 = any(&v46);
		if v47 {
			v49 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v46, v36), 1);
			v51 = ceq_r(v49, splat(8u32 as u32));
			v52 = and_r(v46, v51);
			v53 = bsl_r(v52, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
			v54 = orr_r(v45, v52);
			v55 = bic_r(v46, v54);
			v56 = any(&v55);
			if v56 {
				'b8: {
					v61 = ia6831a88f2d0de84(cx, fp.wrapping_add(3584), v55, a0, v36);
					v62 = v61;
					v63 = and_r(v55, v62);
					v64 = any(&v63);
					if v64 {
						v67 = i47dfd46a6356521d(cx, fp.wrapping_add(3584), v63, a0, v35);
						v69 = bsl_r(v63, cne_r(v67, splat(0u32 as u32)), v61);
						v72 = v69;
						break 'b8;
					} else {
						v72 = v61;
						break 'b8;
					}
				}
				'b13: {
					v73 = v72;
					v74 = and_r(v55, v73);
					v75 = any(&v74);
					if v75 {
						'b14: {
							v77 = add_r(v36, splat(4u32 as u32));
							v80 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v74, v77), 1);
							v83 = i35eeb4bfdc4f7521(cx, fp.wrapping_add(3584), v74, a1, add_r(sub_r(v80, splat(1u32 as u32)), splat(0u32 as u32)));
							v84 = ceq_r(v83, splat(4294967295u32 as u32));
							v85 = v84;
							v86 = bic_r(v74, v85);
							v87 = any(&v86);
							if v87 {
								v99 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v83), splat(4u32 as u32))));
								v102 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v86, v99), 1);
								v104 = bsl_r(v86, ceq_r(v102, splat(4294967295u32 as u32)), v84);
								v107 = v104;
								break 'b14;
							} else {
								v107 = v84;
								break 'b14;
							}
						}
						v108 = v107;
						v109 = and_r(v74, v108);
						v110 = bsl_r(v109, splat(4294967293u32 as u32), v53);
						v111 = orr_r(v54, v109);
						v112 = bic_r(v74, v111);
						v113 = any(&v112);
						if v113 {
							'b24: {
								v118 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v83), splat(4u32 as u32))));
								v121 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v112, v118), 1);
								v124 = ceq_r(R([{ let r = 0usize; vshlq_u32(v121.0[r], vdupq_n_s32(-3)) }]), splat(a5 as u32));
								v125 = and_r(v112, v124);
								v126 = bic_r(v112, v124);
								v127 = any(&v125);
								if v127 {
									v130 = and_r(v121, splat(7));
									v133 = v130;
									break 'b24;
								} else {
									v133 = splat(v15 as u32);
									break 'b24;
								}
							}
							v135 = bsl_r(v112, bsl_r(v126, splat(4294967295u32 as u32), v133), v110);
							v136 = orr_r(v111, v112);
							(v90, v91, v92) = (v136, v121, v135);
							break 'b13;
						} else {
							(v90, v91, v92) = (v111, splat(v15 as u32), v110);
							break 'b13;
						}
					} else {
						(v90, v91, v92) = (v54, splat(v15 as u32), v53);
						break 'b13;
					}
				}
				v93 = bic_r(v55, v90);
				v94 = any(&v93);
				if v94 {
					'b23: {
						v138 = i47dfd46a6356521d(cx, fp.wrapping_add(3584), v93, a0, v35);
						v140 = ceq_r(v138, splat(0u32 as u32));
						v141 = and_r(v93, v140);
						v142 = bic_r(v93, v140);
						v143 = any(&v141);
						if v143 {
							v147 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
							v149 = add_r(splat(v147 as u32), mul_r(splat(4u32 as u32), v35));
							v152 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v141, v149), 1);
							v153 = add_r(v152, splat(44u32 as u32));
							v156 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v141, v153), 1);
							v157 = bsl_r(v141, v156, v91);
							v160 = v157;
							break 'b23;
						} else {
							v160 = v91;
							break 'b23;
						}
					}
					'b29: {
						v161 = any(&v142);
						if v161 {
							'b30: {
								v163 = add_r(v36, splat(4u32 as u32));
								v166 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v142, v163), 1);
								v167 = i35eeb4bfdc4f7521(cx, fp.wrapping_add(3584), v142, a1, v166);
								v168 = bsl_r(v142, v167, splat(4294967295u32 as u32));
								v169 = ceq_r(v168, splat(4294967295u32 as u32));
								v170 = v169;
								v171 = bic_r(v142, v170);
								v172 = any(&v171);
								if v172 {
									v185 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v168), splat(4u32 as u32))));
									v188 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v171, v185), 1);
									v190 = bsl_r(v171, ceq_r(v188, splat(4294967295u32 as u32)), v169);
									v193 = v190;
									break 'b30;
								} else {
									v193 = v169;
									break 'b30;
								}
							}
							v194 = v193;
							v195 = and_r(v142, v194);
							v196 = bsl_r(v195, splat(4294967293u32 as u32), v92);
							v197 = orr_r(v90, v195);
							v198 = bic_r(v142, v197);
							v199 = any(&v198);
							if v199 {
								v204 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v168), splat(4u32 as u32))));
								v207 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v198, v204), 1);
								v208 = bsl_r(v198, v207, v160);
								(v175, v176, v177, v178) = (v197, v208, v196, v168);
								break 'b29;
							} else {
								(v175, v176, v177, v178) = (v197, v160, v196, v168);
								break 'b29;
							}
						} else {
							(v175, v176, v177, v178) = (v90, v160, v92, splat(4294967295u32 as u32));
							break 'b29;
						}
					}
					v179 = bic_r(v93, v175);
					v180 = any(&v179);
					if v180 {
						v211 = ceq_r(v176, splat(4294967295u32 as u32));
						v212 = v211;
						v213 = bic_r(v179, v212);
						v217 = orr_r(v211, cne_r(R([{ let r = 0usize; vshlq_u32(v176.0[r], vdupq_n_s32(-3)) }]), splat(a5 as u32)));
						v218 = and_r(v179, v217);
						v219 = bsl_r(v218, splat(4294967295u32 as u32), v177);
						v220 = orr_r(v175, v218);
						v221 = bic_r(v179, v220);
						v222 = any(&v221);
						if v222 {
							'b39: {
								v225 = cne_r(v178, splat(4294967295u32 as u32));
								v226 = v225;
								v227 = and_r(v221, v226);
								v228 = any(&v227);
								if v228 {
									v231 = add_r(v36, splat(12u32 as u32));
									v234 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v227, v231), 1);
									v237 = bsl_r(v227, cne_r(and_r(v234, splat(16777216u32 as u32)), splat(0u32 as u32)), v225);
									v240 = v237;
									break 'b39;
								} else {
									v240 = v225;
									break 'b39;
								}
							}
							'b42: {
								v241 = v240;
								v242 = and_r(v221, v241);
								v243 = any(&v242);
								if v243 {
									v245 = i47dfd46a6356521d(cx, fp.wrapping_add(5120), v242, a0, v35);
									v246 = ceq_r(v245, splat(0u32 as u32));
									v248 = orr_r(v246, ceq_r(v245, splat(5u32 as u32)));
									v250 = orr_r(v248, ceq_r(v245, splat(6u32 as u32)));
									v252 = orr_r(v250, ceq_r(v245, splat(10u32 as u32)));
									v256 = bsl_r(v242, ceq_r(orr_r(v252, ceq_r(v245, splat(11u32 as u32))), R([vdupq_n_u32(0); 1])), v240);
									v259 = v256;
									break 'b42;
								} else {
									v259 = v240;
									break 'b42;
								}
							}
							'b47: {
								v260 = v259;
								v261 = and_r(v221, v260);
								v262 = any(&v261);
								if v262 {
									'b48: {
										v267 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v178), splat(7u32 as u32))));
										v270 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v261, v267), 1);
										v272 = ceq_r(v270, splat(4294967295u32 as u32));
										v273 = bic_r(v261, v272);
										v274 = any(&v273);
										if v274 {
											v285 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v270), splat(4u32 as u32))));
											v288 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v273, v285), 1);
											v289 = bsl_r(v273, v288, splat(4294967295u32 as u32));
											v292 = v289;
											break 'b48;
										} else {
											v292 = splat(4294967295u32 as u32);
											break 'b48;
										}
									}
									v293 = ceq_r(v292, splat(4294967295u32 as u32));
									v294 = v293;
									v295 = bic_r(v261, v294);
									v299 = orr_r(v293, cne_r(R([{ let r = 0usize; vshlq_u32(v292.0[r], vdupq_n_s32(-3)) }]), splat(a5 as u32)));
									v300 = and_r(v261, v299);
									v301 = bsl_r(v300, splat(4294967292u32 as u32), v219);
									v302 = orr_r(v220, v300);
									(v277, v278) = (v302, v301);
									break 'b47;
								} else {
									(v277, v278) = (v220, v219);
									break 'b47;
								}
							}
							v279 = bic_r(v221, v277);
							v280 = any(&v279);
							if v280 {
								v305 = bsl_r(v279, and_r(v176, splat(7)), v278);
								v59 = v305;
								break 'b5;
							} else {
								v59 = v278;
								break 'b5;
							}
						} else {
							v59 = v219;
							break 'b5;
						}
					} else {
						v59 = v177;
						break 'b5;
					}
				} else {
					v59 = v92;
					break 'b5;
				}
			} else {
				v59 = v53;
				break 'b5;
			}
		} else {
			v59 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v59;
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

/// `wave_semi_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i399ffbf7726b166a(cx: Cx) {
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
	i9f8110d7253d3841(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39b3130b6bc5d9aa(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v7, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7680), 176);
	v58 = (l64(v57)[first(&v7) & 15] as u64);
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
				v71 = i87057725da760e23(cx, fp.wrapping_add(27136), v63, v69);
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
								i1c9e7a3b96f93dcf(cx, fp.wrapping_add(46592), v116, v147, v143, v146, true, v149.wrapping_sub(v150));
								v154 = (((v149.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
								v155 = bsl_r(v116, splat(v154 as u32), v85);
								v156 = v143.wrapping_add(4u64);
								v157 = (((v156 as u64)) as *const u32).read_unaligned();
								v158 = i69bb0c54529c180e(cx, fp.wrapping_add(46592), v116, v147, v157);
								v159 = v154;
								v160 = (fp as u64).wrapping_add(43776);
								v161 = (fp as u64).wrapping_add(49664);
								i3f3bdbd4039de31e(cx, fp.wrapping_add(46592), v116, v158, v159, v160.wrapping_sub(v161));
								v165 = (((v160.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v166 = bsl_r(v116, splat(v165 as u32), v86);
								v167 = (((v156 as u64)) as *const u32).read_unaligned();
								v168 = i69bb0c54529c180e(cx, fp.wrapping_add(46592), v116, v147, v167);
								v169 = v165;
								(v172, v173, v174) = (v169, v155, v166);
								break 'b25;
							} else {
								(v172, v173, v174) = (v45, v85, v86);
								break 'b25;
							}
						}
						v176 = (words1(bsl_r(v138, splat(0u32 as u32), splat(v172 as u32)))[first(&v63) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v63, v93, v176);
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v63);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_sketch_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39b537796efc0a9d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
								v143 = i21e5e32cdb40a1c4(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `atoms_append`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39c717d02a17023c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v3: R<1>;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v49: u32;
	let mut v53: u32;
	let mut v95: u32;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v80: i64;
	let mut v83: i32;
	let mut v88: u32;
	let mut v89: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v142: bool;
	let mut v145: bool;
	let mut v97: u32;
	let mut v98: u32;
	let mut v101: u32;
	let mut v102: u32;
	let mut v104: i64;
	let mut v107: i32;
	let mut v111: u32;
	let mut v112: u32;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u32;
	let mut v121: i64;
	let mut v124: i32;
	let mut v149: u32;
	let mut v150: u32;
	let mut v161: u32;
	let mut v151: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v159: bool;
	let mut v162: bool;
	let mut v166: u32;
	let mut v174: u32;
	let mut v175: bool;
	let mut v178: bool;
	let mut v181: bool;
	'b3: {
		v3 = k;
		v24 = (((a0 as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v31 = v24.wrapping_add(((v26.wrapping_add(32u32) as u64)));
		v32 = (((v31 as u64)) as *const u32).read_unaligned();
		v35 = v24.wrapping_add(((v26.wrapping_add(40u32) as u64)));
		v36 = (((v35 as u64)) as *const u32).read_unaligned();
		v40 = (((v24.wrapping_add(((v26.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = id3614f63706a131a(cx, fp.wrapping_add(5120), v3, a1);
		v44 = v24.wrapping_add(((v26.wrapping_add(56u32) as u64)));
		v45 = (((v44 as u64)) as *const u32).read_unaligned();
		v49 = (((v24.wrapping_add(((v26.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v53 = (((v24.wrapping_add(((v26.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v32 >= v53)) {
			v95 = 4294967295u32;
			break 'b3;
		} else {
			if ((v36 > v49)) {
				v95 = 4294967295u32;
				break 'b3;
			} else {
				if ((v41 > v49.wrapping_sub(v36))) {
					v95 = 4294967295u32;
					break 'b3;
				} else {
					if ((v45 >= (((((((v40 as u64)).wrapping_add(1u64)).checked_div(4u64).unwrap_or(0)).wrapping_mul(3u64)) as u32)))) {
						v95 = 4294967295u32;
						break 'b3;
					} else {
						'b12: {
							v75 = (((v24.wrapping_add(((v26.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
							v76 = v75.wrapping_add(v32);
							v77 = v26.wrapping_add(88u32);
							v80 = (((v77 & ((!0u32)))) as i64);
							v83 = (((v24.wrapping_add(((v77 as u64))) as u64)) as *const i32).read_unaligned();
							v88 = ((v80.wrapping_add((((v83 as i64)).wrapping_mul((1i64 as i64)))) as u32)).wrapping_add(v36);
							v89 = (fp as u64).wrapping_add(3584);
							(((v89 as u64)) as *mut u32).write_unaligned(v28);
							v91 = (fp as u64).wrapping_add(3840);
							v92 = ib1f83133fdd472f8(cx, fp.wrapping_add(5120), v3, a1, v89, v91);
							v93 = (v92 != 0u32);
							if v93 {
								v142 = (v92 != 4294967295u32);
								v145 = v142;
								break 'b12;
							} else {
								v145 = v93;
								break 'b12;
							}
						}
						'b16: {
							if v145 {
								(v97, v98) = (v92, v88);
								'l15: loop {
									'b20: {
										if ((0u32 < v97)) {
											(v149, v150) = (v98, 0u32);
											'l19: loop {
												v151 = v149.wrapping_add(1u32);
												v153 = v24.wrapping_add(((v149 as u64)));
												v154 = (((v91 as u64)) as *const u32).read_unaligned();
												(((v153 as u64)) as *mut u8).write_unaligned(((v154.wrapping_shr(8u32.wrapping_mul(v150) as u32) as u8)));
												v159 = any(&v3);
												if v159 {
													v166 = v150.wrapping_add(1u32);
													if v159 {
														if ((v166 < v97)) {
															(v149, v150) = (v151, v166);
															continue 'l19;
														} else {
															v161 = v151;
															break 'b20;
														}
													} else {
														v161 = v151;
														break 'b20;
													}
												} else {
													v161 = v151;
													break 'b20;
												}
											}
										} else {
											v161 = v98;
											break 'b20;
										}
									}
									v162 = any(&v3);
									if v162 {
										'b31: {
											v174 = ib1f83133fdd472f8(cx, fp.wrapping_add(5120), v3, a1, v89, v91);
											v175 = (v174 != 0u32);
											if v175 {
												v178 = (v174 != 4294967295u32);
												v181 = v178;
												break 'b31;
											} else {
												v181 = v175;
												break 'b31;
											}
										}
										if v181 {
											(v97, v98) = (v174, v161);
											continue 'l15;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						}
						v101 = v26.wrapping_add(64u32);
						v102 = (!7u32);
						v104 = (((v101 & v102)) as i64);
						v107 = (((v24.wrapping_add(((v101 as u64))) as u64)) as *const i32).read_unaligned();
						v111 = (v104.wrapping_add((((v107 as i64)).wrapping_mul((8i64 as i64)))) as u32);
						v112 = 8u32.wrapping_mul(v32);
						v115 = v24.wrapping_add(((v111.wrapping_add(v112) as u64)));
						v117 = (v36.wrapping_add(v41) as u64);
						(((v115 as u64)) as *mut u64).write_unaligned(v117);
						v119 = v26.wrapping_add(72u32);
						v121 = (((v119 & v102)) as i64);
						v124 = (((v24.wrapping_add(((v119 as u64))) as u64)) as *const i32).read_unaligned();
						(((v24.wrapping_add((((((v121.wrapping_add((((v124 as i64)).wrapping_mul((8i64 as i64)))) as u32)).wrapping_add(v112)) as u64))) as u64)) as *mut u64).write_unaligned(a2);
						(((v44 as u64)) as *mut u64).write_unaligned(((v45.wrapping_add(1u32) as u64)));
						ifa13f3672b49b62e(cx, fp.wrapping_add(5120), v3, a0, v76, a2);
						(((v35 as u64)) as *mut u64).write_unaligned(v117);
						(((v31 as u64)) as *mut u64).write_unaligned(((v32.wrapping_add(1u32) as u64)));
						v95 = v76;
						break 'b3;
					}
				}
			}
		}
	}
	return v95;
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

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a03ad72a13ab9f6(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v16: R<1>;
	let mut v50: R<1>;
	let mut v60: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: u64;
	let mut v114: u32;
	let mut v115: bool;
	let mut v129: R<1>;
	let mut v126: u32;
	let mut v127: bool;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: u32;
	let mut v142: R<1>;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u64;
	let mut v143: R<1>;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v185: u64;
	let mut v186: u64;
	let mut v163: bool;
	let mut v165: u32;
	let mut v170: i64;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v181: u64;
	let mut v182: u32;
	let mut v223: R<1>;
	let mut v224: u32;
	let mut v225: R<1>;
	let mut v233: R<1>;
	let mut v230: u32;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: u64;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v254: u64;
	let mut v256: u64;
	let mut v258: u64;
	let mut v260: u64;
	let mut v261: u32;
	let mut v266: u32;
	let mut v269: u32;
	let mut v210: u32;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v280: u32;
	let mut v213: u64;
	let mut v246: u32;
	let mut v272: u32;
	let mut v273: u32;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v292: R<1>;
	let mut v295: R<2>;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v322: u32;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v307: u32;
	let mut v308: u32;
	let mut v325: u32;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v310: u32;
	let mut v335: u32;
	let mut v337: u32;
	let mut v339: u64;
	let mut v340: u32;
	let mut v349: u32;
	let mut v347: u32;
	let mut v353: u32;
	let mut v356: u32;
	let mut v357: u64;
	let mut v358: u64;
	let mut v359: u64;
	let mut v361: u64;
	let mut v362: u32;
	let mut v363: u64;
	let mut v367: bool;
	let mut v371: u32;
	let mut v372: u32;
	let mut v378: u32;
	let mut v390: u64;
	let mut v392: u32;
	let mut v394: u32;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v613: u64;
	let mut v614: u64;
	let mut v412: R<1>;
	let mut v415: R<2>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: u64;
	let mut v438: u64;
	let mut v441: u64;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v450: R<1>;
	let mut v451: R<2>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v467: R<1>;
	let mut v468: u32;
	let mut v469: bool;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v498: R<2>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v477: u64;
	let mut v478: u64;
	let mut v479: u32;
	let mut v488: u32;
	let mut v491: R<1>;
	let mut v492: bool;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v524: R<1>;
	let mut v529: R<1>;
	let mut v532: R<1>;
	let mut v507: R<2>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v495: u32;
	let mut v533: R<2>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v605: u32;
	let mut v541: R<1>;
	let mut v542: u32;
	let mut v545: R<2>;
	let mut v547: u64;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v558: R<1>;
	let mut v562: bool;
	let mut v566: u32;
	let mut v574: u32;
	let mut v575: R<1>;
	let mut v576: u32;
	let mut v577: R<1>;
	let mut v579: R<2>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v594: u32;
	v16 = k;
	v50 = R([vdupq_n_u32(0); 1]);
	v60 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (fp as u64).wrapping_add(8704);
	v77 = (fp as u64).wrapping_add(46592);
	i9698089b3dd3cd53(cx, fp.wrapping_add(29696), v16, v76.wrapping_sub(v77));
	v80 = fla((fp as u64).wrapping_add(8704), 176);
	v81 = (l64(v80)[first(&v16) & 15] as u64);
	core::ptr::copy((v81 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v83 = iaa5f307f01ec3341(cx, fp.wrapping_add(29696), v16, a29);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v87 = id1ba8af78dbc54b1(cx, fp.wrapping_add(29696), v16, v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v94 = a2.wrapping_add(((v83.wrapping_mul(v74) as u64)));
			v100 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v101 = a4.wrapping_add(v100);
			v102 = a5.wrapping_add(v100);
			v103 = a29.wrapping_sub(v87);
			v105 = ceq_r(a30, splat(0u32 as u32));
			v106 = and_r(v16, v105);
			v107 = any(&v106);
			if v107 {
				'b8: {
					v109 = a27.wrapping_add(0u64);
					v114 = (((v101.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v115 = (v103 >= v114);
					if v115 {
						v129 = splat(if v115 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v126 = (((v102.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v127 = (v126 != 0u32);
							if v127 {
								v142 = splat(if v127 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v138 = (((v102.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v140 = bsl_r(v106, splat(if ((v138 != 0u32)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
								v142 = v140;
								break 'b13;
							}
						}
						v143 = bsl_r(v106, v142, splat(if v115 { u32::MAX } else { 0 }));
						v129 = v143;
						break 'b8;
					}
				}
				v130 = v129;
				v131 = bic_r(v106, v130);
				v133 = (words1(bsl_r(v131, splat(0u32 as u32), splat(1u32 as u32)))[first(&v106) & 15] as u32);
				(((v109 as u64)) as *mut u32).write_unaligned(v133);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v119 = a27.wrapping_add(0u64);
		v120 = (((v119 as u64)) as *const u32).read_unaligned();
		v121 = (v120 != 0u32);
		if v121 {
			return ;
		} else {
			v147 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v148 = i69bb0c54529c180e(cx, fp.wrapping_add(29696), v16, v76, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v150 != 18446744073709551615u64)) {
				return ;
			} else {
				'b20: {
					v155 = (((v91.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v156 = i69bb0c54529c180e(cx, fp.wrapping_add(29696), v16, v76, v155);
					v158 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v159 = i69bb0c54529c180e(cx, fp.wrapping_add(29696), v16, v76, v158);
					if v107 {
						if v107 {
							v185 = v159.wrapping_add(328u64);
							v186 = (((v185 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v186 as u32)))) {
								v165 = 0u32;
								'l25: loop {
									'b32: {
										v170 = (((v159.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v165)) as u64))) as u64)) as *const i64).read_unaligned();
										v171 = (v170 as u32);
										v172 = fla((fp as u64).wrapping_add(30208), 16);
										zrob((fp as u64).wrapping_add(30208), &v106, 16);
										stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30208)).wrapping_add(j as u64 * 16)) as *mut u8);
										v175 = fla((fp as u64).wrapping_add(30212), 16);
										stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30212)).wrapping_add(j as u64 * 16)) as *mut u8);
										v177 = fla((fp as u64).wrapping_add(30216), 16);
										stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30216)).wrapping_add(j as u64 * 16)) as *mut u8);
										v179 = fla((fp as u64).wrapping_add(30220), 16);
										stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30220)).wrapping_add(j as u64 * 16)) as *mut u8);
										v181 = (l64(v172)[first(&v106) & 15] as u64);
										v182 = i9b26aa70a43fe244(cx, fp.wrapping_add(31232), v106, v156, v171, 0u32, v181);
										if ((v182 == 4294967295u32)) {
											break 'b32;
										} else {
											if v107 {
												(((v156.wrapping_add(((v182 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
												v201 = v156.wrapping_add(((v182.wrapping_add(8u32) as u64)));
												v202 = v156.wrapping_add(376u64);
												v203 = (((v202 as u64)) as *const u64).read_unaligned();
												(((v201 as u64)) as *mut u32).write_unaligned(((v203 as u32)));
												(((v202 as u64)) as *mut u64).write_unaligned(((v182 as u64)));
												break 'b32;
											} else {
												break 'b32;
											}
										}
									}
									if v107 {
										v210 = v165.wrapping_add(1u32);
										if v107 {
											v213 = (((v185 as u64)) as *const u64).read_unaligned();
											if ((v210 < ((v213 as u32)))) {
												v165 = v210;
												continue 'l25;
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
				v163 = any(&v16);
				if v163 {
					'b31: {
						if v163 {
							(v223, v224, v225) = (v16, 0u32, v50);
							'l30: loop {
								'b41: {
									v230 = (((base_on(&v223, (v148.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v224)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v230 == 4294967295u32)) {
										v239 = orr_r(v225, v223);
										v242 = v239;
										break 'b41;
									} else {
										v242 = v225;
										break 'b41;
									}
								}
								v243 = bic_r(v223, v242);
								v244 = any(&v243);
								if v244 {
									v246 = v224.wrapping_add(1u32);
									if v244 {
										if ((v246 < 9u32)) {
											(v223, v224, v225) = (v243, v246, v242);
											continue 'l30;
										} else {
											v233 = v242;
											break 'b31;
										}
									} else {
										v233 = v242;
										break 'b31;
									}
								} else {
									v233 = v242;
									break 'b31;
								}
							}
						} else {
							v233 = v50;
							break 'b31;
						}
					}
					v234 = bic_r(v16, v233);
					v235 = any(&v234);
					if v235 {
						'b50: {
							v254 = (fp as u64).wrapping_add(29696);
							core::ptr::copy((v76 as u64) as *const u8, (v254 as u64) as *mut u8, 176);
							v256 = (((v94 as u64)) as *const u64).read_unaligned();
							v258 = i69bb0c54529c180e(cx, fp.wrapping_add(36352), v234, v254, ((v256 as u32)));
							v260 = (((v258.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v261 = (v260 as u32);
							v266 = (((v148.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v261)) as u64))) as u64)) as *const u32).read_unaligned();
							v269 = 32u32.wrapping_add(((43u32 & ((!7u32)))));
							if v235 {
								if ((0u32 < v261)) {
									(v272, v273) = (0u32, 0u32);
									'l55: loop {
										'b63: {
											v274 = add_r(splat(v272 as u32), a30);
											v275 = clt_r(v274, splat(v261 as u32));
											v276 = v275;
											v277 = and_r(v234, v276);
											v278 = any(&v277);
											if v278 {
												v292 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v274), splat(0u32 as u32))));
												v295 = ld_u64((0u64.wrapping_add((v258 as u64))) as *const u8, ix_on(v277, v292), 1);
												v298 = i6a7bd74e4ac4b585(cx, fp.wrapping_add(29696), v277, v156, (lo::<1, 2>(v295)));
												v300 = bsl_r(v277, ceq_r(v298, splat(4294967295u32 as u32)), v275);
												v303 = v300;
												break 'b63;
											} else {
												v303 = v275;
												break 'b63;
											}
										}
										v304 = v303;
										v305 = bic_r(v234, v304);
										v307 = i5c351b337da47a6e(cx, fp.wrapping_add(29696), v234, bsl_r(v305, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
										v308 = v273.wrapping_add(v307);
										if v235 {
											v310 = v272.wrapping_add(a31);
											if v235 {
												if ((v310 < v261)) {
													(v272, v273) = (v310, v308);
													continue 'l55;
												} else {
													v280 = v308;
													break 'b50;
												}
											} else {
												v280 = v308;
												break 'b50;
											}
										} else {
											v280 = v308;
											break 'b50;
										}
									}
								} else {
									v280 = 0u32;
									break 'b50;
								}
							} else {
								v280 = 0u32;
								break 'b50;
							}
						}
						'b62: {
							v281 = and_r(v234, v105);
							v282 = any(&v281);
							if v282 {
								(((v119 as u64)) as *mut u32).write_unaligned(v280);
								break 'b62;
							} else {
								break 'b62;
							}
						}
						'b68: {
							v322 = (((v119 as u64)) as *const u32).read_unaligned();
							if v282 {
								v325 = ib0233f6204fa08a7(cx, fp.wrapping_add(29696), v281, v156, v322);
								v326 = bsl_r(v281, splat(v325 as u32), splat(0u32 as u32));
								v329 = v326;
								break 'b68;
							} else {
								v329 = splat(0u32 as u32);
								break 'b68;
							}
						}
						'b75: {
							if v282 {
								(((v119 as u64)) as *mut u32).write_unaligned((words1(v329)[last(&v281)] as u32));
								break 'b75;
							} else {
								break 'b75;
							}
						}
						'b78: {
							v335 = (((v119 as u64)) as *const u32).read_unaligned();
							v337 = id1a6fc951eccad09(cx, fp.wrapping_add(29696), v234, v156, v322);
							v339 = (((v156.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
							v340 = (v339 as u32);
							if ((v340 == 0u32)) {
								v349 = 0u32;
								break 'b78;
							} else {
								v347 = (((v156.wrapping_add(((v340.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v349 = v347;
								break 'b78;
							}
						}
						'b81: {
							if ((v337 != v349)) {
								v353 = 32u32.wrapping_add(4u32.wrapping_mul(v337));
								v356 = v353;
								break 'b81;
							} else {
								v356 = 0u32;
								break 'b81;
							}
						}
						'b84: {
							v357 = v156.wrapping_add(352u64);
							v358 = (((v357 as u64)) as *const u64).read_unaligned();
							v359 = 384u64.wrapping_add(v358);
							v361 = v359.wrapping_add(((v356 as u64)));
							v362 = v322.wrapping_sub(v335);
							v363 = (v362 as u64);
							v367 = i5f240ef7425503f3(cx, fp.wrapping_add(29696), v234, v102, 13u32, v361.wrapping_add(v363.wrapping_mul(((v269 as u64)))));
							if v367 {
								v371 = 1u32;
								break 'b84;
							} else {
								v371 = 0u32;
								break 'b84;
							}
						}
						'b87: {
							v372 = i5fb84657692e8726(cx, fp.wrapping_add(29696), v234, v371, a30, a31, a27);
							if v282 {
								(((v119 as u64)) as *mut u32).write_unaligned(v372);
								break 'b87;
							} else {
								break 'b87;
							}
						}
						v378 = (((v119 as u64)) as *const u32).read_unaligned();
						if ((v378 == 0u32)) {
							return ;
						} else {
							if v235 {
								'b94: {
									if ((v356 != 0u32)) {
										i8afc4570e9fc0fd1(cx, fp.wrapping_add(29696), v234, v156, v337, a30, a31);
										break 'b94;
									} else {
										break 'b94;
									}
								}
								'b99: {
									v390 = (((v357 as u64)) as *const u64).read_unaligned();
									v392 = 384u32.wrapping_add(((v390 as u32)));
									if v235 {
										if ((0u32 < v261)) {
											(v394, v395, v396) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
											'l100: loop {
												'b107: {
													v397 = add_r(splat(v394 as u32), a30);
													v398 = clt_r(v397, splat(v261 as u32));
													v399 = v398;
													v400 = and_r(v234, v399);
													v401 = any(&v400);
													if v401 {
														v412 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v397), splat(0u32 as u32))));
														v415 = ld_u64((0u64.wrapping_add((v258 as u64))) as *const u8, ix_on(v400, v412), 1);
														v418 = bsl_r(v400, (lo::<1, 2>(v415)), splat(0u32 as u32));
														v419 = i6a7bd74e4ac4b585(cx, fp.wrapping_add(29696), v400, v156, v418);
														v420 = bsl_r(v400, v419, splat(4294967295u32 as u32));
														v422 = add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), v397));
														v425 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v400, v422), 1);
														v426 = bsl_r(v400, v425, splat(0u32 as u32));
														(v429, v430, v431) = (v420, v426, v418);
														break 'b107;
													} else {
														(v429, v430, v431) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b107;
													}
												}
												'b110: {
													v434 = and_r(v398, ceq_r(v429, splat(4294967295u32 as u32)));
													v435 = bic_r(v234, v434);
													v436 = bsl_r(v435, splat(0u32 as u32), splat(1u32 as u32));
													v437 = (fp as u64).wrapping_add(26624);
													v438 = (fp as u64).wrapping_add(32768);
													i2b706c2eb3b712eb(cx, fp.wrapping_add(29696), v234, v436, a30, a31, a27, v437.wrapping_sub(v438));
													v441 = (fp as u64).wrapping_add(27136);
													i2b706c2eb3b712eb(cx, fp.wrapping_add(29696), v234, v430, a30, a31, a27, v441.wrapping_sub(v438));
													v445 = clt_r(v395, splat(v335 as u32));
													v446 = and_r(v234, v445);
													v447 = bic_r(v234, v445);
													v448 = any(&v446);
													if v448 {
														v450 = sub_r(splat(v335 as u32), v395);
														v451 = fla((fp as u64).wrapping_add(26628), 8);
														v452 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v454 = clt_r(v450, v452);
														v455 = bic_r(v446, v454);
														v456 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v457 = bsl_r(v455, v456, v450);
														v460 = v457;
														break 'b110;
													} else {
														v460 = splat(v60 as u32);
														break 'b110;
													}
												}
												'b114: {
													v461 = bsl_r(v447, splat(0u32 as u32), v460);
													if v282 {
														(v467, v468) = (v281, 0u32);
														'l113: loop {
															v469 = any(&v467);
															if v469 {
																v472 = clt_r(splat(v468 as u32), v461);
																v473 = and_r(v467, v472);
																v474 = any(&v473);
																if v474 {
																	v477 = v156.wrapping_add(376u64);
																	v478 = (((v477 as u64)) as *const u64).read_unaligned();
																	v479 = (v478 as u32);
																	(((a28.wrapping_add((((1u32.wrapping_add(v468) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v479);
																	v488 = (((v156.wrapping_add(((v479.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(((v477 as u64)) as *mut u64).write_unaligned(((v488 as u64)));
																	v491 = bic_r(v473, v233);
																	v492 = any(&v491);
																	if v492 {
																		v495 = v468.wrapping_add(1u32);
																		(v467, v468) = (v491, v495);
																		continue 'l113;
																	} else {
																		break 'b114;
																	}
																} else {
																	break 'b114;
																}
															} else {
																break 'b114;
															}
														}
													} else {
														break 'b114;
													}
												}
												'b123: {
													if v401 {
														'b126: {
															v498 = fla((fp as u64).wrapping_add(26624), 8);
															v499 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v500 = add_r(v395, v499);
															v502 = cne_r(v429, splat(4294967295u32 as u32));
															v503 = bic_r(v400, v502);
															v504 = any(&v503);
															if v504 {
																v516 = clt_r(v500, splat(v335 as u32));
																v517 = and_r(v503, v516);
																v518 = bic_r(v503, v516);
																v519 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
																v520 = add_r(splat(1u32 as u32), v519);
																v524 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a28 as u64))) as *const u32, v520.0[r], v517.0[r]) }]);
																v529 = bsl_r(v503, bsl_r(v518, add_r(splat(v392 as u32), mul_r(sub_r(v500, splat(v335 as u32)), splat(v269 as u32))), v524), v429);
																v532 = v529;
																break 'b126;
															} else {
																v532 = v429;
																break 'b126;
															}
														}
														'b134: {
															v533 = fla((fp as u64).wrapping_add(27136), 8);
															v534 = ld_u32(((fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v535 = add_r(v396, v534);
															v536 = add_r(v532, splat(4u32 as u32));
															{ let i = words1(v536); stj_u32(v400, splat(0u32 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v401 {
																(v541, v542) = (v400, 0u32);
																'l133: loop {
																	v545 = add64(add64(splat64(v156 as u64), cat_w(v532, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	v547 = (2u32.wrapping_mul(v542) as u64);
																	{ let i = words1(v532); stj_u16(v541, splat(0u16 as u32), |j| ((0u64.wrapping_add((v156 as u64)).wrapping_add(8u64).wrapping_add((v547 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v550 = bic_r(v541, v233);
																	v551 = any(&v550);
																	if v551 {
																		v566 = v542.wrapping_add(1u32);
																		if v551 {
																			if ((v566 < 4u32)) {
																				(v541, v542) = (v550, v566);
																				continue 'l133;
																			} else {
																				break 'b134;
																			}
																		} else {
																			break 'b134;
																		}
																	} else {
																		break 'b134;
																	}
																}
															} else {
																break 'b134;
															}
														}
														'b144: {
															v553 = bic_r(v400, v233);
															v554 = add_r(v532, splat(24u32 as u32));
															{ let i = words1(v554); stj_u32(v553, splat(9u32 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v558 = add_r(v532, splat(28u32 as u32));
															{ let i = words1(v558); stj_u32(v553, splat(0u32 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v562 = any(&v553);
															if v562 {
																v574 = 0u32;
																'l143: loop {
																	v575 = add_r(v532, splat(32u32 as u32));
																	v576 = 4u32.wrapping_mul(v574);
																	v577 = add_r(v575, splat(v576 as u32));
																	v579 = add64(splat64(v156 as u64), cat_w(v577, R([vdupq_n_u32(0); 1])));
																	v581 = i1c378bc640bedc4f(cx, fp.wrapping_add(29696), v553, v148, v261, v266, add_r(v535, v430), v574);
																	v582 = i1c378bc640bedc4f(cx, fp.wrapping_add(29696), v553, v148, v261, v266, v535, v574);
																	{ let i = words1(v577); stj_u32(v553, sub_r(v581, v582), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v562 {
																		v594 = v574.wrapping_add(1u32);
																		if v562 {
																			if ((v594 < 9u32)) {
																				v574 = v594;
																				continue 'l143;
																			} else {
																				break 'b144;
																			}
																		} else {
																			break 'b144;
																		}
																	} else {
																		break 'b144;
																	}
																}
															} else {
																break 'b144;
															}
														}
														{ let i = words1(v532); stj_u32(v553, v431, |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v589 = and_r(v553, v434);
														v590 = any(&v589);
														if v590 {
															ia3a07b4ed05a358b(cx, fp.wrapping_add(29696), v589, v156, v532);
															break 'b123;
														} else {
															break 'b123;
														}
													} else {
														break 'b123;
													}
												}
												v507 = fla((fp as u64).wrapping_add(26628), 8);
												v508 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
												v509 = add_r(v395, v508);
												v510 = fla((fp as u64).wrapping_add(27140), 8);
												v511 = ld_u32(((fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
												v512 = add_r(v396, v511);
												if v235 {
													v605 = v394.wrapping_add(a31);
													if v235 {
														if ((v605 < v261)) {
															(v394, v395, v396) = (v605, v509, v512);
															continue 'l100;
														} else {
															break 'b99;
														}
													} else {
														break 'b99;
													}
												} else {
													break 'b99;
												}
											}
										} else {
											break 'b99;
										}
									} else {
										break 'b99;
									}
								}
								if v282 {
									v613 = v156.wrapping_add(368u64);
									v614 = (((v613 as u64)) as *const u64).read_unaligned();
									(((v613 as u64)) as *mut u64).write_unaligned(v614.wrapping_add(((v322 as u64))));
									if ((v322 > v335)) {
										(((v357 as u64)) as *mut u64).write_unaligned(((v392.wrapping_add(v362.wrapping_mul(v269)).wrapping_sub(384u32) as u64)));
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

/// `wv_ezero`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a3319076a2c15db(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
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
		v15 = i76beb78cfc721b5e(cx, fp.wrapping_add(10752), v1, a0, a1, a2, v14);
		v16 = ceq_r(v15, R([vdupq_n_u32(0); 1]));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v21 = iabf2bb1a8673c51e(cx, fp.wrapping_add(10752), v18, a0, a1, a2, v14);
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

/// `runs_net`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a3ab2160ca445c0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v21: R<1>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 15] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64_o(add64(a0, splat64(608u64 as u64)), v1);
			v18 = lda_u32_o(add64(a0, add64(v12, mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 1]))))), v1);
			v19 = i1d763e698459c915(cx, fp.wrapping_add(1024), v1, a0, v18);
			v23 = v19;
			break 'b3;
		} else {
			v21 = ib5939436afc85b22(cx, fp.wrapping_add(0), v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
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

/// `wv_ezero`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a54c2f6446ae0c1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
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
		v8 = (l64(a0)[first(&v1) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64_o(add64(a0, splat64(176u64 as u64)), v1);
			v19 = lda_u32_o(add64(v15, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v20 = sub_r(v19, splat(1u32 as u32));
			v21 = i664fef8daf8de6d5(cx, fp.wrapping_add(10752), v1, a0, a1, a2, v20);
			v22 = ceq_r(v21, R([vdupq_n_u32(0); 1]));
			v23 = v22;
			v24 = bic_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v31 = ifd872ef8d990a5a2(cx, fp.wrapping_add(10752), v24, a0, a1, a2, v20);
				v33 = bsl_r(v24, eq64(v31, splat64((0i64 as i64) as u64)), v22);
				v29 = v33;
				break 'b5;
			} else {
				v29 = v22;
				break 'b5;
			}
		} else {
			v27 = i3a3319076a2c15db(cx, fp.wrapping_add(0), v1, v8, a1, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `wn_probe`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a6486cce1c7ef64(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v140: R<2>;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: R<2>;
	let mut v6: R<1>;
	let mut v14: u32;
	let mut v18: bool;
	let mut v22: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: u32;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v50: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v99: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v102: bool;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v137: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v104: R<1>;
	let mut v118: R<1>;
	let mut v123: R<2>;
	let mut v125: u64;
	let mut v145: u64;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v134: u32;
	'b3: {
		v0 = k;
		v140 = fla((fp as u64).wrapping_add(0), 4);
		v141 = (fp as u64).wrapping_add(0);
		v142 = a3.wrapping_sub(v141);
		v143 = add64(v140, splat64(v142 as u64));
		v6 = R([vdupq_n_u32(0); 1]);
		v14 = 0u32;
		v18 = (a1 == 0u32);
		if v18 {
			v22 = 4u32;
			break 'b3;
		} else {
			v22 = 16u32;
			break 'b3;
		}
	}
	'b6: {
		v26 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(v22) as u64)) as u64)), v0);
		v27 = sub_r(v26, splat(1u32 as u32));
		if v18 {
			v31 = 28u32;
			break 'b6;
		} else {
			v31 = 32u32;
			break 'b6;
		}
	}
	v35 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(v31) as u64)) as u64)), v0);
	v36 = add_r(splat(384u32 as u32), v35);
	v37 = ief0fad7b22cbd27f(cx, fp.wrapping_add(4096), v0, a0, a1);
	v38 = ib5d65c4dc5101d8b(cx, fp.wrapping_add(4096), v0, a2, a3, a4);
	v39 = and_r(v38, v27);
	(v41, v42, v43, v44, v45) = (v0, 0u32, v39, splat(v14 as u32), v6);
	'l7: loop {
		'b12: {
			v46 = any(&v41);
			if v46 {
				v54 = cle_r(splat(v42 as u32), v27);
				v55 = and_r(v41, v54);
				v56 = any(&v55);
				if v56 {
					'b17: {
						v60 = add_r(v36, mul_r(v43, v37));
						v63 = { let mut b = bits(&v55); let mut o = [0; 16]; if b != 0 { let a = l64(add64(a0, cat_w(v60, R([vdupq_n_u32(0); 1]))));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v55, v65);
						v67 = bsl_r(v66, splat(4294967295u32 as u32), v44);
						v68 = orr_r(v45, v66);
						v69 = bic_r(v55, v68);
						v70 = any(&v69);
						if v70 {
							'b19: {
								v74 = ceq_r(v63, splat(1u32 as u32));
								v75 = and_r(v69, v74);
								v76 = any(&v75);
								if v76 {
									v88 = lda_u32(add64(a0, cat_w(add_r(v60, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v75);
									v89 = ceq_r(v88, a2);
									(v99, v100, v101) = (v75, 0u32, v89);
									'l18: loop {
										'b26: {
											v102 = any(&v99);
											if v102 {
												v113 = and_r(clt_r(splat(v100 as u32), a4), v101);
												v114 = and_r(v99, v113);
												v115 = any(&v114);
												if v115 {
													v118 = add_r(v60, splat(8u32 as u32));
													v123 = lda_u64(add64(a0, cat_w(add_r(v118, splat(8u32.wrapping_mul(v100) as u32)), R([vdupq_n_u32(0); 1]))), v114);
													v125 = ((v100 as u64)).wrapping_mul(8u64);
													v145 = v125.wrapping_shl(5u64 as u32);
													v127 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v142 as u64)).wrapping_add((v145 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v142 as u64)).wrapping_add((v145 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
													v129 = bsl_r(v114, eq64(v123, v127), v101);
													v130 = bic_r(v114, v68);
													v131 = any(&v130);
													if v131 {
														v134 = v100.wrapping_add(1u32);
														(v99, v100, v101) = (v130, v134, v129);
														continue 'l18;
													} else {
														v104 = v129;
														break 'b26;
													}
												} else {
													v104 = v101;
													break 'b26;
												}
											} else {
												v104 = v101;
												break 'b26;
											}
										}
										v105 = bic_r(v75, v68);
										v106 = v104;
										v107 = and_r(v105, v106);
										v108 = bsl_r(v107, v60, v67);
										v109 = orr_r(v68, v107);
										(v92, v93) = (v109, v108);
										break 'b19;
									}
								} else {
									(v92, v93) = (v68, v67);
									break 'b19;
								}
							}
							v94 = bic_r(v69, v92);
							v97 = bsl_r(v94, and_r(add_r(v43, splat(1u32 as u32)), v27), v43);
							(v79, v80, v81) = (v92, v97, v93);
							break 'b17;
						} else {
							(v79, v80, v81) = (v68, v43, v67);
							break 'b17;
						}
					}
					v82 = bic_r(v55, v79);
					v83 = any(&v82);
					if v83 {
						v137 = v42.wrapping_add(1u32);
						(v41, v42, v43, v44, v45) = (v82, v137, v80, v81, v79);
						continue 'l7;
					} else {
						(v48, v49) = (v79, v81);
						break 'b12;
					}
				} else {
					(v48, v49) = (v45, v44);
					break 'b12;
				}
			} else {
				(v48, v49) = (v45, v44);
				break 'b12;
			}
		}
		v50 = bic_r(v0, v48);
		return bsl_r(v50, splat(4294967295u32 as u32), v49);
	}
}

/// `rr_view`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a84c455caf620ff(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v25: R<1>;
	let mut v52: u32;
	let mut v57: bool;
	let mut v72: u32;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v80: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v90: u32;
	let mut v92: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v122: u32;
	let mut v127: u32;
	let mut v128: bool;
	let mut v129: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v150: u64;
	let mut v103: u8;
	let mut v104: u32;
	let mut v106: u8;
	let mut v107: u32;
	let mut v109: u8;
	let mut v110: u32;
	let mut v112: u32;
	let mut v114: u32;
	let mut v116: u8;
	let mut v119: u32;
	let mut v157: u32;
	let mut v194: u32;
	let mut v195: u32;
	let mut v206: u32;
	let mut v159: u64;
	let mut v199: u8;
	let mut v200: u32;
	let mut v204: u32;
	let mut v211: u64;
	let mut v213: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v220: u64;
	let mut v221: u32;
	let mut v223: u64;
	let mut v226: u64;
	let mut v228: u32;
	let mut v163: u32;
	let mut v233: u32;
	let mut v241: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v170: u32;
	let mut v171: u32;
	let mut v245: u64;
	let mut v250: u32;
	let mut v253: u64;
	let mut v255: u32;
	let mut v258: u32;
	let mut v153: u32;
	let mut v177: u32;
	let mut v262: u32;
	let mut v181: u32;
	let mut v270: u64;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v185: u32;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v189: u32;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v285: u64;
	let mut v287: u64;
	let mut v288: u64;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	v25 = k;
	v52 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v52 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v57 = any(&v25);
			if v57 {
				v72 = v52.wrapping_add(1u32);
				if v57 {
					if ((v72 < 35u32)) {
						v52 = v72;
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
		v59 = a2.wrapping_add(136u64);
		v61 = lt64(splat64(4294967295u64 as u64), a1);
		v62 = bic_r(v25, v61);
		(((v59 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(bsl_w(v62, a1, splat64(4294967295u64 as u64)))))[last(&v25)] as u32));
		v67 = lt64(a1, splat64(128u64 as u64));
		v68 = and_r(v25, v67);
		v69 = bic_r(v25, v68);
		v70 = any(&v69);
		if v70 {
			'b40: {
				'b15: {
					v80 = a2.wrapping_add(4u64);
					v82 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					(((v80 as u64)) as *mut u32).write_unaligned(v82);
					(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
					(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
					v88 = a2.wrapping_add(92u64);
					v90 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					(((v88 as u64)) as *mut u32).write_unaligned(v90);
					v92 = a2.wrapping_add(100u64);
					v94 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					(((v92 as u64)) as *mut u32).write_unaligned(v94.wrapping_add(1u32));
					v98 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v98 == 1414548820u32)) {
						v122 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v122 == 927092801u32)) {
							'b20: {
								v127 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v128 = (v127 == 1u32);
								v129 = (v128 as u32);
								(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
								v132 = a2.wrapping_add(20u64);
								v134 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v134);
								v136 = a2.wrapping_add(24u64);
								v138 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								(((v136 as u64)) as *mut u32).write_unaligned(v138);
								v140 = a2.wrapping_add(28u64);
								v142 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								(((v140 as u64)) as *mut u32).write_unaligned(v142);
								(((a2.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v129);
								v146 = a2.wrapping_add(36u64);
								v148 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
								(((v146 as u64)) as *mut u32).write_unaligned(v148);
								v150 = a2.wrapping_add(40u64);
								if v128 {
									v157 = 12u32;
									break 'b20;
								} else {
									v157 = 15u32;
									break 'b20;
								}
							}
							'b29: {
								(((v150 as u64)) as *mut u32).write_unaligned(v157);
								v159 = a2.wrapping_add(44u64);
								if v128 {
									v163 = 2863311531u32;
									break 'b29;
								} else {
									v163 = 2290649225u32;
									break 'b29;
								}
							}
							'b41: {
								(((v159 as u64)) as *mut u32).write_unaligned(v163);
								v165 = a2.wrapping_add(96u64);
								v167 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								(((v165 as u64)) as *mut u32).write_unaligned(v167);
								v170 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v171 = (((v132 as u64)) as *const u32).read_unaligned();
								if ((v171 > v170)) {
									break 'b41;
								} else {
									v177 = (((v136 as u64)) as *const u32).read_unaligned();
									if ((v177 > v170)) {
										break 'b41;
									} else {
										v181 = (((v140 as u64)) as *const u32).read_unaligned();
										if ((v181 > v170)) {
											break 'b41;
										} else {
											v185 = (((v146 as u64)) as *const u32).read_unaligned();
											if ((v185 > v170)) {
												break 'b41;
											} else {
												v189 = (((v165 as u64)) as *const u32).read_unaligned();
												if ((v189 > v170)) {
													break 'b41;
												} else {
													v153 = v170;
													break 'b40;
												}
											}
										}
									}
								}
							}
							(((v80 as u64)) as *mut u32).write_unaligned(0u32);
							return ;
						} else {
							break 'b15;
						}
					} else {
						break 'b15;
					}
				}
				'b22: {
					v103 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
					v104 = (v103 as u32);
					v106 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
					v107 = (v106 as u32);
					v109 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
					v110 = (v109 as u32);
					v112 = (v104 | v107.wrapping_shl(4u32 as u32));
					v114 = (v112 | v110.wrapping_shl(8u32 as u32));
					v116 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
					v119 = (v114 | (((v116 as u32)).wrapping_shl(12u32 as u32)));
					if v70 {
						(v194, v195) = (0u32, v119);
						'l21: loop {
							v199 = (((a0.wrapping_add(((32u32.wrapping_add(v194) as u64))) as u64)) as *const u8).read_unaligned();
							v200 = (v199 as u32);
							v204 = (v195 | v200.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v194)) as u32));
							if v70 {
								v233 = v194.wrapping_add(1u32);
								if v70 {
									if ((v233 < 4u32)) {
										(v194, v195) = (v233, v204);
										continue 'l21;
									} else {
										v206 = v204;
										break 'b22;
									}
								} else {
									v206 = v204;
									break 'b22;
								}
							} else {
								v206 = v204;
								break 'b22;
							}
						}
					} else {
						v206 = v119;
						break 'b22;
					}
				}
				'b33: {
					(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
					(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v206);
					v211 = a2.wrapping_add(20u64);
					v213 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					(((v211 as u64)) as *mut u32).write_unaligned(v213);
					(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
					v217 = a2.wrapping_add(28u64);
					v218 = 1u32.wrapping_add(v104);
					(((v217 as u64)) as *mut u32).write_unaligned(v218);
					v220 = a2.wrapping_add(32u64);
					v221 = v218.wrapping_add(v107);
					(((v220 as u64)) as *mut u32).write_unaligned(v221);
					v223 = a2.wrapping_add(36u64);
					(((v223 as u64)) as *mut u32).write_unaligned(v221.wrapping_add(v110));
					v226 = a2.wrapping_add(40u64);
					v228 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v226 as u64)) as *mut u32).write_unaligned(v228);
					if v70 {
						v241 = 0u32;
						'l32: loop {
							v245 = a2.wrapping_add((((11u32.wrapping_add(v241) as u64)).wrapping_mul(4u64)));
							v250 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v241)) as u64))) as u64)) as *const u32).read_unaligned();
							(((v245 as u64)) as *mut u32).write_unaligned(v250);
							if v70 {
								v262 = v241.wrapping_add(1u32);
								if v70 {
									if ((v262 < 8u32)) {
										v241 = v262;
										continue 'l32;
									} else {
										break 'b33;
									}
								} else {
									break 'b33;
								}
							} else {
								break 'b33;
							}
						}
					} else {
						break 'b33;
					}
				}
				v253 = a2.wrapping_add(96u64);
				v255 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
				(((v253 as u64)) as *mut u32).write_unaligned(v255);
				v258 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
				v153 = v258;
				break 'b40;
			}
			if v70 {
				'b56: {
					v270 = (v153 as u64);
					v272 = lt64(a1, splat64(v270 as u64));
					v273 = and_r(v69, v272);
					v274 = any(&v273);
					if v274 {
						(((v80 as u64)) as *mut u32).write_unaligned(0u32);
						v278 = orr_r(v68, v273);
						v281 = v278;
						break 'b56;
					} else {
						v281 = v68;
						break 'b56;
					}
				}
				v282 = bic_r(v69, v281);
				v283 = any(&v282);
				if v283 {
					v285 = v270.wrapping_add(7u64);
					v287 = (v285 & ((!7u64)));
					v288 = a2.wrapping_add(120u64);
					v289 = lt64(splat64(v270 as u64), a1);
					v292 = and_r(v289, splat(if ((v287 <= 4294967295u64)) { u32::MAX } else { 0 }));
					v293 = bic_r(v282, v292);
					(((v288 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v293, splat(0u32 as u32), splat(((v287 as u32)) as u32)))[last(&v282)] as u32));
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

