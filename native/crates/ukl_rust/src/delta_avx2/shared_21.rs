//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `po_admitted`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3627658264abfa90(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v18: i32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: i64;
	let mut v25: i64;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v41: i64;
	let mut v43: u32;
	let mut v44: i64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v54: R<1>;
	let mut v60: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v102: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	'b3: {
		v4 = k;
		v18 = 0i32;
		v20 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v25 = (((a1.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v26 = (v20 == 4294967295u32);
		if v26 {
			v32 = splat(if v26 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v29 = i8a0190de4c15ab42(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v4, a0, a1, a2);
			v30 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = v30;
			break 'b3;
		}
	}
	'b7: {
		v33 = v32;
		v34 = and_r(v4, v33);
		v35 = bic_r(v4, v34);
		v36 = any(&v35);
		if v36 {
			v38 = i0331758f8d96f994(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, a0, a1, a2);
			v40 = (((v21.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
			v41 = (v40 as i64);
			v43 = (((v21.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
			v44 = (v43 as i64);
			v45 = fla(cx.fp as u64 + 10240, 368);
			v46 = fla(cx.fp as u64 + 22016, 368);
			icf8f75c62a4db939(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, a0, v20, 0u32, v23, 1u32, v25);
			v48 = (cx.fp as u64 + 66560);
			cpy(at((cx.fp as u64 + 22016), iota(0), 368), [(v48 as u64); 8], &v35, 368);
			cpy(at((cx.fp as u64 + 10240), iota(0), 368), at((cx.fp as u64 + 22016), iota(0), 368), &v35, 368);
			v51 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, v45);
			(v56, v57, v58, v59) = (v35, v51, v34, splat(if true { u32::MAX } else { 0 }));
			'l6: loop {
				'b12: {
					v60 = any(&v56);
					if v60 {
						v68 = cne_r(v57, splat(4294967295u32 as u32));
						v69 = and_r(v56, v68);
						v70 = any(&v69);
						if v70 {
							'b17: {
								v73 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v69, a0, v20, v57, 2u32);
								v75 = ne64(v73, v38);
								v76 = and_r(v69, v75);
								v77 = bic_r(v69, v76);
								v78 = bic_r(v77, v58);
								v79 = any(&v78);
								if v79 {
									'b18: {
										v82 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v78, a0, v20, v57, 3u32);
										v83 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v78, a0, v20, v57, 4u32);
										v84 = eq64(v82, splat64(v41 as u64));
										v85 = eq64(v82, splat64(v44 as u64));
										v86 = v85;
										v87 = and_r(v78, v86);
										v88 = bic_r(v78, v86);
										v89 = any(&v87);
										if v89 {
											v97 = i6621d402ef99d88f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v87, a0, a1, v83, a3);
											v98 = and_r(v97, splat(1));
											v101 = v98;
											break 'b18;
										} else {
											v101 = splat(v18 as u32);
											break 'b18;
										}
									}
									'b23: {
										v102 = any(&v88);
										if v102 {
											v104 = i31262b93c9432aab(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v88, a0, a1, a2, a3, true, v84, v83);
											v106 = bsl_r(v88, and_r(v104, splat(1)), v101);
											v109 = v106;
											break 'b23;
										} else {
											v109 = v101;
											break 'b23;
										}
									}
									v110 = cne_r(v109, R([vdupq_n_u32(0); 1]));
									v111 = i31262b93c9432aab(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v78, a0, a1, a2, a3, false, v84, v83);
									v113 = orr_r(v111, and_r(v85, v110));
									v116 = and_r(ceq_r(v110, R([vdupq_n_u32(0); 1])), v113);
									v117 = and_r(v78, v116);
									v118 = bsl_r(v117, splat(if false { u32::MAX } else { 0 }), v59);
									v119 = orr_r(v58, v117);
									(v92, v93) = (v119, v118);
									break 'b17;
								} else {
									(v92, v93) = (v58, v59);
									break 'b17;
								}
							}
							v94 = bic_r(v69, v92);
							v95 = any(&v94);
							if v95 {
								v121 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v94, v45);
								v122 = bsl_r(v94, v121, v57);
								(v56, v57, v58, v59) = (v94, v122, v92, v93);
								continue 'l6;
							} else {
								(v62, v63) = (v92, v93);
								break 'b12;
							}
						} else {
							(v62, v63) = (v58, v59);
							break 'b12;
						}
					} else {
						(v62, v63) = (v58, v59);
						break 'b12;
					}
				}
				v64 = bic_r(v35, v62);
				v65 = bsl_r(v64, splat(if true { u32::MAX } else { 0 }), v63);
				v54 = v65;
				break 'b7;
			}
		} else {
			v54 = splat(if true { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v54;
}

/// `ix_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36327077f44c811d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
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
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	v0 = k;
	v11 = (l64(a0)[first(&v0)] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = (l64(a1)[first(&v0)] as u64);
	v17 = eq64(a1, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = orr_r(v14, v18);
	v20 = (l64(a3)[first(&v0)] as u64);
	v22 = eq64(a3, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		v29 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
		v30 = lda_u32(v29, v0);
		v32 = cne_r(v30, splat(0u32 as u32));
		v33 = bic_r(v0, v32);
		v34 = bsl_r(v33, a4, a5);
		v35 = lda_u32(v29, v0);
		v37 = cne_r(v35, splat(0u32 as u32));
		v38 = bic_r(v0, v37);
		v39 = bsl_r(v38, a5, a4);
		v42 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
		v43 = i9a4643d239525b06(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v0, a0, a3, v34, a6, v42, a7);
		v47 = add64(a3, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 1])));
		v52 = lda_u32(add64(a3, cat_w(add_r(v34, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
		sta_u32(v47, v0, v52);
		return ;
	} else {
		i6a4ead6ac3419861(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, v20, a4, a5, a6, a7);
		return ;
	}
}

/// `wv_head_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i363da809e63f661d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v13: R<1>;
	let mut v17: i64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u32;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	'b3: {
		v1 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v17 = 0i64;
		v20 = a6.wrapping_add(324u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v21 as u32), a7), splat(0u32 as u32))));
		v28 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v25), 1);
		v29 = i4ce748229fe43cc9(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a1, v28);
		v31 = cne_r(v29, splat(0u32 as u32));
		v32 = and_r(v1, v31);
		v33 = any(&v32);
		if v33 {
			v35 = fla(cx.fp as u64 + 9216, 280);
			i0114e1d132db2539(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v32, a0, a1, a4, a6, a7, a5);
			v37 = fla(cx.fp as u64 + 47104, 280);
			cpy(at((cx.fp as u64 + 9216), iota(0), 280), at((cx.fp as u64 + 47104), iota(0), 280), &v32, 280);
			v43 = ic48393e234925ca0(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v32, v35, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			(v46, v47) = (v32, v43);
			break 'b3;
		} else {
			(v46, v47) = (v13, splat64(v17 as u64));
			break 'b3;
		}
	}
	'b6: {
		v48 = bic_r(v1, v46);
		v49 = any(&v48);
		if v49 {
			v51 = (((v20 as u64)) as *const u32).read_unaligned();
			v55 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v51 as u32), a7), splat(1u32 as u32))));
			v58 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v48, v55), 1);
			v59 = fla(cx.fp as u64 + 18432, 168);
			v60 = fla(cx.fp as u64 + 23808, 168);
			i57b911f0981acc7d(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v48, a0, a2, v58, a3);
			v62 = fla(cx.fp as u64 + 41472, 168);
			cpy(at((cx.fp as u64 + 23808), iota(0), 168), at((cx.fp as u64 + 41472), iota(0), 168), &v48, 168);
			cpy(at((cx.fp as u64 + 18432), iota(0), 168), at((cx.fp as u64 + 23808), iota(0), 168), &v48, 168);
			v68 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v58), splat(0u32 as u32))));
			v71 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v48, v68), 1);
			v72 = v71;
			v77 = if04377861b8b9fc8(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v48, splat64(a1 as u64), v59, v72, splat64(a6 as u64), a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			v78 = bsl_w(v48, v77, v47);
			v81 = v78;
			break 'b6;
		} else {
			v81 = v47;
			break 'b6;
		}
	}
	return v81;
}

