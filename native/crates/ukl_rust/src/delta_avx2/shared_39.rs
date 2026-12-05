//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `clif_f16_side`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia35fcb730f5d5ab6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: u32;
	let mut v48: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v122: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v127: R<1>;
	let mut v129: u32;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: u64;
	let mut v158: R<2>;
	let mut v210: R<1>;
	'b5: {
		v5 = k;
		v14 = 0u32;
		v16 = 0u64;
		v26 = (l64(a0)[first(&v5) & 7] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v5, v28);
		v30 = (l64(a1)[first(&v5) & 7] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v5, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a2)[first(&v5) & 7] as u64);
		v37 = eq64(a2, splat64(v35 as u64));
		v38 = bic_r(v5, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			'b6: {
				v42 = 4u32.wrapping_mul(a3);
				v48 = lda_u32(add64(a1, splat64((((44u32.wrapping_add(v42).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v54 = lda_u32(add64(a1, splat64((((60u32.wrapping_add(v42).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v56 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
				v57 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v54, v56, 4u32);
				v58 = lo::<1, 2>(v57);
				v60 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v54, add_r(v56, splat(4u32 as u32)), 4u32);
				v61 = lo::<1, 2>(v60);
				v66 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v69 = sub_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v66, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v56);
				v71 = clt_r(splat(4u32 as u32), v69);
				v72 = bic_r(v5, v71);
				v73 = bsl_r(v72, v69, splat(4u32 as u32));
				v75 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v77 = ceq_r(v75, splat(0u32 as u32));
				v78 = bic_r(v5, v77);
				v79 = any(&v78);
				if v79 {
					v87 = add_r(v58, mul_r(splat(2u32 as u32), sub_r(v75, splat(1u32 as u32))));
					v89 = clt_r(v87, v61);
					v90 = bic_r(v78, v89);
					v92 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v78, a0, v48, bsl_r(v90, v61, v87), 2u32);
					v94 = bsl_r(v78, (lo::<1, 2>(v92)), splat(0u32 as u32));
					v97 = v94;
					break 'b6;
				} else {
					v97 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v99 = add_r(v58, mul_r(splat(2u32 as u32), v75));
			v101 = clt_r(v99, v61);
			v102 = bic_r(v5, v101);
			v104 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v48, bsl_r(v102, v61, v99), 2u32);
			v105 = lo::<1, 2>(v104);
			v107 = add_r(v58, mul_r(splat(2u32 as u32), v73));
			v110 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
			(v112, v113, v114, v115, v116, v117, v118, v119) = (v5, v97, splat(v14 as u32), splat(v14 as u32), splat64(v16 as u64), splat64(v16 as u64), splat(v14 as u32), v97);
			'l7: loop {
				'b12: {
					v120 = any(&v112);
					if v120 {
						v161 = clt_r(v113, v105);
						v162 = and_r(v112, v161);
						v163 = any(&v162);
						if v163 {
							v166 = add_r(v107, v113);
							v168 = clt_r(v166, v61);
							v169 = and_r(v162, v168);
							v170 = bic_r(v162, v168);
							v172 = bsl_r(v170, v61, bsl_r(v169, v166, v114));
							v173 = bsl_r(v162, v172, v115);
							v174 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v162, a0, v48, v173, 8u32);
							v175 = bsl_w(v162, v174, v116);
							v176 = orr_r(v175, splat64(9259542123273814144u64 as u64));
							v179 = sub64(v176, and_r(v110, splat64(((!9259542123273814144u64)) as u64)));
							v181 = and_r(mvn_r(v175), v110);
							v183 = mvn_r(eor_r(v175, v110));
							v187 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v181, and_r(v183, mvn_r(v179))));
							v188 = sub_r(v105, v113);
							v190 = cge_r(v188, splat(8u32 as u32));
							v191 = and_r(v162, v190);
							v192 = bic_r(v162, v190);
							v193 = bsl_w(v191, v187, v117);
							v199 = bsl_w(v192, and_r(v187, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v188), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v193);
							v201 = v199;
							v202 = { let w0 = l64(v201); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
							v204 = bsl_r(v162, (lo::<1, 2>(v202)), v118);
							v206 = bsl_r(v162, add_r(v119, v204), v119);
							if v163 {
								v210 = bsl_r(v162, add_r(v113, splat(8u32 as u32)), v113);
								(v112, v113, v114, v115, v116, v117, v118, v119) = (v162, v210, v172, v173, v175, v199, v204, v206);
								continue 'l7;
							} else {
								v122 = v206;
								break 'b12;
							}
						} else {
							v122 = v119;
							break 'b12;
						}
					} else {
						v122 = v119;
						break 'b12;
					}
				}
				v127 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v129 = (v42.wrapping_add(16u32) & 31u32);
				v131 = and_r(R(core::array::from_fn(|r| vshlq_u32(v127.0[r], vdupq_n_s32(-(((v129 as u32) % 32) as i32))))), splat(15u32 as u32));
				v134 = add_r(v58, mul_r(splat(2u32 as u32), sub_r(v73, splat(1u32 as u32))));
				v136 = clt_r(v134, v61);
				v137 = bic_r(v5, v136);
				v139 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v48, bsl_r(v137, v61, v134), 2u32);
				v141 = add_r(v107, (lo::<1, 2>(v139)));
				v143 = add_r(v141, mul_r(v122, v131));
				v145 = clt_r(v143, v61);
				v146 = bic_r(v5, v145);
				v148 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v48, bsl_r(v146, v61, v143), 8u32);
				v150 = cge_r(v131, splat(8u32 as u32));
				v151 = bic_r(v5, v150);
				v152 = (!0u64);
				v158 = and_r(v148, bsl_w(v151, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v131, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v152 as u64)));
				v83 = v158;
				break 'b5;
			}
		} else {
			v81 = i8c53f1e06bd3fd7c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v26, v30, v35, a3, a4);
			v83 = v81;
			break 'b5;
		}
	}
	return v83;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3eed1139d8b270a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v19: i64;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: i64;
	let mut v31: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: i64;
	let mut v45: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<1>;
	let mut v80: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v19 = 0i64;
		v21 = (l64(a0)[first(&v8) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v8, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v29 = (((8u32 & ((!3u32)))) as i64);
				v31 = lda_u32(add64(a0, splat64(8u64 as u64)), v8);
				v37 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v29 as u64), mul64(sx64(v31), splat64((4i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v40 = add64(v37, cat_w(mul_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
				v43 = (((16u32 & ((!7u32)))) as i64);
				v45 = lda_u32(add64(v40, splat64(16u64 as u64)), v8);
				v51 = add64(v40, cat_w((lo::<1, 2>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
				v52 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v53 = and_r(a1, splat(4095u32 as u32));
				v55 = lda_u32(add64(v40, splat64(8u64 as u64)), v8);
				v57 = ceq_r(v55, splat(1u32 as u32));
				v58 = and_r(v8, v57);
				v59 = any(&v58);
				if v59 {
					v68 = i727053bfb68607b8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v58, add64(v51, cat_w(mul_r(v52, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
					(v71, v72) = (v58, v68);
					break 'b6;
				} else {
					(v71, v72) = (v12, splat64(v19 as u64));
					break 'b6;
				}
			}
			v73 = bic_r(v8, v71);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(2u32 as u32), v52);
				v80 = i727053bfb68607b8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(v76, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v85 = i727053bfb68607b8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(add_r(v76, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
				v86 = v80;
				v88 = lda_u32(add64(v40, splat64(4u64 as u64)), v73);
				v90 = shlv64(v86, and_r(lo::<1, 2>(cat_w(v88, R([vdupq_n_u32(0); 1]))), splat(63)));
				v94 = bsl_w(v73, orr_r(v90, v85), v72);
				v63 = v94;
				break 'b5;
			} else {
				v63 = v72;
				break 'b5;
			}
		} else {
			v61 = i7753f51b79ab3c9f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v21, a1, a2);
			v63 = v61;
			break 'b5;
		}
	}
	return v63;
}

/// `merge_stats_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3f2466dd98682e2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v143 = ie6aecee6f11296cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `replace_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia40cae34cc72bd52(cx: Cx) {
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
	ib1ed19b84d5988d5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_sketch_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4265c7a36113724(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v143 = i2c45ca4e1085e1df(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `clif_rows_width`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia439735bb5771fce(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v22: u32;
	v2 = k;
	v8 = a1.wrapping_add(24u32);
	v11 = (((a0.wrapping_add(((v8 as u64))) as u64)) as *const u32).read_unaligned();
	v13 = (((v11 as i32)) as u32);
	v15 = (v8 & ((18446744073709551608u64 as u32)));
	v17 = v15.wrapping_add(v13.wrapping_mul(8u32));
	v22 = (((a0.wrapping_add(((v17.wrapping_add(a2.wrapping_mul(776u32)) as u64))) as u64)) as *const u32).read_unaligned();
	return v22;
}

/// `wave_filter_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia464482b48474a91(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia46d67de8216cac5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v35: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i4cf0f83f05c8d8b8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v29 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v31 = clt_r(v24, v29);
			v32 = bic_r(v0, v31);
			v33 = bsl_r(v32, v29, v24);
			v37 = v33;
			break 'b3;
		} else {
			v35 = i585d45030827be3d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `scan_marked`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia48a00b1911eeab3(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	'b3: {
		v1 = k;
		v12 = add_r(a2, splat(2u32 as u32));
		v14 = clt_r(a3, v12);
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, v12);
			v22 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-1))))));
			v23 = and_r(v19, splat(1));
			v25 = add_r(v22, mul_r(splat(4u32 as u32), v23));
			v28 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v16, v25), 1);
			v30 = ceq_r(v23, splat(1u32 as u32));
			v31 = bic_r(v16, v30);
			v32 = ceq_r(v28, splat(4294967295u32 as u32));
			v33 = and_r(v32, splat(1));
			v39 = bsl_r(v16, cne_r(bsl_r(v31, and_r(orr_r(v32, ceq_r(v28, splat(4294967294u32 as u32))), splat(1)), v33), R([vdupq_n_u32(0); 1])), splat(if true { u32::MAX } else { 0 }));
			v42 = v39;
			break 'b3;
		} else {
			v42 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v42;
}

/// `consolidate_rowsout_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4a85cb2a227d9d9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v143 = ia0a8272e7dfb77b9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `merge_ranks_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia501396f577742ff(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: R<2>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(114176);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v110 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v111 = fla((cx.fp as u64).wrapping_add(26624), 208);
				ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v65, v68, false);
				v113 = fla((cx.fp as u64).wrapping_add(116736), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(116736), &v98, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v98, 208);
				v116 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v117 = v65.wrapping_add(4u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v118);
				v120 = fla((cx.fp as u64).wrapping_add(20172), 208);
				v121 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
				v122 = fla((cx.fp as u64).wrapping_add(35328), 64);
				i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v119, v121);
				v124 = fla((cx.fp as u64).wrapping_add(100352), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(100352), &v98, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v98, 64);
				v127 = (((v117 as u64)) as *const u32).read_unaligned();
				v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v127);
				v129 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v131 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v131);
				v133 = fla((cx.fp as u64).wrapping_add(97280), 64);
				cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v98, 64);
				v135 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v137 = lda_u32(add64(v135, splat64(4u64 as u64)), v98);
				v138 = fla((cx.fp as u64).wrapping_add(40960), 104);
				ic2a0b31d51abf091(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v132, v110, v137);
				v140 = fla((cx.fp as u64).wrapping_add(122880), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(122880), &v98, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v98, 104);
				v143 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(20u64 as u64)), v98);
				v147 = clt_r(v79, v145);
				v148 = and_r(v98, v147);
				v149 = any(&v148);
				if v149 {
					i64a8a3ed051b944f(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v148, v110, v116, v129, v128, v79);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v98, 64);
				v156 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v158 = lda_u32(add64(v156, splat64(0u64 as u64)), v98);
				v160 = clt_r(v79, v158);
				v161 = and_r(v98, v160);
				v162 = any(&v161);
				if v162 {
					v164 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
					v165 = fla((cx.fp as u64).wrapping_add(33296), 64);
					v166 = ld_u32(((cx.fp as u64).wrapping_add(33296)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v161, 64);
					v168 = fla((cx.fp as u64).wrapping_add(99328), 16);
					v169 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u64(v161, v169, |j| (((cx.fp as u64).wrapping_add(99328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v171 = fla((cx.fp as u64).wrapping_add(99336), 16);
					v172 = fla((cx.fp as u64).wrapping_add(97304), 64);
					v173 = ld_u32(((cx.fp as u64).wrapping_add(97304)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v161, v173, |j| (((cx.fp as u64).wrapping_add(99336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v175 = fla((cx.fp as u64).wrapping_add(99340), 16);
					v176 = fla((cx.fp as u64).wrapping_add(97324), 64);
					v177 = ld_u32(((cx.fp as u64).wrapping_add(97324)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v161, v177, |j| (((cx.fp as u64).wrapping_add(99340)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v179 = fla((cx.fp as u64).wrapping_add(99840), 16);
					cpyb((cx.fp as u64).wrapping_add(99840), (cx.fp as u64).wrapping_add(99328), &v161, 16);
					v181 = fla((cx.fp as u64).wrapping_add(44288), 16);
					cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(99840), &v161, 16);
					cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v161, 64);
					v184 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					v186 = lda_u32(add64(v184, splat64(0u64 as u64)), v161);
					v187 = i9b1e71ac5d1b60b3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v161, v181, v186, v79);
					sta_u32(add64(v164, cat_w(add_r(v166, mul_r(splat(4u32 as u32), v187)), R([vdupq_n_u32(0); 1]))), v161, v79);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v195 = fla((cx.fp as u64).wrapping_add(44800), 216);
			ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v110);
			v197 = fla((cx.fp as u64).wrapping_add(112640), 216);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(112640), &v98, 216);
			v199 = ld_u32(((cx.fp as u64).wrapping_add(44800)) as *const u8, iota(0), 216);
			v200 = fla((cx.fp as u64).wrapping_add(51712), 216);
			ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v110);
			cpyb((cx.fp as u64).wrapping_add(51712), (cx.fp as u64).wrapping_add(112640), &v98, 216);
			v204 = ld_u32(((cx.fp as u64).wrapping_add(51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v205 = add_r(v199, v204);
			cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v98, 64);
			v207 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
			v209 = lda_u32(add64(v207, splat64(4u64 as u64)), v98);
			v212 = clt_r(v79, mul_r(v205, v209));
			v213 = and_r(v98, v212);
			v214 = any(&v213);
			if v214 {
				v216 = ld_u64(((cx.fp as u64).wrapping_add(37632)) as *const u8, iota(0), 104);
				v217 = fla((cx.fp as u64).wrapping_add(37656), 104);
				v218 = ld_u32(((cx.fp as u64).wrapping_add(37656)) as *const u8, iota(0), 104);
				v219 = fla((cx.fp as u64).wrapping_add(67584), 472);
				if94b4519b10eb8ef(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v110, v128);
				v221 = fla((cx.fp as u64).wrapping_add(134144), 472);
				cpyb((cx.fp as u64).wrapping_add(67584), (cx.fp as u64).wrapping_add(134144), &v213, 472);
				v223 = fla((cx.fp as u64).wrapping_add(58624), 280);
				i507a43b4cda9d790(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v129, v219, v128);
				v225 = fla((cx.fp as u64).wrapping_add(124928), 280);
				cpyb((cx.fp as u64).wrapping_add(58624), (cx.fp as u64).wrapping_add(124928), &v213, 280);
				v227 = fla((cx.fp as u64).wrapping_add(82688), 216);
				ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v110);
				cpyb((cx.fp as u64).wrapping_add(82688), (cx.fp as u64).wrapping_add(112640), &v213, 216);
				v230 = ld_u32(((cx.fp as u64).wrapping_add(82688)) as *const u8, iota(0), 216);
				v231 = fla((cx.fp as u64).wrapping_add(89600), 216);
				ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v110);
				cpyb((cx.fp as u64).wrapping_add(89600), (cx.fp as u64).wrapping_add(112640), &v213, 216);
				v235 = ld_u32(((cx.fp as u64).wrapping_add(89600).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v236 = add_r(v230, v235);
				cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v213, 64);
				v238 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v240 = lda_u32(add64(v238, splat64(4u64 as u64)), v213);
				v242 = iee3c659fd17cf31d(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v223, mul_r(v236, v240), v79);
				sta_u32(add64(v216, cat_w(add_r(v218, mul_r(splat(4u32 as u32), v242)), R([vdupq_n_u32(0); 1]))), v213, v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_encplan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia55faece5143ef22(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v143 = ibcdc9a5efe1ef4c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia56d081c6c969553(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v11: i64;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = i473bcbace9c9f4c3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = if7412588b2f00c8c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, v12, a1);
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
			v28 = ief0453d77d9ac769(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, 0u32);
			v29 = i932811da9dddee21(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, v28, a1);
			v31 = i727053bfb68607b8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, add64(v12, splat64(8u64 as u64)), a1);
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = i727053bfb68607b8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, add64(v12, splat64(72u64 as u64)), a1);
				v48 = cat_w(v33, R([vdupq_n_u32(0); 1]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<1, 2>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<1, 2>(cat_w(v33, R([vdupq_n_u32(0); 1]))), splat(63)));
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

/// `k0_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5712228d39d78b2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
	let mut v46: u32;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v56: bool;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v65: R<1>;
	let mut v73: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v158: u64;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: u64;
	let mut v170: i64;
	let mut v171: i64;
	let mut v172: i64;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v277: i64;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v288: bool;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v316: bool;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v329: R<1>;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v376: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v350: i64;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v389: i64;
	let mut v390: R<2>;
	let mut v391: i64;
	let mut v393: i64;
	let mut v394: R<2>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v417: u32;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v435: i64;
	let mut v436: R<2>;
	let mut v439: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v453: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v46 = i148eed7c479672c4(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		if ((((v46 & 65535u32)) != 21u32)) {
			(((a3 as u64)) as *mut u32).write_unaligned(a2);
			(v53, v54, v55) = (v6, v1, 4u32);
			break 'b3;
		} else {
			(v53, v54, v55) = (v1, v6, v8);
			break 'b3;
		}
	}
	'b7: {
		v56 = any(&v53);
		if v56 {
			v58 = a0.wrapping_add(8u64);
			v59 = (((v58 as u64)) as *const u64).read_unaligned();
			v60 = a0.wrapping_add(32u64);
			v61 = (((v58 as u64)) as *const u64).read_unaligned();
			v62 = i0341144ffd9c7e2a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v53, v59, v60, v61, splat(a2 as u32));
			(v67, v68, v69, v70, v71, v72) = (v53, v62, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v73 = any(&v67);
					if v73 {
						v84 = cne_r(v68, splat(4294967295u32 as u32));
						v85 = and_r(v67, v84);
						v86 = any(&v85);
						if v86 {
							v89 = i22f128f065fb41e6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v85, a0, v68);
							v93 = bsl_r(v85, R(core::array::from_fn(|r| vshlq_u32(and_r(v89, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v69);
							v95 = ceq_r(v93, splat(26u32 as u32));
							v96 = and_r(v85, v95);
							v98 = ceq_r(v70, splat(0u32 as u32));
							v99 = and_r(v96, v98);
							v100 = bic_r(v96, v98);
							v102 = bsl_r(v100, v72, bsl_r(v99, v68, v71));
							v103 = bsl_r(v96, v102, v72);
							v105 = bsl_r(v96, add_r(v70, splat(1u32 as u32)), v70);
							v106 = bic_r(v85, v54);
							v107 = any(&v106);
							if v107 {
								v110 = i3549ee6273da4179(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v106, a0, a2, v68);
								v111 = bsl_r(v106, v110, v68);
								(v67, v68, v69, v70, v71, v72) = (v106, v111, v93, v105, v102, v103);
								continue 'l6;
							} else {
								(v75, v76) = (v105, v103);
								break 'b12;
							}
						} else {
							(v75, v76) = (v70, v72);
							break 'b12;
						}
					} else {
						(v75, v76) = (v70, v72);
						break 'b12;
					}
				}
				'b17: {
					v77 = bic_r(v53, v54);
					v79 = cne_r(v75, splat(1u32 as u32));
					v80 = and_r(v77, v79);
					v81 = any(&v80);
					if v81 {
						(((a3 as u64)) as *mut u32).write_unaligned(a2);
						v115 = bsl_r(v80, splat(5u32 as u32), splat(v55 as u32));
						v116 = orr_r(v54, v80);
						(v119, v120) = (v116, v115);
						break 'b17;
					} else {
						(v119, v120) = (v54, splat(v55 as u32));
						break 'b17;
					}
				}
				v121 = bic_r(v77, v119);
				v122 = any(&v121);
				if v122 {
					'b22: {
						v124 = i0580022b2bc68e41(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v121, a0, v76, 29u32);
						v126 = cne_r(v124, splat(4294967295u32 as u32));
						v127 = and_r(v121, v126);
						v128 = any(&v127);
						if v128 {
							(((a3 as u64)) as *mut u32).write_unaligned((words1(v76)[last(&v127)] as u32));
							v132 = bsl_r(v127, splat(6u32 as u32), v120);
							v133 = orr_r(v119, v127);
							(v136, v137) = (v133, v132);
							break 'b22;
						} else {
							(v136, v137) = (v119, v120);
							break 'b22;
						}
					}
					v138 = bic_r(v121, v136);
					v139 = any(&v138);
					if v139 {
						'b27: {
							v141 = i4677eecf7b49833b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v138, a0, a2, 28u32);
							v143 = cne_r(v141, splat(4294967295u32 as u32));
							v144 = and_r(v138, v143);
							v145 = any(&v144);
							if v145 {
								(((a3 as u64)) as *mut u32).write_unaligned(a2);
								v149 = bsl_r(v144, splat(7u32 as u32), v137);
								v150 = orr_r(v136, v144);
								(v153, v154) = (v150, v149);
								break 'b27;
							} else {
								(v153, v154) = (v136, v137);
								break 'b27;
							}
						}
						v155 = bic_r(v138, v153);
						v156 = any(&v155);
						if v156 {
							v158 = (cx.fp as u64).wrapping_add(1792);
							v159 = icfb1cc208812f257(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v155, splat64(a0 as u64), v76, splat64(v158 as u64), splat64(a3 as u64));
							v161 = cne_r(v159, splat(4294967295u32 as u32));
							v162 = and_r(v155, v161);
							v163 = bsl_r(v162, v159, v154);
							v164 = orr_r(v153, v162);
							v165 = bic_r(v155, v164);
							v166 = any(&v165);
							if v166 {
								'b34: {
									v169 = a0.wrapping_add(168u64);
									v170 = (((v169 as u64)) as *const i64).read_unaligned();
									v171 = (a2 as i64);
									v172 = (((v158 as u64)) as *const i64).read_unaligned();
									ib037009b8b8af997(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v165, splat64(a1 as u64), 0u32, splat64(v170 as u64), splat64(v171 as u64), splat64(v172 as u64), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									v174 = i0580022b2bc68e41(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v165, a0, v76, 30u32);
									v176 = cne_r(v174, splat(4294967295u32 as u32));
									v177 = and_r(v165, v176);
									v178 = any(&v177);
									if v178 {
										v181 = i9e3ae7815241c73b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v177, a0, a1, a2, (-1i64 as i32), v174, a3);
										v183 = cne_r(v181, splat(4294967295u32 as u32));
										v184 = and_r(v177, v183);
										v185 = bsl_r(v184, v181, v163);
										v186 = orr_r(v164, v184);
										(v189, v190) = (v186, v185);
										break 'b34;
									} else {
										(v189, v190) = (v164, v163);
										break 'b34;
									}
								}
								v191 = bic_r(v165, v189);
								v192 = any(&v191);
								if v192 {
									v194 = i4677eecf7b49833b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v191, a0, a2, 27u32);
									v196 = ceq_r(v194, splat(4294967295u32 as u32));
									v197 = and_r(v191, v196);
									v198 = bsl_r(v197, splat(4294967295u32 as u32), v190);
									v199 = orr_r(v189, v197);
									v200 = bic_r(v191, v199);
									v201 = any(&v200);
									if v201 {
										'b41: {
											v204 = i22f128f065fb41e6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v200, a0, v194);
											v207 = cne_r(and_r(v204, splat(65535u32 as u32)), splat(23u32 as u32));
											v208 = and_r(v200, v207);
											v209 = any(&v208);
											if v209 {
												(((a3 as u64)) as *mut u32).write_unaligned((words1(v194)[last(&v208)] as u32));
												v213 = bsl_r(v208, splat(8u32 as u32), v198);
												v214 = orr_r(v199, v208);
												(v217, v218) = (v214, v213);
												break 'b41;
											} else {
												(v217, v218) = (v199, v198);
												break 'b41;
											}
										}
										v219 = bic_r(v200, v217);
										v220 = any(&v219);
										if v220 {
											v222 = (((v58 as u64)) as *const u64).read_unaligned();
											v223 = (((v58 as u64)) as *const u64).read_unaligned();
											v224 = i0341144ffd9c7e2a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v219, v222, v60, v223, v194);
											(v227, v228, v229, v230, v231, v232, v233, v234) = (v219, v224, v217, splat(v8 as u32), splat((0i64 as i32) as u32), v218, splat(v8 as u32), splat(v8 as u32));
											'l44: loop {
												'b49: {
													v235 = any(&v227);
													if v235 {
														v243 = cne_r(v228, splat(4294967295u32 as u32));
														v244 = and_r(v227, v243);
														v245 = any(&v244);
														if v245 {
															'b54: {
																v248 = i1f894fed9cb6be53(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v244, a0, v228);
																v250 = ceq_r(v248, R([vdupq_n_u32(0); 1]));
																v251 = and_r(v244, v250);
																v252 = bic_r(v244, v251);
																v253 = bic_r(v252, v229);
																v254 = any(&v253);
																if v254 {
																	'b55: {
																		v257 = i22f128f065fb41e6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v253, a0, v228);
																		v259 = bsl_r(v253, and_r(v257, splat(65535u32 as u32)), v230);
																		v261 = ceq_r(v259, splat(25u32 as u32));
																		v262 = and_r(v253, v261);
																		v263 = bic_r(v253, v261);
																		v264 = any(&v262);
																		if v264 {
																			v277 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
																			v278 = id03f68815d184fa9(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v262, a0, a1, a2, v231, v277, v228, a3);
																			v280 = cne_r(v278, splat(4294967295u32 as u32));
																			v281 = and_r(v262, v280);
																			v282 = bsl_r(v281, v278, v232);
																			v283 = orr_r(v229, v281);
																			(v286, v287) = (v282, v283);
																			break 'b55;
																		} else {
																			(v286, v287) = (v232, v229);
																			break 'b55;
																		}
																	}
																	'b62: {
																		v288 = any(&v263);
																		if v288 {
																			'b65: {
																				v291 = ceq_r(v259, splat(26u32 as u32));
																				v292 = and_r(v263, v291);
																				v293 = bic_r(v263, v291);
																				v294 = any(&v292);
																				if v294 {
																					'b66: {
																						v306 = i0580022b2bc68e41(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v292, a0, v228, 33u32);
																						v308 = ceq_r(v306, splat(4294967295u32 as u32));
																						v309 = and_r(v292, v308);
																						v310 = any(&v309);
																						if v310 {
																							(((a3 as u64)) as *mut u32).write_unaligned((words1(v228)[last(&v309)] as u32));
																							v319 = bsl_r(v309, splat(9u32 as u32), v286);
																							v320 = orr_r(v287, v309);
																							(v323, v324) = (v320, v319);
																							break 'b66;
																						} else {
																							(v323, v324) = (v287, v286);
																							break 'b66;
																						}
																					}
																					v325 = bic_r(v292, v251);
																					v326 = bic_r(v325, v323);
																					v327 = any(&v326);
																					if v327 {
																						'b78: {
																							v329 = i22f128f065fb41e6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v326, a0, v306);
																							v331 = bsl_r(v326, and_r(v329, splat(65535u32 as u32)), v233);
																							v333 = cne_r(v331, splat(25u32 as u32));
																							v334 = and_r(v326, v333);
																							v335 = any(&v334);
																							if v335 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v306)[last(&v334)] as u32));
																								v339 = bsl_r(v334, splat(10u32 as u32), v324);
																								v340 = orr_r(v323, v334);
																								(v343, v344) = (v340, v339);
																								break 'b78;
																							} else {
																								(v343, v344) = (v323, v324);
																								break 'b78;
																							}
																						}
																						v345 = bic_r(v326, v251);
																						v346 = bic_r(v345, v343);
																						v347 = any(&v346);
																						if v347 {
																							v350 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																							v351 = id03f68815d184fa9(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v346, a0, a1, a2, v231, v350, v306, a3);
																							v353 = cne_r(v351, splat(4294967295u32 as u32));
																							v354 = and_r(v346, v353);
																							v355 = bsl_r(v354, v351, v344);
																							v356 = orr_r(v343, v354);
																							(v313, v314, v315) = (v355, v356, v331);
																							break 'b65;
																						} else {
																							(v313, v314, v315) = (v344, v343, v331);
																							break 'b65;
																						}
																					} else {
																						(v313, v314, v315) = (v324, v323, v233);
																						break 'b65;
																					}
																				} else {
																					(v313, v314, v315) = (v286, v287, v233);
																					break 'b65;
																				}
																			}
																			v316 = any(&v293);
																			if v316 {
																				'b77: {
																					v360 = ceq_r(v259, splat(27u32 as u32));
																					v361 = and_r(v293, v360);
																					v362 = bic_r(v293, v360);
																					v363 = any(&v361);
																					if v363 {
																						'b79: {
																							v366 = i0580022b2bc68e41(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v361, a0, v228, 35u32);
																							v368 = ceq_r(v366, splat(4294967295u32 as u32));
																							v369 = and_r(v361, v368);
																							v370 = any(&v369);
																							if v370 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v228)[last(&v369)] as u32));
																								v379 = bsl_r(v369, splat(11u32 as u32), v313);
																								v380 = orr_r(v314, v369);
																								(v383, v384) = (v380, v379);
																								break 'b79;
																							} else {
																								(v383, v384) = (v314, v313);
																								break 'b79;
																							}
																						}
																						v385 = bic_r(v361, v251);
																						v386 = bic_r(v385, v383);
																						v387 = any(&v386);
																						if v387 {
																							v389 = (((v169 as u64)) as *const i64).read_unaligned();
																							v390 = sx64(v231);
																							v391 = ((-1i64 as i32) as i64);
																							v393 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																							v394 = i596891aac3ee3d8c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v386, a0, v366);
																							i98abdf3e9e018f34(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v386, a1, 1u32, v389, v171, v390, v391, v393, v394);
																							(v398, v399, v400, v401, v402) = (v386, splat(0u32 as u32), v234, v384, v383);
																							'l86: loop {
																								v403 = any(&v398);
																								if v403 {
																									v406 = clt_r(v399, splat(2u32 as u32));
																									v407 = and_r(v398, v406);
																									v408 = any(&v407);
																									if v408 {
																										'b93: {
																											v412 = ceq_r(v399, splat(0u32 as u32));
																											v413 = and_r(v407, v412);
																											v414 = bic_r(v407, v412);
																											v416 = bsl_r(v414, splat(36u32 as u32), bsl_r(v413, splat(34u32 as u32), v400));
																											v417 = (words1(v416)[first(&v407) & 7] as u32);
																											v418 = i0580022b2bc68e41(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v407, a0, v228, v417);
																											v420 = ceq_r(v418, splat(4294967295u32 as u32));
																											v421 = and_r(v407, v420);
																											v422 = any(&v421);
																											if v422 {
																												(((a3 as u64)) as *mut u32).write_unaligned((words1(v228)[last(&v421)] as u32));
																												v426 = bsl_r(v421, splat(12u32 as u32), v401);
																												v427 = orr_r(v402, v421);
																												(v430, v431) = (v427, v426);
																												break 'b93;
																											} else {
																												(v430, v431) = (v402, v401);
																												break 'b93;
																											}
																										}
																										'b96: {
																											v432 = bic_r(v407, v430);
																											v433 = any(&v432);
																											if v433 {
																												v435 = (((v169 as u64)) as *const i64).read_unaligned();
																												v436 = cat_w(v399, R([vdupq_n_u32(0); 1]));
																												iaee49b691cbd2db3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v432, a1, 2u32, v435, v171, v390, v391, v436, cat_w(v418, R([vdupq_n_u32(0); 1])));
																												v439 = ifdc2b620a56147f1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v432, a0, a1, v418, a3);
																												v441 = cne_r(v439, splat(4294967295u32 as u32));
																												v442 = and_r(v432, v441);
																												v443 = bsl_r(v442, v439, v431);
																												v444 = orr_r(v430, v442);
																												(v447, v448) = (v444, v443);
																												break 'b96;
																											} else {
																												(v447, v448) = (v430, v431);
																												break 'b96;
																											}
																										}
																										v449 = bic_r(v407, v447);
																										v450 = any(&v449);
																										if v450 {
																											v453 = bsl_r(v449, add_r(v399, splat(1u32 as u32)), v399);
																											(v398, v399, v400, v401, v402) = (v449, v453, v416, v448, v447);
																											continue 'l86;
																										} else {
																											(v373, v374, v375) = (v448, v447, v416);
																											break 'b77;
																										}
																									} else {
																										(v373, v374, v375) = (v401, v402, v400);
																										break 'b77;
																									}
																								} else {
																									(v373, v374, v375) = (v401, v402, v400);
																									break 'b77;
																								}
																							}
																						} else {
																							(v373, v374, v375) = (v384, v383, v234);
																							break 'b77;
																						}
																					} else {
																						(v373, v374, v375) = (v313, v314, v234);
																						break 'b77;
																					}
																				}
																				v376 = any(&v362);
																				if v376 {
																					(((a3 as u64)) as *mut u32).write_unaligned((words1(v228)[last(&v362)] as u32));
																					v457 = bsl_r(v362, splat(13u32 as u32), v373);
																					v458 = orr_r(v374, v362);
																					(v297, v298, v299, v300) = (v458, v457, v315, v375);
																					break 'b62;
																				} else {
																					(v297, v298, v299, v300) = (v374, v373, v315, v375);
																					break 'b62;
																				}
																			} else {
																				(v297, v298, v299, v300) = (v314, v313, v315, v234);
																				break 'b62;
																			}
																		} else {
																			(v297, v298, v299, v300) = (v287, v286, v233, v234);
																			break 'b62;
																		}
																	}
																	v301 = bic_r(v253, v251);
																	v302 = bic_r(v301, v297);
																	v304 = bsl_r(v302, add_r(v231, splat((1i64 as i32) as u32)), v231);
																	(v267, v268, v269, v270, v271, v272) = (v297, v259, v304, v298, v299, v300);
																	break 'b54;
																} else {
																	(v267, v268, v269, v270, v271, v272) = (v229, v230, v231, v232, v233, v234);
																	break 'b54;
																}
															}
															v273 = bic_r(v244, v267);
															v274 = any(&v273);
															if v274 {
																v461 = i615c58f3bb3b3316(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v273, a0, v194, v228);
																v462 = bsl_r(v273, v461, v228);
																(v227, v228, v229, v230, v231, v232, v233, v234) = (v273, v462, v267, v268, v269, v270, v271, v272);
																continue 'l44;
															} else {
																(v237, v238) = (v267, v270);
																break 'b49;
															}
														} else {
															(v237, v238) = (v229, v232);
															break 'b49;
														}
													} else {
														(v237, v238) = (v229, v232);
														break 'b49;
													}
												}
												v239 = bic_r(v219, v237);
												v240 = bsl_r(v239, splat(4294967295u32 as u32), v238);
												v65 = v240;
												break 'b7;
											}
										} else {
											v65 = v218;
											break 'b7;
										}
									} else {
										v65 = v198;
										break 'b7;
									}
								} else {
									v65 = v190;
									break 'b7;
								}
							} else {
								v65 = v163;
								break 'b7;
							}
						} else {
							v65 = v154;
							break 'b7;
						}
					} else {
						v65 = v137;
						break 'b7;
					}
				} else {
					v65 = v120;
					break 'b7;
				}
			}
		} else {
			v65 = splat(v55 as u32);
			break 'b7;
		}
	}
	return v65;
}

