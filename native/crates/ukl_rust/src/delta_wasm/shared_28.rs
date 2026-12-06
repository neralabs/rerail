//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `po_price`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6219cc7699baf35d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v24: R<4>;
	let mut v282: u64;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v277: u64;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: R<2>;
	let mut v89: R<4>;
	let mut v93: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<4>;
	let mut v278: u64;
	let mut v124: R<4>;
	let mut v279: u64;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v142: u64;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: R<2>;
	let mut v159: R<4>;
	let mut v163: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<4>;
	let mut v280: u64;
	let mut v181: R<4>;
	let mut v183: R<4>;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v215: R<2>;
	let mut v218: R<4>;
	let mut v221: R<2>;
	let mut v223: R<4>;
	let mut v224: R<4>;
	let mut v284: u64;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v240: R<4>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v247: R<4>;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v258: R<2>;
	let mut v262: R<4>;
	let mut v263: R<4>;
	let mut v266: R<4>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	'b5: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v24 = fla((fp as u64).wrapping_add(9472), 4);
		v282 = (fp as u64).wrapping_add(9472);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v26 = fla((fp as u64).wrapping_add(9728), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v28 = fla((fp as u64).wrapping_add(9984), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v30 = fla((fp as u64).wrapping_add(10240), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v32 = fla((fp as u64).wrapping_add(10496), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v34 = fla((fp as u64).wrapping_add(10752), 4);
		{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v36 = fla((fp as u64).wrapping_add(10880), 4);
		{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v38 = icc529dcf64e624b5(cx, fp.wrapping_add(15872), v2, a0, a1, a2);
		v39 = fla((fp as u64).wrapping_add(11264), 4);
		v277 = (fp as u64).wrapping_add(11264);
		v40 = i2f85f06629e0e3ca(cx, fp.wrapping_add(15872), v2, a0, a1, a2, a3, v277);
		v41 = add64(a1, splat64(16u64 as u64));
		v42 = lda_u64(v41, v2);
		v43 = add64(a1, splat64(56u64 as u64));
		v44 = lda_u32(v43, v2);
		v45 = add_r(v44, splat(1448u32 as u32));
		v50 = lda_u32_o(add64(v42, cat_w(add_r(v45, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v2);
		v51 = ceq_r(v50, v40);
		v52 = lda_u64(v41, v2);
		v53 = lda_u32(v43, v2);
		v54 = add_r(v53, splat(936u32 as u32));
		v59 = lda_u64_o(add64(v52, cat_w(add_r(v54, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v2);
		v60 = i1163702a40fbd860(cx, fp.wrapping_add(15872), v2, a0, a1, a2);
		v61 = ceq_r(v60, R([vdupq_n_u32(0); 2]));
		v62 = v61;
		v63 = and_r(v2, v62);
		v64 = any(&v63);
		if v64 {
			'b6: {
				v66 = lda_u64(a1, v63);
				v68 = lda_u32(add64(a0, splat64(180u64 as u64)), v63);
				v70 = lda_u64(add64(a1, splat64(24u64 as u64)), v63);
				v72 = lda_u64(add64(a1, splat64(32u64 as u64)), v63);
				v73 = icbb79ff6a9781c9b(cx, fp.wrapping_add(25600), v63, a0, v70, v72, a2);
				v74 = ice5c53a057b9ff1e(cx, fp.wrapping_add(35328), v63, a0, v68, v73);
				v75 = fla((fp as u64).wrapping_add(32000), 80);
				v76 = (l64(a0)[first(&v63) & 7] as u64);
				v78 = eq64(a0, splat64(v76 as u64));
				v79 = bic_r(v63, v78);
				v80 = any(&v79);
				if v80 {
					ie17eb43b034c4e90(cx, fp.wrapping_add(35328), v63, a0, v74);
					v89 = fla((fp as u64).wrapping_add(44032), 80);
					cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v63, 80);
					break 'b6;
				} else {
					i80cee7536588d98e(cx, fp.wrapping_add(35328), v63, v76, v74);
					v93 = fla((fp as u64).wrapping_add(44032), 80);
					cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v63, 80);
					break 'b6;
				}
			}
			v96 = i0fdde157ebb648bb(cx, fp.wrapping_add(35328), v63, v75, v73, splat(4u32 as u32));
			v97 = i2062e4fffd7e9367(cx, fp.wrapping_add(15872), v63, v66, v96);
			v98 = bsl_r(v63, v97, v61);
			v83 = v98;
			break 'b5;
		} else {
			v83 = v61;
			break 'b5;
		}
	}
	'b9: {
		v84 = v83;
		v85 = and_r(v2, v84);
		v86 = any(&v85);
		if v86 {
			{ let v = splat(1u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v85, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v101 = v51;
			v102 = and_r(v85, v101);
			v103 = bic_r(v85, v101);
			v105 = lt64(v59, splat64(65536u64 as u64));
			v106 = bic_r(v102, v105);
			{ let v: R<4> = bsl_w(v103, splat64(65536u64 as u64), bsl_w(v106, splat64(65536u64 as u64), v59)); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v85, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v85, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			{ let v = orr_r(bsl_r(v103, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v85, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v113 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
			{ let v: R<4> = v113; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v85, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v85, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v115 = fla((fp as u64).wrapping_add(14336), 4);
			cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v85, 48);
			v119 = v85;
			break 'b9;
		} else {
			v119 = v14;
			break 'b9;
		}
	}
	v120 = bic_r(v2, v119);
	v121 = any(&v120);
	if v121 {
		'b16: {
			v123 = fla((fp as u64).wrapping_add(12544), 4);
			v278 = (fp as u64).wrapping_add(12544);
			v124 = fla((fp as u64).wrapping_add(12800), 4);
			v279 = (fp as u64).wrapping_add(12800);
			v125 = i722fc42f58676295(cx, fp.wrapping_add(15872), v120, a0, a1, a2, v278, v279);
			v126 = ceq_r(v125, splat(4294967295u32 as u32));
			v127 = v126;
			v128 = and_r(v120, v127);
			v129 = any(&v128);
			if v129 {
				'b17: {
					v132 = lda_u64(a1, v128);
					v134 = lda_u32(add64(a0, splat64(180u64 as u64)), v128);
					v136 = lda_u64(add64(a1, splat64(24u64 as u64)), v128);
					v138 = lda_u64(add64(a1, splat64(32u64 as u64)), v128);
					v139 = icbb79ff6a9781c9b(cx, fp.wrapping_add(25600), v128, a0, v136, v138, a2);
					v140 = ice5c53a057b9ff1e(cx, fp.wrapping_add(35328), v128, a0, v134, v139);
					v141 = fla((fp as u64).wrapping_add(32000), 80);
					v142 = (l64(a0)[first(&v128) & 7] as u64);
					v144 = eq64(a0, splat64(v142 as u64));
					v145 = bic_r(v128, v144);
					v146 = any(&v145);
					if v146 {
						ie17eb43b034c4e90(cx, fp.wrapping_add(35328), v128, a0, v140);
						v159 = fla((fp as u64).wrapping_add(44032), 80);
						cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v128, 80);
						break 'b17;
					} else {
						i80cee7536588d98e(cx, fp.wrapping_add(35328), v128, v142, v140);
						v163 = fla((fp as u64).wrapping_add(44032), 80);
						cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v128, 80);
						break 'b17;
					}
				}
				v166 = i0fdde157ebb648bb(cx, fp.wrapping_add(35328), v128, v141, v139, splat(5u32 as u32));
				v167 = icc529dcf64e624b5(cx, fp.wrapping_add(15872), v128, a0, a1, a2);
				v168 = i667364f0b6790664(cx, fp.wrapping_add(15872), v128, v132, v166, v167);
				v170 = bsl_r(v128, cne_r(v168, splat(4294967295u32 as u32)), v126);
				v149 = v170;
				break 'b16;
			} else {
				v149 = v126;
				break 'b16;
			}
		}
		v150 = v149;
		v151 = and_r(v120, v150);
		v152 = fla((fp as u64).wrapping_add(14336), 4);
		cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v151, 48);
		v154 = orr_r(v119, v151);
		v155 = bic_r(v120, v154);
		v156 = any(&v155);
		if v156 {
			'b24: {
				v172 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r))));
				v174 = cne_r(v172, splat(4294967295u32 as u32));
				v175 = and_r(v155, v174);
				v176 = bic_r(v155, v174);
				v177 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r))));
				v178 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r))));
				v179 = bsl_r(v176, v178, v177);
				v180 = fla((fp as u64).wrapping_add(11520), 4);
				v280 = (fp as u64).wrapping_add(11520);
				v181 = i4aceed56bb564fe8(cx, fp.wrapping_add(15872), v155, v38, v40, v280);
				{ let v = splat(1u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v155, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v183 = if40a82ffcf737e58(cx, fp.wrapping_add(15872), v155, a0, v179, 0u64, 0u32);
				{ let v: R<4> = v183; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v155, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v155, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v185 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r))));
				v186 = add64(v24, splat64(1024u64 as u64));
				v187 = i6d8afc90c1b18ede(cx, fp.wrapping_add(15872), v155, a0, v179, v181, v185, v282.wrapping_add(1024u64));
				{ let v: R<4> = v187; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v155, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v155, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v189 = i1163702a40fbd860(cx, fp.wrapping_add(15872), v155, a0, a1, a2);
				v191 = ceq_r(v189, R([vdupq_n_u32(0); 2]));
				v192 = and_r(v155, v191);
				v193 = any(&v192);
				if v193 {
					'b25: {
						{ let v: R<4> = splat64(65536u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v192, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v192, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = splat(5u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v192, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v198 = v51;
						v199 = and_r(v192, v198);
						v200 = any(&v199);
						if v200 {
							v208 = lt64(v59, splat64(65536u64 as u64));
							v209 = bic_r(v199, v208);
							{ let v: R<4> = bsl_w(v209, splat64(65536u64 as u64), v59); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v199, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v199, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							{ let v = splat(7u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v199, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							break 'b25;
						} else {
							break 'b25;
						}
					}
					v215 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r))));
					{ let v = orr_r(v215, splat(128u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v192, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v218 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
					{ let v: R<4> = v218; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v192, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v192, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v192, 48);
					v221 = orr_r(v154, v192);
					v203 = v221;
					break 'b24;
				} else {
					v203 = v154;
					break 'b24;
				}
			}
			v204 = bic_r(v155, v203);
			v205 = any(&v204);
			if v205 {
				'b32: {
					v223 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
					v224 = fla((fp as u64).wrapping_add(13568), 4);
					v284 = (fp as u64).wrapping_add(13568);
					v225 = i8fdadd879dc8f02e(cx, fp.wrapping_add(15872), v204, a0, a1, a2, v179, v40, v223, v284);
					v226 = v51;
					v227 = bic_r(v204, v226);
					{ let v: R<4> = bsl_w(v227, v225, v59); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v204, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v204, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v230 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r))));
					{ let v = bsl_r(v227, v230, splat(7u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v204, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v233 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r))));
					v235 = cne_r(v233, splat(0u32 as u32));
					v236 = and_r(v204, v235);
					v237 = any(&v236);
					if v237 {
						'b33: {
							v240 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
							v242 = lt64(splat64(65536u64 as u64), v240);
							v243 = and_r(v236, v242);
							v244 = any(&v243);
							if v244 {
								{ let v: R<4> = splat64(65536u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v243, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v243, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
								break 'b33;
							} else {
								break 'b33;
							}
						}
						v258 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r))));
						{ let v = orr_r(v258, splat(128u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v236, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						break 'b32;
					} else {
						break 'b32;
					}
				}
				'b36: {
					v247 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
					{ let v: R<4> = v247; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v204, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v204, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v249 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r))));
					v251 = cne_r(v249, splat(0u32 as u32));
					v252 = bic_r(v204, v251);
					v253 = any(&v252);
					if v253 {
						v262 = i51a55a2f0d82420d(cx, fp.wrapping_add(15872), v252, a0, a1, a2, a3, v225);
						v263 = bsl_w(v252, v262, splat64(18446744073709551615u64 as u64));
						v266 = v263;
						break 'b36;
					} else {
						v266 = splat64(18446744073709551615u64 as u64);
						break 'b36;
					}
				}
				'b39: {
					v268 = ne64(v266, splat64(18446744073709551615u64 as u64));
					v269 = and_r(v204, v268);
					v270 = any(&v269);
					if v270 {
						{ let v: R<4> = v266; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v269, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v269, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						break 'b39;
					} else {
						break 'b39;
					}
				}
				cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v204, 48);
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

