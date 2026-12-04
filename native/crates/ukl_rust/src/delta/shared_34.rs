//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `own_row`, called.
pub(super) unsafe fn i555f69941b408997(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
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
		v15 = 0u32;
		v16 = R([vdupq_n_u32(0); 2]);
		v23 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a1 as u64)) as *const u64).read_unaligned();
		if ((v23 == v25)) {
			v34 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v31 = (((v26.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			if ((v31 == 0u32)) {
				(v54, v55, v56, v57) = (v8, splat(v25 as u32), splat(v15 as u32), v16);
				'l6: loop {
					'b16: {
						v58 = any(&v54);
						if v58 {
							v66 = clt_r(v55, splat(v23 as u32));
							v67 = and_r(v54, v66);
							v68 = any(&v67);
							if v68 {
								v71 = i9ba2a36c9ea7802c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v67, a0, a1, v55, a2);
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
					v87 = ic45e006aba286ce9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v8, a0, a2, v86);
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
									v104 = ib5ea112a79597d87(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v98, a1, v103, v86);
									v106 = lt64s(v104, v87);
									v107 = and_r(v98, v106);
									v108 = bic_r(v98, v106);
									v110 = bsl_r(v107, add_r(v103, splat(1u32 as u32)), v92);
									v111 = bsl_r(v108, v103, v93);
									(v91, v92, v93) = (v98, v110, v111);
									continue 'l11;
								} else {
									(v114, v115, v116, v117) = (v8, v92, splat(v15 as u32), v16);
									break 'b25;
								}
							} else {
								(v114, v115, v116, v117) = (v8, v92, splat(v15 as u32), v16);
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
											v131 = ib5ea112a79597d87(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v127, a1, v115, v86);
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
										v141 = i9ba2a36c9ea7802c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v138, a0, a1, v115, a2);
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
								v162 = ic45e006aba286ce9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v8, a0, a2, ((v160 as u32)));
								v164 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v8, v26, 0u32, v154, v162);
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
					v168 = i26df07c3fba1f1ee(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v8, v26, 0u32, 0u32, v167);
					v169 = v168;
					(v181, v182, v183, v184) = (v8, splat(0u32 as u32), splat(v15 as u32), v16);
					'l28: loop {
						'b42: {
							v185 = any(&v181);
							if v185 {
								v192 = v169;
								v195 = clt_r(v182, (lo::<2, 4>(v192)));
								v196 = and_r(v181, v195);
								v197 = any(&v196);
								if v197 {
									v203 = i842dd52dedca5812(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v196, v26, 0u32, 0u32, add_r((lo::<2, 4>(shr64(v192, (32u64 as u32) % 64))), v182));
									v204 = i9ba2a36c9ea7802c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v196, a0, a1, v203, a2);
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

/// `phase_ranges`, called.
pub(super) unsafe fn i55617c7c603e7558(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v3: R<2>;
	let mut v14: i64;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: i64;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: bool;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<4>;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v154: R<2>;
	v3 = k;
	v14 = 0i64;
	v20 = (l64(a0)[first(&v3)] as u64);
	v22 = eq64(a0, splat64(v20 as u64));
	v23 = bic_r(v3, v22);
	v24 = (l64(a1)[first(&v3)] as u64);
	v26 = eq64(a1, splat64(v24 as u64));
	v27 = bic_r(v3, v26);
	v28 = orr_r(v23, v27);
	v29 = (l64(a2)[first(&v3)] as u64);
	v31 = eq64(a2, splat64(v29 as u64));
	v32 = bic_r(v3, v31);
	v33 = orr_r(v28, v32);
	v34 = any(&v33);
	if v34 {
		v36 = fla(cx.fp as u64 + 3584, 280);
		cpy(at((cx.fp as u64 + 3584), iota(0), 280), l64(a2), &v3, 280);
		(v41, v42, v43, v44) = (v3, a3, splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v45 = any(&v41);
				if v45 {
					v56 = add64(v36, splat64(12u64 as u64));
					v58 = mul64(cat_w(v43, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
					v59 = add64(v56, v58);
					v60 = lda_u32(v59, v41);
					v62 = cge_r(v42, v60);
					v63 = and_r(v41, v62);
					v64 = any(&v63);
					if v64 {
						v67 = lda_u32(v59, v63);
						v70 = lda_u32(add64(add64(v36, splat64(24u64 as u64)), v58), v63);
						v73 = bsl_r(v63, add_r(v44, mul_r(v67, v70)), v44);
						v74 = lda_u32(v59, v63);
						v76 = bsl_r(v63, sub_r(v42, v74), v42);
						v78 = bsl_r(v63, add_r(v43, splat(1u32 as u32)), v43);
						(v41, v42, v43, v44) = (v63, v76, v78, v73);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v47 = add64(v36, splat64(24u64 as u64));
			v49 = mul64(cat_w(v43, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
			v50 = add64(v47, v49);
			v51 = lda_u32(v50, v3);
			v53 = add_r(v44, mul_r(v42, v51));
			v54 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			(v81, v82, v83, v84, v85, v86) = (v3, splat(0u32 as u32), splat64((9223372036854775807i64 as i64) as u64), splat64(v14 as u64), splat64(v54 as u64), splat64(v14 as u64));
			'l9: loop {
				'b14: {
					v87 = any(&v81);
					if v87 {
						v114 = lda_u32(v50, v81);
						v116 = clt_r(v82, v114);
						v117 = and_r(v81, v116);
						v118 = any(&v117);
						if v118 {
							v121 = lda_u64(a1, v117);
							v122 = add64(a1, splat64(16u64 as u64));
							v123 = lda_u32(v122, v117);
							v125 = mul_r(splat(16u32 as u32), add_r(v53, v82));
							v129 = lda_u64(add64(v121, cat_w(add_r(v123, v125), R([vdupq_n_u32(0); 2]))), v117);
							v130 = lda_u64(a1, v117);
							v131 = lda_u32(v122, v117);
							v136 = lda_u64(add64(v130, cat_w(add_r(add_r(v131, v125), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v117);
							v138 = lt64s(v129, v83);
							v139 = and_r(v117, v138);
							v140 = bic_r(v117, v138);
							v142 = bsl_w(v140, v83, bsl_w(v139, v129, v84));
							v143 = bsl_w(v117, v142, v83);
							v145 = lt64s(v85, v136);
							v146 = and_r(v117, v145);
							v147 = bic_r(v117, v145);
							v149 = bsl_w(v147, v85, bsl_w(v146, v136, v86));
							v150 = bsl_w(v117, v149, v85);
							if v118 {
								v154 = bsl_r(v117, add_r(v82, splat(1u32 as u32)), v82);
								(v81, v82, v83, v84, v85, v86) = (v117, v154, v143, v142, v150, v149);
								continue 'l9;
							} else {
								(v89, v90) = (v143, v150);
								break 'b14;
							}
						} else {
							(v89, v90) = (v83, v85);
							break 'b14;
						}
					} else {
						(v89, v90) = (v83, v85);
						break 'b14;
					}
				}
				v92 = lda_u32(add64(v36, v49), v3);
				v93 = add_r(v92, splat(120u32 as u32));
				v96 = cat_w(and_r(v93, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
				v99 = lda_u32(add64(a0, cat_w(v93, R([vdupq_n_u32(0); 2]))), v3);
				v103 = lo::<2, 4>(add64(v96, mul64(sx64(v99), splat64((8i64 as i64) as u64))));
				v105 = add_r(v103, mul_r(splat(16u32 as u32), v42));
				sta_u64(add64(a0, cat_w(v105, R([vdupq_n_u32(0); 2]))), v3, v89);
				sta_u64(add64(a0, cat_w(add_r(v105, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3, v90);
				return ;
			}
		}
	} else {
		i847cff3beae16121(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v20, v24, v29, a3);
		return ;
	}
}

/// `sk_atomic_less`, called.
pub(super) unsafe fn i5567cc9354c38ff7(cx: Cx, k: R<2>, a0: u64) {
	let mut v0: R<2>;
	let mut v2: u32;
	let mut v3: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	v0 = k;
	v2 = 0u32;
	v3 = R([vdupq_n_u32(0); 2]);
	v6 = (((a0 as u64)) as *const u32).read_unaligned();
	(v8, v9, v10, v11) = (v0, splat(v6 as u32), splat(v2 as u32), v3);
	'l1: loop {
		v12 = any(&v8);
		if v12 {
			v15 = cne_r(v9, splat(0u32 as u32));
			v16 = and_r(v8, v15);
			v17 = any(&v16);
			if v17 {
				v21 = { let a = [(a0 as u64); 8]; let xs = words2(v9); let ys = words2(sub_r(v9, splat(1u32 as u32))); let b = bits(&v16); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v22 = bsl_r(v16, v21, v10);
				v24 = ceq_r(v22, v9);
				v25 = and_r(v16, v24);
				v26 = orr_r(v11, v25);
				v27 = bic_r(v16, v26);
				v28 = bsl_r(v27, v22, v9);
				(v8, v9, v10, v11) = (v27, v28, v22, v26);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_pscan_items_inner`, called.
pub(super) unsafe fn i556a3e1897574790(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = ib9acc532a3fd121d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `chains_names_inner`, called.
pub(super) unsafe fn i558fdd0b4581fae9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v24: R<2>;
	let mut v54: u32;
	let mut v68: u64;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v97: R<4>;
	let mut v103: R<4>;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v166: R<2>;
	let mut v167: u32;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v176: u64;
	let mut v178: R<4>;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v186: R<4>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v198: u32;
	let mut v206: u32;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v247: R<4>;
	let mut v256: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v271: R<2>;
	let mut v269: R<2>;
	let mut v281: u32;
	let mut v272: R<4>;
	let mut v273: u64;
	let mut v275: R<4>;
	let mut v278: R<4>;
	let mut v279: R<2>;
	v24 = k;
	v54 = 0u32;
	v68 = (l64(a3)[first(&v24)] as u64);
	v70 = eq64(a3, splat64(v68 as u64));
	v71 = bic_r(v24, v70);
	v72 = any(&v71);
	if v72 {
		v74 = (cx.fp as u64 + 7936);
		v75 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v77 = (cx.fp as u64 + 40960);
		{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v75 as u64) as *mut u8, 176); }
		{ let f = [(v75 as u64); 8]; core::ptr::copy(f[first(&v24)] as *const u8, (v74 as u64) as *mut u8, 176); }
		v80 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a5, a3, a27);
		v82 = ceq_r(v80, splat(4294967295u32 as u32));
		v83 = and_r(v24, v82);
		v84 = bic_r(v24, v83);
		v85 = any(&v84);
		if v85 {
			'b7: {
				v89 = (words2(v80)[first(&v84)] as u32);
				v90 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v84, a5, a3, v89);
				v92 = lda_u32(add64(a3, splat64(12u64 as u64)), v84);
				v97 = bsl_w(v84, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v80, v92), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v103 = mul64(cat_w(mul_r(v80, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v105 = bsl_w(v84, add64(splat64(a4 as u64), v103), splat64(a4 as u64));
				v107 = bsl_w(v84, add64(splat64(a5 as u64), v103), splat64(a5 as u64));
				v110 = add_r(mul_r(sub_r(splat(a27 as u32), v90), splat(8u32 as u32)), a28);
				v111 = lda_u32(a3, v84);
				v116 = lda_u32(add64(v105, mul64(cat_w(add_r(splat(0u32 as u32), v111), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v84);
				v117 = cge_r(v110, v116);
				v118 = v117;
				v119 = bic_r(v84, v118);
				v120 = any(&v119);
				if v120 {
					v124 = lda_u32(add64(v107, splat64(360u64 as u64)), v119);
					v125 = cne_r(v124, splat(0u32 as u32));
					v126 = v125;
					v127 = bic_r(v119, v126);
					v129 = lda_u32(add64(v107, splat64(364u64 as u64)), v127);
					v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v117);
					v135 = v132;
					break 'b7;
				} else {
					v135 = v117;
					break 'b7;
				}
			}
			v136 = v135;
			v137 = and_r(v84, v136);
			v138 = orr_r(v83, v137);
			v139 = bic_r(v84, v138);
			v140 = any(&v139);
			if v140 {
				'b13: {
					v143 = lda_u32(add64(v97, splat64(40u64 as u64)), v139);
					v144 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v74, v143);
					v146 = lda_u32(add64(v97, splat64(36u64 as u64)), v139);
					v147 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v74, v146);
					v148 = fla(cx.fp as u64 + 20480, 16);
					v150 = lda_u32(add64(v97, splat64(32u64 as u64)), v139);
					v151 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v74, v150);
					v152 = fla(cx.fp as u64 + 24320, 16);
					zrob((cx.fp as u64 + 24320), &v139, 16);
					{ let i = words2(iota(0)); stj_u64(v139, v151, |j| (((cx.fp as u64 + 24320)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v155 = fla(cx.fp as u64 + 24328, 16);
					v157 = lda_u32(add64(v151, splat64(40u64 as u64)), v139);
					{ let i = words2(iota(0)); stj_u32(v139, v157, |j| (((cx.fp as u64 + 24328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v159 = fla(cx.fp as u64 + 25088, 16);
					cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 24320), &v139, 16);
					v161 = fla(cx.fp as u64 + 20992, 16);
					cpyb((cx.fp as u64 + 20992), (cx.fp as u64 + 25088), &v139, 16);
					cpyb((cx.fp as u64 + 20480), (cx.fp as u64 + 20992), &v139, 16);
					if v140 {
						(v166, v167, v168) = (splat(v54 as u32), 0u32, splat(v54 as u32));
						'l12: loop {
							v169 = fla(cx.fp as u64 + 21760, 24);
							v171 = lda_u32(add64(v147, splat64(332u64 as u64)), v139);
							v172 = bsl_r(v139, v171, v166);
							v174 = add_r(sub_r(v172, splat(24u32 as u32)), splat(v167 as u32));
							v175 = fla(cx.fp as u64 + 22528, 24);
							v176 = (l64(v147)[first(&v139)] as u64);
							idc424677789c8c9d(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v176, v174);
							v178 = fla(cx.fp as u64 + 26624, 24);
							cpyb((cx.fp as u64 + 22528), (cx.fp as u64 + 26624), &v139, 24);
							cpyb((cx.fp as u64 + 21760), (cx.fp as u64 + 22528), &v139, 24);
							v181 = i1ff7276abcbc2205(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v169);
							v182 = i04868e713e2e76f2(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v148, v169, v181);
							v186 = add64(v144, splat64(((320u32.wrapping_add(4u32.wrapping_mul(v167)) as u64)) as u64));
							v188 = ceq_r(v182, splat(4294967295u32 as u32));
							v189 = and_r(v139, v188);
							v190 = bic_r(v139, v188);
							v192 = bsl_r(v190, v182, bsl_r(v189, splat(0u32 as u32), v168));
							sta_u32(v186, v139, v192);
							if v140 {
								v198 = v167.wrapping_add(1u32);
								if v140 {
									if ((v198 < 24u32)) {
										(v166, v167, v168) = (v172, v198, v192);
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				'b21: {
					if v140 {
						(v206, v207, v208) = (0u32, splat(v54 as u32), splat(v54 as u32));
						'l20: loop {
							'b28: {
								if ((v206 != 0u32)) {
									if ((v206 != 111u32)) {
										'b33: {
											v247 = fla(cx.fp as u64 + 22016, 24);
											if ((v206 < 111u32)) {
												v266 = bsl_r(v139, splat(v206.wrapping_sub(1u32) as u32), v207);
												v271 = v266;
												break 'b33;
											} else {
												v269 = bsl_r(v139, splat(v206.wrapping_sub(2u32) as u32), v207);
												v271 = v269;
												break 'b33;
											}
										}
										v272 = fla(cx.fp as u64 + 22784, 24);
										v273 = (l64(v147)[first(&v139)] as u64);
										idc424677789c8c9d(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v273, v271);
										v275 = fla(cx.fp as u64 + 26624, 24);
										cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 26624), &v139, 24);
										cpyb((cx.fp as u64 + 22016), (cx.fp as u64 + 22784), &v139, 24);
										v278 = i1ff7276abcbc2205(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v247);
										v279 = i04868e713e2e76f2(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v148, v247, v278);
										(v251, v252) = (v279, v271);
										break 'b28;
									} else {
										(v251, v252) = (splat(4294967295u32 as u32), v207);
										break 'b28;
									}
								} else {
									(v251, v252) = (splat(4294967295u32 as u32), v207);
									break 'b28;
								}
							}
							v256 = add64(v144, splat64(((576u32.wrapping_add(4u32.wrapping_mul(v206)) as u64)) as u64));
							v258 = ceq_r(v251, splat(4294967295u32 as u32));
							v259 = and_r(v139, v258);
							v260 = bic_r(v139, v258);
							v262 = bsl_r(v260, v251, bsl_r(v259, splat(0u32 as u32), v208));
							sta_u32(v256, v139, v262);
							if v140 {
								v281 = v206.wrapping_add(1u32);
								if v140 {
									if ((v281 < 156u32)) {
										(v206, v207, v208) = (v281, v252, v262);
										continue 'l20;
									} else {
										break 'b21;
									}
								} else {
									break 'b21;
								}
							} else {
								break 'b21;
							}
						}
					} else {
						break 'b21;
					}
				}
				sta_u32(add64(v144, splat64(452u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(456u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(460u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(464u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(468u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(472u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(476u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(480u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(496u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(500u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(508u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(512u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(520u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(528u64 as u64)), v139, splat(0u32 as u32));
				sta_u32(add64(v144, splat64(536u64 as u64)), v139, splat(0u32 as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i230d05f9c8c4d7f8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, a0, a1, a2, v68, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `ch_arity`, called.
pub(super) unsafe fn i55e1fffd2e343db1(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v42: R<4>;
	let mut v45: u32;
	let mut v47: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v58: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v59: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a0, splat64(184u64 as u64));
			v19 = lda_u32(v18, v0);
			v21 = ceq_r(v19, splat(4294967295u32 as u32));
			v22 = and_r(v0, v21);
			v23 = bic_r(v0, v22);
			v24 = any(&v23);
			if v24 {
				'b8: {
					v30 = fla(cx.fp as u64 + 7936, 352);
					v31 = lda_u32(v18, v23);
					v32 = fla(cx.fp as u64 + 19200, 352);
					v33 = (l64(a0)[first(&v23)] as u64);
					v35 = eq64(a0, splat64(v33 as u64));
					v36 = bic_r(v23, v35);
					v37 = any(&v36);
					if v37 {
						v40 = (words2(v31)[first(&v23)] as u32);
						i6a2b9e5ad80ee925(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v23, a0, v40, 0u32, a1, 1u32, a2);
						v42 = fla(cx.fp as u64 + 60928, 352);
						cpyb((cx.fp as u64 + 19200), (cx.fp as u64 + 60928), &v23, 352);
						break 'b8;
					} else {
						v45 = (words2(v31)[first(&v23)] as u32);
						iee87dbf2a1e6c8d4(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v23, v33, v45, 0u32, a1, 1u32, a2);
						v47 = fla(cx.fp as u64 + 60928, 352);
						cpyb((cx.fp as u64 + 19200), (cx.fp as u64 + 60928), &v23, 352);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64 + 7936), (cx.fp as u64 + 19200), &v23, 352);
				v51 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v23, v30);
				(v53, v54, v55) = (v23, v51, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v56 = any(&v53);
						if v56 {
							v62 = cne_r(v54, splat(4294967295u32 as u32));
							v63 = and_r(v53, v62);
							v64 = any(&v63);
							if v64 {
								'b17: {
									v67 = lda_u32(v18, v63);
									v68 = i1d4b877d2f22e132(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v63, a0, v67, v54, splat(2u32 as u32));
									v69 = eq64(v68, a3);
									v70 = v69;
									v71 = and_r(v63, v70);
									v72 = any(&v71);
									if v72 {
										v75 = lda_u32(v18, v71);
										v76 = i1d4b877d2f22e132(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v71, a0, v75, v54, splat(3u32 as u32));
										v78 = bsl_r(v71, eq64(v76, a4), v69);
										v81 = v78;
										break 'b17;
									} else {
										v81 = v69;
										break 'b17;
									}
								}
								v82 = v81;
								v83 = and_r(v63, v82);
								v85 = bsl_r(v83, add_r(v55, splat(1u32 as u32)), v55);
								v86 = bic_r(v63, v22);
								v87 = any(&v86);
								if v87 {
									v89 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v86, v30);
									v90 = bsl_r(v86, v89, v54);
									(v53, v54, v55) = (v86, v90, v85);
									continue 'l9;
								} else {
									v58 = v85;
									break 'b14;
								}
							} else {
								v58 = v55;
								break 'b14;
							}
						} else {
							v58 = v55;
							break 'b14;
						}
					}
					v59 = bsl_r(v23, v58, splat(0u32 as u32));
					v28 = v59;
					break 'b5;
				}
			} else {
				v28 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v26 = i758cd29eef962769(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2, a3, a4);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

