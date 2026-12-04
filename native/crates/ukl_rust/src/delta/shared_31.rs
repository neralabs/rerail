//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `enc_sample`, called.
pub(super) unsafe fn i519d9a5a0a721b46(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v2: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v37: R<4>;
	let mut v38: i64;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v44: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v58: u64;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v66: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: bool;
	let mut v74: R<4>;
	let mut v97: u32;
	let mut v98: u32;
	let mut v99: bool;
	let mut v104: u32;
	let mut v240: u32;
	let mut v80: u32;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v92: R<2>;
	let mut v94: u32;
	let mut v111: u32;
	let mut v114: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v164: R<4>;
	let mut v165: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: u64;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v177: R<4>;
	let mut v181: u64;
	let mut v185: R<4>;
	let mut v186: u64;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: u64;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v198: R<4>;
	let mut v202: u64;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v214: u64;
	let mut v215: R<4>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v222: R<4>;
	let mut v223: R<4>;
	let mut v227: u32;
	let mut v230: u32;
	let mut v235: u32;
	'b4: {
		v2 = k;
		v27 = add64(a0, splat64(248u64 as u64));
		v28 = lda_u64(v27, v2);
		v29 = fla(cx.fp as u64 + 12800, 88);
		v30 = (cx.fp as u64 + 15616);
		v31 = (l64(v28)[first(&v2)] as u64);
		i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v31, a4);
		v33 = (cx.fp as u64 + 29696);
		{ let f = [(v33 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v30 as u64) as *mut u8, 88); }
		cpy(at((cx.fp as u64 + 12800), iota(0), 88), [(v30 as u64); 8], &v2, 88);
		{ let i = words2(iota(0)); stj_u64(v2, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v37 = fla(cx.fp as u64 + 12808, 88);
		v38 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words2(iota(0)); stj_u64(v2, splat64(v38 as u64), |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v40 = fla(cx.fp as u64 + 12816, 88);
		v41 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
		{ let i = words2(iota(0)); stj_u64(v2, v41, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v43 = add64(v29, splat64(40u64 as u64));
		v44 = (cx.fp as u64 + 26112);
		(((v44 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v47 = (cx.fp as u64 + 26120);
		(((v47 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v49 = (cx.fp as u64 + 26624);
		{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v49 as u64) as *mut u8, 16); }
		v51 = (cx.fp as u64 + 18432);
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v51 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), [(v51 as u64); 8], &v2, 16);
		v54 = add64(v29, splat64(56u64 as u64));
		(((v44 as u64)) as *mut u64).write_unaligned(0u64);
		(((v47 as u64)) as *mut i64).write_unaligned(v38);
		{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v49 as u64) as *mut u8, 16); }
		v58 = (cx.fp as u64 + 18944);
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v58 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), [(v58 as u64); 8], &v2, 16);
		v61 = fla(cx.fp as u64 + 12872, 88);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v63 = fla(cx.fp as u64 + 12880, 88);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v65 = fla(cx.fp as u64 + 12884, 88);
		v66 = if627d1aab616d47f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a3);
		{ let i = words2(iota(0)); stj_u32(v2, splat(v66 as u32), |j| (((cx.fp as u64 + 12884)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		if ((0u32 < a3)) {
			v70 = 0u32;
			'l3: loop {
				'b9: {
					v71 = v70.checked_div(128u32).unwrap_or(0);
					v72 = any(&v2);
					if v72 {
						'b10: {
							v97 = v71.wrapping_mul(128u32);
							v98 = v70.wrapping_add(256u32);
							v99 = (v98 < a3);
							if v99 {
								v104 = v98;
								break 'b10;
							} else {
								v104 = a3;
								break 'b10;
							}
						}
						if ((v97 < v104)) {
							v80 = v71;
							'l17: loop {
								'b22: {
									v81 = fla(cx.fp as u64 + 26112, 104);
									cpy(at((cx.fp as u64 + 26112), iota(0), 104), l64(v27), &v2, 104);
									v83 = fla(cx.fp as u64 + 26148, 104);
									v84 = ld_u32(((cx.fp as u64 + 26148)) as *const u8, iota(0), 104);
									v85 = fla(cx.fp as u64 + 26200, 104);
									v86 = ld_u32(((cx.fp as u64 + 26200)) as *const u8, iota(0), 104);
									v92 = add_r(v84, mul_r(add_r(mul_r(add_r(mul_r(splat(a1 as u32), v86), splat(v80 as u32)), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
									v94 = a3.wrapping_sub(v80.wrapping_mul(128u32));
									if ((128u32 < v94)) {
										v111 = 128u32;
										break 'b22;
									} else {
										v111 = v94;
										break 'b22;
									}
								}
								'b25: {
									v114 = lda_u64(add64(v28, cat_w(v92, R([vdupq_n_u32(0); 2]))), v2);
									v118 = lda_u64(add64(v28, cat_w(add_r(v92, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
									v119 = fla(cx.fp as u64 + 20992, 16);
									v123 = lda_u64(add64(v28, cat_w(add_r(v92, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
									{ let i = words2(iota(0)); stj_u64(v2, v123, |j| (((cx.fp as u64 + 20992)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v125 = fla(cx.fp as u64 + 21000, 16);
									v129 = lda_u64(add64(v28, cat_w(add_r(v92, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
									{ let i = words2(iota(0)); stj_u64(v2, v129, |j| (((cx.fp as u64 + 21000)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v131 = fla(cx.fp as u64 + 21504, 16);
									v135 = lda_u64(add64(v28, cat_w(add_r(v92, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
									{ let i = words2(iota(0)); stj_u64(v2, v135, |j| (((cx.fp as u64 + 21504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v137 = fla(cx.fp as u64 + 21512, 16);
									v141 = lda_u64(add64(v28, cat_w(add_r(v92, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
									{ let i = words2(iota(0)); stj_u64(v2, v141, |j| (((cx.fp as u64 + 21512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v143 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
									v145 = lt64s(v114, v143);
									v146 = bic_r(v2, v145);
									v147 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
									{ let i = words2(iota(0)); stj_u64(v2, bsl_w(v146, v147, v114), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v150 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
									v152 = lt64s(v150, v118);
									v153 = bic_r(v2, v152);
									v154 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
									{ let i = words2(iota(0)); stj_u64(v2, bsl_w(v153, v154, v118), |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v157 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
									v159 = lt64s(v157, v114);
									v160 = bic_r(v2, v159);
									v161 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
									{ let i = words2(iota(0)); stj_u64(v2, bsl_w(v160, v161, v114), |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v164 = fla(cx.fp as u64 + 22016, 16);
									v165 = (l64(v43)[first(&v2)] as u64);
									v167 = eq64(v43, splat64(v165 as u64));
									v168 = bic_r(v2, v167);
									v169 = (l64(v119)[first(&v2)] as u64);
									v171 = eq64(v119, splat64(v169 as u64));
									v172 = bic_r(v2, v171);
									v173 = orr_r(v168, v172);
									v174 = any(&v173);
									if v174 {
										i4f6132819c91a982(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v43, v119);
										v177 = fla(cx.fp as u64 + 27648, 16);
										cpy(at((cx.fp as u64 + 22016), iota(0), 16), at((cx.fp as u64 + 27648), iota(0), 16), &v2, 16);
										break 'b25;
									} else {
										i12bca9c9a8d9613e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v165, v169);
										v181 = (cx.fp as u64 + 27648);
										cpy(at((cx.fp as u64 + 22016), iota(0), 16), [(v181 as u64); 8], &v2, 16);
										break 'b25;
									}
								}
								'b28: {
									cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 22016), iota(0), 16), &v2, 16);
									v185 = fla(cx.fp as u64 + 22528, 16);
									v186 = (l64(v54)[first(&v2)] as u64);
									v188 = eq64(v54, splat64(v186 as u64));
									v189 = bic_r(v2, v188);
									v190 = (l64(v131)[first(&v2)] as u64);
									v192 = eq64(v131, splat64(v190 as u64));
									v193 = bic_r(v2, v192);
									v194 = orr_r(v189, v193);
									v195 = any(&v194);
									if v195 {
										i0cba071281cdb38e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v54, v131);
										v198 = fla(cx.fp as u64 + 27648, 16);
										cpy(at((cx.fp as u64 + 22528), iota(0), 16), at((cx.fp as u64 + 27648), iota(0), 16), &v2, 16);
										break 'b28;
									} else {
										if5bf256f8c7cb0e6(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v186, v190);
										v202 = (cx.fp as u64 + 27648);
										cpy(at((cx.fp as u64 + 22528), iota(0), 16), [(v202 as u64); 8], &v2, 16);
										break 'b28;
									}
								}
								cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 22528), iota(0), 16), &v2, 16);
								v209 = lda_u32(add64(v28, cat_w(add_r(v92, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
								v210 = and_r(v209, splat(65535u32 as u32));
								v211 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
								{ let i = words2(iota(0)); stj_u32(v2, add_r(v211, v210), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								v214 = (v111 as u64);
								v215 = v118;
								v217 = sub64(v215, v114);
								v218 = { let w0 = l64(v217); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
								v222 = mul64(splat64(v214 as u64), cat_w(sub_r(splat(64u32 as u32), (lo::<2, 4>(v218))), R([vdupq_n_u32(0); 2])));
								v223 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
								{ let i = words2(iota(0)); stj_u64(v2, add64(v223, v222), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								if v72 {
									v227 = v80.wrapping_add(1u32);
									if v72 {
										'b35: {
											v230 = v227.wrapping_mul(128u32);
											if v99 {
												v235 = v98;
												break 'b35;
											} else {
												v235 = a3;
												break 'b35;
											}
										}
										if ((v230 < v235)) {
											v80 = v227;
											continue 'l17;
										} else {
											break 'b9;
										}
									} else {
										break 'b9;
									}
								} else {
									break 'b9;
								}
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				if v72 {
					v240 = v70.wrapping_add(2048u32);
					if v72 {
						if ((v240 < a3)) {
							v70 = v240;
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
	v74 = fla(cx.fp as u64 + 23040, 88);
	cpy(at((cx.fp as u64 + 23040), iota(0), 88), at((cx.fp as u64 + 12800), iota(0), 88), &v2, 88);
	return ;
}

/// `k0_text`, called.
#[inline]
pub(super) unsafe fn i51a46d360c94e271(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v12: R<2>;
	v0 = k;
	v7 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v9 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a1));
	v12 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v9), 1);
	return cat_w(v12, R([vdupq_n_u32(0); 2]));
}

/// `runs_net`, called.
#[inline]
pub(super) unsafe fn i51b24a23e1d5330a(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v7: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v7 = mul_r(splat(4u32 as u32), a1);
	v12 = ld_u32((0u64.wrapping_add((v6 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v7), 1);
	v13 = i608a6bcb7616946d(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v12);
	return v13;
}

/// `src_rank`, called.
pub(super) unsafe fn i521b1665a640259f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	v1 = k;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19) = (v1, v10, v10);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = clt_r(v18, v15);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v30 = cne_r(v18, a2);
						v31 = v30;
						v32 = and_r(v26, v31);
						v33 = any(&v32);
						if v33 {
							v36 = i7c1d14cb9396a7d6(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v32, a0, v18, a2);
							v37 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v38 = ceq_r(v36, splat((0i64 as i32) as u32));
							v42 = bsl_r(v32, orr_r(v37, and_r(v38, clt_r(v18, a2))), v30);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v30;
							break 'b9;
						}
					}
					v46 = v45;
					v47 = bic_r(v26, v46);
					v50 = bsl_r(v26, add_r(v19, bsl_r(v47, splat(0u32 as u32), splat(1u32 as u32))), v19);
					if v27 {
						v53 = bsl_r(v26, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19) = (v26, v53, v50);
						continue 'l1;
					} else {
						v22 = v50;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `ungiven_one`, called.
pub(super) unsafe fn i522696d535360bd8(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u64, a6: R<2>) -> R<2> {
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
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v89: R<2>;
	let mut v91: u32;
	let mut v95: u32;
	let mut v97: u64;
	let mut v98: R<2>;
	let mut v102: R<4>;
	let mut v103: i32;
	let mut v92: R<4>;
	let mut v112: u32;
	'b5: {
		v4 = k;
		v17 = idcc83c02d1cc97d4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, a1, a2);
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
			(v37, v38, v39, v40) = (v21, splat(0u32 as u32), splat(0u32 as u32), v20);
			'l7: loop {
				'b12: {
					v41 = any(&v37);
					if v41 {
						v49 = clt_r(v38, splat(v35 as u32));
						v50 = and_r(v37, v49);
						v51 = any(&v50);
						if v51 {
							'b17: {
								v55 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v56 = mul_r(splat(4u32 as u32), v38);
								v61 = ld_u32((0u64.wrapping_add((v55 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v50, v56), 1);
								v62 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v61.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v63 = v62;
								v64 = and_r(v50, v63);
								v65 = any(&v64);
								if v65 {
									v68 = i865569fdf95c153a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v64, splat64(a0 as u64), a1, a2, splat64(a3 as u64), v38, a4);
									v69 = bsl_r(v64, v68, v62);
									v72 = v69;
									break 'b17;
								} else {
									v72 = v62;
									break 'b17;
								}
							}
							v73 = v72;
							v74 = and_r(v50, v73);
							v75 = bsl_r(v74, splat(0u32 as u32), v39);
							v76 = orr_r(v40, v74);
							v77 = bic_r(v50, v76);
							v78 = any(&v77);
							if v78 {
								v81 = bsl_r(v77, add_r(v38, splat(1u32 as u32)), v38);
								(v37, v38, v39, v40) = (v77, v81, v75, v76);
								continue 'l7;
							} else {
								(v43, v44) = (v76, v75);
								break 'b12;
							}
						} else {
							(v43, v44) = (v40, v39);
							break 'b12;
						}
					} else {
						(v43, v44) = (v40, v39);
						break 'b12;
					}
				}
				v45 = bic_r(v21, v43);
				v46 = any(&v45);
				if v46 {
					'b24: {
						if ((a5 != 0u64)) {
							'b27: {
								if v46 {
									if ((0u32 < a4)) {
										v91 = 0u32;
										'l28: loop {
											v92 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v45, a0, a1, a2, v91);
											i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v45, splat64(a5 as u64), a6, splat(v91 as u32), v92);
											if v46 {
												v112 = v91.wrapping_add(1u32);
												if v46 {
													if ((v112 < a4)) {
														v91 = v112;
														continue 'l28;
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
							v95 = ((-1i64 as i32) as u32);
							v97 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v98 = mul_r(splat(4u32 as u32), a6);
							v102 = add64(splat64(a5 as u64), add64(splat64(v97 as u64), cat_w(v98, R([vdupq_n_u32(0); 2]))));
							v103 = (v95 as i32);
							{ let i = words2(v98); stj_u32(v45, splat(v103 as u32), |j| ((0u64.wrapping_add((v97 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i1c23485efd6a10aa(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v45, a5, a6, v103);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v89 = bsl_r(v45, splat(1u32 as u32), v44);
					v31 = v89;
					break 'b5;
				} else {
					v31 = v44;
					break 'b5;
				}
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v31;
}

/// `cache_open_open_items`'s chunk of every lane.
pub(super) unsafe fn i5265b04550137e3a(cx: Cx) {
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
	i7abd7d27640108bd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encsum_items`'s chunk of every lane.
pub(super) unsafe fn i526eed0733dce7d2(cx: Cx) {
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
	iae6c1d4ebd22e687(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_join_write_inner`, called.
pub(super) unsafe fn i526f60bee0e80592(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v15: R<2>;
	let mut v57: u32;
	let mut v60: u64;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v95: R<2>;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v124: R<2>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: u32;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v163: R<4>;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v186: R<4>;
	let mut v190: u64;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v201: u32;
	let mut v202: u64;
	let mut v205: u64;
	let mut v206: bool;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: R<4>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v226: R<2>;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v231: u32;
	let mut v232: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v264: R<2>;
	let mut v267: u32;
	let mut v268: u64;
	let mut v269: u64;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v292: u32;
	let mut v293: u64;
	let mut v294: u64;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v310: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v313: u32;
	let mut v314: u64;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v325: u32;
	let mut v326: u64;
	let mut v327: u64;
	let mut v328: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v337: R<2>;
	v15 = k;
	v57 = 0u32;
	v60 = 0u64;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64 + 7936);
	v68 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64 + 43520);
	{ let f = [(v70 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v68 as u64) as *mut u8, 176); }
	{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v67 as u64) as *mut u8, 176); }
	v73 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v15, a5, a3, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v15, a5, a3, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v15, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v107 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v108 = (v107 != 0u32);
					if v108 {
						v123 = splat(if v108 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v121 = bsl_r(v103, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
						v123 = v121;
						break 'b8;
					}
				}
				v124 = bsl_r(v103, v123, v101);
				v111 = v124;
				break 'b7;
			} else {
				v111 = v101;
				break 'b7;
			}
		}
		v112 = v111;
		v113 = and_r(v15, v112);
		v114 = bic_r(v15, v113);
		v115 = any(&v114);
		if v115 {
			v127 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v114, v67, v127);
			v130 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v114, v67, v130);
			v133 = (((v131.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v137 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v133 as u32), v95), splat(3u32 as u32))));
			v140 = ld_u32((0u64.wrapping_add((v131 as u64))) as *const u8, ix_on(v114, v137), 1);
			v141 = (((v84 as u64)) as *const u32).read_unaligned();
			v144 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v140.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
			v145 = and_r(v114, v144);
			v146 = orr_r(v113, v145);
			v147 = bic_r(v114, v146);
			v148 = any(&v147);
			if v148 {
				v151 = v81.wrapping_add(20u64);
				v152 = (((v151 as u64)) as *const u32).read_unaligned();
				v153 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v147, v67, v152);
				v154 = i36e9aaa82034b0f9(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v147, splat64(v128 as u64), splat64(v153 as u64), splat64(v131 as u64), v95, v141, 2u32);
				v156 = ceq_r(v154, splat(4294967295u32 as u32));
				v157 = and_r(v147, v156);
				v158 = orr_r(v146, v157);
				v159 = bic_r(v147, v158);
				v160 = any(&v159);
				if v160 {
					'b17: {
						v163 = fla(cx.fp as u64 + 21248, 48);
						v164 = v81.wrapping_add(24u64);
						v165 = (((v164 as u64)) as *const u32).read_unaligned();
						v166 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v165);
						v168 = (((v81.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v168);
						v171 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v173 = (((v84.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v174 = fla(cx.fp as u64 + 22784, 48);
						v176 = splat(if ((v166 == v166)) { u32::MAX } else { 0 });
						v177 = bic_r(v159, v176);
						v179 = splat(if ((v169 == v169)) { u32::MAX } else { 0 });
						v180 = bic_r(v159, v179);
						v181 = orr_r(v177, v180);
						v182 = any(&v181);
						if v182 {
							i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v81, splat64(v166 as u64), splat64(v169 as u64), 8u32, v171, v173);
							v186 = fla(cx.fp as u64 + 29696, 48);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 29696), iota(0), 48), &v159, 48);
							break 'b17;
						} else {
							i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v81, v166, v169, 8u32, v171, v173);
							v190 = (cx.fp as u64 + 29696);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v190 as u64); 8], &v159, 48);
							break 'b17;
						}
					}
					'b20: {
						cpy(at((cx.fp as u64 + 21248), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v159, 48);
						v194 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, splat64(v128 as u64), splat64(v131 as u64), v95, v141);
						v195 = v194;
						v196 = and_r(v159, v195);
						v197 = bic_r(v159, v195);
						v198 = any(&v196);
						if v198 {
							v201 = (((v81.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v202 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v196, v67, v201);
							v205 = v202;
							break 'b20;
						} else {
							v205 = v60;
							break 'b20;
						}
					}
					'b23: {
						v206 = any(&v197);
						if v206 {
							v209 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v210 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v197, v67, v209);
							v211 = bsl_w(v197, splat64(v210 as u64), splat64(v205 as u64));
							v214 = v211;
							break 'b23;
						} else {
							v214 = splat64(v205 as u64);
							break 'b23;
						}
					}
					v215 = and_r(v140, splat(268435455u32 as u32));
					v216 = v81.wrapping_add(8u64);
					v217 = (((v216 as u64)) as *const u32).read_unaligned();
					v218 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v217);
					v219 = v81.wrapping_add(12u64);
					v220 = (((v219 as u64)) as *const u32).read_unaligned();
					v221 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v220);
					v222 = (((v151 as u64)) as *const u32).read_unaligned();
					v223 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v222);
					v224 = (((v164 as u64)) as *const u32).read_unaligned();
					v225 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v224);
					v226 = i727832a93663edab(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, splat64(v67 as u64), splat64(v128 as u64), splat64(v218 as u64), splat64(v221 as u64), splat64(v223 as u64), splat64(v225 as u64), v163, splat64(v131 as u64), v95, v154, 2u32);
					v227 = (((v216 as u64)) as *const u32).read_unaligned();
					v228 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v227);
					v229 = (((v219 as u64)) as *const u32).read_unaligned();
					v230 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v229);
					v231 = (((v151 as u64)) as *const u32).read_unaligned();
					v232 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v231);
					v233 = (((v164 as u64)) as *const u32).read_unaligned();
					v234 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, v67, v233);
					v235 = i4850a0c273ef2f93(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v159, splat64(v67 as u64), splat64(v128 as u64), splat64(v228 as u64), splat64(v230 as u64), splat64(v232 as u64), splat64(v234 as u64), v163, splat64(v131 as u64), v95, v154, 2u32, v214, v215);
					v236 = add_r(v215, v235);
					(v238, v239) = (v159, v236);
					'l24: loop {
						'b29: {
							v240 = any(&v238);
							if v240 {
								v253 = clt_r(v239, add_r(v215, v226));
								v254 = and_r(v238, v253);
								v255 = any(&v254);
								if v255 {
									i4cabbcc459a23bc6(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v254, v214, v239);
									v259 = bic_r(v254, v158);
									v260 = any(&v259);
									if v260 {
										v264 = bsl_r(v259, add_r(v239, splat(1u32 as u32)), v239);
										(v238, v239) = (v259, v264);
										continue 'l24;
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							} else {
								break 'b29;
							}
						}
						'b36: {
							v242 = bsl_r(v159, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
							v243 = ceq_r(v194, R([vdupq_n_u32(0); 2]));
							v244 = and_r(v242, v243);
							v246 = and_r(v244, cne_r(v235, splat(0u32 as u32)));
							v247 = v246;
							v248 = and_r(v159, v247);
							v249 = any(&v248);
							if v249 {
								v267 = (((v164 as u64)) as *const u32).read_unaligned();
								v268 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v248, v67, v267);
								v269 = v268.wrapping_add(328u64);
								v270 = { let a = [(v269 as u64); 8]; let xs = words2(v235); let ys = [0; 8]; let b = bits(&v248); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v273 = clt_r(add_r(v270, v235), v270);
								v274 = and_r(v248, v273);
								v275 = any(&v274);
								if v275 {
									{ let b = bits(&v274); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v269.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b36;
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						}
						'b39: {
							if v249 {
								v283 = i67985303265a9577(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v248, splat64(v128 as u64), v154);
								v284 = bsl_r(v248, v283, v246);
								v287 = v284;
								break 'b39;
							} else {
								v287 = v246;
								break 'b39;
							}
						}
						'b44: {
							v288 = v287;
							v289 = and_r(v159, v288);
							v290 = any(&v289);
							if v290 {
								v292 = (((v164 as u64)) as *const u32).read_unaligned();
								v293 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v289, v67, v292);
								v294 = v293.wrapping_add(376u64);
								v295 = { let a = [(v294 as u64); 8]; let xs = words2(v235); let ys = [0; 8]; let b = bits(&v289); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v298 = clt_r(add_r(v295, v235), v295);
								v299 = and_r(v289, v298);
								v300 = any(&v299);
								if v300 {
									{ let b = bits(&v299); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v294.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b44;
								} else {
									break 'b44;
								}
							} else {
								break 'b44;
							}
						}
						'b47: {
							v304 = bsl_r(v159, v243, splat(if true { u32::MAX } else { 0 }));
							v305 = and_r(v159, v304);
							v306 = bic_r(v159, v304);
							v307 = any(&v305);
							if v307 {
								v313 = (((v151 as u64)) as *const u32).read_unaligned();
								v314 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v305, v67, v313);
								v315 = i67fe7acea163d7f4(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v305, splat64(v67 as u64), splat64(v128 as u64), splat64(v314 as u64), v163, splat64(v131 as u64), v95, v154);
								v318 = v315;
								break 'b47;
							} else {
								v318 = splat(v57 as u32);
								break 'b47;
							}
						}
						v319 = bsl_r(v306, splat(0u32 as u32), v318);
						v321 = cne_r(v319, splat(0u32 as u32));
						v322 = and_r(v159, v321);
						v323 = any(&v322);
						if v323 {
							v325 = (((v164 as u64)) as *const u32).read_unaligned();
							v326 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v322, v67, v325);
							v327 = v326.wrapping_add(336u64);
							v328 = { let a = [(v327 as u64); 8]; let xs = words2(v319); let ys = [0; 8]; let b = bits(&v322); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v331 = clt_r(add_r(v328, v319), v328);
							v332 = and_r(v322, v331);
							v333 = any(&v332);
							if v333 {
								{ let b = bits(&v332); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v327.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
}

/// `phase_open`, called.
pub(super) unsafe fn i527e1f50d42a3c36(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32, a5: u64) {
	let mut v14: R<2>;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v59: u64;
	let mut v63: u8;
	let mut v67: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u8;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v106: u32;
	let mut v108: bool;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v127: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v137: R<2>;
	let mut v141: R<2>;
	let mut v143: R<4>;
	let mut v146: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v110: u32;
	let mut v154: R<4>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v159: u32;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v189: u32;
	let mut v190: bool;
	let mut v191: bool;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v222: u64;
	let mut v225: u64;
	let mut v228: u64;
	let mut v233: u32;
	let mut v241: u32;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v258: R<2>;
	let mut v261: u64;
	let mut v259: bool;
	let mut v267: bool;
	'b4: {
		v14 = k;
		v40 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v41 = (((a1 as u64)) as *const u64).read_unaligned();
		v43 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v51 = (((v41.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v52 = v49.wrapping_sub(v51);
		if ((0u32 < v47)) {
			v55 = 0u32;
			'l3: loop {
				'b9: {
					v56 = (cx.fp as u64 + 14080);
					v59 = v56.wrapping_add((((v55 as u64)).wrapping_mul(4u64)));
					v63 = (((v40.wrapping_add(((32u32.wrapping_add(v55) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v63 as u32)) == 1u32)) {
						v106 = 8u32;
						break 'b9;
					} else {
						v106 = 65540u32;
						break 'b9;
					}
				}
				(((v59 as u64)) as *mut u32).write_unaligned(v106);
				v108 = any(&v14);
				if v108 {
					v110 = v55.wrapping_add(1u32);
					if v108 {
						if ((v110 < v47)) {
							v55 = v110;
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
	v67 = (cx.fp as u64 + 16128);
	core::ptr::write_bytes((v67 as u64) as *mut u8, 0, 24);
	(((v67 as u64)) as *mut u32).write_unaligned(65540u32);
	v70 = (cx.fp as u64 + 16132);
	(((v70 as u64)) as *mut u32).write_unaligned(8u32);
	v72 = (cx.fp as u64 + 16136);
	(((v72 as u64)) as *mut u32).write_unaligned(4u32);
	v74 = (cx.fp as u64 + 16140);
	(((v74 as u64)) as *mut u32).write_unaligned(4u32);
	v76 = (cx.fp as u64 + 16144);
	(((v76 as u64)) as *mut u32).write_unaligned(4u32);
	v78 = (cx.fp as u64 + 16148);
	(((v78 as u64)) as *mut u32).write_unaligned(4u32);
	v80 = (cx.fp as u64 + 16896);
	core::ptr::write_bytes((v80 as u64) as *mut u8, 0, 8);
	(((v80 as u64)) as *mut u32).write_unaligned(65540u32);
	v83 = (cx.fp as u64 + 16900);
	(((v83 as u64)) as *mut u32).write_unaligned(4u32);
	v85 = (cx.fp as u64 + 14080);
	v87 = (((v40.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v89 = id38714473ee148d6(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v14, a2, a5, 1u32, v85, v47, ((v87 as u32)), v51);
	v90 = id38714473ee148d6(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v14, a2, a5, 1u32, v67, 6u32, 0u32, v49);
	v91 = id38714473ee148d6(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v14, a2, a5, 1u32, v80, 2u32, 0u32, v52);
	v92 = ceq_r(v89, splat(4294967295u32 as u32));
	v94 = orr_r(v92, ceq_r(v90, splat(4294967295u32 as u32)));
	v97 = orr_r(v94, ceq_r(v91, splat(4294967295u32 as u32)));
	v98 = and_r(v14, v97);
	v99 = bic_r(v14, v98);
	v100 = any(&v99);
	if v100 {
		'b14: {
			if ((v43 != 4294967295u32)) {
				v121 = fla(cx.fp as u64 + 17920, 80);
				v122 = fla(cx.fp as u64 + 20480, 80);
				i276fe50ab8498d9e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v99, a0, v43);
				v124 = fla(cx.fp as u64 + 34816, 80);
				cpy(at((cx.fp as u64 + 20480), iota(0), 80), at((cx.fp as u64 + 34816), iota(0), 80), &v99, 80);
				cpy(at((cx.fp as u64 + 17920), iota(0), 80), at((cx.fp as u64 + 20480), iota(0), 80), &v99, 80);
				v127 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v99, a0, v43);
				v129 = (((v127.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
				v130 = (v129 as u32);
				v131 = fla(cx.fp as u64 + 17968, 80);
				v132 = ld_u32(((cx.fp as u64 + 17968)) as *const u8, iota(0), 80);
				v133 = add_r(v89, splat(8u32 as u32));
				{ let i = words2(v133); stj_u32(v99, v132, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v137 = add_r(v89, splat(208u32 as u32));
				{ let i = words2(v137); stj_u32(v99, splat(v43 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v141 = add_r(v89, splat(144u32 as u32));
				v143 = add64(splat64(a2 as u64), cat_w(v141, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v141); stj_u64(v99, splat64(((v130 as i64)) as u64), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v146 = add_r(v89, splat(4u32 as u32));
				v148 = add64(splat64(a2 as u64), cat_w(v146, R([vdupq_n_u32(0); 2])));
				v149 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v99, v146), 1);
				{ let i = words2(v146); stj_u32(v99, orr_r(v149, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				break 'b14;
			} else {
				break 'b14;
			}
		}
		'b21: {
			v154 = fla(cx.fp as u64 + 17920, 216);
			i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v99, a0);
			v156 = fla(cx.fp as u64 + 41984, 216);
			cpy(at((cx.fp as u64 + 17920), iota(0), 216), at((cx.fp as u64 + 41984), iota(0), 216), &v99, 216);
			v158 = ld_u32(((cx.fp as u64 + 17920)) as *const u8, iota(0), 216);
			v159 = (((cx.fp as u64 + 17920).wrapping_add(first(&v99) as u64 * 216)) as *const u32).read_unaligned();
			v160 = i3cbe8dfef1e2d0c8(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v99, a2, a5, 1u32, v89, v159, true);
			v161 = ceq_r(v160, R([vdupq_n_u32(0); 2]));
			v162 = v161;
			v163 = bic_r(v99, v162);
			v164 = any(&v163);
			if v164 {
				v166 = i3cbe8dfef1e2d0c8(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v163, a2, a5, 1u32, v90, 0u32, false);
				v168 = bsl_r(v163, ceq_r(v166, R([vdupq_n_u32(0); 2])), v161);
				v171 = v168;
				break 'b21;
			} else {
				v171 = v161;
				break 'b21;
			}
		}
		'b24: {
			v172 = v171;
			v173 = bic_r(v99, v172);
			v174 = any(&v173);
			if v174 {
				v176 = i3cbe8dfef1e2d0c8(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v173, a2, a5, 1u32, v91, 0u32, false);
				v178 = bsl_r(v173, ceq_r(v176, R([vdupq_n_u32(0); 2])), v171);
				v181 = v178;
				break 'b24;
			} else {
				v181 = v171;
				break 'b24;
			}
		}
		v182 = v181;
		v183 = and_r(v99, v182);
		v184 = orr_r(v98, v183);
		v185 = bic_r(v99, v184);
		v186 = any(&v185);
		if v186 {
			'b29: {
				v189 = (((v40.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v190 = (v189 != 0u32);
				v191 = (!v190);
				if v191 {
					v194 = i6428164e393e5891(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v185, a2, a5, 1u32, v89, v51);
					v196 = bsl_r(v185, ceq_r(v194, R([vdupq_n_u32(0); 2])), splat(if v191 { u32::MAX } else { 0 }));
					v199 = v196;
					break 'b29;
				} else {
					v199 = splat(if v191 { u32::MAX } else { 0 });
					break 'b29;
				}
			}
			'b32: {
				v200 = v199;
				v201 = bic_r(v185, v200);
				v202 = any(&v201);
				if v202 {
					v204 = i6428164e393e5891(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v201, a2, a5, 1u32, v91, v52);
					v206 = bsl_r(v201, ceq_r(v204, R([vdupq_n_u32(0); 2])), v199);
					v209 = v206;
					break 'b32;
				} else {
					v209 = v199;
					break 'b32;
				}
			}
			v210 = v209;
			v211 = and_r(v185, v210);
			v212 = orr_r(v184, v211);
			v213 = bic_r(v185, v212);
			v214 = any(&v213);
			if v214 {
				'b38: {
					(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
					(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
					(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
					v222 = a2.wrapping_add(336u64);
					(((v222 as u64)) as *mut u64).write_unaligned((l64(cat_w(v89, R([vdupq_n_u32(0); 2])))[last(&v213)] as u64));
					v225 = a2.wrapping_add(344u64);
					(((v225 as u64)) as *mut u64).write_unaligned((l64(cat_w(v90, R([vdupq_n_u32(0); 2])))[last(&v213)] as u64));
					v228 = a2.wrapping_add(352u64);
					(((v228 as u64)) as *mut u64).write_unaligned((l64(cat_w(v91, R([vdupq_n_u32(0); 2])))[last(&v213)] as u64));
					if v214 {
						v233 = 360u32;
						'l37: loop {
							(((a2.wrapping_add(((v233 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
							if v214 {
								v241 = v233.wrapping_add(4u32);
								if v214 {
									if ((v241 < 432u32)) {
										v233 = v241;
										continue 'l37;
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							} else {
								break 'b38;
							}
						}
					} else {
						break 'b38;
					}
				}
				'b47: {
					if v190 {
						v249 = i89969e488c017ba3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v213, a0, a2, v51, a5);
						v251 = ceq_r(v249, splat(4294967295u32 as u32));
						v252 = and_r(v213, v251);
						v253 = orr_r(v212, v252);
						v254 = bic_r(v213, v253);
						v255 = any(&v254);
						if v255 {
							v261 = a2.wrapping_add(392u64);
							(((v261 as u64)) as *mut u64).write_unaligned((l64(cat_w(v249, R([vdupq_n_u32(0); 2])))[last(&v254)] as u64));
							v258 = v254;
							break 'b47;
						} else {
							v258 = v254;
							break 'b47;
						}
					} else {
						v258 = v213;
						break 'b47;
					}
				}
				v259 = any(&v258);
				if v259 {
					v267 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v258, a5, a4, ((v45 as u64)));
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
		return ;
	}
}

/// `sk_group_add_own_rows`, called.
pub(super) unsafe fn i528441379165b080(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: u32, a4: u32) {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v18: u32;
	let mut v19: R<4>;
	let mut v21: bool;
	let mut v25: u32;
	v1 = k;
	v8 = (l64(a1)[first(&v1)] as u64);
	v10 = eq64(a1, splat64(v8 as u64));
	v11 = bic_r(v1, v10);
	v12 = any(&v11);
	if v12 {
		if ((a3 < a4)) {
			v18 = a3;
			'l5: loop {
				v19 = i04adf98e4e40460d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a1, splat(v18 as u32), splat(a2 as u32));
				i2df9200204e99dda(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, v19, 1u64);
				v21 = any(&v1);
				if v21 {
					v25 = v18.wrapping_add(1u32);
					if v21 {
						if ((v25 < a4)) {
							v18 = v25;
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
	} else {
		ieba0f5ff06a7d571(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, v8, a2, a3, a4);
		return ;
	}
}

/// `plan_order_patterns_items`'s chunk of every lane.
pub(super) unsafe fn i5286509a0fdd6797(cx: Cx) {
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
	i3a66844855bac9d3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `phase_enckeys`, called.
pub(super) unsafe fn i528a0999abee3559(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v3: R<2>;
	let mut v14: i64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: i64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v81: R<4>;
	let mut v85: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v175: R<4>;
	let mut v178: R<4>;
	let mut v179: u64;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: u64;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v111: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v192: R<4>;
	let mut v196: u64;
	let mut v200: R<4>;
	let mut v201: u64;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<4>;
	let mut v213: u64;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v221: R<2>;
	v3 = k;
	v14 = 0i64;
	v23 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
	v24 = a0.wrapping_add(248u64);
	v25 = (((v24 as u64)) as *const u64).read_unaligned();
	v26 = bsl_r(v3, { let w0 = words2(a1); let w1 = words2(splat(v23 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v27 = bsl_r(v3, { let w0 = words2(a1); let w1 = words2(splat(v23 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v28 = and_r(v27, splat(1));
	v29 = R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-1))));
	v30 = fla(cx.fp as u64 + 12544, 32);
	v31 = fla(cx.fp as u64 + 13568, 32);
	i269698b193afce7e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v3, v24, v29, v28);
	v33 = fla(cx.fp as u64 + 27136, 32);
	cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 27136), iota(0), 32), &v3, 32);
	cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 13568), iota(0), 32), &v3, 32);
	v36 = mul_r(v26, splat(128u32 as u32));
	v37 = fla(cx.fp as u64 + 12564, 32);
	v38 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
	v39 = add_r(v36, splat(128u32 as u32));
	v41 = clt_r(v38, v39);
	v42 = bic_r(v3, v41);
	v43 = bsl_r(v42, v39, v38);
	v45 = cge_r(v36, v43);
	v46 = and_r(v3, v45);
	v47 = bic_r(v3, v46);
	v48 = any(&v47);
	if v48 {
		'b5: {
			v50 = ib10e0671644cee17(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v47, splat64(a0 as u64), v30, splat(0u32 as u32));
			v51 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
			v53 = ib10e0671644cee17(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v47, splat64(a0 as u64), v30, sub_r(v51, splat(1u32 as u32)));
			v54 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
			v55 = i6dae0164186af02d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v47, v50, v53, v54);
			v56 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v58 = cgt_r(v36, splat(0u32 as u32));
			v59 = and_r(v47, v58);
			v60 = bic_r(v47, v58);
			v61 = any(&v59);
			if v61 {
				v65 = ib10e0671644cee17(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v59, splat64(a0 as u64), v30, sub_r(v36, splat(1u32 as u32)));
				v68 = v65;
				break 'b5;
			} else {
				v68 = splat64(v14 as u64);
				break 'b5;
			}
		}
		v69 = bsl_w(v60, splat64((0i64 as i64) as u64), v68);
		v70 = fla(cx.fp as u64 + 16384, 16);
		v71 = fla(cx.fp as u64 + 22016, 16);
		{ let i = words2(iota(0)); stj_u64(v47, splat64(((!0u64)) as u64), |j| (((cx.fp as u64 + 22016)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		v74 = fla(cx.fp as u64 + 22024, 16);
		{ let i = words2(iota(0)); stj_u64(v47, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 22024)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		v76 = fla(cx.fp as u64 + 22528, 16);
		cpy(at((cx.fp as u64 + 22528), iota(0), 16), at((cx.fp as u64 + 22016), iota(0), 16), &v47, 16);
		v78 = fla(cx.fp as u64 + 16896, 16);
		cpy(at((cx.fp as u64 + 16896), iota(0), 16), at((cx.fp as u64 + 22528), iota(0), 16), &v47, 16);
		cpy(at((cx.fp as u64 + 16384), iota(0), 16), at((cx.fp as u64 + 16896), iota(0), 16), &v47, 16);
		v81 = fla(cx.fp as u64 + 17408, 16);
		{ let i = words2(iota(0)); stj_u64(v47, splat64(0u64 as u64), |j| (((cx.fp as u64 + 22016)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u64(v47, splat64(v56 as u64), |j| (((cx.fp as u64 + 22024)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		cpy(at((cx.fp as u64 + 22528), iota(0), 16), at((cx.fp as u64 + 22016), iota(0), 16), &v47, 16);
		v85 = fla(cx.fp as u64 + 17920, 16);
		cpy(at((cx.fp as u64 + 17920), iota(0), 16), at((cx.fp as u64 + 22528), iota(0), 16), &v47, 16);
		cpy(at((cx.fp as u64 + 17408), iota(0), 16), at((cx.fp as u64 + 17920), iota(0), 16), &v47, 16);
		(v89, v90, v91, v92, v93, v94) = (v47, v36, splat64((9223372036854775807i64 as i64) as u64), splat64(v56 as u64), v69, splat(0u32 as u32));
		'l6: loop {
			'b11: {
				v95 = any(&v89);
				if v95 {
					v147 = clt_r(v90, v43);
					v148 = and_r(v89, v147);
					v149 = any(&v148);
					if v149 {
						'b14: {
							v152 = ib10e0671644cee17(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v148, splat64(a0 as u64), v30, v90);
							v154 = lt64s(v152, v91);
							v155 = bic_r(v148, v154);
							v157 = bsl_w(v148, bsl_w(v155, v91, v152), v91);
							v159 = lt64s(v92, v152);
							v160 = bic_r(v148, v159);
							v162 = bsl_w(v148, bsl_w(v160, v92, v152), v92);
							v163 = ceq_r(v90, splat(0u32 as u32));
							v166 = orr_r(v163, ne64(v152, v93));
							v167 = bic_r(v148, v166);
							v170 = bsl_r(v148, add_r(v94, bsl_r(v167, splat(0u32 as u32), splat(1u32 as u32))), v94);
							v171 = bsl_w(v148, v152, v93);
							v172 = fla(cx.fp as u64 + 19200, 16);
							v173 = fla(cx.fp as u64 + 19712, 16);
							i2a5a7b8a80d15475(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v148, v152, v50, v90, v55);
							v175 = fla(cx.fp as u64 + 26624, 16);
							cpy(at((cx.fp as u64 + 19712), iota(0), 16), at((cx.fp as u64 + 26624), iota(0), 16), &v148, 16);
							cpy(at((cx.fp as u64 + 19200), iota(0), 16), at((cx.fp as u64 + 19712), iota(0), 16), &v148, 16);
							v178 = fla(cx.fp as u64 + 20224, 16);
							v179 = (l64(v70)[first(&v148)] as u64);
							v181 = eq64(v70, splat64(v179 as u64));
							v182 = bic_r(v148, v181);
							v183 = (l64(v172)[first(&v148)] as u64);
							v185 = eq64(v172, splat64(v183 as u64));
							v186 = bic_r(v148, v185);
							v187 = orr_r(v182, v186);
							v188 = any(&v187);
							if v188 {
								i4f6132819c91a982(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v148, v70, v172);
								v192 = fla(cx.fp as u64 + 23552, 16);
								cpy(at((cx.fp as u64 + 20224), iota(0), 16), at((cx.fp as u64 + 23552), iota(0), 16), &v148, 16);
								break 'b14;
							} else {
								i12bca9c9a8d9613e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v148, v179, v183);
								v196 = (cx.fp as u64 + 23552);
								cpy(at((cx.fp as u64 + 20224), iota(0), 16), [(v196 as u64); 8], &v148, 16);
								break 'b14;
							}
						}
						'b17: {
							cpy(at((cx.fp as u64 + 16384), iota(0), 16), at((cx.fp as u64 + 20224), iota(0), 16), &v148, 16);
							v200 = fla(cx.fp as u64 + 20736, 16);
							v201 = (l64(v81)[first(&v148)] as u64);
							v203 = eq64(v81, splat64(v201 as u64));
							v204 = bic_r(v148, v203);
							v205 = orr_r(v204, v186);
							v206 = any(&v205);
							if v206 {
								i0cba071281cdb38e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v148, v81, v172);
								v209 = fla(cx.fp as u64 + 23552, 16);
								cpy(at((cx.fp as u64 + 20736), iota(0), 16), at((cx.fp as u64 + 23552), iota(0), 16), &v148, 16);
								break 'b17;
							} else {
								if5bf256f8c7cb0e6(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v148, v201, v183);
								v213 = (cx.fp as u64 + 23552);
								cpy(at((cx.fp as u64 + 20736), iota(0), 16), [(v213 as u64); 8], &v148, 16);
								break 'b17;
							}
						}
						cpy(at((cx.fp as u64 + 17408), iota(0), 16), at((cx.fp as u64 + 20736), iota(0), 16), &v148, 16);
						v217 = bic_r(v148, v46);
						v218 = any(&v217);
						if v218 {
							v221 = bsl_r(v217, add_r(v90, splat(1u32 as u32)), v90);
							(v89, v90, v91, v92, v93, v94) = (v217, v221, v157, v162, v171, v170);
							continue 'l6;
						} else {
							(v97, v98, v99) = (v157, v162, v170);
							break 'b11;
						}
					} else {
						(v97, v98, v99) = (v91, v92, v94);
						break 'b11;
					}
				} else {
					(v97, v98, v99) = (v91, v92, v94);
					break 'b11;
				}
			}
			v100 = fla(cx.fp as u64 + 22016, 104);
			cpy(at((cx.fp as u64 + 22016), iota(0), 104), [(v24 as u64); 8], &v47, 104);
			v102 = fla(cx.fp as u64 + 22060, 104);
			v103 = ld_u32(((cx.fp as u64 + 22060)) as *const u8, iota(0), 104);
			v105 = add_r(mul_r(splat(2u32 as u32), v29), v28);
			v106 = fla(cx.fp as u64 + 22108, 104);
			v107 = ld_u32(((cx.fp as u64 + 22108)) as *const u8, iota(0), 104);
			v111 = add_r(v103, mul_r(add_r(mul_r(v105, v107), v26), splat(64u32 as u32)));
			{ let i = words2(v111); stj_u64(v47, v97, |j| ((0u64.wrapping_add((v25 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v115 = add_r(v111, splat(8u32 as u32));
			{ let i = words2(v115); stj_u64(v47, v98, |j| ((0u64.wrapping_add((v25 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v119 = add_r(v111, splat(16u32 as u32));
			v121 = add64(splat64(v25 as u64), cat_w(v119, R([vdupq_n_u32(0); 2])));
			v122 = ld_u64(((cx.fp as u64 + 16384)) as *const u8, iota(0), 16);
			{ let i = words2(v119); stj_u64(v47, v122, |j| ((0u64.wrapping_add((v25 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v124 = add_r(v111, splat(24u32 as u32));
			v126 = add64(splat64(v25 as u64), cat_w(v124, R([vdupq_n_u32(0); 2])));
			v127 = fla(cx.fp as u64 + 16392, 16);
			v128 = ld_u64(((cx.fp as u64 + 16392)) as *const u8, iota(0), 16);
			{ let i = words2(v124); stj_u64(v47, v128, |j| ((0u64.wrapping_add((v25 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v130 = add_r(v111, splat(32u32 as u32));
			v132 = add64(splat64(v25 as u64), cat_w(v130, R([vdupq_n_u32(0); 2])));
			v133 = ld_u64(((cx.fp as u64 + 17408)) as *const u8, iota(0), 16);
			{ let i = words2(v130); stj_u64(v47, v133, |j| ((0u64.wrapping_add((v25 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v135 = add_r(v111, splat(40u32 as u32));
			v137 = add64(splat64(v25 as u64), cat_w(v135, R([vdupq_n_u32(0); 2])));
			v138 = fla(cx.fp as u64 + 17416, 16);
			v139 = ld_u64(((cx.fp as u64 + 17416)) as *const u8, iota(0), 16);
			{ let i = words2(v135); stj_u64(v47, v139, |j| ((0u64.wrapping_add((v25 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v141 = add_r(v111, splat(56u32 as u32));
			{ let i = words2(v141); stj_u32(v47, v99, |j| ((0u64.wrapping_add((v25 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `square_map_inner`, called.
pub(super) unsafe fn i52a1357056cd455a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v102: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v103: R<2>;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v124: u64;
	let mut v125: R<4>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7936);
	v50 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 38400);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v55 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = a27.wrapping_sub(v59).wrapping_mul(8u32);
			v74 = add_r(splat(v73 as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v10, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v87 = (v86 != 0u32);
					if v87 {
						v102 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v98 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v100 = bsl_r(v82, splat(if ((v98 != 0u32)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
						v102 = v100;
						break 'b8;
					}
				}
				v103 = bsl_r(v82, v102, v80);
				v90 = v103;
				break 'b7;
			} else {
				v90 = v80;
				break 'b7;
			}
		}
		v91 = v90;
		v92 = and_r(v10, v91);
		v93 = bic_r(v10, v92);
		v94 = any(&v93);
		if v94 {
			v106 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v107 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v106);
			v109 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v110 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v109);
			v112 = (((v107.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v113 = v110.wrapping_add(320u64);
			(((v113 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v112)));
			(((v110.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v112);
			v119 = v107.wrapping_add(336u64);
			v121 = mul64(cat_w(v74, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
			v123 = ld_u64((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v93, v74), 8);
			v124 = v110.wrapping_add(336u64);
			v125 = add64(splat64(v124 as u64), v121);
			{ let i = words2(v74); stj_u64(v93, mul64(mul64(v123, v123), v123), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `sk_few_remove`, called.
pub(super) unsafe fn i52a63ec77d23689d(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: i64) -> R<4> {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v12: i64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: bool;
	let mut v27: R<4>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v36: u64;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v23: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v84: R<2>;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v12 = 0i64;
	(v15, v16, v17, v18) = (v2, splat(0u32 as u32), v7, splat64(v12 as u64));
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = cat_w(v16, R([vdupq_n_u32(0); 2]));
				v29 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				v31 = lt64(v27, splat64(v29 as u64));
				v32 = and_r(v15, v31);
				v33 = any(&v32);
				if v33 {
					'b11: {
						v36 = a0.wrapping_add(1360u64);
						v39 = add64(splat64(v36 as u64), mul64(cat_w(v16, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
						v41 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v32, v16), 16);
						v43 = ne64(v41, a1);
						v44 = and_r(v32, v43);
						v45 = bic_r(v32, v44);
						v46 = bic_r(v45, v17);
						v47 = any(&v46);
						if v47 {
							v50 = add64(v39, splat64(8u64 as u64));
							v51 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v46, v16), 16);
							v53 = ge64s(splat64((0i64 as i64) as u64), v51);
							v54 = and_r(v46, v53);
							v56 = bsl_w(v54, splat64((((-1i64 as i32) as i64)) as u64), v18);
							v57 = orr_r(v17, v54);
							v58 = bic_r(v46, v44);
							v59 = bic_r(v58, v57);
							v60 = any(&v59);
							if v60 {
								v68 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v59, v16), 16);
								v71 = lt64s(splat64((0i64 as i64) as u64), sub64(v68, splat64(a2 as u64)));
								v72 = and_r(v59, v71);
								v73 = bic_r(v59, v71);
								v74 = ld_u64(base_on(&v72, 0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)), ix_on(v72, v16), 16);
								{ let i = words2(v16); stj_u64(v59, bsl_w(v73, splat64((0i64 as i64) as u64), sub64(v74, splat64(a2 as u64))), |j| ((0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
								v78 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v59, v16), 16);
								v79 = bsl_w(v59, v78, v56);
								v80 = orr_r(v57, v59);
								(v63, v64) = (v80, v79);
								break 'b11;
							} else {
								(v63, v64) = (v57, v56);
								break 'b11;
							}
						} else {
							(v63, v64) = (v17, v18);
							break 'b11;
						}
					}
					v65 = bic_r(v32, v63);
					v66 = any(&v65);
					if v66 {
						v84 = bsl_r(v65, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18) = (v65, v84, v63, v64);
						continue 'l1;
					} else {
						(v21, v22) = (v63, v64);
						break 'b6;
					}
				} else {
					(v21, v22) = (v17, v18);
					break 'b6;
				}
			} else {
				(v21, v22) = (v17, v18);
				break 'b6;
			}
		}
		v23 = bic_r(v2, v21);
		return bsl_w(v23, splat64((((-1i64 as i32) as i64)) as u64), v22);
	}
}

/// `replace_rows_replace_items_inner`, called.
pub(super) unsafe fn i52a86e3ce13257d2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `own_row`, called.
pub(super) unsafe fn i52c486e0a8dca18c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v15: R<2>;
	let mut v18: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: u64;
	let mut v34: R<2>;
	let mut v31: u32;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v39: i64;
	let mut v41: i32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v51: u32;
	let mut v58: bool;
	let mut v85: u16;
	let mut v86: u32;
	let mut v87: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v94: bool;
	let mut v154: R<4>;
	let mut v155: u32;
	let mut v167: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v156: u64;
	let mut v160: u16;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v165: bool;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v81: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v118: bool;
	let mut v173: u32;
	let mut v185: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v192: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v214: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v151: R<2>;
	'b3: {
		v8 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v18 = 0u32;
		v23 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a1 as u64)) as *const u64).read_unaligned();
		if ((v23 == v25)) {
			v34 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v31 = (((v26.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			if ((v31 == 0u32)) {
				(v54, v55, v56, v57) = (v8, splat(v25 as u32), splat(v18 as u32), v15);
				'l6: loop {
					'b16: {
						v58 = any(&v54);
						if v58 {
							v66 = clt_r(v55, splat(v23 as u32));
							v67 = and_r(v54, v66);
							v68 = any(&v67);
							if v68 {
								v71 = i0239aa1678082cee(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v67, a0, a1, v55, a2);
								v72 = v71;
								v73 = and_r(v67, v72);
								v74 = bsl_r(v73, v55, v56);
								v75 = orr_r(v57, v73);
								v76 = bic_r(v67, v75);
								v77 = any(&v76);
								if v77 {
									v81 = bsl_r(v76, add_r(v55, splat(1u32 as u32)), v55);
									(v54, v55, v56, v57) = (v76, v81, v74, v75);
									continue 'l6;
								} else {
									(v60, v61) = (v75, v74);
									break 'b16;
								}
							} else {
								(v60, v61) = (v57, v56);
								break 'b16;
							}
						} else {
							(v60, v61) = (v57, v56);
							break 'b16;
						}
					}
					v62 = bic_r(v8, v60);
					v63 = bsl_r(v62, splat(4294967295u32 as u32), v61);
					v34 = v63;
					break 'b3;
				}
			} else {
				v39 = (((112u32 & ((!7u32)))) as i64);
				v41 = (((v26.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
				v47 = v26.wrapping_add(((((v39.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
				v49 = (((v47.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v51 = (((v47.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				if ((v51 != 0u32)) {
					v85 = (((v47.wrapping_add(8u64) as u64)) as *const u16).read_unaligned();
					v86 = (v85 as u32);
					v87 = ib8bcc27bbda3ea08(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v8, a0, a2, v86);
					(v91, v92, v93) = (v8, splat(v25 as u32), splat(v23 as u32));
					'l11: loop {
						'b25: {
							v94 = any(&v91);
							if v94 {
								v97 = clt_r(v92, v93);
								v98 = and_r(v91, v97);
								v99 = any(&v98);
								if v99 {
									v103 = R(core::array::from_fn(|r| vshlq_u32(add_r(v92, v93).0[r], vdupq_n_s32(-1))));
									v104 = i937fad0e044fe793(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v98, a1, v103, v86);
									v106 = lt64s(v104, v87);
									v107 = and_r(v98, v106);
									v108 = bic_r(v98, v106);
									v110 = bsl_r(v107, add_r(v103, splat(1u32 as u32)), v92);
									v111 = bsl_r(v108, v103, v93);
									(v91, v92, v93) = (v98, v110, v111);
									continue 'l11;
								} else {
									(v114, v115, v116, v117) = (v8, v92, splat(v18 as u32), v15);
									break 'b25;
								}
							} else {
								(v114, v115, v116, v117) = (v8, v92, splat(v18 as u32), v15);
								break 'b25;
							}
						}
						'l25: loop {
							'b37: {
								v118 = any(&v114);
								if v118 {
									'b43: {
										v125 = clt_r(v115, splat(v23 as u32));
										v126 = v125;
										v127 = and_r(v114, v126);
										v128 = any(&v127);
										if v128 {
											v131 = i937fad0e044fe793(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v127, a1, v115, v86);
											v133 = bsl_r(v127, eq64(v131, v87), v125);
											v136 = v133;
											break 'b43;
										} else {
											v136 = v125;
											break 'b43;
										}
									}
									v137 = v136;
									v138 = and_r(v114, v137);
									v139 = any(&v138);
									if v139 {
										v141 = i0239aa1678082cee(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v138, a0, a1, v115, a2);
										v142 = v141;
										v143 = and_r(v138, v142);
										v144 = bsl_r(v143, v115, v116);
										v145 = orr_r(v117, v143);
										v146 = bic_r(v138, v145);
										v147 = any(&v146);
										if v147 {
											v151 = bsl_r(v146, add_r(v115, splat(1u32 as u32)), v115);
											(v114, v115, v116, v117) = (v146, v151, v144, v145);
											continue 'l25;
										} else {
											(v120, v121) = (v145, v144);
											break 'b37;
										}
									} else {
										(v120, v121) = (v117, v116);
										break 'b37;
									}
								} else {
									(v120, v121) = (v117, v116);
									break 'b37;
								}
							}
							v122 = bic_r(v8, v120);
							v123 = bsl_r(v122, splat(4294967295u32 as u32), v121);
							v34 = v123;
							break 'b3;
						}
					}
				} else {
					'b20: {
						if ((0u32 < v49)) {
							(v154, v155) = (splat64(2611923443488327891u64 as u64), 0u32);
							'l19: loop {
								v156 = v47.wrapping_add(8u64);
								v160 = (((v156.wrapping_add(((2u32.wrapping_mul(v155) as u64))) as u64)) as *const u16).read_unaligned();
								v162 = ib8bcc27bbda3ea08(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v8, a0, a2, ((v160 as u32)));
								v164 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v8, v26, 0u32, v154, v162);
								v165 = any(&v8);
								if v165 {
									v173 = v155.wrapping_add(1u32);
									if v165 {
										if ((v173 < v49)) {
											(v154, v155) = (v164, v173);
											continue 'l19;
										} else {
											v167 = v164;
											break 'b20;
										}
									} else {
										v167 = v164;
										break 'b20;
									}
								} else {
									v167 = v164;
									break 'b20;
								}
							}
						} else {
							v167 = splat64(2611923443488327891u64 as u64);
							break 'b20;
						}
					}
					v168 = i26df07c3fba1f1ee(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v8, v26, 0u32, 0u32, v167);
					v169 = v168;
					(v181, v182, v183, v184) = (v8, splat(0u32 as u32), splat(v18 as u32), v15);
					'l28: loop {
						'b42: {
							v185 = any(&v181);
							if v185 {
								v192 = v169;
								v195 = clt_r(v182, (lo::<2, 4>(v192)));
								v196 = and_r(v181, v195);
								v197 = any(&v196);
								if v197 {
									v203 = i842dd52dedca5812(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v196, v26, 0u32, 0u32, add_r((lo::<2, 4>(shr64(v192, (32u64 as u32) % 64))), v182));
									v204 = i0239aa1678082cee(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v196, a0, a1, v203, a2);
									v205 = v204;
									v206 = and_r(v196, v205);
									v207 = bsl_r(v206, v203, v183);
									v208 = orr_r(v184, v206);
									v209 = bic_r(v196, v208);
									v210 = any(&v209);
									if v210 {
										v214 = bsl_r(v209, add_r(v182, splat(1u32 as u32)), v182);
										(v181, v182, v183, v184) = (v209, v214, v207, v208);
										continue 'l28;
									} else {
										(v187, v188) = (v208, v207);
										break 'b42;
									}
								} else {
									(v187, v188) = (v184, v183);
									break 'b42;
								}
							} else {
								(v187, v188) = (v184, v183);
								break 'b42;
							}
						}
						v189 = bic_r(v8, v187);
						v190 = bsl_r(v189, splat(4294967295u32 as u32), v188);
						v34 = v190;
						break 'b3;
					}
				}
			}
		}
	}
	return v34;
}

/// `consolidate_enc_items`'s chunk of every lane.
pub(super) unsafe fn i52cae9f0c1cab263(cx: Cx) {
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
	i46b9dcb5bba29b9d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `digest_before`, called.
pub(super) unsafe fn i53109246348f6758(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1)] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = lda_u64(a0, v1);
				v25 = lda_u32(add64(v23, splat64(0u64 as u64)), v1);
				v27 = ceq_r(a2, v25);
				v28 = and_r(v1, v27);
				v29 = any(&v28);
				if v29 {
					v35 = lda_u64(a1, v28);
					v37 = lda_u32(add64(a1, splat64(12u64 as u64)), v28);
					v45 = lda_u64(add64(v35, cat_w(add_r(v37, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v25, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 2]))), v28);
					(v48, v49) = (v28, v45);
					break 'b6;
				} else {
					(v48, v49) = (v5, splat64(v10 as u64));
					break 'b6;
				}
			}
			v50 = bic_r(v1, v48);
			v51 = any(&v50);
			if v51 {
				v53 = lda_u64(a1, v50);
				v55 = lda_u32(add64(a1, splat64(12u64 as u64)), v50);
				v61 = lda_u64(add64(v53, cat_w(add_r(v55, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 2]))), v50);
				v62 = lda_u64(a1, v50);
				v64 = lda_u32(add64(a1, splat64(8u64 as u64)), v50);
				v69 = lda_u64(add64(v62, cat_w(add_r(v64, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v50);
				v71 = bsl_w(v50, add64(v61, v69), v49);
				v33 = v71;
				break 'b5;
			} else {
				v33 = v49;
				break 'b5;
			}
		} else {
			v31 = id15449ab32951132(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, a2);
			v33 = v31;
			break 'b5;
		}
	}
	return v33;
}

/// `ch_is_test`, called.
pub(super) unsafe fn i531c72a57d407424(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<2>, a9: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v15: R<2>;
	let mut v25: bool;
	let mut v27: u32;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v120: u32;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v106: R<2>;
	let mut v133: u32;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v151: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v160: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v169: R<2>;
	let mut v176: R<2>;
	v4 = k;
	v15 = R([vdupq_n_u32(0); 2]);
	v25 = false;
	v27 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v28 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v4, a0, v27, a6, 2u32);
	v29 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v4, a0, v27, a6, 3u32);
	v30 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v4, a0, v27, a6, 4u32);
	v31 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v4, a0, v27, a6, 5u32);
	v32 = i58e89ac19dd3c38b(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v4, a0, a4, a5, v28, v29);
	(v34, v35, v36, v37, v38, v39) = (v4, splat(0u32 as u32), splat(if v25 { u32::MAX } else { 0 }), v15, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v40 = any(&v34);
			if v40 {
				v50 = clt_r(v35, v32);
				v51 = and_r(v34, v50);
				v52 = any(&v51);
				if v52 {
					'b13: {
						v55 = i56f8eacaf0eb5aa5(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v51, a0, a4, a5, v28, v29, v35);
						v57 = ceq_r(v55, splat(4294967295u32 as u32));
						v58 = and_r(v51, v57);
						v59 = bsl_r(v58, splat(if false { u32::MAX } else { 0 }), v36);
						v60 = orr_r(v37, v58);
						v61 = bic_r(v51, v60);
						v62 = any(&v61);
						if v62 {
							v65 = cat_w(v55, R([vdupq_n_u32(0); 2]));
							v66 = fla(cx.fp as u64 + 11520, 8);
							v67 = i759c09cd1b7d0d91(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v61, splat64(a0 as u64), a4, v65, v66);
							v69 = ceq_r(v67, splat(0u32 as u32));
							v70 = and_r(v61, v69);
							v71 = bsl_r(v70, splat(if false { u32::MAX } else { 0 }), v59);
							v72 = orr_r(v60, v70);
							v73 = bic_r(v61, v72);
							v74 = any(&v73);
							if v74 {
								'b23: {
									v84 = ceq_r(v67, splat(1u32 as u32));
									v85 = v84;
									v86 = and_r(v73, v85);
									v87 = any(&v86);
									if v87 {
										v90 = ld64n((cx.fp as u64 + 11520) as u64);
										v91 = i19bcea307d97e3dc(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v86, splat64(a1 as u64), a2, a3, v90);
										v93 = bsl_r(v86, ceq_r(v91, splat(4294967295u32 as u32)), v84);
										v96 = v93;
										break 'b23;
									} else {
										v96 = v84;
										break 'b23;
									}
								}
								v97 = v96;
								v98 = and_r(v73, v97);
								v99 = bsl_r(v98, splat(if true { u32::MAX } else { 0 }), v38);
								v101 = ceq_r(v67, splat(6u32 as u32));
								v102 = and_r(v73, v101);
								v103 = bsl_r(v102, splat(if true { u32::MAX } else { 0 }), v39);
								(v77, v78, v79, v80) = (v72, v71, v99, v103);
								break 'b13;
							} else {
								(v77, v78, v79, v80) = (v72, v71, v38, v39);
								break 'b13;
							}
						} else {
							(v77, v78, v79, v80) = (v60, v59, v38, v39);
							break 'b13;
						}
					}
					v81 = bic_r(v51, v77);
					v82 = any(&v81);
					if v82 {
						v106 = bsl_r(v81, add_r(v35, splat(1u32 as u32)), v35);
						(v34, v35, v36, v37, v38, v39) = (v81, v106, v78, v77, v79, v80);
						continue 'l1;
					} else {
						(v42, v43, v44, v45) = (v77, v79, v78, v80);
						break 'b6;
					}
				} else {
					(v42, v43, v44, v45) = (v37, v38, v36, v39);
					break 'b6;
				}
			} else {
				(v42, v43, v44, v45) = (v37, v38, v36, v39);
				break 'b6;
			}
		}
		'b16: {
			v46 = bic_r(v4, v42);
			v47 = any(&v46);
			if v47 {
				v109 = v43;
				v110 = and_r(v46, v109);
				v111 = bsl_r(v110, splat(if false { u32::MAX } else { 0 }), v44);
				v112 = orr_r(v42, v110);
				v113 = bic_r(v46, v112);
				v114 = any(&v113);
				if v114 {
					v120 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
					v123 = eq64(v30, splat64(((v120 as i64)) as u64));
					v124 = and_r(v113, v123);
					v126 = bsl_r(v124, ceq_r(v45, R([vdupq_n_u32(0); 2])), v111);
					v127 = orr_r(v112, v124);
					v128 = bic_r(v113, v127);
					v129 = any(&v128);
					if v129 {
						'b28: {
							v133 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
							v135 = eq64(v30, splat64(((v133 as i64)) as u64));
							v136 = v135;
							v137 = bic_r(v128, v136);
							v138 = any(&v137);
							if v138 {
								'b31: {
									v141 = ceq_r(a7, R([vdupq_n_u32(0); 2]));
									v142 = and_r(v45, v141);
									v144 = and_r(v142, ceq_r(a8, R([vdupq_n_u32(0); 2])));
									v145 = v144;
									v146 = bic_r(v137, v145);
									v147 = any(&v146);
									if v147 {
										'b34: {
											v153 = v141;
											v154 = and_r(v146, v153);
											v155 = any(&v154);
											if v155 {
												'b35: {
													v162 = eq64(v31, a9);
													v163 = v162;
													v164 = bic_r(v154, v163);
													v165 = any(&v164);
													if v165 {
														v171 = i4b3dc9f12323fad2(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v164, a0, v31);
														v172 = bsl_r(v164, v171, v162);
														v175 = v172;
														break 'b35;
													} else {
														v175 = v162;
														break 'b35;
													}
												}
												v176 = bsl_r(v154, v175, v141);
												v168 = v176;
												break 'b34;
											} else {
												v168 = v141;
												break 'b34;
											}
										}
										v169 = bsl_r(v146, v168, v144);
										v158 = v169;
										break 'b31;
									} else {
										v158 = v144;
										break 'b31;
									}
								}
								v160 = bsl_r(v137, ceq_r(v158, R([vdupq_n_u32(0); 2])), v135);
								v150 = v160;
								break 'b28;
							} else {
								v150 = v135;
								break 'b28;
							}
						}
						v151 = bsl_r(v128, v150, v126);
						v117 = v151;
						break 'b16;
					} else {
						v117 = v126;
						break 'b16;
					}
				} else {
					v117 = v111;
					break 'b16;
				}
			} else {
				v117 = v44;
				break 'b16;
			}
		}
		return v117;
	}
}

/// `sk_few_add`, called.
pub(super) unsafe fn i532cca096e2956d4(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: i64) -> R<2> {
	let mut v4: R<2>;
	let mut v9: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v28: R<4>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v37: u64;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v71: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v73: R<2>;
	let mut v63: R<2>;
	let mut v76: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v92: R<2>;
	v4 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v14 = false;
	(v17, v18, v19, v20) = (v4, splat(0u32 as u32), splat(if v14 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v28 = cat_w(v18, R([vdupq_n_u32(0); 2]));
				v30 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				v32 = lt64(v28, splat64(v30 as u64));
				v33 = and_r(v17, v32);
				v34 = any(&v33);
				if v34 {
					'b11: {
						v37 = a0.wrapping_add(1360u64);
						v40 = add64(splat64(v37 as u64), mul64(cat_w(v18, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
						v42 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v33, v18), 16);
						v44 = eq64(v42, a1);
						v45 = and_r(v33, v44);
						v46 = any(&v45);
						if v46 {
							v49 = add64(v40, splat64(8u64 as u64));
							v50 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v45, v18), 16);
							{ let i = words2(v18); stj_u64(v45, add64(v50, splat64(a2 as u64)), |j| ((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v53 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v19);
							v54 = orr_r(v20, v45);
							(v57, v58) = (v54, v53);
							break 'b11;
						} else {
							(v57, v58) = (v20, v19);
							break 'b11;
						}
					}
					v59 = bic_r(v33, v57);
					v60 = any(&v59);
					if v60 {
						v63 = bsl_r(v59, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v59, v63, v58, v57);
						continue 'l1;
					} else {
						(v23, v24) = (v57, v58);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		'b14: {
			v25 = bic_r(v4, v23);
			v26 = any(&v25);
			if v26 {
				v66 = a0.wrapping_add(16u64);
				v67 = (((v66 as u64)) as *const u64).read_unaligned();
				if ((v67 == 64u64)) {
					v73 = bsl_r(v25, splat(if false { u32::MAX } else { 0 }), v24);
					v71 = v73;
					break 'b14;
				} else {
					if v26 {
						v76 = a0.wrapping_add(1360u64);
						v77 = (((v66 as u64)) as *const u64).read_unaligned();
						(((v76.wrapping_add((((v77 as u64)).wrapping_mul(16u64))).wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((l64(a1)[last(&v25)] as i64));
						v83 = (((v66 as u64)) as *const u64).read_unaligned();
						(((v76.wrapping_add((((v83 as u64)).wrapping_mul(16u64))).wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(a2);
						v89 = (((v66 as u64)) as *const u64).read_unaligned();
						(((v66 as u64)) as *mut u64).write_unaligned(v89.wrapping_add(1u64));
						v92 = bsl_r(v25, splat(if true { u32::MAX } else { 0 }), v24);
						v71 = v92;
						break 'b14;
					} else {
						v71 = v24;
						break 'b14;
					}
				}
			} else {
				v71 = v24;
				break 'b14;
			}
		}
		return v71;
	}
}

/// `bloom_word_at`, called.
pub(super) unsafe fn i533d68bcdc301aad(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	v2 = k;
	v10 = i909392f6eb458546(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words2(a3); let w1 = words2(splat(a2 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])));
	v12 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10));
	v15 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v12), 1);
	v16 = lo::<2, 4>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v16), 1);
	v26 = lo::<2, 4>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words2(a3); let w1 = words2(splat(a2 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
}

/// `span_set`, called.
pub(super) unsafe fn i53410e3ed883f9be(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: u32) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v23: i64;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 2]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), v13);
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<2, 4>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	{ let i = words2(a1); stj_u32(v0, v29, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v31 = add_r(a1, splat(4u32 as u32));
	{ let i = words2(v31); stj_u32(v0, a3, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `ch_first2`, called.
pub(super) unsafe fn i5361e569d85499a7(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v19: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<2>;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v19 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v11 = fla(cx.fp as u64 + 6400, 368);
			v12 = fla(cx.fp as u64 + 18176, 368);
			i01dfe16b667c1dbf(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, a0, a1, 0u32, a2, 1u32, a3);
			v14 = fla(cx.fp as u64 + 61440, 368);
			cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v0, 368);
			cpy(at((cx.fp as u64 + 6400), iota(0), 368), at((cx.fp as u64 + 18176), iota(0), 368), &v0, 368);
			v17 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v11);
			v19 = v17;
			break 'b3;
		}
	}
	return v19;
}

