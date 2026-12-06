//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `own_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i984085903ae06559(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) {
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v20: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v30: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: bool;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	v3 = k;
	v18 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v24 = a1.wrapping_add(((((623u32 & ((!63u32)))) as u64)));
	v26 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	v27 = (v26 as u32);
	v28 = (fp as u64).wrapping_add(15104);
	i758f36ddf6f7b765(cx, fp.wrapping_add(25600), v3, a1, v18);
	v30 = (fp as u64).wrapping_add(28672);
	core::ptr::copy((v30 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
	v33 = (((v28.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	v35 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v36 = (v35 != 0u32);
	v37 = (fp as u64).wrapping_add(7168);
	v38 = v37.wrapping_add(32u64);
	core::ptr::copy((a0 as u64) as *const u8, (v38 as u64) as *mut u8, 216);
	v40 = (fp as u64).wrapping_add(17408);
	v41 = v40.wrapping_add(32u64);
	core::ptr::copy((a0 as u64) as *const u8, (v41 as u64) as *mut u8, 216);
	(((v40.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v40.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v24);
	(((v40.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v27);
	(((v40.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v33);
	(((v40.wrapping_add(24u64) as u64)) as *mut u8).write_unaligned((v36 as u8));
	return ;
}

/// `clif_f16_first_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i98774bf1ab97ba13(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v13: u32;
	'b3: {
		v0 = k;
		v7 = if586aaff062e0686(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
		if ((v7 > 1u32)) {
			v10 = a3.wrapping_add(1u32);
			v13 = v10;
			break 'b3;
		} else {
			v13 = 4294967295u32;
			break 'b3;
		}
	}
	return v13;
}

/// `delta_runs_shape_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i98a7ebda611b083b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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

/// `kill_place_pass`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i98b5d830776c6890(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: R<4>, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v39: R<4>;
	let mut v40: u64;
	let mut v42: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v39 = fla((fp as u64).wrapping_add(0), 4);
	v40 = (fp as u64).wrapping_add(0);
	v42 = add64(v39, splat64(a0.wrapping_sub(v40) as u64));
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i0ccfeb07139e7510(cx, fp.wrapping_add(3584), v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32_o(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32_o(v31, v0, v36);
	return ;
}

/// `wv_ends_here`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i98eca9f46ace50e7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a2), splat(0u32 as u32))));
	v19 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
	v20 = ic9ddc5ce83cd30f5(cx, fp.wrapping_add(1536), v1, a0, v19, splat(a3 as u32));
	v23 = lda_u32_o(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 2]))), v1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `tr_key_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i991571680311970c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u32, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v9: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v34: u32;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v41: R<2>;
	let mut v43: u32;
	let mut v63: u32;
	let mut v45: u32;
	'b4: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		if ((0u32.wrapping_add(a2) < a3)) {
			(v14, v15, v16, v17) = (0u32, a1, v6, v9);
			'l3: loop {
				'b9: {
					if ((((a0.wrapping_shr(8u32.wrapping_add(v14) as u32) & 1u32)) == 0u32)) {
						(v32, v33, v34) = (v16, v15, v17);
						break 'b9;
					} else {
						if ((v15 == 0u32)) {
							v41 = orr_r(v16, v0);
							(v32, v33, v34) = (v41, v15, v14);
							break 'b9;
						} else {
							v43 = v15.wrapping_sub(1u32);
							(v32, v33, v34) = (v16, v43, v17);
							break 'b9;
						}
					}
				}
				v35 = bic_r(v0, v32);
				v36 = any(&v35);
				if v36 {
					v45 = v14.wrapping_add(1u32);
					if v36 {
						if ((v45.wrapping_add(a2) < a3)) {
							(v14, v15, v16, v17) = (v45, v33, v32, v34);
							continue 'l3;
						} else {
							(v23, v24, v25) = (v32, v33, v34);
							break 'b4;
						}
					} else {
						(v23, v24, v25) = (v32, v33, v34);
						break 'b4;
					}
				} else {
					(v23, v24, v25) = (v32, v33, v34);
					break 'b4;
				}
			}
		} else {
			(v23, v24, v25) = (v6, a1, v9);
			break 'b4;
		}
	}
	'b14: {
		v26 = bic_r(v0, v23);
		v27 = (a0 & 255u32);
		if ((v27 != 0u32)) {
			if ((v24 == 0u32)) {
				v63 = if any(&v26) { v27.wrapping_sub(1u32) } else { v25 };
				(v57, v58) = (v6, v63);
				break 'b14;
			} else {
				(v57, v58) = (v26, v25);
				break 'b14;
			}
		} else {
			(v57, v58) = (v26, v25);
			break 'b14;
		}
	}
	return (if any(&v57) { a3.wrapping_sub(1u32) } else { v58 });
}

/// `merge_xpasses_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i992e3c2af3b4a748(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v49: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v77: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14336);
		id1fcb8c70fb8b08e(cx, fp.wrapping_add(39936), v3, a0, a1, a2, false);
		v15 = (fp as u64).wrapping_add(59904);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v15 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = if4efe24dd03617c6(cx, fp.wrapping_add(39936), v3, a0, v22);
		v24 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(39936), v3, v23, v19);
		v26 = (fp as u64).wrapping_add(43008);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v26 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v30 = (((v24.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = if4efe24dd03617c6(cx, fp.wrapping_add(39936), v3, a0, v31);
		v33 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v49 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (((v30.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v46 < v44)) {
					v53 = v44;
					break 'b6;
				} else {
					v53 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v54 = (fp as u64).wrapping_add(25600);
				ifb929bde3b3be0aa(cx, fp.wrapping_add(39936), v3, v12);
				v56 = (fp as u64).wrapping_add(55808);
				core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54 as u64)) as *const u32).read_unaligned();
				v59 = (fp as u64).wrapping_add(32512);
				ifb929bde3b3be0aa(cx, fp.wrapping_add(39936), v3, v12);
				core::ptr::copy((v56 as u64) as *const u8, (v59 as u64) as *mut u8, 216);
				v63 = (((v59.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v64 = v58.wrapping_add(v63);
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v66 = (((v33 as u64)) as *const u64).read_unaligned();
				v68 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v69 = v64.wrapping_mul(v68);
				v71 = (((v30.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((v71 < v69)) {
					v76 = v69;
					break 'b9;
				} else {
					v76 = 0u32;
					break 'b9;
				}
			}
			v77 = v53.wrapping_add(v76);
			v49 = v77;
			break 'b3;
		}
	}
	return v49;
}

/// `plan_lines_fold`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i995bb873dcd21e75(cx: Cx) {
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
	ie7eea494439e5f89(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `probe_bound`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i997023c545b4ba43(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v11: R<2>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v40: u64;
	let mut v41: bool;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v77: u64;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v85: R<4>;
	let mut v89: R<4>;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v149: R<4>;
	let mut v157: R<4>;
	let mut v160: R<4>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v238: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v172: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v197: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v199: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v263: R<4>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v200: R<2>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v288: bool;
	let mut v235: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v310: R<4>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v326: R<2>;
	let mut v339: bool;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v387: R<4>;
	let mut v389: R<4>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<4>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v399: R<2>;
	let mut v400: u32;
	let mut v401: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v362: bool;
	let mut v402: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v406: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v404: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v414: R<4>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v428: u32;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: bool;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v432: R<2>;
	let mut v495: R<4>;
	let mut v499: R<4>;
	let mut v501: R<4>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v508: R<2>;
	let mut v447: R<4>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v454: R<4>;
	let mut v456: u64;
	let mut v461: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v518: R<4>;
	let mut v519: R<4>;
	let mut v520: R<4>;
	let mut v521: u64;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<4>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v543: R<2>;
	let mut v544: u32;
	let mut v545: R<2>;
	let mut v464: u32;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v474: R<2>;
	let mut v529: R<4>;
	let mut v533: R<4>;
	let mut v546: bool;
	let mut v537: R<4>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v541: R<2>;
	let mut v556: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: bool;
	let mut v548: R<2>;
	let mut v476: u32;
	let mut v564: R<4>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v574: R<2>;
	let mut v577: R<2>;
	let mut v578: u32;
	let mut v579: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v554: R<2>;
	let mut v580: bool;
	let mut v589: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: bool;
	let mut v582: R<2>;
	let mut v597: R<4>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v604: R<4>;
	let mut v606: u64;
	let mut v611: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: bool;
	let mut v614: u32;
	let mut v621: R<2>;
	let mut v622: u32;
	let mut v623: R<4>;
	let mut v619: R<2>;
	let mut v624: bool;
	let mut v631: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: bool;
	let mut v626: R<4>;
	let mut v647: u32;
	let mut v638: R<4>;
	let mut v640: R<4>;
	let mut v641: R<4>;
	let mut v627: R<4>;
	let mut v629: R<2>;
	let mut v644: u32;
	'b4: {
		v11 = k;
		v32 = 0u32;
		v33 = 0u64;
		v40 = 0u64;
		v41 = false;
		v42 = (l64(a0)[first(&v11) & 7] as u64);
		v44 = eq64(a0, splat64(v42 as u64));
		v45 = bic_r(v11, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u32(add64(a0, splat64(308u64 as u64)), v11);
			(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v11, v49, splat64(v40 as u64), splat64(v40 as u64), splat64(v40 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v41 { u32::MAX } else { 0 }), splat(0u32 as u32));
			'l3: loop {
				v67 = any(&v55);
				if v67 {
					v70 = cne_r(v56, splat(4294967295u32 as u32));
					v71 = and_r(v55, v70);
					v72 = any(&v71);
					if v72 {
						'b11: {
							v75 = fla((fp as u64).wrapping_add(768), 80);
							v76 = fla((fp as u64).wrapping_add(3328), 80);
							v77 = (l64(a0)[first(&v71) & 7] as u64);
							v79 = eq64(a0, splat64(v77 as u64));
							v80 = bic_r(v71, v79);
							v81 = any(&v80);
							if v81 {
								i57589ced2cde0dff(cx, fp.wrapping_add(9728), v71, a0, v56);
								v85 = fla((fp as u64).wrapping_add(18432), 80);
								cpyb((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(18432), &v71, 80);
								break 'b11;
							} else {
								ie57d6f7279e52dbe(cx, fp.wrapping_add(9728), v71, v77, v56);
								v89 = fla((fp as u64).wrapping_add(18432), 80);
								cpyb((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(18432), &v71, 80);
								break 'b11;
							}
						}
						cpyb((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(3328), &v71, 80);
						v94 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v96 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(24u64)) as *const u8, iota(0), 80);
						v98 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(32u64)) as *const u8, iota(0), 80);
						v100 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(40u64)) as *const u8, iota(0), 80);
						v102 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(44u64)) as *const u8, iota(0), 80);
						v104 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v106 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v108 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(56u64)) as *const u8, iota(0), 80);
						v110 = cne_r(ld_u8(((fp as u64).wrapping_add(3328).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
						v111 = bsl_w(v71, v94, v57);
						v112 = bsl_w(v71, v96, v58);
						v113 = bsl_w(v71, v98, v59);
						v114 = bsl_r(v71, v100, v60);
						v115 = bsl_r(v71, v102, v61);
						v116 = bsl_r(v71, v104, v62);
						v117 = bsl_r(v71, v106, v63);
						v118 = bsl_r(v71, v108, v64);
						v119 = bsl_r(v71, v110, v65);
						v120 = sub_r(v116, v115);
						cpy(l64(add64(a0, splat64(184u64 as u64))), at((fp as u64).wrapping_add(3328), iota(0), 80), &v71, 80);
						v124 = ceq_r(v120, splat(0u32 as u32));
						v125 = and_r(v71, v124);
						v126 = bic_r(v71, v125);
						v127 = any(&v126);
						if v127 {
							'b18: {
								v129 = v119;
								v130 = and_r(v126, v129);
								v131 = any(&v130);
								if v131 {
									'b19: {
										v134 = add64(a0, splat64(304u64 as u64));
										v135 = lda_u32(v134, v130);
										v137 = cne_r(v135, splat(0u32 as u32));
										v138 = and_r(v130, v137);
										v139 = bic_r(v130, v137);
										v140 = any(&v138);
										if v140 {
											v149 = lda_u64(add64(a0, splat64(280u64 as u64)), v138);
											v157 = lda_u64(add64(v111, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(shr64(v149, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v138);
											v160 = v157;
											break 'b19;
										} else {
											v160 = splat64(v33 as u64);
											break 'b19;
										}
									}
									v161 = bsl_w(v139, splat64(0u64 as u64), v160);
									v163 = eq64(v161, splat64(0u64 as u64));
									v164 = and_r(v130, v163);
									v166 = bsl_r(v164, add_r(v66, v120), v66);
									v167 = orr_r(v125, v164);
									v168 = bic_r(v130, v167);
									v169 = any(&v168);
									if v169 {
										v172 = lda_u32(add64(v111, splat64(632u64 as u64)), v168);
										v179 = mul64(shr64(add64(add64(v161, mul64(splat64(4u64 as u64), add64(cat_w(v172, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
										v180 = ie8f48420da6e021b(cx, fp.wrapping_add(9728), v168, a0, 0u32);
										v191 = lda_u32(add64(v111, add64(v161, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<2, 4>(shr64(mul64(v180, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v172)), R([vdupq_n_u32(0); 2])))), v168);
										(v194, v195, v196) = (v168, v191, v166);
										'l26: loop {
											'b34: {
												v197 = any(&v194);
												if v197 {
													v203 = cne_r(v195, splat(0u32 as u32));
													v204 = and_r(v194, v203);
													v205 = any(&v204);
													if v205 {
														'b41: {
															v209 = sub_r(add_r(v115, v195), splat(1u32 as u32));
															v210 = lda_u32(v134, v204);
															v211 = i099f947399f4afad(cx, fp.wrapping_add(9728), v204, a0, v75, v209, v210);
															v212 = ceq_r(v211, splat((0i64 as i32) as u32));
															v213 = v212;
															v214 = and_r(v204, v213);
															v215 = any(&v214);
															if v215 {
																v218 = iae39070816e2ffa3(cx, fp.wrapping_add(9728), v214, a0, v75, v209);
																v220 = bsl_r(v214, ceq_r(v218, R([vdupq_n_u32(0); 2])), v212);
																v223 = v220;
																break 'b41;
															} else {
																v223 = v212;
																break 'b41;
															}
														}
														v224 = v223;
														v225 = and_r(v204, v224);
														v227 = bsl_r(v225, add_r(v196, splat(1u32 as u32)), v196);
														if v205 {
															v235 = lda_u32(add64(v111, add64(v179, cat_w(mul_r(splat(4u32 as u32), sub_r(v195, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])))), v204);
															(v194, v195, v196) = (v204, v235, v227);
															continue 'l26;
														} else {
															v199 = v227;
															break 'b34;
														}
													} else {
														v199 = v196;
														break 'b34;
													}
												} else {
													v199 = v196;
													break 'b34;
												}
											}
											v200 = orr_r(v167, v168);
											(v143, v144) = (v200, v199);
											break 'b18;
										}
									} else {
										(v143, v144) = (v167, v166);
										break 'b18;
									}
								} else {
									(v143, v144) = (v125, v66);
									break 'b18;
								}
							}
							v145 = bic_r(v126, v143);
							v146 = any(&v145);
							if v146 {
								'b27: {
									v238 = add64(a0, splat64(304u64 as u64));
									v239 = lda_u32(v238, v145);
									v240 = cne_r(v239, splat(0u32 as u32));
									v241 = v240;
									v242 = and_r(v145, v241);
									v243 = any(&v242);
									if v243 {
										v246 = i32dacdd164abb740(cx, fp.wrapping_add(9728), v242, a0, v56);
										v248 = bsl_r(v242, ceq_r(v246, R([vdupq_n_u32(0); 2])), v240);
										v251 = v248;
										break 'b27;
									} else {
										v251 = v240;
										break 'b27;
									}
								}
								v252 = v251;
								v253 = and_r(v145, v252);
								v254 = orr_r(v143, v253);
								v255 = bic_r(v145, v254);
								v256 = any(&v255);
								if v256 {
									v258 = i0f048cb5cfe12df8(cx, fp.wrapping_add(9728), v255, a0, v75);
									v259 = v258;
									v260 = and_r(v255, v259);
									v261 = add64(a0, splat64(332u64 as u64));
									v262 = lda_u32(v261, v260);
									v263 = add64(a0, splat64(328u64 as u64));
									v264 = lda_u32(v263, v260);
									v267 = bsl_r(v260, add_r(v144, sub_r(v262, v264)), v144);
									v268 = orr_r(v254, v260);
									v269 = bic_r(v255, v268);
									v270 = any(&v269);
									if v270 {
										v273 = lda_u32(v238, v269);
										v275 = ceq_r(v273, splat(0u32 as u32));
										v276 = and_r(v269, v275);
										v278 = bsl_r(v276, add_r(v267, v120), v267);
										v279 = orr_r(v268, v276);
										v280 = bic_r(v269, v279);
										v281 = any(&v280);
										if v281 {
											(v286, v287) = (v280, splat(0u32 as u32));
											'l42: loop {
												'b49: {
													v288 = any(&v286);
													if v288 {
														'b50: {
															v296 = lda_u32(v238, v286);
															v297 = clt_r(v287, v296);
															v299 = and_r(v297, clt_r(v287, v118));
															v300 = v299;
															v301 = and_r(v286, v300);
															v302 = any(&v301);
															if v302 {
																v307 = lda_u8(add64(v112, cat_w(v287, R([vdupq_n_u32(0); 2]))), v301);
																v308 = v307;
																v310 = lda_u64(add64(a0, splat64(280u64 as u64)), v301);
																v317 = bsl_r(v301, ceq_r(v308, and_r((lo::<2, 4>(shrv64(v310, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v287), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v299);
																v320 = v317;
																break 'b50;
															} else {
																v320 = v299;
																break 'b50;
															}
														}
														v321 = v320;
														v322 = and_r(v286, v321);
														v323 = any(&v322);
														if v323 {
															v326 = bsl_r(v322, add_r(v287, splat(1u32 as u32)), v287);
															(v286, v287) = (v322, v326);
															continue 'l42;
														} else {
															break 'b49;
														}
													} else {
														break 'b49;
													}
												}
												'b56: {
													v290 = lda_u32(v238, v280);
													v292 = ceq_r(v287, v290);
													v293 = and_r(v280, v292);
													v294 = any(&v293);
													if v294 {
														(v336, v337, v338) = (v293, v115, v116);
														'l55: loop {
															'b63: {
																v339 = any(&v336);
																if v339 {
																	v342 = clt_r(v337, v338);
																	v343 = and_r(v336, v342);
																	v344 = any(&v343);
																	if v344 {
																		v348 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v337, v338).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																		v349 = i099f947399f4afad(cx, fp.wrapping_add(9728), v343, a0, v75, v348, v287);
																		v351 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v349.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
																		v352 = and_r(v343, v351);
																		v353 = bic_r(v343, v351);
																		v355 = bsl_r(v352, add_r(v348, splat(1u32 as u32)), v337);
																		v356 = bsl_r(v353, v348, v338);
																		(v336, v337, v338) = (v343, v355, v356);
																		continue 'l55;
																	} else {
																		(v359, v360, v361) = (v293, v337, v116);
																		break 'b63;
																	}
																} else {
																	(v359, v360, v361) = (v293, v337, v116);
																	break 'b63;
																}
															}
															'l63: loop {
																'b71: {
																	v362 = any(&v359);
																	if v362 {
																		v370 = clt_r(v360, v361);
																		v371 = and_r(v359, v370);
																		v372 = any(&v371);
																		if v372 {
																			v376 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v360, v361).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																			v377 = i099f947399f4afad(cx, fp.wrapping_add(9728), v371, a0, v75, v376, v287);
																			v379 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v377.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
																			v380 = and_r(v371, v379);
																			v381 = bic_r(v371, v379);
																			v383 = bsl_r(v380, add_r(v376, splat(1u32 as u32)), v360);
																			v384 = bsl_r(v381, v376, v361);
																			(v359, v360, v361) = (v371, v383, v384);
																			continue 'l63;
																		} else {
																			break 'b71;
																		}
																	} else {
																		break 'b71;
																	}
																}
																v366 = bsl_r(v293, add_r(v278, sub_r(v360, v337)), v278);
																v367 = orr_r(v279, v293);
																(v331, v332) = (v367, v366);
																break 'b56;
															}
														}
													} else {
														(v331, v332) = (v279, v278);
														break 'b56;
													}
												}
												v333 = bic_r(v280, v331);
												v334 = any(&v333);
												if v334 {
													v387 = fla((fp as u64).wrapping_add(9728), 80);
													cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(768), &v333, 80);
													v389 = fla((fp as u64).wrapping_add(9792), 80);
													v390 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
													v391 = v390;
													v392 = bic_r(v333, v391);
													v393 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
													v395 = lda_u32(add64(v393, splat64(36u64 as u64)), v392);
													v396 = bsl_r(v392, v395, splat(0u32 as u32));
													(v399, v400, v401) = (v333, 0u32, splat(4294967295u32 as u32));
													'l64: loop {
														'b74: {
															v402 = any(&v399);
															if v402 {
																v406 = clt_r(splat(v400 as u32), v396);
																v409 = and_r(v406, ceq_r(v401, splat(4294967295u32 as u32)));
																v410 = and_r(v399, v409);
																v411 = any(&v410);
																if v411 {
																	v414 = ib737ef52a56dbd2f(cx, fp.wrapping_add(9728), v410, v75, v400);
																	v416 = lda_u32(add64(v414, splat64(4u64 as u64)), v410);
																	v417 = ceq_r(v416, splat(2u32 as u32));
																	v418 = v417;
																	v419 = and_r(v410, v418);
																	v421 = lda_u32(add64(v414, splat64(0u64 as u64)), v419);
																	v422 = lda_u32(v238, v419);
																	v424 = and_r(v417, cge_r(v421, v422));
																	(v427, v428, v429) = (v410, 0u32, v424);
																	'l75: loop {
																		'b84: {
																			v430 = any(&v427);
																			if v430 {
																				v439 = lda_u32(v238, v427);
																				v442 = and_r(clt_r(splat(v428 as u32), v439), v429);
																				v443 = and_r(v427, v442);
																				v444 = any(&v443);
																				if v444 {
																					v447 = add64(v414, splat64(8u64 as u64));
																					v451 = lda_u16(add64(v447, splat64(((2u32.wrapping_mul(v428) as u64)) as u64)), v443);
																					v452 = v451;
																					v454 = lda_u64(add64(a0, splat64(280u64 as u64)), v443);
																					v456 = (4u32.wrapping_mul(v428) as u64);
																					v461 = bsl_r(v443, ceq_r(v452, and_r((lo::<2, 4>(shr64(v454, (v456 as u32) % 64))), splat(15u32 as u32))), v429);
																					if v444 {
																						v464 = v428.wrapping_add(1u32);
																						(v427, v428, v429) = (v443, v464, v461);
																						continue 'l75;
																					} else {
																						v432 = v461;
																						break 'b84;
																					}
																				} else {
																					v432 = v429;
																					break 'b84;
																				}
																			} else {
																				v432 = v429;
																				break 'b84;
																			}
																		}
																		'b95: {
																			v434 = ceq_r(v432, R([vdupq_n_u32(0); 2]));
																			v435 = and_r(v410, v434);
																			v436 = bic_r(v410, v435);
																			v437 = any(&v436);
																			if v437 {
																				i465197ba5bad24f8(cx, fp.wrapping_add(9728), v436, a0, v414);
																				v468 = lda_u32(v261, v436);
																				v469 = lda_u32(v263, v436);
																				v471 = bsl_r(v436, sub_r(v468, v469), v401);
																				v474 = v471;
																				break 'b95;
																			} else {
																				v474 = v401;
																				break 'b95;
																			}
																		}
																		if v411 {
																			v476 = v400.wrapping_add(1u32);
																			(v399, v400, v401) = (v410, v476, v474);
																			continue 'l64;
																		} else {
																			v404 = v474;
																			break 'b74;
																		}
																	}
																} else {
																	v404 = v401;
																	break 'b74;
																}
															} else {
																v404 = v401;
																break 'b74;
															}
														}
														if v334 {
															'b87: {
																v479 = ceq_r(v404, splat(4294967295u32 as u32));
																v480 = v479;
																v481 = and_r(v333, v480);
																v482 = lda_u32(v238, v481);
																v484 = and_r(v479, ceq_r(v482, splat(1u32 as u32)));
																v486 = and_r(v484, ne64(v113, splat64(0u64 as u64)));
																v489 = and_r(v486, cne_r(v114, splat(2u32 as u32)));
																v490 = and_r(v333, v489);
																v491 = any(&v490);
																if v491 {
																	v495 = lda_u64(add64(a0, splat64(280u64 as u64)), v490);
																	v499 = i9d4f360786739392(cx, fp.wrapping_add(9728), v490, v113, and_r((lo::<2, 4>(shr64(v495, (0u64 as u32) % 64))), splat(15u32 as u32)));
																	v501 = v499;
																	v503 = ne64(v501, splat64(0u64 as u64));
																	v504 = and_r(v490, v503);
																	v505 = any(&v504);
																	if v505 {
																		'b96: {
																			v518 = fla((fp as u64).wrapping_add(8192), 4);
																			v519 = ie8f48420da6e021b(cx, fp.wrapping_add(9728), v504, a0, 0u32);
																			v520 = fla((fp as u64).wrapping_add(8448), 4);
																			v521 = (l64(v501)[first(&v504) & 7] as u64);
																			v523 = eq64(v501, splat64(v521 as u64));
																			v524 = bic_r(v504, v523);
																			v525 = any(&v524);
																			if v525 {
																				i34a558b0f83fe243(cx, fp.wrapping_add(9728), v504, v501, v519);
																				v529 = fla((fp as u64).wrapping_add(11264), 4);
																				cpyw((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(11264), &v504, 8);
																				break 'b96;
																			} else {
																				i102dbee8d46345dd(cx, fp.wrapping_add(9728), v504, v521, v519);
																				v533 = fla((fp as u64).wrapping_add(11264), 4);
																				cpyw((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(11264), &v504, 8);
																				break 'b96;
																			}
																		}
																		cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(8448), &v504, 8);
																		v537 = fla((fp as u64).wrapping_add(8320), 4);
																		v538 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																		v539 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																		v541 = bsl_r(v504, sub_r(v538, v539), v404);
																		v508 = v541;
																		break 'b87;
																	} else {
																		v508 = v404;
																		break 'b87;
																	}
																} else {
																	v508 = v404;
																	break 'b87;
																}
															}
															cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(768), &v333, 80);
															v510 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
															v511 = v510;
															v512 = bic_r(v333, v511);
															v513 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
															v515 = lda_u32(add64(v513, splat64(36u64 as u64)), v512);
															v516 = bsl_r(v512, v515, splat(0u32 as u32));
															(v543, v544, v545) = (v333, 0u32, v508);
															'l94: loop {
																'b103: {
																	v546 = any(&v543);
																	if v546 {
																		v556 = clt_r(splat(v544 as u32), v516);
																		v559 = and_r(v556, ceq_r(v545, splat(4294967295u32 as u32)));
																		v560 = and_r(v543, v559);
																		v561 = any(&v560);
																		if v561 {
																			v564 = ib737ef52a56dbd2f(cx, fp.wrapping_add(9728), v560, v75, v544);
																			v566 = lda_u32(add64(v564, splat64(4u64 as u64)), v560);
																			v567 = ceq_r(v566, splat(0u32 as u32));
																			v568 = v567;
																			v569 = and_r(v560, v568);
																			v571 = lda_u32(add64(v564, splat64(0u64 as u64)), v569);
																			v572 = lda_u32(v238, v569);
																			v574 = and_r(v567, ceq_r(v571, v572));
																			(v577, v578, v579) = (v560, 0u32, v574);
																			'l104: loop {
																				'b109: {
																					v580 = any(&v577);
																					if v580 {
																						v589 = lda_u32(v238, v577);
																						v592 = and_r(clt_r(splat(v578 as u32), v589), v579);
																						v593 = and_r(v577, v592);
																						v594 = any(&v593);
																						if v594 {
																							v597 = add64(v564, splat64(8u64 as u64));
																							v601 = lda_u16(add64(v597, splat64(((2u32.wrapping_mul(v578) as u64)) as u64)), v593);
																							v602 = v601;
																							v604 = lda_u64(add64(a0, splat64(280u64 as u64)), v593);
																							v606 = (4u32.wrapping_mul(v578) as u64);
																							v611 = bsl_r(v593, ceq_r(v602, and_r((lo::<2, 4>(shr64(v604, (v606 as u32) % 64))), splat(15u32 as u32))), v579);
																							if v594 {
																								v614 = v578.wrapping_add(1u32);
																								(v577, v578, v579) = (v593, v614, v611);
																								continue 'l104;
																							} else {
																								v582 = v611;
																								break 'b109;
																							}
																						} else {
																							v582 = v579;
																							break 'b109;
																						}
																					} else {
																						v582 = v579;
																						break 'b109;
																					}
																				}
																				'b115: {
																					v584 = ceq_r(v582, R([vdupq_n_u32(0); 2]));
																					v585 = and_r(v560, v584);
																					v586 = bic_r(v560, v585);
																					v587 = any(&v586);
																					if v587 {
																						(v621, v622, v623) = (v586, 0u32, splat64(2611923443488327891u64 as u64));
																						'l114: loop {
																							'b122: {
																								v624 = any(&v621);
																								if v624 {
																									v631 = lda_u32(v238, v621);
																									v633 = clt_r(splat(v622 as u32), v631);
																									v634 = and_r(v621, v633);
																									v635 = any(&v634);
																									if v635 {
																										v638 = ie8f48420da6e021b(cx, fp.wrapping_add(9728), v634, a0, v622);
																										v640 = i72aa3ab776aae9a9(cx, fp.wrapping_add(9728), v634, v111, 0u32, v623, v638);
																										v641 = bsl_w(v634, v640, v623);
																										if v635 {
																											v644 = v622.wrapping_add(1u32);
																											(v621, v622, v623) = (v634, v644, v641);
																											continue 'l114;
																										} else {
																											v626 = v641;
																											break 'b122;
																										}
																									} else {
																										v626 = v623;
																										break 'b122;
																									}
																								} else {
																									v626 = v623;
																									break 'b122;
																								}
																							}
																							v627 = iddf22e2f1a6a545b(cx, fp.wrapping_add(9728), v586, v111, 0u32, v544, v626);
																							v629 = bsl_r(v586, (lo::<2, 4>(v627)), v545);
																							v619 = v629;
																							break 'b115;
																						}
																					} else {
																						v619 = v545;
																						break 'b115;
																					}
																				}
																				if v561 {
																					v647 = v544.wrapping_add(1u32);
																					(v543, v544, v545) = (v560, v647, v619);
																					continue 'l94;
																				} else {
																					v548 = v619;
																					break 'b103;
																				}
																			}
																		} else {
																			v548 = v545;
																			break 'b103;
																		}
																	} else {
																		v548 = v545;
																		break 'b103;
																	}
																}
																v550 = ceq_r(v548, splat(4294967295u32 as u32));
																v551 = bic_r(v333, v550);
																v554 = bsl_r(v333, add_r(v332, bsl_r(v551, v548, v120)), v332);
																(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v554);
																continue 'l3;
															}
														} else {
															(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v332);
															continue 'l3;
														}
													}
												} else {
													(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v332);
													continue 'l3;
												}
											}
										} else {
											(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v278);
											continue 'l3;
										}
									} else {
										(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v267);
										continue 'l3;
									}
								} else {
									(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v144);
									continue 'l3;
								}
							} else {
								(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v144);
								continue 'l3;
							}
						} else {
							(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v66);
							continue 'l3;
						}
					} else {
						v53 = v66;
						break 'b4;
					}
				} else {
					v53 = v66;
					break 'b4;
				}
			}
		} else {
			v51 = iaca045cce536507d(cx, fp.wrapping_add(0), v11, v42);
			v53 = v51;
			break 'b4;
		}
	}
	return v53;
}

