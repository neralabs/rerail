//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idff750ba1007bf2e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i64, a3: R<2>, a4: R<2>, a5: i64, a6: i64, a7: i64) {
	let mut v1: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64).wrapping_add(3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64).wrapping_add(3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64).wrapping_add(3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64).wrapping_add(3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64).wrapping_add(3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64).wrapping_add(3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64).wrapping_add(3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, v58, 0u32, a2);
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v60, v61, 1u32, a3);
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v73, v74, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v80, v81, 3u32, a5);
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, v84, 4u32, a6);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, v87, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				i1a04234afa650bcb(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}

/// `wv_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie00506f72306d902(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = (l64(a0)[first(&v1) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v1);
			v18 = add64(a0, splat64(32u64 as u64));
			v19 = lda_u64(v16, v1);
			v20 = i8d40a63cef348363(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v17, v18, v19, a1);
			(v26, v27, v28, v29) = (v1, v20, v5, splat64((0i64 as i64) as u64));
			'l3: loop {
				v30 = any(&v26);
				if v30 {
					v33 = cne_r(v27, splat(4294967295u32 as u32));
					v34 = and_r(v26, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v39 = ceq_r(v27, a2);
							v40 = and_r(v34, v39);
							v41 = orr_r(v28, v40);
							v42 = bic_r(v34, v41);
							v43 = any(&v42);
							if v43 {
								v46 = iaac7dd73f2b3798d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v42, a0, v27);
								v47 = v46;
								v48 = and_r(v42, v47);
								v50 = bsl_w(v48, add64(v29, splat64((1i64 as i64) as u64)), v29);
								v53 = v50;
								break 'b11;
							} else {
								v53 = v29;
								break 'b11;
							}
						}
						if v43 {
							v55 = ifdde37bc85738160(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v42, a0, a1, v27);
							v56 = bsl_r(v42, v55, v27);
							(v26, v27, v28, v29) = (v42, v56, v41, v53);
							continue 'l3;
						} else {
							v24 = v53;
							break 'b4;
						}
					} else {
						v24 = v29;
						break 'b4;
					}
				} else {
					v24 = v29;
					break 'b4;
				}
			}
		} else {
			v22 = if49d679b0148dd7c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0a1a992b75b2828(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v10: bool;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v28: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	'b4: {
		v0 = k;
		v4 = 0u32;
		v10 = false;
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26, v27) = (v0, splat(0u32 as u32), splat(v4 as u32), splat(v4 as u32), splat(if v10 { u32::MAX } else { 0 }), splat(0u32 as u32));
			'l3: loop {
				v28 = any(&v22);
				if v28 {
					v33 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v22);
					v34 = bsl_r(v22, v33, v24);
					v36 = clt_r(v23, v34);
					v37 = and_r(v22, v36);
					v38 = any(&v37);
					if v38 {
						v45 = bsl_r(v37, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v23)))), v25);
						v48 = lda_u32(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 1]))), v37);
						v49 = ceq_r(v48, splat(2u32 as u32));
						v51 = orr_r(v49, ceq_r(v48, splat(4u32 as u32)));
						v54 = bsl_r(v37, orr_r(v51, ceq_r(v48, splat(5u32 as u32))), v26);
						v55 = v54;
						v56 = and_r(v37, v55);
						v59 = bsl_r(v56, orr_r(v27, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31))))))), v27);
						if v38 {
							v63 = bsl_r(v37, add_r(v23, splat(1u32 as u32)), v23);
							(v22, v23, v24, v25, v26, v27) = (v37, v63, v34, v45, v54, v59);
							continue 'l3;
						} else {
							v20 = v59;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v18 = i974d3c2388322481(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `text_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0b11309cbe922fc(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<1>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(1536), 40);
	v11 = fla((cx.fp as u64).wrapping_add(8448), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v1, 24);
	v13 = fla((cx.fp as u64).wrapping_add(8472), 40);
	v15 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(8476), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(8480), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(8484), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(9728), 40);
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v25 = fla((cx.fp as u64).wrapping_add(2816), 40);
	cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(2816), &v1, 40);
	v28 = fla((cx.fp as u64).wrapping_add(4096), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v31 = lda_u32(add64(a1, splat64(8u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v37 = fla((cx.fp as u64).wrapping_add(5376), 40);
	cpyb((cx.fp as u64).wrapping_add(5376), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(5376), &v1, 40);
	(v41, v42, v43) = (v1, splat(if v9 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v44 = ia144e3e39423ef28(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v10);
		v45 = ia144e3e39423ef28(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v28);
		v47 = cne_r(v44, v45);
		v48 = and_r(v41, v47);
		v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v42);
		v50 = orr_r(v43, v48);
		v51 = bic_r(v41, v50);
		v53 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v44.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v54 = and_r(v51, v53);
		v56 = bsl_r(v54, ceq_r(v44, splat((-1i64 as i32) as u32)), v49);
		v57 = orr_r(v50, v54);
		v58 = bic_r(v41, v57);
		v59 = any(&v58);
		if v59 {
			(v41, v42, v43) = (v58, v56, v57);
			continue 'l1;
		} else {
			return v56;
		}
	}
}

/// `semi_change_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie111d3db7c8cf4f6(cx: Cx) {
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
	i0733d65ddd1e2cac(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cache_open_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie11cb978c7173e6b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: bool;
	let mut v135: u64;
	let mut v136: bool;
	let mut v139: bool;
	let mut v142: u64;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: u32;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(16u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v15, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v15, v103);
		v105 = bic_r(v15, v104);
		v106 = any(&v105);
		if v106 {
			v118 = cne_r(v86, splat(0u32 as u32));
			v119 = and_r(v105, v118);
			v120 = orr_r(v104, v119);
			v121 = bic_r(v105, v120);
			v122 = any(&v121);
			if v122 {
				'b15: {
					v126 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v127 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v121, v58, v126);
					v128 = (((v75 as u64)) as *const u64).read_unaligned();
					v129 = v127.wrapping_add(336u64);
					v130 = (((v129 as u64)) as *const u64).read_unaligned();
					v131 = (v130 == 0u64);
					if v131 {
						v135 = (((v127.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
						v136 = (v135 == v128);
						v139 = v136;
						break 'b15;
					} else {
						v139 = v131;
						break 'b15;
					}
				}
				'b18: {
					(((v127.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
					v142 = v127.wrapping_add(344u64);
					v143 = splat(if v139 { u32::MAX } else { 0 });
					v144 = bic_r(v121, v143);
					v146 = (words1(bsl_r(v144, splat(0u32 as u32), splat(1u32 as u32)))[first(&v121) & 15] as u32);
					(((v142 as u64)) as *mut u64).write_unaligned(((v146 as u64)));
					v150 = splat(if ((!v139)) { u32::MAX } else { 0 });
					v151 = and_r(v121, v150);
					v152 = any(&v151);
					if v152 {
						(((v127.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				(((v129 as u64)) as *mut u64).write_unaligned(1u64);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_sketch`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie138098f5a5a1a2c(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: u32, a4: R<1>, a5: u32, a6: u64, a7: u64, a8: u64) {
	let mut v6: R<1>;
	let mut v28: u64;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v59: R<1>;
	let mut v60: u32;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u32;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: bool;
	let mut v143: bool;
	let mut v146: R<1>;
	let mut v132: R<2>;
	let mut v133: u64;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v160: R<2>;
	let mut v164: u64;
	let mut v154: R<1>;
	let mut v168: R<1>;
	let mut v169: u32;
	let mut v171: R<1>;
	let mut v173: u64;
	let mut v174: R<1>;
	let mut v180: u32;
	let mut v184: R<1>;
	let mut v186: u32;
	let mut v189: i64;
	let mut v192: i32;
	let mut v196: u32;
	'b5: {
		v6 = k;
		v28 = a2.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
		v31 = v28.wrapping_add(((a3.wrapping_mul(84352u32) as u64)));
		v32 = add64(a0, splat64(200u64 as u64));
		v33 = lda_u32(v32, v6);
		v35 = cne_r(v33, splat(4294967295u32 as u32));
		v36 = and_r(v6, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = lda_u32(v32, v36);
				v40 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, v39);
				v41 = bsl_w(v36, v40, splat64(0u64 as u64));
				v43 = lda_u64(add64(v41, splat64(336u64 as u64)), v36);
				v45 = add_r((lo::<1, 2>(v43)), splat(216u32 as u32));
				v46 = (!0u32);
				v48 = cat_w(and_r(v45, splat(v46 as u32)), R([vdupq_n_u32(0); 1]));
				v51 = lda_u32(add64(v41, cat_w(v45, R([vdupq_n_u32(0); 1]))), v36);
				v55 = lo::<1, 2>(add64(v48, mul64(sx64(v51), splat64((1i64 as i64) as u64))));
				v59 = lda_u32(add64(v41, cat_w(add_r(v45, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v36);
				v60 = 8u32.wrapping_mul(a3);
				v61 = cgt_r(v59, splat(v60 as u32));
				v62 = v61;
				v63 = and_r(v36, v62);
				v64 = any(&v63);
				if v64 {
					v79 = lda_u32(add64(v41, cat_w(add_r(add_r(v55, splat(v60 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v63);
					v81 = bsl_r(v63, cgt_r(v79, splat(0u32 as u32)), v61);
					v84 = v81;
					break 'b6;
				} else {
					v84 = v61;
					break 'b6;
				}
			}
			v85 = v84;
			v86 = and_r(v36, v85);
			v87 = any(&v86);
			if v87 {
				v89 = add_r(v55, splat(v60 as u32));
				v91 = cat_w(and_r(v89, splat(v46 as u32)), R([vdupq_n_u32(0); 1]));
				v94 = lda_u32(add64(v41, cat_w(v89, R([vdupq_n_u32(0); 1]))), v86);
				v99 = bsl_r(v86, (lo::<1, 2>(add64(v91, mul64(sx64(v94), splat64((1i64 as i64) as u64))))), splat(4294967295u32 as u32));
				v103 = lda_u32(add64(v41, cat_w(add_r(v89, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
				v105 = bsl_r(v86, add_r(v99, v103), splat(0u32 as u32));
				(v67, v68, v69) = (v99, v41, v105);
				break 'b5;
			} else {
				(v67, v68, v69) = (splat(4294967295u32 as u32), v41, splat(0u32 as u32));
				break 'b5;
			}
		} else {
			(v67, v68, v69) = (splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			break 'b5;
		}
	}
	'b11: {
		v70 = cne_r(v67, splat(4294967295u32 as u32));
		v71 = v70;
		v72 = and_r(v6, v71);
		v73 = any(&v72);
		if v73 {
			v108 = (l64(v68)[first(&v72) & 15] as u64);
			v109 = (words1(v67)[first(&v72) & 15] as u32);
			v110 = (words1(v69)[first(&v72) & 15] as u32);
			i25a376f8ef026fe4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v72, v31, v108, v109, v110, a4, a5);
			break 'b11;
		} else {
			break 'b11;
		}
	}
	'b16: {
		v116 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v117 = (v116 as u32);
		v119 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v120 = (v119 as u32);
		v122 = ceq_r(a4, splat(0u32 as u32));
		v123 = and_r(v6, v122);
		v124 = any(&v123);
		if v124 {
			'b19: {
				ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v123, v31);
				v127 = and_r(v123, v71);
				v128 = any(&v127);
				if v128 {
					'b22: {
						v139 = (l64(v68)[first(&v127) & 15] as u64);
						v140 = (words1(v67)[first(&v127) & 15] as u32);
						v141 = (words1(v69)[first(&v127) & 15] as u32);
						v142 = i85d0ddee35d312e4(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v127, v31, v139, v140, v141, true);
						v143 = (!v142);
						if v143 {
							ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v127, v31);
							break 'b22;
						} else {
							break 'b22;
						}
					}
					v154 = bsl_r(v127, splat(if v143 { u32::MAX } else { 0 }), v70);
					v146 = v154;
					break 'b19;
				} else {
					v146 = v70;
					break 'b19;
				}
			}
			v147 = v146;
			v148 = and_r(v123, v147);
			v149 = any(&v148);
			if v149 {
				ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v148, v31);
				break 'b16;
			} else {
				break 'b16;
			}
		} else {
			break 'b16;
		}
	}
	'b25: {
		v132 = fla((cx.fp as u64).wrapping_add(10240), 240);
		v133 = (l64(a0)[first(&v6) & 15] as u64);
		v135 = eq64(a0, splat64(v133 as u64));
		v136 = bic_r(v6, v135);
		v137 = any(&v136);
		if v137 {
			i272e013a5d77e561(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, a0, splat64(a1 as u64));
			v160 = fla((cx.fp as u64).wrapping_add(35840), 240);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(35840), &v6, 240);
			break 'b25;
		} else {
			i6645eece194e1d00(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v133, a1);
			v164 = (cx.fp as u64).wrapping_add(35840);
			cpy(at((cx.fp as u64).wrapping_add(10240), iota(0), 240), [(v164 as u64); 16], &v6, 240);
			break 'b25;
		}
	}
	'b28: {
		i621abbafe0d71911(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v31, v132, a3, a4, a5, a6);
		v168 = lda_u32(v32, v6);
		v169 = (words1(v168)[first(&v6) & 15] as u32);
		i5a7972b9750b4763(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v31, a0, v169, a1, v120, a3, a4, a5, a6);
		v171 = ice478a19ef00e06a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v31, 0u64, 0u32, a4, a5, a6);
		if v124 {
			v173 = a7.wrapping_add(0u64);
			v174 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v123, a8, 1u32, v171, 8u32);
			(((v173 as u64)) as *mut u32).write_unaligned((words1(v174)[last(&v123)] as u32));
			break 'b28;
		} else {
			break 'b28;
		}
	}
	v180 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	if ((v180 == 4294967295u32)) {
		return ;
	} else {
		v184 = ice478a19ef00e06a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v31, a1, v180, a4, a5, a6);
		if v124 {
			v186 = v117.wrapping_add(216u32);
			v189 = (((v186 & ((!0u32)))) as i64);
			v192 = (((a1.wrapping_add(((v186 as u64))) as u64)) as *const i32).read_unaligned();
			v196 = (v189.wrapping_add((((v192 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			i530ae8f134d9c236(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v123, a1, v196.wrapping_add(8u32.wrapping_mul(a3)), v180, v171, 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_compare`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie13c8f74e202566a(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v10 = ceq_r(a0, splat(0u32 as u32));
		v11 = and_r(v0, v10);
		v12 = eq64(a1, a2);
		v13 = bic_r(v0, v11);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a0, splat(1u32 as u32));
			v18 = and_r(v13, v17);
			v20 = bsl_r(v18, ne64(a1, a2), v12);
			v21 = orr_r(v11, v18);
			v22 = bic_r(v13, v21);
			v23 = any(&v22);
			if v23 {
				v29 = ceq_r(a0, splat(2u32 as u32));
				v30 = and_r(v22, v29);
				v32 = bsl_r(v30, lt64s(a1, a2), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v22, v33);
				v36 = ceq_r(a0, splat(3u32 as u32));
				v37 = and_r(v34, v36);
				v39 = bsl_r(v37, ge64s(a2, a1), v32);
				v40 = orr_r(v33, v37);
				v41 = bic_r(v34, v40);
				v43 = ceq_r(a0, splat(4u32 as u32));
				v44 = and_r(v41, v43);
				v46 = bsl_r(v44, lt64s(a2, a1), v39);
				v47 = orr_r(v40, v44);
				v48 = bic_r(v41, v47);
				v50 = bsl_r(v48, ge64s(a1, a2), v46);
				v26 = v50;
				break 'b5;
			} else {
				v26 = v20;
				break 'b5;
			}
		} else {
			v26 = v12;
			break 'b5;
		}
	}
	return v26;
}

/// `k0_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie14c34d1554b5062(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64, a5: u64) -> u32 {
	let mut v8: R<1>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v74: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v82: u64;
	let mut v84: u32;
	let mut v87: u32;
	let mut v89: u32;
	let mut v95: u32;
	v8 = k;
	v26 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v26);
	v28 = (((a2 as u64)) as *const u64).read_unaligned();
	v30 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, ((v28 as u32)));
	v32 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v33 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v32);
	v35 = (((v30.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v36 = (v35 as u32);
	v39 = 400u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_add(1u32)));
	v43 = v27.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v36)) as u64)));
	v44 = (((v43 as u64)) as *const u32).read_unaligned();
	v46 = v39.wrapping_add(32u32.wrapping_mul(v44));
	v47 = 2u32.wrapping_mul(a3);
	v53 = (((v27.wrapping_add(((v46.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
	(((a5 as u64)) as *mut u32).write_unaligned(v53);
	v55 = (((a5 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	i4a2f00a8af0b87f3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v30, v33, v55);
	v58 = (cx.fp as u64).wrapping_add(25600);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 168);
	core::ptr::copy((v56 as u64) as *const u8, (a4 as u64) as *mut u8, 168);
	v61 = a4.wrapping_add(168u64);
	v62 = (((a5 as u64)) as *const u32).read_unaligned();
	v69 = (((v30.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v62).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v61 as u64)) as *mut i64).write_unaligned(((v69 as i64)));
	v72 = a4.wrapping_add(176u64);
	v74 = (((v27.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
	(((v72 as u64)) as *mut i64).write_unaligned(((v74 as i64)));
	v77 = a4.wrapping_add(184u64);
	v79 = (((v27.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v77 as u64)) as *mut i64).write_unaligned(((v79 as i64)));
	v82 = a4.wrapping_add(192u64);
	v84 = (((v27.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v82 as u64)) as *mut i64).write_unaligned(((v84 as i64)));
	v87 = (((v43 as u64)) as *const u32).read_unaligned();
	v89 = v39.wrapping_add(32u32.wrapping_mul(v87));
	v95 = (((v27.wrapping_add(((v89.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
	return v95;
}

/// `phase_bloom_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2b0b298c835741a(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<2>, a3: u64) {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<2>;
	let mut v81: R<1>;
	v0 = k;
	v6 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v18 = add64(a0, splat64(184u64 as u64));
	v19 = lda_u64(v18, v0);
	v20 = i36cec8d837045efd(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v0, v19);
	(v22, v23, v24, v25) = (v0, splat(0u32 as u32), splat(v6 as u32), v8);
	'l1: loop {
		v26 = any(&v22);
		if v26 {
			v29 = clt_r(v23, v20);
			v30 = and_r(v22, v29);
			v31 = any(&v30);
			if v31 {
				v35 = lda_u32(add64(a2, splat64(220u64 as u64)), v30);
				v38 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v35, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v41, v42) = (v30, splat(1u32 as u32));
				'l6: loop {
					'b11: {
						v43 = any(&v41);
						if v43 {
							v59 = clt_r(v42, v38);
							v60 = and_r(v41, v59);
							v61 = any(&v60);
							if v61 {
								v65 = bsl_r(v60, mul_r(v42, splat(2u32 as u32)), v42);
								(v41, v42) = (v60, v65);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b14: {
						v45 = bsl_r(v30, v42, v24);
						v46 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v30, a3, 1u32, 64u32, 64u32);
						v48 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v30, a3, 1u32, mul_r(splat(8u32 as u32), v45), 64u32);
						v49 = ceq_r(v46, splat(4294967295u32 as u32));
						v52 = orr_r(v49, ceq_r(v48, splat(4294967295u32 as u32)));
						v53 = and_r(v30, v52);
						v54 = orr_r(v25, v53);
						v55 = bic_r(v30, v54);
						v56 = any(&v55);
						if v56 {
							ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v55, a1, v46, v48, v45, 8u32);
							v69 = lda_u64(v18, v55);
							v70 = i0c8131fb16078fb0(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v55, v69, v23);
							v72 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v70));
							v74 = add64(splat64(a1 as u64), cat_w(v72, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v72); stj_u64(v55, cat_w(v46, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					if v56 {
						v81 = bsl_r(v55, add_r(v23, splat(1u32 as u32)), v23);
						(v22, v23, v24, v25) = (v55, v81, v45, v54);
						continue 'l1;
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

/// `merge_place`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2b915e5d3ee3d93(cx: Cx) {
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
	i9c0fbf063a9907e1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `pcol_whole`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie30541e962af6413(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v23: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = ic2776bae7043fc29(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = v10;
			v15 = (v8 as u64);
			v16 = shl64(v14, (v15 as u32) % 64);
			v18 = ic2776bae7043fc29(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(72u64), a1);
			v21 = orr_r(v16, v18);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `anti_rows_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie31e654ecbd0482f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 15] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_slope`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie33903d831e780bb(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v6: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	'b3: {
		v6 = k;
		v14 = clt_r(a2, splat(2u32 as u32));
		v15 = and_r(v6, v14);
		v16 = bic_r(v6, v15);
		v17 = any(&v16);
		if v17 {
			v19 = fla((cx.fp as u64).wrapping_add(768), 16);
			v20 = fla((cx.fp as u64).wrapping_add(7424), 16);
			{ let i = words1(iota(0)); stj_u64(v16, a1, |j| (((cx.fp as u64).wrapping_add(7424)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v23 = fla((cx.fp as u64).wrapping_add(7432), 16);
			{ let i = words1(iota(0)); stj_u64(v16, sar64(a1, ((63i64 as i64) as u32) % 64), |j| (((cx.fp as u64).wrapping_add(7432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v26 = fla((cx.fp as u64).wrapping_add(8192), 16);
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(7424), &v16, 16);
			v28 = fla((cx.fp as u64).wrapping_add(1792), 16);
			cpyb((cx.fp as u64).wrapping_add(1792), (cx.fp as u64).wrapping_add(8192), &v16, 16);
			{ let i = words1(iota(0)); stj_u64(v16, a0, |j| (((cx.fp as u64).wrapping_add(7424)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v16, sar64(a0, ((63i64 as i64) as u32) % 64), |j| (((cx.fp as u64).wrapping_add(7432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(7424), &v16, 16);
			v35 = fla((cx.fp as u64).wrapping_add(2304), 16);
			cpyb((cx.fp as u64).wrapping_add(2304), (cx.fp as u64).wrapping_add(8192), &v16, 16);
			v37 = fla((cx.fp as u64).wrapping_add(1280), 16);
			id69f3ae9075de52a(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v16, v28, v35);
			v39 = fla((cx.fp as u64).wrapping_add(8704), 16);
			cpyb((cx.fp as u64).wrapping_add(1280), (cx.fp as u64).wrapping_add(8704), &v16, 16);
			cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(1280), &v16, 16);
			v42 = fla((cx.fp as u64).wrapping_add(776), 16);
			v43 = ld_u64(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 16);
			v44 = lt64s(v43, splat64((0i64 as i64) as u64));
			{ let i = words1(iota(0)); stj_u64(v16, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(7424)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v16, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(7432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(7424), &v16, 16);
			v48 = fla((cx.fp as u64).wrapping_add(4096), 16);
			cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(8192), &v16, 16);
			v50 = fla((cx.fp as u64).wrapping_add(3584), 16);
			id69f3ae9075de52a(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v16, v48, v19);
			cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(8704), &v16, 16);
			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(3584), &v16, 16);
			v54 = fla((cx.fp as u64).wrapping_add(7936), 16);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(768), &v16, 16);
			v56 = fla((cx.fp as u64).wrapping_add(8448), 16);
			v57 = v44;
			v58 = and_r(v16, v57);
			v59 = bic_r(v16, v57);
			v60 = ld_u64(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 16);
			v61 = ld_u64(((cx.fp as u64).wrapping_add(7936)) as *const u8, iota(0), 16);
			{ let i = words1(iota(0)); stj_u64(v16, bsl_w(v59, v61, v60), |j| (((cx.fp as u64).wrapping_add(8448)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v64 = fla((cx.fp as u64).wrapping_add(8456), 16);
			v65 = ld_u64(((cx.fp as u64).wrapping_add(7432)) as *const u8, iota(0), 16);
			v66 = fla((cx.fp as u64).wrapping_add(7944), 16);
			v67 = ld_u64(((cx.fp as u64).wrapping_add(7944)) as *const u8, iota(0), 16);
			{ let i = words1(iota(0)); stj_u64(v16, bsl_w(v59, v67, v65), |j| (((cx.fp as u64).wrapping_add(8456)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v70 = fla((cx.fp as u64).wrapping_add(9216), 16);
			cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(8448), &v16, 16);
			v72 = fla((cx.fp as u64).wrapping_add(3072), 16);
			cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(9216), &v16, 16);
			cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(3072), &v16, 16);
			v76 = cat_w(sub_r(a2, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
			v77 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 16);
			v78 = shl64(v77, (16u64 as u32) % 64);
			v79 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 16);
			v80 = shr64(v79, (48u64 as u32) % 64);
			v82 = shl64(bsl_w(v16, { let w0 = l64(v80); let w1 = l64(v76); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v84 = orr_r(v82, shr64(v78, (32u64 as u32) % 64));
			v85 = bsl_w(v16, { let w0 = l64(v84); let w1 = l64(v76); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2]));
			v87 = shl64(bsl_w(v16, { let w0 = l64(v84); let w1 = l64(v76); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v90 = orr_r(v87, and_r(v78, splat64(((4294967295u32 as u64)) as u64)));
			v91 = shl64(v85, (32u64 as u32) % 64);
			v93 = orr_r(v91, bsl_w(v16, { let w0 = l64(v90); let w1 = l64(v76); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v95 = sub64(splat64(0u64 as u64), v93);
			v98 = bsl_w(v16, bsl_w(v59, v93, v95), splat64((0i64 as i64) as u64));
			v101 = v98;
			break 'b3;
		} else {
			v101 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v101;
}

/// `docs_of_docs_of_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie33b207acaba8e54(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v14: R<1>;
	let mut v46: u32;
	let mut v60: bool;
	let mut v66: i32;
	let mut v67: i64;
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
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v106: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v126: R<1>;
	let mut v123: u32;
	let mut v124: bool;
	let mut v117: u32;
	let mut v118: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: u32;
	let mut v139: R<1>;
	let mut v135: u32;
	let mut v137: R<1>;
	let mut v143: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u32;
	let mut v154: u32;
	let mut v156: u32;
	let mut v140: R<1>;
	let mut v161: u32;
	let mut v163: R<1>;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u32;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v177: u32;
	let mut v178: R<1>;
	let mut v179: u32;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v201: u64;
	let mut v202: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v433: u64;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v441: u64;
	let mut v442: u32;
	let mut v443: i64;
	let mut v446: i64;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v450: u64;
	let mut v452: R<1>;
	let mut v455: u64;
	let mut v458: u64;
	let mut v257: u32;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: u32;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v253: u32;
	let mut v254: u32;
	let mut v255: bool;
	let mut v258: R<2>;
	let mut v260: u64;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: u64;
	let mut v270: u32;
	let mut v271: R<2>;
	let mut v334: R<2>;
	let mut v335: R<1>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v276: u32;
	let mut v284: u32;
	let mut v341: R<1>;
	let mut v342: u32;
	let mut v344: u32;
	let mut v286: u64;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: R<2>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v353: R<2>;
	let mut v354: u64;
	let mut v355: u32;
	let mut v356: R<2>;
	let mut v361: R<1>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v370: R<1>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<1>;
	let mut v379: R<1>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v388: R<1>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<1>;
	let mut v397: R<1>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<1>;
	let mut v406: R<1>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<1>;
	let mut v415: R<1>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<1>;
	let mut v303: u32;
	let mut v311: u32;
	let mut v424: R<2>;
	let mut v425: R<1>;
	let mut v427: R<1>;
	let mut v313: u64;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v430: u32;
	let mut v326: u32;
	v14 = k;
	v46 = 0u32;
	v60 = false;
	v66 = 0i32;
	v67 = 0i64;
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (cx.fp as u64).wrapping_add(8704);
	v75 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v77 = (cx.fp as u64).wrapping_add(44544);
	core::ptr::copy((v77 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	core::ptr::copy((v75 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	v80 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, a5, a3, a29);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v84 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, a5, a3, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v72) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v100 = a29.wrapping_sub(v84);
			v102 = ceq_r(a30, splat(0u32 as u32));
			v103 = and_r(v14, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v106 = a27.wrapping_add(0u64);
					v111 = (((v98.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v112 = (v100 >= v111);
					if v112 {
						v126 = splat(if v112 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v123 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v124 = (v123 != 0u32);
							if v124 {
								v139 = splat(if v124 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v135 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v137 = bsl_r(v103, splat(if ((v135 != 0u32)) { u32::MAX } else { 0 }), splat(if v124 { u32::MAX } else { 0 }));
								v139 = v137;
								break 'b13;
							}
						}
						v140 = bsl_r(v103, v139, splat(if v112 { u32::MAX } else { 0 }));
						v126 = v140;
						break 'b8;
					}
				}
				v127 = v126;
				v128 = bic_r(v103, v127);
				v130 = (words1(bsl_r(v128, splat(0u32 as u32), splat(1u32 as u32)))[first(&v103) & 15] as u32);
				(((v106 as u64)) as *mut u32).write_unaligned(v130);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v117 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v118 = (v117 != 0u32);
		if v118 {
			return ;
		} else {
			'b16: {
				v143 = (cx.fp as u64).wrapping_add(20992);
				core::ptr::copy((v91 as u64) as *const u8, (v143 as u64) as *mut u8, 24);
				v146 = (((v88.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v74, v146);
				v149 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v150 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v74, v149);
				v151 = (((v143 as u64)) as *const u64).read_unaligned();
				v152 = (v151 as u32);
				v154 = (((v147.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v156 = (((v147.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v154 < v156)) {
					v161 = v154;
					break 'b16;
				} else {
					v161 = v156;
					break 'b16;
				}
			}
			(v163, v164, v165, v166, v167, v168, v169, v170, v171, v172, v173, v174) = (v14, 0u32, splat(v66 as u32), splat(if v60 { u32::MAX } else { 0 }), splat(if v60 { u32::MAX } else { 0 }), splat(v46 as u32), splat(v46 as u32), 4294967295u32, v46, splat(v46 as u32), 0u32, splat(0u32 as u32));
			'l17: loop {
				'b22: {
					v175 = any(&v163);
					if v175 {
						v188 = splat(if ((v164 < v161)) { u32::MAX } else { 0 });
						v189 = and_r(v163, v188);
						v190 = any(&v189);
						if v190 {
							'b27: {
								v193 = add_r(splat(v164 as u32), a30);
								v194 = clt_r(v193, splat(v161 as u32));
								v195 = v194;
								v196 = and_r(v189, v195);
								v197 = any(&v196);
								if v197 {
									v201 = (((v147.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v202 = mul_r(splat(4u32 as u32), v193);
									v207 = ld_u32((0u64.wrapping_add((v201 as u64)).wrapping_add((v147 as u64))) as *const u8, ix_on(v196, v202), 1);
									v208 = bsl_r(v196, v207, v165);
									v210 = bsl_r(v196, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v208.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v194);
									(v213, v214) = (v210, v208);
									break 'b27;
								} else {
									(v213, v214) = (v194, v165);
									break 'b27;
								}
							}
							'b35: {
								v215 = v213;
								v216 = and_r(v189, v215);
								v217 = any(&v216);
								if v217 {
									'b37: {
										v219 = (cx.fp as u64).wrapping_add(21004);
										v220 = (((v219 as u64)) as *const u32).read_unaligned();
										v221 = fla((cx.fp as u64).wrapping_add(24064), 12);
										v222 = fla((cx.fp as u64).wrapping_add(27648), 176);
										cpy(at((cx.fp as u64).wrapping_add(27648), iota(0), 176), [(v74 as u64); 16], &v216, 176);
										if v217 {
											v257 = 0u32;
											'l36: loop {
												v258 = fla((cx.fp as u64).wrapping_add(34560), 32);
												v260 = ((v257 as u64)).wrapping_mul(8u64);
												v261 = add64(v258, splat64(v260 as u64));
												v263 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v216, v147, v193, v220.wrapping_add(v257));
												{ let i = words1(iota(0)); stj_u64(v216, v263, |j| (((cx.fp as u64).wrapping_add(34560).wrapping_add((v260 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
												if v217 {
													v276 = v257.wrapping_add(1u32);
													if v217 {
														if ((v276 < 4u32)) {
															v257 = v276;
															continue 'l36;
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
									}
									'b48: {
										v266 = fla((cx.fp as u64).wrapping_add(34560), 32);
										v267 = iee33bd18721fc4e3(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v216, v222, splat(v152 as u32), v266, v221);
										v268 = bsl_r(v216, v267, splat(if false { u32::MAX } else { 0 }));
										v269 = (cx.fp as u64).wrapping_add(21008);
										v270 = (((v269 as u64)) as *const u32).read_unaligned();
										v271 = fla((cx.fp as u64).wrapping_add(24576), 12);
										cpy(at((cx.fp as u64).wrapping_add(27648), iota(0), 176), [(v74 as u64); 16], &v216, 176);
										if v217 {
											v284 = 0u32;
											'l47: loop {
												v286 = ((v284 as u64)).wrapping_mul(8u64);
												v287 = add64(v266, splat64(v286 as u64));
												v289 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v216, v147, v193, v270.wrapping_add(v284));
												{ let i = words1(iota(0)); stj_u64(v216, v289, |j| (((cx.fp as u64).wrapping_add(34560).wrapping_add((v286 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
												if v217 {
													v303 = v284.wrapping_add(1u32);
													if v217 {
														if ((v303 < 4u32)) {
															v284 = v303;
															continue 'l47;
														} else {
															break 'b48;
														}
													} else {
														break 'b48;
													}
												} else {
													break 'b48;
												}
											}
										} else {
											break 'b48;
										}
									}
									'b61: {
										v292 = iee33bd18721fc4e3(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v216, v222, splat(v152 as u32), v266, v271);
										v293 = bsl_r(v216, v292, v166);
										v295 = bsl_r(v216, and_r(v293, v268), splat(if false { u32::MAX } else { 0 }));
										v296 = (cx.fp as u64).wrapping_add(21012);
										v297 = (((v296 as u64)) as *const u32).read_unaligned();
										v298 = fla((cx.fp as u64).wrapping_add(25088), 12);
										cpy(at((cx.fp as u64).wrapping_add(27648), iota(0), 176), [(v74 as u64); 16], &v216, 176);
										if v217 {
											v311 = 0u32;
											'l60: loop {
												v313 = ((v311 as u64)).wrapping_mul(8u64);
												v314 = add64(v266, splat64(v313 as u64));
												v316 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v216, v147, v193, v297.wrapping_add(v311));
												{ let i = words1(iota(0)); stj_u64(v216, v316, |j| (((cx.fp as u64).wrapping_add(34560).wrapping_add((v313 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
												if v217 {
													v326 = v311.wrapping_add(1u32);
													if v217 {
														if ((v326 < 4u32)) {
															v311 = v326;
															continue 'l60;
														} else {
															break 'b61;
														}
													} else {
														break 'b61;
													}
												} else {
													break 'b61;
												}
											}
										} else {
											break 'b61;
										}
									}
									v319 = iee33bd18721fc4e3(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v216, v222, splat(v152 as u32), v266, v298);
									v320 = bsl_r(v216, v319, v167);
									v322 = bsl_r(v216, and_r(v320, v295), splat(if false { u32::MAX } else { 0 }));
									(v226, v227, v228) = (v322, v293, v320);
									break 'b35;
								} else {
									(v226, v227, v228) = (splat(if false { u32::MAX } else { 0 }), v166, v167);
									break 'b35;
								}
							}
							'b44: {
								v229 = fla((cx.fp as u64).wrapping_add(26112), 8);
								v230 = v226;
								v231 = and_r(v189, v230);
								v232 = bic_r(v189, v230);
								v234 = bsl_r(v232, splat(0u32 as u32), bsl_r(v231, splat(1u32 as u32), v168));
								v235 = fla((cx.fp as u64).wrapping_add(26368), 8);
								iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v189, v234, a30, a31, a27);
								v237 = fla((cx.fp as u64).wrapping_add(30720), 8);
								cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(30720), &v189, 8);
								cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(26368), &v189, 8);
								v242 = and_r(v213, ceq_r(v226, R([vdupq_n_u32(0); 1])));
								v243 = and_r(v189, v242);
								v244 = bic_r(v189, v242);
								v246 = bsl_r(v244, splat(4294967295u32 as u32), bsl_r(v243, v193, v169));
								v247 = i62caff7bb7d0bb39(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v189, v246, a30, a31, a27);
								v249 = splat(if ((v247 < v170)) { u32::MAX } else { 0 });
								v250 = and_r(v189, v249);
								v251 = bic_r(v189, v249);
								v253 = if any(&v251) { v170 } else { (if any(&v250) { v247 } else { v171 }) };
								v254 = if any(&v189) { v253 } else { v170 };
								v255 = any(&v231);
								if v255 {
									v334 = fla((cx.fp as u64).wrapping_add(25096), 12);
									v335 = ld_u32(((cx.fp as u64).wrapping_add(25096)) as *const u8, iota(0), 12);
									v337 = bsl_r(v231, R(core::array::from_fn(|r| vshlq_u32(v335.0[r], vdupq_n_s32(-3)))), v172);
									v340 = v337;
									break 'b44;
								} else {
									v340 = v172;
									break 'b44;
								}
							}
							'b57: {
								v341 = bsl_r(v232, splat(0u32 as u32), v340);
								v342 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v189, v341, a30, a31, a27);
								v344 = if any(&v189) { v173.wrapping_add(v342) } else { v173 };
								if v255 {
									v346 = ld_u32(((cx.fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
									v348 = mul_r(splat(8u32 as u32), add_r(v174, v346));
									v351 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v348, splat(0u32 as u32))));
									v353 = add64(splat64(v150 as u64), cat_w(v351, R([vdupq_n_u32(0); 1])));
									v354 = (cx.fp as u64).wrapping_add(21000);
									v355 = (((v354 as u64)) as *const u32).read_unaligned();
									v356 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v231, v147, v193, v355);
									{ let i = words1(v351); stj_u64(v231, v356, |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v361 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v348, splat(1u32 as u32))));
									v363 = add64(splat64(v150 as u64), cat_w(v361, R([vdupq_n_u32(0); 1])));
									v364 = fla((cx.fp as u64).wrapping_add(24064), 12);
									v365 = ld_u32(((cx.fp as u64).wrapping_add(24064)) as *const u8, iota(0), 12);
									{ let i = words1(v361); stj_u64(v231, cat_w(v365, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v370 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v348, splat(2u32 as u32))));
									v372 = add64(splat64(v150 as u64), cat_w(v370, R([vdupq_n_u32(0); 1])));
									v373 = fla((cx.fp as u64).wrapping_add(24576), 12);
									v374 = ld_u32(((cx.fp as u64).wrapping_add(24576)) as *const u8, iota(0), 12);
									{ let i = words1(v370); stj_u64(v231, cat_w(v374, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v379 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v348, splat(3u32 as u32))));
									v381 = add64(splat64(v150 as u64), cat_w(v379, R([vdupq_n_u32(0); 1])));
									v382 = fla((cx.fp as u64).wrapping_add(25088), 12);
									v383 = ld_u32(((cx.fp as u64).wrapping_add(25088)) as *const u8, iota(0), 12);
									{ let i = words1(v379); stj_u64(v231, cat_w(v383, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v388 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v348, splat(4u32 as u32))));
									v390 = add64(splat64(v150 as u64), cat_w(v388, R([vdupq_n_u32(0); 1])));
									v391 = fla((cx.fp as u64).wrapping_add(24068), 12);
									v392 = ld_u32(((cx.fp as u64).wrapping_add(24068)) as *const u8, iota(0), 12);
									{ let i = words1(v388); stj_u64(v231, cat_w(v392, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v397 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v348, splat(5u32 as u32))));
									v399 = add64(splat64(v150 as u64), cat_w(v397, R([vdupq_n_u32(0); 1])));
									v400 = fla((cx.fp as u64).wrapping_add(24072), 12);
									v401 = ld_u32(((cx.fp as u64).wrapping_add(24072)) as *const u8, iota(0), 12);
									{ let i = words1(v397); stj_u64(v231, cat_w(v401, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v406 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v348, splat(6u32 as u32))));
									v408 = add64(splat64(v150 as u64), cat_w(v406, R([vdupq_n_u32(0); 1])));
									v409 = fla((cx.fp as u64).wrapping_add(24580), 12);
									v410 = ld_u32(((cx.fp as u64).wrapping_add(24580)) as *const u8, iota(0), 12);
									{ let i = words1(v406); stj_u64(v231, cat_w(v410, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v415 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v348, splat(7u32 as u32))));
									v417 = add64(splat64(v150 as u64), cat_w(v415, R([vdupq_n_u32(0); 1])));
									v418 = fla((cx.fp as u64).wrapping_add(24584), 12);
									v419 = ld_u32(((cx.fp as u64).wrapping_add(24584)) as *const u8, iota(0), 12);
									{ let i = words1(v415); stj_u64(v231, cat_w(v419, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b57;
								} else {
									break 'b57;
								}
							}
							v424 = fla((cx.fp as u64).wrapping_add(26116), 8);
							v425 = ld_u32(((cx.fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
							v427 = bsl_r(v189, add_r(v174, v425), v174);
							if v190 {
								v430 = if any(&v189) { v164.wrapping_add(a31) } else { v164 };
								(v163, v164, v165, v166, v167, v168, v169, v170, v171, v172, v173, v174) = (v189, v430, v214, v227, v228, v234, v246, v254, v253, v341, v344, v427);
								continue 'l17;
							} else {
								(v177, v178, v179) = (v254, v427, v344);
								break 'b22;
							}
						} else {
							(v177, v178, v179) = (v170, v174, v173);
							break 'b22;
						}
					} else {
						(v177, v178, v179) = (v170, v174, v173);
						break 'b22;
					}
				}
				v182 = cne_r(a30, splat(0u32 as u32));
				v183 = and_r(v14, v182);
				v184 = bic_r(v14, v183);
				v185 = any(&v184);
				if v185 {
					'b32: {
						v433 = v150.wrapping_add(336u64);
						v435 = splat(if ((v177 != 4294967295u32)) { u32::MAX } else { 0 });
						v436 = and_r(v184, v435);
						v437 = bic_r(v184, v435);
						v438 = any(&v436);
						if v438 {
							v441 = (cx.fp as u64).wrapping_add(21000);
							v442 = (((v441 as u64)) as *const u32).read_unaligned();
							v443 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v436, v147, v177, v442);
							v446 = v443;
							break 'b32;
						} else {
							v446 = v67;
							break 'b32;
						}
					}
					(((v433 as u64)) as *mut i64).write_unaligned((l64(bsl_w(v437, splat64(((9223372036854775808u64 as i64)) as u64), splat64(v446 as u64)))[last(&v184)] as i64));
					v450 = v150.wrapping_add(320u64);
					v452 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v178));
					(((v450 as u64)) as *mut u64).write_unaligned((l64(cat_w(v452, R([vdupq_n_u32(0); 1])))[last(&v184)] as u64));
					v455 = v150.wrapping_add(328u64);
					(((v455 as u64)) as *mut u64).write_unaligned((l64(cat_w(v178, R([vdupq_n_u32(0); 1])))[last(&v184)] as u64));
					v458 = v150.wrapping_add(344u64);
					(((v458 as u64)) as *mut u64).write_unaligned(((v179 as u64)));
					(((v99.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words1(v452)[last(&v184)] as u32));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `ch_kf`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie33d8259c906257b(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v35: u32;
	let mut v33: u32;
	let mut v37: u64;
	let mut v43: u32;
	let mut v41: u32;
	let mut v45: u64;
	let mut v51: u32;
	let mut v49: u32;
	let mut v53: u64;
	let mut v59: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v67: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v75: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v83: u32;
	let mut v81: u32;
	let mut v85: u64;
	let mut v91: u32;
	let mut v89: u32;
	let mut v93: u64;
	'b3: {
		v0 = k;
		v12 = (((a1 as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v27 = (cx.fp as u64).wrapping_add(7680);
		core::ptr::copy((a0 as u64) as *const u8, (v27 as u64) as *mut u8, 176);
		v29 = (cx.fp as u64).wrapping_add(7856);
		if ((v12 == 18446744073709551615u64)) {
			v35 = 4294967295u32;
			break 'b3;
		} else {
			v33 = (v12 as u32);
			v35 = v33;
			break 'b3;
		}
	}
	'b6: {
		(((v29 as u64)) as *mut u32).write_unaligned(v35);
		v37 = (cx.fp as u64).wrapping_add(7860);
		if ((v14 == 18446744073709551615u64)) {
			v43 = 4294967295u32;
			break 'b6;
		} else {
			v41 = (v14 as u32);
			v43 = v41;
			break 'b6;
		}
	}
	'b9: {
		(((v37 as u64)) as *mut u32).write_unaligned(v43);
		v45 = (cx.fp as u64).wrapping_add(7864);
		if ((v16 == 18446744073709551615u64)) {
			v51 = 4294967295u32;
			break 'b9;
		} else {
			v49 = (v16 as u32);
			v51 = v49;
			break 'b9;
		}
	}
	'b12: {
		(((v45 as u64)) as *mut u32).write_unaligned(v51);
		v53 = (cx.fp as u64).wrapping_add(7868);
		if ((v18 == 18446744073709551615u64)) {
			v59 = 4294967295u32;
			break 'b12;
		} else {
			v57 = (v18 as u32);
			v59 = v57;
			break 'b12;
		}
	}
	'b15: {
		(((v53 as u64)) as *mut u32).write_unaligned(v59);
		v61 = (cx.fp as u64).wrapping_add(7872);
		if ((v20 == 18446744073709551615u64)) {
			v67 = 4294967295u32;
			break 'b15;
		} else {
			v65 = (v20 as u32);
			v67 = v65;
			break 'b15;
		}
	}
	'b18: {
		(((v61 as u64)) as *mut u32).write_unaligned(v67);
		v69 = (cx.fp as u64).wrapping_add(7876);
		if ((v22 == 18446744073709551615u64)) {
			v75 = 4294967295u32;
			break 'b18;
		} else {
			v73 = (v22 as u32);
			v75 = v73;
			break 'b18;
		}
	}
	'b21: {
		(((v69 as u64)) as *mut u32).write_unaligned(v75);
		v77 = (cx.fp as u64).wrapping_add(7880);
		if ((v24 == 18446744073709551615u64)) {
			v83 = 4294967295u32;
			break 'b21;
		} else {
			v81 = (v24 as u32);
			v83 = v81;
			break 'b21;
		}
	}
	'b24: {
		(((v77 as u64)) as *mut u32).write_unaligned(v83);
		v85 = (cx.fp as u64).wrapping_add(7884);
		if ((v26 == 18446744073709551615u64)) {
			v91 = 4294967295u32;
			break 'b24;
		} else {
			v89 = (v26 as u32);
			v91 = v89;
			break 'b24;
		}
	}
	(((v85 as u64)) as *mut u32).write_unaligned(v91);
	v93 = (cx.fp as u64).wrapping_add(14336);
	core::ptr::copy((v27 as u64) as *const u8, (v93 as u64) as *mut u8, 208);
	return ;
}

/// `anti_rows_anti_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie35e660f330a7294(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 15] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ix_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie382b882b6115284(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v23: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	v1 = k;
	v7 = 0u32;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19, v20) = (v1, v10, splat(v7 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v26 = clt_r(v18, v15);
				v27 = and_r(v17, v26);
				v28 = any(&v27);
				if v28 {
					'b9: {
						v31 = cne_r(v18, a2);
						v32 = v31;
						v33 = and_r(v27, v32);
						v34 = any(&v33);
						if v34 {
							v37 = iccf1af52990d8169(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v33, a0, v18, a2);
							v38 = bsl_r(v33, v37, v31);
							v41 = v38;
							break 'b9;
						} else {
							v41 = v31;
							break 'b9;
						}
					}
					v42 = v41;
					v43 = and_r(v27, v42);
					v44 = bic_r(v27, v42);
					v46 = bsl_r(v44, splat(0u32 as u32), bsl_r(v43, splat(1u32 as u32), v19));
					v48 = bsl_r(v27, add_r(v20, v46), v20);
					if v28 {
						v51 = bsl_r(v27, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v27, v51, v46, v48);
						continue 'l1;
					} else {
						v23 = v48;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `seq_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3e77c476c3ba232(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	'b3: {
		v2 = k;
		v21 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v32 = fla((cx.fp as u64).wrapping_add(4096), 32);
		v34 = clt_r(a1, splat(v21 as u32));
		v35 = bic_r(v2, v34);
		v38 = clt_r(a1, splat(v21.wrapping_add(v23) as u32));
		v39 = bic_r(v35, v38);
		{ let i = words1(iota(0)); stj_u32(v2, bsl_r(v35, bsl_r(v39, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v43 = fla((cx.fp as u64).wrapping_add(4100), 32);
		{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v45 = fla((cx.fp as u64).wrapping_add(4104), 32);
		{ let i = words1(iota(0)); stj_u32(v2, a2, |j| (((cx.fp as u64).wrapping_add(4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v47 = fla((cx.fp as u64).wrapping_add(4108), 32);
		v48 = any(&v35);
		if v48 {
			v50 = sub_r(a1, splat(v21 as u32));
			v53 = bsl_r(v35, bsl_r(v39, sub_r(v50, splat(v23 as u32)), v50), splat(0u32 as u32));
			v56 = v53;
			break 'b3;
		} else {
			v56 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words1(iota(0)); stj_u32(v2, v56, |j| (((cx.fp as u64).wrapping_add(4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v58 = fla((cx.fp as u64).wrapping_add(4112), 32);
		v59 = (v25 == 2u32);
		if v59 {
			v61 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		{ let i = words1(iota(0)); stj_u32(v2, v64, |j| (((cx.fp as u64).wrapping_add(4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v66 = fla((cx.fp as u64).wrapping_add(4116), 32);
		if v59 {
			v68 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
			v69 = sub_r(splat(v27 as u32), v68);
			v71 = clt_r(splat(4096u32 as u32), v69);
			v72 = bic_r(v2, v71);
			v73 = bsl_r(v72, v69, splat(4096u32 as u32));
			v76 = v73;
			break 'b9;
		} else {
			v76 = splat(v27 as u32);
			break 'b9;
		}
	}
	{ let i = words1(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64).wrapping_add(4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v78 = fla((cx.fp as u64).wrapping_add(4120), 32);
	v79 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
	v80 = R(core::array::from_fn(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-7))));
	{ let i = words1(iota(0)); stj_u32(v2, add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v31 as u32)), v80), splat(6u32 as u32)), a2), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v88 = fla((cx.fp as u64).wrapping_add(4124), 32);
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v90 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(4096), &v2, 32);
	return ;
}

/// `packed_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3ed2b84866f6447(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v11: i64;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = i99ba1bb13c68c243(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = iead37aa538402a8f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, v12, a1);
			(v23, v24) = (v17, v20);
			break 'b3;
		} else {
			(v23, v24) = (v10, splat64(v11 as u64));
			break 'b3;
		}
	}
	'b8: {
		v25 = bic_r(v5, v23);
		v26 = any(&v25);
		if v26 {
			v28 = ibb6003859fa024e9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, 0u32);
			v29 = ie30541e962af6413(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, v28, a1);
			v31 = id56d12c72f2a883f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, add64(v12, splat64(8u64 as u64)), a1);
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = id56d12c72f2a883f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, add64(v12, splat64(72u64 as u64)), a1);
				v48 = cat_w(v33, R([vdupq_n_u32(0); 1]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<1, 2>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<1, 2>(cat_w(v33, R([vdupq_n_u32(0); 1]))), splat(63)));
				v61 = bsl_w(v40, orr_r(v57, v52), v38);
				v44 = v61;
				break 'b8;
			} else {
				v44 = v38;
				break 'b8;
			}
		} else {
			v44 = v24;
			break 'b8;
		}
	}
	return v44;
}

/// `ch_projects`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie400200122a37830(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v14: bool;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: u32;
	let mut v23: u32;
	let mut v34: u32;
	let mut v27: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v38: u32;
	let mut v42: u32;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v54: u32;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v58: u32;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v68: R<1>;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v83: R<1>;
	let mut v88: u32;
	let mut v89: bool;
	let mut v75: u32;
	let mut v78: u32;
	let mut v192: u32;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v102: bool;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v183: u32;
	let mut v122: bool;
	let mut v118: bool;
	let mut v125: bool;
	let mut v128: bool;
	let mut v119: R<1>;
	let mut v178: bool;
	let mut v179: R<1>;
	let mut v106: R<1>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v112: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v135: u32;
	let mut v139: u32;
	let mut v141: bool;
	let mut v144: bool;
	let mut v149: u32;
	let mut v153: u32;
	let mut v155: bool;
	let mut v158: bool;
	let mut v159: bool;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: u32;
	let mut v167: bool;
	let mut v171: bool;
	let mut v174: bool;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v18 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(48u32);
		v20 = (0u32 < v18);
		if v20 {
			(v22, v23) = (v19, 0u32);
			'l3: loop {
				v27 = (((a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v31 = v22.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))));
				v32 = any(&v3);
				if v32 {
					v42 = v23.wrapping_add(1u32);
					if v32 {
						if ((v42 < v18)) {
							(v22, v23) = (v31, v42);
							continue 'l3;
						} else {
							v34 = v31;
							break 'b4;
						}
					} else {
						v34 = v31;
						break 'b4;
					}
				} else {
					v34 = v31;
					break 'b4;
				}
			}
		} else {
			v34 = v19;
			break 'b4;
		}
	}
	'b12: {
		v38 = (((a0.wrapping_add(((v34.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if v20 {
			(v50, v51, v52, v53, v54) = (v3, v19, v10, v14, 0u32);
			'l11: loop {
				'b19: {
					v58 = (((base_on(&v50, (a0.wrapping_add(((v51.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v59 = any(&v50);
					if v59 {
						if ((0u32 < v58)) {
							(v68, v69, v70, v71) = (v50, 0u32, v52, v53);
							'l20: loop {
								'b27: {
									v75 = v51.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v69))));
									v78 = (((base_on(&v68, (a0.wrapping_add(((v75 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v78 != 1u32)) {
										(v96, v97) = (v70, v71);
										break 'b27;
									} else {
										v102 = any(&v68);
										if v102 {
											'b40: {
												if v102 {
													'b43: {
														v122 = (0u32 < v38);
														if v122 {
															v125 = if any(&v68) { true } else { v122 };
															v128 = v125;
															break 'b43;
														} else {
															v128 = v122;
															break 'b43;
														}
													}
													if v128 {
														(v106, v107, v108) = (v68, 0u32, false);
														'l48: loop {
															'b51: {
																v112 = v34.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v107))));
																v115 = (((base_on(&v106, (a0.wrapping_add(((v112 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v116 = (v115 == 2u32);
																if v116 {
																	v135 = (((base_on(&v106, (a0.wrapping_add(((v112.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v139 = (((base_on(&v106, (a0.wrapping_add(((v75.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v141 = if any(&v106) { ((v135 == v139)) } else { v116 };
																	v144 = v141;
																	break 'b51;
																} else {
																	v144 = v116;
																	break 'b51;
																}
															}
															'b54: {
																if v144 {
																	v149 = (((base_on(&v106, (a0.wrapping_add(((v112.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v153 = (((base_on(&v106, (a0.wrapping_add(((v75.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v155 = if any(&v106) { ((v149 == v153)) } else { v144 };
																	v158 = v155;
																	break 'b54;
																} else {
																	v158 = v144;
																	break 'b54;
																}
															}
															v159 = if any(&v106) { v158 } else { v108 };
															v160 = bic_r(v106, v70);
															v161 = any(&v160);
															if v161 {
																v164 = if any(&v160) { v107.wrapping_add(1u32) } else { v107 };
																if v161 {
																	'b61: {
																		v167 = (v164 < v38);
																		if v167 {
																			v171 = if any(&v160) { ((!v159)) } else { v167 };
																			v174 = v171;
																			break 'b61;
																		} else {
																			v174 = v167;
																			break 'b61;
																		}
																	}
																	if v174 {
																		(v106, v107, v108) = (v160, v164, v159);
																		continue 'l48;
																	} else {
																		v118 = v159;
																		break 'b40;
																	}
																} else {
																	v118 = v159;
																	break 'b40;
																}
															} else {
																v118 = v159;
																break 'b40;
															}
														}
													} else {
														v118 = false;
														break 'b40;
													}
												} else {
													v118 = false;
													break 'b40;
												}
											}
											v119 = bic_r(v68, v70);
											if ((!v118)) {
												v178 = if any(&v119) { true } else { v71 };
												v179 = orr_r(v70, v119);
												(v96, v97) = (v179, v178);
												break 'b27;
											} else {
												(v96, v97) = (v70, v71);
												break 'b27;
											}
										} else {
											(v96, v97) = (v70, v71);
											break 'b27;
										}
									}
								}
								v98 = bic_r(v68, v96);
								v99 = any(&v98);
								if v99 {
									v183 = if any(&v98) { v69.wrapping_add(1u32) } else { v69 };
									if v99 {
										if ((v183 < v58)) {
											(v68, v69, v70, v71) = (v98, v183, v96, v97);
											continue 'l20;
										} else {
											(v81, v82) = (v96, v97);
											break 'b19;
										}
									} else {
										(v81, v82) = (v96, v97);
										break 'b19;
									}
								} else {
									(v81, v82) = (v96, v97);
									break 'b19;
								}
							}
						} else {
							(v81, v82) = (v52, v53);
							break 'b19;
						}
					} else {
						(v81, v82) = (v52, v53);
						break 'b19;
					}
				}
				v83 = bic_r(v50, v81);
				v88 = if any(&v83) { v51.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v58)))) } else { v51 };
				v89 = any(&v83);
				if v89 {
					v192 = if any(&v83) { v54.wrapping_add(1u32) } else { v54 };
					if v89 {
						if ((v192 < v18)) {
							(v50, v51, v52, v53, v54) = (v83, v88, v81, v82, v192);
							continue 'l11;
						} else {
							(v61, v62) = (v81, v82);
							break 'b12;
						}
					} else {
						(v61, v62) = (v81, v82);
						break 'b12;
					}
				} else {
					(v61, v62) = (v81, v82);
					break 'b12;
				}
			}
		} else {
			(v61, v62) = (v10, v14);
			break 'b12;
		}
	}
	v63 = bic_r(v3, v61);
	return (if any(&v63) { false } else { v62 });
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie42adf4d993a2a7e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v38: u32;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = v21.wrapping_add(a2.wrapping_mul(120u32)).wrapping_add(40u32);
	v27 = (((a0.wrapping_add(((v24 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = (((v27 as i32)) as u32);
	v31 = (v24 & ((18446744073709551612u64 as u32)));
	v33 = v31.wrapping_add(v29.wrapping_mul(4u32));
	v38 = (((a0.wrapping_add(((v33.wrapping_add(a3.wrapping_mul(4u32)) as u64))) as u64)) as *const u32).read_unaligned();
	return v38;
}

/// `ic_runs`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie43f0ca3111f43ba(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((56u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(56u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `wv_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie44c73a2d1fb6cbc(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v39: bool;
	let mut v42: bool;
	let mut v25: u32;
	let mut v26: u32;
	let mut v37: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: bool;
	let mut v46: u32;
	let mut v49: bool;
	let mut v52: bool;
	let mut v55: bool;
	'b3: {
		v2 = k;
		v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(((v17.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = v17.wrapping_add(48u32);
		v23 = (0u32 < a2);
		if v23 {
			v39 = (0u32 < v21);
			v42 = v39;
			break 'b3;
		} else {
			v42 = v23;
			break 'b3;
		}
	}
	'b7: {
		if v42 {
			(v25, v26) = (v22, 0u32);
			'l6: loop {
				v30 = (((a0.wrapping_add(((v25.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v34 = v25.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v30))));
				v35 = any(&v2);
				if v35 {
					v46 = v26.wrapping_add(1u32);
					if v35 {
						'b14: {
							v49 = (v46 < a2);
							if v49 {
								v52 = (v46 < v21);
								v55 = v52;
								break 'b14;
							} else {
								v55 = v49;
								break 'b14;
							}
						}
						if v55 {
							(v25, v26) = (v34, v46);
							continue 'l6;
						} else {
							v37 = v34;
							break 'b7;
						}
					} else {
						v37 = v34;
						break 'b7;
					}
				} else {
					v37 = v34;
					break 'b7;
				}
			}
		} else {
			v37 = v22;
			break 'b7;
		}
	}
	return v37;
}

/// `consolidate_enc_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie46a7ca51990b6dc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v55: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u32;
	let mut v53: u32;
	'b3: {
		v3 = k;
		v9 = (cx.fp as u64).wrapping_add(7424);
		v10 = (cx.fp as u64).wrapping_add(14080);
		i00cc43451ce400ea(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v12 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		v15 = (cx.fp as u64).wrapping_add(20736);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v17);
		v19 = (cx.fp as u64).wrapping_add(7628);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(22784);
		i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v18, v20);
		v23 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		core::ptr::copy((v21 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v26);
		v28 = (cx.fp as u64).wrapping_add(25088);
		v30 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v31 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v30);
		v32 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (cx.fp as u64).wrapping_add(28416);
		i258f5fb36fe247fe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v31, v9, v36);
		v39 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v39 as u64) as *const u8, (v37 as u64) as *mut u8, 104);
		core::ptr::copy((v37 as u64) as *const u8, (v28 as u64) as *mut u8, 104);
		core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v43 = (((v32 as u64)) as *const u64).read_unaligned();
		v45 = (((v43.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v45 != 0u32)) {
			v55 = 0u32;
			break 'b3;
		} else {
			v49 = (cx.fp as u64).wrapping_add(25188);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			v51 = (cx.fp as u64).wrapping_add(25176);
			v52 = (((v51 as u64)) as *const u32).read_unaligned();
			v53 = v50.wrapping_mul(v52);
			v55 = v53;
			break 'b3;
		}
	}
	return v55;
}

/// `consolidate_ranks_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie46c973077373b3b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v46: u32;
	let mut v37: u64;
	let mut v39: u32;
	let mut v41: u64;
	let mut v43: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v60: u32;
	let mut v61: u32;
	let mut v63: u64;
	let mut v65: u32;
	let mut v66: u32;
	'b3: {
		v3 = k;
		v10 = (cx.fp as u64).wrapping_add(7424);
		v11 = (cx.fp as u64).wrapping_add(14080);
		i00cc43451ce400ea(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, a1, a2, true);
		v13 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v16 = (cx.fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(7628);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(22784);
		i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v19, v21);
		v24 = (cx.fp as u64).wrapping_add(42496);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(39424);
		core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v46 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v37 = (((v16 as u64)) as *const u64).read_unaligned();
				v39 = (((v37.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
				v41 = (((v29 as u64)) as *const u64).read_unaligned();
				v43 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v39 > v43)) {
					v50 = v39;
					break 'b6;
				} else {
					v50 = v43;
					break 'b6;
				}
			}
			v51 = (cx.fp as u64).wrapping_add(25088);
			i335d8fc656d0e2d7(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v10);
			v53 = (cx.fp as u64).wrapping_add(54784);
			core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 216);
			v55 = (((v51 as u64)) as *const u32).read_unaligned();
			v56 = (cx.fp as u64).wrapping_add(32000);
			i335d8fc656d0e2d7(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v10);
			core::ptr::copy((v53 as u64) as *const u8, (v56 as u64) as *mut u8, 216);
			v60 = (((v56.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v61 = v55.wrapping_add(v60);
			core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
			v63 = (((v29 as u64)) as *const u64).read_unaligned();
			v65 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v66 = v61.wrapping_mul(v65);
			if ((v50 > v66)) {
				v46 = v50;
				break 'b3;
			} else {
				v46 = v66;
				break 'b3;
			}
		}
	}
	return v46;
}

