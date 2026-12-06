//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_rhead`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i464d4f38d06edae7(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v16 = add64(a0, splat64(184u64 as u64));
		v17 = lda_u64(v16, v0);
		v18 = mul_r(splat(8u32 as u32), a2);
		v24 = lda_u32_o(add64(v17, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v30 = lda_u64(v16, v27);
			v36 = lda_u32_o(add64(v30, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v27);
			(v39, v40) = (v27, v36);
			break 'b3;
		} else {
			(v39, v40) = (v7, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v41 = bic_r(v0, v39);
		v42 = any(&v41);
		if v42 {
			'b9: {
				v44 = add64(a0, splat64(200u64 as u64));
				v45 = fla((cx.fp as u64).wrapping_add(9728), 48);
				cpy(at((cx.fp as u64).wrapping_add(9728), iota(0), 48), l64(v44), &v41, 48);
				v47 = fla((cx.fp as u64).wrapping_add(9760), 48);
				v48 = ld_u32(((cx.fp as u64).wrapping_add(9760)) as *const u8, iota(0), 48);
				v49 = cle_r(v48, splat(1u32 as u32));
				v50 = v49;
				v51 = bic_r(v41, v50);
				v52 = fla((cx.fp as u64).wrapping_add(9764), 48);
				v53 = ld_u32(((cx.fp as u64).wrapping_add(9764)) as *const u8, iota(0), 48);
				v57 = ceq_r(orr_r(v49, ceq_r(v53, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
				v58 = and_r(v41, v57);
				v59 = any(&v58);
				if v59 {
					v64 = lda_u64(v16, v58);
					v70 = lda_u32_o(add64(v64, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v58);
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
				v81 = i04b98ffeb3c618bd(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v77, v80, a2, a3, a4);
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

/// `merge_encsum_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46565ebff51bc752(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v136: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v101 = (cx.fp as u64).wrapping_add(19968);
				v102 = (cx.fp as u64).wrapping_add(26624);
				ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v63, v66, false);
				v104 = (cx.fp as u64).wrapping_add(75776);
				core::ptr::copy((v104 as u64) as *const u8, (v102 as u64) as *mut u8, 208);
				core::ptr::copy((v102 as u64) as *const u8, (v101 as u64) as *mut u8, 208);
				v108 = (((v102.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v109 = (cx.fp as u64).wrapping_add(33280);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v111);
				v113 = (cx.fp as u64).wrapping_add(35328);
				i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v112, v108);
				v115 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
				core::ptr::copy((v113 as u64) as *const u8, (v109 as u64) as *mut u8, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v118);
				v120 = (cx.fp as u64).wrapping_add(37632);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v49, v122);
				v124 = (cx.fp as u64).wrapping_add(56320);
				core::ptr::copy((v109 as u64) as *const u8, (v124 as u64) as *mut u8, 64);
				v126 = (((v124 as u64)) as *const u64).read_unaligned();
				v128 = (((v126.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v129 = (cx.fp as u64).wrapping_add(40960);
				i7ccc77f304018af5(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v123, v101, v128);
				v131 = (cx.fp as u64).wrapping_add(81920);
				core::ptr::copy((v131 as u64) as *const u8, (v129 as u64) as *mut u8, 104);
				core::ptr::copy((v129 as u64) as *const u8, (v120 as u64) as *mut u8, 104);
				v134 = (cx.fp as u64).wrapping_add(44288);
				i76bff079c21a43af(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v101, v109, v119, v120);
				v136 = (cx.fp as u64).wrapping_add(87552);
				core::ptr::copy((v136 as u64) as *const u8, (v134 as u64) as *mut u8, 352);
				i4409a2781d0b9c14(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v98, v134, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `i128_max`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i467dd32f83b83a68(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v6: i64;
	let mut v8: i64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: bool;
	let mut v16: bool;
	let mut v14: bool;
	let mut v18: bool;
	let mut v23: u64;
	let mut v27: i64;
	let mut v28: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v9 = (((a0 as u64)) as *const u64).read_unaligned();
		v10 = (((a1 as u64)) as *const u64).read_unaligned();
		v11 = (v6 < v8);
		if v11 {
			v16 = v11;
			break 'b3;
		} else {
			v14 = (v6 == v8);
			if v14 {
				v18 = (v9 < v10);
				v16 = v18;
				break 'b3;
			} else {
				v16 = v14;
				break 'b3;
			}
		}
	}
	'b8: {
		if v16 {
			v23 = v10;
			break 'b8;
		} else {
			v23 = v9;
			break 'b8;
		}
	}
	'b11: {
		if v16 {
			v27 = v8;
			break 'b11;
		} else {
			v27 = v6;
			break 'b11;
		}
	}
	v28 = (cx.fp as u64).wrapping_add(4096);
	(((v28.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v28.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v27);
	v33 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::copy((v28 as u64) as *const u8, (v33 as u64) as *mut u8, 16);
	v35 = (cx.fp as u64).wrapping_add(1536);
	core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
	return ;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46971fbdd0f13fdc(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v13 = (l64(a0)[first(&v4) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = (l64(a1)[first(&v4) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v4) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i2fdac8fe7985a88e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3);
				v30 = 1u32.wrapping_add(a3);
				v32 = ia67872e9d7c653d6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v30, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
				v34 = cge_r(v29, splat(8u32 as u32));
				v35 = bic_r(v4, v34);
				v36 = (!0u64);
				v41 = bsl_w(v35, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v36 as u64));
				v44 = ied93a52d421ed9b4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v32, mul_r(and_r(a4, splat(1023u32 as u32)), v29), 8u32);
				v45 = and_r(v44, v41);
				v47 = eq64(v45, v41);
				v48 = and_r(v4, v47);
				v49 = bic_r(v4, v47);
				v50 = any(&v48);
				if v50 {
					v57 = i352c2e478f593365(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v48, a0, a1, a2, a3.wrapping_add(1u32), a4);
					v60 = v57;
					break 'b6;
				} else {
					v60 = splat64(v12 as u64);
					break 'b6;
				}
			}
			v61 = bsl_w(v49, v45, v60);
			v54 = v61;
			break 'b5;
		} else {
			v52 = i4dd5597d1d682428(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v13, v17, v22, a3, a4);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i473bcbace9c9f4c3(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return add64(splat64(v18 as u64), cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 1])));
}

/// `ch_stratum`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47deef176a188b73(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v24: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v8 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		if ((v8 == 4294967295u32)) {
			v24 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v12 = fla((cx.fp as u64).wrapping_add(14080), 352);
			v13 = fla((cx.fp as u64).wrapping_add(25344), 352);
			i228687f3f4c0082d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v0, a0, v8, 0u32, a1);
			v15 = fla((cx.fp as u64).wrapping_add(66560), 352);
			cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(66560), &v0, 352);
			cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(25344), &v0, 352);
			v18 = i35e076f9a5b203fc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v0, v12);
			v20 = ceq_r(v18, splat(4294967295u32 as u32));
			v21 = bic_r(v0, v20);
			v22 = any(&v21);
			if v22 {
				v26 = i0bbec1e119e6e28b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v21, a0, v8, v18);
				v27 = fla((cx.fp as u64).wrapping_add(14080), 80);
				i07b57a1111454d26(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v21, a0, v26);
				v29 = fla((cx.fp as u64).wrapping_add(26112), 80);
				cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v21, 80);
				v31 = i27d9a72bd9215d68(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v21, v27, v18, splat(1u32 as u32));
				v33 = bsl_r(v21, (lo::<1, 2>(v31)), splat(4294967295u32 as u32));
				v24 = v33;
				break 'b3;
			} else {
				v24 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v24;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48104c4e96b69729(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	v8 = eor_r(a2, a3);
	v9 = lo::<1, 2>(v8);
	v11 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 1]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v32);
}

/// `wave_join_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i488ae51b1c48117b(cx: Cx) {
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
	i7ae87fcc3359675e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_run_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i489276830d1b8580(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: R<2>;
	let mut v11: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v9 = lda_u64(a1, v0);
	v11 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
	v16 = lda_u32_o(add64(v9, mul64(cat_w(add_r(v11, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v0);
	v17 = ia40d27ff13711c41(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v16);
	v19 = i027a12e4883fa0a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v17, and_r(a3, splat(268435455u32 as u32)), a4);
	return v19;
}

/// `ch_counted`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48d3091e30572c3d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v13: bool;
	let mut v18: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v38: bool;
	let mut v40: u32;
	let mut v41: bool;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v54: bool;
	let mut v45: u32;
	let mut v49: u32;
	let mut v50: bool;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v62: bool;
	let mut v79: u32;
	let mut v84: u32;
	let mut v88: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v100: u32;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v106: u64;
	let mut v107: u32;
	let mut v119: u32;
	let mut v111: R<1>;
	let mut v113: u32;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v18 = 1200u32.wrapping_add(16u32.wrapping_mul(a3));
		v22 = (((a0.wrapping_add(((v18.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (v22 == 0u32);
		if v23 {
			v28 = (((a0.wrapping_add(((v18.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v28 > 0u32);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((!v32)) {
			v38 = false;
			break 'b6;
		} else {
			'b10: {
				if ((0u32 < a1)) {
					(v40, v41, v42, v43) = (0u32, v13, v7, false);
					'l9: loop {
						'b13: {
							v45 = 1200u32.wrapping_add(16u32.wrapping_mul(v40));
							v49 = (((a0.wrapping_add(((v45.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v50 = (v49 == 0u32);
							if v50 {
								v69 = (((a0.wrapping_add(((v45.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v70 = (v69 > 0u32);
								v73 = v70;
								break 'b13;
							} else {
								v73 = v50;
								break 'b13;
							}
						}
						'b16: {
							if ((!v73)) {
								(v60, v61, v62) = (v42, v41, v43);
								break 'b16;
							} else {
								v79 = (((a0.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
								v84 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v79)) as u64))) as u64)) as *const u32).read_unaligned();
								v88 = (((a0.wrapping_add(((v84.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								v91 = (((a0.wrapping_add(((v18 as u64))) as u64)) as *const u32).read_unaligned();
								v96 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v91)) as u64))) as u64)) as *const u32).read_unaligned();
								v100 = (((a0.wrapping_add(((v96.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v88 != v100)) {
									(v60, v61, v62) = (v42, v41, v43);
									break 'b16;
								} else {
									v106 = a0.wrapping_add(((v45.wrapping_add(8u32) as u64)));
									v107 = (((v106 as u64)) as *const u32).read_unaligned();
									if ((((v107 & 2u32)) != 0u32)) {
										v111 = orr_r(v42, v2);
										(v60, v61, v62) = (v111, false, v43);
										break 'b16;
									} else {
										v113 = (((v106 as u64)) as *const u32).read_unaligned();
										if ((((v113 & 1u32)) != 0u32)) {
											(v60, v61, v62) = (v42, v41, true);
											break 'b16;
										} else {
											(v60, v61, v62) = (v42, v41, v43);
											break 'b16;
										}
									}
								}
							}
						}
						v63 = bic_r(v2, v60);
						v64 = any(&v63);
						if v64 {
							v119 = v40.wrapping_add(1u32);
							if v64 {
								if ((v119 < a1)) {
									(v40, v41, v42, v43) = (v119, v61, v60, v62);
									continue 'l9;
								} else {
									(v52, v53, v54) = (v60, v62, v61);
									break 'b10;
								}
							} else {
								(v52, v53, v54) = (v60, v62, v61);
								break 'b10;
							}
						} else {
							(v52, v53, v54) = (v60, v62, v61);
							break 'b10;
						}
					}
				} else {
					(v52, v53, v54) = (v7, false, v13);
					break 'b10;
				}
			}
			v55 = bic_r(v2, v52);
			v56 = if any(&v55) { v53 } else { v54 };
			v38 = v56;
			break 'b6;
		}
	}
	return v38;
}

/// `probe_of_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i493c5ef9eac28831(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	v0 = k;
	v7 = fla((cx.fp as u64).wrapping_add(6912), 352);
	v8 = fla((cx.fp as u64).wrapping_add(18176), 352);
	i3fff09bf5b0d66c8(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, a0, a1);
	v10 = fla((cx.fp as u64).wrapping_add(58368), 352);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(58368), &v0, 352);
	cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18176), &v0, 352);
	v13 = fla((cx.fp as u64).wrapping_add(7212), 352);
	stj_u32(v0, a5, |j| (((cx.fp as u64).wrapping_add(7212)).wrapping_add(j as u64 * 352)) as *mut u8);
	v15 = fla((cx.fp as u64).wrapping_add(7088), 352);
	stj_u64(v0, a2, |j| (((cx.fp as u64).wrapping_add(7088)).wrapping_add(j as u64 * 352)) as *mut u8);
	v17 = fla((cx.fp as u64).wrapping_add(7208), 352);
	stj_u32(v0, a3, |j| (((cx.fp as u64).wrapping_add(7208)).wrapping_add(j as u64 * 352)) as *mut u8);
	v19 = fla((cx.fp as u64).wrapping_add(7192), 352);
	stj_u64(v0, a4, |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(j as u64 * 352)) as *mut u8);
	v21 = fla((cx.fp as u64).wrapping_add(7200), 352);
	stj_u64(v0, a4, |j| (((cx.fp as u64).wrapping_add(7200)).wrapping_add(j as u64 * 352)) as *mut u8);
	v23 = fla((cx.fp as u64).wrapping_add(29696), 352);
	cpyb((cx.fp as u64).wrapping_add(29696), (cx.fp as u64).wrapping_add(6912), &v0, 352);
	return ;
}

/// `wave_head_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49517f4c3c6eda8c(cx: Cx) {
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
	if68a1c88ff96cf26(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `seq_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i496f873523f076a0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: i64;
	let mut v14: i64;
	let mut v15: i64;
	let mut v18: i64;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u32).read_unaligned();
		v9 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v10 = ia2b78472724dabcc(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2);
		if ((v7 == 0u32)) {
			v14 = idba4cd94cad987a9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2, ((v9 >= 3u32)));
			v15 = i93772844712ac6e2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v9, v10, v14);
			v18 = v15;
			break 'b3;
		} else {
			v18 = v10;
			break 'b3;
		}
	}
	return v18;
}

/// `wv_xvalue`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i497ee3163db63a60(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v6: u32;
	let mut v11: R<1>;
	let mut v21: i64;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	'b3: {
		v1 = k;
		v6 = 0u32;
		v11 = R([vdupq_n_u32(0); 1]);
		v21 = 0i64;
		v24 = and_r(a2, splat(255u32 as u32));
		v26 = and_r(R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v27 = add64(a0, splat64(176u64 as u64));
		v28 = lda_u64(v27, v1);
		v29 = add64(a0, splat64(192u64 as u64));
		v30 = lda_u64(v29, v1);
		v31 = lda_u64(v29, v1);
		v33 = lda_u32_o(add64(v31, splat64(324u64 as u64)), v1);
		v40 = lda_u32_o(add64(v30, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v33, a1), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
		v41 = i9eb344489e3d736a(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v28, v40, v24);
		v42 = add64(a0, splat64(184u64 as u64));
		v43 = lda_u64(v42, v1);
		v44 = lda_u64(v27, v1);
		v48 = lda_u32_o(add64(v44, cat_w(add_r(v41, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
		v49 = ibdec15bbab220280(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v43, v48);
		v50 = lda_u64(v27, v1);
		v52 = cat_w(add_r(v41, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
		v54 = lda_u32_o(add64(v50, v52), v1);
		v58 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
		v59 = and_r(v1, v58);
		v60 = bic_r(v1, v58);
		v61 = any(&v59);
		if v61 {
			v63 = lda_u64(v42, v59);
			v65 = i40e50377203a733b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v59, v63, add64(a0, splat64(200u64 as u64)), v49);
			v68 = v65;
			break 'b3;
		} else {
			v68 = splat(v6 as u32);
			break 'b3;
		}
	}
	'b6: {
		v69 = bsl_r(v60, splat(4294967295u32 as u32), v68);
		v71 = cne_r(v69, splat(4294967295u32 as u32));
		v72 = and_r(v1, v71);
		v73 = any(&v72);
		if v73 {
			v75 = add64(a0, splat64(200u64 as u64));
			v76 = fla((cx.fp as u64).wrapping_add(16896), 48);
			cpy(at((cx.fp as u64).wrapping_add(16896), iota(0), 48), l64(v75), &v72, 48);
			v78 = ld_u64(((cx.fp as u64).wrapping_add(16896)) as *const u8, iota(0), 48);
			v79 = fla((cx.fp as u64).wrapping_add(16920), 48);
			v80 = ld_u32(((cx.fp as u64).wrapping_add(16920)) as *const u8, iota(0), 48);
			v85 = lda_u32_o(add64(v78, mul64(cat_w(add_r(v80, v69), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v72);
			v86 = ia40d27ff13711c41(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v72, a0, v85);
			v87 = lda_u64(v29, v72);
			v88 = lda_u64(v29, v72);
			v89 = add_r(splat(4u32 as u32), v24);
			v91 = lda_u32_o(add64(v88, splat64(324u64 as u64)), v72);
			v98 = lda_u32_o(add64(v87, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v91, a1), v89))), R([vdupq_n_u32(0); 1]))), v72);
			v99 = i027a12e4883fa0a5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v72, v86, v98, v26);
			(v102, v103) = (v72, v99);
			break 'b6;
		} else {
			(v102, v103) = (v11, splat64(v21 as u64));
			break 'b6;
		}
	}
	'b11: {
		v104 = bic_r(v1, v102);
		v105 = any(&v104);
		if v105 {
			'b12: {
				v107 = lda_u64(v29, v104);
				v108 = lda_u64(v29, v104);
				v110 = lda_u32_o(add64(v108, splat64(324u64 as u64)), v104);
				v117 = lda_u32_o(add64(v107, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v110, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v104);
				v118 = v117;
				v119 = lda_u64(v27, v104);
				v121 = lda_u32_o(add64(v119, v52), v104);
				v124 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v121.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v125 = v124;
				v126 = and_r(v104, v125);
				v127 = any(&v126);
				if v127 {
					v132 = lda_u64(v27, v126);
					v134 = lda_u32_o(add64(v132, v52), v126);
					v138 = bsl_r(v126, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v124);
					v141 = v138;
					break 'b12;
				} else {
					v141 = v124;
					break 'b12;
				}
			}
			'b15: {
				v142 = v141;
				v143 = and_r(v104, v142);
				v145 = bsl_r(v143, sub_r(R([vdupq_n_u32(0); 1]), v118), v118);
				v146 = lda_u64(v29, v104);
				v147 = lda_u64(v29, v104);
				v148 = add_r(splat(4u32 as u32), v24);
				v150 = lda_u32_o(add64(v147, splat64(324u64 as u64)), v104);
				v157 = lda_u32_o(add64(v146, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v150, a1), v148))), R([vdupq_n_u32(0); 1]))), v104);
				v158 = lda_u64(v42, v104);
				v159 = add64(a0, splat64(200u64 as u64));
				v160 = i095af2fae0720688(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v104, v158, v159, v49);
				v162 = cne_r(and_r(v157, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v165 = and_r(v162, cne_r(v160, splat(4294967295u32 as u32)));
				v166 = and_r(v104, v165);
				v167 = any(&v166);
				if v167 {
					v169 = i489276830d1b8580(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v166, a0, v159, v160, v157, v26);
					v170 = bsl_w(v166, v169, v103);
					v171 = orr_r(v102, v166);
					(v174, v175) = (v171, v170);
					break 'b15;
				} else {
					(v174, v175) = (v102, v103);
					break 'b15;
				}
			}
			v176 = bic_r(v104, v174);
			v177 = any(&v176);
			if v177 {
				v179 = lda_u64(v27, v176);
				v181 = lda_u32_o(add64(v179, v52), v176);
				v184 = i464d4f38d06edae7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v176, a0, a1, v49, and_r(R(core::array::from_fn(|r| vshlq_u32(v181.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v145);
				v185 = lda_u64(v42, v176);
				v186 = ic64b966fd76b9afb(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v176, a0, v185, v49, v184, v157, v26);
				v187 = bsl_w(v176, v186, v175);
				v130 = v187;
				break 'b11;
			} else {
				v130 = v175;
				break 'b11;
			}
		} else {
			v130 = v103;
			break 'b11;
		}
	}
	return v130;
}

/// `semi_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49d8d0416bab6ce4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<1>;
	let mut v20: u32;
	let mut v32: i32;
	let mut v33: i64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v60: u64;
	let mut v64: u64;
	let mut v67: u64;
	let mut v68: u32;
	let mut v69: bool;
	let mut v71: bool;
	let mut v74: bool;
	let mut v78: u64;
	let mut v79: u32;
	let mut v80: bool;
	let mut v75: bool;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: bool;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v95: u32;
	let mut v97: bool;
	let mut v98: u64;
	let mut v99: u64;
	let mut v104: u32;
	let mut v108: u32;
	let mut v112: bool;
	let mut v116: bool;
	let mut v121: u32;
	let mut v125: bool;
	let mut v127: bool;
	let mut v130: bool;
	let mut v132: i32;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v177: bool;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v195: u32;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v181: u32;
	let mut v182: u32;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v169: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v234: u64;
	let mut v213: R<1>;
	let mut v217: R<1>;
	let mut v215: R<1>;
	let mut v246: u32;
	let mut v249: u32;
	let mut v239: u32;
	let mut v240: R<2>;
	let mut v242: u32;
	let mut v219: R<1>;
	let mut v231: R<1>;
	let mut v251: u64;
	let mut v259: u32;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v267: R<2>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v222: u32;
	let mut v224: u32;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v253: u32;
	let mut v256: u32;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v418: u32;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<2>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v450: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v427: R<2>;
	let mut v429: R<2>;
	let mut v431: u32;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v438: u32;
	let mut v439: bool;
	let mut v440: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v452: u32;
	let mut v453: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<2>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v334: R<2>;
	let mut v468: u32;
	let mut v470: u32;
	let mut v471: R<2>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v477: R<1>;
	let mut v366: u64;
	let mut v367: u32;
	let mut v352: R<2>;
	let mut v335: bool;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<2>;
	let mut v337: u32;
	let mut v338: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v357: u64;
	let mut v358: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v386: u32;
	let mut v387: R<1>;
	let mut v388: R<2>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v395: R<1>;
	let mut v401: R<2>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v402: R<2>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<2>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v491: R<1>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v497: R<2>;
	let mut v498: R<1>;
	let mut v499: R<2>;
	let mut v503: R<2>;
	let mut v504: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<2>;
	let mut v373: u32;
	let mut v410: u32;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v521: R<1>;
	let mut v376: u32;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<2>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v543: u64;
	let mut v544: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v559: u32;
	let mut v561: u32;
	let mut v562: R<2>;
	let mut v566: R<2>;
	let mut v578: R<2>;
	let mut v582: R<2>;
	let mut v580: R<2>;
	let mut v567: R<2>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<2>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<2>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: bool;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: u64;
	let mut v589: R<1>;
	let mut v591: u32;
	'b5: {
		v3 = k;
		v20 = 0u32;
		v32 = 0i32;
		v33 = 0i64;
		v36 = 0u64;
		v37 = (cx.fp as u64).wrapping_add(7936);
		v38 = (cx.fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v38 as u64) as *mut u8, 0, 8);
		v40 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v38 as u64)) as *mut u32).write_unaligned(((v40 as u32)));
		v43 = (cx.fp as u64).wrapping_add(19204);
		v45 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v43 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
		v48 = (cx.fp as u64).wrapping_add(19456);
		core::ptr::copy((v38 as u64) as *const u8, (v48 as u64) as *mut u8, 8);
		v50 = (cx.fp as u64).wrapping_add(8192);
		core::ptr::copy((v48 as u64) as *const u8, (v50 as u64) as *mut u8, 8);
		core::ptr::copy((v50 as u64) as *const u8, (v37 as u64) as *mut u8, 8);
		v53 = (cx.fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v38 as u64) as *mut u8, 0, 8);
		v56 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v38 as u64)) as *mut u32).write_unaligned(((v56 as u32)));
		v60 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v43 as u64)) as *mut u32).write_unaligned(((v60 as u32)));
		core::ptr::copy((v38 as u64) as *const u8, (v48 as u64) as *mut u8, 8);
		v64 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 8);
		core::ptr::copy((v64 as u64) as *const u8, (v53 as u64) as *mut u8, 8);
		v67 = (cx.fp as u64).wrapping_add(7940);
		v68 = (((v67 as u64)) as *const u32).read_unaligned();
		v69 = (v68 != 4294967295u32);
		if v69 {
			v71 = (!a2);
			if v71 {
				v74 = v71;
				break 'b5;
			} else {
				v78 = (cx.fp as u64).wrapping_add(8452);
				v79 = (((v78 as u64)) as *const u32).read_unaligned();
				v80 = (v79 != 4294967295u32);
				v74 = v80;
				break 'b5;
			}
		} else {
			v74 = v69;
			break 'b5;
		}
	}
	'b8: {
		v75 = (a5 != 0u64);
		if v75 {
			v82 = (cx.fp as u64).wrapping_add(8452);
			v83 = (((v82 as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 4294967295u32);
			v87 = v84;
			break 'b8;
		} else {
			v87 = v75;
			break 'b8;
		}
	}
	'b11: {
		v88 = (cx.fp as u64).wrapping_add(9472);
		v89 = (cx.fp as u64).wrapping_add(10240);
		i9cba710919e05a09(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v37);
		v91 = (cx.fp as u64).wrapping_add(31232);
		core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 24);
		core::ptr::copy((v89 as u64) as *const u8, (v88 as u64) as *mut u8, 24);
		v95 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v97 = ((((v89.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v98 = (cx.fp as u64).wrapping_add(11008);
		v99 = (cx.fp as u64).wrapping_add(11776);
		i9cba710919e05a09(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v53);
		core::ptr::copy((v91 as u64) as *const u8, (v99 as u64) as *mut u8, 24);
		core::ptr::copy((v99 as u64) as *const u8, (v98 as u64) as *mut u8, 24);
		v104 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v74 {
			v108 = v95;
			break 'b11;
		} else {
			v108 = 0u32;
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v87 {
				v112 = v87;
				break 'b16;
			} else {
				if v74 {
					v116 = (!v97);
					v112 = v116;
					break 'b16;
				} else {
					v112 = v74;
					break 'b16;
				}
			}
		} else {
			v112 = a2;
			break 'b16;
		}
	}
	'b21: {
		if v112 {
			v121 = v104;
			break 'b21;
		} else {
			v121 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if v74 {
			v125 = a2;
			break 'b24;
		} else {
			v125 = v74;
			break 'b24;
		}
	}
	'b27: {
		if v125 {
			v127 = (!v97);
			v130 = v127;
			break 'b27;
		} else {
			v130 = v125;
			break 'b27;
		}
	}
	v132 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v133 = (v132 as u32);
	(v135, v136, v137, v138) = (v3, a6, splat(v20 as u32), splat(0u32 as u32));
	'l28: loop {
		'b33: {
			v139 = any(&v135);
			if v139 {
				v142 = clt_r(v136, splat(v108 as u32));
				v143 = and_r(v135, v142);
				v144 = any(&v143);
				if v144 {
					'b38: {
						v147 = i902284df3e384a2a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v143, a0, v88, v136);
						v148 = cne_r(v147, splat(4294967295u32 as u32));
						v149 = v148;
						v150 = and_r(v143, v149);
						v151 = any(&v150);
						if v151 {
							v154 = fla((cx.fp as u64).wrapping_add(14336), 4);
							v155 = ieef8db8da003b5ed(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v150, a0, a1, a2, v147, v154);
							v157 = bsl_r(v150, cne_r(v155, splat((0i64 as i32) as u32)), v148);
							v160 = v157;
							break 'b38;
						} else {
							v160 = v148;
							break 'b38;
						}
					}
					v161 = v160;
					v162 = and_r(v143, v161);
					v163 = bic_r(v143, v161);
					v165 = bsl_r(v163, splat(0u32 as u32), bsl_r(v162, splat(1u32 as u32), v137));
					v167 = bsl_r(v143, add_r(v138, v165), v138);
					if v144 {
						v169 = add_r(v136, splat(a7 as u32));
						(v135, v136, v137, v138) = (v143, v169, v165, v167);
						continue 'l28;
					} else {
						(v172, v173, v174, v175, v176) = (v3, a6, splat(v20 as u32), splat(0u32 as u32), v167);
						break 'b33;
					}
				} else {
					(v172, v173, v174, v175, v176) = (v3, a6, splat(v20 as u32), splat(0u32 as u32), v138);
					break 'b33;
				}
			} else {
				(v172, v173, v174, v175, v176) = (v3, a6, splat(v20 as u32), splat(0u32 as u32), v138);
				break 'b33;
			}
		}
		'l33: loop {
			'b41: {
				v177 = any(&v172);
				if v177 {
					v189 = clt_r(v173, splat(v121 as u32));
					v190 = and_r(v172, v189);
					v191 = any(&v190);
					if v191 {
						'b50: {
							v195 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v196 = fla((cx.fp as u64).wrapping_add(14336), 8);
							v197 = i84be4c83a59f71cc(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v190, a0, v98, v53, v195, v173, v196);
							v201 = ceq_r(v197, splat((0i64 as i32) as u32));
							v202 = and_r(v190, v201);
							v203 = bic_r(v190, v202);
							v204 = any(&v203);
							if v204 {
								'b54: {
									if v87 {
										v213 = bsl_r(v203, splat(1u32 as u32), v174);
										v217 = v213;
										break 'b54;
									} else {
										v215 = bsl_r(v203, splat(0u32 as u32), v174);
										v217 = v215;
										break 'b54;
									}
								}
								v219 = bsl_r(v203, add_r(v175, v217), v175);
								if v130 {
									v222 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v224 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v225 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v226 = ie1aa758959255bc5(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v203, a0, v37, v222, v224, v225, splat((0i64 as i32) as u32), 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v133);
									v228 = bsl_r(v203, add_r(v176, v226), v176);
									(v209, v210, v211) = (v217, v219, v228);
									break 'b50;
								} else {
									(v209, v210, v211) = (v217, v219, v176);
									break 'b50;
								}
							} else {
								(v209, v210, v211) = (v174, v175, v176);
								break 'b50;
							}
						}
						if v191 {
							v231 = add_r(v173, splat(a7 as u32));
							(v172, v173, v174, v175, v176) = (v190, v231, v209, v210, v211);
							continue 'l33;
						} else {
							(v179, v180) = (v211, v210);
							break 'b41;
						}
					} else {
						(v179, v180) = (v176, v175);
						break 'b41;
					}
				} else {
					(v179, v180) = (v176, v175);
					break 'b41;
				}
			}
			'b53: {
				v181 = i85a085c00631a76e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v179, a6, a7, a8);
				v182 = i85a085c00631a76e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v180, a6, a7, a8);
				v184 = ceq_r(a6, splat(0u32 as u32));
				v185 = and_r(v3, v184);
				v186 = any(&v185);
				if v186 {
					'b57: {
						v234 = a9.wrapping_add(0u64);
						if v74 {
							v246 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v185, a3, v181);
							v249 = v246;
							break 'b57;
						} else {
							v249 = 4294967295u32;
							break 'b57;
						}
					}
					'b66: {
						(((v234 as u64)) as *mut u32).write_unaligned(v249);
						v251 = a9.wrapping_add(4u64);
						if v87 {
							v253 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v185, a5, v182);
							v256 = v253;
							break 'b66;
						} else {
							v256 = 4294967295u32;
							break 'b66;
						}
					}
					(((v251 as u64)) as *mut u32).write_unaligned(v256);
					break 'b53;
				} else {
					break 'b53;
				}
			}
			'b65: {
				v239 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v240 = fla((cx.fp as u64).wrapping_add(14336), 4);
				v242 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				stj_u32(v3, splat(v242 as u32), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(j as u64 * 4)) as *mut u8);
				if ((0u32 < v108)) {
					(v259, v260, v261, v262, v263, v264, v265, v266, v267) = (0u32, splat(v20 as u32), splat(v32 as u32), splat(v20 as u32), splat(v20 as u32), splat(0u32 as u32), splat64(v33 as u64), splat(0u32 as u32), splat64(v33 as u64));
					'l64: loop {
						'b71: {
							v268 = add_r(splat(v259 as u32), a6);
							v269 = fla((cx.fp as u64).wrapping_add(15872), 4);
							stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(j as u64 * 4)) as *mut u8);
							v272 = clt_r(v268, splat(v108 as u32));
							v273 = and_r(v3, v272);
							v274 = bic_r(v3, v272);
							v275 = any(&v273);
							if v275 {
								v283 = i902284df3e384a2a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v273, a0, v88, v268);
								v284 = bsl_r(v273, v283, v260);
								v287 = v284;
								break 'b71;
							} else {
								v287 = v260;
								break 'b71;
							}
						}
						'b78: {
							v288 = bsl_r(v274, splat(4294967295u32 as u32), v287);
							v290 = cne_r(v288, splat(4294967295u32 as u32));
							v291 = and_r(v3, v290);
							v292 = bic_r(v3, v290);
							v293 = any(&v291);
							if v293 {
								v295 = ieef8db8da003b5ed(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v291, a0, a1, a2, v288, v269);
								v296 = bsl_r(v291, v295, v261);
								v299 = v296;
								break 'b78;
							} else {
								v299 = v261;
								break 'b78;
							}
						}
						'b86: {
							v300 = bsl_r(v292, splat((0i64 as i32) as u32), v299);
							v301 = fla((cx.fp as u64).wrapping_add(16640), 8);
							v302 = cne_r(v300, splat((0i64 as i32) as u32));
							v303 = v302;
							v304 = and_r(v3, v303);
							v305 = bic_r(v3, v303);
							v307 = bsl_r(v305, splat(0u32 as u32), bsl_r(v304, splat(1u32 as u32), v262));
							v308 = fla((cx.fp as u64).wrapping_add(16896), 8);
							ia3518542e5e0d597(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v307, a6, a7, a8);
							v310 = fla((cx.fp as u64).wrapping_add(22016), 8);
							cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v3, 8);
							v313 = fla((cx.fp as u64).wrapping_add(17152), 8);
							v317 = and_r(v302, ceq_r(v300, splat(v133 as u32)));
							v318 = and_r(v3, v317);
							v319 = bic_r(v3, v317);
							v321 = bsl_r(v319, splat(0u32 as u32), bsl_r(v318, splat(1u32 as u32), v263));
							v322 = fla((cx.fp as u64).wrapping_add(17408), 8);
							ia3518542e5e0d597(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v321, a6, a7, a8);
							cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v3, 8);
							v328 = and_r(v302, splat(if ((v239 != 4294967295u32)) { u32::MAX } else { 0 }));
							v329 = and_r(v3, v328);
							v330 = any(&v329);
							if v330 {
								'b90: {
									if v330 {
										v366 = a1.wrapping_add(32u64);
										v367 = (((v366 as u64)) as *const u32).read_unaligned();
										if ((0u32 < v367)) {
											(v337, v338) = (0u32, v265);
											'l95: loop {
												v339 = add_r(splat(v239 as u32), v264);
												v340 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
												v341 = add_r(v339, v340);
												v342 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
												v343 = idc25e138f2877ccc(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v329, splat64(a0 as u64), v342, v288);
												v344 = fla((cx.fp as u64).wrapping_add(25344), 80);
												i07b57a1111454d26(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v329, a0, v343);
												v346 = fla((cx.fp as u64).wrapping_add(37376), 80);
												cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v329, 80);
												v348 = i27d9a72bd9215d68(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v329, v344, v288, splat(v337 as u32));
												v349 = bsl_w(v329, v348, v338);
												icb7c80daafe82606(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v329, a3, v341, splat(v337 as u32), v349);
												if v330 {
													v373 = v337.wrapping_add(1u32);
													if v330 {
														v376 = (((v366 as u64)) as *const u32).read_unaligned();
														if ((v373 < v376)) {
															(v337, v338) = (v373, v349);
															continue 'l95;
														} else {
															v352 = v349;
															break 'b90;
														}
													} else {
														v352 = v349;
														break 'b90;
													}
												} else {
													v352 = v349;
													break 'b90;
												}
											}
										} else {
											v352 = v265;
											break 'b90;
										}
									} else {
										v352 = v265;
										break 'b90;
									}
								}
								v353 = add_r(splat(v239 as u32), v264);
								v354 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v355 = add_r(v353, v354);
								v357 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v358 = mul_r(splat(4u32 as u32), v355);
								{ let i = words1(v358); stj_u32(v329, v300, |j| ((0u64.wrapping_add((v357 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i737bee15612d586d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v329, a3, v355, v300);
								v334 = v352;
								break 'b86;
							} else {
								v334 = v265;
								break 'b86;
							}
						}
						'b96: {
							v335 = any(&v318);
							if v335 {
								v382 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v383 = add_r(v266, v382);
								v384 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
								v386 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v387 = idc25e138f2877ccc(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v318, splat64(a0 as u64), v384, v288);
								v388 = fla((cx.fp as u64).wrapping_add(25344), 80);
								i07b57a1111454d26(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v318, a0, v387);
								v390 = fla((cx.fp as u64).wrapping_add(37376), 80);
								cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v318, 80);
								v392 = i27d9a72bd9215d68(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v318, v388, v288, splat(v386 as u32));
								v393 = bsl_w(v318, v392, v267);
								v395 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v383));
								{ let i = words1(v395); stj_u64(v318, v393, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v401 = v393;
								break 'b96;
							} else {
								v401 = v267;
								break 'b96;
							}
						}
						v402 = fla((cx.fp as u64).wrapping_add(16644), 8);
						v403 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v404 = add_r(v264, v403);
						v405 = fla((cx.fp as u64).wrapping_add(17156), 8);
						v406 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v407 = add_r(v266, v406);
						v408 = any(&v3);
						if v408 {
							v410 = v259.wrapping_add(a7);
							if v408 {
								if ((v410 < v108)) {
									(v259, v260, v261, v262, v263, v264, v265, v266, v267) = (v410, v288, v300, v307, v321, v404, v334, v407, v401);
									continue 'l64;
								} else {
									(v277, v278) = (v404, v407);
									break 'b65;
								}
							} else {
								(v277, v278) = (v404, v407);
								break 'b65;
							}
						} else {
							(v277, v278) = (v404, v407);
							break 'b65;
						}
					}
				} else {
					(v277, v278) = (splat(0u32 as u32), splat(0u32 as u32));
					break 'b65;
				}
			}
			'b73: {
				if ((0u32 < v121)) {
					(v418, v419, v420, v421, v422, v423, v424, v425, v426) = (0u32, splat(v32 as u32), splat(v20 as u32), splat(v20 as u32), splat(v20 as u32), splat(0u32 as u32), splat64(v36 as u64), v277, v278);
					'l72: loop {
						'b79: {
							v427 = fla((cx.fp as u64).wrapping_add(15616), 8);
							stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(j as u64 * 8)) as *mut u8);
							v429 = fla((cx.fp as u64).wrapping_add(15872), 4);
							v431 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v433 = i84be4c83a59f71cc(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v98, v53, v431, add_r(splat(v418 as u32), a6), v427);
							stj_u32(v3, v433, |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(j as u64 * 4)) as *mut u8);
							v435 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
							v436 = ceq_r(v435, splat((1i64 as i32) as u32));
							v438 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v439 = (v438 != 0u32);
							v440 = and_r(v436, splat(1));
							v443 = cne_r(v440, splat(((v439 as i32)) as u32));
							v444 = and_r(v3, v443);
							v445 = bic_r(v3, v443);
							v447 = bsl_r(v445, splat((-1i64 as i32) as u32), bsl_r(v444, splat((1i64 as i32) as u32), v419));
							v448 = v447;
							if v130 {
								v457 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
								v458 = cne_r(v457, splat((0i64 as i32) as u32));
								v461 = v458;
								break 'b79;
							} else {
								v461 = splat(if v130 { u32::MAX } else { 0 });
								break 'b79;
							}
						}
						'b87: {
							v462 = v461;
							v463 = and_r(v3, v462);
							v464 = bic_r(v3, v462);
							v465 = any(&v463);
							if v465 {
								v468 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v470 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v471 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
								v473 = ie1aa758959255bc5(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v463, a0, v37, v468, v470, v471, v448, 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v133);
								v474 = bsl_r(v463, v473, v420);
								v477 = v474;
								break 'b87;
							} else {
								v477 = v420;
								break 'b87;
							}
						}
						'b97: {
							v478 = bsl_r(v464, splat(0u32 as u32), v477);
							v479 = v478;
							v480 = fla((cx.fp as u64).wrapping_add(16640), 8);
							if v87 {
								v482 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
								v483 = cne_r(v482, splat((0i64 as i32) as u32));
								v486 = v483;
								break 'b97;
							} else {
								v486 = splat(if v87 { u32::MAX } else { 0 });
								break 'b97;
							}
						}
						'b108: {
							v487 = v486;
							v488 = and_r(v3, v487);
							v489 = bic_r(v3, v487);
							v491 = bsl_r(v489, splat(0u32 as u32), bsl_r(v488, splat(1u32 as u32), v421));
							v492 = fla((cx.fp as u64).wrapping_add(16896), 8);
							ia3518542e5e0d597(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v491, a6, a7, a8);
							v494 = fla((cx.fp as u64).wrapping_add(22016), 8);
							cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v3, 8);
							v497 = fla((cx.fp as u64).wrapping_add(17152), 8);
							v498 = v479;
							v499 = fla((cx.fp as u64).wrapping_add(17408), 8);
							ia3518542e5e0d597(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v498, a6, a7, a8);
							cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v3, 8);
							v503 = fla((cx.fp as u64).wrapping_add(17664), 8);
							v504 = v448;
							v507 = ceq_r(v504, splat(v133 as u32));
							v508 = and_r(v3, v507);
							v509 = bic_r(v3, v507);
							v511 = bsl_r(v509, splat(0u32 as u32), bsl_r(v508, v498, v422));
							v512 = fla((cx.fp as u64).wrapping_add(17920), 8);
							ia3518542e5e0d597(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v511, a6, a7, a8);
							cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(17920), &v3, 8);
							if v87 {
								v517 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
								v518 = cne_r(v517, splat((0i64 as i32) as u32));
								v521 = v518;
								break 'b108;
							} else {
								v521 = splat(if v87 { u32::MAX } else { 0 });
								break 'b108;
							}
						}
						'b115: {
							v522 = v521;
							v523 = and_r(v3, v522);
							v524 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
							v527 = and_r(v521, cne_r(v524, splat(4294967295u32 as u32)));
							v528 = and_r(v3, v527);
							v529 = any(&v528);
							if v529 {
								v531 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
								v532 = add_r(v531, v423);
								v533 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v534 = add_r(v532, v533);
								v535 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
								icb7c80daafe82606(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v528, a5, v534, splat(0u32 as u32), v535);
								v537 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
								v538 = add_r(v537, v423);
								v539 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v540 = add_r(v538, v539);
								v541 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
								v543 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v544 = mul_r(splat(4u32 as u32), v540);
								{ let i = words1(v544); stj_u32(v528, v541, |j| ((0u64.wrapping_add((v543 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i737bee15612d586d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v528, a5, v540, v541);
								break 'b115;
							} else {
								break 'b115;
							}
						}
						'b120: {
							v554 = cne_r(v498, splat(0u32 as u32));
							v555 = and_r(v3, v554);
							v556 = any(&v555);
							if v556 {
								'b121: {
									v559 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v561 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v562 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
									if ((v239 != 4294967295u32)) {
										v578 = bsl_w(v555, splat64(a3 as u64), v424);
										v582 = v578;
										break 'b121;
									} else {
										v580 = bsl_w(v555, splat64(0u64 as u64), v424);
										v582 = v580;
										break 'b121;
									}
								}
								v583 = add_r(splat(v239 as u32), v425);
								v584 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v585 = add_r(v583, v584);
								v586 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
								v587 = add_r(v426, v586);
								v588 = (l64(v582)[first(&v555) & 7] as u64);
								v589 = ie1aa758959255bc5(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v555, a0, v37, v559, v561, v562, v504, v588, v585, a4, v587, v133);
								v566 = v582;
								break 'b120;
							} else {
								v566 = v424;
								break 'b120;
							}
						}
						v567 = fla((cx.fp as u64).wrapping_add(16644), 8);
						v568 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v569 = add_r(v423, v568);
						v570 = fla((cx.fp as u64).wrapping_add(17156), 8);
						v571 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v572 = add_r(v425, v571);
						v573 = fla((cx.fp as u64).wrapping_add(17668), 8);
						v574 = ld_u32(((cx.fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
						v575 = add_r(v426, v574);
						v576 = any(&v3);
						if v576 {
							v591 = v418.wrapping_add(a7);
							if v576 {
								if ((v591 < v121)) {
									(v418, v419, v420, v421, v422, v423, v424, v425, v426) = (v591, v447, v478, v491, v511, v569, v566, v572, v575);
									continue 'l72;
								} else {
									v450 = v575;
									break 'b73;
								}
							} else {
								v450 = v575;
								break 'b73;
							}
						} else {
							v450 = v575;
							break 'b73;
						}
					}
				} else {
					v450 = v278;
					break 'b73;
				}
			}
			v452 = (words1(v450)[first(&v3) & 7] as u32);
			v453 = i989ed78eb4f0cb02(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a4, v452, a6, a7, a8);
			return ;
		}
	}
}

