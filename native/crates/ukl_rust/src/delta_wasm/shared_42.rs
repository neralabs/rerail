//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `enc_form`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i822e523b4cf34547(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: R<4>, a2: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	'b5: {
		v2 = k;
		v12 = ceq_r(a0, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a0, splat(1u32 as u32));
			v19 = and_r(v14, v18);
			v20 = sar64(a1, ((18i64 as i64) as u32) % 64);
			v21 = bsl_w(v19, v20, a1);
			v22 = orr_r(v13, v19);
			v23 = bic_r(v14, v22);
			v24 = any(&v23);
			if v24 {
				v30 = ceq_r(a0, splat(2u32 as u32));
				v31 = and_r(v23, v30);
				v32 = and_r(a1, splat64((262143i64 as i64) as u64));
				v33 = bsl_w(v31, v32, v21);
				v34 = orr_r(v22, v31);
				v35 = bic_r(v23, v34);
				v36 = any(&v35);
				if v36 {
					v40 = ceq_r(a0, splat(3u32 as u32));
					v41 = and_r(v35, v40);
					v42 = a1;
					v46 = bsl_w(v41, sub64(v42, a2), v33);
					v47 = orr_r(v34, v41);
					v48 = bic_r(v35, v47);
					v50 = ceq_r(a0, splat(4u32 as u32));
					v51 = and_r(v48, v50);
					v52 = v20;
					v57 = bsl_w(v51, sub64(v52, sar64(a2, ((18i64 as i64) as u32) % 64)), v46);
					v58 = orr_r(v47, v51);
					v59 = bic_r(v48, v58);
					v62 = bsl_w(v59, sub64(v32, and_r(a2, splat64((262143i64 as i64) as u64))), v57);
					v27 = v62;
					break 'b5;
				} else {
					v27 = v33;
					break 'b5;
				}
			} else {
				v27 = v21;
				break 'b5;
			}
		} else {
			v27 = a1;
			break 'b5;
		}
	}
	return v27;
}

/// `sw_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i823058dbf494bece(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v7: R<2>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<4>;
	let mut v63: R<4>;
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
			i3f9da4aec561e000(cx, fp.wrapping_add(29696), v7, a1);
			v59 = fla((fp as u64).wrapping_add(45568), 216);
			cpyb((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(45568), &v7, 216);
			break 'b3;
		} else {
			i8e3215e7100a1c98(cx, fp.wrapping_add(29696), v7, v52);
			v63 = fla((fp as u64).wrapping_add(45568), 216);
			cpyb((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(45568), &v7, 216);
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
	v81 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(add_r(v73, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
	v85 = and_r(add_r(add_r(splat(v78 as u32), mul_r(splat(8u32 as u32), v73)), splat(63u32 as u32)), splat(v76 as u32));
	v90 = and_r(add_r(add_r(v85, mul_r(splat(8u32 as u32), add_r(v81, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v76 as u32));
	v97 = and_r(add_r(add_r(v90, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v73.0[r], vdupq_n_s32(-10)); r += 1; } R(_o) }), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v76 as u32));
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
	v118 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v116, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)); r += 1; } R(_o) };
	v119 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v116.0[r], vdupq_n_s32(-7)); r += 1; } R(_o) };
	v121 = ceq_r(v115, splat(2u32 as u32));
	v122 = bic_r(v7, v121);
	v126 = bsl_r(v122, splat(1u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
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

/// `text_utf8`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i82bb51c1b664032f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: u64) -> R<2> {
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v12: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	'b3: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v23 = clt_r(a0, splat(128u32 as u32));
		v24 = and_r(v6, v23);
		v25 = any(&v24);
		if v25 {
			(((a1 as u64)) as *mut u32).write_unaligned((words2(a0)[last(&v24)] as u32));
			(v30, v31) = (v24, 1u32);
			break 'b3;
		} else {
			(v30, v31) = (v10, v12);
			break 'b3;
		}
	}
	'b8: {
		v32 = bic_r(v6, v30);
		v33 = any(&v32);
		if v33 {
			'b9: {
				v36 = clt_r(a0, splat(2048u32 as u32));
				v37 = and_r(v32, v36);
				v38 = any(&v37);
				if v38 {
					v44 = orr_r(splat(192u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v44, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) })))[last(&v37)] as u32));
					v50 = bsl_r(v37, splat(2u32 as u32), splat(v31 as u32));
					v51 = orr_r(v30, v37);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v30, splat(v31 as u32));
					break 'b9;
				}
			}
			v56 = bic_r(v32, v54);
			v57 = any(&v56);
			if v57 {
				'b14: {
					v60 = clt_r(a0, splat(65536u32 as u32));
					v61 = and_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						v66 = orr_r(splat(224u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v71 = orr_r(v66, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(orr_r(splat(128u32 as u32), and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v71, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })))[last(&v61)] as u32));
						v77 = bsl_r(v61, splat(3u32 as u32), v55);
						v78 = orr_r(v54, v61);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v54, v55);
						break 'b14;
					}
				}
				v83 = bic_r(v56, v81);
				v84 = any(&v83);
				if v84 {
					v87 = orr_r(splat(240u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v92 = orr_r(v87, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(orr_r(splat(128u32 as u32), and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v97 = orr_r(v92, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(orr_r(splat(128u32 as u32), and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v97, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })))[last(&v83)] as u32));
					v103 = bsl_r(v83, splat(4u32 as u32), v82);
					v41 = v103;
					break 'b8;
				} else {
					v41 = v82;
					break 'b8;
				}
			} else {
				v41 = v55;
				break 'b8;
			}
		} else {
			v41 = splat(v31 as u32);
			break 'b8;
		}
	}
	return v41;
}

/// `k0_pass_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i82db51fd51087dd6(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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

