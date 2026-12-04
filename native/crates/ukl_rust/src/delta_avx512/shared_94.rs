//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_places_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd4937d022df42ef(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i62322de5d44e8ccb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i62d4af22885a8b5f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `enc_sample`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd4b3030c62b3763(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v2: R<1>;
	let mut v27: i64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v38: R<2>;
	let mut v39: i64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v59: u64;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: u32;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v107: u32;
	let mut v108: u32;
	let mut v109: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v114: u32;
	let mut v256: u32;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v98: R<1>;
	let mut v100: u32;
	let mut v121: u32;
	let mut v124: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: u64;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v193: R<2>;
	let mut v197: u64;
	let mut v201: R<2>;
	let mut v202: u64;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: u64;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v214: R<2>;
	let mut v218: u64;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v230: u64;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v243: u32;
	let mut v246: u32;
	let mut v251: u32;
	'b4: {
		v2 = k;
		v27 = 0i64;
		v28 = add64(a0, splat64(248u64 as u64));
		v29 = lda_u64(v28, v2);
		v30 = fla(cx.fp as u64 + 12800, 88);
		v31 = (cx.fp as u64 + 15616);
		v32 = (l64(v29)[first(&v2)] as u64);
		i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v32, a4);
		v34 = (cx.fp as u64 + 29696);
		{ let f = [(v34 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v31 as u64) as *mut u8, 88); }
		cpy(at((cx.fp as u64 + 12800), iota(0), 88), [(v31 as u64); 16], &v2, 88);
		{ let i = words1(iota(0)); stj_u64(v2, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v38 = fla(cx.fp as u64 + 12808, 88);
		v39 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words1(iota(0)); stj_u64(v2, splat64(v39 as u64), |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v41 = fla(cx.fp as u64 + 12816, 88);
		v42 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
		{ let i = words1(iota(0)); stj_u64(v2, v42, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v44 = add64(v30, splat64(40u64 as u64));
		v45 = (cx.fp as u64 + 26112);
		(((v45 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v48 = (cx.fp as u64 + 26120);
		(((v48 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v50 = (cx.fp as u64 + 26624);
		{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v50 as u64) as *mut u8, 16); }
		v52 = (cx.fp as u64 + 18432);
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v52 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), [(v52 as u64); 16], &v2, 16);
		v55 = add64(v30, splat64(56u64 as u64));
		(((v45 as u64)) as *mut u64).write_unaligned(0u64);
		(((v48 as u64)) as *mut i64).write_unaligned(v39);
		{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v50 as u64) as *mut u8, 16); }
		v59 = (cx.fp as u64 + 18944);
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v59 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), [(v59 as u64); 16], &v2, 16);
		v62 = fla(cx.fp as u64 + 12872, 88);
		{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v64 = fla(cx.fp as u64 + 12880, 88);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v66 = fla(cx.fp as u64 + 12884, 88);
		v67 = i2cc292765c83d8a3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a3);
		{ let i = words1(iota(0)); stj_u32(v2, v67, |j| (((cx.fp as u64 + 12884)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		if ((0u32 < a3)) {
			(v71, v72, v73, v74) = (0u32, splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64));
			'l3: loop {
				'b9: {
					v75 = v71.checked_div(128u32).unwrap_or(0);
					v76 = any(&v2);
					if v76 {
						'b10: {
							v107 = v75.wrapping_mul(128u32);
							v108 = v71.wrapping_add(256u32);
							v109 = (v108 < a3);
							if v109 {
								v114 = v108;
								break 'b10;
							} else {
								v114 = a3;
								break 'b10;
							}
						}
						if ((v107 < v114)) {
							(v83, v84, v85, v86) = (v75, v72, v73, v74);
							'l17: loop {
								'b22: {
									v87 = fla(cx.fp as u64 + 26112, 104);
									cpy(at((cx.fp as u64 + 26112), iota(0), 104), l64(v28), &v2, 104);
									v89 = fla(cx.fp as u64 + 26148, 104);
									v90 = ld_u32(((cx.fp as u64 + 26148)) as *const u8, iota(0), 104);
									v91 = fla(cx.fp as u64 + 26200, 104);
									v92 = ld_u32(((cx.fp as u64 + 26200)) as *const u8, iota(0), 104);
									v98 = add_r(v90, mul_r(add_r(mul_r(add_r(mul_r(splat(a1 as u32), v92), splat(v83 as u32)), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
									v100 = a3.wrapping_sub(v83.wrapping_mul(128u32));
									if ((128u32 < v100)) {
										v121 = 128u32;
										break 'b22;
									} else {
										v121 = v100;
										break 'b22;
									}
								}
								'b25: {
									v124 = lda_u64(add64(v29, cat_w(v98, R([vdupq_n_u32(0); 1]))), v2);
									v128 = lda_u64(add64(v29, cat_w(add_r(v98, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
									v129 = fla(cx.fp as u64 + 20992, 16);
									v133 = lda_u64(add64(v29, cat_w(add_r(v98, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
									{ let i = words1(iota(0)); stj_u64(v2, v133, |j| (((cx.fp as u64 + 20992)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v135 = fla(cx.fp as u64 + 21000, 16);
									v139 = lda_u64(add64(v29, cat_w(add_r(v98, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
									{ let i = words1(iota(0)); stj_u64(v2, v139, |j| (((cx.fp as u64 + 21000)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v141 = fla(cx.fp as u64 + 21504, 16);
									v145 = lda_u64(add64(v29, cat_w(add_r(v98, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
									{ let i = words1(iota(0)); stj_u64(v2, v145, |j| (((cx.fp as u64 + 21504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v147 = fla(cx.fp as u64 + 21512, 16);
									v151 = lda_u64(add64(v29, cat_w(add_r(v98, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
									{ let i = words1(iota(0)); stj_u64(v2, v151, |j| (((cx.fp as u64 + 21512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v153 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
									v155 = lt64s(v124, v153);
									v156 = and_r(v2, v155);
									v157 = bic_r(v2, v155);
									v158 = bsl_w(v156, v124, v84);
									v159 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
									v160 = bsl_w(v157, v159, v158);
									{ let i = words1(iota(0)); stj_u64(v2, v160, |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v162 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
									v164 = lt64s(v162, v128);
									v165 = and_r(v2, v164);
									v166 = bic_r(v2, v164);
									v167 = bsl_w(v165, v128, v85);
									v168 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
									v169 = bsl_w(v166, v168, v167);
									{ let i = words1(iota(0)); stj_u64(v2, v169, |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v171 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
									v173 = lt64s(v171, v124);
									v174 = and_r(v2, v173);
									v175 = bic_r(v2, v173);
									v176 = bsl_w(v174, v124, v86);
									v177 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
									v178 = bsl_w(v175, v177, v176);
									{ let i = words1(iota(0)); stj_u64(v2, v178, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v180 = fla(cx.fp as u64 + 22016, 16);
									v181 = (l64(v44)[first(&v2)] as u64);
									v183 = eq64(v44, splat64(v181 as u64));
									v184 = bic_r(v2, v183);
									v185 = (l64(v129)[first(&v2)] as u64);
									v187 = eq64(v129, splat64(v185 as u64));
									v188 = bic_r(v2, v187);
									v189 = orr_r(v184, v188);
									v190 = any(&v189);
									if v190 {
										ic86306dd1ba6441f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v44, v129);
										v193 = fla(cx.fp as u64 + 27648, 16);
										cpy(at((cx.fp as u64 + 22016), iota(0), 16), at((cx.fp as u64 + 27648), iota(0), 16), &v2, 16);
										break 'b25;
									} else {
										i47ec761f83fdb7d4(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v181, v185);
										v197 = (cx.fp as u64 + 27648);
										cpy(at((cx.fp as u64 + 22016), iota(0), 16), [(v197 as u64); 16], &v2, 16);
										break 'b25;
									}
								}
								'b28: {
									cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 22016), iota(0), 16), &v2, 16);
									v201 = fla(cx.fp as u64 + 22528, 16);
									v202 = (l64(v55)[first(&v2)] as u64);
									v204 = eq64(v55, splat64(v202 as u64));
									v205 = bic_r(v2, v204);
									v206 = (l64(v141)[first(&v2)] as u64);
									v208 = eq64(v141, splat64(v206 as u64));
									v209 = bic_r(v2, v208);
									v210 = orr_r(v205, v209);
									v211 = any(&v210);
									if v211 {
										i0f127fdee437cd2b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v55, v141);
										v214 = fla(cx.fp as u64 + 27648, 16);
										cpy(at((cx.fp as u64 + 22528), iota(0), 16), at((cx.fp as u64 + 27648), iota(0), 16), &v2, 16);
										break 'b28;
									} else {
										iad5ca5f26ffb3204(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v202, v206);
										v218 = (cx.fp as u64 + 27648);
										cpy(at((cx.fp as u64 + 22528), iota(0), 16), [(v218 as u64); 16], &v2, 16);
										break 'b28;
									}
								}
								cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 22528), iota(0), 16), &v2, 16);
								v225 = lda_u32(add64(v29, cat_w(add_r(v98, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
								v226 = and_r(v225, splat(65535u32 as u32));
								v227 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
								{ let i = words1(iota(0)); stj_u32(v2, add_r(v227, v226), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								v230 = (v121 as u64);
								v231 = v128;
								v233 = sub64(v231, v124);
								v234 = { let w0 = l64(v233); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
								v238 = mul64(splat64(v230 as u64), cat_w(sub_r(splat(64u32 as u32), (lo::<1, 2>(v234))), R([vdupq_n_u32(0); 1])));
								v239 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
								{ let i = words1(iota(0)); stj_u64(v2, add64(v239, v238), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								if v76 {
									v243 = v83.wrapping_add(1u32);
									if v76 {
										'b35: {
											v246 = v243.wrapping_mul(128u32);
											if v109 {
												v251 = v108;
												break 'b35;
											} else {
												v251 = a3;
												break 'b35;
											}
										}
										if ((v246 < v251)) {
											(v83, v84, v85, v86) = (v243, v160, v169, v178);
											continue 'l17;
										} else {
											(v103, v104, v105) = (v160, v169, v178);
											break 'b9;
										}
									} else {
										(v103, v104, v105) = (v160, v169, v178);
										break 'b9;
									}
								} else {
									(v103, v104, v105) = (v160, v169, v178);
									break 'b9;
								}
							}
						} else {
							(v103, v104, v105) = (v72, v73, v74);
							break 'b9;
						}
					} else {
						(v103, v104, v105) = (v72, v73, v74);
						break 'b9;
					}
				}
				if v76 {
					v256 = v71.wrapping_add(2048u32);
					if v76 {
						if ((v256 < a3)) {
							(v71, v72, v73, v74) = (v256, v103, v104, v105);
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
		} else {
			break 'b4;
		}
	}
	v78 = fla(cx.fp as u64 + 23040, 88);
	cpy(at((cx.fp as u64 + 23040), iota(0), 88), at((cx.fp as u64 + 12800), iota(0), 88), &v2, 88);
	return ;
}

/// `consolidate_ranks_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd63b3c125c58914(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v81: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v141: u64;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v201: R<2>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v244: R<2>;
	let mut v248: R<2>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v259: R<2>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v266: R<2>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v279: u64;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: u64;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v292: R<2>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v300: u64;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: u64;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<2>;
	let mut v317: u64;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v324: R<2>;
	let mut v328: R<2>;
	let mut v331: R<1>;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v339: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v346: R<2>;
	let mut v348: R<1>;
	let mut v350: R<1>;
	v7 = k;
	v46 = (l64(a3)[first(&v7)] as u64);
	v48 = eq64(a3, splat64(v46 as u64));
	v49 = bic_r(v7, v48);
	v50 = any(&v49);
	if v50 {
		v52 = (cx.fp as u64 + 7936);
		v53 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v55 = (cx.fp as u64 + 115200);
		{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		v58 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v7, a5, a3, a27);
		v60 = ceq_r(v58, splat(4294967295u32 as u32));
		v61 = and_r(v7, v60);
		v62 = bic_r(v7, v61);
		v63 = any(&v62);
		if v63 {
			'b7: {
				v67 = (words1(v58)[first(&v62)] as u32);
				v68 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v62, a5, a3, v67);
				v70 = lda_u32(add64(a3, splat64(12u64 as u64)), v62);
				v75 = bsl_w(v62, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v58, v70), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v77 = lda_u32(add64(a3, splat64(16u64 as u64)), v62);
				v81 = bsl_w(v62, add64(splat64(a2 as u64), cat_w(mul_r(v58, v77), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v87 = mul64(cat_w(mul_r(v58, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v89 = bsl_w(v62, add64(splat64(a4 as u64), v87), splat64(a4 as u64));
				v91 = bsl_w(v62, add64(splat64(a5 as u64), v87), splat64(a5 as u64));
				v94 = add_r(mul_r(sub_r(splat(a27 as u32), v68), splat(16u32 as u32)), a28);
				v95 = lda_u32(a3, v62);
				v100 = lda_u32(add64(v89, mul64(cat_w(add_r(splat(0u32 as u32), v95), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v62);
				v101 = cge_r(v94, v100);
				v102 = v101;
				v103 = bic_r(v62, v102);
				v104 = any(&v103);
				if v104 {
					v108 = lda_u32(add64(v91, splat64(360u64 as u64)), v103);
					v109 = cne_r(v108, splat(0u32 as u32));
					v110 = v109;
					v111 = bic_r(v103, v110);
					v113 = lda_u32(add64(v91, splat64(364u64 as u64)), v111);
					v116 = bsl_r(v103, orr_r(v109, cne_r(v113, splat(0u32 as u32))), v101);
					v119 = v116;
					break 'b7;
				} else {
					v119 = v101;
					break 'b7;
				}
			}
			v120 = v119;
			v121 = and_r(v62, v120);
			v122 = orr_r(v61, v121);
			v123 = bic_r(v62, v122);
			v124 = any(&v123);
			if v124 {
				'b12: {
					v126 = fla(cx.fp as u64 + 19968, 216);
					v127 = fla(cx.fp as u64 + 26880, 216);
					v128 = (l64(v75)[first(&v123)] as u64);
					v129 = (l64(v81)[first(&v123)] as u64);
					i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v52, v128, v129, true);
					v131 = fla(cx.fp as u64 + 118272, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 118272), iota(0), 216), &v123, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v123, 216);
					v134 = fla(cx.fp as u64 + 33792, 64);
					v135 = add64(v75, splat64(4u64 as u64));
					v136 = lda_u32(v135, v123);
					v137 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v52, v136);
					v138 = fla(cx.fp as u64 + 20180, 216);
					v139 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v140 = fla(cx.fp as u64 + 35840, 64);
					v141 = (l64(v137)[first(&v123)] as u64);
					v143 = eq64(v137, splat64(v141 as u64));
					v144 = bic_r(v123, v143);
					v145 = any(&v144);
					if v145 {
						i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v137, v139);
						v149 = fla(cx.fp as u64 + 101376, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 101376), iota(0), 64), &v123, 64);
						break 'b12;
					} else {
						i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v141, v139);
						v153 = fla(cx.fp as u64 + 101376, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 101376), iota(0), 64), &v123, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v123, 64);
					v157 = lda_u32(v135, v123);
					v158 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v52, v157);
					v159 = fla(cx.fp as u64 + 38144, 104);
					v161 = lda_u32(add64(v75, splat64(12u64 as u64)), v123);
					v162 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v52, v161);
					v163 = fla(cx.fp as u64 + 98304, 64);
					cpy(at((cx.fp as u64 + 98304), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v123, 64);
					v165 = ld_u64(((cx.fp as u64 + 98304)) as *const u8, iota(0), 64);
					v167 = lda_u32(add64(v165, splat64(4u64 as u64)), v123);
					v168 = fla(cx.fp as u64 + 41472, 104);
					v169 = (l64(v162)[first(&v123)] as u64);
					v171 = eq64(v162, splat64(v169 as u64));
					v172 = bic_r(v123, v171);
					v173 = (l64(v126)[first(&v123)] as u64);
					v175 = eq64(v126, splat64(v173 as u64));
					v176 = bic_r(v123, v175);
					v177 = orr_r(v172, v176);
					v178 = any(&v177);
					if v178 {
						i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v162, v126, v167);
						v181 = fla(cx.fp as u64 + 124416, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 124416), iota(0), 104), &v123, 104);
						break 'b15;
					} else {
						i5eacafd75abd4e11(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v169, v173, v167);
						v185 = fla(cx.fp as u64 + 124416, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 124416), iota(0), 104), &v123, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v123, 104);
					v189 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
					v191 = lda_u32(add64(v189, splat64(20u64 as u64)), v123);
					v193 = clt_r(v94, v191);
					v194 = and_r(v123, v193);
					v195 = any(&v194);
					if v195 {
						i9edb64d2648918e2(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v194, v126, v134, v159, v158, v94);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					cpy(at((cx.fp as u64 + 98304), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v123, 64);
					v201 = ld_u64(((cx.fp as u64 + 98304)) as *const u8, iota(0), 64);
					v203 = lda_u32(add64(v201, splat64(0u64 as u64)), v123);
					v205 = clt_r(v94, v203);
					v206 = and_r(v123, v205);
					v207 = any(&v206);
					if v207 {
						v209 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
						v210 = fla(cx.fp as u64 + 33808, 64);
						v211 = ld_u32(((cx.fp as u64 + 33808)) as *const u8, iota(0), 64);
						cpy(at((cx.fp as u64 + 98304), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v206, 64);
						v213 = fla(cx.fp as u64 + 100352, 16);
						v214 = ld_u64(((cx.fp as u64 + 98304)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u64(v206, v214, |j| (((cx.fp as u64 + 100352)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v216 = fla(cx.fp as u64 + 100360, 16);
						v217 = fla(cx.fp as u64 + 98328, 64);
						v218 = ld_u32(((cx.fp as u64 + 98328)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u32(v206, v218, |j| (((cx.fp as u64 + 100360)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v220 = fla(cx.fp as u64 + 100364, 16);
						v221 = fla(cx.fp as u64 + 98348, 64);
						v222 = ld_u32(((cx.fp as u64 + 98348)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u32(v206, v222, |j| (((cx.fp as u64 + 100364)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v224 = fla(cx.fp as u64 + 100864, 16);
						cpy(at((cx.fp as u64 + 100864), iota(0), 16), at((cx.fp as u64 + 100352), iota(0), 16), &v206, 16);
						v226 = fla(cx.fp as u64 + 44800, 16);
						cpy(at((cx.fp as u64 + 44800), iota(0), 16), at((cx.fp as u64 + 100864), iota(0), 16), &v206, 16);
						cpy(at((cx.fp as u64 + 98304), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v206, 64);
						v229 = ld_u64(((cx.fp as u64 + 98304)) as *const u8, iota(0), 64);
						v231 = lda_u32(add64(v229, splat64(0u64 as u64)), v206);
						v232 = i505550f009935006(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v206, v226, v231, v94);
						sta_u32(add64(v209, cat_w(add_r(v211, mul_r(splat(4u32 as u32), v232)), R([vdupq_n_u32(0); 1]))), v206, v94);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v240 = fla(cx.fp as u64 + 45312, 216);
					v241 = any(&v176);
					if v241 {
						i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v126);
						v244 = fla(cx.fp as u64 + 114176, 216);
						cpy(at((cx.fp as u64 + 45312), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v123, 216);
						break 'b24;
					} else {
						i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v173);
						v248 = fla(cx.fp as u64 + 114176, 216);
						cpy(at((cx.fp as u64 + 45312), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v123, 216);
						break 'b24;
					}
				}
				'b27: {
					v251 = ld_u32(((cx.fp as u64 + 45312)) as *const u8, iota(0), 216);
					v252 = fla(cx.fp as u64 + 52224, 216);
					if v241 {
						i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v126);
						v255 = fla(cx.fp as u64 + 114176, 216);
						cpy(at((cx.fp as u64 + 52224), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v123, 216);
						break 'b27;
					} else {
						i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v123, v173);
						v259 = fla(cx.fp as u64 + 114176, 216);
						cpy(at((cx.fp as u64 + 52224), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v123, 216);
						break 'b27;
					}
				}
				v263 = ld_u32(((cx.fp as u64 + 52224).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v264 = add_r(v251, v263);
				cpy(at((cx.fp as u64 + 98304), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v123, 64);
				v266 = ld_u64(((cx.fp as u64 + 98304)) as *const u8, iota(0), 64);
				v268 = lda_u32(add64(v266, splat64(4u64 as u64)), v123);
				v271 = clt_r(v94, mul_r(v264, v268));
				v272 = and_r(v123, v271);
				v273 = any(&v272);
				if v273 {
					'b32: {
						v275 = ld_u64(((cx.fp as u64 + 38144)) as *const u8, iota(0), 104);
						v276 = fla(cx.fp as u64 + 38168, 104);
						v277 = ld_u32(((cx.fp as u64 + 38168)) as *const u8, iota(0), 104);
						v278 = fla(cx.fp as u64 + 68352, 480);
						v279 = (l64(v126)[first(&v272)] as u64);
						v281 = eq64(v126, splat64(v279 as u64));
						v282 = bic_r(v272, v281);
						v283 = (l64(v158)[first(&v272)] as u64);
						v285 = eq64(v158, splat64(v283 as u64));
						v286 = bic_r(v272, v285);
						v287 = orr_r(v282, v286);
						v288 = any(&v287);
						if v288 {
							i3958cdd7bdf367b6(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v272, v126, v158);
							v292 = fla(cx.fp as u64 + 135680, 480);
							cpy(at((cx.fp as u64 + 68352), iota(0), 480), at((cx.fp as u64 + 135680), iota(0), 480), &v272, 480);
							break 'b32;
						} else {
							i8ed9bf5e85c8fc85(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v272, v279, v283);
							v296 = fla(cx.fp as u64 + 135680, 480);
							cpy(at((cx.fp as u64 + 68352), iota(0), 480), at((cx.fp as u64 + 135680), iota(0), 480), &v272, 480);
							break 'b32;
						}
					}
					'b35: {
						v299 = fla(cx.fp as u64 + 59136, 288);
						v300 = (l64(v159)[first(&v272)] as u64);
						v302 = eq64(v159, splat64(v300 as u64));
						v303 = bic_r(v272, v302);
						v304 = (l64(v278)[first(&v272)] as u64);
						v306 = eq64(v278, splat64(v304 as u64));
						v307 = bic_r(v272, v306);
						v308 = orr_r(v303, v307);
						v309 = orr_r(v308, v286);
						v310 = any(&v309);
						if v310 {
							i05aba6293f94f2ee(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v272, v159, v278, v158);
							v313 = fla(cx.fp as u64 + 126464, 288);
							cpy(at((cx.fp as u64 + 59136), iota(0), 288), at((cx.fp as u64 + 126464), iota(0), 288), &v272, 288);
							break 'b35;
						} else {
							i6dfed3d8c5722f61(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v272, v300, v304, v283);
							v317 = (cx.fp as u64 + 126464);
							cpy(at((cx.fp as u64 + 59136), iota(0), 288), [(v317 as u64); 16], &v272, 288);
							break 'b35;
						}
					}
					'b38: {
						v320 = fla(cx.fp as u64 + 83712, 216);
						v321 = any(&v282);
						if v321 {
							i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v272, v126);
							v324 = fla(cx.fp as u64 + 114176, 216);
							cpy(at((cx.fp as u64 + 83712), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v272, 216);
							break 'b38;
						} else {
							i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v272, v279);
							v328 = fla(cx.fp as u64 + 114176, 216);
							cpy(at((cx.fp as u64 + 83712), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v272, 216);
							break 'b38;
						}
					}
					'b41: {
						v331 = ld_u32(((cx.fp as u64 + 83712)) as *const u8, iota(0), 216);
						v332 = fla(cx.fp as u64 + 90624, 216);
						if v321 {
							i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v272, v126);
							v335 = fla(cx.fp as u64 + 114176, 216);
							cpy(at((cx.fp as u64 + 90624), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v272, 216);
							break 'b41;
						} else {
							i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v272, v279);
							v339 = fla(cx.fp as u64 + 114176, 216);
							cpy(at((cx.fp as u64 + 90624), iota(0), 216), at((cx.fp as u64 + 114176), iota(0), 216), &v272, 216);
							break 'b41;
						}
					}
					v343 = ld_u32(((cx.fp as u64 + 90624).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v344 = add_r(v331, v343);
					cpy(at((cx.fp as u64 + 98304), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v272, 64);
					v346 = ld_u64(((cx.fp as u64 + 98304)) as *const u8, iota(0), 64);
					v348 = lda_u32(add64(v346, splat64(4u64 as u64)), v272);
					v350 = ie0ccd21545937c68(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v272, v299, mul_r(v344, v348), v94);
					sta_u32(add64(v275, cat_w(add_r(v277, mul_r(splat(4u32 as u32), v350)), R([vdupq_n_u32(0); 1]))), v272, v94);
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
		iee2f3af775067f11(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v46, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `delta_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd779f6dbb644542(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v29: u32;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1 as u64)) as *const u32).read_unaligned();
	v20 = a0.wrapping_add((((v12.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
	v25 = v20.wrapping_add((((v13.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
	v29 = (((v25.wrapping_add((((a2 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v29;
}

/// `k0_nodes`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd84c6eacd6b073d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `wv_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd8570d63b2b4a36(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) {
	let mut v0: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: u64;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: u64;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	'b3: {
		v0 = k;
		v13 = mul_r(splat(8u32 as u32), a2);
		v16 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(1u32 as u32))));
		v19 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v16), 1);
		v21 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v19)));
		v24 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(4u32 as u32))));
		v27 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v24), 1);
		v30 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(2u32 as u32))));
		v33 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v30), 1);
		v35 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v33)));
		v38 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(6u32 as u32))));
		v41 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v38), 1);
		v44 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(7u32 as u32))));
		v47 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v44), 1);
		v50 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(3u32 as u32))));
		v53 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v50), 1);
		v55 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v53)));
		v56 = fla(cx.fp as u64 + 6400, 168);
		v57 = (l64(v21)[first(&v0)] as u64);
		v59 = eq64(v21, splat64(v57 as u64));
		v60 = bic_r(v0, v59);
		v61 = (l64(v35)[first(&v0)] as u64);
		v63 = eq64(v35, splat64(v61 as u64));
		v64 = bic_r(v0, v63);
		v65 = orr_r(v60, v64);
		v66 = (l64(v55)[first(&v0)] as u64);
		v68 = eq64(v55, splat64(v66 as u64));
		v69 = bic_r(v0, v68);
		v70 = orr_r(v65, v69);
		v71 = any(&v70);
		if v71 {
			iae9cb95ec8f27fba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v21, v27, v35, v41, v47, v55, splat64(a3 as u64));
			v74 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		} else {
			i223060d6755ad94a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v57, v27, v61, v41, v47, v66, a3);
			v78 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		}
	}
	v81 = fla(cx.fp as u64 + 11776, 168);
	cpy(at((cx.fp as u64 + 11776), iota(0), 168), at((cx.fp as u64 + 6400), iota(0), 168), &v0, 168);
	return ;
}

/// `merge_seal_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd981f4e8441c61d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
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
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `po_drawn`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdac0399b69f90a1(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) {
	let mut v4: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v45: bool;
	let mut v47: u32;
	v4 = k;
	ib9e25adeb2ae4e5d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1);
	v17 = eor_r(splat64(a2 as u64), mul64(cat_w(a3, R([vdupq_n_u32(0); 1])), splat64(11400714819323198485u64 as u64)));
	(v19, v20) = (v17, 63u32);
	'l1: loop {
		v21 = add64(v19, splat64(11400714819323198485u64 as u64));
		v24 = mul64(eor_r(v21, shr64(v21, (30u64 as u32) % 64)), splat64(13787848793156543929u64 as u64));
		v27 = mul64(eor_r(v24, shr64(v24, (27u64 as u32) % 64)), splat64(10723151780598845931u64 as u64));
		v29 = eor_r(v27, shr64(v27, (31u64 as u32) % 64));
		v31 = (v20.wrapping_add(1u32) as u64);
		v33 = lo::<1, 2>(bsl_w(v4, { let w0 = l64(v29); let w1 = l64(splat64(v31 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
		v34 = add_r(a1, splat(24u32 as u32));
		v35 = add_r(v34, splat(v20 as u32));
		v37 = add64(splat64(a0 as u64), cat_w(v35, R([vdupq_n_u32(0); 1])));
		v38 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v35), 1);
		v39 = add_r(v34, v33);
		v41 = add64(splat64(a0 as u64), cat_w(v39, R([vdupq_n_u32(0); 1])));
		v42 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v39), 1);
		{ let i = words1(v35); stj_u8(v4, v42, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		{ let i = words1(v39); stj_u8(v4, v38, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v45 = any(&v4);
		if v45 {
			v47 = v20.wrapping_sub(1u32);
			if v45 {
				if ((v47 >= 1u32)) {
					(v19, v20) = (v21, v47);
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

/// `consolidate_encplan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdde7c53675e95f5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i9cb0c634143f0793(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdf0f29687ac4127(cx: Cx) {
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
	i8b76429333d35863(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_rowsout_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdf51190640ab353(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v84: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v144: u64;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: u64;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v240: R<2>;
	let mut v241: u64;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: u64;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v265: R<2>;
	let mut v269: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v257: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v291: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v294: R<2>;
	let mut v295: u64;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: u64;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v308: R<2>;
	let mut v312: R<2>;
	v6 = k;
	v49 = (l64(a3)[first(&v6)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 107008);
		{ let f = [(v58 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v6, v63);
		v65 = bic_r(v6, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words1(v61)[first(&v65)] as u32);
				v71 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(16u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v65);
				v104 = cge_r(v97, v103);
				v105 = v104;
				v106 = bic_r(v65, v105);
				v107 = any(&v106);
				if v107 {
					v111 = lda_u32(add64(v94, splat64(360u64 as u64)), v106);
					v112 = cne_r(v111, splat(0u32 as u32));
					v113 = v112;
					v114 = bic_r(v106, v113);
					v116 = lda_u32(add64(v94, splat64(364u64 as u64)), v114);
					v119 = bsl_r(v106, orr_r(v112, cne_r(v116, splat(0u32 as u32))), v104);
					v122 = v119;
					break 'b7;
				} else {
					v122 = v104;
					break 'b7;
				}
			}
			v123 = v122;
			v124 = and_r(v65, v123);
			v125 = orr_r(v64, v124);
			v126 = bic_r(v65, v125);
			v127 = any(&v126);
			if v127 {
				'b12: {
					v129 = fla(cx.fp as u64 + 19968, 216);
					v130 = fla(cx.fp as u64 + 26880, 216);
					v131 = (l64(v78)[first(&v126)] as u64);
					v132 = (l64(v84)[first(&v126)] as u64);
					i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v55, v131, v132, true);
					v134 = fla(cx.fp as u64 + 110080, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 110080), iota(0), 216), &v126, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v126, 216);
					v137 = fla(cx.fp as u64 + 33792, 64);
					v138 = add64(v78, splat64(4u64 as u64));
					v139 = lda_u32(v138, v126);
					v140 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v55, v139);
					v141 = fla(cx.fp as u64 + 20180, 216);
					v142 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v143 = fla(cx.fp as u64 + 35840, 64);
					v144 = (l64(v140)[first(&v126)] as u64);
					v146 = eq64(v140, splat64(v144 as u64));
					v147 = bic_r(v126, v146);
					v148 = any(&v147);
					if v148 {
						i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v140, v142);
						v152 = fla(cx.fp as u64 + 93184, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 93184), iota(0), 64), &v126, 64);
						break 'b12;
					} else {
						i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v144, v142);
						v156 = fla(cx.fp as u64 + 93184, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 93184), iota(0), 64), &v126, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v126, 64);
					v160 = lda_u32(v138, v126);
					v161 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v55, v160);
					v162 = fla(cx.fp as u64 + 38144, 104);
					v164 = lda_u32(add64(v78, splat64(12u64 as u64)), v126);
					v165 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v55, v164);
					v166 = fla(cx.fp as u64 + 90112, 64);
					cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v126, 64);
					v168 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
					v170 = lda_u32(add64(v168, splat64(4u64 as u64)), v126);
					v171 = fla(cx.fp as u64 + 41472, 104);
					v172 = (l64(v165)[first(&v126)] as u64);
					v174 = eq64(v165, splat64(v172 as u64));
					v175 = bic_r(v126, v174);
					v176 = (l64(v129)[first(&v126)] as u64);
					v178 = eq64(v129, splat64(v176 as u64));
					v179 = bic_r(v126, v178);
					v180 = orr_r(v175, v179);
					v181 = any(&v180);
					if v181 {
						i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v165, v129, v170);
						v184 = fla(cx.fp as u64 + 116224, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 116224), iota(0), 104), &v126, 104);
						break 'b15;
					} else {
						i5eacafd75abd4e11(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v172, v176, v170);
						v188 = fla(cx.fp as u64 + 116224, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 116224), iota(0), 104), &v126, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v126, 104);
					cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v126, 64);
					v193 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
					v195 = lda_u32(add64(v193, splat64(0u64 as u64)), v126);
					v197 = clt_r(v97, v195);
					v198 = and_r(v126, v197);
					v199 = any(&v198);
					if v199 {
						ic166de5a87a86861(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v198, v129, v137, v97);
						id199707f0bc3a488(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v198, v129, v137, v97);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v205 = fla(cx.fp as u64 + 44800, 216);
					v206 = any(&v179);
					if v206 {
						i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v129);
						v209 = fla(cx.fp as u64 + 105984, 216);
						cpy(at((cx.fp as u64 + 44800), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v126, 216);
						break 'b21;
					} else {
						i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v176);
						v213 = fla(cx.fp as u64 + 105984, 216);
						cpy(at((cx.fp as u64 + 44800), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v126, 216);
						break 'b21;
					}
				}
				'b24: {
					v216 = ld_u32(((cx.fp as u64 + 44800)) as *const u8, iota(0), 216);
					v217 = fla(cx.fp as u64 + 51712, 216);
					if v206 {
						i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v129);
						v220 = fla(cx.fp as u64 + 105984, 216);
						cpy(at((cx.fp as u64 + 51712), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v126, 216);
						break 'b24;
					} else {
						i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v176);
						v224 = fla(cx.fp as u64 + 105984, 216);
						cpy(at((cx.fp as u64 + 51712), iota(0), 216), at((cx.fp as u64 + 105984), iota(0), 216), &v126, 216);
						break 'b24;
					}
				}
				'b29: {
					v228 = ld_u32(((cx.fp as u64 + 51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v229 = add_r(v216, v228);
					cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v126, 64);
					v231 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
					v233 = lda_u32(add64(v231, splat64(4u64 as u64)), v126);
					v236 = clt_r(v97, mul_r(v229, v233));
					v237 = and_r(v126, v236);
					v238 = any(&v237);
					if v238 {
						'b30: {
							v240 = fla(cx.fp as u64 + 58624, 480);
							v241 = (l64(v129)[first(&v237)] as u64);
							v243 = eq64(v129, splat64(v241 as u64));
							v244 = bic_r(v237, v243);
							v245 = (l64(v161)[first(&v237)] as u64);
							v247 = eq64(v161, splat64(v245 as u64));
							v248 = bic_r(v237, v247);
							v249 = orr_r(v244, v248);
							v250 = any(&v249);
							if v250 {
								i3958cdd7bdf367b6(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v237, v129, v161);
								v265 = fla(cx.fp as u64 + 127488, 480);
								cpy(at((cx.fp as u64 + 58624), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v237, 480);
								break 'b30;
							} else {
								i8ed9bf5e85c8fc85(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v237, v241, v245);
								v269 = fla(cx.fp as u64 + 127488, 480);
								cpy(at((cx.fp as u64 + 58624), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v237, 480);
								break 'b30;
							}
						}
						i60aa0c895e7c2954(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v237, v161, v162, v240, v97);
						break 'b29;
					} else {
						break 'b29;
					}
				}
				v253 = fla(cx.fp as u64 + 20152, 216);
				v254 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 216);
				v255 = i03152cf326a982eb(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v126, v254);
				cpy(at((cx.fp as u64 + 90112), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v126, 64);
				v257 = ld_u64(((cx.fp as u64 + 90112)) as *const u8, iota(0), 64);
				v259 = lda_u32(add64(v257, splat64(4u64 as u64)), v126);
				v262 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v259, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v274, v275) = (v126, splat(1u32 as u32));
				'l31: loop {
					'b36: {
						v276 = any(&v274);
						if v276 {
							v285 = clt_r(v275, v262);
							v286 = and_r(v274, v285);
							v287 = any(&v286);
							if v287 {
								v291 = bsl_r(v286, mul_r(v275, splat(2u32 as u32)), v275);
								(v274, v275) = (v286, v291);
								continue 'l31;
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v280 = clt_r(v97, mul_r(v255, v275));
					v281 = and_r(v126, v280);
					v282 = any(&v281);
					if v282 {
						'b41: {
							v294 = fla(cx.fp as u64 + 73984, 480);
							v295 = (l64(v129)[first(&v281)] as u64);
							v297 = eq64(v129, splat64(v295 as u64));
							v298 = bic_r(v281, v297);
							v299 = (l64(v161)[first(&v281)] as u64);
							v301 = eq64(v161, splat64(v299 as u64));
							v302 = bic_r(v281, v301);
							v303 = orr_r(v298, v302);
							v304 = any(&v303);
							if v304 {
								i3958cdd7bdf367b6(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v281, v129, v161);
								v308 = fla(cx.fp as u64 + 127488, 480);
								cpy(at((cx.fp as u64 + 73984), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v281, 480);
								break 'b41;
							} else {
								i8ed9bf5e85c8fc85(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v281, v295, v299);
								v312 = fla(cx.fp as u64 + 127488, 480);
								cpy(at((cx.fp as u64 + 73984), iota(0), 480), at((cx.fp as u64 + 127488), iota(0), 480), &v281, 480);
								break 'b41;
							}
						}
						i41fce5155a08ac49(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v281, v129, v161, v294, v97);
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
		i87dde3c654f9b3dd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `k0_pass_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdfa8566fb198842(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	v6 = k;
	v37 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 1])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words1(v161)[first(&v99)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		icd006ebc471d830c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `drop_parts_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe03b7f850ce04b7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v38: u32;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v84: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	v8 = k;
	v38 = 0u32;
	v49 = (l64(a3)[first(&v8)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v8, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 37376);
		{ let f = [(v58 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v8, v63);
		v65 = bic_r(v8, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words1(v61)[first(&v65)] as u32);
				v71 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(16u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v65);
				v104 = cge_r(v97, v103);
				v105 = v104;
				v106 = bic_r(v65, v105);
				v107 = any(&v106);
				if v107 {
					v111 = lda_u32(add64(v94, splat64(360u64 as u64)), v106);
					v112 = cne_r(v111, splat(0u32 as u32));
					v113 = v112;
					v114 = bic_r(v106, v113);
					v116 = lda_u32(add64(v94, splat64(364u64 as u64)), v114);
					v119 = bsl_r(v106, orr_r(v112, cne_r(v116, splat(0u32 as u32))), v104);
					v122 = v119;
					break 'b7;
				} else {
					v122 = v104;
					break 'b7;
				}
			}
			v123 = v122;
			v124 = and_r(v65, v123);
			v125 = orr_r(v64, v124);
			v126 = bic_r(v65, v125);
			v127 = any(&v126);
			if v127 {
				'b12: {
					v130 = lda_u32(add64(v84, splat64(20u64 as u64)), v126);
					v134 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v135 = and_r(v126, v134);
					v136 = bic_r(v126, v134);
					v137 = any(&v135);
					if v137 {
						v141 = lda_u32(add64(v78, splat64(8u64 as u64)), v135);
						v142 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v55, v141);
						v144 = lda_u32(add64(v142, splat64(320u64 as u64)), v135);
						v145 = add_r(splat(320u32 as u32), v144);
						v147 = lda_u32(add64(v142, splat64(616u64 as u64)), v135);
						v149 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v145, v147).0[r], vdupq_n_s32(-2))));
						v152 = v149;
						break 'b12;
					} else {
						v152 = splat(v38 as u32);
						break 'b12;
					}
				}
				v155 = clt_r(v97, bsl_r(v136, splat(0u32 as u32), v152));
				v156 = and_r(v126, v155);
				v157 = any(&v156);
				if v157 {
					v159 = add64(v78, splat64(8u64 as u64));
					v160 = lda_u32(v159, v156);
					v161 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v160);
					v162 = lda_u32(v159, v156);
					v163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v162);
					v165 = lda_u32(add64(v163, splat64(616u64 as u64)), v156);
					sta_u32(add64(v161, cat_w(add_r(v165, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 1]))), v156, splat(0u32 as u32));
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
		i821a7f1f28c5c4d0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_port`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe14e65ffb0b2d41(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b3: {
		v1 = k;
		v15 = if833a8fff13ccf5f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v17 as u32), a3), splat(2u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v21), 1);
		v26 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = ia2a3600b5cd87b57(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v28, a0, a1, a2, a3, a4);
			v33 = bsl_r(v28, ceq_r(v31, splat(4294967295u32 as u32)), v26);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v26;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = bic_r(v1, v37);
	return orr_r(v15, bsl_r(v38, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

/// `wave_gate_lowest`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe27b6ed138be998(cx: Cx) {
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
	i492d019e9bcc7ae2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe4238ec4c652d09(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	'b5: {
		v1 = k;
		v8 = 0i64;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a1)[first(&v1)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = a3;
				v21 = and_r(v1, v20);
				v22 = lda_u32(a1, v21);
				v25 = and_r(a3, ceq_r(v22, splat(0u32 as u32)));
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v35 = lda_u32(add64(a1, splat64(16u64 as u64)), v26);
					v37 = id7f47c8afd6f3234(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v26, a0, add_r(v35, a2), splat(0u32 as u32));
					v40 = v37;
					break 'b6;
				} else {
					v40 = splat64(v8 as u64);
					break 'b6;
				}
			}
			v41 = bsl_w(v27, splat64((0i64 as i64) as u64), v40);
			v32 = v41;
			break 'b5;
		} else {
			v30 = i8b005085cf8ee864(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, v13, a2, a3);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `plan_lines_fold_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe57a17e71fc08e4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v8: R<1>;
	let mut v39: u32;
	let mut v45: bool;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v146: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: u64;
	let mut v177: u32;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<1>;
	v8 = k;
	v39 = 0u32;
	v45 = false;
	v46 = (l64(a3)[first(&v8)] as u64);
	v48 = eq64(a3, splat64(v46 as u64));
	v49 = bic_r(v8, v48);
	v50 = any(&v49);
	if v50 {
		v52 = (cx.fp as u64 + 7680);
		v53 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v55 = (cx.fp as u64 + 37376);
		{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v53 as u64) as *mut u8, 176); }
		{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v52 as u64) as *mut u8, 176); }
		v59 = cne_r(a27, splat(0u32 as u32));
		v60 = and_r(v8, v59);
		v61 = bic_r(v8, v60);
		v62 = any(&v61);
		if v62 {
			'b9: {
				v66 = lda_u32(a3, v61);
				v68 = ceq_r(v66, splat(0u32 as u32));
				v69 = and_r(v61, v68);
				v70 = any(&v69);
				if v70 {
					v73 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v69, 176);
					v75 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v69, v73);
					v77 = ne64(v75, splat64(0u64 as u64));
					v78 = and_r(v69, v77);
					v79 = any(&v78);
					if v79 {
						sta_u32(add64(v75, splat64(0u64 as u64)), v78, splat(0u32 as u32));
						sta_u32(add64(v75, splat64(4u64 as u64)), v78, splat(0u32 as u32));
						sta_u32(add64(v75, splat64(8u64 as u64)), v78, splat(0u32 as u32));
						(v90, v91, v92, v93) = (v61, splat(0u32 as u32), splat(if v45 { u32::MAX } else { 0 }), splat(v39 as u32));
						break 'b9;
					} else {
						(v90, v91, v92, v93) = (v61, splat(0u32 as u32), splat(if v45 { u32::MAX } else { 0 }), splat(v39 as u32));
						break 'b9;
					}
				} else {
					(v90, v91, v92, v93) = (v61, splat(0u32 as u32), splat(if v45 { u32::MAX } else { 0 }), splat(v39 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v94 = any(&v90);
					if v94 {
						v99 = lda_u32(add64(a3, splat64(8u64 as u64)), v90);
						v101 = clt_r(v91, v99);
						v102 = and_r(v90, v101);
						v103 = any(&v102);
						if v103 {
							'b17: {
								v109 = mul_r(v91, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v111 = mul64(cat_w(v109, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v112 = add64(splat64(a4 as u64), v111);
								v113 = add64(splat64(a5 as u64), v111);
								v114 = lda_u32(a3, v102);
								v119 = lda_u32(add64(v112, mul64(cat_w(add_r(splat(32u32 as u32), v114), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v102);
								v120 = cne_r(v119, splat(0u32 as u32));
								v121 = v120;
								v122 = and_r(v102, v121);
								v123 = any(&v122);
								if v123 {
									v127 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v122, v109), 4);
									v128 = cne_r(v127, splat(0u32 as u32));
									v129 = v128;
									v130 = bic_r(v122, v129);
									v132 = ld_u32(base_on(&v130, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v130, v109), 4);
									v135 = bsl_r(v122, orr_r(v128, cne_r(v132, splat(0u32 as u32))), v92);
									v137 = bsl_r(v122, ceq_r(v135, R([vdupq_n_u32(0); 1])), v120);
									(v140, v141) = (v137, v135);
									break 'b17;
								} else {
									(v140, v141) = (v120, v92);
									break 'b17;
								}
							}
							'b20: {
								v142 = v140;
								v143 = and_r(v102, v142);
								v144 = any(&v143);
								if v144 {
									v146 = lda_u32(a3, v143);
									v150 = add64(v112, mul64(cat_w(add_r(splat(160u32 as u32), v146), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v151 = lda_u32(v150, v143);
									sta_u32(v150, v143, add_r(v151, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v156 = bic_r(v102, v142);
								if v144 {
									v159 = lda_u32(add64(a3, splat64(12u64 as u64)), v143);
									v160 = mul_r(v91, v159);
									v163 = add64(splat64(a1 as u64), mul64(cat_w(v160, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v143, 176);
									v167 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(44u64)) as *const u8, ix_on(v143, v160), 4);
									v168 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v143, v164, v167);
									v170 = lda_u32(add64(v168, splat64(452u64 as u64)), v143);
									v171 = bsl_r(v143, v170, v93);
									v174 = v171;
									break 'b23;
								} else {
									v174 = v93;
									break 'b23;
								}
							}
							v175 = bsl_r(v156, splat(0u32 as u32), v174);
							v176 = (l64(v112)[first(&v102)] as u64);
							v177 = (words1(v175)[first(&v102)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v102, v176, a3, v177);
							v179 = bic_r(v102, v60);
							v180 = any(&v179);
							if v180 {
								v183 = bsl_r(v179, add_r(v91, splat(1u32 as u32)), v91);
								(v90, v91, v92, v93) = (v179, v183, v141, v175);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i1ba5bf6afec0bc1b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, a1, a2, v46, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `part_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe6f33311c6df925(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 2304, 24);
	v8 = lda_u64(a0, v0);
	v9 = add64(a0, splat64(56u64 as u64));
	v10 = lda_u32(v9, v0);
	v15 = lda_u32(add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 2308, 24);
	v18 = lda_u64(a0, v0);
	v19 = lda_u32(v9, v0);
	v25 = lda_u32(add64(v18, cat_w(add_r(v19, mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64 + 2308)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 2312, 24);
	v28 = lda_u64(a0, v0);
	v29 = add64(a0, splat64(48u64 as u64));
	v30 = lda_u32(v29, v0);
	v31 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v36 = lda_u32(add64(v28, cat_w(add_r(v30, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v36, |j| (((cx.fp as u64 + 2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 2316, 24);
	v39 = lda_u64(a0, v0);
	v40 = lda_u32(v29, v0);
	v41 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v46 = lda_u32(add64(v39, cat_w(add_r(v40, mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 1]))), v0);
	v47 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v46, v47), |j| (((cx.fp as u64 + 2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v50 = fla(cx.fp as u64 + 2320, 24);
	v51 = ld_u32(((cx.fp as u64 + 2308)) as *const u8, iota(0), 24);
	v52 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v53 = sub_r(v51, v52);
	v54 = ld_u32(((cx.fp as u64 + 2316)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v53, v54), |j| (((cx.fp as u64 + 2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v57 = fla(cx.fp as u64 + 2324, 24);
	v58 = ld_u32(((cx.fp as u64 + 2304)) as *const u8, iota(0), 24);
	v59 = ld_u32(((cx.fp as u64 + 2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v58, v59), |j| (((cx.fp as u64 + 2324)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v62 = fla(cx.fp as u64 + 3072, 24);
	cpy(at((cx.fp as u64 + 3072), iota(0), 24), at((cx.fp as u64 + 2304), iota(0), 24), &v0, 24);
	return ;
}

/// `intern_hash_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe8a18578f4364f7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: u64;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	v7 = k;
	v48 = (l64(a3)[first(&v7)] as u64);
	v50 = eq64(a3, splat64(v48 as u64));
	v51 = bic_r(v7, v50);
	v52 = any(&v51);
	if v52 {
		v54 = (cx.fp as u64 + 7936);
		v55 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v57 = (cx.fp as u64 + 53760);
		{ let f = [(v57 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v55 as u64) as *mut u8, 176); }
		{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
		v60 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a5, a3, a27);
		v62 = ceq_r(v60, splat(4294967295u32 as u32));
		v63 = and_r(v7, v62);
		v64 = bic_r(v7, v63);
		v65 = any(&v64);
		if v65 {
			'b7: {
				v69 = (words1(v60)[first(&v64)] as u32);
				v70 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v64, a5, a3, v69);
				v72 = lda_u32(add64(a3, splat64(12u64 as u64)), v64);
				v77 = bsl_w(v64, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v60, v72), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v79 = lda_u32(add64(a3, splat64(16u64 as u64)), v64);
				v83 = bsl_w(v64, add64(splat64(a2 as u64), cat_w(mul_r(v60, v79), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v89 = mul64(cat_w(mul_r(v60, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v91 = bsl_w(v64, add64(splat64(a4 as u64), v89), splat64(a4 as u64));
				v93 = bsl_w(v64, add64(splat64(a5 as u64), v89), splat64(a5 as u64));
				v96 = add_r(mul_r(sub_r(splat(a27 as u32), v70), splat(16u32 as u32)), a28);
				v97 = lda_u32(a3, v64);
				v102 = lda_u32(add64(v91, mul64(cat_w(add_r(splat(0u32 as u32), v97), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v64);
				v103 = cge_r(v96, v102);
				v104 = v103;
				v105 = bic_r(v64, v104);
				v106 = any(&v105);
				if v106 {
					v110 = lda_u32(add64(v93, splat64(360u64 as u64)), v105);
					v111 = cne_r(v110, splat(0u32 as u32));
					v112 = v111;
					v113 = bic_r(v105, v112);
					v115 = lda_u32(add64(v93, splat64(364u64 as u64)), v113);
					v118 = bsl_r(v105, orr_r(v111, cne_r(v115, splat(0u32 as u32))), v103);
					v121 = v118;
					break 'b7;
				} else {
					v121 = v103;
					break 'b7;
				}
			}
			v122 = v121;
			v123 = and_r(v64, v122);
			v124 = orr_r(v63, v123);
			v125 = bic_r(v64, v124);
			v126 = any(&v125);
			if v126 {
				'b12: {
					v128 = fla(cx.fp as u64 + 19968, 168);
					v129 = fla(cx.fp as u64 + 25344, 168);
					v130 = (l64(v77)[first(&v125)] as u64);
					v131 = (l64(v83)[first(&v125)] as u64);
					ifef2ae929929d6a0(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v125, v54, v130, v131);
					v133 = fla(cx.fp as u64 + 49664, 168);
					cpy(at((cx.fp as u64 + 25344), iota(0), 168), at((cx.fp as u64 + 49664), iota(0), 168), &v125, 168);
					cpy(at((cx.fp as u64 + 19968), iota(0), 168), at((cx.fp as u64 + 25344), iota(0), 168), &v125, 168);
					v136 = fla(cx.fp as u64 + 30720, 16);
					v138 = lda_u32(add64(v77, splat64(8u64 as u64)), v125);
					v139 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v125, v54, v138);
					v140 = fla(cx.fp as u64 + 37120, 16);
					zro(at((cx.fp as u64 + 37120), iota(0), 16), &v125, 16);
					{ let i = words1(iota(0)); stj_u64(v125, v139, |j| (((cx.fp as u64 + 37120)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v143 = fla(cx.fp as u64 + 37128, 16);
					v145 = lda_u32(add64(v139, splat64(40u64 as u64)), v125);
					{ let i = words1(iota(0)); stj_u32(v125, v145, |j| (((cx.fp as u64 + 37128)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v147 = fla(cx.fp as u64 + 37888, 16);
					cpy(at((cx.fp as u64 + 37888), iota(0), 16), at((cx.fp as u64 + 37120), iota(0), 16), &v125, 16);
					v149 = fla(cx.fp as u64 + 31232, 16);
					cpy(at((cx.fp as u64 + 31232), iota(0), 16), at((cx.fp as u64 + 37888), iota(0), 16), &v125, 16);
					cpy(at((cx.fp as u64 + 30720), iota(0), 16), at((cx.fp as u64 + 31232), iota(0), 16), &v125, 16);
					v152 = fla(cx.fp as u64 + 31744, 56);
					v153 = fla(cx.fp as u64 + 33536, 56);
					v154 = (l64(v128)[first(&v125)] as u64);
					v156 = eq64(v128, splat64(v154 as u64));
					v157 = bic_r(v125, v156);
					v158 = any(&v157);
					if v158 {
						i7b94f94818702cb9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v125, v128, v96);
						v162 = fla(cx.fp as u64 + 40448, 56);
						cpy(at((cx.fp as u64 + 33536), iota(0), 56), at((cx.fp as u64 + 40448), iota(0), 56), &v125, 56);
						break 'b12;
					} else {
						idf6c9c3da145bd6a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v125, v154, v96);
						v166 = fla(cx.fp as u64 + 40448, 56);
						cpy(at((cx.fp as u64 + 33536), iota(0), 56), at((cx.fp as u64 + 40448), iota(0), 56), &v125, 56);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 31744), iota(0), 56), at((cx.fp as u64 + 33536), iota(0), 56), &v125, 56);
					v170 = fla(cx.fp as u64 + 31792, 56);
					v171 = cne_r(ld_u8(((cx.fp as u64 + 31792)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v172 = v171;
					v173 = and_r(v125, v172);
					v174 = any(&v173);
					if v174 {
						v176 = i6d3f32bac17ba758(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, v152);
						v177 = i6649d81bc3cefb36(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, v136, v152, v176);
						v178 = bsl_r(v173, v177, splat(0u32 as u32));
						v180 = ceq_r(v178, splat(4294967295u32 as u32));
						v181 = and_r(v173, v180);
						v182 = fla(cx.fp as u64 + 31793, 56);
						v183 = cne_r(ld_u8(((cx.fp as u64 + 31793)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
						v184 = v183;
						v185 = bic_r(v181, v184);
						v187 = bsl_r(v181, bsl_r(v185, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v178);
						v190 = v187;
						break 'b15;
					} else {
						v190 = splat(0u32 as u32);
						break 'b15;
					}
				}
				'b18: {
					v191 = fla(cx.fp as u64 + 31794, 56);
					v192 = cne_r(ld_u8(((cx.fp as u64 + 31794)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v193 = v192;
					v194 = and_r(v125, v193);
					v195 = any(&v194);
					if v195 {
						v197 = add64(v152, splat64(24u64 as u64));
						v198 = i6d3f32bac17ba758(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v194, v197);
						v199 = i6649d81bc3cefb36(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v194, v136, v197, v198);
						v200 = bsl_r(v194, v199, splat(0u32 as u32));
						v202 = ceq_r(v200, splat(4294967295u32 as u32));
						v203 = and_r(v194, v202);
						v204 = bsl_r(v203, splat(4294967295u32 as u32), v200);
						v207 = v204;
						break 'b18;
					} else {
						v207 = splat(0u32 as u32);
						break 'b18;
					}
				}
				v209 = lda_u32(add64(v77, splat64(12u64 as u64)), v125);
				v210 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v125, v54, v209);
				v212 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v96));
				v213 = cat_w(v212, R([vdupq_n_u32(0); 1]));
				sta_u32(add64(v210, cat_w(v212, R([vdupq_n_u32(0); 1]))), v125, v190);
				sta_u32(add64(v210, add64(v213, splat64(4u64 as u64))), v125, v207);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i9c58220e4cba4e2d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v48, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

