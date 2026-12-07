//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `semi_change_semi_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if6cf25ef97a8d62b(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if7882998a59e021b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) -> R<4> {
	let mut v14: R<4>;
	let mut v21: R<4>;
	let mut v28: R<4>;
	let mut v35: R<4>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
}

/// `merge_ranks_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if8254f0760040e95(cx: Cx) {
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
	i900a20984866b583(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if831128beabe879b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = i96fa4e77c890e37a(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
			v12 = cne_r(v11, splat(4294967295u32 as u32));
			v13 = v12;
			v14 = and_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla((fp as u64).wrapping_add(6400), 80);
					v22 = (l64(a0)[first(&v14) & 7] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						id2aa1989480f0019(cx, fp.wrapping_add(9728), v14, a0, v11);
						v30 = fla((fp as u64).wrapping_add(18432), 80);
						cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v14, 80);
						break 'b8;
					} else {
						ie5f0a6a442c06732(cx, fp.wrapping_add(9728), v14, v22, v11);
						v34 = fla((fp as u64).wrapping_add(18432), 80);
						cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v14, 80);
						break 'b8;
					}
				}
				v37 = i708319b07785cf7d(cx, fp.wrapping_add(9728), v14, a0, a1, v11, v21, a2);
				v38 = bsl_r(v14, v37, v12);
				v19 = v38;
				break 'b5;
			} else {
				v19 = v12;
				break 'b5;
			}
		} else {
			v17 = id37ea90336919657(cx, fp.wrapping_add(0), v0, v5, a1, a2);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `wv_mode`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if849c9e62872a191(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v166: R<4>;
	'b3: {
		v6 = k;
		v29 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v30 = and_r(v29, splat(255u32 as u32));
		v33 = lda_u32_o(add64(add64(a1, splat64(40u64 as u64)), splat64(4u64 as u64)), v6);
		v34 = add_r(a5, splat(32u32 as u32));
		v37 = lda_u32_o(add64(a0, cat_w(v34, R([vdupq_n_u32(0); 2]))), v6);
		v38 = ceq_r(v37, splat(2u32 as u32));
		v40 = orr_r(v38, ceq_r(v37, splat(4u32 as u32)));
		v42 = orr_r(v40, ceq_r(v37, splat(5u32 as u32)));
		v43 = v42;
		v44 = and_r(v6, v43);
		v45 = any(&v44);
		if v45 {
			v47 = if331b69e92d4bce4(cx, fp.wrapping_add(3584), v44, a0, a1, a2, a3, a4, v34);
			v49 = bsl_r(v44, ne64(v47, a2), v42);
			v52 = v49;
			break 'b3;
		} else {
			v52 = v42;
			break 'b3;
		}
	}
	'b8: {
		v53 = v52;
		v54 = and_r(v6, v53);
		v55 = 0u64.wrapping_shl(32u64 as u32);
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			v60 = ceq_r(v30, splat(6u32 as u32));
			v61 = and_r(v56, v60);
			v62 = 1u64.wrapping_shl(32u64 as u32);
			v63 = bsl_w(v61, splat64(v62 as u64), splat64(v55 as u64));
			v64 = orr_r(v54, v61);
			v65 = bic_r(v56, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v71 = ceq_r(v30, splat(2u32 as u32));
					v72 = v71;
					v73 = bic_r(v65, v72);
					v74 = ceq_r(v30, splat(3u32 as u32));
					v75 = v74;
					v76 = bic_r(v73, v75);
					v82 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v73, bsl_r(v76, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
					v83 = add_r(a5, splat(48u32 as u32));
					v86 = lda_u32_o(add64(a0, cat_w(v82, R([vdupq_n_u32(0); 2]))), v65);
					v87 = ceq_r(v86, splat(2u32 as u32));
					v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
					v92 = orr_r(v89, ceq_r(v86, splat(5u32 as u32)));
					v93 = and_r(v65, v92);
					v94 = any(&v93);
					if v94 {
						v97 = if331b69e92d4bce4(cx, fp.wrapping_add(3584), v93, a0, a1, a2, a3, a4, v82);
						v98 = lt64s(v97, splat64((0i64 as i64) as u64));
						v102 = orr_r(v98, ge64s(v97, cat_w(v33, R([vdupq_n_u32(0); 2]))));
						v103 = and_r(v93, v102);
						v104 = bsl_w(v103, splat64(v55 as u64), v63);
						v105 = orr_r(v64, v103);
						v106 = bic_r(v93, v105);
						v109 = bsl_w(v106, orr_r(splat64(v62 as u64), v97), v104);
						v110 = orr_r(v105, v106);
						(v113, v114) = (v110, v109);
						break 'b11;
					} else {
						(v113, v114) = (v64, v63);
						break 'b11;
					}
				}
				v115 = bic_r(v65, v113);
				v116 = any(&v115);
				if v116 {
					'b16: {
						v118 = orr_r(v71, v74);
						v119 = v118;
						v120 = and_r(v115, v119);
						v121 = any(&v120);
						if v121 {
							v126 = lda_u32_o(add64(a0, cat_w(v83, R([vdupq_n_u32(0); 2]))), v120);
							v127 = ceq_r(v126, splat(2u32 as u32));
							v129 = orr_r(v127, ceq_r(v126, splat(4u32 as u32)));
							v132 = bsl_r(v120, orr_r(v129, ceq_r(v126, splat(5u32 as u32))), v118);
							v135 = v132;
							break 'b16;
						} else {
							v135 = v118;
							break 'b16;
						}
					}
					'b19: {
						v136 = v135;
						v137 = and_r(v115, v136);
						v138 = any(&v137);
						if v138 {
							v140 = if331b69e92d4bce4(cx, fp.wrapping_add(3584), v137, a0, a1, a2, a3, a4, v83);
							v141 = lt64s(v140, splat64((0i64 as i64) as u64));
							v145 = orr_r(v141, ge64s(v140, cat_w(v33, R([vdupq_n_u32(0); 2]))));
							v146 = and_r(v137, v145);
							v147 = bsl_w(v146, splat64(v55 as u64), v114);
							v148 = orr_r(v113, v146);
							v149 = bic_r(v137, v148);
							v150 = 2u64.wrapping_shl(32u64 as u32);
							v153 = bsl_w(v149, orr_r(splat64(v150 as u64), v140), v147);
							v154 = orr_r(v148, v149);
							(v157, v158) = (v154, v153);
							break 'b19;
						} else {
							(v157, v158) = (v113, v114);
							break 'b19;
						}
					}
					v159 = bic_r(v115, v157);
					v161 = ceq_r(v33, splat(0u32 as u32));
					v162 = bic_r(v159, v161);
					v166 = bsl_w(v159, shl64(cat_w(bsl_r(v162, splat(3u32 as u32), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v158);
					v69 = v166;
					break 'b8;
				} else {
					v69 = v114;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = splat64(v55 as u64);
			break 'b8;
		}
	}
	return v69;
}

/// `own_alive`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if85742168b6132ac(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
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
					v29 = i95e58b360e42d37b(cx, fp.wrapping_add(3584), v18, v28, v27);
					v30 = v29;
					v31 = and_r(v18, v30);
					v32 = any(&v31);
					if v32 {
						v35 = lda_u64(a0, v31);
						v36 = id105f280fec00a01(cx, fp.wrapping_add(3584), v31, v35, v27);
						v38 = bsl_r(v31, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v29);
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
			v21 = i87c8540575a04eb8(cx, fp.wrapping_add(0), v1, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `ch_binds_var`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if85f1ae975344450(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v17: bool;
	let mut v19: u32;
	let mut v20: R<4>;
	let mut v22: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v60: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	'b5: {
		v2 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v19 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v20 = i019fa1dce00c7c77(cx, fp.wrapping_add(9728), v2, a0, v19, a4, 4u32);
		v22 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
		v25 = eq64(v20, splat64(((v22 as i64)) as u64));
		v26 = and_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i019fa1dce00c7c77(cx, fp.wrapping_add(17408), v26, a0, v19, a4, 2u32);
				v30 = i019fa1dce00c7c77(cx, fp.wrapping_add(17408), v26, a0, v19, a4, 3u32);
				v32 = i5f29af3200ed7d86(cx, fp.wrapping_add(9728), v26, a0, a2, a3, v29, v30, (((-1i64 as i32) as i64)));
				v33 = cne_r(v32, splat(4294967295u32 as u32));
				v34 = v33;
				v35 = and_r(v26, v34);
				v36 = any(&v35);
				if v36 {
					v44 = cat_w(v32, R([vdupq_n_u32(0); 2]));
					v45 = fla((fp as u64).wrapping_add(8448), 8);
					v46 = i15bf6f02a7a26554(cx, fp.wrapping_add(9728), v35, splat64(a0 as u64), a2, v44, v45);
					v48 = bsl_r(v35, ceq_r(v46, splat(1u32 as u32)), v33);
					v51 = v48;
					break 'b6;
				} else {
					v51 = v33;
					break 'b6;
				}
			}
			v52 = v51;
			v53 = and_r(v26, v52);
			v54 = fla((fp as u64).wrapping_add(8448), 8);
			v55 = ld64n((fp as u64).wrapping_add(8448) as u64);
			v57 = and_r(v51, eq64(v55, a5));
			(v39, v40) = (v26, v57);
			break 'b5;
		} else {
			(v39, v40) = (v11, splat(if v17 { u32::MAX } else { 0 }));
			break 'b5;
		}
	}
	'b11: {
		v41 = bic_r(v2, v39);
		v42 = any(&v41);
		if v42 {
			'b12: {
				v60 = (((a1.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
				v62 = eq64(v20, splat64(((v60 as i64)) as u64));
				v63 = v62;
				v64 = and_r(v41, v63);
				v65 = any(&v64);
				if v65 {
					v70 = ie100c46e6f93d083(cx, fp.wrapping_add(9728), v64, a0, a1, a2, a3, a4, a5);
					v71 = bsl_r(v64, v70, v62);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v62;
					break 'b12;
				}
			}
			v75 = bsl_r(v41, v74, v40);
			v68 = v75;
			break 'b11;
		} else {
			v68 = v40;
			break 'b11;
		}
	}
	return v68;
}

/// `clif_f17_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if88c952de78e959d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	v0 = k;
	v8 = i9c899bf8822149c1(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
	v12 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
	v13 = (((v12 as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	v17 = bsl_r(v16, splat(v13 as u32), v8);
	v18 = ia785badaae62bfa2(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
	v20 = clt_r(v18, v17);
	v21 = bic_r(v0, v20);
	v22 = bsl_r(v21, v18, v17);
	v23 = (((v12 as u64)) as *const u32).read_unaligned();
	v25 = clt_r(v22, splat(v23 as u32));
	v26 = bic_r(v0, v25);
	return bsl_r(v26, splat(v23 as u32), v22);
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if8989c556d1b8466(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<4>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v25: R<2>;
	let mut v30: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v32: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v33: R<2>;
	let mut v50: u32;
	'b4: {
		v1 = k;
		v11 = i5e53c7d9832f58fc(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3);
		v13 = lo::<2, 4>(shr64(v11, (32u64 as u32) % 64));
		v14 = lo::<2, 4>(v11);
		v16 = ceq_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v21 = ib8073c7da1c39060(cx, fp.wrapping_add(3072), v18, a0, v13, splat(0u32 as u32), 4u32);
			v22 = lo::<2, 4>(v21);
			(v27, v28, v29) = (v18, 1u32, v22);
			'l3: loop {
				'b9: {
					v30 = any(&v27);
					if v30 {
						v36 = cle_r(splat(v28 as u32), v14);
						v37 = and_r(v27, v36);
						v38 = any(&v37);
						if v38 {
							v43 = i3fe197a1188aad4f(cx, fp.wrapping_add(3072), v37, a0, a1, a2, v13, splat(v28 as u32), 1u32, 2u32, add_r(sub_r(a3, v14), splat(v28 as u32)));
							v45 = bsl_r(v37, add_r(v29, v43), v29);
							v46 = bic_r(v37, v17);
							v47 = any(&v46);
							if v47 {
								v50 = v28.wrapping_add(1u32);
								(v27, v28, v29) = (v46, v50, v45);
								continue 'l3;
							} else {
								v32 = v45;
								break 'b9;
							}
						} else {
							v32 = v29;
							break 'b9;
						}
					} else {
						v32 = v29;
						break 'b9;
					}
				}
				v33 = bsl_r(v18, v32, splat(0u32 as u32));
				v25 = v33;
				break 'b4;
			}
		} else {
			v25 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v25;
}

/// `wave_semi_count_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if8b7fc87dcde5cb4(cx: Cx) {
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
	i987b770669adca59(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_seed_open`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if8f739c8a356a64e(cx: Cx) {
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
	i3ce464232c2fb5be(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_f16_parent`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if91b5a11789bcb38(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: u32;
	let mut v36: u32;
	let mut v38: u64;
	let mut v44: R<2>;
	let mut v45: bool;
	'b4: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v14 = i0a8cc94634458652(cx, fp.wrapping_add(2048), v3, a0, a1, a2, a3);
		v15 = 1u64.wrapping_shl(32u64 as u32);
		if ((((v14 & v15)) != 0u64)) {
			(v19, v20, v21, v22) = (0u32, v9, v14, v13);
			'l3: loop {
				'b7: {
					if ((v19 >= 8u32)) {
						v34 = orr_r(v20, v3);
						(v40, v41, v42, v43) = (v34, v21, v19, 4294967295u32);
						break 'b7;
					} else {
						v36 = v19.wrapping_add(1u32);
						v38 = i0a8cc94634458652(cx, fp.wrapping_add(2048), v3, a0, a1, a2, ((v21 as u32)));
						(v40, v41, v42, v43) = (v20, v38, v36, v22);
						break 'b7;
					}
				}
				v44 = bic_r(v3, v40);
				v45 = any(&v44);
				if v45 {
					if ((((v41 & v15)) != 0u64)) {
						(v19, v20, v21, v22) = (v42, v40, v41, v43);
						continue 'l3;
					} else {
						(v25, v26, v27) = (v40, v41, v43);
						break 'b4;
					}
				} else {
					(v25, v26, v27) = (v40, v41, v43);
					break 'b4;
				}
			}
		} else {
			(v25, v26, v27) = (v9, v14, v13);
			break 'b4;
		}
	}
	v28 = bic_r(v3, v25);
	return (if any(&v28) { ((v26 as u32)) } else { v27 });
}

/// `po_entry`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if931125fe8d98580(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u64, a4: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v101: R<4>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: u64;
	let mut v107: u64;
	let mut v108: R<4>;
	let mut v16: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v35: R<2>;
	let mut v40: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v42: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v78: u32;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	'b4: {
		v1 = k;
		v101 = fla((fp as u64).wrapping_add(0), 4);
		v102 = (fp as u64).wrapping_add(0);
		v103 = a3.wrapping_sub(v102);
		v104 = add64(v101, splat64(v103 as u64));
		v105 = fla((fp as u64).wrapping_add(0), 4);
		v106 = (fp as u64).wrapping_add(0);
		v107 = a4.wrapping_sub(v106);
		v108 = add64(v105, splat64(v107 as u64));
		v16 = i1b542ce6d4a24cd2(cx, fp.wrapping_add(13824), v1, a0, a1, a2);
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v103 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v103 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v107 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v107 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v19 = lda_u64(a1, v1);
		v20 = i97bdbeaf88c27bf2(cx, fp.wrapping_add(13824), v1, a0, a1, a2);
		v21 = i667364f0b6790664(cx, fp.wrapping_add(13824), v1, v19, v16, v20);
		v23 = cne_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			v28 = lo::<2, 4>(v16);
			v29 = add64(a1, splat64(8u64 as u64));
			v30 = lda_u64(v29, v25);
			v32 = lda_u32_o(add64(v30, splat64(320u64 as u64)), v25);
			(v37, v38, v39) = (v25, 0u32, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v40 = any(&v37);
					if v40 {
						v50 = clt_r(splat(v38 as u32), v32);
						v53 = and_r(v50, ceq_r(v39, splat(4294967295u32 as u32)));
						v54 = and_r(v37, v53);
						v55 = any(&v54);
						if v55 {
							v58 = cne_r(v28, splat(0u32 as u32));
							v59 = v58;
							v60 = and_r(v54, v59);
							v61 = lda_u64(v29, v60);
							v68 = lda_u32(add64(v61, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v38).wrapping_add(0u32))) as u64)) as u64)), v60);
							v71 = and_r(v58, ceq_r(v68, v28));
							v72 = and_r(v54, v71);
							v73 = bsl_r(v72, splat(v38 as u32), v39);
							v74 = bic_r(v54, v24);
							v75 = any(&v74);
							if v75 {
								v78 = v38.wrapping_add(1u32);
								(v37, v38, v39) = (v74, v78, v73);
								continue 'l3;
							} else {
								v42 = v73;
								break 'b9;
							}
						} else {
							v42 = v39;
							break 'b9;
						}
					} else {
						v42 = v39;
						break 'b9;
					}
				}
				v44 = ceq_r(v42, splat(4294967295u32 as u32));
				v45 = and_r(v25, v44);
				v46 = orr_r(v24, v45);
				v47 = bic_r(v25, v46);
				v48 = any(&v47);
				if v48 {
					v81 = lda_u64(v29, v47);
					v82 = mul_r(splat(8u32 as u32), v42);
					v88 = lda_u32_o(add64(v81, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v82, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v47);
					{ let v = v88; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v107 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v47, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v107 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v90 = lda_u64(v29, v47);
					v96 = lda_u32_o(add64(v90, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v82, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v47);
					{ let v = v96; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v103 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v47, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v103 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v98 = bsl_r(v47, v42, splat(4294967295u32 as u32));
					v35 = v98;
					break 'b4;
				} else {
					v35 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v35;
}

/// `wave_head_settle`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if9755cc3a1536fae(cx: Cx) {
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
	i08319711a6f39dca(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `phase_scan`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if97c431dc7b5d998(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: u64) {
	let mut v2: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	v2 = k;
	v13 = lda_u64(a0, v2);
	v14 = add64(a0, splat64(28u64 as u64));
	v15 = lda_u32(v14, v2);
	v16 = add64(a0, splat64(12u64 as u64));
	v17 = lda_u32(v16, v2);
	v18 = (l64(v13)[first(&v2) & 7] as u64);
	v19 = (words2(v15)[first(&v2) & 7] as u32);
	v20 = (words2(v17)[first(&v2) & 7] as u32);
	v21 = i2c408950074180ea(cx, fp.wrapping_add(4096), v2, v18, v19, v20, a1, a2, a3);
	v22 = lda_u64(a0, v2);
	v23 = add64(a0, splat64(32u64 as u64));
	v24 = lda_u32(v23, v2);
	v25 = lda_u32(v16, v2);
	v26 = (l64(v22)[first(&v2) & 7] as u64);
	v27 = (words2(v24)[first(&v2) & 7] as u32);
	v28 = (words2(v25)[first(&v2) & 7] as u32);
	v29 = i2c408950074180ea(cx, fp.wrapping_add(4096), v2, v26, v27, v28, a1, a2, a3);
	v31 = cne_r(a1, splat(0u32 as u32));
	v32 = and_r(v2, v31);
	v33 = bic_r(v2, v32);
	v34 = any(&v33);
	if v34 {
		v36 = lda_u64(a0, v33);
		v37 = lda_u32(v14, v33);
		v38 = lda_u32(v16, v33);
		sta_u32_o(add64(v36, cat_w(add_r(v37, mul_r(splat(4u32 as u32), v38)), R([vdupq_n_u32(0); 2]))), v33, v21);
		v44 = lda_u64(a0, v33);
		v45 = lda_u32(v23, v33);
		v46 = lda_u32(v16, v33);
		sta_u32_o(add64(v44, cat_w(add_r(v45, mul_r(splat(4u32 as u32), v46)), R([vdupq_n_u32(0); 2]))), v33, v29);
		v52 = lda_u64(a0, v33);
		sta_u32_o(add64(v52, splat64(0u64 as u64)), v33, v21);
		v55 = lda_u64(a0, v33);
		sta_u32_o(add64(v55, splat64(4u64 as u64)), v33, v29);
		v58 = lda_u64(a0, v33);
		v60 = lda_u32(add64(a0, splat64(48u64 as u64)), v33);
		sta_u32_o(add64(v58, cat_w(add_r(v60, mul_r(splat(4u32 as u32), v21)), R([vdupq_n_u32(0); 2]))), v33, v29);
		return ;
	} else {
		return ;
	}
}

/// `order_passes_again_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if993cf606f6eb38d(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v96: R<2>;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v107: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v113: R<2>;
	let mut v108: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v121: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v150: u32;
	let mut v169: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v163: u32;
	let mut v166: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v45 = 0u32;
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v5);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v5, v60);
	v62 = bic_r(v5, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if v63 {
				if ((0u32 < v47)) {
					(v67, v68, v69) = (0u32, splat(v45 as u32), splat(v45 as u32));
					'l8: loop {
						'b13: {
							v75 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v81 = v76.wrapping_add((((32u32.wrapping_add(v48) as u64)).wrapping_mul(4u64)));
							v82 = (((v81 as u64)) as *const u32).read_unaligned();
							v83 = (v82 == 0u32);
							if v83 {
								v96 = splat(if v83 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v94 = (v93 != 0u32);
									if v94 {
										v107 = splat(if v94 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v103 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v105 = bsl_r(v62, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
										v107 = v105;
										break 'b18;
									}
								}
								v108 = bsl_r(v62, v107, splat(if v83 { u32::MAX } else { 0 }));
								v96 = v108;
								break 'b13;
							}
						}
						'b19: {
							v97 = v96;
							v98 = and_r(v62, v97);
							v99 = any(&v98);
							if v99 {
								i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v98, v76, 0u32);
								v113 = v98;
								break 'b19;
							} else {
								v113 = v35;
								break 'b19;
							}
						}
						'b24: {
							v114 = bic_r(v62, v113);
							v115 = bic_r(v114, v61);
							v116 = any(&v115);
							if v116 {
								'b25: {
									v121 = a1.wrapping_add((((v67.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
									v124 = a2.wrapping_add(((v67.wrapping_mul(v52) as u64)));
									v125 = (fp as u64).wrapping_add(20480);
									core::ptr::copy((v53 as u64) as *const u8, (v125 as u64) as *mut u8, 176);
									v127 = (fp as u64).wrapping_add(32512);
									iae5cbde381176c55(cx, fp.wrapping_add(37888), v115, v125, v121, v124);
									v129 = (fp as u64).wrapping_add(52224);
									core::ptr::copy((v129 as u64) as *const u8, (v127 as u64) as *mut u8, 144);
									v132 = (((v127.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
									v134 = (((v127.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
									v135 = bsl_r(v115, splat(v132 as u32), v68);
									v136 = bsl_r(v115, splat(v134 as u32), v69);
									v138 = (((v121.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
									v139 = if4efe24dd03617c6(cx, fp.wrapping_add(37888), v115, v125, v138);
									v140 = v134;
									v141 = v132;
									v142 = i93787f842bfa281e(cx, fp.wrapping_add(37888), v115, v139, v140, v141);
									if v142 {
										v150 = 1u32;
										break 'b25;
									} else {
										v150 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v81 as u64)) as *mut u32).write_unaligned(v150);
									if v142 {
										v156 = v76.wrapping_add((((160u32.wrapping_add(v48) as u64)).wrapping_mul(4u64)));
										v157 = (((v156 as u64)) as *const u32).read_unaligned();
										(((v156 as u64)) as *mut u32).write_unaligned(v157.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v142 {
										v163 = ie5944d3cdafaad65(cx, fp.wrapping_add(20480), v115, v53, v121, v124, v76, v77);
										v166 = v163;
										break 'b37;
									} else {
										v166 = 0u32;
										break 'b37;
									}
								}
								i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v115, v76, v166);
								(v145, v146) = (v135, v136);
								break 'b24;
							} else {
								(v145, v146) = (v68, v69);
								break 'b24;
							}
						}
						if v63 {
							v169 = v67.wrapping_add(1u32);
							if v63 {
								if ((v169 < v47)) {
									(v67, v68, v69) = (v169, v145, v146);
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v63 {
			ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v62);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `house_hash_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if9b9a23be42dd63f(cx: Cx) {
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
	if5ec17508fad5a2c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `house_probe_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if9db05e4205ea2ff(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v9: R<2>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v114: R<2>;
	let mut v111: u32;
	let mut v112: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: u32;
	let mut v127: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v131: u64;
	let mut v133: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v150: u32;
	let mut v128: R<2>;
	let mut v155: u32;
	let mut v157: u32;
	let mut v159: u32;
	let mut v164: u32;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v171: R<2>;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v172: u32;
	let mut v190: R<2>;
	let mut v193: u64;
	let mut v194: u32;
	let mut v200: u32;
	let mut v203: u32;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<4>;
	let mut v224: R<4>;
	let mut v226: R<4>;
	let mut v229: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v242: u32;
	let mut v244: R<2>;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v249: R<4>;
	let mut v291: R<2>;
	let mut v293: R<4>;
	let mut v294: R<2>;
	let mut v256: u32;
	let mut v264: u32;
	let mut v299: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v265: u32;
	let mut v266: R<4>;
	let mut v270: u64;
	let mut v304: u32;
	let mut v281: u32;
	v9 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(8704);
	v63 = (fp as u64).wrapping_add(14336);
	i37f034e2b89f9f23(cx, fp.wrapping_add(30208), v9);
	v65 = (fp as u64).wrapping_add(47104);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ic2c17aa8155b9af3(cx, fp.wrapping_add(30208), v9, a29);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = ib9bd12cf59c960a7(cx, fp.wrapping_add(30208), v9, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v88 = a29.wrapping_sub(v72);
			v90 = ceq_r(a30, splat(0u32 as u32));
			v91 = and_r(v9, v90);
			v92 = any(&v91);
			if v92 {
				'b8: {
					v94 = a27.wrapping_add(0u64);
					v99 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v100 = (v88 >= v99);
					if v100 {
						v114 = splat(if v100 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v111 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v112 = (v111 != 0u32);
							if v112 {
								v127 = splat(if v112 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v123 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v125 = bsl_r(v91, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
								v127 = v125;
								break 'b13;
							}
						}
						v128 = bsl_r(v91, v127, splat(if v100 { u32::MAX } else { 0 }));
						v114 = v128;
						break 'b8;
					}
				}
				v115 = v114;
				v116 = bic_r(v91, v115);
				v118 = (words2(bsl_r(v116, splat(0u32 as u32), splat(1u32 as u32)))[first(&v91) & 7] as u32);
				(((v94 as u64)) as *mut u32).write_unaligned(v118);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v105 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v106 = (v105 != 0u32);
		if v106 {
			return ;
		} else {
			'b16: {
				v131 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v79 as u64) as *const u8, (v131 as u64) as *mut u8, 144);
				v133 = (fp as u64).wrapping_add(30464);
				core::ptr::copy((v62 as u64) as *const u8, (v133 as u64) as *mut u8, 176);
				v136 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v137 = if4efe24dd03617c6(cx, fp.wrapping_add(36864), v9, v133, v136);
				v138 = (((v79 as u64)) as *const u64).read_unaligned();
				v140 = v137.wrapping_add(((v138 as u64)));
				v142 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v143 = if4efe24dd03617c6(cx, fp.wrapping_add(30208), v9, v62, v142);
				v145 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v146 = if4efe24dd03617c6(cx, fp.wrapping_add(30208), v9, v62, v145);
				v148 = (((v140.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v150 = (((v140.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v148 < v150)) {
					v155 = v148;
					break 'b16;
				} else {
					v155 = v150;
					break 'b16;
				}
			}
			'b19: {
				v157 = (((v146.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v159 = (((v146.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v157 < v159)) {
					v164 = v157;
					break 'b19;
				} else {
					v164 = v159;
					break 'b19;
				}
			}
			(v166, v167, v168) = (v9, a30, splat(0u32 as u32));
			'l20: loop {
				'b25: {
					v169 = any(&v166);
					if v169 {
						v175 = clt_r(v167, splat(v155 as u32));
						v176 = and_r(v166, v175);
						v177 = any(&v176);
						if v177 {
							v180 = (fp as u64).wrapping_add(21000);
							v181 = (((v180 as u64)) as *const u32).read_unaligned();
							v182 = id81ee64b1c8c4469(cx, fp.wrapping_add(30208), v176, v62, v143, v146, splat(v164 as u32), v181, v167);
							v183 = v182;
							v184 = bic_r(v176, v183);
							v187 = bsl_r(v176, add_r(v168, bsl_r(v184, splat(0u32 as u32), splat(1u32 as u32))), v168);
							if v177 {
								v190 = add_r(v167, splat(a31 as u32));
								(v166, v167, v168) = (v176, v190, v187);
								continue 'l20;
							} else {
								v171 = v187;
								break 'b25;
							}
						} else {
							v171 = v168;
							break 'b25;
						}
					} else {
						v171 = v168;
						break 'b25;
					}
				}
				'b30: {
					v172 = i61bcfa55701745d2(cx, fp.wrapping_add(30208), v9, v171, a30, a31, a27);
					if v92 {
						v193 = a28.wrapping_add(0u64);
						v194 = iee190e2f0069f82e(cx, fp.wrapping_add(30208), v91, v146, v172);
						(((v193 as u64)) as *mut u32).write_unaligned(v194);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v200 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v155)) {
					(v203, v204) = (0u32, splat(0u32 as u32));
					'l33: loop {
						'b36: {
							v205 = add_r(splat(v203 as u32), a30);
							v206 = clt_r(v205, splat(v155 as u32));
							v207 = v206;
							v208 = and_r(v9, v207);
							v209 = any(&v208);
							if v209 {
								v213 = (fp as u64).wrapping_add(21000);
								v214 = (((v213 as u64)) as *const u32).read_unaligned();
								v215 = ic5c262c7c04c185d(cx, fp.wrapping_add(30208), v208, v62, v143, v146, v164, v214, v205);
								v216 = bsl_r(v208, v215, v206);
								v219 = v216;
								break 'b36;
							} else {
								v219 = v206;
								break 'b36;
							}
						}
						'b41: {
							v220 = v219;
							v221 = bic_r(v9, v220);
							v222 = bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32));
							v223 = fla((fp as u64).wrapping_add(28416), 8);
							v224 = fla((fp as u64).wrapping_add(28672), 8);
							ibacf1d2b5ce49682(cx, fp.wrapping_add(30208), v9, v222, a30, a31, a27);
							v226 = fla((fp as u64).wrapping_add(33280), 8);
							cpyb((fp as u64).wrapping_add(28672), (fp as u64).wrapping_add(33280), &v9, 8);
							cpyb((fp as u64).wrapping_add(28416), (fp as u64).wrapping_add(28672), &v9, 8);
							v229 = cne_r(v222, splat(0u32 as u32));
							v232 = and_r(v229, splat(if ((v200 != 4294967295u32)) { u32::MAX } else { 0 }));
							v233 = and_r(v9, v232);
							v234 = any(&v233);
							if v234 {
								'b43: {
									v236 = add_r(splat(v200 as u32), v204);
									v237 = ld_u32(((fp as u64).wrapping_add(28416)) as *const u8, iota(0), 8);
									v238 = add_r(v236, v237);
									if v234 {
										v242 = 0u32;
										'l42: loop {
											v244 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v205));
											v245 = 8u32.wrapping_mul(v242);
											v246 = add_r(v244, splat(v245 as u32));
											v249 = ld_u64((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v233, v246), 1);
											ifb362b0c1b57c857(cx, fp.wrapping_add(30208), v233, v146, v238, splat(v242 as u32), v249);
											if v234 {
												v256 = v242.wrapping_add(1u32);
												if v234 {
													if ((v256 < 4u32)) {
														v242 = v256;
														continue 'l42;
													} else {
														break 'b43;
													}
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										}
									} else {
										break 'b43;
									}
								}
								'b54: {
									if v234 {
										v264 = 0u32;
										'l53: loop {
											v265 = 4u32.wrapping_add(v264);
											v266 = i1b6830a70e336d8d(cx, fp.wrapping_add(30208), v233, v140, v205, v264);
											ifb362b0c1b57c857(cx, fp.wrapping_add(30208), v233, v146, v238, splat(v265 as u32), v266);
											if v234 {
												v281 = v264.wrapping_add(1u32);
												if v234 {
													if ((v281 < 3u32)) {
														v264 = v281;
														continue 'l53;
													} else {
														break 'b54;
													}
												} else {
													break 'b54;
												}
											} else {
												break 'b54;
											}
										}
									} else {
										break 'b54;
									}
								}
								v270 = (((v146.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								sta_u32(add64(splat64(v146 as u64), add64(splat64(v270 as u64), mul64(splat64(4u64 as u64), cat_w(v238, R([vdupq_n_u32(0); 2]))))), v233, splat((1i64 as i32) as u32));
								iea9f2c44c78d4f98(cx, fp.wrapping_add(31744), v233, v146, v238, splat((1i64 as i32) as u32));
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b50: {
							if v209 {
								v291 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v205)), splat(32u32 as u32));
								v293 = add64(splat64(v143 as u64), cat_w(v291, R([vdupq_n_u32(0); 2])));
								v294 = bic_r(v208, v232);
								{ let i = words2(v291); stj_u32(v208, bsl_r(v294, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v143 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v299 = fla((fp as u64).wrapping_add(28420), 8);
						v300 = ld_u32(((fp as u64).wrapping_add(28420)) as *const u8, iota(0), 8);
						v301 = add_r(v204, v300);
						v302 = any(&v9);
						if v302 {
							v304 = v203.wrapping_add(a31);
							if v302 {
								if ((v304 < v155)) {
									(v203, v204) = (v304, v301);
									continue 'l33;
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
		}
	}
}

/// `semi_change_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if9e0182b3059d7d3(cx: Cx) {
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
	i1cbe449719b3b0ec(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if9e5aedbe9f67625(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 2]));
		v12 = i8a47f6294bee93ed(cx, fp.wrapping_add(2048), v2, a0, add64(v9, splat64(((a2 as u64)) as u64)), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `rl_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifa6571dbf67a89d4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v30: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: u32;
	let mut v51: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23) = (0u32, v6, v11);
					'l6: loop {
						'b10: {
							v30 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v30 == a1)) {
								v40 = orr_r(v22, v1);
								(v43, v44) = (v40, v21);
								break 'b10;
							} else {
								(v43, v44) = (v22, v23);
								break 'b10;
							}
						}
						v45 = bic_r(v1, v43);
						v46 = any(&v45);
						if v46 {
							v48 = v21.wrapping_add(1u32);
							if v46 {
								v51 = (((v15 as u64)) as *const u32).read_unaligned();
								if ((v48 < v51)) {
									(v21, v22, v23) = (v48, v43, v44);
									continue 'l6;
								} else {
									(v33, v34) = (v43, v44);
									break 'b7;
								}
							} else {
								(v33, v34) = (v43, v44);
								break 'b7;
							}
						} else {
							(v33, v34) = (v43, v44);
							break 'b7;
						}
					}
				} else {
					(v33, v34) = (v6, v11);
					break 'b7;
				}
			}
			v35 = bic_r(v1, v33);
			v36 = if any(&v35) { 4294967295u32 } else { v34 };
			v19 = v36;
			break 'b3;
		}
	}
	return v19;
}

/// `enc_form`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifa796398bd7cc14a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u32, a1: R<4>, a2: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = sar64(a1, ((18i64 as i64) as u32) % 64);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = and_r(a1, splat64((262143i64 as i64) as u64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = a1;
						v29 = sub64(v26, a2);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = sar64(a1, ((18i64 as i64) as u32) % 64);
							v38 = sub64(v34, sar64(a2, ((18i64 as i64) as u32) % 64));
							v16 = v38;
							break 'b3;
						} else {
							v40 = and_r(a1, splat64((262143i64 as i64) as u64));
							v42 = sub64(v40, and_r(a2, splat64((262143i64 as i64) as u64)));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `clif_f16_side`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifa990d6c534c4c3e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v12: R<2>;
	let mut v21: u64;
	let mut v23: u32;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: u32;
	let mut v54: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<4>;
	let mut v80: R<4>;
	let mut v83: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v93: u64;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v117: R<2>;
	let mut v120: R<4>;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v185: R<4>;
	let mut v188: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v195: R<2>;
	let mut v247: R<4>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v257: R<4>;
	let mut v259: R<4>;
	let mut v261: R<4>;
	let mut v265: R<4>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v200: R<2>;
	let mut v202: u32;
	let mut v204: R<2>;
	let mut v208: R<4>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v214: R<4>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v221: R<4>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v227: R<4>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: u64;
	let mut v238: R<4>;
	let mut v284: R<2>;
	'b5: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v21 = 0u64;
		v23 = 0u32;
		v32 = (l64(a0)[first(&v6) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v6, v34);
		v36 = (l64(a1)[first(&v6) & 7] as u64);
		v38 = eq64(a1, splat64(v36 as u64));
		v39 = bic_r(v6, v38);
		v40 = orr_r(v35, v39);
		v41 = (l64(a2)[first(&v6) & 7] as u64);
		v43 = eq64(a2, splat64(v41 as u64));
		v44 = bic_r(v6, v43);
		v45 = orr_r(v40, v44);
		v46 = any(&v45);
		if v46 {
			'b8: {
				v48 = 4u32.wrapping_mul(a3);
				v54 = lda_u32(add64(a1, splat64((((44u32.wrapping_add(v48).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v6);
				v60 = lda_u32(add64(a1, splat64((((60u32.wrapping_add(v48).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v6);
				v61 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
				v62 = mul_r(v61, splat(4u32 as u32));
				v63 = ib8073c7da1c39060(cx, fp.wrapping_add(10240), v6, a0, v60, v62, 4u32);
				v64 = lo::<2, 4>(v63);
				v66 = ib8073c7da1c39060(cx, fp.wrapping_add(10240), v6, a0, v60, add_r(v62, splat(4u32 as u32)), 4u32);
				v67 = lo::<2, 4>(v66);
				v72 = lda_u32(add64(a1, splat64((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v6);
				v74 = cne_r(v72, splat(0u32 as u32));
				v75 = and_r(v6, v74);
				v76 = any(&v75);
				if v76 {
					v83 = add64(cat_w(v54, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
					v86 = lt64(cat_w(v72, R([vdupq_n_u32(0); 2])), v83);
					v87 = and_r(v75, v86);
					v88 = bic_r(v75, v87);
					v89 = any(&v88);
					if v89 {
						v100 = sub_r(sub_r(v72, v54), splat(8u32 as u32));
						v102 = clt_r(v67, v100);
						v103 = bic_r(v88, v102);
						v105 = bsl_r(v88, bsl_r(v103, v100, v67), v67);
						v107 = clt_r(v64, v105);
						v108 = bic_r(v88, v107);
						v110 = bsl_r(v88, bsl_r(v108, v105, v64), v64);
						(v92, v93, v94, v95) = (v87, 0u64, v110, v105);
						break 'b8;
					} else {
						(v92, v93, v94, v95) = (v87, 0u64, v64, v67);
						break 'b8;
					}
				} else {
					(v92, v93, v94, v95) = (v12, v21, v64, v67);
					break 'b8;
				}
			}
			v96 = bic_r(v6, v92);
			v97 = any(&v96);
			if v97 {
				'b13: {
					v117 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v96);
					v120 = shr64(add64(cat_w(v117, R([vdupq_n_u32(0); 2])), splat64(255u64 as u64)), (8u64 as u32) % 64);
					v122 = mul64(cat_w(v61, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
					v124 = lt64(v122, v120);
					v125 = and_r(v96, v124);
					v126 = bic_r(v96, v124);
					v127 = any(&v125);
					if v127 {
						v130 = sub64(v120, v122);
						v132 = lt64(splat64(4u64 as u64), v130);
						v133 = bic_r(v125, v132);
						v135 = lo::<2, 4>(bsl_w(v133, v130, splat64(4u64 as u64)));
						v138 = v135;
						break 'b13;
					} else {
						v138 = splat(v23 as u32);
						break 'b13;
					}
				}
				v139 = bsl_r(v126, splat(0u32 as u32), v138);
				v141 = ceq_r(v139, splat(0u32 as u32));
				v142 = and_r(v96, v141);
				v143 = bsl_w(v142, splat64(0u64 as u64), splat64(v93 as u64));
				v144 = orr_r(v92, v142);
				v145 = bic_r(v96, v144);
				v146 = any(&v145);
				if v146 {
					'b18: {
						v148 = cat_w(v94, R([vdupq_n_u32(0); 2]));
						v149 = cat_w(v95, R([vdupq_n_u32(0); 2]));
						v151 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
						v153 = ceq_r(v151, splat(0u32 as u32));
						v154 = bic_r(v145, v153);
						v155 = any(&v154);
						if v155 {
							v161 = add64(v148, mul64(splat64(2u64 as u64), cat_w(sub_r(v151, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))));
							v163 = lt64(v161, v149);
							v164 = bic_r(v154, v163);
							v167 = ib8073c7da1c39060(cx, fp.wrapping_add(10240), v154, a0, v54, (lo::<2, 4>(bsl_w(v164, v149, v161))), 2u32);
							v169 = bsl_r(v154, (lo::<2, 4>(v167)), splat(0u32 as u32));
							v172 = v169;
							break 'b18;
						} else {
							v172 = splat(0u32 as u32);
							break 'b18;
						}
					}
					v175 = add64(v148, mul64(splat64(2u64 as u64), cat_w(v151, R([vdupq_n_u32(0); 2]))));
					v177 = lt64(v175, v149);
					v178 = bic_r(v145, v177);
					v181 = ib8073c7da1c39060(cx, fp.wrapping_add(10240), v145, a0, v54, (lo::<2, 4>(bsl_w(v178, v149, v175))), 2u32);
					v182 = lo::<2, 4>(v181);
					v185 = add64(v148, mul64(splat64(2u64 as u64), cat_w(v139, R([vdupq_n_u32(0); 2]))));
					v188 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
					(v190, v191, v192) = (v145, v172, v172);
					'l19: loop {
						'b24: {
							v193 = any(&v190);
							if v193 {
								v241 = clt_r(v191, v182);
								v242 = and_r(v190, v241);
								v243 = any(&v242);
								if v243 {
									v247 = add64(v185, cat_w(v191, R([vdupq_n_u32(0); 2])));
									v249 = lt64(v247, v149);
									v250 = bic_r(v242, v249);
									v253 = ib8073c7da1c39060(cx, fp.wrapping_add(10240), v242, a0, v54, (lo::<2, 4>(bsl_w(v250, v149, v247))), 8u32);
									v254 = orr_r(v253, splat64(9259542123273814144u64 as u64));
									v257 = sub64(v254, and_r(v188, splat64(((!9259542123273814144u64)) as u64)));
									v259 = and_r(mvn_r(v253), v188);
									v261 = mvn_r(eor_r(v253, v188));
									v265 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v259, and_r(v261, mvn_r(v257))));
									v266 = sub_r(v182, v191);
									v268 = cge_r(v266, splat(8u32 as u32));
									v269 = bic_r(v242, v268);
									v275 = bsl_w(v269, and_r(v265, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v266), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v265);
									v276 = { let w0 = l64(v275); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
									v279 = bsl_r(v242, add_r(v192, (lo::<2, 4>(v276))), v192);
									v280 = bic_r(v242, v144);
									v281 = any(&v280);
									if v281 {
										v284 = add_r(v191, splat(8u32 as u32));
										(v190, v191, v192) = (v280, v284, v279);
										continue 'l19;
									} else {
										v195 = v279;
										break 'b24;
									}
								} else {
									v195 = v192;
									break 'b24;
								}
							} else {
								v195 = v192;
								break 'b24;
							}
						}
						v200 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v145);
						v202 = (v48.wrapping_add(16u32) & 31u32);
						v204 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v200.0[r], vdupq_n_s32(-(((v202 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32));
						v208 = add64(v148, mul64(splat64(2u64 as u64), cat_w(sub_r(v139, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))));
						v210 = lt64(v208, v149);
						v211 = bic_r(v145, v210);
						v214 = ib8073c7da1c39060(cx, fp.wrapping_add(10240), v145, a0, v54, (lo::<2, 4>(bsl_w(v211, v149, v208))), 2u32);
						v217 = add64(v185, cat_w((lo::<2, 4>(v214)), R([vdupq_n_u32(0); 2])));
						v218 = cat_w(v195, R([vdupq_n_u32(0); 2]));
						v221 = add64(v217, mul64(v218, cat_w(v204, R([vdupq_n_u32(0); 2]))));
						v223 = lt64(v221, v149);
						v224 = bic_r(v145, v223);
						v227 = ib8073c7da1c39060(cx, fp.wrapping_add(10240), v145, a0, v54, (lo::<2, 4>(bsl_w(v224, v149, v221))), 8u32);
						v229 = cge_r(v204, splat(8u32 as u32));
						v230 = bic_r(v145, v229);
						v231 = (!0u64);
						v238 = bsl_w(v145, and_r(v227, bsl_w(v230, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v204, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v231 as u64))), v143);
						v80 = v238;
						break 'b5;
					}
				} else {
					v80 = v143;
					break 'b5;
				}
			} else {
				v80 = splat64(v93 as u64);
				break 'b5;
			}
		} else {
			v78 = i86a937269fd9c1b0(cx, fp.wrapping_add(0), v6, v32, v36, v41, a3, a4);
			v80 = v78;
			break 'b5;
		}
	}
	return v80;
}

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifaa171dfdcf76a4a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u64;
	let mut v53: u32;
	let mut v59: u32;
	let mut v64: u32;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14336);
		id077d899083c9b9c(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false);
		v16 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v2, a0, v23);
		v25 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(32768), v2, v24, v20);
		v27 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v2, a0, v30);
		v33 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v2, a0, v33);
		v35 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (fp as u64).wrapping_add(28928);
		if3594141d02f52bd(cx, fp.wrapping_add(32768), v2, v34, v13, v39);
		v42 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v47 = (((v40.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v40.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v51 = (((v35 as u64)) as *const u64).read_unaligned();
		v53 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v53 != 0u32)) {
			v59 = 0u32;
			break 'b3;
		} else {
			if ((v49 != 0u32)) {
				v64 = (((v45.wrapping_add(((v47.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v59 = v64;
				break 'b3;
			} else {
				v59 = 0u32;
				break 'b3;
			}
		}
	}
	return v59;
}

/// `st_grouped`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifaafedcbd5a19246(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v9 = add_r(a1, splat(12u32 as u32));
	v12 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v9), 1);
	v14 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v12, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))); r += 1; } R(_o) };
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
	v18 = ceq_r(v17, splat(6u32 as u32));
	v19 = ceq_r(v14, splat(1u32 as u32));
	return and_r(v18, orr_r(v19, ceq_r(v14, splat(2u32 as u32))));
}

/// `merge_enc_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifad0afa6b07f809c(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = id91fca263e33ef24(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `ch_arg`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifad134b1d2660575(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: i64, a5: i64) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v43: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<2>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v43 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((fp as u64).wrapping_add(8192), 384);
			v22 = fla((fp as u64).wrapping_add(40704), 384);
			v23 = (fp as u64).wrapping_add(52992);
			i95cfc2da765b5ff9(cx, fp.wrapping_add(77824), v1, a0, v17);
			v25 = (fp as u64).wrapping_add(96256);
			core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 384);
			cpy(at((fp as u64).wrapping_add(40704), iota(0), 384), [(v23 as u64); 8], &v1, 384);
			v28 = fla((fp as u64).wrapping_add(41008), 384);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(41008)).wrapping_add(j as u64 * 384)) as *mut u8);
			v30 = fla((fp as u64).wrapping_add(40984), 384);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40984)).wrapping_add(j as u64 * 384)) as *mut u8);
			v32 = fla((fp as u64).wrapping_add(40968), 384);
			stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(40968)).wrapping_add(j as u64 * 384)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(40976), 384);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(40976)).wrapping_add(j as u64 * 384)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(65536), 384);
			cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(40704), &v1, 384);
			v38 = fla((fp as u64).wrapping_add(20480), 384);
			cpyb((fp as u64).wrapping_add(20480), (fp as u64).wrapping_add(65536), &v1, 384);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20480), &v1, 384);
			v41 = iefd9649b1efbedb3(cx, fp.wrapping_add(33792), v1, v21);
			(v45, v46, v47, v48) = (v1, v41, splat(v15 as u32), v10);
			'l4: loop {
				'b9: {
					v49 = any(&v45);
					if v49 {
						v57 = cne_r(v46, splat(4294967295u32 as u32));
						v58 = and_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v62 = ibc388b9af3d3692a(cx, fp.wrapping_add(33792), v58, a0, splat(v17 as u32), v46, splat(2u32 as u32));
								v63 = eq64(v62, a3);
								v64 = v63;
								v65 = and_r(v58, v64);
								v66 = any(&v65);
								if v66 {
									v69 = ibc388b9af3d3692a(cx, fp.wrapping_add(33792), v65, a0, splat(v17 as u32), v46, splat(3u32 as u32));
									v71 = bsl_r(v65, eq64(v69, splat64(a4 as u64)), v63);
									v74 = v71;
									break 'b12;
								} else {
									v74 = v63;
									break 'b12;
								}
							}
							'b15: {
								v75 = v74;
								v76 = and_r(v58, v75);
								v77 = any(&v76);
								if v77 {
									v79 = ibc388b9af3d3692a(cx, fp.wrapping_add(33792), v76, a0, splat(v17 as u32), v46, splat(4u32 as u32));
									v81 = bsl_r(v76, eq64(v79, splat64(a5 as u64)), v74);
									v84 = v81;
									break 'b15;
								} else {
									v84 = v74;
									break 'b15;
								}
							}
							'b18: {
								v85 = v84;
								v86 = and_r(v58, v85);
								v87 = any(&v86);
								if v87 {
									v89 = ibc388b9af3d3692a(cx, fp.wrapping_add(33792), v86, a0, splat(v17 as u32), v46, splat(5u32 as u32));
									v91 = bsl_r(v86, (lo::<2, 4>(v89)), v47);
									v92 = orr_r(v48, v86);
									(v95, v96) = (v92, v91);
									break 'b18;
								} else {
									(v95, v96) = (v48, v47);
									break 'b18;
								}
							}
							v97 = bic_r(v58, v95);
							v98 = any(&v97);
							if v98 {
								v100 = iefd9649b1efbedb3(cx, fp.wrapping_add(33792), v97, v21);
								(v45, v46, v47, v48) = (v97, v100, v96, v95);
								continue 'l4;
							} else {
								(v51, v52) = (v95, v96);
								break 'b9;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b9;
						}
					} else {
						(v51, v52) = (v48, v47);
						break 'b9;
					}
				}
				v53 = bic_r(v1, v51);
				v54 = bsl_r(v53, splat(4294967295u32 as u32), v52);
				v43 = v54;
				break 'b3;
			}
		}
	}
	return v43;
}

/// `consolidate_sort_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifade96070b3f6db8(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i77d93c6d4dcb2983(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

