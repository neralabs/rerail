//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `drop_parts_drop_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb76df812e0d5f0a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idba1a422415b611a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v6 = fla(cx.fp as u64 + 6400, 352);
	v7 = fla(cx.fp as u64 + 17664, 352);
	i09b12fcc914a4d7b(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, a0, a1);
	v9 = fla(cx.fp as u64 + 57856, 352);
	cpyb((cx.fp as u64 + 17664), (cx.fp as u64 + 57856), &v0, 352);
	cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 17664), &v0, 352);
	v12 = fla(cx.fp as u64 + 6700, 352);
	{ let i = words1(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64 + 6700)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 6680, 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64 + 6680)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6664, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64 + 6664)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 29184, 352);
	cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 6400), &v0, 352);
	return ;
}

/// `part_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbb2f93e37dcd6dd(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 2304, 24);
	v8 = lda_u64(a0, v0);
	v9 = add64(a0, splat64(56u64 as u64));
	v10 = lda_u32(v9, v0);
	v15 = lda_u32(add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 2308, 24);
	v18 = lda_u64(a0, v0);
	v19 = lda_u32(v9, v0);
	v25 = lda_u32(add64(v18, cat_w(add_r(v19, mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64 + 2308)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 2312, 24);
	v28 = lda_u64(a0, v0);
	v29 = add64(a0, splat64(48u64 as u64));
	v30 = lda_u32(v29, v0);
	v31 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v36 = lda_u32(add64(v28, cat_w(add_r(v30, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v36, |j| (((cx.fp as u64 + 2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 2316, 24);
	v39 = lda_u64(a0, v0);
	v40 = lda_u32(v29, v0);
	v41 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v46 = lda_u32(add64(v39, cat_w(add_r(v40, mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 1]))), v0);
	v47 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v46, v47), |j| (((cx.fp as u64 + 2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v50 = fla(cx.fp as u64 + 2320, 24);
	v51 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v52 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v53 = sub_r(v51, v52);
	v54 = ld_u32(((cx.fp as u64 + 2316)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v53, v54), |j| (((cx.fp as u64 + 2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v57 = fla(cx.fp as u64 + 2324, 24);
	v58 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v59 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v58, v59), |j| (((cx.fp as u64 + 2324)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v62 = fla(cx.fp as u64 + 3072, 24);
	cpyb((cx.fp as u64 + 3072), (cx.fp as u64 + 2304), &v0, 24);
	return ;
}

/// `wv_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbc6fffd95c03b36(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<1>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v44: u32;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v66: u32;
	let mut v57: u32;
	let mut v64: u32;
	let mut v80: R<1>;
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
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 1])));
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
				{ let i = words1(v29); stj_u32(v2, splat(v66 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v44 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v37.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
	{ let i = words1(v34); stj_u32(v2, mul_r(splat(((v44 as i32)) as u32), a4), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words1(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `replace_rows_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc1ec176551623c2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i82141349528a2365(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_size_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc2e2f4a0b702852(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc66d52ea67899bf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	v0 = k;
	v7 = add_r(a3, a4);
	v8 = add_r(a3, splat(1u32 as u32));
	v10 = clt_r(v7, v8);
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, v8);
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, v8);
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, v8);
}

/// `packed_perm`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc6ced3f5c43f40c(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v45: R<1>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v36: R<1>;
	let mut v60: R<1>;
	v5 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v11 = 0u64;
	v16 = (((40u32 & ((!7u32)))) as i64);
	v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
	v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	(v28, v29, v30, v31) = (v5, splat(0u32 as u32), splat64(v11 as u64), v9);
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(v29, splat(v26 as u32));
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v45 = mul_r(v29, splat(200u32 as u32));
					v47 = add64(splat64(v24 as u64), cat_w(v45, R([vdupq_n_u32(0); 1])));
					v49 = ld_u32((0u64.wrapping_add((v24 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v41, v45), 1);
					v51 = ceq_r(v49, a1);
					v52 = and_r(v41, v51);
					v53 = bsl_w(v52, v47, v30);
					v54 = orr_r(v31, v52);
					v55 = bic_r(v41, v54);
					v56 = any(&v55);
					if v56 {
						v60 = bsl_r(v55, add_r(v29, splat(1u32 as u32)), v29);
						(v28, v29, v30, v31) = (v55, v60, v53, v54);
						continue 'l1;
					} else {
						(v34, v35) = (v54, v53);
						break 'b6;
					}
				} else {
					(v34, v35) = (v31, v30);
					break 'b6;
				}
			} else {
				(v34, v35) = (v31, v30);
				break 'b6;
			}
		}
		v36 = bic_r(v5, v34);
		return bsl_w(v36, splat64(0u64 as u64), v35);
	}
}

/// `state_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc8379d0c001cb8b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = i95bdbb76c05aadb0(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
			v12 = cne_r(v11, splat(4294967295u32 as u32));
			v13 = v12;
			v14 = and_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla(cx.fp as u64 + 6400, 80);
					v22 = (l64(a0)[first(&v14)] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, a0, v11);
						v30 = fla(cx.fp as u64 + 18432, 80);
						cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 18432), &v14, 80);
						break 'b8;
					} else {
						ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, v22, v11);
						v34 = fla(cx.fp as u64 + 18432, 80);
						cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 18432), &v14, 80);
						break 'b8;
					}
				}
				v37 = i046722b7e0aebb53(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, a0, a1, v11, v21, a2);
				v38 = bsl_r(v14, v37, v12);
				v19 = v38;
				break 'b5;
			} else {
				v19 = v12;
				break 'b5;
			}
		} else {
			v17 = i8ff46233f560799b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1, a2);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `rl_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcde100b57c7f08d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v41: R<2>;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: u64;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = i3f9fc8ac75cf5e29(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i6feb94ca465e612e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, a3, a4);
			v27 = fla(cx.fp as u64 + 15616, 80);
			ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, v26);
			v29 = fla(cx.fp as u64 + 27648, 80);
			cpyb((cx.fp as u64 + 15616), (cx.fp as u64 + 27648), &v23, 80);
			v31 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, v27, splat(a4 as u32), v20);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b10: {
				if v37 {
					(v43, v44) = (0u32, splat64(v10 as u64));
					'l9: loop {
						v45 = fla(cx.fp as u64 + 7168, 32);
						v47 = ((v43 as u64)).wrapping_mul(8u64);
						v48 = add64(v45, splat64(v47 as u64));
						v49 = 11u32.wrapping_add(v43);
						v50 = i6feb94ca465e612e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, a3, a4);
						v51 = fla(cx.fp as u64 + 15616, 80);
						ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, v50);
						v53 = fla(cx.fp as u64 + 27648, 80);
						cpyb((cx.fp as u64 + 15616), (cx.fp as u64 + 27648), &v36, 80);
						v55 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, v51, splat(a4 as u32), splat(v49 as u32));
						v56 = bsl_w(v36, v55, v44);
						{ let i = words1(iota(0)); stj_u64(v36, v56, |j| (((cx.fp as u64 + 7168).wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v37 {
							v79 = v43.wrapping_add(1u32);
							if v37 {
								if ((v79 < 4u32)) {
									(v43, v44) = (v79, v56);
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v62 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v65 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v36, v62), 1);
			v66 = fla(cx.fp as u64 + 7168, 32);
			v67 = fla(cx.fp as u64 + 8192, 12);
			v68 = i82845bb43f5d7793(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v36, splat64(a0 as u64), v65, v66, v67);
			v70 = ceq_r(v68, R([vdupq_n_u32(0); 1]));
			v71 = and_r(v36, v70);
			v72 = bsl_w(v71, splat64((0i64 as i64) as u64), v35);
			v73 = orr_r(v34, v71);
			v74 = bic_r(v36, v73);
			v75 = any(&v74);
			if v75 {
				v87 = ld_u32(((cx.fp as u64 + 8192)) as *const u8, iota(0), 12);
				v88 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v74, a0, v87);
				v89 = fla(cx.fp as u64 + 8196, 12);
				v90 = ld_u32(((cx.fp as u64 + 8196)) as *const u8, iota(0), 12);
				v94 = lda_u32(add64(v88, cat_w(add_r(v90, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v74);
				v96 = bsl_w(v74, cat_w(v94, R([vdupq_n_u32(0); 1])), v72);
				v41 = v96;
				break 'b8;
			} else {
				v41 = v72;
				break 'b8;
			}
		} else {
			v41 = v35;
			break 'b8;
		}
	}
	return v41;
}

/// `sk_decode_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd3455601c6fc610(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> bool {
	let mut v12: R<1>;
	let mut v18: R<1>;
	let mut v23: u8;
	let mut v25: bool;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v68: u8;
	let mut v60: u64;
	let mut v61: u32;
	let mut v66: u8;
	let mut v77: bool;
	let mut v73: u32;
	let mut v74: u32;
	let mut v90: u8;
	let mut v82: u64;
	let mut v83: u32;
	let mut v88: u8;
	let mut v91: u32;
	let mut v93: u64;
	let mut v96: u32;
	let mut v97: u8;
	let mut v98: u64;
	let mut v100: u64;
	let mut v101: u32;
	let mut v102: u32;
	let mut v110: u8;
	let mut v108: bool;
	let mut v112: bool;
	let mut v114: u64;
	let mut v115: u32;
	let mut v120: u8;
	let mut v123: u32;
	let mut v131: u32;
	let mut v132: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: i64;
	let mut v152: u32;
	let mut v148: u64;
	let mut v149: bool;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v208: u64;
	let mut v209: u64;
	let mut v211: u64;
	let mut v213: i64;
	let mut v169: bool;
	let mut v174: u32;
	let mut v230: u32;
	let mut v306: u64;
	let mut v311: R<1>;
	let mut v312: u64;
	let mut v313: bool;
	let mut v314: bool;
	let mut v315: R<1>;
	let mut v459: u32;
	let mut v461: bool;
	let mut v464: bool;
	let mut v175: u64;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: u64;
	let mut v182: u64;
	let mut v184: i64;
	let mut v190: u64;
	let mut v191: u64;
	let mut v194: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v231: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v245: R<1>;
	let mut v246: u64;
	let mut v247: u64;
	let mut v248: bool;
	let mut v249: R<1>;
	let mut v316: bool;
	let mut v465: bool;
	let mut v237: u32;
	let mut v250: bool;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v390: u32;
	let mut v405: R<1>;
	let mut v406: u64;
	let mut v407: u64;
	let mut v408: bool;
	let mut v409: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v329: u64;
	let mut v330: i64;
	let mut v331: u64;
	let mut v333: i64;
	let mut v334: bool;
	let mut v338: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v391: u64;
	let mut v410: bool;
	let mut v263: u64;
	let mut v265: u64;
	let mut v266: bool;
	let mut v268: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v349: u64;
	let mut v397: u32;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v279: u64;
	let mut v280: u64;
	let mut v283: u64;
	let mut v286: u64;
	let mut v289: u64;
	let mut v290: u64;
	let mut v358: bool;
	let mut v423: u64;
	let mut v425: u64;
	let mut v426: bool;
	let mut v428: bool;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v355: bool;
	let mut v439: u64;
	let mut v442: u64;
	let mut v443: u64;
	let mut v297: u64;
	let mut v450: u64;
	let mut v366: u64;
	let mut v367: u64;
	let mut v368: i64;
	let mut v369: u64;
	let mut v377: u64;
	'b3: {
		v12 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v23 = 0u8;
		v25 = false;
		v42 = (cx.fp as u64 + 1280);
		core::ptr::write_bytes((v42 as u64) as *mut u8, 0, 24);
		(((v42 as u64)) as *mut u64).write_unaligned(a1);
		v45 = (cx.fp as u64 + 1288);
		(((v45 as u64)) as *mut u32).write_unaligned(a2);
		v47 = (cx.fp as u64 + 1292);
		(((v47 as u64)) as *mut u32).write_unaligned(a3);
		v49 = (cx.fp as u64 + 1296);
		(((v49 as u64)) as *mut u8).write_unaligned((true as u8));
		v51 = v42.wrapping_add(8u64);
		v52 = (((v51 as u64)) as *const u32).read_unaligned();
		v53 = v42.wrapping_add(12u64);
		v54 = (((v53 as u64)) as *const u32).read_unaligned();
		if ((v52 >= v54)) {
			(((v42.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
			v68 = 0u8;
			break 'b3;
		} else {
			v60 = (((v42 as u64)) as *const u64).read_unaligned();
			v61 = (((v51 as u64)) as *const u32).read_unaligned();
			(((v51 as u64)) as *mut u32).write_unaligned(v61.wrapping_add(1u32));
			v66 = (((v60.wrapping_add(((v61 as u64))) as u64)) as *const u8).read_unaligned();
			v68 = v66;
			break 'b3;
		}
	}
	'b6: {
		if ((((v68 as u32)) != 1u32)) {
			v77 = false;
			break 'b6;
		} else {
			'b9: {
				v73 = (((v51 as u64)) as *const u32).read_unaligned();
				v74 = (((v53 as u64)) as *const u32).read_unaligned();
				if ((v73 >= v74)) {
					(((v42.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
					v90 = 0u8;
					break 'b9;
				} else {
					v82 = (((v42 as u64)) as *const u64).read_unaligned();
					v83 = (((v51 as u64)) as *const u32).read_unaligned();
					(((v51 as u64)) as *mut u32).write_unaligned(v83.wrapping_add(1u32));
					v88 = (((v82.wrapping_add(((v83 as u64))) as u64)) as *const u8).read_unaligned();
					v90 = v88;
					break 'b9;
				}
			}
			v91 = (v90 as u32);
			icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, a0);
			v93 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, v42);
			(((a0 as u64)) as *mut u64).write_unaligned(v93);
			(v96, v97) = (0u32, v23);
			'l10: loop {
				'b13: {
					v98 = a0.wrapping_add(80u64);
					v100 = v98.wrapping_add(((v96 as u64)));
					v101 = (((v51 as u64)) as *const u32).read_unaligned();
					v102 = (((v53 as u64)) as *const u32).read_unaligned();
					if ((v101 >= v102)) {
						(((v42.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
						v110 = 0u8;
						break 'b13;
					} else {
						v108 = any(&v12);
						if v108 {
							v114 = (((v42 as u64)) as *const u64).read_unaligned();
							v115 = (((v51 as u64)) as *const u32).read_unaligned();
							(((v51 as u64)) as *mut u32).write_unaligned(v115.wrapping_add(1u32));
							v120 = (((v114.wrapping_add(((v115 as u64))) as u64)) as *const u8).read_unaligned();
							v110 = v120;
							break 'b13;
						} else {
							v110 = v97;
							break 'b13;
						}
					}
				}
				'b20: {
					(((v100 as u64)) as *mut u8).write_unaligned(v110);
					v112 = any(&v12);
					if v112 {
						v123 = v96.wrapping_add(1u32);
						if v112 {
							if ((v123 < 256u32)) {
								(v96, v97) = (v123, v110);
								continue 'l10;
							} else {
								v131 = 0u32;
								break 'b20;
							}
						} else {
							v131 = 0u32;
							break 'b20;
						}
					} else {
						v131 = 0u32;
						break 'b20;
					}
				}
				'l20: loop {
					'b27: {
						v132 = a0.wrapping_add(336u64);
						v135 = v132.wrapping_add((((v131 as u64)).wrapping_mul(4u64)));
						v136 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, v42);
						v138 = (((v136 as u64)) as u64);
						v140 = (v138.wrapping_shr(1u64 as u32) as i64);
						(((v135 as u64)) as *mut i32).write_unaligned(((((v140 ^ (((((v138 & 1u64)) as i64)).wrapping_neg()))) as i32)));
						if v112 {
							v152 = v131.wrapping_add(1u32);
							if v112 {
								if ((v152 < 256u32)) {
									v131 = v152;
									continue 'l20;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v148 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, v42);
					v149 = ((((v49 as u64)) as *const u8).read_unaligned() != 0);
					if ((!v149)) {
						v77 = false;
						break 'b6;
					} else {
						'b38: {
							if ((v91 == 0u32)) {
								if ((v148 > 64u64)) {
									(v167, v168) = (v18, false);
									break 'b38;
								} else {
									if ((0u64 < v148)) {
										v174 = 0u32;
										'l47: loop {
											v175 = a0.wrapping_add(1360u64);
											v178 = v175.wrapping_add((((v174 as u64)).wrapping_mul(16u64)));
											v179 = v178.wrapping_add(0u64);
											v180 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, v42);
											v182 = (((v180 as u64)) as u64);
											v184 = (v182.wrapping_shr(1u64 as u32) as i64);
											(((v179 as u64)) as *mut i64).write_unaligned(((v184 ^ (((((v182 & 1u64)) as i64)).wrapping_neg()))));
											v190 = v178.wrapping_add(8u64);
											v191 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, v42);
											(((v190 as u64)) as *mut i64).write_unaligned(((v191 as i64)));
											v194 = a0.wrapping_add(16u64);
											v195 = v174.wrapping_add(1u32);
											v196 = (v195 as u64);
											(((v194 as u64)) as *mut u64).write_unaligned(v196);
											if v112 {
												if v112 {
													if ((v196 < v148)) {
														v174 = v195;
														continue 'l47;
													} else {
														(v167, v168) = (v12, v25);
														break 'b38;
													}
												} else {
													(v167, v168) = (v12, v25);
													break 'b38;
												}
											} else {
												(v167, v168) = (v12, v25);
												break 'b38;
											}
										}
									} else {
										(v167, v168) = (v12, v25);
										break 'b38;
									}
								}
							} else {
								if ((v91 == 1u32)) {
									'b49: {
										v208 = a0.wrapping_add(24u64);
										v209 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v12, v42);
										v211 = (((v209 as u64)) as u64);
										v213 = (v211.wrapping_shr(1u64 as u32) as i64);
										(((v208 as u64)) as *mut i64).write_unaligned(((v213 ^ (((((v211 & 1u64)) as i64)).wrapping_neg()))));
										if ((!a4)) {
											v230 = 0u32;
											'l48: loop {
												v231 = a0.wrapping_add(2384u64);
												(((v231.wrapping_add((((v230 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
												if v112 {
													v237 = v230.wrapping_add(1u32);
													if v112 {
														if ((v237 < 4096u32)) {
															v230 = v237;
															continue 'l48;
														} else {
															break 'b49;
														}
													} else {
														break 'b49;
													}
												} else {
													break 'b49;
												}
											}
										} else {
											break 'b49;
										}
									}
									v225 = a0.wrapping_add(32u64);
									v226 = a0.wrapping_add(40u64);
									(((v226 as u64)) as *mut u64).write_unaligned(0u64);
									(((v225 as u64)) as *mut u64).write_unaligned(0u64);
									(v245, v246, v247, v248, v249) = (v12, 0u64, 0u64, v25, v18);
									'l58: loop {
										'b80: {
											v250 = any(&v245);
											if v250 {
												v258 = splat(if ((v246 < v148)) { u32::MAX } else { 0 });
												v259 = and_r(v245, v258);
												v260 = any(&v259);
												if v260 {
													'b100: {
														v263 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v259, v42);
														v265 = if any(&v259) { v247.wrapping_add(v263) } else { v247 };
														v266 = (v246 > 0u64);
														v268 = (v266 & ((v263 == 0u64)));
														v271 = splat(if ((v268 | ((v265 >= 4096u64)))) { u32::MAX } else { 0 });
														v272 = and_r(v259, v271);
														v273 = if any(&v272) { false } else { v248 };
														v274 = orr_r(v249, v272);
														v275 = bic_r(v259, v274);
														v276 = any(&v275);
														if v276 {
															v279 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v275, v42);
															v280 = a0.wrapping_add(2384u64);
															v283 = v280.wrapping_add((((v265 as u64)).wrapping_mul(4u64)));
															(((v283 as u64)) as *mut u32).write_unaligned(((v279 as u32)));
															v286 = (((v225 as u64)) as *const u64).read_unaligned();
															(((v225 as u64)) as *mut u64).write_unaligned(v286.wrapping_add(1u64));
															v289 = v279.wrapping_mul(v279);
															v290 = (((v226 as u64)) as *const u64).read_unaligned();
															(((v226 as u64)) as *mut u64).write_unaligned(v290.wrapping_add(v289));
															break 'b100;
														} else {
															break 'b100;
														}
													}
													if v276 {
														v297 = if any(&v275) { v246.wrapping_add(1u64) } else { v246 };
														(v245, v246, v247, v248, v249) = (v275, v297, v265, v273, v274);
														continue 'l58;
													} else {
														(v252, v253) = (v274, v273);
														break 'b80;
													}
												} else {
													(v252, v253) = (v249, v248);
													break 'b80;
												}
											} else {
												(v252, v253) = (v249, v248);
												break 'b80;
											}
										}
										v254 = bic_r(v12, v252);
										v255 = any(&v254);
										if v255 {
											(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
											(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
											(v167, v168) = (v254, v253);
											break 'b38;
										} else {
											(v167, v168) = (v254, v253);
											break 'b38;
										}
									}
								} else {
									if ((v91 == 2u32)) {
										v306 = (cx.fp as u64 + 2560);
										{ let f = [(v42 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v306 as u64) as *mut u8, 24); }
										(v311, v312, v313, v314, v315) = (v12, 0u64, v25, v25, v18);
										'l50: loop {
											'b71: {
												v316 = any(&v311);
												if v316 {
													v324 = splat(if ((v312 < v148)) { u32::MAX } else { 0 });
													v325 = and_r(v311, v324);
													v326 = any(&v325);
													if v326 {
														v329 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v325, v42);
														v330 = (v329 as i64);
														v331 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v325, v42);
														v333 = (((v330 as u64)) as i64);
														v334 = (v333 >= (0i64 as i64));
														v338 = if any(&v325) { ((v334 & ((((v333 as u64)) < 4294967296u64)))) } else { v313 };
														v340 = splat(if ((!v338)) { u32::MAX } else { 0 });
														v341 = and_r(v325, v340);
														v342 = if any(&v341) { false } else { v314 };
														v343 = orr_r(v315, v341);
														v344 = bic_r(v325, v343);
														v345 = any(&v344);
														if v345 {
															v349 = if any(&v344) { v312.wrapping_add(1u64) } else { v312 };
															(v311, v312, v313, v314, v315) = (v344, v349, v338, v342, v343);
															continue 'l50;
														} else {
															(v318, v319) = (v343, v342);
															break 'b71;
														}
													} else {
														(v318, v319) = (v315, v314);
														break 'b71;
													}
												} else {
													(v318, v319) = (v315, v314);
													break 'b71;
												}
											}
											v320 = bic_r(v12, v318);
											v321 = any(&v320);
											if v321 {
												'b101: {
													if ((v148 > 1024u64)) {
														break 'b101;
													} else {
														v358 = ((((v49 as u64)) as *const u8).read_unaligned() != 0);
														if ((!v358)) {
															break 'b101;
														} else {
															if v321 {
																i86ed16562d52500d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v320, a0);
																if v321 {
																	if ((0u64 < v148)) {
																		v366 = 0u64;
																		'l121: loop {
																			v367 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v320, v306);
																			v368 = (v367 as i64);
																			v369 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v320, v306);
																			ife6ac61744a9c5a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v320, a0, v368, v369);
																			if v321 {
																				v377 = v366.wrapping_add(1u64);
																				if v321 {
																					if ((v377 < v148)) {
																						v366 = v377;
																						continue 'l121;
																					} else {
																						(v167, v168) = (v320, v319);
																						break 'b38;
																					}
																				} else {
																					(v167, v168) = (v320, v319);
																					break 'b38;
																				}
																			} else {
																				(v167, v168) = (v320, v319);
																				break 'b38;
																			}
																		}
																	} else {
																		(v167, v168) = (v320, v319);
																		break 'b38;
																	}
																} else {
																	(v167, v168) = (v320, v319);
																	break 'b38;
																}
															} else {
																(v167, v168) = (v320, v319);
																break 'b38;
															}
														}
													}
												}
												v355 = if any(&v320) { false } else { v319 };
												(v167, v168) = (v18, v355);
												break 'b38;
											} else {
												(v167, v168) = (v320, v319);
												break 'b38;
											}
										}
									} else {
										if ((v91 == 3u32)) {
											'b73: {
												if ((!a4)) {
													v390 = 0u32;
													'l72: loop {
														v391 = a0.wrapping_add(51536u64);
														(((v391.wrapping_add((((v390 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v112 {
															v397 = v390.wrapping_add(1u32);
															if v112 {
																if ((v397 < 8192u32)) {
																	v390 = v397;
																	continue 'l72;
																} else {
																	(v405, v406, v407, v408, v409) = (v12, 0u64, 0u64, v25, v18);
																	break 'b73;
																}
															} else {
																(v405, v406, v407, v408, v409) = (v12, 0u64, 0u64, v25, v18);
																break 'b73;
															}
														} else {
															(v405, v406, v407, v408, v409) = (v12, 0u64, 0u64, v25, v18);
															break 'b73;
														}
													}
												} else {
													(v405, v406, v407, v408, v409) = (v12, 0u64, 0u64, v25, v18);
													break 'b73;
												}
											}
											'l73: loop {
												'b99: {
													v410 = any(&v405);
													if v410 {
														v418 = splat(if ((v406 < v148)) { u32::MAX } else { 0 });
														v419 = and_r(v405, v418);
														v420 = any(&v419);
														if v420 {
															'b114: {
																v423 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v419, v42);
																v425 = if any(&v419) { v407.wrapping_add(v423) } else { v407 };
																v426 = (v406 > 0u64);
																v428 = (v426 & ((v423 == 0u64)));
																v431 = splat(if ((v428 | ((v425 >= 8192u64)))) { u32::MAX } else { 0 });
																v432 = and_r(v419, v431);
																v433 = if any(&v432) { false } else { v408 };
																v434 = orr_r(v409, v432);
																v435 = bic_r(v419, v434);
																v436 = any(&v435);
																if v436 {
																	v439 = a0.wrapping_add(51536u64);
																	v442 = v439.wrapping_add((((v425 as u64)).wrapping_mul(4u64)));
																	v443 = ie604df8e229baa9f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v435, v42);
																	(((v442 as u64)) as *mut u32).write_unaligned(((v443 as u32)));
																	break 'b114;
																} else {
																	break 'b114;
																}
															}
															if v436 {
																v450 = if any(&v435) { v406.wrapping_add(1u64) } else { v406 };
																(v405, v406, v407, v408, v409) = (v435, v450, v425, v433, v434);
																continue 'l73;
															} else {
																(v412, v413) = (v434, v433);
																break 'b99;
															}
														} else {
															(v412, v413) = (v409, v408);
															break 'b99;
														}
													} else {
														(v412, v413) = (v409, v408);
														break 'b99;
													}
												}
												v414 = bic_r(v12, v412);
												v415 = any(&v414);
												if v415 {
													(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
													(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
													(v167, v168) = (v414, v413);
													break 'b38;
												} else {
													(v167, v168) = (v414, v413);
													break 'b38;
												}
											}
										} else {
											v77 = false;
											break 'b6;
										}
									}
								}
							}
						}
						'b53: {
							v169 = ((((base_on(&v167, (v49 as u64)) as u64)) as *const u8).read_unaligned() != 0);
							if v169 {
								v459 = (((base_on(&v167, (v45 as u64)) as u64)) as *const u32).read_unaligned();
								v461 = if any(&v167) { ((v459 == a3)) } else { v169 };
								v464 = v461;
								break 'b53;
							} else {
								v464 = v169;
								break 'b53;
							}
						}
						v465 = if any(&v167) { v464 } else { v168 };
						v77 = v465;
						break 'b6;
					}
				}
			}
		}
	}
	return v77;
}

