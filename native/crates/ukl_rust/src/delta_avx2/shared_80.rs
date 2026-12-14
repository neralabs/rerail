//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wn_rebuild`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iecda8980766bb0ee(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v44: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v95: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v85: R<1>;
	let mut v98: bool;
	let mut v86: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v100: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v101: R<1>;
	let mut v126: u32;
	let mut v92: u32;
	'b3: {
		v1 = k;
		v13 = (l64(a0)[first(&v1) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = (fp as u64).wrapping_add(1792);
			v20 = (fp as u64).wrapping_add(5632);
			ia5bdc70c760e7469(cx, fp.wrapping_add(4608), v1, a0, a3, a4, v19.wrapping_sub(v20));
			break 'b3;
		} else {
			v24 = (fp as u64).wrapping_add(1792);
			v25 = (fp as u64).wrapping_add(5632);
			i90ec9d2c8287e219(cx, fp.wrapping_add(4608), v1, v13, a3, a4, v24.wrapping_sub(v25));
			break 'b3;
		}
	}
	v29 = add_r(a3, splat(8u32 as u32));
	v30 = add64(a0, splat64(384u64 as u64));
	v31 = lda_u32(v30, v1);
	v37 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v29, mul_r(splat(8u32 as u32), v31)), splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
	(v39, v40, v41) = (v1, 0u32, splat(0u32 as u32));
	'l4: loop {
		'b9: {
			v42 = any(&v39);
			if v42 {
				v47 = clt_r(splat(v40 as u32), v37);
				v48 = and_r(v39, v47);
				v49 = any(&v48);
				if v49 {
					'b13: {
						v52 = fla((fp as u64).wrapping_add(1792), 8);
						v53 = ld_u32(((fp as u64).wrapping_add(1792)) as *const u8, iota(0), 8);
						v58 = lda_u64(add64(a0, cat_w(add_r(v53, splat(8u32.wrapping_mul(v40) as u32)), R([vdupq_n_u32(0); 1]))), v48);
						v59 = idde91e6ee16c0010(cx, fp.wrapping_add(4608), v48, a0, splat64(a1 as u64), a2, a5, a6, v58);
						v60 = add_r(v59, splat(8u32 as u32));
						v61 = lda_u32(v30, v48);
						v67 = lda_u32(add64(a0, cat_w(add_r(v60, mul_r(splat(8u32 as u32), add_r(v61, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v48);
						v69 = cgt_r(v67, splat(0u32 as u32));
						v70 = and_r(v48, v69);
						v71 = bic_r(v48, v69);
						v72 = any(&v70);
						if v72 {
							v75 = ld_u32(((fp as u64).wrapping_add(1792)) as *const u8, iota(0), 8);
							v77 = bsl_r(v70, add_r(v41, splat(1u32 as u32)), v41);
							sta_u64(add64(a0, cat_w(add_r(v75, mul_r(splat(8u32 as u32), v41)), R([vdupq_n_u32(0); 1]))), v70, v58);
							v85 = v77;
							break 'b13;
						} else {
							v85 = v41;
							break 'b13;
						}
					}
					'b21: {
						v86 = any(&v71);
						if v86 {
							i17f9672d460495ce(cx, fp.wrapping_add(4608), v71, a0, v59);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					if v49 {
						v92 = v40.wrapping_add(1u32);
						(v39, v40, v41) = (v48, v92, v85);
						continue 'l4;
					} else {
						v44 = v85;
						break 'b9;
					}
				} else {
					v44 = v41;
					break 'b9;
				}
			} else {
				v44 = v41;
				break 'b9;
			}
		}
		(v95, v96, v97) = (v1, 0u32, splat(0u32 as u32));
		'l12: loop {
			'b20: {
				v98 = any(&v95);
				if v98 {
					v110 = clt_r(splat(v96 as u32), v44);
					v111 = and_r(v95, v110);
					v112 = any(&v111);
					if v112 {
						v115 = fla((fp as u64).wrapping_add(1792), 8);
						v116 = ld_u32(((fp as u64).wrapping_add(1792)) as *const u8, iota(0), 8);
						v121 = lda_u64(add64(a0, cat_w(add_r(v116, splat(8u32.wrapping_mul(v96) as u32)), R([vdupq_n_u32(0); 1]))), v111);
						v122 = ic961a940f06ec964(cx, fp.wrapping_add(4608), v111, a0, v115, v97, v121);
						v123 = bsl_r(v111, v122, v97);
						if v112 {
							v126 = v96.wrapping_add(1u32);
							(v95, v96, v97) = (v111, v126, v123);
							continue 'l12;
						} else {
							v100 = v123;
							break 'b20;
						}
					} else {
						v100 = v97;
						break 'b20;
					}
				} else {
					v100 = v97;
					break 'b20;
				}
			}
			v101 = lda_u32(v30, v1);
			sta_u32_o(add64(a0, cat_w(add_r(add_r(v29, mul_r(splat(8u32 as u32), v101)), splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v1, v100);
			return v100;
		}
	}
}

/// `po_new_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied0d3cebe3613bfb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v18: R<1>;
	let mut v24: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v53: u32;
	'b4: {
		v0 = k;
		v9 = i6b2a276b60054545(cx, fp.wrapping_add(13312), v0, a0, a1, a3, a4);
		v10 = v9;
		v11 = and_r(v0, v10);
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = i4f285b5e2ed3700e(cx, fp.wrapping_add(13312), v12, a0, a1, a2);
			(v20, v21, v22, v23) = (v12, 0u32, splat(4294967295u32 as u32), v11);
			'l3: loop {
				'b9: {
					v24 = any(&v20);
					if v24 {
						v32 = clt_r(splat(v21 as u32), v15);
						v33 = and_r(v20, v32);
						v34 = any(&v33);
						if v34 {
							v37 = fla((fp as u64).wrapping_add(12288), 8);
							v38 = if6eb9dcf8696f13b(cx, fp.wrapping_add(13312), v33, a0, a1, a2, v21, v37);
							v39 = ceq_r(v38, splat(1u32 as u32));
							v40 = v39;
							v41 = and_r(v33, v40);
							v42 = ld64n((fp as u64).wrapping_add(12288) as u64);
							v45 = and_r(v39, eq64(v42, a3));
							v46 = and_r(v33, v45);
							v47 = bsl_r(v46, splat(v21 as u32), v22);
							v48 = orr_r(v23, v46);
							v49 = bic_r(v33, v48);
							v50 = any(&v49);
							if v50 {
								v53 = v21.wrapping_add(1u32);
								(v20, v21, v22, v23) = (v49, v53, v47, v48);
								continue 'l3;
							} else {
								(v26, v27) = (v48, v47);
								break 'b9;
							}
						} else {
							(v26, v27) = (v23, v22);
							break 'b9;
						}
					} else {
						(v26, v27) = (v23, v22);
						break 'b9;
					}
				}
				v28 = bic_r(v12, v26);
				v29 = bsl_r(v28, splat(4294967295u32 as u32), v27);
				v18 = v29;
				break 'b4;
			}
		} else {
			v18 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v18;
}

