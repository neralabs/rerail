//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `ord_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0efb73c189d05024(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<2>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<4>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: R<4>;
	let mut v33: u64;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: R<4>;
	let mut v40: u64;
	let mut v41: R<4>;
	let mut v42: u32;
	let mut v105: u64;
	let mut v110: u32;
	let mut v113: u32;
	let mut v115: bool;
	let mut v117: u32;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v49: R<4>;
	let mut v50: u32;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v73: R<4>;
	let mut v75: u64;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v102: R<4>;
	v2 = k;
	v19 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = i658f86c8e68d155d(cx, fp.wrapping_add(18944), v2, a0, v22);
	v24 = fla((fp as u64).wrapping_add(6912), 144);
	v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v27 = (fp as u64).wrapping_add(11520);
	i5b162e18c64da9ee(cx, fp.wrapping_add(18944), v2, a0, v26);
	v29 = (fp as u64).wrapping_add(27648);
	core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 80);
	cpy(at((fp as u64).wrapping_add(6912), iota(0), 144), [(v27 as u64); 8], &v2, 80);
	v32 = fla((fp as u64).wrapping_add(7008), 144);
	v33 = (fp as u64).wrapping_add(6152);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	stj_u32(v2, splat(v34 as u32), |j| (((fp as u64).wrapping_add(7008)).wrapping_add(j as u64 * 144)) as *mut u8);
	v37 = 0u32;
	'l1: loop {
		'b4: {
			v38 = add64(v24, splat64(80u64 as u64));
			v40 = ((v37 as u64)).wrapping_mul(4u64);
			v41 = add64(v38, splat64(v40 as u64));
			v42 = (((v33 as u64)) as *const u32).read_unaligned();
			if ((v37 < v42)) {
				v105 = (((v19 as u64)) as *const u64).read_unaligned();
				v110 = (((v105.wrapping_shr(((16u32.wrapping_mul(v37) as u64)) as u32) as u32)) & 65535u32);
				v113 = v110;
				break 'b4;
			} else {
				v113 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			stj_u32(v2, splat(v113 as u32), |j| (((fp as u64).wrapping_add(6912).wrapping_add(80u64).wrapping_add((v40 as u64))).wrapping_add(j as u64 * 144)) as *mut u8);
			v115 = any(&v2);
			if v115 {
				v117 = v37.wrapping_add(1u32);
				if v115 {
					if ((v117 < 4u32)) {
						v37 = v117;
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v45 = fla((fp as u64).wrapping_add(7016), 144);
		v46 = (fp as u64).wrapping_add(6156);
		v47 = (((v46 as u64)) as *const u32).read_unaligned();
		stj_u32(v2, splat(v47 as u32), |j| (((fp as u64).wrapping_add(7016)).wrapping_add(j as u64 * 144)) as *mut u8);
		v49 = fla((fp as u64).wrapping_add(7048), 144);
		v50 = (((v46 as u64)) as *const u32).read_unaligned();
		v51 = fla((fp as u64).wrapping_add(19456), 104);
		cpy(at((fp as u64).wrapping_add(19456), iota(0), 104), at((fp as u64).wrapping_add(6912), iota(0), 144), &v2, 104);
		v53 = fla((fp as u64).wrapping_add(19552), 104);
		v54 = ld_u32(((fp as u64).wrapping_add(19552)) as *const u8, iota(0), 104);
		v55 = add64(v51, splat64(80u64 as u64));
		v56 = (((fp as u64).wrapping_add(19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v57 = ib3c64f45b6952208(cx, fp.wrapping_add(23552), v2, v23, splat(v50 as u32), v56, v55);
		stj_u8(v2, and_r(cne_r(v57, splat(4294967295u32 as u32)), splat(1)), |j| (((fp as u64).wrapping_add(7048)).wrapping_add(j as u64 * 144)) as *mut u8);
		v60 = fla((fp as u64).wrapping_add(7020), 144);
		v61 = fla((fp as u64).wrapping_add(6960), 144);
		v62 = ld_u32(((fp as u64).wrapping_add(6960)) as *const u8, iota(0), 144);
		v63 = fla((fp as u64).wrapping_add(6956), 144);
		v64 = ld_u32(((fp as u64).wrapping_add(6956)) as *const u8, iota(0), 144);
		stj_u32(v2, sub_r(v62, v64), |j| (((fp as u64).wrapping_add(7020)).wrapping_add(j as u64 * 144)) as *mut u8);
		v67 = fla((fp as u64).wrapping_add(7024), 144);
		v68 = ld_u32(((fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		stj_u32(v2, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(sub_r(add_r(v68, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((fp as u64).wrapping_add(7024)).wrapping_add(j as u64 * 144)) as *mut u8);
		v73 = fla((fp as u64).wrapping_add(7028), 144);
		v75 = (((v23.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		stj_u32(v2, splat(384u32.wrapping_add(((v75 as u32))) as u32), |j| (((fp as u64).wrapping_add(7028)).wrapping_add(j as u64 * 144)) as *mut u8);
		v79 = fla((fp as u64).wrapping_add(7032), 144);
		v80 = ld_u32(((fp as u64).wrapping_add(7028)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v80, splat(32u32 as u32)), |j| (((fp as u64).wrapping_add(7032)).wrapping_add(j as u64 * 144)) as *mut u8);
		v83 = fla((fp as u64).wrapping_add(7036), 144);
		v84 = ld_u32(((fp as u64).wrapping_add(7032)) as *const u8, iota(0), 144);
		v85 = ld_u32(((fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		v87 = add_r(mul_r(splat(4u32 as u32), v85), splat(7u32 as u32));
		stj_u32(v2, add_r(v84, and_r(v87, splat(((!7u32)) as u32))), |j| (((fp as u64).wrapping_add(7036)).wrapping_add(j as u64 * 144)) as *mut u8);
		v92 = fla((fp as u64).wrapping_add(7040), 144);
		v93 = ld_u32(((fp as u64).wrapping_add(7036)) as *const u8, iota(0), 144);
		v94 = ld_u32(((fp as u64).wrapping_add(7024)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v93, mul_r(splat(8u32 as u32), v94)), |j| (((fp as u64).wrapping_add(7040)).wrapping_add(j as u64 * 144)) as *mut u8);
		v98 = fla((fp as u64).wrapping_add(7044), 144);
		v99 = ld_u32(((fp as u64).wrapping_add(7040)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v99, splat(16u32 as u32)), |j| (((fp as u64).wrapping_add(7044)).wrapping_add(j as u64 * 144)) as *mut u8);
		v102 = fla((fp as u64).wrapping_add(14336), 144);
		cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(6912), &v2, 144);
		return ;
	}
}

/// `own_alive`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0f0ceed4ee4ac901(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v16 = ceq_r(v14, R([vdupq_n_u32(0); 2]));
			v17 = and_r(v1, v16);
			v18 = bic_r(v1, v17);
			v19 = any(&v18);
			if v19 {
				'b8: {
					v26 = lda_u32(add64(a0, splat64(44u64 as u64)), v18);
					v27 = sub_r(a1, v26);
					v28 = lda_u64(a0, v18);
					v29 = i56a158d6993641f7(cx, fp.wrapping_add(3584), v18, v28, v27);
					v30 = v29;
					v31 = and_r(v18, v30);
					v32 = any(&v31);
					if v32 {
						v35 = lda_u64(a0, v31);
						v36 = ibe87b89617369067(cx, fp.wrapping_add(3584), v31, v35, v27);
						v38 = bsl_r(v31, R(core::array::from_fn::<_, 2, _>(|r| vcgtq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v29);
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
			v21 = i889a4cbae9f848c4(cx, fp.wrapping_add(0), v1, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `src_rank`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0f42852979f67360(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	v1 = k;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19) = (v1, v10, v10);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = clt_r(v18, v15);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v30 = cne_r(v18, a2);
						v31 = v30;
						v32 = and_r(v26, v31);
						v33 = any(&v32);
						if v33 {
							v36 = i31e708660d05d8f5(cx, fp.wrapping_add(17408), v32, a0, v18, a2);
							v37 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v38 = ceq_r(v36, splat((0i64 as i32) as u32));
							v42 = bsl_r(v32, orr_r(v37, and_r(v38, clt_r(v18, a2))), v30);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v30;
							break 'b9;
						}
					}
					v46 = v45;
					v47 = bic_r(v26, v46);
					v50 = bsl_r(v26, add_r(v19, bsl_r(v47, splat(0u32 as u32), splat(1u32 as u32))), v19);
					if v27 {
						v52 = add_r(v18, splat(1u32 as u32));
						(v17, v18, v19) = (v26, v52, v50);
						continue 'l1;
					} else {
						v22 = v50;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `xt_full`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0f4e3f5689470f48(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: u64, a6: R<2>, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: R<2>) {
	let mut v0: R<2>;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	v0 = k;
	v25 = (fp as u64).wrapping_add(9984);
	core::ptr::copy((a0 as u64) as *const u8, (v25 as u64) as *mut u8, 176);
	v27 = v25.wrapping_add(208u64);
	core::ptr::copy((a5 as u64) as *const u8, (v27 as u64) as *mut u8, 56);
	v29 = fla((fp as u64).wrapping_add(19456), 288);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(0u64), iota(0), 288), [(v25.wrapping_add(0u64) as u64); 8], &v0, 176);
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(208u64), iota(0), 288), [(v27 as u64); 8], &v0, 56);
	stj_u64(v0, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(176u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(184u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(192u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a4, |j| (((fp as u64).wrapping_add(19456).wrapping_add(200u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a6, |j| (((fp as u64).wrapping_add(19456).wrapping_add(264u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a7, |j| (((fp as u64).wrapping_add(19456).wrapping_add(268u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a8, |j| (((fp as u64).wrapping_add(19456).wrapping_add(272u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a9, |j| (((fp as u64).wrapping_add(19456).wrapping_add(276u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a10, |j| (((fp as u64).wrapping_add(19456).wrapping_add(280u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a11, |j| (((fp as u64).wrapping_add(19456).wrapping_add(284u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	return ;
}

/// `merge_encwords_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0f5c4c535ffabf0e(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	iffe94ecc4a04403a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `layer_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0fdde157ebb648bb(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v11: i64;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v87: R<4>;
	let mut v90: R<4>;
	let mut v91: bool;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	'b5: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v16 = (l64(a0)[first(&v2) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v23 = lda_u64(add64(a0, splat64(72u64 as u64)), v2);
				v25 = ne64(v23, splat64(0u64 as u64));
				v26 = and_r(v2, v25);
				v27 = any(&v26);
				if v27 {
					{ let a = l64(v23); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v26); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v37 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v2), R([vdupq_n_u32(0); 2]));
				v38 = v37;
				v39 = and_r(v2, v38);
				v40 = any(&v39);
				if v40 {
					v42 = lda_u64(a0, v39);
					v44 = lda_u32(add64(a0, splat64(44u64 as u64)), v39);
					v46 = ic8c47fa31c466659(cx, fp.wrapping_add(3584), v39, v42, sub_r(a1, v44), a2);
					(v49, v50) = (v39, v46);
					break 'b9;
				} else {
					(v49, v50) = (v6, splat64(v11 as u64));
					break 'b9;
				}
			}
			v51 = bic_r(v2, v49);
			v52 = any(&v51);
			if v52 {
				'b14: {
					v54 = add64(a0, splat64(32u64 as u64));
					v55 = lda_u64(v54, v51);
					v57 = eq64(v55, splat64(0u64 as u64));
					v58 = and_r(v51, v57);
					v59 = any(&v58);
					if v59 {
						v62 = lda_u64(a0, v58);
						v63 = i288d90d19481f0ff(cx, fp.wrapping_add(5120), v58, v62, 0u32, a1, a2, 0u64);
						v65 = bsl_w(v58, v63, v50);
						v66 = orr_r(v49, v58);
						(v69, v70) = (v66, v65);
						break 'b14;
					} else {
						(v69, v70) = (v49, v50);
						break 'b14;
					}
				}
				v71 = bic_r(v51, v69);
				v72 = any(&v71);
				if v72 {
					'b19: {
						v75 = lda_u32(add64(a0, splat64(40u64 as u64)), v71);
						v77 = ceq_r(v75, splat(2u32 as u32));
						v78 = and_r(v71, v77);
						v79 = bic_r(v71, v77);
						v80 = any(&v78);
						if v80 {
							v83 = lda_u64(v54, v78);
							v85 = lda_u32(add64(a0, splat64(44u64 as u64)), v78);
							v87 = ia41c23548a156c2e(cx, fp.wrapping_add(3584), v78, v83, sub_r(a1, v85), a2);
							v90 = v87;
							break 'b19;
						} else {
							v90 = splat64(v11 as u64);
							break 'b19;
						}
					}
					'b22: {
						v91 = any(&v79);
						if v91 {
							v93 = lda_u64(v54, v79);
							v95 = lda_u32(add64(a0, splat64(44u64 as u64)), v79);
							v97 = ibc2d0c18285579dd(cx, fp.wrapping_add(3584), v79, v93, sub_r(a1, v95), a2);
							v98 = bsl_w(v79, v97, v90);
							v101 = v98;
							break 'b22;
						} else {
							v101 = v90;
							break 'b22;
						}
					}
					v102 = bsl_w(v71, v101, v70);
					v31 = v102;
					break 'b5;
				} else {
					v31 = v70;
					break 'b5;
				}
			} else {
				v31 = v50;
				break 'b5;
			}
		} else {
			v29 = i309792ed0c1ee754(cx, fp.wrapping_add(0), v2, v16, a1, a2);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `clif_f17_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0ff6fc9944081103(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v29: u64;
	let mut v34: u32;
	v2 = k;
	v11 = (a3 as u64);
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = (v11.wrapping_mul(((v16 as u64))).wrapping_shr(35u64 as u32) as u32);
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = ((v25.wrapping_add(v20.wrapping_mul(64u32)) as u64)).wrapping_shl(32u64 as u32);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return ((v29 | ((a3.wrapping_sub(v20.wrapping_mul(v34)) as u64))));
}

/// `delta_batch_out`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0ffb87d5aae96551(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<2>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = ((*cx.argv.add(3) as *const usize).read_unaligned() as u64);
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	iac6c63017c4b307a(cx, fp.wrapping_add(1536), v1, v40);
	return;
}

/// `ch_lower`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i10088e62776afd5f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>, a7: bool) -> R<2> {
	let mut v24: R<2>;
	let mut v33: R<2>;
	let mut v36: u32;
	let mut v38: i64;
	let mut v57: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: u64;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v96: R<4>;
	let mut v100: R<4>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<4>;
	let mut v112: R<4>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<4>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v1642: u64;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: u64;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v160: i64;
	let mut v161: R<2>;
	let mut v164: R<4>;
	let mut v169: R<4>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v205: R<4>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v247: R<4>;
	let mut v251: R<4>;
	let mut v344: R<2>;
	let mut v345: u32;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v349: bool;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v261: R<4>;
	let mut v265: R<4>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v487: R<2>;
	let mut v488: u32;
	let mut v489: R<4>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v268: R<4>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v496: bool;
	let mut v276: R<4>;
	let mut v280: R<4>;
	let mut v374: R<4>;
	let mut v375: R<4>;
	let mut v376: R<2>;
	let mut v378: u32;
	let mut v382: R<4>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: bool;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v480: R<2>;
	let mut v482: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v397: R<4>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v510: bool;
	let mut v501: R<2>;
	let mut v502: bool;
	let mut v303: R<2>;
	let mut v432: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v470: u32;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v1404: R<2>;
	let mut v1405: bool;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v1455: R<2>;
	let mut v1457: R<2>;
	let mut v1458: R<2>;
	let mut v1461: R<2>;
	let mut v1462: R<2>;
	let mut v524: bool;
	let mut v527: R<2>;
	let mut v1463: R<2>;
	let mut v1464: bool;
	let mut v548: R<2>;
	let mut v546: R<2>;
	let mut v531: R<4>;
	let mut v532: R<2>;
	let mut v533: R<4>;
	let mut v534: R<4>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<4>;
	let mut v538: u64;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v1509: R<2>;
	let mut v1510: u32;
	let mut v1511: R<2>;
	let mut v1512: R<2>;
	let mut v1513: R<2>;
	let mut v549: R<2>;
	let mut v551: R<2>;
	let mut v552: u32;
	let mut v553: R<2>;
	let mut v733: R<4>;
	let mut v737: R<4>;
	let mut v1514: bool;
	let mut v554: bool;
	let mut v740: R<4>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v1523: R<2>;
	let mut v1524: R<2>;
	let mut v1525: bool;
	let mut v1516: R<2>;
	let mut v1517: R<2>;
	let mut v1518: R<2>;
	let mut v560: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v556: R<2>;
	let mut v746: R<4>;
	let mut v750: R<4>;
	let mut v1529: R<2>;
	let mut v1531: R<2>;
	let mut v1532: R<2>;
	let mut v1533: R<2>;
	let mut v1534: R<2>;
	let mut v1535: R<2>;
	let mut v1536: bool;
	let mut v1519: R<2>;
	let mut v1520: bool;
	let mut v569: u64;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v593: R<2>;
	let mut v594: u32;
	let mut v595: R<2>;
	let mut v753: R<4>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v1539: R<4>;
	let mut v1540: R<4>;
	let mut v1541: R<2>;
	let mut v1542: R<2>;
	let mut v1544: R<2>;
	let mut v1546: R<2>;
	let mut v1547: R<2>;
	let mut v1548: R<2>;
	let mut v1549: bool;
	let mut v1552: R<2>;
	let mut v1553: R<2>;
	let mut v1554: R<2>;
	let mut v1637: R<2>;
	let mut v1639: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v596: bool;
	let mut v758: R<4>;
	let mut v762: R<4>;
	let mut v1558: R<4>;
	let mut v1559: R<2>;
	let mut v1561: R<2>;
	let mut v1562: R<2>;
	let mut v1563: R<2>;
	let mut v1564: R<2>;
	let mut v1565: R<2>;
	let mut v1566: R<2>;
	let mut v1572: R<2>;
	let mut v1573: R<2>;
	let mut v1576: R<2>;
	let mut v1577: R<2>;
	let mut v1578: R<2>;
	let mut v1579: R<2>;
	let mut v1555: R<2>;
	let mut v1556: bool;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v607: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v598: R<2>;
	let mut v765: R<4>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v1581: R<2>;
	let mut v1582: R<2>;
	let mut v1583: R<2>;
	let mut v1584: R<2>;
	let mut v1585: R<2>;
	let mut v1587: R<2>;
	let mut v1588: R<2>;
	let mut v1589: R<2>;
	let mut v1590: R<2>;
	let mut v1591: R<2>;
	let mut v1592: bool;
	let mut v1628: u32;
	let mut v590: u32;
	let mut v615: u64;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v600: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: bool;
	let mut v770: R<4>;
	let mut v774: R<4>;
	let mut v1596: R<2>;
	let mut v1612: R<4>;
	let mut v1613: R<4>;
	let mut v1620: R<4>;
	let mut v1621: R<4>;
	let mut v626: u32;
	let mut v629: R<4>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: u64;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: bool;
	let mut v777: R<4>;
	let mut v778: R<4>;
	let mut v779: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: bool;
	let mut v641: R<4>;
	let mut v645: R<4>;
	let mut v785: R<4>;
	let mut v1643: u64;
	let mut v787: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v648: R<4>;
	let mut v649: R<2>;
	let mut v651: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: bool;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: bool;
	let mut v658: R<2>;
	let mut v661: R<2>;
	let mut v662: u32;
	let mut v663: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v664: bool;
	let mut v818: R<2>;
	let mut v821: R<2>;
	let mut v814: R<2>;
	let mut v815: bool;
	let mut v666: bool;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v834: R<2>;
	let mut v836: R<2>;
	let mut v837: u32;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v1401: u32;
	let mut v670: R<2>;
	let mut v673: R<2>;
	let mut v843: bool;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: bool;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: bool;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: bool;
	let mut v859: R<4>;
	let mut v861: R<2>;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: bool;
	let mut v850: R<2>;
	let mut v851: bool;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: u64;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: bool;
	let mut v700: R<4>;
	let mut v871: R<4>;
	let mut v872: R<4>;
	let mut v873: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: bool;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: bool;
	let mut v720: R<4>;
	let mut v724: R<4>;
	let mut v701: R<4>;
	let mut v706: R<2>;
	let mut v708: R<2>;
	let mut v710: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: bool;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: bool;
	let mut v887: R<2>;
	let mut v888: bool;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v923: R<2>;
	let mut v727: R<4>;
	let mut v729: u32;
	let mut v896: R<4>;
	let mut v897: R<2>;
	let mut v899: R<2>;
	let mut v902: R<2>;
	let mut v911: u32;
	let mut v924: R<2>;
	let mut v925: bool;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v934: R<2>;
	let mut v935: u32;
	let mut v936: R<2>;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v937: bool;
	let mut v958: bool;
	let mut v939: R<2>;
	let mut v1000: R<2>;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1005: R<2>;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: R<2>;
	let mut v1013: R<2>;
	let mut v1015: R<2>;
	let mut v1016: R<2>;
	let mut v1018: R<2>;
	let mut v1019: R<2>;
	let mut v1020: bool;
	let mut v1023: R<2>;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1027: R<2>;
	let mut v962: R<2>;
	let mut v965: R<2>;
	let mut v940: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v1032: R<2>;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: bool;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: bool;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v968: bool;
	let mut v1041: R<2>;
	let mut v1042: R<2>;
	let mut v1043: bool;
	let mut v1046: R<2>;
	let mut v1076: R<2>;
	let mut v1079: R<2>;
	let mut v1080: R<2>;
	let mut v1081: bool;
	let mut v974: R<4>;
	let mut v975: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v980: bool;
	let mut v1060: R<2>;
	let mut v1061: R<2>;
	let mut v1062: R<2>;
	let mut v1063: bool;
	let mut v1066: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<2>;
	let mut v1051: R<2>;
	let mut v1052: R<2>;
	let mut v1055: R<2>;
	let mut v1056: R<2>;
	let mut v1058: R<2>;
	let mut v1085: R<2>;
	let mut v1086: R<2>;
	let mut v1087: bool;
	let mut v1090: R<2>;
	let mut v1091: R<2>;
	let mut v983: R<2>;
	let mut v986: R<2>;
	let mut v989: R<2>;
	let mut v1069: R<2>;
	let mut v1070: R<2>;
	let mut v1073: R<2>;
	let mut v1067: R<2>;
	let mut v1143: R<2>;
	let mut v1144: R<2>;
	let mut v1146: R<2>;
	let mut v1147: R<2>;
	let mut v1149: R<2>;
	let mut v1150: R<2>;
	let mut v1154: R<2>;
	let mut v1157: R<2>;
	let mut v1101: R<4>;
	let mut v1114: R<4>;
	let mut v1116: R<2>;
	let mut v1124: R<4>;
	let mut v1125: R<4>;
	let mut v1132: R<4>;
	let mut v1256: R<2>;
	let mut v1257: u32;
	let mut v1258: R<2>;
	let mut v990: R<2>;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v993: R<2>;
	let mut v994: bool;
	let mut v1074: R<2>;
	let mut v1159: R<2>;
	let mut v1160: R<2>;
	let mut v1161: bool;
	let mut v1259: bool;
	let mut v996: u32;
	let mut v1163: R<4>;
	let mut v1165: R<2>;
	let mut v1166: R<2>;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1169: bool;
	let mut v1172: R<2>;
	let mut v1278: R<2>;
	let mut v1279: R<2>;
	let mut v1280: bool;
	let mut v1261: R<2>;
	let mut v1179: R<4>;
	let mut v1180: R<4>;
	let mut v1181: R<2>;
	let mut v1183: R<2>;
	let mut v1186: R<2>;
	let mut v1174: R<2>;
	let mut v1175: R<2>;
	let mut v1176: R<2>;
	let mut v1177: bool;
	let mut v1283: R<4>;
	let mut v1285: R<2>;
	let mut v1286: R<4>;
	let mut v1287: R<4>;
	let mut v1288: R<2>;
	let mut v1289: R<2>;
	let mut v1291: R<2>;
	let mut v1295: R<4>;
	let mut v1298: R<2>;
	let mut v1299: R<2>;
	let mut v1300: bool;
	let mut v1271: R<2>;
	let mut v1273: R<2>;
	let mut v1274: R<2>;
	let mut v1275: R<2>;
	let mut v1187: R<2>;
	let mut v1188: R<2>;
	let mut v1189: bool;
	let mut v1238: R<2>;
	let mut v1241: R<2>;
	let mut v1303: R<4>;
	let mut v1304: R<2>;
	let mut v1305: R<2>;
	let mut v1308: R<2>;
	let mut v1309: R<2>;
	let mut v1310: R<2>;
	let mut v1311: R<2>;
	let mut v1316: R<4>;
	let mut v1317: R<2>;
	let mut v1318: R<2>;
	let mut v1319: bool;
	let mut v1322: R<2>;
	let mut v1323: R<2>;
	let mut v1191: R<4>;
	let mut v1192: R<4>;
	let mut v1193: R<2>;
	let mut v1195: R<2>;
	let mut v1196: R<2>;
	let mut v1197: bool;
	let mut v1246: R<2>;
	let mut v1247: R<2>;
	let mut v1248: R<2>;
	let mut v1249: R<2>;
	let mut v1250: R<2>;
	let mut v1251: R<2>;
	let mut v1252: R<2>;
	let mut v1362: R<2>;
	let mut v1363: R<2>;
	let mut v1364: R<2>;
	let mut v1365: R<2>;
	let mut v1366: R<2>;
	let mut v1367: R<2>;
	let mut v1368: bool;
	let mut v1324: R<2>;
	let mut v1326: R<2>;
	let mut v1329: R<2>;
	let mut v1330: R<2>;
	let mut v1333: R<2>;
	let mut v1345: R<4>;
	let mut v1346: R<4>;
	let mut v1353: R<4>;
	let mut v1354: R<4>;
	let mut v1359: R<2>;
	let mut v1360: bool;
	let mut v1205: R<2>;
	let mut v1207: R<2>;
	let mut v1208: R<2>;
	let mut v1209: R<2>;
	let mut v1210: R<2>;
	let mut v1211: bool;
	let mut v1372: R<2>;
	let mut v1375: R<2>;
	let mut v1376: R<2>;
	let mut v1377: R<2>;
	let mut v1378: bool;
	let mut v1398: u32;
	let mut v1215: R<2>;
	let mut v1217: R<2>;
	let mut v1218: R<2>;
	let mut v1220: R<2>;
	let mut v1221: R<2>;
	let mut v1223: R<2>;
	let mut v1224: R<2>;
	let mut v1229: R<2>;
	let mut v1232: R<2>;
	let mut v1381: R<2>;
	let mut v1384: R<2>;
	let mut v1233: R<2>;
	let mut v1234: R<2>;
	let mut v1235: R<2>;
	let mut v1385: bool;
	let mut v1388: R<2>;
	let mut v1389: R<2>;
	let mut v1392: R<2>;
	let mut v1395: R<2>;
	'b5: {
		v24 = k;
		v33 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v38 = 0i64;
		v57 = (l64(a0)[first(&v24) & 7] as u64);
		v59 = eq64(a0, splat64(v57 as u64));
		v60 = bic_r(v24, v59);
		v61 = (l64(a1)[first(&v24) & 7] as u64);
		v63 = eq64(a1, splat64(v61 as u64));
		v64 = bic_r(v24, v63);
		v65 = orr_r(v60, v64);
		v66 = (l64(a5)[first(&v24) & 7] as u64);
		v68 = eq64(a5, splat64(v66 as u64));
		v69 = bic_r(v24, v68);
		v70 = orr_r(v65, v69);
		v71 = any(&v70);
		if v71 {
			v73 = ibce4f491d8e47520(cx, fp.wrapping_add(20480), v24, a0, a2);
			v75 = ceq_r(v73, splat(4294967295u32 as u32));
			v76 = and_r(v24, v75);
			v77 = bic_r(v24, v76);
			v78 = any(&v77);
			if v78 {
				'b8: {
					v84 = add64(a0, splat64(176u64 as u64));
					v85 = lda_u32(v84, v77);
					v86 = ice5c53a057b9ff1e(cx, fp.wrapping_add(30208), v77, a0, v85, a2);
					v87 = fla((fp as u64).wrapping_add(26880), 80);
					v88 = (l64(a0)[first(&v77) & 7] as u64);
					v90 = eq64(a0, splat64(v88 as u64));
					v91 = bic_r(v77, v90);
					v92 = any(&v91);
					if v92 {
						ie17eb43b034c4e90(cx, fp.wrapping_add(30208), v77, a0, v86);
						v96 = fla((fp as u64).wrapping_add(38912), 80);
						cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v77, 80);
						break 'b8;
					} else {
						i80cee7536588d98e(cx, fp.wrapping_add(30208), v77, v88, v86);
						v100 = fla((fp as u64).wrapping_add(38912), 80);
						cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v77, 80);
						break 'b8;
					}
				}
				'b11: {
					v103 = i0fdde157ebb648bb(cx, fp.wrapping_add(30208), v77, v87, a2, splat(0u32 as u32));
					v104 = lda_u32(v84, v77);
					v105 = ice5c53a057b9ff1e(cx, fp.wrapping_add(30208), v77, a0, v104, a2);
					if v92 {
						ie17eb43b034c4e90(cx, fp.wrapping_add(30208), v77, a0, v105);
						v108 = fla((fp as u64).wrapping_add(38912), 80);
						cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v77, 80);
						break 'b11;
					} else {
						i80cee7536588d98e(cx, fp.wrapping_add(30208), v77, v88, v105);
						v112 = fla((fp as u64).wrapping_add(38912), 80);
						cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v77, 80);
						break 'b11;
					}
				}
				'b14: {
					v115 = i0fdde157ebb648bb(cx, fp.wrapping_add(30208), v77, v87, a2, splat(1u32 as u32));
					v116 = lda_u32(v84, v77);
					v117 = ice5c53a057b9ff1e(cx, fp.wrapping_add(30208), v77, a0, v116, a2);
					if v92 {
						ie17eb43b034c4e90(cx, fp.wrapping_add(30208), v77, a0, v117);
						v120 = fla((fp as u64).wrapping_add(38912), 80);
						cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v77, 80);
						break 'b14;
					} else {
						i80cee7536588d98e(cx, fp.wrapping_add(30208), v77, v88, v117);
						v124 = fla((fp as u64).wrapping_add(38912), 80);
						cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v77, 80);
						break 'b14;
					}
				}
				v127 = i0fdde157ebb648bb(cx, fp.wrapping_add(30208), v77, v87, a2, splat(2u32 as u32));
				v128 = id495f5827aa0a64d(cx, fp.wrapping_add(20480), v77, a0, a1, v103, v115);
				v130 = lda_u32(add64(a1, splat64(436u64 as u64)), v77);
				v131 = cat_w(v130, R([vdupq_n_u32(0); 2]));
				v133 = lda_u32(add64(a1, splat64(432u64 as u64)), v77);
				v134 = cat_w(v133, R([vdupq_n_u32(0); 2]));
				v136 = lda_u32(add64(a1, splat64(440u64 as u64)), v77);
				v137 = cat_w(v136, R([vdupq_n_u32(0); 2]));
				v138 = fla((fp as u64).wrapping_add(12288), 4);
				v1642 = (fp as u64).wrapping_add(12288);
				v139 = i110c3b30fc450dcc(cx, fp.wrapping_add(20480), v77, a0, v103, v115, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				{ let v = v139; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v77, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				(v142, v143, v144, v145, v146, v147, v148, v149) = (v77, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l15: loop {
					'b20: {
						v150 = any(&v142);
						if v150 {
							v227 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
							v229 = cne_r(v227, splat(4294967295u32 as u32));
							v230 = and_r(v142, v229);
							v231 = any(&v230);
							if v231 {
								'b25: {
									v234 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
									v235 = add64(a0, splat64(180u64 as u64));
									v236 = lda_u32(v235, v230);
									v237 = ice5c53a057b9ff1e(cx, fp.wrapping_add(37888), v230, a0, v236, v234);
									v238 = fla((fp as u64).wrapping_add(34560), 80);
									v239 = (l64(a0)[first(&v230) & 7] as u64);
									v241 = eq64(a0, splat64(v239 as u64));
									v242 = bic_r(v230, v241);
									v243 = any(&v242);
									if v243 {
										ie17eb43b034c4e90(cx, fp.wrapping_add(37888), v230, a0, v237);
										v247 = fla((fp as u64).wrapping_add(46592), 80);
										cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v230, 80);
										break 'b25;
									} else {
										i80cee7536588d98e(cx, fp.wrapping_add(37888), v230, v239, v237);
										v251 = fla((fp as u64).wrapping_add(46592), 80);
										cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v230, 80);
										break 'b25;
									}
								}
								'b34: {
									v254 = i0fdde157ebb648bb(cx, fp.wrapping_add(37888), v230, v238, v234, splat(2u32 as u32));
									v255 = bsl_w(v230, v254, v143);
									v256 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
									v257 = lda_u32(v235, v230);
									v258 = ice5c53a057b9ff1e(cx, fp.wrapping_add(37888), v230, a0, v257, v256);
									if v243 {
										ie17eb43b034c4e90(cx, fp.wrapping_add(37888), v230, a0, v258);
										v261 = fla((fp as u64).wrapping_add(46592), 80);
										cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v230, 80);
										break 'b34;
									} else {
										i80cee7536588d98e(cx, fp.wrapping_add(37888), v230, v239, v258);
										v265 = fla((fp as u64).wrapping_add(46592), 80);
										cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v230, 80);
										break 'b34;
									}
								}
								'b47: {
									v268 = i0fdde157ebb648bb(cx, fp.wrapping_add(37888), v230, v238, v256, splat(3u32 as u32));
									v269 = bsl_w(v230, v268, v144);
									v270 = bsl_r(v230, splat(if false { u32::MAX } else { 0 }), v145);
									v271 = lda_u32(v235, v230);
									v272 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
									v273 = ice5c53a057b9ff1e(cx, fp.wrapping_add(30208), v230, a0, v271, v272);
									if v243 {
										ie17eb43b034c4e90(cx, fp.wrapping_add(30208), v230, a0, v273);
										v276 = fla((fp as u64).wrapping_add(38912), 80);
										cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v230, 80);
										break 'b47;
									} else {
										i80cee7536588d98e(cx, fp.wrapping_add(30208), v230, v239, v273);
										v280 = fla((fp as u64).wrapping_add(38912), 80);
										cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v230, 80);
										break 'b47;
									}
								}
								v283 = i0fdde157ebb648bb(cx, fp.wrapping_add(30208), v230, v87, v272, splat(4u32 as u32));
								v284 = i2062e4fffd7e9367(cx, fp.wrapping_add(20480), v230, a1, v283);
								v286 = ceq_r(v284, R([vdupq_n_u32(0); 2]));
								v287 = and_r(v230, v286);
								v289 = bsl_r(v287, add_r(v146, splat(1u32 as u32)), v146);
								v290 = cgt_r(a3, splat(0u32 as u32));
								v293 = and_r(v290, ceq_r(v289, a3));
								v294 = and_r(v287, v293);
								v295 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
								v296 = bsl_r(v294, v295, v147);
								v297 = bsl_r(v294, v148, v149);
								v299 = bsl_r(v230, add_r(v148, splat(1u32 as u32)), v148);
								v300 = bic_r(v230, v76);
								v301 = any(&v300);
								if v301 {
									v303 = i110c3b30fc450dcc(cx, fp.wrapping_add(20480), v300, a0, v103, v115, v270, v255, v269);
									{ let v = v303; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v300, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									(v142, v143, v144, v145, v146, v147, v148, v149) = (v300, v255, v269, v270, v289, v296, v299, v297);
									continue 'l15;
								} else {
									(v152, v153, v154, v155) = (v289, v297, v299, v296);
									break 'b20;
								}
							} else {
								(v152, v153, v154, v155) = (v146, v149, v148, v147);
								break 'b20;
							}
						} else {
							(v152, v153, v154, v155) = (v146, v149, v148, v147);
							break 'b20;
						}
					}
					'b27: {
						v156 = ceq_r(v128, R([vdupq_n_u32(0); 2]));
						v159 = and_r(v156, ceq_r(a3, add_r(v152, splat(1u32 as u32))));
						v160 = ((-1i64 as i32) as i64);
						v161 = i866647c739409937(cx, fp.wrapping_add(20480), v77, a0, v103, v115, splat64(v160 as u64), splat64(v160 as u64));
						v164 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32_o(v164, v77, (lo::<2, 4>(v103)));
						v169 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32_o(v169, v77, (lo::<2, 4>(v115)));
						v174 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
						v175 = lo::<2, 4>(v127);
						sta_u32_o(v174, v77, v175);
						v179 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
						v180 = i251f577c468fcb12(cx, fp.wrapping_add(20480), v77, a0, v103);
						sta_u32_o(v179, v77, v180);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v77, v153);
						v188 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 2])));
						v189 = v128;
						v190 = bic_r(v77, v189);
						v191 = v159;
						v192 = bic_r(v190, v191);
						sta_u32_o(v188, v77, bsl_r(v190, bsl_r(v192, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v198 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
						v199 = bic_r(v77, v191);
						sta_u32_o(v198, v77, add_r(v154, bsl_r(v199, splat(0u32 as u32), splat(1u32 as u32))));
						v205 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v205, v77, splat(0u32 as u32));
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v77, v161);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v77, a2);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v77, a3);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v77, splat(0u32 as u32));
						{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v77, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v224 = and_r(v77, v191);
						v225 = any(&v224);
						if v225 {
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v224, splat(7u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 2]))), v224, v175);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v224, v161);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v224, splat(511u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v224, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 2]))), v224, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v224, splat(0u32 as u32));
							(v344, v345, v346, v347, v348) = (v224, 0u32, splat(0u32 as u32), v76, splat(0u32 as u32));
							'l26: loop {
								'b37: {
									v349 = any(&v344);
									if v349 {
										v358 = clt_r(splat(v345 as u32), v161);
										v359 = and_r(v344, v358);
										v360 = any(&v359);
										if v360 {
											'b50: {
												v364 = ibf1719723a2f1e5e(cx, fp.wrapping_add(20480), v359, a0, v103, v115, splat64(v160 as u64), splat64(v160 as u64), splat64(((v345 as i64)) as u64));
												v366 = ceq_r(v364, splat(4294967295u32 as u32));
												v367 = and_r(v359, v366);
												v368 = bsl_r(v367, splat(8u32 as u32), v346);
												v369 = orr_r(v347, v367);
												v370 = bic_r(v359, v369);
												v371 = any(&v370);
												if v371 {
													'b58: {
														v374 = cat_w(v364, R([vdupq_n_u32(0); 2]));
														v375 = fla((fp as u64).wrapping_add(13824), 8);
														v376 = i100c14a9c2b1c6a8(cx, fp.wrapping_add(20480), v370, a0, v103, v374, v375);
														v378 = 20u32.wrapping_add(4u32.wrapping_mul(v345));
														v382 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v378) as u32)), R([vdupq_n_u32(0); 2])));
														sta_u32(v382, v370, splat(0u32 as u32));
														v385 = ceq_r(v376, splat(1u32 as u32));
														v386 = and_r(v370, v385);
														v387 = bic_r(v370, v385);
														v388 = any(&v386);
														if v388 {
															v397 = ld64n((fp as u64).wrapping_add(13824) as u64);
															v398 = ic17a712a4daf8197(cx, fp.wrapping_add(20480), v386, a1, a4, splat(v378 as u32), v397);
															v400 = cne_r(v398, splat(4294967295u32 as u32));
															v401 = and_r(v386, v400);
															v402 = bic_r(v386, v400);
															v403 = bsl_r(v401, splat(3u32 as u32), v376);
															v409 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v398, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v401);
															v410 = bsl_r(v401, v409, splat(0u32 as u32));
															v411 = any(&v402);
															if v411 {
																v432 = bsl_r(v402, splat(((65024u32 | v345.wrapping_shl(16u32 as u32))) as u32), v410);
																(v414, v415) = (v403, v432);
																break 'b58;
															} else {
																(v414, v415) = (v403, v410);
																break 'b58;
															}
														} else {
															(v414, v415) = (v376, splat(0u32 as u32));
															break 'b58;
														}
													}
													v417 = ceq_r(v414, splat(6u32 as u32));
													v418 = and_r(v387, v417);
													v419 = bic_r(v387, v417);
													v420 = bsl_r(v418, splat(6u32 as u32), v368);
													v421 = orr_r(v369, v418);
													v423 = ceq_r(v414, splat(0u32 as u32));
													v424 = and_r(v419, v423);
													v425 = bsl_r(v424, splat(8u32 as u32), v420);
													v426 = orr_r(v421, v424);
													v427 = bic_r(v370, v426);
													v428 = any(&v427);
													if v428 {
														v435 = ceq_r(v414, splat(4u32 as u32));
														v438 = orr_r(v435, ceq_r(v414, splat(5u32 as u32)));
														v439 = and_r(v427, v438);
														v442 = bsl_r(v439, orr_r(v348, splat(1u32.wrapping_shl(v345 as u32) as u32)), v348);
														sta_u32(v382, v427, v414);
														sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v378.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v427, v415);
														v454 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v378.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2])));
														v455 = ld64n((fp as u64).wrapping_add(13824) as u64);
														sta_u32(v454, v427, (lo::<2, 4>(v455)));
														v462 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v378.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2])));
														v463 = ld64n((fp as u64).wrapping_add(13824) as u64);
														sta_u32(v462, v427, (lo::<2, 4>(shr64(v463, (32u64 as u32) % 64))));
														(v391, v392, v393) = (v426, v425, v442);
														break 'b50;
													} else {
														(v391, v392, v393) = (v426, v425, v348);
														break 'b50;
													}
												} else {
													(v391, v392, v393) = (v369, v368, v348);
													break 'b50;
												}
											}
											v394 = bic_r(v359, v391);
											v395 = any(&v394);
											if v395 {
												v470 = v345.wrapping_add(1u32);
												(v344, v345, v346, v347, v348) = (v394, v470, v392, v391, v393);
												continue 'l26;
											} else {
												(v351, v352, v353) = (v391, v393, v392);
												break 'b37;
											}
										} else {
											(v351, v352, v353) = (v347, v348, v346);
											break 'b37;
										}
									} else {
										(v351, v352, v353) = (v347, v348, v346);
										break 'b37;
									}
								}
								v354 = bic_r(v224, v351);
								v355 = any(&v354);
								if v355 {
									sta_u32_o(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 2]))), v354, v352);
									v480 = bsl_r(v354, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v161))), splat(12u32 as u32));
									{ let v = splat(1u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v354, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v482 = bsl_r(v354, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v337, v338, v339, v340) = (v351, v480, v353, v482);
									break 'b27;
								} else {
									(v337, v338, v339, v340) = (v351, splat(12u32 as u32), v353, splat(if true { u32::MAX } else { 0 }));
									break 'b27;
								}
							}
						} else {
							(v337, v338, v339, v340) = (v76, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							break 'b27;
						}
					}
					v341 = bic_r(v77, v337);
					v342 = any(&v341);
					if v342 {
						(v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v341, 0u32, splat64(0u64 as u64), v338, v337, v339, splat(v36 as u32), splat(v36 as u32), v340);
						'l38: loop {
							'b53: {
								v496 = any(&v487);
								if v496 {
									v505 = clt_r(splat(v488 as u32), v154);
									v506 = and_r(v487, v505);
									v507 = any(&v506);
									if v507 {
										'b67: {
											v510 = (v488 == 0u32);
											if v510 {
												v514 = bsl_r(v506, cne_r(v155, splat(4294967295u32 as u32)), splat(if v510 { u32::MAX } else { 0 }));
												v517 = v514;
												break 'b67;
											} else {
												v517 = splat(if v510 { u32::MAX } else { 0 });
												break 'b67;
											}
										}
										'b75: {
											v518 = v517;
											v519 = and_r(v506, v518);
											v520 = bic_r(v506, v518);
											v521 = bsl_r(v519, v153, splat(4294967295u32 as u32));
											v522 = any(&v520);
											if v522 {
												'b78: {
													v524 = (v488 > 0u32);
													if v524 {
														v548 = splat(if v524 { u32::MAX } else { 0 });
														break 'b78;
													} else {
														v546 = bsl_r(v520, cne_r(v155, splat(4294967295u32 as u32)), splat(if v524 { u32::MAX } else { 0 }));
														v548 = v546;
														break 'b78;
													}
												}
												v549 = orr_r(v548, v159);
												(v551, v552, v553) = (v520, 0u32, v521);
												'l82: loop {
													'b95: {
														v554 = any(&v551);
														if v554 {
															v560 = clt_r(splat(v552 as u32), v154);
															v564 = and_r(and_r(v560, ceq_r(v553, splat(4294967295u32 as u32))), v549);
															v565 = and_r(v551, v564);
															v566 = any(&v565);
															if v566 {
																'b109: {
																	v569 = (v552 as u64);
																	v572 = eq64(and_r(shr64(v489, (v569 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v573 = v572;
																	v574 = and_r(v565, v573);
																	v575 = any(&v574);
																	if v575 {
																		v578 = icbb79ff6a9781c9b(cx, fp.wrapping_add(20480), v574, a0, v103, v115, splat(v552 as u32));
																		v579 = i5cacb6c9afa37336(cx, fp.wrapping_add(20480), v574, a0, a1, a4, v490, v103, v115, v578, v128, v159, v127);
																		v580 = bsl_r(v574, v579, v572);
																		v583 = v580;
																		break 'b109;
																	} else {
																		v583 = v572;
																		break 'b109;
																	}
																}
																v584 = v583;
																v585 = and_r(v565, v584);
																v586 = bsl_r(v585, splat(v552 as u32), v553);
																v587 = bic_r(v565, v491);
																v588 = any(&v587);
																if v588 {
																	v590 = v552.wrapping_add(1u32);
																	(v551, v552, v553) = (v587, v590, v586);
																	continue 'l82;
																} else {
																	v556 = v586;
																	break 'b95;
																}
															} else {
																v556 = v553;
																break 'b95;
															}
														} else {
															v556 = v553;
															break 'b95;
														}
													}
													v557 = bic_r(v520, v491);
													v558 = cne_r(v556, splat(4294967295u32 as u32));
													(v593, v594, v595) = (v557, 0u32, v556);
													'l103: loop {
														'b120: {
															v596 = any(&v593);
															if v596 {
																v607 = clt_r(splat(v594 as u32), v154);
																v610 = and_r(v607, ceq_r(v595, splat(4294967295u32 as u32)));
																v611 = and_r(v593, v610);
																v612 = any(&v611);
																if v612 {
																	v615 = (v594 as u64);
																	v619 = eq64(and_r(shr64(v489, (v615 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v620 = and_r(v611, v619);
																	v621 = bsl_r(v620, splat(v594 as u32), v595);
																	v622 = bic_r(v611, v491);
																	v623 = any(&v622);
																	if v623 {
																		v626 = v594.wrapping_add(1u32);
																		(v593, v594, v595) = (v622, v626, v621);
																		continue 'l103;
																	} else {
																		v598 = v621;
																		break 'b120;
																	}
																} else {
																	v598 = v595;
																	break 'b120;
																}
															} else {
																v598 = v595;
																break 'b120;
															}
														}
														v600 = and_r(cne_r(v598, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
														v603 = and_r(v600, ceq_r(v558, R([vdupq_n_u32(0); 2])));
														v604 = and_r(v557, v603);
														v605 = any(&v604);
														if v605 {
															'b134: {
																v629 = add64(a0, splat64(180u64 as u64));
																v630 = lda_u32(v629, v604);
																v631 = icbb79ff6a9781c9b(cx, fp.wrapping_add(20480), v604, a0, v103, v115, v598);
																v632 = ice5c53a057b9ff1e(cx, fp.wrapping_add(30208), v604, a0, v630, v631);
																v633 = (l64(a0)[first(&v604) & 7] as u64);
																v635 = eq64(a0, splat64(v633 as u64));
																v636 = bic_r(v604, v635);
																v637 = any(&v636);
																if v637 {
																	ie17eb43b034c4e90(cx, fp.wrapping_add(30208), v604, a0, v632);
																	v641 = fla((fp as u64).wrapping_add(38912), 80);
																	cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v604, 80);
																	break 'b134;
																} else {
																	i80cee7536588d98e(cx, fp.wrapping_add(30208), v604, v633, v632);
																	v645 = fla((fp as u64).wrapping_add(38912), 80);
																	cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v604, 80);
																	break 'b134;
																}
															}
															v648 = i0fdde157ebb648bb(cx, fp.wrapping_add(30208), v604, v87, v631, splat(4u32 as u32));
															v649 = ne64(v648, v131);
															v651 = and_r(v649, ne64(v648, v134));
															v654 = and_r(v651, ne64(v648, v137));
															v655 = and_r(v604, v654);
															v656 = any(&v655);
															if v656 {
																v658 = bsl_r(v655, splat(4294967295u32 as u32), v598);
																(v661, v662, v663) = (v655, 0u32, v658);
																'l140: loop {
																	v664 = any(&v661);
																	if v664 {
																		'b152: {
																			v666 = (v662 < 64u32);
																			if v666 {
																				v670 = bsl_r(v661, ceq_r(v663, splat(4294967295u32 as u32)), splat(if v666 { u32::MAX } else { 0 }));
																				v673 = v670;
																				break 'b152;
																			} else {
																				v673 = splat(if v666 { u32::MAX } else { 0 });
																				break 'b152;
																			}
																		}
																		v674 = v673;
																		v675 = and_r(v661, v674);
																		v676 = any(&v675);
																		if v676 {
																			'b168: {
																				v681 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v662 as u32)), R([vdupq_n_u32(0); 2]))), v675);
																				v682 = v681;
																				v683 = clt_r(v682, v154);
																				v684 = v683;
																				v685 = and_r(v675, v684);
																				v686 = bic_r(v675, v684);
																				v687 = any(&v685);
																				if v687 {
																					'b174: {
																						v690 = lda_u32(v629, v685);
																						v691 = icbb79ff6a9781c9b(cx, fp.wrapping_add(20480), v685, a0, v103, v115, v682);
																						v692 = ice5c53a057b9ff1e(cx, fp.wrapping_add(30208), v685, a0, v690, v691);
																						v693 = (l64(a0)[first(&v685) & 7] as u64);
																						v695 = eq64(a0, splat64(v693 as u64));
																						v696 = bic_r(v685, v695);
																						v697 = any(&v696);
																						if v697 {
																							ie17eb43b034c4e90(cx, fp.wrapping_add(30208), v685, a0, v692);
																							v720 = fla((fp as u64).wrapping_add(38912), 80);
																							cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v685, 80);
																							break 'b174;
																						} else {
																							i80cee7536588d98e(cx, fp.wrapping_add(30208), v685, v693, v692);
																							v724 = fla((fp as u64).wrapping_add(38912), 80);
																							cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v685, 80);
																							break 'b174;
																						}
																					}
																					v727 = i0fdde157ebb648bb(cx, fp.wrapping_add(30208), v685, v87, v691, splat(4u32 as u32));
																					v700 = v727;
																					break 'b168;
																				} else {
																					v700 = splat64(v38 as u64);
																					break 'b168;
																				}
																			}
																			v701 = bsl_w(v686, v131, v700);
																			v706 = and_r(v683, eq64(and_r(shrv64(v489, and_r(lo::<2, 4>(cat_w(v681, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v708 = and_r(v706, ne64(v701, v131));
																			v710 = and_r(v708, ne64(v701, v134));
																			v713 = and_r(v710, ne64(v701, v137));
																			v714 = and_r(v675, v713);
																			v715 = bsl_r(v714, v682, v663);
																			v716 = bic_r(v675, v491);
																			v717 = any(&v716);
																			if v717 {
																				v729 = v662.wrapping_add(1u32);
																				(v661, v662, v663) = (v716, v729, v715);
																				continue 'l140;
																			} else {
																				v527 = v715;
																				break 'b75;
																			}
																		} else {
																			v527 = v663;
																			break 'b75;
																		}
																	} else {
																		v527 = v663;
																		break 'b75;
																	}
																}
															} else {
																v527 = v598;
																break 'b75;
															}
														} else {
															v527 = v598;
															break 'b75;
														}
													}
												}
											} else {
												v527 = v521;
												break 'b75;
											}
										}
										'b83: {
											v531 = bsl_w(v506, orr_r(v489, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v527, R([vdupq_n_u32(0); 2]))), splat(63)))), v489);
											v532 = icbb79ff6a9781c9b(cx, fp.wrapping_add(20480), v506, a0, v103, v115, v527);
											v533 = fla((fp as u64).wrapping_add(13824), 8);
											v534 = add64(a0, splat64(180u64 as u64));
											v535 = lda_u32(v534, v506);
											v536 = ice5c53a057b9ff1e(cx, fp.wrapping_add(37888), v506, a0, v535, v532);
											v537 = fla((fp as u64).wrapping_add(34560), 80);
											v538 = (l64(a0)[first(&v506) & 7] as u64);
											v540 = eq64(a0, splat64(v538 as u64));
											v541 = bic_r(v506, v540);
											v542 = any(&v541);
											if v542 {
												ie17eb43b034c4e90(cx, fp.wrapping_add(37888), v506, a0, v536);
												v733 = fla((fp as u64).wrapping_add(46592), 80);
												cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v506, 80);
												break 'b83;
											} else {
												i80cee7536588d98e(cx, fp.wrapping_add(37888), v506, v538, v536);
												v737 = fla((fp as u64).wrapping_add(46592), 80);
												cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v506, 80);
												break 'b83;
											}
										}
										'b96: {
											v740 = i0fdde157ebb648bb(cx, fp.wrapping_add(37888), v506, v537, v532, splat(2u32 as u32));
											{ let o = ld64n((fp as u64).wrapping_add(13824) as u64); st64n((fp as u64).wrapping_add(13824) as u64, bsl_w(v506, v740, o)); }
											v742 = lda_u32(v534, v506);
											v743 = ice5c53a057b9ff1e(cx, fp.wrapping_add(37888), v506, a0, v742, v532);
											if v542 {
												ie17eb43b034c4e90(cx, fp.wrapping_add(37888), v506, a0, v743);
												v746 = fla((fp as u64).wrapping_add(46592), 80);
												cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v506, 80);
												break 'b96;
											} else {
												i80cee7536588d98e(cx, fp.wrapping_add(37888), v506, v538, v743);
												v750 = fla((fp as u64).wrapping_add(46592), 80);
												cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(46592), &v506, 80);
												break 'b96;
											}
										}
										'b112: {
											v753 = i0fdde157ebb648bb(cx, fp.wrapping_add(37888), v506, v537, v532, splat(3u32 as u32));
											v754 = lda_u32(v534, v506);
											v755 = ice5c53a057b9ff1e(cx, fp.wrapping_add(30208), v506, a0, v754, v532);
											if v542 {
												ie17eb43b034c4e90(cx, fp.wrapping_add(30208), v506, a0, v755);
												v758 = fla((fp as u64).wrapping_add(38912), 80);
												cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v506, 80);
												break 'b112;
											} else {
												i80cee7536588d98e(cx, fp.wrapping_add(30208), v506, v538, v755);
												v762 = fla((fp as u64).wrapping_add(38912), 80);
												cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v506, 80);
												break 'b112;
											}
										}
										'b129: {
											v765 = i0fdde157ebb648bb(cx, fp.wrapping_add(30208), v506, v87, v532, splat(4u32 as u32));
											v766 = lda_u32(v534, v506);
											v767 = ice5c53a057b9ff1e(cx, fp.wrapping_add(30208), v506, a0, v766, v532);
											if v542 {
												ie17eb43b034c4e90(cx, fp.wrapping_add(30208), v506, a0, v767);
												v770 = fla((fp as u64).wrapping_add(38912), 80);
												cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v506, 80);
												break 'b129;
											} else {
												i80cee7536588d98e(cx, fp.wrapping_add(30208), v506, v538, v767);
												v774 = fla((fp as u64).wrapping_add(38912), 80);
												cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v506, 80);
												break 'b129;
											}
										}
										'b135: {
											v777 = i0fdde157ebb648bb(cx, fp.wrapping_add(30208), v506, v87, v532, splat(5u32 as u32));
											v778 = ld64n((fp as u64).wrapping_add(13824) as u64);
											v779 = i866647c739409937(cx, fp.wrapping_add(20480), v506, a0, v103, v115, v778, v753);
											v781 = eq64(v765, v137);
											v782 = and_r(v506, v781);
											v783 = any(&v782);
											if v783 {
												v785 = fla((fp as u64).wrapping_add(15104), 4);
												v1643 = (fp as u64).wrapping_add(15104);
												{ let v = v490; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v782, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v787 = i64079062895b8a5a(cx, fp.wrapping_add(20480), v782, a0, a1, a4, v490, v103, v115, v532, v1642, v1643);
												v789 = cne_r(v787, splat(0u32 as u32));
												v790 = and_r(v782, v789);
												v791 = bsl_r(v790, v787, v492);
												v792 = orr_r(v491, v790);
												v793 = bic_r(v782, v792);
												v794 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r))));
												v795 = bsl_r(v793, v794, v490);
												(v798, v799, v800, v801) = (v793, v792, v795, v791);
												break 'b135;
											} else {
												(v798, v799, v800, v801) = (v33, v491, v490, v492);
												break 'b135;
											}
										}
										'b143: {
											v802 = bic_r(v506, v798);
											v803 = bic_r(v802, v799);
											v804 = any(&v803);
											if v804 {
												'b146: {
													if v510 {
														v818 = bsl_r(v803, cne_r(v155, splat(4294967295u32 as u32)), splat(if v510 { u32::MAX } else { 0 }));
														v821 = v818;
														break 'b146;
													} else {
														v821 = splat(if v510 { u32::MAX } else { 0 });
														break 'b146;
													}
												}
												v822 = ceq_r(v155, splat(4294967295u32 as u32));
												v823 = eq64(v765, v131);
												v825 = orr_r(v822, v823);
												v826 = bic_r(v803, v825);
												v827 = v821;
												v828 = bic_r(v826, v827);
												v830 = clt_r(v527, v153);
												v831 = bic_r(v828, v830);
												v834 = bsl_r(v826, bsl_r(v828, bsl_r(v831, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v836, v837, v838, v839, v840, v841, v842) = (v803, 0u32, v801, v799, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v493);
												'l151: loop {
													'b159: {
														v843 = any(&v836);
														if v843 {
															v854 = clt_r(splat(v837 as u32), v779);
															v855 = and_r(v836, v854);
															v856 = any(&v855);
															if v856 {
																'b171: {
																	v859 = ld64n((fp as u64).wrapping_add(13824) as u64);
																	v861 = ibf1719723a2f1e5e(cx, fp.wrapping_add(20480), v855, a0, v103, v115, v859, v753, splat64(((v837 as i64)) as u64));
																	v863 = ceq_r(v861, splat(4294967295u32 as u32));
																	v864 = and_r(v855, v863);
																	v865 = bsl_r(v864, splat(8u32 as u32), v838);
																	v866 = orr_r(v839, v864);
																	v867 = bic_r(v855, v866);
																	v868 = any(&v867);
																	if v868 {
																		v871 = cat_w(v861, R([vdupq_n_u32(0); 2]));
																		v872 = fla((fp as u64).wrapping_add(16640), 8);
																		v873 = i100c14a9c2b1c6a8(cx, fp.wrapping_add(20480), v867, a0, v103, v871, v872);
																		v875 = ceq_r(v873, splat(0u32 as u32));
																		v876 = and_r(v867, v875);
																		v877 = bsl_r(v876, splat(8u32 as u32), v865);
																		v878 = orr_r(v866, v876);
																		v879 = bic_r(v867, v878);
																		v880 = any(&v879);
																		if v880 {
																			'b182: {
																				v890 = ceq_r(v873, splat(1u32 as u32));
																				v891 = v890;
																				v892 = and_r(v879, v891);
																				v893 = any(&v892);
																				if v893 {
																					v896 = ld64n((fp as u64).wrapping_add(16640) as u64);
																					v897 = ic17a712a4daf8197(cx, fp.wrapping_add(20480), v892, a1, a4, v800, v896);
																					v899 = bsl_r(v892, ceq_r(v897, splat(4294967295u32 as u32)), v890);
																					v902 = v899;
																					break 'b182;
																				} else {
																					v902 = v890;
																					break 'b182;
																				}
																			}
																			v903 = v902;
																			v904 = and_r(v879, v903);
																			v905 = bsl_r(v904, splat(if true { u32::MAX } else { 0 }), v840);
																			v907 = ceq_r(v873, splat(6u32 as u32));
																			v908 = and_r(v879, v907);
																			v909 = bsl_r(v908, splat(if true { u32::MAX } else { 0 }), v841);
																			(v883, v884, v885, v886) = (v878, v877, v905, v909);
																			break 'b171;
																		} else {
																			(v883, v884, v885, v886) = (v878, v877, v840, v841);
																			break 'b171;
																		}
																	} else {
																		(v883, v884, v885, v886) = (v866, v865, v840, v841);
																		break 'b171;
																	}
																}
																v887 = bic_r(v855, v883);
																v888 = any(&v887);
																if v888 {
																	v911 = v837.wrapping_add(1u32);
																	(v836, v837, v838, v839, v840, v841, v842) = (v887, v911, v884, v883, v885, v886, v861);
																	continue 'l151;
																} else {
																	(v845, v846, v847, v848, v849) = (v883, v884, v885, v886, v861);
																	break 'b159;
																}
															} else {
																(v845, v846, v847, v848, v849) = (v839, v838, v840, v841, v842);
																break 'b159;
															}
														} else {
															(v845, v846, v847, v848, v849) = (v839, v838, v840, v841, v842);
															break 'b159;
														}
													}
													v850 = bic_r(v803, v845);
													v851 = any(&v850);
													if v851 {
														'b181: {
															v914 = v823;
															v915 = bic_r(v850, v914);
															v916 = any(&v915);
															if v916 {
																v919 = i667364f0b6790664(cx, fp.wrapping_add(20480), v915, a1, v777, v779);
																v920 = bsl_r(v915, v919, splat(4294967295u32 as u32));
																v923 = v920;
																break 'b181;
															} else {
																v923 = splat(4294967295u32 as u32);
																break 'b181;
															}
														}
														'b186: {
															v924 = and_r(v850, v914);
															v925 = any(&v924);
															if v925 {
																(v934, v935, v936) = (v924, 0u32, splat(4294967295u32 as u32));
																'l185: loop {
																	'b193: {
																		v937 = any(&v934);
																		if v937 {
																			'b197: {
																				v958 = (v935 < 6u32);
																				if v958 {
																					v962 = bsl_r(v934, ceq_r(v936, splat(4294967295u32 as u32)), splat(if v958 { u32::MAX } else { 0 }));
																					v965 = v962;
																					break 'b197;
																				} else {
																					v965 = splat(if v958 { u32::MAX } else { 0 });
																					break 'b197;
																				}
																			}
																			v966 = v965;
																			v967 = and_r(v934, v966);
																			v968 = any(&v967);
																			if v968 {
																				'b217: {
																					v974 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v935))) as u64)) as u64));
																					v975 = lda_u32(v974, v967);
																					v977 = ne64(cat_w(v975, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																					v978 = v977;
																					v979 = and_r(v967, v978);
																					v980 = any(&v979);
																					if v980 {
																						v983 = lda_u32(v974, v979);
																						v986 = bsl_r(v979, eq64(cat_w(v983, R([vdupq_n_u32(0); 2])), v777), v977);
																						v989 = v986;
																						break 'b217;
																					} else {
																						v989 = v977;
																						break 'b217;
																					}
																				}
																				v990 = v989;
																				v991 = and_r(v967, v990);
																				v992 = bsl_r(v991, splat(v935 as u32), v936);
																				v993 = bic_r(v967, v845);
																				v994 = any(&v993);
																				if v994 {
																					v996 = v935.wrapping_add(1u32);
																					(v934, v935, v936) = (v993, v996, v992);
																					continue 'l185;
																				} else {
																					v939 = v992;
																					break 'b193;
																				}
																			} else {
																				v939 = v936;
																				break 'b193;
																			}
																		} else {
																			v939 = v936;
																			break 'b193;
																		}
																	}
																	v940 = bic_r(v924, v845);
																	v942 = ceq_r(v939, splat(4294967295u32 as u32));
																	v943 = and_r(v940, v942);
																	v944 = bsl_r(v943, splat(7u32 as u32), v846);
																	v945 = orr_r(v845, v943);
																	v946 = bic_r(v940, v798);
																	v947 = bic_r(v946, v945);
																	v949 = orr_r(v847, v848);
																	v950 = and_r(v947, v949);
																	v951 = bsl_r(v950, splat(5u32 as u32), v944);
																	v952 = orr_r(v945, v950);
																	v953 = bic_r(v947, v798);
																	v954 = bic_r(v953, v952);
																	v955 = bsl_r(v954, splat(5u32 as u32), v849);
																	v956 = bsl_r(v954, v939, v494);
																	(v929, v930, v931, v932) = (v951, v952, v955, v956);
																	break 'b186;
																}
															} else {
																(v929, v930, v931, v932) = (v846, v845, v849, v494);
																break 'b186;
															}
														}
														'b196: {
															if v916 {
																v1000 = eq64(v765, v134);
																v1001 = and_r(v915, v1000);
																v1002 = bic_r(v915, v1000);
																v1005 = and_r(ceq_r(v821, R([vdupq_n_u32(0); 2])), v847);
																v1006 = and_r(v1001, v1005);
																v1007 = bsl_r(v1006, splat(4u32 as u32), v929);
																v1008 = orr_r(v930, v1006);
																v1009 = bic_r(v1001, v798);
																v1010 = bic_r(v1009, v1008);
																v1011 = bic_r(v1010, v827);
																v1013 = bsl_r(v1010, bsl_r(v1011, splat(4u32 as u32), splat(1u32 as u32)), v931);
																v1015 = ceq_r(v923, splat(4294967295u32 as u32));
																v1016 = bic_r(v1010, v1015);
																v1018 = bsl_r(v1010, bsl_r(v1016, v923, splat(255u32 as u32)), v932);
																v1019 = bsl_r(v1010, splat(1u32 as u32), splat(0u32 as u32));
																v1020 = any(&v1002);
																if v1020 {
																	'b206: {
																		v1032 = and_r(v848, v156);
																		v1035 = orr_r(v847, and_r(v1032, ceq_r(v159, R([vdupq_n_u32(0); 2]))));
																		v1036 = v1035;
																		v1037 = bic_r(v1002, v1036);
																		v1038 = any(&v1037);
																		if v1038 {
																			'b213: {
																				v1041 = v156;
																				v1042 = and_r(v1037, v1041);
																				v1043 = any(&v1042);
																				if v1043 {
																					'b218: {
																						v1060 = eq64(v777, v127);
																						v1061 = v1060;
																						v1062 = bic_r(v1042, v1061);
																						v1063 = any(&v1062);
																						if v1063 {
																							v1069 = i18f2bcdb4cc5eb62(cx, fp.wrapping_add(20480), v1062, a0, v777);
																							v1070 = bsl_r(v1062, v1069, v1060);
																							v1073 = v1070;
																							break 'b218;
																						} else {
																							v1073 = v1060;
																							break 'b218;
																						}
																					}
																					v1074 = bsl_r(v1042, v1073, v156);
																					v1066 = v1074;
																					break 'b213;
																				} else {
																					v1066 = v156;
																					break 'b213;
																				}
																			}
																			v1067 = bsl_r(v1037, v1066, v1035);
																			v1046 = v1067;
																			break 'b206;
																		} else {
																			v1046 = v1035;
																			break 'b206;
																		}
																	}
																	v1049 = orr_r(v821, and_r(v1046, v495));
																	v1050 = bic_r(v1002, v1049);
																	v1051 = v1046;
																	v1052 = bic_r(v1050, v1051);
																	v1055 = bsl_r(v1002, bsl_r(v1050, bsl_r(v1052, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v1013);
																	v1056 = bic_r(v1002, v1015);
																	v1058 = bsl_r(v1002, bsl_r(v1056, v923, splat(255u32 as u32)), v1018);
																	(v1023, v1024, v1025, v1026, v1027) = (v1008, v1055, v1058, v1019, v1007);
																	break 'b196;
																} else {
																	(v1023, v1024, v1025, v1026, v1027) = (v1008, v1013, v1018, v1019, v1007);
																	break 'b196;
																}
															} else {
																(v1023, v1024, v1025, v1026, v1027) = (v930, v931, v932, splat(0u32 as u32), v929);
																break 'b196;
															}
														}
														v1028 = bic_r(v850, v798);
														v1029 = bic_r(v1028, v1023);
														v1030 = any(&v1029);
														if v1030 {
															'b216: {
																v1076 = ceq_r(v1024, splat(1u32 as u32));
																v1079 = orr_r(v1076, ceq_r(v1024, splat(2u32 as u32)));
																v1080 = and_r(v1029, v1079);
																v1081 = any(&v1080);
																if v1081 {
																	'b219: {
																		v1085 = ceq_r(v923, splat(4294967295u32 as u32));
																		v1086 = bic_r(v1080, v1085);
																		v1087 = any(&v1086);
																		if v1087 {
																			v1143 = ceq_r(v923, splat(2u32 as u32));
																			v1144 = bic_r(v1086, v1143);
																			v1146 = ceq_r(v923, splat(3u32 as u32));
																			v1147 = bic_r(v1144, v1146);
																			v1149 = ceq_r(v923, splat(6u32 as u32));
																			v1150 = bic_r(v1147, v1149);
																			v1154 = bsl_r(v1086, bsl_r(v1144, bsl_r(v1147, bsl_r(v1150, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1157 = v1154;
																			break 'b219;
																		} else {
																			v1157 = splat(4294967295u32 as u32);
																			break 'b219;
																		}
																	}
																	'b229: {
																		v1159 = cne_r(v1157, splat(4294967295u32 as u32));
																		v1160 = and_r(v1080, v1159);
																		v1161 = any(&v1160);
																		if v1161 {
																			'b233: {
																				v1163 = ld64n((fp as u64).wrapping_add(13824) as u64);
																				v1165 = ibf1719723a2f1e5e(cx, fp.wrapping_add(20480), v1160, a0, v103, v115, v1163, v753, cat_w(v1157, R([vdupq_n_u32(0); 2])));
																				v1166 = cne_r(v1165, splat(4294967295u32 as u32));
																				v1167 = v1166;
																				v1168 = and_r(v1160, v1167);
																				v1169 = any(&v1168);
																				if v1169 {
																					v1179 = cat_w(v1165, R([vdupq_n_u32(0); 2]));
																					v1180 = fla((fp as u64).wrapping_add(18432), 8);
																					v1181 = i100c14a9c2b1c6a8(cx, fp.wrapping_add(20480), v1168, a0, v103, v1179, v1180);
																					v1183 = bsl_r(v1168, ceq_r(v1181, splat(1u32 as u32)), v1166);
																					v1186 = v1183;
																					break 'b233;
																				} else {
																					v1186 = v1166;
																					break 'b233;
																				}
																			}
																			v1187 = v1186;
																			v1188 = and_r(v1160, v1187);
																			v1189 = any(&v1188);
																			if v1189 {
																				v1191 = fla((fp as u64).wrapping_add(18432), 8);
																				v1192 = ld64n((fp as u64).wrapping_add(18432) as u64);
																				v1193 = ic17a712a4daf8197(cx, fp.wrapping_add(20480), v1188, a1, a4, v800, v1192);
																				v1195 = cne_r(v1193, splat(4294967295u32 as u32));
																				v1196 = and_r(v1188, v1195);
																				v1197 = any(&v1196);
																				if v1197 {
																					'b254: {
																						v1205 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1193, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1196);
																						v1207 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v1205.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1208 = clt_r(v1207, splat(6u32 as u32));
																						v1209 = v1208;
																						v1210 = and_r(v1196, v1209);
																						v1211 = any(&v1210);
																						if v1211 {
																							v1215 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v1205.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																							v1217 = ceq_r(v1207, splat(2u32 as u32));
																							v1218 = bic_r(v1210, v1217);
																							v1220 = ceq_r(v1207, splat(3u32 as u32));
																							v1221 = bic_r(v1218, v1220);
																							v1223 = ceq_r(v1207, splat(6u32 as u32));
																							v1224 = bic_r(v1221, v1223);
																							v1229 = bsl_r(v1210, ceq_r(v1215, bsl_r(v1218, bsl_r(v1221, bsl_r(v1224, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1208);
																							v1232 = v1229;
																							break 'b254;
																						} else {
																							v1232 = v1208;
																							break 'b254;
																						}
																					}
																					v1233 = v1232;
																					v1234 = and_r(v1196, v1233);
																					v1235 = bsl_r(v1234, v1205, splat(4294967295u32 as u32));
																					v1172 = v1235;
																					break 'b229;
																				} else {
																					v1172 = splat(4294967295u32 as u32);
																					break 'b229;
																				}
																			} else {
																				v1172 = splat(4294967295u32 as u32);
																				break 'b229;
																			}
																		} else {
																			v1172 = splat(4294967295u32 as u32);
																			break 'b229;
																		}
																	}
																	'b240: {
																		v1174 = cne_r(v1172, splat(4294967295u32 as u32));
																		v1175 = and_r(v1080, v1174);
																		v1176 = bic_r(v1080, v1174);
																		v1177 = any(&v1175);
																		if v1177 {
																			v1238 = bsl_r(v1175, and_r(v1172, splat(255u32 as u32)), splat(255u32 as u32));
																			v1241 = v1238;
																			break 'b240;
																		} else {
																			v1241 = splat(255u32 as u32);
																			break 'b240;
																		}
																	}
																	v1246 = orr_r(ceq_r(and_r(v128, ceq_r(v923, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v821);
																	v1247 = and_r(v1176, v1246);
																	v1248 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
																	v1249 = bsl_r(v1247, v1248, splat(4294967295u32 as u32));
																	v1250 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
																	v1251 = bsl_r(v1247, v1250, v1241);
																	v1252 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
																	{ let v = add_r(v1252, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1247, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	(v1090, v1091) = (v1249, v1251);
																	break 'b216;
																} else {
																	(v1090, v1091) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b216;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v800)), R([vdupq_n_u32(0); 2]))), v1029, v1024);
															v1101 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v800, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1101, v1029, (lo::<2, 4>(v777)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v800, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1029, v779);
															v1114 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v800, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1116 = orr_r(v1025, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v834.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															sta_u32(v1114, v1029, orr_r(v1116, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v1026.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
															v1124 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v800, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1125 = ld64n((fp as u64).wrapping_add(13824) as u64);
															sta_u32(v1124, v1029, (lo::<2, 4>(v1125)));
															v1132 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v800, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1132, v1029, (lo::<2, 4>(v753)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v800, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1029, v1090);
															(v1256, v1257, v1258) = (v1029, 0u32, splat(0u32 as u32));
															'l220: loop {
																'b232: {
																	v1259 = any(&v1256);
																	if v1259 {
																		v1278 = clt_r(splat(v1257 as u32), v779);
																		v1279 = and_r(v1256, v1278);
																		v1280 = any(&v1279);
																		if v1280 {
																			'b243: {
																				v1283 = ld64n((fp as u64).wrapping_add(13824) as u64);
																				v1285 = ibf1719723a2f1e5e(cx, fp.wrapping_add(20480), v1279, a0, v103, v115, v1283, v753, splat64(((v1257 as i64)) as u64));
																				v1286 = cat_w(v1285, R([vdupq_n_u32(0); 2]));
																				v1287 = fla((fp as u64).wrapping_add(18432), 8);
																				v1288 = i100c14a9c2b1c6a8(cx, fp.wrapping_add(20480), v1279, a0, v103, v1286, v1287);
																				v1289 = add_r(v800, splat(8u32 as u32));
																				v1291 = add_r(v1289, splat(4u32.wrapping_mul(v1257) as u32));
																				v1295 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1291)), R([vdupq_n_u32(0); 2])));
																				sta_u32(v1295, v1279, splat(0u32 as u32));
																				v1298 = ceq_r(v1288, splat(1u32 as u32));
																				v1299 = and_r(v1279, v1298);
																				v1300 = any(&v1299);
																				if v1300 {
																					v1303 = ld64n((fp as u64).wrapping_add(18432) as u64);
																					v1304 = ic17a712a4daf8197(cx, fp.wrapping_add(20480), v1299, a1, a4, v1291, v1303);
																					v1305 = cne_r(v1304, splat(4294967295u32 as u32));
																					v1308 = and_r(v1305, cge_r(v1304, v800));
																					v1309 = and_r(v1299, v1308);
																					v1310 = bic_r(v1299, v1308);
																					v1311 = bsl_r(v1309, splat(3u32 as u32), v1288);
																					v1316 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1304, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
																					v1317 = lda_u32(v1316, v1309);
																					v1318 = bsl_r(v1309, v1317, splat(0u32 as u32));
																					v1319 = any(&v1310);
																					if v1319 {
																						v1362 = v1305;
																						v1363 = and_r(v1310, v1362);
																						v1364 = bic_r(v1310, v1362);
																						v1365 = bsl_r(v1363, splat(2u32 as u32), v1311);
																						v1366 = lda_u32(v1316, v1363);
																						v1367 = bsl_r(v1363, v1366, v1318);
																						v1368 = any(&v1364);
																						if v1368 {
																							'b255: {
																								v1372 = and_r(v128, cne_r(v923, splat(4294967295u32 as u32)));
																								v1375 = and_r(v1372, splat(if ((v1257 == 0u32)) { u32::MAX } else { 0 }));
																								v1376 = and_r(v1364, v1375);
																								v1377 = bic_r(v1364, v1375);
																								v1378 = any(&v1376);
																								if v1378 {
																									v1381 = bsl_r(v1376, splat(65535u32 as u32), v1367);
																									v1384 = v1381;
																									break 'b255;
																								} else {
																									v1384 = v1367;
																									break 'b255;
																								}
																							}
																							v1385 = any(&v1377);
																							if v1385 {
																								v1388 = ceq_r(v923, splat(4294967295u32 as u32));
																								v1389 = bic_r(v1377, v1388);
																								v1392 = orr_r(v1091, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(bsl_r(v1389, v923, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																								v1395 = bsl_r(v1377, orr_r(v1392, splat(v1257.wrapping_shl(16u32 as u32) as u32)), v1384);
																								(v1322, v1323) = (v1365, v1395);
																								break 'b243;
																							} else {
																								(v1322, v1323) = (v1365, v1384);
																								break 'b243;
																							}
																						} else {
																							(v1322, v1323) = (v1365, v1367);
																							break 'b243;
																						}
																					} else {
																						(v1322, v1323) = (v1311, v1318);
																						break 'b243;
																					}
																				} else {
																					(v1322, v1323) = (v1288, splat(0u32 as u32));
																					break 'b243;
																				}
																			}
																			v1324 = ceq_r(v1322, splat(2u32 as u32));
																			v1326 = orr_r(v1324, ceq_r(v1322, splat(4u32 as u32)));
																			v1329 = orr_r(v1326, ceq_r(v1322, splat(5u32 as u32)));
																			v1330 = and_r(v1279, v1329);
																			v1333 = bsl_r(v1330, orr_r(v1258, splat(1u32.wrapping_shl(v1257 as u32) as u32)), v1258);
																			sta_u32(v1295, v1279, v1322);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1291, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1279, v1323);
																			v1345 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1291, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1346 = ld64n((fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1345, v1279, (lo::<2, 4>(v1346)));
																			v1353 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1291, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1354 = ld64n((fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1353, v1279, (lo::<2, 4>(shr64(v1354, (32u64 as u32) % 64))));
																			v1359 = bic_r(v1279, v1023);
																			v1360 = any(&v1359);
																			if v1360 {
																				v1398 = v1257.wrapping_add(1u32);
																				(v1256, v1257, v1258) = (v1359, v1398, v1333);
																				continue 'l220;
																			} else {
																				v1261 = v1333;
																				break 'b232;
																			}
																		} else {
																			v1261 = v1258;
																			break 'b232;
																		}
																	} else {
																		v1261 = v1258;
																		break 'b232;
																	}
																}
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v800, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1029, v1261);
																v1271 = bsl_r(v1029, add_r(v800, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v779))), v800);
																v1273 = ne64(v765, v131);
																v1274 = and_r(v1029, v1273);
																v1275 = bsl_r(v1274, splat(if false { u32::MAX } else { 0 }), v495);
																(v808, v809, v810, v811, v812, v813) = (v1023, v1271, v1027, v1024, v1025, v1275);
																break 'b143;
															}
														} else {
															(v808, v809, v810, v811, v812, v813) = (v1023, v800, v1027, v1024, v1025, v495);
															break 'b143;
														}
													} else {
														(v808, v809, v810, v811, v812, v813) = (v845, v800, v846, v849, v494, v495);
														break 'b143;
													}
												}
											} else {
												(v808, v809, v810, v811, v812, v813) = (v799, v800, v801, v493, v494, v495);
												break 'b143;
											}
										}
										v814 = bic_r(v506, v808);
										v815 = any(&v814);
										if v815 {
											v1401 = v488.wrapping_add(1u32);
											(v487, v488, v489, v490, v491, v492, v493, v494, v495) = (v814, v1401, v531, v809, v808, v810, v811, v812, v813);
											continue 'l38;
										} else {
											(v498, v499, v500) = (v808, v809, v810);
											break 'b53;
										}
									} else {
										(v498, v499, v500) = (v491, v490, v492);
										break 'b53;
									}
								} else {
									(v498, v499, v500) = (v491, v490, v492);
									break 'b53;
								}
							}
							v501 = bic_r(v341, v498);
							v502 = any(&v501);
							if v502 {
								'b72: {
									v1404 = and_r(v501, v191);
									v1405 = any(&v1404);
									if v1405 {
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v499)), R([vdupq_n_u32(0); 2]))), v1404, splat(8u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1404, v175);
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1404, splat(0u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1404, splat(255u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1404, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1404, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1404, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1404, splat(0u32 as u32));
										v1455 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
										sta_u32(v205, v1404, v1455);
										v1457 = bsl_r(v1404, splat(0u32 as u32), v500);
										v1458 = orr_r(v498, v1404);
										(v1461, v1462) = (v1458, v1457);
										break 'b72;
									} else {
										(v1461, v1462) = (v498, v500);
										break 'b72;
									}
								}
								v1463 = bic_r(v501, v1461);
								v1464 = any(&v1463);
								if v1464 {
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v499)), R([vdupq_n_u32(0); 2]))), v1463, splat(6u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1463, v175);
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1463, v161);
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1463, splat(255u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1463, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1463, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1463, splat(4294967295u32 as u32));
									(v1509, v1510, v1511, v1512, v1513) = (v1463, 0u32, v1462, v1461, splat(0u32 as u32));
									'l81: loop {
										'b92: {
											v1514 = any(&v1509);
											if v1514 {
												v1523 = clt_r(splat(v1510 as u32), v161);
												v1524 = and_r(v1509, v1523);
												v1525 = any(&v1524);
												if v1525 {
													'b108: {
														v1529 = ibf1719723a2f1e5e(cx, fp.wrapping_add(20480), v1524, a0, v103, v115, splat64(v160 as u64), splat64(v160 as u64), splat64(((v1510 as i64)) as u64));
														v1531 = ceq_r(v1529, splat(4294967295u32 as u32));
														v1532 = and_r(v1524, v1531);
														v1533 = bsl_r(v1532, splat(8u32 as u32), v1511);
														v1534 = orr_r(v1512, v1532);
														v1535 = bic_r(v1524, v1534);
														v1536 = any(&v1535);
														if v1536 {
															'b113: {
																v1539 = cat_w(v1529, R([vdupq_n_u32(0); 2]));
																v1540 = fla((fp as u64).wrapping_add(13824), 8);
																v1541 = i100c14a9c2b1c6a8(cx, fp.wrapping_add(20480), v1535, a0, v103, v1539, v1540);
																v1542 = add_r(v499, splat(8u32 as u32));
																v1544 = add_r(v1542, splat(4u32.wrapping_mul(v1510) as u32));
																v1546 = ceq_r(v1541, splat(1u32 as u32));
																v1547 = and_r(v1535, v1546);
																v1548 = bic_r(v1535, v1546);
																v1549 = any(&v1547);
																if v1549 {
																	v1558 = ld64n((fp as u64).wrapping_add(13824) as u64);
																	v1559 = ic17a712a4daf8197(cx, fp.wrapping_add(20480), v1547, a1, a4, v499, v1558);
																	v1561 = ceq_r(v1559, splat(4294967295u32 as u32));
																	v1562 = and_r(v1547, v1561);
																	v1563 = bsl_r(v1562, splat(6u32 as u32), v1533);
																	v1564 = orr_r(v1534, v1562);
																	v1565 = bic_r(v1547, v1564);
																	v1566 = bsl_r(v1565, splat(2u32 as u32), v1541);
																	v1572 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1559, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1565);
																	v1573 = bsl_r(v1565, v1572, splat(0u32 as u32));
																	(v1576, v1577, v1578, v1579) = (v1566, v1563, v1564, v1573);
																	break 'b113;
																} else {
																	(v1576, v1577, v1578, v1579) = (v1541, v1533, v1534, splat(0u32 as u32));
																	break 'b113;
																}
															}
															v1581 = ceq_r(v1576, splat(6u32 as u32));
															v1582 = and_r(v1548, v1581);
															v1583 = bic_r(v1548, v1581);
															v1584 = bsl_r(v1582, splat(6u32 as u32), v1577);
															v1585 = orr_r(v1578, v1582);
															v1587 = ceq_r(v1576, splat(0u32 as u32));
															v1588 = and_r(v1583, v1587);
															v1589 = bsl_r(v1588, splat(8u32 as u32), v1584);
															v1590 = orr_r(v1585, v1588);
															v1591 = bic_r(v1535, v1590);
															v1592 = any(&v1591);
															if v1592 {
																v1596 = bsl_r(v1591, orr_r(v1513, splat(1u32.wrapping_shl(v1510 as u32) as u32)), v1513);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1544)), R([vdupq_n_u32(0); 2]))), v1591, v1576);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1544, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1591, v1579);
																v1612 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1544, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1613 = ld64n((fp as u64).wrapping_add(13824) as u64);
																sta_u32(v1612, v1591, (lo::<2, 4>(v1613)));
																v1620 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1544, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1621 = ld64n((fp as u64).wrapping_add(13824) as u64);
																sta_u32(v1620, v1591, (lo::<2, 4>(shr64(v1621, (32u64 as u32) % 64))));
																(v1552, v1553, v1554) = (v1590, v1589, v1596);
																break 'b108;
															} else {
																(v1552, v1553, v1554) = (v1590, v1589, v1513);
																break 'b108;
															}
														} else {
															(v1552, v1553, v1554) = (v1534, v1533, v1513);
															break 'b108;
														}
													}
													v1555 = bic_r(v1524, v1552);
													v1556 = any(&v1555);
													if v1556 {
														v1628 = v1510.wrapping_add(1u32);
														(v1509, v1510, v1511, v1512, v1513) = (v1555, v1628, v1553, v1552, v1554);
														continue 'l81;
													} else {
														(v1516, v1517, v1518) = (v1552, v1554, v1553);
														break 'b92;
													}
												} else {
													(v1516, v1517, v1518) = (v1512, v1513, v1511);
													break 'b92;
												}
											} else {
												(v1516, v1517, v1518) = (v1512, v1513, v1511);
												break 'b92;
											}
										}
										v1519 = bic_r(v1463, v1516);
										v1520 = any(&v1519);
										if v1520 {
											sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v499, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1519, v1517);
											v1637 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
											sta_u32(v205, v1519, v1637);
											v1639 = bsl_r(v1519, splat(0u32 as u32), v1518);
											v82 = v1639;
											break 'b5;
										} else {
											v82 = v1518;
											break 'b5;
										}
									}
								} else {
									v82 = v1462;
									break 'b5;
								}
							} else {
								v82 = v500;
								break 'b5;
							}
						}
					} else {
						v82 = v339;
						break 'b5;
					}
				}
			} else {
				v82 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v80 = i00935d87d870a715(cx, fp.wrapping_add(0), v24, v57, v61, a2, a3, a4, v66, a6, a7);
			v82 = v80;
			break 'b5;
		}
	}
	return v82;
}

