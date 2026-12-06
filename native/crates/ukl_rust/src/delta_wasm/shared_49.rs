//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `drop_parts_drop_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i964477a165f46ba1(cx: Cx) {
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
	i6ada5297c8dcd11d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `cache_commit_commit_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i966782ed8bcd6098(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v8: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	v8 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20992), v8);
	v53 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20992), v8, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20992), v8, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v8, v97);
			v99 = bic_r(v8, v98);
			v100 = any(&v99);
			if v100 {
				v103 = cne_r(v90, splat(0u32 as u32));
				v104 = and_r(v99, v103);
				v105 = orr_r(v98, v104);
				v106 = bic_r(v99, v105);
				v107 = any(&v106);
				if v107 {
					v111 = (((v64.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v112 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v106, v50, v111);
					v113 = v112.wrapping_add(328u64);
					v114 = (((v67 as u64)) as *const u64).read_unaligned();
					(((v113 as u64)) as *mut u64).write_unaligned(v114);
					(((v112.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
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

/// `phase_ranges`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9692240436979d54(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v3: R<2>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: i64;
	let mut v62: R<2>;
	let mut v63: u32;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v128: u32;
	v3 = k;
	v19 = fla((fp as u64).wrapping_add(3584), 288);
	cpy(at((fp as u64).wrapping_add(3584), iota(0), 288), l64(a2), &v3, 288);
	(v22, v23, v24, v25) = (v3, a3, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v37 = add64(v19, splat64(12u64 as u64));
				v39 = mul64(cat_w(v24, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v40 = add64(v37, v39);
				v41 = lda_u32(v40, v22);
				v43 = cge_r(v23, v41);
				v44 = and_r(v22, v43);
				v45 = any(&v44);
				if v45 {
					v48 = lda_u32(v40, v44);
					v51 = lda_u32(add64(add64(v19, splat64(24u64 as u64)), v39), v44);
					v54 = bsl_r(v44, add_r(v25, mul_r(v48, v51)), v25);
					v55 = lda_u32(v40, v44);
					v57 = bsl_r(v44, sub_r(v23, v55), v23);
					v59 = bsl_r(v44, add_r(v24, splat(1u32 as u32)), v24);
					(v22, v23, v24, v25) = (v44, v57, v59, v54);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v28 = add64(v19, splat64(24u64 as u64));
		v30 = mul64(cat_w(v24, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v31 = add64(v28, v30);
		v32 = lda_u32(v31, v3);
		v34 = add_r(v25, mul_r(v23, v32));
		v35 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(v62, v63, v64, v65) = (v3, 0u32, splat64((9223372036854775807i64 as i64) as u64), splat64(v35 as u64));
		'l7: loop {
			'b12: {
				v66 = any(&v62);
				if v66 {
					v93 = lda_u32(v31, v62);
					v95 = clt_r(splat(v63 as u32), v93);
					v96 = and_r(v62, v95);
					v97 = any(&v96);
					if v97 {
						v100 = lda_u64(a1, v96);
						v101 = add64(a1, splat64(16u64 as u64));
						v102 = lda_u32(v101, v96);
						v104 = mul_r(splat(16u32 as u32), add_r(v34, splat(v63 as u32)));
						v108 = lda_u64(add64(v100, cat_w(add_r(v102, v104), R([vdupq_n_u32(0); 2]))), v96);
						v109 = lda_u64(a1, v96);
						v110 = lda_u32(v101, v96);
						v115 = lda_u64(add64(v109, cat_w(add_r(add_r(v110, v104), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v96);
						v117 = lt64s(v108, v64);
						v118 = bic_r(v96, v117);
						v120 = bsl_w(v96, bsl_w(v118, v64, v108), v64);
						v122 = lt64s(v65, v115);
						v123 = bic_r(v96, v122);
						v125 = bsl_w(v96, bsl_w(v123, v65, v115), v65);
						if v97 {
							v128 = v63.wrapping_add(1u32);
							(v62, v63, v64, v65) = (v96, v128, v120, v125);
							continue 'l7;
						} else {
							(v68, v69) = (v120, v125);
							break 'b12;
						}
					} else {
						(v68, v69) = (v64, v65);
						break 'b12;
					}
				} else {
					(v68, v69) = (v64, v65);
					break 'b12;
				}
			}
			v71 = lda_u32_o(add64(v19, v30), v3);
			v72 = add_r(v71, splat(120u32 as u32));
			v75 = cat_w(and_r(v72, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v78 = lda_u32_o(add64(a0, cat_w(v72, R([vdupq_n_u32(0); 2]))), v3);
			v82 = lo::<2, 4>(add64(v75, mul64(sx64(v78), splat64((8i64 as i64) as u64))));
			v84 = add_r(v82, mul_r(splat(16u32 as u32), v23));
			sta_u64_o(add64(a0, cat_w(v84, R([vdupq_n_u32(0); 2]))), v3, v68);
			sta_u64_o(add64(a0, cat_w(add_r(v84, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3, v69);
			return ;
		}
	}
}

/// `delta_key_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i96a7ff29f4055078(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v9: R<2>;
	let mut v13: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v54: bool;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v59: u8;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: u32;
	let mut v75: bool;
	let mut v79: bool;
	let mut v82: bool;
	'b3: {
		v9 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = a0.wrapping_add(344u64);
		v20 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v20)) {
			v29 = false;
			break 'b3;
		} else {
			v25 = (((v18.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
			if ((((v25 as u32)) == a1)) {
				v29 = true;
				break 'b3;
			} else {
				'b8: {
					v33 = (((v18.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v34 = (0u32 < v33);
					if v34 {
						v54 = true;
						break 'b8;
					} else {
						v54 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v54 {
						(v36, v37, v38) = (0u32, v13, v17);
						'l11: loop {
							'b17: {
								v39 = v18.wrapping_add(64u64);
								v42 = v39.wrapping_add(((v36.wrapping_mul(16u32) as u64)));
								v44 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v44 > 0u32)) {
									v59 = (((v42.wrapping_add(8u64) as u64)) as *const u8).read_unaligned();
									if ((((v59 as u32)) == a1)) {
										v64 = orr_r(v37, v9);
										(v67, v68) = (v64, true);
										break 'b17;
									} else {
										(v67, v68) = (v37, v38);
										break 'b17;
									}
								} else {
									(v67, v68) = (v37, v38);
									break 'b17;
								}
							}
							v69 = bic_r(v9, v67);
							v70 = any(&v69);
							if v70 {
								v72 = v36.wrapping_add(1u32);
								if v70 {
									'b24: {
										v75 = (v72 < v33);
										if v75 {
											v79 = if any(&v69) { ((v72 < 4u32)) } else { v75 };
											v82 = v79;
											break 'b24;
										} else {
											v82 = v75;
											break 'b24;
										}
									}
									if v82 {
										(v36, v37, v38) = (v72, v67, v68);
										continue 'l11;
									} else {
										(v47, v48) = (v67, v68);
										break 'b12;
									}
								} else {
									(v47, v48) = (v67, v68);
									break 'b12;
								}
							} else {
								(v47, v48) = (v67, v68);
								break 'b12;
							}
						}
					} else {
						(v47, v48) = (v13, v17);
						break 'b12;
					}
				}
				v49 = bic_r(v9, v47);
				v50 = if any(&v49) { false } else { v48 };
				v29 = v50;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `state_owner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i96ae57636e6ae6d0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v9: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v20: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	(v11, v12, v13, v14, v15, v16, v17) = (v0, a1, splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
	'l1: loop {
		'b6: {
			v18 = any(&v11);
			if v18 {
				v24 = cne_r(v12, splat(4294967295u32 as u32));
				v25 = and_r(v11, v24);
				v26 = any(&v25);
				if v26 {
					v29 = fla((fp as u64).wrapping_add(8960), 80);
					i7f2369e7e182d623(cx, fp.wrapping_add(12288), v25, a0, v12);
					v31 = fla((fp as u64).wrapping_add(20992), 80);
					cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20992), &v25, 80);
					v34 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v36 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v38 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v39 = bsl_r(v25, v34, v13);
					v40 = bsl_r(v25, v36, v14);
					v41 = bsl_r(v25, v38, v15);
					v43 = cge_r(a2, v39);
					v44 = and_r(v25, v43);
					v46 = clt_r(a2, v40);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat(4294967295u32 as u32), v12), v16);
					v50 = orr_r(v17, v44);
					v51 = bic_r(v25, v50);
					v52 = bsl_r(v51, v41, v12);
					(v11, v12, v13, v14, v15, v16, v17) = (v51, v52, v39, v40, v41, v49, v50);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v20 = bic_r(v0, v17);
		return bsl_r(v20, splat(4294967295u32 as u32), v16);
	}
}

/// `replace_rows_replace_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i96b78b34dc0007c1(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v120: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v117: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(14336);
	i37f034e2b89f9f23(cx, fp.wrapping_add(22528), v6);
	v54 = (fp as u64).wrapping_add(39424);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ic2c17aa8155b9af3(cx, fp.wrapping_add(22528), v6, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ib9bd12cf59c960a7(cx, fp.wrapping_add(22528), v6, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words2(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = (fp as u64).wrapping_add(20992);
			core::ptr::copy((v68 as u64) as *const u8, (v120 as u64) as *mut u8, 32);
			v123 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = if4efe24dd03617c6(cx, fp.wrapping_add(22528), v6, v51, v123);
			v125 = (fp as u64).wrapping_add(21000);
			v126 = (((v125 as u64)) as *const u64).read_unaligned();
			v128 = v124.wrapping_add(((v126 as u64)));
			v130 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = if4efe24dd03617c6(cx, fp.wrapping_add(22528), v6, v51, v130);
			i09ae393bc5c0592e(cx, fp.wrapping_add(22528), v6, v51, v120, v128, v131, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `sk_vput`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i96cc1f1ca3cd4be5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v11: u32;
	let mut v13: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v23: u64;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = v9.wrapping_add(1u32);
				v13 = a0.wrapping_add(((v9 as u64)));
				(((v13 as u64)) as *mut u8).write_unaligned(((((v10 | 128u64)) as u8)));
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = v19.wrapping_add(1u32);
	v23 = a0.wrapping_add(((v19 as u64)));
	(((v23 as u64)) as *mut u8).write_unaligned(((v20 as u8)));
	return v21;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i96f5479b9f344665(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<4>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	'b3: {
		v3 = k;
		v18 = lo::<2, 4>(a3);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = splat64(0u64 as u64);
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = and_r(v18, splat(v44 as u32));
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = add_r(splat(v55 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
			v60 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 2])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `ch_analyse`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i97cc4364fa1e4bb7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<4>;
	let mut v70: R<4>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v81: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v126: R<2>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v269: R<4>;
	let mut v270: R<4>;
	let mut v271: u64;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v160: R<2>;
	let mut v161: u32;
	let mut v162: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v279: R<4>;
	let mut v283: R<4>;
	let mut v163: bool;
	let mut v262: R<2>;
	let mut v263: R<4>;
	let mut v264: R<2>;
	let mut v265: R<4>;
	let mut v266: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<4>;
	let mut v175: bool;
	let mut v165: R<2>;
	let mut v292: bool;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v294: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v219: R<2>;
	let mut v222: R<4>;
	let mut v227: R<4>;
	let mut v259: R<2>;
	let mut v302: R<2>;
	let mut v303: R<4>;
	let mut v304: R<2>;
	let mut v305: R<4>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v191: R<4>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v378: R<2>;
	let mut v379: u32;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v382: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v323: R<2>;
	let mut v330: R<2>;
	let mut v331: u32;
	let mut v332: R<2>;
	let mut v326: R<4>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v215: u32;
	let mut v333: bool;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v396: R<2>;
	let mut v400: R<2>;
	let mut v402: R<4>;
	let mut v403: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v335: R<2>;
	let mut v373: R<2>;
	let mut v411: bool;
	let mut v350: R<4>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v341: R<4>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v358: R<4>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v425: R<2>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v428: R<2>;
	let mut v429: R<4>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<4>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v416: R<2>;
	let mut v417: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v444: R<4>;
	let mut v445: R<2>;
	let mut v454: R<2>;
	let mut v455: u32;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v577: R<2>;
	let mut v578: u32;
	let mut v579: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v370: u32;
	let mut v459: bool;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v580: bool;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v563: R<2>;
	let mut v564: R<4>;
	let mut v565: R<2>;
	let mut v566: R<4>;
	let mut v567: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: bool;
	let mut v582: R<2>;
	let mut v1264: u32;
	let mut v467: R<4>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v597: R<4>;
	let mut v598: R<4>;
	let mut v599: u64;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: bool;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v485: R<2>;
	let mut v486: u32;
	let mut v487: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v607: R<4>;
	let mut v611: R<4>;
	let mut v680: R<4>;
	let mut v681: R<4>;
	let mut v682: u64;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: bool;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<4>;
	let mut v693: R<2>;
	let mut v488: bool;
	let mut v482: R<2>;
	let mut v483: bool;
	let mut v615: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v698: R<4>;
	let mut v702: R<4>;
	let mut v694: R<2>;
	let mut v695: bool;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v490: R<2>;
	let mut v560: u32;
	let mut v620: bool;
	let mut v706: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<4>;
	let mut v1169: R<4>;
	let mut v1170: R<4>;
	let mut v1171: u64;
	let mut v1173: R<2>;
	let mut v1174: R<2>;
	let mut v1175: bool;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: bool;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v632: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: bool;
	let mut v622: R<2>;
	let mut v711: bool;
	let mut v1179: R<4>;
	let mut v1183: R<4>;
	let mut v506: R<2>;
	let mut v511: R<4>;
	let mut v512: R<4>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v525: R<4>;
	let mut v526: R<2>;
	let mut v528: R<2>;
	let mut v531: R<2>;
	let mut v640: R<2>;
	let mut v641: R<4>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: bool;
	let mut v623: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v629: R<2>;
	let mut v630: bool;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: bool;
	let mut v713: R<4>;
	let mut v1187: R<2>;
	let mut v1189: R<2>;
	let mut v1190: R<2>;
	let mut v1191: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v648: R<2>;
	let mut v649: R<4>;
	let mut v651: R<2>;
	let mut v654: R<2>;
	let mut v677: u32;
	let mut v723: R<2>;
	let mut v724: R<4>;
	let mut v725: R<4>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: bool;
	let mut v714: R<2>;
	let mut v715: bool;
	let mut v1192: bool;
	let mut v522: u32;
	let mut v539: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: bool;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: bool;
	let mut v742: R<2>;
	let mut v743: u32;
	let mut v744: R<4>;
	let mut v738: R<4>;
	let mut v790: R<2>;
	let mut v791: R<4>;
	let mut v792: R<4>;
	let mut v1222: R<2>;
	let mut v1223: R<2>;
	let mut v1224: bool;
	let mut v1194: R<2>;
	let mut v550: R<2>;
	let mut v554: R<4>;
	let mut v555: R<4>;
	let mut v557: R<2>;
	let mut v659: R<2>;
	let mut v664: R<4>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v669: R<2>;
	let mut v745: bool;
	let mut v739: R<2>;
	let mut v740: bool;
	let mut v793: bool;
	let mut v1227: R<2>;
	let mut v1228: R<4>;
	let mut v1229: R<2>;
	let mut v1230: R<2>;
	let mut v1231: R<2>;
	let mut v1232: bool;
	let mut v1217: R<4>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: bool;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: bool;
	let mut v785: R<2>;
	let mut v796: R<4>;
	let mut v798: R<4>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: bool;
	let mut v1235: R<2>;
	let mut v1236: R<4>;
	let mut v1238: R<2>;
	let mut v1241: R<2>;
	let mut v674: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: bool;
	let mut v806: R<4>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v811: R<4>;
	let mut v812: R<4>;
	let mut v815: R<2>;
	let mut v819: R<4>;
	let mut v820: R<4>;
	let mut v821: R<4>;
	let mut v822: u64;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: bool;
	let mut v1242: R<2>;
	let mut v1243: R<2>;
	let mut v1244: bool;
	let mut v761: R<2>;
	let mut v766: R<4>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v771: R<2>;
	let mut v830: R<4>;
	let mut v834: R<4>;
	let mut v988: R<2>;
	let mut v989: u32;
	let mut v990: R<2>;
	let mut v1246: R<2>;
	let mut v1247: R<4>;
	let mut v1248: R<2>;
	let mut v1250: R<2>;
	let mut v1253: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<4>;
	let mut v778: R<4>;
	let mut v779: R<2>;
	let mut v780: bool;
	let mut v838: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v991: bool;
	let mut v1254: R<2>;
	let mut v1255: R<2>;
	let mut v1257: R<2>;
	let mut v1258: R<2>;
	let mut v1259: bool;
	let mut v782: u32;
	let mut v843: bool;
	let mut v1005: R<2>;
	let mut v1006: R<2>;
	let mut v1007: bool;
	let mut v993: R<2>;
	let mut v1261: R<2>;
	let mut v854: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: bool;
	let mut v845: R<2>;
	let mut v1010: R<4>;
	let mut v1011: R<4>;
	let mut v1012: u64;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1016: bool;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: R<2>;
	let mut v1000: R<2>;
	let mut v1001: R<2>;
	let mut v1002: bool;
	let mut v862: R<2>;
	let mut v863: R<4>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: bool;
	let mut v846: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: bool;
	let mut v1020: R<4>;
	let mut v1024: R<4>;
	let mut v1096: R<2>;
	let mut v1097: R<4>;
	let mut v1098: R<4>;
	let mut v1099: u64;
	let mut v1101: R<2>;
	let mut v1102: R<2>;
	let mut v1103: bool;
	let mut v871: R<2>;
	let mut v872: R<4>;
	let mut v875: R<2>;
	let mut v878: R<2>;
	let mut v888: R<4>;
	let mut v890: R<2>;
	let mut v893: R<2>;
	let mut v894: u32;
	let mut v895: R<4>;
	let mut v1028: R<2>;
	let mut v1030: R<2>;
	let mut v1031: R<2>;
	let mut v1032: R<2>;
	let mut v1107: R<4>;
	let mut v1111: R<4>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: bool;
	let mut v896: bool;
	let mut v1033: bool;
	let mut v1115: R<2>;
	let mut v1117: R<2>;
	let mut v1118: R<2>;
	let mut v1119: R<2>;
	let mut v885: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: bool;
	let mut v1044: R<2>;
	let mut v1047: R<2>;
	let mut v1048: R<2>;
	let mut v1049: bool;
	let mut v1035: R<2>;
	let mut v1120: bool;
	let mut v904: R<4>;
	let mut v905: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v911: bool;
	let mut v1052: R<2>;
	let mut v1053: R<4>;
	let mut v1054: R<2>;
	let mut v1055: R<2>;
	let mut v1056: R<2>;
	let mut v1057: bool;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1041: R<2>;
	let mut v1042: bool;
	let mut v1123: R<2>;
	let mut v1124: R<2>;
	let mut v1125: bool;
	let mut v914: R<4>;
	let mut v915: R<4>;
	let mut v916: u64;
	let mut v918: R<2>;
	let mut v919: R<2>;
	let mut v920: bool;
	let mut v923: R<4>;
	let mut v1060: R<4>;
	let mut v1061: R<2>;
	let mut v1062: R<4>;
	let mut v1067: R<2>;
	let mut v1070: R<2>;
	let mut v1093: u32;
	let mut v1128: R<2>;
	let mut v1129: R<4>;
	let mut v1130: R<2>;
	let mut v1131: R<2>;
	let mut v1132: R<2>;
	let mut v1133: bool;
	let mut v928: R<4>;
	let mut v932: R<4>;
	let mut v924: R<2>;
	let mut v925: bool;
	let mut v1071: R<2>;
	let mut v1072: R<2>;
	let mut v1073: bool;
	let mut v1136: R<4>;
	let mut v1137: R<2>;
	let mut v1138: R<4>;
	let mut v1143: R<2>;
	let mut v1146: R<2>;
	let mut v936: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v940: R<4>;
	let mut v983: u32;
	let mut v1075: R<2>;
	let mut v1080: R<4>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1085: R<2>;
	let mut v1147: R<2>;
	let mut v1148: R<2>;
	let mut v1149: bool;
	let mut v941: bool;
	let mut v1086: R<2>;
	let mut v1087: R<2>;
	let mut v1088: bool;
	let mut v1151: R<2>;
	let mut v1152: R<4>;
	let mut v1153: R<2>;
	let mut v1155: R<2>;
	let mut v1158: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: bool;
	let mut v1090: R<2>;
	let mut v1159: R<2>;
	let mut v1160: R<2>;
	let mut v1162: R<2>;
	let mut v1163: R<2>;
	let mut v1164: bool;
	let mut v949: R<2>;
	let mut v950: R<4>;
	let mut v951: R<4>;
	let mut v954: R<2>;
	let mut v955: R<4>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v961: R<2>;
	let mut v962: bool;
	let mut v1166: R<2>;
	let mut v965: R<4>;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v970: R<2>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v976: R<4>;
	let mut v977: R<2>;
	let mut v978: bool;
	let mut v980: R<2>;
	'b5: {
		v5 = k;
		v37 = add64(a0, splat64(180u64 as u64));
		v38 = lda_u32(v37, v5);
		v40 = ceq_r(v38, splat(4294967295u32 as u32));
		v41 = and_r(v5, v40);
		v42 = bic_r(v5, v41);
		v43 = any(&v42);
		if v43 {
			v46 = cgt_r(a3, splat(32u32 as u32));
			v47 = and_r(v42, v46);
			v48 = bsl_r(v47, splat(1u32 as u32), splat(0u32 as u32));
			v49 = orr_r(v41, v47);
			v50 = bic_r(v42, v49);
			v51 = any(&v50);
			if v51 {
				'b8: {
					v56 = fla((fp as u64).wrapping_add(8704), 376);
					v57 = fla((fp as u64).wrapping_add(20736), 376);
					v58 = (l64(a0)[first(&v50) & 7] as u64);
					v60 = eq64(a0, splat64(v58 as u64));
					v61 = bic_r(v50, v60);
					v62 = any(&v61);
					if v62 {
						idc7de34ca0933c76(cx, fp.wrapping_add(134144), v50, a0, a4, a5);
						v66 = fla((fp as u64).wrapping_add(153600), 376);
						cpyb((fp as u64).wrapping_add(20736), (fp as u64).wrapping_add(153600), &v50, 376);
						break 'b8;
					} else {
						id4245475120c9d77(cx, fp.wrapping_add(134144), v50, v58, a4, a5);
						v70 = fla((fp as u64).wrapping_add(153600), 376);
						cpyb((fp as u64).wrapping_add(20736), (fp as u64).wrapping_add(153600), &v50, 376);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(8704), (fp as u64).wrapping_add(20736), &v50, 376);
				v74 = ie824109ba7730fb6(cx, fp.wrapping_add(134144), v50, v56);
				(v76, v77, v78) = (v50, v74, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v79 = any(&v76);
						if v79 {
							v91 = cne_r(v77, splat(4294967295u32 as u32));
							v92 = and_r(v76, v91);
							v93 = any(&v92);
							if v93 {
								v97 = bsl_r(v92, add_r(v78, splat(1u32 as u32)), v78);
								v98 = bic_r(v92, v49);
								v99 = any(&v98);
								if v99 {
									v102 = ie824109ba7730fb6(cx, fp.wrapping_add(134144), v98, v56);
									(v76, v77, v78) = (v98, v102, v97);
									continue 'l9;
								} else {
									v81 = v97;
									break 'b14;
								}
							} else {
								v81 = v78;
								break 'b14;
							}
						} else {
							v81 = v78;
							break 'b14;
						}
					}
					v83 = cgt_r(v81, splat(64u32 as u32));
					v84 = and_r(v50, v83);
					v85 = bsl_r(v84, splat(1u32 as u32), v48);
					v86 = orr_r(v49, v84);
					v87 = bic_r(v50, v86);
					v88 = any(&v87);
					if v88 {
						v105 = ic774bb40d18cb237(cx, fp.wrapping_add(134144), v87, a0, a4, a5, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
						(v108, v109, v110, v111, v112) = (v87, v105, v85, v86, splat(0u32 as u32));
						'l19: loop {
							'b24: {
								v113 = any(&v108);
								if v113 {
									v121 = cne_r(v109, splat(4294967295u32 as u32));
									v122 = and_r(v108, v121);
									v123 = any(&v122);
									if v123 {
										'b31: {
											v126 = lda_u32(v37, v122);
											v127 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v122, a0, v126, v109, splat(2u32 as u32));
											v128 = lda_u32(v37, v122);
											v129 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v122, a0, v128, v109, splat(3u32 as u32));
											v130 = lt64s(v127, splat64((0i64 as i64) as u64));
											v132 = orr_r(v130, ge64s(v127, splat64((64i64 as i64) as u64)));
											v135 = orr_r(v132, ge64s(v129, splat64((64i64 as i64) as u64)));
											v136 = and_r(v122, v135);
											v137 = bsl_r(v136, splat(1u32 as u32), v110);
											v138 = orr_r(v111, v136);
											v139 = bic_r(v122, v138);
											v140 = any(&v139);
											if v140 {
												v143 = ic1c9942479d153f4(cx, fp.wrapping_add(134144), v139, a0, a1, v109);
												v145 = ceq_r(v143, R([vdupq_n_u32(0); 2]));
												v146 = and_r(v139, v145);
												v147 = bic_r(v139, v146);
												v148 = bic_r(v147, v138);
												v149 = any(&v148);
												if v149 {
													(v160, v161, v162) = (v148, 0u32, splat(4294967295u32 as u32));
													'l34: loop {
														'b43: {
															v163 = any(&v160);
															if v163 {
																'b46: {
																	v175 = (v161 < 4u32);
																	if v175 {
																		v179 = bsl_r(v160, ceq_r(v162, splat(4294967295u32 as u32)), splat(if v175 { u32::MAX } else { 0 }));
																		v182 = v179;
																		break 'b46;
																	} else {
																		v182 = splat(if v175 { u32::MAX } else { 0 });
																		break 'b46;
																	}
																}
																v183 = v182;
																v184 = and_r(v160, v183);
																v185 = any(&v184);
																if v185 {
																	'b62: {
																		v191 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(29u32.wrapping_add(v161))) as u64)) as u64));
																		v192 = lda_u32(v191, v184);
																		v194 = ne64(cat_w(v192, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																		v195 = v194;
																		v196 = and_r(v184, v195);
																		v197 = any(&v196);
																		if v197 {
																			v200 = lda_u32(v191, v196);
																			v201 = cat_w(v200, R([vdupq_n_u32(0); 2]));
																			v202 = lda_u32(v37, v196);
																			v203 = idd9f8fe4a68cb271(cx, fp.wrapping_add(134144), v196, a0, v202, v109, splat(5u32 as u32));
																			v205 = bsl_r(v196, eq64(v201, v203), v194);
																			v208 = v205;
																			break 'b62;
																		} else {
																			v208 = v194;
																			break 'b62;
																		}
																	}
																	v209 = v208;
																	v210 = and_r(v184, v209);
																	v211 = bsl_r(v210, splat(v161 as u32), v162);
																	v212 = bic_r(v184, v138);
																	v213 = any(&v212);
																	if v213 {
																		v215 = v161.wrapping_add(1u32);
																		(v160, v161, v162) = (v212, v215, v211);
																		continue 'l34;
																	} else {
																		v165 = v211;
																		break 'b43;
																	}
																} else {
																	v165 = v162;
																	break 'b43;
																}
															} else {
																v165 = v162;
																break 'b43;
															}
														}
														v167 = ceq_r(v165, splat(4294967295u32 as u32));
														v168 = and_r(v148, v167);
														v169 = bsl_r(v168, splat(14u32 as u32), v137);
														v170 = orr_r(v138, v168);
														v171 = bic_r(v148, v146);
														v172 = bic_r(v171, v170);
														v173 = any(&v172);
														if v173 {
															v219 = add_r(a2, mul_r(splat(168u32 as u32), v112));
															v222 = add64(a1, cat_w(add_r(v219, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
															sta_u32(v222, v172, (lo::<2, 4>(v127)));
															v227 = add64(a1, cat_w(add_r(v219, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
															sta_u32(v227, v172, add_r(v165, splat(1u32 as u32)));
															sta_u32(add64(a1, cat_w(add_r(v219, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v172, v112);
															sta_u32(add64(a1, cat_w(add_r(v219, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v172, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v219, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v172, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v219, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v172, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v219, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v172, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v219, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v172, splat(0u32 as u32));
															sta_u64(add64(a1, cat_w(add_r(v219, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v172, splat64(0u64 as u64));
															v259 = bsl_r(v172, add_r(v112, splat(1u32 as u32)), v112);
															(v152, v153, v154) = (v170, v169, v259);
															break 'b31;
														} else {
															(v152, v153, v154) = (v170, v169, v112);
															break 'b31;
														}
													}
												} else {
													(v152, v153, v154) = (v138, v137, v112);
													break 'b31;
												}
											} else {
												(v152, v153, v154) = (v138, v137, v112);
												break 'b31;
											}
										}
										v155 = bic_r(v122, v152);
										v156 = any(&v155);
										if v156 {
											v262 = lda_u32(v37, v155);
											v263 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v155, a0, v262, v109, splat(2u32 as u32));
											v264 = lda_u32(v37, v155);
											v265 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v155, a0, v264, v109, splat(3u32 as u32));
											v266 = ic774bb40d18cb237(cx, fp.wrapping_add(134144), v155, a0, a4, a5, splat(if false { u32::MAX } else { 0 }), v263, v265);
											(v108, v109, v110, v111, v112) = (v155, v266, v153, v152, v154);
											continue 'l19;
										} else {
											(v115, v116) = (v152, v153);
											break 'b24;
										}
									} else {
										(v115, v116) = (v111, v110);
										break 'b24;
									}
								} else {
									(v115, v116) = (v111, v110);
									break 'b24;
								}
							}
							v117 = bic_r(v87, v115);
							v118 = any(&v117);
							if v118 {
								'b37: {
									v269 = fla((fp as u64).wrapping_add(33024), 376);
									v270 = fla((fp as u64).wrapping_add(45056), 376);
									v271 = (l64(a0)[first(&v117) & 7] as u64);
									v273 = eq64(a0, splat64(v271 as u64));
									v274 = bic_r(v117, v273);
									v275 = any(&v274);
									if v275 {
										idc7de34ca0933c76(cx, fp.wrapping_add(134144), v117, a0, a4, a5);
										v279 = fla((fp as u64).wrapping_add(153600), 376);
										cpyb((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(153600), &v117, 376);
										break 'b37;
									} else {
										id4245475120c9d77(cx, fp.wrapping_add(134144), v117, v271, a4, a5);
										v283 = fla((fp as u64).wrapping_add(153600), 376);
										cpyb((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(153600), &v117, 376);
										break 'b37;
									}
								}
								cpyb((fp as u64).wrapping_add(33024), (fp as u64).wrapping_add(45056), &v117, 376);
								v287 = ie824109ba7730fb6(cx, fp.wrapping_add(134144), v117, v269);
								(v289, v290, v291) = (v117, v287, splat64(0u64 as u64));
								'l40: loop {
									'b51: {
										v292 = any(&v289);
										if v292 {
											v297 = cne_r(v290, splat(4294967295u32 as u32));
											v298 = and_r(v289, v297);
											v299 = any(&v298);
											if v299 {
												'b60: {
													v302 = lda_u32(v37, v298);
													v303 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v298, a0, v302, v290, splat(2u32 as u32));
													v304 = lda_u32(v37, v298);
													v305 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v298, a0, v304, v290, splat(3u32 as u32));
													v306 = ge64s(v305, splat64((0i64 as i64) as u64));
													v307 = v306;
													v308 = bic_r(v298, v307);
													v309 = any(&v308);
													if v309 {
														v312 = ic1c9942479d153f4(cx, fp.wrapping_add(134144), v308, a0, a1, v290);
														v313 = bsl_r(v308, v312, v306);
														v316 = v313;
														break 'b60;
													} else {
														v316 = v306;
														break 'b60;
													}
												}
												'b70: {
													v317 = v316;
													v318 = and_r(v298, v317);
													v319 = bic_r(v298, v318);
													v320 = bic_r(v319, v115);
													v321 = any(&v320);
													if v321 {
														v323 = i61d831d7e01dba64(cx, fp.wrapping_add(134144), v320, a0, a4, a5, v303, v305);
														(v330, v331, v332) = (v320, 0u32, splat(if true { u32::MAX } else { 0 }));
														'l69: loop {
															'b81: {
																v333 = any(&v330);
																if v333 {
																	v345 = and_r(clt_r(splat(v331 as u32), v323), v332);
																	v346 = and_r(v330, v345);
																	v347 = any(&v346);
																	if v347 {
																		'b89: {
																			v350 = fla((fp as u64).wrapping_add(58624), 8);
																			v351 = i221dc8dc0912656d(cx, fp.wrapping_add(134144), v346, a0, a1, a4, a5, v290, splat(v331 as u32), v350);
																			v352 = ceq_r(v351, splat(1u32 as u32));
																			v353 = v352;
																			v354 = and_r(v346, v353);
																			v355 = any(&v354);
																			if v355 {
																				v358 = ld64n((fp as u64).wrapping_add(58624) as u64);
																				v359 = i6823c566959310cb(cx, fp.wrapping_add(134144), v354, a0, a1, a4, a5, v358);
																				v360 = bsl_r(v354, v359, v352);
																				v363 = v360;
																				break 'b89;
																			} else {
																				v363 = v352;
																				break 'b89;
																			}
																		}
																		v364 = v363;
																		v365 = and_r(v346, v364);
																		v366 = bsl_r(v365, splat(if false { u32::MAX } else { 0 }), v332);
																		v367 = bic_r(v346, v115);
																		v368 = any(&v367);
																		if v368 {
																			v370 = v331.wrapping_add(1u32);
																			(v330, v331, v332) = (v367, v370, v366);
																			continue 'l69;
																		} else {
																			v335 = v366;
																			break 'b81;
																		}
																	} else {
																		v335 = v332;
																		break 'b81;
																	}
																} else {
																	v335 = v332;
																	break 'b81;
																}
															}
															v336 = v335;
															v337 = and_r(v320, v336);
															v341 = bsl_w(v337, orr_r(v291, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v303), splat(63)))), v291);
															v326 = v341;
															break 'b70;
														}
													} else {
														v326 = v291;
														break 'b70;
													}
												}
												v327 = bic_r(v298, v115);
												v328 = any(&v327);
												if v328 {
													v373 = ie824109ba7730fb6(cx, fp.wrapping_add(134144), v327, v269);
													(v289, v290, v291) = (v327, v373, v326);
													continue 'l40;
												} else {
													v294 = v326;
													break 'b51;
												}
											} else {
												v294 = v291;
												break 'b51;
											}
										} else {
											v294 = v291;
											break 'b51;
										}
									}
									if v118 {
										(v378, v379, v380, v381) = (v117, 0u32, v115, v116);
										'l61: loop {
											'b73: {
												v382 = any(&v378);
												if v382 {
													v390 = clt_r(splat(v379 as u32), a3);
													v391 = and_r(v378, v390);
													v392 = any(&v391);
													if v392 {
														v396 = add_r(a2, splat(168u32.wrapping_mul(v379) as u32));
														v400 = lda_u32(add64(a1, cat_w(add_r(v396, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v391);
														v402 = sx64(v400);
														v403 = ic774bb40d18cb237(cx, fp.wrapping_add(134144), v391, a0, a4, a5, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
														(v406, v407, v408, v409, v410) = (v391, v403, v380, splat(0u32 as u32), v381);
														'l78: loop {
															'b88: {
																v411 = any(&v406);
																if v411 {
																	v420 = cne_r(v407, splat(4294967295u32 as u32));
																	v421 = and_r(v406, v420);
																	v422 = any(&v421);
																	if v422 {
																		'b97: {
																			v425 = lda_u32(v37, v421);
																			v426 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v421, a0, v425, v407, splat(2u32 as u32));
																			v427 = fla((fp as u64).wrapping_add(58624), 8);
																			v428 = lda_u32(v37, v421);
																			v429 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v421, a0, v428, v407, splat(3u32 as u32));
																			stj_u64(v421, v429, |j| (((fp as u64).wrapping_add(58624)).wrapping_add(j as u64 * 8)) as *mut u8);
																			v431 = ne64(v426, v402);
																			v432 = v431;
																			v433 = bic_r(v421, v432);
																			v434 = ld64n((fp as u64).wrapping_add(58624) as u64);
																			v437 = orr_r(v431, lt64s(v434, splat64((0i64 as i64) as u64)));
																			v438 = and_r(v421, v437);
																			v439 = bic_r(v421, v438);
																			v440 = bic_r(v439, v408);
																			v441 = any(&v440);
																			if v441 {
																				v444 = ld64n((fp as u64).wrapping_add(58624) as u64);
																				v445 = i61d831d7e01dba64(cx, fp.wrapping_add(134144), v440, a0, a4, a5, v426, v444);
																				(v454, v455, v456, v457, v458) = (v440, 0u32, v408, v409, v410);
																				'l96: loop {
																					v459 = any(&v454);
																					if v459 {
																						v462 = clt_r(splat(v455 as u32), v445);
																						v463 = and_r(v454, v462);
																						v464 = any(&v463);
																						if v464 {
																							'b120: {
																								v467 = fla((fp as u64).wrapping_add(59392), 8);
																								v468 = i221dc8dc0912656d(cx, fp.wrapping_add(134144), v463, a0, a1, a4, a5, v407, splat(v455 as u32), v467);
																								v470 = cne_r(v468, splat(1u32 as u32));
																								v471 = and_r(v463, v470);
																								v472 = bic_r(v463, v471);
																								v473 = bic_r(v472, v456);
																								v474 = any(&v473);
																								if v474 {
																									(v485, v486, v487) = (v473, 0u32, splat(if false { u32::MAX } else { 0 }));
																									'l119: loop {
																										'b135: {
																											v488 = any(&v485);
																											if v488 {
																												v496 = clt_r(splat(v486 as u32), v457);
																												v497 = and_r(v485, v496);
																												v498 = any(&v497);
																												if v498 {
																													'b151: {
																														v501 = v487;
																														v502 = bic_r(v497, v501);
																														v503 = any(&v502);
																														if v503 {
																															v506 = add_r(v396, splat(40u32 as u32));
																															v511 = lda_u64(add64(a1, cat_w(add_r(v506, splat(8u32.wrapping_mul(v486) as u32)), R([vdupq_n_u32(0); 2]))), v502);
																															v512 = ld64n((fp as u64).wrapping_add(59392) as u64);
																															v514 = bsl_r(v502, eq64(v511, v512), v487);
																															v517 = v514;
																															break 'b151;
																														} else {
																															v517 = v487;
																															break 'b151;
																														}
																													}
																													v518 = bsl_r(v497, v517, v487);
																													v519 = bic_r(v497, v456);
																													v520 = any(&v519);
																													if v520 {
																														v522 = v486.wrapping_add(1u32);
																														(v485, v486, v487) = (v519, v522, v518);
																														continue 'l119;
																													} else {
																														v490 = v518;
																														break 'b135;
																													}
																												} else {
																													v490 = v487;
																													break 'b135;
																												}
																											} else {
																												v490 = v487;
																												break 'b135;
																											}
																										}
																										'b152: {
																											v491 = v490;
																											v492 = bic_r(v473, v491);
																											v493 = any(&v492);
																											if v493 {
																												v525 = ld64n((fp as u64).wrapping_add(59392) as u64);
																												v526 = i21bc7123a25299be(cx, fp.wrapping_add(134144), v492, a0, a4, a5, v402, v525);
																												v528 = bsl_r(v492, ceq_r(v526, R([vdupq_n_u32(0); 2])), v490);
																												v531 = v528;
																												break 'b152;
																											} else {
																												v531 = v490;
																												break 'b152;
																											}
																										}
																										v532 = v531;
																										v533 = and_r(v473, v532);
																										v534 = orr_r(v471, v533);
																										v535 = bic_r(v473, v534);
																										v536 = bic_r(v535, v456);
																										v537 = any(&v536);
																										if v537 {
																											v539 = add_r(v457, splat(1u32 as u32));
																											v541 = cge_r(v539, splat(16u32 as u32));
																											v542 = and_r(v536, v541);
																											v543 = bsl_r(v542, splat(2u32 as u32), v458);
																											v544 = orr_r(v456, v542);
																											v545 = bic_r(v536, v534);
																											v546 = bic_r(v545, v544);
																											v547 = any(&v546);
																											if v547 {
																												v550 = add_r(v396, splat(40u32 as u32));
																												v554 = add64(a1, cat_w(add_r(v550, mul_r(splat(8u32 as u32), v457)), R([vdupq_n_u32(0); 2])));
																												v555 = ld64n((fp as u64).wrapping_add(59392) as u64);
																												sta_u64(v554, v546, v555);
																												v557 = bsl_r(v546, v539, v457);
																												(v479, v480, v481) = (v544, v557, v543);
																												break 'b120;
																											} else {
																												(v479, v480, v481) = (v544, v457, v543);
																												break 'b120;
																											}
																										} else {
																											(v479, v480, v481) = (v456, v457, v458);
																											break 'b120;
																										}
																									}
																								} else {
																									(v479, v480, v481) = (v456, v457, v458);
																									break 'b120;
																								}
																							}
																							v482 = bic_r(v463, v479);
																							v483 = any(&v482);
																							if v483 {
																								v560 = v455.wrapping_add(1u32);
																								(v454, v455, v456, v457, v458) = (v482, v560, v479, v480, v481);
																								continue 'l96;
																							} else {
																								(v448, v449, v450) = (v479, v480, v481);
																								break 'b97;
																							}
																						} else {
																							(v448, v449, v450) = (v456, v457, v458);
																							break 'b97;
																						}
																					} else {
																						(v448, v449, v450) = (v456, v457, v458);
																						break 'b97;
																					}
																				}
																			} else {
																				(v448, v449, v450) = (v408, v409, v410);
																				break 'b97;
																			}
																		}
																		v451 = bic_r(v421, v448);
																		v452 = any(&v451);
																		if v452 {
																			v563 = lda_u32(v37, v451);
																			v564 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v451, a0, v563, v407, splat(2u32 as u32));
																			v565 = lda_u32(v37, v451);
																			v566 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v451, a0, v565, v407, splat(3u32 as u32));
																			v567 = ic774bb40d18cb237(cx, fp.wrapping_add(134144), v451, a0, a4, a5, splat(if false { u32::MAX } else { 0 }), v564, v566);
																			(v406, v407, v408, v409, v410) = (v451, v567, v448, v449, v450);
																			continue 'l78;
																		} else {
																			(v413, v414, v415) = (v448, v449, v450);
																			break 'b88;
																		}
																	} else {
																		(v413, v414, v415) = (v408, v409, v410);
																		break 'b88;
																	}
																} else {
																	(v413, v414, v415) = (v408, v409, v410);
																	break 'b88;
																}
															}
															'b99: {
																v416 = bic_r(v391, v413);
																v417 = any(&v416);
																if v417 {
																	(v577, v578, v579) = (v416, 0u32, splat(0u32 as u32));
																	'l98: loop {
																		'b112: {
																			v580 = any(&v577);
																			if v580 {
																				v592 = clt_r(splat(v578 as u32), v414);
																				v593 = and_r(v577, v592);
																				v594 = any(&v593);
																				if v594 {
																					'b121: {
																						v597 = fla((fp as u64).wrapping_add(58880), 376);
																						v598 = fla((fp as u64).wrapping_add(70912), 376);
																						v599 = (l64(a0)[first(&v593) & 7] as u64);
																						v601 = eq64(a0, splat64(v599 as u64));
																						v602 = bic_r(v593, v601);
																						v603 = any(&v602);
																						if v603 {
																							idc7de34ca0933c76(cx, fp.wrapping_add(134144), v593, a0, a4, a5);
																							v607 = fla((fp as u64).wrapping_add(153600), 376);
																							cpyb((fp as u64).wrapping_add(70912), (fp as u64).wrapping_add(153600), &v593, 376);
																							break 'b121;
																						} else {
																							id4245475120c9d77(cx, fp.wrapping_add(134144), v593, v599, a4, a5);
																							v611 = fla((fp as u64).wrapping_add(153600), 376);
																							cpyb((fp as u64).wrapping_add(70912), (fp as u64).wrapping_add(153600), &v593, 376);
																							break 'b121;
																						}
																					}
																					cpyb((fp as u64).wrapping_add(58880), (fp as u64).wrapping_add(70912), &v593, 376);
																					v615 = ie824109ba7730fb6(cx, fp.wrapping_add(134144), v593, v597);
																					(v617, v618, v619) = (v593, v615, splat(if false { u32::MAX } else { 0 }));
																					'l129: loop {
																						'b147: {
																							v620 = any(&v617);
																							if v620 {
																								v632 = cne_r(v618, splat(4294967295u32 as u32));
																								v635 = and_r(v632, ceq_r(v619, R([vdupq_n_u32(0); 2])));
																								v636 = and_r(v617, v635);
																								v637 = any(&v636);
																								if v637 {
																									'b165: {
																										v640 = lda_u32(v37, v636);
																										v641 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v636, a0, v640, v618, splat(2u32 as u32));
																										v642 = eq64(v641, v402);
																										v643 = v642;
																										v644 = and_r(v636, v643);
																										v645 = any(&v644);
																										if v645 {
																											v648 = lda_u32(v37, v644);
																											v649 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v644, a0, v648, v618, splat(3u32 as u32));
																											v651 = bsl_r(v644, ge64s(v649, splat64((0i64 as i64) as u64)), v642);
																											v654 = v651;
																											break 'b165;
																										} else {
																											v654 = v642;
																											break 'b165;
																										}
																									}
																									'b182: {
																										v655 = v654;
																										v656 = and_r(v636, v655);
																										v657 = any(&v656);
																										if v657 {
																											v659 = add_r(v396, splat(40u32 as u32));
																											v664 = lda_u64(add64(a1, cat_w(add_r(v659, splat(8u32.wrapping_mul(v578) as u32)), R([vdupq_n_u32(0); 2]))), v656);
																											v665 = i1577f03b2c3341e8(cx, fp.wrapping_add(134144), v656, a0, a1, a4, a5, v618, v664);
																											v666 = bsl_r(v656, v665, v654);
																											v669 = v666;
																											break 'b182;
																										} else {
																											v669 = v654;
																											break 'b182;
																										}
																									}
																									v670 = bsl_r(v636, v669, v619);
																									v671 = bic_r(v636, v413);
																									v672 = any(&v671);
																									if v672 {
																										v674 = ie824109ba7730fb6(cx, fp.wrapping_add(134144), v671, v597);
																										(v617, v618, v619) = (v671, v674, v670);
																										continue 'l129;
																									} else {
																										v622 = v670;
																										break 'b147;
																									}
																								} else {
																									v622 = v619;
																									break 'b147;
																								}
																							} else {
																								v622 = v619;
																								break 'b147;
																							}
																						}
																						v623 = bic_r(v593, v413);
																						v625 = ceq_r(v622, R([vdupq_n_u32(0); 2]));
																						v626 = and_r(v623, v625);
																						v629 = bsl_r(v626, orr_r(v579, splat(1u32.wrapping_shl(v578 as u32) as u32)), v579);
																						v630 = any(&v623);
																						if v630 {
																							v677 = v578.wrapping_add(1u32);
																							(v577, v578, v579) = (v623, v677, v629);
																							continue 'l98;
																						} else {
																							v582 = v629;
																							break 'b112;
																						}
																					}
																				} else {
																					v582 = v579;
																					break 'b112;
																				}
																			} else {
																				v582 = v579;
																				break 'b112;
																			}
																		}
																		'b124: {
																			v584 = cne_r(v582, splat(0u32 as u32));
																			v585 = bic_r(v416, v584);
																			v587 = add_r(splat(1u32 as u32), bsl_r(v585, splat(0u32 as u32), splat(1u32 as u32)));
																			v588 = and_r(v416, v584);
																			v589 = any(&v588);
																			if v589 {
																				'b130: {
																					v680 = fla((fp as u64).wrapping_add(59392), 376);
																					v681 = fla((fp as u64).wrapping_add(71424), 376);
																					v682 = (l64(a0)[first(&v588) & 7] as u64);
																					v684 = eq64(a0, splat64(v682 as u64));
																					v685 = bic_r(v588, v684);
																					v686 = any(&v685);
																					if v686 {
																						idc7de34ca0933c76(cx, fp.wrapping_add(134144), v588, a0, a4, a5);
																						v698 = fla((fp as u64).wrapping_add(153600), 376);
																						cpyb((fp as u64).wrapping_add(71424), (fp as u64).wrapping_add(153600), &v588, 376);
																						break 'b130;
																					} else {
																						id4245475120c9d77(cx, fp.wrapping_add(134144), v588, v682, a4, a5);
																						v702 = fla((fp as u64).wrapping_add(153600), 376);
																						cpyb((fp as u64).wrapping_add(71424), (fp as u64).wrapping_add(153600), &v588, 376);
																						break 'b130;
																					}
																				}
																				cpyb((fp as u64).wrapping_add(59392), (fp as u64).wrapping_add(71424), &v588, 376);
																				v706 = ie824109ba7730fb6(cx, fp.wrapping_add(134144), v588, v680);
																				(v708, v709, v710) = (v588, v706, splat64((0i64 as i64) as u64));
																				'l138: loop {
																					'b159: {
																						v711 = any(&v708);
																						if v711 {
																							v718 = cne_r(v709, splat(4294967295u32 as u32));
																							v719 = and_r(v708, v718);
																							v720 = any(&v719);
																							if v720 {
																								'b177: {
																									v723 = lda_u32(v37, v719);
																									v724 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v719, a0, v723, v709, splat(2u32 as u32));
																									v725 = v724;
																									v729 = eq64(and_r(shrv64(v294, and_r(lo::<2, 4>(v725), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																									v730 = and_r(v719, v729);
																									v731 = bic_r(v719, v730);
																									v732 = bic_r(v731, v413);
																									v733 = any(&v732);
																									if v733 {
																										(v742, v743, v744) = (v732, 0u32, v710);
																										'l176: loop {
																											v745 = any(&v742);
																											if v745 {
																												v748 = clt_r(splat(v743 as u32), v414);
																												v749 = and_r(v742, v748);
																												v750 = any(&v749);
																												if v750 {
																													'b207: {
																														v755 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v582.0[r], vdupq_n_s32(-(((v743 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
																														v756 = v755;
																														v757 = and_r(v749, v756);
																														v758 = any(&v757);
																														if v758 {
																															v761 = add_r(v396, splat(40u32 as u32));
																															v766 = lda_u64(add64(a1, cat_w(add_r(v761, splat(8u32.wrapping_mul(v743) as u32)), R([vdupq_n_u32(0); 2]))), v757);
																															v767 = i9960fc267ba0f69d(cx, fp.wrapping_add(134144), v757, a0, a1, a4, a5, v709, v766);
																															v768 = bsl_r(v757, v767, v755);
																															v771 = v768;
																															break 'b207;
																														} else {
																															v771 = v755;
																															break 'b207;
																														}
																													}
																													v772 = v771;
																													v773 = and_r(v749, v772);
																													v774 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v725), splat(63)));
																													v778 = bsl_w(v773, orr_r(v744, v774), v744);
																													v779 = bic_r(v749, v413);
																													v780 = any(&v779);
																													if v780 {
																														v782 = v743.wrapping_add(1u32);
																														(v742, v743, v744) = (v779, v782, v778);
																														continue 'l176;
																													} else {
																														v738 = v778;
																														break 'b177;
																													}
																												} else {
																													v738 = v744;
																													break 'b177;
																												}
																											} else {
																												v738 = v744;
																												break 'b177;
																											}
																										}
																									} else {
																										v738 = v710;
																										break 'b177;
																									}
																								}
																								v739 = bic_r(v719, v413);
																								v740 = any(&v739);
																								if v740 {
																									v785 = ie824109ba7730fb6(cx, fp.wrapping_add(134144), v739, v680);
																									(v708, v709, v710) = (v739, v785, v738);
																									continue 'l138;
																								} else {
																									v713 = v738;
																									break 'b159;
																								}
																							} else {
																								v713 = v710;
																								break 'b159;
																							}
																						} else {
																							v713 = v710;
																							break 'b159;
																						}
																					}
																					v714 = bic_r(v588, v413);
																					v715 = any(&v714);
																					if v715 {
																						(v790, v791, v792) = (v714, v713, splat64(0u64 as u64));
																						'l178: loop {
																							'b197: {
																								v793 = any(&v790);
																								if v793 {
																									v796 = v791;
																									v798 = and_r(v796, mvn_r(v792));
																									v800 = ne64(v798, splat64(0u64 as u64));
																									v801 = and_r(v790, v800);
																									v802 = any(&v801);
																									if v802 {
																										'b208: {
																											v806 = v798;
																											v808 = eq64(v806, splat64(0u64 as u64));
																											v809 = bic_r(v801, v808);
																											v811 = and_r(v806, sub64(splat64(0u64 as u64), v806));
																											v812 = { let w0 = l64(v811); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
																											v815 = bsl_r(v809, sub_r(splat(63u32 as u32), (lo::<2, 4>(v812))), splat(64u32 as u32));
																											v819 = bsl_w(v801, orr_r(v792, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v815, R([vdupq_n_u32(0); 2]))), splat(63)))), v792);
																											v820 = fla((fp as u64).wrapping_add(84224), 376);
																											v821 = fla((fp as u64).wrapping_add(96256), 376);
																											v822 = (l64(a0)[first(&v801) & 7] as u64);
																											v824 = eq64(a0, splat64(v822 as u64));
																											v825 = bic_r(v801, v824);
																											v826 = any(&v825);
																											if v826 {
																												idc7de34ca0933c76(cx, fp.wrapping_add(134144), v801, a0, a4, a5);
																												v830 = fla((fp as u64).wrapping_add(153600), 376);
																												cpyb((fp as u64).wrapping_add(96256), (fp as u64).wrapping_add(153600), &v801, 376);
																												break 'b208;
																											} else {
																												id4245475120c9d77(cx, fp.wrapping_add(134144), v801, v822, a4, a5);
																												v834 = fla((fp as u64).wrapping_add(153600), 376);
																												cpyb((fp as u64).wrapping_add(96256), (fp as u64).wrapping_add(153600), &v801, 376);
																												break 'b208;
																											}
																										}
																										cpyb((fp as u64).wrapping_add(84224), (fp as u64).wrapping_add(96256), &v801, 376);
																										v838 = ie824109ba7730fb6(cx, fp.wrapping_add(134144), v801, v820);
																										(v840, v841, v842) = (v801, v838, splat(4294967295u32 as u32));
																										'l213: loop {
																											'b225: {
																												v843 = any(&v840);
																												if v843 {
																													v854 = cne_r(v841, splat(4294967295u32 as u32));
																													v857 = and_r(v854, ceq_r(v842, splat(4294967295u32 as u32)));
																													v858 = and_r(v840, v857);
																													v859 = any(&v858);
																													if v859 {
																														'b237: {
																															v862 = lda_u32(v37, v858);
																															v863 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v858, a0, v862, v841, splat(2u32 as u32));
																															v865 = eq64(v863, cat_w(v815, R([vdupq_n_u32(0); 2])));
																															v866 = v865;
																															v867 = and_r(v858, v866);
																															v868 = any(&v867);
																															if v868 {
																																v871 = lda_u32(v37, v867);
																																v872 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v867, a0, v871, v841, splat(3u32 as u32));
																																v875 = bsl_r(v867, eq64(v872, splat64((((-1i64 as i32) as i64)) as u64)), v865);
																																v878 = v875;
																																break 'b237;
																															} else {
																																v878 = v865;
																																break 'b237;
																															}
																														}
																														v879 = v878;
																														v880 = and_r(v858, v879);
																														v881 = bsl_r(v880, v841, v842);
																														v882 = bic_r(v858, v413);
																														v883 = any(&v882);
																														if v883 {
																															v885 = ie824109ba7730fb6(cx, fp.wrapping_add(134144), v882, v820);
																															(v840, v841, v842) = (v882, v885, v881);
																															continue 'l213;
																														} else {
																															v845 = v881;
																															break 'b225;
																														}
																													} else {
																														v845 = v842;
																														break 'b225;
																													}
																												} else {
																													v845 = v842;
																													break 'b225;
																												}
																											}
																											v846 = bic_r(v801, v413);
																											v848 = ceq_r(v845, splat(4294967295u32 as u32));
																											v849 = and_r(v846, v848);
																											v850 = bic_r(v846, v849);
																											v851 = bic_r(v850, v413);
																											v852 = any(&v851);
																											if v852 {
																												v888 = cat_w(v815, R([vdupq_n_u32(0); 2]));
																												v890 = i61d831d7e01dba64(cx, fp.wrapping_add(134144), v851, a0, a4, a5, v888, splat64((((-1i64 as i32) as i64)) as u64));
																												(v893, v894, v895) = (v851, 0u32, v791);
																												'l238: loop {
																													v896 = any(&v893);
																													if v896 {
																														v899 = clt_r(splat(v894 as u32), v890);
																														v900 = and_r(v893, v899);
																														v901 = any(&v900);
																														if v901 {
																															'b265: {
																																v904 = fla((fp as u64).wrapping_add(108800), 8);
																																v905 = i221dc8dc0912656d(cx, fp.wrapping_add(134144), v900, a0, a1, a4, a5, v845, splat(v894 as u32), v904);
																																v907 = cne_r(v905, splat(1u32 as u32));
																																v908 = and_r(v900, v907);
																																v909 = bic_r(v900, v908);
																																v910 = bic_r(v909, v413);
																																v911 = any(&v910);
																																if v911 {
																																	'b269: {
																																		v914 = fla((fp as u64).wrapping_add(109056), 376);
																																		v915 = fla((fp as u64).wrapping_add(121088), 376);
																																		v916 = (l64(a0)[first(&v910) & 7] as u64);
																																		v918 = eq64(a0, splat64(v916 as u64));
																																		v919 = bic_r(v910, v918);
																																		v920 = any(&v919);
																																		if v920 {
																																			idc7de34ca0933c76(cx, fp.wrapping_add(134144), v910, a0, a4, a5);
																																			v928 = fla((fp as u64).wrapping_add(153600), 376);
																																			cpyb((fp as u64).wrapping_add(121088), (fp as u64).wrapping_add(153600), &v910, 376);
																																			break 'b269;
																																		} else {
																																			id4245475120c9d77(cx, fp.wrapping_add(134144), v910, v916, a4, a5);
																																			v932 = fla((fp as u64).wrapping_add(153600), 376);
																																			cpyb((fp as u64).wrapping_add(121088), (fp as u64).wrapping_add(153600), &v910, 376);
																																			break 'b269;
																																		}
																																	}
																																	cpyb((fp as u64).wrapping_add(109056), (fp as u64).wrapping_add(121088), &v910, 376);
																																	v936 = ie824109ba7730fb6(cx, fp.wrapping_add(134144), v910, v914);
																																	(v938, v939, v940) = (v910, v936, v895);
																																	'l275: loop {
																																		v941 = any(&v938);
																																		if v941 {
																																			v944 = cne_r(v939, splat(4294967295u32 as u32));
																																			v945 = and_r(v938, v944);
																																			v946 = any(&v945);
																																			if v946 {
																																				'b290: {
																																					v949 = lda_u32(v37, v945);
																																					v950 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v945, a0, v949, v939, splat(2u32 as u32));
																																					v951 = v950;
																																					v954 = ne64(and_r(shrv64(v294, and_r(lo::<2, 4>(v951), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																																					v955 = v940;
																																					v959 = and_r(v954, eq64(and_r(shrv64(v955, and_r(lo::<2, 4>(v951), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																																					v960 = v959;
																																					v961 = and_r(v945, v960);
																																					v962 = any(&v961);
																																					if v962 {
																																						v965 = ld64n((fp as u64).wrapping_add(108800) as u64);
																																						v966 = i9960fc267ba0f69d(cx, fp.wrapping_add(134144), v961, a0, a1, a4, a5, v939, v965);
																																						v967 = bsl_r(v961, v966, v959);
																																						v970 = v967;
																																						break 'b290;
																																					} else {
																																						v970 = v959;
																																						break 'b290;
																																					}
																																				}
																																				v971 = v970;
																																				v972 = and_r(v945, v971);
																																				v976 = bsl_w(v972, orr_r(v955, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v951), splat(63)))), v940);
																																				v977 = bic_r(v945, v413);
																																				v978 = any(&v977);
																																				if v978 {
																																					v980 = ie824109ba7730fb6(cx, fp.wrapping_add(134144), v977, v914);
																																					(v938, v939, v940) = (v977, v980, v976);
																																					continue 'l275;
																																				} else {
																																					v923 = v976;
																																					break 'b265;
																																				}
																																			} else {
																																				v923 = v940;
																																				break 'b265;
																																			}
																																		} else {
																																			v923 = v940;
																																			break 'b265;
																																		}
																																	}
																																} else {
																																	v923 = v895;
																																	break 'b265;
																																}
																															}
																															v924 = bic_r(v900, v413);
																															v925 = any(&v924);
																															if v925 {
																																v983 = v894.wrapping_add(1u32);
																																(v893, v894, v895) = (v924, v983, v923);
																																continue 'l238;
																															} else {
																																(v790, v791, v792) = (v846, v923, v819);
																																continue 'l178;
																															}
																														} else {
																															(v790, v791, v792) = (v846, v895, v819);
																															continue 'l178;
																														}
																													} else {
																														(v790, v791, v792) = (v846, v895, v819);
																														continue 'l178;
																													}
																												}
																											} else {
																												(v790, v791, v792) = (v846, v791, v819);
																												continue 'l178;
																											}
																										}
																									} else {
																										break 'b197;
																									}
																								} else {
																									break 'b197;
																								}
																							}
																							if v715 {
																								(v988, v989, v990) = (v714, 0u32, splat(0u32 as u32));
																								'l209: loop {
																									'b222: {
																										v991 = any(&v988);
																										if v991 {
																											v1005 = clt_r(splat(v989 as u32), v414);
																											v1006 = and_r(v988, v1005);
																											v1007 = any(&v1006);
																											if v1007 {
																												'b234: {
																													v1010 = fla((fp as u64).wrapping_add(84224), 376);
																													v1011 = fla((fp as u64).wrapping_add(96256), 376);
																													v1012 = (l64(a0)[first(&v1006) & 7] as u64);
																													v1014 = eq64(a0, splat64(v1012 as u64));
																													v1015 = bic_r(v1006, v1014);
																													v1016 = any(&v1015);
																													if v1016 {
																														idc7de34ca0933c76(cx, fp.wrapping_add(134144), v1006, a0, a4, a5);
																														v1020 = fla((fp as u64).wrapping_add(153600), 376);
																														cpyb((fp as u64).wrapping_add(96256), (fp as u64).wrapping_add(153600), &v1006, 376);
																														break 'b234;
																													} else {
																														id4245475120c9d77(cx, fp.wrapping_add(134144), v1006, v1012, a4, a5);
																														v1024 = fla((fp as u64).wrapping_add(153600), 376);
																														cpyb((fp as u64).wrapping_add(96256), (fp as u64).wrapping_add(153600), &v1006, 376);
																														break 'b234;
																													}
																												}
																												cpyb((fp as u64).wrapping_add(84224), (fp as u64).wrapping_add(96256), &v1006, 376);
																												v1028 = ie824109ba7730fb6(cx, fp.wrapping_add(134144), v1006, v1010);
																												(v1030, v1031, v1032) = (v1006, v1028, splat(if false { u32::MAX } else { 0 }));
																												'l239: loop {
																													'b252: {
																														v1033 = any(&v1030);
																														if v1033 {
																															v1044 = cne_r(v1031, splat(4294967295u32 as u32));
																															v1047 = and_r(v1044, ceq_r(v1032, R([vdupq_n_u32(0); 2])));
																															v1048 = and_r(v1030, v1047);
																															v1049 = any(&v1048);
																															if v1049 {
																																'b266: {
																																	v1052 = lda_u32(v37, v1048);
																																	v1053 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v1048, a0, v1052, v1031, splat(3u32 as u32));
																																	v1054 = lt64s(v1053, splat64((0i64 as i64) as u64));
																																	v1055 = v1054;
																																	v1056 = and_r(v1048, v1055);
																																	v1057 = any(&v1056);
																																	if v1057 {
																																		v1060 = v791;
																																		v1061 = lda_u32(v37, v1056);
																																		v1062 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v1056, a0, v1061, v1031, splat(2u32 as u32));
																																		v1067 = bsl_r(v1056, ne64(and_r(shrv64(v1060, and_r(lo::<2, 4>(v1062), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v1054);
																																		v1070 = v1067;
																																		break 'b266;
																																	} else {
																																		v1070 = v1054;
																																		break 'b266;
																																	}
																																}
																																'b276: {
																																	v1071 = v1070;
																																	v1072 = and_r(v1048, v1071);
																																	v1073 = any(&v1072);
																																	if v1073 {
																																		v1075 = add_r(v396, splat(40u32 as u32));
																																		v1080 = lda_u64(add64(a1, cat_w(add_r(v1075, splat(8u32.wrapping_mul(v989) as u32)), R([vdupq_n_u32(0); 2]))), v1072);
																																		v1081 = i1577f03b2c3341e8(cx, fp.wrapping_add(134144), v1072, a0, a1, a4, a5, v1031, v1080);
																																		v1082 = bsl_r(v1072, v1081, v1070);
																																		v1085 = v1082;
																																		break 'b276;
																																	} else {
																																		v1085 = v1070;
																																		break 'b276;
																																	}
																																}
																																v1086 = bsl_r(v1048, v1085, v1032);
																																v1087 = bic_r(v1048, v413);
																																v1088 = any(&v1087);
																																if v1088 {
																																	v1090 = ie824109ba7730fb6(cx, fp.wrapping_add(134144), v1087, v1010);
																																	(v1030, v1031, v1032) = (v1087, v1090, v1086);
																																	continue 'l239;
																																} else {
																																	v1035 = v1086;
																																	break 'b252;
																																}
																															} else {
																																v1035 = v1032;
																																break 'b252;
																															}
																														} else {
																															v1035 = v1032;
																															break 'b252;
																														}
																													}
																													v1036 = bic_r(v1006, v413);
																													v1037 = v1035;
																													v1038 = and_r(v1036, v1037);
																													v1041 = bsl_r(v1038, orr_r(v990, splat(1u32.wrapping_shl(v989 as u32) as u32)), v990);
																													v1042 = any(&v1036);
																													if v1042 {
																														v1093 = v989.wrapping_add(1u32);
																														(v988, v989, v990) = (v1036, v1093, v1041);
																														continue 'l209;
																													} else {
																														v993 = v1041;
																														break 'b222;
																													}
																												}
																											} else {
																												v993 = v990;
																												break 'b222;
																											}
																										} else {
																											v993 = v990;
																											break 'b222;
																										}
																									}
																									v997 = cne_r(and_r(v582, mvn_r(v993)), splat(0u32 as u32));
																									v998 = and_r(v714, v997);
																									v999 = bsl_r(v998, splat(15u32 as u32), v415);
																									v1000 = orr_r(v413, v998);
																									v1001 = bic_r(v714, v1000);
																									v1002 = any(&v1001);
																									if v1002 {
																										'b240: {
																											v1096 = bsl_r(v1001, splat(1u32 as u32), splat(0u32 as u32));
																											v1097 = fla((fp as u64).wrapping_add(83712), 376);
																											v1098 = fla((fp as u64).wrapping_add(95744), 376);
																											v1099 = (l64(a0)[first(&v1001) & 7] as u64);
																											v1101 = eq64(a0, splat64(v1099 as u64));
																											v1102 = bic_r(v1001, v1101);
																											v1103 = any(&v1102);
																											if v1103 {
																												idc7de34ca0933c76(cx, fp.wrapping_add(134144), v1001, a0, a4, a5);
																												v1107 = fla((fp as u64).wrapping_add(153600), 376);
																												cpyb((fp as u64).wrapping_add(95744), (fp as u64).wrapping_add(153600), &v1001, 376);
																												break 'b240;
																											} else {
																												id4245475120c9d77(cx, fp.wrapping_add(134144), v1001, v1099, a4, a5);
																												v1111 = fla((fp as u64).wrapping_add(153600), 376);
																												cpyb((fp as u64).wrapping_add(95744), (fp as u64).wrapping_add(153600), &v1001, 376);
																												break 'b240;
																											}
																										}
																										cpyb((fp as u64).wrapping_add(83712), (fp as u64).wrapping_add(95744), &v1001, 376);
																										v1115 = ie824109ba7730fb6(cx, fp.wrapping_add(134144), v1001, v1097);
																										(v1117, v1118, v1119) = (v1001, v1115, v1096);
																										'l247: loop {
																											v1120 = any(&v1117);
																											if v1120 {
																												v1123 = cne_r(v1118, splat(4294967295u32 as u32));
																												v1124 = and_r(v1117, v1123);
																												v1125 = any(&v1124);
																												if v1125 {
																													'b274: {
																														v1128 = lda_u32(v37, v1124);
																														v1129 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v1124, a0, v1128, v1118, splat(3u32 as u32));
																														v1130 = lt64s(v1129, splat64((0i64 as i64) as u64));
																														v1131 = v1130;
																														v1132 = and_r(v1124, v1131);
																														v1133 = any(&v1132);
																														if v1133 {
																															v1136 = v791;
																															v1137 = lda_u32(v37, v1132);
																															v1138 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v1132, a0, v1137, v1118, splat(2u32 as u32));
																															v1143 = bsl_r(v1132, ne64(and_r(shrv64(v1136, and_r(lo::<2, 4>(v1138), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v1130);
																															v1146 = v1143;
																															break 'b274;
																														} else {
																															v1146 = v1130;
																															break 'b274;
																														}
																													}
																													'b283: {
																														v1147 = v1146;
																														v1148 = and_r(v1124, v1147);
																														v1149 = any(&v1148);
																														if v1149 {
																															v1151 = lda_u32(v37, v1148);
																															v1152 = idd9f8fe4a68cb271(cx, fp.wrapping_add(134144), v1148, a0, v1151, v1118, splat(4u32 as u32));
																															v1153 = i62fd701afd87c6c4(cx, fp.wrapping_add(134144), v1148, a1, v1152);
																															v1155 = bsl_r(v1148, ceq_r(v1153, R([vdupq_n_u32(0); 2])), v1146);
																															v1158 = v1155;
																															break 'b283;
																														} else {
																															v1158 = v1146;
																															break 'b283;
																														}
																													}
																													v1159 = v1158;
																													v1160 = and_r(v1124, v1159);
																													v1162 = bsl_r(v1160, add_r(v1119, splat(1u32 as u32)), v1119);
																													v1163 = bic_r(v1124, v1000);
																													v1164 = any(&v1163);
																													if v1164 {
																														v1166 = ie824109ba7730fb6(cx, fp.wrapping_add(134144), v1163, v1097);
																														(v1117, v1118, v1119) = (v1163, v1166, v1162);
																														continue 'l247;
																													} else {
																														(v689, v690, v691, v692, v693) = (v1000, v993, v1162, v791, v999);
																														break 'b124;
																													}
																												} else {
																													(v689, v690, v691, v692, v693) = (v1000, v993, v1119, v791, v999);
																													break 'b124;
																												}
																											} else {
																												(v689, v690, v691, v692, v693) = (v1000, v993, v1119, v791, v999);
																												break 'b124;
																											}
																										}
																									} else {
																										(v689, v690, v691, v692, v693) = (v1000, v993, splat(0u32 as u32), v791, v999);
																										break 'b124;
																									}
																								}
																							} else {
																								(v689, v690, v691, v692, v693) = (v413, splat(0u32 as u32), splat(0u32 as u32), v791, v415);
																								break 'b124;
																							}
																						}
																					} else {
																						(v689, v690, v691, v692, v693) = (v413, splat(0u32 as u32), splat(0u32 as u32), v713, v415);
																						break 'b124;
																					}
																				}
																			} else {
																				(v689, v690, v691, v692, v693) = (v413, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), v415);
																				break 'b124;
																			}
																		}
																		v694 = bic_r(v416, v689);
																		v695 = any(&v694);
																		if v695 {
																			'b150: {
																				v1169 = fla((fp as u64).wrapping_add(59392), 376);
																				v1170 = fla((fp as u64).wrapping_add(71424), 376);
																				v1171 = (l64(a0)[first(&v694) & 7] as u64);
																				v1173 = eq64(a0, splat64(v1171 as u64));
																				v1174 = bic_r(v694, v1173);
																				v1175 = any(&v1174);
																				if v1175 {
																					idc7de34ca0933c76(cx, fp.wrapping_add(134144), v694, a0, a4, a5);
																					v1179 = fla((fp as u64).wrapping_add(153600), 376);
																					cpyb((fp as u64).wrapping_add(71424), (fp as u64).wrapping_add(153600), &v694, 376);
																					break 'b150;
																				} else {
																					id4245475120c9d77(cx, fp.wrapping_add(134144), v694, v1171, a4, a5);
																					v1183 = fla((fp as u64).wrapping_add(153600), 376);
																					cpyb((fp as u64).wrapping_add(71424), (fp as u64).wrapping_add(153600), &v694, 376);
																					break 'b150;
																				}
																			}
																			cpyb((fp as u64).wrapping_add(59392), (fp as u64).wrapping_add(71424), &v694, 376);
																			v1187 = ie824109ba7730fb6(cx, fp.wrapping_add(134144), v694, v1169);
																			(v1189, v1190, v1191) = (v694, v1187, v587);
																			'l160: loop {
																				'b181: {
																					v1192 = any(&v1189);
																					if v1192 {
																						v1222 = cne_r(v1190, splat(4294967295u32 as u32));
																						v1223 = and_r(v1189, v1222);
																						v1224 = any(&v1223);
																						if v1224 {
																							'b198: {
																								v1227 = lda_u32(v37, v1223);
																								v1228 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v1223, a0, v1227, v1190, splat(2u32 as u32));
																								v1229 = eq64(v1228, v402);
																								v1230 = v1229;
																								v1231 = and_r(v1223, v1230);
																								v1232 = any(&v1231);
																								if v1232 {
																									v1235 = lda_u32(v37, v1231);
																									v1236 = idd9f8fe4a68cb271(cx, fp.wrapping_add(141824), v1231, a0, v1235, v1190, splat(3u32 as u32));
																									v1238 = bsl_r(v1231, ge64s(v1236, splat64((0i64 as i64) as u64)), v1229);
																									v1241 = v1238;
																									break 'b198;
																								} else {
																									v1241 = v1229;
																									break 'b198;
																								}
																							}
																							'b210: {
																								v1242 = v1241;
																								v1243 = and_r(v1223, v1242);
																								v1244 = any(&v1243);
																								if v1244 {
																									v1246 = lda_u32(v37, v1243);
																									v1247 = idd9f8fe4a68cb271(cx, fp.wrapping_add(134144), v1243, a0, v1246, v1190, splat(4u32 as u32));
																									v1248 = i62fd701afd87c6c4(cx, fp.wrapping_add(134144), v1243, a1, v1247);
																									v1250 = bsl_r(v1243, ceq_r(v1248, R([vdupq_n_u32(0); 2])), v1241);
																									v1253 = v1250;
																									break 'b210;
																								} else {
																									v1253 = v1241;
																									break 'b210;
																								}
																							}
																							v1254 = v1253;
																							v1255 = and_r(v1223, v1254);
																							v1257 = bsl_r(v1255, add_r(v1191, splat(1u32 as u32)), v1191);
																							v1258 = bic_r(v1223, v689);
																							v1259 = any(&v1258);
																							if v1259 {
																								v1261 = ie824109ba7730fb6(cx, fp.wrapping_add(134144), v1258, v1169);
																								(v1189, v1190, v1191) = (v1258, v1261, v1257);
																								continue 'l160;
																							} else {
																								v1194 = v1257;
																								break 'b181;
																							}
																						} else {
																							v1194 = v1191;
																							break 'b181;
																						}
																					} else {
																						v1194 = v1191;
																						break 'b181;
																					}
																				}
																				sta_u32(add64(a1, cat_w(add_r(v396, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v694, v414);
																				sta_u32(add64(a1, cat_w(add_r(v396, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v694, v690);
																				sta_u32(add64(a1, cat_w(add_r(v396, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v694, v582);
																				sta_u32(add64(a1, cat_w(add_r(v396, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v694, v691);
																				sta_u32(add64(a1, cat_w(add_r(v396, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v694, v1194);
																				v1217 = add64(a1, cat_w(add_r(v396, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
																				sta_u64(v1217, v694, v692);
																				(v572, v573) = (v689, v693);
																				break 'b99;
																			}
																		} else {
																			(v572, v573) = (v689, v693);
																			break 'b99;
																		}
																	}
																} else {
																	(v572, v573) = (v413, v415);
																	break 'b99;
																}
															}
															v574 = bic_r(v391, v572);
															v575 = any(&v574);
															if v575 {
																v1264 = v379.wrapping_add(1u32);
																(v378, v379, v380, v381) = (v574, v1264, v572, v573);
																continue 'l61;
															} else {
																(v384, v385) = (v572, v573);
																break 'b73;
															}
														}
													} else {
														(v384, v385) = (v380, v381);
														break 'b73;
													}
												} else {
													(v384, v385) = (v380, v381);
													break 'b73;
												}
											}
											v386 = bic_r(v117, v384);
											v387 = bsl_r(v386, splat(0u32 as u32), v385);
											v54 = v387;
											break 'b5;
										}
									} else {
										v54 = v116;
										break 'b5;
									}
								}
							} else {
								v54 = v116;
								break 'b5;
							}
						}
					} else {
						v54 = v85;
						break 'b5;
					}
				}
			} else {
				v54 = v48;
				break 'b5;
			}
		} else {
			v54 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v54;
}