/// `src_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied5c6e6c618b82ff(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: bool, a4: u64) {
	let mut v5: R<1>;
	let mut v29: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v64: u32;
	let mut v87: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: u32;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: u32;
	let mut v114: R<1>;
	let mut v97: R<2>;
	let mut v98: u64;
	let mut v99: u64;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v5 = k;
	v29 = (fp as u64).wrapping_add(6400);
	core::ptr::copy((a0 as u64) as *const u8, (v29 as u64) as *mut u8, 176);
	v32 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v33 = i3da52405010071fc(cx, fp.wrapping_add(27136), v5, a0, v32);
	v34 = v33.wrapping_add(432u64);
	if a3 {
		'b7: {
			v37 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v38 = i3da52405010071fc(cx, fp.wrapping_add(27136), v5, a0, v37);
			v39 = v38.wrapping_add(344u64);
			v40 = (((a2 as u64)) as *const u32).read_unaligned();
			v42 = (((v38.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v38.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v42 < v44)) {
				v64 = v42;
				break 'b7;
			} else {
				v64 = v44;
				break 'b7;
			}
		}
		v65 = fla((fp as u64).wrapping_add(19968), 216);
		v66 = add64(splat64(a4 as u64), v65);
		v67 = add64(v66, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(0u64), iota(0), 216), [(v29.wrapping_add(0u64) as u64); 8], &v5, 176);
		stj_u64(v5, splat64(v38 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v34 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v39 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v40 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v64 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(212u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		return ;
	} else {
		'b8: {
			v47 = (fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v47 as u64) as *mut u8, 20);
			v49 = (((v47 as u64)) as *const u32).read_unaligned();
			v50 = (fp as u64).wrapping_add(13316);
			v51 = (((v50 as u64)) as *const u32).read_unaligned();
			v52 = (fp as u64).wrapping_add(13320);
			v53 = (((v52 as u64)) as *const u32).read_unaligned();
			v54 = (((v47 as u64)) as *const u32).read_unaligned();
			v55 = i3da52405010071fc(cx, fp.wrapping_add(27136), v5, a0, v54);
			v56 = (((v47 as u64)) as *const u32).read_unaligned();
			v57 = i3da52405010071fc(cx, fp.wrapping_add(27136), v5, a0, v56);
			v59 = (((v57.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v59 == 810440018u32)) {
				v87 = 344u32;
				break 'b8;
			} else {
				v87 = 432u32;
				break 'b8;
			}
		}
		'b12: {
			v89 = v55.wrapping_add(((v87 as u64)));
			v90 = (((v47 as u64)) as *const u32).read_unaligned();
			v91 = (((v50 as u64)) as *const u32).read_unaligned();
			if ((0u32 < v91)) {
				(v94, v95, v96) = (splat(v90 as u32), splat(0u32 as u32), 0u32);
				'l11: loop {
					v97 = fla((fp as u64).wrapping_add(14592), 80);
					v98 = (fp as u64).wrapping_add(14592);
					v99 = (fp as u64).wrapping_add(35840);
					ib98c7d81f1ec0611(cx, fp.wrapping_add(27136), v5, a0, v94, v98.wrapping_sub(v99));
					v103 = ld_u32(((fp as u64).wrapping_add(14592).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v105 = ld_u32(((fp as u64).wrapping_add(14592).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v107 = ld_u32(((fp as u64).wrapping_add(14592).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v108 = sub_r(v105, v103);
					v109 = i8af10b2a71f3417e(cx, fp.wrapping_add(27136), v5, v97);
					v111 = add_r(v95, add_r(v108, v109));
					v112 = any(&v5);
					if v112 {
						v137 = v96.wrapping_add(1u32);
						if v112 {
							v140 = (((v50 as u64)) as *const u32).read_unaligned();
							if ((v137 < v140)) {
								(v94, v95, v96) = (v107, v111, v137);
								continue 'l11;
							} else {
								v114 = v111;
								break 'b12;
							}
						} else {
							v114 = v111;
							break 'b12;
						}
					} else {
						v114 = v111;
						break 'b12;
					}
				}
			} else {
				v114 = splat(0u32 as u32);
				break 'b12;
			}
		}
		v115 = fla((fp as u64).wrapping_add(19968), 216);
		v116 = add64(splat64(a4 as u64), v115);
		v117 = add64(v116, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(0u64), iota(0), 216), [(v29.wrapping_add(0u64) as u64); 8], &v5, 176);
		stj_u64(v5, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v34 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v89 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v49 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v51 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v53 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, v114, |j| (((fp as u64).wrapping_add(19968).wrapping_add((a4 as u64)).wrapping_add(212u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		return ;
	}
}

/// `wv_win`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied80af8b37b360d3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32, a6: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v38: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v88: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v116: R<2>;
	let mut v120: R<1>;
	let mut v125: R<2>;
	let mut v128: R<1>;
	let mut v132: R<2>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	'b3: {
		v5 = k;
		v38 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v5);
		v45 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v38, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v5);
		v46 = i0f9c3232aff60ed5(cx, fp.wrapping_add(4096), v5, a0, v45, splat(a4 as u32));
		v47 = i123367bf513ba106(cx, fp.wrapping_add(4096), v5, a0, v46);
		v48 = ceq_r(v47, R([vdupq_n_u32(0); 1]));
		v49 = v48;
		v50 = bic_r(v5, v49);
		v51 = any(&v50);
		if v51 {
			v53 = ib52a040eea723ef3(cx, fp.wrapping_add(4096), v50, a0, v45);
			v55 = bsl_r(v50, ceq_r(v53, splat(0u32 as u32)), v48);
			v58 = v55;
			break 'b3;
		} else {
			v58 = v48;
			break 'b3;
		}
	}
	'b8: {
		v59 = v58;
		v60 = and_r(v5, v59);
		v61 = bic_r(v5, v60);
		v62 = any(&v61);
		if v62 {
			v64 = idb2c449feaca3ec3(cx, fp.wrapping_add(4096), v61, a0, a1, a2, a3, a4, a5);
			v65 = cne_r(v64, splat(4294967295u32 as u32));
			v67 = and_r(v65, cne_r(v64, splat(4294967294u32 as u32)));
			v69 = and_r(v67, cne_r(v64, splat(4294967293u32 as u32)));
			v73 = ceq_r(and_r(v69, cne_r(v64, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
			v74 = and_r(v61, v73);
			v75 = orr_r(v60, v74);
			v76 = bic_r(v61, v75);
			v77 = any(&v76);
			if v77 {
				v83 = lda_u32(add64(a0, splat64(520u64 as u64)), v76);
				v88 = lda_u32_o(add64(a0, cat_w(add_r(v83, mul_r(splat(4u32 as u32), v45)), R([vdupq_n_u32(0); 1]))), v76);
				v92 = lda_u32_o(add64(a0, cat_w(add_r(v88, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v76);
				v96 = lda_u32_o(add64(a0, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v76);
				v98 = R([{ let r = 0usize; vshlq_u32(and_r(v96, splat(255u32 as u32)).0[r], vdupq_n_s32(-2)) }]);
				v100 = lda_u32(add64(a0, splat64(584u64 as u64)), v76);
				v106 = lda_u32_o(add64(a0, cat_w(add_r(add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v92)), splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v76);
				v108 = add_r(v100, mul_r(splat(184u32 as u32), v106));
				v112 = lda_u32_o(add64(a0, cat_w(add_r(v46, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v76);
				sta_u32(a6, v76, R([{ let r = 0usize; vshlq_u32(and_r(v112, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))) }]));
				v116 = add64(a6, splat64(4u64 as u64));
				v120 = lda_u32_o(add64(a0, cat_w(add_r(v46, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v76);
				sta_u32(v116, v76, sub_r(v120, splat(1u32 as u32)));
				sta_u32(add64(a6, splat64(8u64 as u64)), v76, v96);
				v125 = add64(a6, splat64(12u64 as u64));
				v128 = idebbd5fad8a1e61e(cx, fp.wrapping_add(4096), v76, a1, add_r(sub_r(v96, splat(1u32 as u32)), splat(0u32 as u32)));
				sta_u32(v125, v76, v128);
				sta_u32(add64(a6, splat64(16u64 as u64)), v76, v64);
				v132 = add64(a6, splat64(20u64 as u64));
				v138 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v108, mul_r(splat(184u32 as u32), v98)), splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v76);
				sta_u32(v132, v76, v138);
				v140 = bsl_r(v76, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v80 = v140;
				break 'b8;
			} else {
				v80 = splat(if false { u32::MAX } else { 0 });
				break 'b8;
			}
		} else {
			v80 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v80;
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied8cbe4d7df182e4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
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
		v15 = (l64(a0)[first(&v7) & 7] as u64);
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
				v42 = icab006c3ae76c5e8(cx, fp.wrapping_add(1536), v28, a0);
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
			v31 = i69caaf4cae58f2c0(cx, fp.wrapping_add(0), v7, v15, a1);
			v33 = v31;
			break 'b5;
		}
	}
	return v33;
}

/// `ch_pv_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied8fff7c3dc1f294(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v13: i64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v32: u32;
	let mut v34: u32;
	let mut v38: i64;
	let mut v41: R<1>;
	let mut v42: i64;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v60: u32;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v13 = 0i64;
		v19 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v25 = ceq_r(a3, splat(4294967294u32 as u32));
		v26 = and_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v32 = (((a1.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v34 = (2147483648u32 | v19.wrapping_shl(8u32 as u32));
			v38 = (((v34 | 4u32.wrapping_mul(v32).wrapping_add(2u32))) as i64);
			(v41, v42) = (v26, v38);
			break 'b3;
		} else {
			(v41, v42) = (v6, v13);
			break 'b3;
		}
	}
	'b8: {
		v43 = bic_r(v0, v41);
		v44 = any(&v43);
		if v44 {
			'b9: {
				v46 = i798813911137675c(cx, fp.wrapping_add(10240), v43, a0, a1, a2, a3);
				v48 = cne_r(v46, splat(4294967295u32 as u32));
				v49 = and_r(v43, v48);
				v50 = any(&v49);
				if v50 {
					v55 = add_r(v46, splat(8u32 as u32));
					v58 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v49, v55), 1);
					v60 = (2147483648u32 | v19.wrapping_shl(8u32 as u32));
					v65 = bsl_w(v49, cat_w(orr_r(splat(v60 as u32), add_r(mul_r(splat(4u32 as u32), v58), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat64(v42 as u64));
					v66 = orr_r(v41, v49);
					(v69, v70) = (v66, v65);
					break 'b9;
				} else {
					(v69, v70) = (v41, splat64(v42 as u64));
					break 'b9;
				}
			}
			v71 = bic_r(v43, v69);
			v72 = any(&v71);
			if v72 {
				v74 = ia3704515e25cf298(cx, fp.wrapping_add(10240), v71, a0, v23, a3, 5u32);
				v75 = bsl_w(v71, v74, v70);
				v53 = v75;
				break 'b8;
			} else {
				v53 = v70;
				break 'b8;
			}
		} else {
			v53 = splat64(v42 as u64);
			break 'b8;
		}
	}
	return v53;
}

/// `rr_lang_name`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied9faaa5b015968c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v22: u64;
	let mut v30: u32;
	let mut v33: u32;
	let mut v36: u64;
	let mut v41: u32;
	let mut v44: u64;
	let mut v46: R<2>;
	'b3: {
		v3 = k;
		v12 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v16 = 336u32.wrapping_add(4u32.wrapping_mul(v12));
		v18 = v16.wrapping_add(4u32.wrapping_mul(v14));
		v19 = (fp as u64).wrapping_add(1536);
		core::ptr::write_bytes((v19 as u64) as *mut u8, 0, 24);
		(((v19 as u64)) as *mut u64).write_unaligned(a0);
		v22 = (fp as u64).wrapping_add(1544);
		if ((a1 > 0u32)) {
			v30 = (((a0.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v33 = v30;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	(((v22 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(v33));
	v36 = (fp as u64).wrapping_add(1548);
	v41 = (((a0.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v36 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(v41));
	v44 = (fp as u64).wrapping_add(1552);
	(((v44 as u64)) as *mut u8).write_unaligned((false as u8));
	v46 = fla((fp as u64).wrapping_add(2560), 24);
	cpy(at((fp as u64).wrapping_add(2560).wrapping_add((a2 as u64)), iota(0), 24), [(v19 as u64); 8], &v3, 24);
	return ;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedfd5060bf9ff76b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v20: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v37: R<1>;
	let mut v46: bool;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v66: R<1>;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: u64;
	let mut v143: u64;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v165: bool;
	let mut v107: bool;
	let mut v137: u32;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v167: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v168: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v190: R<1>;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v186: R<1>;
	let mut v193: bool;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v195: R<1>;
	let mut v289: R<1>;
	let mut v213: u32;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v232: R<2>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v249: R<1>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v272: bool;
	let mut v286: u32;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v283: R<1>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = ceq_r(a6, splat(4294967295u32 as u32));
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43, v44, v45) = (v32, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v46 = any(&v39);
					if v46 {
						v54 = add_r(a2, splat(8u32 as u32));
						v57 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v39, v54), 1);
						v58 = clt_r(splat(v40 as u32), v57);
						v61 = and_r(v58, clt_r(v41, splat(2u32 as u32)));
						v62 = and_r(v39, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v66 = i1fbf4fccf61dfe87(cx, fp.wrapping_add(38912), v62, v28, a3, v40);
								v69 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v40)));
								v70 = add_r(a2, splat(v69 as u32));
								v73 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v62, v70), 1);
								v74 = ceq_r(v66, splat(4294967295u32 as u32));
								v75 = cne_r(v73, splat(1u32 as u32));
								v77 = and_r(v75, cne_r(v73, splat(4u32 as u32)));
								v81 = orr_r(v74, and_r(v77, cne_r(v73, splat(5u32 as u32))));
								v82 = and_r(v62, v81);
								v83 = bic_r(v62, v82);
								v84 = bic_r(v83, v31);
								v85 = any(&v84);
								if v85 {
									'b18: {
										v89 = ceq_r(v73, splat(1u32 as u32));
										v90 = and_r(v84, v89);
										v91 = bic_r(v84, v89);
										v92 = any(&v90);
										if v92 {
											v103 = i0fb63423ff161ce3(cx, fp.wrapping_add(38912), v90, a0, v28, a3, a4, a5, v40);
											v106 = v103;
											break 'b18;
										} else {
											v106 = splat64(v20 as u64);
											break 'b18;
										}
									}
									'b28: {
										v107 = any(&v91);
										if v107 {
											v109 = add_r(v70, splat(8u32 as u32));
											v112 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v109), 1);
											v113 = cat_w(v112, R([vdupq_n_u32(0); 1]));
											v114 = add_r(v70, splat(12u32 as u32));
											v117 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v114), 1);
											v122 = bsl_w(v91, orr_r(v113, shl64(cat_w(v117, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v106);
											v125 = v122;
											break 'b28;
										} else {
											v125 = v106;
											break 'b28;
										}
									}
									v127 = ceq_r(v41, splat(0u32 as u32));
									v128 = and_r(v84, v127);
									v129 = bic_r(v84, v127);
									v130 = bsl_r(v128, v66, v42);
									v131 = bsl_w(v128, v125, v43);
									v132 = bsl_r(v129, v66, v44);
									v133 = bsl_w(v129, v125, v45);
									v135 = bsl_r(v84, add_r(v41, splat(1u32 as u32)), v41);
									(v95, v96, v97, v98, v99) = (v135, v130, v131, v132, v133);
									break 'b16;
								} else {
									(v95, v96, v97, v98, v99) = (v41, v42, v43, v44, v45);
									break 'b16;
								}
							}
							v100 = bic_r(v62, v31);
							v101 = any(&v100);
							if v101 {
								v137 = v40.wrapping_add(1u32);
								(v39, v40, v41, v42, v43, v44, v45) = (v100, v137, v95, v96, v97, v98, v99);
								continue 'l3;
							} else {
								(v48, v49, v50, v51, v52) = (v95, v96, v98, v97, v99);
								break 'b9;
							}
						} else {
							(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
							break 'b9;
						}
					} else {
						(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
						break 'b9;
					}
				}
				if v33 {
					v140 = fla((fp as u64).wrapping_add(12288), 384);
					v141 = fla((fp as u64).wrapping_add(24576), 384);
					v142 = (fp as u64).wrapping_add(24576);
					v143 = (fp as u64).wrapping_add(57344);
					if11508a1931ee4d0(cx, fp.wrapping_add(38912), v32, a0, a6, v142.wrapping_sub(v143));
					cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(24576), &v32, 384);
					v147 = fla((fp as u64).wrapping_add(12592), 384);
					stj_u32(v32, v48, |j| (((fp as u64).wrapping_add(12592)).wrapping_add(j as u64 * 384)) as *mut u8);
					v149 = fla((fp as u64).wrapping_add(12568), 384);
					v150 = cat_w(v49, R([vdupq_n_u32(0); 1]));
					stj_u64(v32, orr_r(v150, shl64(cat_w(v50, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12568)).wrapping_add(j as u64 * 384)) as *mut u8);
					v155 = fla((fp as u64).wrapping_add(12552), 384);
					stj_u64(v32, v51, |j| (((fp as u64).wrapping_add(12552)).wrapping_add(j as u64 * 384)) as *mut u8);
					v157 = fla((fp as u64).wrapping_add(12560), 384);
					stj_u64(v32, v52, |j| (((fp as u64).wrapping_add(12560)).wrapping_add(j as u64 * 384)) as *mut u8);
					v159 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(38912), v32, v140);
					(v162, v163, v164) = (v32, v159, splat(4294967295u32 as u32));
					'l17: loop {
						'b27: {
							v165 = any(&v162);
							if v165 {
								v171 = cne_r(v163, splat(4294967295u32 as u32));
								v172 = and_r(v162, v171);
								v173 = any(&v172);
								if v173 {
									'b32: {
										v177 = cge_r(v163, v164);
										v178 = and_r(v172, v177);
										v179 = bic_r(v172, v178);
										v180 = bic_r(v179, v31);
										v181 = any(&v180);
										if v181 {
											(v190, v191, v192) = (v180, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l31: loop {
												'b39: {
													v193 = any(&v190);
													if v193 {
														v200 = add_r(a2, splat(8u32 as u32));
														v203 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v190, v200), 1);
														v206 = and_r(clt_r(splat(v191 as u32), v203), v192);
														v207 = and_r(v190, v206);
														v208 = any(&v207);
														if v208 {
															'b42: {
																v213 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v191)));
																v214 = add_r(a2, splat(v213 as u32));
																v217 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v207, v214), 1);
																v219 = ceq_r(v217, splat(3u32 as u32));
																v220 = and_r(v207, v219);
																v221 = bic_r(v207, v219);
																v222 = any(&v220);
																if v222 {
																	v225 = i0fb63423ff161ce3(cx, fp.wrapping_add(38912), v220, a0, v28, a3, a6, v163, v191);
																	v226 = add_r(v214, splat(4u32 as u32));
																	v229 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v220, v226), 1);
																	v232 = i51703446e5a1ccb5(cx, fp.wrapping_add(38912), v220, a0, v28, a3, a6, v163, and_r(R([{ let r = 0usize; vshlq_u32(v229.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)));
																	v234 = bsl_r(v220, eq64(v225, v232), v192);
																	v237 = v234;
																	break 'b42;
																} else {
																	v237 = v192;
																	break 'b42;
																}
															}
															'b47: {
																v238 = any(&v221);
																if v238 {
																	'b48: {
																		v240 = ceq_r(v217, splat(4u32 as u32));
																		v243 = orr_r(v240, ceq_r(v217, splat(5u32 as u32)));
																		v244 = and_r(v221, v243);
																		v245 = bic_r(v221, v243);
																		v246 = any(&v244);
																		if v246 {
																			v253 = i0fb63423ff161ce3(cx, fp.wrapping_add(38912), v244, a0, v28, a3, a6, v163, v191);
																			v254 = add_r(v214, splat(8u32 as u32));
																			v257 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v254), 1);
																			v258 = cat_w(v257, R([vdupq_n_u32(0); 1]));
																			v259 = add_r(v214, splat(12u32 as u32));
																			v262 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v259), 1);
																			v268 = bsl_r(v244, eq64(v253, orr_r(v258, shl64(cat_w(v262, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v237);
																			v271 = v268;
																			break 'b48;
																		} else {
																			v271 = v237;
																			break 'b48;
																		}
																	}
																	v272 = any(&v245);
																	if v272 {
																		v275 = ceq_r(v217, splat(1u32 as u32));
																		v276 = and_r(v245, v275);
																		v277 = any(&v276);
																		if v277 {
																			v280 = i0fb63423ff161ce3(cx, fp.wrapping_add(38912), v276, a0, v28, a3, a6, v163, v191);
																			v281 = i0fb63423ff161ce3(cx, fp.wrapping_add(38912), v276, a0, v28, a3, a4, a5, v191);
																			v283 = bsl_r(v276, eq64(v280, v281), v271);
																			v249 = v283;
																			break 'b47;
																		} else {
																			v249 = v271;
																			break 'b47;
																		}
																	} else {
																		v249 = v271;
																		break 'b47;
																	}
																} else {
																	v249 = v237;
																	break 'b47;
																}
															}
															v250 = bic_r(v207, v31);
															v251 = any(&v250);
															if v251 {
																v286 = v191.wrapping_add(1u32);
																(v190, v191, v192) = (v250, v286, v249);
																continue 'l31;
															} else {
																v195 = v249;
																break 'b39;
															}
														} else {
															v195 = v192;
															break 'b39;
														}
													} else {
														v195 = v192;
														break 'b39;
													}
												}
												v196 = v195;
												v197 = and_r(v180, v196);
												v198 = bsl_r(v197, v163, v164);
												v186 = v198;
												break 'b32;
											}
										} else {
											v186 = v164;
											break 'b32;
										}
									}
									v187 = bic_r(v172, v31);
									v188 = any(&v187);
									if v188 {
										v289 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(38912), v187, v140);
										(v162, v163, v164) = (v187, v289, v186);
										continue 'l17;
									} else {
										v167 = v186;
										break 'b27;
									}
								} else {
									v167 = v164;
									break 'b27;
								}
							} else {
								v167 = v164;
								break 'b27;
							}
						}
						v168 = bsl_r(v32, v167, splat(4294967295u32 as u32));
						v37 = v168;
						break 'b4;
					}
				} else {
					v37 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee0c76236fa44502(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	v0 = k;
	v8 = i9e20226809ecdee6(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
	v12 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
	v13 = (((v12 as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	v17 = bsl_r(v16, splat(v13 as u32), v8);
	v18 = ie4a5c50c43df6206(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
	v20 = clt_r(v18, v17);
	v21 = bic_r(v0, v20);
	v22 = bsl_r(v21, v18, v17);
	v23 = (((v12 as u64)) as *const u32).read_unaligned();
	v25 = clt_r(v22, splat(v23 as u32));
	v26 = bic_r(v0, v25);
	return bsl_r(v26, splat(v23 as u32), v22);
}

/// `k0_pass_stmts_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee0df7cfb32eda01(cx: Cx) {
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
	ifb9aa13ab34f3140(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_pv_step`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee42332f16929f07(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v31: i64;
	let mut v33: i64;
	let mut v35: u32;
	let mut v41: u32;
	let mut v55: R<1>;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v72: u32;
	let mut v75: i64;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	'b5: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v26 = (((a2.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v30 = (((a2.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2 as u64)) as *const i64).read_unaligned();
		v33 = (((a2.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v35 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v26 == 2u32)) {
			v41 = (((a1.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v41 != 0u32)) {
				if ((v30 != 1u32)) {
					v49 = ceq_r(a3, splat(0u32 as u32));
					v50 = and_r(v3, v49);
					v51 = bic_r(v3, v50);
					v52 = sub_r(a3, splat(1u32 as u32));
					(v55, v56, v57, v58) = (v51, 4294967294u32, v50, v52);
					break 'b5;
				} else {
					(v55, v56, v57, v58) = (v3, v17, v12, a3);
					break 'b5;
				}
			} else {
				(v55, v56, v57, v58) = (v3, v17, v12, a3);
				break 'b5;
			}
		} else {
			(v55, v56, v57, v58) = (v3, v17, v12, a3);
			break 'b5;
		}
	}
	'b12: {
		v59 = any(&v55);
		if v59 {
			if ((v30 == 2u32)) {
				v66 = bsl_r(v55, splat(4294967295u32 as u32), splat(v56 as u32));
				v64 = v66;
				break 'b12;
			} else {
				if v59 {
					v72 = (((a1.wrapping_add(((v28.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
					v75 = ((((v72 & 1008u32)).wrapping_shr(4u32 as u32)) as i64);
					v76 = icde8e0c7d08110ed(cx, fp.wrapping_add(10752), v55, a0, v31, v33, true, (0i64 as i64), (0i64 as i64));
					(v79, v80, v81, v82, v83) = (v55, v76, v57, v58, splat(v56 as u32));
					'l15: loop {
						'b20: {
							v84 = any(&v79);
							if v84 {
								v92 = cne_r(v80, splat(4294967295u32 as u32));
								v93 = and_r(v79, v92);
								v94 = any(&v93);
								if v94 {
									'b25: {
										v97 = i94c531f5282a68fa(cx, fp.wrapping_add(10752), v93, a0, a1, v26, v28, v80);
										v98 = ceq_r(v97, R([vdupq_n_u32(0); 1]));
										v99 = v98;
										v100 = bic_r(v93, v99);
										v101 = any(&v100);
										if v101 {
											'b26: {
												v104 = (v30 == 1u32);
												if v104 {
													v124 = ia3704515e25cf298(cx, fp.wrapping_add(18432), v100, a0, v35, v80, 3u32);
													v126 = bsl_r(v100, eq64(v124, splat64(v75 as u64)), splat(if v104 { u32::MAX } else { 0 }));
													v129 = v126;
													break 'b26;
												} else {
													v129 = splat(if v104 { u32::MAX } else { 0 });
													break 'b26;
												}
											}
											v130 = bsl_r(v100, v129, v98);
											v107 = v130;
											break 'b25;
										} else {
											v107 = v98;
											break 'b25;
										}
									}
									v108 = v107;
									v109 = and_r(v93, v108);
									v110 = bic_r(v93, v109);
									v111 = bic_r(v110, v81);
									v113 = ceq_r(v82, splat(0u32 as u32));
									v114 = and_r(v111, v113);
									v115 = bsl_r(v114, v80, v83);
									v116 = orr_r(v81, v114);
									v117 = bic_r(v111, v109);
									v118 = bic_r(v117, v116);
									v120 = bsl_r(v118, sub_r(v82, splat(1u32 as u32)), v82);
									v121 = bic_r(v93, v116);
									v122 = any(&v121);
									if v122 {
										v132 = ia3704515e25cf298(cx, fp.wrapping_add(18432), v121, a0, v35, v80, 2u32);
										v133 = ia3704515e25cf298(cx, fp.wrapping_add(18432), v121, a0, v35, v80, 3u32);
										v134 = ib8e5324f30ba8a7d(cx, fp.wrapping_add(10752), v121, a0, v31, v33, false, v132, v133);
										(v79, v80, v81, v82, v83) = (v121, v134, v116, v120, v115);
										continue 'l15;
									} else {
										(v86, v87) = (v116, v115);
										break 'b20;
									}
								} else {
									(v86, v87) = (v81, v83);
									break 'b20;
								}
							} else {
								(v86, v87) = (v81, v83);
								break 'b20;
							}
						}
						v88 = bic_r(v55, v86);
						v89 = bsl_r(v88, splat(4294967295u32 as u32), v87);
						v64 = v89;
						break 'b12;
					}
				} else {
					v64 = splat(v56 as u32);
					break 'b12;
				}
			}
		} else {
			v64 = splat(v56 as u32);
			break 'b12;
		}
	}
	return v64;
}

/// `order_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee84f33f5ae08a62(cx: Cx) {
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
	i8c777a57bd74d740(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieef40e723193771a(cx: Cx) {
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
	i8ba40264cede389f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `sk_reading`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieef985fb5b176d6c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v8: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v84: u32;
	let mut v92: R<2>;
	let mut v93: u32;
	let mut v116: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v158: R<1>;
	let mut v159: u64;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v154: bool;
	let mut v162: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v210: R<2>;
	let mut v219: R<1>;
	let mut v220: u64;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v225: bool;
	let mut v217: bool;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v193: u64;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<2>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v443: R<2>;
	let mut v448: R<1>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v230: R<1>;
	let mut v232: R<2>;
	let mut v292: R<1>;
	let mut v293: u64;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v298: bool;
	let mut v290: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v361: R<1>;
	let mut v362: u64;
	let mut v363: R<2>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v342: u64;
	let mut v366: bool;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v274: u64;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v424: R<2>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v407: R<2>;
	let mut v409: u64;
	'b5: {
		v8 = k;
		v24 = (l64(a0)[first(&v8) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = (l64(a3)[first(&v8) & 7] as u64);
		v30 = eq64(a3, splat64(v28 as u64));
		v31 = bic_r(v8, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			v35 = fla((fp as u64).wrapping_add(1024), 24);
			stj_u64(v8, a0, |j| (((fp as u64).wrapping_add(1024)).wrapping_add(j as u64 * 24)) as *mut u8);
			v37 = fla((fp as u64).wrapping_add(1032), 24);
			stj_u32(v8, a1, |j| (((fp as u64).wrapping_add(1032)).wrapping_add(j as u64 * 24)) as *mut u8);
			v39 = fla((fp as u64).wrapping_add(1036), 24);
			stj_u32(v8, a2, |j| (((fp as u64).wrapping_add(1036)).wrapping_add(j as u64 * 24)) as *mut u8);
			v41 = fla((fp as u64).wrapping_add(1040), 24);
			stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1040)).wrapping_add(j as u64 * 24)) as *mut u8);
			v43 = ic0eee471cd76d712(cx, fp.wrapping_add(5632), v8, v35);
			v46 = cne_r(v43, splat(1u32 as u32));
			v47 = and_r(v8, v46);
			v48 = bic_r(v8, v47);
			v49 = any(&v48);
			if v49 {
				'b9: {
					v55 = ic0eee471cd76d712(cx, fp.wrapping_add(5632), v48, v35);
					v56 = v55;
					v57 = i919159514861af8d(cx, fp.wrapping_add(5632), v48, v35);
					if v49 {
						(v60, v61, v62) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
						'l8: loop {
							v63 = ic0eee471cd76d712(cx, fp.wrapping_add(5632), v48, v35);
							v64 = v63;
							v66 = cgt_r(v64, splat(40u32 as u32));
							v67 = bic_r(v48, v66);
							v72 = add64(v60, bsl_w(v67, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(splat(40u32 as u32), v64), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64)));
							v74 = ceq_r(v64, splat(0u32 as u32));
							v75 = bic_r(v48, v74);
							v77 = add_r(v61, bsl_r(v75, splat(0u32 as u32), splat(1u32 as u32)));
							if v49 {
								v84 = v62.wrapping_add(1u32);
								if v49 {
									if ((v84 < 256u32)) {
										(v60, v61, v62) = (v72, v77, v84);
										continue 'l8;
									} else {
										(v79, v80) = (v72, v77);
										break 'b9;
									}
								} else {
									(v79, v80) = (v72, v77);
									break 'b9;
								}
							} else {
								(v79, v80) = (v72, v77);
								break 'b9;
							}
						}
					} else {
						(v79, v80) = (splat64(0u64 as u64), splat(0u32 as u32));
						break 'b9;
					}
				}
				'b17: {
					if v49 {
						(v92, v93) = (splat64(0u64 as u64), 0u32);
						'l16: loop {
							v94 = i919159514861af8d(cx, fp.wrapping_add(5632), v48, v35);
							v96 = shr64(v94, (1u64 as u32) % 64);
							v102 = sx64((lo::<1, 2>(eor_r(v96, sub64(R([vdupq_n_u32(0); 2]), and_r(v94, splat64(1u64 as u64)))))));
							v104 = lt64s(v102, splat64((0i64 as i64) as u64));
							v105 = bic_r(v48, v104);
							v108 = bsl_w(v105, v102, sub64(R([vdupq_n_u32(0); 2]), v102));
							v110 = add64(v92, mul64(v108, v108));
							v112 = lt64(v110, v92);
							v113 = bic_r(v48, v112);
							v114 = bsl_w(v113, v110, splat64(18446744073709551615u64 as u64));
							if v49 {
								v128 = v93.wrapping_add(1u32);
								if v49 {
									if ((v128 < 256u32)) {
										(v92, v93) = (v114, v128);
										continue 'l16;
									} else {
										v116 = v114;
										break 'b17;
									}
								} else {
									v116 = v114;
									break 'b17;
								}
							} else {
								v116 = v114;
								break 'b17;
							}
						}
					} else {
						v116 = splat64(0u64 as u64);
						break 'b17;
					}
				}
				v117 = i919159514861af8d(cx, fp.wrapping_add(5632), v48, v35);
				v118 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
				v120 = ceq_r(v118, R([vdupq_n_u32(0); 1]));
				v121 = and_r(v48, v120);
				v122 = orr_r(v47, v121);
				v123 = bic_r(v48, v122);
				v124 = any(&v123);
				if v124 {
					'b32: {
						v137 = ceq_r(v56, splat(0u32 as u32));
						v138 = and_r(v123, v137);
						v139 = bic_r(v123, v137);
						v140 = any(&v138);
						if v140 {
							v144 = lt64(splat64(64u64 as u64), v117);
							v145 = and_r(v138, v144);
							v146 = orr_r(v122, v145);
							v147 = bic_r(v138, v146);
							v148 = any(&v147);
							if v148 {
								(v158, v159, v160, v161) = (v147, 0u64, splat64((0i64 as i64) as u64), splat64(0u64 as u64));
								'l33: loop {
									v162 = any(&v158);
									if v162 {
										v164 = lt64(splat64(v159 as u64), v117);
										v165 = v164;
										v166 = and_r(v158, v165);
										v167 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
										v169 = and_r(v164, v167);
										v170 = and_r(v158, v169);
										v171 = any(&v170);
										if v171 {
											v174 = i919159514861af8d(cx, fp.wrapping_add(5632), v170, v35);
											v175 = i919159514861af8d(cx, fp.wrapping_add(5632), v170, v35);
											v178 = lt64s(splat64((0i64 as i64) as u64), v175);
											v179 = bic_r(v170, v178);
											v181 = cat_w(bsl_r(v179, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
											v185 = bsl_w(v170, add64(v160, v181), v160);
											v188 = bsl_w(v170, add64(v161, mul64(v175, v175)), v161);
											v189 = bic_r(v170, v146);
											v190 = any(&v189);
											if v190 {
												v193 = v159.wrapping_add(1u64);
												(v158, v159, v160, v161) = (v189, v193, v185, v188);
												continue 'l33;
											} else {
												(v151, v152, v153) = (v146, v188, v185);
												break 'b32;
											}
										} else {
											(v151, v152, v153) = (v146, v161, v160);
											break 'b32;
										}
									} else {
										(v151, v152, v153) = (v146, v161, v160);
										break 'b32;
									}
								}
							} else {
								(v151, v152, v153) = (v146, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
								break 'b32;
							}
						} else {
							(v151, v152, v153) = (v122, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b32;
						}
					}
					'b40: {
						v154 = any(&v139);
						if v154 {
							'b44: {
								v197 = ceq_r(v56, splat(1u32 as u32));
								v198 = and_r(v139, v197);
								v199 = bic_r(v139, v197);
								v200 = any(&v198);
								if v200 {
									v210 = i919159514861af8d(cx, fp.wrapping_add(5632), v198, v35);
									(v219, v220, v221, v222, v223, v224) = (v198, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v151, v152);
									'l43: loop {
										'b57: {
											v225 = any(&v219);
											if v225 {
												v234 = lt64(splat64(v220 as u64), v117);
												v235 = v234;
												v236 = and_r(v219, v235);
												v237 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
												v239 = and_r(v234, v237);
												v240 = and_r(v219, v239);
												v241 = any(&v240);
												if v241 {
													'b64: {
														v244 = i919159514861af8d(cx, fp.wrapping_add(5632), v240, v35);
														v245 = (v220 > 0u64);
														if v245 {
															v249 = bsl_r(v240, eq64(v244, splat64(0u64 as u64)), splat(if v245 { u32::MAX } else { 0 }));
															v252 = v249;
															break 'b64;
														} else {
															v252 = splat(if v245 { u32::MAX } else { 0 });
															break 'b64;
														}
													}
													'b76: {
														v256 = orr_r(v252, ge64(v244, sub64(splat64(4096u64 as u64), v221)));
														v257 = and_r(v240, v256);
														v258 = bsl_r(v257, splat(if false { u32::MAX } else { 0 }), v222);
														v259 = orr_r(v223, v257);
														v260 = bic_r(v240, v259);
														v261 = any(&v260);
														if v261 {
															v264 = bsl_w(v260, add64(v221, v244), v221);
															v265 = i919159514861af8d(cx, fp.wrapping_add(5632), v260, v35);
															v268 = bsl_w(v260, add64(v224, mul64(v265, v265)), v224);
															(v271, v272) = (v264, v268);
															break 'b76;
														} else {
															(v271, v272) = (v221, v224);
															break 'b76;
														}
													}
													if v261 {
														v274 = v220.wrapping_add(1u64);
														(v219, v220, v221, v222, v223, v224) = (v260, v274, v271, v258, v259, v272);
														continue 'l43;
													} else {
														(v227, v228, v229) = (v259, v258, v272);
														break 'b57;
													}
												} else {
													(v227, v228, v229) = (v223, v222, v224);
													break 'b57;
												}
											} else {
												(v227, v228, v229) = (v223, v222, v224);
												break 'b57;
											}
										}
										v230 = bic_r(v198, v227);
										v232 = bsl_w(v230, v117, v153);
										(v213, v214, v215, v216) = (v228, v227, v232, v229);
										break 'b44;
									}
								} else {
									(v213, v214, v215, v216) = (splat(if false { u32::MAX } else { 0 }), v151, v153, v152);
									break 'b44;
								}
							}
							v217 = any(&v199);
							if v217 {
								'b63: {
									v278 = ceq_r(v56, splat(2u32 as u32));
									v279 = and_r(v199, v278);
									v280 = bic_r(v199, v278);
									v281 = any(&v279);
									if v281 {
										(v292, v293, v294, v295, v296, v297) = (v279, 0u64, v213, v214, v215, v216);
										'l62: loop {
											'b73: {
												v298 = any(&v292);
												if v298 {
													v311 = lt64(splat64(v293 as u64), v117);
													v312 = v311;
													v313 = and_r(v292, v312);
													v314 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
													v316 = and_r(v311, v314);
													v317 = and_r(v292, v316);
													v318 = any(&v317);
													if v318 {
														v321 = i919159514861af8d(cx, fp.wrapping_add(5632), v317, v35);
														v322 = i919159514861af8d(cx, fp.wrapping_add(5632), v317, v35);
														v324 = ge64(v321, splat64(4294967296u64 as u64));
														v325 = and_r(v317, v324);
														v326 = bsl_r(v325, splat(if false { u32::MAX } else { 0 }), v294);
														v327 = orr_r(v295, v325);
														v328 = bic_r(v317, v327);
														v330 = lt64(splat64(0u64 as u64), v322);
														v331 = and_r(v328, v330);
														v335 = bsl_w(v331, add64(v296, splat64(1u64 as u64)), v296);
														v338 = bsl_w(v331, add64(v297, mul64(v322, v322)), v297);
														v339 = any(&v328);
														if v339 {
															v342 = v293.wrapping_add(1u64);
															(v292, v293, v294, v295, v296, v297) = (v328, v342, v326, v327, v335, v338);
															continue 'l62;
														} else {
															(v300, v301, v302, v303) = (v327, v326, v335, v338);
															break 'b73;
														}
													} else {
														(v300, v301, v302, v303) = (v295, v294, v296, v297);
														break 'b73;
													}
												} else {
													(v300, v301, v302, v303) = (v295, v294, v296, v297);
													break 'b73;
												}
											}
											v304 = bic_r(v279, v300);
											v306 = lt64(splat64(1024u64 as u64), v117);
											v307 = and_r(v304, v306);
											v308 = bsl_r(v307, splat(if false { u32::MAX } else { 0 }), v301);
											v309 = orr_r(v300, v307);
											(v286, v287, v288, v289) = (v308, v309, v302, v303);
											break 'b63;
										}
									} else {
										(v286, v287, v288, v289) = (v213, v214, v215, v216);
										break 'b63;
									}
								}
								v290 = any(&v280);
								if v290 {
									'b80: {
										v346 = ceq_r(v56, splat(3u32 as u32));
										v347 = and_r(v280, v346);
										v348 = bic_r(v280, v346);
										v349 = any(&v347);
										if v349 {
											(v361, v362, v363, v364, v365) = (v347, 0u64, splat64(0u64 as u64), v286, v287);
											'l79: loop {
												'b87: {
													v366 = any(&v361);
													if v366 {
														v373 = lt64(splat64(v362 as u64), v117);
														v374 = v373;
														v375 = and_r(v361, v374);
														v376 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
														v378 = and_r(v373, v376);
														v379 = and_r(v361, v378);
														v380 = any(&v379);
														if v380 {
															'b92: {
																v383 = i919159514861af8d(cx, fp.wrapping_add(5632), v379, v35);
																v384 = (v362 > 0u64);
																if v384 {
																	v388 = bsl_r(v379, eq64(v383, splat64(0u64 as u64)), splat(if v384 { u32::MAX } else { 0 }));
																	v391 = v388;
																	break 'b92;
																} else {
																	v391 = splat(if v384 { u32::MAX } else { 0 });
																	break 'b92;
																}
															}
															'b95: {
																v395 = orr_r(v391, ge64(v383, sub64(splat64(8192u64 as u64), v363)));
																v396 = and_r(v379, v395);
																v397 = bsl_r(v396, splat(if false { u32::MAX } else { 0 }), v364);
																v398 = orr_r(v365, v396);
																v399 = bic_r(v379, v398);
																v400 = any(&v399);
																if v400 {
																	v403 = bsl_w(v399, add64(v363, v383), v363);
																	v404 = i919159514861af8d(cx, fp.wrapping_add(5632), v399, v35);
																	v407 = v403;
																	break 'b95;
																} else {
																	v407 = v363;
																	break 'b95;
																}
															}
															if v400 {
																v409 = v362.wrapping_add(1u64);
																(v361, v362, v363, v364, v365) = (v399, v409, v407, v397, v398);
																continue 'l79;
															} else {
																(v368, v369) = (v398, v397);
																break 'b87;
															}
														} else {
															(v368, v369) = (v365, v364);
															break 'b87;
														}
													} else {
														(v368, v369) = (v365, v364);
														break 'b87;
													}
												}
												v370 = bic_r(v347, v368);
												v371 = any(&v370);
												if v371 {
													v412 = i0b06fc1223f4c07e(cx, fp.wrapping_add(5632), v370, v79, v80, v57);
													v414 = bsl_w(v370, v412, v288);
													v415 = ia85e6cf51a4b2785(cx, fp.wrapping_add(5632), v370, v57, v57);
													v417 = lt64(v116, v57);
													v418 = bic_r(v370, v417);
													v420 = lt64(v415, v116);
													v421 = bic_r(v418, v420);
													v424 = bsl_w(v370, bsl_w(v418, bsl_w(v421, v116, v415), v57), v289);
													(v354, v355, v356, v357) = (v369, v368, v414, v424);
													break 'b80;
												} else {
													(v354, v355, v356, v357) = (v369, v368, v288, v289);
													break 'b80;
												}
											}
										} else {
											(v354, v355, v356, v357) = (v286, v287, v288, v289);
											break 'b80;
										}
									}
									v358 = bsl_r(v348, splat(if false { u32::MAX } else { 0 }), v354);
									v359 = orr_r(v355, v348);
									(v203, v204, v205, v206) = (v359, v358, v356, v357);
									break 'b40;
								} else {
									(v203, v204, v205, v206) = (v287, v286, v288, v289);
									break 'b40;
								}
							} else {
								(v203, v204, v205, v206) = (v214, v213, v215, v216);
								break 'b40;
							}
						} else {
							(v203, v204, v205, v206) = (v151, splat(if false { u32::MAX } else { 0 }), v153, v152);
							break 'b40;
						}
					}
					v207 = bic_r(v123, v203);
					v208 = any(&v207);
					if v208 {
						v427 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
						v428 = ceq_r(v427, R([vdupq_n_u32(0); 1]));
						v429 = v428;
						v430 = bic_r(v207, v429);
						v431 = ld_u32(((fp as u64).wrapping_add(1032)) as *const u8, iota(0), 24);
						v434 = orr_r(v428, cne_r(v431, a2));
						v435 = and_r(v207, v434);
						v436 = bsl_r(v435, splat(if false { u32::MAX } else { 0 }), v204);
						v437 = orr_r(v203, v435);
						v438 = bic_r(v207, v437);
						v439 = any(&v438);
						if v439 {
							sta_u64(a3, v438, v57);
							v443 = add64(a3, splat64(8u64 as u64));
							sta_u64(v443, v438, v205);
							sta_u64(add64(a3, splat64(16u64 as u64)), v438, v206);
							v448 = bsl_r(v438, splat(if true { u32::MAX } else { 0 }), v436);
							v53 = v448;
							break 'b5;
						} else {
							v53 = v436;
							break 'b5;
						}
					} else {
						v53 = v204;
						break 'b5;
					}
				} else {
					v53 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v51 = i5c7da182de758061(cx, fp.wrapping_add(0), v8, v24, a1, a2, v28);
			v53 = v51;
			break 'b5;
		}
	}
	return v53;
}