/// `merge_enckeys_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia58ab67224f04c9c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v56: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u32;
	'b3: {
		v2 = k;
		v9 = (cx.fp as u64).wrapping_add(7424);
		v10 = (cx.fp as u64).wrapping_add(14080);
		iade125bfb60cbee1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		v15 = (cx.fp as u64).wrapping_add(20736);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
		v19 = (cx.fp as u64).wrapping_add(7628);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(22784);
		iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
		v23 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		core::ptr::copy((v21 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v26);
		v28 = (cx.fp as u64).wrapping_add(25088);
		v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v31 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v30);
		v32 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (cx.fp as u64).wrapping_add(28416);
		i5c39fcd420b3250c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v31, v9, v36);
		v39 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v39 as u64) as *const u8, (v37 as u64) as *mut u8, 104);
		core::ptr::copy((v37 as u64) as *const u8, (v28 as u64) as *mut u8, 104);
		core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v43 = (((v32 as u64)) as *const u64).read_unaligned();
		v45 = (((v43.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v45 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			v49 = (cx.fp as u64).wrapping_add(25164);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			v51 = 2u32.wrapping_mul(v50);
			v52 = (cx.fp as u64).wrapping_add(25180);
			v53 = (((v52 as u64)) as *const u32).read_unaligned();
			v54 = v51.wrapping_mul(v53);
			v56 = v54;
			break 'b3;
		}
	}
	return v56;
}