/// `wave_head_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36648b2f7c326886(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i68c27465dac77969(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `src_written`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36bfa3ccfe92901e(cx: Cx, k: R<1>, a0: u64) -> bool {
	let mut v6: R<1>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v31: bool;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v39: bool;
	let mut v42: bool;
	let mut v69: bool;
	let mut v70: u32;
	let mut v72: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v43: bool;
	let mut v60: u32;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v96: bool;
	let mut v99: bool;
	let mut v53: bool;
	let mut v51: bool;
	let mut v63: u32;
	let mut v85: bool;
	let mut v87: u32;
	let mut v101: bool;
	let mut v104: bool;
	let mut v58: bool;
	let mut v90: u32;
	let mut v108: bool;
	let mut v109: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: bool;
	'b4: {
		v6 = k;
		v18 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v19 = v18.wrapping_add(24u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v20)) {
			(v23, v24) = (0u32, true);
			'l3: loop {
				'b11: {
					v29 = (((v18.wrapping_add(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v39 = (v29 == 8u32);
							if v39 {
								v48 = v39;
								break 'b14;
							} else {
								v46 = (v29 == 16u32);
								v48 = v46;
								break 'b14;
							}
						}
						'b27: {
							if v48 {
								v53 = v48;
								break 'b27;
							} else {
								v51 = (v29 == 32u32);
								v53 = v51;
								break 'b27;
							}
						}
						if v53 {
							v42 = v53;
							break 'b11;
						} else {
							v58 = (((v29 & ((!6u32)))) == 1u32);
							v42 = v58;
							break 'b11;
						}
					} else {
						v42 = v24;
						break 'b11;
					}
				}
				v43 = any(&v6);
				if v43 {
					v60 = v23.wrapping_add(1u32);
					if v43 {
						v63 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v60 < v63)) {
							(v23, v24) = (v60, v42);
							continue 'l3;
						} else {
							v31 = v42;
							break 'b4;
						}
					} else {
						v31 = v42;
						break 'b4;
					}
				} else {
					v31 = v42;
					break 'b4;
				}
			}
		} else {
			v31 = true;
			break 'b4;
		}
	}
	'b13: {
		v33 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v34)) {
			(v69, v70) = (false, 0u32);
			'l12: loop {
				'b25: {
					if v69 {
						v84 = v69;
						break 'b25;
					} else {
						v81 = (((v18.wrapping_add(((64u32.wrapping_add(v70.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
						v82 = (v81 == 32u32);
						v84 = v82;
						break 'b25;
					}
				}
				v85 = any(&v6);
				if v85 {
					v87 = v70.wrapping_add(1u32);
					if v85 {
						v90 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v87 < v90)) {
							(v69, v70) = (v84, v87);
							continue 'l12;
						} else {
							v72 = v84;
							break 'b13;
						}
					} else {
						v72 = v84;
						break 'b13;
					}
				} else {
					v72 = v84;
					break 'b13;
				}
			}
		} else {
			v72 = false;
			break 'b13;
		}
	}
	'b26: {
		if v31 {
			v96 = (v33 <= 3u32);
			v99 = v96;
			break 'b26;
		} else {
			v99 = v31;
			break 'b26;
		}
	}
	'b40: {
		if v99 {
			'b43: {
				v101 = (v33 == 2u32);
				if v101 {
					v108 = v72;
					break 'b43;
				} else {
					v108 = v101;
					break 'b43;
				}
			}
			v109 = (!v108);
			v104 = v109;
			break 'b40;
		} else {
			v104 = v99;
			break 'b40;
		}
	}
	'b46: {
		if v104 {
			v112 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v113 = (v112 <= 16u32);
			v116 = v113;
			break 'b46;
		} else {
			v116 = v104;
			break 'b46;
		}
	}
	return v116;
}

/// `sk_estimate`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36df1c0ebde9b4ca(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v8: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v54: u64;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	'b5: {
		v8 = k;
		v17 = eq64(a2, splat64(0u64 as u64));
		v18 = and_r(v8, v17);
		v19 = bic_r(v8, v18);
		v20 = any(&v19);
		if v20 {
			'b8: {
				v23 = eq64(a0, splat64(0u64 as u64));
				v24 = bic_r(v19, v23);
				v25 = any(&v24);
				if v25 {
					'b9: {
						v30 = cgt_r(a1, splat(0u32 as u32));
						v31 = 2u64.wrapping_mul(51756994932945512u64);
						v35 = and_r(v30, ge64(mul64(splat64(1280u64 as u64), a0), splat64(v31 as u64)));
						v36 = and_r(v24, v35);
						v37 = bic_r(v24, v35);
						v38 = any(&v36);
						if v38 {
							v54 = (((256u64 & 0u64.wrapping_sub(256u64))).leading_zeros() as u64);
							v58 = ((63u32.wrapping_sub(((v54 as u32))) as u64)).wrapping_shl(30u64 as u32);
							v60 = i56f8606720d90d06(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v36, cat_w(a1, R([vdupq_n_u32(0); 1])));
							v62 = mul64(sub64(splat64(v58 as u64), v60), splat64(11629080u64 as u64));
							v66 = bsl_w(v36, shr64(add64(v62, splat64(1u64.wrapping_shl(45u64 as u32) as u64)), (46u64 as u32) % 64), a2);
							v69 = v66;
							break 'b9;
						} else {
							v69 = a2;
							break 'b9;
						}
					}
					v70 = any(&v37);
					if v70 {
						v73 = add64(splat64(51756994932945512u64 as u64), shr64(a0, 1));
						v75 = bsl_w(v37, bsl_w(v37, { let w0 = l64(v73); let w1 = l64(a0); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v69);
						v41 = v75;
						break 'b8;
					} else {
						v41 = v69;
						break 'b8;
					}
				} else {
					v41 = a2;
					break 'b8;
				}
			}
			v43 = lt64(v41, splat64(1u64 as u64));
			v44 = bic_r(v19, v43);
			v46 = lt64(a2, v41);
			v47 = bic_r(v44, v46);
			v50 = bsl_w(v19, bsl_w(v44, bsl_w(v47, v41, a2), splat64(1u64 as u64)), splat64(0u64 as u64));
			v28 = v50;
			break 'b5;
		} else {
			v28 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v28;
}