/// `wv_writer`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49e334e6cd83ace0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<1>;
	let mut v17: u32;
	let mut v24: u32;
	let mut v31: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v33: bool;
	let mut v36: bool;
	let mut v38: bool;
	let mut v41: bool;
	let mut v43: bool;
	let mut v46: bool;
	'b3: {
		v2 = k;
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v24 != 1610612737u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b6: {
				v28 = i3d3d8b3a5433508c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, a3, a4, a5);
				v29 = (v28 != 4294967295u32);
				if v29 {
					v33 = (v28 != 4294967294u32);
					v36 = v33;
					break 'b6;
				} else {
					v36 = v29;
					break 'b6;
				}
			}
			'b9: {
				if v36 {
					v38 = (v28 != 4294967293u32);
					v41 = v38;
					break 'b9;
				} else {
					v41 = v36;
					break 'b9;
				}
			}
			'b12: {
				if v41 {
					v43 = (v28 != 4294967292u32);
					v46 = v43;
					break 'b12;
				} else {
					v46 = v41;
					break 'b12;
				}
			}
			if v46 {
				v31 = v28;
				break 'b3;
			} else {
				v31 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `ukl_blocks`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a45b1a36411de31(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64) {
	let mut v0: R<1>;
	let mut v43: u64;
	v0 = k;
	v43 = (cx.fp as u64).wrapping_add(10752);
	(((v43.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v43.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v43.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v43.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a3);
	(((v43.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(a4);
	(((v43.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(a5);
	(((v43.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v43.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(a7);
	(((v43.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(a8);
	(((v43.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(a9);
	(((v43.wrapping_add(80u64) as u64)) as *mut u64).write_unaligned(a10);
	(((v43.wrapping_add(88u64) as u64)) as *mut u64).write_unaligned(a11);
	(((v43.wrapping_add(96u64) as u64)) as *mut u64).write_unaligned(a12);
	(((v43.wrapping_add(104u64) as u64)) as *mut u64).write_unaligned(a13);
	(((v43.wrapping_add(112u64) as u64)) as *mut u64).write_unaligned(a14);
	(((v43.wrapping_add(120u64) as u64)) as *mut u64).write_unaligned(a15);
	(((v43.wrapping_add(128u64) as u64)) as *mut u64).write_unaligned(a16);
	(((v43.wrapping_add(136u64) as u64)) as *mut u64).write_unaligned(a17);
	(((v43.wrapping_add(144u64) as u64)) as *mut u64).write_unaligned(a18);
	(((v43.wrapping_add(152u64) as u64)) as *mut u64).write_unaligned(a19);
	(((v43.wrapping_add(160u64) as u64)) as *mut u64).write_unaligned(a20);
	return ;
}

/// `merge_ranges_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a46d538bc5189e1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i6d351b69aa3126a6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `wv_run_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a886291cbcc98c2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: R<2>;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v16 = (((v9.wrapping_add((((v11.wrapping_add(a2) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v16);
	v19 = ifeaa35b7d8898910(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v17, splat(((a3 & 268435455u32)) as u32), splat(a4 as u32));
	return v19;
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a925d22011cb8ec(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: i64;
	let mut v15: bool;
	let mut v17: u32;
	let mut v29: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = false;
		v17 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v29 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((cx.fp as u64).wrapping_add(8704), 352);
			v22 = fla((cx.fp as u64).wrapping_add(19968), 352);
			i5304dc742d9d3726(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, a0, v17, 0u32, a1, 1u32, a2);
			v24 = fla((cx.fp as u64).wrapping_add(62464), 352);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(62464), &v1, 352);
			cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(19968), &v1, 352);
			v27 = i35e076f9a5b203fc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v21);
			(v31, v32, v33, v34, v35, v36, v37, v38) = (v1, v27, splat64(v10 as u64), splat64(v10 as u64), splat(if v15 { u32::MAX } else { 0 }), splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v39 = any(&v31);
				if v39 {
					v42 = cne_r(v32, splat(4294967295u32 as u32));
					v43 = and_r(v31, v42);
					v44 = any(&v43);
					if v44 {
						'b11: {
							v47 = idc25e138f2877ccc(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, splat64(a0 as u64), splat(v17 as u32), v32);
							v48 = fla((cx.fp as u64).wrapping_add(39168), 80);
							id00b98f4fe47b0a4(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, splat64(a0 as u64), v47);
							v50 = fla((cx.fp as u64).wrapping_add(51200), 80);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v43, 80);
							v52 = i27d9a72bd9215d68(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, v48, v32, splat(2u32 as u32));
							v53 = bsl_w(v43, v52, v33);
							v54 = idc25e138f2877ccc(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, splat64(a0 as u64), splat(v17 as u32), v32);
							id00b98f4fe47b0a4(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, splat64(a0 as u64), v54);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v43, 80);
							v57 = i27d9a72bd9215d68(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, v48, v32, splat(3u32 as u32));
							v58 = bsl_w(v43, v57, v34);
							v59 = ceq_r(a3, R([vdupq_n_u32(0); 1]));
							v60 = v59;
							v61 = and_r(v43, v60);
							v62 = any(&v61);
							if v62 {
								v65 = lt64s(a4, v53);
								v66 = eq64(a4, v53);
								v70 = bsl_r(v61, orr_r(v65, and_r(v66, lt64s(a5, v58))), v35);
								v72 = bsl_r(v61, ceq_r(v70, R([vdupq_n_u32(0); 1])), v59);
								(v75, v76) = (v72, v70);
								break 'b11;
							} else {
								(v75, v76) = (v59, v35);
								break 'b11;
							}
						}
						'b16: {
							v77 = v75;
							v78 = and_r(v43, v77);
							v79 = bic_r(v43, v78);
							v80 = any(&v79);
							if v80 {
								'b17: {
									v82 = ceq_r(v36, splat(4294967295u32 as u32));
									v83 = v82;
									v84 = bic_r(v79, v83);
									v85 = any(&v84);
									if v85 {
										v92 = lt64s(v53, v37);
										v93 = eq64(v53, v37);
										v97 = bsl_r(v84, orr_r(v92, and_r(v93, lt64s(v58, v38))), v82);
										v100 = v97;
										break 'b17;
									} else {
										v100 = v82;
										break 'b17;
									}
								}
								v101 = v100;
								v102 = and_r(v79, v101);
								v103 = bsl_r(v102, v32, v36);
								v104 = bsl_w(v102, v53, v37);
								v105 = bsl_w(v102, v58, v38);
								(v88, v89, v90) = (v103, v104, v105);
								break 'b16;
							} else {
								(v88, v89, v90) = (v36, v37, v38);
								break 'b16;
							}
						}
						if v44 {
							v107 = i35e076f9a5b203fc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v43, v21);
							(v31, v32, v33, v34, v35, v36, v37, v38) = (v43, v107, v53, v58, v76, v88, v89, v90);
							continue 'l4;
						} else {
							v29 = v88;
							break 'b3;
						}
					} else {
						v29 = v36;
						break 'b3;
					}
				} else {
					v29 = v36;
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `ch_single`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4aac92f2b5de94a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: i64;
	let mut v11: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: u32;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v40: R<1>;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<1>;
	v4 = k;
	v9 = false;
	v10 = 0i64;
	v11 = R([vdupq_n_u32(0); 1]);
	v19 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v20 = ib2fbb93c2dddf29f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v4, a0, a2, a3, true, (0i64 as i64), (0i64 as i64));
	(v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34) = (v4, v20, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat64(v10 as u64), splat64(v10 as u64), v11, splat64(v10 as u64), splat(if v9 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v35 = any(&v22);
			if v35 {
				v44 = cne_r(v23, splat(4294967295u32 as u32));
				v45 = and_r(v22, v44);
				v46 = any(&v45);
				if v46 {
					'b11: {
						v49 = i79c2d86ebe56734b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v45, a0, v23);
						v50 = bsl_w(v45, v49, v24);
						v51 = i326802579fff5c1d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v45, a0, v23);
						v52 = bsl_w(v45, v51, v25);
						v53 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v26);
						v54 = idc25e138f2877ccc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v45, splat64(a0 as u64), splat(v19 as u32), v23);
						v55 = fla((cx.fp as u64).wrapping_add(16640), 80);
						id00b98f4fe47b0a4(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v45, splat64(a0 as u64), v54);
						v57 = fla((cx.fp as u64).wrapping_add(28672), 80);
						cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(28672), &v45, 80);
						v59 = i27d9a72bd9215d68(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v45, v55, v23, splat(4u32 as u32));
						v60 = bsl_w(v45, v59, v27);
						v62 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
						v64 = bsl_w(v45, splat64(((v62 as i64)) as u64), v28);
						v66 = eq64(v60, v64);
						v67 = and_r(v45, v66);
						v68 = bic_r(v45, v67);
						v69 = bic_r(v68, v29);
						v70 = any(&v69);
						if v70 {
							v73 = idc25e138f2877ccc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v69, splat64(a0 as u64), splat(v19 as u32), v23);
							id00b98f4fe47b0a4(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v69, splat64(a0 as u64), v73);
							cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(28672), &v69, 80);
							v76 = i27d9a72bd9215d68(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v69, v55, v23, splat(5u32 as u32));
							v77 = bsl_w(v69, v76, v30);
							v78 = i3c078578dff67f6c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v69, a0, a2, a3, v50, v52);
							v79 = ide3b418ffb365699(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v69, a1, v77, v78);
							v81 = ceq_r(v79, splat(4294967295u32 as u32));
							v82 = and_r(v69, v81);
							v83 = bsl_r(v82, splat(if false { u32::MAX } else { 0 }), v31);
							v84 = orr_r(v29, v82);
							v85 = bic_r(v69, v67);
							v86 = bic_r(v85, v84);
							v87 = any(&v86);
							if v87 {
								v99 = ie215bfd56e0f0684(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v86, a0, a2, a3, v50, v52, 0u32);
								v101 = ceq_r(v99, splat(4294967295u32 as u32));
								v102 = and_r(v86, v101);
								v103 = bsl_r(v102, splat(if false { u32::MAX } else { 0 }), v83);
								v104 = orr_r(v84, v102);
								v105 = bic_r(v86, v67);
								v106 = bic_r(v105, v104);
								v107 = any(&v106);
								if v107 {
									v110 = cat_w(v99, R([vdupq_n_u32(0); 1]));
									v111 = fla((cx.fp as u64).wrapping_add(9472), 8);
									v112 = id833b6b62a909edf(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v106, a0, a2, v110, v111);
									v114 = cne_r(v112, splat(1u32 as u32));
									v115 = and_r(v106, v114);
									v116 = bsl_r(v115, splat(if false { u32::MAX } else { 0 }), v103);
									v117 = orr_r(v104, v115);
									v118 = bic_r(v106, v67);
									v119 = bic_r(v118, v117);
									v120 = v32;
									v121 = and_r(v119, v120);
									v122 = ld64n((cx.fp as u64).wrapping_add(9472) as u64);
									v125 = and_r(v32, ne64(v33, v122));
									v126 = and_r(v119, v125);
									v127 = bsl_r(v126, splat(if false { u32::MAX } else { 0 }), v116);
									v128 = orr_r(v117, v126);
									v129 = bic_r(v119, v67);
									v130 = bic_r(v129, v128);
									v131 = bsl_r(v130, splat(if true { u32::MAX } else { 0 }), v34);
									v132 = bsl_r(v130, splat(if true { u32::MAX } else { 0 }), v32);
									v133 = ld64n((cx.fp as u64).wrapping_add(9472) as u64);
									v134 = bsl_w(v130, v133, v33);
									(v90, v91, v92, v93, v94, v95) = (v128, v77, v127, v132, v134, v131);
									break 'b11;
								} else {
									(v90, v91, v92, v93, v94, v95) = (v104, v77, v103, v32, v33, v34);
									break 'b11;
								}
							} else {
								(v90, v91, v92, v93, v94, v95) = (v84, v77, v83, v32, v33, v34);
								break 'b11;
							}
						} else {
							(v90, v91, v92, v93, v94, v95) = (v29, v30, v31, v32, v33, v34);
							break 'b11;
						}
					}
					v96 = bic_r(v45, v90);
					v97 = any(&v96);
					if v97 {
						v137 = i4a925d22011cb8ec(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v96, a0, a2, a3, v53, v50, v52);
						(v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34) = (v96, v137, v50, v52, v53, v60, v64, v90, v91, v92, v93, v94, v95);
						continue 'l1;
					} else {
						(v37, v38, v39) = (v90, v95, v92);
						break 'b6;
					}
				} else {
					(v37, v38, v39) = (v29, v34, v31);
					break 'b6;
				}
			} else {
				(v37, v38, v39) = (v29, v34, v31);
				break 'b6;
			}
		}
		v40 = bic_r(v4, v37);
		return bsl_r(v40, v38, v39);
	}
}

/// `clif_f17_end_stated`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4adb39e77c89fa11(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = ibeca0f4edc06cdf2(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i769cb4afe2a100ec(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	return add_r(v5, v6);
}