/// `layer_serves`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6275eda2b9a027f2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v7: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v39: R<2>;
	let mut v55: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v71: u32;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<4>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v157: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v158: bool;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v160: R<2>;
	let mut v176: R<4>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v183: u64;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v193: u32;
	let mut v196: u32;
	'b4: {
		v7 = k;
		v22 = ceq_r(a2, splat(0u32 as u32));
		v23 = and_r(v7, v22);
		v24 = bic_r(v7, v23);
		v25 = any(&v24);
		if v25 {
			v28 = lda_u32(add64(a0, splat64(56u64 as u64)), v24);
			v29 = cle_r(a2, v28);
			(v34, v35, v36) = (v24, 0u32, v29);
			'l3: loop {
				'b9: {
					v37 = any(&v34);
					if v37 {
						v49 = and_r(clt_r(splat(v35 as u32), a2), v36);
						v50 = and_r(v34, v49);
						v51 = any(&v50);
						if v51 {
							v55 = lda_u64(add64(a0, splat64(24u64 as u64)), v50);
							v58 = lda_u8(add64(v55, splat64(((v35 as u64)) as u64)), v50);
							v59 = v58;
							v61 = (4u32.wrapping_mul(v35) as u64);
							v66 = bsl_r(v50, ceq_r(v59, and_r((lo::<2, 4>(shr64(a1, (v61 as u32) % 64))), splat(15u32 as u32))), v36);
							v67 = bic_r(v50, v23);
							v68 = any(&v67);
							if v68 {
								v71 = v35.wrapping_add(1u32);
								(v34, v35, v36) = (v67, v71, v66);
								continue 'l3;
							} else {
								v39 = v66;
								break 'b9;
							}
						} else {
							v39 = v36;
							break 'b9;
						}
					} else {
						v39 = v36;
						break 'b9;
					}
				}
				v40 = v39;
				v41 = and_r(v24, v40);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v43 = orr_r(v23, v41);
				v44 = bic_r(v24, v43);
				v45 = any(&v44);
				if v45 {
					'b16: {
						v74 = ceq_r(a2, splat(1u32 as u32));
						v75 = v74;
						v76 = and_r(v44, v75);
						v77 = add64(a0, splat64(32u64 as u64));
						v78 = lda_u64(v77, v76);
						v80 = and_r(v74, ne64(v78, splat64(0u64 as u64)));
						v81 = v80;
						v82 = and_r(v44, v81);
						v84 = lda_u32(add64(a0, splat64(40u64 as u64)), v82);
						v86 = and_r(v80, cne_r(v84, splat(2u32 as u32)));
						v87 = v86;
						v88 = and_r(v44, v87);
						v89 = any(&v88);
						if v89 {
							v92 = lda_u64(v77, v88);
							v95 = i9d4f360786739392(cx, fp.wrapping_add(5632), v88, v92, and_r((lo::<2, 4>(a1)), splat(15u32 as u32)));
							v97 = bsl_r(v88, ne64(v95, splat64(0u64 as u64)), v86);
							v100 = v97;
							break 'b16;
						} else {
							v100 = v86;
							break 'b16;
						}
					}
					v101 = v100;
					v102 = and_r(v44, v101);
					v103 = bsl_r(v102, splat(if true { u32::MAX } else { 0 }), v42);
					v104 = orr_r(v43, v102);
					v105 = bic_r(v44, v104);
					v106 = any(&v105);
					if v106 {
						v109 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v105), R([vdupq_n_u32(0); 2]));
						v110 = v109;
						v111 = bic_r(v105, v110);
						v112 = lda_u64(a0, v111);
						v114 = lda_u32_o(add64(v112, splat64(36u64 as u64)), v111);
						v115 = bsl_r(v111, v114, splat(0u32 as u32));
						(v118, v119, v120, v121) = (v105, 0u32, v104, v103);
						'l19: loop {
							'b24: {
								v122 = any(&v118);
								if v122 {
									v130 = clt_r(splat(v119 as u32), v115);
									v131 = and_r(v118, v130);
									v132 = any(&v131);
									if v132 {
										v135 = ib737ef52a56dbd2f(cx, fp.wrapping_add(5632), v131, a0, v119);
										v137 = lda_u32(add64(v135, splat64(0u64 as u64)), v131);
										v139 = lda_u32(add64(v135, splat64(4u64 as u64)), v131);
										v140 = ceq_r(v139, splat(2u32 as u32));
										v143 = orr_r(v140, ceq_r(v139, splat(3u32 as u32)));
										v144 = bic_r(v131, v143);
										v146 = and_r(cge_r(v137, a2), splat(1));
										v147 = ceq_r(v139, splat(0u32 as u32));
										v152 = cne_r(bsl_r(v144, and_r(and_r(v147, ceq_r(v137, a2)), splat(1)), v146), R([vdupq_n_u32(0); 2]));
										(v155, v156, v157) = (v131, 0u32, v152);
										'l25: loop {
											'b30: {
												v158 = any(&v155);
												if v158 {
													v171 = and_r(clt_r(splat(v156 as u32), a2), v157);
													v172 = and_r(v155, v171);
													v173 = any(&v172);
													if v173 {
														v176 = add64(v135, splat64(8u64 as u64));
														v180 = lda_u16(add64(v176, splat64(((2u32.wrapping_mul(v156) as u64)) as u64)), v172);
														v181 = v180;
														v183 = (4u32.wrapping_mul(v156) as u64);
														v188 = bsl_r(v172, ceq_r(v181, and_r((lo::<2, 4>(shr64(a1, (v183 as u32) % 64))), splat(15u32 as u32))), v157);
														v189 = bic_r(v172, v120);
														v190 = any(&v189);
														if v190 {
															v193 = v156.wrapping_add(1u32);
															(v155, v156, v157) = (v189, v193, v188);
															continue 'l25;
														} else {
															v160 = v188;
															break 'b30;
														}
													} else {
														v160 = v157;
														break 'b30;
													}
												} else {
													v160 = v157;
													break 'b30;
												}
											}
											v161 = bic_r(v131, v120);
											v162 = v160;
											v163 = and_r(v161, v162);
											v164 = bsl_r(v163, splat(if true { u32::MAX } else { 0 }), v121);
											v165 = orr_r(v120, v163);
											v166 = bic_r(v131, v165);
											v167 = any(&v166);
											if v167 {
												v196 = v119.wrapping_add(1u32);
												(v118, v119, v120, v121) = (v166, v196, v165, v164);
												continue 'l19;
											} else {
												(v124, v125) = (v165, v164);
												break 'b24;
											}
										}
									} else {
										(v124, v125) = (v120, v121);
										break 'b24;
									}
								} else {
									(v124, v125) = (v120, v121);
									break 'b24;
								}
							}
							v126 = bic_r(v105, v124);
							v127 = bsl_r(v126, splat(if false { u32::MAX } else { 0 }), v125);
							v32 = v127;
							break 'b4;
						}
					} else {
						v32 = v103;
						break 'b4;
					}
				} else {
					v32 = v42;
					break 'b4;
				}
			}
		} else {
			v32 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v32;
}

