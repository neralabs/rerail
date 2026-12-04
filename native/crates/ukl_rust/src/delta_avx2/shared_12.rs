//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `enc_sample`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f491db3fa7389d6(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: u32, a4: u32) {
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
		v28 = add64(a0, splat64(240u64 as u64));
		v29 = lda_u64(v28, v2);
		v30 = fla(cx.fp as u64 + 12544, 88);
		v31 = (cx.fp as u64 + 15360);
		v32 = (l64(v29)[first(&v2)] as u64);
		if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v32, a4);
		v34 = (cx.fp as u64 + 29696);
		{ let f = [(v34 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v31 as u64) as *mut u8, 88); }
		cpy(at((cx.fp as u64 + 12544), iota(0), 88), [(v31 as u64); 8], &v2, 88);
		{ let i = words1(iota(0)); stj_u64(v2, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 12544)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v38 = fla(cx.fp as u64 + 12552, 88);
		v39 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words1(iota(0)); stj_u64(v2, splat64(v39 as u64), |j| (((cx.fp as u64 + 12552)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v41 = fla(cx.fp as u64 + 12560, 88);
		v42 = ld_u64(((cx.fp as u64 + 12552)) as *const u8, iota(0), 88);
		{ let i = words1(iota(0)); stj_u64(v2, v42, |j| (((cx.fp as u64 + 12560)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v44 = add64(v30, splat64(40u64 as u64));
		v45 = (cx.fp as u64 + 26112);
		(((v45 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v48 = (cx.fp as u64 + 26120);
		(((v48 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v50 = (cx.fp as u64 + 26624);
		{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v50 as u64) as *mut u8, 16); }
		v52 = (cx.fp as u64 + 18176);
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v52 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12544).wrapping_add(40u64), iota(0), 88), [(v52 as u64); 8], &v2, 16);
		v55 = add64(v30, splat64(56u64 as u64));
		(((v45 as u64)) as *mut u64).write_unaligned(0u64);
		(((v48 as u64)) as *mut i64).write_unaligned(v39);
		{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v50 as u64) as *mut u8, 16); }
		v59 = (cx.fp as u64 + 18688);
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v59 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12544).wrapping_add(56u64), iota(0), 88), [(v59 as u64); 8], &v2, 16);
		v62 = fla(cx.fp as u64 + 12616, 88);
		{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64 + 12616)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v64 = fla(cx.fp as u64 + 12624, 88);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 12624)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v66 = fla(cx.fp as u64 + 12628, 88);
		v67 = iabbf93630aa422a3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a3);
		{ let i = words1(iota(0)); stj_u32(v2, v67, |j| (((cx.fp as u64 + 12628)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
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
									v129 = fla(cx.fp as u64 + 20736, 16);
									v133 = lda_u64(add64(v29, cat_w(add_r(v98, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
									{ let i = words1(iota(0)); stj_u64(v2, v133, |j| (((cx.fp as u64 + 20736)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v135 = fla(cx.fp as u64 + 20744, 16);
									v139 = lda_u64(add64(v29, cat_w(add_r(v98, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
									{ let i = words1(iota(0)); stj_u64(v2, v139, |j| (((cx.fp as u64 + 20744)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v141 = fla(cx.fp as u64 + 21248, 16);
									v145 = lda_u64(add64(v29, cat_w(add_r(v98, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
									{ let i = words1(iota(0)); stj_u64(v2, v145, |j| (((cx.fp as u64 + 21248)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v147 = fla(cx.fp as u64 + 21256, 16);
									v151 = lda_u64(add64(v29, cat_w(add_r(v98, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
									{ let i = words1(iota(0)); stj_u64(v2, v151, |j| (((cx.fp as u64 + 21256)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v153 = ld_u64(((cx.fp as u64 + 12544)) as *const u8, iota(0), 88);
									v155 = lt64s(v124, v153);
									v156 = and_r(v2, v155);
									v157 = bic_r(v2, v155);
									v158 = bsl_w(v156, v124, v84);
									v159 = ld_u64(((cx.fp as u64 + 12544)) as *const u8, iota(0), 88);
									v160 = bsl_w(v157, v159, v158);
									{ let i = words1(iota(0)); stj_u64(v2, v160, |j| (((cx.fp as u64 + 12544)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v162 = ld_u64(((cx.fp as u64 + 12552)) as *const u8, iota(0), 88);
									v164 = lt64s(v162, v128);
									v165 = and_r(v2, v164);
									v166 = bic_r(v2, v164);
									v167 = bsl_w(v165, v128, v85);
									v168 = ld_u64(((cx.fp as u64 + 12552)) as *const u8, iota(0), 88);
									v169 = bsl_w(v166, v168, v167);
									{ let i = words1(iota(0)); stj_u64(v2, v169, |j| (((cx.fp as u64 + 12552)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v171 = ld_u64(((cx.fp as u64 + 12560)) as *const u8, iota(0), 88);
									v173 = lt64s(v171, v124);
									v174 = and_r(v2, v173);
									v175 = bic_r(v2, v173);
									v176 = bsl_w(v174, v124, v86);
									v177 = ld_u64(((cx.fp as u64 + 12560)) as *const u8, iota(0), 88);
									v178 = bsl_w(v175, v177, v176);
									{ let i = words1(iota(0)); stj_u64(v2, v178, |j| (((cx.fp as u64 + 12560)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v180 = fla(cx.fp as u64 + 21760, 16);
									v181 = (l64(v44)[first(&v2)] as u64);
									v183 = eq64(v44, splat64(v181 as u64));
									v184 = bic_r(v2, v183);
									v185 = (l64(v129)[first(&v2)] as u64);
									v187 = eq64(v129, splat64(v185 as u64));
									v188 = bic_r(v2, v187);
									v189 = orr_r(v184, v188);
									v190 = any(&v189);
									if v190 {
										i11f0a35fbba01111(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v44, v129);
										v193 = fla(cx.fp as u64 + 27648, 16);
										cpyb((cx.fp as u64 + 21760), (cx.fp as u64 + 27648), &v2, 16);
										break 'b25;
									} else {
										i5a4d1206dad91b8f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v181, v185);
										v197 = (cx.fp as u64 + 27648);
										cpy(at((cx.fp as u64 + 21760), iota(0), 16), [(v197 as u64); 8], &v2, 16);
										break 'b25;
									}
								}
								'b28: {
									cpy(at((cx.fp as u64 + 12544).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 21760), iota(0), 16), &v2, 16);
									v201 = fla(cx.fp as u64 + 22272, 16);
									v202 = (l64(v55)[first(&v2)] as u64);
									v204 = eq64(v55, splat64(v202 as u64));
									v205 = bic_r(v2, v204);
									v206 = (l64(v141)[first(&v2)] as u64);
									v208 = eq64(v141, splat64(v206 as u64));
									v209 = bic_r(v2, v208);
									v210 = orr_r(v205, v209);
									v211 = any(&v210);
									if v211 {
										ia787b3a12c616551(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v55, v141);
										v214 = fla(cx.fp as u64 + 27648, 16);
										cpyb((cx.fp as u64 + 22272), (cx.fp as u64 + 27648), &v2, 16);
										break 'b28;
									} else {
										i9acdb452637fa50b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v202, v206);
										v218 = (cx.fp as u64 + 27648);
										cpy(at((cx.fp as u64 + 22272), iota(0), 16), [(v218 as u64); 8], &v2, 16);
										break 'b28;
									}
								}
								cpy(at((cx.fp as u64 + 12544).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 22272), iota(0), 16), &v2, 16);
								v225 = lda_u32(add64(v29, cat_w(add_r(v98, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
								v226 = and_r(v225, splat(65535u32 as u32));
								v227 = ld_u32(((cx.fp as u64 + 12624)) as *const u8, iota(0), 88);
								{ let i = words1(iota(0)); stj_u32(v2, add_r(v227, v226), |j| (((cx.fp as u64 + 12624)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								v230 = (v121 as u64);
								v231 = v128;
								v233 = sub64(v231, v124);
								v234 = { let w0 = l64(v233); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
								v238 = mul64(splat64(v230 as u64), cat_w(sub_r(splat(64u32 as u32), (lo::<1, 2>(v234))), R([vdupq_n_u32(0); 1])));
								v239 = ld_u64(((cx.fp as u64 + 12616)) as *const u8, iota(0), 88);
								{ let i = words1(iota(0)); stj_u64(v2, add64(v239, v238), |j| (((cx.fp as u64 + 12616)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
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
	cpyb((cx.fp as u64 + 23040), (cx.fp as u64 + 12544), &v2, 88);
	return ;
}

/// `wave_gate_lowest_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f4e83a89d8506cd(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: u32;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	'b5: {
		v4 = k;
		v16 = 0u32;
		v17 = (l64(a0)[first(&v4)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = (l64(a3)[first(&v4)] as u64);
		v23 = eq64(a3, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v30 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, splat(v29 as u32));
				v32 = lda_u32(add64(v30, splat64(352u64 as u64)), v4);
				v33 = cne_r(v32, splat(0u32 as u32));
				v34 = v33;
				v35 = and_r(v4, v34);
				v37 = lda_u32(add64(v30, splat64(356u64 as u64)), v35);
				v39 = and_r(v33, ceq_r(v37, splat(0u32 as u32)));
				v40 = v39;
				v41 = and_r(v4, v40);
				v43 = lda_u32(add64(v30, splat64(364u64 as u64)), v41);
				v45 = and_r(v39, ceq_r(v43, splat(1u32 as u32)));
				v47 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v48 = (v47 == 4u32);
				if v48 {
					v56 = v45;
					break 'b6;
				} else {
					v56 = splat(if v48 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			'b9: {
				v57 = v56;
				v58 = and_r(v4, v57);
				v59 = bic_r(v4, v57);
				v60 = any(&v58);
				if v60 {
					v63 = lda_u32(add64(v30, splat64(320u64 as u64)), v58);
					v66 = v63;
					break 'b9;
				} else {
					v66 = splat(v16 as u32);
					break 'b9;
				}
			}
			v67 = bsl_r(v59, splat(0u32 as u32), v66);
			v52 = v67;
			break 'b5;
		} else {
			v50 = ie8b9d84f1a98ec2d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, a1, a2, v21, a4, a5);
			v52 = splat(v50 as u32);
			break 'b5;
		}
	}
	return v52;
}

/// `consolidate_pscan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f5e2ece60ecd50f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i145a0376a67f1600(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i63d129a849cc4073(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `enc_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f712a4cbc808924(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v36: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v77: R<1>;
	'b5: {
		v2 = k;
		v7 = 0u32;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			v19 = ceq_r(a2, splat(0u32 as u32));
			v20 = and_r(v2, v19);
			v21 = bic_r(v2, v20);
			v22 = any(&v21);
			if v22 {
				(v30, v31, v32, v33) = (v21, splat(0u32 as u32), splat(v7 as u32), splat(if false { u32::MAX } else { 0 }));
				'l6: loop {
					'b11: {
						v34 = any(&v30);
						if v34 {
							v51 = clt_r(a1, splat(8u32 as u32));
							v52 = and_r(v30, v51);
							v53 = bic_r(v30, v51);
							v55 = bsl_r(v53, splat(8u32 as u32), bsl_r(v52, a1, v32));
							v57 = clt_r(v31, v55);
							v58 = and_r(v30, v57);
							v59 = any(&v58);
							if v59 {
								v62 = v33;
								v63 = bic_r(v58, v62);
								v67 = lda_u8(add64(a0, cat_w(add_r(splat(48u32 as u32), v31), R([vdupq_n_u32(0); 1]))), v63);
								v71 = bsl_r(v58, orr_r(v33, ceq_r(v67, a2)), v33);
								v72 = bic_r(v58, v20);
								v73 = any(&v72);
								if v73 {
									v77 = bsl_r(v72, add_r(v31, splat(1u32 as u32)), v31);
									(v30, v31, v32, v33) = (v72, v77, v55, v71);
									continue 'l6;
								} else {
									v36 = v71;
									break 'b11;
								}
							} else {
								v36 = v33;
								break 'b11;
							}
						} else {
							v36 = v33;
							break 'b11;
						}
					}
					v38 = ceq_r(v36, R([vdupq_n_u32(0); 1]));
					v39 = bic_r(v21, v38);
					v41 = lda_u8(add64(a0, splat64(48u64 as u64)), v39);
					v44 = ceq_r(v41, splat(0u32 as u32));
					v45 = bic_r(v39, v44);
					v48 = bsl_r(v21, bsl_r(v39, bsl_r(v45, splat(0u32 as u32), splat(1u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
					v26 = v48;
					break 'b5;
				}
			} else {
				v26 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v24 = i9d27841891eda2b6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `text_unicode`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f75e03b2b16dc33(cx: Cx, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v1: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v29: u8;
	let mut v34: u32;
	let mut v35: bool;
	let mut v24: u32;
	let mut v53: u8;
	let mut v55: bool;
	let mut v58: bool;
	let mut v84: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v46: bool;
	let mut v62: u32;
	let mut v79: u32;
	let mut v92: u32;
	let mut v115: bool;
	let mut v65: bool;
	let mut v98: u8;
	let mut v137: bool;
	let mut v135: bool;
	let mut v70: u8;
	let mut v72: bool;
	let mut v75: bool;
	let mut v105: u8;
	let mut v139: bool;
	let mut v110: u32;
	let mut v111: u32;
	let mut v120: u32;
	let mut v118: u32;
	let mut v129: u32;
	let mut v131: u32;
	'b11: {
		'b12: {
			'b5: {
				v1 = k;
				v19 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v20 = (((a0 as u64)) as *const u64).read_unaligned();
				v21 = (((a1 as u64)) as *const u32).read_unaligned();
				if ((v21 < v19)) {
					v29 = (((v20.wrapping_add(((v21 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v29 as i32)) == (123i64 as i32))) {
						'b10: {
							v34 = v21.wrapping_add(1u32);
							v35 = (v34 < v19);
							if v35 {
								v53 = (((v20.wrapping_add(((v34 as u64))) as u64)) as *const u8).read_unaligned();
								v55 = (((v53 as i32)) != (125i64 as i32));
								v58 = v55;
								break 'b10;
							} else {
								v58 = v35;
								break 'b10;
							}
						}
						'b18: {
							if v58 {
								v45 = v34;
								'l17: loop {
									v46 = any(&v1);
									if v46 {
										v62 = v45.wrapping_add(1u32);
										if v46 {
											'b41: {
												v65 = (v62 < v19);
												if v65 {
													v70 = (((v20.wrapping_add(((v62 as u64))) as u64)) as *const u8).read_unaligned();
													v72 = (((v70 as i32)) != (125i64 as i32));
													v75 = v72;
													break 'b41;
												} else {
													v75 = v65;
													break 'b41;
												}
											}
											if v75 {
												v45 = v62;
												continue 'l17;
											} else {
												v48 = v62;
												break 'b18;
											}
										} else {
											v48 = v62;
											break 'b18;
										}
									} else {
										v48 = v45;
										break 'b18;
									}
								}
							} else {
								v48 = v34;
								break 'b18;
							}
						}
						if ((v48 < v19)) {
							v79 = v48.wrapping_add(1u32);
							(v38, v39, v40) = (v34, v48, v79);
							break 'b12;
						} else {
							(v38, v39, v40) = (v34, v48, v48);
							break 'b12;
						}
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			}
			v24 = i83d29c0f9b7c21cc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v21, v19, 4u32);
			if ((v24 == 4294967295u32)) {
				v84 = 4294967295u32;
				break 'b11;
			} else {
				(v38, v39, v40) = (v21, v24, v24);
				break 'b12;
			}
		}
		v41 = i8a39ffb34f6c9563(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v38, v39);
		(((a1 as u64)) as *mut u32).write_unaligned(v40);
		if ((v41 == 4294967295u32)) {
			v84 = 4294967295u32;
			break 'b11;
		} else {
			'b27: {
				if ((v41 >= 55296u32)) {
					if ((v41 < 56320u32)) {
						v92 = v40.wrapping_add(1u32);
						if ((v92 < v19)) {
							v98 = (((v20.wrapping_add(((v40 as u64))) as u64)) as *const u8).read_unaligned();
							if ((((v98 as i32)) == (92i64 as i32))) {
								v105 = (((v20.wrapping_add(((v92 as u64))) as u64)) as *const u8).read_unaligned();
								if ((((v105 as i32)) == (117i64 as i32))) {
									'b50: {
										v110 = v40.wrapping_add(2u32);
										v111 = i83d29c0f9b7c21cc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v110, v19, 4u32);
										if ((v111 == 4294967295u32)) {
											v120 = 4294967295u32;
											break 'b50;
										} else {
											v118 = i8a39ffb34f6c9563(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v110, v111);
											v120 = v118;
											break 'b50;
										}
									}
									if ((v120 >= 56320u32)) {
										if ((v120 < 57344u32)) {
											(((a1 as u64)) as *mut u32).write_unaligned(v111);
											v129 = 65536u32.wrapping_add(v41.wrapping_sub(55296u32).wrapping_shl(10u32 as u32));
											v131 = v129.wrapping_add(v120.wrapping_sub(56320u32));
											v84 = v131;
											break 'b11;
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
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
			'b38: {
				v115 = (v41 < 55296u32);
				if v115 {
					v137 = v115;
					break 'b38;
				} else {
					v135 = (v41 >= 57344u32);
					if v135 {
						v139 = (v41 <= 1114111u32);
						v137 = v139;
						break 'b38;
					} else {
						v137 = v135;
						break 'b38;
					}
				}
			}
			if v137 {
				v84 = v41;
				break 'b11;
			} else {
				v84 = 4294967295u32;
				break 'b11;
			}
		}
	}
	return v84;
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f7d0f7d4bfb19d2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: R<1>;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v143: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v196: R<2>;
	let mut v200: u64;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v210: R<1>;
	let mut v226: u32;
	let mut v227: u32;
	let mut v228: bool;
	let mut v211: u32;
	let mut v212: u64;
	let mut v214: u32;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v244: R<1>;
	let mut v263: u32;
	let mut v264: u64;
	let mut v266: u32;
	let mut v267: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: u64;
	let mut v271: u32;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v281: R<1>;
	let mut v291: bool;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v305: R<1>;
	let mut v307: u32;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v848: u32;
	let mut v849: R<1>;
	let mut v850: R<2>;
	let mut v852: R<2>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v329: R<1>;
	let mut v330: R<2>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v361: bool;
	let mut v859: bool;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v350: R<1>;
	let mut v369: u32;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v363: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v861: R<1>;
	let mut v1014: bool;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v879: bool;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: bool;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: bool;
	let mut v1016: R<1>;
	let mut v397: u32;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v408: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v882: R<1>;
	let mut v884: R<1>;
	let mut v887: R<1>;
	let mut v910: u32;
	let mut v911: u64;
	let mut v912: u32;
	let mut v913: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v919: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<2>;
	let mut v922: R<1>;
	let mut v923: R<2>;
	let mut v1024: u32;
	let mut v1025: u32;
	let mut v1026: bool;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v438: bool;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: bool;
	let mut v929: bool;
	let mut v1034: R<1>;
	let mut v1030: R<1>;
	let mut v1032: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v892: u32;
	let mut v893: u32;
	let mut v895: R<1>;
	let mut v898: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: bool;
	let mut v999: u32;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: bool;
	let mut v1071: u32;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<2>;
	let mut v1077: R<2>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v440: R<1>;
	let mut v442: R<1>;
	let mut v444: R<1>;
	let mut v446: u32;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v899: R<1>;
	let mut v900: bool;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: bool;
	let mut v1042: u32;
	let mut v1043: R<1>;
	let mut v1048: R<1>;
	let mut v1050: R<2>;
	let mut v1054: R<1>;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v431: R<1>;
	let mut v468: bool;
	let mut v903: R<1>;
	let mut v944: R<1>;
	let mut v946: R<1>;
	let mut v949: R<1>;
	let mut v1060: R<1>;
	let mut v1061: bool;
	let mut v1084: bool;
	let mut v1213: u64;
	let mut v1214: u64;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v952: bool;
	let mut v1064: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: bool;
	let mut v1086: R<1>;
	let mut v481: u32;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v489: u32;
	let mut v491: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v499: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v472: bool;
	let mut v954: u32;
	let mut v955: u32;
	let mut v957: R<1>;
	let mut v960: R<1>;
	let mut v1100: u32;
	let mut v1101: u32;
	let mut v1102: bool;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1092: bool;
	let mut v508: bool;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: bool;
	let mut v1105: R<1>;
	let mut v1107: R<1>;
	let mut v1110: R<1>;
	let mut v1126: u32;
	let mut v1127: u64;
	let mut v1128: u32;
	let mut v1129: R<1>;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v1133: R<1>;
	let mut v1135: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<2>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<2>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v602: R<1>;
	let mut v603: u64;
	let mut v606: R<1>;
	let mut v609: R<1>;
	let mut v970: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: bool;
	let mut v980: R<1>;
	let mut v981: R<2>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: bool;
	let mut v1149: bool;
	let mut v523: u32;
	let mut v524: u32;
	let mut v525: u32;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v985: u32;
	let mut v986: u32;
	let mut v988: R<1>;
	let mut v989: u32;
	let mut v992: R<2>;
	let mut v982: R<1>;
	let mut v983: bool;
	let mut v1119: R<1>;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v1154: bool;
	let mut v1205: u32;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v530: bool;
	let mut v592: R<1>;
	let mut v614: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v996: R<1>;
	let mut v1157: u32;
	let mut v1158: u32;
	let mut v1159: bool;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v623: u32;
	let mut v624: u64;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v1166: R<1>;
	let mut v1163: R<1>;
	let mut v1164: R<1>;
	let mut v588: R<1>;
	let mut v548: u32;
	let mut v549: u64;
	let mut v551: u32;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v558: u32;
	let mut v560: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v629: bool;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1171: bool;
	let mut v565: bool;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v1174: u32;
	let mut v1175: R<1>;
	let mut v1180: R<1>;
	let mut v1182: R<2>;
	let mut v1186: R<1>;
	let mut v1187: R<1>;
	let mut v1189: R<1>;
	let mut v1191: R<2>;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1196: R<1>;
	let mut v1197: R<2>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v644: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v1198: R<1>;
	let mut v1199: bool;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v567: R<1>;
	let mut v569: R<1>;
	let mut v573: R<1>;
	let mut v653: R<1>;
	let mut v665: bool;
	let mut v1202: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: bool;
	let mut v675: u32;
	let mut v677: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v683: u32;
	let mut v685: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v693: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: bool;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v719: u32;
	let mut v720: u32;
	let mut v721: u32;
	let mut v710: R<1>;
	let mut v711: bool;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v726: bool;
	let mut v840: R<1>;
	let mut v736: R<1>;
	let mut v737: bool;
	let mut v836: R<1>;
	let mut v739: u32;
	let mut v740: u32;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v744: R<1>;
	let mut v749: u32;
	let mut v750: u64;
	let mut v752: u32;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v759: u32;
	let mut v761: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v773: R<1>;
	let mut v775: R<2>;
	let mut v778: R<1>;
	let mut v782: R<1>;
	let mut v786: R<1>;
	let mut v788: R<2>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: bool;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v823: R<1>;
	let mut v827: R<1>;
	let mut v828: bool;
	let mut v812: R<1>;
	let mut v814: R<1>;
	let mut v832: R<1>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64 + 7936);
	v88 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64 + 48640);
	{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v88 as u64) as *mut u8, 176); }
	{ let f = [(v88 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v87 as u64) as *mut u8, 176); }
	v93 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(8u32) as u32), a28);
			v120 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v115, splat(v120 as u32));
			v122 = v121;
			v123 = bic_r(v24, v122);
			v124 = any(&v123);
			if v124 {
				'b8: {
					v127 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v128 = (v127 != 0u32);
					if v128 {
						v143 = splat(if v128 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v139 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v141 = bsl_r(v123, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v143 = v141;
						break 'b8;
					}
				}
				v144 = bsl_r(v123, v143, v121);
				v131 = v144;
				break 'b7;
			} else {
				v131 = v121;
				break 'b7;
			}
		}
		v132 = v131;
		v133 = and_r(v24, v132);
		v134 = bic_r(v24, v133);
		v135 = any(&v134);
		if v135 {
			v147 = cne_r(v115, splat(0u32 as u32));
			v148 = and_r(v134, v147);
			v149 = orr_r(v133, v148);
			v150 = bic_r(v134, v149);
			v151 = any(&v150);
			if v151 {
				'b15: {
					v155 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v156 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v155);
					v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v159 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v158);
					v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v162 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v161);
					v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v165 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v164);
					v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v167);
					v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v170);
					v172 = (((v104 as u64)) as *const u32).read_unaligned();
					v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v177 = fla(cx.fp as u64 + 22528, 48);
					v178 = v101.wrapping_add(56u64);
					v179 = (((v178 as u64)) as *const u32).read_unaligned();
					v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
					v181 = v101.wrapping_add(60u64);
					v182 = (((v181 as u64)) as *const u32).read_unaligned();
					v183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
					v184 = fla(cx.fp as u64 + 24064, 48);
					v186 = splat(if ((v180 == v180)) { u32::MAX } else { 0 });
					v187 = bic_r(v150, v186);
					v189 = splat(if ((v183 == v183)) { u32::MAX } else { 0 });
					v190 = bic_r(v150, v189);
					v191 = orr_r(v187, v190);
					v192 = any(&v191);
					if v192 {
						i64cd8e412ca97cf5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, splat64(v180 as u64), splat64(v183 as u64), 5u32, v174, 2u32);
						v196 = fla(cx.fp as u64 + 34816, 48);
						cpyb((cx.fp as u64 + 24064), (cx.fp as u64 + 34816), &v150, 48);
						break 'b15;
					} else {
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
						v200 = (cx.fp as u64 + 34816);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v200 as u64); 8], &v150, 48);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 22528), (cx.fp as u64 + 24064), &v150, 48);
				(v205, v206, v207) = (v150, splat(0u32 as u32), splat(0u32 as u32));
				'l16: loop {
					'b21: {
						v208 = any(&v205);
						if v208 {
							v221 = clt_r(v206, splat(v176 as u32));
							v222 = and_r(v205, v221);
							v223 = any(&v222);
							if v223 {
								'b26: {
									v226 = (words1(v206)[first(&v222)] as u32);
									v227 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v222, v156, v165, v168, v226, v172, v174);
									v228 = (v227 != 4294967295u32);
									if v228 {
										v231 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v222, v156, v165, v168, v226, v172);
										v232 = bsl_r(v222, v231, splat(if v228 { u32::MAX } else { 0 }));
										v235 = v232;
										break 'b26;
									} else {
										v235 = splat(if v228 { u32::MAX } else { 0 });
										break 'b26;
									}
								}
								v236 = v235;
								v237 = and_r(v222, v236);
								v239 = bsl_r(v237, add_r(v207, splat(1u32 as u32)), v207);
								v240 = bic_r(v222, v149);
								v241 = any(&v240);
								if v241 {
									v244 = bsl_r(v240, add_r(v206, splat(1u32 as u32)), v206);
									(v205, v206, v207) = (v240, v244, v239);
									continue 'l16;
								} else {
									v210 = v239;
									break 'b21;
								}
							} else {
								v210 = v207;
								break 'b21;
							}
						} else {
							v210 = v207;
							break 'b21;
						}
					}
					'b27: {
						v211 = (((v178 as u64)) as *const u32).read_unaligned();
						v212 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v211);
						v214 = (((v212.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v215 = cgt_r(v210, splat(0u32 as u32));
						v216 = v215;
						v217 = and_r(v150, v216);
						v218 = any(&v217);
						if v218 {
							v251 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v217, v112, 14u32, cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v214 as u32), v210))), R([vdupq_n_u32(0); 1])));
							v253 = bsl_r(v217, ceq_r(v251, R([vdupq_n_u32(0); 1])), v215);
							v256 = v253;
							break 'b27;
						} else {
							v256 = v215;
							break 'b27;
						}
					}
					v257 = v256;
					v258 = and_r(v150, v257);
					v259 = orr_r(v149, v258);
					v260 = bic_r(v150, v259);
					v261 = any(&v260);
					if v261 {
						'b35: {
							v263 = (((v178 as u64)) as *const u32).read_unaligned();
							v264 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v260, v87, v263);
							v266 = (((v264.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v267 = (v266 != 0u32);
							v268 = splat(if v267 { u32::MAX } else { 0 });
							v269 = and_r(v260, v268);
							v270 = v264.wrapping_add(360u64);
							v271 = (((base_on(&v269, (v270 as u64)) as u64)) as *const u32).read_unaligned();
							v274 = splat(if ((v267 & ((v271 == 0u32)))) { u32::MAX } else { 0 });
							v275 = and_r(v260, v274);
							v276 = any(&v275);
							if v276 {
								(v285, v286, v287, v288, v289, v290) = (v275, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l34: loop {
									'b42: {
										v291 = any(&v285);
										if v291 {
											v299 = clt_r(v286, splat(8u32 as u32));
											v300 = and_r(v285, v299);
											v301 = any(&v300);
											if v301 {
												'b51: {
													v305 = add_r(splat(v174.wrapping_mul(8u32) as u32), v286);
													v307 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v310 = add_r(add_r(splat(v307 as u32), mul_r(splat(128u32 as u32), v305)), splat(8u32 as u32));
													v313 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v300, v310), 1);
													v315 = bsl_r(v300, cne_r(v313, splat(0u32 as u32)), v287);
													v317 = ceq_r(v315, R([vdupq_n_u32(0); 1]));
													v318 = and_r(v300, v317);
													v319 = bic_r(v300, v318);
													v320 = bic_r(v319, v259);
													v321 = any(&v320);
													if v321 {
														v324 = bsl_r(v320, splat(if true { u32::MAX } else { 0 }), v288);
														v325 = add_r(splat(5u32 as u32), v286);
														v329 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v320, v325), 4);
														v330 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v320, v87, v329);
														v332 = lda_u32(add64(v330, splat64(328u64 as u64)), v320);
														v334 = bsl_r(v320, ceq_r(v332, splat(810440018u32 as u32)), v289);
														v335 = v334;
														v336 = and_r(v320, v335);
														v338 = lda_u32(add64(v330, splat64(332u64 as u64)), v336);
														v340 = bsl_r(v336, add_r(v290, v338), v290);
														(v343, v344, v345) = (v324, v334, v340);
														break 'b51;
													} else {
														(v343, v344, v345) = (v288, v289, v290);
														break 'b51;
													}
												}
												v346 = bic_r(v300, v259);
												v347 = any(&v346);
												if v347 {
													v350 = bsl_r(v346, add_r(v286, splat(1u32 as u32)), v286);
													(v285, v286, v287, v288, v289, v290) = (v346, v350, v315, v343, v344, v345);
													continue 'l34;
												} else {
													(v293, v294) = (v345, v343);
													break 'b42;
												}
											} else {
												(v293, v294) = (v290, v288);
												break 'b42;
											}
										} else {
											(v293, v294) = (v290, v288);
											break 'b42;
										}
									}
									v295 = bic_r(v275, v259);
									v296 = any(&v295);
									if v296 {
										(v355, v356, v357, v358, v359, v360) = (v295, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v293);
										'l52: loop {
											'b65: {
												v361 = any(&v355);
												if v361 {
													v369 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v370 = bsl_r(v355, splat(v369 as u32), v357);
													v372 = clt_r(v356, v370);
													v373 = and_r(v355, v372);
													v374 = any(&v373);
													if v374 {
														'b82: {
															v377 = mul_r(splat(8u32 as u32), v356);
															v380 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v377, splat(4u32 as u32))));
															v383 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v373, v380), 1);
															v384 = bsl_r(v373, v383, v358);
															v385 = cne_r(v384, splat(4294967295u32 as u32));
															v386 = v385;
															v387 = and_r(v373, v386);
															v390 = and_r(v385, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v384.0[r], vdupq_n_s32(-3)))), splat(v174 as u32)));
															v391 = v390;
															v392 = and_r(v373, v391);
															v393 = any(&v392);
															if v393 {
																v397 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v400 = add_r(add_r(splat(v397 as u32), mul_r(splat(128u32 as u32), v384)), splat(8u32 as u32));
																v403 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v392, v400), 1);
																v405 = bsl_r(v392, cne_r(v403, splat(0u32 as u32)), v390);
																v408 = v405;
																break 'b82;
															} else {
																v408 = v390;
																break 'b82;
															}
														}
														'b104: {
															v409 = v408;
															v410 = and_r(v373, v409);
															v411 = any(&v410);
															if v411 {
																v415 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v377, splat(2u32 as u32))));
																v418 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v410, v415), 1);
																v419 = bsl_r(v410, v418, v359);
																v420 = i222c47861c161e09(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v410, v87, v419);
																v422 = bsl_r(v410, add_r(v360, v420), v360);
																(v425, v426) = (v419, v422);
																break 'b104;
															} else {
																(v425, v426) = (v359, v360);
																break 'b104;
															}
														}
														v427 = bic_r(v373, v259);
														v428 = any(&v427);
														if v428 {
															v431 = bsl_r(v427, add_r(v356, splat(1u32 as u32)), v356);
															(v355, v356, v357, v358, v359, v360) = (v427, v431, v370, v384, v425, v426);
															continue 'l52;
														} else {
															v363 = v426;
															break 'b65;
														}
													} else {
														v363 = v360;
														break 'b65;
													}
												} else {
													v363 = v360;
													break 'b65;
												}
											}
											v364 = v294;
											v365 = and_r(v295, v364);
											v366 = any(&v365);
											if v366 {
												(v436, v437) = (v365, splat(16u32 as u32));
												'l83: loop {
													'b107: {
														v438 = any(&v436);
														if v438 {
															v450 = clt_r(v437, mul_r(splat(2u32 as u32), v363));
															v451 = and_r(v436, v450);
															v452 = any(&v451);
															if v452 {
																v456 = bsl_r(v451, mul_r(v437, splat(2u32 as u32)), v437);
																v457 = bic_r(v451, v259);
																(v436, v437) = (v457, v456);
																continue 'l83;
															} else {
																break 'b107;
															}
														} else {
															break 'b107;
														}
													}
													v440 = bic_r(v365, v259);
													v442 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v437));
													v444 = add_r(add_r(v442, splat(4u32 as u32)), splat(160u32 as u32));
													v446 = (((base_on(&v440, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													(v460, v461, v462, v463, v464, v465, v466, v467) = (v440, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v444);
													'l119: loop {
														'b139: {
															v468 = any(&v460);
															if v468 {
																v475 = clt_r(v461, splat(v446 as u32));
																v476 = and_r(v460, v475);
																v477 = any(&v476);
																if v477 {
																	v481 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																	v483 = add_r(splat(v481 as u32), mul_r(splat(4u32 as u32), v461));
																	v486 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v476, v483), 1);
																	v487 = bsl_r(v476, v486, v462);
																	v489 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v491 = add_r(splat(v489 as u32), mul_r(splat(4u32 as u32), v487));
																	v494 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v476, v491), 1);
																	v495 = bsl_r(v476, v494, v463);
																	v496 = add_r(v495, splat(24u32 as u32));
																	v499 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v476, v496), 1);
																	(v502, v503, v504, v505, v506, v507) = (v476, splat(1u32 as u32), v464, v465, v466, v467);
																	'l145: loop {
																		'b164: {
																			v508 = any(&v502);
																			if v508 {
																				v518 = clt_r(v503, v499);
																				v519 = and_r(v502, v518);
																				v520 = any(&v519);
																				if v520 {
																					'b187: {
																						v523 = (words1(v461)[first(&v519)] as u32);
																						v524 = (words1(v503)[first(&v519)] as u32);
																						v525 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v519, v156, v165, v174, v523, v524);
																						if ((v525 == 0u32)) {
																							(v535, v536, v537, v538) = (v504, v505, v506, v507);
																							break 'b187;
																						} else {
																							v530 = ica87b559975af0f4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v519, v156, v165, v174, v523, v524, v525);
																							if ((!v530)) {
																								(v535, v536, v537, v538) = (v504, v505, v506, v507);
																								break 'b187;
																							} else {
																								if v520 {
																									v548 = (((v101.wrapping_add((((5u32.wrapping_add(((v525.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v549 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v519, v87, v548);
																									v551 = (((v549.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									v553 = bsl_r(v519, splat(if ((v551 == 810440018u32)) { u32::MAX } else { 0 }), v504);
																									v554 = v553;
																									v555 = and_r(v519, v554);
																									v556 = bic_r(v519, v554);
																									v558 = (((base_on(&v555, (v549.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																									v560 = bsl_r(v556, splat(0u32 as u32), bsl_r(v555, splat(v558 as u32), v505));
																									(v563, v564) = (v519, splat(16u32 as u32));
																									'l202: loop {
																										'b215: {
																											v565 = any(&v563);
																											if v565 {
																												v577 = clt_r(v564, mul_r(splat(2u32 as u32), v560));
																												v578 = and_r(v563, v577);
																												v579 = any(&v578);
																												if v579 {
																													v583 = bsl_r(v578, mul_r(v564, splat(2u32 as u32)), v564);
																													v584 = bic_r(v578, v259);
																													(v563, v564) = (v584, v583);
																													continue 'l202;
																												} else {
																													break 'b215;
																												}
																											} else {
																												break 'b215;
																											}
																										}
																										v567 = bic_r(v519, v259);
																										v569 = bsl_r(v567, add_r(v506, splat(1u32 as u32)), v506);
																										v573 = bsl_r(v567, add_r(v507, mul_r(splat(4u32 as u32), add_r(v564, v560))), v507);
																										(v535, v536, v537, v538) = (v553, v560, v569, v573);
																										break 'b187;
																									}
																								} else {
																									(v535, v536, v537, v538) = (v504, v505, v506, v507);
																									break 'b187;
																								}
																							}
																						}
																					}
																					v539 = bic_r(v519, v259);
																					v540 = any(&v539);
																					if v540 {
																						v588 = bsl_r(v539, add_r(v503, splat(1u32 as u32)), v503);
																						(v502, v503, v504, v505, v506, v507) = (v539, v588, v535, v536, v537, v538);
																						continue 'l145;
																					} else {
																						(v510, v511, v512, v513) = (v535, v536, v537, v538);
																						break 'b164;
																					}
																				} else {
																					(v510, v511, v512, v513) = (v504, v505, v506, v507);
																					break 'b164;
																				}
																			} else {
																				(v510, v511, v512, v513) = (v504, v505, v506, v507);
																				break 'b164;
																			}
																		}
																		v514 = bic_r(v476, v259);
																		v515 = any(&v514);
																		if v515 {
																			v592 = bsl_r(v514, add_r(v461, splat(1u32 as u32)), v461);
																			(v460, v461, v462, v463, v464, v465, v466, v467) = (v514, v592, v487, v495, v510, v511, v512, v513);
																			continue 'l119;
																		} else {
																			(v470, v471) = (v512, v513);
																			break 'b139;
																		}
																	}
																} else {
																	(v470, v471) = (v466, v467);
																	break 'b139;
																}
															} else {
																(v470, v471) = (v466, v467);
																break 'b139;
															}
														}
														v472 = any(&v440);
														if v472 {
															'b165: {
																v596 = cgt_r(v470, splat(8u32 as u32));
																v597 = and_r(v440, v596);
																v598 = any(&v597);
																if v598 {
																	{ let a = [(v264.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v597); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																	v603 = v112.wrapping_add(360u64);
																	(((v603 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v606 = orr_r(v259, v597);
																	v609 = v606;
																	break 'b165;
																} else {
																	v609 = v259;
																	break 'b165;
																}
															}
															v610 = bic_r(v440, v609);
															v611 = any(&v610);
															if v611 {
																v614 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v610, v112, 15u32, cat_w(v471, R([vdupq_n_u32(0); 1])));
																v616 = ceq_r(v614, R([vdupq_n_u32(0); 1]));
																v617 = and_r(v610, v616);
																v618 = orr_r(v609, v617);
																v619 = bic_r(v610, v618);
																v620 = any(&v619);
																if v620 {
																	v623 = (((v181 as u64)) as *const u32).read_unaligned();
																	v624 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v619, v87, v623);
																	(v627, v628) = (v619, splat(0u32 as u32));
																	'l200: loop {
																		'b211: {
																			v629 = any(&v627);
																			if v629 {
																				v638 = clt_r(v628, v437);
																				v639 = and_r(v627, v638);
																				v640 = any(&v639);
																				if v640 {
																					v644 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v628));
																					{ let i = words1(v644); stj_u32(v639, splat(0u32 as u32), |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v648 = bic_r(v639, v618);
																					v649 = any(&v648);
																					if v649 {
																						v653 = bsl_r(v648, add_r(v628, splat(1u32 as u32)), v628);
																						(v627, v628) = (v648, v653);
																						continue 'l200;
																					} else {
																						break 'b211;
																					}
																				} else {
																					break 'b211;
																				}
																			} else {
																				break 'b211;
																			}
																		}
																		(((v624.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v437)[last(&v619)] as u32));
																		{ let i = words1(v442); stj_u32(v619, v470, |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v619, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v444);
																		'l218: loop {
																			'b225: {
																				v665 = any(&v656);
																				if v665 {
																					v669 = clt_r(v657, splat(v446 as u32));
																					v670 = and_r(v656, v669);
																					v671 = any(&v670);
																					if v671 {
																						v675 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																						v677 = add_r(splat(v675 as u32), mul_r(splat(4u32 as u32), v657));
																						v680 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v670, v677), 1);
																						v681 = bsl_r(v670, v680, v658);
																						v683 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																						v685 = add_r(splat(v683 as u32), mul_r(splat(4u32 as u32), v681));
																						v688 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v670, v685), 1);
																						v689 = bsl_r(v670, v688, v659);
																						v690 = add_r(v689, splat(24u32 as u32));
																						v693 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v670, v690), 1);
																						(v696, v697, v698, v699, v700, v701, v702) = (v670, splat(1u32 as u32), v660, v661, v662, v663, v664);
																						'l226: loop {
																							'b233: {
																								v703 = any(&v696);
																								if v703 {
																									v714 = clt_r(v697, v693);
																									v715 = and_r(v696, v714);
																									v716 = any(&v715);
																									if v716 {
																										'b238: {
																											v719 = (words1(v657)[first(&v715)] as u32);
																											v720 = (words1(v697)[first(&v715)] as u32);
																											v721 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v715, v156, v165, v174, v719, v720);
																											if ((v721 == 0u32)) {
																												(v731, v732, v733, v734, v735) = (v698, v699, v700, v701, v702);
																												break 'b238;
																											} else {
																												v726 = ica87b559975af0f4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v715, v156, v165, v174, v719, v720, v721);
																												if ((!v726)) {
																													(v731, v732, v733, v734, v735) = (v698, v699, v700, v701, v702);
																													break 'b238;
																												} else {
																													if v716 {
																														v739 = v721.wrapping_sub(1u32);
																														v740 = (v739 & 255u32);
																														v741 = bsl_r(v715, v442, v698);
																														v742 = add_r(v741, splat(4u32 as u32));
																														v744 = add_r(v742, mul_r(splat(20u32 as u32), v699));
																														v749 = (((v101.wrapping_add((((5u32.wrapping_add(v740) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																														v750 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v715, v87, v749);
																														v752 = (((v750.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																														v754 = bsl_r(v715, splat(if ((v752 == 810440018u32)) { u32::MAX } else { 0 }), v700);
																														v755 = v754;
																														v756 = and_r(v715, v755);
																														v757 = bic_r(v715, v755);
																														v759 = (((base_on(&v756, (v750.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																														v761 = bsl_r(v757, splat(0u32 as u32), bsl_r(v756, splat(v759 as u32), v701));
																														(v764, v765) = (v715, splat(16u32 as u32));
																														'l245: loop {
																															'b250: {
																																v766 = any(&v764);
																																if v766 {
																																	v795 = clt_r(v765, mul_r(splat(2u32 as u32), v761));
																																	v796 = and_r(v764, v795);
																																	v797 = any(&v796);
																																	if v797 {
																																		v801 = bsl_r(v796, mul_r(v765, splat(2u32 as u32)), v765);
																																		v802 = bic_r(v796, v618);
																																		(v764, v765) = (v802, v801);
																																		continue 'l245;
																																	} else {
																																		break 'b250;
																																	}
																																} else {
																																	break 'b250;
																																}
																															}
																															v768 = bic_r(v715, v618);
																															v769 = add_r(v744, splat(0u32 as u32));
																															{ let i = words1(v769); stj_u32(v768, splat(v740 as u32), |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v773 = add_r(v744, splat(4u32 as u32));
																															v775 = add64(splat64(v624 as u64), cat_w(v773, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v773); stj_u32(v768, splat(v739.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v778 = add_r(v744, splat(8u32 as u32));
																															{ let i = words1(v778); stj_u32(v768, v765, |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v782 = add_r(v744, splat(12u32 as u32));
																															{ let i = words1(v782); stj_u32(v768, v702, |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v786 = add_r(v744, splat(16u32 as u32));
																															v788 = add64(splat64(v624 as u64), cat_w(v786, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v786); stj_u32(v768, add_r(v702, mul_r(splat(4u32 as u32), v765)), |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v805, v806) = (v768, splat(0u32 as u32));
																															'l251: loop {
																																'b256: {
																																	v807 = any(&v805);
																																	if v807 {
																																		v817 = clt_r(v806, v765);
																																		v818 = and_r(v805, v817);
																																		v819 = any(&v818);
																																		if v819 {
																																			v823 = add_r(v702, mul_r(splat(4u32 as u32), v806));
																																			{ let i = words1(v823); stj_u32(v818, splat(0u32 as u32), |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v827 = bic_r(v818, v618);
																																			v828 = any(&v827);
																																			if v828 {
																																				v832 = bsl_r(v827, add_r(v806, splat(1u32 as u32)), v806);
																																				(v805, v806) = (v827, v832);
																																				continue 'l251;
																																			} else {
																																				break 'b256;
																																			}
																																		} else {
																																			break 'b256;
																																		}
																																	} else {
																																		break 'b256;
																																	}
																																}
																																v812 = bsl_r(v768, add_r(v702, mul_r(splat(4u32 as u32), add_r(v765, v761))), v702);
																																v814 = bsl_r(v768, add_r(v699, splat(1u32 as u32)), v699);
																																(v731, v732, v733, v734, v735) = (v741, v814, v754, v761, v812);
																																break 'b238;
																															}
																														}
																													} else {
																														(v731, v732, v733, v734, v735) = (v698, v699, v700, v701, v702);
																														break 'b238;
																													}
																												}
																											}
																										}
																										v736 = bic_r(v715, v618);
																										v737 = any(&v736);
																										if v737 {
																											v836 = bsl_r(v736, add_r(v697, splat(1u32 as u32)), v697);
																											(v696, v697, v698, v699, v700, v701, v702) = (v736, v836, v731, v732, v733, v734, v735);
																											continue 'l226;
																										} else {
																											(v705, v706, v707, v708, v709) = (v731, v732, v733, v734, v735);
																											break 'b233;
																										}
																									} else {
																										(v705, v706, v707, v708, v709) = (v698, v699, v700, v701, v702);
																										break 'b233;
																									}
																								} else {
																									(v705, v706, v707, v708, v709) = (v698, v699, v700, v701, v702);
																									break 'b233;
																								}
																							}
																							v710 = bic_r(v670, v618);
																							v711 = any(&v710);
																							if v711 {
																								v840 = bsl_r(v710, add_r(v657, splat(1u32 as u32)), v657);
																								(v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v710, v840, v681, v689, v705, v706, v707, v708, v709);
																								continue 'l218;
																							} else {
																								break 'b225;
																							}
																						}
																					} else {
																						break 'b225;
																					}
																				} else {
																					break 'b225;
																				}
																			}
																			if v620 {
																				(((v270 as u64)) as *mut u32).write_unaligned((words1(v437)[last(&v619)] as u32));
																				v281 = v618;
																				break 'b35;
																			} else {
																				v281 = v618;
																				break 'b35;
																			}
																		}
																	}
																} else {
																	v281 = v618;
																	break 'b35;
																}
															} else {
																v281 = v609;
																break 'b35;
															}
														} else {
															v281 = v259;
															break 'b35;
														}
													}
												}
											} else {
												v281 = v259;
												break 'b35;
											}
										}
									} else {
										v281 = v259;
										break 'b35;
									}
								}
							} else {
								v281 = v259;
								break 'b35;
							}
						}
						v282 = bic_r(v260, v281);
						v283 = any(&v282);
						if v283 {
							'b50: {
								if v283 {
									(v848, v849, v850) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
									'l49: loop {
										(v856, v857, v858) = (v282, splat(0u32 as u32), splat(0u32 as u32));
										'l53: loop {
											'b68: {
												v859 = any(&v856);
												if v859 {
													v870 = clt_r(v857, splat(v176 as u32));
													v871 = and_r(v856, v870);
													v872 = any(&v871);
													if v872 {
														'b84: {
															v875 = i50bb2028de88e1c5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v871, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), v177, splat64(v168 as u64), splat64(v171 as u64), v857, v172, v174);
															v876 = cne_r(v875, splat(4294967295u32 as u32));
															v877 = v876;
															v878 = and_r(v871, v877);
															v879 = any(&v878);
															if v879 {
																v882 = ie41c9cd9809bdabb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v878, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v857, v172);
																v884 = bsl_r(v878, ceq_r(v882, splat(v848 as u32)), v876);
																v887 = v884;
																break 'b84;
															} else {
																v887 = v876;
																break 'b84;
															}
														}
														'b108: {
															v888 = v887;
															v889 = and_r(v871, v888);
															v890 = any(&v889);
															if v890 {
																v892 = (words1(v875)[first(&v889)] as u32);
																v893 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v889, v171, v892);
																v895 = bsl_r(v889, add_r(v858, splat(v893 as u32)), v858);
																v898 = v895;
																break 'b108;
															} else {
																v898 = v858;
																break 'b108;
															}
														}
														v899 = bic_r(v871, v281);
														v900 = any(&v899);
														if v900 {
															v903 = bsl_r(v899, add_r(v857, splat(1u32 as u32)), v857);
															(v856, v857, v858) = (v899, v903, v898);
															continue 'l53;
														} else {
															v861 = v898;
															break 'b68;
														}
													} else {
														v861 = v858;
														break 'b68;
													}
												} else {
													v861 = v858;
													break 'b68;
												}
											}
											'b86: {
												v863 = ceq_r(v861, splat(0u32 as u32));
												v864 = and_r(v282, v863);
												v865 = bic_r(v282, v864);
												v866 = bic_r(v865, v281);
												v867 = any(&v866);
												if v867 {
													v910 = (((v101.wrapping_add((((5u32.wrapping_add(v848) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v911 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v866, v87, v910);
													v912 = (words1(v861)[first(&v866)] as u32);
													v913 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v866, splat64(v911 as u64), v912);
													v915 = ceq_r(v913, splat(4294967295u32 as u32));
													v916 = and_r(v866, v915);
													v917 = bic_r(v866, v915);
													v919 = bsl_r(v917, v913, bsl_r(v916, splat(268435455u32 as u32), v849));
													(v925, v926, v927, v928) = (v866, splat(0u32 as u32), v919, v850);
													'l85: loop {
														v929 = any(&v925);
														if v929 {
															v932 = clt_r(v926, splat(v176 as u32));
															v933 = and_r(v925, v932);
															v934 = any(&v933);
															if v934 {
																'b132: {
																	v937 = i50bb2028de88e1c5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v933, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), v177, splat64(v168 as u64), splat64(v171 as u64), v926, v172, v174);
																	v938 = ceq_r(v937, splat(4294967295u32 as u32));
																	v939 = v938;
																	v940 = bic_r(v933, v939);
																	v941 = any(&v940);
																	if v941 {
																		v944 = ie41c9cd9809bdabb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v940, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v926, v172);
																		v946 = bsl_r(v940, cne_r(v944, splat(v848 as u32)), v938);
																		v949 = v946;
																		break 'b132;
																	} else {
																		v949 = v938;
																		break 'b132;
																	}
																}
																'b148: {
																	v950 = v949;
																	v951 = bic_r(v933, v950);
																	v952 = any(&v951);
																	if v952 {
																		v954 = (words1(v937)[first(&v951)] as u32);
																		v955 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v951, v171, v954);
																		v957 = bsl_r(v951, splat(if ((v955 == 0u32)) { u32::MAX } else { 0 }), v949);
																		v960 = v957;
																		break 'b148;
																	} else {
																		v960 = v949;
																		break 'b148;
																	}
																}
																'b168: {
																	v961 = v960;
																	v962 = and_r(v933, v961);
																	v963 = bic_r(v933, v962);
																	v964 = bic_r(v963, v281);
																	v965 = any(&v964);
																	if v965 {
																		v970 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v937), splat(3u32 as u32))));
																		{ let i = words1(v970); stj_u32(v964, v927, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v975 = cne_r(v927, splat(268435455u32 as u32));
																		v976 = and_r(v964, v975);
																		v977 = any(&v976);
																		if v977 {
																			v985 = (words1(v937)[first(&v976)] as u32);
																			v986 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v976, v171, v985);
																			v988 = bsl_r(v976, add_r(v927, splat(v986 as u32)), v927);
																			v989 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v976, v171, v985);
																			v992 = bsl_w(v976, add64(v928, splat64(((v989 as u64)) as u64)), v928);
																			(v980, v981) = (v988, v992);
																			break 'b168;
																		} else {
																			(v980, v981) = (v927, v928);
																			break 'b168;
																		}
																	} else {
																		(v980, v981) = (v927, v928);
																		break 'b168;
																	}
																}
																v982 = bic_r(v933, v281);
																v983 = any(&v982);
																if v983 {
																	v996 = bsl_r(v982, add_r(v926, splat(1u32 as u32)), v926);
																	(v925, v926, v927, v928) = (v982, v996, v980, v981);
																	continue 'l85;
																} else {
																	(v922, v923) = (v919, v981);
																	break 'b86;
																}
															} else {
																(v922, v923) = (v919, v928);
																break 'b86;
															}
														} else {
															(v922, v923) = (v919, v928);
															break 'b86;
														}
													}
												} else {
													(v922, v923) = (v849, v850);
													break 'b86;
												}
											}
											if v283 {
												v999 = v848.wrapping_add(1u32);
												if v283 {
													if ((v999 < 8u32)) {
														(v848, v849, v850) = (v999, v922, v923);
														continue 'l49;
													} else {
														v852 = v923;
														break 'b50;
													}
												} else {
													v852 = v923;
													break 'b50;
												}
											} else {
												v852 = v923;
												break 'b50;
											}
										}
									}
								} else {
									v852 = splat64(0u64 as u64);
									break 'b50;
								}
							}
							if v283 {
								(v1009, v1010, v1011, v1012, v1013) = (v282, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v214 as u32));
								'l62: loop {
									'b81: {
										v1014 = any(&v1009);
										if v1014 {
											v1019 = clt_r(v1010, splat(v176 as u32));
											v1020 = and_r(v1009, v1019);
											v1021 = any(&v1020);
											if v1021 {
												'b101: {
													v1024 = (words1(v1010)[first(&v1020)] as u32);
													v1025 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1020, v156, v165, v168, v1024, v172, v174);
													v1026 = (v1025 == 4294967295u32);
													if v1026 {
														v1034 = splat(if v1026 { u32::MAX } else { 0 });
														break 'b101;
													} else {
														v1030 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1020, v156, v165, v168, v1024, v172);
														v1032 = bsl_r(v1020, ceq_r(v1030, R([vdupq_n_u32(0); 1])), splat(if v1026 { u32::MAX } else { 0 }));
														v1034 = v1032;
														break 'b101;
													}
												}
												'b126: {
													v1035 = v1034;
													v1036 = and_r(v1020, v1035);
													v1037 = bic_r(v1020, v1036);
													v1038 = bic_r(v1037, v281);
													v1039 = any(&v1038);
													if v1039 {
														v1042 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v1043 = bsl_r(v1038, splat(v1042 as u32), v1011);
														v1048 = bsl_r(v1038, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1043, v1010), splat(3u32 as u32)))), v1012);
														v1050 = add64(splat64(v168 as u64), cat_w(v1048, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v1048); stj_u32(v1038, orr_r(splat(1610612736u32 as u32), v1013), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1054 = bsl_r(v1038, add_r(v1013, splat(1u32 as u32)), v1013);
														(v1057, v1058, v1059) = (v1043, v1048, v1054);
														break 'b126;
													} else {
														(v1057, v1058, v1059) = (v1011, v1012, v1013);
														break 'b126;
													}
												}
												v1060 = bic_r(v1020, v281);
												v1061 = any(&v1060);
												if v1061 {
													v1064 = bsl_r(v1060, add_r(v1010, splat(1u32 as u32)), v1010);
													(v1009, v1010, v1011, v1012, v1013) = (v1060, v1064, v1057, v1058, v1059);
													continue 'l62;
												} else {
													v1016 = v1059;
													break 'b81;
												}
											} else {
												v1016 = v1013;
												break 'b81;
											}
										} else {
											v1016 = v1013;
											break 'b81;
										}
									}
									if v283 {
										'b116: {
											(((v264.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v1016)[last(&v282)] as u32));
											if v283 {
												(v1071, v1072, v1073, v1074, v1075) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v852);
												'l115: loop {
													(v1081, v1082, v1083) = (v282, splat(0u32 as u32), splat(0u32 as u32));
													'l127: loop {
														'b144: {
															v1084 = any(&v1081);
															if v1084 {
																v1095 = clt_r(v1082, splat(v176 as u32));
																v1096 = and_r(v1081, v1095);
																v1097 = any(&v1096);
																if v1097 {
																	'b159: {
																		v1100 = (words1(v1082)[first(&v1096)] as u32);
																		v1101 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1096, v156, v165, v168, v1100, v172, v174);
																		v1102 = (v1101 == v1071);
																		if v1102 {
																			v1105 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1096, v156, v165, v168, v1100, v172);
																			v1107 = bsl_r(v1096, ceq_r(v1105, R([vdupq_n_u32(0); 1])), splat(if v1102 { u32::MAX } else { 0 }));
																			v1110 = v1107;
																			break 'b159;
																		} else {
																			v1110 = splat(if v1102 { u32::MAX } else { 0 });
																			break 'b159;
																		}
																	}
																	v1111 = v1110;
																	v1112 = and_r(v1096, v1111);
																	v1114 = bsl_r(v1112, add_r(v1083, splat(1u32 as u32)), v1083);
																	v1115 = bic_r(v1096, v281);
																	v1116 = any(&v1115);
																	if v1116 {
																		v1119 = bsl_r(v1115, add_r(v1082, splat(1u32 as u32)), v1082);
																		(v1081, v1082, v1083) = (v1115, v1119, v1114);
																		continue 'l127;
																	} else {
																		v1086 = v1114;
																		break 'b144;
																	}
																} else {
																	v1086 = v1083;
																	break 'b144;
																}
															} else {
																v1086 = v1083;
																break 'b144;
															}
														}
														'b161: {
															v1088 = ceq_r(v1086, splat(0u32 as u32));
															v1089 = and_r(v282, v1088);
															v1090 = bic_r(v282, v1089);
															v1091 = bic_r(v1090, v281);
															v1092 = any(&v1091);
															if v1092 {
																v1126 = (((v101.wrapping_add((((5u32.wrapping_add(v1071) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																v1127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1091, v87, v1126);
																v1128 = (words1(v1086)[first(&v1091)] as u32);
																v1129 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1091, splat64(v1127 as u64), v1128);
																v1131 = ceq_r(v1129, splat(4294967295u32 as u32));
																v1132 = and_r(v1091, v1131);
																v1133 = bic_r(v1091, v1131);
																v1135 = bsl_r(v1133, v1129, bsl_r(v1132, splat(268435455u32 as u32), v1072));
																(v1143, v1144, v1145, v1146, v1147, v1148) = (v1091, splat(0u32 as u32), v1073, v1074, v1135, v1075);
																'l160: loop {
																	v1149 = any(&v1143);
																	if v1149 {
																		v1152 = clt_r(v1144, splat(v176 as u32));
																		v1153 = and_r(v1143, v1152);
																		v1154 = any(&v1153);
																		if v1154 {
																			'b201: {
																				v1157 = (words1(v1144)[first(&v1153)] as u32);
																				v1158 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1153, v156, v165, v168, v1157, v172, v174);
																				v1159 = (v1158 != v1071);
																				if v1159 {
																					v1166 = splat(if v1159 { u32::MAX } else { 0 });
																					break 'b201;
																				} else {
																					v1163 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1153, v156, v165, v168, v1157, v172);
																					v1164 = bsl_r(v1153, v1163, splat(if v1159 { u32::MAX } else { 0 }));
																					v1166 = v1164;
																					break 'b201;
																				}
																			}
																			'b212: {
																				v1167 = v1166;
																				v1168 = and_r(v1153, v1167);
																				v1169 = bic_r(v1153, v1168);
																				v1170 = bic_r(v1169, v281);
																				v1171 = any(&v1170);
																				if v1171 {
																					v1174 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1175 = bsl_r(v1170, splat(v1174 as u32), v1145);
																					v1180 = bsl_r(v1170, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1175, v1144), splat(3u32 as u32)))), v1146);
																					v1182 = add64(splat64(v168 as u64), cat_w(v1180, R([vdupq_n_u32(0); 1])));
																					{ let i = words1(v1180); stj_u32(v1170, orr_r(splat(1610612736u32 as u32), v1147), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v1186 = cne_r(v1147, splat(268435455u32 as u32));
																					v1187 = and_r(v1170, v1186);
																					v1189 = bsl_r(v1187, add_r(v1147, splat(1u32 as u32)), v1147);
																					v1191 = bsl_w(v1187, add64(v1148, splat64(1u64 as u64)), v1148);
																					(v1194, v1195, v1196, v1197) = (v1175, v1180, v1189, v1191);
																					break 'b212;
																				} else {
																					(v1194, v1195, v1196, v1197) = (v1145, v1146, v1147, v1148);
																					break 'b212;
																				}
																			}
																			v1198 = bic_r(v1153, v281);
																			v1199 = any(&v1198);
																			if v1199 {
																				v1202 = bsl_r(v1198, add_r(v1144, splat(1u32 as u32)), v1144);
																				(v1143, v1144, v1145, v1146, v1147, v1148) = (v1198, v1202, v1194, v1195, v1196, v1197);
																				continue 'l160;
																			} else {
																				(v1138, v1139, v1140, v1141) = (v1135, v1194, v1195, v1197);
																				break 'b161;
																			}
																		} else {
																			(v1138, v1139, v1140, v1141) = (v1135, v1145, v1146, v1148);
																			break 'b161;
																		}
																	} else {
																		(v1138, v1139, v1140, v1141) = (v1135, v1145, v1146, v1148);
																		break 'b161;
																	}
																}
															} else {
																(v1138, v1139, v1140, v1141) = (v1072, v1073, v1074, v1075);
																break 'b161;
															}
														}
														if v283 {
															v1205 = v1071.wrapping_add(1u32);
															if v283 {
																if ((v1205 < 8u32)) {
																	(v1071, v1072, v1073, v1074, v1075) = (v1205, v1138, v1139, v1140, v1141);
																	continue 'l115;
																} else {
																	v1077 = v1141;
																	break 'b116;
																}
															} else {
																v1077 = v1141;
																break 'b116;
															}
														} else {
															v1077 = v1141;
															break 'b116;
														}
													}
												}
											} else {
												v1077 = v852;
												break 'b116;
											}
										}
										if v283 {
											v1213 = v264.wrapping_add(344u64);
											v1214 = (((v1213 as u64)) as *const u64).read_unaligned();
											(((v1213 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1214 as u64), v1077))[last(&v282)] as u64));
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
	}
}

/// `wave_source_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fa086ae37c4447d(cx: Cx) {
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
	if82c976ab858300b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

