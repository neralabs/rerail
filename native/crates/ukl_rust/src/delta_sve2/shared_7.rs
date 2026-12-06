//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `sw_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i144163cf7ba8b1da(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v7: R<2>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<4>;
	let mut v63: u64;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v90: R<2>;
	let mut v97: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v163: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v173: R<2>;
	let mut v174: R<4>;
	'b3: {
		v7 = k;
		v51 = fla((fp as u64).wrapping_add(17664), 216);
		v52 = (l64(a1)[first(&v7) & 7] as u64);
		v54 = eq64(a1, splat64(v52 as u64));
		v55 = bic_r(v7, v54);
		v56 = any(&v55);
		if v56 {
			i9a10bee460ee146e(cx, fp.wrapping_add(29696), v7, a1);
			v59 = fla((fp as u64).wrapping_add(45568), 216);
			cpyb((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(45568), &v7, 216);
			break 'b3;
		} else {
			ibe55576298da7a80(cx, fp.wrapping_add(29696), v7, v52);
			v63 = (fp as u64).wrapping_add(45568);
			cpy(at((fp as u64).wrapping_add(17664), iota(0), 216), [(v63 as u64); 8], &v7, 216);
			break 'b3;
		}
	}
	v67 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(0u64)) as *const u8, iota(0), 216);
	v69 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(8u64)) as *const u8, iota(0), 216);
	v71 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(12u64)) as *const u8, iota(0), 216);
	v73 = lda_u32(add64(a1, splat64(212u64 as u64)), v7);
	v75 = mul_r(add_r(v67, v69), a2);
	v76 = (!63u32);
	v78 = ((383u32 & v76)).wrapping_add(4194304u32);
	v81 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v73, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v85 = and_r(add_r(add_r(splat(v78 as u32), mul_r(splat(8u32 as u32), v73)), splat(63u32 as u32)), splat(v76 as u32));
	v90 = and_r(add_r(add_r(v85, mul_r(splat(8u32 as u32), add_r(v81, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v76 as u32));
	v97 = and_r(add_r(add_r(v90, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(R(core::array::from_fn(|r| vshlq_u32(v73.0[r], vdupq_n_s32(-10)))), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v76 as u32));
	v101 = and_r(add_r(add_r(v97, mul_r(splat(8u32 as u32), v75)), splat(63u32 as u32)), splat(v76 as u32));
	v102 = mul_r(splat(4u32 as u32), v75);
	v105 = and_r(add_r(add_r(v101, v102), splat(63u32 as u32)), splat(v76 as u32));
	v108 = and_r(add_r(add_r(v105, v102), splat(63u32 as u32)), splat(v76 as u32));
	v109 = add64(a1, splat64(184u64 as u64));
	v110 = lda_u64(v109, v7);
	v112 = lda_u32_o(add64(v110, splat64(0u64 as u64)), v7);
	v113 = lda_u64(v109, v7);
	v115 = lda_u32_o(add64(v113, splat64(12u64 as u64)), v7);
	v116 = add_r(a2, splat(128u32 as u32));
	v118 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v116, splat(1u32 as u32)).0[r], vdupq_n_s32(-7))));
	v119 = R(core::array::from_fn(|r| vshlq_u32(v116.0[r], vdupq_n_s32(-7))));
	v121 = ceq_r(v115, splat(2u32 as u32));
	v122 = bic_r(v7, v121);
	v126 = bsl_r(v122, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
	v128 = ceq_r(v115, splat(0u32 as u32));
	v129 = bic_r(v7, v128);
	v132 = bsl_r(v129, add_r(v112, mul_r(splat(2u32 as u32), v69)), splat(0u32 as u32));
	v134 = mul_r(mul_r(splat(2u32 as u32), v112), v126);
	v135 = mul_r(splat(4u32 as u32), v112);
	v138 = bsl_r(v122, add_r(v135, mul_r(splat(6u32 as u32), v71)), v134);
	v143 = and_r(add_r(add_r(v108, mul_r(mul_r(splat(384u32 as u32), v132), v118)), splat(63u32 as u32)), splat(v76 as u32));
	v148 = and_r(add_r(add_r(v143, mul_r(mul_r(splat(768u32 as u32), v132), v126)), splat(63u32 as u32)), splat(v76 as u32));
	v153 = and_r(add_r(add_r(v148, mul_r(mul_r(splat(128u32 as u32), v71), v119)), splat(63u32 as u32)), splat(v76 as u32));
	v157 = and_r(add_r(add_r(v153, mul_r(splat(256u32 as u32), v71)), splat(63u32 as u32)), splat(v76 as u32));
	v158 = mul_r(splat(4u32 as u32), v69);
	v163 = and_r(add_r(add_r(v157, mul_r(v158, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v76 as u32));
	v168 = and_r(add_r(add_r(v163, mul_r(mul_r(splat(8u32 as u32), v69), a2)), splat(63u32 as u32)), splat(v76 as u32));
	v169 = add_r(v168, splat(64u32 as u32));
	v173 = and_r(add_r(add_r(v169, mul_r(splat(32u32 as u32), v138)), splat(63u32 as u32)), splat(v76 as u32));
	v174 = fla((fp as u64).wrapping_add(26112), 104);
	stj_u64(v7, a0, |j| (((fp as u64).wrapping_add(26112).wrapping_add(0u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v78 as u32), |j| (((fp as u64).wrapping_add(26112).wrapping_add(8u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v85, |j| (((fp as u64).wrapping_add(26112).wrapping_add(12u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v90, |j| (((fp as u64).wrapping_add(26112).wrapping_add(16u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v97, |j| (((fp as u64).wrapping_add(26112).wrapping_add(20u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v101, |j| (((fp as u64).wrapping_add(26112).wrapping_add(24u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v105, |j| (((fp as u64).wrapping_add(26112).wrapping_add(28u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v173, |j| (((fp as u64).wrapping_add(26112).wrapping_add(32u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v108, |j| (((fp as u64).wrapping_add(26112).wrapping_add(36u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v143, |j| (((fp as u64).wrapping_add(26112).wrapping_add(40u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v148, |j| (((fp as u64).wrapping_add(26112).wrapping_add(44u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v153, |j| (((fp as u64).wrapping_add(26112).wrapping_add(48u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v157, |j| (((fp as u64).wrapping_add(26112).wrapping_add(52u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v163, |j| (((fp as u64).wrapping_add(26112).wrapping_add(56u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v168, |j| (((fp as u64).wrapping_add(26112).wrapping_add(60u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, a2, |j| (((fp as u64).wrapping_add(26112).wrapping_add(64u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v112, |j| (((fp as u64).wrapping_add(26112).wrapping_add(68u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v115, |j| (((fp as u64).wrapping_add(26112).wrapping_add(72u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v71, |j| (((fp as u64).wrapping_add(26112).wrapping_add(76u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v69, |j| (((fp as u64).wrapping_add(26112).wrapping_add(80u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v67, |j| (((fp as u64).wrapping_add(26112).wrapping_add(84u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v118, |j| (((fp as u64).wrapping_add(26112).wrapping_add(88u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v119, |j| (((fp as u64).wrapping_add(26112).wrapping_add(92u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v126, |j| (((fp as u64).wrapping_add(26112).wrapping_add(96u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v132, |j| (((fp as u64).wrapping_add(26112).wrapping_add(100u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	return ;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1486210fcfd32400(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v26: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v30: u32;
	'b4: {
		v1 = k;
		v10 = i6095ad22454fe153(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3);
		v12 = (v10.wrapping_shr(32u64 as u32) as u32);
		v13 = (v10 as u32);
		v14 = i9c5f41e028bc8e44(cx, fp.wrapping_add(3072), v1, a0, v12, 0u32, 4u32);
		v15 = (v14 as u32);
		if ((1u32 <= v13)) {
			(v18, v19) = (1u32, v15);
			'l3: loop {
				v22 = idf4bcfb4962d0926(cx, fp.wrapping_add(3072), v1, a0, a1, a2, v12, v18, 1u32, 2u32, a3.wrapping_sub(v13).wrapping_add(v18));
				v23 = v19.wrapping_add(v22);
				v24 = any(&v1);
				if v24 {
					v30 = v18.wrapping_add(1u32);
					if v24 {
						if ((v30 <= v13)) {
							(v18, v19) = (v30, v23);
							continue 'l3;
						} else {
							v26 = v23;
							break 'b4;
						}
					} else {
						v26 = v23;
						break 'b4;
					}
				} else {
					v26 = v23;
					break 'b4;
				}
			}
		} else {
			v26 = v15;
			break 'b4;
		}
	}
	return v26;
}

/// `wv_xval`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i14c48741e62d6031(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v8: i64;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v41: bool;
	let mut v43: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v52: R<2>;
	let mut v57: R<4>;
	'b5: {
		v1 = k;
		v8 = 0i64;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v17 = add64(a0, splat64(176u64 as u64));
				v18 = lda_u64(v17, v1);
				v21 = lda_u32_o(add64(v18, cat_w(a2, R([vdupq_n_u32(0); 2]))), v1);
				v23 = ceq_r(v21, splat(2u32 as u32));
				v24 = and_r(v1, v23);
				v25 = bic_r(v1, v23);
				v26 = any(&v24);
				if v26 {
					v32 = lda_u64(v17, v24);
					v36 = lda_u32_o(add64(v32, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v24);
					v37 = i2a96c1ae35484741(cx, fp.wrapping_add(10240), v24, a0, a1, v36);
					v40 = v37;
					break 'b6;
				} else {
					v40 = splat64(v8 as u64);
					break 'b6;
				}
			}
			v41 = any(&v25);
			if v41 {
				v43 = lda_u64(v17, v25);
				v47 = lda_u32_o(add64(v43, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v25);
				v48 = cat_w(v47, R([vdupq_n_u32(0); 2]));
				v52 = lda_u32_o(add64(v43, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v25);
				v57 = bsl_w(v25, orr_r(v48, shl64(cat_w(v52, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v40);
				v30 = v57;
				break 'b5;
			} else {
				v30 = v40;
				break 'b5;
			}
		} else {
			v28 = ib5c7515207c1cb21(cx, fp.wrapping_add(0), v1, v11, a1, a2);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `k0_doc`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i14e60b59df05d639(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) {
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
	let mut v58: R<4>;
	let mut v62: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	v1 = k;
	v15 = 8u32.wrapping_mul(a3);
	v21 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v23 = if4d177b29973b08b(cx, fp.wrapping_add(17920), v1, a0, ((v21 as u32)));
	v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v35 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = if4d177b29973b08b(cx, fp.wrapping_add(17920), v1, a0, ((v35 as u32)));
	v43 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v55 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = if4d177b29973b08b(cx, fp.wrapping_add(17920), v1, a0, ((v55 as u32)));
	v58 = fla((fp as u64).wrapping_add(19712), 176);
	stj_u64(v1, splat64(v23.wrapping_add(((v29 as u64))) as u64), |j| (((fp as u64).wrapping_add(19712)).wrapping_add(j as u64 * 176)) as *mut u8);
	v62 = fla((fp as u64).wrapping_add(19720), 176);
	stj_u64(v1, splat64(v37.wrapping_add(((v43 as u64))) as u64), |j| (((fp as u64).wrapping_add(19720)).wrapping_add(j as u64 * 176)) as *mut u8);
	v66 = fla((fp as u64).wrapping_add(19728), 176);
	stj_u64(v1, splat64(v57 as u64), |j| (((fp as u64).wrapping_add(19728)).wrapping_add(j as u64 * 176)) as *mut u8);
	v68 = fla((fp as u64).wrapping_add(19736), 176);
	stj_u64(v1, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(19736)).wrapping_add(j as u64 * 176)) as *mut u8);
	v70 = fla((fp as u64).wrapping_add(19744), 176);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19744)).wrapping_add(j as u64 * 176)) as *mut u8);
	v72 = ld_u64(((fp as u64).wrapping_add(19720)) as *const u8, iota(0), 176);
	i706f769600b98a71(cx, fp.wrapping_add(31232), v1, v72, splat64(v49 as u64), add64(v58, splat64(40u64 as u64)));
	v75 = fla((fp as u64).wrapping_add(25600), 4);
	v77 = fla((fp as u64).wrapping_add(6400), 4);
	v79 = fla((fp as u64).wrapping_add(12288), 176);
	cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(19712), &v1, 176);
	return ;
}

/// `wave_semi_scan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i151dc1fd8a7bcac1(cx: Cx) {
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
	i531bd8ed68d76048(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `text_utf8`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1527e60331c47cb0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: R<4>) -> R<2> {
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
		v22 = (l64(a1)[first(&v6) & 7] as u64);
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
			v33 = i6ba19ce53bffab13(cx, fp.wrapping_add(0), v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `px_insert`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1547656c7d1c0432(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) {
	let mut v0: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v56: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v78: R<2>;
	let mut v87: u32;
	v0 = k;
	v15 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = lda_u32_o(add64(a0, cat_w(v15, R([vdupq_n_u32(0); 2]))), v0);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v30 = add_r(v15, splat(4u32 as u32));
					v31 = 5u32.wrapping_mul(v21);
					v37 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 2]))), v26);
					v39 = cne_r(v37, a2);
					v40 = and_r(v26, v39);
					v41 = bic_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						v56 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						v62 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						v63 = i2d6188daccccf46b(cx, fp.wrapping_add(3584), v41, a3, a4, a2, v50);
						v70 = add64(a0, cat_w(add_r(v62, mul_r(splat(4u32 as u32), and_r(and_r(v63, sub_r(v56, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 2])));
						v72 = { let a = l64(v70); let xs = words2(add_r(a4, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v41); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						v78 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(4u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						sta_u32(add64(a0, cat_w(add_r(v78, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v41, v72);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				if v27 {
					v87 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v87);
					continue 'l1;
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

/// `replace_rows_header`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i155805c097243caa(cx: Cx) {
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
	i797ca5f3d77d1f86(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_place_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15723b5b80bb6c4f(cx: Cx) {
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
	ib5073af900403b6b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `house_header_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15893247321dc46c(cx: Cx) {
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
	ib7496d9e3e00fc15(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `sk_labels_begin`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15a2b60fb5b96d1d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) {
	let mut v5: R<2>;
	let mut v22: u32;
	let mut v23: u64;
	let mut v26: u64;
	let mut v31: bool;
	let mut v44: u32;
	let mut v33: u64;
	let mut v34: u64;
	v5 = k;
	(((a0.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(128u64);
	v22 = 0u32;
	'l1: loop {
		'b6: {
			v23 = a0.wrapping_add(18768u64);
			v26 = v23.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
			(((v26.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
			(((v26.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v31 = any(&v5);
			if v31 {
				v44 = v22.wrapping_add(1u32);
				if v31 {
					if ((v44 < 128u32)) {
						v22 = v44;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v33 = a0.wrapping_add(56u64);
		v34 = a0.wrapping_add(64u64);
		(((a0.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v34 as u64)) as *mut u64).write_unaligned(0u64);
		(((v33 as u64)) as *mut u64).write_unaligned(0u64);
		(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(2u64);
		(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
		return ;
	}
}

/// `wv_step`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15af50fa3127a620(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: R<2>;
	let mut v55: R<2>;
	let mut v58: u32;
	'b4: {
		v2 = k;
		v11 = (l64(a0)[first(&v2) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32_o(add64(a0, splat64(488u64 as u64)), v2);
			v23 = lda_u32_o(add64(a0, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
			v27 = lda_u32_o(add64(a0, cat_w(add_r(v23, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v28 = add_r(v23, splat(48u32 as u32));
			(v34, v35, v36) = (v2, 0u32, v28);
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = clt_r(splat(v35 as u32), a2);
					v42 = and_r(v39, clt_r(splat(v35 as u32), v27));
					v43 = and_r(v34, v42);
					v44 = any(&v43);
					if v44 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v43);
						v55 = bsl_r(v43, add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v50)))), v36);
						if v44 {
							v58 = v35.wrapping_add(1u32);
							(v34, v35, v36) = (v43, v58, v55);
							continue 'l3;
						} else {
							v32 = v55;
							break 'b4;
						}
					} else {
						v32 = v36;
						break 'b4;
					}
				} else {
					v32 = v36;
					break 'b4;
				}
			}
		} else {
			v30 = ic0353306f49f35dc(cx, fp.wrapping_add(0), v2, v11, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `ungiven_one`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15bda01d35b82e40(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u64, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v27: u32;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v42: u64;
	let mut v48: i32;
	let mut v49: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v86: R<2>;
	let mut v73: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v94: u64;
	let mut v95: R<2>;
	let mut v99: R<4>;
	let mut v100: i32;
	let mut v89: R<4>;
	let mut v109: u32;
	'b5: {
		v4 = k;
		v17 = ieed21bffaafeae59(cx, fp.wrapping_add(8192), v4, a0, a1, a2);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 2]));
		v20 = and_r(v4, v19);
		v21 = bic_r(v4, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v25 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v27 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v25 < v27)) {
					v35 = v25;
					break 'b6;
				} else {
					v35 = v27;
					break 'b6;
				}
			}
			'b11: {
				if v22 {
					if ((0u32 < v35)) {
						(v37, v38, v39, v40) = (v21, 0u32, splat(0u32 as u32), v20);
						'l12: loop {
							'b19: {
								v42 = (((base_on(&v37, (a3.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
								v48 = (((base_on(&v37, (a3.wrapping_add(((v42.wrapping_add(((4u32.wrapping_mul(v38) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
								v49 = (v48 > (0i64 as i32));
								if v49 {
									v61 = ic9509bc321322bd3(cx, fp.wrapping_add(8192), v37, a0, a1, a2, a3, v38, a4);
									v62 = bsl_r(v37, v61, splat(if v49 { u32::MAX } else { 0 }));
									v65 = v62;
									break 'b19;
								} else {
									v65 = splat(if v49 { u32::MAX } else { 0 });
									break 'b19;
								}
							}
							v66 = v65;
							v67 = and_r(v37, v66);
							v68 = bsl_r(v67, splat(0u32 as u32), v39);
							v69 = orr_r(v40, v67);
							v70 = bic_r(v37, v69);
							v71 = any(&v70);
							if v71 {
								v73 = v38.wrapping_add(1u32);
								if v71 {
									if ((v73 < v35)) {
										(v37, v38, v39, v40) = (v70, v73, v68, v69);
										continue 'l12;
									} else {
										(v51, v52) = (v69, v68);
										break 'b11;
									}
								} else {
									(v51, v52) = (v69, v68);
									break 'b11;
								}
							} else {
								(v51, v52) = (v69, v68);
								break 'b11;
							}
						}
					} else {
						(v51, v52) = (v20, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v51, v52) = (v20, splat(0u32 as u32));
					break 'b11;
				}
			}
			v53 = bic_r(v21, v51);
			v54 = any(&v53);
			if v54 {
				'b22: {
					if ((a5 != 0u64)) {
						'b27: {
							if v54 {
								if ((0u32 < a4)) {
									v88 = 0u32;
									'l30: loop {
										v89 = i544d88d7863fb3a1(cx, fp.wrapping_add(8192), v53, a0, a1, a2, v88);
										i4dc1b9be3c775291(cx, fp.wrapping_add(8192), v53, a5, a6, v88, v89);
										if v54 {
											v109 = v88.wrapping_add(1u32);
											if v54 {
												if ((v109 < a4)) {
													v88 = v109;
													continue 'l30;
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
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v92 = ((-1i64 as i32) as u32);
						v94 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
						v95 = mul_r(splat(4u32 as u32), a6);
						v99 = add64(splat64(a5 as u64), add64(splat64(v94 as u64), cat_w(v95, R([vdupq_n_u32(0); 2]))));
						v100 = (v92 as i32);
						stg_u32_o((0u64.wrapping_add((v94 as u64)).wrapping_add((a5 as u64))) as *mut u8, v95, 1, v53, splat(v100 as u32));
						ie964ef721aae7cea(cx, fp.wrapping_add(9728), v53, a5, a6, v100);
						break 'b22;
					} else {
						break 'b22;
					}
				}
				v86 = bsl_r(v53, splat(1u32 as u32), v52);
				v31 = v86;
				break 'b5;
			} else {
				v31 = v52;
				break 'b5;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v31;
}

/// `ic_data`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15cd18e2f38668d2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u64 {
	let mut v3: R<2>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((48u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(48u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `wv_xfits`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15e989632b12110b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: u32) -> R<2> {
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
							v60 = i1c80499505cf64e4(cx, fp.wrapping_add(11264), v55, a0, v23, a3, a4, a5, v26);
							v61 = add_r(v49, splat(4u32 as u32));
							v64 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v55, v61), 1);
							v67 = i4f3a6c8cd539d078(cx, fp.wrapping_add(11264), v55, a0, v23, a3, a4, a5, and_r(R(core::array::from_fn(|r| vshlq_u32(v64.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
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
								v79 = idded296bebfcee05(cx, fp.wrapping_add(11264), v56, a0, a1, a2, v26);
								v80 = v79;
								v81 = and_r(v56, v80);
								v82 = any(&v81);
								if v82 {
									v90 = i1c80499505cf64e4(cx, fp.wrapping_add(11264), v81, a0, v23, a3, a4, a5, v26);
									v91 = i736205696474e19b(cx, fp.wrapping_add(11264), v81, a0, a1, a2, v26);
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

/// `text_same`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1697099a3018c45e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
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
	v32 = fla((fp as u64).wrapping_add(2816), 4);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(9728), &v1, 40);
	v35 = fla((fp as u64).wrapping_add(4096), 40);
	cpy(at((fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v38 = lda_u32_o(add64(a1, splat64(8u64 as u64)), v1);
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v1, 24);
	stj_u32(v1, v38, |j| (((fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v44 = fla((fp as u64).wrapping_add(5376), 4);
	cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(9728), &v1, 40);
	(v48, v49, v50) = (v1, splat(if v14 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v51 = i7bf788c72f2f2630(cx, fp.wrapping_add(7680), v48, v15);
		v52 = i7bf788c72f2f2630(cx, fp.wrapping_add(7680), v48, v35);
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

/// `runs_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i16ac204cdd657e7e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<2>;
	let mut v26: R<4>;
	let mut v36: R<4>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ldg_u64_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ldg_u32_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `po_arity`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i16b080619e39f1cf(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	v0 = k;
	v9 = add64(a1, splat64(24u64 as u64));
	v10 = lda_u64(v9, v0);
	v11 = add64(a1, splat64(32u64 as u64));
	v12 = lda_u64(v11, v0);
	v13 = ia27d1b28e01b48fb(cx, fp.wrapping_add(10240), v0, a0, v10, v12, a2);
	v14 = lda_u64(v9, v0);
	v15 = lda_u64(v11, v0);
	v16 = add64(a0, splat64(180u64 as u64));
	v17 = lda_u32(v16, v0);
	v18 = if4d246773a9775bb(cx, fp.wrapping_add(17920), v0, a0, v17, v13, splat(2u32 as u32));
	v19 = lda_u32(v16, v0);
	v20 = if4d246773a9775bb(cx, fp.wrapping_add(17920), v0, a0, v19, v13, splat(3u32 as u32));
	v21 = if688c3b710947596(cx, fp.wrapping_add(10240), v0, a0, v14, v15, v18, v20);
	return v21;
}

/// `wv_pcol`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i16c403acd266ef29(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v84: u32;
	'b4: {
		v0 = k;
		v14 = add64(a0, splat64(260u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = ceq_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			(v26, v27, v28, v29) = (v19, 0u32, splat(4294967295u32 as u32), v18);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v37 = add64(a0, splat64(176u64 as u64));
						v38 = lda_u64(v37, v26);
						v39 = lda_u32(v14, v26);
						v43 = lda_u32(add64(v38, cat_w(add_r(v39, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v26);
						v45 = clt_r(splat(v27 as u32), v43);
						v46 = and_r(v26, v45);
						v47 = any(&v46);
						if v47 {
							v50 = lda_u32(v14, v46);
							v54 = add_r(v50, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))) as u32));
							v55 = lda_u64(v37, v46);
							v59 = lda_u32(add64(v55, cat_w(add_r(v54, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
							v60 = lda_u64(v37, v46);
							v63 = lda_u32(add64(v60, cat_w(v54, R([vdupq_n_u32(0); 2]))), v46);
							v64 = ceq_r(v63, splat(2u32 as u32));
							v65 = v64;
							v66 = and_r(v46, v65);
							v67 = and_r(v59, splat(255u32 as u32));
							v69 = lda_u32(add64(a0, splat64(276u64 as u64)), v66);
							v71 = and_r(v64, ceq_r(v67, v69));
							v76 = and_r(v71, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v59.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(a2 as u32)));
							v77 = and_r(v46, v76);
							v78 = bsl_r(v77, splat(v27 as u32), v28);
							v79 = orr_r(v29, v77);
							v80 = bic_r(v46, v79);
							v81 = any(&v80);
							if v81 {
								v84 = v27.wrapping_add(1u32);
								(v26, v27, v28, v29) = (v80, v84, v78, v79);
								continue 'l3;
							} else {
								(v32, v33) = (v79, v78);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v19, v32);
				v35 = bsl_r(v34, splat(4294967295u32 as u32), v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v24 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v24;
}

/// `consolidate_seal_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i16cd28ef79598050(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v9: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v144: u64;
	let mut v146: u64;
	let mut v148: R<2>;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u32;
	let mut v163: u32;
	let mut v164: u64;
	let mut v167: u64;
	let mut v169: u32;
	let mut v173: u64;
	let mut v175: u64;
	let mut v181: u64;
	let mut v183: u32;
	let mut v187: u32;
	v9 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(38912), v9);
	v59 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v59 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = ia215259217eebe44(cx, fp.wrapping_add(38912), v9, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i6506bd37c82c5674(cx, fp.wrapping_add(38912), v9, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = v81.wrapping_add(360u64);
			v83 = (((v82 as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v9, v103);
			v105 = bic_r(v9, v104);
			v106 = any(&v105);
			if v106 {
				v109 = cne_r(v96, splat(0u32 as u32));
				v110 = and_r(v105, v109);
				v111 = orr_r(v104, v110);
				v112 = bic_r(v105, v111);
				v113 = any(&v112);
				if v113 {
					'b14: {
						v116 = (fp as u64).wrapping_add(19968);
						v117 = (fp as u64).wrapping_add(26880);
						iad9e486a0ca9127d(cx, fp.wrapping_add(38912), v112, v56, v70, v73, true);
						v119 = (fp as u64).wrapping_add(58880);
						core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 216);
						core::ptr::copy((v119 as u64) as *const u8, (v116 as u64) as *mut u8, 216);
						v123 = (((v117.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
						v125 = (((v117.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
						v126 = (fp as u64).wrapping_add(33792);
						v127 = v70.wrapping_add(4u64);
						v128 = (((v127 as u64)) as *const u32).read_unaligned();
						v129 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v112, v56, v128);
						v130 = (fp as u64).wrapping_add(35840);
						ieb18acef1b9e67bd(cx, fp.wrapping_add(38912), v112, v129, v125);
						v132 = (fp as u64).wrapping_add(41984);
						core::ptr::copy((v132 as u64) as *const u8, (v130 as u64) as *mut u8, 64);
						core::ptr::copy((v132 as u64) as *const u8, (v126 as u64) as *mut u8, 64);
						v136 = (((v130.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
						v137 = (((v127 as u64)) as *const u32).read_unaligned();
						v138 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v112, v56, v137);
						v140 = (((v123.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
						if ((v140 != 0u32)) {
							v144 = (fp as u64).wrapping_add(38912);
							core::ptr::copy((v126 as u64) as *const u8, (v144 as u64) as *mut u8, 64);
							v146 = (((v144 as u64)) as *const u64).read_unaligned();
							{ let a = [(v146.wrapping_add(8u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v112); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
							break 'b14;
						} else {
							break 'b14;
						}
					}
					'b17: {
						v151 = (fp as u64).wrapping_add(38912);
						core::ptr::copy((v126 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
						v153 = (((v151 as u64)) as *const u64).read_unaligned();
						v155 = (((v153.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v155 != 0u32)))) {
							i1ef3a793db30804e(cx, fp.wrapping_add(38912), v112, v116, v138);
							break 'b17;
						} else {
							break 'b17;
						}
					}
					'b20: {
						v163 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v164 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v112, v56, v163);
						i21172accf3233578(cx, fp.wrapping_add(38912), v112, v116, v126, v138, v164);
						core::ptr::copy((v126 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
						v167 = (((v151 as u64)) as *const u64).read_unaligned();
						v169 = (((v167.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v169 != 0u32)))) {
							v173 = v81.wrapping_add(372u64);
							v175 = (((v138.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
							(((v173 as u64)) as *mut u32).write_unaligned(((v175 as u32)));
							break 'b20;
						} else {
							break 'b20;
						}
					}
					core::ptr::copy((v126 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
					v181 = (((v151 as u64)) as *const u64).read_unaligned();
					v183 = (((v181.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((v183 != 0u32)) {
						v187 = (((v136.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						(((v82 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v187)));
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

/// `probe_open_below`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1720482586d79ca1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) -> bool {
	let mut v10: R<2>;
	let mut v16: R<2>;
	let mut v37: bool;
	let mut v39: u32;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v50: u32;
	let mut v58: bool;
	let mut v55: u32;
	let mut v56: bool;
	let mut v67: bool;
	let mut v70: bool;
	let mut v73: u8;
	let mut v74: u32;
	let mut v76: u64;
	let mut v80: bool;
	let mut v83: bool;
	let mut v60: u32;
	let mut v64: u32;
	let mut v61: u32;
	let mut v62: bool;
	let mut v87: bool;
	let mut v90: bool;
	let mut v93: bool;
	let mut v118: u8;
	let mut v119: u32;
	let mut v120: u32;
	let mut v214: u32;
	let mut v212: u32;
	let mut v97: u8;
	let mut v98: u32;
	let mut v100: u64;
	let mut v106: bool;
	let mut v109: bool;
	let mut v128: u32;
	let mut v129: u32;
	let mut v135: u32;
	let mut v131: u32;
	let mut v132: i32;
	let mut v217: u32;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v140: u32;
	let mut v143: u32;
	let mut v144: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v159: u32;
	let mut v220: u64;
	let mut v222: u32;
	let mut v223: bool;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v145: bool;
	let mut v155: u32;
	let mut v156: i32;
	let mut v233: u32;
	let mut v234: bool;
	let mut v237: bool;
	let mut v164: u32;
	let mut v167: u32;
	let mut v168: u32;
	let mut v176: u32;
	let mut v177: u32;
	let mut v186: u32;
	let mut v169: bool;
	let mut v179: u32;
	let mut v180: u32;
	let mut v181: i64;
	let mut v183: i64;
	let mut v239: u64;
	let mut v243: u16;
	let mut v244: u32;
	let mut v245: u32;
	let mut v246: bool;
	let mut v249: bool;
	let mut v198: u32;
	let mut v201: u32;
	let mut v202: u32;
	let mut v203: bool;
	let mut v275: bool;
	let mut v251: u32;
	let mut v269: bool;
	let mut v252: u64;
	let mut v256: u16;
	let mut v257: u32;
	let mut v259: u64;
	let mut v265: bool;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v270: R<2>;
	let mut v279: u32;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v293: bool;
	let mut v282: bool;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v285: bool;
	let mut v288: bool;
	let mut v379: u32;
	let mut v307: i64;
	let mut v311: u32;
	let mut v312: u64;
	let mut v313: u32;
	let mut v316: i64;
	let mut v319: i32;
	let mut v327: u64;
	let mut v331: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v337: u32;
	let mut v358: u32;
	let mut v339: u32;
	let mut v340: u32;
	let mut v360: bool;
	let mut v361: R<2>;
	let mut v342: u32;
	let mut v344: u64;
	let mut v346: u32;
	let mut v351: u32;
	let mut v352: u32;
	let mut v353: i64;
	let mut v355: i64;
	let mut v368: u32;
	let mut v371: u32;
	let mut v372: u32;
	'b3: {
		v10 = k;
		v16 = R([vdupq_n_u32(0); 2]);
		v37 = false;
		v39 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v43 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v45 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v47 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v48 = (((a1 as u64)) as *const u64).read_unaligned();
		v49 = a0.wrapping_add(352u64);
		v50 = (((v49 as u64)) as *const u32).read_unaligned();
		if ((v50 == 4294967295u32)) {
			v58 = false;
			break 'b3;
		} else {
			'b6: {
				v55 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
				v56 = (0u32 < v55);
				if v56 {
					v67 = (0u32 < v39);
					v70 = v67;
					break 'b6;
				} else {
					v70 = v56;
					break 'b6;
				}
			}
			'b9: {
				if v70 {
					v73 = (((v41.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
					v74 = (v73 as u32);
					v76 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v80 = (v74 == ((((v76.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
					v83 = v80;
					break 'b9;
				} else {
					v83 = v70;
					break 'b9;
				}
			}
			'b13: {
				if v83 {
					v60 = 0u32;
					'l12: loop {
						v61 = v60.wrapping_add(1u32);
						v62 = any(&v10);
						if v62 {
							'b23: {
								v87 = (v61 < v55);
								if v87 {
									v90 = (v61 < v39);
									v93 = v90;
									break 'b23;
								} else {
									v93 = v87;
									break 'b23;
								}
							}
							'b33: {
								if v93 {
									v97 = (((v41.wrapping_add(((v61 as u64))) as u64)) as *const u8).read_unaligned();
									v98 = (v97 as u32);
									v100 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v106 = (v98 == ((((v100.wrapping_shr(((4u32.wrapping_mul(v61) as u64)) as u32) as u32)) & 15u32)));
									v109 = v106;
									break 'b33;
								} else {
									v109 = v93;
									break 'b33;
								}
							}
							if v109 {
								v60 = v61;
								continue 'l12;
							} else {
								v64 = v61;
								break 'b13;
							}
						} else {
							v64 = v61;
							break 'b13;
						}
					}
				} else {
					v64 = 0u32;
					break 'b13;
				}
			}
			'b22: {
				if ((v64 == v55)) {
					if ((v55 < v39)) {
						v118 = (((v41.wrapping_add(((v55 as u64))) as u64)) as *const u8).read_unaligned();
						v119 = (v118 as u32);
						v120 = (((v49 as u64)) as *const u32).read_unaligned();
						if ((v119 == v120)) {
							'b35: {
								if ((v43 < v45)) {
									(v128, v129) = (v43, v45);
									'l34: loop {
										'b46: {
											v131 = v128.wrapping_add(v129).checked_div(2u32).unwrap_or(0);
											v132 = i6bcecfb04f07675d(cx, fp.wrapping_add(5632), v10, a0, a1, v131, v55);
											if ((v132 < (0i64 as i32))) {
												v140 = v131.wrapping_add(1u32);
												(v143, v144) = (v140, v129);
												break 'b46;
											} else {
												(v143, v144) = (v128, v131);
												break 'b46;
											}
										}
										v145 = any(&v10);
										if v145 {
											if ((v143 < v144)) {
												(v128, v129) = (v143, v144);
												continue 'l34;
											} else {
												v135 = v143;
												break 'b35;
											}
										} else {
											v135 = v143;
											break 'b35;
										}
									}
								} else {
									v135 = v43;
									break 'b35;
								}
							}
							'b48: {
								if ((v135 < v45)) {
									(v152, v153) = (v135, v45);
									'l47: loop {
										'b60: {
											v155 = v152.wrapping_add(v153).checked_div(2u32).unwrap_or(0);
											v156 = i6bcecfb04f07675d(cx, fp.wrapping_add(5632), v10, a0, a1, v155, v55);
											if ((v156 <= (0i64 as i32))) {
												v164 = v155.wrapping_add(1u32);
												(v167, v168) = (v164, v153);
												break 'b60;
											} else {
												(v167, v168) = (v152, v155);
												break 'b60;
											}
										}
										v169 = any(&v10);
										if v169 {
											if ((v167 < v168)) {
												(v152, v153) = (v167, v168);
												continue 'l47;
											} else {
												v159 = v167;
												break 'b48;
											}
										} else {
											v159 = v167;
											break 'b48;
										}
									}
								} else {
									v159 = v135;
									break 'b48;
								}
							}
							'b62: {
								if ((v135 < v159)) {
									(v176, v177) = (v135, v159);
									'l61: loop {
										'b72: {
											v179 = v176.wrapping_add(v177).checked_div(2u32).unwrap_or(0);
											v180 = (((v49 as u64)) as *const u32).read_unaligned();
											v181 = ia441a663eb7900e7(cx, fp.wrapping_add(5632), v10, a1, v179, v180);
											v183 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
											if ((v181 < v183)) {
												v198 = v179.wrapping_add(1u32);
												(v201, v202) = (v198, v177);
												break 'b72;
											} else {
												(v201, v202) = (v176, v179);
												break 'b72;
											}
										}
										v203 = any(&v10);
										if v203 {
											if ((v201 < v202)) {
												(v176, v177) = (v201, v202);
												continue 'l61;
											} else {
												v186 = v201;
												break 'b62;
											}
										} else {
											v186 = v201;
											break 'b62;
										}
									}
								} else {
									v186 = v135;
									break 'b62;
								}
							}
							(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
							(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v55);
							(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v135);
							(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v186);
							v58 = true;
							break 'b3;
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
			'b32: {
				if v47 {
					v214 = 0u32;
					break 'b32;
				} else {
					v212 = (((v48.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v214 = v212;
					break 'b32;
				}
			}
			'b45: {
				if ((0u32 < v214)) {
					(v217, v218, v219) = (0u32, v16, v37);
					'l44: loop {
						'b57: {
							v220 = ia9a44d6e349543dd(cx, fp.wrapping_add(5632), v10, a1, v217);
							v222 = (((v220.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v223 = (v222 == 2u32);
							if v223 {
								v233 = (((v220.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v234 = (v233 > v55);
								v237 = v234;
								break 'b57;
							} else {
								v237 = v223;
								break 'b57;
							}
						}
						'b69: {
							if v237 {
								v239 = v220.wrapping_add(8u64);
								v243 = (((v239.wrapping_add(((2u32.wrapping_mul(v55) as u64))) as u64)) as *const u16).read_unaligned();
								v244 = (v243 as u32);
								v245 = (((v49 as u64)) as *const u32).read_unaligned();
								v246 = (v244 == v245);
								v249 = v246;
								break 'b69;
							} else {
								v249 = v237;
								break 'b69;
							}
						}
						'b77: {
							if v56 {
								v275 = v249;
								break 'b77;
							} else {
								v275 = v56;
								break 'b77;
							}
						}
						'b83: {
							if v275 {
								v251 = 0u32;
								'l82: loop {
									v252 = v220.wrapping_add(8u64);
									v256 = (((v252.wrapping_add(((2u32.wrapping_mul(v251) as u64))) as u64)) as *const u16).read_unaligned();
									v257 = (v256 as u32);
									v259 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v265 = (v257 == ((((v259.wrapping_shr(((4u32.wrapping_mul(v251) as u64)) as u32) as u32)) & 15u32)));
									v266 = bic_r(v10, v218);
									v267 = any(&v266);
									if v267 {
										v279 = v251.wrapping_add(1u32);
										if v267 {
											'b99: {
												v282 = (v279 < v55);
												if v282 {
													v285 = if any(&v266) { v265 } else { v282 };
													v288 = v285;
													break 'b99;
												} else {
													v288 = v282;
													break 'b99;
												}
											}
											if v288 {
												v251 = v279;
												continue 'l82;
											} else {
												v269 = v265;
												break 'b83;
											}
										} else {
											v269 = v265;
											break 'b83;
										}
									} else {
										v269 = v265;
										break 'b83;
									}
								}
							} else {
								v269 = v249;
								break 'b83;
							}
						}
						'b90: {
							v270 = bic_r(v10, v218);
							if ((!v269)) {
								(v295, v296) = (v218, v219);
								break 'b90;
							} else {
								v293 = any(&v270);
								if v293 {
									'b102: {
										(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(4u32);
										if ((v55 != 0u32)) {
											i3d5c9c23e7164c8b(cx, fp.wrapping_add(5632), v270, a0, v220);
											break 'b102;
										} else {
											v307 = (v220 as i64);
											v311 = (v307.wrapping_sub(((v48 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
											v312 = a0.wrapping_add(340u64);
											v313 = v311.wrapping_add(40u32);
											v316 = (((v313 & ((!3u32)))) as i64);
											v319 = (((v48.wrapping_add(((v313 as u64))) as u64)) as *const i32).read_unaligned();
											(((v312 as u64)) as *mut u32).write_unaligned(((v316.wrapping_add((((v319 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
											v327 = a0.wrapping_add(332u64);
											v331 = (((v48.wrapping_add(((v313.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											(((v327 as u64)) as *mut u32).write_unaligned(v331);
											break 'b102;
										}
									}
									'b111: {
										v335 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
										v336 = a0.wrapping_add(332u64);
										v337 = (((v336 as u64)) as *const u32).read_unaligned();
										if v293 {
											if ((v335 < v337)) {
												(v339, v340) = (v335, v337);
												'l112: loop {
													'b115: {
														v342 = v339.wrapping_add(v340).checked_div(2u32).unwrap_or(0);
														v344 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
														v346 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
														v351 = (((v344.wrapping_add(((v346.wrapping_add(4u32.wrapping_mul(v342)) as u64))) as u64)) as *const u32).read_unaligned();
														v352 = (((v49 as u64)) as *const u32).read_unaligned();
														v353 = ia441a663eb7900e7(cx, fp.wrapping_add(5632), v270, a1, v351, v352);
														v355 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
														if ((v353 < v355)) {
															v368 = v342.wrapping_add(1u32);
															(v371, v372) = (v368, v340);
															break 'b115;
														} else {
															(v371, v372) = (v339, v342);
															break 'b115;
														}
													}
													if v293 {
														if ((v371 < v372)) {
															(v339, v340) = (v371, v372);
															continue 'l112;
														} else {
															v358 = v371;
															break 'b111;
														}
													} else {
														v358 = v371;
														break 'b111;
													}
												}
											} else {
												v358 = v335;
												break 'b111;
											}
										} else {
											v358 = v335;
											break 'b111;
										}
									}
									(((v336 as u64)) as *mut u32).write_unaligned(v358);
									v360 = if any(&v270) { true } else { v219 };
									v361 = orr_r(v218, v270);
									(v295, v296) = (v361, v360);
									break 'b90;
								} else {
									(v295, v296) = (v218, v219);
									break 'b90;
								}
							}
						}
						v297 = bic_r(v10, v295);
						v298 = any(&v297);
						if v298 {
							v379 = v217.wrapping_add(1u32);
							if v298 {
								if ((v379 < v214)) {
									(v217, v218, v219) = (v379, v295, v296);
									continue 'l44;
								} else {
									(v225, v226) = (v295, v296);
									break 'b45;
								}
							} else {
								(v225, v226) = (v295, v296);
								break 'b45;
							}
						} else {
							(v225, v226) = (v295, v296);
							break 'b45;
						}
					}
				} else {
					(v225, v226) = (v16, v37);
					break 'b45;
				}
			}
			v227 = bic_r(v10, v225);
			v228 = if any(&v227) { false } else { v226 };
			v58 = v228;
			break 'b3;
		}
	}
	return v58;
}

/// `reach`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i17263e395bec945a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words2(bsl_r(v29, (lo::<2, 4>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `wave_head_clear_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i177e4ef2db092e19(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v14: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: u64;
	let mut v117: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v141: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v155: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v172: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v186: R<2>;
	let mut v192: u32;
	let mut v198: u32;
	let mut v199: u64;
	let mut v201: u32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v206: u32;
	let mut v209: u32;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: u32;
	let mut v223: R<2>;
	let mut v229: u32;
	let mut v235: u32;
	let mut v236: u64;
	let mut v238: u32;
	let mut v239: u32;
	let mut v241: u32;
	let mut v243: u32;
	let mut v246: u32;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v252: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v258: u32;
	let mut v260: R<2>;
	let mut v266: u32;
	let mut v272: u32;
	let mut v273: u64;
	let mut v275: u32;
	let mut v276: u32;
	let mut v278: u32;
	let mut v280: u32;
	let mut v283: u32;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v292: u32;
	let mut v293: u64;
	let mut v295: u32;
	let mut v297: R<2>;
	let mut v303: u32;
	let mut v309: u32;
	let mut v310: u64;
	let mut v312: u32;
	let mut v313: u32;
	let mut v315: u32;
	let mut v317: u32;
	let mut v320: u32;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v332: u32;
	let mut v334: R<2>;
	let mut v340: u32;
	let mut v346: u32;
	let mut v347: u64;
	let mut v349: u32;
	let mut v350: u32;
	let mut v352: u32;
	let mut v354: u32;
	let mut v357: u32;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v366: u32;
	let mut v367: u64;
	let mut v369: u32;
	let mut v371: R<2>;
	let mut v377: u32;
	let mut v383: u32;
	let mut v384: u64;
	let mut v386: u32;
	let mut v387: u32;
	let mut v389: u32;
	let mut v391: u32;
	let mut v394: u32;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v406: u32;
	let mut v408: R<2>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(20480), v14);
	v67 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v67 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = ia215259217eebe44(cx, fp.wrapping_add(20480), v14, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v14, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v14, v111);
			v113 = bic_r(v14, v112);
			v114 = any(&v113);
			if v114 {
				'b12: {
					v116 = v81.wrapping_add(20u64);
					v117 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v117.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v124 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v125 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v113, v64, v124);
						v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v128 = 320u32.wrapping_add(v127);
						v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
						v135 = v132;
						break 'b12;
					} else {
						v135 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v137 = clt_r(v104, splat(v135 as u32));
					v138 = and_r(v113, v137);
					v139 = any(&v138);
					if v139 {
						v141 = v78.wrapping_add(20u64);
						v142 = (((v141 as u64)) as *const u32).read_unaligned();
						v143 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v138, v64, v142);
						v144 = (((v141 as u64)) as *const u32).read_unaligned();
						v145 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v138, v64, v144);
						v147 = (((v145.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v149 = add_r(splat(v147 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v143 as u64))) as *mut u8, v149, 1, v138, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v155 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v155.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v161 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v162 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v113, v64, v161);
						v164 = (((v162.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v165 = 320u32.wrapping_add(v164);
						v167 = (((v162.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v169 = v165.wrapping_sub(v167).checked_div(4u32).unwrap_or(0);
						v172 = v169;
						break 'b18;
					} else {
						v172 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					v174 = clt_r(v104, splat(v172 as u32));
					v175 = and_r(v113, v174);
					v176 = any(&v175);
					if v176 {
						v178 = v78.wrapping_add(24u64);
						v179 = (((v178 as u64)) as *const u32).read_unaligned();
						v180 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v175, v64, v179);
						v181 = (((v178 as u64)) as *const u32).read_unaligned();
						v182 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v175, v64, v181);
						v184 = (((v182.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v186 = add_r(splat(v184 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v180 as u64))) as *mut u8, v186, 1, v175, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v192 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v192.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
						v198 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v199 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v113, v64, v198);
						v201 = (((v199.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v202 = 320u32.wrapping_add(v201);
						v204 = (((v199.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v206 = v202.wrapping_sub(v204).checked_div(4u32).unwrap_or(0);
						v209 = v206;
						break 'b24;
					} else {
						v209 = 0u32;
						break 'b24;
					}
				}
				'b27: {
					v211 = clt_r(v104, splat(v209 as u32));
					v212 = and_r(v113, v211);
					v213 = any(&v212);
					if v213 {
						v215 = v78.wrapping_add(28u64);
						v216 = (((v215 as u64)) as *const u32).read_unaligned();
						v217 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v212, v64, v216);
						v218 = (((v215 as u64)) as *const u32).read_unaligned();
						v219 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v212, v64, v218);
						v221 = (((v219.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v223 = add_r(splat(v221 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v217 as u64))) as *mut u8, v223, 1, v212, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v229 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v229.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
						v235 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v236 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v113, v64, v235);
						v238 = (((v236.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v239 = 320u32.wrapping_add(v238);
						v241 = (((v236.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v243 = v239.wrapping_sub(v241).checked_div(4u32).unwrap_or(0);
						v246 = v243;
						break 'b30;
					} else {
						v246 = 0u32;
						break 'b30;
					}
				}
				'b33: {
					v248 = clt_r(v104, splat(v246 as u32));
					v249 = and_r(v113, v248);
					v250 = any(&v249);
					if v250 {
						v252 = v78.wrapping_add(32u64);
						v253 = (((v252 as u64)) as *const u32).read_unaligned();
						v254 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v249, v64, v253);
						v255 = (((v252 as u64)) as *const u32).read_unaligned();
						v256 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v249, v64, v255);
						v258 = (((v256.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v260 = add_r(splat(v258 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v254 as u64))) as *mut u8, v260, 1, v249, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v266 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v266.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
						v272 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v273 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v113, v64, v272);
						v275 = (((v273.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v276 = 320u32.wrapping_add(v275);
						v278 = (((v273.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v280 = v276.wrapping_sub(v278).checked_div(4u32).unwrap_or(0);
						v283 = v280;
						break 'b36;
					} else {
						v283 = 0u32;
						break 'b36;
					}
				}
				'b39: {
					v285 = clt_r(v104, splat(v283 as u32));
					v286 = and_r(v113, v285);
					v287 = any(&v286);
					if v287 {
						v289 = v78.wrapping_add(36u64);
						v290 = (((v289 as u64)) as *const u32).read_unaligned();
						v291 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v286, v64, v290);
						v292 = (((v289 as u64)) as *const u32).read_unaligned();
						v293 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v286, v64, v292);
						v295 = (((v293.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v297 = add_r(splat(v295 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v291 as u64))) as *mut u8, v297, 1, v286, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v303 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v303.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
						v309 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v310 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v113, v64, v309);
						v312 = (((v310.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v313 = 320u32.wrapping_add(v312);
						v315 = (((v310.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v317 = v313.wrapping_sub(v315).checked_div(4u32).unwrap_or(0);
						v320 = v317;
						break 'b42;
					} else {
						v320 = 0u32;
						break 'b42;
					}
				}
				'b45: {
					v322 = clt_r(v104, splat(v320 as u32));
					v323 = and_r(v113, v322);
					v324 = any(&v323);
					if v324 {
						v326 = v78.wrapping_add(40u64);
						v327 = (((v326 as u64)) as *const u32).read_unaligned();
						v328 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v323, v64, v327);
						v329 = (((v326 as u64)) as *const u32).read_unaligned();
						v330 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v323, v64, v329);
						v332 = (((v330.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v334 = add_r(splat(v332 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v328 as u64))) as *mut u8, v334, 1, v323, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v340 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v340.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
						v346 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v347 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v113, v64, v346);
						v349 = (((v347.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v350 = 320u32.wrapping_add(v349);
						v352 = (((v347.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v354 = v350.wrapping_sub(v352).checked_div(4u32).unwrap_or(0);
						v357 = v354;
						break 'b48;
					} else {
						v357 = 0u32;
						break 'b48;
					}
				}
				'b51: {
					v359 = clt_r(v104, splat(v357 as u32));
					v360 = and_r(v113, v359);
					v361 = any(&v360);
					if v361 {
						v363 = v78.wrapping_add(44u64);
						v364 = (((v363 as u64)) as *const u32).read_unaligned();
						v365 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v360, v64, v364);
						v366 = (((v363 as u64)) as *const u32).read_unaligned();
						v367 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v360, v64, v366);
						v369 = (((v367.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v371 = add_r(splat(v369 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v365 as u64))) as *mut u8, v371, 1, v360, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v377 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v377.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
						v383 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v384 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v113, v64, v383);
						v386 = (((v384.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v387 = 320u32.wrapping_add(v386);
						v389 = (((v384.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v391 = v387.wrapping_sub(v389).checked_div(4u32).unwrap_or(0);
						v394 = v391;
						break 'b54;
					} else {
						v394 = 0u32;
						break 'b54;
					}
				}
				v396 = clt_r(v104, splat(v394 as u32));
				v397 = and_r(v113, v396);
				v398 = any(&v397);
				if v398 {
					v400 = v78.wrapping_add(48u64);
					v401 = (((v400 as u64)) as *const u32).read_unaligned();
					v402 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v397, v64, v401);
					v403 = (((v400 as u64)) as *const u32).read_unaligned();
					v404 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v397, v64, v403);
					v406 = (((v404.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v408 = add_r(splat(v406 as u32), mul_r(splat(4u32 as u32), v104));
					stg_u32_o((0u64.wrapping_add((v402 as u64))) as *mut u8, v408, 1, v397, splat(0u32 as u32));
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

/// `own_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i179d596bd248c2d8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) {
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
	ieb18acef1b9e67bd(cx, fp.wrapping_add(25600), v3, a1, v18);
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

/// `k0_nodes`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i17fb5f96b73f8571(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = if4d177b29973b08b(cx, fp.wrapping_add(6656), v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i184abddaef3631ac(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v38: u32;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = v21.wrapping_add(a2.wrapping_mul(120u32)).wrapping_add(40u32);
	v27 = (((a0.wrapping_add(((v24 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = (((v27 as i32)) as u32);
	v31 = (v24 & ((18446744073709551612u64 as u32)));
	v33 = v31.wrapping_add(v29.wrapping_mul(4u32));
	v38 = (((a0.wrapping_add(((v33.wrapping_add(a3.wrapping_mul(4u32)) as u64))) as u64)) as *const u32).read_unaligned();
	return v38;
}