/// `delta_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9979dcfc4d535e05(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v23: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	v6 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = 0u32;
	(v16, v17, v18, v19, v20) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v16);
			if v21 {
				v27 = cne_r(v17, splat(4294967295u32 as u32));
				v28 = and_r(v16, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = i84933b8803f657d7(cx, fp.wrapping_add(7168), v28, a0, v17);
						v34 = lda_u32(add64(v32, splat64(328u64 as u64)), v28);
						v37 = ceq_r(ceq_r(v34, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 2]));
						v38 = and_r(v28, v37);
						v39 = any(&v38);
						if v39 {
							v42 = i879118aea908581e(cx, fp.wrapping_add(7168), v38, v32);
							v44 = bsl_r(v38, add_r(v18, v42), v19);
							v45 = orr_r(v20, v38);
							(v48, v49) = (v45, v44);
							break 'b9;
						} else {
							(v48, v49) = (v20, v19);
							break 'b9;
						}
					}
					v50 = bic_r(v28, v48);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(add64(v32, splat64(336u64 as u64)), v50);
						v56 = lda_u32(add64(v32, splat64(332u64 as u64)), v50);
						v58 = clt_r(v54, v56);
						v59 = bic_r(v50, v58);
						v62 = bsl_r(v50, add_r(v18, bsl_r(v59, v56, v54)), v18);
						v64 = lda_u32(add64(v32, splat64(64u64 as u64)), v50);
						v65 = ceq_r(v64, splat(809911634u32 as u32));
						v66 = v65;
						v67 = and_r(v50, v66);
						v69 = lda_u32(add64(v32, splat64(68u64 as u64)), v67);
						v72 = and_r(v65, cgt_r(v69, splat(0u32 as u32)));
						v73 = and_r(v50, v72);
						v74 = bic_r(v50, v72);
						v76 = lda_u32(add64(v32, splat64(72u64 as u64)), v73);
						v78 = bsl_r(v50, bsl_r(v74, splat(4294967295u32 as u32), v76), v17);
						(v16, v17, v18, v19, v20) = (v50, v78, v62, v49, v48);
						continue 'l1;
					} else {
						(v16, v17, v18, v19, v20) = (v50, v17, v18, v49, v48);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v23 = bic_r(v6, v20);
		return bsl_r(v23, v18, v19);
	}
}