/// `cache_commit_commit_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieefaa43d33b9d113(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	v8 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(37888);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20992), v8, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7936), 176);
	v55 = (l64(v54)[first(&v8) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = i1589d6829c219f01(cx, fp.wrapping_add(20992), v8, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = i31c96e1c255d59d3(cx, fp.wrapping_add(20992), v8, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v48) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v8, v98);
			v100 = bic_r(v8, v99);
			v101 = any(&v100);
			if v101 {
				v104 = cne_r(v91, splat(0u32 as u32));
				v105 = and_r(v100, v104);
				v106 = orr_r(v99, v105);
				v107 = bic_r(v100, v106);
				v108 = any(&v107);
				if v108 {
					v112 = (((v65.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v113 = i3da52405010071fc(cx, fp.wrapping_add(20992), v107, v50, v112);
					v114 = v113.wrapping_add(328u64);
					v115 = (((v68 as u64)) as *const u64).read_unaligned();
					(((v114 as u64)) as *mut u64).write_unaligned(v115);
					(((v113.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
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

/// `consolidate_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief0af906d21de09a(cx: Cx) {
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
	i824f4d590d68fab4(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `sk_remove_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief24c0761678ea2f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<1>;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v21: bool;
	let mut v25: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i935a3591db2a4e9b(cx, fp.wrapping_add(9728), v1, a3, a4.wrapping_add(40u32), v14, 1u32);
			v19 = i2a8758219f01828e(cx, fp.wrapping_add(8192), v1, a1, splat(a2 as u32), (lo::<1, 2>(v16)), splat(a5 as u32));
			iad8e1a34f92247ad(cx, fp.wrapping_add(8192), v1, a0, v19, 1u64);
			v21 = any(&v1);
			if v21 {
				v25 = v14.wrapping_add(1u32);
				if v21 {
					if ((v25 < a7)) {
						v14 = v25;
						continue 'l3;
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
}

/// `semi_change_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief2db216352bb9d0(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v106: u64;
	let mut v107: u32;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v125: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v145: u32;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u32;
	let mut v157: u32;
	let mut v159: u32;
	let mut v162: u32;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v8, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v8, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v8, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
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
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v106 = v71.wrapping_add(60u64);
					v107 = (((v106 as u64)) as *const u32).read_unaligned();
					if ((((v107.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v114 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v115 = i3da52405010071fc(cx, fp.wrapping_add(20480), v103, v53, v114);
						v117 = (((v115.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v118 = 320u32.wrapping_add(v117);
						v120 = (((v115.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v122 = v118.wrapping_sub(v120).checked_div(4u32).unwrap_or(0);
						v125 = v122;
						break 'b12;
					} else {
						v125 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v127 = clt_r(v94, splat(v125 as u32));
					v128 = and_r(v103, v127);
					v129 = any(&v128);
					if v129 {
						v131 = v68.wrapping_add(8u64);
						v132 = (((v131 as u64)) as *const u32).read_unaligned();
						v133 = i3da52405010071fc(cx, fp.wrapping_add(20480), v128, v53, v132);
						v134 = (((v131 as u64)) as *const u32).read_unaligned();
						v135 = i3da52405010071fc(cx, fp.wrapping_add(20480), v128, v53, v134);
						v137 = (((v135.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v139 = add_r(splat(v137 as u32), mul_r(splat(4u32 as u32), v94));
						stg_u32_o((0u64.wrapping_add((v133 as u64))) as *mut u8, v139, 1, v128, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v145 = (((v106 as u64)) as *const u32).read_unaligned();
					if ((((v145.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v151 = (((v68.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v152 = i3da52405010071fc(cx, fp.wrapping_add(20480), v103, v53, v151);
						v154 = (((v152.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v155 = 320u32.wrapping_add(v154);
						v157 = (((v152.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v159 = v155.wrapping_sub(v157).checked_div(4u32).unwrap_or(0);
						v162 = v159;
						break 'b18;
					} else {
						v162 = 0u32;
						break 'b18;
					}
				}
				v164 = clt_r(v94, splat(v162 as u32));
				v165 = and_r(v103, v164);
				v166 = any(&v165);
				if v166 {
					v168 = v68.wrapping_add(16u64);
					v169 = (((v168 as u64)) as *const u32).read_unaligned();
					v170 = i3da52405010071fc(cx, fp.wrapping_add(20480), v165, v53, v169);
					v171 = (((v168 as u64)) as *const u32).read_unaligned();
					v172 = i3da52405010071fc(cx, fp.wrapping_add(20480), v165, v53, v171);
					v174 = (((v172.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v176 = add_r(splat(v174 as u32), mul_r(splat(4u32 as u32), v94));
					stg_u32_o((0u64.wrapping_add((v170 as u64))) as *mut u8, v176, 1, v165, splat(0u32 as u32));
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

/// `probe_price`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief4121b25f04d29d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v19: i32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v35: R<2>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v77: bool;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v104: R<2>;
	let mut v106: u32;
	v3 = k;
	v19 = 0i32;
	v20 = 0u64;
	v21 = 0u32;
	v22 = false;
	(v24, v25, v26, v27, v28, v29, v30, v31, v32) = (v3, a1, 0u32, splat64(v20 as u64), splat(v21 as u32), splat(v21 as u32), splat(v21 as u32), splat(if v22 { u32::MAX } else { 0 }), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v33 = any(&v24);
			if v33 {
				v37 = cne_r(v25, splat(4294967295u32 as u32));
				v40 = and_r(v37, splat(if ((v26 < 65u32)) { u32::MAX } else { 0 }));
				v41 = and_r(v24, v40);
				v42 = any(&v41);
				if v42 {
					'b11: {
						v45 = fla((fp as u64).wrapping_add(7168), 80);
						v46 = (fp as u64).wrapping_add(7168);
						v47 = (fp as u64).wrapping_add(22016);
						ib98c7d81f1ec0611(cx, fp.wrapping_add(13312), v41, a0, v25, v46.wrapping_sub(v47));
						v51 = ld_u64(((fp as u64).wrapping_add(7168).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v53 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(44u64)) as *const u8, iota(0), 80);
						v55 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v57 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v59 = cne_r(ld_u8(((fp as u64).wrapping_add(7168).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v60 = bsl_w(v41, v51, v27);
						v61 = bsl_r(v41, v53, v28);
						v62 = bsl_r(v41, v55, v29);
						v63 = bsl_r(v41, v57, v30);
						v64 = bsl_r(v41, v59, v31);
						v66 = (((a2 as u32)) & 15u32);
						v67 = v64;
						v68 = and_r(v41, v67);
						v69 = bic_r(v41, v67);
						v70 = any(&v68);
						if v70 {
							'b12: {
								v73 = (a3 > 0u32);
								if v73 {
									v83 = lda_u64(add64(v60, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v66)) as u64)) as u64)), v68);
									v85 = bsl_r(v68, ne64(v83, splat64(0u64 as u64)), splat(if v73 { u32::MAX } else { 0 }));
									v88 = v85;
									break 'b12;
								} else {
									v88 = splat(if v73 { u32::MAX } else { 0 });
									break 'b12;
								}
							}
							v89 = and_r(v88, splat(1));
							v76 = v89;
							break 'b11;
						} else {
							v76 = splat(v19 as u32);
							break 'b11;
						}
					}
					'b15: {
						v77 = any(&v69);
						if v77 {
							v91 = i74375bb5b31826c5(cx, fp.wrapping_add(13312), v69, v45, splat64(a2 as u64), splat(a3 as u32));
							v93 = bsl_r(v69, and_r(v91, splat(1)), v76);
							v96 = v93;
							break 'b15;
						} else {
							v96 = v76;
							break 'b15;
						}
					}
					v98 = cne_r(v96, R([vdupq_n_u32(0); 1]));
					v99 = bic_r(v41, v98);
					v104 = bsl_w(v41, add64(v32, bsl_w(v99, cat_w(sub_r(v62, v61), R([vdupq_n_u32(0); 1])), splat64(1u64 as u64))), v32);
					if v42 {
						v106 = v26.wrapping_add(1u32);
						(v24, v25, v26, v27, v28, v29, v30, v31, v32) = (v41, v63, v106, v60, v61, v62, v63, v64, v104);
						continue 'l1;
					} else {
						v35 = v104;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `merge_place_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief5ac2ab611f10b1(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v121: R<2>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v127: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v118: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(56832);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(39936), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(8704), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = i1589d6829c219f01(cx, fp.wrapping_add(39936), v6, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i31c96e1c255d59d3(cx, fp.wrapping_add(39936), v6, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v49) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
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
			v121 = fla((fp as u64).wrapping_add(20992), 216);
			v122 = (fp as u64).wrapping_add(20992);
			v123 = (fp as u64).wrapping_add(59904);
			ied5c6e6c618b82ff(cx, fp.wrapping_add(39936), v6, v51, v66, v69, false, v122.wrapping_sub(v123));
			v127 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v128 = v66.wrapping_add(4u64);
			v129 = (((v128 as u64)) as *const u32).read_unaligned();
			v130 = i3da52405010071fc(cx, fp.wrapping_add(39936), v6, v51, v129);
			v131 = (fp as u64).wrapping_add(34816);
			v132 = (fp as u64).wrapping_add(43008);
			i4cdf4086ec01e68d(cx, fp.wrapping_add(39936), v6, v130, v127, v131.wrapping_sub(v132));
			v135 = (((v128 as u64)) as *const u32).read_unaligned();
			v136 = i3da52405010071fc(cx, fp.wrapping_add(39936), v6, v51, v135);
			v137 = fla((fp as u64).wrapping_add(34816), 64);
			ifa88343e40b6ae0f(cx, fp.wrapping_add(39936), v6, v121, v137, splat64(v136 as u64), v78, a30, a31, a27);
			return ;
		}
	}
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefaa8f48f012a816(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v13: R<1>;
	let mut v19: i64;
	let mut v23: i64;
	let mut v25: i32;
	let mut v31: u64;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v37: i64;
	let mut v39: R<1>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: u32;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	'b3: {
		v8 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v19 = 0i64;
		v23 = (((8u32 & ((!3u32)))) as i64);
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v31 = a0.wrapping_add(((((v23.wrapping_add((((v25 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = mul_r(a2, splat(24u32 as u32));
		v34 = add64(splat64(v31 as u64), cat_w(v32, R([vdupq_n_u32(0); 1])));
		v37 = (((16u32 & ((!7u32)))) as i64);
		v39 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v8, v32), 1);
		v45 = add64(v34, cat_w((lo::<1, 2>(add64(splat64(v37 as u64), mul64(sx64(v39), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
		v46 = a1.wrapping_shr(12u32 as u32);
		v47 = (a1 & 4095u32);
		v49 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v32), 1);
		v51 = ceq_r(v49, splat(1u32 as u32));
		v52 = and_r(v8, v51);
		v53 = any(&v52);
		if v53 {
			v58 = ib617dd8545fa088d(cx, fp.wrapping_add(3072), v52, add64(v45, splat64(((v46.wrapping_mul(64u32) as u64)) as u64)), splat(v47 as u32));
			(v61, v62) = (v52, v58);
			break 'b3;
		} else {
			(v61, v62) = (v13, splat64(v19 as u64));
			break 'b3;
		}
	}
	'b6: {
		v63 = bic_r(v8, v61);
		v64 = any(&v63);
		if v64 {
			v66 = 2u32.wrapping_mul(v46);
			v70 = ib617dd8545fa088d(cx, fp.wrapping_add(3072), v63, add64(v45, splat64(((v66.wrapping_mul(64u32) as u64)) as u64)), splat(v47 as u32));
			v75 = ib617dd8545fa088d(cx, fp.wrapping_add(3072), v63, add64(v45, splat64(((v66.wrapping_add(1u32).wrapping_mul(64u32) as u64)) as u64)), splat(v47 as u32));
			v77 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v63, v32), 1);
			v79 = cge_r(v77, splat(64u32 as u32));
			v80 = bic_r(v63, v79);
			v81 = v70;
			v83 = shlv64(v81, and_r(lo::<1, 2>(cat_w(v77, R([vdupq_n_u32(0); 1]))), splat(63)));
			v88 = bsl_w(v63, bsl_w(v80, orr_r(v83, v75), v70), v62);
			v91 = v88;
			break 'b6;
		} else {
			v91 = v62;
			break 'b6;
		}
	}
	return v91;
}

/// `text_ascii`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefc92379a6f1352e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v16: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v29: u8;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		if ((a1 >= a2)) {
			v16 = a1;
			break 'b3;
		} else {
			'b6: {
				v13 = a2.wrapping_sub(a1);
				if ((a3 < v13)) {
					v20 = a3;
					break 'b6;
				} else {
					v20 = v13;
					break 'b6;
				}
			}
			'b10: {
				v21 = a1.wrapping_add(v20);
				if ((a1 < v21)) {
					(v24, v25, v26) = (a1, v5, v9);
					'l9: loop {
						'b13: {
							v29 = (((a0.wrapping_add(((v24 as u64))) as u64)) as *const u8).read_unaligned();
							if ((((v29 as u32)) >= 128u32)) {
								v40 = orr_r(v25, v0);
								(v43, v44) = (v40, 4294967295u32);
								break 'b13;
							} else {
								(v43, v44) = (v25, v26);
								break 'b13;
							}
						}
						v45 = bic_r(v0, v43);
						v46 = any(&v45);
						if v46 {
							v48 = v24.wrapping_add(1u32);
							if v46 {
								if ((v48 < v21)) {
									(v24, v25, v26) = (v48, v43, v44);
									continue 'l9;
								} else {
									(v33, v34) = (v43, v44);
									break 'b10;
								}
							} else {
								(v33, v34) = (v43, v44);
								break 'b10;
							}
						} else {
							(v33, v34) = (v43, v44);
							break 'b10;
						}
					}
				} else {
					(v33, v34) = (v5, v9);
					break 'b10;
				}
			}
			v35 = bic_r(v0, v33);
			v36 = if any(&v35) { v21 } else { v34 };
			v16 = v36;
			break 'b3;
		}
	}
	return v16;
}

/// `own_print`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefd76dfd842cbd64(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v22: R<2>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v47: u32;
	v2 = k;
	v15 = lda_u32_o(add64(a2, cat_w(add_r(a3, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
	(v17, v18, v19) = (v2, 0u32, splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v27 = clt_r(splat(v18 as u32), v15);
				v28 = and_r(v17, v27);
				v29 = any(&v28);
				if v29 {
					v34 = add64(add64(a2, cat_w(a3, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
					v38 = lda_u16(add64(v34, splat64(((2u32.wrapping_mul(v18) as u64)) as u64)), v28);
					v40 = i4380eb1bdbefac2a(cx, fp.wrapping_add(10240), v28, a0, a1, v38);
					v44 = bsl_w(v28, mul64(eor_r(v19, v40), splat64(15485907386658061715u64 as u64)), v19);
					if v29 {
						v47 = v18.wrapping_add(1u32);
						(v17, v18, v19) = (v28, v47, v44);
						continue 'l1;
					} else {
						v22 = v44;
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
		return (lo::<1, 2>(shr64(v22, (56u64 as u32) % 64)));
	}
}

/// `po_joins`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieff462177e0ccd78(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v3 = k;
		v7 = if3840fd6935083a8(cx, fp.wrapping_add(12288), v3, a0, a1, a2);
		v8 = lda_u64(a1, v3);
		v10 = lda_u32_o(add64(v8, splat64(424u64 as u64)), v3);
		v12 = ne64(v7, cat_w(v10, R([vdupq_n_u32(0); 1])));
		v13 = v12;
		v14 = and_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v17 = lda_u64(a1, v14);
			v19 = lda_u32_o(add64(v17, splat64(420u64 as u64)), v14);
			v22 = bsl_r(v14, ne64(v7, cat_w(v19, R([vdupq_n_u32(0); 1]))), v12);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v12;
			break 'b3;
		}
	}
	'b6: {
		v26 = v25;
		v27 = and_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			v30 = lda_u64(a1, v27);
			v32 = lda_u32_o(add64(v30, splat64(428u64 as u64)), v27);
			v35 = bsl_r(v27, ne64(v7, cat_w(v32, R([vdupq_n_u32(0); 1]))), v25);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v25;
			break 'b6;
		}
	}
	return v38;
}

/// `layer_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieffb2881003a196f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v44: R<2>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	v1 = k;
	v9 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v11 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v12 = i25373c793e61d841(cx, fp.wrapping_add(4608), v1, v9);
	(v14, v15, v16) = (v1, splat(v11 as u32), splat(v12 as u32));
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v25 = clt_r(v15, v16);
				v26 = and_r(v14, v25);
				v27 = any(&v26);
				if v27 {
					v32 = add_r(v15, R([{ let r = 0usize; vshlq_u32(sub_r(v16, v15).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
					v33 = ica071c308dd8474e(cx, fp.wrapping_add(6144), v26, v9, 0u32, v32, splat(0u32 as u32), 0u64);
					v36 = lt64s(v33, a1);
					v37 = and_r(v26, v36);
					v38 = bic_r(v26, v36);
					v40 = bsl_r(v37, add_r(v32, splat(1u32 as u32)), v15);
					v41 = bsl_r(v38, v32, v16);
					(v14, v15, v16) = (v26, v40, v41);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v19 = clt_r(v15, splat(v12 as u32));
			v20 = v19;
			v21 = and_r(v1, v20);
			v22 = any(&v21);
			if v22 {
				v44 = ica071c308dd8474e(cx, fp.wrapping_add(6144), v21, v9, 0u32, v15, splat(0u32 as u32), 0u64);
				v47 = bsl_r(v21, eq64(v44, a1), v19);
				v50 = v47;
				break 'b9;
			} else {
				v50 = v19;
				break 'b9;
			}
		}
		v51 = v50;
		v52 = bic_r(v1, v51);
		return bsl_r(v52, splat(4294967295u32 as u32), v15);
	}
}