/// `wv_xown`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36f767bce3e0d668(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = add64(a0, splat64(184u64 as u64));
				v19 = lda_u64(v18, v0);
				v20 = add64(a0, splat64(176u64 as u64));
				v21 = lda_u64(v20, v0);
				v25 = lda_u32(add64(v21, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
				v26 = i6b8ec8c2ae574416(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v19, v25);
				v27 = ceq_r(v26, splat(4294967295u32 as u32));
				v28 = v27;
				v29 = bic_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					v36 = lda_u64(v20, v29);
					v40 = lda_u32(add64(v36, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v29);
					v44 = bsl_r(v29, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v27);
					v47 = v44;
					break 'b6;
				} else {
					v47 = v27;
					break 'b6;
				}
			}
			v48 = v47;
			v49 = bic_r(v0, v48);
			v50 = any(&v49);
			if v50 {
				v52 = lda_u64(v18, v49);
				v54 = ia0e9106bc339e06e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v49, v52, add64(a0, splat64(208u64 as u64)), v26);
				v56 = bsl_r(v49, cne_r(v54, splat(4294967295u32 as u32)), v47);
				v34 = v56;
				break 'b5;
			} else {
				v34 = v47;
				break 'b5;
			}
		} else {
			v32 = ie9279617a7034eff(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `anti_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37cba3b6d640ef18(cx: Cx) {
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
	i8184657615421c56(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38477327629cb801(cx: Cx) {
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
	ife564fecae2fe6a2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_batch_in_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i385786506e80a326(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v6: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v56: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v105: u32;
	let mut v88: u64;
	let mut v93: u32;
	let mut v97: u32;
	v6 = k;
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0 as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v27 = cne_r(a3, splat(0u32 as u32));
	v28 = and_r(v6, v27);
	v29 = bic_r(v6, v28);
	v30 = any(&v29);
	if v30 {
		'b5: {
			v33 = (((a2.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v34 = (v33 != 0u32);
			if v34 {
				(((a2.wrapping_add((((8u32.wrapping_add(v20) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
				break 'b5;
			} else {
				v43 = a2.wrapping_add(8u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				(((v43 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
				break 'b5;
			}
		}
		if v30 {
			if ((0u32 < v21)) {
				v49 = 0u32;
				'l10: loop {
					'b13: {
						v56 = a1.wrapping_add((((v49.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						if v34 {
							(((v56.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
							break 'b13;
						} else {
							break 'b13;
						}
					}
					'b18: {
						if v30 {
							if ((0u32 < v23)) {
								v69 = 0u32;
								'l19: loop {
									'b26: {
										v76 = (((a2.wrapping_add((((v25.wrapping_add(v49.wrapping_mul(v23)).wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v76 != 4294967295u32)) {
											v88 = v56.wrapping_add((((60u32.wrapping_add(v69) as u64)).wrapping_mul(4u64)));
											v93 = (((a2.wrapping_add((((72u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v88 as u64)) as *mut u32).write_unaligned(v93);
											break 'b26;
										} else {
											break 'b26;
										}
									}
									if v30 {
										v97 = v69.wrapping_add(1u32);
										if v30 {
											if ((v97 < v23)) {
												v69 = v97;
												continue 'l19;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					if v30 {
						v105 = v49.wrapping_add(1u32);
						if v30 {
							if ((v105 < v21)) {
								v49 = v105;
								continue 'l10;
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
	} else {
		return ;
	}
}

/// `wv_rfits`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38634180e88395b6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v39: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	'b4: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v19 = (l64(a0)[first(&v2)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = (l64(a2)[first(&v2)] as u64);
		v25 = eq64(a2, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			(v35, v36, v37, v38) = (v2, splat(0u32 as u32), splat(if v17 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				'b9: {
					v39 = any(&v35);
					if v39 {
						v46 = add64(a0, splat64(176u64 as u64));
						v47 = lda_u64(v46, v35);
						v51 = lda_u32(add64(v47, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
						v53 = clt_r(v36, v51);
						v54 = and_r(v35, v53);
						v55 = any(&v54);
						if v55 {
							'b12: {
								v61 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v36))));
								v62 = lda_u64(v46, v54);
								v63 = cat_w(v61, R([vdupq_n_u32(0); 1]));
								v65 = lda_u32(add64(v62, v63), v54);
								v67 = ceq_r(v65, splat(3u32 as u32));
								v68 = and_r(v54, v67);
								v69 = bic_r(v54, v67);
								v70 = any(&v68);
								if v70 {
									v73 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v68, a2, a3, v36);
									v74 = lda_u64(v46, v68);
									v78 = lda_u32(add64(v74, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v68);
									v81 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v68, a2, a3, and_r(R(core::array::from_fn(|r| vshlq_u32(v78.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v83 = ne64(v73, v81);
									v84 = and_r(v68, v83);
									v85 = bsl_r(v84, splat(if false { u32::MAX } else { 0 }), v37);
									v86 = orr_r(v38, v84);
									(v89, v90) = (v85, v86);
									break 'b12;
								} else {
									(v89, v90) = (v37, v38);
									break 'b12;
								}
							}
							'b17: {
								v91 = any(&v69);
								if v91 {
									'b18: {
										v93 = lda_u64(v46, v69);
										v95 = lda_u32(add64(v93, v63), v69);
										v96 = ceq_r(v95, splat(2u32 as u32));
										v98 = orr_r(v96, ceq_r(v95, splat(4u32 as u32)));
										v100 = orr_r(v98, ceq_r(v95, splat(5u32 as u32)));
										v101 = v100;
										v102 = and_r(v69, v101);
										v103 = any(&v102);
										if v103 {
											v111 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v102, a2, a3, v36);
											v112 = ic48393e234925ca0(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v102, a0, v61);
											v114 = bsl_r(v102, ne64(v111, v112), v100);
											v117 = v114;
											break 'b18;
										} else {
											v117 = v100;
											break 'b18;
										}
									}
									v118 = v117;
									v119 = and_r(v69, v118);
									v120 = bsl_r(v119, splat(if false { u32::MAX } else { 0 }), v89);
									v121 = orr_r(v90, v119);
									(v106, v107) = (v121, v120);
									break 'b17;
								} else {
									(v106, v107) = (v90, v89);
									break 'b17;
								}
							}
							v108 = bic_r(v54, v106);
							v109 = any(&v108);
							if v109 {
								v124 = bsl_r(v108, add_r(v36, splat(1u32 as u32)), v36);
								(v35, v36, v37, v38) = (v108, v124, v107, v106);
								continue 'l3;
							} else {
								(v41, v42) = (v106, v107);
								break 'b9;
							}
						} else {
							(v41, v42) = (v38, v37);
							break 'b9;
						}
					} else {
						(v41, v42) = (v38, v37);
						break 'b9;
					}
				}
				v43 = bic_r(v2, v41);
				v44 = bsl_r(v43, splat(if true { u32::MAX } else { 0 }), v42);
				v33 = v44;
				break 'b4;
			}
		} else {
			v31 = i6e709157dc832581(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v19, a1, v23, a3);
			v33 = v31;
			break 'b4;
		}
	}
	return v33;
}

/// `delta_batch_in`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38799e6de8c5698a(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<1>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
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
	i385786506e80a326(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

/// `phase_encruns`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3890ab2b292ace07(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v19: i64;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v97: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v173: R<2>;
	let mut v179: R<2>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v195: R<1>;
	v1 = k;
	v19 = 0i64;
	v20 = (l64(a0)[first(&v1)] as u64);
	v22 = eq64(a0, splat64(v20 as u64));
	v23 = bic_r(v1, v22);
	v24 = any(&v23);
	if v24 {
		'b5: {
			v26 = add64(a0, splat64(336u64 as u64));
			v27 = lda_u32(v26, v1);
			v29 = cgt_r(v27, splat(1u32 as u32));
			v30 = and_r(v1, v29);
			v31 = bic_r(v1, v29);
			v32 = lda_u32(v26, v30);
			v33 = bsl_r(v31, splat(1u32 as u32), v32);
			v34 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(v33); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v35 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(v33); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v36 = fla(cx.fp as u64 + 12544, 32);
			v37 = add64(a0, splat64(248u64 as u64));
			v38 = add64(a0, splat64(316u64 as u64));
			v39 = lda_u32(v38, v1);
			v40 = add_r(v39, v34);
			v41 = fla(cx.fp as u64 + 13568, 32);
			v42 = (l64(v37)[first(&v1)] as u64);
			v44 = eq64(v37, splat64(v42 as u64));
			v45 = bic_r(v1, v44);
			v46 = any(&v45);
			if v46 {
				i2eae2d2092b07f8d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v37, v40, splat(0u32 as u32), splat(0u32 as u32));
				v51 = fla(cx.fp as u64 + 22528, 32);
				cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 22528), iota(0), 32), &v1, 32);
				break 'b5;
			} else {
				i6f12e02ba72ec633(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v42, v40, 0u32, 0u32);
				v55 = fla(cx.fp as u64 + 22528, 32);
				cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 22528), iota(0), 32), &v1, 32);
				break 'b5;
			}
		}
		'b8: {
			cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 13568), iota(0), 32), &v1, 32);
			v60 = lda_u32(add64(a0, splat64(300u64 as u64)), v1);
			v61 = mul_r(splat(4u32 as u32), v34);
			v62 = add64(a0, splat64(312u64 as u64));
			v63 = lda_u32(v62, v1);
			v66 = add_r(v60, mul_r(v61, add_r(v63, splat(1u32 as u32))));
			v68 = lda_u32(add64(a0, splat64(304u64 as u64)), v1);
			v69 = mul_r(splat(8u32 as u32), v34);
			v70 = lda_u32(v62, v1);
			v72 = add_r(v68, mul_r(v69, v70));
			v74 = ceq_r(v35, splat(0u32 as u32));
			v75 = and_r(v1, v74);
			v76 = any(&v75);
			if v76 {
				v78 = lda_u64(v37, v75);
				v79 = lda_u64(v37, v75);
				v80 = lda_u32(v38, v75);
				v81 = add_r(v80, v34);
				v82 = fla(cx.fp as u64 + 17408, 104);
				cpy(at((cx.fp as u64 + 17408), iota(0), 104), l64(v37), &v75, 104);
				v84 = fla(cx.fp as u64 + 17448, 104);
				v85 = ld_u32(((cx.fp as u64 + 17448)) as *const u8, iota(0), 104);
				v86 = fla(cx.fp as u64 + 17504, 104);
				v87 = ld_u32(((cx.fp as u64 + 17504)) as *const u8, iota(0), 104);
				v97 = lda_u32(add64(v79, cat_w(add_r(add_r(v85, mul_r(add_r(mul_r(add_r(mul_r(v81, v87), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v75);
				v101 = add64(v78, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 1])));
				v102 = lda_u32(v62, v75);
				sta_u32(v101, v75, v102);
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v106 = mul_r(v35, splat(128u32 as u32));
		v107 = lda_u32(v62, v1);
		v108 = add_r(v106, splat(128u32 as u32));
		v110 = clt_r(v107, v108);
		v111 = bic_r(v1, v110);
		v112 = bsl_r(v111, v108, v107);
		v114 = cge_r(v106, v112);
		v115 = and_r(v1, v114);
		v116 = bic_r(v1, v115);
		v117 = any(&v116);
		if v117 {
			'b13: {
				v119 = lda_u64(v37, v116);
				v120 = lda_u32(v38, v116);
				v121 = add_r(v120, v34);
				v122 = fla(cx.fp as u64 + 17408, 104);
				cpy(at((cx.fp as u64 + 17408), iota(0), 104), l64(v37), &v116, 104);
				v124 = fla(cx.fp as u64 + 17444, 104);
				v125 = ld_u32(((cx.fp as u64 + 17444)) as *const u8, iota(0), 104);
				v126 = fla(cx.fp as u64 + 17496, 104);
				v127 = ld_u32(((cx.fp as u64 + 17496)) as *const u8, iota(0), 104);
				v137 = lda_u32(add64(v119, cat_w(add_r(add_r(v125, mul_r(add_r(mul_r(add_r(mul_r(v121, v127), v35), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v116);
				v139 = cgt_r(v106, splat(0u32 as u32));
				v140 = and_r(v116, v139);
				v141 = bic_r(v116, v139);
				v142 = any(&v140);
				if v142 {
					v146 = i32c0f2caf83a0193(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v140, a0, v36, sub_r(v106, splat(1u32 as u32)));
					v149 = v146;
					break 'b13;
				} else {
					v149 = splat64(v19 as u64);
					break 'b13;
				}
			}
			v150 = bsl_w(v141, splat64((0i64 as i64) as u64), v149);
			(v152, v153, v154, v155) = (v116, v106, v150, v137);
			'l14: loop {
				v156 = any(&v152);
				if v156 {
					v159 = clt_r(v153, v112);
					v160 = and_r(v152, v159);
					v161 = any(&v160);
					if v161 {
						'b21: {
							v164 = i32c0f2caf83a0193(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v160, a0, v36, v153);
							v165 = ceq_r(v153, splat(0u32 as u32));
							v168 = orr_r(v165, ne64(v164, v154));
							v169 = and_r(v160, v168);
							v170 = any(&v169);
							if v170 {
								v173 = lda_u64(v37, v169);
								sta_u32(add64(v173, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v155)), R([vdupq_n_u32(0); 1]))), v169, v153);
								v179 = lda_u64(v37, v169);
								sta_u64(add64(v179, cat_w(add_r(v72, mul_r(splat(8u32 as u32), v155)), R([vdupq_n_u32(0); 1]))), v169, v164);
								v186 = bsl_r(v169, add_r(v155, splat(1u32 as u32)), v155);
								v189 = v186;
								break 'b21;
							} else {
								v189 = v155;
								break 'b21;
							}
						}
						v190 = bsl_w(v160, v164, v154);
						v191 = bic_r(v160, v115);
						v192 = any(&v191);
						if v192 {
							v195 = bsl_r(v191, add_r(v153, splat(1u32 as u32)), v153);
							(v152, v153, v154, v155) = (v191, v195, v190, v189);
							continue 'l14;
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
		i1b531aeee501d3ff(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, a1);
		return ;
	}
}

/// `ch_insert_patterns`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3892f047d6696c6c(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v4: R<1>;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v50: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v54: u32;
	let mut v58: bool;
	let mut v55: bool;
	let mut v60: bool;
	let mut v329: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v70: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v87: u32;
	let mut v94: u32;
	let mut v101: u32;
	let mut v82: u32;
	let mut v112: u32;
	let mut v113: u32;
	let mut v114: u32;
	let mut v321: u32;
	let mut v117: u32;
	let mut v121: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v129: u32;
	let mut v133: u32;
	let mut v156: u32;
	let mut v148: u32;
	let mut v149: u32;
	let mut v153: u32;
	let mut v158: u32;
	let mut v159: u32;
	let mut v160: u32;
	let mut v224: u32;
	let mut v225: u32;
	let mut v161: u32;
	let mut v245: u32;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v178: u32;
	let mut v313: u32;
	let mut v186: u32;
	let mut v190: u32;
	let mut v193: bool;
	let mut v258: u32;
	let mut v196: u32;
	let mut v239: bool;
	let mut v247: u32;
	let mut v248: u32;
	let mut v204: u32;
	let mut v208: u32;
	let mut v211: u32;
	let mut v242: u32;
	let mut v255: u32;
	let mut v307: u32;
	let mut v311: u32;
	let mut v213: u32;
	let mut v267: u32;
	let mut v277: u32;
	let mut v301: bool;
	let mut v279: u32;
	let mut v304: u32;
	'b4: {
		v4 = k;
		v26 = (((a0.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
		v30 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < a1)) {
			(v33, v34) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v36 = 1200u32.wrapping_add(16u32.wrapping_mul(v33));
					v39 = (((a0.wrapping_add(((v36 as u64))) as u64)) as *const u32).read_unaligned();
					v43 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v47 = (((a0.wrapping_add(((v36.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v47 != 0u32)) {
						v54 = v34;
						break 'b7;
					} else {
						v58 = any(&v4);
						if v58 {
							v60 = i8ad14344721c53d8(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v4, a0, a1, v30, v33);
							if v58 {
								if ((0u32 < v43)) {
									(v63, v64) = (0u32, v34);
									'l20: loop {
										'b37: {
											'b25: {
												v70 = (((a0.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v39.wrapping_add(v63))) as u64))) as u64)) as *const u32).read_unaligned();
												v74 = (((a0.wrapping_add(((v70.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
												v75 = v70.wrapping_add(48u32);
												if v60 {
													'b26: {
														v87 = (((a0.wrapping_add(((v70.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v87 == 0u32)) {
															v94 = 0u32;
															break 'b26;
														} else {
															if ((v87 == 2u32)) {
																v94 = 3u32;
																break 'b26;
															} else {
																v101 = (((a0.wrapping_add(((v70.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
																if ((v101 == 4294967295u32)) {
																	v94 = 1u32;
																	break 'b26;
																} else {
																	v94 = 2u32;
																	break 'b26;
																}
															}
														}
													}
													if ((v94 == 3u32)) {
														v82 = v64;
														break 'b37;
													} else {
														break 'b25;
													}
												} else {
													break 'b25;
												}
											}
											if v58 {
												i75b123b0cdada536(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v4, a0, v70);
												if v58 {
													if ((0u32 < v74)) {
														(v112, v113, v114) = (v75, v64, 0u32);
														'l42: loop {
															'b51: {
																v117 = (((a0.wrapping_add(((v112 as u64))) as u64)) as *const u32).read_unaligned();
																v121 = (((a0.wrapping_add(((v112.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																v124 = a0.wrapping_add(((v112.wrapping_add(8u32) as u64)));
																v125 = (((v124 as u64)) as *const u32).read_unaligned();
																v129 = (((a0.wrapping_add(((v112.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																v133 = (((a0.wrapping_add(((v112.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																if ((v117 == 2u32)) {
																	if ((((v129 & 33423360u32)) != 0u32)) {
																		v148 = (((a0.wrapping_add(((v112.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																		v149 = (((v124 as u64)) as *const u32).read_unaligned();
																		v153 = v112.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v149))));
																		if v58 {
																			(v158, v159, v160) = (0u32, v153, v113);
																			'l56: loop {
																				'b69: {
																					v161 = 17u32.wrapping_add(v158);
																					if ((((v129.wrapping_shr(v161 as u32) & 1u32)) != 0u32)) {
																						v171 = (((a0.wrapping_add(((v159.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v172 = id3144b896dc40be2(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v4, a0, v159, v148, 1u32);
																						v174 = (v171 & ((!v172)));
																						if ((v174 != 0u32)) {
																							v186 = (((a0.wrapping_add(((v159.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v190 = (((a0.wrapping_add(((v159.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v193 = i002a1e15ec7d22af(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v4, a0, v26, v28, v186, ((v190 | v174.wrapping_shl(16u32 as u32))));
																							if v193 {
																								v196 = v160.wrapping_add(1u32);
																								v178 = v196;
																								break 'b69;
																							} else {
																								v178 = v160;
																								break 'b69;
																							}
																						} else {
																							v178 = v160;
																							break 'b69;
																						}
																					} else {
																						v178 = v160;
																						break 'b69;
																					}
																				}
																				if ((v129.wrapping_shr(v161.wrapping_add(1u32) as u32) == 0u32)) {
																					v156 = v178;
																					break 'b51;
																				} else {
																					'b94: {
																						if v58 {
																							v204 = (((a0.wrapping_add(((v159.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v208 = v159.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v204))));
																							v211 = v208;
																							break 'b94;
																						} else {
																							v211 = v159;
																							break 'b94;
																						}
																					}
																					if v58 {
																						v213 = v158.wrapping_add(1u32);
																						if v58 {
																							if ((v213 < 8u32)) {
																								(v158, v159, v160) = (v213, v211, v178);
																								continue 'l56;
																							} else {
																								v156 = v178;
																								break 'b51;
																							}
																						} else {
																							v156 = v178;
																							break 'b51;
																						}
																					} else {
																						v156 = v178;
																						break 'b51;
																					}
																				}
																			}
																		} else {
																			v156 = v113;
																			break 'b51;
																		}
																	} else {
																		v156 = v113;
																		break 'b51;
																	}
																} else {
																	v156 = v113;
																	break 'b51;
																}
															}
															'b59: {
																if v58 {
																	'b64: {
																		if ((v117 != 5u32)) {
																			if ((v117 != 7u32)) {
																				if ((((v129 & 255u32)) == 255u32)) {
																					if ((v133 != 0u32)) {
																						v239 = i002a1e15ec7d22af(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v4, a0, v26, v28, v121, ((v125 | v133.wrapping_shl(16u32 as u32))));
																						if v239 {
																							v242 = v156.wrapping_add(1u32);
																							v245 = v242;
																							break 'b64;
																						} else {
																							v245 = v156;
																							break 'b64;
																						}
																					} else {
																						v245 = v156;
																						break 'b64;
																					}
																				} else {
																					v245 = v156;
																					break 'b64;
																				}
																			} else {
																				v245 = v156;
																				break 'b64;
																			}
																		} else {
																			v245 = v156;
																			break 'b64;
																		}
																	}
																	'b84: {
																		if v58 {
																			if ((0u32 < v125)) {
																				(v247, v248) = (0u32, 0u32);
																				'l91: loop {
																					'b109: {
																						'b102: {
																							v255 = (((a0.wrapping_add(((v112.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v247)))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v255 == 1u32)) {
																								break 'b102;
																							} else {
																								if ((v255 == 4u32)) {
																									break 'b102;
																								} else {
																									if ((v255 == 5u32)) {
																										break 'b102;
																									} else {
																										v277 = v248;
																										break 'b109;
																									}
																								}
																							}
																						}
																						v267 = (v248 | 1u32.wrapping_shl(v247 as u32));
																						v277 = v267;
																						break 'b109;
																					}
																					if v58 {
																						v279 = v247.wrapping_add(1u32);
																						if v58 {
																							if ((v279 < v125)) {
																								(v247, v248) = (v279, v277);
																								continue 'l91;
																							} else {
																								v258 = v277;
																								break 'b84;
																							}
																						} else {
																							v258 = v277;
																							break 'b84;
																						}
																					} else {
																						v258 = v277;
																						break 'b84;
																					}
																				}
																			} else {
																				v258 = 0u32;
																				break 'b84;
																			}
																		} else {
																			v258 = 0u32;
																			break 'b84;
																		}
																	}
																	'b99: {
																		if ((v117 == 1u32)) {
																			if ((((v129.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
																				if ((((v129 & 255u32)) == 255u32)) {
																					if ((v258 != 0u32)) {
																						v301 = i002a1e15ec7d22af(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v4, a0, v26, v28, v121, ((v125 | v258.wrapping_shl(16u32 as u32))));
																						if v301 {
																							v304 = v245.wrapping_add(1u32);
																							v307 = v304;
																							break 'b99;
																						} else {
																							v307 = v245;
																							break 'b99;
																						}
																					} else {
																						v307 = v245;
																						break 'b99;
																					}
																				} else {
																					v307 = v245;
																					break 'b99;
																				}
																			} else {
																				v307 = v245;
																				break 'b99;
																			}
																		} else {
																			v307 = v245;
																			break 'b99;
																		}
																	}
																	v311 = v112.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v125))));
																	(v224, v225) = (v311, v307);
																	break 'b59;
																} else {
																	(v224, v225) = (v112, v156);
																	break 'b59;
																}
															}
															if v58 {
																v313 = v114.wrapping_add(1u32);
																if v58 {
																	if ((v313 < v74)) {
																		(v112, v113, v114) = (v224, v225, v313);
																		continue 'l42;
																	} else {
																		v82 = v225;
																		break 'b37;
																	}
																} else {
																	v82 = v225;
																	break 'b37;
																}
															} else {
																v82 = v225;
																break 'b37;
															}
														}
													} else {
														v82 = v64;
														break 'b37;
													}
												} else {
													v82 = v64;
													break 'b37;
												}
											} else {
												v82 = v64;
												break 'b37;
											}
										}
										if v58 {
											v321 = v63.wrapping_add(1u32);
											if v58 {
												if ((v321 < v43)) {
													(v63, v64) = (v321, v82);
													continue 'l20;
												} else {
													v54 = v82;
													break 'b7;
												}
											} else {
												v54 = v82;
												break 'b7;
											}
										} else {
											v54 = v82;
											break 'b7;
										}
									}
								} else {
									v54 = v34;
									break 'b7;
								}
							} else {
								v54 = v34;
								break 'b7;
							}
						} else {
							v54 = v34;
							break 'b7;
						}
					}
				}
				v55 = any(&v4);
				if v55 {
					v329 = v33.wrapping_add(1u32);
					if v55 {
						if ((v329 < a1)) {
							(v33, v34) = (v329, v54);
							continue 'l3;
						} else {
							v50 = v54;
							break 'b4;
						}
					} else {
						v50 = v54;
						break 'b4;
					}
				} else {
					v50 = v54;
					break 'b4;
				}
			}
		} else {
			v50 = 0u32;
			break 'b4;
		}
	}
	return v50;
}

/// `po_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38af9aa5b00e18c7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v15: i64;
	let mut v17: i64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v17 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v19 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v20 = i7b516bbd2767eae3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v15, v17, a2);
		v21 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a0, v19, v20, 2u32);
		v22 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a0, v19, v20, 3u32);
		v23 = i7329b17484bb5b63(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v15, v17, v21, v22, a3);
		(((a4 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v26 = ceq_r(v23, splat(4294967295u32 as u32));
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v32 = i0e3536901e3ae5aa(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v28, a0, v15, cat_w(v23, R([vdupq_n_u32(0); 1])), a4);
			v33 = bsl_r(v28, v32, splat(0u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `rr_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38d8e66992ee72fd(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(24u64 as u64)), v0);
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v0);
			v18 = add64(a0, splat64(32u64 as u64));
			v19 = lda_u64(v16, v0);
			v20 = icd7fe22c2842164e(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v17, v18, v19, a1);
			v25 = lda_u32(add64(v15, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v20)), R([vdupq_n_u32(0); 1]))), v0);
			v29 = v25;
			break 'b3;
		} else {
			v27 = i08665a1ef45f22f5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `state_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38fe5ea8d45c3d5d(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = i0bb4f3eb08d5aad2(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
	v10 = ifb53bc974dbe54ac(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, splat(a2 as u32), a3);
	return v10;
}

/// `merge_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39310e2064b9dca8(cx: Cx) {
	let mut v9: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: u64;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v58: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v95: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: u64;
	let mut v125: u32;
	let mut v126: bool;
	let mut v140: R<1>;
	let mut v137: u32;
	let mut v138: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v141: bool;
	let mut v149: R<1>;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v157: u32;
	let mut v151: i32;
	let mut v153: R<1>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v189: u32;
	let mut v190: u64;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: u64;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: u32;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v200: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v221: u32;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: u32;
	let mut v222: R<2>;
	let mut v223: u64;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v226: u32;
	let mut v227: R<1>;
	let mut v228: u32;
	let mut v233: R<2>;
	let mut v238: R<1>;
	let mut v239: u32;
	let mut v236: R<2>;
	let mut v272: R<1>;
	let mut v273: u32;
	let mut v406: u32;
	let mut v407: u32;
	let mut v424: u32;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: u32;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: u32;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v413: R<1>;
	let mut v415: R<2>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<2>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: u32;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v254: R<1>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: u32;
	let mut v263: R<2>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v432: R<2>;
	let mut v437: R<1>;
	let mut v438: u32;
	let mut v435: R<2>;
	let mut v471: R<1>;
	let mut v472: u32;
	let mut v605: R<2>;
	let mut v606: u64;
	let mut v607: R<1>;
	let mut v608: u32;
	let mut v609: R<1>;
	let mut v610: u32;
	let mut v616: R<2>;
	let mut v617: u64;
	let mut v618: R<1>;
	let mut v619: u32;
	let mut v620: R<1>;
	let mut v621: u32;
	let mut v627: R<2>;
	let mut v628: u64;
	let mut v631: R<2>;
	let mut v632: u64;
	let mut v635: R<2>;
	let mut v636: u64;
	let mut v637: R<2>;
	let mut v638: R<1>;
	let mut v639: u32;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v270: bool;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v446: R<1>;
	let mut v448: R<1>;
	let mut v449: u32;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v480: R<1>;
	let mut v482: R<1>;
	let mut v483: u32;
	let mut v392: R<1>;
	let mut v453: R<1>;
	let mut v455: R<2>;
	let mut v458: R<2>;
	let mut v459: R<1>;
	let mut v460: u32;
	let mut v462: R<2>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v649: R<2>;
	let mut v650: u64;
	let mut v652: u32;
	let mut v654: R<1>;
	let mut v657: R<1>;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v399: u32;
	let mut v400: u32;
	let mut v401: u32;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v318: R<1>;
	let mut v319: u32;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v469: bool;
	let mut v494: R<2>;
	let mut v495: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: bool;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v329: u32;
	let mut v591: R<1>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: u64;
	let mut v666: u32;
	let mut v667: u64;
	let mut v669: u32;
	let mut v671: bool;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v341: R<2>;
	let mut v342: R<1>;
	let mut v373: u32;
	let mut v348: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v357: R<2>;
	let mut v361: u32;
	let mut v596: R<2>;
	let mut v597: R<1>;
	let mut v598: u32;
	let mut v599: u32;
	let mut v600: u32;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v517: R<1>;
	let mut v518: u32;
	let mut v676: R<2>;
	let mut v677: u64;
	let mut v679: R<1>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v364: u32;
	let mut v365: u32;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v527: R<1>;
	let mut v528: u32;
	let mut v682: R<2>;
	let mut v684: u32;
	let mut v685: u64;
	let mut v687: R<2>;
	let mut v688: u64;
	let mut v690: u32;
	let mut v691: R<2>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: u64;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: bool;
	let mut v368: u64;
	let mut v369: u32;
	let mut v371: u32;
	let mut v532: R<2>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v540: R<2>;
	let mut v541: R<1>;
	let mut v572: u32;
	let mut v547: R<2>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v556: R<2>;
	let mut v560: u32;
	let mut v704: R<2>;
	let mut v708: R<2>;
	let mut v384: u32;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v563: u32;
	let mut v564: u32;
	let mut v713: u64;
	let mut v714: u32;
	let mut v715: bool;
	let mut v567: u64;
	let mut v568: u32;
	let mut v570: u32;
	let mut v723: R<1>;
	let mut v719: u32;
	let mut v721: R<1>;
	let mut v583: u32;
	let mut v725: i32;
	let mut v729: R<2>;
	let mut v730: bool;
	let mut v737: R<2>;
	let mut v741: R<2>;
	let mut v733: u32;
	let mut v734: bool;
	let mut v752: R<1>;
	let mut v748: u32;
	let mut v750: R<1>;
	let mut v754: i32;
	let mut v758: R<2>;
	let mut v759: bool;
	let mut v763: R<2>;
	let mut v767: R<2>;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 1]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v52 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v58 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v62 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 >= v62)) {
				return;
			} else {
				v67 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v72 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v67 >= v72)) {
					return;
				} else {
					v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v81 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v76 >= v81)) {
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
	v86 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v87 = iota(cx.lid0);
	v88 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v89 = (cx.fp as u64 + 16896);
	v90 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v92 = (cx.fp as u64 + 102400);
	{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v90 as u64) as *mut u8, 176); }
	{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v89 as u64) as *mut u8, 176); }
	v95 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v15, v13, v86);
	if ((v95 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v99 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v15, v13, v95);
			v103 = v11.wrapping_add((((v95.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v106 = v12.wrapping_add(((v95.wrapping_mul(v54) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = v14.wrapping_add(v112);
			v114 = v15.wrapping_add(v112);
			v115 = v86.wrapping_sub(v99);
			v117 = ceq_r(v87, splat(0u32 as u32));
			v118 = any(&v117);
			if v118 {
				'b17: {
					v120 = v42.wrapping_add(0u64);
					v125 = (((v113.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v126 = (v115 >= v125);
					if v126 {
						v140 = splat(if v126 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v137 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v138 = (v137 != 0u32);
							if v138 {
								v149 = splat(if v138 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v145 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v117, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v138 { u32::MAX } else { 0 }));
								v149 = v147;
								break 'b24;
							}
						}
						v151 = (words1(and_r(v149, splat(1)))[first(&v117)] as i32);
						v153 = bsl_r(v117, splat(if ((v151 != 0)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
						v140 = v153;
						break 'b17;
					}
				}
				'b27: {
					v141 = (words1(v140)[first(&v117)] != 0);
					if v141 {
						v157 = 1u32;
						break 'b27;
					} else {
						v157 = 0u32;
						break 'b27;
					}
				}
				(((v120 as u64)) as *mut u32).write_unaligned(v157);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v131 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v132 = (v131 != 0u32);
		if v132 {
			return;
		} else {
			'b28: {
				v161 = fla(cx.fp as u64 + 29184, 216);
				v162 = fla(cx.fp as u64 + 36096, 216);
				if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v89, v103, v106, false);
				v164 = fla(cx.fp as u64 + 105472, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 105472), iota(0), 216), &v9, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v9, 216);
				v167 = fla(cx.fp as u64 + 43008, 64);
				v168 = v103.wrapping_add(4u64);
				v169 = (((v168 as u64)) as *const u32).read_unaligned();
				v170 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v89, v169);
				v171 = fla(cx.fp as u64 + 29396, 216);
				v172 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v173 = (((cx.fp as u64 + 29396).wrapping_add(first(&v9) as u64 * 216)) as *const u32).read_unaligned();
				v174 = fla(cx.fp as u64 + 45056, 64);
				v176 = splat(if ((v170 == v170)) { u32::MAX } else { 0 });
				v177 = bic_r(v9, v176);
				v178 = any(&v177);
				if v178 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, splat64(v170 as u64), splat(v173 as u32));
					v181 = fla(cx.fp as u64 + 88576, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 88576), iota(0), 64), &v9, 64);
					break 'b28;
				} else {
					i52579fc71ee38056(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v170, v173);
					v185 = fla(cx.fp as u64 + 88576, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 88576), iota(0), 64), &v9, 64);
					break 'b28;
				}
			}
			'b32: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v9, 64);
				v189 = (((v168 as u64)) as *const u32).read_unaligned();
				v190 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v9, v89, v189);
				v191 = fla(cx.fp as u64 + 85504, 64);
				cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v9, 64);
				v193 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
				v194 = (((cx.fp as u64 + 85504).wrapping_add(first(&v9) as u64 * 64)) as *const u64).read_unaligned();
				v195 = fla(cx.fp as u64 + 85532, 64);
				v196 = ld_u32(((cx.fp as u64 + 85532)) as *const u8, iota(0), 64);
				v197 = (((cx.fp as u64 + 85532).wrapping_add(first(&v9) as u64 * 64)) as *const u32).read_unaligned();
				v198 = fla(cx.fp as u64 + 85516, 64);
				v199 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
				v200 = (((cx.fp as u64 + 85516).wrapping_add(first(&v9) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v200)) {
					(v203, v204) = (0u32, 0u32);
					'l31: loop {
						'b49: {
							v205 = add_r(splat(v203 as u32), v87);
							v207 = clt_r(v205, splat(v200 as u32));
							v208 = bic_r(v9, v207);
							v210 = add_r(splat(v197 as u32), mul_r(splat(4u32 as u32), v205));
							v212 = add64(splat64(v194 as u64), cat_w(v210, R([vdupq_n_u32(0); 1])));
							v213 = ld_u32(base_on(&v207, 0u64.wrapping_add((v194 as u64))), ix_on(v207, v210), 1);
							v214 = bsl_r(v208, splat(0u32 as u32), v213);
							v215 = fla(cx.fp as u64 + 92160, 8);
							v216 = and_r(v87, splat(7));
							v217 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-3))));
							v218 = v88.checked_div(8u32).unwrap_or(0);
							if ((v218 <= 1u32)) {
								v233 = fla(cx.fp as u64 + 95232, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(8 * r), v.0[r]); } }
								(v238, v239) = (v214, 1u32);
								'l37: loop {
									v240 = { let v = words1(v238); let l = words1(splat(v239 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v241 = iota(cx.lid0 % 32);
									v243 = cge_r(v241, splat(v239 as u32));
									v244 = bic_r(v9, v243);
									v245 = bsl_r(v244, v238, v240);
									v247 = cge_r(v216, splat(v239 as u32));
									v249 = bsl_r(v247, add_r(v238, v245), v238);
									v250 = v239.wrapping_shl(1u32 as u32);
									if ((v250 < 8u32)) {
										(v238, v239) = (v249, v250);
										continue 'l37;
									} else {
										v254 = { let v = words1(v249); let l = words1(splat(7u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v254; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(8 * r), v.0[r]); } }
										v256 = fla(cx.fp as u64 + 94976, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v249, v214), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v259 = fla(cx.fp as u64 + 94980, 8);
										v260 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(8 * r))));
										v261 = (((cx.fp as u64 + 95232).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v261 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v263 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v9, 8);
										break 'b49;
									}
								}
							} else {
								v236 = fla(cx.fp as u64 + 95232, 4);
								(v272, v273) = (v214, 1u32);
								'l38: loop {
									v274 = { let v = words1(v272); let l = words1(splat(v273 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v275 = iota(cx.lid0 % 32);
									v277 = cge_r(v275, splat(v273 as u32));
									v278 = bic_r(v9, v277);
									v279 = bsl_r(v278, v272, v274);
									v281 = cge_r(v216, splat(v273 as u32));
									v283 = bsl_r(v281, add_r(v272, v279), v272);
									v284 = v273.wrapping_shl(1u32 as u32);
									if ((v284 < 8u32)) {
										(v272, v273) = (v283, v284);
										continue 'l38;
									} else {
										'b57: {
											{ let v: R<1> = v283; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(8 * r), v.0[r]); } }
											v290 = ceq_r(v216, splat(7u32 as u32));
											v291 = any(&v290);
											if v291 {
												v295 = add64(splat64(v42 as u64), mul64(cat_w(v217, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v296 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(8 * r))));
												{ let i = words1(v217); stj_u32(v290, v296, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b91: {
											if ((v218 <= 8u32)) {
												v304 = clt_r(v216, splat(v218 as u32));
												v305 = bic_r(v9, v304);
												v309 = ld_u32(base_on(&v304, 0u64.wrapping_add((v42 as u64))), ix_on(v304, v216), 4);
												v310 = bsl_r(v305, splat(0u32 as u32), v309);
												(v318, v319) = (v310, 1u32);
												'l73: loop {
													v320 = { let v = words1(v318); let l = words1(splat(v319 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v322 = cge_r(v275, splat(v319 as u32));
													v323 = bic_r(v9, v322);
													v324 = bsl_r(v323, v318, v320);
													v326 = cge_r(v216, splat(v319 as u32));
													v328 = bsl_r(v326, add_r(v318, v324), v318);
													v329 = v319.wrapping_shl(1u32 as u32);
													if ((v329 < 8u32)) {
														(v318, v319) = (v328, v329);
														continue 'l73;
													} else {
														v333 = fla(cx.fp as u64 + 94976, 8);
														v334 = sub_r(v328, v310);
														v336 = { let v = words1(v334); let l = words1(and_r(v217, splat(7u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v337 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v336, v337), v214), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v341 = fla(cx.fp as u64 + 94980, 8);
														v342 = { let v = words1(v328); let l = words1(splat(7u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v342, |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b91;
													}
												}
											} else {
												'b85: {
													if v118 {
														'b94: {
															if v118 {
																if ((0u32 < v218)) {
																	(v364, v365) = (0u32, 0u32);
																	'l102: loop {
																		v368 = v42.wrapping_add((((v364 as u64)).wrapping_mul(4u64)));
																		v369 = (((v368 as u64)) as *const u32).read_unaligned();
																		(((v368 as u64)) as *mut u32).write_unaligned(v365);
																		v371 = v365.wrapping_add(v369);
																		if v118 {
																			v384 = v364.wrapping_add(1u32);
																			if v118 {
																				if ((v384 < v218)) {
																					(v364, v365) = (v384, v371);
																					continue 'l102;
																				} else {
																					v373 = v371;
																					break 'b94;
																				}
																			} else {
																				v373 = v371;
																				break 'b94;
																			}
																		} else {
																			v373 = v371;
																			break 'b94;
																		}
																	}
																} else {
																	v373 = 0u32;
																	break 'b94;
																}
															} else {
																v373 = 0u32;
																break 'b94;
															}
														}
														(((v42.wrapping_add((((v218 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v373);
														break 'b85;
													} else {
														break 'b85;
													}
												}
												v348 = fla(cx.fp as u64 + 94976, 8);
												v352 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v217, 4);
												v353 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v352, v353), v214), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v357 = fla(cx.fp as u64 + 94980, 8);
												v361 = (((v42.wrapping_add((((v218 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v361 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b91;
											}
										}
										v314 = fla(cx.fp as u64 + 94976, 8);
										v315 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v9, 8);
										break 'b49;
									}
								}
							}
						}
						'b64: {
							v266 = fla(cx.fp as u64 + 96256, 8);
							v267 = fla(cx.fp as u64 + 92416, 8);
							cpy(at((cx.fp as u64 + 92416), iota(0), 8), at((cx.fp as u64 + 96256), iota(0), 8), &v9, 8);
							cpy(at((cx.fp as u64 + 92160), iota(0), 8), at((cx.fp as u64 + 92416), iota(0), 8), &v9, 8);
							v270 = any(&v207);
							if v270 {
								v392 = ld_u32(((cx.fp as u64 + 92160)) as *const u8, iota(0), 8);
								{ let i = words1(v210); stj_u32(v207, add_r(splat(v204 as u32), v392), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b64;
							} else {
								break 'b64;
							}
						}
						v397 = fla(cx.fp as u64 + 92164, 8);
						v398 = ld_u32(((cx.fp as u64 + 92164)) as *const u8, iota(0), 8);
						v399 = (((cx.fp as u64 + 92164).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
						v400 = v204.wrapping_add(v399);
						v401 = v203.wrapping_add(v88);
						if ((v401 < v200)) {
							(v203, v204) = (v401, v400);
							continue 'l31;
						} else {
							v221 = v400;
							break 'b32;
						}
					}
				} else {
					v221 = 0u32;
					break 'b32;
				}
			}
			'b40: {
				v222 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
				v223 = (((cx.fp as u64 + 85504).wrapping_add(first(&v9) as u64 * 64)) as *const u64).read_unaligned();
				v224 = fla(cx.fp as u64 + 85536, 64);
				v225 = ld_u32(((cx.fp as u64 + 85536)) as *const u8, iota(0), 64);
				v226 = (((cx.fp as u64 + 85536).wrapping_add(first(&v9) as u64 * 64)) as *const u32).read_unaligned();
				v227 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
				v228 = (((cx.fp as u64 + 85516).wrapping_add(first(&v9) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v228)) {
					(v406, v407) = (0u32, 0u32);
					'l39: loop {
						'b67: {
							v408 = add_r(splat(v406 as u32), v87);
							v410 = clt_r(v408, splat(v228 as u32));
							v411 = bic_r(v9, v410);
							v413 = add_r(splat(v226 as u32), mul_r(splat(4u32 as u32), v408));
							v415 = add64(splat64(v223 as u64), cat_w(v413, R([vdupq_n_u32(0); 1])));
							v416 = ld_u32(base_on(&v410, 0u64.wrapping_add((v223 as u64))), ix_on(v410, v413), 1);
							v417 = bsl_r(v411, splat(0u32 as u32), v416);
							v418 = fla(cx.fp as u64 + 92160, 8);
							v419 = and_r(v87, splat(7));
							v420 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-3))));
							v421 = v88.checked_div(8u32).unwrap_or(0);
							if ((v421 <= 1u32)) {
								v432 = fla(cx.fp as u64 + 95232, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(8 * r), v.0[r]); } }
								(v437, v438) = (v417, 1u32);
								'l52: loop {
									v439 = { let v = words1(v437); let l = words1(splat(v438 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v440 = iota(cx.lid0 % 32);
									v442 = cge_r(v440, splat(v438 as u32));
									v443 = bic_r(v9, v442);
									v444 = bsl_r(v443, v437, v439);
									v446 = cge_r(v419, splat(v438 as u32));
									v448 = bsl_r(v446, add_r(v437, v444), v437);
									v449 = v438.wrapping_shl(1u32 as u32);
									if ((v449 < 8u32)) {
										(v437, v438) = (v448, v449);
										continue 'l52;
									} else {
										v453 = { let v = words1(v448); let l = words1(splat(7u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v453; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(8 * r), v.0[r]); } }
										v455 = fla(cx.fp as u64 + 94976, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v448, v417), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v458 = fla(cx.fp as u64 + 94980, 8);
										v459 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(8 * r))));
										v460 = (((cx.fp as u64 + 95232).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v460 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v462 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v9, 8);
										break 'b67;
									}
								}
							} else {
								v435 = fla(cx.fp as u64 + 95232, 4);
								(v471, v472) = (v417, 1u32);
								'l53: loop {
									v473 = { let v = words1(v471); let l = words1(splat(v472 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v474 = iota(cx.lid0 % 32);
									v476 = cge_r(v474, splat(v472 as u32));
									v477 = bic_r(v9, v476);
									v478 = bsl_r(v477, v471, v473);
									v480 = cge_r(v419, splat(v472 as u32));
									v482 = bsl_r(v480, add_r(v471, v478), v471);
									v483 = v472.wrapping_shl(1u32 as u32);
									if ((v483 < 8u32)) {
										(v471, v472) = (v482, v483);
										continue 'l53;
									} else {
										'b78: {
											{ let v: R<1> = v482; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(8 * r), v.0[r]); } }
											v489 = ceq_r(v419, splat(7u32 as u32));
											v490 = any(&v489);
											if v490 {
												v494 = add64(splat64(v42 as u64), mul64(cat_w(v420, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v495 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(8 * r))));
												{ let i = words1(v420); stj_u32(v489, v495, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b78;
											} else {
												break 'b78;
											}
										}
										'b112: {
											if ((v421 <= 8u32)) {
												v503 = clt_r(v419, splat(v421 as u32));
												v504 = bic_r(v9, v503);
												v508 = ld_u32(base_on(&v503, 0u64.wrapping_add((v42 as u64))), ix_on(v503, v419), 4);
												v509 = bsl_r(v504, splat(0u32 as u32), v508);
												(v517, v518) = (v509, 1u32);
												'l97: loop {
													v519 = { let v = words1(v517); let l = words1(splat(v518 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v521 = cge_r(v474, splat(v518 as u32));
													v522 = bic_r(v9, v521);
													v523 = bsl_r(v522, v517, v519);
													v525 = cge_r(v419, splat(v518 as u32));
													v527 = bsl_r(v525, add_r(v517, v523), v517);
													v528 = v518.wrapping_shl(1u32 as u32);
													if ((v528 < 8u32)) {
														(v517, v518) = (v527, v528);
														continue 'l97;
													} else {
														v532 = fla(cx.fp as u64 + 94976, 8);
														v533 = sub_r(v527, v509);
														v535 = { let v = words1(v533); let l = words1(and_r(v420, splat(7u32 as u32))); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v536 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v535, v536), v417), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v540 = fla(cx.fp as u64 + 94980, 8);
														v541 = { let v = words1(v527); let l = words1(splat(7u32 as u32)); let b = bits(&v9); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v541, |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b112;
													}
												}
											} else {
												'b107: {
													if v118 {
														'b115: {
															if v118 {
																if ((0u32 < v421)) {
																	(v563, v564) = (0u32, 0u32);
																	'l119: loop {
																		v567 = v42.wrapping_add((((v563 as u64)).wrapping_mul(4u64)));
																		v568 = (((v567 as u64)) as *const u32).read_unaligned();
																		(((v567 as u64)) as *mut u32).write_unaligned(v564);
																		v570 = v564.wrapping_add(v568);
																		if v118 {
																			v583 = v563.wrapping_add(1u32);
																			if v118 {
																				if ((v583 < v421)) {
																					(v563, v564) = (v583, v570);
																					continue 'l119;
																				} else {
																					v572 = v570;
																					break 'b115;
																				}
																			} else {
																				v572 = v570;
																				break 'b115;
																			}
																		} else {
																			v572 = v570;
																			break 'b115;
																		}
																	}
																} else {
																	v572 = 0u32;
																	break 'b115;
																}
															} else {
																v572 = 0u32;
																break 'b115;
															}
														}
														(((v42.wrapping_add((((v421 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v572);
														break 'b107;
													} else {
														break 'b107;
													}
												}
												v547 = fla(cx.fp as u64 + 94976, 8);
												v551 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v420, 4);
												v552 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v551, v552), v417), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v556 = fla(cx.fp as u64 + 94980, 8);
												v560 = (((v42.wrapping_add((((v421 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v560 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b112;
											}
										}
										v513 = fla(cx.fp as u64 + 94976, 8);
										v514 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v9, 8);
										break 'b67;
									}
								}
							}
						}
						'b86: {
							v465 = fla(cx.fp as u64 + 96256, 8);
							v466 = fla(cx.fp as u64 + 92416, 8);
							cpy(at((cx.fp as u64 + 92416), iota(0), 8), at((cx.fp as u64 + 96256), iota(0), 8), &v9, 8);
							cpy(at((cx.fp as u64 + 92160), iota(0), 8), at((cx.fp as u64 + 92416), iota(0), 8), &v9, 8);
							v469 = any(&v410);
							if v469 {
								v591 = ld_u32(((cx.fp as u64 + 92160)) as *const u8, iota(0), 8);
								{ let i = words1(v413); stj_u32(v410, add_r(splat(v407 as u32), v591), |j| ((0u64.wrapping_add((v223 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b86;
							} else {
								break 'b86;
							}
						}
						v596 = fla(cx.fp as u64 + 92164, 8);
						v597 = ld_u32(((cx.fp as u64 + 92164)) as *const u8, iota(0), 8);
						v598 = (((cx.fp as u64 + 92164).wrapping_add(first(&v9) as u64 * 8)) as *const u32).read_unaligned();
						v599 = v407.wrapping_add(v598);
						v600 = v406.wrapping_add(v88);
						if ((v600 < v228)) {
							(v406, v407) = (v600, v599);
							continue 'l39;
						} else {
							v424 = v599;
							break 'b40;
						}
					}
				} else {
					v424 = 0u32;
					break 'b40;
				}
			}
			'b54: {
				v425 = cne_r(v87, splat(0u32 as u32));
				v426 = v425;
				v427 = bic_r(v9, v426);
				v428 = any(&v427);
				if v428 {
					v605 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v606 = (((cx.fp as u64 + 85504).wrapping_add(first(&v427) as u64 * 64)) as *const u64).read_unaligned();
					v607 = ld_u32(((cx.fp as u64 + 85532)) as *const u8, iota(0), 64);
					v608 = (((cx.fp as u64 + 85532).wrapping_add(first(&v427) as u64 * 64)) as *const u32).read_unaligned();
					v609 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
					v610 = (((cx.fp as u64 + 85516).wrapping_add(first(&v427) as u64 * 64)) as *const u32).read_unaligned();
					(((v606.wrapping_add(((v608.wrapping_add(4u32.wrapping_mul(v610)) as u64))) as u64)) as *mut u32).write_unaligned(v221);
					v616 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v617 = (((cx.fp as u64 + 85504).wrapping_add(first(&v427) as u64 * 64)) as *const u64).read_unaligned();
					v618 = ld_u32(((cx.fp as u64 + 85536)) as *const u8, iota(0), 64);
					v619 = (((cx.fp as u64 + 85536).wrapping_add(first(&v427) as u64 * 64)) as *const u32).read_unaligned();
					v620 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
					v621 = (((cx.fp as u64 + 85516).wrapping_add(first(&v427) as u64 * 64)) as *const u32).read_unaligned();
					(((v617.wrapping_add(((v619.wrapping_add(4u32.wrapping_mul(v621)) as u64))) as u64)) as *mut u32).write_unaligned(v424);
					v627 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v628 = (((cx.fp as u64 + 85504).wrapping_add(first(&v427) as u64 * 64)) as *const u64).read_unaligned();
					(((v628.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v221);
					v631 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v632 = (((cx.fp as u64 + 85504).wrapping_add(first(&v427) as u64 * 64)) as *const u64).read_unaligned();
					(((v632.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v424);
					v635 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v636 = (((cx.fp as u64 + 85504).wrapping_add(first(&v427) as u64 * 64)) as *const u64).read_unaligned();
					v637 = fla(cx.fp as u64 + 85552, 64);
					v638 = ld_u32(((cx.fp as u64 + 85552)) as *const u8, iota(0), 64);
					v639 = (((cx.fp as u64 + 85552).wrapping_add(first(&v427) as u64 * 64)) as *const u32).read_unaligned();
					(((v636.wrapping_add(((v639.wrapping_add(4u32.wrapping_mul(v221)) as u64))) as u64)) as *mut u32).write_unaligned(v424);
					break 'b54;
				} else {
					break 'b54;
				}
			}
			'b70: {
				if v428 {
					cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v427, 64);
					v649 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v650 = (((cx.fp as u64 + 85504).wrapping_add(first(&v427) as u64 * 64)) as *const u64).read_unaligned();
					v652 = (((v650.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v654 = bsl_r(v427, splat(if ((v652 != 0u32)) { u32::MAX } else { 0 }), v425);
					v657 = v654;
					break 'b70;
				} else {
					v657 = v425;
					break 'b70;
				}
			}
			v658 = v657;
			v659 = bic_r(v9, v658);
			v660 = any(&v659);
			if v660 {
				v662 = fla(cx.fp as u64 + 29376, 216);
				v663 = ld_u64(((cx.fp as u64 + 29376)) as *const u8, iota(0), 216);
				v664 = (((cx.fp as u64 + 29376).wrapping_add(first(&v659) as u64 * 216)) as *const u64).read_unaligned();
				v666 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v667 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v89, v666);
				v669 = (((v106.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v671 = i966cff667aeceeac(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v664, v667, v669, v190.wrapping_add(432u64));
				if ((!v671)) {
					cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v659, 64);
					v676 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v677 = (((cx.fp as u64 + 85504).wrapping_add(first(&v659) as u64 * 64)) as *const u64).read_unaligned();
					{ let a = [(v677.wrapping_add(8u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); let b = bits(&v659); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					return;
				} else {
					if v660 {
						'b116: {
							v682 = fla(cx.fp as u64 + 47360, 104);
							v684 = (((v103.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v685 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v89, v684);
							cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v659, 64);
							v687 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
							v688 = (((cx.fp as u64 + 85504).wrapping_add(first(&v659) as u64 * 64)) as *const u64).read_unaligned();
							v690 = (((v688.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v691 = fla(cx.fp as u64 + 50688, 104);
							v693 = splat(if ((v685 == v685)) { u32::MAX } else { 0 });
							v694 = bic_r(v659, v693);
							v695 = (l64(v161)[first(&v659)] as u64);
							v697 = eq64(v161, splat64(v695 as u64));
							v698 = bic_r(v659, v697);
							v699 = orr_r(v694, v698);
							v700 = any(&v699);
							if v700 {
								i3b6b2e2f49651e66(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, splat64(v685 as u64), v161, splat(v690 as u32));
								v704 = fla(cx.fp as u64 + 111616, 104);
								cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 111616), iota(0), 104), &v659, 104);
								break 'b116;
							} else {
								ibfbfddc268d6d981(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v685, v695, v690);
								v708 = fla(cx.fp as u64 + 111616, 104);
								cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 111616), iota(0), 104), &v659, 104);
								break 'b116;
							}
						}
						'b126: {
							cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v659, 104);
							i4fdbd6430f91b755(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v161, v167, v190, v682, 2u32, v114);
							v713 = v114.wrapping_add(360u64);
							v714 = (((v713 as u64)) as *const u32).read_unaligned();
							v715 = (v714 != 0u32);
							if v715 {
								v723 = splat(if v715 { u32::MAX } else { 0 });
								break 'b126;
							} else {
								v719 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v721 = bsl_r(v659, splat(if ((v719 != 0u32)) { u32::MAX } else { 0 }), splat(if v715 { u32::MAX } else { 0 }));
								v723 = v721;
								break 'b126;
							}
						}
						'b135: {
							v725 = (words1(and_r(v723, splat(1)))[first(&v659)] as i32);
							if ((!((v725 != 0)))) {
								'b136: {
									v729 = fla(cx.fp as u64 + 54016, 480);
									v730 = any(&v698);
									if v730 {
										ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v161, splat64(v190 as u64));
										v737 = fla(cx.fp as u64 + 122880, 480);
										cpy(at((cx.fp as u64 + 54016), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v659, 480);
										break 'b136;
									} else {
										ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v695, v190);
										v741 = fla(cx.fp as u64 + 122880, 480);
										cpy(at((cx.fp as u64 + 54016), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v659, 480);
										break 'b136;
									}
								}
								i43b60b1d62b91c5a(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v190, v729, v114);
								break 'b135;
							} else {
								break 'b135;
							}
						}
						'b139: {
							v733 = (((v713 as u64)) as *const u32).read_unaligned();
							v734 = (v733 != 0u32);
							if v734 {
								v752 = splat(if v734 { u32::MAX } else { 0 });
								break 'b139;
							} else {
								v748 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v750 = bsl_r(v659, splat(if ((v748 != 0u32)) { u32::MAX } else { 0 }), splat(if v734 { u32::MAX } else { 0 }));
								v752 = v750;
								break 'b139;
							}
						}
						v754 = (words1(and_r(v752, splat(1)))[first(&v659)] as i32);
						if ((!((v754 != 0)))) {
							'b144: {
								v758 = fla(cx.fp as u64 + 69376, 480);
								v759 = any(&v698);
								if v759 {
									ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v161, splat64(v190 as u64));
									v763 = fla(cx.fp as u64 + 122880, 480);
									cpy(at((cx.fp as u64 + 69376), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v659, 480);
									break 'b144;
								} else {
									ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v695, v190);
									v767 = fla(cx.fp as u64 + 122880, 480);
									cpy(at((cx.fp as u64 + 69376), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v659, 480);
									break 'b144;
								}
							}
							i8959eb32feef5362(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v659, v161, v190, v758, v114);
							return;
						} else {
							return;
						}
					} else {
						return;
					}
				}
			} else {
				return;
			}
		}
	}
}

