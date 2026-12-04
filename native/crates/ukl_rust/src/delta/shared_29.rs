//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_put`, called.
pub(super) unsafe fn i49b1a97ee298fae1(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>, a4: R<4>, a5: i64, a6: R<4>, a7: R<4>) {
	let mut v1: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64 + 3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64 + 3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64 + 3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64 + 3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64 + 3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64 + 3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64 + 3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64 + 3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, v58, 0u32, a2);
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v60, v61, 1u32, a3);
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v73, v74, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v80, v81, 3u32, a5);
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, v84, 4u32, a6);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, v87, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				i491a0d0520072884(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}

/// `wv_crows`, called.
pub(super) unsafe fn i49d0be3367254e01(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

/// `own_of`, called.
pub(super) unsafe fn i4a006dc9170e63f2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v3: R<2>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<4>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v55: R<4>;
	'b3: {
		v3 = k;
		v12 = fla(cx.fp as u64 + 6912, 240);
		{ let i = words2(iota(0)); stj_u64(v3, a1, |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
		v14 = fla(cx.fp as u64 + 6920, 240);
		{ let i = words2(iota(0)); stj_u64(v3, add64(a1, splat64(((((623u32 & ((!63u32)))) as u64)) as u64)), |j| (((cx.fp as u64 + 6920)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
		v20 = fla(cx.fp as u64 + 6928, 240);
		v22 = lda_u64(add64(a1, splat64(336u64 as u64)), v3);
		{ let i = words2(iota(0)); stj_u32(v3, (lo::<2, 4>(v22)), |j| (((cx.fp as u64 + 6928)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
		v25 = fla(cx.fp as u64 + 6932, 240);
		v27 = lda_u32(add64(a0, splat64(204u64 as u64)), v3);
		v28 = fla(cx.fp as u64 + 14592, 64);
		v29 = (l64(a1)[first(&v3)] as u64);
		v31 = eq64(a1, splat64(v29 as u64));
		v32 = bic_r(v3, v31);
		v33 = any(&v32);
		if v33 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, a1, v27);
			v36 = fla(cx.fp as u64 + 27648, 64);
			cpy(at((cx.fp as u64 + 14592), iota(0), 64), at((cx.fp as u64 + 27648), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, v29, v27);
			v40 = fla(cx.fp as u64 + 27648, 64);
			cpy(at((cx.fp as u64 + 14592), iota(0), 64), at((cx.fp as u64 + 27648), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	v44 = ld_u32(((cx.fp as u64 + 14592).wrapping_add(60u64)) as *const u8, iota(0), 64);
	{ let i = words2(iota(0)); stj_u32(v3, v44, |j| (((cx.fp as u64 + 6932)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	v46 = fla(cx.fp as u64 + 6936, 240);
	v48 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v50 = lda_u32(add64(v48, splat64(12u64 as u64)), v3);
	{ let i = words2(iota(0)); stj_u8(v3, and_r(cne_r(v50, splat(0u32 as u32)), splat(1)), |j| (((cx.fp as u64 + 6936)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	cpy(at((cx.fp as u64 + 6912).wrapping_add(32u64), iota(0), 240), l64(a0), &v3, 208);
	v55 = fla(cx.fp as u64 + 16896, 240);
	cpy(at((cx.fp as u64 + 16896), iota(0), 240), at((cx.fp as u64 + 6912), iota(0), 240), &v3, 240);
	return ;
}

/// `consolidate_header_inner`, called.
pub(super) unsafe fn i4a38af2eb694f718(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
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
			v108 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v109 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			i474d9280e17233c0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(0u64), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `text_utf8`, called.
pub(super) unsafe fn i4a61d967f8e49447(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v12: u32;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v52: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v79: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v100: R<2>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	'b5: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v22 = (l64(a1)[first(&v6)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = clt_r(a0, splat(128u32 as u32));
				v30 = and_r(v6, v29);
				v31 = any(&v30);
				if v31 {
					sta_u32(a1, v30, a0);
					(v40, v41) = (v30, 1u32);
					break 'b6;
				} else {
					(v40, v41) = (v9, v12);
					break 'b6;
				}
			}
			v42 = bic_r(v6, v40);
			v43 = any(&v42);
			if v43 {
				'b11: {
					v46 = clt_r(a0, splat(2048u32 as u32));
					v47 = and_r(v42, v46);
					v48 = any(&v47);
					if v48 {
						v52 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
						sta_u32(a1, v47, orr_r(v52, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						v58 = bsl_r(v47, splat(2u32 as u32), splat(v41 as u32));
						v59 = orr_r(v40, v47);
						(v62, v63) = (v59, v58);
						break 'b11;
					} else {
						(v62, v63) = (v40, splat(v41 as u32));
						break 'b11;
					}
				}
				v64 = bic_r(v42, v62);
				v65 = any(&v64);
				if v65 {
					'b16: {
						v68 = clt_r(a0, splat(65536u32 as u32));
						v69 = and_r(v64, v68);
						v70 = any(&v69);
						if v70 {
							v74 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
							v79 = orr_r(v74, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
							sta_u32(a1, v69, orr_r(v79, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
							v85 = bsl_r(v69, splat(3u32 as u32), v63);
							v86 = orr_r(v62, v69);
							(v89, v90) = (v86, v85);
							break 'b16;
						} else {
							(v89, v90) = (v62, v63);
							break 'b16;
						}
					}
					v91 = bic_r(v64, v89);
					v92 = any(&v91);
					if v92 {
						v95 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
						v100 = orr_r(v95, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v105 = orr_r(v100, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						sta_u32(a1, v91, orr_r(v105, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))));
						v111 = bsl_r(v91, splat(4u32 as u32), v90);
						v35 = v111;
						break 'b5;
					} else {
						v35 = v90;
						break 'b5;
					}
				} else {
					v35 = v63;
					break 'b5;
				}
			} else {
				v35 = splat(v41 as u32);
				break 'b5;
			}
		} else {
			v33 = ie8ec2fb628c396a6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `rr_entry`, called.
pub(super) unsafe fn i4aa7c36e865c152f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v27: R<2>;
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
			v20 = i46e7b84bdbbd25cd(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v17, v18, v19, a1);
			v25 = lda_u32(add64(v15, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v20)), R([vdupq_n_u32(0); 2]))), v0);
			v29 = v25;
			break 'b3;
		} else {
			v27 = i780b44dd83e59cea(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `own_row`, called.
pub(super) unsafe fn i4adb9edd45d6bbfc(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v66: bool;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v98: i64;
	let mut v100: R<2>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v91: R<2>;
	let mut v133: bool;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v135: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v203: bool;
	let mut v160: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v205: R<4>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v221: R<2>;
	let mut v223: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v232: R<2>;
	let mut v239: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v246: R<4>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v254: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v195: R<2>;
	let mut v269: R<2>;
	'b5: {
		v8 = k;
		v20 = (l64(a0)[first(&v8)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v8, v22);
		v24 = (l64(a1)[first(&v8)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = add64(a1, splat64(48u64 as u64));
			v32 = lda_u32(v31, v8);
			v33 = add64(a1, splat64(44u64 as u64));
			v34 = lda_u32(v33, v8);
			v36 = ceq_r(v32, v34);
			v37 = and_r(v8, v36);
			v38 = bic_r(v8, v37);
			v39 = any(&v38);
			if v39 {
				'b9: {
					v45 = lda_u64(a1, v38);
					v47 = lda_u32(add64(v45, splat64(36u64 as u64)), v38);
					v49 = ceq_r(v47, splat(0u32 as u32));
					v50 = and_r(v38, v49);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(v33, v50);
						(v62, v63, v64, v65) = (v50, v54, splat(4294967295u32 as u32), v37);
						'l8: loop {
							'b16: {
								v66 = any(&v62);
								if v66 {
									v74 = lda_u32(v31, v62);
									v76 = clt_r(v63, v74);
									v77 = and_r(v62, v76);
									v78 = any(&v77);
									if v78 {
										v81 = i52c5a326a75d60ae(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v77, a0, a1, v63, a2);
										v82 = v81;
										v83 = and_r(v77, v82);
										v84 = bsl_r(v83, v63, v64);
										v85 = orr_r(v65, v83);
										v86 = bic_r(v77, v85);
										v87 = any(&v86);
										if v87 {
											v91 = bsl_r(v86, add_r(v63, splat(1u32 as u32)), v63);
											(v62, v63, v64, v65) = (v86, v91, v84, v85);
											continue 'l8;
										} else {
											(v68, v69) = (v85, v84);
											break 'b16;
										}
									} else {
										(v68, v69) = (v65, v64);
										break 'b16;
									}
								} else {
									(v68, v69) = (v65, v64);
									break 'b16;
								}
							}
							v70 = bic_r(v50, v68);
							v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
							v72 = orr_r(v68, v70);
							(v57, v58) = (v72, v71);
							break 'b9;
						}
					} else {
						(v57, v58) = (v37, splat(4294967295u32 as u32));
						break 'b9;
					}
				}
				v59 = bic_r(v38, v57);
				v60 = any(&v59);
				if v60 {
					'b22: {
						v94 = lda_u64(a1, v59);
						v95 = lda_u64(a1, v59);
						v98 = (((112u32 & ((!7u32)))) as i64);
						v100 = lda_u32(add64(v95, splat64(112u64 as u64)), v59);
						v106 = add64(v94, cat_w((lo::<2, 4>(add64(splat64(v98 as u64), mul64(sx64(v100), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
						v108 = lda_u32(add64(v106, splat64(0u64 as u64)), v59);
						v110 = lda_u32(add64(v106, splat64(4u64 as u64)), v59);
						v112 = cne_r(v110, splat(0u32 as u32));
						v113 = and_r(v59, v112);
						v114 = any(&v113);
						if v114 {
							v118 = lda_u16(add64(v106, splat64(8u64 as u64)), v113);
							v119 = v118;
							v120 = i0bcb29eb17f3c6ae(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v113, a0, a2, v119);
							v121 = lda_u32(v33, v113);
							v122 = lda_u32(v31, v113);
							(v130, v131, v132) = (v113, v121, v122);
							'l21: loop {
								'b29: {
									v133 = any(&v130);
									if v133 {
										v138 = clt_r(v131, v132);
										v139 = and_r(v130, v138);
										v140 = any(&v139);
										if v140 {
											v144 = R(core::array::from_fn(|r| vshlq_u32(add_r(v131, v132).0[r], vdupq_n_s32(-1))));
											v145 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v139, a1, v144, v119);
											v147 = lt64s(v145, v120);
											v148 = and_r(v139, v147);
											v149 = bic_r(v139, v147);
											v151 = bsl_r(v148, add_r(v144, splat(1u32 as u32)), v131);
											v152 = bsl_r(v149, v144, v132);
											v153 = bic_r(v139, v57);
											(v130, v131, v132) = (v153, v151, v152);
											continue 'l21;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								}
								v135 = bic_r(v113, v57);
								(v156, v157, v158, v159) = (v135, v131, v58, v57);
								'l31: loop {
									'b41: {
										v160 = any(&v156);
										if v160 {
											'b45: {
												v168 = lda_u32(v31, v156);
												v169 = clt_r(v157, v168);
												v170 = v169;
												v171 = and_r(v156, v170);
												v172 = any(&v171);
												if v172 {
													v175 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v171, a1, v157, v119);
													v177 = bsl_r(v171, eq64(v175, v120), v169);
													v180 = v177;
													break 'b45;
												} else {
													v180 = v169;
													break 'b45;
												}
											}
											v181 = v180;
											v182 = and_r(v156, v181);
											v183 = any(&v182);
											if v183 {
												v185 = i52c5a326a75d60ae(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v182, a0, a1, v157, a2);
												v186 = v185;
												v187 = and_r(v182, v186);
												v188 = bsl_r(v187, v157, v158);
												v189 = orr_r(v159, v187);
												v190 = bic_r(v182, v189);
												v191 = any(&v190);
												if v191 {
													v195 = bsl_r(v190, add_r(v157, splat(1u32 as u32)), v157);
													(v156, v157, v158, v159) = (v190, v195, v188, v189);
													continue 'l31;
												} else {
													(v162, v163) = (v189, v188);
													break 'b41;
												}
											} else {
												(v162, v163) = (v159, v158);
												break 'b41;
											}
										} else {
											(v162, v163) = (v159, v158);
											break 'b41;
										}
									}
									v164 = bic_r(v135, v162);
									v165 = bsl_r(v164, splat(4294967295u32 as u32), v163);
									v166 = orr_r(v162, v164);
									(v125, v126) = (v166, v165);
									break 'b22;
								}
							}
						} else {
							(v125, v126) = (v57, v58);
							break 'b22;
						}
					}
					v127 = bic_r(v59, v125);
					v128 = any(&v127);
					if v128 {
						(v200, v201, v202) = (v127, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
						'l30: loop {
							'b38: {
								v203 = any(&v200);
								if v203 {
									v211 = clt_r(v201, v108);
									v212 = and_r(v200, v211);
									v213 = any(&v212);
									if v213 {
										v216 = lda_u64(a1, v212);
										v217 = add64(v106, splat64(8u64 as u64));
										v221 = lda_u16(add64(v217, cat_w(mul_r(splat(2u32 as u32), v201), R([vdupq_n_u32(0); 2]))), v212);
										v223 = i0bcb29eb17f3c6ae(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v212, a0, a2, v221);
										v225 = ie813978ce3be84b1(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v212, v216, 0u32, v202, v223);
										v226 = bsl_w(v212, v225, v202);
										v227 = bic_r(v212, v125);
										v228 = any(&v227);
										if v228 {
											v232 = bsl_r(v227, add_r(v201, splat(1u32 as u32)), v201);
											(v200, v201, v202) = (v227, v232, v226);
											continue 'l30;
										} else {
											v205 = v226;
											break 'b38;
										}
									} else {
										v205 = v202;
										break 'b38;
									}
								} else {
									v205 = v202;
									break 'b38;
								}
							}
							v206 = lda_u64(a1, v127);
							v207 = i60f67929296d798f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v127, v206, 0u32, 0u32, v205);
							v208 = v207;
							(v235, v236, v237, v238) = (v127, splat(0u32 as u32), v126, v125);
							'l44: loop {
								'b52: {
									v239 = any(&v235);
									if v239 {
										v246 = v208;
										v249 = clt_r(v236, (lo::<2, 4>(v246)));
										v250 = and_r(v235, v249);
										v251 = any(&v250);
										if v251 {
											v254 = lda_u64(a1, v250);
											v258 = i040184fdfe0521db(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v250, v254, 0u32, splat(0u32 as u32), add_r((lo::<2, 4>(shr64(v246, (32u64 as u32) % 64))), v236));
											v259 = i52c5a326a75d60ae(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v250, a0, a1, v258, a2);
											v260 = v259;
											v261 = and_r(v250, v260);
											v262 = bsl_r(v261, v258, v237);
											v263 = orr_r(v238, v261);
											v264 = bic_r(v250, v263);
											v265 = any(&v264);
											if v265 {
												v269 = bsl_r(v264, add_r(v236, splat(1u32 as u32)), v236);
												(v235, v236, v237, v238) = (v264, v269, v262, v263);
												continue 'l44;
											} else {
												(v241, v242) = (v263, v262);
												break 'b52;
											}
										} else {
											(v241, v242) = (v238, v237);
											break 'b52;
										}
									} else {
										(v241, v242) = (v238, v237);
										break 'b52;
									}
								}
								v243 = bic_r(v127, v241);
								v244 = bsl_r(v243, splat(4294967295u32 as u32), v242);
								v43 = v244;
								break 'b5;
							}
						}
					} else {
						v43 = v126;
						break 'b5;
					}
				} else {
					v43 = v58;
					break 'b5;
				}
			} else {
				v43 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v41 = i5277c09d5aa2171f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v20, v24, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `wave_head_scan`'s chunk of every lane.
pub(super) unsafe fn i4adf156748188ded(cx: Cx) {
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
	ic089527e43b393f8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `kept_of`, called.
pub(super) unsafe fn i4aebf977f4253591(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<4>, a5: i32, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v36: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v55: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v61: u32;
	let mut v66: R<2>;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v96: R<2>;
	let mut v103: R<2>;
	let mut v82: u32;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = fla(cx.fp as u64 + 8192, 352);
	v24 = fla(cx.fp as u64 + 19456, 352);
	i388a69717b2c65e4(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v22, a2, a4);
	v26 = fla(cx.fp as u64 + 61440, 352);
	cpy(at((cx.fp as u64 + 19456), iota(0), 352), at((cx.fp as u64 + 61440), iota(0), 352), &v2, 352);
	cpy(at((cx.fp as u64 + 8192), iota(0), 352), at((cx.fp as u64 + 19456), iota(0), 352), &v2, 352);
	v29 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v23);
	(v31, v32, v33) = (v2, v29, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = cne_r(v32, splat(4294967295u32 as u32));
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b11: {
						v44 = ice67457db83006cf(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v40, a0, a1, v32);
						v46 = ceq_r(v44, R([vdupq_n_u32(0); 2]));
						v47 = and_r(v40, v46);
						v48 = bic_r(v40, v47);
						v49 = any(&v48);
						if v49 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v49 {
											if ((0u32 < a3)) {
												v61 = 0u32;
												'l22: loop {
													v62 = add_r(splat(a7 as u32), v33);
													v63 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v48, a0, v22, v32, v61);
													i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v48, splat64(a6 as u64), v62, splat(v61 as u32), v63);
													if v49 {
														v82 = v61.wrapping_add(1u32);
														if v49 {
															if ((v82 < a3)) {
																v61 = v82;
																continue 'l22;
															} else {
																break 'b19;
															}
														} else {
															break 'b19;
														}
													} else {
														break 'b19;
													}
												}
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v66 = add_r(splat(a7 as u32), v33);
									v68 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v69 = mul_r(splat(4u32 as u32), v66);
									{ let i = words2(v69); stj_u32(v48, splat(a5 as u32), |j| ((0u64.wrapping_add((v68 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v48, splat64(a6 as u64), v66, splat(a5 as u32));
									break 'b14;
								} else {
									break 'b14;
								}
							}
							'b25: {
								if ((a8 != 0u64)) {
									if ((((a5 as u32)) == a10)) {
										v96 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v33)));
										{ let i = words2(v96); stj_u64(v48, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b25;
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
							v103 = bsl_r(v48, add_r(v33, splat(1u32 as u32)), v33);
							v55 = v103;
							break 'b11;
						} else {
							v55 = v33;
							break 'b11;
						}
					}
					if v41 {
						v105 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v40, v23);
						v106 = bsl_r(v40, v105, v32);
						(v31, v32, v33) = (v40, v106, v55);
						continue 'l1;
					} else {
						v36 = v55;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		return v36;
	}
}

/// `chains_finish_inner`, called.
pub(super) unsafe fn i4af31f228a714341(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v28: R<2>;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v71: bool;
	let mut v88: u64;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v117: R<4>;
	let mut v119: R<2>;
	let mut v123: R<4>;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v178: R<4>;
	let mut v182: u64;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v275: bool;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v246: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: bool;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v249: R<4>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v284: R<2>;
	let mut v287: R<4>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v338: bool;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v298: R<2>;
	let mut v303: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: u64;
	let mut v310: u32;
	let mut v311: u32;
	let mut v312: u32;
	let mut v313: bool;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v347: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v397: bool;
	let mut v323: R<2>;
	let mut v367: u64;
	let mut v368: u32;
	let mut v369: u32;
	let mut v370: u32;
	let mut v371: bool;
	let mut v372: R<2>;
	let mut v375: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: bool;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v406: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v440: bool;
	let mut v332: R<2>;
	let mut v382: R<4>;
	let mut v383: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v455: R<2>;
	let mut v458: R<2>;
	let mut v462: R<2>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v392: R<2>;
	let mut v428: R<2>;
	let mut v475: u64;
	let mut v476: u32;
	let mut v477: u32;
	let mut v478: u32;
	let mut v479: bool;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v628: R<2>;
	let mut v630: R<2>;
	let mut v632: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v501: bool;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v651: bool;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v624: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: bool;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v514: R<2>;
	let mut v518: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v668: R<2>;
	let mut v671: R<2>;
	let mut v675: R<2>;
	let mut v679: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: bool;
	let mut v544: R<2>;
	let mut v547: R<2>;
	let mut v687: R<2>;
	let mut v688: R<4>;
	let mut v689: R<2>;
	let mut v690: R<4>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<4>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1114: bool;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: bool;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v718: u64;
	let mut v719: u32;
	let mut v720: u32;
	let mut v721: u32;
	let mut v722: bool;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v1125: R<4>;
	let mut v1127: R<2>;
	let mut v1131: R<2>;
	let mut v1132: R<2>;
	let mut v1133: bool;
	let mut v590: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: bool;
	let mut v601: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v750: bool;
	let mut v735: R<2>;
	let mut v736: bool;
	let mut v1135: R<4>;
	let mut v607: u64;
	let mut v608: u32;
	let mut v609: u32;
	let mut v610: u32;
	let mut v611: u32;
	let mut v612: bool;
	let mut v613: R<2>;
	let mut v616: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v605: R<2>;
	let mut v620: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: bool;
	let mut v1083: R<2>;
	let mut v617: R<2>;
	let mut v758: R<2>;
	let mut v763: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v772: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v787: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v798: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v810: R<4>;
	let mut v811: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v828: bool;
	let mut v822: R<2>;
	let mut v823: bool;
	let mut v856: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: bool;
	let mut v830: R<2>;
	let mut v1079: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v872: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: bool;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v841: R<2>;
	let mut v844: R<4>;
	let mut v845: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: bool;
	let mut v883: R<2>;
	let mut v887: R<2>;
	let mut v895: R<2>;
	let mut v896: bool;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: bool;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v911: R<2>;
	let mut v919: R<2>;
	let mut v995: R<2>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v920: bool;
	let mut v999: bool;
	let mut v922: R<2>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: bool;
	let mut v1005: R<2>;
	let mut v1006: R<2>;
	let mut v1007: bool;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: bool;
	let mut v939: R<2>;
	let mut v1012: R<2>;
	let mut v1016: R<2>;
	let mut v1020: R<2>;
	let mut v1024: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1031: R<2>;
	let mut v1034: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1039: bool;
	let mut v945: u64;
	let mut v946: u32;
	let mut v947: u32;
	let mut v948: u32;
	let mut v949: u32;
	let mut v950: bool;
	let mut v951: R<2>;
	let mut v954: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v943: bool;
	let mut v1043: R<2>;
	let mut v1044: u64;
	let mut v1045: u32;
	let mut v1046: u32;
	let mut v1047: u32;
	let mut v1048: u32;
	let mut v1049: bool;
	let mut v1050: R<2>;
	let mut v1053: R<2>;
	let mut v1072: R<4>;
	let mut v1073: R<2>;
	let mut v955: R<2>;
	let mut v958: R<2>;
	let mut v966: R<2>;
	let mut v1054: R<2>;
	let mut v1055: R<2>;
	let mut v1057: R<2>;
	let mut v1062: R<2>;
	let mut v1063: R<2>;
	let mut v1064: bool;
	let mut v967: bool;
	let mut v1067: R<2>;
	let mut v969: R<2>;
	let mut v970: R<2>;
	let mut v971: bool;
	let mut v975: R<2>;
	let mut v983: R<2>;
	let mut v984: bool;
	let mut v987: R<2>;
	v28 = k;
	v58 = R([vdupq_n_u32(0); 2]);
	v59 = 0u32;
	v71 = false;
	v88 = (l64(a3)[first(&v28)] as u64);
	v90 = eq64(a3, splat64(v88 as u64));
	v91 = bic_r(v28, v90);
	v92 = any(&v91);
	if v92 {
		v94 = (cx.fp as u64 + 7936);
		v95 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v97 = (cx.fp as u64 + 62464);
		{ let f = [(v97 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v95 as u64) as *mut u8, 176); }
		{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
		v100 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
		v102 = ceq_r(v100, splat(4294967295u32 as u32));
		v103 = and_r(v28, v102);
		v104 = bic_r(v28, v103);
		v105 = any(&v104);
		if v105 {
			'b7: {
				v109 = (words2(v100)[first(&v104)] as u32);
				v110 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v104, a5, a3, v109);
				v112 = lda_u32(add64(a3, splat64(12u64 as u64)), v104);
				v117 = bsl_w(v104, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v100, v112), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v119 = lda_u32(add64(a3, splat64(16u64 as u64)), v104);
				v123 = bsl_w(v104, add64(splat64(a2 as u64), cat_w(mul_r(v100, v119), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v129 = mul64(cat_w(mul_r(v100, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v131 = bsl_w(v104, add64(splat64(a4 as u64), v129), splat64(a4 as u64));
				v133 = bsl_w(v104, add64(splat64(a5 as u64), v129), splat64(a5 as u64));
				v136 = add_r(mul_r(sub_r(splat(a27 as u32), v110), splat(8u32 as u32)), a28);
				v137 = lda_u32(a3, v104);
				v142 = lda_u32(add64(v131, mul64(cat_w(add_r(splat(0u32 as u32), v137), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v104);
				v143 = cge_r(v136, v142);
				v144 = v143;
				v145 = bic_r(v104, v144);
				v146 = any(&v145);
				if v146 {
					v150 = lda_u32(add64(v133, splat64(360u64 as u64)), v145);
					v151 = cne_r(v150, splat(0u32 as u32));
					v152 = v151;
					v153 = bic_r(v145, v152);
					v155 = lda_u32(add64(v133, splat64(364u64 as u64)), v153);
					v158 = bsl_r(v145, orr_r(v151, cne_r(v155, splat(0u32 as u32))), v143);
					v161 = v158;
					break 'b7;
				} else {
					v161 = v143;
					break 'b7;
				}
			}
			v162 = v161;
			v163 = and_r(v104, v162);
			v164 = orr_r(v103, v163);
			v165 = bic_r(v104, v164);
			v166 = any(&v165);
			if v166 {
				'b12: {
					v168 = fla(cx.fp as u64 + 19968, 208);
					v169 = fla(cx.fp as u64 + 26624, 208);
					v170 = (l64(v123)[first(&v165)] as u64);
					v172 = eq64(v123, splat64(v170 as u64));
					v173 = bic_r(v165, v172);
					v174 = any(&v173);
					if v174 {
						i143301b178990149(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v165, splat64(v94 as u64), v123);
						v178 = fla(cx.fp as u64 + 59904, 208);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 59904), iota(0), 208), &v165, 208);
						break 'b12;
					} else {
						ifeb16811ed7153c4(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v165, v94, v170);
						v182 = (cx.fp as u64 + 59904);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v182 as u64); 8], &v165, 208);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v165, 208);
				v187 = lda_u32(add64(v117, splat64(40u64 as u64)), v165);
				v188 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v165, v94, v187);
				v189 = ie3a1eb750193272e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v165, splat64(v94 as u64), v123);
				v191 = lda_u32(add64(v188, splat64(484u64 as u64)), v165);
				v193 = lda_u32(add64(v188, splat64(480u64 as u64)), v165);
				v195 = lda_u32(add64(v188, splat64(488u64 as u64)), v165);
				v196 = add64(v188, splat64(504u64 as u64));
				v197 = lda_u32(v196, v165);
				(v199, v200, v201) = (v165, splat(0u32 as u32), splat(v59 as u32));
				'l13: loop {
					'b18: {
						v202 = any(&v199);
						if v202 {
							v205 = clt_r(v200, v189);
							v206 = and_r(v199, v205);
							v207 = any(&v206);
							if v207 {
								'b25: {
									v211 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v200));
									v214 = lda_u32(add64(v188, cat_w(v211, R([vdupq_n_u32(0); 2]))), v206);
									v218 = lda_u32(add64(v188, cat_w(add_r(v211, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v206);
									v222 = lda_u32(add64(v188, cat_w(add_r(v211, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v206);
									v223 = ceq_r(v222, splat(0u32 as u32));
									v226 = and_r(v223, cgt_r(v218, splat(0u32 as u32)));
									v227 = and_r(v206, v226);
									v228 = any(&v227);
									if v228 {
										'b29: {
											v235 = lda_u32(add64(v188, cat_w(add_r(v195, mul_r(splat(4u32 as u32), v214)), R([vdupq_n_u32(0); 2]))), v227);
											v239 = lda_u32(add64(v188, cat_w(add_r(v235, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v227);
											v240 = cne_r(v239, splat(0u32 as u32));
											v241 = v240;
											v242 = and_r(v227, v241);
											v243 = any(&v242);
											if v243 {
												v259 = (l64(v188)[first(&v242)] as u64);
												v260 = (words2(v235)[first(&v242)] as u32);
												v261 = if930789122f90fb5(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v242, v259, v260);
												v262 = bsl_r(v242, splat(if v261 { u32::MAX } else { 0 }), v240);
												v265 = v262;
												break 'b29;
											} else {
												v265 = v240;
												break 'b29;
											}
										}
										v266 = bsl_r(v227, v265, splat(if false { u32::MAX } else { 0 }));
										v246 = v266;
										break 'b25;
									} else {
										v246 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v249 = add64(v188, cat_w(add_r(v211, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
								v250 = v246;
								v251 = and_r(v206, v250);
								v252 = bic_r(v206, v250);
								v254 = bsl_r(v252, splat(0u32 as u32), bsl_r(v251, splat(1u32 as u32), v201));
								sta_u32(v249, v206, v254);
								v256 = bic_r(v206, v164);
								v257 = any(&v256);
								if v257 {
									v269 = bsl_r(v256, add_r(v200, splat(1u32 as u32)), v200);
									(v199, v200, v201) = (v256, v269, v254);
									continue 'l13;
								} else {
									(v272, v273, v274) = (v165, splat(0u32 as u32), splat(v59 as u32));
									break 'b18;
								}
							} else {
								(v272, v273, v274) = (v165, splat(0u32 as u32), splat(v59 as u32));
								break 'b18;
							}
						} else {
							(v272, v273, v274) = (v165, splat(0u32 as u32), splat(v59 as u32));
							break 'b18;
						}
					}
					'l18: loop {
						'b28: {
							v275 = any(&v272);
							if v275 {
								v278 = clt_r(v273, v189);
								v279 = and_r(v272, v278);
								v280 = any(&v279);
								if v280 {
									'b36: {
										v284 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v273));
										v287 = add64(v188, cat_w(add_r(v284, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
										v288 = lda_u32(v287, v279);
										v290 = cne_r(and_r(v288, splat(1u32 as u32)), splat(0u32 as u32));
										v291 = v290;
										v292 = and_r(v279, v291);
										v293 = any(&v292);
										if v293 {
											v298 = lda_u32(add64(v188, cat_w(v284, R([vdupq_n_u32(0); 2]))), v292);
											v303 = lda_u32(add64(v188, cat_w(add_r(v195, mul_r(splat(4u32 as u32), v298)), R([vdupq_n_u32(0); 2]))), v292);
											v307 = lda_u32(add64(v188, cat_w(add_r(v303, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v292);
											v308 = bsl_r(v292, v307, v274);
											v309 = (l64(v188)[first(&v292)] as u64);
											v310 = (words2(v189)[first(&v292)] as u32);
											v311 = (words2(v195)[first(&v292)] as u32);
											v312 = (words2(v308)[first(&v292)] as u32);
											v313 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v292, v309, v310, v311, v312, v312);
											v314 = bsl_r(v292, splat(if v313 { u32::MAX } else { 0 }), v290);
											(v317, v318) = (v314, v308);
											break 'b36;
										} else {
											(v317, v318) = (v290, v274);
											break 'b36;
										}
									}
									'b46: {
										v319 = v317;
										v320 = and_r(v279, v319);
										v321 = any(&v320);
										if v321 {
											v323 = lda_u32(v287, v320);
											sta_u32(v287, v320, orr_r(v323, splat(2u32 as u32)));
											break 'b46;
										} else {
											break 'b46;
										}
									}
									v328 = bic_r(v279, v164);
									v329 = any(&v328);
									if v329 {
										v332 = bsl_r(v328, add_r(v273, splat(1u32 as u32)), v273);
										(v272, v273, v274) = (v328, v332, v318);
										continue 'l18;
									} else {
										(v335, v336, v337) = (v165, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b28;
									}
								} else {
									(v335, v336, v337) = (v165, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b28;
								}
							} else {
								(v335, v336, v337) = (v165, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b28;
							}
						}
						'l28: loop {
							'b39: {
								v338 = any(&v335);
								if v338 {
									v341 = clt_r(v336, v189);
									v342 = and_r(v335, v341);
									v343 = any(&v342);
									if v343 {
										'b47: {
											v347 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v336));
											v351 = lda_u32(add64(v188, cat_w(add_r(v347, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v342);
											v352 = ceq_r(v351, splat(0u32 as u32));
											v353 = v352;
											v354 = and_r(v342, v353);
											v358 = lda_u32(add64(v188, cat_w(add_r(v347, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v354);
											v361 = bsl_r(v342, and_r(v352, cgt_r(v358, splat(0u32 as u32))), v337);
											v362 = v361;
											v363 = and_r(v342, v362);
											v364 = any(&v363);
											if v364 {
												v367 = (l64(v188)[first(&v363)] as u64);
												v368 = (words2(v189)[first(&v363)] as u32);
												v369 = (words2(v195)[first(&v363)] as u32);
												v370 = (words2(v336)[first(&v363)] as u32);
												v371 = i6b8c6bbf330ee88f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v363, v367, v368, v369, v370);
												v372 = bsl_r(v363, splat(if v371 { u32::MAX } else { 0 }), v361);
												v375 = v372;
												break 'b47;
											} else {
												v375 = v361;
												break 'b47;
											}
										}
										'b59: {
											v376 = v375;
											v377 = and_r(v342, v376);
											v378 = any(&v377);
											if v378 {
												v382 = add64(v188, cat_w(add_r(v347, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
												v383 = lda_u32(v382, v377);
												sta_u32(v382, v377, orr_r(v383, splat(8u32 as u32)));
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v388 = bic_r(v342, v164);
										v389 = any(&v388);
										if v389 {
											v392 = bsl_r(v388, add_r(v336, splat(1u32 as u32)), v336);
											(v335, v336, v337) = (v388, v392, v361);
											continue 'l28;
										} else {
											(v395, v396) = (v165, splat(0u32 as u32));
											break 'b39;
										}
									} else {
										(v395, v396) = (v165, splat(0u32 as u32));
										break 'b39;
									}
								} else {
									(v395, v396) = (v165, splat(0u32 as u32));
									break 'b39;
								}
							}
							'l39: loop {
								'b50: {
									v397 = any(&v395);
									if v397 {
										v400 = clt_r(v396, v189);
										v401 = and_r(v395, v400);
										v402 = any(&v401);
										if v402 {
											'b60: {
												v406 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v396));
												v410 = lda_u32(add64(v188, cat_w(add_r(v406, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v401);
												v413 = cne_r(and_r(v410, splat(8u32 as u32)), splat(0u32 as u32));
												v414 = and_r(v401, v413);
												v415 = any(&v414);
												if v415 {
													sta_u32(add64(v188, cat_w(add_r(v406, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v414, splat(9u32 as u32));
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v424 = bic_r(v401, v164);
											v425 = any(&v424);
											if v425 {
												v428 = bsl_r(v424, add_r(v396, splat(1u32 as u32)), v396);
												(v395, v396) = (v424, v428);
												continue 'l39;
											} else {
												(v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v165, splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b50;
											}
										} else {
											(v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v165, splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b50;
										}
									} else {
										(v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v165, splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b50;
									}
								}
								'l50: loop {
									'b63: {
										v440 = any(&v431);
										if v440 {
											v449 = clt_r(v432, v189);
											v450 = and_r(v431, v449);
											v451 = any(&v450);
											if v451 {
												'b73: {
													v455 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v432));
													v458 = lda_u32(add64(v188, cat_w(v455, R([vdupq_n_u32(0); 2]))), v450);
													v462 = lda_u32(add64(v188, cat_w(add_r(v455, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v450);
													v466 = lda_u32(add64(v188, cat_w(add_r(v455, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v450);
													v468 = cne_r(v466, splat(0u32 as u32));
													v469 = and_r(v450, v468);
													v470 = bic_r(v450, v469);
													v471 = bic_r(v470, v164);
													v472 = any(&v471);
													if v472 {
														v475 = (l64(v188)[first(&v471)] as u64);
														v476 = (words2(v189)[first(&v471)] as u32);
														v477 = (words2(v195)[first(&v471)] as u32);
														v478 = (words2(v432)[first(&v471)] as u32);
														v479 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v471, v475, v476, v477, v478);
														(v492, v493, v494, v495, v496, v497, v498, v499, v500) = (v471, splat(0u32 as u32), v433, v434, v435, v436, v437, v438, v439);
														'l72: loop {
															v501 = any(&v492);
															if v501 {
																v504 = clt_r(v493, v462);
																v505 = and_r(v492, v504);
																v506 = any(&v505);
																if v506 {
																	'b92: {
																		v514 = lda_u32(add64(v188, cat_w(add_r(v195, mul_r(splat(4u32 as u32), add_r(v458, v493))), R([vdupq_n_u32(0); 2]))), v505);
																		v518 = lda_u32(add64(v188, cat_w(add_r(v514, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v505);
																		v520 = ceq_r(v518, splat(0u32 as u32));
																		v521 = and_r(v505, v520);
																		v522 = bsl_r(v521, splat(0u32 as u32), v494);
																		v523 = bic_r(v505, v521);
																		v525 = ceq_r(v518, splat(2u32 as u32));
																		v526 = and_r(v523, v525);
																		v527 = bsl_r(v526, splat(3u32 as u32), v522);
																		v528 = orr_r(v521, v526);
																		v529 = bic_r(v523, v528);
																		v533 = lda_u32(add64(v188, cat_w(add_r(v514, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v529);
																		v535 = ceq_r(v533, splat(4294967295u32 as u32));
																		v536 = and_r(v529, v535);
																		v537 = bic_r(v529, v535);
																		v539 = bsl_r(v537, splat(2u32 as u32), bsl_r(v536, splat(1u32 as u32), v495));
																		v540 = bsl_r(v529, v539, v527);
																		if v479 {
																			v544 = bsl_r(v505, ceq_r(v540, splat(3u32 as u32)), splat(if v479 { u32::MAX } else { 0 }));
																			v547 = v544;
																			break 'b92;
																		} else {
																			v547 = splat(if v479 { u32::MAX } else { 0 });
																			break 'b92;
																		}
																	}
																	'b103: {
																		v548 = v547;
																		v549 = and_r(v505, v548);
																		v550 = bic_r(v505, v549);
																		v551 = bic_r(v550, v164);
																		v552 = any(&v551);
																		if v552 {
																			'b110: {
																				v555 = ceq_r(v540, splat(0u32 as u32));
																				v556 = and_r(v551, v555);
																				v557 = bic_r(v551, v555);
																				v559 = bsl_r(v556, add_r(v496, splat(1u32 as u32)), v496);
																				v561 = ceq_r(v540, splat(1u32 as u32));
																				v562 = and_r(v557, v561);
																				v563 = bic_r(v557, v561);
																				v565 = bsl_r(v562, add_r(v497, splat(1u32 as u32)), v497);
																				v566 = ceq_r(v540, splat(2u32 as u32));
																				v567 = v566;
																				v568 = and_r(v563, v567);
																				v569 = bic_r(v563, v567);
																				v571 = bsl_r(v568, add_r(v498, splat(1u32 as u32)), v498);
																				v573 = bsl_r(v569, add_r(v499, splat(1u32 as u32)), v499);
																				v574 = and_r(v551, v567);
																				v575 = any(&v574);
																				if v575 {
																					'b117: {
																						v590 = lda_u32(add64(v188, cat_w(add_r(add_r(v514, splat(48u32 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v574);
																						v594 = lda_u32(add64(v188, cat_w(add_r(v514, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v574);
																						v595 = ceq_r(v590, v594);
																						v596 = v595;
																						v597 = bic_r(v574, v596);
																						v598 = any(&v597);
																						if v598 {
																							v607 = (l64(v188)[first(&v597)] as u64);
																							v608 = (words2(v189)[first(&v597)] as u32);
																							v609 = (words2(v195)[first(&v597)] as u32);
																							v610 = (words2(v590)[first(&v597)] as u32);
																							v611 = (words2(v594)[first(&v597)] as u32);
																							v612 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v597, v607, v608, v609, v610, v611);
																							v613 = bsl_r(v597, splat(if v612 { u32::MAX } else { 0 }), v595);
																							v616 = v613;
																							break 'b117;
																						} else {
																							v616 = v595;
																							break 'b117;
																						}
																					}
																					v617 = bsl_r(v574, v616, v566);
																					v601 = v617;
																					break 'b110;
																				} else {
																					v601 = v566;
																					break 'b110;
																				}
																			}
																			v602 = v601;
																			v603 = and_r(v551, v602);
																			v605 = bsl_r(v603, add_r(v500, splat(1u32 as u32)), v500);
																			(v578, v579, v580, v581, v582) = (v559, v565, v571, v573, v605);
																			break 'b103;
																		} else {
																			(v578, v579, v580, v581, v582) = (v496, v497, v498, v499, v500);
																			break 'b103;
																		}
																	}
																	v583 = bic_r(v505, v164);
																	v584 = any(&v583);
																	if v584 {
																		v620 = bsl_r(v583, add_r(v493, splat(1u32 as u32)), v493);
																		(v492, v493, v494, v495, v496, v497, v498, v499, v500) = (v583, v620, v540, v539, v578, v579, v580, v581, v582);
																		continue 'l72;
																	} else {
																		(v482, v483, v484, v485, v486, v487, v488) = (v540, v539, v578, v579, v580, v581, v582);
																		break 'b73;
																	}
																} else {
																	(v482, v483, v484, v485, v486, v487, v488) = (v494, v495, v496, v497, v498, v499, v500);
																	break 'b73;
																}
															} else {
																(v482, v483, v484, v485, v486, v487, v488) = (v494, v495, v496, v497, v498, v499, v500);
																break 'b73;
															}
														}
													} else {
														(v482, v483, v484, v485, v486, v487, v488) = (v433, v434, v435, v436, v437, v438, v439);
														break 'b73;
													}
												}
												v489 = bic_r(v450, v164);
												v490 = any(&v489);
												if v490 {
													v624 = bsl_r(v489, add_r(v432, splat(1u32 as u32)), v432);
													(v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v489, v624, v482, v483, v484, v485, v486, v487, v488);
													continue 'l50;
												} else {
													(v442, v443, v444, v445, v446) = (v484, v485, v486, v488, v487);
													break 'b63;
												}
											} else {
												(v442, v443, v444, v445, v446) = (v435, v436, v437, v439, v438);
												break 'b63;
											}
										} else {
											(v442, v443, v444, v445, v446) = (v435, v436, v437, v439, v438);
											break 'b63;
										}
									}
									if v166 {
										v628 = add_r(v197, mul_r(splat(4u32 as u32), v442));
										v630 = add_r(v628, mul_r(splat(4u32 as u32), v443));
										v632 = add_r(v630, mul_r(splat(4u32 as u32), v444));
										(v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650) = (v165, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v445, splat(0u32 as u32), splat(0u32 as u32));
										'l74: loop {
											'b85: {
												v651 = any(&v635);
												if v651 {
													v662 = clt_r(v636, v189);
													v663 = and_r(v635, v662);
													v664 = any(&v663);
													if v664 {
														'b93: {
															v668 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v636));
															v671 = lda_u32(add64(v188, cat_w(v668, R([vdupq_n_u32(0); 2]))), v663);
															v675 = lda_u32(add64(v188, cat_w(add_r(v668, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v663);
															v679 = lda_u32(add64(v188, cat_w(add_r(v668, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v663);
															v681 = cne_r(v679, splat(0u32 as u32));
															v682 = and_r(v663, v681);
															v683 = any(&v682);
															if v683 {
																v687 = bsl_r(v682, add_r(v637, splat(1u32 as u32)), v637);
																v688 = fla(cx.fp as u64 + 20144, 208);
																v689 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v690 = iebb45c87ceb2f918(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v682, v94, v689, v636, 0u32);
																v691 = lo::<2, 4>(v690);
																v692 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v693 = iebb45c87ceb2f918(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v682, v94, v692, v636, 1u32);
																v694 = lo::<2, 4>(v693);
																v695 = ceq_r(v638, splat(0u32 as u32));
																v697 = orr_r(v695, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v691.0[r]), vreinterpretq_s32_u32(v639.0[r])))));
																v698 = ceq_r(v691, v639);
																v702 = orr_r(v697, and_r(v698, clt_r(v694, v640)));
																v703 = and_r(v682, v702);
																v704 = bsl_r(v703, v691, v639);
																v705 = bsl_r(v703, v694, v640);
																v706 = bsl_r(v703, v679, v638);
																(v709, v710, v711, v712, v713) = (v682, v687, v706, v704, v705);
																break 'b93;
															} else {
																(v709, v710, v711, v712, v713) = (v58, v637, v638, v639, v640);
																break 'b93;
															}
														}
														'b105: {
															v714 = bic_r(v663, v709);
															v715 = bic_r(v714, v164);
															v716 = any(&v715);
															if v716 {
																v718 = (l64(v188)[first(&v715)] as u64);
																v719 = (words2(v189)[first(&v715)] as u32);
																v720 = (words2(v195)[first(&v715)] as u32);
																v721 = (words2(v636)[first(&v715)] as u32);
																v722 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v715, v718, v719, v720, v721);
																(v738, v739, v740, v741, v742, v743, v744, v745, v746, v747, v748, v749) = (v715, splat(0u32 as u32), v641, v642, v643, v644, v645, v646, v647, v648, v649, v650);
																'l104: loop {
																	v750 = any(&v738);
																	if v750 {
																		v753 = clt_r(v739, v675);
																		v754 = and_r(v738, v753);
																		v755 = any(&v754);
																		if v755 {
																			'b122: {
																				v758 = add_r(v671, v739);
																				v763 = lda_u32(add64(v188, cat_w(add_r(v195, mul_r(splat(4u32 as u32), v758)), R([vdupq_n_u32(0); 2]))), v754);
																				v767 = lda_u32(add64(v188, cat_w(add_r(v763, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v754);
																				v768 = add_r(v763, splat(48u32 as u32));
																				v772 = lda_u32(add64(v188, cat_w(add_r(v763, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v754);
																				v774 = ceq_r(v772, splat(0u32 as u32));
																				v775 = and_r(v754, v774);
																				v776 = bsl_r(v775, splat(0u32 as u32), v740);
																				v777 = bic_r(v754, v775);
																				v779 = ceq_r(v772, splat(2u32 as u32));
																				v780 = and_r(v777, v779);
																				v781 = bsl_r(v780, splat(3u32 as u32), v776);
																				v782 = orr_r(v775, v780);
																				v783 = bic_r(v777, v782);
																				v787 = lda_u32(add64(v188, cat_w(add_r(v763, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v783);
																				v789 = ceq_r(v787, splat(4294967295u32 as u32));
																				v790 = and_r(v783, v789);
																				v791 = bic_r(v783, v789);
																				v793 = bsl_r(v791, splat(2u32 as u32), bsl_r(v790, splat(1u32 as u32), v741));
																				v794 = bsl_r(v783, v793, v781);
																				if v722 {
																					v798 = bsl_r(v754, ceq_r(v794, splat(3u32 as u32)), splat(if v722 { u32::MAX } else { 0 }));
																					v801 = v798;
																					break 'b122;
																				} else {
																					v801 = splat(if v722 { u32::MAX } else { 0 });
																					break 'b122;
																				}
																			}
																			'b126: {
																				v802 = v801;
																				v803 = and_r(v754, v802);
																				v804 = bic_r(v754, v803);
																				v805 = bic_r(v804, v164);
																				v806 = any(&v805);
																				if v806 {
																					v810 = add64(v188, cat_w(add_r(v763, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
																					v811 = lda_u32(v810, v805);
																					(v825, v826, v827) = (v805, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l125: loop {
																						'b133: {
																							v828 = any(&v825);
																							if v828 {
																								v856 = clt_r(v826, splat(8u32 as u32));
																								v859 = and_r(v856, ceq_r(v827, splat(4294967295u32 as u32)));
																								v860 = and_r(v825, v859);
																								v861 = any(&v860);
																								if v861 {
																									v864 = cne_r(v811, splat(0u32 as u32));
																									v865 = v864;
																									v866 = and_r(v860, v865);
																									v872 = lda_u32(add64(v188, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v826))), R([vdupq_n_u32(0); 2]))), v866);
																									v875 = and_r(v864, ceq_r(v872, v811));
																									v876 = and_r(v860, v875);
																									v877 = bsl_r(v876, v826, v827);
																									v878 = bic_r(v860, v164);
																									v879 = any(&v878);
																									if v879 {
																										v883 = bsl_r(v878, add_r(v826, splat(1u32 as u32)), v826);
																										(v825, v826, v827) = (v878, v883, v877);
																										continue 'l125;
																									} else {
																										v830 = v877;
																										break 'b133;
																									}
																								} else {
																									v830 = v827;
																									break 'b133;
																								}
																							} else {
																								v830 = v827;
																								break 'b133;
																							}
																						}
																						'b138: {
																							sta_u32(add64(v188, cat_w(add_r(v763, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v805, v830);
																							v835 = ceq_r(v830, splat(4294967295u32 as u32));
																							v836 = ceq_r(v794, splat(0u32 as u32));
																							v838 = and_r(v835, v836);
																							v839 = and_r(v805, v838);
																							v841 = bsl_r(v839, add_r(v742, splat(1u32 as u32)), v742);
																							v844 = add64(v188, cat_w(add_r(v763, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
																							v845 = lda_u32(v844, v805);
																							v847 = cgt_r(v845, v743);
																							v848 = and_r(v805, v847);
																							v849 = lda_u32(v844, v848);
																							v850 = bsl_r(v848, v849, v743);
																							v851 = v836;
																							v852 = and_r(v805, v851);
																							v853 = bic_r(v805, v851);
																							v854 = any(&v852);
																							if v854 {
																								v887 = bsl_r(v852, add_r(v744, splat(1u32 as u32)), v744);
																								sta_u32(add64(v188, cat_w(add_r(v197, mul_r(splat(4u32 as u32), v744)), R([vdupq_n_u32(0); 2]))), v852, v758);
																								v895 = v887;
																								break 'b138;
																							} else {
																								v895 = v744;
																								break 'b138;
																							}
																						}
																						'b143: {
																							v896 = any(&v853);
																							if v896 {
																								'b144: {
																									v899 = ceq_r(v794, splat(1u32 as u32));
																									v900 = and_r(v853, v899);
																									v901 = bic_r(v853, v899);
																									v902 = any(&v900);
																									if v902 {
																										v911 = bsl_r(v900, add_r(v745, splat(1u32 as u32)), v745);
																										sta_u32(add64(v188, cat_w(add_r(v628, mul_r(splat(4u32 as u32), v745)), R([vdupq_n_u32(0); 2]))), v900, v758);
																										v919 = v911;
																										break 'b144;
																									} else {
																										v919 = v745;
																										break 'b144;
																									}
																								}
																								v920 = any(&v901);
																								if v920 {
																									'b157: {
																										v922 = ceq_r(v794, splat(2u32 as u32));
																										v923 = v922;
																										v924 = and_r(v901, v923);
																										v925 = any(&v924);
																										if v925 {
																											'b162: {
																												v931 = lda_u32(add64(v188, cat_w(add_r(v768, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v924);
																												v932 = lda_u32(v810, v924);
																												v933 = ceq_r(v931, v932);
																												v934 = v933;
																												v935 = bic_r(v924, v934);
																												v936 = any(&v935);
																												if v936 {
																													v945 = (l64(v188)[first(&v935)] as u64);
																													v946 = (words2(v189)[first(&v935)] as u32);
																													v947 = (words2(v195)[first(&v935)] as u32);
																													v948 = (words2(v931)[first(&v935)] as u32);
																													v949 = (words2(v932)[first(&v935)] as u32);
																													v950 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v935, v945, v946, v947, v948, v949);
																													v951 = bsl_r(v935, splat(if v950 { u32::MAX } else { 0 }), v933);
																													v954 = v951;
																													break 'b162;
																												} else {
																													v954 = v933;
																													break 'b162;
																												}
																											}
																											v955 = bsl_r(v924, v954, v922);
																											v939 = v955;
																											break 'b157;
																										} else {
																											v939 = v922;
																											break 'b157;
																										}
																									}
																									'b166: {
																										v940 = v939;
																										v941 = and_r(v901, v940);
																										v942 = bic_r(v901, v940);
																										v943 = any(&v941);
																										if v943 {
																											v958 = bsl_r(v941, add_r(v746, splat(1u32 as u32)), v746);
																											sta_u32(add64(v188, cat_w(add_r(v630, mul_r(splat(4u32 as u32), v746)), R([vdupq_n_u32(0); 2]))), v941, v758);
																											v966 = v958;
																											break 'b166;
																										} else {
																											v966 = v746;
																											break 'b166;
																										}
																									}
																									v967 = any(&v942);
																									if v967 {
																										'b173: {
																											v969 = and_r(v942, v923);
																											v970 = bic_r(v942, v923);
																											v971 = any(&v969);
																											if v971 {
																												v975 = bsl_r(v969, add_r(v747, splat(1u32 as u32)), v747);
																												sta_u32(add64(v188, cat_w(add_r(v630, mul_r(splat(4u32 as u32), v747)), R([vdupq_n_u32(0); 2]))), v969, v758);
																												v983 = v975;
																												break 'b173;
																											} else {
																												v983 = v747;
																												break 'b173;
																											}
																										}
																										v984 = any(&v970);
																										if v984 {
																											v987 = bsl_r(v970, add_r(v748, splat(1u32 as u32)), v748);
																											sta_u32(add64(v188, cat_w(add_r(v632, mul_r(splat(4u32 as u32), v748)), R([vdupq_n_u32(0); 2]))), v970, v758);
																											(v905, v906, v907, v908) = (v919, v966, v983, v987);
																											break 'b143;
																										} else {
																											(v905, v906, v907, v908) = (v919, v966, v983, v748);
																											break 'b143;
																										}
																									} else {
																										(v905, v906, v907, v908) = (v919, v966, v747, v748);
																										break 'b143;
																									}
																								} else {
																									(v905, v906, v907, v908) = (v919, v746, v747, v748);
																									break 'b143;
																								}
																							} else {
																								(v905, v906, v907, v908) = (v745, v746, v747, v748);
																								break 'b143;
																							}
																						}
																						(v995, v996, v997, v998) = (v805, splat(0u32 as u32), v768, v749);
																						'l145: loop {
																							'b154: {
																								v999 = any(&v995);
																								if v999 {
																									v1005 = clt_r(v996, v767);
																									v1006 = and_r(v995, v1005);
																									v1007 = any(&v1006);
																									if v1007 {
																										'b165: {
																											v1012 = lda_u32(add64(v188, cat_w(v997, R([vdupq_n_u32(0); 2]))), v1006);
																											v1016 = lda_u32(add64(v188, cat_w(add_r(v997, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1006);
																											v1020 = lda_u32(add64(v188, cat_w(add_r(v997, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1006);
																											v1024 = lda_u32(add64(v188, cat_w(add_r(v997, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v1006);
																											v1028 = lda_u32(add64(v188, cat_w(add_r(v997, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v1006);
																											v1029 = cne_r(v1012, splat(5u32 as u32));
																											v1031 = and_r(v1029, cne_r(v1012, splat(7u32 as u32)));
																											v1034 = and_r(v1031, ceq_r(and_r(v1024, splat(255u32 as u32)), splat(255u32 as u32)));
																											v1036 = and_r(v1034, cne_r(v1028, splat(0u32 as u32)));
																											v1037 = v1036;
																											v1038 = and_r(v1006, v1037);
																											v1039 = any(&v1038);
																											if v1039 {
																												v1043 = orr_r(v1020, R(core::array::from_fn(|r| vshlq_u32(v1028.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v1044 = (l64(v188)[first(&v1038)] as u64);
																												v1045 = (words2(v191)[first(&v1038)] as u32);
																												v1046 = (words2(v193)[first(&v1038)] as u32);
																												v1047 = (words2(v1016)[first(&v1038)] as u32);
																												v1048 = (words2(v1043)[first(&v1038)] as u32);
																												v1049 = i73945fe00172c21e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1038, v1044, v1045, v1046, v1047, v1048);
																												v1050 = bsl_r(v1038, splat(if v1049 { u32::MAX } else { 0 }), v1036);
																												v1053 = v1050;
																												break 'b165;
																											} else {
																												v1053 = v1036;
																												break 'b165;
																											}
																										}
																										v1054 = v1053;
																										v1055 = and_r(v1006, v1054);
																										v1057 = bsl_r(v1055, add_r(v998, splat(1u32 as u32)), v998);
																										v1062 = bsl_r(v1006, add_r(v997, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1020)))), v997);
																										v1063 = bic_r(v1006, v164);
																										v1064 = any(&v1063);
																										if v1064 {
																											v1067 = bsl_r(v1063, add_r(v996, splat(1u32 as u32)), v996);
																											(v995, v996, v997, v998) = (v1063, v1067, v1062, v1057);
																											continue 'l145;
																										} else {
																											(v1001, v1002) = (v1062, v1057);
																											break 'b154;
																										}
																									} else {
																										(v1001, v1002) = (v997, v998);
																										break 'b154;
																									}
																								} else {
																									(v1001, v1002) = (v997, v998);
																									break 'b154;
																								}
																							}
																							if v722 {
																								v1072 = add64(v188, cat_w(add_r(v1001, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
																								v1073 = lda_u32(v1072, v805);
																								sta_u32(v1072, v805, orr_r(v1073, splat(16777216u32 as u32)));
																								(v814, v815, v816, v817, v818, v819, v820, v821) = (v841, v850, v895, v905, v906, v907, v908, v1002);
																								break 'b126;
																							} else {
																								(v814, v815, v816, v817, v818, v819, v820, v821) = (v841, v850, v895, v905, v906, v907, v908, v1002);
																								break 'b126;
																							}
																						}
																					}
																				} else {
																					(v814, v815, v816, v817, v818, v819, v820, v821) = (v742, v743, v744, v745, v746, v747, v748, v749);
																					break 'b126;
																				}
																			}
																			v822 = bic_r(v754, v164);
																			v823 = any(&v822);
																			if v823 {
																				v1079 = bsl_r(v822, add_r(v739, splat(1u32 as u32)), v739);
																				(v738, v739, v740, v741, v742, v743, v744, v745, v746, v747, v748, v749) = (v822, v1079, v794, v793, v814, v815, v816, v817, v818, v819, v820, v821);
																				continue 'l104;
																			} else {
																				(v725, v726, v727, v728, v729, v730, v731, v732, v733, v734) = (v794, v793, v814, v815, v816, v817, v818, v819, v820, v821);
																				break 'b105;
																			}
																		} else {
																			(v725, v726, v727, v728, v729, v730, v731, v732, v733, v734) = (v740, v741, v742, v743, v744, v745, v746, v747, v748, v749);
																			break 'b105;
																		}
																	} else {
																		(v725, v726, v727, v728, v729, v730, v731, v732, v733, v734) = (v740, v741, v742, v743, v744, v745, v746, v747, v748, v749);
																		break 'b105;
																	}
																}
															} else {
																(v725, v726, v727, v728, v729, v730, v731, v732, v733, v734) = (v641, v642, v643, v644, v645, v646, v647, v648, v649, v650);
																break 'b105;
															}
														}
														v735 = bic_r(v663, v164);
														v736 = any(&v735);
														if v736 {
															v1083 = bsl_r(v735, add_r(v636, splat(1u32 as u32)), v636);
															(v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650) = (v735, v1083, v710, v711, v712, v713, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734);
															continue 'l74;
														} else {
															(v653, v654, v655, v656, v657, v658, v659) = (v734, v710, v728, v727, v711, v712, v713);
															break 'b85;
														}
													} else {
														(v653, v654, v655, v656, v657, v658, v659) = (v650, v637, v644, v643, v638, v639, v640);
														break 'b85;
													}
												} else {
													(v653, v654, v655, v656, v657, v658, v659) = (v650, v637, v644, v643, v638, v639, v640);
													break 'b85;
												}
											}
											if v166 {
												'b100: {
													sta_u32(add64(v188, splat64(476u64 as u64)), v165, v653);
													sta_u32(add64(v188, splat64(460u64 as u64)), v165, v654);
													sta_u32(add64(v188, splat64(496u64 as u64)), v165, v655);
													sta_u32(add64(v188, splat64(500u64 as u64)), v165, v442);
													sta_u32(v196, v165, v197);
													sta_u32(add64(v188, splat64(512u64 as u64)), v165, v443);
													sta_u32(add64(v188, splat64(516u64 as u64)), v165, v628);
													sta_u32(add64(v188, splat64(520u64 as u64)), v165, v444);
													sta_u32(add64(v188, splat64(524u64 as u64)), v165, v630);
													sta_u32(add64(v188, splat64(528u64 as u64)), v165, v446);
													sta_u32(add64(v188, splat64(532u64 as u64)), v165, v632);
													sta_u32(add64(v188, splat64(508u64 as u64)), v165, v656);
													sta_u32(add64(v188, splat64(536u64 as u64)), v165, v445);
													v1112 = cne_r(v657, splat(0u32 as u32));
													v1113 = and_r(v165, v1112);
													v1114 = any(&v1113);
													if v1114 {
														sta_u32(add64(v188, splat64(464u64 as u64)), v1113, v657);
														sta_u32(add64(v188, splat64(468u64 as u64)), v1113, v658);
														sta_u32(add64(v188, splat64(472u64 as u64)), v1113, v659);
														break 'b100;
													} else {
														break 'b100;
													}
												}
												v1125 = add64(v133, splat64(408u64 as u64));
												v1127 = lda_u32(add64(v188, splat64(492u64 as u64)), v165);
												sta_u32(v1125, v165, sub_r(v1127, splat(320u32 as u32)));
												v1131 = cne_r(v654, splat(0u32 as u32));
												v1132 = and_r(v165, v1131);
												v1133 = any(&v1132);
												if v1133 {
													v1135 = add64(v133, splat64(360u64 as u64));
													sta_u32(v1135, v1132, orr_r(splat(2147483648u32 as u32), v657));
													return ;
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
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i0bc123ae0db67ca4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v28, a0, a1, a2, v88, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `enc_of`, called.
pub(super) unsafe fn i4b2fd6d3d94f708c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v23: R<4>;
	let mut v25: u32;
	let mut v30: u32;
	let mut v32: R<4>;
	'b3: {
		v1 = k;
		v10 = (((a1 as u64)) as *const u64).read_unaligned();
		v12 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = fla(cx.fp as u64 + 12288, 352);
		v16 = fla(cx.fp as u64 + 23552, 240);
		ica9c6bab32b0804b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a2);
		v18 = fla(cx.fp as u64 + 59392, 240);
		cpy(at((cx.fp as u64 + 23552), iota(0), 240), at((cx.fp as u64 + 59392), iota(0), 240), &v1, 240);
		cpy(at((cx.fp as u64 + 12288), iota(0), 352), at((cx.fp as u64 + 23552), iota(0), 240), &v1, 240);
		cpy(at((cx.fp as u64 + 12288).wrapping_add(240u64), iota(0), 352), [(a3 as u64); 8], &v1, 104);
		v23 = fla(cx.fp as u64 + 12632, 352);
		v25 = (((v10.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0u32)) {
			v30 = v14;
			break 'b3;
		} else {
			v30 = v12;
			break 'b3;
		}
	}
	{ let i = words2(iota(0)); stj_u32(v1, splat(v30 as u32), |j| (((cx.fp as u64 + 12632)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 31232, 352);
	cpy(at((cx.fp as u64 + 31232), iota(0), 352), at((cx.fp as u64 + 12288), iota(0), 352), &v1, 352);
	return ;
}

/// `enc_open`, called.
pub(super) unsafe fn i4b5a5c423d7afef5(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v56: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v67: u32;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v204: R<4>;
	let mut v205: u64;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v213: R<4>;
	let mut v217: R<4>;
	let mut v83: bool;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v91: R<2>;
	let mut v103: bool;
	let mut v247: bool;
	let mut v98: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v120: R<2>;
	let mut v105: R<2>;
	let mut v109: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v255: R<2>;
	let mut v267: bool;
	let mut v127: R<2>;
	let mut v134: bool;
	let mut v262: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v275: R<2>;
	let mut v287: bool;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v282: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v312: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v297: R<2>;
	let mut v301: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v165: bool;
	let mut v319: R<2>;
	let mut v324: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v195: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v184: R<2>;
	let mut v167: R<2>;
	let mut v171: R<2>;
	let mut v334: R<4>;
	let mut v337: R<4>;
	let mut v338: R<4>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v355: bool;
	let mut v191: R<2>;
	let mut v350: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v375: R<2>;
	let mut v377: R<4>;
	let mut v378: R<4>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v357: R<2>;
	let mut v365: R<2>;
	let mut v386: R<2>;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v28 = (l64(a0)[first(&v3)] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = add64(a0, splat64(184u64 as u64));
				v35 = lda_u64(v34, v3);
				v37 = lda_u32(add64(v35, splat64(0u64 as u64)), v3);
				v39 = cgt_r(v37, splat(1u32 as u32));
				v40 = bic_r(v3, v39);
				v41 = bsl_r(v40, splat(1u32 as u32), v37);
				v42 = lda_u64(v34, v3);
				v44 = lda_u32(add64(v42, splat64(12u64 as u64)), v3);
				v46 = ceq_r(v44, splat(2u32 as u32));
				v47 = and_r(v3, v46);
				v48 = any(&v47);
				if v48 {
					'b9: {
						v56 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
						if ((v56 > 1u32)) {
							v67 = v56;
							break 'b9;
						} else {
							v67 = 1u32;
							break 'b9;
						}
					}
					v68 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, 16u32, 4u32);
					v69 = mul_r(splat(24u32 as u32), v41);
					v70 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v69, 4u32);
					v71 = ceq_r(v68, splat(4294967295u32 as u32));
					v74 = orr_r(v71, ceq_r(v70, splat(4294967295u32 as u32)));
					v75 = and_r(v47, v74);
					v76 = bic_r(v47, v75);
					v77 = any(&v76);
					if v77 {
						(v81, v82) = (v76, splat(0u32 as u32));
						'l16: loop {
							'b24: {
								v83 = any(&v81);
								if v83 {
									v86 = clt_r(v82, splat(16u32 as u32));
									v87 = and_r(v81, v86);
									v88 = any(&v87);
									if v88 {
										v91 = add_r(v68, v82);
										{ let i = words2(v91); stj_u32(v87, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v88 {
											v98 = bsl_r(v87, add_r(v82, splat(4u32 as u32)), v82);
											(v81, v82) = (v87, v98);
											continue 'l16;
										} else {
											(v101, v102) = (v76, splat(0u32 as u32));
											break 'b24;
										}
									} else {
										(v101, v102) = (v76, splat(0u32 as u32));
										break 'b24;
									}
								} else {
									(v101, v102) = (v76, splat(0u32 as u32));
									break 'b24;
								}
							}
							'l24: loop {
								'b34: {
									v103 = any(&v101);
									if v103 {
										v115 = clt_r(v102, v69);
										v116 = and_r(v101, v115);
										v117 = any(&v116);
										if v117 {
											v120 = add_r(v70, v102);
											{ let i = words2(v120); stj_u32(v116, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v117 {
												v127 = bsl_r(v116, add_r(v102, splat(4u32 as u32)), v102);
												(v101, v102) = (v116, v127);
												continue 'l24;
											} else {
												break 'b34;
											}
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								}
								v105 = add_r(v68, splat(0u32 as u32));
								{ let i = words2(v105); stj_u32(v76, v37, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v109 = add_r(v68, splat(4u32 as u32));
								{ let i = words2(v109); stj_u32(v76, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v130, v131, v132, v133) = (v76, splat(0u32 as u32), splat(4294967295u32 as u32), v75);
								'l40: loop {
									'b52: {
										v134 = any(&v130);
										if v134 {
											v142 = clt_r(v131, v37);
											v143 = and_r(v130, v142);
											v144 = any(&v143);
											if v144 {
												'b65: {
													v148 = add_r(v70, mul_r(v131, splat(24u32 as u32)));
													v149 = 64u32.wrapping_mul(v67);
													v150 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v143, a3, 1u32, v149, 8u32);
													v152 = ceq_r(v150, splat(4294967295u32 as u32));
													v153 = and_r(v143, v152);
													v154 = bsl_r(v153, splat(4294967295u32 as u32), v132);
													v155 = orr_r(v133, v153);
													v156 = bic_r(v143, v155);
													v157 = any(&v156);
													if v157 {
														(v163, v164) = (v156, splat(0u32 as u32));
														'l64: loop {
															'b77: {
																v165 = any(&v163);
																if v165 {
																	v179 = clt_r(v164, splat(v149 as u32));
																	v180 = and_r(v163, v179);
																	v181 = any(&v180);
																	if v181 {
																		v184 = add_r(v150, v164);
																		{ let i = words2(v184); stj_u32(v180, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		if v181 {
																			v191 = bsl_r(v180, add_r(v164, splat(4u32 as u32)), v164);
																			(v163, v164) = (v180, v191);
																			continue 'l64;
																		} else {
																			break 'b77;
																		}
																	} else {
																		break 'b77;
																	}
																} else {
																	break 'b77;
																}
															}
															v167 = add_r(v148, splat(0u32 as u32));
															{ let i = words2(v167); stj_u32(v156, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v171 = add_r(v148, splat(8u32 as u32));
															{ let i = words2(v171); stj_u32(v156, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v156, a1, add_r(v148, splat(16u32 as u32)), v150, v56, 8u32);
															break 'b65;
														}
													} else {
														break 'b65;
													}
												}
												if v157 {
													v195 = bsl_r(v156, add_r(v131, splat(1u32 as u32)), v131);
													(v130, v131, v132, v133) = (v156, v195, v154, v155);
													continue 'l40;
												} else {
													(v136, v137) = (v155, v154);
													break 'b52;
												}
											} else {
												(v136, v137) = (v133, v132);
												break 'b52;
											}
										} else {
											(v136, v137) = (v133, v132);
											break 'b52;
										}
									}
									v138 = bic_r(v76, v136);
									v139 = any(&v138);
									if v139 {
										i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v138, a1, add_r(v68, splat(8u32 as u32)), v70, v37, 4u32);
										v200 = bsl_r(v138, v68, v137);
										v201 = orr_r(v136, v138);
										(v60, v61) = (v201, v200);
										break 'b8;
									} else {
										(v60, v61) = (v136, v137);
										break 'b8;
									}
								}
							}
						}
					} else {
						(v60, v61) = (v75, splat(4294967295u32 as u32));
						break 'b8;
					}
				} else {
					(v60, v61) = (v8, splat(v11 as u32));
					break 'b8;
				}
			}
			v62 = bic_r(v3, v60);
			v63 = any(&v62);
			if v63 {
				'b17: {
					v204 = fla(cx.fp as u64 + 8192, 216);
					v205 = (l64(a0)[first(&v62)] as u64);
					v207 = eq64(a0, splat64(v205 as u64));
					v208 = bic_r(v62, v207);
					v209 = any(&v208);
					if v209 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a0);
						v213 = fla(cx.fp as u64 + 32768, 216);
						cpy(at((cx.fp as u64 + 8192), iota(0), 216), at((cx.fp as u64 + 32768), iota(0), 216), &v62, 216);
						break 'b17;
					} else {
						i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, v205);
						v217 = fla(cx.fp as u64 + 32768, 216);
						cpy(at((cx.fp as u64 + 8192), iota(0), 216), at((cx.fp as u64 + 32768), iota(0), 216), &v62, 216);
						break 'b17;
					}
				}
				v221 = ld_u32(((cx.fp as u64 + 8192).wrapping_add(12u64)) as *const u8, iota(0), 216);
				v223 = cgt_r(v221, splat(1u32 as u32));
				v224 = bic_r(v62, v223);
				v225 = bsl_r(v224, splat(1u32 as u32), v221);
				v226 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a3, 1u32, 112u32, 8u32);
				v227 = mul_r(splat(136u32 as u32), v41);
				v228 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a3, 1u32, v227, 8u32);
				v229 = mul_r(splat(200u32 as u32), v225);
				v230 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a3, 1u32, v229, 8u32);
				v231 = ceq_r(v226, splat(4294967295u32 as u32));
				v233 = orr_r(v231, ceq_r(v228, splat(4294967295u32 as u32)));
				v236 = orr_r(v233, ceq_r(v230, splat(4294967295u32 as u32)));
				v237 = and_r(v62, v236);
				v238 = bsl_r(v237, splat(4294967295u32 as u32), v61);
				v239 = orr_r(v60, v237);
				v240 = bic_r(v62, v239);
				v241 = any(&v240);
				if v241 {
					(v245, v246) = (v240, splat(0u32 as u32));
					'l25: loop {
						'b37: {
							v247 = any(&v245);
							if v247 {
								v250 = clt_r(v246, splat(112u32 as u32));
								v251 = and_r(v245, v250);
								v252 = any(&v251);
								if v252 {
									v255 = add_r(v226, v246);
									{ let i = words2(v255); stj_u32(v251, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v252 {
										v262 = bsl_r(v251, add_r(v246, splat(4u32 as u32)), v246);
										(v245, v246) = (v251, v262);
										continue 'l25;
									} else {
										(v265, v266) = (v240, splat(0u32 as u32));
										break 'b37;
									}
								} else {
									(v265, v266) = (v240, splat(0u32 as u32));
									break 'b37;
								}
							} else {
								(v265, v266) = (v240, splat(0u32 as u32));
								break 'b37;
							}
						}
						'l37: loop {
							'b49: {
								v267 = any(&v265);
								if v267 {
									v270 = clt_r(v266, v227);
									v271 = and_r(v265, v270);
									v272 = any(&v271);
									if v272 {
										v275 = add_r(v228, v266);
										{ let i = words2(v275); stj_u32(v271, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v272 {
											v282 = bsl_r(v271, add_r(v266, splat(4u32 as u32)), v266);
											(v265, v266) = (v271, v282);
											continue 'l37;
										} else {
											(v285, v286) = (v240, splat(0u32 as u32));
											break 'b49;
										}
									} else {
										(v285, v286) = (v240, splat(0u32 as u32));
										break 'b49;
									}
								} else {
									(v285, v286) = (v240, splat(0u32 as u32));
									break 'b49;
								}
							}
							'l49: loop {
								'b63: {
									v287 = any(&v285);
									if v287 {
										v307 = clt_r(v286, v229);
										v308 = and_r(v285, v307);
										v309 = any(&v308);
										if v309 {
											v312 = add_r(v230, v286);
											{ let i = words2(v312); stj_u32(v308, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v309 {
												v319 = bsl_r(v308, add_r(v286, splat(4u32 as u32)), v286);
												(v285, v286) = (v308, v319);
												continue 'l49;
											} else {
												break 'b63;
											}
										} else {
											break 'b63;
										}
									} else {
										break 'b63;
									}
								}
								v290 = clt_r(v37, splat(8u32 as u32));
								v291 = bic_r(v240, v290);
								v292 = bsl_r(v291, splat(8u32 as u32), v37);
								v293 = add_r(v226, splat(0u32 as u32));
								{ let i = words2(v293); stj_u32(v240, v37, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v297 = add_r(v226, splat(4u32 as u32));
								{ let i = words2(v297); stj_u32(v240, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v301 = add_r(v226, splat(8u32 as u32));
								{ let i = words2(v301); stj_u32(v240, v292, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v322, v323) = (v240, splat(0u32 as u32));
								'l68: loop {
									'b80: {
										v324 = any(&v322);
										if v324 {
											v327 = clt_r(v323, v292);
											v328 = and_r(v322, v327);
											v329 = any(&v328);
											if v329 {
												v334 = add64(add64(splat64(a1 as u64), cat_w(v226, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
												v337 = add64(v334, cat_w(mul_r(splat(2u32 as u32), v323), R([vdupq_n_u32(0); 2])));
												v338 = lda_u64(v34, v328);
												v342 = lda_u8(add64(v338, cat_w(add_r(splat(48u32 as u32), v323), R([vdupq_n_u32(0); 2]))), v328);
												sta_u16(v337, v328, v342);
												v345 = bic_r(v328, v239);
												v346 = any(&v345);
												if v346 {
													v350 = bsl_r(v345, add_r(v323, splat(1u32 as u32)), v323);
													(v322, v323) = (v345, v350);
													continue 'l68;
												} else {
													(v353, v354) = (v240, splat(0u32 as u32));
													break 'b80;
												}
											} else {
												(v353, v354) = (v240, splat(0u32 as u32));
												break 'b80;
											}
										} else {
											(v353, v354) = (v240, splat(0u32 as u32));
											break 'b80;
										}
									}
									'l80: loop {
										'b89: {
											v355 = any(&v353);
											if v355 {
												v368 = clt_r(v354, v221);
												v369 = and_r(v353, v368);
												v370 = any(&v369);
												if v370 {
													v375 = add_r(add_r(v230, mul_r(v354, splat(200u32 as u32))), splat(0u32 as u32));
													v377 = add64(splat64(a1 as u64), cat_w(v375, R([vdupq_n_u32(0); 2])));
													v378 = lda_u64(v34, v369);
													v379 = i110ea30c6984e83b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v369, v378, v354);
													{ let i = words2(v375); stj_u32(v369, v379, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v381 = bic_r(v369, v239);
													v382 = any(&v381);
													if v382 {
														v386 = bsl_r(v381, add_r(v354, splat(1u32 as u32)), v354);
														(v353, v354) = (v381, v386);
														continue 'l80;
													} else {
														break 'b89;
													}
												} else {
													break 'b89;
												}
											} else {
												break 'b89;
											}
										}
										v357 = add_r(v226, splat(12u32 as u32));
										{ let i = words2(v357); stj_u32(v240, v221, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v240, a1, add_r(v226, splat(32u32 as u32)), v228, v37, 8u32);
										i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v240, a1, add_r(v226, splat(40u32 as u32)), v230, v221, 8u32);
										v365 = bsl_r(v240, v226, v238);
										v52 = v365;
										break 'b5;
									}
								}
							}
						}
					}
				} else {
					v52 = v238;
					break 'b5;
				}
			} else {
				v52 = v61;
				break 'b5;
			}
		} else {
			v50 = i4fcc672d6c22f14e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v28, a1, a2, a3);
			v52 = v50;
			break 'b5;
		}
	}
	return v52;
}

/// `wv_rhead`, called.
pub(super) unsafe fn i4b7915481f5c7f8e(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: i32) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = fla(cx.fp as u64 + 9728, 48);
				cpy(at((cx.fp as u64 + 9728), iota(0), 48), [(v43 as u64); 8], &v40, 48);
				v46 = fla(cx.fp as u64 + 9760, 48);
				v47 = ld_u32(((cx.fp as u64 + 9760)) as *const u8, iota(0), 48);
				v48 = cle_r(v47, splat(1u32 as u32));
				v49 = v48;
				v50 = bic_r(v40, v49);
				v51 = fla(cx.fp as u64 + 9764, 48);
				v52 = ld_u32(((cx.fp as u64 + 9764)) as *const u8, iota(0), 48);
				v56 = ceq_r(orr_r(v48, ceq_r(v52, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
				v57 = and_r(v40, v56);
				v58 = any(&v57);
				if v58 {
					v65 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
					v68 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v57, v65), 1);
					v69 = bsl_r(v57, v68, v39);
					v70 = orr_r(v38, v57);
					(v73, v74) = (v70, v69);
					break 'b9;
				} else {
					(v73, v74) = (v38, v39);
					break 'b9;
				}
			}
			v75 = bic_r(v40, v73);
			v76 = any(&v75);
			if v76 {
				v78 = i3808afbac743e7f1(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v75, v17, a1, a2, a3);
				v79 = bsl_r(v75, v78, v74);
				v61 = v79;
				break 'b8;
			} else {
				v61 = v74;
				break 'b8;
			}
		} else {
			v61 = v39;
			break 'b8;
		}
	}
	return v61;
}