/// `clif_col_at`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i629e6ba3c4ee262a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v68: R<2>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 2]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]));
			v29 = add64(shrv64(v25, and_r(lo::<2, 4>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			v32 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<2, 4>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<2, 4>(shrv64(v38, and_r(lo::<2, 4>(cat_w(v42, R([vdupq_n_u32(0); 2]))), splat(63))));
			v47 = add_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<2, 4>(v38)), v55);
			v63 = lda_u32_o(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = i83febce864605699(cx, fp.wrapping_add(0), v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `seq_b`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i634014faf00374cc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	v0 = k;
	v25 = (((a0 as u64)) as *const u64).read_unaligned();
	v27 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
	v29 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v31 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
	v33 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v35 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
	v37 = ceq_r(a2, splat(0u32 as u32));
	v38 = bic_r(v0, v37);
	v39 = bsl_r(v38, splat(4u32 as u32), splat(3u32 as u32));
	v47 = add_r(add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(add_r(splat(v27 as u32), a1), splat(v31 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
	v50 = ldg_u32_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v0, v47), 1);
	v51 = add_r(v50, a2);
	v57 = add_r(splat(v33 as u32), mul_r(add_r(mul_r(add_r(mul_r(splat(2u32 as u32), a1), a2), splat(v35 as u32)), splat(0u32 as u32)), splat(64u32 as u32)));
	v58 = fla((fp as u64).wrapping_add(5120), 4);
	{ let v = v39; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a2; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v51; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v57; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(64u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	return ;
}

/// `enc_word`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i638351b32ac2e134(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u64, a4: R<2>, a5: R<2>, a6: R<2>) -> R<4> {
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
									v121 = i1660abb4b93bd2c5(cx, fp.wrapping_add(20480), v117, a0, a3, v107);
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
										v233 = i2896af58d3900ed4(cx, fp.wrapping_add(20480), v229, a0, a3, v218);
										v234 = and_r(v229, v192);
										v235 = bic_r(v229, v192);
										v236 = any(&v234);
										if v236 {
											v239 = i1660abb4b93bd2c5(cx, fp.wrapping_add(20480), v234, a0, a3, v233);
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
												v324 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v311, v310).0[r], vdupq_n_s32(-1))));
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
																			v451 = i1660abb4b93bd2c5(cx, fp.wrapping_add(20480), v446, a0, a3, add_r(v393, v440));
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
												v821 = i1660abb4b93bd2c5(cx, fp.wrapping_add(20480), v817, a0, a3, v807);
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
																v866 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v826, v827).0[r], vdupq_n_s32(-1))));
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

