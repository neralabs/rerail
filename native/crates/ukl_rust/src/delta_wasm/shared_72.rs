//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `clif_f17_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifa7a2ae7aa6aeee7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v16: u32;
	let mut v20: R<2>;
	let mut v25: u32;
	let mut v29: R<4>;
	let mut v34: u32;
	v2 = k;
	v11 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = lo::<2, 4>(shr64(mul64(v11, splat64(((v16 as u64)) as u64)), (35u64 as u32) % 64));
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = shl64(cat_w(add_r(splat(v25 as u32), mul_r(v20, splat(64u32 as u32))), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return orr_r(v29, cat_w(sub_r(a3, mul_r(v20, splat(v34 as u32))), R([vdupq_n_u32(0); 2])));
}

/// `xt_full`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifa7c731a43dc70a0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: u64, a6: R<2>, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: R<2>) {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v14 = fla((cx.fp as u64).wrapping_add(9984), 288);
	cpy(at((cx.fp as u64).wrapping_add(9984), iota(0), 288), [(a0 as u64); 8], &v0, 176);
	v16 = fla((cx.fp as u64).wrapping_add(10160), 288);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(10160)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(10168), 288);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(10168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(10176), 288);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(10176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(10184), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(10184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), [(a5 as u64); 8], &v0, 56);
	v26 = fla((cx.fp as u64).wrapping_add(10248), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a6, |j| (((cx.fp as u64).wrapping_add(10248)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(10252), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a7, |j| (((cx.fp as u64).wrapping_add(10252)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(10256), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a8, |j| (((cx.fp as u64).wrapping_add(10256)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(10260), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a9, |j| (((cx.fp as u64).wrapping_add(10260)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(10264), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a10, |j| (((cx.fp as u64).wrapping_add(10264)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(10268), 288);
	{ let i = words2(iota(0)); stj_u32(v0, a11, |j| (((cx.fp as u64).wrapping_add(10268)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(19456), 288);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(9984), &v0, 288);
	return ;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifa9fe9a5f834c804(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v16: u64;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<4>;
	let mut v51: R<4>;
	'b3: {
		v4 = k;
		v16 = 0u64;
		v21 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v4);
		v22 = 4u32.wrapping_mul(a3);
		v24 = and_r(R(core::array::from_fn(|r| vshlq_u32(v21.0[r], vdupq_n_s32(-(((v22 as u32) % 32) as i32))))), splat(15u32 as u32));
		v25 = 1u32.wrapping_add(a3);
		v27 = i5161d02507036394(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v25, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		v29 = cge_r(v24, splat(8u32 as u32));
		v30 = bic_r(v4, v29);
		v31 = (!0u64);
		v36 = bsl_w(v30, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v24, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v31 as u64));
		v39 = i922ac44491f9db11(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v27, mul_r(and_r(a4, splat(1023u32 as u32)), v24), 8u32);
		v40 = and_r(v39, v36);
		v42 = eq64(v40, v36);
		v43 = and_r(v4, v42);
		v44 = bic_r(v4, v42);
		v45 = any(&v43);
		if v45 {
			v48 = i494668c632a546e8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v51 = v48;
			break 'b3;
		} else {
			v51 = splat64(v16 as u64);
			break 'b3;
		}
	}
	return bsl_w(v44, v40, v51);
}

/// `k0_args`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifab70e07963fe6e8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v16: u32;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v32: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: i64;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v17 = add64(a0, splat64(8u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = add64(a0, splat64(40u64 as u64));
	v20 = lda_u64(v17, v0);
	v21 = i2313f3cc6a26cdaf(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v18, v19, v20, a4);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v16 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = icb9f8b8c3bc5dff6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v37, a0, v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = lda_u64(add64(a0, splat64(176u64 as u64)), v46);
							v52 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							i85b203b3ecd09b79(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a1, 2u32, v51, v52, v53, splat64(v54 as u64), v57, cat_w(v24, R([vdupq_n_u32(0); 2])));
							v60 = i8ab35489fb3b6ca0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a0, a1, v24, a5);
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = lda_u64(v17, v71);
						v75 = lda_u64(v17, v71);
						v76 = i491980d904e1cfd7(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v71, v74, v19, v75, v24);
						v77 = lda_u64(v17, v71);
						v78 = lda_u64(v17, v71);
						v79 = i491980d904e1cfd7(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v71, v77, v19, v78, a4);
						v81 = clt_r(v76, v79);
						v82 = bic_r(v71, v81);
						v83 = bsl_r(v82, splat(4294967295u32 as u32), v76);
						(v23, v24, v25, v26, v27) = (v71, v83, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `phase_bloom_clear`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifab9993b2fb39b4f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v1: R<2>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v14 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
	v16 = lda_u32(add64(a2, splat64(24u64 as u64)), v1);
	v19 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v16, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v21, v22) = (v1, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v21);
			if v23 {
				v31 = clt_r(v22, v19);
				v32 = and_r(v21, v31);
				v33 = any(&v32);
				if v33 {
					v37 = bsl_r(v32, mul_r(v22, splat(2u32 as u32)), v22);
					(v21, v22) = (v32, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v25 = ib5a9654e43e9913d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a1, v14, v22, a3);
		sta_u64(add64(a1, cat_w(v25, R([vdupq_n_u32(0); 2]))), v1, splat64(0u64 as u64));
		return ;
	}
}

/// `merge_encplan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifad6746d15de4876(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v105: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u64;
	let mut v149: u64;
	let mut v151: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v77 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v82 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = cge_r(v77, splat(v82 as u32));
			v84 = v83;
			v85 = bic_r(v6, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v89 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v90 = (v89 != 0u32);
					if v90 {
						v105 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v101 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v85, splat(if ((v101 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
						v105 = v103;
						break 'b8;
					}
				}
				v106 = bsl_r(v85, v105, v83);
				v93 = v106;
				break 'b7;
			} else {
				v93 = v83;
				break 'b7;
			}
		}
		v94 = v93;
		v95 = and_r(v6, v94);
		v96 = bic_r(v6, v95);
		v97 = any(&v96);
		if v97 {
			v109 = cne_r(v77, splat(0u32 as u32));
			v110 = and_r(v96, v109);
			v111 = orr_r(v95, v110);
			v112 = bic_r(v96, v111);
			v113 = any(&v112);
			if v113 {
				v116 = (cx.fp as u64).wrapping_add(19968);
				v117 = (cx.fp as u64).wrapping_add(26880);
				i45df7419d53e68e4(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v49, v63, v66, false);
				v119 = (cx.fp as u64).wrapping_add(76800);
				core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 216);
				core::ptr::copy((v117 as u64) as *const u8, (v116 as u64) as *mut u8, 216);
				v123 = (((v117.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
				v124 = (cx.fp as u64).wrapping_add(33792);
				v125 = v63.wrapping_add(4u64);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				v127 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v49, v126);
				v128 = (cx.fp as u64).wrapping_add(35840);
				icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v127, v123);
				v130 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v130 as u64) as *const u8, (v128 as u64) as *mut u8, 64);
				core::ptr::copy((v128 as u64) as *const u8, (v124 as u64) as *mut u8, 64);
				v133 = (((v125 as u64)) as *const u32).read_unaligned();
				v134 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v49, v133);
				v135 = (cx.fp as u64).wrapping_add(38144);
				v137 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v138 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v49, v137);
				v139 = (cx.fp as u64).wrapping_add(56832);
				core::ptr::copy((v124 as u64) as *const u8, (v139 as u64) as *mut u8, 64);
				v141 = (((v139 as u64)) as *const u64).read_unaligned();
				v143 = (((v141.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v144 = (cx.fp as u64).wrapping_add(41472);
				idc5691cda8ec9713(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v138, v116, v143);
				v146 = (cx.fp as u64).wrapping_add(70656);
				core::ptr::copy((v146 as u64) as *const u8, (v144 as u64) as *mut u8, 104);
				core::ptr::copy((v144 as u64) as *const u8, (v135 as u64) as *mut u8, 104);
				v149 = (cx.fp as u64).wrapping_add(44800);
				i10f808c31c97e48c(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v116, v124, v134, v135);
				v151 = (cx.fp as u64).wrapping_add(89088);
				core::ptr::copy((v151 as u64) as *const u8, (v149 as u64) as *mut u8, 360);
				id1476d67b58bf02b(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v149, v134, v74);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_rowsout_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifadd5595ef73a0d9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = ia2d3302144b9e505(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifadd7b84a7a7633c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v2 = k;
	v7 = shr64(a0, (32u64 as u32) % 64);
	v8 = and_r(a0, splat64(4294967295u64 as u64));
	v9 = shr64(a1, (32u64 as u32) % 64);
	v10 = and_r(a1, splat64(4294967295u64 as u64));
	v11 = ne64(v7, splat64(0u64 as u64));
	v14 = and_r(v11, ne64(v9, splat64(0u64 as u64)));
	v15 = and_r(v2, v14);
	v16 = bic_r(v2, v15);
	v17 = mul64(v7, v10);
	v19 = add64(v17, mul64(v8, v9));
	v21 = lt64(splat64(4294967295u64 as u64), v19);
	v22 = and_r(v16, v21);
	v23 = orr_r(v15, v22);
	v24 = bic_r(v16, v23);
	v25 = mul64(v8, v10);
	v27 = add64(v25, shl64(v19, (32u64 as u32) % 64));
	v29 = lt64(v27, v25);
	v30 = bic_r(v24, v29);
	return bsl_w(v24, bsl_w(v30, v27, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `key_len`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifaedebd32509d78e(cx: Cx, k: R<2>, a0: R<4>, a1: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v25: R<2>;
	let mut v17: R<4>;
	let mut v23: R<2>;
	'b3: {
		v1 = k;
		if ((a1 == 4294967295u32)) {
			v12 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
			v14 = lda_u32(add64(v12, splat64(0u64 as u64)), v1);
			v25 = v14;
			break 'b3;
		} else {
			v17 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
			v23 = lda_u32(add64(v17, splat64(((64u32.wrapping_add(a1.wrapping_mul(16u32)).wrapping_add(4u32) as u64)) as u64)), v1);
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `atoms_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifb2a771b65351c72(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v34: R<2>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v2);
			v16 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v17 = add_r(v16, splat(64u32 as u32));
			v20 = and_r(v17, splat(((!7u32)) as u32));
			v21 = lda_u64(a0, v2);
			v24 = lda_u32(add64(v21, cat_w(v17, R([vdupq_n_u32(0); 2]))), v2);
			v27 = add_r(v20, mul_r(v24, splat((8i64 as i32) as u32)));
			v32 = lda_u32(add64(v14, cat_w(add_r(v27, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
			v36 = v32;
			break 'b3;
		} else {
			v34 = ia7ec0eccd79eff23(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `plan_order_patterns_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifb6716d1a9e9eaf3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v18: R<2>;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u32;
	let mut v138: u32;
	let mut v181: R<2>;
	let mut v162: u32;
	let mut v170: R<2>;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v178: u32;
	let mut v223: u32;
	let mut v225: u32;
	let mut v226: u32;
	let mut v228: u32;
	let mut v230: u32;
	let mut v190: R<2>;
	let mut v195: bool;
	let mut v257: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v198: u32;
	let mut v203: u32;
	let mut v207: u32;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v214: u32;
	let mut v236: u32;
	let mut v242: u32;
	let mut v248: u32;
	let mut v254: u32;
	let mut v272: u32;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v279: bool;
	let mut v384: u32;
	let mut v283: R<2>;
	let mut v284: u32;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v292: bool;
	let mut v288: R<2>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v305: u32;
	let mut v308: u32;
	let mut v376: R<2>;
	let mut v381: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v321: u32;
	let mut v322: u32;
	let mut v367: u32;
	let mut v325: R<2>;
	let mut v326: u32;
	let mut v327: R<2>;
	let mut v328: R<4>;
	let mut v333: R<4>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: u64;
	let mut v337: u32;
	let mut v338: R<2>;
	let mut v340: R<2>;
	let mut v344: u64;
	let mut v349: R<4>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v355: R<4>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v359: u32;
	v18 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v18, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v18, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v85 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v18, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v18, v107);
		v109 = bic_r(v18, v108);
		v110 = any(&v109);
		if v110 {
			'b15: {
				v122 = (((v79.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v123 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v109, v65, v122);
				v125 = (((v79.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v126 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v109, v65, v125);
				v128 = (((v79.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v129 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v109, v65, v128);
				v131 = (((v123.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v133 = (((v123.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				if v110 {
					if ((0u32 < v133)) {
						v136 = 0u32;
						'l16: loop {
							v138 = v131.wrapping_add(8u32.wrapping_mul(v136));
							(((v123.wrapping_add(((v138 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
							(((v123.wrapping_add(((v138.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
							if v110 {
								v162 = v136.wrapping_add(1u32);
								if v110 {
									if ((v162 < v133)) {
										v136 = v162;
										continue 'l16;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				} else {
					break 'b15;
				}
			}
			'b23: {
				v147 = v123.wrapping_add(476u64);
				v149 = (((v123.wrapping_add(448u64) as u64)) as *const u32).read_unaligned();
				v150 = i4cdd29aea9cf0481(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v109, v123, v149);
				(((v147 as u64)) as *mut u32).write_unaligned(v150);
				v152 = v123.wrapping_add(496u64);
				v153 = (((v152 as u64)) as *const u32).read_unaligned();
				v154 = v123.wrapping_add(452u64);
				v155 = (((v154 as u64)) as *const u32).read_unaligned();
				if v110 {
					if ((0u32 < v155)) {
						(v170, v171, v172) = (v109, 0u32, splat(v153 as u32));
						'l26: loop {
							'b35: {
								v178 = (((base_on(&v170, (v126.wrapping_add(((336u32.wrapping_add(4480u32.wrapping_mul(v171)).wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								if ((v178 == 0u32)) {
									v190 = v172;
									break 'b35;
								} else {
									v195 = any(&v170);
									if v195 {
										v198 = (((v123.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
										v203 = (((v123.wrapping_add(((v198.wrapping_add(4u32.wrapping_mul(v171)) as u64))) as u64)) as *const u32).read_unaligned();
										v207 = (((v123.wrapping_add(((v203.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
										v209 = cgt_r(splat(v207 as u32), v172);
										v210 = and_r(v170, v209);
										v211 = bsl_r(v210, splat(v207 as u32), v172);
										v190 = v211;
										break 'b35;
									} else {
										v190 = v172;
										break 'b35;
									}
								}
							}
							v191 = bic_r(v170, v108);
							v192 = any(&v191);
							if v192 {
								v214 = v171.wrapping_add(1u32);
								if v192 {
									if ((v214 < v155)) {
										(v170, v171, v172) = (v191, v214, v190);
										continue 'l26;
									} else {
										v181 = v190;
										break 'b23;
									}
								} else {
									v181 = v190;
									break 'b23;
								}
							} else {
								v181 = v190;
								break 'b23;
							}
						}
					} else {
						v181 = splat(v153 as u32);
						break 'b23;
					}
				} else {
					v181 = splat(v153 as u32);
					break 'b23;
				}
			}
			v182 = bic_r(v109, v108);
			v183 = any(&v182);
			if v183 {
				'b40: {
					(((v152 as u64)) as *mut u32).write_unaligned((words2(v181)[last(&v182)] as u32));
					v223 = (((v154 as u64)) as *const u32).read_unaligned();
					v225 = 336u32.wrapping_add(4480u32.wrapping_mul(v223));
					v226 = (((v154 as u64)) as *const u32).read_unaligned();
					v228 = v225.wrapping_add(4u32.wrapping_mul(v226));
					v230 = (((v129.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					if v183 {
						if ((0u32 < v230)) {
							(v233, v234, v235) = (v182, 0u32, splat(0u32 as u32));
							'l43: loop {
								'b52: {
									v236 = 8u32.wrapping_mul(v234);
									v242 = (((base_on(&v233, (v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v236.wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v248 = (((base_on(&v233, (v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v236.wrapping_add(3u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v254 = (((base_on(&v233, (v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v236.wrapping_add(2u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v248 != 4294967295u32)) {
										v272 = v248;
										break 'b52;
									} else {
										v272 = v254;
										break 'b52;
									}
								}
								'b55: {
									if ((v242 == 0u32)) {
										v266 = v235;
										break 'b55;
									} else {
										if ((v272 == 4294967295u32)) {
											v266 = v235;
											break 'b55;
										} else {
											v279 = any(&v233);
											if v279 {
												(v283, v284, v285) = (v233, 0u32, splat(if false { u32::MAX } else { 0 }));
												'l64: loop {
													'b71: {
														v286 = any(&v283);
														if v286 {
															'b72: {
																v292 = (v284 < v133);
																if v292 {
																	v296 = bsl_r(v283, ceq_r(v285, R([vdupq_n_u32(0); 2])), splat(if v292 { u32::MAX } else { 0 }));
																	v299 = v296;
																	break 'b72;
																} else {
																	v299 = splat(if v292 { u32::MAX } else { 0 });
																	break 'b72;
																}
															}
															v300 = v299;
															v301 = and_r(v283, v300);
															v302 = any(&v301);
															if v302 {
																'b81: {
																	v305 = v131.wrapping_add(8u32.wrapping_mul(v284));
																	v308 = (((v123.wrapping_add(((v305 as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v308 != v242)) {
																		v314 = v285;
																		break 'b81;
																	} else {
																		if v302 {
																			'b89: {
																				v321 = (((v123.wrapping_add(((v305.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v322 = v321.wrapping_shr(16u32 as u32);
																				if v302 {
																					(v325, v326, v327, v328) = (v301, 0u32, splat(0u32 as u32), splat64(0u64 as u64));
																					'l88: loop {
																						'b92: {
																							if ((((v322.wrapping_shr(v326 as u32) & 1u32)) != 0u32)) {
																								v344 = (v326 as u64);
																								v349 = bsl_w(v325, orr_r(v328, shlv64(splat64(v344 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v327), R([vdupq_n_u32(0); 2]))), splat(63)))), v328);
																								v351 = bsl_r(v325, add_r(v327, splat(1u32 as u32)), v327);
																								(v354, v355) = (v351, v349);
																								break 'b92;
																							} else {
																								(v354, v355) = (v327, v328);
																								break 'b92;
																							}
																						}
																						v356 = bic_r(v325, v108);
																						v357 = any(&v356);
																						if v357 {
																							v359 = v326.wrapping_add(1u32);
																							if v357 {
																								if ((v359 < 16u32)) {
																									(v325, v326, v327, v328) = (v356, v359, v354, v355);
																									continue 'l88;
																								} else {
																									(v333, v334) = (v355, v354);
																									break 'b89;
																								}
																							} else {
																								(v333, v334) = (v355, v354);
																								break 'b89;
																							}
																						} else {
																							(v333, v334) = (v355, v354);
																							break 'b89;
																						}
																					}
																				} else {
																					(v333, v334) = (splat64(0u64 as u64), splat(0u32 as u32));
																					break 'b89;
																				}
																			}
																			v335 = bic_r(v301, v108);
																			v336 = (l64(v333)[first(&v335) & 7] as u64);
																			v337 = (words2(v334)[first(&v335) & 7] as u32);
																			v338 = i3b3d87a6004812f1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v335, v65, v272, v336, v337);
																			v340 = bsl_r(v335, ceq_r(v338, R([vdupq_n_u32(0); 2])), v285);
																			v314 = v340;
																			break 'b81;
																		} else {
																			v314 = v285;
																			break 'b81;
																		}
																	}
																}
																v315 = bic_r(v301, v108);
																v316 = any(&v315);
																if v316 {
																	v367 = v284.wrapping_add(1u32);
																	(v283, v284, v285) = (v315, v367, v314);
																	continue 'l64;
																} else {
																	v288 = v314;
																	break 'b71;
																}
															} else {
																v288 = v285;
																break 'b71;
															}
														} else {
															v288 = v285;
															break 'b71;
														}
													}
													v289 = bic_r(v233, v108);
													v290 = any(&v289);
													if v290 {
														v370 = v288;
														v371 = and_r(v289, v370);
														v372 = any(&v371);
														if v372 {
															v376 = add_r(splat(v228 as u32), mul_r(splat(4u32 as u32), v235));
															{ let i = words2(v376); stj_u32(v371, splat(v242 as u32), |j| ((0u64.wrapping_add((v126 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v381 = bsl_r(v371, add_r(v235, splat(1u32 as u32)), v235);
															v266 = v381;
															break 'b55;
														} else {
															v266 = v235;
															break 'b55;
														}
													} else {
														v266 = v235;
														break 'b55;
													}
												}
											} else {
												v266 = v235;
												break 'b55;
											}
										}
									}
								}
								v267 = bic_r(v233, v108);
								v268 = any(&v267);
								if v268 {
									v384 = v234.wrapping_add(1u32);
									if v268 {
										if ((v384 < v230)) {
											(v233, v234, v235) = (v267, v384, v266);
											continue 'l43;
										} else {
											v257 = v266;
											break 'b40;
										}
									} else {
										v257 = v266;
										break 'b40;
									}
								} else {
									v257 = v266;
									break 'b40;
								}
							}
						} else {
							v257 = splat(0u32 as u32);
							break 'b40;
						}
					} else {
						v257 = splat(0u32 as u32);
						break 'b40;
					}
				}
				v258 = bic_r(v182, v108);
				v259 = any(&v258);
				if v259 {
					(((v126.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words2(v257)[last(&v258)] as u32));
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

/// `digest_before`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifb68f361d47c441b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<4>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v12 = lda_u64(a0, v1);
		v14 = lda_u32(add64(v12, splat64(0u64 as u64)), v1);
		v16 = ceq_r(a2, v14);
		v17 = and_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(a1, v17);
			v22 = lda_u32(add64(a1, splat64(12u64 as u64)), v17);
			v30 = lda_u64(add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v14, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 2]))), v17);
			(v33, v34) = (v17, v30);
			break 'b3;
		} else {
			(v33, v34) = (v5, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b6: {
		v35 = bic_r(v1, v33);
		v36 = any(&v35);
		if v36 {
			v38 = lda_u64(a1, v35);
			v40 = lda_u32(add64(a1, splat64(12u64 as u64)), v35);
			v46 = lda_u64(add64(v38, cat_w(add_r(v40, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 2]))), v35);
			v47 = lda_u64(a1, v35);
			v49 = lda_u32(add64(a1, splat64(8u64 as u64)), v35);
			v54 = lda_u64(add64(v47, cat_w(add_r(v49, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v35);
			v56 = bsl_w(v35, add64(v46, v54), v34);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v34;
			break 'b6;
		}
	}
	return v59;
}

/// `merge_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifb750d3d85f61ddf(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ibab28669c6cd388c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `part_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifbbda4214fd16496(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v31: R<4>;
	'b3: {
		v2 = k;
		v11 = lda_u64(add64(a0, splat64(184u64 as u64)), v2);
		v13 = lda_u32(add64(v11, splat64(4u64 as u64)), v2);
		v15 = ceq_r(v13, splat(4294967295u32 as u32));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = lda_u64(a1, v16);
			v21 = lda_u32(add64(a1, splat64(36u64 as u64)), v16);
			v26 = lda_u32(add64(v19, cat_w(add_r(v21, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v16);
			v27 = if17cb062fad3ab0a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v16, a0, v26, v13);
			v28 = bsl_w(v16, v27, splat64((0i64 as i64) as u64));
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v31;
}

/// `po_group_walk`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifbe03d137feae4ad(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<4>, a4: R<4>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v32: u32;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v240: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v242: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v109: R<2>;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v217: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v114: R<2>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v192: R<4>;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v198: R<2>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v162: u32;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v17 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v18 = idcd68b9f2af19a62(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v19 = id760e82fb200070b(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v20 = v19;
		v21 = and_r(v4, v20);
		v22 = bic_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v27 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(a2, R([vdupq_n_u32(0); 2]))), splat(63))));
				if v23 {
					if ((0u32 < v17)) {
						(v32, v33, v34, v35) = (0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
						'l9: loop {
							'b16: {
								v36 = fla((cx.fp as u64).wrapping_add(11264), 4);
								{ let i = words2(iota(0)); stj_u32(v22, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(11264)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v38 = fla((cx.fp as u64).wrapping_add(11520), 4);
								{ let i = words2(iota(0)); stj_u32(v22, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(11520)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v40 = fla((cx.fp as u64).wrapping_add(11776), 4);
								{ let i = words2(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(11776)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v42 = ceq_r(splat(v32 as u32), a2);
								v43 = (v32 as u64);
								v47 = orr_r(v42, ne64(and_r(shr64(a3, (v43 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v48 = v47;
								v49 = bic_r(v22, v48);
								v50 = any(&v49);
								if v50 {
									v61 = i82709bca392ddf4f(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v49, a0, a1, v32);
									v63 = bsl_r(v49, ceq_r(v61, R([vdupq_n_u32(0); 2])), v47);
									v66 = v63;
									break 'b16;
								} else {
									v66 = v47;
									break 'b16;
								}
							}
							'b20: {
								v67 = v66;
								v68 = bic_r(v22, v67);
								v69 = any(&v68);
								if v69 {
									v71 = i9ca31a3e9fa5c470(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v68, a0, a1, v32);
									v72 = bsl_r(v68, v71, v66);
									v75 = v72;
									break 'b20;
								} else {
									v75 = v66;
									break 'b20;
								}
							}
							'b23: {
								v76 = v75;
								v77 = bic_r(v22, v76);
								v78 = any(&v77);
								if v78 {
									v80 = i345c4da826cfb8e2(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v77, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v36, v38);
									v82 = bsl_r(v77, ceq_r(v80, splat(4294967295u32 as u32)), v75);
									v85 = v82;
									break 'b23;
								} else {
									v85 = v75;
									break 'b23;
								}
							}
							'b28: {
								v86 = v85;
								v87 = and_r(v22, v86);
								v88 = bic_r(v22, v87);
								v89 = bic_r(v88, v21);
								v90 = any(&v89);
								if v90 {
									v92 = i6ab2f43effc93014(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v89, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v27, v40);
									v93 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11776)) as *const u32).add(4 * r))));
									v95 = ceq_r(v93, splat(0u32 as u32));
									v96 = and_r(v89, v95);
									v97 = orr_r(v87, v96);
									v98 = bic_r(v89, v97);
									v99 = bic_r(v98, v21);
									v100 = any(&v99);
									if v100 {
										(v109, v110, v111) = (v99, 0u32, splat(0u32 as u32));
										'l29: loop {
											'b38: {
												v112 = any(&v109);
												if v112 {
													v124 = clt_r(splat(v110 as u32), v18);
													v125 = and_r(v109, v124);
													v126 = any(&v125);
													if v126 {
														'b45: {
															v129 = fla((cx.fp as u64).wrapping_add(12544), 8);
															{ let i = words2(iota(0)); stj_u64(v125, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v131 = idbc859e47c53acec(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v125, splat64(a0 as u64), splat64(a1 as u64), a2, v110, v129);
															v132 = ceq_r(v131, splat(1u32 as u32));
															v133 = v132;
															v134 = and_r(v125, v133);
															v135 = any(&v134);
															if v135 {
																v138 = ld64n((cx.fp as u64).wrapping_add(12544) as u64);
																v139 = i330dc2ea4e850cfe(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v134, a0, a1, v138, a3);
																v141 = bsl_r(v134, ceq_r(v139, R([vdupq_n_u32(0); 2])), v132);
																v144 = v141;
																break 'b45;
															} else {
																v144 = v132;
																break 'b45;
															}
														}
														'b52: {
															v145 = v144;
															v146 = and_r(v125, v145);
															v147 = any(&v146);
															if v147 {
																v149 = ld64n((cx.fp as u64).wrapping_add(12544) as u64);
																v150 = ieb79ff223bb24644(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v146, a0, a1, v32, v149);
																v152 = bsl_r(v146, ceq_r(v150, R([vdupq_n_u32(0); 2])), v144);
																v155 = v152;
																break 'b52;
															} else {
																v155 = v144;
																break 'b52;
															}
														}
														v156 = v155;
														v157 = and_r(v125, v156);
														v158 = bsl_r(v157, splat(1u32 as u32), v111);
														v159 = bic_r(v125, v21);
														v160 = any(&v159);
														if v160 {
															v162 = v110.wrapping_add(1u32);
															(v109, v110, v111) = (v159, v162, v158);
															continue 'l29;
														} else {
															v114 = v158;
															break 'b38;
														}
													} else {
														v114 = v111;
														break 'b38;
													}
												} else {
													v114 = v111;
													break 'b38;
												}
											}
											v116 = cne_r(v114, splat(0u32 as u32));
											v117 = and_r(v99, v116);
											v118 = orr_r(v97, v117);
											v119 = bic_r(v99, v118);
											v120 = bic_r(v119, v21);
											v121 = any(&v120);
											if v121 {
												v165 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(4 * r))));
												v167 = cne_r(v165, splat(4294967295u32 as u32));
												v168 = and_r(v120, v167);
												v169 = bic_r(v120, v167);
												v170 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(4 * r))));
												v171 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
												v172 = bsl_r(v169, v171, v170);
												v174 = ceq_r(v172, splat(4294967295u32 as u32));
												v175 = and_r(v120, v174);
												v176 = orr_r(v118, v175);
												v177 = bic_r(v120, v176);
												v178 = bic_r(v177, v21);
												v179 = any(&v178);
												if v179 {
													v182 = i6ab2f43effc93014(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v178, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), a3, v40);
													v184 = ceq_r(v182, splat(0u32 as u32));
													v185 = and_r(v178, v184);
													v186 = orr_r(v176, v185);
													v187 = bic_r(v178, v186);
													v188 = bic_r(v187, v21);
													v189 = any(&v188);
													if v189 {
														v192 = fla((cx.fp as u64).wrapping_add(12800), 4);
														{ let i = words2(iota(0)); stj_u32(v188, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v194 = fla((cx.fp as u64).wrapping_add(13056), 4);
														{ let i = words2(iota(0)); stj_u32(v188, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v196 = fla((cx.fp as u64).wrapping_add(13312), 8);
														{ let i = words2(iota(0)); stj_u64(v188, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v198 = iff93b1bf65c7c391(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v188, a0, a1, v32);
														v199 = i46c35b77b41b059a(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v188, v198, v182, v192);
														v200 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
														v201 = ic6f0e4714763a201(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v188, splat64(a0 as u64), v172, v199, v200, v196);
														v202 = i4b4a502757ea35c9(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v188, a0, v172, 0u64, 0u32);
														v203 = i4b64ec4a8de70ed4(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v188, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v172, v182, v202, v194);
														v205 = lt64(v203, v33);
														v206 = and_r(v188, v205);
														v207 = bsl_w(v206, v203, v33);
														v208 = add64(v34, v201);
														v210 = lt64(v208, v34);
														v211 = bic_r(v188, v210);
														v213 = bsl_w(v188, bsl_w(v211, v208, splat64(18446744073709551615u64 as u64)), v34);
														v214 = bsl_r(v188, splat(1u32 as u32), v35);
														(v103, v104, v105) = (v207, v213, v214);
														break 'b28;
													} else {
														(v103, v104, v105) = (v33, v34, v35);
														break 'b28;
													}
												} else {
													(v103, v104, v105) = (v33, v34, v35);
													break 'b28;
												}
											} else {
												(v103, v104, v105) = (v33, v34, v35);
												break 'b28;
											}
										}
									} else {
										(v103, v104, v105) = (v33, v34, v35);
										break 'b28;
									}
								} else {
									(v103, v104, v105) = (v33, v34, v35);
									break 'b28;
								}
							}
							if v23 {
								v217 = v32.wrapping_add(1u32);
								if v23 {
									if ((v217 < v17)) {
										(v32, v33, v34, v35) = (v217, v103, v104, v105);
										continue 'l9;
									} else {
										(v52, v53, v54) = (v105, v103, v104);
										break 'b8;
									}
								} else {
									(v52, v53, v54) = (v105, v103, v104);
									break 'b8;
								}
							} else {
								(v52, v53, v54) = (v105, v103, v104);
								break 'b8;
							}
						}
					} else {
						(v52, v53, v54) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v52, v53, v54) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
					break 'b8;
				}
			}
			if v23 {
				'b17: {
					v226 = cne_r(v52, splat(0u32 as u32));
					v227 = and_r(v22, v226);
					v228 = bic_r(v22, v226);
					v229 = any(&v227);
					if v229 {
						v232 = i80773521b250bf55(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v227, v54, 65536u64);
						v233 = add64(v53, v232);
						v235 = lt64(v233, v53);
						v236 = bic_r(v227, v235);
						v237 = bsl_w(v236, v233, splat64(18446744073709551615u64 as u64));
						v240 = v237;
						break 'b17;
					} else {
						v240 = splat64(v12 as u64);
						break 'b17;
					}
				}
				v242 = bsl_w(v22, bsl_w(v228, splat64(18446744073709551615u64 as u64), v240), splat64(18446744073709551615u64 as u64));
				v30 = v242;
				break 'b5;
			} else {
				v30 = splat64(18446744073709551615u64 as u64);
				break 'b5;
			}
		} else {
			v30 = splat64(18446744073709551615u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `cache_open_open`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifbf3ca7a3c9f48c2(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i22b731278d971ea0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_retract_write_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifc1ca08e08f06272(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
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
			if v58 {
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
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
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
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_header`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifc85bf51a8f5a111(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ic687410e04128015(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `seq_val`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifc87dac3340dc83b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v14: i64;
	let mut v15: bool;
	let mut v17: bool;
	let mut v20: i64;
	let mut v24: bool;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: i64;
	'b5: {
		v1 = k;
		v9 = (((a1 as u64)) as *const u32).read_unaligned();
		v11 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v14 = i399f768992789b9b(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, a0, a1, a2);
		v15 = (v9 == 0u32);
		if v15 {
			'b6: {
				v17 = (v11 >= 3u32);
				if v17 {
					v24 = v15;
					break 'b6;
				} else {
					v24 = v17;
					break 'b6;
				}
			}
			'b9: {
				if v24 {
					v27 = ia6e9229acaea2751(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v1, a0, v13.wrapping_add(a2), 0u32);
					v30 = v27;
					break 'b9;
				} else {
					v30 = (0i64 as i64);
					break 'b9;
				}
			}
			v31 = ic4ea37051c6feee5(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, v11, v14, v30);
			v20 = v31;
			break 'b5;
		} else {
			v20 = v14;
			break 'b5;
		}
	}
	return v20;
}

/// `phase_enc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifc8e451a9dae50a5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v6: R<2>;
	let mut v20: i64;
	let mut v33: u64;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: R<4>;
	let mut v71: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v102: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v121: R<4>;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v133: R<4>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<4>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v157: R<4>;
	let mut v160: R<4>;
	let mut v152: R<4>;
	let mut v163: R<2>;
	let mut v164: u32;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v161: R<4>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v183: i64;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v192: R<4>;
	let mut v194: R<4>;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v208: R<4>;
	let mut v212: R<4>;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v223: R<4>;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v231: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v233: R<4>;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v295: R<4>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v241: R<2>;
	let mut v242: R<4>;
	let mut v244: R<4>;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v247: R<2>;
	let mut v253: R<2>;
	let mut v254: R<4>;
	let mut v258: R<4>;
	let mut v263: R<4>;
	let mut v268: R<4>;
	let mut v273: R<4>;
	let mut v278: R<4>;
	let mut v283: R<4>;
	let mut v286: R<4>;
	let mut v287: bool;
	let mut v307: R<4>;
	let mut v308: R<2>;
	let mut v310: R<4>;
	let mut v313: R<4>;
	let mut v385: R<2>;
	let mut v388: R<2>;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v394: bool;
	let mut v318: R<4>;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v328: R<2>;
	let mut v331: R<2>;
	let mut v396: u32;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v336: R<4>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v341: R<4>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v350: R<4>;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v354: R<4>;
	let mut v357: R<4>;
	let mut v359: R<4>;
	let mut v363: R<4>;
	let mut v365: R<4>;
	let mut v366: R<4>;
	let mut v367: R<4>;
	let mut v368: R<4>;
	let mut v373: R<4>;
	let mut v375: R<4>;
	let mut v376: R<4>;
	let mut v377: R<4>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v382: R<2>;
	v6 = k;
	v20 = 0i64;
	v33 = 0u64;
	v34 = add64(a0, splat64(336u64 as u64));
	v35 = lda_u32(v34, v6);
	v36 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(v35); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v37 = lda_u32(v34, v6);
	v38 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(v37); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v39 = add64(a0, splat64(248u64 as u64));
	v41 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v42 = iccec36f606fed7f9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v6, v39, v41, v36);
	v44 = ceq_r(v42, splat(0u32 as u32));
	v45 = and_r(v6, v44);
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		'b5: {
			v49 = fla((cx.fp as u64).wrapping_add(12544), 32);
			v51 = lda_u32(add64(a0, splat64(320u64 as u64)), v46);
			v53 = ceq_r(v51, splat(2u32 as u32));
			v54 = bic_r(v46, v53);
			v55 = mul_r(v38, splat(128u32 as u32));
			v57 = bsl_r(v54, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v55.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
			v58 = fla((cx.fp as u64).wrapping_add(13568), 32);
			v59 = (l64(v39)[first(&v46) & 7] as u64);
			v61 = eq64(v39, splat64(v59 as u64));
			v62 = bic_r(v46, v61);
			v63 = any(&v62);
			if v63 {
				i56e3d84f1c6f726d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v46, v39, v36, splat(0u32 as u32), v57);
				v67 = fla((cx.fp as u64).wrapping_add(30208), 32);
				cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(30208), &v46, 32);
				break 'b5;
			} else {
				i6a0f5c0f82cd93f0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v46, v59, v36, splat(0u32 as u32), v57);
				v71 = fla((cx.fp as u64).wrapping_add(30208), 32);
				cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(30208), &v46, 32);
				break 'b5;
			}
		}
		'b8: {
			cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13568), &v46, 32);
			v76 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(16u64)) as *const u8, iota(0), 32);
			v78 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(20u64)) as *const u8, iota(0), 32);
			v79 = sub_r(v55, v76);
			v80 = add_r(v79, splat(128u32 as u32));
			v82 = clt_r(v78, v80);
			v83 = bic_r(v46, v82);
			v84 = bsl_r(v83, v80, v78);
			v85 = ceq_r(v42, splat(6u32 as u32));
			v86 = i3a4af8968c820adf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v46, a0, v49, splat(0u32 as u32));
			v87 = fla((cx.fp as u64).wrapping_add(36608), 32);
			cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(12544), &v46, 32);
			v89 = v85;
			v90 = and_r(v46, v89);
			v91 = ld_u32(((cx.fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
			v94 = and_r(v85, ceq_r(v91, splat(0u32 as u32)));
			v95 = and_r(v46, v94);
			v96 = bic_r(v46, v94);
			v97 = any(&v95);
			if v97 {
				v99 = fla((cx.fp as u64).wrapping_add(36624), 32);
				v100 = ld_u32(((cx.fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
				v102 = i810f68ffe2942c84(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, a0, add_r(v100, splat(0u32 as u32)), splat(0u32 as u32));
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
			v108 = i3a4af8968c820adf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v46, a0, v49, v107);
			cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(12544), &v46, 32);
			v110 = ld_u32(((cx.fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
			v113 = and_r(v85, ceq_r(v110, splat(0u32 as u32)));
			v114 = and_r(v46, v113);
			v115 = bic_r(v46, v113);
			v116 = any(&v114);
			if v116 {
				v118 = fla((cx.fp as u64).wrapping_add(36624), 32);
				v119 = ld_u32(((cx.fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
				v121 = i810f68ffe2942c84(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v114, a0, add_r(v119, v107), splat(0u32 as u32));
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
				v133 = i3a4af8968c820adf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v128, a0, v49, sub_r(v79, splat(1u32 as u32)));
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
					cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(12544), &v128, 32);
					v141 = and_r(v128, v89);
					v142 = ld_u32(((cx.fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
					v145 = and_r(v85, ceq_r(v142, splat(0u32 as u32)));
					v146 = and_r(v128, v145);
					v147 = bic_r(v128, v145);
					v148 = any(&v146);
					if v148 {
						v154 = fla((cx.fp as u64).wrapping_add(36624), 32);
						v155 = ld_u32(((cx.fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
						v157 = i810f68ffe2942c84(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v146, a0, add_r(v155, v139), splat(0u32 as u32));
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
					v180 = i4a9ca4c596b33c8f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v176, v164, v86, v106);
					v181 = i4a9ca4c596b33c8f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v176, v164, v108, v125);
					v182 = i10101122b78b92ea(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v176, v180, v181, v78);
					v183 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
					v184 = i4a9ca4c596b33c8f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v176, v164, v137, v152);
					v185 = fla((cx.fp as u64).wrapping_add(18944), 16);
					v187 = bsl_w(v176, splat64(((!0u64)) as u64), v165);
					v188 = bsl_w(v176, splat64((9223372036854775807i64 as i64) as u64), v166);
					v189 = fla((cx.fp as u64).wrapping_add(25600), 16);
					v190 = add64(v189, splat64(0u64 as u64));
					{ let i = words2(iota(0)); stj_u64(v176, v187, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v192 = add64(v189, splat64(8u64 as u64));
					{ let i = words2(iota(0)); stj_u64(v176, v188, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v194 = fla((cx.fp as u64).wrapping_add(19456), 16);
					cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(25600), &v176, 16);
					cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19456), &v176, 16);
					v198 = ld_u64(((cx.fp as u64).wrapping_add(19456).wrapping_add(0u64)) as *const u8, iota(0), 16);
					v200 = ld_u64(((cx.fp as u64).wrapping_add(19456).wrapping_add(8u64)) as *const u8, iota(0), 16);
					v201 = bsl_w(v176, v198, v167);
					v202 = bsl_w(v176, v200, v168);
					v203 = fla((cx.fp as u64).wrapping_add(19968), 16);
					v204 = bsl_w(v176, splat64(0u64 as u64), v165);
					v205 = bsl_w(v176, splat64(v183 as u64), v166);
					{ let i = words2(iota(0)); stj_u64(v176, v204, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u64(v176, v205, |j| (((cx.fp as u64).wrapping_add(25600).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v208 = fla((cx.fp as u64).wrapping_add(20480), 16);
					cpyb((cx.fp as u64).wrapping_add(20480), (cx.fp as u64).wrapping_add(25600), &v176, 16);
					cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(20480), &v176, 16);
					v212 = ld_u64(((cx.fp as u64).wrapping_add(20480).wrapping_add(0u64)) as *const u8, iota(0), 16);
					v214 = ld_u64(((cx.fp as u64).wrapping_add(20480).wrapping_add(8u64)) as *const u8, iota(0), 16);
					v215 = bsl_w(v176, v212, v169);
					v216 = bsl_w(v176, v214, v170);
					(v219, v220, v221, v222, v223, v224, v225, v226, v227, v228, v229, v230) = (v176, v79, v171, splat64((9223372036854775807i64 as i64) as u64), splat64(v183 as u64), v126, v184, splat(0u32 as u32), v201, v202, v215, v216);
					'l26: loop {
						'b31: {
							v231 = any(&v219);
							if v231 {
								v290 = clt_r(v220, v84);
								v291 = and_r(v219, v290);
								v292 = any(&v291);
								if v292 {
									'b36: {
										v295 = i3a4af8968c820adf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v291, a0, v49, v220);
										cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(12544), &v291, 32);
										v297 = and_r(v291, v89);
										v298 = ld_u32(((cx.fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
										v301 = and_r(v85, ceq_r(v298, splat(0u32 as u32)));
										v302 = and_r(v291, v301);
										v303 = bic_r(v291, v301);
										v304 = any(&v302);
										if v304 {
											v307 = fla((cx.fp as u64).wrapping_add(36624), 32);
											v308 = ld_u32(((cx.fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
											v310 = i810f68ffe2942c84(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v302, a0, add_r(v308, v220), splat(0u32 as u32));
											v313 = v310;
											break 'b36;
										} else {
											v313 = splat64(v20 as u64);
											break 'b36;
										}
									}
									'b42: {
										v314 = bsl_w(v303, splat64((0i64 as i64) as u64), v313);
										v315 = i4a9ca4c596b33c8f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v291, v164, v295, v314);
										if ((v164 == 0u32)) {
											v318 = v295;
											v321 = sub64(v318, v314);
											v322 = eor_r(v295, v314);
											v328 = bsl_r(v291, orr_r(v221, and_r(v85, lt64s(and_r(v322, eor_r(v295, v321)), splat64((0i64 as i64) as u64)))), v221);
											v331 = v328;
											break 'b42;
										} else {
											v331 = v221;
											break 'b42;
										}
									}
									v333 = lt64s(v315, v222);
									v334 = bic_r(v291, v333);
									v336 = bsl_w(v291, bsl_w(v334, v222, v315), v222);
									v338 = lt64s(v223, v315);
									v339 = bic_r(v291, v338);
									v341 = bsl_w(v291, bsl_w(v339, v223, v315), v223);
									v342 = ceq_r(v224, R([vdupq_n_u32(0); 2]));
									v345 = orr_r(v342, ne64(v315, v225));
									v346 = bic_r(v291, v345);
									v349 = bsl_r(v291, add_r(v226, bsl_r(v346, splat(0u32 as u32), splat(1u32 as u32))), v226);
									v350 = bsl_w(v291, v315, v225);
									v351 = fla((cx.fp as u64).wrapping_add(22528), 16);
									v352 = fla((cx.fp as u64).wrapping_add(23040), 16);
									i1ce5e38078a5733d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v291, v315, v180, v220, v182);
									v354 = fla((cx.fp as u64).wrapping_add(29696), 16);
									cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(29696), &v291, 16);
									cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(23040), &v291, 16);
									v357 = fla((cx.fp as u64).wrapping_add(23552), 16);
									i24d9531a6fb28db0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v291, v185, v351);
									v359 = fla((cx.fp as u64).wrapping_add(26624), 16);
									cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(26624), &v291, 16);
									cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(23552), &v291, 16);
									v363 = ld_u64(((cx.fp as u64).wrapping_add(23552).wrapping_add(0u64)) as *const u8, iota(0), 16);
									v365 = ld_u64(((cx.fp as u64).wrapping_add(23552).wrapping_add(8u64)) as *const u8, iota(0), 16);
									v366 = bsl_w(v291, v363, v227);
									v367 = bsl_w(v291, v365, v228);
									v368 = fla((cx.fp as u64).wrapping_add(24064), 16);
									i68fff89bdf0423e8(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v291, v203, v351);
									cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(26624), &v291, 16);
									cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24064), &v291, 16);
									v373 = ld_u64(((cx.fp as u64).wrapping_add(24064).wrapping_add(0u64)) as *const u8, iota(0), 16);
									v375 = ld_u64(((cx.fp as u64).wrapping_add(24064).wrapping_add(8u64)) as *const u8, iota(0), 16);
									v376 = bsl_w(v291, v373, v229);
									v377 = bsl_w(v291, v375, v230);
									v378 = bsl_r(v291, splat(if true { u32::MAX } else { 0 }), v224);
									v379 = bic_r(v291, v45);
									v380 = any(&v379);
									if v380 {
										v382 = add_r(v220, splat(1u32 as u32));
										(v219, v220, v221, v222, v223, v224, v225, v226, v227, v228, v229, v230) = (v379, v382, v331, v336, v341, v378, v350, v349, v366, v367, v376, v377);
										continue 'l26;
									} else {
										(v233, v234, v235, v236, v237, v238, v239, v240) = (v336, v341, v366, v367, v376, v377, v349, v331);
										break 'b31;
									}
								} else {
									(v233, v234, v235, v236, v237, v238, v239, v240) = (v222, v223, v227, v228, v229, v230, v226, v221);
									break 'b31;
								}
							} else {
								(v233, v234, v235, v236, v237, v238, v239, v240) = (v222, v223, v227, v228, v229, v230, v226, v221);
								break 'b31;
							}
						}
						'b37: {
							v241 = bic_r(v176, v45);
							v242 = fla((cx.fp as u64).wrapping_add(25088), 104);
							cpy(at((cx.fp as u64).wrapping_add(25088), iota(0), 104), l64(v39), &v241, 104);
							v244 = fla((cx.fp as u64).wrapping_add(25124), 104);
							v245 = ld_u32(((cx.fp as u64).wrapping_add(25124)) as *const u8, iota(0), 104);
							v246 = fla((cx.fp as u64).wrapping_add(25176), 104);
							v247 = ld_u32(((cx.fp as u64).wrapping_add(25176)) as *const u8, iota(0), 104);
							v253 = add_r(v245, mul_r(add_r(mul_r(add_r(mul_r(v36, v247), v38), splat(6u32 as u32)), splat(v164 as u32)), splat(64u32 as u32)));
							v254 = lda_u64(v39, v241);
							sta_u64(add64(v254, cat_w(v253, R([vdupq_n_u32(0); 2]))), v241, v233);
							v258 = lda_u64(v39, v241);
							sta_u64(add64(v258, cat_w(add_r(v253, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v241, v234);
							v263 = lda_u64(v39, v241);
							sta_u64(add64(v263, cat_w(add_r(v253, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v241, v235);
							v268 = lda_u64(v39, v241);
							sta_u64(add64(v268, cat_w(add_r(v253, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v241, v236);
							v273 = lda_u64(v39, v241);
							sta_u64(add64(v273, cat_w(add_r(v253, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v241, v237);
							v278 = lda_u64(v39, v241);
							sta_u64(add64(v278, cat_w(add_r(v253, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v241, v238);
							v283 = lda_u64(v39, v241);
							v286 = add64(v283, cat_w(add_r(v253, splat(56u32 as u32)), R([vdupq_n_u32(0); 2])));
							v287 = (v164 == 0u32);
							if v287 {
								v385 = bsl_r(v241, v240, splat(if v287 { u32::MAX } else { 0 }));
								v388 = v385;
								break 'b37;
							} else {
								v388 = splat(if v287 { u32::MAX } else { 0 });
								break 'b37;
							}
						}
						v389 = v388;
						v390 = bic_r(v241, v389);
						sta_u32(v286, v241, orr_r(v239, bsl_r(v390, splat(0u32 as u32), splat(65536u32 as u32))));
						v394 = any(&v241);
						if v394 {
							v396 = v164.wrapping_add(1u32);
							(v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v241, v396, v204, v205, v235, v236, v237, v238, v240);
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

/// `ch_is_test`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifd14852916a551f9(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: u32, a9: R<2>, a10: R<2>, a11: R<2>, a12: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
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
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v200: R<2>;
	let mut v193: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<2>;
	let mut v202: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v211: R<2>;
	let mut v218: R<2>;
	'b5: {
		v5 = k;
		v19 = R([vdupq_n_u32(0); 2]);
		v20 = false;
		v26 = (l64(a0)[first(&v5) & 7] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v5, v28);
		v30 = (l64(a1)[first(&v5) & 7] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v5, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a6)[first(&v5) & 7] as u64);
		v37 = eq64(a6, splat64(v35 as u64));
		v38 = bic_r(v5, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			'b8: {
				v42 = i4d51d66c4854844f(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v5, a0, a6, a7, splat(a8 as u32), a9);
				v43 = i590f73d2776de121(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v5, a0, a6, a7, splat(a8 as u32), a9);
				v45 = lda_u32(add64(a1, splat64(440u64 as u64)), v5);
				v48 = eq64(v42, cat_w(v45, R([vdupq_n_u32(0); 2])));
				v49 = and_r(v5, v48);
				v50 = any(&v49);
				if v50 {
					v56 = i57506e1c019c1a46(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v49, a0, a4, a5, a6, a7, splat(a8 as u32), a9);
					v57 = fla((cx.fp as u64).wrapping_add(10752), 4);
					v58 = fla((cx.fp as u64).wrapping_add(11008), 4);
					v59 = ie3cfef774fe5765c(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v49, a0, a1, a2, a3, a4, a5, a6, a7, splat(a8 as u32), a9, v56, v57, v58);
					v61 = ceq_r(v59, R([vdupq_n_u32(0); 2]));
					v62 = and_r(v49, v61);
					v63 = bic_r(v49, v62);
					v64 = any(&v63);
					if v64 {
						v72 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
						v73 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11008)) as *const u32).add(4 * r))));
						v74 = fla((cx.fp as u64).wrapping_add(11264), 4);
						v75 = ia589339a9f24000a(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v63, a1, v43, v56, v72, v73, v74);
						v77 = bsl_r(v63, cne_r(v75, splat(4294967295u32 as u32)), splat(if false { u32::MAX } else { 0 }));
						v78 = orr_r(v62, v63);
						(v67, v68) = (v78, v77);
						break 'b8;
					} else {
						(v67, v68) = (v62, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v67, v68) = (v19, splat(if v20 { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v69 = bic_r(v5, v67);
			v70 = any(&v69);
			if v70 {
				v81 = fla((cx.fp as u64).wrapping_add(11008), 4);
				{ let i = words2(iota(0)); stj_u32(v69, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(11008)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v83 = fla((cx.fp as u64).wrapping_add(11264), 4);
				v84 = i57506e1c019c1a46(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v69, a0, a4, a5, a6, a7, splat(a8 as u32), a9);
				{ let i = words2(iota(0)); stj_u32(v69, v84, |j| (((cx.fp as u64).wrapping_add(11264)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				(v88, v89, v90, v91, v92) = (v69, v68, v67, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				'l11: loop {
					'b16: {
						v93 = any(&v88);
						if v93 {
							v102 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11008)) as *const u32).add(4 * r))));
							v103 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
							v105 = clt_r(v102, v103);
							v106 = and_r(v88, v105);
							v107 = any(&v106);
							if v107 {
								'b23: {
									v110 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11008)) as *const u32).add(4 * r))));
									v111 = fla((cx.fp as u64).wrapping_add(11520), 8);
									v112 = i0d9a7c75ee379ba1(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v106, a0, a1, a4, a5, a6, a7, splat(a8 as u32), a9, v110, v111);
									v113 = ceq_r(v112, splat(0u32 as u32));
									v116 = orr_r(v113, ceq_r(v112, splat(254u32 as u32)));
									v117 = and_r(v106, v116);
									v118 = bsl_r(v117, splat(if false { u32::MAX } else { 0 }), v89);
									v119 = orr_r(v90, v117);
									v120 = bic_r(v106, v119);
									v121 = any(&v120);
									if v121 {
										'b26: {
											v124 = ceq_r(v112, splat(1u32 as u32));
											v125 = v124;
											v126 = and_r(v120, v125);
											v127 = any(&v126);
											if v127 {
												v133 = ld64n((cx.fp as u64).wrapping_add(11520) as u64);
												v134 = id867a7affe1def07(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v126, a1, a2, a3, v133);
												v136 = bsl_r(v126, ceq_r(v134, splat(4294967295u32 as u32)), v124);
												v139 = v136;
												break 'b26;
											} else {
												v139 = v124;
												break 'b26;
											}
										}
										v140 = v139;
										v141 = and_r(v120, v140);
										v142 = bsl_r(v141, splat(if true { u32::MAX } else { 0 }), v91);
										v144 = ceq_r(v112, splat(6u32 as u32));
										v145 = and_r(v120, v144);
										v146 = bsl_r(v145, splat(if true { u32::MAX } else { 0 }), v92);
										(v130, v131) = (v142, v146);
										break 'b23;
									} else {
										(v130, v131) = (v91, v92);
										break 'b23;
									}
								}
								if v121 {
									v148 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11008)) as *const u32).add(4 * r))));
									{ let i = words2(iota(0)); stj_u32(v120, add_r(v148, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(11008)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									(v88, v89, v90, v91, v92) = (v120, v118, v119, v130, v131);
									continue 'l11;
								} else {
									(v95, v96, v97, v98) = (v119, v130, v118, v131);
									break 'b16;
								}
							} else {
								(v95, v96, v97, v98) = (v90, v91, v89, v92);
								break 'b16;
							}
						} else {
							(v95, v96, v97, v98) = (v90, v91, v89, v92);
							break 'b16;
						}
					}
					v99 = bic_r(v69, v95);
					v100 = any(&v99);
					if v100 {
						v153 = v96;
						v154 = and_r(v99, v153);
						v155 = bsl_r(v154, splat(if false { u32::MAX } else { 0 }), v97);
						v156 = orr_r(v95, v154);
						v157 = bic_r(v99, v156);
						v158 = any(&v157);
						if v158 {
							v162 = lda_u32(add64(a1, splat64(436u64 as u64)), v157);
							v165 = eq64(v42, cat_w(v162, R([vdupq_n_u32(0); 2])));
							v166 = and_r(v157, v165);
							v168 = bsl_r(v166, ceq_r(v98, R([vdupq_n_u32(0); 2])), v155);
							v169 = orr_r(v156, v166);
							v170 = bic_r(v157, v169);
							v171 = any(&v170);
							if v171 {
								'b35: {
									v175 = lda_u32(add64(a1, splat64(432u64 as u64)), v170);
									v177 = eq64(v42, cat_w(v175, R([vdupq_n_u32(0); 2])));
									v178 = v177;
									v179 = bic_r(v170, v178);
									v180 = any(&v179);
									if v180 {
										'b38: {
											v183 = ceq_r(a10, R([vdupq_n_u32(0); 2]));
											v184 = and_r(v98, v183);
											v186 = and_r(v184, ceq_r(a11, R([vdupq_n_u32(0); 2])));
											v187 = v186;
											v188 = bic_r(v179, v187);
											v189 = any(&v188);
											if v189 {
												'b41: {
													v195 = v183;
													v196 = and_r(v188, v195);
													v197 = any(&v196);
													if v197 {
														'b42: {
															v204 = eq64(v43, a12);
															v205 = v204;
															v206 = bic_r(v196, v205);
															v207 = any(&v206);
															if v207 {
																v213 = ia3227feb338bad9e(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v206, a0, a6, a7, splat(a8 as u32), v43);
																v214 = bsl_r(v206, v213, v204);
																v217 = v214;
																break 'b42;
															} else {
																v217 = v204;
																break 'b42;
															}
														}
														v218 = bsl_r(v196, v217, v183);
														v210 = v218;
														break 'b41;
													} else {
														v210 = v183;
														break 'b41;
													}
												}
												v211 = bsl_r(v188, v210, v186);
												v200 = v211;
												break 'b38;
											} else {
												v200 = v186;
												break 'b38;
											}
										}
										v202 = bsl_r(v179, ceq_r(v200, R([vdupq_n_u32(0); 2])), v177);
										v192 = v202;
										break 'b35;
									} else {
										v192 = v177;
										break 'b35;
									}
								}
								v193 = bsl_r(v170, v192, v168);
								v54 = v193;
								break 'b5;
							} else {
								v54 = v168;
								break 'b5;
							}
						} else {
							v54 = v155;
							break 'b5;
						}
					} else {
						v54 = v97;
						break 'b5;
					}
				}
			} else {
				v54 = v68;
				break 'b5;
			}
		} else {
			v52 = i517f1b8b97af9c7f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v26, v30, a2, a3, a4, a5, v35, a7, a8, a9, a10, a11, a12);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

