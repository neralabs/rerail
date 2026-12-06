//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `enc_join`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia1b2d81991a121f2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>) {
	let mut v4: R<2>;
	let mut v272: R<4>;
	let mut v273: u64;
	let mut v274: u64;
	let mut v275: R<4>;
	let mut v35: R<4>;
	let mut v36: i64;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v48: R<4>;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v279: u64;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v280: u64;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v128: R<4>;
	let mut v133: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v162: R<4>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v179: R<4>;
	let mut v183: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v186: u32;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v200: R<2>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v208: R<4>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v220: R<4>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v230: R<4>;
	let mut v231: R<4>;
	let mut v232: R<4>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v266: R<4>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	v4 = k;
	v272 = fla((fp as u64).wrapping_add(0), 4);
	v273 = (fp as u64).wrapping_add(0);
	v274 = a1.wrapping_sub(v273);
	v275 = add64(v272, splat64(v274 as u64));
	v35 = lda_u64_o(add64(a0, splat64(248u64 as u64)), v4);
	v36 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
	v37 = fla((fp as u64).wrapping_add(13056), 88);
	v38 = add64(v37, splat64(40u64 as u64));
	v39 = (!0u64);
	v40 = (fp as u64).wrapping_add(22016);
	v41 = v40.wrapping_add(0u64);
	(((v41 as u64)) as *mut u64).write_unaligned(v39);
	v43 = v40.wrapping_add(8u64);
	(((v43 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
	v45 = (fp as u64).wrapping_add(15872);
	cpy(at((fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), [(v40 as u64); 8], &v4, 16);
	v48 = add64(v37, splat64(56u64 as u64));
	(((v41 as u64)) as *mut u64).write_unaligned(0u64);
	(((v43 as u64)) as *mut i64).write_unaligned(v36);
	v51 = (fp as u64).wrapping_add(16384);
	cpy(at((fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), [(v40 as u64); 8], &v4, 16);
	v54 = add64(v275, splat64(640u64 as u64));
	v55 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
	(v57, v58, v59, v60, v61, v62, v63, v64) = (v4, 0u32, splat64(0u64 as u64), splat(0u32 as u32), splat64((9223372036854775807i64 as i64) as u64), splat64(v36 as u64), splat64(v36 as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v65 = any(&v57);
			if v65 {
				v79 = v58.wrapping_mul(128u32);
				v80 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v82 = clt_r(splat(v79 as u32), v80);
				v83 = and_r(v57, v82);
				v84 = any(&v83);
				if v84 {
					v88 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v90 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v92 = add_r(v88, mul_r(splat(v58 as u32), v90));
					v93 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v94 = sub_r(v93, splat(v79 as u32));
					v96 = clt_r(splat(128u32 as u32), v94);
					v97 = bic_r(v83, v96);
					v98 = bsl_r(v97, v94, splat(128u32 as u32));
					v101 = lda_u64(add64(v35, cat_w(v92, R([vdupq_n_u32(0); 2]))), v83);
					v105 = lda_u64(add64(v35, cat_w(add_r(v92, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					v106 = fla((fp as u64).wrapping_add(18432), 4);
					v279 = (fp as u64).wrapping_add(18432);
					v110 = lda_u64(add64(v35, cat_w(add_r(v92, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					{ let v: R<4> = v110; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v83, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v83, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v112 = fla((fp as u64).wrapping_add(18688), 4);
					v116 = lda_u64(add64(v35, cat_w(add_r(v92, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					{ let v: R<4> = v116; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v83, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v83, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v118 = fla((fp as u64).wrapping_add(18944), 4);
					v280 = (fp as u64).wrapping_add(18944);
					v122 = lda_u64(add64(v35, cat_w(add_r(v92, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					{ let v: R<4> = v122; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v83, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v83, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v124 = fla((fp as u64).wrapping_add(19200), 4);
					v128 = lda_u64(add64(v35, cat_w(add_r(v92, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					{ let v: R<4> = v128; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v83, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v83, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v133 = lda_u32(add64(v35, cat_w(add_r(v92, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					sta_u64(add64(v35, cat_w(add_r(v92, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v83, v59);
					sta_u32(add64(v35, cat_w(add_r(v92, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v83, v60);
					v143 = lt64s(v101, v61);
					v144 = bic_r(v83, v143);
					v146 = bsl_w(v83, bsl_w(v144, v61, v101), v61);
					v148 = lt64s(v62, v105);
					v149 = bic_r(v83, v148);
					v151 = bsl_w(v83, bsl_w(v149, v62, v105), v62);
					v153 = lt64s(v63, v101);
					v154 = bic_r(v83, v153);
					v156 = bsl_w(v83, bsl_w(v154, v63, v101), v63);
					v157 = fla((fp as u64).wrapping_add(19712), 4);
					idc2a19f46481b166(cx, fp.wrapping_add(21504), v83, v38, v279);
					v159 = fla((fp as u64).wrapping_add(23040), 16);
					cpy(at((fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), at((fp as u64).wrapping_add(23040), iota(0), 16), &v83, 16);
					v162 = fla((fp as u64).wrapping_add(20224), 4);
					if381965da47544e0(cx, fp.wrapping_add(21504), v83, v48, v280);
					cpy(at((fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), at((fp as u64).wrapping_add(23040), iota(0), 16), &v83, 16);
					v168 = bsl_r(v83, add_r(v60, and_r(v133, splat(65535u32 as u32))), v60);
					v169 = cat_w(v98, R([vdupq_n_u32(0); 2]));
					v170 = v105;
					v172 = sub64(v170, v101);
					v173 = { let w0 = l64(v172); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
					v179 = bsl_w(v83, add64(v59, mul64(v169, cat_w(sub_r(splat(64u32 as u32), (lo::<2, 4>(v173))), R([vdupq_n_u32(0); 2])))), v59);
					v183 = bsl_r(v83, orr_r(v64, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v133.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(0u32 as u32))), v64);
					if v84 {
						v186 = v58.wrapping_add(1u32);
						(v57, v58, v59, v60, v61, v62, v63, v64) = (v83, v186, v179, v168, v146, v151, v156, v183);
						continue 'l1;
					} else {
						(v67, v68, v69, v70, v71, v72) = (v146, v151, v179, v168, v156, v183);
						break 'b6;
					}
				} else {
					(v67, v68, v69, v70, v71, v72) = (v61, v62, v59, v60, v63, v64);
					break 'b6;
				}
			} else {
				(v67, v68, v69, v70, v71, v72) = (v61, v62, v59, v60, v63, v64);
				break 'b6;
			}
		}
		'b11: {
			v73 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v75 = ceq_r(v73, splat(0u32 as u32));
			v76 = bic_r(v4, v75);
			v77 = any(&v76);
			if v77 {
				v189 = i56cfda73e9a465e8(cx, fp.wrapping_add(21504), v76, a0, a1, splat(0u32 as u32));
				v190 = bsl_w(v76, v189, splat64((0i64 as i64) as u64));
				v193 = v190;
				break 'b11;
			} else {
				v193 = splat64((0i64 as i64) as u64);
				break 'b11;
			}
		}
		'b14: {
			v194 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v196 = ceq_r(v194, splat(0u32 as u32));
			v197 = bic_r(v4, v196);
			v198 = any(&v197);
			if v198 {
				v200 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v202 = i56cfda73e9a465e8(cx, fp.wrapping_add(21504), v197, a0, a1, sub_r(v200, splat(1u32 as u32)));
				v203 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v204 = i1efb8584205d3c67(cx, fp.wrapping_add(21504), v197, v193, v202, v203);
				v205 = bsl_w(v197, v204, splat64((0i64 as i64) as u64));
				v208 = v205;
				break 'b14;
			} else {
				v208 = splat64((0i64 as i64) as u64);
				break 'b14;
			}
		}
		sta_u64_o(add64(v35, cat_w(a2, R([vdupq_n_u32(0); 2]))), v4, v67);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v68);
		v218 = add64(v35, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
		v219 = fla((fp as u64).wrapping_add(13096), 88);
		v220 = ld_u64(((fp as u64).wrapping_add(13096)) as *const u8, iota(0), 88);
		sta_u64_o(v218, v4, v220);
		v224 = add64(v35, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
		v225 = fla((fp as u64).wrapping_add(13104), 88);
		v226 = ld_u64(((fp as u64).wrapping_add(13104)) as *const u8, iota(0), 88);
		sta_u64_o(v224, v4, v226);
		v230 = add64(v35, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
		v231 = fla((fp as u64).wrapping_add(13112), 88);
		v232 = ld_u64(((fp as u64).wrapping_add(13112)) as *const u8, iota(0), 88);
		sta_u64_o(v230, v4, v232);
		v236 = add64(v35, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
		v237 = fla((fp as u64).wrapping_add(13120), 88);
		v238 = ld_u64(((fp as u64).wrapping_add(13120)) as *const u8, iota(0), 88);
		sta_u64_o(v236, v4, v238);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v69);
		sta_u32_o(add64(v35, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v70);
		sta_u32_o(add64(v35, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v55);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v71);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v193);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v208);
		v266 = add64(v35, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 2])));
		v267 = v72;
		v268 = bic_r(v4, v267);
		sta_u32_o(v266, v4, bsl_r(v268, splat(0u32 as u32), splat(1u32 as u32)));
		return ;
	}
}

/// `merge_sketch_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia1e0a66626026260(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = ic6070e15b6378c5f(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `wv_xval`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia1fa8d1e7eb735fa(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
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
					v37 = ic5c5f1518cc6c234(cx, fp.wrapping_add(10240), v24, a0, a1, v36);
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
			v28 = i62acde6b0cc8ac2b(cx, fp.wrapping_add(0), v1, v11, a1, a2);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `delta_instance`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia215259217eebe44(cx: &Cx, fp: *mut u8, k: R<2>, a2: u32) -> u32 {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v23: u64;
	let mut v28: u64;
	let mut v32: u32;
	let mut v40: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v52: u32;
	'b3: {
		v4 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v23 = a0.wrapping_add((((v15.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
		v28 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
		v32 = (((v28.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 >= v32)) {
			v40 = 4294967295u32;
			break 'b3;
		} else {
			v37 = (((v28.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((v37 <= a2)) {
				v42 = 0u32;
				'l6: loop {
					v43 = v42.wrapping_add(1u32);
					v44 = any(&v4);
					if v44 {
						v52 = (((v28.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						if ((v52 <= a2)) {
							v42 = v43;
							continue 'l6;
						} else {
							v40 = v43;
							break 'b3;
						}
					} else {
						v40 = v43;
						break 'b3;
					}
				}
			} else {
				v40 = 0u32;
				break 'b3;
			}
		}
	}
	return v40;
}

/// `wv_flips`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia22f8c20a356d9bb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: u32, a5: i32) -> R<2> {
	let mut v1: R<2>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v56: u32;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	'b5: {
		v1 = k;
		v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = add_r(a2, splat(12u32 as u32));
		v28 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v1, v25), 1);
		v33 = ceq_r(cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v28.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v34 = and_r(v1, v33);
		v35 = bic_r(v1, v34);
		v36 = any(&v35);
		if v36 {
			'b6: {
				v38 = (a5 > (0i64 as i32));
				if v38 {
					v45 = 3u32;
					break 'b6;
				} else {
					v45 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v46 = mul_r(splat(8u32 as u32), a3);
				v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v46, splat(v45 as u32))));
				v52 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v35, v49), 1);
				if v38 {
					v56 = 2u32;
					break 'b9;
				} else {
					v56 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v59 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v46, splat(v56 as u32))));
				v62 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v35, v59), 1);
				v63 = i95b6a1d3ec621325(cx, fp.wrapping_add(11264), v35, a0, a1, a2, a3, v52, a4, v62);
				v64 = ceq_r(v63, splat(4294967295u32 as u32));
				v65 = v64;
				v66 = and_r(v35, v65);
				v67 = any(&v66);
				if v67 {
					v69 = i95b6a1d3ec621325(cx, fp.wrapping_add(11264), v66, a0, a1, a2, a3, v52, a4, v52);
					v71 = bsl_r(v66, ceq_r(v69, splat(a4 as u32)), v64);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v64;
					break 'b12;
				}
			}
			v75 = bsl_r(v35, v74, splat(if true { u32::MAX } else { 0 }));
			v41 = v75;
			break 'b5;
		} else {
			v41 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v41;
}

/// `delta_work`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia238f23fa9a9e89a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u64 {
	let mut v24: R<2>;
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
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v98: u64;
	let mut v114: u64;
	let mut v102: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v124: u64;
	let mut v121: u32;
	let mut v125: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v140: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v156: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v172: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v188: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v204: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v220: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v236: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v252: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v268: u32;
	let mut v270: u64;
	let mut v272: u32;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v284: u32;
	let mut v286: u64;
	let mut v288: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v316: u32;
	let mut v318: u64;
	let mut v320: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v332: u32;
	let mut v334: u64;
	let mut v336: u32;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v348: u32;
	let mut v350: u64;
	let mut v352: u32;
	let mut v356: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v364: u32;
	let mut v366: u64;
	let mut v368: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v380: u32;
	let mut v382: u64;
	let mut v384: u32;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v396: u32;
	let mut v398: u64;
	let mut v400: u32;
	let mut v404: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v412: u32;
	let mut v414: u64;
	let mut v416: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v428: u32;
	let mut v430: u64;
	'b3: {
		v24 = k;
		v50 = (((a0 as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v92 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v93 = (((v50 as u64)) as *const u64).read_unaligned();
		v94 = v50.wrapping_add(8u64);
		v98 = v94.wrapping_add((((v93.wrapping_sub(1u64) as u64)).wrapping_mul(32u64)));
		if ((v93 == 0u64)) {
			v114 = 0u64;
			break 'b3;
		} else {
			v102 = (((v98 as u64)) as *const u32).read_unaligned();
			if ((v102 != 4294967295u32)) {
				v114 = 0u64;
				break 'b3;
			} else {
				'b8: {
					v106 = v52.wrapping_add(0u64);
					v107 = (((v106 as u64)) as *const u32).read_unaligned();
					v108 = v98.wrapping_add(16u64);
					v109 = (((v108 as u64)) as *const u64).read_unaligned();
					if ((v107 == ((v109.wrapping_shr(32u64 as u32) as u32)))) {
						v117 = (((v52.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v119 = v54.wrapping_sub(((v117 as u64)));
						v124 = v119;
						break 'b8;
					} else {
						v121 = (((v106 as u64)) as *const u32).read_unaligned();
						if ((v121 == 0u32)) {
							v124 = 0u64;
							break 'b8;
						} else {
							v132 = v52.wrapping_add(8u64);
							v133 = (((v132 as u64)) as *const u32).read_unaligned();
							v134 = (((v108 as u64)) as *const u64).read_unaligned();
							if ((v133 == ((v134.wrapping_shr(32u64 as u32) as u32)))) {
								v140 = (((v52.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v142 = v56.wrapping_sub(((v140 as u64)));
								v124 = v142;
								break 'b8;
							} else {
								v144 = (((v132 as u64)) as *const u32).read_unaligned();
								if ((v144 == 0u32)) {
									v124 = 0u64;
									break 'b8;
								} else {
									v148 = v52.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v150 = (((v108 as u64)) as *const u64).read_unaligned();
									if ((v149 == ((v150.wrapping_shr(32u64 as u32) as u32)))) {
										v156 = (((v52.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v158 = v58.wrapping_sub(((v156 as u64)));
										v124 = v158;
										break 'b8;
									} else {
										v160 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v160 == 0u32)) {
											v124 = 0u64;
											break 'b8;
										} else {
											v164 = v52.wrapping_add(24u64);
											v165 = (((v164 as u64)) as *const u32).read_unaligned();
											v166 = (((v108 as u64)) as *const u64).read_unaligned();
											if ((v165 == ((v166.wrapping_shr(32u64 as u32) as u32)))) {
												v172 = (((v52.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v174 = v60.wrapping_sub(((v172 as u64)));
												v124 = v174;
												break 'b8;
											} else {
												v176 = (((v164 as u64)) as *const u32).read_unaligned();
												if ((v176 == 0u32)) {
													v124 = 0u64;
													break 'b8;
												} else {
													v180 = v52.wrapping_add(32u64);
													v181 = (((v180 as u64)) as *const u32).read_unaligned();
													v182 = (((v108 as u64)) as *const u64).read_unaligned();
													if ((v181 == ((v182.wrapping_shr(32u64 as u32) as u32)))) {
														v188 = (((v52.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v190 = v62.wrapping_sub(((v188 as u64)));
														v124 = v190;
														break 'b8;
													} else {
														v192 = (((v180 as u64)) as *const u32).read_unaligned();
														if ((v192 == 0u32)) {
															v124 = 0u64;
															break 'b8;
														} else {
															v196 = v52.wrapping_add(40u64);
															v197 = (((v196 as u64)) as *const u32).read_unaligned();
															v198 = (((v108 as u64)) as *const u64).read_unaligned();
															if ((v197 == ((v198.wrapping_shr(32u64 as u32) as u32)))) {
																v204 = (((v52.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v206 = v64.wrapping_sub(((v204 as u64)));
																v124 = v206;
																break 'b8;
															} else {
																v208 = (((v196 as u64)) as *const u32).read_unaligned();
																if ((v208 == 0u32)) {
																	v124 = 0u64;
																	break 'b8;
																} else {
																	v212 = v52.wrapping_add(48u64);
																	v213 = (((v212 as u64)) as *const u32).read_unaligned();
																	v214 = (((v108 as u64)) as *const u64).read_unaligned();
																	if ((v213 == ((v214.wrapping_shr(32u64 as u32) as u32)))) {
																		v220 = (((v52.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v222 = v66.wrapping_sub(((v220 as u64)));
																		v124 = v222;
																		break 'b8;
																	} else {
																		v224 = (((v212 as u64)) as *const u32).read_unaligned();
																		if ((v224 == 0u32)) {
																			v124 = 0u64;
																			break 'b8;
																		} else {
																			v228 = v52.wrapping_add(56u64);
																			v229 = (((v228 as u64)) as *const u32).read_unaligned();
																			v230 = (((v108 as u64)) as *const u64).read_unaligned();
																			if ((v229 == ((v230.wrapping_shr(32u64 as u32) as u32)))) {
																				v236 = (((v52.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v238 = v68.wrapping_sub(((v236 as u64)));
																				v124 = v238;
																				break 'b8;
																			} else {
																				v240 = (((v228 as u64)) as *const u32).read_unaligned();
																				if ((v240 == 0u32)) {
																					v124 = 0u64;
																					break 'b8;
																				} else {
																					v244 = v52.wrapping_add(64u64);
																					v245 = (((v244 as u64)) as *const u32).read_unaligned();
																					v246 = (((v108 as u64)) as *const u64).read_unaligned();
																					if ((v245 == ((v246.wrapping_shr(32u64 as u32) as u32)))) {
																						v252 = (((v52.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																						v254 = v70.wrapping_sub(((v252 as u64)));
																						v124 = v254;
																						break 'b8;
																					} else {
																						v256 = (((v244 as u64)) as *const u32).read_unaligned();
																						if ((v256 == 0u32)) {
																							v124 = 0u64;
																							break 'b8;
																						} else {
																							v260 = v52.wrapping_add(72u64);
																							v261 = (((v260 as u64)) as *const u32).read_unaligned();
																							v262 = (((v108 as u64)) as *const u64).read_unaligned();
																							if ((v261 == ((v262.wrapping_shr(32u64 as u32) as u32)))) {
																								v268 = (((v52.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																								v270 = v72.wrapping_sub(((v268 as u64)));
																								v124 = v270;
																								break 'b8;
																							} else {
																								v272 = (((v260 as u64)) as *const u32).read_unaligned();
																								if ((v272 == 0u32)) {
																									v124 = 0u64;
																									break 'b8;
																								} else {
																									v276 = v52.wrapping_add(80u64);
																									v277 = (((v276 as u64)) as *const u32).read_unaligned();
																									v278 = (((v108 as u64)) as *const u64).read_unaligned();
																									if ((v277 == ((v278.wrapping_shr(32u64 as u32) as u32)))) {
																										v284 = (((v52.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																										v286 = v74.wrapping_sub(((v284 as u64)));
																										v124 = v286;
																										break 'b8;
																									} else {
																										v288 = (((v276 as u64)) as *const u32).read_unaligned();
																										if ((v288 == 0u32)) {
																											v124 = 0u64;
																											break 'b8;
																										} else {
																											v292 = v52.wrapping_add(88u64);
																											v293 = (((v292 as u64)) as *const u32).read_unaligned();
																											v294 = (((v108 as u64)) as *const u64).read_unaligned();
																											if ((v293 == ((v294.wrapping_shr(32u64 as u32) as u32)))) {
																												v300 = (((v52.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																												v302 = v76.wrapping_sub(((v300 as u64)));
																												v124 = v302;
																												break 'b8;
																											} else {
																												v304 = (((v292 as u64)) as *const u32).read_unaligned();
																												if ((v304 == 0u32)) {
																													v124 = 0u64;
																													break 'b8;
																												} else {
																													v308 = v52.wrapping_add(96u64);
																													v309 = (((v308 as u64)) as *const u32).read_unaligned();
																													v310 = (((v108 as u64)) as *const u64).read_unaligned();
																													if ((v309 == ((v310.wrapping_shr(32u64 as u32) as u32)))) {
																														v316 = (((v52.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																														v318 = v78.wrapping_sub(((v316 as u64)));
																														v124 = v318;
																														break 'b8;
																													} else {
																														v320 = (((v308 as u64)) as *const u32).read_unaligned();
																														if ((v320 == 0u32)) {
																															v124 = 0u64;
																															break 'b8;
																														} else {
																															v324 = v52.wrapping_add(104u64);
																															v325 = (((v324 as u64)) as *const u32).read_unaligned();
																															v326 = (((v108 as u64)) as *const u64).read_unaligned();
																															if ((v325 == ((v326.wrapping_shr(32u64 as u32) as u32)))) {
																																v332 = (((v52.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																v334 = v80.wrapping_sub(((v332 as u64)));
																																v124 = v334;
																																break 'b8;
																															} else {
																																v336 = (((v324 as u64)) as *const u32).read_unaligned();
																																if ((v336 == 0u32)) {
																																	v124 = 0u64;
																																	break 'b8;
																																} else {
																																	v340 = v52.wrapping_add(112u64);
																																	v341 = (((v340 as u64)) as *const u32).read_unaligned();
																																	v342 = (((v108 as u64)) as *const u64).read_unaligned();
																																	if ((v341 == ((v342.wrapping_shr(32u64 as u32) as u32)))) {
																																		v348 = (((v52.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																		v350 = v82.wrapping_sub(((v348 as u64)));
																																		v124 = v350;
																																		break 'b8;
																																	} else {
																																		v352 = (((v340 as u64)) as *const u32).read_unaligned();
																																		if ((v352 == 0u32)) {
																																			v124 = 0u64;
																																			break 'b8;
																																		} else {
																																			v356 = v52.wrapping_add(120u64);
																																			v357 = (((v356 as u64)) as *const u32).read_unaligned();
																																			v358 = (((v108 as u64)) as *const u64).read_unaligned();
																																			if ((v357 == ((v358.wrapping_shr(32u64 as u32) as u32)))) {
																																				v364 = (((v52.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																				v366 = v84.wrapping_sub(((v364 as u64)));
																																				v124 = v366;
																																				break 'b8;
																																			} else {
																																				v368 = (((v356 as u64)) as *const u32).read_unaligned();
																																				if ((v368 == 0u32)) {
																																					v124 = 0u64;
																																					break 'b8;
																																				} else {
																																					v372 = v52.wrapping_add(128u64);
																																					v373 = (((v372 as u64)) as *const u32).read_unaligned();
																																					v374 = (((v108 as u64)) as *const u64).read_unaligned();
																																					if ((v373 == ((v374.wrapping_shr(32u64 as u32) as u32)))) {
																																						v380 = (((v52.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																						v382 = v86.wrapping_sub(((v380 as u64)));
																																						v124 = v382;
																																						break 'b8;
																																					} else {
																																						v384 = (((v372 as u64)) as *const u32).read_unaligned();
																																						if ((v384 == 0u32)) {
																																							v124 = 0u64;
																																							break 'b8;
																																						} else {
																																							v388 = v52.wrapping_add(136u64);
																																							v389 = (((v388 as u64)) as *const u32).read_unaligned();
																																							v390 = (((v108 as u64)) as *const u64).read_unaligned();
																																							if ((v389 == ((v390.wrapping_shr(32u64 as u32) as u32)))) {
																																								v396 = (((v52.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																								v398 = v88.wrapping_sub(((v396 as u64)));
																																								v124 = v398;
																																								break 'b8;
																																							} else {
																																								v400 = (((v388 as u64)) as *const u32).read_unaligned();
																																								if ((v400 == 0u32)) {
																																									v124 = 0u64;
																																									break 'b8;
																																								} else {
																																									v404 = v52.wrapping_add(144u64);
																																									v405 = (((v404 as u64)) as *const u32).read_unaligned();
																																									v406 = (((v108 as u64)) as *const u64).read_unaligned();
																																									if ((v405 == ((v406.wrapping_shr(32u64 as u32) as u32)))) {
																																										v412 = (((v52.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																										v414 = v90.wrapping_sub(((v412 as u64)));
																																										v124 = v414;
																																										break 'b8;
																																									} else {
																																										v416 = (((v404 as u64)) as *const u32).read_unaligned();
																																										if ((v416 == 0u32)) {
																																											v124 = 0u64;
																																											break 'b8;
																																										} else {
																																											v421 = (((v52.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																											v422 = (((v108 as u64)) as *const u64).read_unaligned();
																																											if ((v421 == ((v422.wrapping_shr(32u64 as u32) as u32)))) {
																																												v428 = (((v52.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																												v430 = v92.wrapping_sub(((v428 as u64)));
																																												v124 = v430;
																																												break 'b8;
																																											} else {
																																												v124 = 0u64;
																																												break 'b8;
																																											}
																																										}
																																									}
																																								}
																																							}
																																						}
																																					}
																																				}
																																			}
																																		}
																																	}
																																}
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
				v125 = (((v108 as u64)) as *const u64).read_unaligned();
				v129 = v124.wrapping_add(((((v125 as u32)) as u64))).wrapping_add(320u64);
				v114 = v129;
				break 'b3;
			}
		}
	}
	return v114;
}

/// `plan_lines_list`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia249b66e76f69e5a(cx: Cx) {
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
	i9904d1ea4549beb0(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia252fb858e029c94(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v22: u32;
	let mut v38: u32;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v14 = i027e24201ff6a4ea(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, a3.wrapping_shr(10u32 as u32));
		v16 = i9c5f41e028bc8e44(cx, fp.wrapping_add(4608), v2, a0, v14, ((a3 & 1023u32)), 1u32);
		v17 = (v16 as u32);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 < v22)) {
			v38 = v17;
			break 'b3;
		} else {
			v26 = ie12e0ebf3c4de3f1(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, a3);
			v27 = (v26 as u32);
			v28 = v17.wrapping_sub(v22);
			v33 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v36 = v22.wrapping_add(v28.wrapping_mul(v33)).wrapping_add(v27);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `claim`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia288e0eaed13e103(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v25 = and_r(v22, splat(((!a3.wrapping_sub(1u32))) as u32));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 2]));
			v29 = i4226138c877007b4(cx, fp.wrapping_add(2560), v17, a0, a1, add64(v26, splat64(((a2 as u64)) as u64)));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let mut b = bits(&v35); let mut o = [0; 8]; if b != 0 { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v25, splat(a2 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `drop_parts_header_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia2b360cc0f831125(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(20480), v6);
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
				v60 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v52, v58);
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
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_places_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia334bc0b3b81a770(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v6: R<2>;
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
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v128: R<4>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: R<4>;
	let mut v169: R<4>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v186: R<4>;
	let mut v188: R<4>;
	let mut v190: R<2>;
	let mut v191: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<4>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v207: R<4>;
	let mut v209: R<4>;
	let mut v214: R<4>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v220: R<4>;
	let mut v223: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v231: R<4>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(128000), v6);
	v59 = (fp as u64).wrapping_add(144896);
	core::ptr::copy((v59 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = ia215259217eebe44(cx, fp.wrapping_add(128000), v6, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i6506bd37c82c5674(cx, fp.wrapping_add(128000), v6, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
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
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 216);
					v109 = fla((fp as u64).wrapping_add(26880), 216);
					ibe8b6f02b109bb1b(cx, fp.wrapping_add(128000), v105, v56, v70, v73, true);
					v111 = fla((fp as u64).wrapping_add(147968), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(147968), &v105, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(147968), &v105, 216);
					v115 = ld_u64(((fp as u64).wrapping_add(26880).wrapping_add(184u64)) as *const u8, iota(0), 216);
					v117 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v118 = fla((fp as u64).wrapping_add(33792), 64);
					v119 = v70.wrapping_add(4u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = if4d177b29973b08b(cx, fp.wrapping_add(128000), v105, v56, v120);
					v122 = fla((fp as u64).wrapping_add(35840), 64);
					i21153c6e1143428c(cx, fp.wrapping_add(128000), v105, v121, v117);
					v124 = fla((fp as u64).wrapping_add(131072), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(131072), &v105, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(131072), &v105, 64);
					v128 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v129 = (((v119 as u64)) as *const u32).read_unaligned();
					v130 = if4d177b29973b08b(cx, fp.wrapping_add(128000), v105, v56, v129);
					v131 = fla((fp as u64).wrapping_add(38144), 104);
					v133 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v134 = if4d177b29973b08b(cx, fp.wrapping_add(128000), v105, v56, v133);
					v135 = fla((fp as u64).wrapping_add(128000), 64);
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v137 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v139 = lda_u32_o(add64(v137, splat64(4u64 as u64)), v105);
					v140 = fla((fp as u64).wrapping_add(41472), 104);
					i99e211817eeed7d0(cx, fp.wrapping_add(128000), v105, splat64(v134 as u64), v108, v139);
					v142 = fla((fp as u64).wrapping_add(154112), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(154112), &v105, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(154112), &v105, 104);
					v146 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v148 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v150 = lda_u32_o(add64(v128, splat64(36u64 as u64)), v105);
					v152 = cne_r(v150, splat(0u32 as u32));
					v153 = bic_r(v105, v152);
					v154 = bsl_r(v153, v146, v148);
					v155 = i10104a0b6152b040(cx, fp.wrapping_add(128000), v105, v115);
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v157 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v159 = lda_u32_o(add64(v157, splat64(4u64 as u64)), v105);
					v162 = clt_r(v96, mul_r(v155, v159));
					v163 = and_r(v105, v162);
					v164 = any(&v163);
					if v164 {
						v167 = fla((fp as u64).wrapping_add(45056), 480);
						ic159582c52ee08dd(cx, fp.wrapping_add(128000), v163, v108, splat64(v130 as u64));
						v169 = fla((fp as u64).wrapping_add(165376), 480);
						cpyb((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(165376), &v163, 480);
						id99fe8c12645713a(cx, fp.wrapping_add(128000), v163, v108, splat64(v130 as u64), v167, v96);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v175 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v177 = lda_u32_o(add64(v175, splat64(0u64 as u64)), v105);
					v179 = clt_r(v96, v177);
					v180 = and_r(v105, v179);
					v181 = any(&v180);
					if v181 {
						i7321db13b84ef8c1(cx, fp.wrapping_add(128000), v180, v108, v118, splat64(v130 as u64), v96);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v186 = fla((fp as u64).wrapping_add(60416), 216);
					i9a10bee460ee146e(cx, fp.wrapping_add(128000), v105, v108);
					v188 = fla((fp as u64).wrapping_add(143872), 216);
					cpyb((fp as u64).wrapping_add(60416), (fp as u64).wrapping_add(143872), &v105, 216);
					v190 = ld_u32(((fp as u64).wrapping_add(60416)) as *const u8, iota(0), 216);
					v191 = fla((fp as u64).wrapping_add(67328), 216);
					i9a10bee460ee146e(cx, fp.wrapping_add(128000), v105, v108);
					cpyb((fp as u64).wrapping_add(67328), (fp as u64).wrapping_add(143872), &v105, 216);
					v195 = ld_u32(((fp as u64).wrapping_add(67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v196 = add_r(v190, v195);
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v198 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v200 = lda_u32_o(add64(v198, splat64(4u64 as u64)), v105);
					v203 = clt_r(v96, mul_r(v196, v200));
					v204 = and_r(v105, v203);
					v205 = any(&v204);
					if v205 {
						v207 = fla((fp as u64).wrapping_add(74240), 480);
						ic159582c52ee08dd(cx, fp.wrapping_add(128000), v204, v108, splat64(v130 as u64));
						v209 = fla((fp as u64).wrapping_add(165376), 480);
						cpyb((fp as u64).wrapping_add(74240), (fp as u64).wrapping_add(165376), &v204, 480);
						i366e3b1f41ba2680(cx, fp.wrapping_add(128000), v204, splat64(v130 as u64), v131, v207, v154, v96);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v214 = fla((fp as u64).wrapping_add(89600), 216);
				i9a10bee460ee146e(cx, fp.wrapping_add(128000), v105, v108);
				cpyb((fp as u64).wrapping_add(89600), (fp as u64).wrapping_add(143872), &v105, 216);
				v217 = ld_u32(((fp as u64).wrapping_add(89600)) as *const u8, iota(0), 216);
				v218 = fla((fp as u64).wrapping_add(96512), 480);
				ic159582c52ee08dd(cx, fp.wrapping_add(128000), v105, v108, splat64(v130 as u64));
				v220 = fla((fp as u64).wrapping_add(165376), 480);
				cpyb((fp as u64).wrapping_add(96512), (fp as u64).wrapping_add(165376), &v105, 480);
				v223 = ld_u32(((fp as u64).wrapping_add(96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
				v227 = clt_r(v96, mul_r(v217, add_r(v223, splat(1u32 as u32))));
				v228 = and_r(v105, v227);
				v229 = any(&v228);
				if v229 {
					v231 = fla((fp as u64).wrapping_add(111872), 480);
					ic159582c52ee08dd(cx, fp.wrapping_add(128000), v228, v108, splat64(v130 as u64));
					cpyb((fp as u64).wrapping_add(111872), (fp as u64).wrapping_add(165376), &v228, 480);
					id7b55c7193b27831(cx, fp.wrapping_add(128000), v228, splat64(v130 as u64), v131, v231, v154, v96);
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

/// `probe_bound`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia35b27564c43230b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v11: R<2>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v38: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: u64;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v77: R<4>;
	let mut v81: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v141: R<4>;
	let mut v149: R<4>;
	let mut v152: R<4>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v247: R<4>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v164: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v189: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v191: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v272: R<4>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v192: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v210: R<4>;
	let mut v212: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v220: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v229: R<4>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v297: bool;
	let mut v236: R<2>;
	let mut v244: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v319: R<4>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v335: R<2>;
	let mut v348: bool;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v396: R<4>;
	let mut v398: R<4>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<4>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v409: u32;
	let mut v410: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v371: bool;
	let mut v411: bool;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: bool;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v413: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v423: R<4>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v436: R<2>;
	let mut v437: u32;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v448: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: bool;
	let mut v441: R<2>;
	let mut v504: R<4>;
	let mut v508: R<4>;
	let mut v510: R<4>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v517: R<2>;
	let mut v456: R<4>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v463: R<4>;
	let mut v465: u64;
	let mut v470: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v527: R<4>;
	let mut v528: R<4>;
	let mut v529: R<4>;
	let mut v530: u64;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: bool;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<4>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v552: R<2>;
	let mut v553: u32;
	let mut v554: R<2>;
	let mut v473: u32;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v480: R<2>;
	let mut v483: R<2>;
	let mut v538: R<4>;
	let mut v542: R<4>;
	let mut v555: bool;
	let mut v546: R<4>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v550: R<2>;
	let mut v565: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: bool;
	let mut v557: R<2>;
	let mut v485: u32;
	let mut v573: R<4>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v583: R<2>;
	let mut v586: R<2>;
	let mut v587: u32;
	let mut v588: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v563: R<2>;
	let mut v589: bool;
	let mut v598: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: bool;
	let mut v591: R<2>;
	let mut v606: R<4>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v613: R<4>;
	let mut v615: u64;
	let mut v620: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: bool;
	let mut v623: u32;
	let mut v630: R<2>;
	let mut v631: u32;
	let mut v632: R<4>;
	let mut v628: R<2>;
	let mut v633: bool;
	let mut v640: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v635: R<4>;
	let mut v656: u32;
	let mut v647: R<4>;
	let mut v649: R<4>;
	let mut v650: R<4>;
	let mut v636: R<4>;
	let mut v638: R<2>;
	let mut v653: u32;
	v11 = k;
	v32 = 0u32;
	v33 = 0u64;
	v38 = false;
	v43 = 0u64;
	v45 = lda_u32(add64(a0, splat64(308u64 as u64)), v11);
	(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v11, v45, splat64(v43 as u64), splat64(v43 as u64), splat64(v43 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v38 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		v59 = any(&v47);
		if v59 {
			v62 = cne_r(v48, splat(4294967295u32 as u32));
			v63 = and_r(v47, v62);
			v64 = any(&v63);
			if v64 {
				'b8: {
					v67 = fla((fp as u64).wrapping_add(768), 80);
					v68 = fla((fp as u64).wrapping_add(3328), 80);
					v69 = (l64(a0)[first(&v63) & 7] as u64);
					v71 = eq64(a0, splat64(v69 as u64));
					v72 = bic_r(v63, v71);
					v73 = any(&v72);
					if v73 {
						i076be9ed149cb9ff(cx, fp.wrapping_add(9728), v63, a0, v48);
						v77 = fla((fp as u64).wrapping_add(18432), 80);
						cpyb((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(18432), &v63, 80);
						break 'b8;
					} else {
						ib456cca0e4dcbdbf(cx, fp.wrapping_add(9728), v63, v69, v48);
						v81 = fla((fp as u64).wrapping_add(18432), 80);
						cpyb((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(18432), &v63, 80);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(3328), &v63, 80);
				v86 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(0u64)) as *const u8, iota(0), 80);
				v88 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(24u64)) as *const u8, iota(0), 80);
				v90 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(32u64)) as *const u8, iota(0), 80);
				v92 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(40u64)) as *const u8, iota(0), 80);
				v94 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v96 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v98 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v100 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(56u64)) as *const u8, iota(0), 80);
				v102 = cne_r(ld_u8(((fp as u64).wrapping_add(3328).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
				v103 = bsl_w(v63, v86, v49);
				v104 = bsl_w(v63, v88, v50);
				v105 = bsl_w(v63, v90, v51);
				v106 = bsl_r(v63, v92, v52);
				v107 = bsl_r(v63, v94, v53);
				v108 = bsl_r(v63, v96, v54);
				v109 = bsl_r(v63, v98, v55);
				v110 = bsl_r(v63, v100, v56);
				v111 = bsl_r(v63, v102, v57);
				v112 = sub_r(v108, v107);
				cpy(l64(add64(a0, splat64(184u64 as u64))), at((fp as u64).wrapping_add(3328), iota(0), 80), &v63, 80);
				v116 = ceq_r(v112, splat(0u32 as u32));
				v117 = and_r(v63, v116);
				v118 = bic_r(v63, v117);
				v119 = any(&v118);
				if v119 {
					'b15: {
						v121 = v111;
						v122 = and_r(v118, v121);
						v123 = any(&v122);
						if v123 {
							'b16: {
								v126 = add64(a0, splat64(304u64 as u64));
								v127 = lda_u32(v126, v122);
								v129 = cne_r(v127, splat(0u32 as u32));
								v130 = and_r(v122, v129);
								v131 = bic_r(v122, v129);
								v132 = any(&v130);
								if v132 {
									v141 = lda_u64(add64(a0, splat64(280u64 as u64)), v130);
									v149 = lda_u64(add64(v103, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(shr64(v141, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v130);
									v152 = v149;
									break 'b16;
								} else {
									v152 = splat64(v33 as u64);
									break 'b16;
								}
							}
							v153 = bsl_w(v131, splat64(0u64 as u64), v152);
							v155 = eq64(v153, splat64(0u64 as u64));
							v156 = and_r(v122, v155);
							v158 = bsl_r(v156, add_r(v58, v112), v58);
							v159 = orr_r(v117, v156);
							v160 = bic_r(v122, v159);
							v161 = any(&v160);
							if v161 {
								v164 = lda_u32(add64(v103, splat64(632u64 as u64)), v160);
								v171 = mul64(shr64(add64(add64(v153, mul64(splat64(4u64 as u64), add64(cat_w(v164, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v172 = i3275367ae6c266f9(cx, fp.wrapping_add(9728), v160, a0, 0u32);
								v183 = lda_u32(add64(v103, add64(v153, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<2, 4>(shr64(mul64(v172, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v164)), R([vdupq_n_u32(0); 2])))), v160);
								(v186, v187, v188) = (v160, v183, v158);
								'l23: loop {
									'b31: {
										v189 = any(&v186);
										if v189 {
											v195 = cne_r(v187, splat(0u32 as u32));
											v196 = and_r(v186, v195);
											v197 = any(&v196);
											if v197 {
												'b40: {
													v201 = sub_r(add_r(v107, v187), splat(1u32 as u32));
													v202 = lda_u32(v126, v196);
													v203 = iec9cdc33d3ead374(cx, fp.wrapping_add(9728), v196, a0, v67, v201, v202);
													v204 = ceq_r(v203, splat((0i64 as i32) as u32));
													v205 = v204;
													v206 = and_r(v196, v205);
													v207 = any(&v206);
													if v207 {
														'b42: {
															v210 = fla((fp as u64).wrapping_add(9984), 80);
															cpyb((fp as u64).wrapping_add(9984), (fp as u64).wrapping_add(768), &v206, 80);
															v212 = add64(a0, splat64(352u64 as u64));
															v213 = lda_u32(v212, v206);
															v214 = cne_r(v213, splat(4294967295u32 as u32));
															v215 = v214;
															v216 = and_r(v206, v215);
															v217 = any(&v216);
															if v217 {
																v226 = lda_u32(v212, v216);
																v227 = i74bd6b5b7d04d110(cx, fp.wrapping_add(13312), v216, v210, v201, v226);
																v229 = lda_u64(add64(a0, splat64(360u64 as u64)), v216);
																v231 = bsl_r(v216, ge64s(v227, v229), v214);
																v234 = v231;
																break 'b42;
															} else {
																v234 = v214;
																break 'b42;
															}
														}
														v236 = bsl_r(v206, ceq_r(v234, R([vdupq_n_u32(0); 2])), v204);
														v220 = v236;
														break 'b40;
													} else {
														v220 = v204;
														break 'b40;
													}
												}
												v221 = v220;
												v222 = and_r(v196, v221);
												v224 = bsl_r(v222, add_r(v188, splat(1u32 as u32)), v188);
												if v197 {
													v244 = lda_u32(add64(v103, add64(v171, cat_w(mul_r(splat(4u32 as u32), sub_r(v187, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])))), v196);
													(v186, v187, v188) = (v196, v244, v224);
													continue 'l23;
												} else {
													v191 = v224;
													break 'b31;
												}
											} else {
												v191 = v188;
												break 'b31;
											}
										} else {
											v191 = v188;
											break 'b31;
										}
									}
									v192 = orr_r(v159, v160);
									(v135, v136) = (v192, v191);
									break 'b15;
								}
							} else {
								(v135, v136) = (v159, v158);
								break 'b15;
							}
						} else {
							(v135, v136) = (v117, v58);
							break 'b15;
						}
					}
					v137 = bic_r(v118, v135);
					v138 = any(&v137);
					if v138 {
						'b24: {
							v247 = add64(a0, splat64(304u64 as u64));
							v248 = lda_u32(v247, v137);
							v249 = cne_r(v248, splat(0u32 as u32));
							v250 = v249;
							v251 = and_r(v137, v250);
							v252 = any(&v251);
							if v252 {
								v255 = i712c1506c1d14e14(cx, fp.wrapping_add(9728), v251, a0, v48);
								v257 = bsl_r(v251, ceq_r(v255, R([vdupq_n_u32(0); 2])), v249);
								v260 = v257;
								break 'b24;
							} else {
								v260 = v249;
								break 'b24;
							}
						}
						v261 = v260;
						v262 = and_r(v137, v261);
						v263 = orr_r(v135, v262);
						v264 = bic_r(v137, v263);
						v265 = any(&v264);
						if v265 {
							v267 = id6f48dbcbbeb09c9(cx, fp.wrapping_add(9728), v264, a0, v67);
							v268 = v267;
							v269 = and_r(v264, v268);
							v270 = add64(a0, splat64(332u64 as u64));
							v271 = lda_u32(v270, v269);
							v272 = add64(a0, splat64(328u64 as u64));
							v273 = lda_u32(v272, v269);
							v276 = bsl_r(v269, add_r(v136, sub_r(v271, v273)), v136);
							v277 = orr_r(v263, v269);
							v278 = bic_r(v264, v277);
							v279 = any(&v278);
							if v279 {
								v282 = lda_u32(v247, v278);
								v284 = ceq_r(v282, splat(0u32 as u32));
								v285 = and_r(v278, v284);
								v287 = bsl_r(v285, add_r(v276, v112), v276);
								v288 = orr_r(v277, v285);
								v289 = bic_r(v278, v288);
								v290 = any(&v289);
								if v290 {
									(v295, v296) = (v289, splat(0u32 as u32));
									'l41: loop {
										'b49: {
											v297 = any(&v295);
											if v297 {
												'b50: {
													v305 = lda_u32(v247, v295);
													v306 = clt_r(v296, v305);
													v308 = and_r(v306, clt_r(v296, v110));
													v309 = v308;
													v310 = and_r(v295, v309);
													v311 = any(&v310);
													if v311 {
														v316 = lda_u8(add64(v104, cat_w(v296, R([vdupq_n_u32(0); 2]))), v310);
														v317 = v316;
														v319 = lda_u64(add64(a0, splat64(280u64 as u64)), v310);
														v326 = bsl_r(v310, ceq_r(v317, and_r((lo::<2, 4>(shrv64(v319, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v296), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v308);
														v329 = v326;
														break 'b50;
													} else {
														v329 = v308;
														break 'b50;
													}
												}
												v330 = v329;
												v331 = and_r(v295, v330);
												v332 = any(&v331);
												if v332 {
													v335 = bsl_r(v331, add_r(v296, splat(1u32 as u32)), v296);
													(v295, v296) = (v331, v335);
													continue 'l41;
												} else {
													break 'b49;
												}
											} else {
												break 'b49;
											}
										}
										'b56: {
											v299 = lda_u32(v247, v289);
											v301 = ceq_r(v296, v299);
											v302 = and_r(v289, v301);
											v303 = any(&v302);
											if v303 {
												(v345, v346, v347) = (v302, v107, v108);
												'l55: loop {
													'b63: {
														v348 = any(&v345);
														if v348 {
															v351 = clt_r(v346, v347);
															v352 = and_r(v345, v351);
															v353 = any(&v352);
															if v353 {
																v357 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v346, v347).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																v358 = iec9cdc33d3ead374(cx, fp.wrapping_add(9728), v352, a0, v67, v357, v296);
																v360 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v358.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
																v361 = and_r(v352, v360);
																v362 = bic_r(v352, v360);
																v364 = bsl_r(v361, add_r(v357, splat(1u32 as u32)), v346);
																v365 = bsl_r(v362, v357, v347);
																(v345, v346, v347) = (v352, v364, v365);
																continue 'l55;
															} else {
																(v368, v369, v370) = (v302, v346, v108);
																break 'b63;
															}
														} else {
															(v368, v369, v370) = (v302, v346, v108);
															break 'b63;
														}
													}
													'l63: loop {
														'b71: {
															v371 = any(&v368);
															if v371 {
																v379 = clt_r(v369, v370);
																v380 = and_r(v368, v379);
																v381 = any(&v380);
																if v381 {
																	v385 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v369, v370).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																	v386 = iec9cdc33d3ead374(cx, fp.wrapping_add(9728), v380, a0, v67, v385, v296);
																	v388 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v386.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
																	v389 = and_r(v380, v388);
																	v390 = bic_r(v380, v388);
																	v392 = bsl_r(v389, add_r(v385, splat(1u32 as u32)), v369);
																	v393 = bsl_r(v390, v385, v370);
																	(v368, v369, v370) = (v380, v392, v393);
																	continue 'l63;
																} else {
																	break 'b71;
																}
															} else {
																break 'b71;
															}
														}
														v375 = bsl_r(v302, add_r(v287, sub_r(v369, v346)), v287);
														v376 = orr_r(v288, v302);
														(v340, v341) = (v376, v375);
														break 'b56;
													}
												}
											} else {
												(v340, v341) = (v288, v287);
												break 'b56;
											}
										}
										v342 = bic_r(v289, v340);
										v343 = any(&v342);
										if v343 {
											v396 = fla((fp as u64).wrapping_add(9728), 80);
											cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(768), &v342, 80);
											v398 = fla((fp as u64).wrapping_add(9792), 80);
											v399 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
											v400 = v399;
											v401 = bic_r(v342, v400);
											v402 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
											v404 = lda_u32(add64(v402, splat64(36u64 as u64)), v401);
											v405 = bsl_r(v401, v404, splat(0u32 as u32));
											(v408, v409, v410) = (v342, 0u32, splat(4294967295u32 as u32));
											'l64: loop {
												'b74: {
													v411 = any(&v408);
													if v411 {
														v415 = clt_r(splat(v409 as u32), v405);
														v418 = and_r(v415, ceq_r(v410, splat(4294967295u32 as u32)));
														v419 = and_r(v408, v418);
														v420 = any(&v419);
														if v420 {
															v423 = ic20a5ce629f1123d(cx, fp.wrapping_add(9728), v419, v67, v409);
															v425 = lda_u32(add64(v423, splat64(4u64 as u64)), v419);
															v426 = ceq_r(v425, splat(2u32 as u32));
															v427 = v426;
															v428 = and_r(v419, v427);
															v430 = lda_u32(add64(v423, splat64(0u64 as u64)), v428);
															v431 = lda_u32(v247, v428);
															v433 = and_r(v426, cge_r(v430, v431));
															(v436, v437, v438) = (v419, 0u32, v433);
															'l75: loop {
																'b84: {
																	v439 = any(&v436);
																	if v439 {
																		v448 = lda_u32(v247, v436);
																		v451 = and_r(clt_r(splat(v437 as u32), v448), v438);
																		v452 = and_r(v436, v451);
																		v453 = any(&v452);
																		if v453 {
																			v456 = add64(v423, splat64(8u64 as u64));
																			v460 = lda_u16(add64(v456, splat64(((2u32.wrapping_mul(v437) as u64)) as u64)), v452);
																			v461 = v460;
																			v463 = lda_u64(add64(a0, splat64(280u64 as u64)), v452);
																			v465 = (4u32.wrapping_mul(v437) as u64);
																			v470 = bsl_r(v452, ceq_r(v461, and_r((lo::<2, 4>(shr64(v463, (v465 as u32) % 64))), splat(15u32 as u32))), v438);
																			if v453 {
																				v473 = v437.wrapping_add(1u32);
																				(v436, v437, v438) = (v452, v473, v470);
																				continue 'l75;
																			} else {
																				v441 = v470;
																				break 'b84;
																			}
																		} else {
																			v441 = v438;
																			break 'b84;
																		}
																	} else {
																		v441 = v438;
																		break 'b84;
																	}
																}
																'b95: {
																	v443 = ceq_r(v441, R([vdupq_n_u32(0); 2]));
																	v444 = and_r(v419, v443);
																	v445 = bic_r(v419, v444);
																	v446 = any(&v445);
																	if v446 {
																		i5c5cafb811f4ba5b(cx, fp.wrapping_add(9728), v445, a0, v423);
																		v477 = lda_u32(v270, v445);
																		v478 = lda_u32(v272, v445);
																		v480 = bsl_r(v445, sub_r(v477, v478), v410);
																		v483 = v480;
																		break 'b95;
																	} else {
																		v483 = v410;
																		break 'b95;
																	}
																}
																if v420 {
																	v485 = v409.wrapping_add(1u32);
																	(v408, v409, v410) = (v419, v485, v483);
																	continue 'l64;
																} else {
																	v413 = v483;
																	break 'b74;
																}
															}
														} else {
															v413 = v410;
															break 'b74;
														}
													} else {
														v413 = v410;
														break 'b74;
													}
												}
												if v343 {
													'b87: {
														v488 = ceq_r(v413, splat(4294967295u32 as u32));
														v489 = v488;
														v490 = and_r(v342, v489);
														v491 = lda_u32(v247, v490);
														v493 = and_r(v488, ceq_r(v491, splat(1u32 as u32)));
														v495 = and_r(v493, ne64(v105, splat64(0u64 as u64)));
														v498 = and_r(v495, cne_r(v106, splat(2u32 as u32)));
														v499 = and_r(v342, v498);
														v500 = any(&v499);
														if v500 {
															v504 = lda_u64(add64(a0, splat64(280u64 as u64)), v499);
															v508 = i2859f4fe16c9440d(cx, fp.wrapping_add(9728), v499, v105, and_r((lo::<2, 4>(shr64(v504, (0u64 as u32) % 64))), splat(15u32 as u32)));
															v510 = v508;
															v512 = ne64(v510, splat64(0u64 as u64));
															v513 = and_r(v499, v512);
															v514 = any(&v513);
															if v514 {
																'b96: {
																	v527 = fla((fp as u64).wrapping_add(8192), 4);
																	v528 = i3275367ae6c266f9(cx, fp.wrapping_add(9728), v513, a0, 0u32);
																	v529 = fla((fp as u64).wrapping_add(8448), 4);
																	v530 = (l64(v510)[first(&v513) & 7] as u64);
																	v532 = eq64(v510, splat64(v530 as u64));
																	v533 = bic_r(v513, v532);
																	v534 = any(&v533);
																	if v534 {
																		ide2cbf0e76d6c352(cx, fp.wrapping_add(9728), v513, v510, v528);
																		v538 = fla((fp as u64).wrapping_add(11264), 4);
																		cpyw((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(11264), &v513, 8);
																		break 'b96;
																	} else {
																		ic974e9e0a825c518(cx, fp.wrapping_add(9728), v513, v530, v528);
																		v542 = fla((fp as u64).wrapping_add(11264), 4);
																		cpyw((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(11264), &v513, 8);
																		break 'b96;
																	}
																}
																cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(8448), &v513, 8);
																v546 = fla((fp as u64).wrapping_add(8320), 4);
																v547 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																v548 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																v550 = bsl_r(v513, sub_r(v547, v548), v413);
																v517 = v550;
																break 'b87;
															} else {
																v517 = v413;
																break 'b87;
															}
														} else {
															v517 = v413;
															break 'b87;
														}
													}
													cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(768), &v342, 80);
													v519 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
													v520 = v519;
													v521 = bic_r(v342, v520);
													v522 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
													v524 = lda_u32(add64(v522, splat64(36u64 as u64)), v521);
													v525 = bsl_r(v521, v524, splat(0u32 as u32));
													(v552, v553, v554) = (v342, 0u32, v517);
													'l94: loop {
														'b103: {
															v555 = any(&v552);
															if v555 {
																v565 = clt_r(splat(v553 as u32), v525);
																v568 = and_r(v565, ceq_r(v554, splat(4294967295u32 as u32)));
																v569 = and_r(v552, v568);
																v570 = any(&v569);
																if v570 {
																	v573 = ic20a5ce629f1123d(cx, fp.wrapping_add(9728), v569, v67, v553);
																	v575 = lda_u32(add64(v573, splat64(4u64 as u64)), v569);
																	v576 = ceq_r(v575, splat(0u32 as u32));
																	v577 = v576;
																	v578 = and_r(v569, v577);
																	v580 = lda_u32(add64(v573, splat64(0u64 as u64)), v578);
																	v581 = lda_u32(v247, v578);
																	v583 = and_r(v576, ceq_r(v580, v581));
																	(v586, v587, v588) = (v569, 0u32, v583);
																	'l104: loop {
																		'b109: {
																			v589 = any(&v586);
																			if v589 {
																				v598 = lda_u32(v247, v586);
																				v601 = and_r(clt_r(splat(v587 as u32), v598), v588);
																				v602 = and_r(v586, v601);
																				v603 = any(&v602);
																				if v603 {
																					v606 = add64(v573, splat64(8u64 as u64));
																					v610 = lda_u16(add64(v606, splat64(((2u32.wrapping_mul(v587) as u64)) as u64)), v602);
																					v611 = v610;
																					v613 = lda_u64(add64(a0, splat64(280u64 as u64)), v602);
																					v615 = (4u32.wrapping_mul(v587) as u64);
																					v620 = bsl_r(v602, ceq_r(v611, and_r((lo::<2, 4>(shr64(v613, (v615 as u32) % 64))), splat(15u32 as u32))), v588);
																					if v603 {
																						v623 = v587.wrapping_add(1u32);
																						(v586, v587, v588) = (v602, v623, v620);
																						continue 'l104;
																					} else {
																						v591 = v620;
																						break 'b109;
																					}
																				} else {
																					v591 = v588;
																					break 'b109;
																				}
																			} else {
																				v591 = v588;
																				break 'b109;
																			}
																		}
																		'b115: {
																			v593 = ceq_r(v591, R([vdupq_n_u32(0); 2]));
																			v594 = and_r(v569, v593);
																			v595 = bic_r(v569, v594);
																			v596 = any(&v595);
																			if v596 {
																				(v630, v631, v632) = (v595, 0u32, splat64(2611923443488327891u64 as u64));
																				'l114: loop {
																					'b122: {
																						v633 = any(&v630);
																						if v633 {
																							v640 = lda_u32(v247, v630);
																							v642 = clt_r(splat(v631 as u32), v640);
																							v643 = and_r(v630, v642);
																							v644 = any(&v643);
																							if v644 {
																								v647 = i3275367ae6c266f9(cx, fp.wrapping_add(9728), v643, a0, v631);
																								v649 = i39677bf322b423d6(cx, fp.wrapping_add(9728), v643, v103, 0u32, v632, v647);
																								v650 = bsl_w(v643, v649, v632);
																								if v644 {
																									v653 = v631.wrapping_add(1u32);
																									(v630, v631, v632) = (v643, v653, v650);
																									continue 'l114;
																								} else {
																									v635 = v650;
																									break 'b122;
																								}
																							} else {
																								v635 = v632;
																								break 'b122;
																							}
																						} else {
																							v635 = v632;
																							break 'b122;
																						}
																					}
																					v636 = i9e3177730ae5fc3d(cx, fp.wrapping_add(9728), v595, v103, 0u32, v553, v635);
																					v638 = bsl_r(v595, (lo::<2, 4>(v636)), v554);
																					v628 = v638;
																					break 'b115;
																				}
																			} else {
																				v628 = v554;
																				break 'b115;
																			}
																		}
																		if v570 {
																			v656 = v553.wrapping_add(1u32);
																			(v552, v553, v554) = (v569, v656, v628);
																			continue 'l94;
																		} else {
																			v557 = v628;
																			break 'b103;
																		}
																	}
																} else {
																	v557 = v554;
																	break 'b103;
																}
															} else {
																v557 = v554;
																break 'b103;
															}
														}
														v559 = ceq_r(v557, splat(4294967295u32 as u32));
														v560 = bic_r(v342, v559);
														v563 = bsl_r(v342, add_r(v341, bsl_r(v560, v557, v112)), v341);
														(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v563);
														continue 'l1;
													}
												} else {
													(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v341);
													continue 'l1;
												}
											}
										} else {
											(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v341);
											continue 'l1;
										}
									}
								} else {
									(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v287);
									continue 'l1;
								}
							} else {
								(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v276);
								continue 'l1;
							}
						} else {
							(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v136);
							continue 'l1;
						}
					} else {
						(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v136);
						continue 'l1;
					}
				} else {
					(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v58);
					continue 'l1;
				}
			} else {
				return v58;
			}
		} else {
			return v58;
		}
	}
}