/// `named_blocks_named_blocks_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i83268e1fa56a3e39(cx: Cx) {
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
	i31cf89404b1d43d0(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `sk_add`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8330ce9d79480ec0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v11: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v91: R<4>;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v98: i64;
	let mut v100: u64;
	let mut v103: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v201: u64;
	let mut v117: u32;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: u64;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v118: u64;
	let mut v127: u32;
	let mut v146: u64;
	let mut v147: u64;
	let mut v222: bool;
	let mut v135: u32;
	let mut v136: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: i64;
	let mut v175: u32;
	let mut v227: u32;
	let mut v154: u64;
	let mut v155: i64;
	let mut v177: u64;
	let mut v178: u8;
	let mut v228: u64;
	let mut v244: R<2>;
	let mut v245: u32;
	let mut v159: i64;
	let mut v160: i64;
	let mut v187: u32;
	let mut v236: u32;
	let mut v246: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v165: u32;
	let mut v263: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v168: u64;
	let mut v169: u64;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v299: R<2>;
	let mut v286: u32;
	let mut v271: i64;
	let mut v302: bool;
	let mut v277: bool;
	let mut v280: i64;
	let mut v307: u32;
	let mut v309: u64;
	let mut v310: u8;
	let mut v319: u32;
	v11 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		v37 = a1;
		v38 = i54b83b1546fc88d9(cx, fp.wrapping_add(4096), v11, 0u64, 0u32, v37);
		v40 = lo::<2, 4>(shr64(v38, (56u64 as u32) % 64));
		v42 = orr_r(shl64(v38, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v44, v45, v46) = (v11, v42, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v47 = any(&v44);
				if v47 {
					v62 = eq64(and_r(v45, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v63 = and_r(v44, v62);
					v64 = any(&v63);
					if v64 {
						v68 = bsl_w(v63, shl64(v45, (1u64 as u32) % 64), v45);
						v70 = bsl_r(v63, add_r(v46, splat(1u32 as u32)), v46);
						(v44, v45, v46) = (v63, v68, v70);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v49 = add_r(v46, splat(1u32 as u32));
				v50 = a0.wrapping_add(80u64);
				v52 = add64(splat64(v50 as u64), cat_w(v40, R([vdupq_n_u32(0); 2])));
				v53 = ld_u8((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v11, v40), 1);
				v56 = cgt_r(v49, v53);
				v57 = and_r(v11, v56);
				v58 = any(&v57);
				if v58 {
					{ let i = words2(v40); stj_u8(v57, and_r(v49, splat(0xff)), |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b11;
				} else {
					break 'b11;
				}
			}
			'b14: {
				v77 = a0.wrapping_add(8u64);
				v78 = (((v77 as u64)) as *const u64).read_unaligned();
				if ((v78 == 3u64)) {
					v81 = a0.wrapping_add(51536u64);
					v82 = mul_r(v40, splat(32u32 as u32));
					v84 = clt_r(v49, splat(32u32 as u32));
					v85 = bic_r(v11, v84);
					v88 = sub_r(add_r(v82, bsl_r(v85, splat(32u32 as u32), v49)), splat(1u32 as u32));
					v91 = add64(splat64(v81 as u64), mul64(cat_w(v88, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v92 = (a2 as u32);
					v93 = ld_u32((0u64.wrapping_add((v81 as u64))) as *const u8, ix_on(v11, v88), 4);
					{ let i = words2(v88); stj_u32(v11, add_r(v93, splat(v92 as u32)), |j| ((0u64.wrapping_add((v81 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b14;
				} else {
					break 'b14;
				}
			}
			v98 = (a2 as i64);
			i4141ae286833ff9b(cx, fp.wrapping_add(3072), v11, a0, v38, v98);
			v100 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v100.wrapping_add(a2));
			v103 = (((v77 as u64)) as *const u64).read_unaligned();
			if ((v103 == 2u64)) {
				v106 = i3098d5acc7c72af3(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
				v107 = v106;
				v108 = and_r(v11, v107);
				v109 = bic_r(v11, v108);
				v110 = any(&v109);
				if v110 {
					'b28: {
						if v110 {
							v117 = 0u32;
							'l27: loop {
								v118 = a0.wrapping_add(51536u64);
								(((v118.wrapping_add((((v117 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v110 {
									v127 = v117.wrapping_add(1u32);
									if v110 {
										if ((v127 < 8192u32)) {
											v117 = v127;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					'b42: {
						if v110 {
							v146 = a0.wrapping_add(48u64);
							v147 = (((v146 as u64)) as *const u64).read_unaligned();
							if ((0u64 < v147)) {
								v135 = 0u32;
								'l47: loop {
									'b62: {
										v136 = a0.wrapping_add(18768u64);
										v139 = v136.wrapping_add((((v135 as u64)).wrapping_mul(16u64)));
										v140 = v139.wrapping_add(0u64);
										v141 = (((v140 as u64)) as *const i64).read_unaligned();
										if ((v141 != (-1i64 as i64))) {
											v154 = v139.wrapping_add(8u64);
											v155 = (((v154 as u64)) as *const i64).read_unaligned();
											if ((v155 > (0i64 as i64))) {
												v159 = (((v140 as u64)) as *const i64).read_unaligned();
												v160 = (((v154 as u64)) as *const i64).read_unaligned();
												ida555ce6dd11b3bd(cx, fp.wrapping_add(3072), v109, a0, v159, ((v160 as u64)));
												break 'b62;
											} else {
												break 'b62;
											}
										} else {
											break 'b62;
										}
									}
									if v110 {
										v165 = v135.wrapping_add(1u32);
										if v110 {
											v168 = (v165 as u64);
											v169 = (((v146 as u64)) as *const u64).read_unaligned();
											if ((v168 < v169)) {
												v135 = v165;
												continue 'l47;
											} else {
												break 'b42;
											}
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
							} else {
								break 'b42;
							}
						} else {
							break 'b42;
						}
					}
					'b56: {
						i21f358119a1a989b(cx, fp.wrapping_add(3072), v109, a0, a1, a2);
						if v110 {
							v175 = 0u32;
							'l55: loop {
								v177 = v50.wrapping_add(((v175 as u64)));
								v178 = i8e1358a9c0d3aa36(cx, fp.wrapping_add(4096), v109, a0, v175);
								(((v177 as u64)) as *mut u8).write_unaligned(v178);
								if v110 {
									v187 = v175.wrapping_add(1u32);
									if v110 {
										if ((v187 < 256u32)) {
											v175 = v187;
											continue 'l55;
										} else {
											break 'b56;
										}
									} else {
										break 'b56;
									}
								} else {
									break 'b56;
								}
							}
						} else {
							break 'b56;
						}
					}
					(((v77 as u64)) as *mut u64).write_unaligned(3u64);
					(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
					return ;
				} else {
					return ;
				}
			} else {
				v112 = (((v77 as u64)) as *const u64).read_unaligned();
				if ((v112 == 1u64)) {
					v195 = i86ec611f0b80de44(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
					v196 = v195;
					v197 = and_r(v11, v196);
					v198 = bic_r(v11, v197);
					v199 = any(&v198);
					if v199 {
						'b37: {
							v204 = ge64s(a1, splat64((0i64 as i64) as u64));
							v206 = and_r(v204, lt64(v37, splat64(4294967296u64 as u64)));
							v207 = v206;
							v208 = and_r(v198, v207);
							v210 = (((base_on(&v208, (a0.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
							v213 = and_r(v206, splat(if ((v210 < 1024u64)) { u32::MAX } else { 0 }));
							v214 = and_r(v198, v213);
							v215 = bic_r(v198, v213);
							v216 = any(&v214);
							if v216 {
								ie4f57b4c7c9eb137(cx, fp.wrapping_add(3072), v214, a0);
								break 'b37;
							} else {
								break 'b37;
							}
						}
						'b52: {
							v222 = any(&v215);
							if v222 {
								if v222 {
									v227 = 0u32;
									'l57: loop {
										v228 = a0.wrapping_add(51536u64);
										(((v228.wrapping_add((((v227 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v222 {
											v236 = v227.wrapping_add(1u32);
											if v222 {
												if ((v236 < 8192u32)) {
													v227 = v236;
													continue 'l57;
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
								} else {
									break 'b52;
								}
							} else {
								break 'b52;
							}
						}
						'b68: {
							if v199 {
								(v244, v245) = (v198, 0u32);
								'l67: loop {
									'b85: {
										v246 = a0.wrapping_add(2384u64);
										v250 = (((base_on(&v244, (v246.wrapping_add((((v245 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v251 = (v250 as u64);
										if ((v251 == 0u64)) {
											break 'b85;
										} else {
											v263 = any(&v244);
											if v263 {
												'b99: {
													v265 = and_r(v244, v213);
													v266 = bic_r(v244, v213);
													v267 = any(&v265);
													if v267 {
														v271 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
														i0ca0d278053a0189(cx, fp.wrapping_add(3072), v265, a0, v271.wrapping_add(((v245 as i64))), v251);
														break 'b99;
													} else {
														break 'b99;
													}
												}
												v277 = any(&v266);
												if v277 {
													v280 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
													ida555ce6dd11b3bd(cx, fp.wrapping_add(3072), v266, a0, v280.wrapping_add(((v245 as i64))), v251);
													break 'b85;
												} else {
													break 'b85;
												}
											} else {
												break 'b85;
											}
										}
									}
									v259 = bic_r(v244, v197);
									v260 = any(&v259);
									if v260 {
										v286 = v245.wrapping_add(1u32);
										if v260 {
											if ((v286 < 4096u32)) {
												(v244, v245) = (v259, v286);
												continue 'l67;
											} else {
												break 'b68;
											}
										} else {
											break 'b68;
										}
									} else {
										break 'b68;
									}
								}
							} else {
								break 'b68;
							}
						}
						v254 = bic_r(v198, v197);
						v255 = any(&v254);
						if v255 {
							'b96: {
								v294 = and_r(v254, v213);
								v295 = bic_r(v254, v213);
								v296 = any(&v294);
								if v296 {
									v299 = i3098d5acc7c72af3(cx, fp.wrapping_add(3072), v294, a0, a1, a2);
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v302 = any(&v295);
							if v302 {
								'b109: {
									i21f358119a1a989b(cx, fp.wrapping_add(3072), v295, a0, a1, a2);
									if v302 {
										v307 = 0u32;
										'l108: loop {
											v309 = v50.wrapping_add(((v307 as u64)));
											v310 = i8e1358a9c0d3aa36(cx, fp.wrapping_add(4096), v295, a0, v307);
											(((v309 as u64)) as *mut u8).write_unaligned(v310);
											if v302 {
												v319 = v307.wrapping_add(1u32);
												if v302 {
													if ((v319 < 256u32)) {
														v307 = v319;
														continue 'l108;
													} else {
														break 'b109;
													}
												} else {
													break 'b109;
												}
											} else {
												break 'b109;
											}
										}
									} else {
										break 'b109;
									}
								}
								(((v77 as u64)) as *mut u64).write_unaligned(3u64);
								(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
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
					v201 = (((v77 as u64)) as *const u64).read_unaligned();
					if ((v201 == 0u64)) {
						v327 = i454b72c6baeefa7e(cx, fp.wrapping_add(3072), v11, a0, a1, v98);
						v329 = ceq_r(v327, R([vdupq_n_u32(0); 2]));
						v330 = and_r(v11, v329);
						v331 = any(&v330);
						if v331 {
							i9de53317854c4ff8(cx, fp.wrapping_add(3072), v330, a0, a1, a2);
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
	}
}

/// `sk_label_slot`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i833d5a0fe0c18d62(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v42: R<2>;
	v1 = k;
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
	v13 = ((v11 as u32)).wrapping_sub(1u32);
	v15 = i54b83b1546fc88d9(cx, fp.wrapping_add(2560), v1, 0u64, 0u32, a1);
	v17 = and_r((lo::<2, 4>(v15)), splat(v13 as u32));
	(v19, v20) = (v1, v17);
	'l1: loop {
		v21 = any(&v19);
		if v21 {
			v23 = a0.wrapping_add(18768u64);
			v27 = add64(add64(splat64(v23 as u64), mul64(cat_w(v20, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64))), splat64(0u64 as u64));
			v28 = ld_u64((0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v19, v20), 16);
			v29 = ne64(v28, splat64((-1i64 as i64) as u64));
			v30 = v29;
			v31 = and_r(v19, v30);
			v32 = ld_u64(base_on(&v31, 0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)), ix_on(v31, v20), 16);
			v35 = and_r(v29, ne64(v32, a1));
			v36 = and_r(v19, v35);
			v37 = any(&v36);
			if v37 {
				v42 = bsl_r(v36, and_r(add_r(v20, splat(1u32 as u32)), splat(v13 as u32)), v20);
				(v19, v20) = (v36, v42);
				continue 'l1;
			} else {
				return v20;
			}
		} else {
			return v20;
		}
	}
}

/// `state_count`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i83452ecbd801cc95(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v25: R<2>;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v89: u64;
	let mut v67: R<4>;
	let mut v90: u64;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v12 = 0u64;
	v13 = 0u32;
	v14 = false;
	(v16, v17, v18, v19, v20, v21, v22) = (v1, a1, splat64(v12 as u64), splat(v13 as u32), splat(if v14 { u32::MAX } else { 0 }), splat(if v14 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v23 = any(&v16);
			if v23 {
				v29 = cne_r(v17, splat(4294967295u32 as u32));
				v30 = and_r(v16, v29);
				v31 = any(&v30);
				if v31 {
					'b9: {
						v34 = fla((fp as u64).wrapping_add(6912), 80);
						v35 = fla((fp as u64).wrapping_add(9472), 80);
						v36 = (l64(a0)[first(&v30) & 7] as u64);
						v38 = eq64(a0, splat64(v36 as u64));
						v39 = bic_r(v30, v38);
						v40 = any(&v39);
						if v40 {
							i57589ced2cde0dff(cx, fp.wrapping_add(13312), v30, a0, v17);
							v44 = fla((fp as u64).wrapping_add(22016), 80);
							cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v30, 80);
							break 'b9;
						} else {
							ie57d6f7279e52dbe(cx, fp.wrapping_add(13312), v30, v36, v17);
							v48 = fla((fp as u64).wrapping_add(22016), 80);
							cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v30, 80);
							break 'b9;
						}
					}
					'b14: {
						cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(9472), &v30, 80);
						v53 = ld_u64(((fp as u64).wrapping_add(9472).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v55 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v57 = cne_r(ld_u8(((fp as u64).wrapping_add(9472).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
						v58 = bsl_w(v30, v53, v18);
						v59 = bsl_r(v30, v55, v19);
						v60 = bsl_r(v30, v57, v20);
						v62 = ceq_r(v60, R([vdupq_n_u32(0); 2]));
						v63 = and_r(v30, v62);
						v64 = any(&v63);
						if v64 {
							'b15: {
								v66 = fla((fp as u64).wrapping_add(12032), 4);
								v89 = (fp as u64).wrapping_add(12032);
								v67 = fla((fp as u64).wrapping_add(12288), 4);
								v90 = (fp as u64).wrapping_add(12288);
								v68 = i60dea7a45ffa72a2(cx, fp.wrapping_add(13312), v63, v34, a2, v89, v90);
								v69 = v68;
								v70 = and_r(v63, v69);
								v71 = any(&v70);
								if v71 {
									v79 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v80 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v81 = i34805818f3a16ace(cx, fp.wrapping_add(13312), v70, v58, v79, v80, a3, a4);
									v82 = bsl_r(v70, v81, v68);
									v85 = v82;
									break 'b15;
								} else {
									v85 = v68;
									break 'b15;
								}
							}
							v86 = bsl_r(v63, v85, v21);
							v87 = orr_r(v22, v63);
							(v74, v75) = (v87, v86);
							break 'b14;
						} else {
							(v74, v75) = (v22, v21);
							break 'b14;
						}
					}
					v76 = bic_r(v30, v74);
					v77 = bsl_r(v76, v59, v17);
					(v16, v17, v18, v19, v20, v21, v22) = (v76, v77, v58, v59, v60, v75, v74);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v25 = bic_r(v1, v22);
		return bsl_r(v25, splat(if false { u32::MAX } else { 0 }), v21);
	}
}

/// `refs_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i83469d3232b322fd(cx: Cx) {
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
	if2d2c0a90795d3e9(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8352ca5f03c55503(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i8a47f6294bee93ed(cx, fp.wrapping_add(2048), v2, a0, add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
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

/// `po_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i83600358b30e4b00(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v9: R<2>;
	let mut v17: bool;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: i64;
	let mut v47: R<2>;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v59: bool;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v104: R<2>;
	let mut v105: u32;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v108: bool;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v123: u64;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v99: u32;
	let mut v134: R<2>;
	let mut v142: R<2>;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v146: bool;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v177: u32;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: u32;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v20 = (l64(a0)[first(&v4) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v4, v22);
		v24 = (l64(a1)[first(&v4) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v4, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v32 = lda_u32(add64(a1, splat64(48u64 as u64)), v4);
				v34 = cne_r(v32, splat(0u32 as u32));
				v35 = and_r(v4, v34);
				v36 = any(&v35);
				if v36 {
					v42 = add64(a1, splat64(24u64 as u64));
					v43 = lda_u64(v42, v35);
					v44 = add64(a1, splat64(32u64 as u64));
					v45 = lda_u64(v44, v35);
					v46 = ((-1i64 as i32) as i64);
					v47 = icb1455512a864d5e(cx, fp.wrapping_add(13312), v35, a0, v43, v45, splat64(v46 as u64), splat64(v46 as u64));
					(v55, v56, v57, v58) = (v35, 0u32, splat(if v17 { u32::MAX } else { 0 }), v9);
					'l6: loop {
						v59 = any(&v55);
						if v59 {
							v62 = clt_r(splat(v56 as u32), v47);
							v63 = and_r(v55, v62);
							v64 = any(&v63);
							if v64 {
								'b19: {
									v67 = lda_u64(v42, v63);
									v68 = lda_u64(v44, v63);
									v70 = i20baf24e692faaf1(cx, fp.wrapping_add(13312), v63, a0, v67, v68, splat64(v46 as u64), splat64(v46 as u64), splat64(((v56 as i64)) as u64));
									v71 = cne_r(v70, splat(4294967295u32 as u32));
									v72 = v71;
									v73 = and_r(v63, v72);
									v74 = any(&v73);
									if v74 {
										v77 = lda_u64(v42, v73);
										v78 = cat_w(v70, R([vdupq_n_u32(0); 2]));
										v79 = fla((fp as u64).wrapping_add(12288), 8);
										v80 = i9fa3d76c12a0367d(cx, fp.wrapping_add(13312), v73, a0, v77, v78, v79);
										v82 = bsl_r(v73, ceq_r(v80, splat(1u32 as u32)), v71);
										v85 = v82;
										break 'b19;
									} else {
										v85 = v71;
										break 'b19;
									}
								}
								v86 = v85;
								v87 = and_r(v63, v86);
								v88 = fla((fp as u64).wrapping_add(12288), 8);
								v89 = ld64n((fp as u64).wrapping_add(12288) as u64);
								v92 = and_r(v85, eq64(v89, a2));
								v93 = and_r(v63, v92);
								v94 = bsl_r(v93, splat(if true { u32::MAX } else { 0 }), v57);
								v95 = orr_r(v58, v93);
								v96 = bic_r(v63, v95);
								v97 = any(&v96);
								if v97 {
									v99 = v56.wrapping_add(1u32);
									(v55, v56, v57, v58) = (v96, v99, v94, v95);
									continue 'l6;
								} else {
									(v50, v51) = (v95, v94);
									break 'b7;
								}
							} else {
								(v50, v51) = (v58, v57);
								break 'b7;
							}
						} else {
							(v50, v51) = (v58, v57);
							break 'b7;
						}
					}
				} else {
					(v50, v51) = (v9, splat(if v17 { u32::MAX } else { 0 }));
					break 'b7;
				}
			}
			v52 = bic_r(v4, v50);
			v53 = any(&v52);
			if v53 {
				(v104, v105, v106, v107) = (v52, 0u32, v50, v51);
				'l14: loop {
					'b22: {
						v108 = any(&v104);
						if v108 {
							v116 = lda_u32(add64(a1, splat64(52u64 as u64)), v104);
							v118 = clt_r(splat(v105 as u32), v116);
							v119 = and_r(v104, v118);
							v120 = any(&v119);
							if v120 {
								'b28: {
									v123 = (v105 as u64);
									v127 = eq64(and_r(shr64(a3, (v123 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v128 = and_r(v119, v127);
									v129 = bic_r(v119, v128);
									v130 = bic_r(v129, v106);
									v131 = any(&v130);
									if v131 {
										v134 = i0917d11655a0642d(cx, fp.wrapping_add(13312), v130, a0, a1, splat(v105 as u32));
										(v142, v143, v144, v145) = (v130, 0u32, v107, v106);
										'l27: loop {
											v146 = any(&v142);
											if v146 {
												v149 = clt_r(splat(v143 as u32), v134);
												v150 = and_r(v142, v149);
												v151 = any(&v150);
												if v151 {
													v154 = fla((fp as u64).wrapping_add(12288), 8);
													v155 = lda_u64(a1, v150);
													v156 = add64(a1, splat64(72u64 as u64));
													v157 = lda_u64(a1, v150);
													v158 = i94be183f87acea95(cx, fp.wrapping_add(25600), v150, a0, v157, v156, splat(v105 as u32));
													v159 = idd94ec7c795495bd(cx, fp.wrapping_add(25600), v150, a0, v155, v156, v158, splat(v143 as u32), v154);
													v160 = ceq_r(v159, splat(1u32 as u32));
													v161 = v160;
													v162 = and_r(v150, v161);
													v163 = ld64n((fp as u64).wrapping_add(12288) as u64);
													v166 = and_r(v160, eq64(v163, a2));
													v167 = and_r(v150, v166);
													v168 = bsl_r(v167, splat(if true { u32::MAX } else { 0 }), v144);
													v169 = orr_r(v145, v167);
													v170 = bic_r(v150, v169);
													v171 = any(&v170);
													if v171 {
														v174 = v143.wrapping_add(1u32);
														(v142, v143, v144, v145) = (v170, v174, v168, v169);
														continue 'l27;
													} else {
														(v137, v138) = (v169, v168);
														break 'b28;
													}
												} else {
													(v137, v138) = (v145, v144);
													break 'b28;
												}
											} else {
												(v137, v138) = (v145, v144);
												break 'b28;
											}
										}
									} else {
										(v137, v138) = (v106, v107);
										break 'b28;
									}
								}
								v139 = bic_r(v119, v137);
								v140 = any(&v139);
								if v140 {
									v177 = v105.wrapping_add(1u32);
									(v104, v105, v106, v107) = (v139, v177, v137, v138);
									continue 'l14;
								} else {
									(v110, v111) = (v137, v138);
									break 'b22;
								}
							} else {
								(v110, v111) = (v106, v107);
								break 'b22;
							}
						} else {
							(v110, v111) = (v106, v107);
							break 'b22;
						}
					}
					v112 = bic_r(v52, v110);
					v113 = bsl_r(v112, splat(if false { u32::MAX } else { 0 }), v111);
					v40 = v113;
					break 'b5;
				}
			} else {
				v40 = v51;
				break 'b5;
			}
		} else {
			v38 = ia1bcbbce797006a0(cx, fp.wrapping_add(0), v4, v20, v24, a2, a3);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `wv_memo_counts`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8363434e1a57ac40(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) {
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
								v57 = 336u32.wrapping_add(1704u32.wrapping_mul(v44));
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

/// `ch_binds_var`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i83c5f27f44b23a9a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) -> R<2> {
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
		v20 = ibd8b7512347812b0(cx, fp.wrapping_add(9728), v2, a0, v19, a4, 4u32);
		v22 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
		v25 = eq64(v20, splat64(((v22 as i64)) as u64));
		v26 = and_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = ibd8b7512347812b0(cx, fp.wrapping_add(17408), v26, a0, v19, a4, 2u32);
				v30 = ibd8b7512347812b0(cx, fp.wrapping_add(17408), v26, a0, v19, a4, 3u32);
				v32 = i1b91972a53210e2b(cx, fp.wrapping_add(9728), v26, a0, a2, a3, v29, v30, (((-1i64 as i32) as i64)));
				v33 = cne_r(v32, splat(4294967295u32 as u32));
				v34 = v33;
				v35 = and_r(v26, v34);
				v36 = any(&v35);
				if v36 {
					v44 = cat_w(v32, R([vdupq_n_u32(0); 2]));
					v45 = fla((fp as u64).wrapping_add(8448), 8);
					v46 = i9fa3d76c12a0367d(cx, fp.wrapping_add(9728), v35, splat64(a0 as u64), a2, v44, v45);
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
					v70 = i8c9662b48b031a78(cx, fp.wrapping_add(9728), v64, a0, a1, a2, a3, a4, a5);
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

/// `xt_full`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i83db1e52153053ba(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: R<2>) {
	let mut v0: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	v0 = k;
	v25 = fla((fp as u64).wrapping_add(9984), 288);
	cpy(at((fp as u64).wrapping_add(9984), iota(0), 288), l64(a0), &v0, 176);
	v27 = add64(v25, splat64(208u64 as u64));
	cpy(at((fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), l64(a5), &v0, 56);
	v29 = fla((fp as u64).wrapping_add(19456), 288);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(0u64), iota(0), 288), at((fp as u64).wrapping_add(9984).wrapping_add(0u64), iota(0), 288), &v0, 176);
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(208u64), iota(0), 288), at((fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), &v0, 56);
	stj_u64(v0, a1, |j| (((fp as u64).wrapping_add(19456).wrapping_add(176u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, a2, |j| (((fp as u64).wrapping_add(19456).wrapping_add(184u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(19456).wrapping_add(192u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a4, |j| (((fp as u64).wrapping_add(19456).wrapping_add(200u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a6, |j| (((fp as u64).wrapping_add(19456).wrapping_add(264u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a7, |j| (((fp as u64).wrapping_add(19456).wrapping_add(268u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a8, |j| (((fp as u64).wrapping_add(19456).wrapping_add(272u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a9, |j| (((fp as u64).wrapping_add(19456).wrapping_add(276u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a10, |j| (((fp as u64).wrapping_add(19456).wrapping_add(280u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a11, |j| (((fp as u64).wrapping_add(19456).wrapping_add(284u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	return ;
}

/// `ch_rangeable`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i83fcd7e5b9f222ab(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v28: bool;
	let mut v26: bool;
	let mut v31: bool;
	let mut v34: bool;
	let mut v38: bool;
	let mut v41: bool;
	let mut v45: bool;
	let mut v48: bool;
	let mut v51: bool;
	let mut v54: bool;
	let mut v56: u32;
	let mut v57: bool;
	let mut v60: bool;
	'b3: {
		v0 = k;
		v14 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((a1.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (v14 == 2u32);
		if v23 {
			v28 = v23;
			break 'b3;
		} else {
			v26 = (v14 == 1u32);
			v28 = v26;
			break 'b3;
		}
	}
	'b6: {
		if v28 {
			v31 = (((v18 & 255u32)) == 255u32);
			v34 = v31;
			break 'b6;
		} else {
			v34 = v28;
			break 'b6;
		}
	}
	'b9: {
		if v34 {
			v38 = (((v18.wrapping_shr(8u32 as u32) & 255u32)) != 2u32);
			v41 = v38;
			break 'b9;
		} else {
			v41 = v34;
			break 'b9;
		}
	}
	'b12: {
		if v41 {
			v45 = (((v18.wrapping_shr(16u32 as u32) & 1u32)) == 0u32);
			v48 = v45;
			break 'b12;
		} else {
			v48 = v41;
			break 'b12;
		}
	}
	'b15: {
		if v48 {
			v51 = (((v18 & 536870912u32)) == 0u32);
			v54 = v51;
			break 'b15;
		} else {
			v54 = v48;
			break 'b15;
		}
	}
	'b18: {
		if v54 {
			v56 = (v22.count_ones() as u32);
			v57 = (v56 <= 2u32);
			v60 = v57;
			break 'b18;
		} else {
			v60 = v54;
			break 'b18;
		}
	}
	return v60;
}

/// `pl_fold`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8429101615f54a79(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: u64, a4: R<2>) {
	let mut v10: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<4>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: u64;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v113: R<4>;
	let mut v117: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v152: R<4>;
	let mut v306: R<2>;
	let mut v307: u32;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v172: R<4>;
	let mut v308: bool;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v186: R<4>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<4>;
	let mut v195: R<2>;
	let mut v197: R<4>;
	let mut v201: R<2>;
	let mut v203: R<4>;
	let mut v219: R<2>;
	let mut v220: u32;
	let mut v221: R<2>;
	let mut v206: R<4>;
	let mut v323: u32;
	let mut v324: R<2>;
	let mut v329: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v222: bool;
	let mut v210: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v337: u32;
	let mut v340: R<2>;
	let mut v344: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v224: R<2>;
	let mut v303: u32;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v239: R<4>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v592: u64;
	let mut v242: R<4>;
	let mut v593: u64;
	let mut v244: R<4>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v366: R<2>;
	let mut v258: u32;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v265: R<4>;
	let mut v266: u32;
	let mut v369: R<4>;
	let mut v594: u64;
	let mut v370: R<4>;
	let mut v595: u64;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v384: R<2>;
	let mut v387: R<2>;
	let mut v367: bool;
	let mut v270: u32;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: R<4>;
	let mut v278: R<4>;
	let mut v388: R<4>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v450: R<2>;
	let mut v279: R<4>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v286: R<4>;
	let mut v290: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v393: bool;
	let mut v452: R<2>;
	let mut v455: R<4>;
	let mut v456: R<2>;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v461: R<2>;
	let mut v464: R<2>;
	let mut v465: R<4>;
	let mut v466: R<4>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v471: R<4>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<4>;
	let mut v478: R<2>;
	let mut v479: u32;
	let mut v480: R<4>;
	let mut v481: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v395: R<2>;
	let mut v482: bool;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v484: R<4>;
	let mut v485: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: bool;
	let mut v486: R<2>;
	let mut v487: bool;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v504: R<2>;
	let mut v505: u32;
	let mut v506: R<2>;
	let mut v509: R<2>;
	let mut v510: R<4>;
	let mut v511: R<4>;
	let mut v512: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: bool;
	let mut v520: R<4>;
	let mut v521: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v427: R<2>;
	let mut v428: u32;
	let mut v429: R<4>;
	let mut v431: R<2>;
	let mut v434: R<2>;
	let mut v525: R<4>;
	let mut v527: R<4>;
	let mut v530: R<4>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: bool;
	let mut v570: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v538: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v555: u32;
	let mut v581: R<4>;
	let mut v583: R<2>;
	let mut v586: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v439: R<2>;
	let mut v587: R<2>;
	v10 = k;
	v50 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v52 = lda_u32_o(add64(a1, splat64(520u64 as u64)), v10);
	v57 = lda_u32_o(add64(a1, cat_w(add_r(v52, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v10);
	v58 = add_r(v50, splat(416u32 as u32));
	v60 = add64(splat64(a3 as u64), cat_w(v58, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v58); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v65 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
	v69 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
	v73 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
	v77 = lda_u32_o(add64(a1, cat_w(add_r(v57, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
	v78 = ceq_r(v69, splat(0u32 as u32));
	v80 = orr_r(v78, ceq_r(v69, splat(5u32 as u32)));
	v82 = orr_r(v80, ceq_r(v69, splat(6u32 as u32)));
	v83 = v82;
	v84 = bic_r(v10, v83);
	v90 = lda_u32_o(add64(a1, cat_w(add_r(add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v73)), splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v84);
	v93 = orr_r(v82, cne_r(v90, splat(0u32 as u32)));
	v94 = and_r(v10, v93);
	v95 = bic_r(v10, v94);
	v96 = any(&v95);
	if v96 {
		'b5: {
			v98 = fla((fp as u64).wrapping_add(9472), 128);
			v99 = fla((fp as u64).wrapping_add(13568), 128);
			v100 = (l64(a0)[first(&v95) & 7] as u64);
			v102 = eq64(a0, splat64(v100 as u64));
			v103 = bic_r(v95, v102);
			v104 = (l64(a1)[first(&v95) & 7] as u64);
			v106 = eq64(a1, splat64(v104 as u64));
			v107 = bic_r(v95, v106);
			v108 = orr_r(v103, v107);
			v109 = any(&v108);
			if v109 {
				i68bca3d2d5e7db73(cx, fp.wrapping_add(22016), v95, a0, a1, splat64(a2 as u64), splat64(a3 as u64), a4, v57);
				v113 = fla((fp as u64).wrapping_add(34304), 128);
				cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(34304), &v95, 128);
				break 'b5;
			} else {
				i71cea12839ecd945(cx, fp.wrapping_add(22016), v95, v100, v104, a2, a3, a4, v57);
				v117 = fla((fp as u64).wrapping_add(34304), 128);
				cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(34304), &v95, 128);
				break 'b5;
			}
		}
		cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(13568), &v95, 128);
		v122 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(52u64)) as *const u8, iota(0), 128);
		v124 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(64u64)) as *const u8, iota(0), 128);
		v126 = ceq_r(v124, splat(0u32 as u32));
		v127 = and_r(v95, v126);
		v128 = orr_r(v94, v127);
		v129 = bic_r(v95, v128);
		v130 = any(&v129);
		if v130 {
			v132 = add_r(v50, splat(424u32 as u32));
			v133 = add_r(v132, splat(0u32 as u32));
			v136 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v129, v133), 1);
			v138 = ne64(cat_w(v136, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
			v139 = add_r(v132, splat(4u32 as u32));
			v142 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v129, v139), 1);
			v143 = add_r(v57, splat(48u32 as u32));
			(v146, v147, v148, v149) = (v129, 0u32, splat64(0u64 as u64), v143);
			'l8: loop {
				'b13: {
					v150 = any(&v146);
					if v150 {
						v154 = clt_r(splat(v147 as u32), v77);
						v155 = (v147 < 64u32);
						v157 = and_r(v154, splat(if v155 { u32::MAX } else { 0 }));
						v158 = and_r(v146, v157);
						v159 = any(&v158);
						if v159 {
							'b17: {
								if v155 {
									v164 = 4u32.wrapping_mul(v147);
									v165 = add_r(v132, splat(v164 as u32));
									v168 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v158, v165), 1);
									v169 = cat_w(v168, R([vdupq_n_u32(0); 2]));
									v172 = v169;
									break 'b17;
								} else {
									v172 = splat64(0u64 as u64);
									break 'b17;
								}
							}
							'b26: {
								v173 = add_r(v50, splat(680u32 as u32));
								v174 = 4u32.wrapping_mul(v147);
								v175 = add_r(v173, splat(v174 as u32));
								v178 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v158, v175), 1);
								v179 = cat_w(v178, R([vdupq_n_u32(0); 2]));
								v181 = lt64(splat64(0u64 as u64), v172);
								v182 = and_r(v158, v181);
								v183 = any(&v182);
								if v183 {
									v186 = add64(v148, add64(v172, v179));
									v188 = lt64(v186, v148);
									v189 = bic_r(v182, v188);
									v191 = bsl_w(v182, bsl_w(v189, v186, splat64(18446744073709551615u64 as u64)), v148);
									v195 = lda_u32(add64(a1, cat_w(add_r(v149, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v182);
									v197 = sx64(v195);
									v201 = lda_u32(add64(a1, cat_w(add_r(v149, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v182);
									v203 = sx64(v201);
									(v219, v220, v221) = (v182, 0u32, splat(4294967295u32 as u32));
									'l25: loop {
										'b38: {
											v222 = any(&v219);
											if v222 {
												v231 = clt_r(splat(v220 as u32), v122);
												v234 = and_r(v231, ceq_r(v221, splat(4294967295u32 as u32)));
												v235 = and_r(v219, v234);
												v236 = any(&v235);
												if v236 {
													v239 = add64(v98, splat64(72u64 as u64));
													v240 = i94be183f87acea95(cx, fp.wrapping_add(22016), v235, a0, a1, v239, splat(v220 as u32));
													v241 = fla((fp as u64).wrapping_add(20480), 4);
													v592 = (fp as u64).wrapping_add(20480);
													v242 = fla((fp as u64).wrapping_add(20736), 4);
													v593 = (fp as u64).wrapping_add(20736);
													i2fa5466e30d10688(cx, fp.wrapping_add(22016), v235, a0, a1, v239, v240, v592, v593);
													v244 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													v245 = eq64(v244, v197);
													v246 = v245;
													v247 = and_r(v235, v246);
													v248 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20736)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													v251 = and_r(v245, eq64(v248, v203));
													v252 = and_r(v235, v251);
													v253 = bsl_r(v252, splat(v220 as u32), v221);
													v254 = bic_r(v235, v128);
													v255 = any(&v254);
													if v255 {
														v258 = v220.wrapping_add(1u32);
														(v219, v220, v221) = (v254, v258, v253);
														continue 'l25;
													} else {
														v224 = v253;
														break 'b38;
													}
												} else {
													v224 = v221;
													break 'b38;
												}
											} else {
												v224 = v221;
												break 'b38;
											}
										}
										v225 = bic_r(v182, v128);
										v227 = cne_r(v224, splat(4294967295u32 as u32));
										v228 = and_r(v225, v227);
										v229 = any(&v228);
										if v229 {
											'b53: {
												v261 = add_r(v50, splat(936u32 as u32));
												v263 = add_r(v261, mul_r(splat(8u32 as u32), v224));
												v265 = add64(splat64(a3 as u64), cat_w(v263, R([vdupq_n_u32(0); 2])));
												v266 = v147.wrapping_add(1u32);
												if ((v266 < 64u32)) {
													v270 = 4u32.wrapping_mul(v266);
													v271 = add_r(v132, splat(v270 as u32));
													v274 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v228, v271), 1);
													v275 = cat_w(v274, R([vdupq_n_u32(0); 2]));
													v278 = v275;
													break 'b53;
												} else {
													v278 = splat64(0u64 as u64);
													break 'b53;
												}
											}
											v279 = ia7cd0f33a5fc0408(cx, fp.wrapping_add(22016), v228, v278, 65536u64);
											{ let i = words2(v263); stj_u64(v228, bsl_w(v228, { let w0 = l64(v279); let w1 = l64(v172); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v282 = add_r(v50, splat(1448u32 as u32));
											v284 = add_r(v282, mul_r(splat(4u32 as u32), v224));
											v286 = add64(splat64(a3 as u64), cat_w(v284, R([vdupq_n_u32(0); 2])));
											v290 = lda_u32(add64(a1, cat_w(add_r(v149, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v228);
											v294 = lda_u32(add64(a1, cat_w(add_r(v149, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v228);
											v297 = cne_r(and_r(v294, splat(234881024u32 as u32)), splat(0u32 as u32));
											v298 = bic_r(v228, v297);
											{ let i = words2(v284); stj_u32(v228, orr_r(v290, bsl_r(v298, splat(0u32 as u32), splat(2147483648u32 as u32))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v206 = v191;
											break 'b26;
										} else {
											v206 = v191;
											break 'b26;
										}
									}
								} else {
									v206 = v148;
									break 'b26;
								}
							}
							v210 = lda_u32(add64(a1, cat_w(add_r(v149, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v158);
							v215 = bsl_r(v158, add_r(v149, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v210)))), v149);
							v216 = bic_r(v158, v128);
							v217 = any(&v216);
							if v217 {
								v303 = v147.wrapping_add(1u32);
								(v146, v147, v148, v149) = (v216, v303, v206, v215);
								continue 'l8;
							} else {
								v152 = v206;
								break 'b13;
							}
						} else {
							v152 = v148;
							break 'b13;
						}
					} else {
						v152 = v148;
						break 'b13;
					}
				}
				(v306, v307) = (v129, 0u32);
				'l16: loop {
					'b24: {
						v308 = any(&v306);
						if v308 {
							v315 = clt_r(splat(v307 as u32), add_r(v77, splat(1u32 as u32)));
							v318 = and_r(v315, splat(if ((v307 < 64u32)) { u32::MAX } else { 0 }));
							v319 = and_r(v306, v318);
							v320 = any(&v319);
							if v320 {
								v323 = 4u32.wrapping_mul(v307);
								v324 = add_r(v132, splat(v323 as u32));
								{ let i = words2(v324); stj_u32(v319, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v329 = add_r(add_r(v50, splat(680u32 as u32)), splat(v323 as u32));
								{ let i = words2(v329); stj_u32(v319, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v333 = bic_r(v319, v128);
								v334 = any(&v333);
								if v334 {
									v337 = v307.wrapping_add(1u32);
									(v306, v307) = (v333, v337);
									continue 'l16;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
					'b35: {
						v310 = v138;
						v311 = and_r(v129, v310);
						v312 = any(&v311);
						if v312 {
							v340 = add_r(v50, splat(420u32 as u32));
							stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v340, 1, v311, v142);
							v344 = add_r(v50, splat(408u32 as u32));
							stg_u64_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v344, 1, v311, v152);
							break 'b35;
						} else {
							break 'b35;
						}
					}
					'b47: {
						v350 = add_r(v50, splat(16u32 as u32));
						v353 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v129, v350), 1);
						v355 = ceq_r(v353, splat(0u32 as u32));
						v356 = and_r(v129, v355);
						v357 = bic_r(v129, v355);
						v358 = any(&v356);
						if v358 {
							'b50: {
								v361 = cne_r(v65, splat(4294967295u32 as u32));
								v362 = and_r(v356, v361);
								v363 = any(&v362);
								if v363 {
									v369 = fla((fp as u64).wrapping_add(19456), 4);
									v594 = (fp as u64).wrapping_add(19456);
									v370 = fla((fp as u64).wrapping_add(19712), 4);
									v595 = (fp as u64).wrapping_add(19712);
									v371 = iec36d47833934e2d(cx, fp.wrapping_add(22016), v362, a0, v98, v65, v594, v595);
									v372 = cne_r(v371, splat(4294967295u32 as u32));
									v373 = v372;
									v374 = and_r(v362, v373);
									v375 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v377 = and_r(v372, cne_r(v375, splat(4294967295u32 as u32)));
									v378 = v377;
									v379 = and_r(v362, v378);
									v380 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19712)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v381 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v384 = bsl_r(v362, and_r(v377, cne_r(v380, v381)), splat(if false { u32::MAX } else { 0 }));
									v387 = v384;
									break 'b50;
								} else {
									v387 = splat(if false { u32::MAX } else { 0 });
									break 'b50;
								}
							}
							v388 = fla((fp as u64).wrapping_add(19456), 4);
							{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v356, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							(v391, v392) = (v356, v387);
							'l54: loop {
								'b65: {
									v393 = any(&v391);
									if v393 {
										v401 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v402 = clt_r(v401, v122);
										v405 = and_r(v402, ceq_r(v392, R([vdupq_n_u32(0); 2])));
										v406 = and_r(v391, v405);
										v407 = any(&v406);
										if v407 {
											'b73: {
												v410 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v411 = cne_r(v410, v65);
												v412 = v411;
												v413 = and_r(v406, v412);
												v414 = any(&v413);
												if v414 {
													v417 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
													v418 = i4c93e506f634d5d2(cx, fp.wrapping_add(22016), v413, a0, v98, v417);
													v419 = bsl_r(v413, v418, v411);
													v422 = v419;
													break 'b73;
												} else {
													v422 = v411;
													break 'b73;
												}
											}
											'b85: {
												v423 = v422;
												v424 = and_r(v406, v423);
												v425 = any(&v424);
												if v425 {
													v427 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
													v428 = (((fp as u64).wrapping_add(19456).wrapping_add(first(&v424) as u64 * 4)) as *const u32).read_unaligned();
													v429 = iec8b19035a192be1(cx, fp.wrapping_add(22016), v424, a0, v98, v428);
													v431 = bsl_r(v424, lt64(splat64(0u64 as u64), v429), v422);
													v434 = v431;
													break 'b85;
												} else {
													v434 = v422;
													break 'b85;
												}
											}
											v435 = bsl_r(v406, v434, v392);
											v436 = bic_r(v406, v128);
											v437 = any(&v436);
											if v437 {
												v439 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												{ let v = add_r(v439, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v436, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19456)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												(v391, v392) = (v436, v435);
												continue 'l54;
											} else {
												v395 = v435;
												break 'b65;
											}
										} else {
											v395 = v392;
											break 'b65;
										}
									} else {
										v395 = v392;
										break 'b65;
									}
								}
								v396 = bic_r(v356, v128);
								v397 = v395;
								v398 = and_r(v396, v397);
								v399 = bsl_r(v398, splat(1u32 as u32), splat(0u32 as u32));
								v366 = v399;
								break 'b47;
							}
						} else {
							v366 = splat(0u32 as u32);
							break 'b47;
						}
					}
					'b57: {
						v367 = any(&v357);
						if v367 {
							v445 = cne_r(v353, splat(4u32 as u32));
							v446 = and_r(v357, v445);
							v447 = any(&v446);
							if v447 {
								v452 = add_r(v50, splat(408u32 as u32));
								v455 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v446, v452), 1);
								v456 = add_r(v50, splat(0u32 as u32));
								v459 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v446, v456), 1);
								v460 = v459;
								v461 = add_r(v50, splat(420u32 as u32));
								v464 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v446, v461), 1);
								v465 = cat_w(v464, R([vdupq_n_u32(0); 2]));
								v466 = v460;
								v468 = lt64(splat64(1u64 as u64), v465);
								v469 = bic_r(v446, v468);
								v471 = ia535c5f3056ad31d(cx, fp.wrapping_add(22016), v446, v466, bsl_w(v469, splat64(1u64 as u64), v465));
								v473 = lt64(splat64(1u64 as u64), v455);
								v474 = bic_r(v446, v473);
								v475 = bsl_w(v474, splat64(1u64 as u64), v455);
								(v478, v479, v480, v481) = (v446, 0u32, v475, splat(if false { u32::MAX } else { 0 }));
								'l60: loop {
									'b72: {
										v482 = any(&v478);
										if v482 {
											v490 = clt_r(splat(v479 as u32), v122);
											v491 = and_r(v478, v490);
											v492 = any(&v491);
											if v492 {
												'b82: {
													v495 = i4c93e506f634d5d2(cx, fp.wrapping_add(22016), v491, a0, v98, splat(v479 as u32));
													v497 = ceq_r(v495, R([vdupq_n_u32(0); 2]));
													v498 = and_r(v491, v497);
													v499 = bic_r(v491, v498);
													v500 = bic_r(v499, v128);
													v501 = any(&v500);
													if v501 {
														'b86: {
															v504 = add_r(v50, splat(152u32 as u32));
															v505 = 4u32.wrapping_mul(v479);
															v506 = add_r(v504, splat(v505 as u32));
															v509 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v500, v506), 1);
															v510 = cat_w(v509, R([vdupq_n_u32(0); 2]));
															v511 = iec8b19035a192be1(cx, fp.wrapping_add(22016), v500, a0, v98, v479);
															v512 = lt64(splat64(0u64 as u64), v510);
															v515 = and_r(v512, lt64(v510, v511));
															v516 = and_r(v500, v515);
															v517 = any(&v516);
															if v517 {
																v525 = ia535c5f3056ad31d(cx, fp.wrapping_add(22016), v516, v480, v511);
																v527 = bsl_w(v516, bsl_w(v516, { let w0 = l64(v525); let w1 = l64(v510); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), v480);
																v530 = v527;
																break 'b86;
															} else {
																v530 = v480;
																break 'b86;
															}
														}
														v531 = eq64(v455, splat64(0u64 as u64));
														v532 = v531;
														v533 = and_r(v500, v532);
														v535 = add_r(add_r(v50, splat(88u32 as u32)), splat(v479 as u32));
														v538 = ld_u8(base_on(&v533, 0u64.wrapping_add((a3 as u64))), ix_on(v533, v535), 1);
														v541 = and_r(v531, cne_r(v538, splat(0u32 as u32)));
														v542 = v541;
														v543 = and_r(v500, v542);
														v545 = lt64(splat64(1u64 as u64), v510);
														v546 = bic_r(v543, v545);
														v551 = and_r(v541, ge64(v511, mul64(splat64(2u64 as u64), bsl_w(v546, splat64(1u64 as u64), v510))));
														v552 = and_r(v500, v551);
														v553 = bsl_r(v552, splat(if true { u32::MAX } else { 0 }), v481);
														(v520, v521) = (v530, v553);
														break 'b82;
													} else {
														(v520, v521) = (v480, v481);
														break 'b82;
													}
												}
												v522 = bic_r(v491, v128);
												v523 = any(&v522);
												if v523 {
													v555 = v479.wrapping_add(1u32);
													(v478, v479, v480, v481) = (v522, v555, v520, v521);
													continue 'l60;
												} else {
													(v484, v485) = (v520, v521);
													break 'b72;
												}
											} else {
												(v484, v485) = (v480, v481);
												break 'b72;
											}
										} else {
											(v484, v485) = (v480, v481);
											break 'b72;
										}
									}
									v486 = bic_r(v446, v128);
									v487 = any(&v486);
									if v487 {
										'b91: {
											v558 = and_r(v486, v310);
											v559 = any(&v558);
											if v559 {
												'b94: {
													v562 = lt64(v471, splat64(250u64 as u64));
													v564 = and_r(v562, ge64(v455, splat64(250u64 as u64)));
													v565 = v564;
													v566 = bic_r(v558, v565);
													v567 = any(&v566);
													if v567 {
														v581 = icfe87910c8937a94(cx, fp.wrapping_add(22016), v566, 8u64, v471);
														v583 = bsl_r(v566, lt64(v581, v455), v564);
														v586 = v583;
														break 'b94;
													} else {
														v586 = v564;
														break 'b94;
													}
												}
												v587 = bsl_r(v558, v586, v138);
												v570 = v587;
												break 'b91;
											} else {
												v570 = v138;
												break 'b91;
											}
										}
										v571 = v570;
										v572 = and_r(v486, v571);
										v573 = bic_r(v486, v571);
										v574 = bsl_r(v572, splat(2u32 as u32), v366);
										v577 = orr_r(ge64(v484, splat64(250u64 as u64)), v485);
										v578 = and_r(v573, v577);
										v579 = bsl_r(v578, splat(1u32 as u32), v574);
										v450 = v579;
										break 'b57;
									} else {
										v450 = v366;
										break 'b57;
									}
								}
							} else {
								v450 = v366;
								break 'b57;
							}
						} else {
							v450 = v366;
							break 'b57;
						}
					}
					if v130 {
						{ let i = words2(v58); stj_u32(v129, v450, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						return ;
					} else {
						return ;
					}
				}
			}
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `delta_guard_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8429884f9582d240(cx: &Cx, fp: *mut u8, k: R<2>, a24: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = (*cx.argv.add(1) as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = ((*cx.argv.add(3) as *const usize).read_unaligned() as u64);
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
	let mut v5: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v103: R<2>;
	let mut v104: u32;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: bool;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: u64;
	let mut v131: u32;
	let mut v135: u32;
	let mut v137: i32;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v157: u32;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v152: u32;
	let mut v165: u32;
	let mut v179: u32;
	let mut v187: u32;
	v5 = k;
	v48 = (((a1 as u64)) as *const u32).read_unaligned();
	v50 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = cne_r(a24, splat(0u32 as u32));
	v73 = and_r(v5, v72);
	v74 = bic_r(v5, v73);
	v75 = any(&v74);
	if v75 {
		v77 = (fp as u64).wrapping_add(7680);
		v78 = (fp as u64).wrapping_add(13312);
		i01620767d355c778(cx, fp.wrapping_add(21504), v74);
		v80 = (fp as u64).wrapping_add(38400);
		core::ptr::copy((v80 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
		v83 = if4efe24dd03617c6(cx, fp.wrapping_add(21504), v74, v77, v48);
		v84 = (fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v84 as u64) as *mut u8, 0, 32);
		(((v84 as u64)) as *mut u32).write_unaligned(v50);
		v87 = (fp as u64).wrapping_add(19204);
		(((v87 as u64)) as *mut u32).write_unaligned(v52);
		v89 = (fp as u64).wrapping_add(19208);
		(((v89 as u64)) as *mut u32).write_unaligned(v54);
		v91 = (fp as u64).wrapping_add(19212);
		(((v91 as u64)) as *mut u32).write_unaligned(v56);
		v93 = (fp as u64).wrapping_add(19216);
		(((v93 as u64)) as *mut u32).write_unaligned(v58);
		v95 = (fp as u64).wrapping_add(19220);
		(((v95 as u64)) as *mut u32).write_unaligned(v60);
		v97 = (fp as u64).wrapping_add(19224);
		(((v97 as u64)) as *mut u32).write_unaligned(v62);
		v99 = (fp as u64).wrapping_add(19228);
		(((v99 as u64)) as *mut u32).write_unaligned(v64);
		(v103, v104, v105) = (v74, 0u32, splat(if true { u32::MAX } else { 0 }));
		'l3: loop {
			'b8: {
				v106 = any(&v103);
				if v106 {
					'b9: {
						v115 = (v104 < v66);
						if v115 {
							v119 = bsl_r(v103, splat(if ((v104 < 8u32)) { u32::MAX } else { 0 }), splat(if v115 { u32::MAX } else { 0 }));
							v122 = v119;
							break 'b9;
						} else {
							v122 = splat(if v115 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					v123 = v122;
					v124 = and_r(v103, v123);
					v125 = any(&v124);
					if v125 {
						'b20: {
							v127 = v83.wrapping_add(320u64);
							v131 = (((v84.wrapping_add((((v104 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v135 = (((v127.wrapping_add(((4u32.wrapping_mul(v131) as u64))) as u64)) as *const u32).read_unaligned();
							v137 = (((v135 != 0u32)) as i32);
							if ((v137 == ((((((v68.wrapping_shr(v104 as u32) & 1u32)) != 0u32)) as i32)))) {
								v145 = bsl_r(v124, splat(if false { u32::MAX } else { 0 }), v105);
								v148 = v145;
								break 'b20;
							} else {
								v148 = v105;
								break 'b20;
							}
						}
						v149 = bic_r(v124, v73);
						v150 = any(&v149);
						if v150 {
							v152 = v104.wrapping_add(1u32);
							(v103, v104, v105) = (v149, v152, v148);
							continue 'l3;
						} else {
							v108 = v148;
							break 'b8;
						}
					} else {
						v108 = v105;
						break 'b8;
					}
				} else {
					v108 = v105;
					break 'b8;
				}
			}
			v109 = v108;
			v110 = and_r(v74, v109);
			v111 = orr_r(v73, v110);
			v112 = bic_r(v74, v111);
			v113 = any(&v112);
			if v113 {
				if v113 {
					if ((0u32 < v70)) {
						v157 = 0u32;
						'l21: loop {
							'b27: {
								if v113 {
									v165 = 0u32;
									'l26: loop {
										(((a2.wrapping_add((((v157.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))).wrapping_add(32u32).wrapping_add(v165) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v113 {
											v179 = v165.wrapping_add(1u32);
											if v113 {
												if ((v179 < 32u32)) {
													v165 = v179;
													continue 'l26;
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
							}
							if v113 {
								v187 = v157.wrapping_add(1u32);
								if v113 {
									if ((v187 < v70)) {
										v157 = v187;
										continue 'l21;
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
	} else {
		return ;
	}
}

/// `clif_f16_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i84580db120d64965(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v0 = k;
	v9 = iad6ccf39cc50f0f8(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
	v13 = add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = clt_r(v9, v14);
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, v14, v9);
	v19 = iad6ccf39cc50f0f8(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
	v20 = i6d04bd3b82e03c63(cx, fp.wrapping_add(5120), v0, a0, a1, a2, 2u32, a3);
	v22 = add_r(v19, (lo::<2, 4>(v20)));
	v24 = clt_r(v22, v18);
	v25 = bic_r(v0, v24);
	v26 = bsl_r(v25, v22, v18);
	v27 = lda_u32(v13, v0);
	v29 = clt_r(v26, v27);
	v30 = bic_r(v0, v29);
	return bsl_r(v30, v27, v26);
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

/// `phase_bloom_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8484a07bf1b634e6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v3: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v59: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v77: R<2>;
	v3 = k;
	v17 = add64(a2, splat64(220u64 as u64));
	v18 = lda_u32(v17, v3);
	v19 = bsl_r(v3, { let w0 = words2(a3); let w1 = words2(v18); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
	v20 = add64(a0, splat64(184u64 as u64));
	v21 = lda_u64(v20, v3);
	v22 = i81bbcc5bd6a96492(cx, fp.wrapping_add(25088), v3, v21, v19);
	v23 = lda_u32(v17, v3);
	v26 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(mul_r(v23, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
	(v28, v29) = (v3, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v53 = clt_r(v29, v26);
				v54 = and_r(v28, v53);
				v55 = any(&v54);
				if v55 {
					v59 = bsl_r(v54, mul_r(v29, splat(2u32 as u32)), v29);
					(v28, v29) = (v54, v59);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v32 = add64(a2, splat64(232u64 as u64));
			v33 = lda_u64(v20, v3);
			v34 = lda_u32(v17, v3);
			v36 = i4dedaa2ff18a6d2e(cx, fp.wrapping_add(25088), v3, v32, v33, v22, bsl_r(v3, { let w0 = words2(a3); let w1 = words2(v34); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])));
			v37 = if7882998a59e021b(cx, fp.wrapping_add(25088), v3, 0u64, splat(0u32 as u32), v36);
			v38 = lda_u64(v20, v3);
			v39 = mul_r(v19, v29);
			v41 = lo::<2, 4>(shr64(v36, (32u64 as u32) % 64));
			v45 = i3ac0807ab4fe4ab1(cx, fp.wrapping_add(25088), v3, a1, v38, v29, add_r(v39, and_r(v41, sub_r(v29, splat(1u32 as u32)))));
			v46 = lo::<2, 4>(v37);
			v48 = cne_r(v46, splat(0u32 as u32));
			v49 = and_r(v3, v48);
			v50 = any(&v49);
			if v50 {
				{ let mut b = bits(&v49); if b != 0 { let a = l64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 2])))); let xs = words2(v46);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed); } } }
				break 'b9;
			} else {
				break 'b9;
			}
		}
		v68 = lo::<2, 4>(shr64(v37, (32u64 as u32) % 64));
		v70 = cne_r(v68, splat(0u32 as u32));
		v71 = and_r(v3, v70);
		v72 = any(&v71);
		if v72 {
			{ let mut b = bits(&v71); if b != 0 { let a = l64(add64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 2]))), splat64(4u64 as u64))); let xs = words2(v68);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed); } } }
			return ;
		} else {
			return ;
		}
	}
}

