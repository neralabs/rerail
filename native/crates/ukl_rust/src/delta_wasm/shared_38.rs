//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `phase_pstarts`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7745b22e4d7f9dd1(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v8 = lda_u64(a1, v0);
		v10 = lda_u32(add64(a1, splat64(52u64 as u64)), v0);
		v14 = add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ieaae42507828386b(cx, fp.wrapping_add(9728), v17, a0, a1, a2);
			v22 = ieaae42507828386b(cx, fp.wrapping_add(9728), v17, a0, a1, sub_r(a2, splat(1u32 as u32)));
			v24 = bsl_r(v17, ne64(v20, v22), v15);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v15;
			break 'b3;
		}
	}
	v28 = v27;
	v29 = bic_r(v0, v28);
	sta_u32_o(v14, v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)));
	return ;
}

/// `text_same`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7748263bcebfb630(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v14: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v44: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v14 = false;
	v15 = fla((fp as u64).wrapping_add(1536), 40);
	v16 = fla((fp as u64).wrapping_add(8448), 40);
	cpy(at((fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v1, 24);
	v19 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v1);
	v20 = fla((fp as u64).wrapping_add(9728), 40);
	v21 = add64(v20, splat64(0u64 as u64));
	v22 = add64(v16, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v1, 24);
	v24 = add64(v20, splat64(24u64 as u64));
	stj_u32(v1, v19, |j| (((fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v26 = add64(v20, splat64(28u64 as u64));
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v28 = add64(v20, splat64(32u64 as u64));
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v30 = add64(v20, splat64(36u64 as u64));
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v32 = fla((fp as u64).wrapping_add(2816), 40);
	cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(2816), &v1, 40);
	v35 = fla((fp as u64).wrapping_add(4096), 40);
	cpy(at((fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v38 = lda_u32_o(add64(a1, splat64(8u64 as u64)), v1);
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v1, 24);
	stj_u32(v1, v38, |j| (((fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v44 = fla((fp as u64).wrapping_add(5376), 40);
	cpyb((fp as u64).wrapping_add(5376), (fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(5376), &v1, 40);
	(v48, v49, v50) = (v1, splat(if v14 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v51 = i1417db1e4c4d858c(cx, fp.wrapping_add(7680), v48, v15);
		v52 = i1417db1e4c4d858c(cx, fp.wrapping_add(7680), v48, v35);
		v54 = cne_r(v51, v52);
		v55 = and_r(v48, v54);
		v56 = bsl_r(v55, splat(if false { u32::MAX } else { 0 }), v49);
		v57 = orr_r(v50, v55);
		v58 = bic_r(v48, v57);
		v60 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v51.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v61 = and_r(v58, v60);
		v63 = bsl_r(v61, ceq_r(v51, splat((-1i64 as i32) as u32)), v56);
		v64 = orr_r(v57, v61);
		v65 = bic_r(v48, v64);
		v66 = any(&v65);
		if v66 {
			(v48, v49, v50) = (v65, v63, v64);
			continue 'l1;
		} else {
			return v63;
		}
	}
}

/// `names_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i775bb3ccec6f2ba4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v19: u64;
	let mut v21: R<4>;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v63: R<4>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v76: R<2>;
	let mut v86: R<2>;
	'b5: {
		v1 = k;
		v14 = i16be3bd6569fe594(cx, fp.wrapping_add(6656), v1, a0, a1);
		v15 = and_r(v14, splat(65535u32 as u32));
		v16 = fla((fp as u64).wrapping_add(768), 56);
		v17 = fla((fp as u64).wrapping_add(6144), 24);
		zrob((fp as u64).wrapping_add(6144), &v1, 24);
		v19 = (((a0 as u64)) as *const u64).read_unaligned();
		stj_u64(v1, splat64(v19 as u64), |j| (((fp as u64).wrapping_add(6144)).wrapping_add(j as u64 * 24)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(6152), 24);
		v22 = a0.wrapping_add(8u64);
		v23 = (((v22 as u64)) as *const u64).read_unaligned();
		v24 = a0.wrapping_add(40u64);
		v25 = (((v22 as u64)) as *const u64).read_unaligned();
		v26 = i1849e7ba134dc3c5(cx, fp.wrapping_add(8192), v1, v23, v24, v25, a1);
		stj_u32(v1, v26, |j| (((fp as u64).wrapping_add(6152)).wrapping_add(j as u64 * 24)) as *mut u8);
		v28 = fla((fp as u64).wrapping_add(6156), 24);
		v29 = (((v22 as u64)) as *const u64).read_unaligned();
		v30 = (((v22 as u64)) as *const u64).read_unaligned();
		v31 = i5158f27d5c6040a6(cx, fp.wrapping_add(8192), v1, v29, v24, v30, a1);
		stj_u32(v1, v31, |j| (((fp as u64).wrapping_add(6156)).wrapping_add(j as u64 * 24)) as *mut u8);
		v33 = fla((fp as u64).wrapping_add(6160), 24);
		stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(6160)).wrapping_add(j as u64 * 24)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(7168), 24);
		cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(6144), &v1, 24);
		v37 = fla((fp as u64).wrapping_add(2560), 24);
		cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(7168), &v1, 24);
		cpy(at((fp as u64).wrapping_add(768), iota(0), 56), at((fp as u64).wrapping_add(2560), iota(0), 24), &v1, 24);
		v40 = fla((fp as u64).wrapping_add(817), 56);
		v41 = ceq_r(v15, splat(41u32 as u32));
		stj_u8(v1, and_r(orr_r(v41, ceq_r(v15, splat(42u32 as u32))), splat(1)), |j| (((fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v45 = fla((fp as u64).wrapping_add(816), 56);
		v46 = cne_r(ld_u8(((fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v47 = v46;
		v48 = bic_r(v1, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = cge_r(v15, splat(51u32 as u32));
				v52 = v51;
				v53 = and_r(v48, v52);
				v54 = any(&v53);
				if v54 {
					'b9: {
						v66 = i16be3bd6569fe594(cx, fp.wrapping_add(7680), v53, a0, a1);
						v69 = ceq_r(cne_r(and_r(v66, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
						v70 = v69;
						v71 = and_r(v53, v70);
						v72 = any(&v71);
						if v72 {
							v78 = (((v22 as u64)) as *const u64).read_unaligned();
							v79 = (((v22 as u64)) as *const u64).read_unaligned();
							v80 = i99afc77f97dfd159(cx, fp.wrapping_add(6656), v71, v78, v24, v79, a1);
							v82 = bsl_r(v71, ceq_r(v80, splat(4294967295u32 as u32)), v69);
							v85 = v82;
							break 'b9;
						} else {
							v85 = v69;
							break 'b9;
						}
					}
					v86 = bsl_r(v53, v85, v51);
					v75 = v86;
					break 'b8;
				} else {
					v75 = v51;
					break 'b8;
				}
			}
			v76 = bsl_r(v48, v75, v46);
			v57 = v76;
			break 'b5;
		} else {
			v57 = v46;
			break 'b5;
		}
	}
	stj_u8(v1, and_r(v57, splat(1)), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v59 = fla((fp as u64).wrapping_add(818), 56);
	v61 = i5a6a32b4761a3ca6(cx, fp.wrapping_add(5632), v1, splat64(a0 as u64), a1, add64(v16, splat64(24u64 as u64)));
	stj_u8(v1, and_r(v61, splat(1)), |j| (((fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v63 = fla((fp as u64).wrapping_add(3584), 56);
	cpyb((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(768), &v1, 56);
	return ;
}

/// `phase_seal`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i775f65622c72d792(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v15: R<2>;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: bool;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v42: u64;
	let mut v48: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v61: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v72: u32;
	let mut v73: u32;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v95: u32;
	let mut v98: u64;
	let mut v101: u64;
	let mut v104: u64;
	let mut v107: u32;
	let mut v110: u32;
	let mut v113: u64;
	let mut v115: u32;
	let mut v117: u32;
	let mut v122: u32;
	'b5: {
		v15 = k;
		v27 = (((a1 as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = (v33 == 0u32);
		if v34 {
			'b6: {
				v36 = (fp as u64).wrapping_add(10240);
				ib4e394bd5cb304a5(cx, fp.wrapping_add(18944), v15, a0, a2);
				v38 = (fp as u64).wrapping_add(36352);
				core::ptr::copy((v38 as u64) as *const u8, (v36 as u64) as *mut u8, 248);
				v40 = idd8a580b2fa58429(cx, fp.wrapping_add(18944), v15, v36);
				v42 = (((a2.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
				v48 = (((a2.wrapping_add(((((((v42 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(v40);
				(((a2.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(v48);
				v53 = a2.wrapping_add(368u64);
				v55 = (((a2.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
				v61 = (((a2.wrapping_add(((((((v55 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((v53 as u64)) as *mut u32).write_unaligned(v61);
				v63 = a2.wrapping_add(376u64);
				v64 = v27.wrapping_add(40u64);
				v65 = (((v64 as u64)) as *const u64).read_unaligned();
				(((v63 as u64)) as *mut u64).write_unaligned(v65);
				v67 = a2.wrapping_add(384u64);
				v68 = (((v64 as u64)) as *const u64).read_unaligned();
				if ((v29 != 4294967295u32)) {
					v76 = if4efe24dd03617c6(cx, fp.wrapping_add(18944), v15, a0, v29);
					v78 = (((v76.wrapping_add(384u64) as u64)) as *const u64).read_unaligned();
					v81 = v78;
					break 'b6;
				} else {
					v81 = 0u64;
					break 'b6;
				}
			}
			(((v67 as u64)) as *mut u64).write_unaligned(v68.wrapping_add(v81));
			(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(2u32);
			(v72, v73) = (v40, v48);
			break 'b5;
		} else {
			(v72, v73) = (0u32, 0u32);
			break 'b5;
		}
	}
	if ((a3 == 0u64)) {
		return ;
	} else {
		'b11: {
			(((a3.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(56u64);
			v90 = a3.wrapping_add(328u64);
			(((v90 as u64)) as *mut u64).write_unaligned(((v33 as u64)));
			v93 = a3.wrapping_add(336u64);
			v95 = (((v27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			(((v93 as u64)) as *mut u64).write_unaligned(((v95 as u64)));
			v98 = a3.wrapping_add(344u64);
			(((v98 as u64)) as *mut u64).write_unaligned(((v72 as u64)));
			v101 = a3.wrapping_add(352u64);
			(((v101 as u64)) as *mut u64).write_unaligned(((v73 as u64)));
			v104 = a3.wrapping_add(360u64);
			if v34 {
				v107 = i85c7a8702330c978(cx, fp.wrapping_add(18944), v15, a0, v29, v72.wrapping_add(v73));
				v110 = v107;
				break 'b11;
			} else {
				v110 = 0u32;
				break 'b11;
			}
		}
		'b14: {
			(((v104 as u64)) as *mut u64).write_unaligned(((v110 as u64)));
			v113 = a3.wrapping_add(368u64);
			v115 = (((v31.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v117 = (((v31.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v115 < v117)) {
				v122 = v115;
				break 'b14;
			} else {
				v122 = v117;
				break 'b14;
			}
		}
		(((v113 as u64)) as *mut u64).write_unaligned(((v122 as u64)));
		return ;
	}
}

/// `wv_xprobe`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i777853eb53fb8acc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: bool;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v104: bool;
	let mut v116: u32;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	v2 = k;
	v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v19, v20, v21, v22, v23, v24, v25) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v26 = any(&v19);
			if v26 {
				v54 = add_r(a1, splat(8u32 as u32));
				v57 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v19, v54), 1);
				v58 = clt_r(splat(v20 as u32), v57);
				v61 = and_r(v58, clt_r(v21, splat(2u32 as u32)));
				v62 = and_r(v19, v61);
				v63 = any(&v62);
				if v63 {
					'b9: {
						v66 = if1ec7d2038d1db45(cx, fp.wrapping_add(47616), v62, v17, a2, v20);
						v67 = ceq_r(v66, splat(4294967295u32 as u32));
						v68 = v67;
						v69 = bic_r(v62, v68);
						v70 = any(&v69);
						if v70 {
							v73 = i95a4369cae894e01(cx, fp.wrapping_add(47616), v69, a0, a1, v20);
							v75 = bsl_r(v69, ceq_r(v73, R([vdupq_n_u32(0); 2])), v67);
							v78 = v75;
							break 'b9;
						} else {
							v78 = v67;
							break 'b9;
						}
					}
					'b14: {
						v79 = v78;
						v80 = and_r(v62, v79);
						v81 = bic_r(v62, v80);
						v82 = any(&v81);
						if v82 {
							'b15: {
								v85 = ceq_r(v21, splat(0u32 as u32));
								v86 = and_r(v81, v85);
								v87 = bic_r(v81, v85);
								v88 = any(&v86);
								if v88 {
									v97 = bsl_r(v86, v66, v22);
									v98 = ia0191fdfa201bd26(cx, fp.wrapping_add(47616), v86, a0, a1, v20);
									v99 = bsl_w(v86, v98, v23);
									(v102, v103) = (v97, v99);
									break 'b15;
								} else {
									(v102, v103) = (v22, v23);
									break 'b15;
								}
							}
							'b20: {
								v104 = any(&v87);
								if v104 {
									v106 = bsl_r(v87, v66, v24);
									v107 = ia0191fdfa201bd26(cx, fp.wrapping_add(47616), v87, a0, a1, v20);
									v108 = bsl_w(v87, v107, v25);
									(v111, v112) = (v106, v108);
									break 'b20;
								} else {
									(v111, v112) = (v24, v25);
									break 'b20;
								}
							}
							v114 = bsl_r(v81, add_r(v21, splat(1u32 as u32)), v21);
							(v91, v92, v93, v94, v95) = (v114, v102, v103, v111, v112);
							break 'b14;
						} else {
							(v91, v92, v93, v94, v95) = (v21, v22, v23, v24, v25);
							break 'b14;
						}
					}
					if v63 {
						v116 = v20.wrapping_add(1u32);
						(v19, v20, v21, v22, v23, v24, v25) = (v62, v116, v91, v92, v93, v94, v95);
						continue 'l1;
					} else {
						(v28, v29, v30, v31, v32) = (v91, v92, v94, v93, v95);
						break 'b6;
					}
				} else {
					(v28, v29, v30, v31, v32) = (v21, v22, v24, v23, v25);
					break 'b6;
				}
			} else {
				(v28, v29, v30, v31, v32) = (v21, v22, v24, v23, v25);
				break 'b6;
			}
		}
		v33 = fla((fp as u64).wrapping_add(11264), 376);
		v34 = fla((fp as u64).wrapping_add(23296), 376);
		id424d5854681d2d9(cx, fp.wrapping_add(47616), v2, a0, a3);
		v36 = fla((fp as u64).wrapping_add(65536), 376);
		cpyb((fp as u64).wrapping_add(23296), (fp as u64).wrapping_add(65536), &v2, 376);
		cpyb((fp as u64).wrapping_add(11264), (fp as u64).wrapping_add(23296), &v2, 376);
		v39 = fla((fp as u64).wrapping_add(11568), 376);
		stj_u32(v2, v28, |j| (((fp as u64).wrapping_add(11568)).wrapping_add(j as u64 * 376)) as *mut u8);
		v41 = fla((fp as u64).wrapping_add(11544), 376);
		v42 = cat_w(v29, R([vdupq_n_u32(0); 2]));
		stj_u64(v2, orr_r(v42, shl64(cat_w(v30, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 376)) as *mut u8);
		v47 = fla((fp as u64).wrapping_add(11528), 376);
		stj_u64(v2, v31, |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 376)) as *mut u8);
		v49 = fla((fp as u64).wrapping_add(11536), 376);
		stj_u64(v2, v32, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 376)) as *mut u8);
		v51 = fla((fp as u64).wrapping_add(35328), 376);
		cpyb((fp as u64).wrapping_add(35328), (fp as u64).wrapping_add(11264), &v2, 376);
		return ;
	}
}

/// `wave_head_clear_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i778cbde0535b3688(cx: Cx) {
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
	i6648b90c1567ec3f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i785000f072733d1a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: bool;
	let mut v8: u64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v15: R<2>;
	'b3: {
		v0 = k;
		v5 = i120a3484728d1090(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = (v5 != 4294967295u32);
		if v6 {
			v8 = (fp as u64).wrapping_add(6400);
			i103490caf0103824(cx, fp.wrapping_add(9728), v0, a0, v5);
			v10 = (fp as u64).wrapping_add(18432);
			core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 80);
			v12 = i5c957a2400b3ccbc(cx, fp.wrapping_add(9728), v0, a0, a1, v5, v8, a2);
			v15 = v12;
			break 'b3;
		} else {
			v15 = splat(if v6 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v15;
}

/// `wv_value`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i78b172070cf84baf(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v47: R<2>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	'b5: {
		v1 = k;
		v17 = and_r(a5, splat(255u32 as u32));
		v19 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v21 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v23 = ceq_r(v19, splat(255u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = ceq_r(v19, splat(253u32 as u32));
				v30 = and_r(v25, v29);
				v31 = any(&v30);
				if v31 {
					v37 = lda_u64_o(add64(a1, splat64(32u64 as u64)), v30);
					v38 = add_r(splat(4u32 as u32), v17);
					v40 = lda_u32(add64(a3, splat64(324u64 as u64)), v30);
					v47 = lda_u32_o(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v40, a4), v38))), R([vdupq_n_u32(0); 2]))), v30);
					v52 = lda_u64_o(add64(v37, cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v47)), R([vdupq_n_u32(0); 2]))), v30);
					v54 = bsl_w(v30, v52, a2);
					v55 = orr_r(v24, v30);
					(v58, v59) = (v55, v54);
					break 'b6;
				} else {
					(v58, v59) = (v24, a2);
					break 'b6;
				}
			}
			v60 = bic_r(v25, v58);
			v61 = any(&v60);
			if v61 {
				'b11: {
					v63 = ceq_r(v19, splat(6u32 as u32));
					v66 = orr_r(v63, ceq_r(v17, splat(255u32 as u32)));
					v67 = bic_r(v60, v66);
					v68 = any(&v67);
					if v68 {
						v71 = add_r(splat(4u32 as u32), v17);
						v73 = lda_u32(add64(a3, splat64(324u64 as u64)), v67);
						v80 = lda_u32_o(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v73, a4), v71))), R([vdupq_n_u32(0); 2]))), v67);
						v81 = bsl_r(v67, v80, splat(0u32 as u32));
						v84 = v81;
						break 'b11;
					} else {
						v84 = splat(0u32 as u32);
						break 'b11;
					}
				}
				v85 = ic983ffdc7d46b627(cx, fp.wrapping_add(3072), v60, a0, a1, a2, v19, v84, v21);
				v86 = bsl_w(v60, v85, v59);
				v34 = v86;
				break 'b5;
			} else {
				v34 = v59;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `drop_parts_header`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i78de4b6ade274ceb(cx: Cx) {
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
	i79d88700d07d614e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `phase_enckeys`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7913991c7aa2f7ab(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v3: R<2>;
	let mut v15: i64;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v236: u64;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: i64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v95: u64;
	let mut v97: i64;
	let mut v98: R<4>;
	let mut v101: u64;
	let mut v105: u64;
	let mut v107: i64;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<4>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v237: u64;
	let mut v202: R<4>;
	let mut v204: R<4>;
	let mut v207: R<4>;
	let mut v209: R<4>;
	let mut v213: R<4>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v223: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v144: R<4>;
	let mut v149: R<4>;
	let mut v154: R<4>;
	let mut v159: R<4>;
	let mut v164: R<4>;
	let mut v169: R<4>;
	let mut v232: R<2>;
	'b3: {
		v3 = k;
		v15 = 0i64;
		v25 = add64(a0, splat64(340u64 as u64));
		v26 = lda_u32(v25, v3);
		v27 = bsl_r(v3, { let w0 = words2(a1); let w1 = words2(v26); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v28 = lda_u32(v25, v3);
		v30 = and_r(bsl_r(v3, { let w0 = words2(a1); let w1 = words2(v28); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(1));
		v31 = lda_u32(v25, v3);
		v33 = R(core::array::from_fn(|r| vshlq_u32(bsl_r(v3, { let w0 = words2(a1); let w1 = words2(v31); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])).0[r], vdupq_n_s32(-1))));
		v34 = fla((fp as u64).wrapping_add(12544), 4);
		v236 = (fp as u64).wrapping_add(12544);
		v35 = add64(a0, splat64(248u64 as u64));
		v36 = fla((fp as u64).wrapping_add(13568), 4);
		v37 = (l64(v35)[first(&v3) & 7] as u64);
		v39 = eq64(v35, splat64(v37 as u64));
		v40 = bic_r(v3, v39);
		v41 = any(&v40);
		if v41 {
			ida6ae109ea079759(cx, fp.wrapping_add(22016), v3, v35, v33, v30);
			v44 = fla((fp as u64).wrapping_add(27136), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(27136), &v3, 32);
			break 'b3;
		} else {
			i634014faf00374cc(cx, fp.wrapping_add(22016), v3, v37, v33, v30);
			v48 = fla((fp as u64).wrapping_add(27136), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(27136), &v3, 32);
			break 'b3;
		}
	}
	cpyw((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(13568), &v3, 32);
	v53 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v54 = mul_r(v27, splat(128u32 as u32));
	v55 = add_r(v54, splat(128u32 as u32));
	v57 = clt_r(v53, v55);
	v58 = bic_r(v3, v57);
	v59 = bsl_r(v58, v55, v53);
	v61 = cge_r(v54, v59);
	v62 = and_r(v3, v61);
	v63 = bic_r(v3, v62);
	v64 = any(&v63);
	if v64 {
		'b8: {
			v66 = i21cbefba2666b03e(cx, fp.wrapping_add(22016), v63, a0, v236, splat(0u32 as u32));
			v68 = i21cbefba2666b03e(cx, fp.wrapping_add(22016), v63, a0, v236, sub_r(v53, splat(1u32 as u32)));
			v69 = i2b6df755ca4b5284(cx, fp.wrapping_add(22016), v63, v66, v68, v53);
			v70 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v72 = cgt_r(v54, splat(0u32 as u32));
			v73 = and_r(v63, v72);
			v74 = bic_r(v63, v72);
			v75 = any(&v73);
			if v75 {
				v79 = i21cbefba2666b03e(cx, fp.wrapping_add(22016), v73, a0, v236, sub_r(v54, splat(1u32 as u32)));
				v82 = v79;
				break 'b8;
			} else {
				v82 = splat64(v15 as u64);
				break 'b8;
			}
		}
		v83 = bsl_w(v74, splat64((0i64 as i64) as u64), v82);
		v84 = fla((fp as u64).wrapping_add(16384), 16);
		v85 = (!0u64);
		v86 = (fp as u64).wrapping_add(22528);
		v87 = v86.wrapping_add(0u64);
		(((v87 as u64)) as *mut u64).write_unaligned(v85);
		v89 = v86.wrapping_add(8u64);
		(((v89 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v91 = (fp as u64).wrapping_add(16896);
		core::ptr::copy((v86 as u64) as *const u8, (v91 as u64) as *mut u8, 16);
		cpy(at((fp as u64).wrapping_add(16384), iota(0), 16), [(v91 as u64); 8], &v63, 16);
		v95 = (((v91.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v97 = (((v91.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v98 = fla((fp as u64).wrapping_add(17408), 16);
		(((v87 as u64)) as *mut u64).write_unaligned(0u64);
		(((v89 as u64)) as *mut i64).write_unaligned(v70);
		v101 = (fp as u64).wrapping_add(17920);
		core::ptr::copy((v86 as u64) as *const u8, (v101 as u64) as *mut u8, 16);
		cpy(at((fp as u64).wrapping_add(17408), iota(0), 16), [(v101 as u64); 8], &v63, 16);
		v105 = (((v101.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v107 = (((v101.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		(v109, v110, v111, v112, v113, v114, v115, v116, v117, v118) = (v63, v54, splat64((9223372036854775807i64 as i64) as u64), splat64(v70 as u64), v83, splat(0u32 as u32), splat64(v95 as u64), splat64(v97 as u64), splat64(v105 as u64), splat64(v107 as u64));
		'l9: loop {
			'b14: {
				v119 = any(&v109);
				if v119 {
					v176 = clt_r(v110, v59);
					v177 = and_r(v109, v176);
					v178 = any(&v177);
					if v178 {
						v181 = i21cbefba2666b03e(cx, fp.wrapping_add(22016), v177, a0, v236, v110);
						v183 = lt64s(v181, v111);
						v184 = bic_r(v177, v183);
						v186 = bsl_w(v177, bsl_w(v184, v111, v181), v111);
						v188 = lt64s(v112, v181);
						v189 = bic_r(v177, v188);
						v191 = bsl_w(v177, bsl_w(v189, v112, v181), v112);
						v192 = ceq_r(v110, splat(0u32 as u32));
						v195 = orr_r(v192, ne64(v181, v113));
						v196 = bic_r(v177, v195);
						v199 = bsl_r(v177, add_r(v114, bsl_r(v196, splat(0u32 as u32), splat(1u32 as u32))), v114);
						v200 = bsl_w(v177, v181, v113);
						v201 = fla((fp as u64).wrapping_add(19200), 4);
						v237 = (fp as u64).wrapping_add(19200);
						v202 = fla((fp as u64).wrapping_add(19712), 4);
						i35f9a081fb325b61(cx, fp.wrapping_add(22016), v177, v181, v66, v110, v69);
						v204 = fla((fp as u64).wrapping_add(26624), 4);
						cpyw((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(26624), &v177, 16);
						cpyw((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(19712), &v177, 16);
						v207 = fla((fp as u64).wrapping_add(20224), 16);
						id2732ee8e1e06bad(cx, fp.wrapping_add(22016), v177, v84, v237);
						v209 = fla((fp as u64).wrapping_add(23552), 16);
						cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(23552), &v177, 16);
						cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(20224), &v177, 16);
						v213 = ld_u64(((fp as u64).wrapping_add(20224).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v215 = ld_u64(((fp as u64).wrapping_add(20224).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v216 = bsl_w(v177, v213, v115);
						v217 = bsl_w(v177, v215, v116);
						v218 = fla((fp as u64).wrapping_add(20736), 16);
						ief21c99f78670c67(cx, fp.wrapping_add(22016), v177, v98, v237);
						cpyb((fp as u64).wrapping_add(20736), (fp as u64).wrapping_add(23552), &v177, 16);
						cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(20736), &v177, 16);
						v223 = ld_u64(((fp as u64).wrapping_add(20736).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v225 = ld_u64(((fp as u64).wrapping_add(20736).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v226 = bsl_w(v177, v223, v117);
						v227 = bsl_w(v177, v225, v118);
						v228 = bic_r(v177, v62);
						v229 = any(&v228);
						if v229 {
							v232 = add_r(v110, splat(1u32 as u32));
							(v109, v110, v111, v112, v113, v114, v115, v116, v117, v118) = (v228, v232, v186, v191, v200, v199, v216, v217, v226, v227);
							continue 'l9;
						} else {
							(v121, v122, v123, v124, v125, v126, v127) = (v186, v191, v216, v217, v226, v227, v199);
							break 'b14;
						}
					} else {
						(v121, v122, v123, v124, v125, v126, v127) = (v111, v112, v115, v116, v117, v118, v114);
						break 'b14;
					}
				} else {
					(v121, v122, v123, v124, v125, v126, v127) = (v111, v112, v115, v116, v117, v118, v114);
					break 'b14;
				}
			}
			v128 = fla((fp as u64).wrapping_add(22016), 104);
			cpy(at((fp as u64).wrapping_add(22016), iota(0), 104), l64(v35), &v63, 104);
			v130 = fla((fp as u64).wrapping_add(22060), 104);
			v131 = ld_u32(((fp as u64).wrapping_add(22060)) as *const u8, iota(0), 104);
			v133 = add_r(mul_r(splat(2u32 as u32), v33), v30);
			v134 = fla((fp as u64).wrapping_add(22108), 104);
			v135 = ld_u32(((fp as u64).wrapping_add(22108)) as *const u8, iota(0), 104);
			v139 = add_r(v131, mul_r(add_r(mul_r(v133, v135), v27), splat(64u32 as u32)));
			v140 = lda_u64(v35, v63);
			sta_u64_o(add64(v140, cat_w(v139, R([vdupq_n_u32(0); 2]))), v63, v121);
			v144 = lda_u64(v35, v63);
			sta_u64_o(add64(v144, cat_w(add_r(v139, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v122);
			v149 = lda_u64(v35, v63);
			sta_u64_o(add64(v149, cat_w(add_r(v139, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v123);
			v154 = lda_u64(v35, v63);
			sta_u64_o(add64(v154, cat_w(add_r(v139, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v124);
			v159 = lda_u64(v35, v63);
			sta_u64_o(add64(v159, cat_w(add_r(v139, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v125);
			v164 = lda_u64(v35, v63);
			sta_u64_o(add64(v164, cat_w(add_r(v139, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v126);
			v169 = lda_u64(v35, v63);
			sta_u32_o(add64(v169, cat_w(add_r(v139, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v127);
			return ;
		}
	} else {
		return ;
	}
}

/// `wv_rhead`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7956590f8ab975e0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v12: u32;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v64: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v16 = add64(a0, splat64(184u64 as u64));
		v17 = lda_u64(v16, v0);
		v18 = mul_r(splat(8u32 as u32), a1);
		v24 = lda_u32_o(add64(v17, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v30 = lda_u64(v16, v27);
			v36 = lda_u32_o(add64(v30, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v27);
			(v39, v40) = (v27, v36);
			break 'b3;
		} else {
			(v39, v40) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v41 = bic_r(v0, v39);
		v42 = any(&v41);
		if v42 {
			'b9: {
				v44 = add64(a0, splat64(208u64 as u64));
				v45 = fla((fp as u64).wrapping_add(10752), 56);
				cpy(at((fp as u64).wrapping_add(10752), iota(0), 56), l64(v44), &v41, 56);
				v47 = fla((fp as u64).wrapping_add(10792), 56);
				v48 = ld_u32(((fp as u64).wrapping_add(10792)) as *const u8, iota(0), 56);
				v49 = cle_r(v48, splat(1u32 as u32));
				v50 = v49;
				v51 = bic_r(v41, v50);
				v52 = fla((fp as u64).wrapping_add(10796), 56);
				v53 = ld_u32(((fp as u64).wrapping_add(10796)) as *const u8, iota(0), 56);
				v57 = ceq_r(orr_r(v49, ceq_r(v53, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
				v58 = and_r(v41, v57);
				v59 = any(&v58);
				if v59 {
					v64 = lda_u64(v16, v58);
					v70 = lda_u32_o(add64(v64, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v58);
					v71 = bsl_r(v58, v70, v40);
					v72 = orr_r(v39, v58);
					(v75, v76) = (v72, v71);
					break 'b9;
				} else {
					(v75, v76) = (v39, v40);
					break 'b9;
				}
			}
			v77 = bic_r(v41, v75);
			v78 = any(&v77);
			if v78 {
				v80 = lda_u64(v16, v77);
				v81 = i9802a025d22fe9be(cx, fp.wrapping_add(10752), v77, v80, a1, a2, a3);
				v82 = bsl_r(v77, v81, v76);
				v62 = v82;
				break 'b8;
			} else {
				v62 = v76;
				break 'b8;
			}
		} else {
			v62 = v40;
			break 'b8;
		}
	}
	return v62;
}

/// `k0_is_shape`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i79c68a9fdc7bb929(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v11: i64;
	let mut v23: bool;
	let mut v15: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v25: i64;
	let mut v26: i64;
	let mut v27: bool;
	'b3: {
		v2 = k;
		v10 = a0.wrapping_add(224u64);
		v11 = (((v10 as u64)) as *const i64).read_unaligned();
		if ((v11 == (0i64 as i64))) {
			v23 = false;
			break 'b3;
		} else {
			v15 = id2fc47be71e9a87e(cx, fp.wrapping_add(2560), v2, a0, a1);
			if ((((v15 & 65535u32)) != 18u32)) {
				v23 = false;
				break 'b3;
			} else {
				v20 = i9eec4bbd2c1bf87d(cx, fp.wrapping_add(1536), v2, a0, a1, 2u32);
				v21 = (v20 != 4294967295u32);
				if v21 {
					v25 = iab2b4fc26f847f6b(cx, fp.wrapping_add(1536), v2, a0, v20);
					v26 = (((v10 as u64)) as *const i64).read_unaligned();
					v27 = (v25 == v26);
					v23 = v27;
					break 'b3;
				} else {
					v23 = v21;
					break 'b3;
				}
			}
		}
	}
	return v23;
}

/// `drop_parts_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i79d88700d07d614e(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: bool;
	let mut v87: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u64;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v5);
	v53 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = (((v51.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v58 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v5, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v62 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v5, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v48) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v79 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 != 0u32);
			if v80 {
				v87 = v80;
				break 'b5;
			} else {
				v84 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v85 = (v84 != 0u32);
				v87 = v85;
				break 'b5;
			}
		}
		if v87 {
			return ;
		} else {
			v92 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v97 = (((v76.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v92, splat(v97 as u32));
			v100 = and_r(v5, v99);
			v101 = bic_r(v5, v100);
			v102 = any(&v101);
			if v102 {
				v105 = (((v69.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				if ((((v105.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v111 = v66.wrapping_add(8u64);
					v112 = (((v111 as u64)) as *const u32).read_unaligned();
					v113 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v101, v50, v112);
					v115 = (((v69.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v117 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v101, v50, ((v115 as u32)));
					i98a7ebda611b083b(cx, fp.wrapping_add(20480), v101, v113, v117);
					v119 = (((v111 as u64)) as *const u32).read_unaligned();
					v120 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v101, v50, v119);
					v121 = (((v111 as u64)) as *const u32).read_unaligned();
					v122 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v101, v57, v121);
					v124 = (((v122.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i1a693f2f466c4341(cx, fp.wrapping_add(20480), v101, v120, v124);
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

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i79f8781360c770ae(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v13: R<2>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v137: R<2>;
	let mut v138: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v155: u32;
	let mut v162: u32;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v195: u32;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v206: u32;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: u32;
	let mut v191: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v212: u32;
	let mut v217: u64;
	let mut v218: bool;
	let mut v227: u64;
	let mut v228: bool;
	let mut v235: u32;
	let mut v236: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v248: R<2>;
	let mut v249: u32;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v263: u64;
	let mut v264: u32;
	let mut v271: u32;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v281: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v326: u64;
	let mut v327: R<4>;
	let mut v328: u64;
	let mut v289: u32;
	let mut v295: u64;
	let mut v300: R<2>;
	let mut v302: u32;
	let mut v308: u64;
	let mut v313: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v315: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(25088), v13);
	v66 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ic2c17aa8155b9af3(cx, fp.wrapping_add(25088), v13, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = ib9bd12cf59c960a7(cx, fp.wrapping_add(25088), v13, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v103 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v108 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v103, splat(v108 as u32));
			v111 = and_r(v13, v110);
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				v116 = cne_r(v103, splat(0u32 as u32));
				v117 = and_r(v112, v116);
				v118 = orr_r(v111, v117);
				v119 = bic_r(v112, v118);
				v120 = any(&v119);
				if v120 {
					v124 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v125 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v119, v63, v124);
					v127 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v128 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v119, v63, v127);
					v130 = (((v128.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v132 = (((v125.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
					v133 = 4u32.wrapping_add(v132);
					v134 = (((v80 as u64)) as *const u32).read_unaligned();
					(v137, v138, v139, v140, v141) = (v119, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v142 = any(&v137);
							if v142 {
								v149 = splat(if ((v138 < v130)) { u32::MAX } else { 0 });
								v150 = and_r(v137, v149);
								v151 = any(&v150);
								if v151 {
									'b24: {
										v155 = (((v128.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v162 = (((v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v155.wrapping_mul(v138).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v165 = splat(if ((v162.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
										v166 = and_r(v150, v165);
										v167 = bic_r(v150, v166);
										v168 = bic_r(v167, v118);
										v169 = any(&v168);
										if v169 {
											v172 = i616bb776cb8903df(cx, fp.wrapping_add(25088), v168, v125, v128, v138, v134);
											if v172 {
												v183 = bsl_r(v168, add_r(v139, splat(((v162 & 268435455u32)) as u32)), v139);
												(v175, v176, v177) = (v183, v140, v141);
												break 'b24;
											} else {
												v187 = bsl_r(v168, add_r(v140, splat(((v162 & 268435455u32)) as u32)), v140);
												v189 = bsl_r(v168, add_r(v141, splat(1u32 as u32)), v141);
												(v175, v176, v177) = (v139, v187, v189);
												break 'b24;
											}
										} else {
											(v175, v176, v177) = (v139, v140, v141);
											break 'b24;
										}
									}
									v178 = bic_r(v150, v118);
									v179 = any(&v178);
									if v179 {
										v191 = v138.wrapping_add(1u32);
										(v137, v138, v139, v140, v141) = (v178, v191, v175, v176, v177);
										continue 'l12;
									} else {
										(v144, v145, v146) = (v176, v175, v177);
										break 'b17;
									}
								} else {
									(v144, v145, v146) = (v140, v139, v141);
									break 'b17;
								}
							} else {
								(v144, v145, v146) = (v140, v139, v141);
								break 'b17;
							}
						}
						if v120 {
							'b29: {
								v195 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v195 != 0u32)) {
									v206 = 0u32;
									break 'b29;
								} else {
									v201 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v202 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v119, v63, v201);
									v204 = (((v202.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v206 = v204;
									break 'b29;
								}
							}
							v207 = v77.wrapping_add(28u64);
							v208 = (((v207 as u64)) as *const u32).read_unaligned();
							v209 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v119, v63, v208);
							v211 = (((v209.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v212 = 4u32.wrapping_mul(v133);
							v217 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v212 as u32), add_r(splat(v206 as u32), v144))), R([vdupq_n_u32(0); 2])))[first(&v119) & 7] as u64);
							v218 = i65f176a58fd6c97a(cx, fp.wrapping_add(25088), v119, v88, 4u32, v217);
							if ((!v218)) {
								return ;
							} else {
								if v120 {
									v227 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v212 as u32), add_r(splat(v211 as u32), v145))), R([vdupq_n_u32(0); 2])))[first(&v119) & 7] as u64);
									v228 = i65f176a58fd6c97a(cx, fp.wrapping_add(25088), v119, v88, 7u32, v227);
									if ((!v228)) {
										return ;
									} else {
										if v120 {
											v235 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v236 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v119, v63, v235);
											i8363434e1a57ac40(cx, fp.wrapping_add(25088), v119, v125, v128, v236, v130, v134, 2u32);
											v239 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v240 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v119, v63, v239);
											v241 = (((v207 as u64)) as *const u32).read_unaligned();
											v242 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v119, v63, v241);
											v244 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v245 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v119, v63, v244);
											(v248, v249, v250, v251) = (v119, 0u32, splat(v211 as u32), splat(v206 as u32));
											'l38: loop {
												'b43: {
													v252 = any(&v248);
													if v252 {
														v258 = splat(if ((v249 < v130)) { u32::MAX } else { 0 });
														v259 = and_r(v248, v258);
														v260 = any(&v259);
														if v260 {
															'b50: {
																v263 = v128.wrapping_add(324u64);
																v264 = (((v263 as u64)) as *const u32).read_unaligned();
																v271 = (((v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v264.wrapping_mul(v249).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v274 = splat(if ((v271.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
																v275 = and_r(v259, v274);
																v276 = bic_r(v259, v275);
																v277 = bic_r(v276, v118);
																v278 = any(&v277);
																if v278 {
																	v281 = i616bb776cb8903df(cx, fp.wrapping_add(25088), v277, v125, v128, v249, v134);
																	if v281 {
																		v289 = (((v263 as u64)) as *const u32).read_unaligned();
																		v295 = v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v289.wrapping_mul(v249).wrapping_add(3u32))) as u64)));
																		(((v295 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(536870912u32 as u32), v250))[last(&v277)] as u32));
																		v300 = bsl_r(v277, add_r(v250, splat(((v271 & 268435455u32)) as u32)), v250);
																		(v284, v285) = (v300, v251);
																		break 'b50;
																	} else {
																		v302 = (((v263 as u64)) as *const u32).read_unaligned();
																		v308 = v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v302.wrapping_mul(v249).wrapping_add(3u32))) as u64)));
																		(((v308 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(536870912u32 as u32), v251))[last(&v277)] as u32));
																		v313 = bsl_r(v277, add_r(v251, splat(((v271 & 268435455u32)) as u32)), v251);
																		(v284, v285) = (v250, v313);
																		break 'b50;
																	}
																} else {
																	(v284, v285) = (v250, v251);
																	break 'b50;
																}
															}
															v286 = bic_r(v259, v118);
															v287 = any(&v286);
															if v287 {
																v315 = v249.wrapping_add(1u32);
																(v248, v249, v250, v251) = (v286, v315, v284, v285);
																continue 'l38;
															} else {
																(v254, v255) = (v285, v284);
																break 'b43;
															}
														} else {
															(v254, v255) = (v251, v250);
															break 'b43;
														}
													} else {
														(v254, v255) = (v251, v250);
														break 'b43;
													}
												}
												if v120 {
													(((v240.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v254)[last(&v119)] as u32));
													(((v240.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
													(((v242.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v255)[last(&v119)] as u32));
													(((v242.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
													v326 = v245.wrapping_add(336u64);
													v327 = cat_w(v146, R([vdupq_n_u32(0); 2]));
													v328 = (((v326 as u64)) as *const u64).read_unaligned();
													(((v326 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v328 as u64), v327))[last(&v119)] as u64));
													return ;
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								} else {
									return ;
								}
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
		}
	}
}

/// `enc_word`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7a4478810da0ef52(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u64, a4: R<2>, a5: R<2>, a6: R<2>) -> R<4> {
	let mut v7: R<2>;
	let mut v885: R<4>;
	let mut v886: u64;
	let mut v887: u64;
	let mut v888: R<4>;
	let mut v24: R<2>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v109: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v189: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v111: R<4>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<4>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v220: bool;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v130: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v140: R<4>;
	let mut v145: R<4>;
	let mut v148: R<4>;
	let mut v151: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v222: R<4>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v168: R<4>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v286: R<4>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v293: R<2>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v180: R<2>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v242: R<4>;
	let mut v245: R<4>;
	let mut v300: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v303: R<2>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v247: R<4>;
	let mut v249: R<4>;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v264: R<4>;
	let mut v272: R<4>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v312: bool;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: bool;
	let mut v276: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v691: R<4>;
	let mut v693: R<2>;
	let mut v695: R<4>;
	let mut v696: R<2>;
	let mut v698: R<2>;
	let mut v701: R<4>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: bool;
	let mut v708: R<2>;
	let mut v709: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v334: R<4>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v314: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<4>;
	let mut v496: R<4>;
	let mut v497: R<4>;
	let mut v499: R<2>;
	let mut v500: R<4>;
	let mut v502: R<4>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<4>;
	let mut v511: R<4>;
	let mut v714: R<4>;
	let mut v715: R<4>;
	let mut v717: R<2>;
	let mut v718: R<4>;
	let mut v720: R<4>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v726: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<4>;
	let mut v729: R<2>;
	let mut v730: R<4>;
	let mut v731: R<4>;
	let mut v710: R<2>;
	let mut v711: R<4>;
	let mut v348: bool;
	let mut v533: bool;
	let mut v512: R<4>;
	let mut v518: R<4>;
	let mut v520: R<4>;
	let mut v521: R<4>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<4>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v738: bool;
	let mut v732: R<2>;
	let mut v733: bool;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v350: R<4>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: bool;
	let mut v740: R<4>;
	let mut v791: R<4>;
	let mut v792: R<4>;
	let mut v794: R<2>;
	let mut v795: R<4>;
	let mut v797: R<4>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v803: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<4>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v351: R<4>;
	let mut v352: R<2>;
	let mut v542: R<4>;
	let mut v544: R<2>;
	let mut v546: R<2>;
	let mut v551: R<4>;
	let mut v552: R<4>;
	let mut v554: R<4>;
	let mut v556: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v569: R<4>;
	let mut v577: R<4>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v592: R<4>;
	let mut v593: R<4>;
	let mut v595: R<2>;
	let mut v598: R<2>;
	let mut v752: R<4>;
	let mut v756: R<4>;
	let mut v757: R<4>;
	let mut v759: R<4>;
	let mut v761: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v774: R<4>;
	let mut v782: R<4>;
	let mut v783: R<2>;
	let mut v784: bool;
	let mut v741: R<2>;
	let mut v742: R<4>;
	let mut v743: R<2>;
	let mut v809: bool;
	let mut v382: R<4>;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<4>;
	let mut v390: R<4>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v408: R<4>;
	let mut v582: R<2>;
	let mut v599: R<2>;
	let mut v601: R<4>;
	let mut v602: R<4>;
	let mut v605: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<4>;
	let mut v787: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: bool;
	let mut v811: R<4>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v614: bool;
	let mut v821: R<4>;
	let mut v822: R<4>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v812: R<4>;
	let mut v813: R<2>;
	let mut v416: R<4>;
	let mut v417: R<4>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v486: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v616: R<4>;
	let mut v828: bool;
	let mut v424: R<4>;
	let mut v425: R<4>;
	let mut v426: R<4>;
	let mut v429: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<4>;
	let mut v627: R<2>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v635: R<4>;
	let mut v636: R<4>;
	let mut v639: R<4>;
	let mut v641: R<4>;
	let mut v642: R<4>;
	let mut v644: R<2>;
	let mut v648: R<4>;
	let mut v649: R<4>;
	let mut v651: R<4>;
	let mut v654: R<4>;
	let mut v655: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v668: R<4>;
	let mut v676: R<4>;
	let mut v677: R<2>;
	let mut v678: bool;
	let mut v617: R<4>;
	let mut v618: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: bool;
	let mut v442: bool;
	let mut v681: R<2>;
	let mut v866: R<2>;
	let mut v870: R<4>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v830: R<2>;
	let mut v832: R<4>;
	let mut v833: R<4>;
	let mut v835: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v848: R<4>;
	let mut v856: R<4>;
	let mut v857: bool;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v882: R<2>;
	let mut v451: R<4>;
	let mut v453: R<4>;
	let mut v456: R<4>;
	let mut v457: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v470: R<4>;
	let mut v478: R<4>;
	let mut v479: R<2>;
	let mut v480: bool;
	let mut v483: R<2>;
	'b5: {
		v7 = k;
		v885 = fla((fp as u64).wrapping_add(0), 4);
		v886 = (fp as u64).wrapping_add(0);
		v887 = a3.wrapping_sub(v886);
		v888 = add64(v885, splat64(v887 as u64));
		v24 = R([vdupq_n_u32(0); 2]);
		v26 = 0u64;
		v28 = 0u32;
		v41 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v45 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v49 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v53 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v57 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v61 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v65 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v69 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v70 = ceq_r(v41, splat(1u32 as u32));
		v71 = ceq_r(v41, splat(3u32 as u32));
		v73 = orr_r(v70, v71);
		v74 = and_r(v7, v73);
		v75 = any(&v74);
		if v75 {
			v78 = ceq_r(v45, splat(0u32 as u32));
			v79 = and_r(v74, v78);
			v80 = bic_r(v74, v79);
			v81 = any(&v80);
			if v81 {
				v91 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
				v92 = cat_w(v45, R([vdupq_n_u32(0); 2]));
				v94 = lo::<2, 4>(bsl_w(v80, { let w0 = l64(v91); let w1 = l64(v92); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
				v95 = add64(v91, splat64(63u64 as u64));
				v97 = add64(bsl_w(v80, { let w0 = l64(v95); let w1 = l64(v92); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
				v100 = lt64(v97, cat_w(v49, R([vdupq_n_u32(0); 2])));
				v101 = bic_r(v80, v100);
				v103 = bsl_r(v101, v49, (lo::<2, 4>(v97)));
				(v106, v107, v108) = (v80, v94, splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v109 = any(&v106);
						if v109 {
							v116 = clt_r(v107, v103);
							v117 = and_r(v106, v116);
							v118 = any(&v117);
							if v118 {
								'b25: {
									v121 = i21cbefba2666b03e(cx, fp.wrapping_add(20480), v117, a0, a3, v107);
									v122 = v121;
									v124 = sub64(v122, v61);
									v125 = v71;
									v126 = and_r(v117, v125);
									v127 = any(&v126);
									if v127 {
										v130 = cat_w(v107, R([vdupq_n_u32(0); 2]));
										v133 = mul64(v130, cat_w((lo::<2, 4>(v65)), R([vdupq_n_u32(0); 2])));
										v134 = cat_w(v107, R([vdupq_n_u32(0); 2]));
										v140 = shl64(mul64(v134, sar64(v65, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v145 = sub64(v124, add64(v140, shr64(v133, (16u64 as u32) % 64)));
										v148 = bsl_w(v126, sub64(v145, v69), v124);
										v151 = v148;
										break 'b25;
									} else {
										v151 = v124;
										break 'b25;
									}
								}
								v153 = mul64(cat_w(v107, R([vdupq_n_u32(0); 2])), v92);
								v155 = ge64(v153, add64(v91, splat64(64u64 as u64)));
								v159 = orr_r(v155, ge64(v91, add64(v153, v92)));
								v160 = and_r(v117, v159);
								v161 = bic_r(v117, v160);
								v163 = ge64(v153, v91);
								v164 = bic_r(v161, v163);
								v168 = shlv64(v151, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v153, v91))), R([vdupq_n_u32(0); 2]))), splat(63)));
								v176 = bsl_w(v117, orr_r(v108, bsl_w(v161, bsl_w(v164, shrv64(v151, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v91, v153))), R([vdupq_n_u32(0); 2]))), splat(63))), v168), splat64(0u64 as u64))), v108);
								v177 = bic_r(v117, v79);
								v178 = any(&v177);
								if v178 {
									v180 = add_r(v107, splat(1u32 as u32));
									(v106, v107, v108) = (v177, v180, v176);
									continue 'l6;
								} else {
									v111 = v176;
									break 'b16;
								}
							} else {
								v111 = v108;
								break 'b16;
							}
						} else {
							v111 = v108;
							break 'b16;
						}
					}
					v112 = bsl_w(v80, v111, splat64(0u64 as u64));
					v113 = orr_r(v79, v80);
					(v84, v85, v86) = (v113, v111, v112);
					break 'b5;
				}
			} else {
				(v84, v85, v86) = (v79, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v84, v85, v86) = (v24, splat64(0u64 as u64), splat64(v26 as u64));
			break 'b5;
		}
	}
	'b13: {
		v87 = bic_r(v7, v84);
		v88 = any(&v87);
		if v88 {
			'b18: {
				v184 = ceq_r(v41, splat(2u32 as u32));
				v185 = and_r(v87, v184);
				v186 = any(&v185);
				if v186 {
					v192 = ceq_r(a4, splat(0u32 as u32));
					v193 = bic_r(v185, v192);
					v194 = bsl_r(v193, v53, v45);
					v196 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
					v197 = cat_w(v194, R([vdupq_n_u32(0); 2]));
					v199 = lo::<2, 4>(bsl_w(v185, { let w0 = l64(v196); let w1 = l64(v197); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
					v200 = add64(v196, splat64(63u64 as u64));
					v202 = add64(bsl_w(v185, { let w0 = l64(v200); let w1 = l64(v197); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
					v205 = lt64(v202, cat_w(v57, R([vdupq_n_u32(0); 2])));
					v206 = bic_r(v185, v205);
					v208 = bsl_r(v206, v57, (lo::<2, 4>(v202)));
					(v217, v218, v219) = (v185, v199, v85);
					'l17: loop {
						'b28: {
							v220 = any(&v217);
							if v220 {
								v228 = clt_r(v218, v208);
								v229 = and_r(v217, v228);
								v230 = any(&v229);
								if v230 {
									'b38: {
										v233 = i534f4f1cc45c521e(cx, fp.wrapping_add(20480), v229, a0, a3, v218);
										v234 = and_r(v229, v192);
										v235 = bic_r(v229, v192);
										v236 = any(&v234);
										if v236 {
											v239 = i21cbefba2666b03e(cx, fp.wrapping_add(20480), v234, a0, a3, v233);
											v240 = v239;
											v242 = sub64(v240, v61);
											v245 = v242;
											break 'b38;
										} else {
											v245 = splat64(v26 as u64);
											break 'b38;
										}
									}
									v247 = bsl_w(v235, cat_w(v233, R([vdupq_n_u32(0); 2])), v245);
									v249 = mul64(cat_w(v218, R([vdupq_n_u32(0); 2])), v197);
									v251 = ge64(v249, add64(v196, splat64(64u64 as u64)));
									v255 = orr_r(v251, ge64(v196, add64(v249, v197)));
									v256 = and_r(v229, v255);
									v257 = bic_r(v229, v256);
									v259 = ge64(v249, v196);
									v260 = bic_r(v257, v259);
									v264 = shlv64(v247, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v249, v196))), R([vdupq_n_u32(0); 2]))), splat(63)));
									v272 = bsl_w(v229, orr_r(v219, bsl_w(v257, bsl_w(v260, shrv64(v247, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v196, v249))), R([vdupq_n_u32(0); 2]))), splat(63))), v264), splat64(0u64 as u64))), v219);
									v273 = bic_r(v229, v84);
									v274 = any(&v273);
									if v274 {
										v276 = add_r(v218, splat(1u32 as u32));
										(v217, v218, v219) = (v273, v276, v272);
										continue 'l17;
									} else {
										v222 = v272;
										break 'b28;
									}
								} else {
									v222 = v219;
									break 'b28;
								}
							} else {
								v222 = v219;
								break 'b28;
							}
						}
						v223 = bic_r(v185, v84);
						v224 = bsl_w(v223, v222, v86);
						v225 = orr_r(v84, v223);
						(v211, v212, v213) = (v225, v222, v224);
						break 'b18;
					}
				} else {
					(v211, v212, v213) = (v84, v85, v86);
					break 'b18;
				}
			}
			v214 = bic_r(v87, v211);
			v215 = any(&v214);
			if v215 {
				'b37: {
					v280 = ceq_r(v41, splat(4u32 as u32));
					v281 = and_r(v214, v280);
					v282 = any(&v281);
					if v282 {
						'b40: {
							v286 = lda_u64(add64(a0, splat64(248u64 as u64)), v281);
							v288 = ceq_r(a4, splat(0u32 as u32));
							v289 = and_r(v281, v288);
							v290 = any(&v289);
							if v290 {
								v300 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								(v309, v310, v311) = (v289, v57, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v312 = any(&v309);
										if v312 {
											v318 = cgt_r(sub_r(v310, v311), splat(1u32 as u32));
											v319 = and_r(v309, v318);
											v320 = any(&v319);
											if v320 {
												v324 = R(core::array::from_fn(|r| vshlq_u32(add_r(v311, v310).0[r], vdupq_n_s32(-1))));
												v326 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v887 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r))));
												v328 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v887 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r))));
												v334 = lda_u64(add64(v286, cat_w(add_r(add_r(v326, mul_r(v324, v328)), splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v319);
												v336 = ge64(v300, v334);
												v337 = and_r(v319, v336);
												v338 = bic_r(v319, v336);
												v339 = bsl_r(v337, v324, v311);
												v340 = bsl_r(v338, v324, v310);
												v341 = bic_r(v319, v211);
												(v309, v310, v311) = (v341, v340, v339);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v314 = bic_r(v289, v211);
									(v344, v345, v346, v347) = (v314, v311, v24, v212);
									'l59: loop {
										'b76: {
											v348 = any(&v344);
											if v348 {
												v355 = clt_r(v345, v57);
												v356 = and_r(v344, v355);
												v357 = any(&v356);
												if v357 {
													'b96: {
														v361 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v887 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r))));
														v363 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v887 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r))));
														v365 = add_r(v361, mul_r(v345, v363));
														v369 = lda_u64(add64(v286, cat_w(add_r(v365, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v356);
														v370 = add64(v300, splat64(64u64 as u64));
														v372 = ge64(v369, v370);
														v373 = and_r(v356, v372);
														v374 = orr_r(v346, v373);
														v375 = bic_r(v356, v374);
														v376 = bic_r(v375, v211);
														v377 = any(&v376);
														if v377 {
															v382 = lda_u64(add64(v286, cat_w(v365, R([vdupq_n_u32(0); 2]))), v376);
															v386 = lda_u64(add64(v286, cat_w(add_r(v365, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v376);
															v387 = v386;
															v388 = v382;
															v389 = sub64(v387, v388);
															v390 = { let w0 = l64(v389); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v392 = sub_r(splat(64u32 as u32), (lo::<2, 4>(v390)));
															v393 = mul_r(v345, splat(128u32 as u32));
															v394 = sub_r(v49, v393);
															v396 = clt_r(splat(128u32 as u32), v394);
															v397 = bic_r(v376, v396);
															v398 = bsl_r(v397, v394, splat(128u32 as u32));
															v400 = ceq_r(v392, splat(0u32 as u32));
															v401 = and_r(v376, v400);
															v402 = bic_r(v376, v374);
															v403 = bic_r(v402, v401);
															v404 = bic_r(v403, v211);
															v405 = any(&v404);
															if v405 {
																'b108: {
																	v411 = ge64(v369, v300);
																	v412 = bic_r(v404, v411);
																	v413 = any(&v412);
																	if v413 {
																		v416 = sub64(v300, v369);
																		v417 = cat_w(v392, R([vdupq_n_u32(0); 2]));
																		v420 = bsl_r(v412, (lo::<2, 4>(bsl_w(v412, { let w0 = l64(v416); let w1 = l64(v417); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(0u32 as u32));
																		v423 = v420;
																		break 'b108;
																	} else {
																		v423 = splat(0u32 as u32);
																		break 'b108;
																	}
																}
																v424 = add64(v300, splat64(63u64 as u64));
																v425 = sub64(v424, v369);
																v426 = cat_w(v392, R([vdupq_n_u32(0); 2]));
																v429 = add_r((lo::<2, 4>(bsl_w(v404, { let w0 = l64(v425); let w1 = l64(v426); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
																v431 = clt_r(v398, v429);
																v432 = bic_r(v404, v431);
																v433 = bsl_r(v432, v429, v398);
																v435 = lt64(v424, v369);
																v436 = and_r(v404, v435);
																v437 = bsl_r(v436, splat(0u32 as u32), v433);
																(v439, v440, v441) = (v404, v423, v347);
																'l114: loop {
																	v442 = any(&v439);
																	if v442 {
																		v445 = clt_r(v440, v437);
																		v446 = and_r(v439, v445);
																		v447 = any(&v446);
																		if v447 {
																			v451 = i21cbefba2666b03e(cx, fp.wrapping_add(20480), v446, a0, a3, add_r(v393, v440));
																			v453 = sub64(v451, v388);
																			v456 = add64(v369, mul64(cat_w(v440, R([vdupq_n_u32(0); 2])), v426));
																			v457 = ge64(v456, v370);
																			v461 = orr_r(v457, ge64(v300, add64(v456, v426)));
																			v462 = and_r(v446, v461);
																			v463 = bic_r(v446, v462);
																			v465 = ge64(v456, v300);
																			v466 = bic_r(v463, v465);
																			v470 = shlv64(v453, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v456, v300))), R([vdupq_n_u32(0); 2]))), splat(63)));
																			v478 = bsl_w(v446, orr_r(v441, bsl_w(v463, bsl_w(v466, shrv64(v453, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v300, v456))), R([vdupq_n_u32(0); 2]))), splat(63))), v470), splat64(0u64 as u64))), v441);
																			v479 = bic_r(v446, v211);
																			v480 = any(&v479);
																			if v480 {
																				v483 = add_r(v440, splat(1u32 as u32));
																				(v439, v440, v441) = (v479, v483, v478);
																				continue 'l114;
																			} else {
																				v408 = v478;
																				break 'b96;
																			}
																		} else {
																			v408 = v441;
																			break 'b96;
																		}
																	} else {
																		v408 = v441;
																		break 'b96;
																	}
																}
															} else {
																v408 = v347;
																break 'b96;
															}
														} else {
															v408 = v347;
															break 'b96;
														}
													}
													if v377 {
														v486 = add_r(v345, splat(1u32 as u32));
														(v344, v345, v346, v347) = (v376, v486, v374, v408);
														continue 'l59;
													} else {
														v350 = v408;
														break 'b76;
													}
												} else {
													v350 = v347;
													break 'b76;
												}
											} else {
												v350 = v347;
												break 'b76;
											}
										}
										v351 = bsl_w(v314, v350, v213);
										v352 = orr_r(v211, v314);
										(v303, v304, v305) = (v352, v350, v351);
										break 'b40;
									}
								}
							} else {
								(v303, v304, v305) = (v211, v212, v213);
								break 'b40;
							}
						}
						v306 = bic_r(v281, v303);
						v307 = any(&v306);
						if v307 {
							'b61: {
								v490 = cgt_r(v45, splat(0u32 as u32));
								v491 = and_r(v306, v490);
								v492 = any(&v491);
								if v492 {
									v496 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v497 = cat_w(v45, R([vdupq_n_u32(0); 2]));
									v499 = lo::<2, 4>(bsl_w(v491, { let w0 = l64(v496); let w1 = l64(v497); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v500 = add64(v496, splat64(63u64 as u64));
									v502 = add64(bsl_w(v491, { let w0 = l64(v500); let w1 = l64(v497); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v505 = lt64(v502, cat_w(v57, R([vdupq_n_u32(0); 2])));
									v506 = bic_r(v491, v505);
									v508 = bsl_r(v506, v57, (lo::<2, 4>(v502)));
									(v530, v531, v532) = (v491, v499, v304);
									'l60: loop {
										v533 = any(&v530);
										if v533 {
											v536 = clt_r(v531, v508);
											v537 = and_r(v530, v536);
											v538 = any(&v537);
											if v538 {
												v542 = mul64(cat_w(v531, R([vdupq_n_u32(0); 2])), v497);
												v544 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v887 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r))));
												v546 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v887 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r))));
												v551 = lda_u64(add64(v286, cat_w(add_r(v544, mul_r(v531, v546)), R([vdupq_n_u32(0); 2]))), v537);
												v552 = v551;
												v554 = sub64(v552, v61);
												v556 = ge64(v542, add64(v496, splat64(64u64 as u64)));
												v560 = orr_r(v556, ge64(v496, add64(v542, v497)));
												v561 = and_r(v537, v560);
												v562 = bic_r(v537, v561);
												v564 = ge64(v542, v496);
												v565 = bic_r(v562, v564);
												v569 = shlv64(v554, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v542, v496))), R([vdupq_n_u32(0); 2]))), splat(63)));
												v577 = bsl_w(v537, orr_r(v532, bsl_w(v562, bsl_w(v565, shrv64(v554, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v496, v542))), R([vdupq_n_u32(0); 2]))), splat(63))), v569), splat64(0u64 as u64))), v532);
												v578 = bic_r(v537, v303);
												v579 = any(&v578);
												if v579 {
													v582 = add_r(v531, splat(1u32 as u32));
													(v530, v531, v532) = (v578, v582, v577);
													continue 'l60;
												} else {
													v511 = v577;
													break 'b61;
												}
											} else {
												v511 = v532;
												break 'b61;
											}
										} else {
											v511 = v532;
											break 'b61;
										}
									}
								} else {
									v511 = v304;
									break 'b61;
								}
							}
							v512 = cat_w(v57, R([vdupq_n_u32(0); 2]));
							v518 = mul64(add64(shr64(add64(mul64(v512, cat_w(v45, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v520 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
							v521 = add64(v520, splat64(64u64 as u64));
							v523 = ge64(v518, v521);
							v524 = and_r(v306, v523);
							v525 = bsl_w(v524, v511, v305);
							v526 = orr_r(v303, v524);
							v527 = bic_r(v306, v526);
							v528 = any(&v527);
							if v528 {
								'b89: {
									v586 = lt64(v518, v520);
									v587 = and_r(v527, v586);
									v588 = bic_r(v527, v586);
									v589 = any(&v587);
									if v589 {
										v592 = sub64(v520, v518);
										v593 = cat_w(v53, R([vdupq_n_u32(0); 2]));
										v595 = lo::<2, 4>(bsl_w(v587, { let w0 = l64(v592); let w1 = l64(v593); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
										v598 = v595;
										break 'b89;
									} else {
										v598 = splat(v28 as u32);
										break 'b89;
									}
								}
								v599 = bsl_r(v588, splat(0u32 as u32), v598);
								v601 = sub64(add64(v520, splat64(63u64 as u64)), v518);
								v602 = cat_w(v53, R([vdupq_n_u32(0); 2]));
								v605 = add_r((lo::<2, 4>(bsl_w(v527, { let w0 = l64(v601); let w1 = l64(v602); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
								v607 = clt_r(v57, v605);
								v608 = bic_r(v527, v607);
								v609 = bsl_r(v608, v605, v57);
								(v611, v612, v613) = (v527, v599, v511);
								'l97: loop {
									'b111: {
										v614 = any(&v611);
										if v614 {
											v621 = clt_r(v612, v609);
											v622 = and_r(v611, v621);
											v623 = any(&v622);
											if v623 {
												v627 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v887 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r))));
												v629 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v887 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r))));
												v631 = add_r(v627, mul_r(v612, v629));
												v635 = lda_u64(add64(v286, cat_w(add_r(v631, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v622);
												v636 = v635;
												v639 = lda_u64(add64(v286, cat_w(v631, R([vdupq_n_u32(0); 2]))), v622);
												v641 = sub64(v636, v639);
												v642 = { let w0 = l64(v641); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v644 = sub_r(splat(64u32 as u32), (lo::<2, 4>(v642)));
												v648 = lda_u64(add64(v286, cat_w(add_r(v631, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v622);
												v649 = shl64(v648, (7u64 as u32) % 64);
												v651 = orr_r(v649, cat_w(v644, R([vdupq_n_u32(0); 2])));
												v654 = add64(v518, mul64(cat_w(v612, R([vdupq_n_u32(0); 2])), v602));
												v655 = ge64(v654, v521);
												v659 = orr_r(v655, ge64(v520, add64(v654, v602)));
												v660 = and_r(v622, v659);
												v661 = bic_r(v622, v660);
												v663 = ge64(v654, v520);
												v664 = bic_r(v661, v663);
												v668 = shlv64(v651, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v654, v520))), R([vdupq_n_u32(0); 2]))), splat(63)));
												v676 = bsl_w(v622, orr_r(v613, bsl_w(v661, bsl_w(v664, shrv64(v651, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v520, v654))), R([vdupq_n_u32(0); 2]))), splat(63))), v668), splat64(0u64 as u64))), v613);
												v677 = bic_r(v622, v526);
												v678 = any(&v677);
												if v678 {
													v681 = add_r(v612, splat(1u32 as u32));
													(v611, v612, v613) = (v677, v681, v676);
													continue 'l97;
												} else {
													v616 = v676;
													break 'b111;
												}
											} else {
												v616 = v613;
												break 'b111;
											}
										} else {
											v616 = v613;
											break 'b111;
										}
									}
									v617 = bsl_w(v527, v616, v525);
									v618 = orr_r(v526, v527);
									(v293, v294, v295) = (v618, v616, v617);
									break 'b37;
								}
							} else {
								(v293, v294, v295) = (v526, v511, v525);
								break 'b37;
							}
						} else {
							(v293, v294, v295) = (v303, v304, v305);
							break 'b37;
						}
					} else {
						(v293, v294, v295) = (v211, v212, v213);
						break 'b37;
					}
				}
				v296 = bic_r(v214, v293);
				v297 = any(&v296);
				if v297 {
					'b58: {
						v685 = ceq_r(v41, splat(5u32 as u32));
						v686 = and_r(v296, v685);
						v687 = any(&v686);
						if v687 {
							'b63: {
								v691 = lda_u64(add64(a0, splat64(248u64 as u64)), v686);
								v693 = lda_u32(add64(a0, splat64(304u64 as u64)), v686);
								v695 = add64(v691, cat_w(v693, R([vdupq_n_u32(0); 2])));
								v696 = mul_r(splat(8u32 as u32), a5);
								v698 = lda_u32(add64(a0, splat64(312u64 as u64)), v686);
								v701 = add64(v695, cat_w(mul_r(v696, v698), R([vdupq_n_u32(0); 2])));
								v703 = ceq_r(a4, splat(1u32 as u32));
								v704 = and_r(v686, v703);
								v705 = any(&v704);
								if v705 {
									v714 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v715 = cat_w(v45, R([vdupq_n_u32(0); 2]));
									v717 = lo::<2, 4>(bsl_w(v704, { let w0 = l64(v714); let w1 = l64(v715); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v718 = add64(v714, splat64(63u64 as u64));
									v720 = add64(bsl_w(v704, { let w0 = l64(v718); let w1 = l64(v715); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v723 = lt64(v720, cat_w(v57, R([vdupq_n_u32(0); 2])));
									v724 = bic_r(v704, v723);
									v726 = bsl_r(v724, v57, (lo::<2, 4>(v720)));
									(v735, v736, v737) = (v704, v717, v294);
									'l62: loop {
										'b83: {
											v738 = any(&v735);
											if v738 {
												v746 = clt_r(v736, v726);
												v747 = and_r(v735, v746);
												v748 = any(&v747);
												if v748 {
													v752 = mul64(cat_w(v736, R([vdupq_n_u32(0); 2])), v715);
													v756 = lda_u64(add64(v701, cat_w(mul_r(splat(8u32 as u32), v736), R([vdupq_n_u32(0); 2]))), v747);
													v757 = v756;
													v759 = sub64(v757, v61);
													v761 = ge64(v752, add64(v714, splat64(64u64 as u64)));
													v765 = orr_r(v761, ge64(v714, add64(v752, v715)));
													v766 = and_r(v747, v765);
													v767 = bic_r(v747, v766);
													v769 = ge64(v752, v714);
													v770 = bic_r(v767, v769);
													v774 = shlv64(v759, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v752, v714))), R([vdupq_n_u32(0); 2]))), splat(63)));
													v782 = bsl_w(v747, orr_r(v737, bsl_w(v767, bsl_w(v770, shrv64(v759, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v714, v752))), R([vdupq_n_u32(0); 2]))), splat(63))), v774), splat64(0u64 as u64))), v737);
													v783 = bic_r(v747, v293);
													v784 = any(&v783);
													if v784 {
														v787 = add_r(v736, splat(1u32 as u32));
														(v735, v736, v737) = (v783, v787, v782);
														continue 'l62;
													} else {
														v740 = v782;
														break 'b83;
													}
												} else {
													v740 = v737;
													break 'b83;
												}
											} else {
												v740 = v737;
												break 'b83;
											}
										}
										v741 = bic_r(v704, v293);
										v742 = bsl_w(v741, v740, v295);
										v743 = orr_r(v293, v741);
										(v729, v730, v731) = (v743, v740, v742);
										break 'b63;
									}
								} else {
									(v729, v730, v731) = (v293, v294, v295);
									break 'b63;
								}
							}
							v732 = bic_r(v686, v729);
							v733 = any(&v732);
							if v733 {
								v791 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								v792 = cat_w(v53, R([vdupq_n_u32(0); 2]));
								v794 = lo::<2, 4>(bsl_w(v732, { let w0 = l64(v791); let w1 = l64(v792); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
								v795 = add64(v791, splat64(63u64 as u64));
								v797 = add64(bsl_w(v732, { let w0 = l64(v795); let w1 = l64(v792); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
								v800 = lt64(v797, cat_w(v49, R([vdupq_n_u32(0); 2])));
								v801 = bic_r(v732, v800);
								v803 = bsl_r(v801, v49, (lo::<2, 4>(v797)));
								(v806, v807, v808) = (v732, v794, v730);
								'l84: loop {
									'b100: {
										v809 = any(&v806);
										if v809 {
											v816 = clt_r(v807, v803);
											v817 = and_r(v806, v816);
											v818 = any(&v817);
											if v818 {
												v821 = i21cbefba2666b03e(cx, fp.wrapping_add(20480), v817, a0, a3, v807);
												v822 = v821;
												(v825, v826, v827) = (v817, splat(0u32 as u32), v57);
												'l107: loop {
													'b119: {
														v828 = any(&v825);
														if v828 {
															v860 = clt_r(v826, v827);
															v861 = and_r(v825, v860);
															v862 = any(&v861);
															if v862 {
																v866 = R(core::array::from_fn(|r| vshlq_u32(add_r(v826, v827).0[r], vdupq_n_s32(-1))));
																v870 = lda_u64(add64(v701, cat_w(mul_r(splat(8u32 as u32), v866), R([vdupq_n_u32(0); 2]))), v861);
																v873 = lt64s(v870, v822);
																v874 = and_r(v861, v873);
																v875 = bic_r(v861, v873);
																v877 = bsl_r(v874, add_r(v866, splat(1u32 as u32)), v826);
																v878 = bsl_r(v875, v866, v827);
																v879 = bic_r(v861, v729);
																(v825, v826, v827) = (v879, v877, v878);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v830 = bic_r(v817, v729);
													v832 = mul64(cat_w(v807, R([vdupq_n_u32(0); 2])), v792);
													v833 = cat_w(v826, R([vdupq_n_u32(0); 2]));
													v835 = ge64(v832, add64(v791, splat64(64u64 as u64)));
													v839 = orr_r(v835, ge64(v791, add64(v832, v792)));
													v840 = and_r(v830, v839);
													v841 = bic_r(v830, v840);
													v843 = ge64(v832, v791);
													v844 = bic_r(v841, v843);
													v848 = shlv64(v833, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v832, v791))), R([vdupq_n_u32(0); 2]))), splat(63)));
													v856 = bsl_w(v830, orr_r(v808, bsl_w(v841, bsl_w(v844, shrv64(v833, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v791, v832))), R([vdupq_n_u32(0); 2]))), splat(63))), v848), splat64(0u64 as u64))), v808);
													v857 = any(&v830);
													if v857 {
														v882 = add_r(v807, splat(1u32 as u32));
														(v806, v807, v808) = (v830, v882, v856);
														continue 'l84;
													} else {
														v811 = v856;
														break 'b100;
													}
												}
											} else {
												v811 = v808;
												break 'b100;
											}
										} else {
											v811 = v808;
											break 'b100;
										}
									}
									v812 = bsl_w(v732, v811, v731);
									v813 = orr_r(v729, v732);
									(v708, v709) = (v813, v812);
									break 'b58;
								}
							} else {
								(v708, v709) = (v729, v731);
								break 'b58;
							}
						} else {
							(v708, v709) = (v293, v295);
							break 'b58;
						}
					}
					v710 = bic_r(v296, v708);
					v711 = bsl_w(v710, splat64(0u64 as u64), v709);
					v189 = v711;
					break 'b13;
				} else {
					v189 = v295;
					break 'b13;
				}
			} else {
				v189 = v213;
				break 'b13;
			}
		} else {
			v189 = v86;
			break 'b13;
		}
	}
	return v189;
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7a7262bd9d85a27b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: bool, a4: i64, a5: i64) -> R<2> {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v40: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	'b3: {
		v2 = k;
		v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8960), 376);
			v19 = fla((fp as u64).wrapping_add(41216), 376);
			v20 = (fp as u64).wrapping_add(53248);
			i88870a30583ce648(cx, fp.wrapping_add(77824), v2, a0, v14);
			v22 = (fp as u64).wrapping_add(95744);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 376);
			cpy(at((fp as u64).wrapping_add(41216), iota(0), 376), [(v20 as u64); 8], &v2, 376);
			v25 = fla((fp as u64).wrapping_add(41520), 376);
			stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(41520)).wrapping_add(j as u64 * 376)) as *mut u8);
			v27 = fla((fp as u64).wrapping_add(41496), 376);
			stj_u64(v2, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(41496)).wrapping_add(j as u64 * 376)) as *mut u8);
			v29 = fla((fp as u64).wrapping_add(41480), 376);
			stj_u64(v2, a1, |j| (((fp as u64).wrapping_add(41480)).wrapping_add(j as u64 * 376)) as *mut u8);
			v31 = fla((fp as u64).wrapping_add(41488), 376);
			stj_u64(v2, a2, |j| (((fp as u64).wrapping_add(41488)).wrapping_add(j as u64 * 376)) as *mut u8);
			v33 = fla((fp as u64).wrapping_add(65536), 376);
			cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(41216), &v2, 376);
			v35 = fla((fp as u64).wrapping_add(20992), 376);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(65536), &v2, 376);
			cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20992), &v2, 376);
			v38 = i299de39ca2e47a90(cx, fp.wrapping_add(34304), v2, v18);
			(v42, v43, v44, v45, v46) = (v2, v38, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v47 = any(&v42);
				if v47 {
					v50 = cne_r(v43, splat(4294967295u32 as u32));
					v51 = and_r(v42, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = ia4308b50906eeef5(cx, fp.wrapping_add(34304), v51, a0, splat(v14 as u32), v43, splat(2u32 as u32));
							v56 = ia4308b50906eeef5(cx, fp.wrapping_add(34304), v51, a0, splat(v14 as u32), v43, splat(3u32 as u32));
							v57 = (!a3);
							if v57 {
								v60 = lt64s(splat64(a4 as u64), v55);
								v61 = eq64(splat64(a4 as u64), v55);
								v66 = bsl_r(v51, ceq_r(orr_r(v60, and_r(v61, lt64s(splat64(a5 as u64), v56))), R([vdupq_n_u32(0); 2])), splat(if v57 { u32::MAX } else { 0 }));
								v69 = v66;
								break 'b11;
							} else {
								v69 = splat(if v57 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v70 = v69;
							v71 = and_r(v51, v70);
							v72 = bic_r(v51, v71);
							v73 = any(&v72);
							if v73 {
								'b17: {
									v75 = ceq_r(v44, splat(4294967295u32 as u32));
									v76 = v75;
									v77 = bic_r(v72, v76);
									v78 = any(&v77);
									if v78 {
										v85 = lt64s(v55, v45);
										v86 = eq64(v55, v45);
										v90 = bsl_r(v77, orr_r(v85, and_r(v86, lt64s(v56, v46))), v75);
										v93 = v90;
										break 'b17;
									} else {
										v93 = v75;
										break 'b17;
									}
								}
								v94 = v93;
								v95 = and_r(v72, v94);
								v96 = bsl_r(v95, v43, v44);
								v97 = bsl_w(v95, v55, v45);
								v98 = bsl_w(v95, v56, v46);
								(v81, v82, v83) = (v96, v97, v98);
								break 'b16;
							} else {
								(v81, v82, v83) = (v44, v45, v46);
								break 'b16;
							}
						}
						if v52 {
							v100 = i299de39ca2e47a90(cx, fp.wrapping_add(34304), v51, v18);
							(v42, v43, v44, v45, v46) = (v51, v100, v81, v82, v83);
							continue 'l4;
						} else {
							v40 = v81;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7aa747f1767abe73(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<4>;
	let mut v42: R<2>;
	v1 = k;
	v9 = 0u64;
	v10 = add_r(a1, splat(8u32 as u32));
	v13 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v10), 1);
	v14 = add_r(a1, splat(24u32 as u32));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v14), 1);
	v19 = v17;
	v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
	v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
	v25 = add_r(v23, splat(a3.wrapping_mul(776u32) as u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words2(v25)[first(&v36) & 7] as u32);
			v38 = (words2(v13)[first(&v36) & 7] as u32);
			v39 = (words2(a2)[first(&v36) & 7] as u32);
			v40 = ic07582859f682a39(cx, fp.wrapping_add(3072), v36, a0, v37, v38, v39);
			v41 = bsl_w(v36, splat64(v40 as u64), v29);
			v42 = bic_r(v27, v36);
			(v27, v28, v29) = (v42, v36, v41);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `wv_own_set_chain`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7adc7cb49e8c3f67(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> bool {
	let mut v3: R<2>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v73: bool;
	let mut v61: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v79: u32;
	let mut v77: u32;
	let mut v80: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v91: u32;
	let mut v92: bool;
	'b3: {
		v3 = k;
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(244u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v22.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v39 = (((v22.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v32.wrapping_mul(v24).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = (((v26.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v26.wrapping_add(((v41.wrapping_add(4u32.wrapping_mul(v39)) as u64))) as u64)) as *const u32).read_unaligned();
		v50 = (((v26.wrapping_add(((v46.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v51 = i708fbc1572d69e1f(cx, fp.wrapping_add(10752), v3, v26, v39, v50);
		v54 = (((v26.wrapping_add(((v51 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v54 != 6u32)) {
			v73 = false;
			break 'b3;
		} else {
			v61 = (((v26.wrapping_add(((v51.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((((v61 & 16777216u32)) != 0u32)) {
				v73 = false;
				break 'b3;
			} else {
				'b8: {
					v69 = (((v26.wrapping_add(((v51.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v70 = ifa6571dbf67a89d4(cx, fp.wrapping_add(10752), v3, v28, v69);
					if ((v70 == 4294967295u32)) {
						v79 = 4294967295u32;
						break 'b8;
					} else {
						v77 = ia13b1a2c1c3e0a95(cx, fp.wrapping_add(10752), v3, v28, a0.wrapping_add(208u64), v70);
						v79 = v77;
						break 'b8;
					}
				}
				v80 = (v79 != 4294967295u32);
				if v80 {
					v83 = v30.wrapping_mul(8u32).wrapping_add(v79);
					v85 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v91 = (((v28.wrapping_add(((v85.wrapping_add(128u32.wrapping_mul(v83)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					v73 = v92;
					break 'b3;
				} else {
					v73 = v80;
					break 'b3;
				}
			}
		}
	}
	return v73;
}

