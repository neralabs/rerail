//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_semi_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafba7c156e60995a(cx: Cx) {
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
	i543030f0c7b281d8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafd63c17e49f1707(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v22: R<1>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v12 = add64(a0, splat64(8u64 as u64));
			v13 = lda_u64(v12, v0);
			v14 = add64(a0, splat64(32u64 as u64));
			v15 = lda_u64(v12, v0);
			v16 = id6c49d9ece9749b6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v13, v14, v15, a1);
			v18 = ceq_r(v16, splat(4294967295u32 as u32));
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, v16, splat(4294967295u32 as u32));
			v24 = v20;
			break 'b3;
		} else {
			v22 = ie49a829aefd06bca(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v24 = v22;
			break 'b3;
		}
	}
	return v24;
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafe9a0acf062b7f4(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v9: R<1>;
	let mut v11: u32;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v67: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<2>;
	let mut v147: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v179: R<1>;
	let mut v161: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v225: R<1>;
	let mut v229: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v23 = (l64(a0)[first(&v4)] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = cat_w(a3, R([vdupq_n_u32(0); 1]));
				v31 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
				v33 = add64(shrv64(v29, and_r(lo::<1, 2>(v31), splat(63))), splat64(1u64 as u64));
				v34 = { let w0 = l64(v33); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
				v36 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v34)));
				v42 = sub64(v29, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v36, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v31), splat(63))));
				v43 = add_r(a2, v36);
				v44 = (18446744073709551614u64 as u32);
				v45 = add_r(v43, splat(v44 as u32));
				v46 = and_r(v45, splat(63u32 as u32));
				v49 = lo::<1, 2>(shrv64(v42, and_r(lo::<1, 2>(cat_w(v46, R([vdupq_n_u32(0); 1]))), splat(63))));
				v51 = add_r(R(core::array::from_fn(|r| vshlq_u32(v36.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v49);
				v53 = clt_r(v46, splat(32u32 as u32));
				v54 = bic_r(v4, v53);
				v57 = bsl_r(v54, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v45, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
				v59 = add_r(v57, splat(((18446744073709551615u64 as u32)) as u32));
				v61 = and_r((lo::<1, 2>(v42)), v59);
				v67 = lda_u64(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v51.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
				v72 = cne_r(and_r(ne64(and_r(v67, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v73 = and_r(v4, v72);
				v74 = bic_r(v4, v72);
				v75 = any(&v73);
				if v75 {
					v84 = ie2f4c9184b0915db(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v73, a0, add_r(a1, and_r((lo::<1, 2>(v67)), splat(v44 as u32))), v61);
					v85 = bsl_w(v73, v84, splat64(0u64 as u64));
					v88 = v85;
					break 'b6;
				} else {
					v88 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v89 = any(&v74);
			if v89 {
				'b13: {
					v93 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v74);
					v94 = id5bdd3a5f0dd8bc6(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v74, a0, a1, a2, a3);
					v95 = bsl_r(v74, v94, splat(0u32 as u32));
					v99 = cne_r(and_r(ceq_r(v93, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
					v100 = and_r(v74, v99);
					v101 = bic_r(v74, v99);
					v102 = any(&v100);
					if v102 {
						'b16: {
							v107 = lda_u32(add64(a0, cat_w(v95, R([vdupq_n_u32(0); 1]))), v100);
							v108 = bsl_r(v100, v107, splat(0u32 as u32));
							v110 = bsl_w(v100, cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
							v114 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v100);
							v115 = bsl_r(v100, v114, splat(0u32 as u32));
							v119 = cne_r(and_r(ceq_r(v115, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
							v120 = and_r(v100, v119);
							v121 = bic_r(v100, v119);
							v122 = bsl_w(v120, v110, splat64(0u64 as u64));
							v123 = any(&v121);
							if v123 {
								'b19: {
									v137 = cne_r(and_r(ceq_r(v115, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
									v138 = and_r(v121, v137);
									v139 = bic_r(v121, v137);
									v142 = bsl_w(v138, sx64(v108), splat64(0u64 as u64));
									v143 = any(&v139);
									if v143 {
										'b21: {
											v153 = bsl_r(v139, add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v115.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
											v156 = lda_u32(add64(a0, cat_w(v153, R([vdupq_n_u32(0); 1]))), v139);
											v157 = bsl_r(v139, v156, splat(0u32 as u32));
											if v143 {
												(v163, v164, v165, v166, v167, v168, v169, v170) = (v139, splat(0u32 as u32), v157, splat(v11 as u32), splat(v11 as u32), splat(v11 as u32), splat(0u32 as u32), v9);
												'l20: loop {
													'b26: {
														v174 = cne_r(and_r(clt_r(v164, v165), splat(1)), splat((0i64 as i32) as u32));
														v175 = and_r(v163, v174);
														v176 = bic_r(v163, v174);
														v177 = any(&v175);
														if v177 {
															v185 = add_r(v164, R(core::array::from_fn(|r| vshlq_u32(sub_r(v165, v164).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
															v187 = bsl_r(v175, R(core::array::from_fn(|r| vshlq_u32(v185.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v166);
															v192 = lda_u32(add64(a0, cat_w(add_r(add_r(v153, v187), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v175);
															v194 = and_r(cle_r(v192, a3), splat(1));
															v195 = add_r(v185, splat(1u32 as u32));
															v197 = cne_r(v194, splat((0i64 as i32) as u32));
															v198 = and_r(v175, v197);
															v199 = bic_r(v175, v197);
															v201 = bsl_r(v199, v164, bsl_r(v198, v195, v167));
															v203 = bsl_r(v199, v185, bsl_r(v198, v165, v168));
															v204 = bsl_r(v175, v201, v164);
															v205 = bsl_r(v175, v203, v165);
															(v208, v209, v210, v211, v212) = (v204, v205, v187, v201, v203);
															break 'b26;
														} else {
															(v208, v209, v210, v211, v212) = (v164, v165, v166, v167, v168);
															break 'b26;
														}
													}
													v213 = bsl_r(v176, v208, v169);
													v214 = orr_r(v170, v176);
													v215 = bic_r(v163, v214);
													v216 = any(&v215);
													if v216 {
														(v163, v164, v165, v166, v167, v168, v169, v170) = (v215, v208, v209, v210, v211, v212, v213, v214);
														continue 'l20;
													} else {
														v179 = v213;
														break 'b21;
													}
												}
											} else {
												v179 = splat(0u32 as u32);
												break 'b21;
											}
										}
										if v143 {
											v225 = lda_u32(add64(a0, cat_w(add_r(add_r(v153, R(core::array::from_fn(|r| vshlq_u32(v179.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v139);
											v229 = bsl_w(v139, orr_r(shl64(cat_w(v225, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v110), v142);
											v160 = v229;
											break 'b19;
										} else {
											v160 = v142;
											break 'b19;
										}
									} else {
										v160 = v142;
										break 'b19;
									}
								}
								v161 = bsl_w(v121, v160, v122);
								v146 = v161;
								break 'b16;
							} else {
								v146 = v122;
								break 'b16;
							}
						}
						v147 = bsl_w(v100, v146, splat64(0u64 as u64));
						v126 = v147;
						break 'b13;
					} else {
						v126 = splat64(0u64 as u64);
						break 'b13;
					}
				}
				v129 = lda_u64(add64(a0, cat_w(v95, R([vdupq_n_u32(0); 1]))), v101);
				v131 = bsl_w(v74, bsl_w(v101, v129, v126), v88);
				v79 = v131;
				break 'b5;
			} else {
				v79 = v88;
				break 'b5;
			}
		} else {
			v77 = i091d945ca3701af2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v23, a1, a2, a3);
			v79 = v77;
			break 'b5;
		}
	}
	return v79;
}

/// `seq_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib026a6c4a4302455(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u32).read_unaligned();
		v9 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v10 = iaed5127eb7a2c957(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, a0, a1, a2);
		if ((v7 == 0u32)) {
			v14 = i798ff598aec17a84(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, a0, a1, a2, ((v9 >= 3u32)));
			v15 = i3111462fb6eaa0d4(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, v9, v10, v14);
			v18 = v15;
			break 'b3;
		} else {
			v18 = v10;
			break 'b3;
		}
	}
	return v18;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0a1e1aa1f768694(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v41: u64;
	let mut v47: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	'b3: {
		v0 = k;
		v13 = 8u32.wrapping_mul(a3);
		v19 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v21 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v19 as u32)));
		v27 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v33 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v35 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v33 as u32)));
		v41 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v47 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v53 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v13.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
		v55 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v53 as u32)));
		v56 = fla(cx.fp as u64 + 6400, 168);
		v58 = splat(if ((v21 == v21)) { u32::MAX } else { 0 });
		v59 = bic_r(v0, v58);
		v61 = splat(if ((v35 == v35)) { u32::MAX } else { 0 });
		v62 = bic_r(v0, v61);
		v63 = orr_r(v59, v62);
		v65 = splat(if ((v55 == v55)) { u32::MAX } else { 0 });
		v66 = bic_r(v0, v65);
		v67 = orr_r(v63, v66);
		v68 = any(&v67);
		if v68 {
			i197c7adfb14b000c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, splat64(v21 as u64), splat64(v27 as u64), splat64(v35 as u64), splat64(v41 as u64), splat64(v47 as u64), splat64(v55 as u64), splat64(a2 as u64));
			v71 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		} else {
			i89f9951de7b9490f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v21, v27, v35, v41, v47, v55, a2);
			v75 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		}
	}
	v78 = fla(cx.fp as u64 + 11776, 168);
	cpy(at((cx.fp as u64 + 11776), iota(0), 168), at((cx.fp as u64 + 6400), iota(0), 168), &v0, 168);
	return ;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0a2f7288b67bcf2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i2c2787a3664a3cef(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = id0a0979a90ef3934(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `wv_run_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0b06d8304c1402d(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: u32, a6: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v15: bool;
	let mut v24: i32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v133: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	'b5: {
		v3 = k;
		v15 = false;
		v24 = 0i32;
		v26 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v29 = a0.wrapping_add(208u64);
		v30 = fla(cx.fp as u64 + 13312, 48);
		cpy(at((cx.fp as u64 + 13312), iota(0), 48), [(v29 as u64); 8], &v3, 48);
		v32 = fla(cx.fp as u64 + 13356, 48);
		v33 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
		v34 = ceq_r(v33, splat(2u32 as u32));
		v35 = v34;
		v36 = and_r(v3, v35);
		v37 = fla(cx.fp as u64 + 13348, 48);
		v38 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 48);
		v40 = and_r(v34, ceq_r(v38, splat(1u32 as u32)));
		v41 = v40;
		v42 = and_r(v3, v41);
		v43 = fla(cx.fp as u64 + 13344, 48);
		v44 = ld_u32(((cx.fp as u64 + 13344)) as *const u8, iota(0), 48);
		v47 = and_r(v40, cne_r(v44, splat(0u32 as u32)));
		v48 = and_r(v3, v47);
		v49 = bic_r(v3, v48);
		v50 = any(&v49);
		if v50 {
			v52 = fla(cx.fp as u64 + 10496, 4);
			{ let i = words1(iota(0)); stj_u32(v49, splat(0u32 as u32), |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v54 = i7d947723b8842a62(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v49, splat64(a0 as u64), a1, a2, v52);
			v56 = ceq_r(v54, splat(4294967295u32 as u32));
			v57 = and_r(v49, v56);
			v58 = orr_r(v48, v57);
			v59 = bic_r(v49, v58);
			v60 = any(&v59);
			if v60 {
				v65 = fla(cx.fp as u64 + 18944, 48);
				cpy(at((cx.fp as u64 + 18944), iota(0), 48), [(v29 as u64); 8], &v59, 48);
				v67 = ld_u64(((cx.fp as u64 + 18944)) as *const u8, iota(0), 48);
				v68 = fla(cx.fp as u64 + 18968, 48);
				v69 = ld_u32(((cx.fp as u64 + 18968)) as *const u8, iota(0), 48);
				v74 = lda_u32(add64(v67, mul64(cat_w(add_r(v69, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
				v75 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v59, a0, v74);
				v77 = lda_u32(add64(v75, splat64(344u64 as u64)), v59);
				v78 = sub_r(v77, splat(1u32 as u32));
				v79 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v59, a0);
				v82 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v59, v54), 1);
				(v85, v86, v87, v88, v89, v90, v91) = (v59, v82, splat(v24 as u32), v58, splat(if v15 { u32::MAX } else { 0 }), splat(a6 as u32), splat(a6 as u32));
				'l6: loop {
					'b11: {
						v92 = any(&v85);
						if v92 {
							v101 = cne_r(v86, splat(0u32 as u32));
							v102 = and_r(v85, v101);
							v103 = any(&v102);
							if v103 {
								'b16: {
									v106 = sub_r(v86, splat(1u32 as u32));
									v107 = i86009055df2966fa(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v102, splat64(a0 as u64), a1, v75, v106);
									v108 = v107;
									v109 = and_r(v102, v108);
									v110 = any(&v109);
									if v110 {
										if ((v79 != 0u64)) {
											{ let b = bits(&v109); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v79.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
											break 'b16;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
								'b21: {
									v117 = lda_u64(add64(v75, splat64(600u64 as u64)), v102);
									v118 = mul_r(splat(4u32 as u32), v106);
									v123 = lda_u32(add64(v75, add64(v117, cat_w(v118, R([vdupq_n_u32(0); 1])))), v102);
									v124 = bsl_r(v102, v123, v87);
									v126 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v124.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v127 = and_r(v102, v126);
									v128 = bic_r(v102, v127);
									v129 = bic_r(v128, v88);
									v130 = any(&v129);
									if v130 {
										'b22: {
											cpy(at((cx.fp as u64 + 13312), iota(0), 48), [(v29 as u64); 8], &v129, 48);
											v137 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
											v138 = ceq_r(v137, splat(4u32 as u32));
											v139 = v138;
											v140 = and_r(v129, v139);
											v141 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 48);
											v144 = bsl_r(v129, and_r(v138, ceq_r(v141, splat(1u32 as u32))), v89);
											v145 = v144;
											v146 = and_r(v129, v145);
											v147 = any(&v146);
											if v147 {
												v157 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v146, v75, v106, v78);
												v160 = bsl_r(v146, lt64s(splat64(((v28 as i64)) as u64), v157), v144);
												v163 = v160;
												break 'b22;
											} else {
												v163 = v144;
												break 'b22;
											}
										}
										v164 = v163;
										v165 = and_r(v129, v164);
										v166 = orr_r(v127, v165);
										v167 = bic_r(v129, v166);
										v168 = bic_r(v167, v88);
										v169 = any(&v168);
										if v169 {
											v171 = i4f4d7e2d0469adf5(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v168, splat64(a0 as u64), a1, v75, v106);
											v173 = ceq_r(v171, R([vdupq_n_u32(0); 1]));
											v174 = and_r(v168, v173);
											v175 = orr_r(v166, v174);
											v176 = bic_r(v168, v175);
											v177 = bic_r(v176, v88);
											v178 = any(&v177);
											if v178 {
												v182 = ic7091ad1c0178732(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v177, splat64(a0 as u64), a1, orr_r(v106, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), splat64(a4 as u64), splat(a5 as u32), v90);
												v183 = bsl_r(v177, v182, v90);
												if a3 {
													v186 = bsl_r(v177, v182, v91);
													v187 = orr_r(v88, v177);
													(v150, v151, v152, v153) = (v187, v144, v183, v186);
													break 'b21;
												} else {
													(v150, v151, v152, v153) = (v88, v144, v183, v91);
													break 'b21;
												}
											} else {
												(v150, v151, v152, v153) = (v88, v144, v90, v91);
												break 'b21;
											}
										} else {
											(v150, v151, v152, v153) = (v88, v144, v90, v91);
											break 'b21;
										}
									} else {
										(v150, v151, v152, v153) = (v88, v89, v90, v91);
										break 'b21;
									}
								}
								v154 = bic_r(v102, v150);
								v155 = any(&v154);
								if v155 {
									v190 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 10496)) as *const u32).add(8 * r))));
									v191 = add_r(v190, v118);
									v194 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v154, v191), 1);
									v195 = bsl_r(v154, v194, v86);
									(v85, v86, v87, v88, v89, v90, v91) = (v154, v195, v124, v150, v151, v152, v153);
									continue 'l6;
								} else {
									(v94, v95, v96) = (v150, v152, v153);
									break 'b11;
								}
							} else {
								(v94, v95, v96) = (v88, v90, v91);
								break 'b11;
							}
						} else {
							(v94, v95, v96) = (v88, v90, v91);
							break 'b11;
						}
					}
					v97 = bic_r(v59, v94);
					v98 = bsl_r(v97, v95, v96);
					v63 = v98;
					break 'b5;
				}
			} else {
				v63 = splat(a6 as u32);
				break 'b5;
			}
		} else {
			v63 = splat(a6 as u32);
			break 'b5;
		}
	}
	return v63;
}

/// `consolidate_ranks_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0b089a441cd0972(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v150 = ief59ecc29770b537(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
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
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `state_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib163d43744adc9e9(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = i5bf3224fdbe5ee68(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
	v10 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, splat(a2 as u32), a3);
	return v10;
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1894d16cb252144(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v25: u32;
	let mut v31: u32;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v49: u32;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v101: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v106: u32;
	let mut v110: u32;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: R<2>;
	let mut v180: R<1>;
	let mut v183: u64;
	let mut v190: u64;
	let mut v188: u64;
	'b3: {
		v5 = k;
		v13 = 0u32;
		v15 = 0u64;
		v25 = 4u32.wrapping_mul(a3);
		v31 = (((a1.wrapping_add((((44u32.wrapping_add(v25).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = (((a1.wrapping_add((((60u32.wrapping_add(v25).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v39 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
		v40 = i92baad7e19270434(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v37, v39, 4u32);
		v41 = lo::<1, 2>(v40);
		v43 = i92baad7e19270434(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v37, add_r(v39, splat(4u32 as u32)), 4u32);
		v44 = lo::<1, 2>(v43);
		v49 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v52 = sub_r(splat(v49.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v39);
		v54 = clt_r(splat(4u32 as u32), v52);
		v55 = bic_r(v5, v54);
		v56 = bsl_r(v55, v52, splat(4u32 as u32));
		v58 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
		v60 = ceq_r(v58, splat(0u32 as u32));
		v61 = bic_r(v5, v60);
		v62 = any(&v61);
		if v62 {
			v66 = add_r(v41, mul_r(splat(2u32 as u32), sub_r(v58, splat(1u32 as u32))));
			v68 = clt_r(v66, v44);
			v69 = bic_r(v61, v68);
			v71 = i92baad7e19270434(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v61, a0, v31, bsl_r(v69, v44, v66), 2u32);
			v73 = bsl_r(v61, (lo::<1, 2>(v71)), splat(0u32 as u32));
			v76 = v73;
			break 'b3;
		} else {
			v76 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v78 = add_r(v41, mul_r(splat(2u32 as u32), v58));
	v80 = clt_r(v78, v44);
	v81 = bic_r(v5, v80);
	v83 = i92baad7e19270434(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v31, bsl_r(v81, v44, v78), 2u32);
	v84 = lo::<1, 2>(v83);
	v86 = add_r(v41, mul_r(splat(2u32 as u32), v56));
	v89 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
	(v91, v92, v93, v94, v95, v96, v97, v98) = (v5, v76, splat(v13 as u32), splat(v13 as u32), splat64(v15 as u64), splat64(v15 as u64), splat(v13 as u32), v76);
	'l4: loop {
		'b9: {
			v99 = any(&v91);
			if v99 {
				v131 = clt_r(v92, v84);
				v132 = and_r(v91, v131);
				v133 = any(&v132);
				if v133 {
					v136 = add_r(v86, v92);
					v138 = clt_r(v136, v44);
					v139 = and_r(v132, v138);
					v140 = bic_r(v132, v138);
					v142 = bsl_r(v140, v44, bsl_r(v139, v136, v93));
					v143 = bsl_r(v132, v142, v94);
					v144 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v132, splat64(a0 as u64), splat(v31 as u32), v143, 8u32);
					v145 = bsl_w(v132, v144, v95);
					v146 = orr_r(v145, splat64(9259542123273814144u64 as u64));
					v149 = sub64(v146, and_r(v89, splat64(((!9259542123273814144u64)) as u64)));
					v151 = and_r(mvn_r(v145), v89);
					v153 = mvn_r(eor_r(v145, v89));
					v157 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v151, and_r(v153, mvn_r(v149))));
					v158 = sub_r(v84, v92);
					v160 = cge_r(v158, splat(8u32 as u32));
					v161 = and_r(v132, v160);
					v162 = bic_r(v132, v160);
					v163 = bsl_w(v161, v157, v96);
					v169 = bsl_w(v162, and_r(v157, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v158), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v163);
					v171 = v169;
					v172 = { let w0 = l64(v171); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
					v174 = bsl_r(v132, (lo::<1, 2>(v172)), v97);
					v176 = bsl_r(v132, add_r(v98, v174), v98);
					if v133 {
						v180 = bsl_r(v132, add_r(v92, splat(8u32 as u32)), v92);
						(v91, v92, v93, v94, v95, v96, v97, v98) = (v132, v180, v142, v143, v145, v169, v174, v176);
						continue 'l4;
					} else {
						v101 = v176;
						break 'b9;
					}
				} else {
					v101 = v98;
					break 'b9;
				}
			} else {
				v101 = v98;
				break 'b9;
			}
		}
		'b14: {
			v106 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = (v106.wrapping_shr(((v25.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
			v113 = add_r(v41, mul_r(splat(2u32 as u32), sub_r(v56, splat(1u32 as u32))));
			v115 = clt_r(v113, v44);
			v116 = bic_r(v5, v115);
			v118 = i92baad7e19270434(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v31, bsl_r(v116, v44, v113), 2u32);
			v120 = add_r(v86, (lo::<1, 2>(v118)));
			v122 = add_r(v120, mul_r(v101, splat(v110 as u32)));
			v124 = clt_r(v122, v44);
			v125 = bic_r(v5, v124);
			v127 = i92baad7e19270434(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v31, bsl_r(v125, v44, v122), 8u32);
			if ((v110 >= 8u32)) {
				v183 = (!0u64);
				v190 = v183;
				break 'b14;
			} else {
				v188 = 1u64.wrapping_shl(((v110.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
				v190 = v188;
				break 'b14;
			}
		}
		return and_r(v127, splat64(v190 as u64));
	}
}

/// `po_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1d21b8fc2cf8046(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v15: i64;
	let mut v17: i64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v17 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v19 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v20 = ib94d2d4cbda3e331(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v15, v17, a2);
		v21 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a0, v19, v20, 2u32);
		v22 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a0, v19, v20, 3u32);
		v23 = icd3be6a131765575(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v15, v17, v21, v22, a3);
		(((a4 as u64)) as *mut i64).write_unaligned((0i64 as i64));
		v26 = ceq_r(v23, splat(4294967295u32 as u32));
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v32 = ia53520c27e7a9891(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v28, a0, v15, cat_w(v23, R([vdupq_n_u32(0); 1])), a4);
			v33 = bsl_r(v28, v32, splat(0u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `wv_pcol`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1d2db8de73b725e(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: u32;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v62: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v98: R<1>;
	'b5: {
		v0 = k;
		v5 = 0u32;
		v15 = (l64(a0)[first(&v0)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(260u64 as u64));
			v22 = lda_u32(v21, v0);
			v24 = ceq_r(v22, splat(4294967295u32 as u32));
			v25 = and_r(v0, v24);
			v26 = bic_r(v0, v25);
			v27 = any(&v26);
			if v27 {
				(v35, v36, v37, v38, v39, v40) = (v26, splat(0u32 as u32), splat(v5 as u32), splat(v5 as u32), splat(4294967295u32 as u32), v25);
				'l6: loop {
					'b11: {
						v41 = any(&v35);
						if v41 {
							v48 = add64(a0, splat64(176u64 as u64));
							v49 = lda_u64(v48, v35);
							v50 = lda_u32(v21, v35);
							v54 = lda_u32(add64(v49, cat_w(add_r(v50, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
							v55 = bsl_r(v35, v54, v37);
							v57 = clt_r(v36, v55);
							v58 = and_r(v35, v57);
							v59 = any(&v58);
							if v59 {
								v62 = lda_u32(v21, v58);
								v67 = bsl_r(v58, add_r(v62, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v36)))), v38);
								v68 = lda_u64(v48, v58);
								v72 = lda_u32(add64(v68, cat_w(add_r(v67, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v58);
								v73 = lda_u64(v48, v58);
								v76 = lda_u32(add64(v73, cat_w(v67, R([vdupq_n_u32(0); 1]))), v58);
								v77 = ceq_r(v76, splat(2u32 as u32));
								v78 = v77;
								v79 = and_r(v58, v78);
								v80 = and_r(v72, splat(255u32 as u32));
								v82 = lda_u32(add64(a0, splat64(276u64 as u64)), v79);
								v84 = and_r(v77, ceq_r(v80, v82));
								v89 = and_r(v84, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v72.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(a1 as u32)));
								v90 = and_r(v58, v89);
								v91 = bsl_r(v90, v36, v39);
								v92 = orr_r(v40, v90);
								v93 = bic_r(v58, v92);
								v94 = any(&v93);
								if v94 {
									v98 = bsl_r(v93, add_r(v36, splat(1u32 as u32)), v36);
									(v35, v36, v37, v38, v39, v40) = (v93, v98, v55, v67, v91, v92);
									continue 'l6;
								} else {
									(v43, v44) = (v92, v91);
									break 'b11;
								}
							} else {
								(v43, v44) = (v40, v39);
								break 'b11;
							}
						} else {
							(v43, v44) = (v40, v39);
							break 'b11;
						}
					}
					v45 = bic_r(v26, v43);
					v46 = bsl_r(v45, splat(4294967295u32 as u32), v44);
					v31 = v46;
					break 'b5;
				}
			} else {
				v31 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v29 = ifb110aca4537d29b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1);
			v31 = splat(v29 as u32);
			break 'b5;
		}
	}
	return v31;
}

/// `k0_shape`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1e39d516861d558(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v67: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v69: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v164: R<1>;
	let mut v180: R<1>;
	let mut v181: u32;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: R<2>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v235: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v355: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v357: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v372: R<1>;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v303: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v395: R<1>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v35 = (l64(a0)[first(&v3)] as u64);
		v37 = eq64(a0, splat64(v35 as u64));
		v38 = bic_r(v3, v37);
		v39 = (l64(a1)[first(&v3)] as u64);
		v41 = eq64(a1, splat64(v39 as u64));
		v42 = bic_r(v3, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a3)[first(&v3)] as u64);
		v46 = eq64(a3, splat64(v44 as u64));
		v47 = bic_r(v3, v46);
		v48 = orr_r(v43, v47);
		v49 = any(&v48);
		if v49 {
			v52 = lda_u32(add64(a0, splat64(236u64 as u64)), v3);
			(v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v3, v52, splat(v10 as u32), splat(v10 as u32), v8, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v67 = any(&v58);
					if v67 {
						v76 = cgt_r(v59, splat(0u32 as u32));
						v77 = and_r(v58, v76);
						v78 = any(&v77);
						if v78 {
							'b16: {
								v81 = add64(a0, splat64(224u64 as u64));
								v82 = lda_u64(v81, v77);
								v83 = add64(a0, splat64(232u64 as u64));
								v84 = lda_u32(v83, v77);
								v88 = bsl_r(v77, add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v84, splat(1u32 as u32)))), v60);
								v89 = lda_u64(v81, v77);
								v90 = lda_u32(v83, v77);
								v95 = lda_u32(add64(v89, cat_w(add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v90)), R([vdupq_n_u32(0); 1]))), v77);
								v96 = bsl_r(v77, v95, v61);
								v98 = add_r(v88, mul_r(splat(36u32 as u32), v96));
								v99 = sub_r(v59, splat(1u32 as u32));
								v100 = mul_r(splat(2u32 as u32), v99);
								v106 = lda_u32(add64(v82, cat_w(add_r(v98, mul_r(splat(4u32 as u32), add_r(v100, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v77);
								v108 = lda_u32(add64(a0, splat64(240u64 as u64)), v77);
								v110 = cne_r(v106, v108);
								v111 = and_r(v77, v110);
								v112 = orr_r(v62, v111);
								v113 = bic_r(v77, v112);
								v114 = any(&v113);
								if v114 {
									v117 = lda_u64(v81, v113);
									v118 = lda_u32(v83, v113);
									v122 = bsl_r(v113, add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v118, splat(1u32 as u32)))), v63);
									v123 = lda_u64(v81, v113);
									v124 = lda_u32(v83, v113);
									v129 = lda_u32(add64(v123, cat_w(add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v124)), R([vdupq_n_u32(0); 1]))), v113);
									v130 = bsl_r(v113, v129, v64);
									v132 = add_r(v122, mul_r(splat(36u32 as u32), v130));
									v138 = lda_u32(add64(v117, cat_w(add_r(v132, mul_r(splat(4u32 as u32), add_r(v100, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v113);
									v139 = ifeeef3cd204cee70(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v113, a0, v138);
									v140 = v139;
									v141 = and_r(v113, v140);
									v142 = bic_r(v113, v141);
									v143 = any(&v142);
									if v143 {
										v154 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v142, a0, v138);
										v156 = bsl_r(v142, and_r(v154, splat(65535u32 as u32)), v65);
										v158 = ceq_r(v156, splat(21u32 as u32));
										v159 = and_r(v142, v158);
										v160 = bsl_r(v159, v138, v66);
										v161 = orr_r(v112, v142);
										(v146, v147, v148, v149, v150) = (v161, v122, v130, v156, v160);
										break 'b16;
									} else {
										(v146, v147, v148, v149, v150) = (v112, v122, v130, v65, v66);
										break 'b16;
									}
								} else {
									(v146, v147, v148, v149, v150) = (v112, v63, v64, v65, v66);
									break 'b16;
								}
							}
							v151 = bic_r(v77, v146);
							v152 = any(&v151);
							if v152 {
								v164 = bsl_r(v151, v99, v59);
								(v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v151, v164, v88, v96, v146, v147, v148, v149, v150);
								continue 'l3;
							} else {
								v69 = v150;
								break 'b9;
							}
						} else {
							v69 = v66;
							break 'b9;
						}
					} else {
						v69 = v66;
						break 'b9;
					}
				}
				'b17: {
					v71 = ceq_r(v69, splat(4294967295u32 as u32));
					v72 = bic_r(v3, v71);
					v73 = any(&v72);
					if v73 {
						v167 = icd80f968e08dc288(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v72, a0, v69, 26u32);
						v168 = bsl_r(v72, v167, splat(4294967295u32 as u32));
						v171 = v168;
						break 'b17;
					} else {
						v171 = splat(4294967295u32 as u32);
						break 'b17;
					}
				}
				'b22: {
					v173 = ceq_r(v171, splat(4294967295u32 as u32));
					v174 = and_r(v3, v173);
					v175 = any(&v174);
					if v175 {
						sta_u32(a3, v174, a2);
						(v180, v181) = (v174, 14u32);
						break 'b22;
					} else {
						(v180, v181) = (v8, v10);
						break 'b22;
					}
				}
				v182 = bic_r(v3, v180);
				v183 = any(&v182);
				if v183 {
					v185 = fla(cx.fp as u64 + 1536, 8);
					v186 = ie537adcb54630034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v182, a0, v171, v185, a3);
					v188 = cne_r(v186, splat(4294967295u32 as u32));
					v189 = and_r(v182, v188);
					v190 = bsl_r(v189, v186, splat(v181 as u32));
					v191 = orr_r(v180, v189);
					v192 = bic_r(v182, v191);
					v193 = any(&v192);
					if v193 {
						v196 = add64(a0, splat64(8u64 as u64));
						v197 = lda_u64(v196, v192);
						v198 = add64(a0, splat64(32u64 as u64));
						v199 = lda_u64(v196, v192);
						v200 = if3649891c73247cb(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v192, v197, v198, v199, a2);
						(v203, v204, v205, v206, v207, v208, v209, v210, v211) = (v192, v200, splat(v10 as u32), v191, splat(v10 as u32), v190, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
						'l27: loop {
							'b32: {
								v212 = any(&v203);
								if v212 {
									v223 = cne_r(v204, splat(4294967295u32 as u32));
									v224 = and_r(v203, v223);
									v225 = any(&v224);
									if v225 {
										'b37: {
											v228 = i518ce7f6fcbfc449(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v224, a0, v204);
											v229 = ceq_r(v228, R([vdupq_n_u32(0); 1]));
											v230 = v229;
											v231 = bic_r(v224, v230);
											v232 = any(&v231);
											if v232 {
												v235 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v231, a0, v204);
												v239 = bsl_r(v231, R(core::array::from_fn(|r| vshlq_u32(and_r(v235, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v205);
												v241 = bsl_r(v231, cne_r(v239, splat(12u32 as u32)), v229);
												(v244, v245) = (v241, v239);
												break 'b37;
											} else {
												(v244, v245) = (v229, v205);
												break 'b37;
											}
										}
										'b45: {
											v246 = v244;
											v247 = and_r(v224, v246);
											v248 = bic_r(v224, v247);
											v249 = bic_r(v248, v206);
											v250 = any(&v249);
											if v250 {
												'b48: {
													v252 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v249, a0, v204);
													v254 = bsl_r(v249, and_r(v252, splat(65535u32 as u32)), v207);
													v256 = cne_r(v254, splat(41u32 as u32));
													v257 = and_r(v249, v256);
													v258 = any(&v257);
													if v258 {
														sta_u32(a3, v257, a2);
														v271 = bsl_r(v257, splat(15u32 as u32), v208);
														v272 = orr_r(v206, v257);
														(v275, v276) = (v272, v271);
														break 'b48;
													} else {
														(v275, v276) = (v206, v208);
														break 'b48;
													}
												}
												v277 = bic_r(v249, v247);
												v278 = bic_r(v277, v275);
												v279 = any(&v278);
												if v279 {
													'b61: {
														v282 = ceq_r(v209, splat(0u32 as u32));
														v283 = and_r(v278, v282);
														v284 = any(&v283);
														if v284 {
															v287 = ib398c505c9a43621(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v283, a0, v204);
															v288 = bsl_w(v283, v287, v210);
															v291 = v288;
															break 'b61;
														} else {
															v291 = v210;
															break 'b61;
														}
													}
													'b67: {
														v293 = ceq_r(v209, splat(1u32 as u32));
														v294 = and_r(v278, v293);
														v295 = any(&v294);
														if v295 {
															v297 = ib398c505c9a43621(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v294, a0, v204);
															v298 = bsl_w(v294, v297, v211);
															v301 = v298;
															break 'b67;
														} else {
															v301 = v211;
															break 'b67;
														}
													}
													v303 = bsl_r(v278, add_r(v209, splat(1u32 as u32)), v209);
													(v261, v262, v263, v264, v265, v266) = (v275, v254, v276, v303, v291, v301);
													break 'b45;
												} else {
													(v261, v262, v263, v264, v265, v266) = (v275, v254, v276, v209, v210, v211);
													break 'b45;
												}
											} else {
												(v261, v262, v263, v264, v265, v266) = (v206, v207, v208, v209, v210, v211);
												break 'b45;
											}
										}
										v267 = bic_r(v224, v261);
										v268 = any(&v267);
										if v268 {
											v305 = i5ba93dc96d87832a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v267, a0, a2, v204);
											v306 = bsl_r(v267, v305, v204);
											(v203, v204, v205, v206, v207, v208, v209, v210, v211) = (v267, v306, v245, v261, v262, v263, v264, v265, v266);
											continue 'l27;
										} else {
											(v214, v215, v216, v217, v218) = (v261, v266, v264, v263, v265);
											break 'b32;
										}
									} else {
										(v214, v215, v216, v217, v218) = (v206, v211, v209, v208, v210);
										break 'b32;
									}
								} else {
									(v214, v215, v216, v217, v218) = (v206, v211, v209, v208, v210);
									break 'b32;
								}
							}
							v219 = bic_r(v192, v214);
							v220 = any(&v219);
							if v220 {
								'b42: {
									v309 = add64(a0, splat64(208u64 as u64));
									v310 = lda_u64(v309, v219);
									v311 = eq64(v215, v310);
									v312 = v311;
									v313 = and_r(v219, v312);
									v314 = lda_u64(v309, v313);
									v316 = and_r(v311, ne64(v314, splat64((0i64 as i64) as u64)));
									v318 = and_r(v316, ceq_r(v216, splat(3u32 as u32)));
									v319 = add64(a0, splat64(216u64 as u64));
									v320 = lda_u64(v319, v219);
									v321 = eq64(v215, v320);
									v322 = v321;
									v323 = and_r(v219, v322);
									v324 = lda_u64(v319, v323);
									v326 = and_r(v321, ne64(v324, splat64((0i64 as i64) as u64)));
									v327 = clt_r(v216, splat(3u32 as u32));
									v331 = orr_r(v327, ceq_r(orr_r(v318, v326), R([vdupq_n_u32(0); 1])));
									v332 = and_r(v219, v331);
									v333 = any(&v332);
									if v333 {
										sta_u32(a3, v332, a2);
										v337 = bsl_r(v332, splat(15u32 as u32), v217);
										v338 = orr_r(v214, v332);
										(v341, v342) = (v338, v337);
										break 'b42;
									} else {
										(v341, v342) = (v214, v217);
										break 'b42;
									}
								}
								v343 = bic_r(v219, v341);
								v344 = any(&v343);
								if v344 {
									v346 = lda_u64(v196, v343);
									v347 = lda_u64(v196, v343);
									v348 = if3649891c73247cb(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v343, v346, v198, v347, a2);
									(v351, v352, v353, v354) = (v343, v348, splat(v10 as u32), splat(0u32 as u32));
									'l51: loop {
										'b60: {
											v355 = any(&v351);
											if v355 {
												v360 = cne_r(v352, splat(4294967295u32 as u32));
												v361 = and_r(v351, v360);
												v362 = any(&v361);
												if v362 {
													'b66: {
														v365 = i518ce7f6fcbfc449(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v361, a0, v352);
														v366 = ceq_r(v365, R([vdupq_n_u32(0); 1]));
														v367 = v366;
														v368 = bic_r(v361, v367);
														v369 = any(&v368);
														if v369 {
															v372 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v368, a0, v352);
															v376 = bsl_r(v368, R(core::array::from_fn(|r| vshlq_u32(and_r(v372, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v353);
															v378 = bsl_r(v368, cne_r(v376, splat(12u32 as u32)), v366);
															(v381, v382) = (v378, v376);
															break 'b66;
														} else {
															(v381, v382) = (v366, v353);
															break 'b66;
														}
													}
													'b72: {
														v383 = v381;
														v384 = and_r(v361, v383);
														v385 = bic_r(v361, v384);
														v386 = bic_r(v385, v341);
														v387 = any(&v386);
														if v387 {
															'b73: {
																v390 = cge_r(v354, splat(2u32 as u32));
																v391 = and_r(v386, v390);
																v392 = any(&v391);
																if v392 {
																	v400 = lda_u64(add64(a0, splat64(168u64 as u64)), v391);
																	v401 = ld64n((cx.fp as u64 + 1536) as u64);
																	v402 = ib398c505c9a43621(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v391, a0, v352);
																	i591514659f4efd00(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v391, a1, 8u32, v400, v401, v218, v215, v402, cat_w(a2, R([vdupq_n_u32(0); 1])));
																	break 'b73;
																} else {
																	break 'b73;
																}
															}
															v408 = bsl_r(v386, add_r(v354, splat(1u32 as u32)), v354);
															v395 = v408;
															break 'b72;
														} else {
															v395 = v354;
															break 'b72;
														}
													}
													v396 = bic_r(v361, v341);
													v397 = any(&v396);
													if v397 {
														v410 = i5ba93dc96d87832a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v396, a0, a2, v352);
														v411 = bsl_r(v396, v410, v352);
														(v351, v352, v353, v354) = (v396, v411, v382, v395);
														continue 'l51;
													} else {
														break 'b60;
													}
												} else {
													break 'b60;
												}
											} else {
												break 'b60;
											}
										}
										v357 = bsl_r(v343, splat(4294967295u32 as u32), v342);
										v56 = v357;
										break 'b4;
									}
								} else {
									v56 = v342;
									break 'b4;
								}
							} else {
								v56 = v217;
								break 'b4;
							}
						}
					} else {
						v56 = v190;
						break 'b4;
					}
				} else {
					v56 = splat(v181 as u32);
					break 'b4;
				}
			}
		} else {
			v54 = i8894ad7e07319f5f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v35, v39, a2, v44);
			v56 = v54;
			break 'b4;
		}
	}
	return v56;
}

/// `rel_create`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1fa57b3b0854577(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v79: R<1>;
	let mut v86: u32;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v103: R<1>;
	let mut v107: R<1>;
	'b5: {
		v2 = k;
		v23 = (l64(a3)[first(&v2)] as u64);
		v25 = eq64(a3, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v31 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
			v32 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v31, 64u32);
			v34 = ceq_r(v32, splat(4294967295u32 as u32));
			v35 = and_r(v2, v34);
			v36 = bic_r(v2, v35);
			v37 = any(&v36);
			if v37 {
				v43 = fla(cx.fp as u64 + 2304, 4);
				{ let i = words1(iota(0)); stj_u32(v36, splat(0u32 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v47 = v36;
				'l6: loop {
					'b11: {
						v48 = any(&v47);
						if v48 {
							v63 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(8 * r))));
							v65 = clt_r(v63, splat(v31 as u32));
							v66 = and_r(v47, v65);
							v67 = any(&v66);
							if v67 {
								v70 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(8 * r))));
								v71 = add_r(v32, v70);
								{ let i = words1(v71); stj_u64(v66, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v75 = bic_r(v66, v35);
								v76 = any(&v75);
								if v76 {
									v79 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(8 * r))));
									{ let i = words1(iota(0)); stj_u32(v75, add_r(v79, splat(8u32 as u32)), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v47 = v75;
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b16: {
						v50 = add_r(v32, splat(0u32 as u32));
						{ let i = words1(v50); stj_u32(v36, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v54 = add_r(v32, splat(208u32 as u32));
						{ let i = words1(v54); stj_u32(v36, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v60 = add64(add64(splat64(a0 as u64), cat_w(v32, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
						v61 = (a5 == 4294967295u32);
						if v61 {
							v86 = 0u32;
							break 'b16;
						} else {
							v86 = a5;
							break 'b16;
						}
					}
					'b19: {
						{ let i = words1(v32); stj_u16(v36, splat(((v86 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v89 = add_r(v32, splat(32u32 as u32));
						v91 = add64(splat64(a0 as u64), cat_w(v89, R([vdupq_n_u32(0); 1])));
						if v61 {
							v95 = 0u32;
							break 'b19;
						} else {
							v95 = 1u32;
							break 'b19;
						}
					}
					{ let i = words1(v89); stj_u32(v36, splat(v95 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v97 = add_r(v32, splat(40u32 as u32));
					v98 = add_r(v32, splat(256u32 as u32));
					v99 = i4c72cdd3d56186bc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a6);
					i689d2ba68c9be5fa(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v97, v98, a3, a4, v99);
					zro(at((cx.fp as u64 + 2304), iota(0), 4), &v36, 4);
					{ let i = words1(iota(0)); stj_u32(v36, splat(4u32 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v103 = add_r(v32, splat(72u32 as u32));
					i689d2ba68c9be5fa(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v103, add_r(v98, splat(a4.wrapping_mul(776u32) as u32)), v43, 1u32, 6u32);
					v107 = bsl_r(v36, v32, splat(4294967295u32 as u32));
					v41 = v107;
					break 'b5;
				}
			} else {
				v41 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v39 = i4fbc325655829c6e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, a0, a1, a2, v23, a4, a5, a6);
			v41 = v39;
			break 'b5;
		}
	}
	return v41;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib208c9d62ee5ee03(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v38: bool;
	let mut v36: bool;
	let mut v41: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u32;
	'b4: {
		v0 = k;
		v11 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v23 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v15)))) as u64))) as u64)) as *const u32).read_unaligned();
					v24 = (v23 == 2u32);
					if v24 {
						v33 = v24;
						break 'b7;
					} else {
						v31 = (v23 == 4u32);
						v33 = v31;
						break 'b7;
					}
				}
				'b10: {
					if v33 {
						v38 = v33;
						break 'b10;
					} else {
						v36 = (v23 == 5u32);
						v38 = v36;
						break 'b10;
					}
				}
				'b13: {
					if v38 {
						v41 = (v16 | 1u32.wrapping_shl(v15 as u32));
						v44 = v41;
						break 'b13;
					} else {
						v44 = v16;
						break 'b13;
					}
				}
				v45 = any(&v0);
				if v45 {
					v47 = v15.wrapping_add(1u32);
					if v45 {
						v50 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v47 < v50)) {
							(v15, v16) = (v47, v44);
							continue 'l3;
						} else {
							v26 = v44;
							break 'b4;
						}
					} else {
						v26 = v44;
						break 'b4;
					}
				} else {
					v26 = v44;
					break 'b4;
				}
			}
		} else {
			v26 = 0u32;
			break 'b4;
		}
	}
	return v26;
}