/// `wave_seed_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia59a47a46057ca5f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v18: R<1>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v186: u32;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: u32;
	let mut v170: u32;
	let mut v171: u32;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v192: u64;
	let mut v194: u32;
	let mut v223: bool;
	let mut v199: u32;
	let mut v230: u32;
	let mut v231: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v206: u32;
	let mut v215: u32;
	v18 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(7936);
	v67 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(39424);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v18, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v18, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v18, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v18, v111);
		v113 = bic_r(v18, v112);
		v114 = any(&v113);
		if v114 {
			v126 = cne_r(v94, splat(0u32 as u32));
			v127 = and_r(v113, v126);
			v128 = orr_r(v112, v127);
			v129 = bic_r(v113, v128);
			v130 = any(&v129);
			if v130 {
				'b17: {
					v134 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v135 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v129, v66, v134);
					v137 = (((v83.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v137 != 0u32)) {
						'b18: {
							(((v135.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
							(((v135.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
							(((v135.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v135.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v135.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
							v151 = v135.wrapping_add(352u64);
							v153 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							if ((v153 != 0u32)) {
								v186 = 1u32;
								break 'b18;
							} else {
								v186 = 0u32;
								break 'b18;
							}
						}
						'b25: {
							(((v151 as u64)) as *mut u32).write_unaligned(v186);
							(((v135.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
							(((v135.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
							v192 = v135.wrapping_add(364u64);
							v194 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							if ((v194 == 1u32)) {
								v199 = 0u32;
								break 'b25;
							} else {
								v199 = 1u32;
								break 'b25;
							}
						}
						(((v192 as u64)) as *mut u32).write_unaligned(v199);
						(((v135.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						(((v135.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						if v130 {
							v206 = 0u32;
							'l30: loop {
								(((v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v206)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v130 {
									v215 = v206.wrapping_add(1u32);
									if v130 {
										if ((v215 < 16u32)) {
											v206 = v215;
											continue 'l30;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				v158 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v159 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v129, v66, v158);
				v161 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v163 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v164 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v129, v66, v163);
				v166 = (((v80.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				v167 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v129, v66, v166);
				v168 = if3b81521031e514c(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v129, v159, v164, v135, v167, v161);
				v170 = (((v159.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v171 = 4u32.wrapping_add(v170);
				v176 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v129, v91, 2u32, splat64(((384u32.wrapping_add(4u32.wrapping_mul(v171).wrapping_mul(v168)) as u64)) as u64));
				v178 = ceq_r(v176, R([vdupq_n_u32(0); 1]));
				v179 = and_r(v129, v178);
				v180 = orr_r(v128, v179);
				v181 = bic_r(v129, v180);
				v182 = any(&v181);
				if v182 {
					v223 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v181, v91, 4u32, 384u64);
					if ((!v223)) {
						return ;
					} else {
						if v182 {
							v230 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v231 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v181, v66, v230);
							v233 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v234 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v181, v66, v233);
							(((v231.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v168);
							(((v231.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v171);
							(((v234.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
							(((v234.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v171);
							return ;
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

/// `enc_pick`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5b0966202514193(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v16: bool;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v72: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v109: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v135: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v146: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v150: i64;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: i64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: i64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v163: u64;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v175: u64;
	v4 = k;
	v13 = (cx.fp as u64).wrapping_add(0);
	core::ptr::copy((a0 as u64) as *const u8, (v13 as u64) as *mut u8, 248);
	v15 = (cx.fp as u64).wrapping_add(88);
	v16 = ((((v15 as u64)) as *const u8).read_unaligned() != 0);
	if v16 {
		v18 = v13.wrapping_add(96u64);
		v19 = (cx.fp as u64).wrapping_add(12800);
		core::ptr::copy((v18 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		return ;
	} else {
		'b5: {
			v22 = (cx.fp as u64).wrapping_add(7936);
			v23 = (cx.fp as u64).wrapping_add(84);
			v24 = (((v23 as u64)) as *const u32).read_unaligned();
			v25 = (((v13 as u64)) as *const i64).read_unaligned();
			v26 = (cx.fp as u64).wrapping_add(15360);
			(((v26 as u64)) as *mut u32).write_unaligned(0u32);
			v28 = (cx.fp as u64).wrapping_add(15364);
			(((v28 as u64)) as *mut u32).write_unaligned(0u32);
			v30 = (cx.fp as u64).wrapping_add(15368);
			(((v30 as u64)) as *mut u32).write_unaligned(0u32);
			v32 = (cx.fp as u64).wrapping_add(15372);
			(((v32 as u64)) as *mut u32).write_unaligned(0u32);
			v34 = (cx.fp as u64).wrapping_add(15376);
			(((v34 as u64)) as *mut u32).write_unaligned(v24);
			v36 = (cx.fp as u64).wrapping_add(15384);
			(((v36 as u64)) as *mut i64).write_unaligned(v25);
			v38 = (cx.fp as u64).wrapping_add(15392);
			(((v38 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v40 = (cx.fp as u64).wrapping_add(15400);
			(((v40 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v42 = (cx.fp as u64).wrapping_add(15408);
			(((v42 as u64)) as *mut u64).write_unaligned(1u64);
			v44 = (cx.fp as u64).wrapping_add(15416);
			(((v44 as u64)) as *mut u64).write_unaligned(0u64);
			v46 = (cx.fp as u64).wrapping_add(17408);
			core::ptr::copy((v26 as u64) as *const u8, (v46 as u64) as *mut u8, 64);
			v48 = (cx.fp as u64).wrapping_add(9984);
			core::ptr::copy((v46 as u64) as *const u8, (v48 as u64) as *mut u8, 64);
			core::ptr::copy((v48 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
			v51 = (cx.fp as u64).wrapping_add(200);
			v52 = (((v51 as u64)) as *const u64).read_unaligned();
			v53 = (cx.fp as u64).wrapping_add(208);
			v54 = (((v53 as u64)) as *const u64).read_unaligned();
			v55 = v52.wrapping_add(v54);
			v56 = (cx.fp as u64).wrapping_add(216);
			v57 = (((v56 as u64)) as *const u64).read_unaligned();
			v58 = (cx.fp as u64).wrapping_add(224);
			v59 = (((v58 as u64)) as *const u64).read_unaligned();
			v60 = v57.wrapping_add(v59);
			v61 = (cx.fp as u64).wrapping_add(192);
			v62 = (((v61 as u64)) as *const u64).read_unaligned();
			if ((v55 < v62)) {
				v67 = v55;
				break 'b5;
			} else {
				v67 = v62;
				break 'b5;
			}
		}
		'b8: {
			v68 = (cx.fp as u64).wrapping_add(232);
			v69 = (((v68 as u64)) as *const u64).read_unaligned();
			if ((v69 < v67)) {
				v72 = (((v68 as u64)) as *const u64).read_unaligned();
				v75 = v72;
				break 'b8;
			} else {
				v75 = v67;
				break 'b8;
			}
		}
		'b13: {
			v76 = (cx.fp as u64).wrapping_add(240);
			v77 = (((v76 as u64)) as *const u64).read_unaligned();
			if ((v77 == v60)) {
				v80 = (((v76 as u64)) as *const u64).read_unaligned();
				if ((v80 < v75)) {
					(((v22 as u64)) as *mut u32).write_unaligned(4u32);
					v85 = (cx.fp as u64).wrapping_add(7940);
					v86 = (cx.fp as u64).wrapping_add(168);
					v87 = (((v86 as u64)) as *const u32).read_unaligned();
					(((v85 as u64)) as *mut u32).write_unaligned(v87);
					v89 = (cx.fp as u64).wrapping_add(7944);
					v90 = (cx.fp as u64).wrapping_add(172);
					v91 = (((v90 as u64)) as *const u32).read_unaligned();
					(((v89 as u64)) as *mut u32).write_unaligned(v91);
					v93 = (cx.fp as u64).wrapping_add(7948);
					v94 = (((v23 as u64)) as *const u32).read_unaligned();
					(((v93 as u64)) as *mut u32).write_unaligned(v94.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32));
					v99 = (cx.fp as u64).wrapping_add(7984);
					v100 = (((v56 as u64)) as *const u64).read_unaligned();
					(((v99 as u64)) as *mut u64).write_unaligned(v100);
					v102 = (cx.fp as u64).wrapping_add(7992);
					v103 = (((v58 as u64)) as *const u64).read_unaligned();
					(((v102 as u64)) as *mut u64).write_unaligned(v103);
					v105 = (cx.fp as u64).wrapping_add(12800);
					core::ptr::copy((v22 as u64) as *const u8, (v105 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		v109 = (((v76 as u64)) as *const u64).read_unaligned();
		if ((v109 == v55)) {
			(((v22 as u64)) as *mut u32).write_unaligned(2u32);
			v113 = (cx.fp as u64).wrapping_add(7940);
			v114 = (cx.fp as u64).wrapping_add(160);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			(((v113 as u64)) as *mut u32).write_unaligned(v115);
			v117 = (cx.fp as u64).wrapping_add(7944);
			v118 = (cx.fp as u64).wrapping_add(164);
			v119 = (((v118 as u64)) as *const u32).read_unaligned();
			(((v117 as u64)) as *mut u32).write_unaligned(v119);
			v121 = (cx.fp as u64).wrapping_add(7948);
			v122 = (cx.fp as u64).wrapping_add(80);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			(((v121 as u64)) as *mut u32).write_unaligned(v123);
			v125 = (cx.fp as u64).wrapping_add(7984);
			v126 = (((v51 as u64)) as *const u64).read_unaligned();
			(((v125 as u64)) as *mut u64).write_unaligned(v126);
			v128 = (cx.fp as u64).wrapping_add(7992);
			v129 = (((v53 as u64)) as *const u64).read_unaligned();
			(((v128 as u64)) as *mut u64).write_unaligned(v129);
			v131 = (cx.fp as u64).wrapping_add(12800);
			core::ptr::copy((v22 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
			return ;
		} else {
			'b20: {
				v134 = (((v76 as u64)) as *const u64).read_unaligned();
				v135 = (((v68 as u64)) as *const u64).read_unaligned();
				if ((v134 == v135)) {
					v138 = (((v68 as u64)) as *const u64).read_unaligned();
					v139 = (((v61 as u64)) as *const u64).read_unaligned();
					if ((v138 < v139)) {
						(((v22 as u64)) as *mut u32).write_unaligned(3u32);
						v144 = (cx.fp as u64).wrapping_add(7940);
						v145 = (cx.fp as u64).wrapping_add(176);
						v146 = (((v145 as u64)) as *const u32).read_unaligned();
						(((v144 as u64)) as *mut u32).write_unaligned(v146);
						v148 = (cx.fp as u64).wrapping_add(7960);
						v149 = (cx.fp as u64).wrapping_add(24);
						v150 = (((v149 as u64)) as *const i64).read_unaligned();
						(((v148 as u64)) as *mut i64).write_unaligned(v150);
						v152 = (cx.fp as u64).wrapping_add(7968);
						v153 = (cx.fp as u64).wrapping_add(32);
						v154 = (((v153 as u64)) as *const i64).read_unaligned();
						(((v152 as u64)) as *mut i64).write_unaligned(v154);
						v156 = (cx.fp as u64).wrapping_add(7976);
						v157 = (cx.fp as u64).wrapping_add(184);
						v158 = (((v157 as u64)) as *const i64).read_unaligned();
						(((v156 as u64)) as *mut i64).write_unaligned(v158);
						v160 = (cx.fp as u64).wrapping_add(7984);
						v161 = (((v68 as u64)) as *const u64).read_unaligned();
						(((v160 as u64)) as *mut u64).write_unaligned(v161);
						v163 = (cx.fp as u64).wrapping_add(12800);
						core::ptr::copy((v22 as u64) as *const u8, (v163 as u64) as *mut u8, 64);
						return ;
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
			(((v22 as u64)) as *mut u32).write_unaligned(1u32);
			v168 = (cx.fp as u64).wrapping_add(7940);
			v169 = (cx.fp as u64).wrapping_add(160);
			v170 = (((v169 as u64)) as *const u32).read_unaligned();
			(((v168 as u64)) as *mut u32).write_unaligned(v170);
			v172 = (cx.fp as u64).wrapping_add(7984);
			v173 = (((v61 as u64)) as *const u64).read_unaligned();
			(((v172 as u64)) as *mut u64).write_unaligned(v173);
			v175 = (cx.fp as u64).wrapping_add(12800);
			core::ptr::copy((v22 as u64) as *const u8, (v175 as u64) as *mut u8, 64);
			return ;
		}
	}
}

/// `enc_resid`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5f1fbd76d8c8475(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	v1 = k;
	v8 = fla((cx.fp as u64).wrapping_add(1024), 16);
	v9 = fla((cx.fp as u64).wrapping_add(5376), 16);
	{ let i = words1(iota(0)); stj_u64(v1, a1, |j| (((cx.fp as u64).wrapping_add(5376)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v12 = fla((cx.fp as u64).wrapping_add(5384), 16);
	{ let i = words1(iota(0)); stj_u64(v1, sar64(a1, ((63i64 as i64) as u32) % 64), |j| (((cx.fp as u64).wrapping_add(5384)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6144), 16);
	cpyb((cx.fp as u64).wrapping_add(6144), (cx.fp as u64).wrapping_add(5376), &v1, 16);
	v17 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(6144), &v1, 16);
	cpyb((cx.fp as u64).wrapping_add(1024), (cx.fp as u64).wrapping_add(1536), &v1, 16);
	v20 = fla((cx.fp as u64).wrapping_add(2048), 16);
	v21 = fla((cx.fp as u64).wrapping_add(2560), 16);
	i1a111d37fadb92e9(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a2, a3);
	v23 = fla((cx.fp as u64).wrapping_add(6656), 16);
	cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(6656), &v1, 16);
	cpyb((cx.fp as u64).wrapping_add(2048), (cx.fp as u64).wrapping_add(2560), &v1, 16);
	v26 = fla((cx.fp as u64).wrapping_add(3072), 16);
	v27 = ld_u64(((cx.fp as u64).wrapping_add(1024)) as *const u8, iota(0), 16);
	v28 = ld_u64(((cx.fp as u64).wrapping_add(2048)) as *const u8, iota(0), 16);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v27, v28), |j| (((cx.fp as u64).wrapping_add(3072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(3080), 16);
	v32 = fla((cx.fp as u64).wrapping_add(1032), 16);
	v33 = ld_u64(((cx.fp as u64).wrapping_add(1032)) as *const u8, iota(0), 16);
	v34 = v33;
	v35 = fla((cx.fp as u64).wrapping_add(2056), 16);
	v36 = ld_u64(((cx.fp as u64).wrapping_add(2056)) as *const u8, iota(0), 16);
	v38 = add64(v34, v36);
	v39 = ld_u64(((cx.fp as u64).wrapping_add(3072)) as *const u8, iota(0), 16);
	v40 = ld_u64(((cx.fp as u64).wrapping_add(1024)) as *const u8, iota(0), 16);
	v42 = lt64(v39, v40);
	v43 = bic_r(v1, v42);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v38, cat_w(bsl_r(v43, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))), |j| (((cx.fp as u64).wrapping_add(3080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v1, a0, |j| (((cx.fp as u64).wrapping_add(5376)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v1, sar64(a0, ((63i64 as i64) as u32) % 64), |j| (((cx.fp as u64).wrapping_add(5384)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	cpyb((cx.fp as u64).wrapping_add(6144), (cx.fp as u64).wrapping_add(5376), &v1, 16);
	v54 = fla((cx.fp as u64).wrapping_add(4096), 16);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(6144), &v1, 16);
	v56 = fla((cx.fp as u64).wrapping_add(3584), 16);
	iba68a5988dc50b2a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, v54, v26);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(6656), &v1, 16);
	v59 = fla((cx.fp as u64).wrapping_add(4608), 16);
	cpyb((cx.fp as u64).wrapping_add(4608), (cx.fp as u64).wrapping_add(3584), &v1, 16);
	return ;
}

/// `ukl_stc_u64`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia60904daa27aeb85(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: bool;
	'b3: {
		v1 = k;
		v12 = ceq_r((lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(0u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v15 = any(&v13);
		if v15 {
			sta_u64(add64(splat64(a0 as u64), a1), v13, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v22 = any(&v14);
	if v22 {
		i6adc3ba4ddb672a6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v14, a0, a1, a2, 64u32);
		return ;
	} else {
		return ;
	}
}

