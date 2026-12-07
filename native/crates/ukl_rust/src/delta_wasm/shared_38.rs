//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `member_serves`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i708b0a467affd861(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	'b5: {
		v3 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v3, v12);
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v14), R([vdupq_n_u32(0); 2]));
				v19 = v18;
				v20 = and_r(v14, v19);
				v21 = bic_r(v14, v19);
				v22 = lda_u64(a0, v20);
				v29 = lda_u64_o(add64(v22, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(a1)), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v20);
				v31 = and_r(ne64(v29, splat64(0u64 as u64)), splat(1));
				v32 = any(&v21);
				if v32 {
					v37 = i6275eda2b9a027f2(cx, fp.wrapping_add(3584), v21, a0, a1, a2);
					v39 = bsl_r(v21, and_r(v37, splat(1)), v31);
					v42 = v39;
					break 'b6;
				} else {
					v42 = v31;
					break 'b6;
				}
			}
			v44 = bsl_r(v14, cne_r(v42, R([vdupq_n_u32(0); 2])), splat(if false { u32::MAX } else { 0 }));
			v35 = v44;
			break 'b5;
		} else {
			v35 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v35;
}

/// `wv_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i708fbc1572d69e1f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<2>;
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
		v12 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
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

/// `refs_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i70b01e9eecf97ec5(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v101: u32;
	let mut v102: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v5);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v5, v54);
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
				v101 = (((v62.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v102 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v97, v48, v101);
				i4af0c832c5fe290d(cx, fp.wrapping_add(20480), v97, v102, v65.wrapping_add(0u64), 30u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_doc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i70cc54fcf8a83604(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u64) {
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v23: u64;
	let mut v25: u64;
	let mut v31: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v45: u64;
	let mut v51: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v64: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u64;
	let mut v84: u64;
	v1 = k;
	v16 = (fp as u64).wrapping_add(6656);
	v17 = 8u32.wrapping_mul(a2);
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v25 = if4efe24dd03617c6(cx, fp.wrapping_add(23552), v1, a0, ((v23 as u32)));
	v31 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v39 = if4efe24dd03617c6(cx, fp.wrapping_add(23552), v1, a0, ((v37 as u32)));
	v45 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v51 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v59 = if4efe24dd03617c6(cx, fp.wrapping_add(23552), v1, a0, ((v57 as u32)));
	v60 = (fp as u64).wrapping_add(25344);
	(((v60 as u64)) as *mut u64).write_unaligned(v25.wrapping_add(((v31 as u64))));
	v64 = (fp as u64).wrapping_add(25352);
	(((v64 as u64)) as *mut u64).write_unaligned(v39.wrapping_add(((v45 as u64))));
	v68 = (fp as u64).wrapping_add(25360);
	(((v68 as u64)) as *mut u64).write_unaligned(v59);
	v70 = (fp as u64).wrapping_add(25368);
	(((v70 as u64)) as *mut u64).write_unaligned(a3);
	v72 = (fp as u64).wrapping_add(25376);
	(((v72 as u64)) as *mut u64).write_unaligned(0u64);
	v74 = (((v64 as u64)) as *const u64).read_unaligned();
	i1b834f4bf2fbfc2c(cx, fp.wrapping_add(36864), v1, v74, v51, v60.wrapping_add(40u64));
	v77 = (fp as u64).wrapping_add(31232);
	core::ptr::copy((v60 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v79 = (fp as u64).wrapping_add(12288);
	core::ptr::copy((v77 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	core::ptr::copy((v79 as u64) as *const u8, (v16 as u64) as *mut u8, 176);
	v82 = (fp as u64).wrapping_add(6688);
	(((v82 as u64)) as *mut u64).write_unaligned(a4);
	v84 = (fp as u64).wrapping_add(17920);
	core::ptr::copy((v16 as u64) as *const u8, (v84 as u64) as *mut u8, 176);
	return ;
}

/// `sort_items`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i70e55bc50d85ca02(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v8: R<2>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v40: u32;
	'b3: {
		v8 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = i9c66adf554cb0d40(cx, fp.wrapping_add(9728), v8, a0);
		if ((!v19)) {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			v40 = 0u32;
			break 'b3;
		} else {
			(((v16.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(0u32);
			v40 = v18;
			break 'b3;
		}
	}
	return v40;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7106f97a24cc14e6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v0 = k;
	v9 = i8270525226835ea7(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
	v13 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
	v14 = (((v13 as u64)) as *const u32).read_unaligned();
	v16 = clt_r(v9, splat(v14 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(v14 as u32), v9);
	v19 = i8270525226835ea7(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
	v20 = i94ff8653dacd7227(cx, fp.wrapping_add(5120), v0, a0, a1, a2, 2u32, a3);
	v22 = add_r(v19, (lo::<2, 4>(v20)));
	v24 = clt_r(v22, v18);
	v25 = bic_r(v0, v24);
	v26 = bsl_r(v25, v22, v18);
	v27 = (((v13 as u64)) as *const u32).read_unaligned();
	v29 = clt_r(v26, splat(v27 as u32));
	v30 = bic_r(v0, v29);
	return bsl_r(v30, splat(v27 as u32), v26);
}

/// `ch_mark_groups`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i711801cc307c2c86(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v1: R<2>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v56: bool;
	let mut v67: u32;
	let mut v209: u32;
	let mut v79: u32;
	let mut v111: u32;
	let mut v112: bool;
	let mut v83: u32;
	let mut v86: u32;
	let mut v203: u32;
	let mut v87: bool;
	let mut v107: u32;
	let mut v89: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v120: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v128: u32;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v184: u32;
	let mut v188: u32;
	let mut v192: u32;
	let mut v194: u32;
	let mut v167: bool;
	let mut v174: u32;
	let mut v181: u32;
	v1 = k;
	v23 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	v24 = a1.wrapping_add(48u32);
	if ((0u32 < v23)) {
		(v27, v28) = (v24, 0u32);
		'l3: loop {
			'b8: {
				v31 = a0.wrapping_add(((v27.wrapping_add(8u32) as u64)));
				v32 = (((v31 as u64)) as *const u32).read_unaligned();
				v36 = v27.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v32))));
				v39 = (((a0.wrapping_add(((v27 as u64))) as u64)) as *const u32).read_unaligned();
				if ((v39 == 2u32)) {
					'b10: {
						v44 = (((v31 as u64)) as *const u32).read_unaligned();
						v47 = a0.wrapping_add(((v27.wrapping_add(12u32) as u64)));
						v48 = (((v47 as u64)) as *const u32).read_unaligned();
						v52 = (((a0.wrapping_add(((v27.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((0u32 < v44)) {
							(v58, v59, v60) = (0u32, 0u32, 0u32);
							'l9: loop {
								'b19: {
									v67 = (((a0.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v58)))) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v67 == 6u32)) {
										v79 = 1u32;
										break 'b19;
									} else {
										v79 = v60;
										break 'b19;
									}
								}
								'b31: {
									if ((v67 == 1u32)) {
										v83 = (v59 | 1u32.wrapping_shl(v58 as u32));
										v86 = v83;
										break 'b31;
									} else {
										v86 = v59;
										break 'b31;
									}
								}
								v87 = any(&v1);
								if v87 {
									v89 = v58.wrapping_add(1u32);
									if v87 {
										if ((v89 < v44)) {
											(v58, v59, v60) = (v89, v86, v79);
											continue 'l9;
										} else {
											(v70, v71) = (v79, v86);
											break 'b10;
										}
									} else {
										(v70, v71) = (v79, v86);
										break 'b10;
									}
								} else {
									(v70, v71) = (v79, v86);
									break 'b10;
								}
							}
						} else {
							(v70, v71) = (0u32, 0u32);
							break 'b10;
						}
					}
					'b22: {
						if ((((v48 & 255u32)) == 255u32)) {
							if ((v70 == 0u32)) {
								if ((v71 != 0u32)) {
									if ((v52 != 4294967295u32)) {
										'b40: {
											v107 = v23.wrapping_sub(1u32).wrapping_sub(v28);
											if ((v107 < 8u32)) {
												v116 = v107;
												break 'b40;
											} else {
												v116 = 8u32;
												break 'b40;
											}
										}
										v117 = any(&v1);
										if v117 {
											if ((1u32 <= v116)) {
												(v119, v120, v121) = (v36, 1u32, 0u32);
												'l47: loop {
													'b52: {
														v124 = (((a0.wrapping_add(((v119 as u64))) as u64)) as *const u32).read_unaligned();
														v128 = (((a0.wrapping_add(((v119.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v124 != 3u32)) {
															if ((v124 != 4u32)) {
																if ((v124 != 5u32)) {
																	v111 = v121;
																	break 'b22;
																} else {
																	break 'b52;
																}
															} else {
																break 'b52;
															}
														} else {
															break 'b52;
														}
													}
													'b59: {
														if v117 {
															'b62: {
																v148 = (((a0.wrapping_add(((v119.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																v149 = i332924cd6a50a470(cx, fp.wrapping_add(5120), v1, a0, v119, v52, 1u32);
																v151 = (v148 & ((!v149)));
																if ((v124 == 3u32)) {
																	if ((((v128.wrapping_shr(16u32 as u32) & 1u32)) == 0u32)) {
																		if ((((v128 & 255u32)) == 255u32)) {
																			v167 = i094be47a616c0d3d(cx, fp.wrapping_add(5120), v1, a0, v119);
																			if ((!v167)) {
																				if ((v151 != 0u32)) {
																					v174 = i332924cd6a50a470(cx, fp.wrapping_add(5120), v1, a0, v119, v52, 0u32);
																					if ((((v174 & v71)) == v71)) {
																						v181 = (v121 | 1u32.wrapping_shl(v120.wrapping_sub(1u32) as u32));
																						v184 = v181;
																						break 'b62;
																					} else {
																						v184 = v121;
																						break 'b62;
																					}
																				} else {
																					v184 = v121;
																					break 'b62;
																				}
																			} else {
																				v184 = v121;
																				break 'b62;
																			}
																		} else {
																			v184 = v121;
																			break 'b62;
																		}
																	} else {
																		v184 = v121;
																		break 'b62;
																	}
																} else {
																	v184 = v121;
																	break 'b62;
																}
															}
															v188 = (((a0.wrapping_add(((v119.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v192 = v119.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v188))));
															(v155, v156) = (v192, v184);
															break 'b59;
														} else {
															(v155, v156) = (v119, v121);
															break 'b59;
														}
													}
													if v117 {
														v194 = v120.wrapping_add(1u32);
														if v117 {
															if ((v194 <= v116)) {
																(v119, v120, v121) = (v155, v194, v156);
																continue 'l47;
															} else {
																v111 = v156;
																break 'b22;
															}
														} else {
															v111 = v156;
															break 'b22;
														}
													} else {
														v111 = v156;
														break 'b22;
													}
												}
											} else {
												v111 = 0u32;
												break 'b22;
											}
										} else {
											v111 = 0u32;
											break 'b22;
										}
									} else {
										v111 = 0u32;
										break 'b22;
									}
								} else {
									v111 = 0u32;
									break 'b22;
								}
							} else {
								v111 = 0u32;
								break 'b22;
							}
						} else {
							v111 = 0u32;
							break 'b22;
						}
					}
					v112 = any(&v1);
					if v112 {
						v203 = (v48 & ((!33423360u32)));
						(((v47 as u64)) as *mut u32).write_unaligned(((v203 | v111.wrapping_shl(17u32 as u32))));
						break 'b8;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v56 = any(&v1);
			if v56 {
				v209 = v28.wrapping_add(1u32);
				if v56 {
					if ((v209 < v23)) {
						(v27, v28) = (v36, v209);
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

/// `wv_run_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7182328dd1dcf5aa(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> i64 {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: i64;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v16 = (((v9.wrapping_add((((v11.wrapping_add(a2) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v17 = if4efe24dd03617c6(cx, fp.wrapping_add(16896), v0, a0, v16);
	v19 = ib01055a7eb5277cd(cx, fp.wrapping_add(8704), v0, v17, ((a3 & 268435455u32)), a4);
	return v19;
}

/// `phase_encplan`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i71c32aa72e0663f1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<2>;
	let mut v18: R<2>;
	let mut v36: u32;
	let mut v45: i64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v73: bool;
	let mut v75: u32;
	let mut v85: u32;
	let mut v78: u64;
	let mut v79: u32;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v99: bool;
	let mut v117: u32;
	let mut v120: i64;
	let mut v123: i32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v133: i64;
	let mut v136: i32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v143: i64;
	let mut v146: i32;
	let mut v150: u32;
	let mut v101: u32;
	let mut v153: u32;
	let mut v154: R<2>;
	let mut v240: R<2>;
	let mut v241: u32;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v250: R<2>;
	let mut v157: u32;
	let mut v160: i64;
	let mut v163: i32;
	let mut v167: u32;
	let mut v247: u32;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v109: u32;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v211: R<2>;
	let mut v263: u32;
	let mut v264: u64;
	let mut v265: u64;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v276: u32;
	let mut v277: u64;
	let mut v279: u64;
	let mut v281: u32;
	let mut v283: u32;
	let mut v284: u32;
	let mut v294: u32;
	let mut v295: u64;
	let mut v297: u64;
	let mut v301: u32;
	let mut v302: R<2>;
	let mut v303: u32;
	let mut v304: u32;
	let mut v305: bool;
	let mut v307: bool;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: u64;
	let mut v206: u64;
	let mut v208: bool;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v311: u32;
	let mut v322: u64;
	let mut v323: u64;
	let mut v325: u64;
	let mut v326: u32;
	let mut v327: u64;
	let mut v328: u32;
	let mut v334: u32;
	let mut v335: u64;
	let mut v337: u64;
	let mut v339: u64;
	let mut v341: u64;
	let mut v343: u64;
	let mut v345: u64;
	let mut v347: u64;
	let mut v349: u64;
	let mut v351: u64;
	let mut v353: u64;
	let mut v356: u64;
	let mut v358: u64;
	let mut v361: u32;
	let mut v362: u32;
	let mut v368: u32;
	let mut v369: u64;
	let mut v371: u64;
	let mut v374: i64;
	let mut v376: i64;
	let mut v377: R<4>;
	let mut v378: R<4>;
	let mut v379: u32;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v232: u32;
	let mut v384: bool;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v725: R<2>;
	let mut v726: u32;
	let mut v727: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v315: u32;
	let mut v387: R<4>;
	let mut v391: bool;
	let mut v430: bool;
	let mut v715: u32;
	let mut v729: u32;
	let mut v730: u32;
	let mut v731: u64;
	let mut v733: u64;
	let mut v734: u32;
	let mut v735: u32;
	let mut v738: u32;
	let mut v739: u64;
	let mut v741: u64;
	let mut v743: u64;
	let mut v745: u64;
	let mut v747: u64;
	let mut v749: u64;
	let mut v751: u64;
	let mut v753: u64;
	let mut v755: u64;
	let mut v757: u64;
	let mut v759: bool;
	let mut v224: u32;
	let mut v316: bool;
	let mut v395: u32;
	let mut v396: u32;
	let mut v402: u32;
	let mut v403: u64;
	let mut v405: u64;
	let mut v407: u64;
	let mut v409: u64;
	let mut v411: u64;
	let mut v413: u64;
	let mut v415: u64;
	let mut v417: u64;
	let mut v419: u64;
	let mut v421: u32;
	let mut v686: u32;
	let mut v687: u32;
	let mut v688: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: bool;
	let mut v766: R<2>;
	let mut v770: R<2>;
	let mut v768: bool;
	let mut v319: R<2>;
	let mut v440: u64;
	let mut v433: u64;
	let mut v434: u64;
	let mut v435: u64;
	let mut v436: u64;
	let mut v438: u64;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: bool;
	let mut v771: R<2>;
	let mut v772: bool;
	let mut v774: u32;
	let mut v776: u32;
	let mut v789: u64;
	let mut v791: bool;
	let mut v441: u64;
	let mut v442: bool;
	let mut v703: u32;
	let mut v704: u32;
	let mut v705: R<2>;
	let mut v707: R<2>;
	let mut v710: R<2>;
	let mut v830: u32;
	let mut v795: R<2>;
	let mut v444: bool;
	let mut v445: R<2>;
	let mut v448: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v798: u32;
	let mut v800: u32;
	let mut v802: u64;
	let mut v803: u32;
	let mut v804: u64;
	let mut v805: u32;
	let mut v821: u64;
	let mut v823: bool;
	let mut v827: R<2>;
	let mut v450: R<2>;
	let mut v451: u32;
	let mut v452: R<4>;
	let mut v453: R<2>;
	let mut v456: R<2>;
	let mut v454: bool;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v463: R<2>;
	let mut v466: R<2>;
	let mut v570: u32;
	let mut v571: u32;
	let mut v581: u32;
	let mut v582: bool;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: bool;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v601: u32;
	let mut v603: u32;
	let mut v604: u64;
	let mut v606: u32;
	let mut v607: u32;
	let mut v623: u64;
	let mut v626: u64;
	let mut v627: R<2>;
	let mut v628: bool;
	let mut v472: R<2>;
	let mut v475: R<2>;
	let mut v631: u32;
	let mut v633: u32;
	let mut v634: u32;
	let mut v650: u64;
	let mut v652: R<4>;
	let mut v655: R<4>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: bool;
	let mut v658: bool;
	let mut v659: u64;
	let mut v660: u64;
	let mut v484: bool;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v666: u32;
	let mut v667: R<2>;
	let mut v669: u32;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v674: u32;
	let mut v675: R<2>;
	let mut v494: u32;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v561: u32;
	let mut v500: u32;
	let mut v529: u64;
	let mut v504: u32;
	let mut v505: u64;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<4>;
	let mut v534: R<2>;
	let mut v507: u32;
	let mut v508: u32;
	let mut v514: u32;
	let mut v515: u64;
	let mut v523: u64;
	let mut v526: u32;
	let mut v549: u64;
	let mut v542: u64;
	let mut v543: u64;
	let mut v544: u64;
	let mut v545: u64;
	let mut v547: u64;
	let mut v551: u64;
	let mut v553: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v45 = 0i64;
		v49 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(248u64);
		v51 = (((v50 as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v57 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v59 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v65 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v51.wrapping_add(((v53 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v51.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v73 = (0u32 < v55);
		if v73 {
			v75 = 0u32;
			'l3: loop {
				v85 = 0u32;
				'l5: loop {
					'b16: {
						v86 = (fp as u64).wrapping_add(12800);
						i765e24c1809becdb(cx, fp.wrapping_add(44032), v9, v50, v75, v85);
						v88 = (fp as u64).wrapping_add(49152);
						core::ptr::copy((v88 as u64) as *const u8, (v86 as u64) as *mut u8, 32);
						v90 = (fp as u64).wrapping_add(44032);
						core::ptr::copy((v50 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
						v92 = (fp as u64).wrapping_add(44080);
						v93 = (((v92 as u64)) as *const u32).read_unaligned();
						i631c9f619c3e39a0(cx, fp.wrapping_add(44032), v9, a0, v86, v93.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v85).wrapping_mul(128u32)));
						v99 = any(&v9);
						if v99 {
							v101 = v85.wrapping_add(1u32);
							if v99 {
								if ((v101 < 2u32)) {
									v85 = v101;
									continue 'l5;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					if v99 {
						v109 = v75.wrapping_add(1u32);
						if v99 {
							if ((v109 < v55)) {
								v75 = v109;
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
			}
		} else {
			break 'b4;
		}
	}
	v78 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v79 = (v78 as u32);
	if ((v57 == 2u32)) {
		v117 = v79.wrapping_add(8u32);
		v120 = (((v117 & ((!3u32)))) as i64);
		v123 = (((a1.wrapping_add(((v117 as u64))) as u64)) as *const i32).read_unaligned();
		v127 = (v120.wrapping_add((((v123 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v59)) {
			(v153, v154) = (0u32, v18);
			'l17: loop {
				'b33: {
					v157 = v127.wrapping_add(v153.wrapping_mul(24u32)).wrapping_add(16u32);
					v160 = (((v157 & ((!7u32)))) as i64);
					v163 = (((a1.wrapping_add(((v157 as u64))) as u64)) as *const i32).read_unaligned();
					v167 = (v160.wrapping_add((((v163 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v61)) {
						(v172, v173) = (0u32, v154);
						'l32: loop {
							'b52: {
								v175 = v167.wrapping_add(v172.wrapping_mul(64u32));
								v176 = (fp as u64).wrapping_add(44032);
								core::ptr::copy((v50 as u64) as *const u8, (v176 as u64) as *mut u8, 104);
								v178 = (fp as u64).wrapping_add(44072);
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								v180 = (fp as u64).wrapping_add(44128);
								v181 = (((v180 as u64)) as *const u32).read_unaligned();
								v187 = v179.wrapping_add(v153.wrapping_mul(v181).wrapping_add(v172).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v188 = (fp as u64).wrapping_add(46592);
								ia82ab92d1af07ddf(cx, fp.wrapping_add(51712), v9, v51, v187);
								v190 = (fp as u64).wrapping_add(55296);
								core::ptr::copy((v190 as u64) as *const u8, (v188 as u64) as *mut u8, 88);
								v192 = (fp as u64).wrapping_add(51712);
								core::ptr::copy((v188 as u64) as *const u8, (v192 as u64) as *mut u8, 88);
								v194 = (fp as u64).wrapping_add(54528);
								i812b80857b68b57e(cx, fp.wrapping_add(66560), v9, v192, 4294967295u32, v194);
								v196 = (fp as u64).wrapping_add(62464);
								i800de2b5a2f01182(cx, fp.wrapping_add(66560), v9, v194);
								v198 = (fp as u64).wrapping_add(79360);
								core::ptr::copy((v198 as u64) as *const u8, (v196 as u64) as *mut u8, 64);
								v200 = (fp as u64).wrapping_add(64512);
								core::ptr::copy((v196 as u64) as *const u8, (v200 as u64) as *mut u8, 64);
								v202 = (fp as u64).wrapping_add(44544);
								core::ptr::copy((v200 as u64) as *const u8, (v202 as u64) as *mut u8, 64);
								v204 = (fp as u64).wrapping_add(49664);
								core::ptr::copy((v202 as u64) as *const u8, (v204 as u64) as *mut u8, 64);
								v206 = (fp as u64).wrapping_add(13568);
								core::ptr::copy((v204 as u64) as *const u8, (v206 as u64) as *mut u8, 64);
								v208 = ifc9822d15c6ae845(cx, fp.wrapping_add(44032), v9, a1, v50, v175, v206, 0u32, v153, 0u32, v172, a2);
								if ((!v208)) {
									v217 = orr_r(v173, v9);
									v220 = v217;
									break 'b52;
								} else {
									v220 = v173;
									break 'b52;
								}
							}
							v221 = bic_r(v9, v220);
							v222 = any(&v221);
							if v222 {
								v224 = v172.wrapping_add(1u32);
								if v222 {
									if ((v224 < v61)) {
										(v172, v173) = (v224, v220);
										continue 'l32;
									} else {
										v211 = v220;
										break 'b33;
									}
								} else {
									v211 = v220;
									break 'b33;
								}
							} else {
								v211 = v220;
								break 'b33;
							}
						}
					} else {
						v211 = v154;
						break 'b33;
					}
				}
				v212 = bic_r(v9, v211);
				v213 = any(&v212);
				if v213 {
					v232 = v153.wrapping_add(1u32);
					if v213 {
						if ((v232 < v59)) {
							(v153, v154) = (v232, v211);
							continue 'l17;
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
		'b19: {
			v130 = v79.wrapping_add(32u32);
			v131 = (!7u32);
			v133 = (((v130 & v131)) as i64);
			v136 = (((a1.wrapping_add(((v130 as u64))) as u64)) as *const i32).read_unaligned();
			v140 = (v133.wrapping_add((((v136 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v141 = v79.wrapping_add(40u32);
			v143 = (((v141 & v131)) as i64);
			v146 = (((a1.wrapping_add(((v141 as u64))) as u64)) as *const i32).read_unaligned();
			v150 = (v143.wrapping_add((((v146 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v59)) {
				(v240, v241, v242, v243, v244, v245) = (v9, 0u32, splat(v36 as u32), v18, splat64(v45 as u64), splat64(v45 as u64));
				'l18: loop {
					'b49: {
						v247 = v140.wrapping_add(v241.wrapping_mul(136u32));
						if ((v57 == 3u32)) {
							'b46: {
								v263 = v55.wrapping_add(v241);
								v264 = (fp as u64).wrapping_add(13824);
								v265 = (fp as u64).wrapping_add(44032);
								if any(&v240) { core::ptr::copy((v50 as u64) as *const u8, (v265 as u64) as *mut u8, 104); }
								v267 = (fp as u64).wrapping_add(44072);
								v268 = (((base_on(&v240, (v267 as u64)) as u64)) as *const u32).read_unaligned();
								v269 = (fp as u64).wrapping_add(44128);
								v270 = (((base_on(&v240, (v269 as u64)) as u64)) as *const u32).read_unaligned();
								v276 = v268.wrapping_add(v241.wrapping_mul(v270).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v277 = (fp as u64).wrapping_add(17920);
								ia82ab92d1af07ddf(cx, fp.wrapping_add(44032), v240, v51, v276);
								v279 = (fp as u64).wrapping_add(47616);
								if any(&v240) { core::ptr::copy((v279 as u64) as *const u8, (v277 as u64) as *mut u8, 88); }
								v281 = v59.wrapping_add(v263);
								if any(&v240) { core::ptr::copy((v50 as u64) as *const u8, (v265 as u64) as *mut u8, 104); }
								v283 = (((base_on(&v240, (v267 as u64)) as u64)) as *const u32).read_unaligned();
								v284 = (((base_on(&v240, (v269 as u64)) as u64)) as *const u32).read_unaligned();
								v294 = (((base_on(&v240, (v51.wrapping_add(((v283.wrapping_add(v281.wrapping_mul(v284).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v295 = (fp as u64).wrapping_add(15872);
								i07fc0afadf71a34e(cx, fp.wrapping_add(44032), v240, v277, v294);
								v297 = (fp as u64).wrapping_add(59392);
								if any(&v240) { core::ptr::copy((v297 as u64) as *const u8, (v295 as u64) as *mut u8, 64); }
								if any(&v240) { core::ptr::copy((v295 as u64) as *const u8, (v264 as u64) as *mut u8, 64); }
								v301 = (((base_on(&v240, (v295.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v302 = bsl_r(v240, splat(v301 as u32), v242);
								v303 = v247.wrapping_add(8u32);
								v304 = v301;
								v305 = (v304 == 5u32);
								if v305 {
									v311 = 2u32;
									break 'b46;
								} else {
									v311 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								if v305 {
									v315 = v263;
									break 'b67;
								} else {
									v315 = 0u32;
									break 'b67;
								}
							}
							v316 = ifc9822d15c6ae845(cx, fp.wrapping_add(44032), v240, a1, v50, v303, v264, v311, v241, v315, 0u32, a2);
							if ((!v316)) {
								v319 = orr_r(v243, v240);
								(v256, v257, v258, v259) = (v319, v302, v244, v245);
								break 'b49;
							} else {
								(v256, v257, v258, v259) = (v243, v302, v244, v245);
								break 'b49;
							}
						} else {
							v307 = any(&v240);
							if v307 {
								'b59: {
									v322 = (fp as u64).wrapping_add(13568);
									v323 = (fp as u64).wrapping_add(44032);
									core::ptr::copy((v50 as u64) as *const u8, (v323 as u64) as *mut u8, 104);
									v325 = (fp as u64).wrapping_add(44072);
									v326 = (((v325 as u64)) as *const u32).read_unaligned();
									v327 = (fp as u64).wrapping_add(44128);
									v328 = (((v327 as u64)) as *const u32).read_unaligned();
									v334 = v326.wrapping_add(v241.wrapping_mul(v328).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v335 = (fp as u64).wrapping_add(46592);
									ia82ab92d1af07ddf(cx, fp.wrapping_add(51712), v240, v51, v334);
									v337 = (fp as u64).wrapping_add(55296);
									core::ptr::copy((v337 as u64) as *const u8, (v335 as u64) as *mut u8, 88);
									v339 = (fp as u64).wrapping_add(51712);
									core::ptr::copy((v335 as u64) as *const u8, (v339 as u64) as *mut u8, 88);
									v341 = (fp as u64).wrapping_add(54528);
									i812b80857b68b57e(cx, fp.wrapping_add(66560), v240, v339, 4294967295u32, v341);
									v343 = (fp as u64).wrapping_add(62464);
									i800de2b5a2f01182(cx, fp.wrapping_add(66560), v240, v341);
									v345 = (fp as u64).wrapping_add(79360);
									core::ptr::copy((v345 as u64) as *const u8, (v343 as u64) as *mut u8, 64);
									v347 = (fp as u64).wrapping_add(64512);
									core::ptr::copy((v343 as u64) as *const u8, (v347 as u64) as *mut u8, 64);
									v349 = (fp as u64).wrapping_add(44544);
									core::ptr::copy((v347 as u64) as *const u8, (v349 as u64) as *mut u8, 64);
									v351 = (fp as u64).wrapping_add(49664);
									core::ptr::copy((v349 as u64) as *const u8, (v351 as u64) as *mut u8, 64);
									v353 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v351 as u64) as *const u8, (v353 as u64) as *mut u8, 64);
									core::ptr::copy((v353 as u64) as *const u8, (v322 as u64) as *mut u8, 64);
									v356 = (fp as u64).wrapping_add(17664);
									core::ptr::copy((v322 as u64) as *const u8, (v356 as u64) as *mut u8, 64);
									v358 = (fp as u64).wrapping_add(19712);
									core::ptr::copy((v322 as u64) as *const u8, (v358 as u64) as *mut u8, 64);
									core::ptr::copy((v50 as u64) as *const u8, (v323 as u64) as *mut u8, 104);
									v361 = (((v325 as u64)) as *const u32).read_unaligned();
									v362 = (((v327 as u64)) as *const u32).read_unaligned();
									v368 = v361.wrapping_add(v241.wrapping_mul(v362).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v369 = (fp as u64).wrapping_add(25600);
									ia82ab92d1af07ddf(cx, fp.wrapping_add(44032), v240, v51, v368);
									v371 = (fp as u64).wrapping_add(47616);
									core::ptr::copy((v371 as u64) as *const u8, (v369 as u64) as *mut u8, 88);
									v374 = (((v369.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v376 = (((v369.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v377 = bsl_w(v240, splat64(v374 as u64), v244);
									v378 = bsl_w(v240, splat64(v376 as u64), v245);
									v379 = ifaedb28c53bb84c0(cx, fp.wrapping_add(44032), v240, v49, v59, v241);
									if ((v63 > 16u32)) {
										v384 = (words2(ge64s(v378, v377))[first(&v240) & 7] != 0);
										if v384 {
											v387 = v378;
											v391 = (words2(ge64(sub64(v387, v377), splat64(262144u64 as u64)))[first(&v240) & 7] != 0);
											if v391 {
												'b91: {
													core::ptr::copy((v50 as u64) as *const u8, (v323 as u64) as *mut u8, 104);
													v395 = (((v325 as u64)) as *const u32).read_unaligned();
													v396 = (((v327 as u64)) as *const u32).read_unaligned();
													v402 = v395.wrapping_add(v241.wrapping_mul(v396).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v403 = (fp as u64).wrapping_add(31488);
													ia93472deb968f3fe(cx, fp.wrapping_add(44032), v240, a0, v241, 0u32, v63, v402);
													v405 = (fp as u64).wrapping_add(67072);
													core::ptr::copy((v405 as u64) as *const u8, (v403 as u64) as *mut u8, 88);
													v407 = (fp as u64).wrapping_add(44032);
													core::ptr::copy((v403 as u64) as *const u8, (v407 as u64) as *mut u8, 88);
													v409 = (fp as u64).wrapping_add(46848);
													i812b80857b68b57e(cx, fp.wrapping_add(58880), v240, v407, 4294967295u32, v409);
													v411 = (fp as u64).wrapping_add(54784);
													i800de2b5a2f01182(cx, fp.wrapping_add(58880), v240, v409);
													v413 = (fp as u64).wrapping_add(71680);
													core::ptr::copy((v413 as u64) as *const u8, (v411 as u64) as *mut u8, 64);
													v415 = (fp as u64).wrapping_add(56832);
													core::ptr::copy((v411 as u64) as *const u8, (v415 as u64) as *mut u8, 64);
													v417 = (fp as u64).wrapping_add(29440);
													core::ptr::copy((v415 as u64) as *const u8, (v417 as u64) as *mut u8, 64);
													v419 = (fp as u64).wrapping_add(44032);
													core::ptr::copy((v417 as u64) as *const u8, (v419 as u64) as *mut u8, 64);
													v421 = (((v419 as u64)) as *const u32).read_unaligned();
													if ((v421 == 0u32)) {
														v440 = 0u64;
														break 'b91;
													} else {
														v433 = (fp as u64).wrapping_add(44080);
														v434 = (((v433 as u64)) as *const u64).read_unaligned();
														v435 = (fp as u64).wrapping_add(44088);
														v436 = (((v435 as u64)) as *const u64).read_unaligned();
														v438 = 8u64.wrapping_mul(v434.wrapping_add(v436));
														v440 = v438;
														break 'b91;
													}
												}
												'b105: {
													v441 = v440.wrapping_add(128u64);
													v442 = (v379 != 0u32);
													if v442 {
														v444 = ib5dc97a59a4cceb3(cx, fp.wrapping_add(44032), v240, a0, v241, v63);
														v445 = bsl_r(v240, splat(if v444 { u32::MAX } else { 0 }), splat(if v442 { u32::MAX } else { 0 }));
														v448 = v445;
														break 'b105;
													} else {
														v448 = splat(if v442 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v307 {
														(v450, v451, v452, v453) = (v240, 0u32, splat64(v441 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v454 = (v451 > 0u32);
																if v454 {
																	v463 = bsl_r(v450, splat(if ((v379 == 0u32)) { u32::MAX } else { 0 }), splat(if v454 { u32::MAX } else { 0 }));
																	v466 = v463;
																	break 'b118;
																} else {
																	v466 = splat(if v454 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v467 = v466;
																v468 = bic_r(v450, v467);
																v469 = (v451 == 1u32);
																if v469 {
																	v472 = bsl_r(v468, splat(if ((v379 != 2u32)) { u32::MAX } else { 0 }), splat(if v469 { u32::MAX } else { 0 }));
																	v475 = v472;
																	break 'b125;
																} else {
																	v475 = splat(if v469 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v478 = orr_r(v466, and_r(v475, v448));
																v479 = and_r(v450, v478);
																v480 = bic_r(v450, v479);
																v481 = bic_r(v480, v243);
																v482 = any(&v481);
																if v482 {
																	'b134: {
																		v484 = (v451 == 0u32);
																		if v484 {
																			v494 = 1u32;
																			break 'b134;
																		} else {
																			if v469 {
																				v494 = 3u32;
																				break 'b134;
																			} else {
																				v494 = 4u32;
																				break 'b134;
																			}
																		}
																	}
																	'b143: {
																		if v484 {
																			v500 = 3u32;
																			break 'b143;
																		} else {
																			if v469 {
																				v500 = 4u32;
																				break 'b143;
																			} else {
																				v500 = 6u32;
																				break 'b143;
																			}
																		}
																	}
																	'b152: {
																		if v482 {
																			if ((v494 < v500)) {
																				(v504, v505) = (v494, 0u64);
																				'l153: loop {
																					'b156: {
																						core::ptr::copy((v50 as u64) as *const u8, (v323 as u64) as *mut u8, 104);
																						v507 = (((v325 as u64)) as *const u32).read_unaligned();
																						v508 = (((v327 as u64)) as *const u32).read_unaligned();
																						v514 = v507.wrapping_add(v241.wrapping_mul(v508).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v504).wrapping_mul(128u32));
																						v515 = (fp as u64).wrapping_add(37632);
																						ia93472deb968f3fe(cx, fp.wrapping_add(44032), v481, a0, v241, v504, v63, v514);
																						core::ptr::copy((v405 as u64) as *const u8, (v515 as u64) as *mut u8, 88);
																						core::ptr::copy((v515 as u64) as *const u8, (v407 as u64) as *mut u8, 88);
																						i812b80857b68b57e(cx, fp.wrapping_add(58880), v481, v407, 4294967295u32, v409);
																						i800de2b5a2f01182(cx, fp.wrapping_add(58880), v481, v409);
																						core::ptr::copy((v413 as u64) as *const u8, (v411 as u64) as *mut u8, 64);
																						core::ptr::copy((v411 as u64) as *const u8, (v415 as u64) as *mut u8, 64);
																						v523 = (fp as u64).wrapping_add(35584);
																						core::ptr::copy((v415 as u64) as *const u8, (v523 as u64) as *mut u8, 64);
																						core::ptr::copy((v523 as u64) as *const u8, (v419 as u64) as *mut u8, 64);
																						v526 = (((v419 as u64)) as *const u32).read_unaligned();
																						if ((v526 == 0u32)) {
																							v549 = 0u64;
																							break 'b156;
																						} else {
																							v542 = (fp as u64).wrapping_add(44080);
																							v543 = (((v542 as u64)) as *const u64).read_unaligned();
																							v544 = (fp as u64).wrapping_add(44088);
																							v545 = (((v544 as u64)) as *const u64).read_unaligned();
																							v547 = 8u64.wrapping_mul(v543.wrapping_add(v545));
																							v549 = v547;
																							break 'b156;
																						}
																					}
																					v551 = v505.wrapping_add(v549.wrapping_add(128u64));
																					if v482 {
																						v553 = v504.wrapping_add(1u32);
																						if v482 {
																							if ((v553 < v500)) {
																								(v504, v505) = (v553, v551);
																								continue 'l153;
																							} else {
																								v529 = v551;
																								break 'b152;
																							}
																						} else {
																							v529 = v551;
																							break 'b152;
																						}
																					} else {
																						v529 = v551;
																						break 'b152;
																					}
																				}
																			} else {
																				v529 = 0u64;
																				break 'b152;
																			}
																		} else {
																			v529 = 0u64;
																			break 'b152;
																		}
																	}
																	v531 = lt64(splat64(v529 as u64), v452);
																	v532 = and_r(v481, v531);
																	v533 = bsl_w(v532, splat64(v529 as u64), v452);
																	v534 = bsl_r(v532, splat(v451 as u32), v453);
																	(v487, v488) = (v533, v534);
																	break 'b133;
																} else {
																	(v487, v488) = (v452, v453);
																	break 'b133;
																}
															}
															v489 = bic_r(v450, v243);
															v490 = any(&v489);
															if v490 {
																v561 = v451.wrapping_add(1u32);
																if v490 {
																	if ((v561 < 3u32)) {
																		(v450, v451, v452, v453) = (v489, v561, v487, v488);
																		continue 'l112;
																	} else {
																		v456 = v488;
																		break 'b113;
																	}
																} else {
																	v456 = v488;
																	break 'b113;
																}
															} else {
																v456 = v488;
																break 'b113;
															}
														}
													} else {
														v456 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v457 = bic_r(v240, v243);
												v458 = any(&v457);
												if v458 {
													core::ptr::copy((v50 as u64) as *const u8, (v323 as u64) as *mut u8, 104);
													v570 = (((v325 as u64)) as *const u32).read_unaligned();
													v571 = (((v327 as u64)) as *const u32).read_unaligned();
													v581 = (((v51.wrapping_add(((v570.wrapping_add(v241.wrapping_mul(v571).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v582 = (v581 != 0u32);
													v583 = clt_r(v456, splat(3u32 as u32));
													v584 = ceq_r(v456, splat(1u32 as u32));
													v590 = and_r(v583, ceq_r(and_r(and_r(v584, splat(if ((v379 != 2u32)) { u32::MAX } else { 0 })), splat(if v582 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 2])));
													v591 = and_r(v457, v590);
													v592 = any(&v591);
													if v592 {
														'b126: {
															v596 = ceq_r(v456, splat(0u32 as u32));
															v597 = bic_r(v591, v596);
															v598 = v584;
															v599 = bic_r(v597, v598);
															v601 = (words2(bsl_r(v599, splat(4u32 as u32), splat(3u32 as u32)))[first(&v597) & 7] as u32);
															v603 = (words2(bsl_r(v597, splat(v601 as u32), splat(1u32 as u32)))[first(&v591) & 7] as u32);
															v604 = (fp as u64).wrapping_add(35072);
															core::ptr::copy((v50 as u64) as *const u8, (v323 as u64) as *mut u8, 104);
															v606 = (((v325 as u64)) as *const u32).read_unaligned();
															v607 = (((v327 as u64)) as *const u32).read_unaligned();
															ia82ab92d1af07ddf(cx, fp.wrapping_add(51712), v591, v51, v606.wrapping_add(v241.wrapping_mul(v607).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v603).wrapping_mul(128u32)));
															core::ptr::copy((v337 as u64) as *const u8, (v335 as u64) as *mut u8, 88);
															core::ptr::copy((v335 as u64) as *const u8, (v339 as u64) as *mut u8, 88);
															i812b80857b68b57e(cx, fp.wrapping_add(66560), v591, v339, 4294967295u32, v341);
															i800de2b5a2f01182(cx, fp.wrapping_add(66560), v591, v341);
															core::ptr::copy((v345 as u64) as *const u8, (v343 as u64) as *mut u8, 64);
															core::ptr::copy((v343 as u64) as *const u8, (v347 as u64) as *mut u8, 64);
															core::ptr::copy((v347 as u64) as *const u8, (v349 as u64) as *mut u8, 64);
															core::ptr::copy((v349 as u64) as *const u8, (v351 as u64) as *mut u8, 64);
															v623 = (fp as u64).wrapping_add(37120);
															core::ptr::copy((v351 as u64) as *const u8, (v623 as u64) as *mut u8, 64);
															core::ptr::copy((v623 as u64) as *const u8, (v604 as u64) as *mut u8, 64);
															v626 = (fp as u64).wrapping_add(39168);
															v627 = bic_r(v591, v598);
															v628 = any(&v627);
															if v628 {
																v631 = v603.wrapping_add(1u32);
																core::ptr::copy((v50 as u64) as *const u8, (v323 as u64) as *mut u8, 104);
																v633 = (((v325 as u64)) as *const u32).read_unaligned();
																v634 = (((v327 as u64)) as *const u32).read_unaligned();
																ia82ab92d1af07ddf(cx, fp.wrapping_add(51712), v627, v51, v633.wrapping_add(v241.wrapping_mul(v634).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v631).wrapping_mul(128u32)));
																core::ptr::copy((v337 as u64) as *const u8, (v335 as u64) as *mut u8, 88);
																core::ptr::copy((v335 as u64) as *const u8, (v339 as u64) as *mut u8, 88);
																i812b80857b68b57e(cx, fp.wrapping_add(66560), v627, v339, 4294967295u32, v341);
																i800de2b5a2f01182(cx, fp.wrapping_add(66560), v627, v341);
																core::ptr::copy((v345 as u64) as *const u8, (v343 as u64) as *mut u8, 64);
																core::ptr::copy((v343 as u64) as *const u8, (v347 as u64) as *mut u8, 64);
																core::ptr::copy((v347 as u64) as *const u8, (v349 as u64) as *mut u8, 64);
																core::ptr::copy((v349 as u64) as *const u8, (v351 as u64) as *mut u8, 64);
																v650 = (fp as u64).wrapping_add(41216);
																core::ptr::copy((v351 as u64) as *const u8, (v650 as u64) as *mut u8, 64);
																v652 = bsl_w(v627, splat64(v650 as u64), splat64(v604 as u64));
																v655 = v652;
																break 'b126;
															} else {
																v655 = splat64(v604 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v655); core::ptr::copy(f[first(&v591) & 7] as *const u8, (v626 as u64) as *mut u8, 64); }
														v658 = (words2(cne_r(v456, splat(1u32 as u32)))[first(&v591) & 7] != 0);
														v659 = i64e7adf599bf1d7a(cx, fp.wrapping_add(44032), v591, v604, v626, v658);
														v660 = i64e7adf599bf1d7a(cx, fp.wrapping_add(44032), v591, v322, v322, false);
														if ((v659 < v660)) {
															core::ptr::copy((v604 as u64) as *const u8, (v356 as u64) as *mut u8, 64);
															core::ptr::copy((v626 as u64) as *const u8, (v358 as u64) as *mut u8, 64);
															v666 = (words2(bsl_r(v627, splat(18u32 as u32), splat(0u32 as u32)))[first(&v591) & 7] as u32);
															v667 = bsl_r(v591, splat(v666 as u32), splat(0u32 as u32));
															v669 = (words2(bsl_r(v597, splat(1u32 as u32), splat(0u32 as u32)))[first(&v591) & 7] as u32);
															v670 = bsl_r(v591, splat(v669 as u32), splat(0u32 as u32));
															v671 = bsl_r(v591, splat(v603 as u32), splat(0u32 as u32));
															v674 = (words2(bsl_r(v627, splat(v603.wrapping_add(1u32) as u32), splat(0u32 as u32)))[first(&v591) & 7] as u32);
															v675 = bsl_r(v591, splat(v674 as u32), splat(0u32 as u32));
															(v425, v426, v427, v428, v429) = (v457, v667, v670, v671, v675);
															break 'b59;
														} else {
															(v425, v426, v427, v428, v429) = (v457, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v425, v426, v427, v428, v429) = (v457, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v425, v426, v427, v428, v429) = (v457, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v425, v426, v427, v428, v429) = (v240, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v425, v426, v427, v428, v429) = (v240, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v425, v426, v427, v428, v429) = (v240, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v430 = any(&v425);
								if v430 {
									(((a1.wrapping_add(((v247.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v426)[last(&v425)] as u32));
									(((a1.wrapping_add(((v247.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v427)[last(&v425)] as u32));
									v686 = v247.wrapping_add(8u32);
									v687 = (words2(v428)[first(&v425) & 7] as u32);
									v688 = i7b798cd87ae07b9e(cx, fp.wrapping_add(44032), v425, a1, v50, v686, v356, 0u32, v241, v687, 0u32, a2);
									v690 = ceq_r(v688, R([vdupq_n_u32(0); 2]));
									v691 = and_r(v425, v690);
									v692 = orr_r(v243, v691);
									v693 = bic_r(v425, v692);
									v694 = any(&v693);
									if v694 {
										'b100: {
											v697 = cne_r(v426, splat(0u32 as u32));
											v698 = v697;
											v699 = and_r(v693, v698);
											v700 = any(&v699);
											if v700 {
												v703 = v247.wrapping_add(72u32);
												v704 = (words2(v429)[first(&v699) & 7] as u32);
												v705 = i7b798cd87ae07b9e(cx, fp.wrapping_add(44032), v699, a1, v50, v703, v358, 0u32, v241, v704, 0u32, a2);
												v707 = bsl_r(v699, ceq_r(v705, R([vdupq_n_u32(0); 2])), v697);
												v710 = v707;
												break 'b100;
											} else {
												v710 = v697;
												break 'b100;
											}
										}
										v711 = v710;
										v712 = and_r(v693, v711);
										v713 = orr_r(v692, v712);
										(v256, v257, v258, v259) = (v713, v242, v377, v378);
										break 'b49;
									} else {
										(v256, v257, v258, v259) = (v692, v242, v377, v378);
										break 'b49;
									}
								} else {
									(v256, v257, v258, v259) = (v243, v242, v377, v378);
									break 'b49;
								}
							} else {
								(v256, v257, v258, v259) = (v243, v242, v244, v245);
								break 'b49;
							}
						}
					}
					v260 = bic_r(v240, v256);
					v261 = any(&v260);
					if v261 {
						v715 = v241.wrapping_add(1u32);
						if v261 {
							if ((v715 < v59)) {
								(v240, v241, v242, v243, v244, v245) = (v260, v715, v257, v256, v258, v259);
								continue 'l18;
							} else {
								v250 = v256;
								break 'b19;
							}
						} else {
							v250 = v256;
							break 'b19;
						}
					} else {
						v250 = v256;
						break 'b19;
					}
				}
			} else {
				v250 = v18;
				break 'b19;
			}
		}
		v251 = bic_r(v9, v250);
		v252 = any(&v251);
		if v252 {
			if v252 {
				if v73 {
					(v725, v726, v727) = (v251, 0u32, v250);
					'l62: loop {
						'b86: {
							v729 = v150.wrapping_add(v726.wrapping_mul(200u32));
							v730 = v729.wrapping_add(8u32);
							v731 = (fp as u64).wrapping_add(44032);
							if any(&v725) { core::ptr::copy((v50 as u64) as *const u8, (v731 as u64) as *mut u8, 104); }
							v733 = (fp as u64).wrapping_add(44080);
							v734 = (((base_on(&v725, (v733 as u64)) as u64)) as *const u32).read_unaligned();
							v735 = 2u32.wrapping_mul(v726);
							v738 = v734.wrapping_add(v735.wrapping_add(0u32).wrapping_mul(128u32));
							v739 = (fp as u64).wrapping_add(46592);
							ia82ab92d1af07ddf(cx, fp.wrapping_add(51712), v725, v51, v738);
							v741 = (fp as u64).wrapping_add(55296);
							if any(&v725) { core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 88); }
							v743 = (fp as u64).wrapping_add(51712);
							if any(&v725) { core::ptr::copy((v739 as u64) as *const u8, (v743 as u64) as *mut u8, 88); }
							v745 = (fp as u64).wrapping_add(54528);
							i812b80857b68b57e(cx, fp.wrapping_add(66560), v725, v743, 4294967295u32, v745);
							v747 = (fp as u64).wrapping_add(62464);
							i800de2b5a2f01182(cx, fp.wrapping_add(66560), v725, v745);
							v749 = (fp as u64).wrapping_add(79360);
							if any(&v725) { core::ptr::copy((v749 as u64) as *const u8, (v747 as u64) as *mut u8, 64); }
							v751 = (fp as u64).wrapping_add(64512);
							if any(&v725) { core::ptr::copy((v747 as u64) as *const u8, (v751 as u64) as *mut u8, 64); }
							v753 = (fp as u64).wrapping_add(44544);
							if any(&v725) { core::ptr::copy((v751 as u64) as *const u8, (v753 as u64) as *mut u8, 64); }
							v755 = (fp as u64).wrapping_add(49664);
							if any(&v725) { core::ptr::copy((v753 as u64) as *const u8, (v755 as u64) as *mut u8, 64); }
							v757 = (fp as u64).wrapping_add(13568);
							if any(&v725) { core::ptr::copy((v755 as u64) as *const u8, (v757 as u64) as *mut u8, 64); }
							v759 = ifc9822d15c6ae845(cx, fp.wrapping_add(44032), v725, a1, v50, v730, v757, 1u32, v726, 0u32, 0u32, a2);
							if ((!v759)) {
								v766 = orr_r(v727, v725);
								v770 = v766;
								break 'b86;
							} else {
								v768 = any(&v725);
								if v768 {
									v774 = v729.wrapping_add(72u32);
									core::ptr::copy((v50 as u64) as *const u8, (v731 as u64) as *mut u8, 104);
									v776 = (((v733 as u64)) as *const u32).read_unaligned();
									ia82ab92d1af07ddf(cx, fp.wrapping_add(51712), v725, v51, v776.wrapping_add(v735.wrapping_add(1u32).wrapping_mul(128u32)));
									core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 88);
									core::ptr::copy((v739 as u64) as *const u8, (v743 as u64) as *mut u8, 88);
									i812b80857b68b57e(cx, fp.wrapping_add(66560), v725, v743, 4294967295u32, v745);
									i800de2b5a2f01182(cx, fp.wrapping_add(66560), v725, v745);
									core::ptr::copy((v749 as u64) as *const u8, (v747 as u64) as *mut u8, 64);
									core::ptr::copy((v747 as u64) as *const u8, (v751 as u64) as *mut u8, 64);
									core::ptr::copy((v751 as u64) as *const u8, (v753 as u64) as *mut u8, 64);
									core::ptr::copy((v753 as u64) as *const u8, (v755 as u64) as *mut u8, 64);
									v789 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v755 as u64) as *const u8, (v789 as u64) as *mut u8, 64);
									v791 = ifc9822d15c6ae845(cx, fp.wrapping_add(44032), v725, a1, v50, v774, v789, 1u32, v726, 1u32, 0u32, a2);
									if ((!v791)) {
										v795 = orr_r(v727, v725);
										v770 = v795;
										break 'b86;
									} else {
										if v768 {
											v798 = v729.wrapping_add(136u32);
											v800 = v59.wrapping_add(v65).wrapping_add(v726);
											core::ptr::copy((v50 as u64) as *const u8, (v731 as u64) as *mut u8, 104);
											v802 = (fp as u64).wrapping_add(44072);
											v803 = (((v802 as u64)) as *const u32).read_unaligned();
											v804 = (fp as u64).wrapping_add(44128);
											v805 = (((v804 as u64)) as *const u32).read_unaligned();
											ia82ab92d1af07ddf(cx, fp.wrapping_add(51712), v725, v51, v803.wrapping_add(v800.wrapping_mul(v805).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)));
											core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 88);
											core::ptr::copy((v739 as u64) as *const u8, (v743 as u64) as *mut u8, 88);
											i812b80857b68b57e(cx, fp.wrapping_add(66560), v725, v743, 4294967295u32, v745);
											i800de2b5a2f01182(cx, fp.wrapping_add(66560), v725, v745);
											core::ptr::copy((v749 as u64) as *const u8, (v747 as u64) as *mut u8, 64);
											core::ptr::copy((v747 as u64) as *const u8, (v751 as u64) as *mut u8, 64);
											core::ptr::copy((v751 as u64) as *const u8, (v753 as u64) as *mut u8, 64);
											core::ptr::copy((v753 as u64) as *const u8, (v755 as u64) as *mut u8, 64);
											v821 = (fp as u64).wrapping_add(17664);
											core::ptr::copy((v755 as u64) as *const u8, (v821 as u64) as *mut u8, 64);
											v823 = ifc9822d15c6ae845(cx, fp.wrapping_add(44032), v725, a1, v50, v798, v821, 0u32, v800, 0u32, 0u32, a2);
											if ((!v823)) {
												v827 = orr_r(v727, v725);
												v770 = v827;
												break 'b86;
											} else {
												v770 = v727;
												break 'b86;
											}
										} else {
											v770 = v727;
											break 'b86;
										}
									}
								} else {
									v770 = v727;
									break 'b86;
								}
							}
						}
						v771 = bic_r(v725, v770);
						v772 = any(&v771);
						if v772 {
							v830 = v726.wrapping_add(1u32);
							if v772 {
								if ((v830 < v55)) {
									(v725, v726, v727) = (v771, v830, v770);
									continue 'l62;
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
}

/// `consolidate_open_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i71f17d83d4173407(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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

/// `wv_memo_counts`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i725d39fd1d3babd4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) {
	let mut v1: R<2>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v44: u32;
	let mut v50: bool;
	let mut v57: u32;
	let mut v59: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v91: u32;
	let mut v69: u32;
	let mut v67: u32;
	let mut v71: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v88: u32;
	let mut v86: u32;
	v1 = k;
	if ((a4 >= 64u32)) {
		return ;
	} else {
		if ((0u32 < a3)) {
			v27 = 0u32;
			'l5: loop {
				'b8: {
					v28 = a1.wrapping_add(324u64);
					v29 = (((v28 as u64)) as *const u32).read_unaligned();
					v36 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v29.wrapping_mul(v27).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v37 = (((v28 as u64)) as *const u32).read_unaligned();
					v44 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v37.wrapping_mul(v27).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v36.wrapping_shr(28u32 as u32) != a5)) {
						break 'b8;
					} else {
						if ((v44 == 4294967295u32)) {
							break 'b8;
						} else {
							'b17: {
								v57 = 336u32.wrapping_add(4480u32.wrapping_mul(v44));
								v59 = v57.wrapping_add(4u32.wrapping_mul(a4));
								v62 = a2.wrapping_add(((v59.wrapping_add(424u32) as u64)));
								v63 = (((v62 as u64)) as *const u32).read_unaligned();
								if ((v63 == 4294967295u32)) {
									v69 = v63;
									break 'b17;
								} else {
									v67 = v63.wrapping_add(1u32);
									v69 = v67;
									break 'b17;
								}
							}
							(((v62 as u64)) as *mut u32).write_unaligned(v69);
							v71 = i616bb776cb8903df(cx, fp.wrapping_add(3584), v1, a0, a1, v27, a4);
							if ((!v71)) {
								'b24: {
									v76 = a2.wrapping_add(((v59.wrapping_add(680u32) as u64)));
									v77 = (((v76 as u64)) as *const u32).read_unaligned();
									v78 = (v77 as u64);
									v81 = v78.wrapping_add(((((v36 & 268435455u32)) as u64)));
									if ((v81 > 4294967295u64)) {
										v88 = 4294967295u32;
										break 'b24;
									} else {
										v86 = (v81 as u32);
										v88 = v86;
										break 'b24;
									}
								}
								(((v76 as u64)) as *mut u32).write_unaligned(v88);
								break 'b8;
							} else {
								break 'b8;
							}
						}
					}
				}
				v50 = any(&v1);
				if v50 {
					v91 = v27.wrapping_add(1u32);
					if v50 {
						if ((v91 < a3)) {
							v27 = v91;
							continue 'l5;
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

/// `kept_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i72ae87bd3e814959(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<4>, a5: R<2>, a6: u64, a7: R<2>, a8: u64, a9: R<2>, a10: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v50: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v78: R<2>;
	let mut v82: bool;
	let mut v134: R<2>;
	let mut v84: u32;
	let mut v89: R<2>;
	let mut v91: u64;
	let mut v92: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v105: u32;
	let mut v125: R<2>;
	let mut v132: R<2>;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a1 as u64)) as *const u32).read_unaligned();
	v24 = fla((fp as u64).wrapping_add(8192), 376);
	v25 = fla((fp as u64).wrapping_add(40192), 376);
	v26 = (fp as u64).wrapping_add(52224);
	i88870a30583ce648(cx, fp.wrapping_add(76800), v2, a0, v22);
	v28 = (fp as u64).wrapping_add(94720);
	core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 376);
	cpy(at((fp as u64).wrapping_add(40192), iota(0), 376), [(v26 as u64); 8], &v2, 376);
	v31 = fla((fp as u64).wrapping_add(40496), 376);
	stj_u32(v2, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(40496)).wrapping_add(j as u64 * 376)) as *mut u8);
	v33 = fla((fp as u64).wrapping_add(40472), 376);
	stj_u64(v2, splat64(((a2 as u64)) as u64), |j| (((fp as u64).wrapping_add(40472)).wrapping_add(j as u64 * 376)) as *mut u8);
	v36 = fla((fp as u64).wrapping_add(40456), 376);
	stj_u64(v2, a4, |j| (((fp as u64).wrapping_add(40456)).wrapping_add(j as u64 * 376)) as *mut u8);
	v38 = fla((fp as u64).wrapping_add(64512), 376);
	cpyb((fp as u64).wrapping_add(64512), (fp as u64).wrapping_add(40192), &v2, 376);
	v40 = fla((fp as u64).wrapping_add(20224), 376);
	cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(64512), &v2, 376);
	cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20224), &v2, 376);
	v43 = i299de39ca2e47a90(cx, fp.wrapping_add(33792), v2, v24);
	(v45, v46, v47) = (v2, v43, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v48 = any(&v45);
			if v48 {
				v53 = cne_r(v46, splat(4294967295u32 as u32));
				v54 = and_r(v45, v53);
				v55 = any(&v54);
				if v55 {
					'b9: {
						v58 = i168adf9b5494baf1(cx, fp.wrapping_add(40448), v54, a0, splat(v23 as u32), v46);
						v59 = v58;
						v60 = and_r(v54, v59);
						v61 = any(&v60);
						if v61 {
							v64 = i168adf9b5494baf1(cx, fp.wrapping_add(40448), v60, a0, splat(v22 as u32), v46);
							v65 = bsl_r(v60, v64, v58);
							v68 = v65;
							break 'b9;
						} else {
							v68 = v58;
							break 'b9;
						}
					}
					'b14: {
						v70 = ceq_r(v68, R([vdupq_n_u32(0); 2]));
						v71 = and_r(v54, v70);
						v72 = bic_r(v54, v71);
						v73 = any(&v72);
						if v73 {
							'b17: {
								if ((a6 != 0u64)) {
									'b22: {
										if v73 {
											if ((0u32 < a3)) {
												v84 = 0u32;
												'l25: loop {
													v85 = add_r(a7, v47);
													v86 = ia4308b50906eeef5(cx, fp.wrapping_add(33792), v72, a0, splat(v22 as u32), v46, splat(v84 as u32));
													id97c77068fe33fd1(cx, fp.wrapping_add(33792), v72, a6, v85, v84, v86);
													if v73 {
														v105 = v84.wrapping_add(1u32);
														if v73 {
															if ((v105 < a3)) {
																v84 = v105;
																continue 'l25;
															} else {
																break 'b22;
															}
														} else {
															break 'b22;
														}
													} else {
														break 'b22;
													}
												}
											} else {
												break 'b22;
											}
										} else {
											break 'b22;
										}
									}
									v89 = add_r(a7, v47);
									v91 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v92 = mul_r(splat(4u32 as u32), v89);
									{ let i = words2(v92); stj_u32(v72, a5, |j| ((0u64.wrapping_add((v91 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ia670c5e0693b20f1(cx, fp.wrapping_add(35328), v72, a6, v89, a5);
									break 'b17;
								} else {
									break 'b17;
								}
							}
							'b26: {
								v82 = (a8 != 0u64);
								if v82 {
									v115 = bsl_r(v72, ceq_r(a5, splat(a10 as u32)), splat(if v82 { u32::MAX } else { 0 }));
									v118 = v115;
									break 'b26;
								} else {
									v118 = splat(if v82 { u32::MAX } else { 0 });
									break 'b26;
								}
							}
							'b33: {
								v119 = v118;
								v120 = and_r(v72, v119);
								v121 = any(&v120);
								if v121 {
									v125 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(a9, v47)));
									{ let i = words2(v125); stj_u64(v120, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b33;
								} else {
									break 'b33;
								}
							}
							v132 = bsl_r(v72, add_r(v47, splat(1u32 as u32)), v47);
							v78 = v132;
							break 'b14;
						} else {
							v78 = v47;
							break 'b14;
						}
					}
					if v55 {
						v134 = i299de39ca2e47a90(cx, fp.wrapping_add(33792), v54, v24);
						(v45, v46, v47) = (v54, v134, v78);
						continue 'l1;
					} else {
						v50 = v78;
						break 'b6;
					}
				} else {
					v50 = v47;
					break 'b6;
				}
			} else {
				v50 = v47;
				break 'b6;
			}
		}
		return v50;
	}
}

/// `k0_doc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i72e6a747d7a2e07b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v29: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	v1 = k;
	v15 = 8u32.wrapping_mul(a3);
	v21 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v23 = if4efe24dd03617c6(cx, fp.wrapping_add(17920), v1, a0, ((v21 as u32)));
	v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v35 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = if4efe24dd03617c6(cx, fp.wrapping_add(17920), v1, a0, ((v35 as u32)));
	v43 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v55 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = if4efe24dd03617c6(cx, fp.wrapping_add(17920), v1, a0, ((v55 as u32)));
	v58 = (fp as u64).wrapping_add(19712);
	(((v58 as u64)) as *mut u64).write_unaligned(v23.wrapping_add(((v29 as u64))));
	v62 = (fp as u64).wrapping_add(19720);
	(((v62 as u64)) as *mut u64).write_unaligned(v37.wrapping_add(((v43 as u64))));
	v66 = (fp as u64).wrapping_add(19728);
	(((v66 as u64)) as *mut u64).write_unaligned(v57);
	v68 = (fp as u64).wrapping_add(19736);
	(((v68 as u64)) as *mut u64).write_unaligned(a2);
	v70 = (fp as u64).wrapping_add(19744);
	(((v70 as u64)) as *mut u64).write_unaligned(0u64);
	v72 = (((v62 as u64)) as *const u64).read_unaligned();
	i1b834f4bf2fbfc2c(cx, fp.wrapping_add(31232), v1, v72, v49, v58.wrapping_add(40u64));
	v75 = (fp as u64).wrapping_add(25600);
	core::ptr::copy((v58 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v77 = (fp as u64).wrapping_add(6400);
	core::ptr::copy((v75 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v79 = (fp as u64).wrapping_add(12288);
	core::ptr::copy((v77 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	return ;
}

/// `wave_retract_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i72f8bcca2dd7eff5(cx: Cx) {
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
	i6b957ce542222d64(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `named_blocks_named_blocks_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7310d1d4fbf6df5c(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v107: R<2>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: u32;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v124: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v121: R<2>;
	let mut v146: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v144: u32;
	let mut v149: u32;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v283: u64;
	let mut v156: R<4>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v168: u32;
	let mut v169: R<2>;
	let mut v170: u32;
	let mut v171: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<4>;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v213: bool;
	let mut v215: u32;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v235: u64;
	let mut v285: u64;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v240: R<2>;
	let mut v246: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: u64;
	let mut v259: u32;
	let mut v260: R<4>;
	let mut v262: R<2>;
	let mut v268: R<4>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v248: u32;
	let mut v275: u32;
	v6 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(8704);
	v56 = (fp as u64).wrapping_add(14336);
	i37f034e2b89f9f23(cx, fp.wrapping_add(28160), v6);
	v58 = (fp as u64).wrapping_add(45056);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = ic2c17aa8155b9af3(cx, fp.wrapping_add(28160), v6, a29);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v65 = ib9bd12cf59c960a7(cx, fp.wrapping_add(28160), v6, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v81 = a29.wrapping_sub(v65);
			v83 = ceq_r(a30, splat(0u32 as u32));
			v84 = and_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v87 = a27.wrapping_add(0u64);
					v92 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v93 = (v81 >= v92);
					if v93 {
						v107 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v104 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v105 = (v104 != 0u32);
							if v105 {
								v120 = splat(if v105 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v116 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v118 = bsl_r(v84, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
								v120 = v118;
								break 'b13;
							}
						}
						v121 = bsl_r(v84, v120, splat(if v93 { u32::MAX } else { 0 }));
						v107 = v121;
						break 'b8;
					}
				}
				v108 = v107;
				v109 = bic_r(v84, v108);
				v111 = (words2(bsl_r(v109, splat(0u32 as u32), splat(1u32 as u32)))[first(&v84) & 7] as u32);
				(((v87 as u64)) as *mut u32).write_unaligned(v111);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v98 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v99 = (v98 != 0u32);
		if v99 {
			return ;
		} else {
			'b16: {
				v124 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v72 as u64) as *const u8, (v124 as u64) as *mut u8, 40);
				v127 = (((v69.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v128 = if4efe24dd03617c6(cx, fp.wrapping_add(28160), v6, v55, v127);
				v130 = (((v69.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v131 = if4efe24dd03617c6(cx, fp.wrapping_add(28160), v6, v55, v130);
				v132 = (((v124 as u64)) as *const u64).read_unaligned();
				v133 = (v132 as u32);
				v134 = (fp as u64).wrapping_add(28160);
				core::ptr::copy((v55 as u64) as *const u8, (v134 as u64) as *mut u8, 176);
				if ((v133 == 4294967295u32)) {
					v146 = 0u32;
					break 'b16;
				} else {
					v139 = (fp as u64).wrapping_add(34048);
					i103490caf0103824(cx, fp.wrapping_add(37376), v6, v134, v133);
					v141 = (fp as u64).wrapping_add(46080);
					core::ptr::copy((v141 as u64) as *const u8, (v139 as u64) as *mut u8, 80);
					v144 = (((v139.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v146 = v144;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v146)) {
					(v149, v150, v151) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
					'l19: loop {
						'b23: {
							v152 = add_r(splat(v149 as u32), a30);
							v153 = fla((fp as u64).wrapping_add(24320), 4);
							v283 = (fp as u64).wrapping_add(24320);
							zrow((fp as u64).wrapping_add(24320), &v6, 12);
							{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v6, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v156 = fla((fp as u64).wrapping_add(24448), 4);
							{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24448)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v6, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24448)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v158 = fla((fp as u64).wrapping_add(24576), 4);
							{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v6, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v160 = clt_r(v152, splat(v146 as u32));
							v161 = v160;
							v162 = and_r(v6, v161);
							v163 = any(&v162);
							if v163 {
								v175 = i39c3922cbd18c70b(cx, fp.wrapping_add(28160), v162, v55, v133, v152);
								v176 = bsl_r(v162, v175, v160);
								v179 = v176;
								break 'b23;
							} else {
								v179 = v160;
								break 'b23;
							}
						}
						'b26: {
							v180 = v179;
							v181 = and_r(v6, v180);
							v182 = any(&v181);
							if v182 {
								v184 = i5bd3390c6c0d5b46(cx, fp.wrapping_add(28160), v181, splat64(v55 as u64), splat64(v124 as u64), v152, v283);
								v185 = bsl_r(v181, v184, splat(0u32 as u32));
								v188 = v185;
								break 'b26;
							} else {
								v188 = splat(0u32 as u32);
								break 'b26;
							}
						}
						'b30: {
							v189 = and_r(v188, splat(1u32 as u32));
							v192 = add_r(v189, and_r(R(core::array::from_fn(|r| vshlq_u32(v188.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v195 = add_r(v192, and_r(R(core::array::from_fn(|r| vshlq_u32(v188.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v198 = and_r(v179, cne_r(and_r(v188, splat(3u32 as u32)), splat(3u32 as u32)));
							v199 = fla((fp as u64).wrapping_add(25856), 8);
							v200 = fla((fp as u64).wrapping_add(26112), 8);
							ib9044d1bbeaeff39(cx, fp.wrapping_add(28160), v6, v195, a30, a31, a27);
							v202 = fla((fp as u64).wrapping_add(31232), 8);
							cpyb((fp as u64).wrapping_add(26112), (fp as u64).wrapping_add(31232), &v6, 8);
							cpyb((fp as u64).wrapping_add(25856), (fp as u64).wrapping_add(26112), &v6, 8);
							v205 = fla((fp as u64).wrapping_add(26368), 8);
							v206 = v198;
							v207 = bic_r(v6, v206);
							v208 = bsl_r(v207, splat(0u32 as u32), splat(1u32 as u32));
							v209 = fla((fp as u64).wrapping_add(26624), 8);
							ib9044d1bbeaeff39(cx, fp.wrapping_add(28160), v6, v208, a30, a31, a27);
							cpyb((fp as u64).wrapping_add(26624), (fp as u64).wrapping_add(31232), &v6, 8);
							cpyb((fp as u64).wrapping_add(26368), (fp as u64).wrapping_add(26624), &v6, 8);
							v213 = any(&v6);
							if v213 {
								(v215, v216) = (0u32, splat(0u32 as u32));
								'l29: loop {
									'b35: {
										v220 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v188.0[r], vdupq_n_s32(-(((v215 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
										v221 = and_r(v6, v220);
										v222 = any(&v221);
										if v222 {
											v229 = ld_u32(((fp as u64).wrapping_add(25856)) as *const u8, iota(0), 8);
											v230 = add_r(v150, v229);
											v232 = bsl_r(v221, add_r(v216, splat(1u32 as u32)), v216);
											v233 = add_r(v230, v216);
											v235 = ((v215 as u64)).wrapping_mul(4u64);
											v285 = v235.wrapping_shl(5u64 as u32);
											v237 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320).wrapping_add((v285 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
											v238 = cat_w(v237, R([vdupq_n_u32(0); 2]));
											v240 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v233));
											{ let i = words2(v240); stj_u64(v221, v238, |j| ((0u64.wrapping_add((v128 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v246 = v232;
											break 'b35;
										} else {
											v246 = v216;
											break 'b35;
										}
									}
									if v213 {
										v248 = v215.wrapping_add(1u32);
										if v213 {
											if ((v248 < 3u32)) {
												(v215, v216) = (v248, v246);
												continue 'l29;
											} else {
												break 'b30;
											}
										} else {
											break 'b30;
										}
									} else {
										break 'b30;
									}
								}
							} else {
								break 'b30;
							}
						}
						'b36: {
							v224 = and_r(v6, v206);
							v225 = any(&v224);
							if v225 {
								v256 = ld_u32(((fp as u64).wrapping_add(26368)) as *const u8, iota(0), 8);
								v257 = add_r(v151, v256);
								v258 = (fp as u64).wrapping_add(21012);
								v259 = (((v258 as u64)) as *const u32).read_unaligned();
								v260 = ie86b9a480c4ed17b(cx, fp.wrapping_add(28160), v224, v55, v133, v152, v259);
								v262 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v257));
								{ let i = words2(v262); stj_u64(v224, v260, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b36;
							} else {
								break 'b36;
							}
						}
						v268 = fla((fp as u64).wrapping_add(25860), 8);
						v269 = ld_u32(((fp as u64).wrapping_add(25860)) as *const u8, iota(0), 8);
						v270 = add_r(v150, v269);
						v271 = fla((fp as u64).wrapping_add(26372), 8);
						v272 = ld_u32(((fp as u64).wrapping_add(26372)) as *const u8, iota(0), 8);
						v273 = add_r(v151, v272);
						if v213 {
							v275 = v149.wrapping_add(a31);
							if v213 {
								if ((v275 < v146)) {
									(v149, v150, v151) = (v275, v270, v273);
									continue 'l19;
								} else {
									(v165, v166) = (v270, v273);
									break 'b20;
								}
							} else {
								(v165, v166) = (v270, v273);
								break 'b20;
							}
						} else {
							(v165, v166) = (v270, v273);
							break 'b20;
						}
					}
				} else {
					(v165, v166) = (splat(0u32 as u32), splat(0u32 as u32));
					break 'b20;
				}
			}
			v168 = (words2(v165)[first(&v6) & 7] as u32);
			v169 = iadd91fa55c24dae8(cx, fp.wrapping_add(28160), v6, v128, v168, a30, a31, a27);
			v170 = (words2(v166)[first(&v6) & 7] as u32);
			v171 = iadd91fa55c24dae8(cx, fp.wrapping_add(28160), v6, v131, v170, a30, a31, a27);
			return ;
		}
	}
}

/// `enc_raw`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i73773d7d5b2eb750(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v172: R<4>;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: R<4>;
	let mut v5: R<2>;
	let mut v8: i64;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v167: R<2>;
	let mut v169: R<4>;
	'b3: {
		v0 = k;
		v172 = fla((fp as u64).wrapping_add(0), 4);
		v173 = (fp as u64).wrapping_add(0);
		v174 = a1.wrapping_sub(v173);
		v175 = add64(v172, splat64(v174 as u64));
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0i64;
		v22 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
		v24 = ceq_r(v22, splat(0u32 as u32));
		v25 = and_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			v29 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r))));
			v30 = add_r(v29, a2);
			v32 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r))));
			v33 = if5d0d0ced146a1e3(cx, fp.wrapping_add(13312), v25, a0, v30, v32);
			(v36, v37) = (v25, v33);
			break 'b3;
		} else {
			(v36, v37) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v0, v36);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
				v43 = ceq_r(v41, splat(1u32 as u32));
				v44 = and_r(v38, v43);
				v45 = any(&v44);
				if v45 {
					v50 = add64(v175, splat64(384u64 as u64));
					v51 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
					v53 = lda_u64(add64(a0, splat64(248u64 as u64)), v44);
					v55 = lda_u32(add64(a0, splat64(352u64 as u64)), v44);
					v57 = lda_u32(add64(a0, splat64(332u64 as u64)), v44);
					v58 = add_r(v57, v51);
					v59 = add64(a0, splat64(312u64 as u64));
					v60 = lda_u32(v59, v44);
					v67 = lda_u32_o(add64(v53, cat_w(add_r(v55, mul_r(splat(4u32 as u32), add_r(mul_r(v58, v60), a2))), R([vdupq_n_u32(0); 2]))), v44);
					v68 = lda_u32(v59, v44);
					v69 = bsl_r(v44, { let w0 = words2(v67); let w1 = words2(v68); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
					v71 = lda_u64(add64(a0, splat64(216u64 as u64)), v44);
					v72 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
					v73 = i4a784940ba2dc954(cx, fp.wrapping_add(13312), v44, v71, v72);
					v74 = if5d0d0ced146a1e3(cx, fp.wrapping_add(13312), v44, a0, v69, v73);
					v75 = bsl_w(v44, v74, v37);
					v76 = orr_r(v36, v44);
					(v79, v80) = (v76, v75);
					break 'b9;
				} else {
					(v79, v80) = (v36, v37);
					break 'b9;
				}
			}
			v81 = bic_r(v38, v79);
			v82 = any(&v81);
			if v82 {
				'b14: {
					v84 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
					v86 = ceq_r(v84, splat(2u32 as u32));
					v87 = and_r(v81, v86);
					v88 = any(&v87);
					if v88 {
						v92 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
						v94 = lda_u64(add64(a0, splat64(248u64 as u64)), v87);
						v96 = lda_u32(add64(a0, splat64(352u64 as u64)), v87);
						v98 = lda_u32(add64(a0, splat64(332u64 as u64)), v87);
						v99 = add_r(v98, v92);
						v100 = add64(a0, splat64(312u64 as u64));
						v101 = lda_u32(v100, v87);
						v108 = lda_u32_o(add64(v94, cat_w(add_r(v96, mul_r(splat(4u32 as u32), add_r(mul_r(v99, v101), a2))), R([vdupq_n_u32(0); 2]))), v87);
						v109 = lda_u32(v100, v87);
						v112 = bsl_w(v87, cat_w(bsl_r(v87, { let w0 = words2(v108); let w1 = words2(v109); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), R([vdupq_n_u32(0); 2])), v80);
						v113 = orr_r(v79, v87);
						(v116, v117) = (v113, v112);
						break 'b14;
					} else {
						(v116, v117) = (v79, v80);
						break 'b14;
					}
				}
				v118 = bic_r(v81, v116);
				v119 = any(&v118);
				if v119 {
					'b19: {
						v121 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
						v123 = ceq_r(v121, splat(3u32 as u32));
						v124 = and_r(v118, v123);
						v125 = any(&v124);
						if v125 {
							v129 = lda_u64(add64(a0, splat64(248u64 as u64)), v124);
							v131 = lda_u32(add64(a0, splat64(304u64 as u64)), v124);
							v133 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
							v135 = lda_u32(add64(a0, splat64(312u64 as u64)), v124);
							v142 = lda_u64_o(add64(v129, cat_w(add_r(v131, mul_r(splat(8u32 as u32), add_r(mul_r(v133, v135), a2))), R([vdupq_n_u32(0); 2]))), v124);
							v143 = bsl_w(v124, v142, v117);
							v144 = orr_r(v116, v124);
							(v147, v148) = (v144, v143);
							break 'b19;
						} else {
							(v147, v148) = (v116, v117);
							break 'b19;
						}
					}
					v149 = bic_r(v118, v147);
					v150 = any(&v149);
					if v150 {
						v153 = lda_u64(add64(a0, splat64(248u64 as u64)), v149);
						v155 = lda_u32(add64(a0, splat64(300u64 as u64)), v149);
						v157 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
						v159 = lda_u32(add64(a0, splat64(312u64 as u64)), v149);
						v167 = lda_u32_o(add64(v153, cat_w(add_r(v155, mul_r(splat(4u32 as u32), add_r(mul_r(v157, add_r(v159, splat(1u32 as u32))), a2))), R([vdupq_n_u32(0); 2]))), v149);
						v169 = bsl_w(v149, cat_w(v167, R([vdupq_n_u32(0); 2])), v148);
						v48 = v169;
						break 'b8;
					} else {
						v48 = v148;
						break 'b8;
					}
				} else {
					v48 = v117;
					break 'b8;
				}
			} else {
				v48 = v80;
				break 'b8;
			}
		} else {
			v48 = v37;
			break 'b8;
		}
	}
	return v48;
}