/// `wv_key_lowest`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i63ab0115319408c5(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v20: i64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v33: R<2>;
	let mut v42: bool;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v108: R<4>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v153: R<4>;
	let mut v157: R<4>;
	let mut v109: bool;
	let mut v140: u32;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v111: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v120: R<2>;
	let mut v125: R<4>;
	let mut v128: R<4>;
	let mut v178: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v180: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v181: R<2>;
	let mut v203: R<2>;
	let mut v204: u32;
	let mut v205: R<2>;
	let mut v199: R<2>;
	let mut v206: bool;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v208: R<2>;
	let mut v315: R<2>;
	let mut v229: R<2>;
	let mut v230: R<4>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v249: R<2>;
	let mut v252: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v269: R<2>;
	let mut v274: R<4>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v285: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v295: bool;
	let mut v312: u32;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v303: R<4>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = ceq_r(a5, splat(4294967295u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			(v35, v36, v37, v38, v39, v40, v41) = (v28, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v42 = any(&v35);
					if v42 {
						v50 = add64(a0, splat64(176u64 as u64));
						v51 = lda_u64(v50, v35);
						v55 = lda_u32(add64(v51, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v35);
						v56 = clt_r(splat(v36 as u32), v55);
						v59 = and_r(v56, clt_r(v37, splat(2u32 as u32)));
						v60 = and_r(v35, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v64 = add64(a0, splat64(184u64 as u64));
								v65 = lda_u64(v64, v60);
								v66 = ia12a8931a1fa1cc0(cx, fp.wrapping_add(37376), v60, v65, a2, splat(v36 as u32));
								v67 = lda_u64(v50, v60);
								v71 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))) as u32));
								v74 = lda_u32(add64(v67, cat_w(v71, R([vdupq_n_u32(0); 2]))), v60);
								v75 = ceq_r(v66, splat(4294967295u32 as u32));
								v76 = cne_r(v74, splat(1u32 as u32));
								v78 = and_r(v76, cne_r(v74, splat(4u32 as u32)));
								v82 = orr_r(v75, and_r(v78, cne_r(v74, splat(5u32 as u32))));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v83);
								v85 = bic_r(v84, v27);
								v86 = any(&v85);
								if v86 {
									'b19: {
										v90 = ceq_r(v74, splat(1u32 as u32));
										v91 = and_r(v85, v90);
										v92 = bic_r(v85, v90);
										v93 = any(&v91);
										if v93 {
											v104 = lda_u64(v64, v91);
											v105 = icaaf39b23d70f159(cx, fp.wrapping_add(37376), v91, a0, v104, a2, a3, a4, splat(v36 as u32));
											v108 = v105;
											break 'b19;
										} else {
											v108 = splat64(v20 as u64);
											break 'b19;
										}
									}
									'b26: {
										v109 = any(&v92);
										if v109 {
											v111 = lda_u64(v50, v92);
											v115 = lda_u32(add64(v111, cat_w(add_r(v71, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
											v116 = cat_w(v115, R([vdupq_n_u32(0); 2]));
											v120 = lda_u32(add64(v111, cat_w(add_r(v71, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
											v125 = bsl_w(v92, orr_r(v116, shl64(cat_w(v120, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v108);
											v128 = v125;
											break 'b26;
										} else {
											v128 = v108;
											break 'b26;
										}
									}
									v130 = ceq_r(v37, splat(0u32 as u32));
									v131 = and_r(v85, v130);
									v132 = bic_r(v85, v130);
									v133 = bsl_r(v131, v66, v38);
									v134 = bsl_w(v131, v128, v39);
									v135 = bsl_r(v132, v66, v40);
									v136 = bsl_w(v132, v128, v41);
									v138 = bsl_r(v85, add_r(v37, splat(1u32 as u32)), v37);
									(v96, v97, v98, v99, v100) = (v138, v133, v134, v135, v136);
									break 'b16;
								} else {
									(v96, v97, v98, v99, v100) = (v37, v38, v39, v40, v41);
									break 'b16;
								}
							}
							v101 = bic_r(v60, v27);
							v102 = any(&v101);
							if v102 {
								v140 = v36.wrapping_add(1u32);
								(v35, v36, v37, v38, v39, v40, v41) = (v101, v140, v96, v97, v98, v99, v100);
								continue 'l3;
							} else {
								(v44, v45, v46, v47, v48) = (v96, v97, v99, v98, v100);
								break 'b9;
							}
						} else {
							(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
							break 'b9;
						}
					} else {
						(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
						break 'b9;
					}
				}
				if v29 {
					'b22: {
						v143 = fla((fp as u64).wrapping_add(11776), 368);
						v144 = fla((fp as u64).wrapping_add(23552), 368);
						v145 = (l64(a0)[first(&v28) & 7] as u64);
						v147 = eq64(a0, splat64(v145 as u64));
						v148 = bic_r(v28, v147);
						v149 = any(&v148);
						if v149 {
							i79349e94a97c2771(cx, fp.wrapping_add(37376), v28, a0, a5);
							v153 = fla((fp as u64).wrapping_add(55296), 368);
							cpyb((fp as u64).wrapping_add(23552), (fp as u64).wrapping_add(55296), &v28, 368);
							break 'b22;
						} else {
							ic7fee0b885b36bd7(cx, fp.wrapping_add(37376), v28, v145, a5);
							v157 = fla((fp as u64).wrapping_add(55296), 368);
							cpyb((fp as u64).wrapping_add(23552), (fp as u64).wrapping_add(55296), &v28, 368);
							break 'b22;
						}
					}
					cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23552), &v28, 368);
					v161 = fla((fp as u64).wrapping_add(12080), 368);
					stj_u32(v28, v44, |j| (((fp as u64).wrapping_add(12080)).wrapping_add(j as u64 * 368)) as *mut u8);
					v163 = fla((fp as u64).wrapping_add(12056), 368);
					v164 = cat_w(v45, R([vdupq_n_u32(0); 2]));
					stj_u64(v28, orr_r(v164, shl64(cat_w(v46, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12056)).wrapping_add(j as u64 * 368)) as *mut u8);
					v169 = fla((fp as u64).wrapping_add(12040), 368);
					stj_u64(v28, v47, |j| (((fp as u64).wrapping_add(12040)).wrapping_add(j as u64 * 368)) as *mut u8);
					v171 = fla((fp as u64).wrapping_add(12048), 368);
					stj_u64(v28, v48, |j| (((fp as u64).wrapping_add(12048)).wrapping_add(j as u64 * 368)) as *mut u8);
					v173 = icd590fcac71db1bc(cx, fp.wrapping_add(37376), v28, v143);
					(v175, v176, v177) = (v28, v173, splat(4294967295u32 as u32));
					'l25: loop {
						'b31: {
							v178 = any(&v175);
							if v178 {
								v184 = cne_r(v176, splat(4294967295u32 as u32));
								v185 = and_r(v175, v184);
								v186 = any(&v185);
								if v186 {
									'b35: {
										v190 = cge_r(v176, v177);
										v191 = and_r(v185, v190);
										v192 = bic_r(v185, v191);
										v193 = bic_r(v192, v27);
										v194 = any(&v193);
										if v194 {
											(v203, v204, v205) = (v193, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l34: loop {
												'b42: {
													v206 = any(&v203);
													if v206 {
														v213 = add64(a0, splat64(176u64 as u64));
														v214 = lda_u64(v213, v203);
														v218 = lda_u32(add64(v214, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v203);
														v221 = and_r(clt_r(splat(v204 as u32), v218), v205);
														v222 = and_r(v203, v221);
														v223 = any(&v222);
														if v223 {
															'b45: {
																v229 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v204))) as u32));
																v230 = lda_u64(v213, v222);
																v233 = lda_u32(add64(v230, cat_w(v229, R([vdupq_n_u32(0); 2]))), v222);
																v235 = ceq_r(v233, splat(3u32 as u32));
																v236 = and_r(v222, v235);
																v237 = bic_r(v222, v235);
																v238 = any(&v236);
																if v238 {
																	v241 = add64(a0, splat64(184u64 as u64));
																	v242 = lda_u64(v241, v236);
																	v243 = icaaf39b23d70f159(cx, fp.wrapping_add(37376), v236, a0, v242, a2, a5, v176, splat(v204 as u32));
																	v244 = lda_u64(v241, v236);
																	v245 = lda_u64(v213, v236);
																	v249 = lda_u32(add64(v245, cat_w(add_r(v229, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v236);
																	v252 = icaaf39b23d70f159(cx, fp.wrapping_add(37376), v236, a0, v244, a2, a5, v176, and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v249.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v254 = bsl_r(v236, eq64(v243, v252), v205);
																	v257 = v254;
																	break 'b45;
																} else {
																	v257 = v205;
																	break 'b45;
																}
															}
															'b50: {
																v258 = any(&v237);
																if v258 {
																	'b51: {
																		v260 = ceq_r(v233, splat(4u32 as u32));
																		v263 = orr_r(v260, ceq_r(v233, splat(5u32 as u32)));
																		v264 = and_r(v237, v263);
																		v265 = bic_r(v237, v263);
																		v266 = any(&v264);
																		if v266 {
																			v274 = lda_u64(add64(a0, splat64(184u64 as u64)), v264);
																			v275 = icaaf39b23d70f159(cx, fp.wrapping_add(37376), v264, a0, v274, a2, a5, v176, splat(v204 as u32));
																			v276 = lda_u64(v213, v264);
																			v280 = lda_u32(add64(v276, cat_w(add_r(v229, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v264);
																			v281 = cat_w(v280, R([vdupq_n_u32(0); 2]));
																			v285 = lda_u32(add64(v276, cat_w(add_r(v229, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v264);
																			v291 = bsl_r(v264, eq64(v275, orr_r(v281, shl64(cat_w(v285, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v257);
																			v294 = v291;
																			break 'b51;
																		} else {
																			v294 = v257;
																			break 'b51;
																		}
																	}
																	v295 = any(&v265);
																	if v295 {
																		v298 = ceq_r(v233, splat(1u32 as u32));
																		v299 = and_r(v265, v298);
																		v300 = any(&v299);
																		if v300 {
																			v303 = add64(a0, splat64(184u64 as u64));
																			v304 = lda_u64(v303, v299);
																			v305 = icaaf39b23d70f159(cx, fp.wrapping_add(37376), v299, a0, v304, a2, a5, v176, splat(v204 as u32));
																			v306 = lda_u64(v303, v299);
																			v307 = icaaf39b23d70f159(cx, fp.wrapping_add(37376), v299, a0, v306, a2, a3, a4, splat(v204 as u32));
																			v309 = bsl_r(v299, eq64(v305, v307), v294);
																			v269 = v309;
																			break 'b50;
																		} else {
																			v269 = v294;
																			break 'b50;
																		}
																	} else {
																		v269 = v294;
																		break 'b50;
																	}
																} else {
																	v269 = v257;
																	break 'b50;
																}
															}
															v270 = bic_r(v222, v27);
															v271 = any(&v270);
															if v271 {
																v312 = v204.wrapping_add(1u32);
																(v203, v204, v205) = (v270, v312, v269);
																continue 'l34;
															} else {
																v208 = v269;
																break 'b42;
															}
														} else {
															v208 = v205;
															break 'b42;
														}
													} else {
														v208 = v205;
														break 'b42;
													}
												}
												v209 = v208;
												v210 = and_r(v193, v209);
												v211 = bsl_r(v210, v176, v177);
												v199 = v211;
												break 'b35;
											}
										} else {
											v199 = v177;
											break 'b35;
										}
									}
									v200 = bic_r(v185, v27);
									v201 = any(&v200);
									if v201 {
										v315 = icd590fcac71db1bc(cx, fp.wrapping_add(37376), v200, v143);
										(v175, v176, v177) = (v200, v315, v199);
										continue 'l25;
									} else {
										v180 = v199;
										break 'b31;
									}
								} else {
									v180 = v177;
									break 'b31;
								}
							} else {
								v180 = v177;
								break 'b31;
							}
						}
						v181 = bsl_r(v28, v180, splat(4294967295u32 as u32));
						v33 = v181;
						break 'b4;
					}
				} else {
					v33 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v33 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v33;
}

/// `delta_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i63e9c833df0d5706(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v30: R<2>;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: bool;
	let mut v65: bool;
	let mut v68: u32;
	'b4: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		if ((a1 != 4294967295u32)) {
			(v17, v18, v19, v20) = (a1, 0u32, v10, v14);
			'l3: loop {
				'b7: {
					v21 = i658f86c8e68d155d(cx, fp.wrapping_add(7168), v6, a0, v17);
					v23 = (((v21.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
					if ((!((v23 == 810440018u32)))) {
						v35 = ie66f2434bb413f5e(cx, fp.wrapping_add(7168), v6, v21);
						v36 = v18.wrapping_add(v35);
						v37 = orr_r(v19, v6);
						(v45, v46, v47, v48) = (v37, v17, v18, v36);
						break 'b7;
					} else {
						'b12: {
							v40 = (((v21.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
							v42 = (((v21.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							if ((v40 < v42)) {
								v54 = v40;
								break 'b12;
							} else {
								v54 = v42;
								break 'b12;
							}
						}
						'b17: {
							v55 = v18.wrapping_add(v54);
							v57 = (((v21.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v58 = (v57 == 809911634u32);
							if v58 {
								v61 = (((v21.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
								v62 = (v61 > 0u32);
								v65 = v62;
								break 'b17;
							} else {
								v65 = v58;
								break 'b17;
							}
						}
						if v65 {
							v68 = (((v21.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							(v45, v46, v47, v48) = (v19, v68, v55, v20);
							break 'b7;
						} else {
							(v45, v46, v47, v48) = (v19, 4294967295u32, v55, v20);
							break 'b7;
						}
					}
				}
				v49 = bic_r(v6, v45);
				v50 = any(&v49);
				if v50 {
					if ((v46 != 4294967295u32)) {
						(v17, v18, v19, v20) = (v46, v47, v45, v48);
						continue 'l3;
					} else {
						(v27, v28, v29) = (v45, v47, v48);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v45, v47, v48);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v10, 0u32, v14);
			break 'b4;
		}
	}
	v30 = bic_r(v6, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `wv_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6405502074e1046c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v17: R<2>;
	let mut v21: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v37: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: u32;
	v1 = k;
	v17 = R([vdupq_n_u32(0); 2]);
	v21 = 0u32;
	v23 = lda_u32_o(add64(a7, splat64(320u64 as u64)), v1);
	v24 = sub_r(v23, splat(1u32 as u32));
	v25 = if7c72b05eb6de16c(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
	v26 = and_r(v25, v24);
	(v28, v29, v30, v31, v32) = (v1, 0u32, v26, splat(v21 as u32), v17);
	'l1: loop {
		'b6: {
			v33 = any(&v28);
			if v33 {
				v41 = cle_r(splat(v29 as u32), v24);
				v42 = and_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					'b9: {
						v52 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v42);
						v54 = ceq_r(v52, splat(0u32 as u32));
						v55 = and_r(v42, v54);
						v56 = bsl_r(v55, splat(4294967295u32 as u32), v31);
						v57 = orr_r(v32, v55);
						v58 = bic_r(v42, v57);
						v59 = any(&v58);
						if v59 {
							v63 = i453d715563be355d(cx, fp.wrapping_add(11776), v58, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v52, splat(1u32 as u32)), a11, a12);
							v64 = v63;
							v65 = and_r(v58, v64);
							v66 = bsl_r(v65, v30, v56);
							v67 = orr_r(v57, v65);
							v68 = bic_r(v58, v67);
							v71 = bsl_r(v68, and_r(add_r(v30, splat(1u32 as u32)), v24), v30);
							(v74, v75, v76) = (v67, v71, v66);
							break 'b9;
						} else {
							(v74, v75, v76) = (v57, v30, v56);
							break 'b9;
						}
					}
					v77 = bic_r(v42, v74);
					v78 = any(&v77);
					if v78 {
						v80 = v29.wrapping_add(1u32);
						(v28, v29, v30, v31, v32) = (v77, v80, v75, v76, v74);
						continue 'l1;
					} else {
						(v35, v36) = (v74, v76);
						break 'b6;
					}
				} else {
					(v35, v36) = (v32, v31);
					break 'b6;
				}
			} else {
				(v35, v36) = (v32, v31);
				break 'b6;
			}
		}
		v37 = bic_r(v1, v35);
		return bsl_r(v37, splat(4294967295u32 as u32), v36);
	}
}