/// `consolidate_encplan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i99d13fb29d245cd7(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u64;
	let mut v141: u64;
	let mut v143: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	id2cda19a67145539(cx, fp.wrapping_add(56832), v5);
	v51 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ic2c17aa8155b9af3(cx, fp.wrapping_add(56832), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = ib9bd12cf59c960a7(cx, fp.wrapping_add(56832), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v101 = cne_r(v88, splat(0u32 as u32));
				v102 = and_r(v97, v101);
				v103 = orr_r(v96, v102);
				v104 = bic_r(v97, v103);
				v105 = any(&v104);
				if v105 {
					v108 = (fp as u64).wrapping_add(19968);
					v109 = (fp as u64).wrapping_add(26880);
					id1fcb8c70fb8b08e(cx, fp.wrapping_add(56832), v104, v48, v62, v65, true);
					v111 = (fp as u64).wrapping_add(76800);
					core::ptr::copy((v111 as u64) as *const u8, (v109 as u64) as *mut u8, 216);
					core::ptr::copy((v111 as u64) as *const u8, (v108 as u64) as *mut u8, 216);
					v115 = (((v109.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v116 = (fp as u64).wrapping_add(33792);
					v117 = v62.wrapping_add(4u64);
					v118 = (((v117 as u64)) as *const u32).read_unaligned();
					v119 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v104, v48, v118);
					v120 = (fp as u64).wrapping_add(35840);
					i758f36ddf6f7b765(cx, fp.wrapping_add(56832), v104, v119, v115);
					v122 = (fp as u64).wrapping_add(59904);
					core::ptr::copy((v122 as u64) as *const u8, (v116 as u64) as *mut u8, 64);
					v125 = (((v117 as u64)) as *const u32).read_unaligned();
					v126 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v104, v48, v125);
					v127 = (fp as u64).wrapping_add(38144);
					v129 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v130 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v104, v48, v129);
					v131 = (fp as u64).wrapping_add(56832);
					core::ptr::copy((v116 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
					v133 = (((v131 as u64)) as *const u64).read_unaligned();
					v135 = (((v133.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v136 = (fp as u64).wrapping_add(41472);
					if3594141d02f52bd(cx, fp.wrapping_add(56832), v104, v130, v108, v135);
					v138 = (fp as u64).wrapping_add(82944);
					core::ptr::copy((v138 as u64) as *const u8, (v127 as u64) as *mut u8, 104);
					v141 = (fp as u64).wrapping_add(44800);
					ia761c2d7883f4bc9(cx, fp.wrapping_add(56832), v104, v108, v116, v126, v127);
					v143 = (fp as u64).wrapping_add(89088);
					core::ptr::copy((v143 as u64) as *const u8, (v141 as u64) as *mut u8, 360);
					i74d7b5a088b18c79(cx, fp.wrapping_add(56832), v104, v141, v126, v73);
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

/// `wave_filter_write`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i99eaaea91c5ffcfb(cx: Cx) {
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
	ib63bedfb836d8c11(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_record_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i99f6aa3642f2074f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v26: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v56: u32;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25) = (v0, 0u32, splat(v9 as u32), v5);
			'l3: loop {
				'b9: {
					v26 = any(&v22);
					if v26 {
						v34 = clt_r(splat(v23 as u32), a2);
						v35 = and_r(v22, v34);
						v36 = any(&v35);
						if v36 {
							v40 = add_r(a1, splat(168u32.wrapping_mul(v23) as u32));
							v44 = lda_u32(add64(a0, cat_w(add_r(v40, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v35);
							v48 = eq64(sx64(v44), a3);
							v49 = and_r(v35, v48);
							v50 = bsl_r(v49, v40, v24);
							v51 = orr_r(v25, v49);
							v52 = bic_r(v35, v51);
							v53 = any(&v52);
							if v53 {
								v56 = v23.wrapping_add(1u32);
								(v22, v23, v24, v25) = (v52, v56, v50, v51);
								continue 'l3;
							} else {
								(v28, v29) = (v51, v50);
								break 'b9;
							}
						} else {
							(v28, v29) = (v25, v24);
							break 'b9;
						}
					} else {
						(v28, v29) = (v25, v24);
						break 'b9;
					}
				}
				v30 = bic_r(v0, v28);
				v31 = bsl_r(v30, splat(4294967295u32 as u32), v29);
				v20 = v31;
				break 'b4;
			}
		} else {
			v18 = ic0914a12864b9146(cx, fp.wrapping_add(0), v0, v11, a1, a2, a3);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `wave_retract_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i99f9d38cc87d0d3a(cx: Cx) {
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
	ia6da1d107ecd4828(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_doc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9a26da9891dc8246(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: u64) {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v51: R<4>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	v1 = k;
	v16 = fla((fp as u64).wrapping_add(6656), 176);
	v17 = mul_r(splat(8u32 as u32), a2);
	v20 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(1u32 as u32))));
	v23 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v20), 1);
	v25 = i84933b8803f657d7(cx, fp.wrapping_add(23552), v1, a0, (lo::<2, 4>(v23)));
	v28 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(4u32 as u32))));
	v31 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v28), 1);
	v34 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(2u32 as u32))));
	v37 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v34), 1);
	v39 = i84933b8803f657d7(cx, fp.wrapping_add(23552), v1, a0, (lo::<2, 4>(v37)));
	v42 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(6u32 as u32))));
	v45 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v42), 1);
	v48 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(7u32 as u32))));
	v51 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v48), 1);
	v54 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(3u32 as u32))));
	v57 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v54), 1);
	v59 = i84933b8803f657d7(cx, fp.wrapping_add(23552), v1, a0, (lo::<2, 4>(v57)));
	v60 = fla((fp as u64).wrapping_add(25344), 176);
	stj_u64(v1, add64(v25, v31), |j| (((fp as u64).wrapping_add(25344)).wrapping_add(j as u64 * 176)) as *mut u8);
	v64 = fla((fp as u64).wrapping_add(25352), 176);
	stj_u64(v1, add64(v39, v45), |j| (((fp as u64).wrapping_add(25352)).wrapping_add(j as u64 * 176)) as *mut u8);
	v68 = fla((fp as u64).wrapping_add(25360), 176);
	stj_u64(v1, v59, |j| (((fp as u64).wrapping_add(25360)).wrapping_add(j as u64 * 176)) as *mut u8);
	v70 = fla((fp as u64).wrapping_add(25368), 176);
	stj_u64(v1, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(25368)).wrapping_add(j as u64 * 176)) as *mut u8);
	v72 = fla((fp as u64).wrapping_add(25376), 176);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(25376)).wrapping_add(j as u64 * 176)) as *mut u8);
	v74 = ld_u64(((fp as u64).wrapping_add(25352)) as *const u8, iota(0), 176);
	ie4c1efb8dd2e323a(cx, fp.wrapping_add(36864), v1, v74, v51, add64(v60, splat64(40u64 as u64)));
	v77 = fla((fp as u64).wrapping_add(31232), 4);
	v79 = fla((fp as u64).wrapping_add(12288), 4);
	cpyb((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(25344), &v1, 176);
	v82 = fla((fp as u64).wrapping_add(6688), 176);
	stj_u64(v1, splat64(a4 as u64), |j| (((fp as u64).wrapping_add(6688)).wrapping_add(j as u64 * 176)) as *mut u8);
	v84 = fla((fp as u64).wrapping_add(17920), 176);
	cpyb((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(6656), &v1, 176);
	return ;
}

/// `plan_lines_list_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9a3750d37c29412b(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	id2cda19a67145539(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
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

/// `consolidate_rowsout_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9a67bd9e9b902372(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v67: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v82: u32;
	let mut v86: u32;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: u32;
	'b3: {
		v2 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(14336);
		id1fcb8c70fb8b08e(cx, fp.wrapping_add(39936), v2, a0, a1, a2, true);
		v19 = (fp as u64).wrapping_add(59904);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		core::ptr::copy((v19 as u64) as *const u8, (v16 as u64) as *mut u8, 216);
		v23 = (((v17.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v17.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v26 = (fp as u64).wrapping_add(21248);
		v27 = a1.wrapping_add(4u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		v29 = if4efe24dd03617c6(cx, fp.wrapping_add(39936), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(39936), v2, v29, v25);
		v32 = (fp as u64).wrapping_add(43008);
		core::ptr::copy((v32 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v36 = if4efe24dd03617c6(cx, fp.wrapping_add(39936), v2, a0, v35);
		v37 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v67 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = (fp as u64).wrapping_add(25600);
				ifb929bde3b3be0aa(cx, fp.wrapping_add(39936), v2, v16);
				v51 = (fp as u64).wrapping_add(55808);
				core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 216);
				v53 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = (fp as u64).wrapping_add(32512);
				ifb929bde3b3be0aa(cx, fp.wrapping_add(39936), v2, v16);
				core::ptr::copy((v51 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v59 = v53.wrapping_add(v58);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v61 = (((v37 as u64)) as *const u64).read_unaligned();
				v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v64 = v59.wrapping_mul(v63);
				if ((v48 > v64)) {
					v71 = v48;
					break 'b6;
				} else {
					v71 = v64;
					break 'b6;
				}
			}
			'b10: {
				v72 = iec0140816193778f(cx, fp.wrapping_add(39936), v2, v23);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v74 = (((v37 as u64)) as *const u64).read_unaligned();
				v76 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v79 = v76.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v79)) {
					v82 = 1u32;
					'l9: loop {
						v83 = v82.wrapping_mul(2u32);
						v84 = any(&v2);
						if v84 {
							if ((v83 < v79)) {
								v82 = v83;
								continue 'l9;
							} else {
								v86 = v83;
								break 'b10;
							}
						} else {
							v86 = v83;
							break 'b10;
						}
					}
				} else {
					v86 = 1u32;
					break 'b10;
				}
			}
			v87 = v72.wrapping_mul(v86);
			if ((v71 > v87)) {
				v67 = v71;
				break 'b3;
			} else {
				v67 = v87;
				break 'b3;
			}
		}
	}
	return v67;
}

/// `consolidate_sketch_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9a6e9355ae75704a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v44: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u32;
	'b3: {
		v3 = k;
		v10 = (fp as u64).wrapping_add(7424);
		v11 = (fp as u64).wrapping_add(14336);
		id1fcb8c70fb8b08e(cx, fp.wrapping_add(26112), v3, a0, a1, a2, true);
		v13 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v17 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = (fp as u64).wrapping_add(21248);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v3, a0, v20);
		v22 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(26112), v3, v21, v17);
		v24 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v24 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v3, a0, v27);
		v29 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v44 = 0u32;
			break 'b3;
		} else {
			v37 = (fp as u64).wrapping_add(26112);
			core::ptr::copy((v10 as u64) as *const u8, (v37 as u64) as *mut u8, 216);
			v39 = (fp as u64).wrapping_add(26296);
			v40 = (((v39 as u64)) as *const u64).read_unaligned();
			v42 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `merge_encplan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9a86f79e15f95801(cx: Cx) {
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
	iaf1426ee66279540(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `cache_is_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9aa0a822061cb9c5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v33: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v39: R<4>;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v67: u32;
	'b5: {
		v3 = k;
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v17 = cne_r(v16, a2);
		v18 = v17;
		v19 = bic_r(v3, v18);
		v20 = add_r(a1, splat(4u32 as u32));
		v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
		v26 = orr_r(v17, cne_r(v23, splat(a3 as u32)));
		v27 = and_r(v3, v26);
		v28 = bic_r(v3, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				if v29 {
					if ((0u32 < a3)) {
						(v35, v36, v37, v38) = (v28, 0u32, splat(if false { u32::MAX } else { 0 }), v27);
						'l9: loop {
							v39 = add64(v15, splat64(8u64 as u64));
							v41 = (2u32.wrapping_mul(v36) as u64);
							v43 = ld_u16(base_on(&v35, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v41 as u64))), ix_on(v35, a1), 1);
							v44 = v43;
							v48 = lda_u32(add64(a4, splat64((((v36 as u64)).wrapping_mul(4u64)) as u64)), v35);
							v50 = cne_r(v44, v48);
							v51 = and_r(v35, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v37);
							v53 = orr_r(v38, v51);
							v54 = bic_r(v35, v53);
							v55 = any(&v54);
							if v55 {
								v67 = v36.wrapping_add(1u32);
								if v55 {
									if ((v67 < a3)) {
										(v35, v36, v37, v38) = (v54, v67, v52, v53);
										continue 'l9;
									} else {
										(v57, v58) = (v53, v52);
										break 'b8;
									}
								} else {
									(v57, v58) = (v53, v52);
									break 'b8;
								}
							} else {
								(v57, v58) = (v53, v52);
								break 'b8;
							}
						}
					} else {
						(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v59 = bic_r(v28, v57);
			v60 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
			v33 = v60;
			break 'b5;
		} else {
			v33 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v33;
}

/// `wv_present`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9aa4947fd7e1e152(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v76: u32;
	let mut v73: R<2>;
	let mut v77: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<4>;
	let mut v97: u64;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v105: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<4>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<4>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v177: R<2>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v178: R<2>;
	let mut v202: R<2>;
	'b4: {
		v3 = k;
		v34 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v3);
		v35 = sub_r(v34, splat(1u32 as u32));
		v36 = i9c8290a2f2feb7de(cx, fp.wrapping_add(14848), v3, a0, a1, a3, a5, a6, v35);
		v37 = add64(a2, splat64(52u64 as u64));
		v38 = lda_u32(v37, v3);
		v39 = ceq_r(v38, splat(4u32 as u32));
		v40 = v39;
		v41 = and_r(v3, v40);
		v42 = add64(a2, splat64(44u64 as u64));
		v43 = lda_u32(v42, v41);
		v45 = and_r(v39, ceq_r(v43, splat(1u32 as u32)));
		v46 = v45;
		v47 = and_r(v3, v46);
		v48 = add64(a2, splat64(48u64 as u64));
		v49 = lda_u32(v48, v47);
		v53 = and_r(v45, lt64s(cat_w(v49, R([vdupq_n_u32(0); 2])), v36));
		v54 = and_r(v3, v53);
		v55 = bic_r(v3, v54);
		v56 = any(&v55);
		if v56 {
			v58 = lda_u32(v37, v55);
			v59 = ceq_r(v58, splat(4u32 as u32));
			v60 = v59;
			v61 = and_r(v55, v60);
			v62 = lda_u32(v42, v61);
			v64 = and_r(v59, ceq_r(v62, splat(1u32 as u32)));
			v65 = v64;
			v66 = and_r(v55, v65);
			v67 = lda_u32(v48, v66);
			v70 = and_r(v64, eq64(v36, cat_w(v67, R([vdupq_n_u32(0); 2]))));
			(v75, v76) = (v55, 0u32);
			'l3: loop {
				'b9: {
					v77 = any(&v75);
					if v77 {
						v90 = clt_r(splat(v76 as u32), v35);
						v91 = and_r(v75, v90);
						v92 = any(&v91);
						if v92 {
							v95 = fla((fp as u64).wrapping_add(9728), 128);
							v97 = ((v76 as u64)).wrapping_mul(8u64);
							v98 = add64(v95, splat64(v97 as u64));
							v99 = i9c8290a2f2feb7de(cx, fp.wrapping_add(14848), v91, a0, a1, a3, a5, a6, splat(v76 as u32));
							stj_u64(v91, v99, |j| (((fp as u64).wrapping_add(9728).wrapping_add((v97 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
							v101 = bic_r(v91, v54);
							v102 = any(&v101);
							if v102 {
								v105 = v76.wrapping_add(1u32);
								(v75, v76) = (v101, v105);
								continue 'l3;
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
				v79 = fla((fp as u64).wrapping_add(9728), 128);
				v80 = i13ae0c49f57b7386(cx, fp.wrapping_add(14848), v55, a0, a1, a2, a4, v79, v35);
				v82 = ceq_r(v80, splat(0u32 as u32));
				v83 = and_r(v55, v82);
				v84 = bsl_r(v83, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v85 = orr_r(v54, v83);
				v86 = bic_r(v55, v85);
				v87 = any(&v86);
				if v87 {
					v110 = cne_r(and_r(v80, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v111 = and_r(v86, v110);
					v113 = bsl_r(v111, ceq_r(v70, R([vdupq_n_u32(0); 2])), v84);
					v114 = orr_r(v85, v111);
					v115 = bic_r(v86, v114);
					v116 = any(&v115);
					if v116 {
						'b18: {
							v120 = sub_r(and_r(v80, splat(268435455u32 as u32)), splat(1u32 as u32));
							v121 = a7;
							v122 = and_r(v115, v121);
							v123 = any(&v122);
							if v123 {
								v127 = lda_u64(add64(a2, splat64(8u64 as u64)), v122);
								v132 = lda_u32_o(add64(v127, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v122);
								v134 = bsl_r(v122, cge_r(v120, v132), a7);
								v137 = v134;
								break 'b18;
							} else {
								v137 = a7;
								break 'b18;
							}
						}
						'b21: {
							v138 = v137;
							v139 = and_r(v115, v138);
							v140 = any(&v139);
							if v140 {
								v143 = lda_u64(add64(a2, splat64(8u64 as u64)), v139);
								v149 = lda_u32_o(add64(v143, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v139);
								v151 = bsl_r(v139, clt_r(v120, v149), v137);
								v154 = v151;
								break 'b21;
							} else {
								v154 = v137;
								break 'b21;
							}
						}
						'b26: {
							v155 = v154;
							v156 = and_r(v115, v155);
							v157 = any(&v156);
							if v157 {
								'b27: {
									v159 = lda_u32(v37, v156);
									v160 = ceq_r(v159, splat(2u32 as u32));
									v161 = v160;
									v162 = and_r(v156, v161);
									v163 = lda_u32(v42, v162);
									v165 = and_r(v160, ceq_r(v163, splat(1u32 as u32)));
									v166 = v165;
									v167 = and_r(v156, v166);
									v169 = lda_u32(add64(a2, splat64(40u64 as u64)), v167);
									v171 = and_r(v165, cne_r(v169, splat(0u32 as u32)));
									v172 = v171;
									v173 = bic_r(v156, v172);
									v174 = any(&v173);
									if v174 {
										v180 = lda_u64(a2, v173);
										v182 = lda_u32(add64(a2, splat64(32u64 as u64)), v173);
										v187 = lda_u32_o(add64(v180, mul64(cat_w(add_r(v182, a4), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v173);
										v188 = i3156f28262064e8b(cx, fp.wrapping_add(23040), v173, a0, v187);
										v190 = lda_u64_o(add64(v188, splat64(600u64 as u64)), v173);
										v196 = lda_u32_o(add64(v188, add64(v190, cat_w(mul_r(splat(4u32 as u32), v120), R([vdupq_n_u32(0); 2])))), v173);
										v198 = bsl_r(v173, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v196.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v171);
										v201 = v198;
										break 'b27;
									} else {
										v201 = v171;
										break 'b27;
									}
								}
								v202 = bsl_r(v156, v201, v154);
								v177 = v202;
								break 'b26;
							} else {
								v177 = v154;
								break 'b26;
							}
						}
						v178 = bsl_r(v115, v177, v113);
						v73 = v178;
						break 'b4;
					} else {
						v73 = v113;
						break 'b4;
					}
				} else {
					v73 = v84;
					break 'b4;
				}
			}
		} else {
			v73 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v73;
}

/// `packed_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9adf10a89d70cef3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v10: R<2>;
	let mut v11: i64;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v12 = i9ae9f75258d2bd37(cx, fp.wrapping_add(2560), v5, a0, a2);
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = if26c857113a55459(cx, fp.wrapping_add(2560), v17, v12, a1);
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
			v28 = ia7388196fdf7f68b(cx, fp.wrapping_add(2560), v25, a0, 0u32);
			v29 = if376e1070511ea88(cx, fp.wrapping_add(2560), v25, v28, a1);
			v31 = i440f58ec3cee3394(cx, fp.wrapping_add(2560), v25, add64(v12, splat64(8u64 as u64)), a1);
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = i440f58ec3cee3394(cx, fp.wrapping_add(2560), v40, add64(v12, splat64(72u64 as u64)), a1);
				v48 = cat_w(v33, R([vdupq_n_u32(0); 2]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<2, 4>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<2, 4>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<2, 4>(cat_w(v33, R([vdupq_n_u32(0); 2]))), splat(63)));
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

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9ae9f75258d2bd37(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return add64(splat64(v18 as u64), cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 2])));
}

/// `probe_price`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9b00bd6dc03c5c71(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v92: R<4>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v111: R<4>;
	'b4: {
		v3 = k;
		v17 = 0u64;
		v18 = 0u32;
		v19 = false;
		v20 = (l64(a0)[first(&v3) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = any(&v23);
		if v24 {
			(v31, v32, v33, v34, v35, v36, v37, v38) = (v3, a1, splat64(v17 as u64), splat(v18 as u32), splat(v18 as u32), splat(v18 as u32), splat(if v19 { u32::MAX } else { 0 }), splat64(0u64 as u64));
			'l3: loop {
				v39 = any(&v31);
				if v39 {
					v42 = cne_r(v32, splat(4294967295u32 as u32));
					v43 = and_r(v31, v42);
					v44 = any(&v43);
					if v44 {
						'b11: {
							v47 = fla((fp as u64).wrapping_add(6912), 80);
							v48 = fla((fp as u64).wrapping_add(9472), 80);
							v49 = (l64(a0)[first(&v43) & 7] as u64);
							v51 = eq64(a0, splat64(v49 as u64));
							v52 = bic_r(v43, v51);
							v53 = any(&v52);
							if v53 {
								i57589ced2cde0dff(cx, fp.wrapping_add(13312), v43, a0, v32);
								v57 = fla((fp as u64).wrapping_add(22016), 80);
								cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v43, 80);
								break 'b11;
							} else {
								ie57d6f7279e52dbe(cx, fp.wrapping_add(13312), v43, v49, v32);
								v61 = fla((fp as u64).wrapping_add(22016), 80);
								cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v43, 80);
								break 'b11;
							}
						}
						'b14: {
							cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(9472), &v43, 80);
							v66 = ld_u64(((fp as u64).wrapping_add(9472).wrapping_add(0u64)) as *const u8, iota(0), 80);
							v68 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(44u64)) as *const u8, iota(0), 80);
							v70 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v72 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v74 = cne_r(ld_u8(((fp as u64).wrapping_add(9472).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
							v75 = bsl_w(v43, v66, v33);
							v76 = bsl_r(v43, v68, v34);
							v77 = bsl_r(v43, v70, v35);
							v78 = bsl_r(v43, v72, v36);
							v79 = bsl_r(v43, v74, v37);
							v81 = and_r((lo::<2, 4>(a2)), splat(15u32 as u32));
							v82 = v79;
							v83 = and_r(v43, v82);
							v84 = bic_r(v43, v82);
							v85 = cgt_r(a3, splat(0u32 as u32));
							v86 = v85;
							v87 = and_r(v83, v86);
							v92 = lda_u64(add64(v75, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v81)), R([vdupq_n_u32(0); 2]))), v87);
							v95 = and_r(and_r(v85, ne64(v92, splat64(0u64 as u64))), splat(1));
							v96 = any(&v84);
							if v96 {
								v98 = i6275eda2b9a027f2(cx, fp.wrapping_add(13312), v84, v47, a2, a3);
								v100 = bsl_r(v84, and_r(v98, splat(1)), v95);
								v103 = v100;
								break 'b14;
							} else {
								v103 = v95;
								break 'b14;
							}
						}
						v105 = cne_r(v103, R([vdupq_n_u32(0); 2]));
						v106 = bic_r(v43, v105);
						v111 = bsl_w(v43, add64(v38, bsl_w(v106, cat_w(sub_r(v77, v76), R([vdupq_n_u32(0); 2])), splat64(1u64 as u64))), v38);
						(v31, v32, v33, v34, v35, v36, v37, v38) = (v43, v78, v75, v76, v77, v78, v79, v111);
						continue 'l3;
					} else {
						v29 = v38;
						break 'b4;
					}
				} else {
					v29 = v38;
					break 'b4;
				}
			}
		} else {
			v27 = i180983bcf8840889(cx, fp.wrapping_add(0), v3, v20, a1, a2, a3);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `merge_header`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9b155c9fcf93b82c(cx: Cx) {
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
	ib37b1002dcea942f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9b4fa56ed04084f5(cx: Cx) {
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
	i62878012410f37a6(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