/// `i128_sub`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ae932c8df07bcd9(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: i64;
	let mut v12: i64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v21: u32;
	let mut v24: i64;
	let mut v25: u64;
	'b3: {
		v0 = k;
		v7 = (((a0 as u64)) as *const u64).read_unaligned();
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v12 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v13 = v7.wrapping_sub(v8);
		v14 = (v10 as u64);
		v16 = v14.wrapping_sub(((v12 as u64)));
		if ((v7 < v8)) {
			v21 = 1u32;
			break 'b3;
		} else {
			v21 = 0u32;
			break 'b3;
		}
	}
	v24 = (v16.wrapping_sub(((v21 as u64))) as i64);
	v25 = (cx.fp as u64).wrapping_add(1536);
	(((v25.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v13);
	(((v25.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v24);
	return ;
}

/// `phase_encruns`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b3fcd3e9a26872f(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v19: i64;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v97: u64;
	let mut v98: u32;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v163: R<1>;
	'b3: {
		v1 = k;
		v19 = 0i64;
		v21 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(292u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v30 = a0.wrapping_add(240u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		if ((v21 > 1u32)) {
			v36 = v21;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	'b6: {
		v37 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(splat(v36 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v38 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(splat(v36 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v39 = fla((cx.fp as u64).wrapping_add(12288), 32);
		v40 = add_r(splat(v23 as u32), v37);
		v41 = fla((cx.fp as u64).wrapping_add(13312), 32);
		ic32420e75f6da440(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v30, v40, 0u32, 0u32);
		v43 = fla((cx.fp as u64).wrapping_add(22016), 32);
		cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(22016), &v1, 32);
		cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v1, 32);
		v46 = mul_r(splat(4u32 as u32), v37);
		v49 = add_r(splat(v25 as u32), mul_r(v46, splat(v27.wrapping_add(1u32) as u32)));
		v52 = add_r(splat(v29 as u32), mul_r(mul_r(splat(8u32 as u32), v37), splat(v27 as u32)));
		v54 = ceq_r(v38, splat(0u32 as u32));
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			v58 = (cx.fp as u64).wrapping_add(16896);
			core::ptr::copy((v30 as u64) as *const u8, (v58 as u64) as *mut u8, 104);
			v60 = (cx.fp as u64).wrapping_add(16936);
			v61 = (((v60 as u64)) as *const u32).read_unaligned();
			v62 = (cx.fp as u64).wrapping_add(16992);
			v63 = (((v62 as u64)) as *const u32).read_unaligned();
			v70 = add_r(add_r(splat(v61 as u32), mul_r(add_r(mul_r(add_r(mul_r(v40, splat(v63 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
			v73 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v55, v70), 1);
			v75 = add_r(v49, mul_r(splat(4u32 as u32), v73));
			stg_u32_o((0u64.wrapping_add((v31 as u64))) as *mut u8, v75, 1, v55, splat(v27 as u32));
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v81 = mul_r(v38, splat(128u32 as u32));
	v82 = add_r(v81, splat(128u32 as u32));
	v84 = clt_r(splat(v27 as u32), v82);
	v85 = bic_r(v1, v84);
	v86 = bsl_r(v85, v82, splat(v27 as u32));
	v88 = cge_r(v81, v86);
	v89 = and_r(v1, v88);
	v90 = bic_r(v1, v89);
	v91 = any(&v90);
	if v91 {
		'b11: {
			v93 = (cx.fp as u64).wrapping_add(16896);
			core::ptr::copy((v30 as u64) as *const u8, (v93 as u64) as *mut u8, 104);
			v95 = (cx.fp as u64).wrapping_add(16932);
			v96 = (((v95 as u64)) as *const u32).read_unaligned();
			v97 = (cx.fp as u64).wrapping_add(16984);
			v98 = (((v97 as u64)) as *const u32).read_unaligned();
			v105 = add_r(add_r(splat(v96 as u32), mul_r(add_r(mul_r(add_r(mul_r(v40, splat(v98 as u32)), v38), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32));
			v108 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v90, v105), 1);
			v110 = cgt_r(v81, splat(0u32 as u32));
			v111 = and_r(v90, v110);
			v112 = bic_r(v90, v110);
			v113 = any(&v111);
			if v113 {
				v117 = i4dcd6453195bd6a8(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v111, splat64(a0 as u64), v39, sub_r(v81, splat(1u32 as u32)));
				v120 = v117;
				break 'b11;
			} else {
				v120 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v121 = bsl_w(v112, splat64((0i64 as i64) as u64), v120);
		(v123, v124, v125, v126) = (v90, v81, v121, v108);
		'l12: loop {
			v127 = any(&v123);
			if v127 {
				v130 = clt_r(v124, v86);
				v131 = and_r(v123, v130);
				v132 = any(&v131);
				if v132 {
					'b19: {
						v135 = i859ec0085632fc99(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v131, a0, v39, v124);
						v136 = ceq_r(v124, splat(0u32 as u32));
						v139 = orr_r(v136, ne64(v135, v125));
						v140 = and_r(v131, v139);
						v141 = any(&v140);
						if v141 {
							v145 = add_r(v49, mul_r(splat(4u32 as u32), v126));
							{ let i = words1(v145); stj_u32(v140, v124, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v150 = add_r(v52, mul_r(splat(8u32 as u32), v126));
							{ let i = words1(v150); stj_u64(v140, v135, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v155 = bsl_r(v140, add_r(v126, splat(1u32 as u32)), v126);
							v158 = v155;
							break 'b19;
						} else {
							v158 = v126;
							break 'b19;
						}
					}
					v159 = bsl_w(v131, v135, v125);
					v160 = bic_r(v131, v89);
					v161 = any(&v160);
					if v161 {
						v163 = add_r(v124, splat(1u32 as u32));
						(v123, v124, v125, v126) = (v160, v163, v159, v158);
						continue 'l12;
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

