//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `consolidate_count`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8414e31186f55635(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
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
	ie06de9b5c0677a5b(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `clif_tape_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i84164fe3cfba75c8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i896dd588de4b4b09(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ia1628639918a42ca(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `runs_same`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i845ba5f24cb4cf29(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = false;
		v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				v19 = iedd7398fd8dc28ae(cx, fp.wrapping_add(2048), v15, a0, a1, v16);
				v20 = iedd7398fd8dc28ae(cx, fp.wrapping_add(2048), v15, a0, a2, v16);
				v22 = ne64(v19, v20);
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < v12)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v8, splat(if v10 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v3, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `ch_krel`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i84679c761b1b3fac(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v34: R<4>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = (l64(a1)[first(&v0) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = cne_r(a2, splat(4294967295u32 as u32));
			v26 = and_r(v23, clt_r(a3, splat(64u32 as u32)));
			v27 = and_r(v0, v26);
			v28 = bic_r(v0, v26);
			v29 = add_r(a2, splat(2200u32 as u32));
			v34 = lda_u64_o(add64(a1, cat_w(add_r(v29, mul_r(splat(8u32 as u32), a3)), R([vdupq_n_u32(0); 2]))), v27);
			v35 = any(&v28);
			if v35 {
				v42 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v28);
				v43 = i22882db191c11df5(cx, fp.wrapping_add(8704), v28, a0, v42, a4, splat(5u32 as u32));
				v44 = bsl_w(v28, v43, v34);
				v39 = v44;
				break 'b5;
			} else {
				v39 = v34;
				break 'b5;
			}
		} else {
			v37 = i93ca8cd26b929d99(cx, fp.wrapping_add(0), v0, v12, v16, a2, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `intern_made_hash_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8478233f020dfb15(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: bool;
	let mut v81: bool;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v104: u64;
	let mut v107: u64;
	let mut v109: u32;
	let mut v112: u32;
	let mut v113: R<2>;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v136: R<2>;
	let mut v138: R<4>;
	v9 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(39936);
	ifda0216f638d56dc(cx, fp.wrapping_add(23040), v9, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v9) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = ic2c17aa8155b9af3(cx, fp.wrapping_add(23040), v9, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = ib9bd12cf59c960a7(cx, fp.wrapping_add(23040), v9, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v74 = (v73 != 0u32);
			if v74 {
				v81 = v74;
				break 'b5;
			} else {
				v78 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v79 = (v78 != 0u32);
				v81 = v79;
				break 'b5;
			}
		}
		if v81 {
			return ;
		} else {
			v86 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v91 = (((v70.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v93 = cge_r(v86, splat(v91 as u32));
			v94 = and_r(v9, v93);
			v95 = bic_r(v9, v94);
			v96 = any(&v95);
			if v96 {
				v99 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v100 = if4efe24dd03617c6(cx, fp.wrapping_add(23040), v95, v48, v99);
				v102 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v103 = if4efe24dd03617c6(cx, fp.wrapping_add(23040), v95, v48, v102);
				v104 = (fp as u64).wrapping_add(20224);
				core::ptr::write_bytes((v104 as u64) as *mut u8, 0, 16);
				(((v104 as u64)) as *mut u64).write_unaligned(v103);
				v107 = (fp as u64).wrapping_add(20232);
				v109 = (((v103.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v107 as u64)) as *mut u32).write_unaligned(v109);
				v112 = (((v100.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v113 = add_r(splat(v112 as u32), v86);
				v115 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v116 = if4efe24dd03617c6(cx, fp.wrapping_add(23040), v95, v48, v115);
				v117 = fla((fp as u64).wrapping_add(21504), 24);
				v118 = iff67f81dde59f56e(cx, fp.wrapping_add(23040), v95, v100, v116, v113, v117);
				v120 = ceq_r(v118, R([vdupq_n_u32(0); 2]));
				v121 = and_r(v95, v120);
				v122 = orr_r(v94, v121);
				v123 = bic_r(v95, v122);
				v124 = any(&v123);
				if v124 {
					v127 = i649cf53a7c784e5c(cx, fp.wrapping_add(23040), v123, v117);
					v128 = id90055e26520bd70(cx, fp.wrapping_add(23040), v123, splat64(v104 as u64), v117, v127);
					v130 = cne_r(v128, splat(4294967295u32 as u32));
					v131 = and_r(v123, v130);
					v132 = any(&v131);
					if v132 {
						v136 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v113));
						v138 = add64(splat64(v100 as u64), cat_w(v136, R([vdupq_n_u32(0); 2])));
						stg_u64_o((0u64.wrapping_add((v100 as u64))) as *mut u8, v136, 1, v131, cat_w(v128, R([vdupq_n_u32(0); 2])));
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
}

/// `blk`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i84933b8803f657d7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v21: R<2>;
	let mut v29: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v94: u64;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v111: bool;
	let mut v113: u32;
	let mut v117: R<4>;
	let mut v131: R<4>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<4>;
	let mut v135: u32;
	let mut v137: u64;
	let mut v140: u64;
	let mut v141: bool;
	let mut v143: u32;
	let mut v156: R<4>;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v160: u32;
	let mut v162: u64;
	let mut v165: u64;
	let mut v166: bool;
	let mut v168: u32;
	let mut v181: R<4>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: R<4>;
	let mut v185: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v191: bool;
	let mut v193: u32;
	let mut v206: R<4>;
	let mut v198: u64;
	let mut v199: u32;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v207: R<4>;
	let mut v210: u32;
	let mut v212: u64;
	let mut v215: u64;
	let mut v216: bool;
	let mut v218: u32;
	let mut v231: R<4>;
	let mut v223: u64;
	let mut v224: u32;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v232: R<4>;
	let mut v235: u32;
	let mut v237: u64;
	let mut v240: u64;
	let mut v241: bool;
	let mut v243: u32;
	let mut v256: R<4>;
	let mut v248: u64;
	let mut v249: u32;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v257: R<4>;
	let mut v260: u32;
	let mut v262: u64;
	let mut v265: u64;
	let mut v266: bool;
	let mut v268: u32;
	let mut v281: R<4>;
	let mut v273: u64;
	let mut v274: u32;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<4>;
	let mut v285: u32;
	let mut v287: u64;
	let mut v290: u64;
	let mut v291: bool;
	let mut v293: u32;
	let mut v306: R<4>;
	let mut v298: u64;
	let mut v299: u32;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v307: R<4>;
	let mut v310: u32;
	let mut v312: u64;
	let mut v315: u64;
	let mut v316: bool;
	let mut v318: u32;
	let mut v331: R<4>;
	let mut v323: u64;
	let mut v324: u32;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v332: R<4>;
	let mut v335: u32;
	let mut v337: u64;
	let mut v340: u64;
	let mut v341: bool;
	let mut v343: u32;
	let mut v356: R<4>;
	let mut v348: u64;
	let mut v349: u32;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v357: R<4>;
	let mut v360: u32;
	let mut v362: u64;
	let mut v365: u64;
	let mut v366: bool;
	let mut v368: u32;
	let mut v381: R<4>;
	let mut v373: u64;
	let mut v374: u32;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v382: R<4>;
	let mut v385: u32;
	let mut v387: u64;
	let mut v390: u64;
	let mut v391: bool;
	let mut v393: u32;
	let mut v406: R<4>;
	let mut v398: u64;
	let mut v399: u32;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v407: R<4>;
	let mut v410: u32;
	let mut v412: u64;
	let mut v415: u64;
	let mut v416: bool;
	let mut v418: u32;
	let mut v431: R<4>;
	let mut v423: u64;
	let mut v424: u32;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v432: R<4>;
	let mut v435: u32;
	let mut v437: u64;
	let mut v440: u64;
	let mut v441: bool;
	let mut v443: u32;
	let mut v456: R<4>;
	let mut v448: u64;
	let mut v449: u32;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v457: R<4>;
	let mut v460: u32;
	let mut v462: u64;
	let mut v465: u64;
	let mut v466: bool;
	let mut v468: u32;
	let mut v481: R<4>;
	let mut v473: u64;
	let mut v474: u32;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v482: R<4>;
	let mut v485: u32;
	let mut v487: u64;
	let mut v490: u64;
	let mut v491: bool;
	let mut v493: u32;
	let mut v506: R<4>;
	let mut v498: u64;
	let mut v499: u32;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v507: R<4>;
	let mut v510: u32;
	let mut v512: u64;
	let mut v515: u64;
	let mut v516: bool;
	let mut v518: u32;
	let mut v531: R<4>;
	let mut v523: u64;
	let mut v524: u32;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v532: R<4>;
	let mut v535: u32;
	let mut v537: u64;
	let mut v540: u64;
	let mut v541: bool;
	let mut v543: u32;
	let mut v556: R<4>;
	let mut v548: u64;
	let mut v549: u32;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v557: R<4>;
	let mut v560: u32;
	let mut v562: u64;
	let mut v565: u64;
	let mut v566: bool;
	let mut v568: u32;
	let mut v581: R<4>;
	let mut v574: u32;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v582: R<4>;
	let mut v585: u32;
	let mut v587: u64;
	let mut v590: u64;
	let mut v591: bool;
	let mut v593: R<4>;
	'b3: {
		v21 = k;
		v29 = 0u64;
		v48 = (((a0 as u64)) as *const u64).read_unaligned();
		v50 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v91 = ic5eb8dbbc324c151(cx, fp.wrapping_add(6656), v21, v48, a1);
		v93 = lda_u64_o(add64(v91, splat64(16u64 as u64)), v21);
		v94 = v50.wrapping_add(0u64);
		v95 = (((v94 as u64)) as *const u32).read_unaligned();
		v97 = lo::<2, 4>(shr64(v93, (32u64 as u32) % 64));
		v99 = ceq_r(splat(v95 as u32), v97);
		v100 = and_r(v21, v99);
		v101 = bic_r(v21, v99);
		v102 = any(&v100);
		if v102 {
			v105 = (((v50.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v107 = v52.wrapping_sub(((v105 as u64)));
			v110 = v107;
			break 'b3;
		} else {
			v110 = v29;
			break 'b3;
		}
	}
	'b8: {
		v111 = any(&v101);
		if v111 {
			'b9: {
				v113 = (((v94 as u64)) as *const u32).read_unaligned();
				if ((v113 == 0u32)) {
					v131 = splat64(0u64 as u64);
					break 'b9;
				} else {
					'b12: {
						v123 = v50.wrapping_add(8u64);
						v124 = (((v123 as u64)) as *const u32).read_unaligned();
						v126 = ceq_r(splat(v124 as u32), v97);
						v127 = and_r(v101, v126);
						v128 = bic_r(v101, v126);
						v129 = any(&v127);
						if v129 {
							v135 = (((v50.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v137 = v54.wrapping_sub(((v135 as u64)));
							v140 = v137;
							break 'b12;
						} else {
							v140 = v29;
							break 'b12;
						}
					}
					v141 = any(&v128);
					if v141 {
						'b17: {
							v143 = (((v123 as u64)) as *const u32).read_unaligned();
							if ((v143 == 0u32)) {
								v156 = splat64(0u64 as u64);
								break 'b17;
							} else {
								'b20: {
									v148 = v50.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v151 = ceq_r(splat(v149 as u32), v97);
									v152 = and_r(v128, v151);
									v153 = bic_r(v128, v151);
									v154 = any(&v152);
									if v154 {
										v160 = (((v50.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v162 = v56.wrapping_sub(((v160 as u64)));
										v165 = v162;
										break 'b20;
									} else {
										v165 = v29;
										break 'b20;
									}
								}
								v166 = any(&v153);
								if v166 {
									'b25: {
										v168 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v168 == 0u32)) {
											v181 = splat64(0u64 as u64);
											break 'b25;
										} else {
											'b28: {
												v173 = v50.wrapping_add(24u64);
												v174 = (((v173 as u64)) as *const u32).read_unaligned();
												v176 = ceq_r(splat(v174 as u32), v97);
												v177 = and_r(v153, v176);
												v178 = bic_r(v153, v176);
												v179 = any(&v177);
												if v179 {
													v185 = (((v50.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v187 = v58.wrapping_sub(((v185 as u64)));
													v190 = v187;
													break 'b28;
												} else {
													v190 = v29;
													break 'b28;
												}
											}
											v191 = any(&v178);
											if v191 {
												'b33: {
													v193 = (((v173 as u64)) as *const u32).read_unaligned();
													if ((v193 == 0u32)) {
														v206 = splat64(0u64 as u64);
														break 'b33;
													} else {
														'b36: {
															v198 = v50.wrapping_add(32u64);
															v199 = (((v198 as u64)) as *const u32).read_unaligned();
															v201 = ceq_r(splat(v199 as u32), v97);
															v202 = and_r(v178, v201);
															v203 = bic_r(v178, v201);
															v204 = any(&v202);
															if v204 {
																v210 = (((v50.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																v212 = v60.wrapping_sub(((v210 as u64)));
																v215 = v212;
																break 'b36;
															} else {
																v215 = v29;
																break 'b36;
															}
														}
														v216 = any(&v203);
														if v216 {
															'b41: {
																v218 = (((v198 as u64)) as *const u32).read_unaligned();
																if ((v218 == 0u32)) {
																	v231 = splat64(0u64 as u64);
																	break 'b41;
																} else {
																	'b44: {
																		v223 = v50.wrapping_add(40u64);
																		v224 = (((v223 as u64)) as *const u32).read_unaligned();
																		v226 = ceq_r(splat(v224 as u32), v97);
																		v227 = and_r(v203, v226);
																		v228 = bic_r(v203, v226);
																		v229 = any(&v227);
																		if v229 {
																			v235 = (((v50.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v237 = v62.wrapping_sub(((v235 as u64)));
																			v240 = v237;
																			break 'b44;
																		} else {
																			v240 = v29;
																			break 'b44;
																		}
																	}
																	v241 = any(&v228);
																	if v241 {
																		'b49: {
																			v243 = (((v223 as u64)) as *const u32).read_unaligned();
																			if ((v243 == 0u32)) {
																				v256 = splat64(0u64 as u64);
																				break 'b49;
																			} else {
																				'b52: {
																					v248 = v50.wrapping_add(48u64);
																					v249 = (((v248 as u64)) as *const u32).read_unaligned();
																					v251 = ceq_r(splat(v249 as u32), v97);
																					v252 = and_r(v228, v251);
																					v253 = bic_r(v228, v251);
																					v254 = any(&v252);
																					if v254 {
																						v260 = (((v50.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																						v262 = v64.wrapping_sub(((v260 as u64)));
																						v265 = v262;
																						break 'b52;
																					} else {
																						v265 = v29;
																						break 'b52;
																					}
																				}
																				v266 = any(&v253);
																				if v266 {
																					'b57: {
																						v268 = (((v248 as u64)) as *const u32).read_unaligned();
																						if ((v268 == 0u32)) {
																							v281 = splat64(0u64 as u64);
																							break 'b57;
																						} else {
																							'b60: {
																								v273 = v50.wrapping_add(56u64);
																								v274 = (((v273 as u64)) as *const u32).read_unaligned();
																								v276 = ceq_r(splat(v274 as u32), v97);
																								v277 = and_r(v253, v276);
																								v278 = bic_r(v253, v276);
																								v279 = any(&v277);
																								if v279 {
																									v285 = (((v50.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																									v287 = v66.wrapping_sub(((v285 as u64)));
																									v290 = v287;
																									break 'b60;
																								} else {
																									v290 = v29;
																									break 'b60;
																								}
																							}
																							v291 = any(&v278);
																							if v291 {
																								'b65: {
																									v293 = (((v273 as u64)) as *const u32).read_unaligned();
																									if ((v293 == 0u32)) {
																										v306 = splat64(0u64 as u64);
																										break 'b65;
																									} else {
																										'b68: {
																											v298 = v50.wrapping_add(64u64);
																											v299 = (((v298 as u64)) as *const u32).read_unaligned();
																											v301 = ceq_r(splat(v299 as u32), v97);
																											v302 = and_r(v278, v301);
																											v303 = bic_r(v278, v301);
																											v304 = any(&v302);
																											if v304 {
																												v310 = (((v50.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																												v312 = v68.wrapping_sub(((v310 as u64)));
																												v315 = v312;
																												break 'b68;
																											} else {
																												v315 = v29;
																												break 'b68;
																											}
																										}
																										v316 = any(&v303);
																										if v316 {
																											'b73: {
																												v318 = (((v298 as u64)) as *const u32).read_unaligned();
																												if ((v318 == 0u32)) {
																													v331 = splat64(0u64 as u64);
																													break 'b73;
																												} else {
																													'b76: {
																														v323 = v50.wrapping_add(72u64);
																														v324 = (((v323 as u64)) as *const u32).read_unaligned();
																														v326 = ceq_r(splat(v324 as u32), v97);
																														v327 = and_r(v303, v326);
																														v328 = bic_r(v303, v326);
																														v329 = any(&v327);
																														if v329 {
																															v335 = (((v50.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																															v337 = v70.wrapping_sub(((v335 as u64)));
																															v340 = v337;
																															break 'b76;
																														} else {
																															v340 = v29;
																															break 'b76;
																														}
																													}
																													v341 = any(&v328);
																													if v341 {
																														'b81: {
																															v343 = (((v323 as u64)) as *const u32).read_unaligned();
																															if ((v343 == 0u32)) {
																																v356 = splat64(0u64 as u64);
																																break 'b81;
																															} else {
																																'b84: {
																																	v348 = v50.wrapping_add(80u64);
																																	v349 = (((v348 as u64)) as *const u32).read_unaligned();
																																	v351 = ceq_r(splat(v349 as u32), v97);
																																	v352 = and_r(v328, v351);
																																	v353 = bic_r(v328, v351);
																																	v354 = any(&v352);
																																	if v354 {
																																		v360 = (((v50.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																																		v362 = v72.wrapping_sub(((v360 as u64)));
																																		v365 = v362;
																																		break 'b84;
																																	} else {
																																		v365 = v29;
																																		break 'b84;
																																	}
																																}
																																v366 = any(&v353);
																																if v366 {
																																	'b89: {
																																		v368 = (((v348 as u64)) as *const u32).read_unaligned();
																																		if ((v368 == 0u32)) {
																																			v381 = splat64(0u64 as u64);
																																			break 'b89;
																																		} else {
																																			'b92: {
																																				v373 = v50.wrapping_add(88u64);
																																				v374 = (((v373 as u64)) as *const u32).read_unaligned();
																																				v376 = ceq_r(splat(v374 as u32), v97);
																																				v377 = and_r(v353, v376);
																																				v378 = bic_r(v353, v376);
																																				v379 = any(&v377);
																																				if v379 {
																																					v385 = (((v50.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																																					v387 = v74.wrapping_sub(((v385 as u64)));
																																					v390 = v387;
																																					break 'b92;
																																				} else {
																																					v390 = v29;
																																					break 'b92;
																																				}
																																			}
																																			v391 = any(&v378);
																																			if v391 {
																																				'b97: {
																																					v393 = (((v373 as u64)) as *const u32).read_unaligned();
																																					if ((v393 == 0u32)) {
																																						v406 = splat64(0u64 as u64);
																																						break 'b97;
																																					} else {
																																						'b100: {
																																							v398 = v50.wrapping_add(96u64);
																																							v399 = (((v398 as u64)) as *const u32).read_unaligned();
																																							v401 = ceq_r(splat(v399 as u32), v97);
																																							v402 = and_r(v378, v401);
																																							v403 = bic_r(v378, v401);
																																							v404 = any(&v402);
																																							if v404 {
																																								v410 = (((v50.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																																								v412 = v76.wrapping_sub(((v410 as u64)));
																																								v415 = v412;
																																								break 'b100;
																																							} else {
																																								v415 = v29;
																																								break 'b100;
																																							}
																																						}
																																						v416 = any(&v403);
																																						if v416 {
																																							'b105: {
																																								v418 = (((v398 as u64)) as *const u32).read_unaligned();
																																								if ((v418 == 0u32)) {
																																									v431 = splat64(0u64 as u64);
																																									break 'b105;
																																								} else {
																																									'b108: {
																																										v423 = v50.wrapping_add(104u64);
																																										v424 = (((v423 as u64)) as *const u32).read_unaligned();
																																										v426 = ceq_r(splat(v424 as u32), v97);
																																										v427 = and_r(v403, v426);
																																										v428 = bic_r(v403, v426);
																																										v429 = any(&v427);
																																										if v429 {
																																											v435 = (((v50.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																											v437 = v78.wrapping_sub(((v435 as u64)));
																																											v440 = v437;
																																											break 'b108;
																																										} else {
																																											v440 = v29;
																																											break 'b108;
																																										}
																																									}
																																									v441 = any(&v428);
																																									if v441 {
																																										'b113: {
																																											v443 = (((v423 as u64)) as *const u32).read_unaligned();
																																											if ((v443 == 0u32)) {
																																												v456 = splat64(0u64 as u64);
																																												break 'b113;
																																											} else {
																																												'b116: {
																																													v448 = v50.wrapping_add(112u64);
																																													v449 = (((v448 as u64)) as *const u32).read_unaligned();
																																													v451 = ceq_r(splat(v449 as u32), v97);
																																													v452 = and_r(v428, v451);
																																													v453 = bic_r(v428, v451);
																																													v454 = any(&v452);
																																													if v454 {
																																														v460 = (((v50.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																														v462 = v80.wrapping_sub(((v460 as u64)));
																																														v465 = v462;
																																														break 'b116;
																																													} else {
																																														v465 = v29;
																																														break 'b116;
																																													}
																																												}
																																												v466 = any(&v453);
																																												if v466 {
																																													'b121: {
																																														v468 = (((v448 as u64)) as *const u32).read_unaligned();
																																														if ((v468 == 0u32)) {
																																															v481 = splat64(0u64 as u64);
																																															break 'b121;
																																														} else {
																																															'b124: {
																																																v473 = v50.wrapping_add(120u64);
																																																v474 = (((v473 as u64)) as *const u32).read_unaligned();
																																																v476 = ceq_r(splat(v474 as u32), v97);
																																																v477 = and_r(v453, v476);
																																																v478 = bic_r(v453, v476);
																																																v479 = any(&v477);
																																																if v479 {
																																																	v485 = (((v50.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																																	v487 = v82.wrapping_sub(((v485 as u64)));
																																																	v490 = v487;
																																																	break 'b124;
																																																} else {
																																																	v490 = v29;
																																																	break 'b124;
																																																}
																																															}
																																															v491 = any(&v478);
																																															if v491 {
																																																'b129: {
																																																	v493 = (((v473 as u64)) as *const u32).read_unaligned();
																																																	if ((v493 == 0u32)) {
																																																		v506 = splat64(0u64 as u64);
																																																		break 'b129;
																																																	} else {
																																																		'b132: {
																																																			v498 = v50.wrapping_add(128u64);
																																																			v499 = (((v498 as u64)) as *const u32).read_unaligned();
																																																			v501 = ceq_r(splat(v499 as u32), v97);
																																																			v502 = and_r(v478, v501);
																																																			v503 = bic_r(v478, v501);
																																																			v504 = any(&v502);
																																																			if v504 {
																																																				v510 = (((v50.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																																				v512 = v84.wrapping_sub(((v510 as u64)));
																																																				v515 = v512;
																																																				break 'b132;
																																																			} else {
																																																				v515 = v29;
																																																				break 'b132;
																																																			}
																																																		}
																																																		v516 = any(&v503);
																																																		if v516 {
																																																			'b137: {
																																																				v518 = (((v498 as u64)) as *const u32).read_unaligned();
																																																				if ((v518 == 0u32)) {
																																																					v531 = splat64(0u64 as u64);
																																																					break 'b137;
																																																				} else {
																																																					'b140: {
																																																						v523 = v50.wrapping_add(136u64);
																																																						v524 = (((v523 as u64)) as *const u32).read_unaligned();
																																																						v526 = ceq_r(splat(v524 as u32), v97);
																																																						v527 = and_r(v503, v526);
																																																						v528 = bic_r(v503, v526);
																																																						v529 = any(&v527);
																																																						if v529 {
																																																							v535 = (((v50.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																																							v537 = v86.wrapping_sub(((v535 as u64)));
																																																							v540 = v537;
																																																							break 'b140;
																																																						} else {
																																																							v540 = v29;
																																																							break 'b140;
																																																						}
																																																					}
																																																					v541 = any(&v528);
																																																					if v541 {
																																																						'b145: {
																																																							v543 = (((v523 as u64)) as *const u32).read_unaligned();
																																																							if ((v543 == 0u32)) {
																																																								v556 = splat64(0u64 as u64);
																																																								break 'b145;
																																																							} else {
																																																								'b148: {
																																																									v548 = v50.wrapping_add(144u64);
																																																									v549 = (((v548 as u64)) as *const u32).read_unaligned();
																																																									v551 = ceq_r(splat(v549 as u32), v97);
																																																									v552 = and_r(v528, v551);
																																																									v553 = bic_r(v528, v551);
																																																									v554 = any(&v552);
																																																									if v554 {
																																																										v560 = (((v50.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																																										v562 = v88.wrapping_sub(((v560 as u64)));
																																																										v565 = v562;
																																																										break 'b148;
																																																									} else {
																																																										v565 = v29;
																																																										break 'b148;
																																																									}
																																																								}
																																																								v566 = any(&v553);
																																																								if v566 {
																																																									'b153: {
																																																										v568 = (((v548 as u64)) as *const u32).read_unaligned();
																																																										if ((v568 == 0u32)) {
																																																											v581 = splat64(0u64 as u64);
																																																											break 'b153;
																																																										} else {
																																																											'b156: {
																																																												v574 = (((v50.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																																												v576 = ceq_r(splat(v574 as u32), v97);
																																																												v577 = and_r(v553, v576);
																																																												v578 = bic_r(v553, v576);
																																																												v579 = any(&v577);
																																																												if v579 {
																																																													v585 = (((v50.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																																													v587 = v90.wrapping_sub(((v585 as u64)));
																																																													v590 = v587;
																																																													break 'b156;
																																																												} else {
																																																													v590 = v29;
																																																													break 'b156;
																																																												}
																																																											}
																																																											v591 = any(&v578);
																																																											if v591 {
																																																												v593 = bsl_w(v578, splat64(0u64 as u64), splat64(v590 as u64));
																																																												v581 = v593;
																																																												break 'b153;
																																																											} else {
																																																												v581 = splat64(v590 as u64);
																																																												break 'b153;
																																																											}
																																																										}
																																																									}
																																																									v582 = bsl_w(v553, v581, splat64(v565 as u64));
																																																									v556 = v582;
																																																									break 'b145;
																																																								} else {
																																																									v556 = splat64(v565 as u64);
																																																									break 'b145;
																																																								}
																																																							}
																																																						}
																																																						v557 = bsl_w(v528, v556, splat64(v540 as u64));
																																																						v531 = v557;
																																																						break 'b137;
																																																					} else {
																																																						v531 = splat64(v540 as u64);
																																																						break 'b137;
																																																					}
																																																				}
																																																			}
																																																			v532 = bsl_w(v503, v531, splat64(v515 as u64));
																																																			v506 = v532;
																																																			break 'b129;
																																																		} else {
																																																			v506 = splat64(v515 as u64);
																																																			break 'b129;
																																																		}
																																																	}
																																																}
																																																v507 = bsl_w(v478, v506, splat64(v490 as u64));
																																																v481 = v507;
																																																break 'b121;
																																															} else {
																																																v481 = splat64(v490 as u64);
																																																break 'b121;
																																															}
																																														}
																																													}
																																													v482 = bsl_w(v453, v481, splat64(v465 as u64));
																																													v456 = v482;
																																													break 'b113;
																																												} else {
																																													v456 = splat64(v465 as u64);
																																													break 'b113;
																																												}
																																											}
																																										}
																																										v457 = bsl_w(v428, v456, splat64(v440 as u64));
																																										v431 = v457;
																																										break 'b105;
																																									} else {
																																										v431 = splat64(v440 as u64);
																																										break 'b105;
																																									}
																																								}
																																							}
																																							v432 = bsl_w(v403, v431, splat64(v415 as u64));
																																							v406 = v432;
																																							break 'b97;
																																						} else {
																																							v406 = splat64(v415 as u64);
																																							break 'b97;
																																						}
																																					}
																																				}
																																				v407 = bsl_w(v378, v406, splat64(v390 as u64));
																																				v381 = v407;
																																				break 'b89;
																																			} else {
																																				v381 = splat64(v390 as u64);
																																				break 'b89;
																																			}
																																		}
																																	}
																																	v382 = bsl_w(v353, v381, splat64(v365 as u64));
																																	v356 = v382;
																																	break 'b81;
																																} else {
																																	v356 = splat64(v365 as u64);
																																	break 'b81;
																																}
																															}
																														}
																														v357 = bsl_w(v328, v356, splat64(v340 as u64));
																														v331 = v357;
																														break 'b73;
																													} else {
																														v331 = splat64(v340 as u64);
																														break 'b73;
																													}
																												}
																											}
																											v332 = bsl_w(v303, v331, splat64(v315 as u64));
																											v306 = v332;
																											break 'b65;
																										} else {
																											v306 = splat64(v315 as u64);
																											break 'b65;
																										}
																									}
																								}
																								v307 = bsl_w(v278, v306, splat64(v290 as u64));
																								v281 = v307;
																								break 'b57;
																							} else {
																								v281 = splat64(v290 as u64);
																								break 'b57;
																							}
																						}
																					}
																					v282 = bsl_w(v253, v281, splat64(v265 as u64));
																					v256 = v282;
																					break 'b49;
																				} else {
																					v256 = splat64(v265 as u64);
																					break 'b49;
																				}
																			}
																		}
																		v257 = bsl_w(v228, v256, splat64(v240 as u64));
																		v231 = v257;
																		break 'b41;
																	} else {
																		v231 = splat64(v240 as u64);
																		break 'b41;
																	}
																}
															}
															v232 = bsl_w(v203, v231, splat64(v215 as u64));
															v206 = v232;
															break 'b33;
														} else {
															v206 = splat64(v215 as u64);
															break 'b33;
														}
													}
												}
												v207 = bsl_w(v178, v206, splat64(v190 as u64));
												v181 = v207;
												break 'b25;
											} else {
												v181 = splat64(v190 as u64);
												break 'b25;
											}
										}
									}
									v182 = bsl_w(v153, v181, splat64(v165 as u64));
									v156 = v182;
									break 'b17;
								} else {
									v156 = splat64(v165 as u64);
									break 'b17;
								}
							}
						}
						v157 = bsl_w(v128, v156, splat64(v140 as u64));
						v131 = v157;
						break 'b9;
					} else {
						v131 = splat64(v140 as u64);
						break 'b9;
					}
				}
			}
			v132 = bsl_w(v101, v131, splat64(v110 as u64));
			v117 = v132;
			break 'b8;
		} else {
			v117 = splat64(v110 as u64);
			break 'b8;
		}
	}
	return add64(v117, cat_w((lo::<2, 4>(v93)), R([vdupq_n_u32(0); 2])));
}

/// `rr_leaf`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i852c136b7dad8b42(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v0 = k;
		v8 = i536c77087ed2a5fe(cx, fp.wrapping_add(2048), v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v13);
			v18 = add64(a0, splat64(40u64 as u64));
			v19 = lda_u64(v16, v13);
			v20 = i8a3fa7952d411824(cx, fp.wrapping_add(1024), v13, v17, v18, v19, a1);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `ch_kderived`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i855c5d734566610f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	'b5: {
		v0 = k;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = cne_r(a2, splat(4294967295u32 as u32));
				v24 = and_r(v21, clt_r(a3, splat(64u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = bic_r(v0, v24);
				v31 = lda_u8_o(add64(a1, cat_w(add_r(add_r(a2, splat(2712u32 as u32)), a3), R([vdupq_n_u32(0); 2]))), v25);
				v34 = and_r(cne_r(v31, splat(0u32 as u32)), splat(1));
				v35 = any(&v26);
				if v35 {
					v41 = i61436a5e1ee3fdbe(cx, fp.wrapping_add(8704), v26, a0, a4);
					v43 = bsl_r(v26, and_r(v41, splat(1)), v34);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v34;
					break 'b6;
				}
			}
			v47 = cne_r(v46, R([vdupq_n_u32(0); 2]));
			v39 = v47;
			break 'b5;
		} else {
			v37 = i0f21f37b2eafdbfd(cx, fp.wrapping_add(0), v0, v10, v14, a2, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `runs_first`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i856d3acf541076e1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v19: u32;
	let mut v23: u32;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v23 = (if true { AtomicU32::from_ptr((v11.wrapping_add((((v19 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v23 == a1.wrapping_add(1u32)));
}

/// `wv_xfits`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i85a1c37771e0f5be(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v19: bool;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v33: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: u32;
	v2 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v23 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v25, v26, v27, v28) = (v2, 0u32, splat(if v19 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v29 = any(&v25);
			if v29 {
				v36 = add_r(a2, splat(8u32 as u32));
				v39 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v25, v36), 1);
				v41 = clt_r(splat(v26 as u32), v39);
				v42 = and_r(v25, v41);
				v43 = any(&v42);
				if v43 {
					'b9: {
						v48 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v26)));
						v49 = add_r(a2, splat(v48 as u32));
						v52 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v42, v49), 1);
						v54 = ceq_r(v52, splat(3u32 as u32));
						v55 = and_r(v42, v54);
						v56 = bic_r(v42, v54);
						v57 = any(&v55);
						if v57 {
							v60 = i067fd6de8bda7643(cx, fp.wrapping_add(11264), v55, a0, v23, a3, a4, a5, v26);
							v61 = add_r(v49, splat(4u32 as u32));
							v64 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v55, v61), 1);
							v67 = i1362bc598e1aeff4(cx, fp.wrapping_add(11264), v55, a0, v23, a3, a4, a5, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v64.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)));
							v69 = ne64(v60, v67);
							v70 = and_r(v55, v69);
							v71 = bsl_r(v70, splat(if false { u32::MAX } else { 0 }), v27);
							v72 = orr_r(v28, v70);
							(v75, v76) = (v71, v72);
							break 'b9;
						} else {
							(v75, v76) = (v27, v28);
							break 'b9;
						}
					}
					'b14: {
						v77 = any(&v56);
						if v77 {
							'b15: {
								v79 = i1f9382d3d42d5bce(cx, fp.wrapping_add(11264), v56, a0, a1, a2, v26);
								v80 = v79;
								v81 = and_r(v56, v80);
								v82 = any(&v81);
								if v82 {
									v90 = i067fd6de8bda7643(cx, fp.wrapping_add(11264), v81, a0, v23, a3, a4, a5, v26);
									v91 = i36fc8e4f739e8dbe(cx, fp.wrapping_add(11264), v81, a0, a1, a2, v26);
									v93 = bsl_r(v81, ne64(v90, v91), v79);
									v96 = v93;
									break 'b15;
								} else {
									v96 = v79;
									break 'b15;
								}
							}
							v97 = v96;
							v98 = and_r(v56, v97);
							v99 = bsl_r(v98, splat(if false { u32::MAX } else { 0 }), v75);
							v100 = orr_r(v76, v98);
							(v85, v86) = (v100, v99);
							break 'b14;
						} else {
							(v85, v86) = (v76, v75);
							break 'b14;
						}
					}
					v87 = bic_r(v42, v85);
					v88 = any(&v87);
					if v88 {
						v102 = v26.wrapping_add(1u32);
						(v25, v26, v27, v28) = (v87, v102, v86, v85);
						continue 'l1;
					} else {
						(v31, v32) = (v85, v86);
						break 'b6;
					}
				} else {
					(v31, v32) = (v28, v27);
					break 'b6;
				}
			} else {
				(v31, v32) = (v28, v27);
				break 'b6;
			}
		}
		v33 = bic_r(v2, v31);
		return bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v32);
	}
}

/// `po_line`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i86057fdca6560bf3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<2>, a6: u64) {
	let mut v8: R<2>;
	let mut v25: R<2>;
	let mut v32: u32;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: u64;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u64;
	let mut v105: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v350: u64;
	let mut v131: R<4>;
	let mut v341: u64;
	let mut v133: R<4>;
	let mut v344: u64;
	let mut v135: R<4>;
	let mut v347: u64;
	let mut v137: R<4>;
	let mut v352: u64;
	let mut v139: R<4>;
	let mut v343: u64;
	let mut v141: R<4>;
	let mut v346: u64;
	let mut v143: R<4>;
	let mut v349: u64;
	let mut v145: R<4>;
	let mut v342: u64;
	let mut v147: R<4>;
	let mut v345: u64;
	let mut v149: R<4>;
	let mut v348: u64;
	let mut v151: R<4>;
	let mut v351: u64;
	let mut v163: R<2>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v176: R<2>;
	let mut v178: R<4>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v287: R<2>;
	let mut v288: u32;
	let mut v289: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v290: bool;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v292: R<2>;
	let mut v208: u32;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v293: R<2>;
	let mut v295: R<4>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v209: bool;
	let mut v329: u32;
	let mut v332: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v337: R<2>;
	let mut v238: R<4>;
	let mut v240: R<4>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v270: R<2>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	'b3: {
		v8 = k;
		v25 = R([vdupq_n_u32(0); 2]);
		v32 = 0u32;
		v43 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v45 = add_r(splat(v43 as u32), mul_r(splat(4u32 as u32), a5));
		v48 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v45), 1);
		v50 = add_r(splat(336u32 as u32), mul_r(splat(4480u32 as u32), a5));
		v51 = add_r(v48, splat(16u32 as u32));
		v54 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v51), 1);
		v55 = add_r(v48, splat(20u32 as u32));
		v58 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v55), 1);
		v59 = add_r(v48, splat(36u32 as u32));
		v62 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v59), 1);
		v63 = add_r(v48, splat(40u32 as u32));
		v66 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v63), 1);
		v67 = add_r(v50, splat(416u32 as u32));
		v69 = add64(splat64(a2 as u64), cat_w(v67, R([vdupq_n_u32(0); 2])));
		v70 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v8, v67), 1);
		{ let i = words2(v67); stj_u32(v8, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v72 = ceq_r(v58, splat(0u32 as u32));
		v73 = v72;
		v74 = bic_r(v8, v73);
		v77 = add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v62)), splat(12u32 as u32));
		v80 = ldg_u32_o(base_on(&v74, 0u64.wrapping_add((a1 as u64))), ix_on(v74, v77), 1);
		v83 = orr_r(v72, cne_r(v80, splat(0u32 as u32)));
		v84 = and_r(v8, v83);
		v85 = any(&v84);
		if v85 {
			v87 = add_r(v50, splat(16u32 as u32));
			stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v87, 1, v84, splat(0u32 as u32));
			v93 = v84;
			break 'b3;
		} else {
			v93 = v25;
			break 'b3;
		}
	}
	v94 = bic_r(v8, v93);
	v95 = any(&v94);
	if v95 {
		'b8: {
			v97 = (l64(a0)[first(&v94) & 7] as u64);
			v99 = eq64(a0, splat64(v97 as u64));
			v100 = bic_r(v94, v99);
			v101 = any(&v100);
			if v101 {
				v104 = (fp as u64).wrapping_add(10240);
				v105 = (fp as u64).wrapping_add(31232);
				i7ad75827226d3656(cx, fp.wrapping_add(20480), v94, a0, splat64(a1 as u64), splat64(a3 as u64), splat64(a2 as u64), a5, v48, v104.wrapping_sub(v105));
				break 'b8;
			} else {
				v109 = (fp as u64).wrapping_add(10240);
				v110 = (fp as u64).wrapping_add(31232);
				i6bf1eb7bbbc2daea(cx, fp.wrapping_add(20480), v94, v97, a1, a3, a2, a5, v48, v109.wrapping_sub(v110));
				break 'b8;
			}
		}
		'b11: {
			v115 = ceq_r(v54, splat(4294967295u32 as u32));
			v116 = bic_r(v94, v115);
			v119 = bsl_w(v116, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v54, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64));
			v120 = add_r(v50, splat(420u32 as u32));
			v123 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v94, v120), 1);
			v124 = cat_w(v123, R([vdupq_n_u32(0); 2]));
			v126 = eq64(v124, splat64(0u64 as u64));
			v127 = and_r(v94, v126);
			v128 = bsl_w(v127, splat64(1u64 as u64), v124);
			v129 = fla((fp as u64).wrapping_add(14848), 4);
			v350 = (fp as u64).wrapping_add(14848);
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v131 = fla((fp as u64).wrapping_add(15104), 4);
			v341 = (fp as u64).wrapping_add(15104);
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v133 = fla((fp as u64).wrapping_add(15360), 4);
			v344 = (fp as u64).wrapping_add(15360);
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v135 = fla((fp as u64).wrapping_add(15616), 4);
			v347 = (fp as u64).wrapping_add(15616);
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v137 = fla((fp as u64).wrapping_add(16128), 4);
			v352 = (fp as u64).wrapping_add(16128);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v139 = fla((fp as u64).wrapping_add(16384), 4);
			v343 = (fp as u64).wrapping_add(16384);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v141 = fla((fp as u64).wrapping_add(16640), 4);
			v346 = (fp as u64).wrapping_add(16640);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v143 = fla((fp as u64).wrapping_add(16896), 4);
			v349 = (fp as u64).wrapping_add(16896);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v145 = fla((fp as u64).wrapping_add(17152), 4);
			v342 = (fp as u64).wrapping_add(17152);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v147 = fla((fp as u64).wrapping_add(17408), 4);
			v345 = (fp as u64).wrapping_add(17408);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v149 = fla((fp as u64).wrapping_add(17664), 4);
			v348 = (fp as u64).wrapping_add(17664);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v151 = fla((fp as u64).wrapping_add(17920), 4);
			v351 = (fp as u64).wrapping_add(17920);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			if ((a6 != 0u64)) {
				i1758656116fa1823(cx, fp.wrapping_add(20480), v94, a2, v50, a6, a5);
				v163 = splat(4u32 as u32);
				break 'b11;
			} else {
				'b15: {
					v157 = fla((fp as u64).wrapping_add(10240), 64);
					v158 = i68ef48b471706f77(cx, fp.wrapping_add(20480), v94, a0, v157, v119, splat(0u32 as u32), v341, v342, splat64(a2 as u64), false, v343);
					v159 = v158;
					v160 = and_r(v94, v159);
					v161 = any(&v160);
					if v161 {
						v191 = i68ef48b471706f77(cx, fp.wrapping_add(20480), v160, a0, v157, v119, splat(1u32 as u32), v344, v345, splat64(a2 as u64), false, v346);
						v192 = bsl_r(v160, v191, v158);
						v195 = v192;
						break 'b15;
					} else {
						v195 = v158;
						break 'b15;
					}
				}
				'b23: {
					v196 = ceq_r(v158, R([vdupq_n_u32(0); 2]));
					v199 = orr_r(v196, ceq_r(v195, R([vdupq_n_u32(0); 2])));
					v200 = and_r(v94, v199);
					v201 = bic_r(v94, v199);
					v202 = any(&v200);
					if v202 {
						i0d9cc116513b31d0(cx, fp.wrapping_add(20480), v200, a2, v50);
						{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v200, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v200, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v208 = 3u32;
						break 'b23;
					} else {
						v208 = v32;
						break 'b23;
					}
				}
				v209 = any(&v201);
				if v209 {
					'b33: {
						v211 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v212 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
						v213 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v214 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
						v215 = clt_r(v211, v213);
						v216 = ceq_r(v211, v213);
						v220 = orr_r(v215, and_r(v216, lt64(v212, v214)));
						v221 = bic_r(v201, v220);
						v222 = bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32));
						v223 = and_r(v201, v220);
						v224 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
						v225 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
						v226 = bsl_w(v221, v225, v224);
						v227 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v228 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v229 = bsl_r(v221, v228, v227);
						v231 = bsl_r(v201, bsl_r(v221, splat(1u32 as u32), splat(2u32 as u32)), splat(v208 as u32));
						v232 = ceq_r(v70, splat(2u32 as u32));
						v233 = v232;
						v234 = bic_r(v201, v233);
						v235 = any(&v234);
						if v235 {
							v238 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v240 = ia535c5f3056ad31d(cx, fp.wrapping_add(20480), v234, shr64(v238, (16u64 as u32) % 64), v128);
							v242 = bsl_r(v234, ge64(v240, splat64(250u64 as u64)), v232);
							v245 = v242;
							break 'b33;
						} else {
							v245 = v232;
							break 'b33;
						}
					}
					'b36: {
						v246 = v245;
						v247 = and_r(v201, v246);
						v248 = any(&v247);
						if v248 {
							v252 = iab21e51d5809a830(cx, fp.wrapping_add(20480), v247, a0, v157, v119, splat64(a4 as u64), add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), splat64(a2 as u64));
							v253 = bsl_r(v247, v252, v245);
							v256 = v253;
							break 'b36;
						} else {
							v256 = v245;
							break 'b36;
						}
					}
					'b39: {
						v257 = v256;
						v258 = and_r(v201, v257);
						v259 = any(&v258);
						if v259 {
							v261 = i68ef48b471706f77(cx, fp.wrapping_add(20480), v258, a0, v157, v119, splat(2u32 as u32), v347, v348, splat64(a2 as u64), false, v349);
							v262 = bsl_r(v258, v261, v256);
							v265 = v262;
							break 'b39;
						} else {
							v265 = v256;
							break 'b39;
						}
					}
					'b42: {
						v266 = v265;
						v267 = and_r(v201, v266);
						v268 = any(&v267);
						if v268 {
							v270 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v271 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v272 = clt_r(v270, v229);
							v273 = ceq_r(v270, v229);
							v277 = bsl_r(v267, orr_r(v272, and_r(v273, lt64(v271, v226))), v265);
							v280 = v277;
							break 'b42;
						} else {
							v280 = v265;
							break 'b42;
						}
					}
					v281 = v280;
					v282 = and_r(v201, v281);
					v283 = bsl_r(v282, splat(2u32 as u32), v222);
					v284 = bsl_r(v282, splat(5u32 as u32), v231);
					v285 = i68ef48b471706f77(cx, fp.wrapping_add(20480), v201, a0, v157, v119, v283, v350, v351, splat64(a2 as u64), true, v352);
					v163 = v284;
					break 'b11;
				} else {
					v163 = splat(v208 as u32);
					break 'b11;
				}
			}
		}
		v164 = add_r(v50, splat(0u32 as u32));
		v166 = add64(splat64(a2 as u64), cat_w(v164, R([vdupq_n_u32(0); 2])));
		v167 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
		stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v164, 1, v94, shr64(v167, (16u64 as u32) % 64));
		v170 = add_r(v50, splat(8u32 as u32));
		v172 = add64(splat64(a2 as u64), cat_w(v170, R([vdupq_n_u32(0); 2])));
		v173 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
		stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v170, 1, v94, shr64(v173, (16u64 as u32) % 64));
		v176 = add_r(v50, splat(16u32 as u32));
		v178 = add64(splat64(a2 as u64), cat_w(v176, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v176); stj_u32(v94, v163, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v180 = add_r(v50, splat(20u32 as u32));
		v182 = add64(splat64(a2 as u64), cat_w(v180, R([vdupq_n_u32(0); 2])));
		v183 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v180, 1, v94, v183);
		v185 = add_r(v48, splat(44u32 as u32));
		v187 = add64(splat64(a1 as u64), cat_w(v185, R([vdupq_n_u32(0); 2])));
		v188 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v94, v185), 1);
		v189 = add_r(v48, splat(48u32 as u32));
		(v287, v288, v289) = (v94, 0u32, v189);
		'l14: loop {
			'b22: {
				v290 = any(&v287);
				if v290 {
					v306 = add_r(v48, splat(24u32 as u32));
					v309 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v287, v306), 1);
					v311 = clt_r(splat(v288 as u32), v309);
					v312 = and_r(v287, v311);
					v313 = any(&v312);
					if v313 {
						v316 = add_r(v289, splat(8u32 as u32));
						v319 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v312, v316), 1);
						v324 = bsl_r(v312, add_r(v289, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v319)))), v289);
						v325 = bic_r(v312, v93);
						v326 = any(&v325);
						if v326 {
							v329 = v288.wrapping_add(1u32);
							(v287, v288, v289) = (v325, v329, v324);
							continue 'l14;
						} else {
							v292 = v324;
							break 'b22;
						}
					} else {
						v292 = v289;
						break 'b22;
					}
				} else {
					v292 = v289;
					break 'b22;
				}
			}
			'b30: {
				v293 = add_r(v292, splat(12u32 as u32));
				v295 = add64(splat64(a1 as u64), cat_w(v293, R([vdupq_n_u32(0); 2])));
				v296 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v94, v293), 1);
				v297 = and_r(v296, splat(16777216u32 as u32));
				v298 = add_r(v50, splat(24u32 as u32));
				v299 = add_r(v50, splat(1704u32 as u32));
				v300 = i09c9e88631e24cf0(cx, fp.wrapping_add(20480), v94, a0, splat64(a1 as u64), v62, v66, v48, splat64(a2 as u64), v298, v299, true);
				v302 = cne_r(v300, splat(0u32 as u32));
				v303 = and_r(v94, v302);
				v304 = any(&v303);
				if v304 {
					v332 = i09c9e88631e24cf0(cx, fp.wrapping_add(20480), v303, a0, splat64(a1 as u64), v62, v66, v48, splat64(a2 as u64), v298, v299, false);
					{ let i = words2(v176); stj_u32(v303, splat(3u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			{ let i = words2(v185); stj_u32(v94, v188, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v337 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v94, v293), 1);
			{ let i = words2(v293); stj_u32(v94, orr_r(v337, v297), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i864756f2cc58f1dc(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v10: R<2>;
	let mut v41: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<4>;
	let mut v71: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: bool;
	let mut v143: u32;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v155: u32;
	let mut v149: bool;
	let mut v151: R<2>;
	let mut v161: u32;
	let mut v163: u32;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v235: R<4>;
	let mut v238: R<4>;
	let mut v236: bool;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v166: u32;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v460: u64;
	let mut v461: u64;
	let mut v167: u32;
	let mut v172: u64;
	let mut v173: u32;
	let mut v179: u32;
	let mut v180: bool;
	let mut v244: R<2>;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v318: R<4>;
	let mut v199: u32;
	let mut v272: u32;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v283: u32;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v452: u32;
	let mut v210: u32;
	let mut v284: bool;
	let mut v308: u32;
	let mut v338: u32;
	let mut v339: u64;
	let mut v340: u32;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v223: u32;
	let mut v290: R<2>;
	let mut v288: R<2>;
	let mut v348: u32;
	let mut v349: R<2>;
	let mut v350: R<4>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v296: R<2>;
	let mut v302: R<2>;
	let mut v300: R<2>;
	let mut v365: R<2>;
	let mut v366: R<4>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v354: u32;
	let mut v355: R<2>;
	let mut v356: R<4>;
	let mut v357: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v444: u32;
	let mut v373: u32;
	let mut v379: u32;
	let mut v380: bool;
	let mut v381: bool;
	let mut v384: R<2>;
	let mut v385: R<4>;
	let mut v391: R<2>;
	let mut v389: R<2>;
	let mut v392: bool;
	let mut v436: u32;
	let mut v395: R<2>;
	let mut v400: R<2>;
	let mut v398: i32;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v434: R<4>;
	v10 = k;
	v41 = R([vdupq_n_u32(0); 2]);
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(41472);
	ifda0216f638d56dc(cx, fp.wrapping_add(24576), v10, v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(7936), 176);
	v71 = (l64(v70)[first(&v10) & 7] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = ic2c17aa8155b9af3(cx, fp.wrapping_add(24576), v10, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = ib9bd12cf59c960a7(cx, fp.wrapping_add(24576), v10, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v64) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v107 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v112 = (((v91.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v107, splat(v112 as u32));
			v115 = and_r(v10, v114);
			v116 = bic_r(v10, v115);
			v117 = any(&v116);
			if v117 {
				v120 = cne_r(v107, splat(0u32 as u32));
				v121 = and_r(v116, v120);
				v122 = orr_r(v115, v121);
				v123 = bic_r(v116, v122);
				v124 = any(&v123);
				if v124 {
					'b16: {
						v128 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v129 = if4efe24dd03617c6(cx, fp.wrapping_add(24576), v123, v66, v128);
						v131 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v132 = if4efe24dd03617c6(cx, fp.wrapping_add(24576), v123, v66, v131);
						v134 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v136 = (((v84.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v138 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v139 = (v136 == 4u32);
						if v139 {
							'b17: {
								v143 = (((v132.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v143 == 0u32)) {
									break 'b17;
								} else {
									v155 = (((v132.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
									if ((v155 != 0u32)) {
										break 'b17;
									} else {
										if v124 {
											v161 = (((v132.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
											v163 = (((v132.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
											if v124 {
												if ((0u32 < v138)) {
													v166 = 0u32;
													'l36: loop {
														'b67: {
															'b47: {
																v167 = 8u32.wrapping_mul(v166);
																v172 = v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v167.wrapping_add(5u32))) as u64)));
																v173 = (((v172 as u64)) as *const u32).read_unaligned();
																v179 = (((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v167.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v180 = (v179 != 0u32);
																if ((v161 == 1u32)) {
																	if ((v173 == 1u32)) {
																		v199 = (((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v167.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v199 == v163)) {
																			'b75: {
																				if ((!v180)) {
																					v210 = 5u32;
																					break 'b75;
																				} else {
																					if ((4294967295u32.wrapping_sub(v179) <= v163)) {
																						v210 = 2u32;
																						break 'b75;
																					} else {
																						v210 = 7u32;
																						break 'b75;
																					}
																				}
																			}
																			(((v172 as u64)) as *mut u32).write_unaligned(v210);
																			break 'b67;
																		} else {
																			break 'b47;
																		}
																	} else {
																		break 'b47;
																	}
																} else {
																	break 'b47;
																}
															}
															if ((v161 == 2u32)) {
																if ((v173 == 3u32)) {
																	if v180 {
																		(((v172 as u64)) as *mut u32).write_unaligned(6u32);
																		break 'b67;
																	} else {
																		break 'b67;
																	}
																} else {
																	break 'b67;
																}
															} else {
																break 'b67;
															}
														}
														if v124 {
															v223 = v166.wrapping_add(1u32);
															if v124 {
																if ((v223 < v138)) {
																	v166 = v223;
																	continue 'l36;
																} else {
																	(v147, v148) = (v123, v122);
																	break 'b16;
																}
															} else {
																(v147, v148) = (v123, v122);
																break 'b16;
															}
														} else {
															(v147, v148) = (v123, v122);
															break 'b16;
														}
													}
												} else {
													(v147, v148) = (v123, v122);
													break 'b16;
												}
											} else {
												(v147, v148) = (v123, v122);
												break 'b16;
											}
										} else {
											(v147, v148) = (v123, v122);
											break 'b16;
										}
									}
								}
							}
							v151 = orr_r(v122, v123);
							(v147, v148) = (v41, v151);
							break 'b16;
						} else {
							(v147, v148) = (v123, v122);
							break 'b16;
						}
					}
					v149 = any(&v147);
					if v149 {
						'b29: {
							if v149 {
								(v233, v234, v235) = (v147, 0u32, splat64(0u64 as u64));
								'l28: loop {
									'b39: {
										v236 = any(&v233);
										if v236 {
											if ((0u32 < v138)) {
												(v244, v245, v246, v247) = (v233, 0u32, splat(0u32 as u32), splat(0u32 as u32));
												'l42: loop {
													'b59: {
														v248 = id11dde163a58ebec(cx, fp.wrapping_add(24576), v244, splat64(v129 as u64), v132, splat(v245 as u32), v134, v136);
														v250 = cne_r(v248, splat(v234 as u32));
														v251 = and_r(v244, v250);
														v252 = bic_r(v244, v251);
														v253 = bic_r(v252, v148);
														v254 = any(&v253);
														if v254 {
															'b68: {
																v272 = (((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v245).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																if ((v272 != 6u32)) {
																	v283 = 1u32;
																	break 'b68;
																} else {
																	v283 = 0u32;
																	break 'b68;
																}
															}
															'b92: {
																v284 = (v272 == 6u32);
																if v284 {
																	v290 = splat(if v284 { u32::MAX } else { 0 });
																	break 'b92;
																} else {
																	v288 = bsl_r(v253, splat(if ((v272 == 7u32)) { u32::MAX } else { 0 }), splat(if v284 { u32::MAX } else { 0 }));
																	v290 = v288;
																	break 'b92;
																}
															}
															'b102: {
																v291 = v290;
																v292 = bic_r(v253, v291);
																v296 = bsl_r(v253, add_r(v246, add_r(splat(v283 as u32), bsl_r(v292, splat(0u32 as u32), splat(1u32 as u32)))), v246);
																if v284 {
																	v302 = splat(if v284 { u32::MAX } else { 0 });
																	break 'b102;
																} else {
																	v300 = bsl_r(v253, splat(if ((v272 == 7u32)) { u32::MAX } else { 0 }), splat(if v284 { u32::MAX } else { 0 }));
																	v302 = v300;
																	break 'b102;
																}
															}
															v303 = v302;
															v304 = and_r(v253, v303);
															v306 = bsl_r(v304, add_r(v247, splat(1u32 as u32)), v247);
															(v276, v277) = (v296, v306);
															break 'b59;
														} else {
															(v276, v277) = (v246, v247);
															break 'b59;
														}
													}
													v278 = bic_r(v244, v148);
													v279 = any(&v278);
													if v279 {
														v308 = v245.wrapping_add(1u32);
														if v279 {
															if ((v308 < v138)) {
																(v244, v245, v246, v247) = (v278, v308, v276, v277);
																continue 'l42;
															} else {
																(v256, v257) = (v277, v276);
																break 'b39;
															}
														} else {
															(v256, v257) = (v277, v276);
															break 'b39;
														}
													} else {
														(v256, v257) = (v277, v276);
														break 'b39;
													}
												}
											} else {
												(v256, v257) = (splat(0u32 as u32), splat(0u32 as u32));
												break 'b39;
											}
										} else {
											(v256, v257) = (splat(0u32 as u32), splat(0u32 as u32));
											break 'b39;
										}
									}
									'b52: {
										v258 = bic_r(v233, v148);
										v259 = any(&v258);
										if v259 {
											'b60: {
												if v139 {
													(((v132.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v234)) as u64))) as u64)) as *mut u32).write_unaligned((words2(v256)[last(&v258)] as u32));
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v328 = ceq_r(v257, splat(0u32 as u32));
											v329 = and_r(v258, v328);
											v330 = bic_r(v258, v329);
											v331 = bic_r(v330, v148);
											v332 = any(&v331);
											if v332 {
												v338 = (((v81.wrapping_add((((2u32.wrapping_add(v234) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v339 = if4efe24dd03617c6(cx, fp.wrapping_add(24576), v331, v66, v338);
												v340 = (words2(v257)[first(&v331) & 7] as u32);
												v341 = ie57f21b3ffe1b089(cx, fp.wrapping_add(24576), v331, v339, v340);
												v343 = ceq_r(v341, splat(4294967295u32 as u32));
												v344 = bic_r(v331, v343);
												v345 = bsl_r(v344, v341, splat(268435455u32 as u32));
												if v332 {
													(v348, v349, v350) = (0u32, v345, v235);
													'l95: loop {
														'b105: {
															if v332 {
																if ((0u32 < v138)) {
																	(v354, v355, v356) = (0u32, v349, v350);
																	'l106: loop {
																		'b115: {
																			v357 = id11dde163a58ebec(cx, fp.wrapping_add(24576), v331, splat64(v129 as u64), v132, splat(v354 as u32), v134, v136);
																			v359 = cne_r(v357, splat(v234 as u32));
																			v360 = and_r(v331, v359);
																			v361 = bic_r(v331, v360);
																			v362 = bic_r(v361, v148);
																			v363 = any(&v362);
																			if v363 {
																				'b118: {
																					v373 = 8u32.wrapping_mul(v354);
																					v379 = (((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v373.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																					v380 = (v379 != 6u32);
																					v381 = (v379 == 6u32);
																					if v381 {
																						v391 = splat(if v381 { u32::MAX } else { 0 });
																						break 'b118;
																					} else {
																						v389 = bsl_r(v362, splat(if ((v379 == 7u32)) { u32::MAX } else { 0 }), splat(if v381 { u32::MAX } else { 0 }));
																						v391 = v389;
																						break 'b118;
																					}
																				}
																				'b125: {
																					v392 = (v348 != 0u32);
																					if v392 {
																						v395 = and_r(ceq_r(v391, R([vdupq_n_u32(0); 2])), splat(1));
																						v400 = v395;
																						break 'b125;
																					} else {
																						v398 = (((!v380)) as i32);
																						v400 = splat(v398 as u32);
																						break 'b125;
																					}
																				}
																				v402 = cne_r(v400, R([vdupq_n_u32(0); 2]));
																				v403 = and_r(v362, v402);
																				v404 = orr_r(v360, v403);
																				v405 = bic_r(v362, v404);
																				v406 = bic_r(v405, v148);
																				v407 = any(&v406);
																				if v407 {
																					'b135: {
																						'b134: {
																							if v392 {
																								if v380 {
																									(((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v373.wrapping_add(6u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v355)[last(&v406)] as u32));
																									break 'b135;
																								} else {
																									break 'b134;
																								}
																							} else {
																								break 'b134;
																							}
																						}
																						(((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v373.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v355)[last(&v406)] as u32));
																						break 'b135;
																					}
																					v429 = cne_r(v355, splat(268435455u32 as u32));
																					v430 = and_r(v406, v429);
																					v432 = bsl_r(v430, add_r(v355, splat(1u32 as u32)), v355);
																					v434 = bsl_w(v430, add64(v356, splat64(1u64 as u64)), v356);
																					(v384, v385) = (v432, v434);
																					break 'b115;
																				} else {
																					(v384, v385) = (v355, v356);
																					break 'b115;
																				}
																			} else {
																				(v384, v385) = (v355, v356);
																				break 'b115;
																			}
																		}
																		if v332 {
																			v436 = v354.wrapping_add(1u32);
																			if v332 {
																				if ((v436 < v138)) {
																					(v354, v355, v356) = (v436, v384, v385);
																					continue 'l106;
																				} else {
																					(v365, v366) = (v384, v385);
																					break 'b105;
																				}
																			} else {
																				(v365, v366) = (v384, v385);
																				break 'b105;
																			}
																		} else {
																			(v365, v366) = (v384, v385);
																			break 'b105;
																		}
																	}
																} else {
																	(v365, v366) = (v349, v350);
																	break 'b105;
																}
															} else {
																(v365, v366) = (v349, v350);
																break 'b105;
															}
														}
														if v332 {
															v444 = v348.wrapping_add(1u32);
															if v332 {
																if ((v444 < 2u32)) {
																	(v348, v349, v350) = (v444, v365, v366);
																	continue 'l95;
																} else {
																	v318 = v366;
																	break 'b52;
																}
															} else {
																v318 = v366;
																break 'b52;
															}
														} else {
															v318 = v366;
															break 'b52;
														}
													}
												} else {
													v318 = v235;
													break 'b52;
												}
											} else {
												v318 = v235;
												break 'b52;
											}
										} else {
											v318 = v235;
											break 'b52;
										}
									}
									if v259 {
										v452 = v234.wrapping_add(1u32);
										if v259 {
											if ((v452 < 8u32)) {
												(v233, v234, v235) = (v258, v452, v318);
												continue 'l28;
											} else {
												v238 = v318;
												break 'b29;
											}
										} else {
											v238 = v318;
											break 'b29;
										}
									} else {
										v238 = v318;
										break 'b29;
									}
								}
							} else {
								v238 = splat64(0u64 as u64);
								break 'b29;
							}
						}
						v239 = bic_r(v147, v148);
						v240 = any(&v239);
						if v240 {
							v460 = v132.wrapping_add(344u64);
							v461 = (((v460 as u64)) as *const u64).read_unaligned();
							(((v460 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v461 as u64), v238))[last(&v239)] as u64));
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
			} else {
				return ;
			}
		}
	}
}

/// `rl_cell`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i86582198eb80b22b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v18: u32;
	let mut v21: R<4>;
	let mut v24: R<4>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: bool;
	let mut v51: u32;
	let mut v42: u32;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	'b3: {
		v1 = k;
		v18 = i920ed6b2c97e4ebe(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		if ((v18 != 4294967295u32)) {
			v21 = ic9267bfde89efe94(cx, fp.wrapping_add(9216), v1, a0, a3, a4, v18);
			v24 = v21;
			break 'b3;
		} else {
			v26 = 0u32;
			'l4: loop {
				'b9: {
					v27 = fla((fp as u64).wrapping_add(7168), 32);
					v29 = ((v26 as u64)).wrapping_mul(8u64);
					v30 = add64(v27, splat64(v29 as u64));
					v32 = ic9267bfde89efe94(cx, fp.wrapping_add(9216), v1, a0, a3, a4, 11u32.wrapping_add(v26));
					stj_u64(v1, v32, |j| (((fp as u64).wrapping_add(7168).wrapping_add((v29 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
					v34 = any(&v1);
					if v34 {
						v51 = v26.wrapping_add(1u32);
						if v34 {
							if ((v51 < 4u32)) {
								v26 = v51;
								continue 'l4;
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
				v42 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v43 = fla((fp as u64).wrapping_add(8192), 12);
				v44 = i7ced2e15433f43ef(cx, fp.wrapping_add(9216), v1, splat64(a0 as u64), splat(v42 as u32), v27, v43);
				v46 = ceq_r(v44, R([vdupq_n_u32(0); 2]));
				v47 = and_r(v1, v46);
				v48 = bic_r(v1, v47);
				v49 = any(&v48);
				if v49 {
					v59 = ld_u32(((fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
					v60 = i84933b8803f657d7(cx, fp.wrapping_add(9216), v48, a0, v59);
					v61 = fla((fp as u64).wrapping_add(8196), 12);
					v62 = ld_u32(((fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
					v66 = lda_u32_o(add64(v60, cat_w(add_r(v62, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v48);
					v68 = bsl_w(v48, cat_w(v66, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
					v24 = v68;
					break 'b3;
				} else {
					v24 = splat64((0i64 as i64) as u64);
					break 'b3;
				}
			}
		}
	}
	return v24;
}