/// `rel_seal`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib20f3f7631bf609e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v26: u64;
	let mut v30: u32;
	let mut v38: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	'b3: {
		v1 = k;
		v16 = a0.wrapping_add(((a1 as u64))).wrapping_add(16u64);
		v17 = (a2 == 4294967295u32);
		if v17 {
			v21 = 0u32;
			break 'b3;
		} else {
			v21 = a2;
			break 'b3;
		}
	}
	'b6: {
		(((v16 as u64)) as *mut u16).write_unaligned(((v21 as u16)));
		v26 = a0.wrapping_add(((a1.wrapping_add(32u32) as u64)));
		if v17 {
			v30 = 0u32;
			break 'b6;
		} else {
			v30 = 1u32;
			break 'b6;
		}
	}
	(((v26 as u64)) as *mut u32).write_unaligned(v30);
	(((a0.wrapping_add(((a1.wrapping_add(36u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	v38 = a0.wrapping_add(((a1.wrapping_add(12u32) as u64)));
	v43 = (((a0.wrapping_add(((a1.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v43);
	v47 = a0.wrapping_add(((a1.wrapping_add(4u32) as u64)));
	v48 = (((v47 as u64)) as *const u32).read_unaligned();
	(((v47 as u64)) as *mut u32).write_unaligned(((v48 | 1u32)));
	return ;
}

/// `wv_run_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2221bd110e6a8dc(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v79: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v80: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a0, splat64(208u64 as u64));
			v19 = fla(cx.fp as u64 + 11264, 48);
			cpy(at((cx.fp as u64 + 11264), iota(0), 48), l64(v18), &v0, 48);
			v21 = fla(cx.fp as u64 + 11308, 48);
			v22 = ld_u32(((cx.fp as u64 + 11308)) as *const u8, iota(0), 48);
			v23 = ceq_r(v22, splat(2u32 as u32));
			v24 = v23;
			v25 = and_r(v0, v24);
			v26 = fla(cx.fp as u64 + 11300, 48);
			v27 = ld_u32(((cx.fp as u64 + 11300)) as *const u8, iota(0), 48);
			v29 = and_r(v23, ceq_r(v27, splat(1u32 as u32)));
			v30 = v29;
			v31 = and_r(v0, v30);
			v32 = fla(cx.fp as u64 + 11296, 48);
			v33 = ld_u32(((cx.fp as u64 + 11296)) as *const u8, iota(0), 48);
			v36 = and_r(v29, cne_r(v33, splat(0u32 as u32)));
			v37 = and_r(v0, v36);
			v38 = bic_r(v0, v37);
			v39 = any(&v38);
			if v39 {
				v45 = fla(cx.fp as u64 + 9472, 4);
				{ let i = words1(iota(0)); stj_u32(v38, splat(0u32 as u32), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v47 = i7d947723b8842a62(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, a1, a2, v45);
				v49 = ceq_r(v47, splat(4294967295u32 as u32));
				v50 = and_r(v38, v49);
				v51 = orr_r(v37, v50);
				v52 = bic_r(v38, v51);
				v53 = any(&v52);
				if v53 {
					v56 = fla(cx.fp as u64 + 16896, 48);
					cpy(at((cx.fp as u64 + 16896), iota(0), 48), l64(v18), &v52, 48);
					v58 = ld_u64(((cx.fp as u64 + 16896)) as *const u8, iota(0), 48);
					v59 = fla(cx.fp as u64 + 16920, 48);
					v60 = ld_u32(((cx.fp as u64 + 16920)) as *const u8, iota(0), 48);
					v65 = lda_u32(add64(v58, mul64(cat_w(add_r(v60, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v52);
					v66 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v52, a0, v65);
					v67 = add64(a0, splat64(224u64 as u64));
					v68 = lda_u64(v67, v52);
					v71 = lda_u32(add64(v68, cat_w(v47, R([vdupq_n_u32(0); 1]))), v52);
					(v74, v75, v76) = (v52, v71, splat(0u32 as u32));
					'l8: loop {
						'b13: {
							v77 = any(&v74);
							if v77 {
								v83 = cne_r(v75, splat(0u32 as u32));
								v84 = and_r(v74, v83);
								v85 = any(&v84);
								if v85 {
									v88 = sub_r(v75, splat(1u32 as u32));
									v89 = i86009055df2966fa(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v84, a0, a1, v66, v88);
									v90 = v89;
									v91 = and_r(v84, v90);
									v93 = bsl_r(v91, add_r(v76, splat(1u32 as u32)), v76);
									v94 = bic_r(v84, v51);
									v95 = any(&v94);
									if v95 {
										v98 = lda_u64(v67, v94);
										v99 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 9472)) as *const u32).add(8 * r))));
										v104 = lda_u32(add64(v98, cat_w(add_r(v99, mul_r(splat(4u32 as u32), v88)), R([vdupq_n_u32(0); 1]))), v94);
										v105 = bsl_r(v94, v104, v75);
										(v74, v75, v76) = (v94, v105, v93);
										continue 'l8;
									} else {
										v79 = v93;
										break 'b13;
									}
								} else {
									v79 = v76;
									break 'b13;
								}
							} else {
								v79 = v76;
								break 'b13;
							}
						}
						v80 = bsl_r(v52, v79, splat(0u32 as u32));
						v43 = v80;
						break 'b5;
					}
				} else {
					v43 = splat(0u32 as u32);
					break 'b5;
				}
			} else {
				v43 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v41 = i72a6fdd7443c8a67(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `doc_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2247c9e0fb94725(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	'b3: {
		v3 = k;
		v8 = (cx.fp as u64 + 6144);
		{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v3)] as *const u8, (v8 as u64) as *mut u8, 32); }
		v11 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v12 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v11);
		v13 = (((v8 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v16 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v15);
		v17 = (cx.fp as u64 + 6160);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		v19 = (cx.fp as u64 + 6168);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v23 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v22);
		v25 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v26 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v25);
		v27 = fla(cx.fp as u64 + 7168, 168);
		v29 = splat(if ((v12 == v12)) { u32::MAX } else { 0 });
		v30 = bic_r(v3, v29);
		v32 = splat(if ((v16 == v16)) { u32::MAX } else { 0 });
		v33 = bic_r(v3, v32);
		v34 = orr_r(v30, v33);
		v36 = splat(if ((v23 == v23)) { u32::MAX } else { 0 });
		v37 = bic_r(v3, v36);
		v38 = orr_r(v34, v37);
		v40 = splat(if ((v26 == v26)) { u32::MAX } else { 0 });
		v41 = bic_r(v3, v40);
		v42 = orr_r(v38, v41);
		v43 = any(&v42);
		if v43 {
			i197c7adfb14b000c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, splat64(v12 as u64), splat64(v13 as u64), splat64(v16 as u64), splat64(v18 as u64), splat64(v20 as u64), splat64(v23 as u64), splat64(v26 as u64));
			v46 = fla(cx.fp as u64 + 25600, 168);
			cpy(at((cx.fp as u64 + 7168), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v3, 168);
			break 'b3;
		} else {
			i32abb3c3c24eb45c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, v12, splat64(v13 as u64), v16, splat64(v18 as u64), splat64(v20 as u64), v23, v26);
			v50 = fla(cx.fp as u64 + 25600, 168);
			cpy(at((cx.fp as u64 + 7168), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v3, 168);
			break 'b3;
		}
	}
	v53 = fla(cx.fp as u64 + 12800, 168);
	cpy(at((cx.fp as u64 + 12800), iota(0), 168), at((cx.fp as u64 + 7168), iota(0), 168), &v3, 168);
	return ;
}

/// `merge_encwords`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib23169d6d4a1463f(cx: Cx) {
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
	id5a05fef5e27ffc3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib24a034d962daf69(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
	let mut v44: u32;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v95: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v184: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v218: R<1>;
	let mut v226: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v260: R<1>;
	let mut v268: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: R<2>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<2>;
	let mut v302: R<1>;
	let mut v310: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v320: R<1>;
	let mut v321: R<2>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v341: R<1>;
	let mut v342: R<2>;
	let mut v344: R<1>;
	let mut v352: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v362: R<1>;
	let mut v363: R<2>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v373: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v384: R<2>;
	let mut v386: R<1>;
	let mut v394: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v404: R<1>;
	let mut v405: R<2>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v422: R<2>;
	let mut v423: R<1>;
	let mut v424: R<2>;
	let mut v425: R<1>;
	let mut v426: R<2>;
	let mut v428: R<1>;
	let mut v436: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v446: R<1>;
	let mut v447: R<2>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v468: R<2>;
	let mut v470: R<1>;
	let mut v478: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v488: R<1>;
	let mut v489: R<2>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v499: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v506: R<2>;
	let mut v507: R<1>;
	let mut v508: R<2>;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v512: R<1>;
	v14 = k;
	v44 = 0u32;
	v60 = (l64(a3)[first(&v14)] as u64);
	v62 = eq64(a3, splat64(v60 as u64));
	v63 = bic_r(v14, v62);
	v64 = any(&v63);
	if v64 {
		v66 = (cx.fp as u64 + 7936);
		v67 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v69 = (cx.fp as u64 + 37376);
		{ let f = [(v69 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v67 as u64) as *mut u8, 176); }
		{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v66 as u64) as *mut u8, 176); }
		v72 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
		v74 = ceq_r(v72, splat(4294967295u32 as u32));
		v75 = and_r(v14, v74);
		v76 = bic_r(v14, v75);
		v77 = any(&v76);
		if v77 {
			'b7: {
				v81 = (words1(v72)[first(&v76)] as u32);
				v82 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v76, a5, a3, v81);
				v84 = lda_u32(add64(a3, splat64(12u64 as u64)), v76);
				v89 = bsl_w(v76, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v72, v84), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v91 = lda_u32(add64(a3, splat64(16u64 as u64)), v76);
				v95 = bsl_w(v76, add64(splat64(a2 as u64), cat_w(mul_r(v72, v91), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v101 = mul64(cat_w(mul_r(v72, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v103 = bsl_w(v76, add64(splat64(a4 as u64), v101), splat64(a4 as u64));
				v105 = bsl_w(v76, add64(splat64(a5 as u64), v101), splat64(a5 as u64));
				v108 = add_r(mul_r(sub_r(splat(a27 as u32), v82), splat(8u32 as u32)), a28);
				v109 = lda_u32(a3, v76);
				v114 = lda_u32(add64(v103, mul64(cat_w(add_r(splat(0u32 as u32), v109), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v76);
				v115 = cge_r(v108, v114);
				v116 = v115;
				v117 = bic_r(v76, v116);
				v118 = any(&v117);
				if v118 {
					v122 = lda_u32(add64(v105, splat64(360u64 as u64)), v117);
					v123 = cne_r(v122, splat(0u32 as u32));
					v124 = v123;
					v125 = bic_r(v117, v124);
					v127 = lda_u32(add64(v105, splat64(364u64 as u64)), v125);
					v130 = bsl_r(v117, orr_r(v123, cne_r(v127, splat(0u32 as u32))), v115);
					v133 = v130;
					break 'b7;
				} else {
					v133 = v115;
					break 'b7;
				}
			}
			v134 = v133;
			v135 = and_r(v76, v134);
			v136 = orr_r(v75, v135);
			v137 = bic_r(v76, v136);
			v138 = any(&v137);
			if v138 {
				'b12: {
					v140 = add64(v95, splat64(20u64 as u64));
					v141 = lda_u32(v140, v137);
					v145 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v141.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v146 = and_r(v137, v145);
					v147 = bic_r(v137, v145);
					v148 = any(&v146);
					if v148 {
						v152 = lda_u32(add64(v89, splat64(16u64 as u64)), v146);
						v153 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v66, v152);
						v155 = lda_u32(add64(v153, splat64(320u64 as u64)), v146);
						v156 = add_r(splat(320u32 as u32), v155);
						v158 = lda_u32(add64(v153, splat64(616u64 as u64)), v146);
						v160 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v156, v158).0[r], vdupq_n_s32(-2))));
						v163 = v160;
						break 'b12;
					} else {
						v163 = splat(v44 as u32);
						break 'b12;
					}
				}
				'b15: {
					v166 = clt_r(v108, bsl_r(v147, splat(0u32 as u32), v163));
					v167 = and_r(v137, v166);
					v168 = any(&v167);
					if v168 {
						v170 = add64(v89, splat64(16u64 as u64));
						v171 = lda_u32(v170, v167);
						v172 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v167, v66, v171);
						v173 = lda_u32(v170, v167);
						v174 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v167, v66, v173);
						v176 = lda_u32(add64(v174, splat64(616u64 as u64)), v167);
						sta_u32(add64(v172, cat_w(add_r(v176, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v167, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v184 = lda_u32(v140, v137);
					v188 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v184.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v189 = and_r(v137, v188);
					v190 = bic_r(v137, v188);
					v191 = any(&v189);
					if v191 {
						v194 = lda_u32(add64(v89, splat64(20u64 as u64)), v189);
						v195 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v189, v66, v194);
						v197 = lda_u32(add64(v195, splat64(320u64 as u64)), v189);
						v198 = add_r(splat(320u32 as u32), v197);
						v200 = lda_u32(add64(v195, splat64(616u64 as u64)), v189);
						v202 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v198, v200).0[r], vdupq_n_s32(-2))));
						v205 = v202;
						break 'b18;
					} else {
						v205 = splat(v44 as u32);
						break 'b18;
					}
				}
				'b21: {
					v208 = clt_r(v108, bsl_r(v190, splat(0u32 as u32), v205));
					v209 = and_r(v137, v208);
					v210 = any(&v209);
					if v210 {
						v212 = add64(v89, splat64(20u64 as u64));
						v213 = lda_u32(v212, v209);
						v214 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v209, v66, v213);
						v215 = lda_u32(v212, v209);
						v216 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v209, v66, v215);
						v218 = lda_u32(add64(v216, splat64(616u64 as u64)), v209);
						sta_u32(add64(v214, cat_w(add_r(v218, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v209, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v226 = lda_u32(v140, v137);
					v230 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v226.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v231 = and_r(v137, v230);
					v232 = bic_r(v137, v230);
					v233 = any(&v231);
					if v233 {
						v236 = lda_u32(add64(v89, splat64(24u64 as u64)), v231);
						v237 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v231, v66, v236);
						v239 = lda_u32(add64(v237, splat64(320u64 as u64)), v231);
						v240 = add_r(splat(320u32 as u32), v239);
						v242 = lda_u32(add64(v237, splat64(616u64 as u64)), v231);
						v244 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v240, v242).0[r], vdupq_n_s32(-2))));
						v247 = v244;
						break 'b24;
					} else {
						v247 = splat(v44 as u32);
						break 'b24;
					}
				}
				'b27: {
					v250 = clt_r(v108, bsl_r(v232, splat(0u32 as u32), v247));
					v251 = and_r(v137, v250);
					v252 = any(&v251);
					if v252 {
						v254 = add64(v89, splat64(24u64 as u64));
						v255 = lda_u32(v254, v251);
						v256 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v251, v66, v255);
						v257 = lda_u32(v254, v251);
						v258 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v251, v66, v257);
						v260 = lda_u32(add64(v258, splat64(616u64 as u64)), v251);
						sta_u32(add64(v256, cat_w(add_r(v260, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v251, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v268 = lda_u32(v140, v137);
					v272 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v268.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v273 = and_r(v137, v272);
					v274 = bic_r(v137, v272);
					v275 = any(&v273);
					if v275 {
						v278 = lda_u32(add64(v89, splat64(28u64 as u64)), v273);
						v279 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v273, v66, v278);
						v281 = lda_u32(add64(v279, splat64(320u64 as u64)), v273);
						v282 = add_r(splat(320u32 as u32), v281);
						v284 = lda_u32(add64(v279, splat64(616u64 as u64)), v273);
						v286 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v282, v284).0[r], vdupq_n_s32(-2))));
						v289 = v286;
						break 'b30;
					} else {
						v289 = splat(v44 as u32);
						break 'b30;
					}
				}
				'b33: {
					v292 = clt_r(v108, bsl_r(v274, splat(0u32 as u32), v289));
					v293 = and_r(v137, v292);
					v294 = any(&v293);
					if v294 {
						v296 = add64(v89, splat64(28u64 as u64));
						v297 = lda_u32(v296, v293);
						v298 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v66, v297);
						v299 = lda_u32(v296, v293);
						v300 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v66, v299);
						v302 = lda_u32(add64(v300, splat64(616u64 as u64)), v293);
						sta_u32(add64(v298, cat_w(add_r(v302, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v293, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v310 = lda_u32(v140, v137);
					v314 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v310.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v315 = and_r(v137, v314);
					v316 = bic_r(v137, v314);
					v317 = any(&v315);
					if v317 {
						v320 = lda_u32(add64(v89, splat64(32u64 as u64)), v315);
						v321 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v315, v66, v320);
						v323 = lda_u32(add64(v321, splat64(320u64 as u64)), v315);
						v324 = add_r(splat(320u32 as u32), v323);
						v326 = lda_u32(add64(v321, splat64(616u64 as u64)), v315);
						v328 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v324, v326).0[r], vdupq_n_s32(-2))));
						v331 = v328;
						break 'b36;
					} else {
						v331 = splat(v44 as u32);
						break 'b36;
					}
				}
				'b39: {
					v334 = clt_r(v108, bsl_r(v316, splat(0u32 as u32), v331));
					v335 = and_r(v137, v334);
					v336 = any(&v335);
					if v336 {
						v338 = add64(v89, splat64(32u64 as u64));
						v339 = lda_u32(v338, v335);
						v340 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v335, v66, v339);
						v341 = lda_u32(v338, v335);
						v342 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v335, v66, v341);
						v344 = lda_u32(add64(v342, splat64(616u64 as u64)), v335);
						sta_u32(add64(v340, cat_w(add_r(v344, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v335, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v352 = lda_u32(v140, v137);
					v356 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v352.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v357 = and_r(v137, v356);
					v358 = bic_r(v137, v356);
					v359 = any(&v357);
					if v359 {
						v362 = lda_u32(add64(v89, splat64(36u64 as u64)), v357);
						v363 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v357, v66, v362);
						v365 = lda_u32(add64(v363, splat64(320u64 as u64)), v357);
						v366 = add_r(splat(320u32 as u32), v365);
						v368 = lda_u32(add64(v363, splat64(616u64 as u64)), v357);
						v370 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v366, v368).0[r], vdupq_n_s32(-2))));
						v373 = v370;
						break 'b42;
					} else {
						v373 = splat(v44 as u32);
						break 'b42;
					}
				}
				'b45: {
					v376 = clt_r(v108, bsl_r(v358, splat(0u32 as u32), v373));
					v377 = and_r(v137, v376);
					v378 = any(&v377);
					if v378 {
						v380 = add64(v89, splat64(36u64 as u64));
						v381 = lda_u32(v380, v377);
						v382 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v377, v66, v381);
						v383 = lda_u32(v380, v377);
						v384 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v377, v66, v383);
						v386 = lda_u32(add64(v384, splat64(616u64 as u64)), v377);
						sta_u32(add64(v382, cat_w(add_r(v386, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v377, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v394 = lda_u32(v140, v137);
					v398 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v394.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v399 = and_r(v137, v398);
					v400 = bic_r(v137, v398);
					v401 = any(&v399);
					if v401 {
						v404 = lda_u32(add64(v89, splat64(40u64 as u64)), v399);
						v405 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v399, v66, v404);
						v407 = lda_u32(add64(v405, splat64(320u64 as u64)), v399);
						v408 = add_r(splat(320u32 as u32), v407);
						v410 = lda_u32(add64(v405, splat64(616u64 as u64)), v399);
						v412 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v408, v410).0[r], vdupq_n_s32(-2))));
						v415 = v412;
						break 'b48;
					} else {
						v415 = splat(v44 as u32);
						break 'b48;
					}
				}
				'b51: {
					v418 = clt_r(v108, bsl_r(v400, splat(0u32 as u32), v415));
					v419 = and_r(v137, v418);
					v420 = any(&v419);
					if v420 {
						v422 = add64(v89, splat64(40u64 as u64));
						v423 = lda_u32(v422, v419);
						v424 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v419, v66, v423);
						v425 = lda_u32(v422, v419);
						v426 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v419, v66, v425);
						v428 = lda_u32(add64(v426, splat64(616u64 as u64)), v419);
						sta_u32(add64(v424, cat_w(add_r(v428, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v419, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v436 = lda_u32(v140, v137);
					v440 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v436.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v441 = and_r(v137, v440);
					v442 = bic_r(v137, v440);
					v443 = any(&v441);
					if v443 {
						v446 = lda_u32(add64(v89, splat64(44u64 as u64)), v441);
						v447 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v441, v66, v446);
						v449 = lda_u32(add64(v447, splat64(320u64 as u64)), v441);
						v450 = add_r(splat(320u32 as u32), v449);
						v452 = lda_u32(add64(v447, splat64(616u64 as u64)), v441);
						v454 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v450, v452).0[r], vdupq_n_s32(-2))));
						v457 = v454;
						break 'b54;
					} else {
						v457 = splat(v44 as u32);
						break 'b54;
					}
				}
				'b57: {
					v460 = clt_r(v108, bsl_r(v442, splat(0u32 as u32), v457));
					v461 = and_r(v137, v460);
					v462 = any(&v461);
					if v462 {
						v464 = add64(v89, splat64(44u64 as u64));
						v465 = lda_u32(v464, v461);
						v466 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v461, v66, v465);
						v467 = lda_u32(v464, v461);
						v468 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v461, v66, v467);
						v470 = lda_u32(add64(v468, splat64(616u64 as u64)), v461);
						sta_u32(add64(v466, cat_w(add_r(v470, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v461, splat(0u32 as u32));
						break 'b57;
					} else {
						break 'b57;
					}
				}
				'b60: {
					v478 = lda_u32(v140, v137);
					v482 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v478.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v483 = and_r(v137, v482);
					v484 = bic_r(v137, v482);
					v485 = any(&v483);
					if v485 {
						v488 = lda_u32(add64(v89, splat64(48u64 as u64)), v483);
						v489 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v483, v66, v488);
						v491 = lda_u32(add64(v489, splat64(320u64 as u64)), v483);
						v492 = add_r(splat(320u32 as u32), v491);
						v494 = lda_u32(add64(v489, splat64(616u64 as u64)), v483);
						v496 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v492, v494).0[r], vdupq_n_s32(-2))));
						v499 = v496;
						break 'b60;
					} else {
						v499 = splat(v44 as u32);
						break 'b60;
					}
				}
				v502 = clt_r(v108, bsl_r(v484, splat(0u32 as u32), v499));
				v503 = and_r(v137, v502);
				v504 = any(&v503);
				if v504 {
					v506 = add64(v89, splat64(48u64 as u64));
					v507 = lda_u32(v506, v503);
					v508 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v503, v66, v507);
					v509 = lda_u32(v506, v503);
					v510 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v503, v66, v509);
					v512 = lda_u32(add64(v510, splat64(616u64 as u64)), v503);
					sta_u32(add64(v508, cat_w(add_r(v512, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v503, splat(0u32 as u32));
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
		icc08358ff6576b76(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v14, a0, a1, a2, v60, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `text_len`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib263d495cccb84cd(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v38: R<1>;
	'b4: {
		v0 = k;
		v4 = 0u32;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v12 = fla(cx.fp as u64 + 768, 4);
			v14 = lda_u32(add64(a0, splat64(8u64 as u64)), v0);
			{ let i = words1(iota(0)); stj_u32(v0, v14, |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v21, v22, v23) = (v0, splat(v4 as u32), splat(0u32 as u32));
			'l3: loop {
				v24 = any(&v21);
				if v24 {
					v26 = fla(cx.fp as u64 + 1024, 4);
					v27 = i3acbde4079f80eac(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v21, a0, v12, v26);
					v28 = bsl_r(v21, v27, v22);
					v29 = cne_r(v27, splat(0u32 as u32));
					v32 = and_r(v29, cne_r(v28, splat(4294967295u32 as u32)));
					v33 = and_r(v21, v32);
					v34 = any(&v33);
					if v34 {
						v38 = bsl_r(v33, add_r(v23, v28), v23);
						(v21, v22, v23) = (v33, v28, v38);
						continue 'l3;
					} else {
						v19 = v23;
						break 'b4;
					}
				} else {
					v19 = v23;
					break 'b4;
				}
			}
		} else {
			v17 = i34182ff7ad3e1988(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6);
			v19 = v17;
			break 'b4;
		}
	}
	return v19;
}

/// `consolidate_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib27ee768872af445(cx: Cx) {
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
	i7891740ba6a3e3b6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_vput`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2de4401ae136f8a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v13: R<1>;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v36: R<2>;
	v2 = k;
	(v8, v9, v10) = (v2, a2, splat(a1 as u32));
	'l1: loop {
		'b6: {
			v11 = any(&v8);
			if v11 {
				v21 = ge64(v9, splat64(128u64 as u64));
				v22 = and_r(v8, v21);
				v23 = any(&v22);
				if v23 {
					v27 = bsl_r(v22, add_r(v10, splat(1u32 as u32)), v10);
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v10); stj_u8(v22, and_r(lo::<1, 2>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v23 {
						v36 = bsl_w(v22, shr64(v9, (7u64 as u32) % 64), v9);
						(v8, v9, v10) = (v22, v36, v27);
						continue 'l1;
					} else {
						v13 = v27;
						break 'b6;
					}
				} else {
					v13 = v10;
					break 'b6;
				}
			} else {
				v13 = v10;
				break 'b6;
			}
		}
		v14 = add_r(v13, splat(1u32 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v13); stj_u8(v2, and_r(lo::<1, 2>(v9), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return v14;
	}
}