/// `wv_settled`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i97fc67cc0d7a4b42(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v0: R<2>;
	let mut v17: u32;
	let mut v23: u32;
	let mut v30: u32;
	let mut v36: u32;
	let mut v46: u32;
	let mut v48: bool;
	let mut v50: bool;
	let mut v58: bool;
	let mut v56: bool;
	let mut v66: bool;
	let mut v69: bool;
	let mut v63: bool;
	let mut v61: bool;
	let mut v76: u32;
	let mut v77: bool;
	let mut v80: bool;
	let mut v64: i32;
	let mut v52: i32;
	let mut v81: i32;
	let mut v83: u32;
	'b3: {
		v0 = k;
		v17 = 8u32.wrapping_mul(a2);
		v23 = (((a1.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v30 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v23).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v36 = (((a1.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v30 == 4294967295u32)) {
			v46 = 4294967295u32;
			break 'b3;
		} else {
			if ((v30.checked_div(8u32).unwrap_or(0) != a3)) {
				v46 = 4294967295u32;
				break 'b3;
			} else {
				'b20: {
					if ((a4 == 4u32)) {
						'b12: {
							v48 = (v36 == 5u32);
							if v48 {
								v58 = v48;
								break 'b12;
							} else {
								v56 = (v36 == 6u32);
								v58 = v56;
								break 'b12;
							}
						}
						'b18: {
							if v58 {
								v63 = v58;
								break 'b18;
							} else {
								v61 = (v36 == 7u32);
								v63 = v61;
								break 'b18;
							}
						}
						v64 = (v63 as i32);
						v52 = v64;
						break 'b20;
					} else {
						'b13: {
							v50 = (a4 == 3u32);
							if v50 {
								v66 = (v36 == 0u32);
								v69 = v66;
								break 'b13;
							} else {
								v69 = v50;
								break 'b13;
							}
						}
						'b19: {
							if v69 {
								v76 = (((a1.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
								v77 = (v76 == 0u32);
								v80 = v77;
								break 'b19;
							} else {
								v80 = v69;
								break 'b19;
							}
						}
						v81 = (v80 as i32);
						v52 = v81;
						break 'b20;
					}
				}
				if ((v52 != 0)) {
					v83 = v30.checked_rem(8u32).unwrap_or(0);
					v46 = v83;
					break 'b3;
				} else {
					v46 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v46;
}

/// `ch_rules`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i97ff22b2ae30e519(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: bool;
	let mut v13: u32;
	let mut v11: u32;
	let mut v18: u32;
	let mut v23: u32;
	let mut v21: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u32;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = (v7 == 18446744073709551615u64);
		if v8 {
			v13 = 4294967295u32;
			break 'b3;
		} else {
			v11 = (v7 as u32);
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		if ((v13 == 4294967295u32)) {
			v18 = 0u32;
			break 'b6;
		} else {
			'b9: {
				if v8 {
					v23 = 4294967295u32;
					break 'b9;
				} else {
					v21 = (v7 as u32);
					v23 = v21;
					break 'b9;
				}
			}
			if ((v23 == 4294967295u32)) {
				v18 = 0u32;
				break 'b6;
			} else {
				v27 = (fp as u64).wrapping_add(14592);
				i103490caf0103824(cx, fp.wrapping_add(17920), v0, a0, v23);
				v29 = (fp as u64).wrapping_add(26624);
				core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 80);
				v32 = (((v27.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v18 = v32;
				break 'b6;
			}
		}
	}
	return v18;
}

