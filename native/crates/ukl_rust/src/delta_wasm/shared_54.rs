//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `probe_cmp`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib5124dbd27946201(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v12: i32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v35: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v49: R<4>;
	let mut v55: R<4>;
	let mut v56: u32;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v72: R<2>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v12 = 0i32;
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			(v31, v32, v33, v34) = (v1, splat(0u32 as u32), splat(v12 as u32), v6);
			'l3: loop {
				'b9: {
					v35 = any(&v31);
					if v35 {
						v43 = clt_r(v32, a3);
						v44 = and_r(v31, v43);
						v45 = any(&v44);
						if v45 {
							v49 = lda_u64(add64(a0, splat64(280u64 as u64)), v44);
							v55 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v44, a1, a2, and_r((lo::<2, 4>(shrv64(v49, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v32), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)));
							v56 = (words2(v32)[first(&v44) & 7] as u32);
							v57 = ie36e8aeeb41f4752(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v44, a0, v56);
							v59 = ne64(v55, v57);
							v60 = and_r(v44, v59);
							v62 = lt64s(v55, v57);
							v63 = bic_r(v60, v62);
							v65 = bsl_r(v60, bsl_r(v63, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v33);
							v66 = orr_r(v34, v60);
							v67 = bic_r(v44, v66);
							v68 = any(&v67);
							if v68 {
								v72 = bsl_r(v67, add_r(v32, splat(1u32 as u32)), v32);
								(v31, v32, v33, v34) = (v67, v72, v65, v66);
								continue 'l3;
							} else {
								(v37, v38) = (v66, v65);
								break 'b9;
							}
						} else {
							(v37, v38) = (v34, v33);
							break 'b9;
						}
					} else {
						(v37, v38) = (v34, v33);
						break 'b9;
					}
				}
				v39 = bic_r(v1, v37);
				v40 = bsl_r(v39, splat((0i64 as i32) as u32), v38);
				v29 = v40;
				break 'b4;
			}
		} else {
			v27 = i03a606a2d6afed4a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, a2, a3);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `wave_retract_scan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib54cefd6c24463a1(cx: Cx) {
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
	i5876ac15c4c5cc6e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_sort_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib573dae593b2d95c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v62, v65, true);
			v110 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v113 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20180), 216);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v124);
			v126 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
			v127 = fla((cx.fp as u64).wrapping_add(33808), 64);
			v128 = ld_u32(((cx.fp as u64).wrapping_add(33808)) as *const u8, iota(0), 64);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v130 = i8f9c22f653edc3b3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v107, v129, v76);
			sta_u32(add64(v126, cat_w(add_r(v128, mul_r(splat(4u32 as u32), v130)), R([vdupq_n_u32(0); 2]))), v95, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `xt_full`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib57a2958ea0d8143(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: u64, a6: u32, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: R<2>) {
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
	{ let i = words2(iota(0)); stj_u32(v0, splat(a6 as u32), |j| (((cx.fp as u64).wrapping_add(10248)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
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

/// `merge_place_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib5a6e604d5a25e9f(cx: Cx) {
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
	i6cbd217f7c2b14e6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `member_kills_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib5c2441d277f905c(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v15 = v14;
			v16 = and_r(v1, v15);
			v17 = bic_r(v1, v15);
			v19 = lda_u32(add64(a0, splat64(48u64 as u64)), v16);
			v21 = lda_u32(add64(a0, splat64(44u64 as u64)), v16);
			v22 = sub_r(v19, v21);
			v23 = any(&v17);
			if v23 {
				v29 = add64(a0, splat64(16u64 as u64));
				v30 = lda_u64(v29, v17);
				v31 = i5df56efb806d8142(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v17, v30);
				v32 = lda_u64(v29, v17);
				v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v17);
				v36 = bsl_r(v17, sub_r(v31, v34), v22);
				v27 = v36;
				break 'b5;
			} else {
				v27 = v22;
				break 'b5;
			}
		} else {
			v25 = id46694a8b605cd65(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `src_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib5c6e8034d2831aa(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: R<4>;
	let mut v30: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = i148d04fcd96da425(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, v9, a1, a2);
			v30 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = fla((cx.fp as u64).wrapping_add(7936), 80);
				v17 = fla((cx.fp as u64).wrapping_add(7424), 4);
				v18 = fla((cx.fp as u64).wrapping_add(7680), 1);
				v19 = fla((cx.fp as u64).wrapping_add(10496), 80);
				icc777ae81c38bc3e(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, splat64(a0 as u64), a1, v17, v18);
				v21 = fla((cx.fp as u64).wrapping_add(30208), 80);
				cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(30208), &v1, 80);
				cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(10496), &v1, 80);
				v24 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v25 = v24;
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v32 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7424)) as *const u32).add(4 * r))));
					v33 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v26, a0, v11, v32);
					v34 = fla((cx.fp as u64).wrapping_add(20224), 80);
					i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v26, a0, v33);
					v36 = fla((cx.fp as u64).wrapping_add(32256), 80);
					cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(32256), &v26, 80);
					v38 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v26, v34, v32, splat(a2 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v42 = any(&v27);
			if v42 {
				v44 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7424)) as *const u32).add(4 * r))));
				v45 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v27, v16, v44, splat(a2 as u32));
				v46 = bsl_w(v27, v45, v41);
				v30 = v46;
				break 'b3;
			} else {
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `wv_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib5dd7cde7d0d3bdd(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: i32, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v44: u32;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v66: u32;
	let mut v57: u32;
	let mut v64: u32;
	let mut v80: R<2>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v66 = 0u32;
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v64 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v57.wrapping_mul(a1).wrapping_add(v27))) as u64))) as u64)) as *const u32).read_unaligned();
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, splat(v66 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v44 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v37.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
	{ let i = words2(v34); stj_u32(v2, splat((((((v44 as i32)).wrapping_mul(a4)) as u32)) as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words2(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `wave_join_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib61c36735d108bed(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_sort_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib62315c0a38f688d(cx: Cx) {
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
	ibc488832160bcfc0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `change_rows_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib66c219df353e8d3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `own_live`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib6b407559973e174(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u64, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v23: R<2>;
	let mut v28: R<4>;
	let mut v26: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	'b5: {
		v3 = k;
		v12 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v13 = i673a3d33c0c251ae(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 2]));
		v16 = and_r(v3, v15);
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				if ((v12 == 4294967295u32)) {
					v28 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v26 = i2fc2862418b0198b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v17, a3, a4, v12);
					v28 = v26;
					break 'b6;
				}
			}
			(v30, v31, v32, v33) = (v17, splat(a1 as u32), splat(if false { u32::MAX } else { 0 }), v16);
			'l7: loop {
				'b12: {
					v34 = any(&v30);
					if v34 {
						v40 = cne_r(v31, splat(a2 as u32));
						v41 = and_r(v30, v40);
						v42 = any(&v41);
						if v42 {
							v45 = fla((cx.fp as u64).wrapping_add(9472), 80);
							v46 = fla((cx.fp as u64).wrapping_add(12032), 80);
							i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v41, a0, v31);
							v48 = fla((cx.fp as u64).wrapping_add(24064), 80);
							cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v41, 80);
							cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v41, 80);
							v51 = i60d365cd1f4104c2(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v41, v45, splat64(a3 as u64), v28, a4);
							v52 = v51;
							v53 = and_r(v41, v52);
							v54 = bsl_r(v53, splat(if false { u32::MAX } else { 0 }), v32);
							v55 = orr_r(v33, v53);
							v56 = bic_r(v41, v55);
							v57 = fla((cx.fp as u64).wrapping_add(9524), 80);
							v58 = ld_u32(((cx.fp as u64).wrapping_add(9524)) as *const u8, iota(0), 80);
							v59 = bsl_r(v56, v58, v31);
							(v30, v31, v32, v33) = (v56, v59, v54, v55);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v36 = bic_r(v17, v33);
				v37 = bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v32);
				v23 = v37;
				break 'b5;
			}
		} else {
			v23 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v23;
}

/// `semi_change_semi_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib6dedca52f0b8bc0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v118: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v122 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v123 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v122);
			v125 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v126 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v125);
			v128 = (((v66.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v129 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v128);
			i6afa315a120b73cc(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v69, true, v123, v126, v129, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `po_joins`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib6ef4b873c1521b7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	'b5: {
		v3 = k;
		v7 = (l64(a0)[first(&v3) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v3, v9);
		v11 = (l64(a1)[first(&v3) & 7] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = orr_r(v10, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i43b229b72c6dd82a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v3, a0, a1, a2);
				v19 = lda_u64(a1, v3);
				v21 = lda_u32(add64(v19, splat64(424u64 as u64)), v3);
				v23 = ne64(v18, cat_w(v21, R([vdupq_n_u32(0); 2])));
				v24 = v23;
				v25 = and_r(v3, v24);
				v26 = any(&v25);
				if v26 {
					v32 = lda_u64(a1, v25);
					v34 = lda_u32(add64(v32, splat64(420u64 as u64)), v25);
					v37 = bsl_r(v25, ne64(v18, cat_w(v34, R([vdupq_n_u32(0); 2]))), v23);
					v40 = v37;
					break 'b6;
				} else {
					v40 = v23;
					break 'b6;
				}
			}
			v41 = v40;
			v42 = and_r(v3, v41);
			v43 = any(&v42);
			if v43 {
				v45 = lda_u64(a1, v42);
				v47 = lda_u32(add64(v45, splat64(428u64 as u64)), v42);
				v50 = bsl_r(v42, ne64(v18, cat_w(v47, R([vdupq_n_u32(0); 2]))), v40);
				v30 = v50;
				break 'b5;
			} else {
				v30 = v40;
				break 'b5;
			}
		} else {
			v28 = idd6a34ca544da07a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v7, v11, a2);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `src_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib6f8c7b81561569d(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: i64;
	let mut v30: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = i8803d78fb8fd4cba(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, v9, a1, a2);
			v30 = splat64(v14 as u64);
			break 'b3;
		} else {
			'b6: {
				v16 = fla((cx.fp as u64).wrapping_add(7936), 80);
				v17 = fla((cx.fp as u64).wrapping_add(7424), 4);
				v18 = fla((cx.fp as u64).wrapping_add(7680), 1);
				v19 = fla((cx.fp as u64).wrapping_add(10496), 80);
				icc777ae81c38bc3e(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, splat64(a0 as u64), splat(a1 as u32), v17, v18);
				v21 = fla((cx.fp as u64).wrapping_add(30208), 80);
				cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(30208), &v1, 80);
				cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(10496), &v1, 80);
				v24 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v25 = v24;
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v32 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7424)) as *const u32).add(4 * r))));
					v33 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v26, a0, v11, v32);
					v34 = fla((cx.fp as u64).wrapping_add(20224), 80);
					i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v26, a0, v33);
					v36 = fla((cx.fp as u64).wrapping_add(32256), 80);
					cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(32256), &v26, 80);
					v38 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v26, v34, v32, splat(a2 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v42 = any(&v27);
			if v42 {
				v44 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7424)) as *const u32).add(4 * r))));
				v45 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v27, v16, v44, splat(a2 as u32));
				v46 = bsl_w(v27, v45, v41);
				v30 = v46;
				break 'b3;
			} else {
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `state_live`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib70d983309965724(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	'b3: {
		v0 = k;
		v5 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = i11b09a229a74b591(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), splat(a1 as u32), v5, v11, a2);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `delta_refer`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib74764584c787d04(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<2>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v41: bool;
	let mut v61: u32;
	let mut v43: u32;
	let mut v46: u64;
	let mut v47: u32;
	let mut v51: u64;
	let mut v56: u32;
	let mut v58: u32;
	'b4: {
		v4 = k;
		(((a0.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(809911634u32);
		if ((0u32 < a2)) {
			(v20, v21) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v22 = 2u32.wrapping_mul(v20);
					v25 = a1.wrapping_add((((v22 as u64)).wrapping_mul(4u64)));
					v26 = (((v25 as u64)) as *const u32).read_unaligned();
					if ((v26 == 4294967295u32)) {
						v34 = v21;
						break 'b9;
					} else {
						if ((v21 >= 30u32)) {
							v34 = v21;
							break 'b9;
						} else {
							v41 = any(&v4);
							if v41 {
								v43 = 8u32.wrapping_mul(v21);
								v46 = a0.wrapping_add(((72u32.wrapping_add(v43) as u64)));
								v47 = (((v25 as u64)) as *const u32).read_unaligned();
								(((v46 as u64)) as *mut u32).write_unaligned(v47);
								v51 = a0.wrapping_add(((76u32.wrapping_add(v43) as u64)));
								v56 = (((a1.wrapping_add((((v22.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								(((v51 as u64)) as *mut u32).write_unaligned(v56);
								v58 = v21.wrapping_add(1u32);
								v34 = v58;
								break 'b9;
							} else {
								v34 = v21;
								break 'b9;
							}
						}
					}
				}
				v35 = any(&v4);
				if v35 {
					v61 = v20.wrapping_add(1u32);
					if v35 {
						if ((v61 < a2)) {
							(v20, v21) = (v61, v34);
							continue 'l3;
						} else {
							v29 = v34;
							break 'b4;
						}
					} else {
						v29 = v34;
						break 'b4;
					}
				} else {
					v29 = v34;
					break 'b4;
				}
			}
		} else {
			v29 = 0u32;
			break 'b4;
		}
	}
	v30 = any(&v4);
	if v30 {
		(((a0.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v29);
		return ;
	} else {
		return ;
	}
}

/// `merge_encplan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib78a879868f517bd(cx: Cx) {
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
	ibccb0321806cbe9b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_group_emit`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib792d96ab4cc6e45(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32, a5: u64) -> R<2> {
	let mut v9: R<2>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v46: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: u32;
	let mut v48: bool;
	let mut v52: u64;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v73: u64;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v84: u32;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v99: R<4>;
	let mut v100: u64;
	let mut v103: R<2>;
	let mut v122: u64;
	let mut v126: R<2>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v108: R<2>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v140: R<2>;
	let mut v151: bool;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v169: R<2>;
	let mut v160: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v164: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v185: u32;
	let mut v194: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v205: u32;
	let mut v337: u64;
	let mut v338: u32;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v340: bool;
	let mut v203: u32;
	let mut v206: bool;
	let mut v345: bool;
	let mut v528: u64;
	let mut v532: u64;
	let mut v530: u64;
	let mut v210: u64;
	let mut v218: u32;
	let mut v219: u32;
	let mut v233: u32;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v347: R<2>;
	let mut v220: u64;
	let mut v223: u64;
	let mut v225: i64;
	let mut v227: i64;
	let mut v228: i64;
	let mut v231: u64;
	let mut v356: u64;
	let mut v359: R<4>;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v366: R<4>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v373: R<2>;
	let mut v348: u32;
	let mut v536: u32;
	let mut v241: u32;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v383: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v237: u32;
	let mut v238: u64;
	let mut v243: i64;
	let mut v244: u64;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v541: bool;
	let mut v239: u32;
	let mut v263: u32;
	let mut v297: R<2>;
	let mut v388: R<2>;
	let mut v390: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v543: R<2>;
	let mut v251: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v265: u32;
	let mut v300: R<2>;
	let mut v334: R<2>;
	let mut v393: u64;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v561: R<2>;
	let mut v544: u32;
	let mut v261: u32;
	let mut v280: u32;
	let mut v302: R<2>;
	let mut v303: u32;
	let mut v396: u32;
	let mut v397: u64;
	let mut v400: u32;
	let mut v565: R<2>;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v272: u64;
	let mut v304: u64;
	let mut v307: u64;
	let mut v309: i64;
	let mut v311: i64;
	let mut v312: i64;
	let mut v316: R<2>;
	let mut v318: i64;
	let mut v320: R<2>;
	let mut v398: u32;
	let mut v401: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: bool;
	let mut v326: u32;
	let mut v406: u64;
	let mut v414: u32;
	let mut v415: R<2>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: u64;
	let mut v423: R<4>;
	let mut v424: R<4>;
	let mut v425: R<4>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<4>;
	let mut v431: R<4>;
	let mut v433: R<2>;
	let mut v434: R<4>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: bool;
	let mut v585: i64;
	let mut v587: i64;
	let mut v588: i64;
	let mut v592: R<2>;
	let mut v581: u64;
	let mut v442: R<4>;
	let mut v443: R<4>;
	let mut v453: R<2>;
	let mut v454: R<4>;
	let mut v455: R<2>;
	let mut v446: R<2>;
	let mut v595: u32;
	let mut v596: u64;
	let mut v599: u32;
	let mut v456: bool;
	let mut v447: R<2>;
	let mut v448: R<4>;
	let mut v597: u32;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v458: R<2>;
	let mut v500: R<2>;
	let mut v603: u64;
	let mut v612: i64;
	let mut v614: i64;
	let mut v615: i64;
	let mut v618: u64;
	let mut v622: u32;
	let mut v469: R<2>;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v476: R<2>;
	let mut v477: R<4>;
	let mut v478: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: bool;
	let mut v628: u32;
	let mut v629: u64;
	let mut v625: u32;
	let mut v626: R<2>;
	let mut v473: R<4>;
	let mut v479: bool;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<4>;
	let mut v510: R<2>;
	let mut v511: R<4>;
	let mut v513: R<2>;
	let mut v630: u32;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: bool;
	let mut v481: R<2>;
	let mut v516: R<4>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v634: u64;
	let mut v491: R<2>;
	let mut v482: R<2>;
	let mut v520: u32;
	let mut v495: R<4>;
	'b4: {
		v9 = k;
		v24 = 0u64;
		v25 = 0u32;
		v36 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (v36 as u32);
		v38 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((v38 >= 128u64)) {
			(v41, v42) = (1u32, v38);
			'l3: loop {
				v43 = v41.wrapping_add(1u32);
				v44 = any(&v9);
				if v44 {
					v52 = v42.wrapping_shr(7u64 as u32);
					if v44 {
						if ((v52 >= 128u64)) {
							(v41, v42) = (v43, v52);
							continue 'l3;
						} else {
							v46 = v43;
							break 'b4;
						}
					} else {
						v46 = v43;
						break 'b4;
					}
				} else {
					v46 = v43;
					break 'b4;
				}
			}
		} else {
			v46 = 1u32;
			break 'b4;
		}
	}
	'b11: {
		v47 = 2u32.wrapping_add(v46);
		v48 = (a1 != 0u64);
		if v48 {
			v60 = ceq_r(a3, splat(0u32 as u32));
			v63 = v60;
			break 'b11;
		} else {
			v63 = splat(if v48 { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	'b16: {
		v64 = v63;
		v65 = and_r(v9, v64);
		v66 = any(&v65);
		if v66 {
			(((a1.wrapping_add(((a2 as u64))) as u64)) as *mut u8).write_unaligned(1u8);
			v73 = a1.wrapping_add(((a2.wrapping_add(1u32) as u64)));
			(((v73 as u64)) as *mut u8).write_unaligned(((v37 as u8)));
			v76 = a2.wrapping_add(2u32);
			v77 = (((a0 as u64)) as *const u64).read_unaligned();
			v78 = i889b890bc7a0403a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v65, a1, v76, v77);
			break 'b16;
		} else {
			break 'b16;
		}
	}
	'b20: {
		if v48 {
			(v86, v87) = (v9, a3);
			'l19: loop {
				v88 = any(&v86);
				if v88 {
					v91 = clt_r(v87, splat(256u32 as u32));
					v92 = and_r(v86, v91);
					v93 = any(&v92);
					if v93 {
						v96 = a2.wrapping_add(v47);
						v97 = add_r(splat(v96 as u32), v87);
						v99 = add64(splat64(a1 as u64), cat_w(v97, R([vdupq_n_u32(0); 2])));
						v100 = a0.wrapping_add(80u64);
						v103 = ld_u8((0u64.wrapping_add((v100 as u64))) as *const u8, ix_on(v92, v87), 1);
						{ let i = words2(v97); stj_u8(v92, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v93 {
							v108 = bsl_r(v92, add_r(v87, splat(a4 as u32)), v87);
							(v86, v87) = (v92, v108);
							continue 'l19;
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
	}
	v84 = v47.wrapping_add(256u32);
	(v111, v112) = (0u32, splat(v84 as u32));
	'l23: loop {
		'b30: {
			v113 = add_r(splat(v111 as u32), a3);
			v114 = clt_r(v113, splat(256u32 as u32));
			v115 = v114;
			v116 = and_r(v9, v115);
			v117 = bic_r(v9, v115);
			v118 = any(&v116);
			if v118 {
				v122 = a0.wrapping_add(336u64);
				v126 = ld_u32((0u64.wrapping_add((v122 as u64))) as *const u8, ix_on(v116, v113), 4);
				v127 = sx64(v126);
				v128 = shl64(v127, ((1i64 as i64) as u32) % 64);
				v131 = eor_r(v128, sar64(v127, ((63i64 as i64) as u32) % 64));
				v134 = v131;
				break 'b30;
			} else {
				v134 = splat64(v24 as u64);
				break 'b30;
			}
		}
		'b34: {
			v135 = bsl_w(v117, splat64(0u64 as u64), v134);
			v136 = fla((cx.fp as u64).wrapping_add(2816), 8);
			if v118 {
				(v148, v149, v150) = (v116, v135, splat(1u32 as u32));
				'l33: loop {
					v151 = any(&v148);
					if v151 {
						v154 = ge64(v149, splat64(128u64 as u64));
						v155 = and_r(v148, v154);
						v156 = any(&v155);
						if v156 {
							v160 = bsl_r(v155, add_r(v150, splat(1u32 as u32)), v150);
							if v156 {
								v164 = bsl_w(v155, shr64(v149, (7u64 as u32) % 64), v149);
								(v148, v149, v150) = (v155, v164, v160);
								continue 'l33;
							} else {
								v140 = v160;
								break 'b34;
							}
						} else {
							v140 = v150;
							break 'b34;
						}
					} else {
						v140 = v150;
						break 'b34;
					}
				}
			} else {
				v140 = splat(v25 as u32);
				break 'b34;
			}
		}
		'b41: {
			v141 = bsl_r(v117, splat(0u32 as u32), v140);
			v142 = fla((cx.fp as u64).wrapping_add(3072), 8);
			i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v141, a3, a4, a5);
			v144 = fla((cx.fp as u64).wrapping_add(7680), 8);
			cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(7680), &v9, 8);
			cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(3072), &v9, 8);
			if v48 {
				v169 = v114;
				break 'b41;
			} else {
				v169 = splat(if v48 { u32::MAX } else { 0 });
				break 'b41;
			}
		}
		'b46: {
			v170 = v169;
			v171 = and_r(v9, v170);
			v172 = any(&v171);
			if v172 {
				v174 = add_r(splat(a2 as u32), v112);
				v175 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				v177 = idb674370dd17b410(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v171, a1, add_r(v174, v175), v135);
				break 'b46;
			} else {
				break 'b46;
			}
		}
		'b51: {
			v180 = fla((cx.fp as u64).wrapping_add(2820), 8);
			v181 = ld_u32(((cx.fp as u64).wrapping_add(2820)) as *const u8, iota(0), 8);
			v182 = add_r(v112, v181);
			v183 = any(&v9);
			if v183 {
				v185 = v111.wrapping_add(a4);
				if v183 {
					if ((v185 < 256u32)) {
						(v111, v112) = (v185, v182);
						continue 'l23;
					} else {
						break 'b51;
					}
				} else {
					break 'b51;
				}
			} else {
				break 'b51;
			}
		}
		'b126: {
			if ((v37 == 0u32)) {
				'b61: {
					v194 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					v195 = (v194 as u32);
					v196 = (v195 as u64);
					if ((v196 >= 128u64)) {
						(v201, v202) = (1u32, v196);
						'l60: loop {
							v203 = v201.wrapping_add(1u32);
							if v183 {
								v210 = v202.wrapping_shr(7u64 as u32);
								if v183 {
									if ((v210 >= 128u64)) {
										(v201, v202) = (v203, v210);
										continue 'l60;
									} else {
										v205 = v203;
										break 'b61;
									}
								} else {
									v205 = v203;
									break 'b61;
								}
							} else {
								v205 = v203;
								break 'b61;
							}
						}
					} else {
						v205 = 1u32;
						break 'b61;
					}
				}
				'b75: {
					v206 = (0u32 < v195);
					if v206 {
						(v218, v219) = (0u32, v205);
						'l74: loop {
							'b94: {
								v220 = a0.wrapping_add(1360u64);
								v223 = v220.wrapping_add((((v218 as u64)).wrapping_mul(16u64)));
								v225 = (((v223.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v227 = (((v225 as u64)) as i64);
								v228 = v227.wrapping_shl((1i64 as i64) as u32);
								v231 = (((v228 ^ v227.wrapping_shr((63i64 as i64) as u32))) as u64);
								if v183 {
									if ((v231 >= 128u64)) {
										(v237, v238) = (1u32, v231);
										'l98: loop {
											v239 = v237.wrapping_add(1u32);
											if v183 {
												v251 = v238.wrapping_shr(7u64 as u32);
												if v183 {
													if ((v251 >= 128u64)) {
														(v237, v238) = (v239, v251);
														continue 'l98;
													} else {
														v241 = v239;
														break 'b94;
													}
												} else {
													v241 = v239;
													break 'b94;
												}
											} else {
												v241 = v239;
												break 'b94;
											}
										}
									} else {
										v241 = 1u32;
										break 'b94;
									}
								} else {
									v241 = 1u32;
									break 'b94;
								}
							}
							'b111: {
								v243 = (((v223.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								v244 = (v243 as u64);
								if v183 {
									if ((v244 >= 128u64)) {
										(v259, v260) = (1u32, v244);
										'l121: loop {
											v261 = v259.wrapping_add(1u32);
											if v183 {
												v272 = v260.wrapping_shr(7u64 as u32);
												if v183 {
													if ((v272 >= 128u64)) {
														(v259, v260) = (v261, v272);
														continue 'l121;
													} else {
														v263 = v261;
														break 'b111;
													}
												} else {
													v263 = v261;
													break 'b111;
												}
											} else {
												v263 = v261;
												break 'b111;
											}
										}
									} else {
										v263 = 1u32;
										break 'b111;
									}
								} else {
									v263 = 1u32;
									break 'b111;
								}
							}
							v265 = v219.wrapping_add(v241.wrapping_add(v263));
							if v183 {
								v280 = v218.wrapping_add(1u32);
								if v183 {
									if ((v280 < v195)) {
										(v218, v219) = (v280, v265);
										continue 'l74;
									} else {
										v233 = v265;
										break 'b75;
									}
								} else {
									v233 = v265;
									break 'b75;
								}
							} else {
								v233 = v265;
								break 'b75;
							}
						}
					} else {
						v233 = v205;
						break 'b75;
					}
				}
				'b95: {
					if v48 {
						v288 = ceq_r(a3, splat(0u32 as u32));
						v291 = v288;
						break 'b95;
					} else {
						v291 = splat(if v48 { u32::MAX } else { 0 });
						break 'b95;
					}
				}
				'b114: {
					v292 = v291;
					v293 = and_r(v9, v292);
					v294 = any(&v293);
					if v294 {
						v297 = ifa53989b21418ac2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v293, a1, add_r(splat(a2 as u32), v182), v196);
						if v294 {
							if v206 {
								(v302, v303) = (v297, 0u32);
								'l139: loop {
									v304 = a0.wrapping_add(1360u64);
									v307 = v304.wrapping_add((((v303 as u64)).wrapping_mul(16u64)));
									v309 = (((v307.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v311 = (((v309 as u64)) as i64);
									v312 = v311.wrapping_shl((1i64 as i64) as u32);
									v316 = ifa53989b21418ac2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v293, a1, v302, ((((v312 ^ v311.wrapping_shr((63i64 as i64) as u32))) as u64)));
									v318 = (((v307.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v320 = ifa53989b21418ac2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v293, a1, v316, ((v318 as u64)));
									if v294 {
										v326 = v303.wrapping_add(1u32);
										if v294 {
											if ((v326 < v195)) {
												(v302, v303) = (v320, v326);
												continue 'l139;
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
						} else {
							break 'b114;
						}
					} else {
						break 'b114;
					}
				}
				v300 = add_r(v182, splat(v233 as u32));
				v334 = v300;
				break 'b126;
			} else {
				if ((v37 == 2u32)) {
					v337 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
					v338 = (v337 as u32);
					(v342, v343, v344) = (v9, a3, splat(0u32 as u32));
					'l62: loop {
						'b78: {
							v345 = any(&v342);
							if v345 {
								v351 = clt_r(v343, splat(v338 as u32));
								v352 = and_r(v342, v351);
								v353 = any(&v352);
								if v353 {
									v356 = a0.wrapping_add(18768u64);
									v359 = add64(splat64(v356 as u64), mul64(cat_w(v343, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
									v361 = ld_u64((0u64.wrapping_add((v356 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v352, v343), 16);
									v362 = ne64(v361, splat64((-1i64 as i64) as u64));
									v363 = v362;
									v364 = and_r(v352, v363);
									v366 = ld_u64(base_on(&v364, 0u64.wrapping_add((v356 as u64)).wrapping_add(8u64)), ix_on(v364, v343), 16);
									v369 = and_r(v362, lt64s(splat64((0i64 as i64) as u64), v366));
									v370 = bic_r(v352, v369);
									v373 = bsl_r(v352, add_r(v344, bsl_r(v370, splat(0u32 as u32), splat(1u32 as u32))), v344);
									if v353 {
										v377 = bsl_r(v352, add_r(v343, splat(a4 as u32)), v343);
										(v342, v343, v344) = (v352, v377, v373);
										continue 'l62;
									} else {
										v347 = v373;
										break 'b78;
									}
								} else {
									v347 = v344;
									break 'b78;
								}
							} else {
								v347 = v344;
								break 'b78;
							}
						}
						'b96: {
							v348 = if08e4cb8928bc00b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v347, a3, a4, a5);
							if v48 {
								v380 = ceq_r(a3, splat(0u32 as u32));
								v383 = v380;
								break 'b96;
							} else {
								v383 = splat(if v48 { u32::MAX } else { 0 });
								break 'b96;
							}
						}
						'b115: {
							v384 = v383;
							v385 = and_r(v9, v384);
							v386 = any(&v385);
							if v386 {
								v388 = add_r(splat(a2 as u32), v182);
								v390 = ifa53989b21418ac2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v385, a1, v388, ((v348 as u64)));
								break 'b115;
							} else {
								break 'b115;
							}
						}
						'b141: {
							v393 = (v348 as u64);
							if ((v393 >= 128u64)) {
								(v396, v397) = (1u32, v393);
								'l140: loop {
									v398 = v396.wrapping_add(1u32);
									if v183 {
										v406 = v397.wrapping_shr(7u64 as u32);
										if v183 {
											if ((v406 >= 128u64)) {
												(v396, v397) = (v398, v406);
												continue 'l140;
											} else {
												v400 = v398;
												break 'b141;
											}
										} else {
											v400 = v398;
											break 'b141;
										}
									} else {
										v400 = v398;
										break 'b141;
									}
								}
							} else {
								v400 = 1u32;
								break 'b141;
							}
						}
						v401 = add_r(v182, splat(v400 as u32));
						if ((0u32 < v338)) {
							(v414, v415) = (0u32, v401);
							'l161: loop {
								'b174: {
									v416 = add_r(splat(v414 as u32), a3);
									v417 = clt_r(v416, splat(v338 as u32));
									v418 = v417;
									v419 = and_r(v9, v418);
									v420 = a0.wrapping_add(18768u64);
									v423 = add64(splat64(v420 as u64), mul64(cat_w(v416, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
									v424 = add64(v423, splat64(0u64 as u64));
									v425 = ld_u64(base_on(&v419, 0u64.wrapping_add((v420 as u64)).wrapping_add(0u64)), ix_on(v419, v416), 16);
									v427 = and_r(v417, ne64(v425, splat64((-1i64 as i64) as u64)));
									v428 = v427;
									v429 = and_r(v9, v428);
									v430 = add64(v423, splat64(8u64 as u64));
									v431 = ld_u64(base_on(&v429, 0u64.wrapping_add((v420 as u64)).wrapping_add(8u64)), ix_on(v429, v416), 16);
									v433 = and_r(v427, lt64s(splat64((0i64 as i64) as u64), v431));
									v434 = fla((cx.fp as u64).wrapping_add(3328), 8);
									v435 = v433;
									v436 = and_r(v9, v435);
									v437 = bic_r(v9, v435);
									v438 = any(&v436);
									if v438 {
										v442 = ld_u64((0u64.wrapping_add((v420 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v436, v416), 16);
										v443 = v442;
										(v453, v454, v455) = (v436, v443, splat(1u32 as u32));
										'l173: loop {
											'b187: {
												v456 = any(&v453);
												if v456 {
													v463 = ge64(v454, splat64(128u64 as u64));
													v464 = and_r(v453, v463);
													v465 = any(&v464);
													if v465 {
														v469 = bsl_r(v464, add_r(v455, splat(1u32 as u32)), v455);
														if v465 {
															v473 = bsl_w(v464, shr64(v454, (7u64 as u32) % 64), v454);
															(v453, v454, v455) = (v464, v473, v469);
															continue 'l173;
														} else {
															v458 = v469;
															break 'b187;
														}
													} else {
														v458 = v455;
														break 'b187;
													}
												} else {
													v458 = v455;
													break 'b187;
												}
											}
											v459 = ld_u64((0u64.wrapping_add((v420 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v436, v416), 16);
											v460 = v459;
											(v476, v477, v478) = (v436, v460, splat(1u32 as u32));
											'l196: loop {
												'b209: {
													v479 = any(&v476);
													if v479 {
														v485 = ge64(v477, splat64(128u64 as u64));
														v486 = and_r(v476, v485);
														v487 = any(&v486);
														if v487 {
															v491 = bsl_r(v486, add_r(v478, splat(1u32 as u32)), v478);
															if v487 {
																v495 = bsl_w(v486, shr64(v477, (7u64 as u32) % 64), v477);
																(v476, v477, v478) = (v486, v495, v491);
																continue 'l196;
															} else {
																v481 = v491;
																break 'b209;
															}
														} else {
															v481 = v478;
															break 'b209;
														}
													} else {
														v481 = v478;
														break 'b209;
													}
												}
												v482 = add_r(v458, v481);
												v446 = v482;
												break 'b174;
											}
										}
									} else {
										v446 = splat(v25 as u32);
										break 'b174;
									}
								}
								'b188: {
									v447 = bsl_r(v437, splat(0u32 as u32), v446);
									v448 = fla((cx.fp as u64).wrapping_add(3584), 8);
									i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v447, a3, a4, a5);
									cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(7680), &v9, 8);
									cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(3584), &v9, 8);
									if v48 {
										v500 = v433;
										break 'b188;
									} else {
										v500 = splat(if v48 { u32::MAX } else { 0 });
										break 'b188;
									}
								}
								'b204: {
									v501 = v500;
									v502 = and_r(v9, v501);
									v503 = any(&v502);
									if v503 {
										v505 = add_r(splat(a2 as u32), v415);
										v506 = ld_u32(((cx.fp as u64).wrapping_add(3328)) as *const u8, iota(0), 8);
										v507 = add_r(v505, v506);
										v508 = ld_u64((0u64.wrapping_add((v420 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v502, v416), 16);
										v510 = idb674370dd17b410(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v502, a1, v507, v508);
										v511 = ld_u64((0u64.wrapping_add((v420 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v502, v416), 16);
										v513 = idb674370dd17b410(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v502, a1, v510, v511);
										break 'b204;
									} else {
										break 'b204;
									}
								}
								v516 = fla((cx.fp as u64).wrapping_add(3332), 8);
								v517 = ld_u32(((cx.fp as u64).wrapping_add(3332)) as *const u8, iota(0), 8);
								v518 = add_r(v415, v517);
								if v183 {
									v520 = v414.wrapping_add(a4);
									if v183 {
										if ((v520 < v338)) {
											(v414, v415) = (v520, v518);
											continue 'l161;
										} else {
											v334 = v518;
											break 'b126;
										}
									} else {
										v334 = v518;
										break 'b126;
									}
								} else {
									v334 = v518;
									break 'b126;
								}
							}
						} else {
							v334 = v401;
							break 'b126;
						}
					}
				} else {
					'b71: {
						v340 = (v37 == 1u32);
						if v340 {
							v528 = a0.wrapping_add(2384u64);
							v532 = v528;
							break 'b71;
						} else {
							v530 = a0.wrapping_add(51536u64);
							v532 = v530;
							break 'b71;
						}
					}
					'b91: {
						if v340 {
							v536 = 4096u32;
							break 'b91;
						} else {
							v536 = 8192u32;
							break 'b91;
						}
					}
					(v538, v539, v540) = (v9, a3, splat(0u32 as u32));
					'l97: loop {
						'b118: {
							v541 = any(&v538);
							if v541 {
								v547 = clt_r(v539, splat(v536 as u32));
								v548 = and_r(v538, v547);
								v549 = any(&v548);
								if v549 {
									v555 = ld_u32((0u64.wrapping_add((v532 as u64))) as *const u8, ix_on(v548, v539), 4);
									v557 = cne_r(v555, splat(0u32 as u32));
									v558 = bic_r(v548, v557);
									v561 = bsl_r(v548, add_r(v540, bsl_r(v558, splat(0u32 as u32), splat(1u32 as u32))), v540);
									if v549 {
										v565 = bsl_r(v548, add_r(v539, splat(a4 as u32)), v539);
										(v538, v539, v540) = (v548, v565, v561);
										continue 'l97;
									} else {
										v543 = v561;
										break 'b118;
									}
								} else {
									v543 = v540;
									break 'b118;
								}
							} else {
								v543 = v540;
								break 'b118;
							}
						}
						'b142: {
							v544 = if08e4cb8928bc00b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v543, a3, a4, a5);
							if v48 {
								v568 = ceq_r(a3, splat(0u32 as u32));
								v571 = v568;
								break 'b142;
							} else {
								v571 = splat(if v48 { u32::MAX } else { 0 });
								break 'b142;
							}
						}
						'b164: {
							v572 = v571;
							v573 = and_r(v9, v572);
							v574 = any(&v573);
							if v574 {
								v576 = add_r(splat(a2 as u32), v182);
								v578 = ifa53989b21418ac2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v573, a1, v576, ((v544 as u64)));
								if v340 {
									v585 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									v587 = (((v585 as u64)) as i64);
									v588 = v587.wrapping_shl((1i64 as i64) as u32);
									v592 = ifa53989b21418ac2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v573, a1, v578, ((((v588 ^ v587.wrapping_shr((63i64 as i64) as u32))) as u64)));
									break 'b164;
								} else {
									break 'b164;
								}
							} else {
								break 'b164;
							}
						}
						'b176: {
							v581 = (v544 as u64);
							if ((v581 >= 128u64)) {
								(v595, v596) = (1u32, v581);
								'l175: loop {
									v597 = v595.wrapping_add(1u32);
									if v183 {
										v603 = v596.wrapping_shr(7u64 as u32);
										if v183 {
											if ((v603 >= 128u64)) {
												(v595, v596) = (v597, v603);
												continue 'l175;
											} else {
												v599 = v597;
												break 'b176;
											}
										} else {
											v599 = v597;
											break 'b176;
										}
									} else {
										v599 = v597;
										break 'b176;
									}
								}
							} else {
								v599 = 1u32;
								break 'b176;
							}
						}
						'b193: {
							if v340 {
								v612 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
								v614 = (((v612 as u64)) as i64);
								v615 = v614.wrapping_shl((1i64 as i64) as u32);
								v618 = (((v615 ^ v614.wrapping_shr((63i64 as i64) as u32))) as u64);
								if ((v618 >= 128u64)) {
									(v628, v629) = (1u32, v618);
									'l201: loop {
										v630 = v628.wrapping_add(1u32);
										if v183 {
											v634 = v629.wrapping_shr(7u64 as u32);
											if v183 {
												if ((v634 >= 128u64)) {
													(v628, v629) = (v630, v634);
													continue 'l201;
												} else {
													v622 = v630;
													break 'b193;
												}
											} else {
												v622 = v630;
												break 'b193;
											}
										} else {
											v622 = v630;
											break 'b193;
										}
									}
								} else {
									v622 = 1u32;
									break 'b193;
								}
							} else {
								v622 = 0u32;
								break 'b193;
							}
						}
						v625 = (words2(add_r(v182, splat(v599.wrapping_add(v622) as u32)))[first(&v9) & 7] as u32);
						v626 = i6ba040257da3d59d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v532, v536, a1, a2, v625, a3, a4, a5);
						v334 = v626;
						break 'b126;
					}
				}
			}
		}
		return v334;
	}
}

/// `consolidate_places_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib7aa135a98a57879(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v142: R<2>;
	let mut v145: R<2>;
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
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i9386528fa978f218(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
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

/// `seq_line`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib7b3e2e2f583e211(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v88: R<4>;
	let mut v90: R<4>;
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
		{ let i = words2(iota(0)); stj_u32(v2, bsl_r(v35, bsl_r(v39, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v43 = fla((cx.fp as u64).wrapping_add(4100), 32);
		{ let i = words2(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v45 = fla((cx.fp as u64).wrapping_add(4104), 32);
		{ let i = words2(iota(0)); stj_u32(v2, a2, |j| (((cx.fp as u64).wrapping_add(4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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
		{ let i = words2(iota(0)); stj_u32(v2, v56, |j| (((cx.fp as u64).wrapping_add(4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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
		{ let i = words2(iota(0)); stj_u32(v2, v64, |j| (((cx.fp as u64).wrapping_add(4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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
	{ let i = words2(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64).wrapping_add(4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v78 = fla((cx.fp as u64).wrapping_add(4120), 32);
	v79 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
	v80 = R(core::array::from_fn(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-7))));
	{ let i = words2(iota(0)); stj_u32(v2, add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v31 as u32)), v80), splat(6u32 as u32)), a2), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v88 = fla((cx.fp as u64).wrapping_add(4124), 32);
	{ let i = words2(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v90 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(4096), &v2, 32);
	return ;
}

/// `probe_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib7e52b006a9bf026(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: i64) {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(6400), 368);
	v7 = fla((cx.fp as u64).wrapping_add(18176), 368);
	i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v0, a0, a1);
	v9 = fla((cx.fp as u64).wrapping_add(59904), 368);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(59904), &v0, 368);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v0, 368);
	v12 = fla((cx.fp as u64).wrapping_add(6704), 368);
	{ let i = words2(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(6704)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v14 = fla((cx.fp as u64).wrapping_add(6680), 368);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(6680)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6664), 368);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(6664)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(30208), 368);
	cpyb((cx.fp as u64).wrapping_add(30208), (cx.fp as u64).wrapping_add(6400), &v0, 368);
	return ;
}

/// `chains_finish`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib7e56b5fa5903191(cx: Cx) {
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
	ic908e49d626bcd98(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_proposer`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib7f895767707510b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: u64;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: u64;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: u64;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: u64;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v130: R<2>;
	let mut v142: R<4>;
	let mut v146: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v131: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v181: R<2>;
	let mut v186: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v190: R<2>;
	'b5: {
		v0 = k;
		v20 = (l64(a0)[first(&v0) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = (l64(a2)[first(&v0) & 7] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a3)[first(&v0) & 7] as u64);
		v31 = eq64(a3, splat64(v29 as u64));
		v32 = bic_r(v0, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v36 = i1b2384ebb0946eeb(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, a0, a1);
				sta_u32(a2, v0, v36);
				sta_u32(a3, v0, splat(0u32 as u32));
				v39 = add64(a0, splat64(176u64 as u64));
				v40 = lda_u64(v39, v0);
				v44 = lda_u32(add64(v40, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
				v46 = R(core::array::from_fn(|r| vshlq_u32(and_r(v44, splat(33423360u32 as u32)).0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32)))));
				v47 = lda_u64(v39, v0);
				v50 = lda_u32(add64(v47, cat_w(a1, R([vdupq_n_u32(0); 2]))), v0);
				v51 = cne_r(v50, splat(2u32 as u32));
				v53 = orr_r(v51, ceq_r(v46, splat(0u32 as u32)));
				v54 = v53;
				v55 = bic_r(v0, v54);
				v56 = any(&v55);
				if v56 {
					v62 = i33b8d48dd237f3b8(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v55, a0, a1);
					v63 = bsl_r(v55, v62, v53);
					v66 = v63;
					break 'b6;
				} else {
					v66 = v53;
					break 'b6;
				}
			}
			v67 = v66;
			v68 = and_r(v0, v67);
			v69 = bic_r(v0, v68);
			v70 = any(&v69);
			if v70 {
				'b11: {
					v72 = fla((cx.fp as u64).wrapping_add(10752), 288);
					v73 = lda_u64(v39, v69);
					v75 = lda_u64(add64(a0, splat64(184u64 as u64)), v69);
					v77 = lda_u64(add64(a0, splat64(192u64 as u64)), v69);
					v79 = lda_u32(add64(a0, splat64(200u64 as u64)), v69);
					v80 = add64(a0, splat64(208u64 as u64));
					v81 = lda_u64(v39, v69);
					v85 = lda_u32(add64(v81, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v69);
					v86 = fla((cx.fp as u64).wrapping_add(19968), 288);
					v87 = (l64(a0)[first(&v69) & 7] as u64);
					v89 = eq64(a0, splat64(v87 as u64));
					v90 = bic_r(v69, v89);
					v91 = (l64(v73)[first(&v69) & 7] as u64);
					v93 = eq64(v73, splat64(v91 as u64));
					v94 = bic_r(v69, v93);
					v95 = orr_r(v90, v94);
					v96 = (l64(v75)[first(&v69) & 7] as u64);
					v98 = eq64(v75, splat64(v96 as u64));
					v99 = bic_r(v69, v98);
					v100 = orr_r(v95, v99);
					v101 = (l64(v77)[first(&v69) & 7] as u64);
					v103 = eq64(v77, splat64(v101 as u64));
					v104 = bic_r(v69, v103);
					v105 = orr_r(v100, v104);
					v106 = (l64(v80)[first(&v69) & 7] as u64);
					v108 = eq64(v80, splat64(v106 as u64));
					v109 = bic_r(v69, v108);
					v110 = orr_r(v105, v109);
					v111 = any(&v110);
					if v111 {
						iea63e1b9cec109b5(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v69, a0, v73, v75, v77, v79, v80, v85, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
						v115 = fla((cx.fp as u64).wrapping_add(49664), 288);
						cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(49664), &v69, 288);
						break 'b11;
					} else {
						i1de9806a5791966d(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v69, v87, v91, v96, v101, v79, v106, v85, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
						v119 = fla((cx.fp as u64).wrapping_add(49664), 288);
						cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(49664), &v69, 288);
						break 'b11;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(19968), &v69, 288);
				(v124, v125, v126, v127) = (v69, splat(0u32 as u32), a1, splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v128 = any(&v124);
						if v128 {
							v133 = clt_r(v125, splat(8u32 as u32));
							v134 = R(core::array::from_fn(|r| vshlq_u32(v46.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v125.0[r], vdupq_n_u32(31)))))));
							v137 = and_r(v133, cne_r(v134, splat(0u32 as u32)));
							v138 = and_r(v124, v137);
							v139 = any(&v138);
							if v139 {
								'b20: {
									v142 = lda_u64(v39, v138);
									v146 = lda_u32(add64(v142, cat_w(add_r(v126, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v138);
									v151 = bsl_r(v138, add_r(v126, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v146)))), v126);
									v153 = ceq_r(and_r(v134, splat(1u32 as u32)), splat(0u32 as u32));
									v154 = v153;
									v155 = bic_r(v138, v154);
									v156 = any(&v155);
									if v156 {
										v159 = i33b8d48dd237f3b8(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v155, a0, v151);
										v160 = bsl_r(v155, v159, v153);
										v163 = v160;
										break 'b20;
									} else {
										v163 = v153;
										break 'b20;
									}
								}
								'b25: {
									v164 = v163;
									v165 = and_r(v138, v164);
									v166 = bic_r(v138, v165);
									v167 = bic_r(v166, v68);
									v168 = any(&v167);
									if v168 {
										v170 = lda_u32(a3, v167);
										sta_u32(a3, v167, add_r(v170, splat(1u32 as u32)));
										v173 = i1b2384ebb0946eeb(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v167, v72, v151);
										v174 = lda_u32(a2, v167);
										v176 = clt_r(v173, v174);
										v177 = and_r(v167, v176);
										v178 = any(&v177);
										if v178 {
											sta_u32(a2, v177, v173);
											v186 = bsl_r(v177, v151, v127);
											v181 = v186;
											break 'b25;
										} else {
											v181 = v127;
											break 'b25;
										}
									} else {
										v181 = v127;
										break 'b25;
									}
								}
								v182 = bic_r(v138, v68);
								v183 = any(&v182);
								if v183 {
									v190 = bsl_r(v182, add_r(v125, splat(1u32 as u32)), v125);
									(v124, v125, v126, v127) = (v182, v190, v151, v181);
									continue 'l12;
								} else {
									v130 = v181;
									break 'b17;
								}
							} else {
								v130 = v127;
								break 'b17;
							}
						} else {
							v130 = v127;
							break 'b17;
						}
					}
					v131 = bsl_r(v69, v130, splat(4294967295u32 as u32));
					v60 = v131;
					break 'b5;
				}
			} else {
				v60 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v58 = ie1dd103a25a207fa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v20, a1, v24, v29);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `seq_line`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib7ffbb64bf7c8795(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u32) {
	let mut v2: R<2>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v59: bool;
	let mut v61: u32;
	let mut v64: u32;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v88: R<4>;
	let mut v90: R<4>;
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
		{ let i = words2(iota(0)); stj_u32(v2, bsl_r(v35, bsl_r(v39, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v43 = fla((cx.fp as u64).wrapping_add(4100), 32);
		{ let i = words2(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v45 = fla((cx.fp as u64).wrapping_add(4104), 32);
		{ let i = words2(iota(0)); stj_u32(v2, splat(a2 as u32), |j| (((cx.fp as u64).wrapping_add(4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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
		{ let i = words2(iota(0)); stj_u32(v2, v56, |j| (((cx.fp as u64).wrapping_add(4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v58 = fla((cx.fp as u64).wrapping_add(4112), 32);
		v59 = (v25 == 2u32);
		if v59 {
			v61 = a3.wrapping_shl(12u32 as u32);
			v64 = v61;
			break 'b6;
		} else {
			v64 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		{ let i = words2(iota(0)); stj_u32(v2, splat(v64 as u32), |j| (((cx.fp as u64).wrapping_add(4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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
	{ let i = words2(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64).wrapping_add(4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v78 = fla((cx.fp as u64).wrapping_add(4120), 32);
	v79 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
	v80 = R(core::array::from_fn(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-7))));
	{ let i = words2(iota(0)); stj_u32(v2, add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v31 as u32)), v80), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v88 = fla((cx.fp as u64).wrapping_add(4124), 32);
	{ let i = words2(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v90 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(4096), &v2, 32);
	return ;
}

