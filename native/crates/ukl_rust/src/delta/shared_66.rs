//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `order_passes_again_inner`, called.
pub(super) unsafe fn iaf4c9cbc6e783ece(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v5: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v137: R<4>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v196: R<2>;
	let mut v173: R<2>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v181: R<4>;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: u32;
	v5 = k;
	v34 = R([vdupq_n_u32(0); 2]);
	v36 = 0u32;
	v44 = (l64(a3)[first(&v5)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v5, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7680);
		v51 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v57 = cne_r(a27, splat(0u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			(v66, v67, v68, v69) = (v59, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
			'l5: loop {
				'b10: {
					v70 = any(&v66);
					if v70 {
						v74 = lda_u32(add64(a3, splat64(8u64 as u64)), v66);
						v76 = clt_r(v67, v74);
						v77 = and_r(v66, v76);
						v78 = any(&v77);
						if v78 {
							'b15: {
								v84 = mul_r(v67, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v86 = mul64(cat_w(v84, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v87 = add64(splat64(a4 as u64), v86);
								v88 = add64(splat64(a5 as u64), v86);
								v89 = lda_u32(a3, v77);
								v94 = lda_u32(add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v89), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v77);
								v95 = ceq_r(v94, splat(0u32 as u32));
								v96 = v95;
								v97 = bic_r(v77, v96);
								v98 = any(&v97);
								if v98 {
									v102 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v97, v84), 4);
									v103 = cne_r(v102, splat(0u32 as u32));
									v104 = v103;
									v105 = bic_r(v97, v104);
									v107 = ld_u32(base_on(&v105, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v105, v84), 4);
									v110 = bsl_r(v97, orr_r(v103, cne_r(v107, splat(0u32 as u32))), v95);
									v113 = v110;
									break 'b15;
								} else {
									v113 = v95;
									break 'b15;
								}
							}
							'b18: {
								v114 = v113;
								v115 = and_r(v77, v114);
								v116 = any(&v115);
								if v116 {
									v118 = (l64(v87)[first(&v115)] as u64);
									ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v115, v118, a3, 0u32);
									v122 = v115;
									break 'b18;
								} else {
									v122 = v34;
									break 'b18;
								}
							}
							'b23: {
								v123 = bic_r(v77, v122);
								v124 = bic_r(v123, v58);
								v125 = any(&v124);
								if v125 {
									'b24: {
										v127 = add64(a3, splat64(12u64 as u64));
										v128 = lda_u32(v127, v124);
										v132 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v128), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v133 = add64(a3, splat64(16u64 as u64));
										v134 = lda_u32(v133, v124);
										v137 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v134), R([vdupq_n_u32(0); 2])));
										v138 = (l64(v132)[first(&v124)] as u64);
										v139 = (l64(v137)[first(&v124)] as u64);
										v140 = (l64(v87)[first(&v124)] as u64);
										v141 = (l64(v88)[first(&v124)] as u64);
										v142 = i5012bb615e5b709d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, splat64(v50 as u64), v138, v139, a3, v140, v141);
										v143 = lda_u32(a3, v124);
										v147 = add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v143), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v148 = v142;
										v149 = and_r(v124, v148);
										v150 = bic_r(v124, v148);
										v152 = bsl_r(v150, splat(0u32 as u32), bsl_r(v149, splat(1u32 as u32), v68));
										sta_u32(v147, v124, v152);
										v154 = any(&v149);
										if v154 {
											v162 = lda_u32(a3, v149);
											v166 = add64(v87, mul64(cat_w(add_r(splat(160u32 as u32), v162), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v167 = lda_u32(v166, v149);
											sta_u32(v166, v149, add_r(v167, splat(1u32 as u32)));
											break 'b24;
										} else {
											break 'b24;
										}
									}
									'b29: {
										if v154 {
											v173 = lda_u32(v127, v149);
											v177 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v173), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v178 = lda_u32(v133, v149);
											v181 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v178), R([vdupq_n_u32(0); 2])));
											v182 = (l64(v177)[first(&v149)] as u64);
											v183 = (l64(v181)[first(&v149)] as u64);
											v184 = (l64(v87)[first(&v149)] as u64);
											v185 = (l64(v88)[first(&v149)] as u64);
											v186 = ib69a3b4cdbccbaaa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v149, splat64(v50 as u64), v182, v183, a3, v184, v185);
											v187 = bsl_r(v149, v186, v69);
											v190 = v187;
											break 'b29;
										} else {
											v190 = v69;
											break 'b29;
										}
									}
									v191 = bsl_r(v150, splat(0u32 as u32), v190);
									v192 = (words2(v191)[first(&v124)] as u32);
									ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, v140, a3, v192);
									(v157, v158) = (v152, v191);
									break 'b23;
								} else {
									(v157, v158) = (v68, v69);
									break 'b23;
								}
							}
							v159 = bic_r(v77, v58);
							v160 = any(&v159);
							if v160 {
								v196 = bsl_r(v159, add_r(v67, splat(1u32 as u32)), v67);
								(v66, v67, v68, v69) = (v159, v196, v157, v158);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					} else {
						break 'b10;
					}
				}
				if v60 {
					i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		ib813e897663dd06f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `item_digest`, called.
pub(super) unsafe fn iaf59f5efbaced0ba(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v16: u32;
	let mut v22: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v27: u32;
	'b4: {
		v2 = k;
		v10 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v12 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v17 = ib83ee31671208744(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, a0, a1, splat(v16 as u32));
				v19 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, 0u64, 0u32, v15, v17);
				v20 = any(&v2);
				if v20 {
					v27 = v16.wrapping_add(1u32);
					if v20 {
						if ((v27 < v12)) {
							(v15, v16) = (v19, v27);
							continue 'l3;
						} else {
							v22 = v19;
							break 'b4;
						}
					} else {
						v22 = v19;
						break 'b4;
					}
				} else {
					v22 = v19;
					break 'b4;
				}
			}
		} else {
			v22 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v23 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, 0u64, 0u32, v22, splat64(24301u64 as u64));
	return v23;
}

/// `k0_term`, called.
pub(super) unsafe fn iaf7e22531adcf106(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v81: R<4>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v97: R<2>;
	let mut v98: u32;
	let mut v92: bool;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v107: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v129: bool;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v156: R<4>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	'b5: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v26 = (l64(a0)[first(&v2)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v2, v28);
		v30 = (l64(a1)[first(&v2)] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v2)] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v2, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			'b6: {
				v42 = if06a6d26c65167f6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2);
				v43 = and_r(v42, splat(65535u32 as u32));
				v45 = ceq_r(v43, splat(42u32 as u32));
				v46 = and_r(v2, v45);
				v47 = bic_r(v2, v45);
				v48 = any(&v46);
				if v48 {
					v55 = lda_u64(add64(a0, splat64(168u64 as u64)), v46);
					v56 = cat_w(a2, R([vdupq_n_u32(0); 2]));
					v57 = i24cf5332ba61b2d3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v46, a0, a2);
					i98218e104cac02a0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v46, a1, 3u32, v55, v56, v57, (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b11: {
				v61 = any(&v47);
				if v61 {
					'b14: {
						v64 = ceq_r(v43, splat(46u32 as u32));
						v65 = and_r(v47, v64);
						v66 = bic_r(v47, v64);
						v67 = any(&v65);
						if v67 {
							'b15: {
								v75 = add64(a0, splat64(16u64 as u64));
								v76 = lda_u64(v75, v65);
								v81 = add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v83 = lda_u32(add64(v76, v81), v65);
								v85 = ceq_r(v83, splat(0u32 as u32));
								v86 = and_r(v65, v85);
								v87 = any(&v86);
								if v87 {
									sta_u32(a3, v86, a2);
									(v97, v98) = (v86, 0u32);
									break 'b15;
								} else {
									(v97, v98) = (v7, v9);
									break 'b15;
								}
							}
							v99 = bic_r(v65, v97);
							v100 = any(&v99);
							if v100 {
								v103 = lda_u64(add64(a0, splat64(168u64 as u64)), v99);
								v104 = cat_w(a2, R([vdupq_n_u32(0); 2]));
								v105 = lda_u64(v75, v99);
								v107 = lda_u32(add64(v105, v81), v99);
								i98218e104cac02a0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v99, a1, 4u32, v103, v104, cat_w(v107, R([vdupq_n_u32(0); 2])), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
								(v90, v91) = (v98, v97);
								break 'b14;
							} else {
								(v90, v91) = (v98, v97);
								break 'b14;
							}
						} else {
							(v90, v91) = (v9, v7);
							break 'b14;
						}
					}
					v92 = any(&v66);
					if v92 {
						'b24: {
							v113 = ceq_r(v43, splat(44u32 as u32));
							v114 = and_r(v66, v113);
							v115 = bic_r(v66, v113);
							v116 = any(&v114);
							if v116 {
								'b25: {
									v119 = fla(cx.fp as u64 + 1280, 8);
									v120 = i33a785434026aaf6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v114, a0, a2, v119);
									v122 = ceq_r(v120, R([vdupq_n_u32(0); 2]));
									v123 = and_r(v114, v122);
									v124 = any(&v123);
									if v124 {
										sta_u32(a3, v123, a2);
										v132 = bsl_r(v123, splat(1u32 as u32), splat(v90 as u32));
										v133 = orr_r(v91, v123);
										(v136, v137) = (v133, v132);
										break 'b25;
									} else {
										(v136, v137) = (v91, splat(v90 as u32));
										break 'b25;
									}
								}
								v138 = bic_r(v114, v136);
								v139 = any(&v138);
								if v139 {
									v142 = lda_u64(add64(a0, splat64(168u64 as u64)), v138);
									v143 = cat_w(a2, R([vdupq_n_u32(0); 2]));
									v144 = ld64n((cx.fp as u64 + 1280) as u64);
									i98218e104cac02a0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v138, a1, 5u32, v142, v143, v144, (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									(v127, v128) = (v137, v136);
									break 'b24;
								} else {
									(v127, v128) = (v137, v136);
									break 'b24;
								}
							} else {
								(v127, v128) = (splat(v90 as u32), v91);
								break 'b24;
							}
						}
						v129 = any(&v115);
						if v129 {
							'b32: {
								v149 = ceq_r(v43, splat(43u32 as u32));
								v150 = and_r(v115, v149);
								v151 = bic_r(v115, v149);
								v152 = any(&v150);
								if v152 {
									v156 = lda_u64(add64(a0, splat64(168u64 as u64)), v150);
									i98218e104cac02a0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v150, a1, 6u32, v156, cat_w(a2, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									break 'b32;
								} else {
									break 'b32;
								}
							}
							v161 = any(&v151);
							if v161 {
								sta_u32(a3, v151, a2);
								v164 = bsl_r(v151, splat(2u32 as u32), v127);
								v165 = orr_r(v128, v151);
								(v70, v71) = (v165, v164);
								break 'b11;
							} else {
								(v70, v71) = (v128, v127);
								break 'b11;
							}
						} else {
							(v70, v71) = (v128, v127);
							break 'b11;
						}
					} else {
						(v70, v71) = (v91, splat(v90 as u32));
						break 'b11;
					}
				} else {
					(v70, v71) = (v7, splat(v9 as u32));
					break 'b11;
				}
			}
			v72 = bic_r(v2, v70);
			v73 = bsl_r(v72, splat(4294967295u32 as u32), v71);
			v52 = v73;
			break 'b5;
		} else {
			v50 = i32e1d728bd5b632e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v26, v30, a2, v35);
			v52 = v50;
			break 'b5;
		}
	}
	return v52;
}

/// `drop_parts_header_items`'s chunk of every lane.
pub(super) unsafe fn iaf8284860915dbd5(cx: Cx) {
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
	i5d378b34abb80ddc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_col_at`, called.
pub(super) unsafe fn iafcad3172f383bf4(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	v3 = k;
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v21 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]));
	v23 = add64(shrv64(v19, and_r(lo::<2, 4>(v21), splat(63))), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v24)));
	v32 = sub64(v19, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<2, 4>(v21), splat(63))));
	v33 = add_r(a2, v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<2, 4>(shrv64(v32, and_r(lo::<2, 4>(cat_w(v36, R([vdupq_n_u32(0); 2]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<2, 4>(v32)), v49);
	v54 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `consolidate_stats_items`'s chunk of every lane.
pub(super) unsafe fn ib021982d70aef1ec(cx: Cx) {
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
	i1a4daf77ceb52dec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `order_rank_items_n`, called.
pub(super) unsafe fn ib032ca42b9cc5401(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v38: u32;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	'b5: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a3)[first(&v0)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = fla(cx.fp as u64 + 7424, 144);
				v21 = fla(cx.fp as u64 + 12032, 144);
				v22 = any(&v12);
				if v22 {
					i2dda656729cd5355(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
					v29 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
					break 'b6;
				} else {
					i1d7af85dd9a50f7e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v9, a1, a2);
					v33 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v0, 144);
			v38 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v39 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, splat(v38 as u32));
			v40 = fla(cx.fp as u64 + 7560, 144);
			v41 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 2]));
			v42 = v41;
			v43 = bic_r(v0, v42);
			v44 = fla(cx.fp as u64 + 7532, 144);
			v45 = ld_u32(((cx.fp as u64 + 7532)) as *const u8, iota(0), 144);
			v46 = bsl_r(v43, v45, splat(0u32 as u32));
			v26 = v46;
			break 'b5;
		} else {
			v24 = i668f9597b10e3666(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `consolidate_digests_items_n`, called.
pub(super) unsafe fn ib03c8e945098c989(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<4>;
	let mut v35: R<4>;
	let mut v39: u32;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	'b3: {
		v3 = k;
		v11 = fla(cx.fp as u64 + 7424, 208);
		v12 = fla(cx.fp as u64 + 14080, 208);
		i4dd245772bbb2899(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, true);
		v14 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v3, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
		v17 = fla(cx.fp as u64 + 20736, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v19 as u32));
		v21 = fla(cx.fp as u64 + 7628, 208);
		v22 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v23 = fla(cx.fp as u64 + 22784, 64);
		v24 = (l64(v20)[first(&v3)] as u64);
		v26 = eq64(v20, splat64(v24 as u64));
		v27 = bic_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v20, v22);
			v31 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v24, v22);
			v35 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
		v39 = (((v18 as u64)) as *const u32).read_unaligned();
		v40 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v39 as u32));
		v41 = fla(cx.fp as u64 + 25600, 64);
		cpy(at((cx.fp as u64 + 25600), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
		v43 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
		v45 = lda_u32(add64(v43, splat64(8u64 as u64)), v3);
		v47 = cne_r(v45, splat(0u32 as u32));
		v48 = bic_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			cpy(at((cx.fp as u64 + 25600), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v48, 64);
			v52 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
			v54 = lda_u32(add64(v52, splat64(0u64 as u64)), v48);
			v58 = bsl_r(v48, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v54, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), splat(0u32 as u32));
			v61 = v58;
			break 'b6;
		} else {
			v61 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v61;
}

/// `merge_stats`'s chunk of every lane.
pub(super) unsafe fn ib05ab3ab8021e7d3(cx: Cx) {
	let mut v10: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u32;
	let mut v56: i64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v68: u32;
	let mut v72: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u64;
	let mut v105: u32;
	let mut v86: u32;
	let mut v91: u32;
	let mut v109: u32;
	let mut v113: u64;
	let mut v116: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u32;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v135: u32;
	let mut v136: bool;
	let mut v150: R<2>;
	let mut v147: u32;
	let mut v148: bool;
	let mut v141: u32;
	let mut v142: bool;
	let mut v151: bool;
	let mut v159: R<2>;
	let mut v155: u32;
	let mut v157: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v174: R<4>;
	let mut v177: R<4>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v183: R<4>;
	let mut v184: u64;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v167: u32;
	let mut v161: i32;
	let mut v163: R<2>;
	let mut v191: R<4>;
	let mut v195: R<4>;
	let mut v199: u32;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v203: u32;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v210: R<4>;
	let mut v211: u64;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: u64;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v223: R<4>;
	let mut v227: R<4>;
	let mut v231: R<4>;
	let mut v232: u64;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v240: R<4>;
	let mut v244: R<4>;
	let mut v247: R<4>;
	let mut v249: R<4>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v270: R<4>;
	let mut v272: R<4>;
	let mut v273: R<4>;
	let mut v274: R<2>;
	let mut v276: R<4>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v257: R<4>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v302: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: i64;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<4>;
	let mut v325: R<4>;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v328: R<4>;
	let mut v329: bool;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v331: R<4>;
	let mut v332: R<4>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v333: R<4>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: u32;
	let mut v385: R<4>;
	let mut v386: u32;
	let mut v387: R<4>;
	let mut v350: R<4>;
	let mut v351: R<4>;
	let mut v354: R<4>;
	let mut v388: R<2>;
	let mut v389: u32;
	let mut v390: R<2>;
	let mut v393: R<2>;
	let mut v395: R<4>;
	let mut v397: R<4>;
	let mut v398: R<4>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v404: R<4>;
	let mut v405: u32;
	let mut v355: bool;
	let mut v409: bool;
	let mut v358: R<2>;
	let mut v360: R<4>;
	let mut v362: R<4>;
	let mut v365: R<4>;
	let mut v416: R<4>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v371: R<4>;
	let mut v372: R<4>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v417: R<4>;
	let mut v418: R<4>;
	let mut v479: R<4>;
	let mut v480: u32;
	let mut v481: R<4>;
	let mut v420: R<2>;
	let mut v423: R<4>;
	let mut v426: R<2>;
	let mut v429: R<4>;
	let mut v382: R<2>;
	let mut v482: R<2>;
	let mut v483: u32;
	let mut v484: R<2>;
	let mut v487: R<2>;
	let mut v489: R<4>;
	let mut v491: R<4>;
	let mut v492: R<4>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v498: R<4>;
	let mut v499: u32;
	let mut v437: u32;
	let mut v439: u64;
	let mut v441: u32;
	let mut v443: u64;
	let mut v446: u64;
	let mut v447: u32;
	let mut v466: u64;
	let mut v509: R<4>;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v448: u32;
	let mut v453: u32;
	let mut v455: u64;
	let mut v459: u32;
	let mut v461: u64;
	let mut v462: i64;
	let mut v510: R<4>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v516: R<2>;
	let mut v519: R<4>;
	let mut v522: R<2>;
	let mut v525: R<4>;
	let mut v471: u64;
	let mut v575: R<4>;
	let mut v576: R<4>;
	let mut v577: R<2>;
	let mut v578: u32;
	let mut v583: R<4>;
	let mut v584: R<2>;
	let mut v533: u32;
	let mut v535: u64;
	let mut v537: u32;
	let mut v539: u64;
	let mut v472: u32;
	let mut v542: u64;
	let mut v543: u32;
	let mut v562: u64;
	let mut v544: u32;
	let mut v549: u32;
	let mut v551: u64;
	let mut v555: u32;
	let mut v557: u64;
	let mut v558: i64;
	let mut v567: u64;
	let mut v568: u32;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 2]);
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as u64);
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v43 = (cx.tg as u64 + 0);
		v44 = (cx.tg as u64 + 528);
		v45 = 0u32;
		v56 = 0i64;
		v59 = 0u64;
		v62 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v68 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v72 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v68 >= v72)) {
				return;
			} else {
				v77 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v82 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v77 >= v82)) {
					return;
				} else {
					v86 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v91 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v86 >= v91)) {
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
	v96 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v97 = iota(cx.lid0);
	v98 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v99 = (cx.fp as u64 + 16896);
	v100 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v102 = (cx.fp as u64 + 79872);
	{ let f = [(v102 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v100 as u64) as *mut u8, 176); }
	{ let f = [(v100 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v99 as u64) as *mut u8, 176); }
	v105 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v16, v14, v96);
	if ((v105 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v109 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v16, v14, v105);
			v113 = v12.wrapping_add((((v105.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v116 = v13.wrapping_add(((v105.wrapping_mul(v64) as u64)));
			v122 = ((v105.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v123 = v15.wrapping_add(v122);
			v124 = v16.wrapping_add(v122);
			v125 = v96.wrapping_sub(v109);
			v127 = ceq_r(v97, splat(0u32 as u32));
			v128 = any(&v127);
			if v128 {
				'b17: {
					v130 = v43.wrapping_add(0u64);
					v135 = (((v123.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v136 = (v125 >= v135);
					if v136 {
						v150 = splat(if v136 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v147 = (((v124.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v148 = (v147 != 0u32);
							if v148 {
								v159 = splat(if v148 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v155 = (((v124.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v157 = bsl_r(v127, splat(if ((v155 != 0u32)) { u32::MAX } else { 0 }), splat(if v148 { u32::MAX } else { 0 }));
								v159 = v157;
								break 'b24;
							}
						}
						v161 = (words2(and_r(v159, splat(1)))[first(&v127)] as i32);
						v163 = bsl_r(v127, splat(if ((v161 != 0)) { u32::MAX } else { 0 }), splat(if v136 { u32::MAX } else { 0 }));
						v150 = v163;
						break 'b17;
					}
				}
				'b27: {
					v151 = (words2(v150)[first(&v127)] != 0);
					if v151 {
						v167 = 1u32;
						break 'b27;
					} else {
						v167 = 0u32;
						break 'b27;
					}
				}
				(((v130 as u64)) as *mut u32).write_unaligned(v167);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v141 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v142 = (v141 != 0u32);
		if v142 {
			return;
		} else {
			'b28: {
				v171 = fla(cx.fp as u64 + 29184, 208);
				v172 = fla(cx.fp as u64 + 35840, 208);
				i4dd245772bbb2899(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, v113, v116, false);
				v174 = fla(cx.fp as u64 + 82432, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 82432), iota(0), 208), &v10, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v10, 208);
				v177 = fla(cx.fp as u64 + 42496, 64);
				v178 = v113.wrapping_add(4u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, splat(v179 as u32));
				v181 = fla(cx.fp as u64 + 29388, 208);
				v182 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v183 = fla(cx.fp as u64 + 44544, 64);
				v184 = (l64(v180)[first(&v10)] as u64);
				v186 = eq64(v180, splat64(v184 as u64));
				v187 = bic_r(v10, v186);
				v188 = any(&v187);
				if v188 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v180, v182);
					v191 = fla(cx.fp as u64 + 66048, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 66048), iota(0), 64), &v10, 64);
					break 'b28;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v184, v182);
					v195 = fla(cx.fp as u64 + 66048, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 66048), iota(0), 64), &v10, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v10, 64);
				v199 = (((v178 as u64)) as *const u32).read_unaligned();
				v200 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, splat(v199 as u32));
				v201 = fla(cx.fp as u64 + 46848, 104);
				v203 = (((v113.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v204 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, splat(v203 as u32));
				v205 = fla(cx.fp as u64 + 62976, 64);
				cpy(at((cx.fp as u64 + 62976), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v10, 64);
				v207 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 64);
				v209 = lda_u32(add64(v207, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 2]));
				v210 = fla(cx.fp as u64 + 50176, 104);
				v211 = (l64(v204)[first(&v10)] as u64);
				v213 = eq64(v204, splat64(v211 as u64));
				v214 = bic_r(v10, v213);
				v215 = (l64(v171)[first(&v10)] as u64);
				v217 = eq64(v171, splat64(v215 as u64));
				v218 = bic_r(v10, v217);
				v219 = orr_r(v214, v218);
				v220 = any(&v219);
				if v220 {
					i2028ebf8e384ae26(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v204, v171, v209);
					v223 = fla(cx.fp as u64 + 88576, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 88576), iota(0), 104), &v10, 104);
					break 'b31;
				} else {
					i1d6e6aca1fe97a2f(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v211, v215, v209);
					v227 = fla(cx.fp as u64 + 88576, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 88576), iota(0), 104), &v10, 104);
					break 'b31;
				}
			}
			'b34: {
				cpy(at((cx.fp as u64 + 46848), iota(0), 104), at((cx.fp as u64 + 50176), iota(0), 104), &v10, 104);
				v231 = fla(cx.fp as u64 + 53504, 280);
				v232 = (l64(v200)[first(&v10)] as u64);
				v234 = eq64(v200, splat64(v232 as u64));
				v235 = bic_r(v10, v234);
				v236 = orr_r(v218, v235);
				v237 = any(&v236);
				if v237 {
					ib9b54018cac93615(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v171, v200);
					v240 = fla(cx.fp as u64 + 87040, 280);
					cpy(at((cx.fp as u64 + 53504), iota(0), 280), at((cx.fp as u64 + 87040), iota(0), 280), &v10, 280);
					break 'b34;
				} else {
					i7183185c940c67b0(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v215, v232);
					v244 = fla(cx.fp as u64 + 87040, 280);
					cpy(at((cx.fp as u64 + 53504), iota(0), 280), at((cx.fp as u64 + 87040), iota(0), 280), &v10, 280);
					break 'b34;
				}
			}
			v247 = fla(cx.fp as u64 + 63232, 104);
			cpy(at((cx.fp as u64 + 63232), iota(0), 104), at((cx.fp as u64 + 46848), iota(0), 104), &v10, 104);
			v249 = fla(cx.fp as u64 + 66560, 280);
			cpy(at((cx.fp as u64 + 66560), iota(0), 280), at((cx.fp as u64 + 53504), iota(0), 280), &v10, 280);
			(v252, v253, v254) = (v10, splat(v125 as u32), splat(0u32 as u32));
			'l35: loop {
				'b40: {
					v255 = any(&v252);
					if v255 {
						v270 = add64(v249, splat64(12u64 as u64));
						v272 = mul64(cat_w(v254, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v273 = add64(v270, v272);
						v274 = lda_u32(v273, v252);
						v276 = add64(add64(v249, splat64(24u64 as u64)), v272);
						v277 = lda_u32(v276, v252);
						v280 = cge_r(v253, mul_r(v274, v277));
						v281 = and_r(v252, v280);
						v282 = any(&v281);
						if v282 {
							v285 = lda_u32(v273, v281);
							v286 = lda_u32(v276, v281);
							v289 = bsl_r(v281, sub_r(v253, mul_r(v285, v286)), v253);
							v291 = bsl_r(v281, add_r(v254, splat(1u32 as u32)), v254);
							(v252, v253, v254) = (v281, v289, v291);
							continue 'l35;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b43: {
					v257 = add64(v249, splat64(24u64 as u64));
					v259 = mul64(cat_w(v254, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
					v260 = add64(v257, v259);
					v261 = lda_u32(v260, R([vdupq_n_u32(u32::MAX); 2]));
					v262 = { let w0 = words2(v253); let w1 = words2(v261); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v263 = lda_u32(v260, R([vdupq_n_u32(u32::MAX); 2]));
					v264 = { let w0 = words2(v253); let w1 = words2(v263); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v266 = ceq_r(v254, splat(0u32 as u32));
					v267 = bic_r(v10, v266);
					v268 = any(&v266);
					if v268 {
						v295 = i036c0f0f6bc93d2d(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v266, add64(v249, splat64(40u64 as u64)));
						v298 = v295;
						break 'b43;
					} else {
						v298 = splat(v45 as u32);
						break 'b43;
					}
				}
				'b46: {
					v299 = any(&v267);
					if v299 {
						v302 = lda_u32(add64(v249, v259), v267);
						v307 = lda_u32(add64(v200, cat_w(add_r(add_r(v302, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v267);
						v308 = bsl_r(v267, v307, v298);
						v311 = v308;
						break 'b46;
					} else {
						v311 = v298;
						break 'b46;
					}
				}
				v313 = mul_r(add_r(v264, splat(1u32 as u32)), splat(1024u32 as u32));
				v315 = clt_r(v313, v311);
				v316 = bic_r(v10, v315);
				v317 = bsl_r(v316, v311, v313);
				v318 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v320 = add_r(mul_r(v264, splat(1024u32 as u32)), v97);
				(v322, v323, v324, v325, v326, v327, v328) = (v10, v320, splat64(v56 as u64), splat64((9223372036854775807i64 as i64) as u64), splat64(v56 as u64), splat64(v318 as u64), splat64(v56 as u64));
				'l47: loop {
					'b52: {
						v329 = any(&v322);
						if v329 {
							v339 = clt_r(v323, v317);
							v340 = and_r(v322, v339);
							v341 = any(&v340);
							if v341 {
								'b56: {
									v344 = and_r(v340, v266);
									v345 = bic_r(v340, v266);
									v346 = any(&v344);
									if v346 {
										v350 = i56356857df66b26e(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v344, add64(v249, splat64(40u64 as u64)), v323, v262);
										v351 = bsl_w(v344, v350, v324);
										v354 = v351;
										break 'b56;
									} else {
										v354 = v324;
										break 'b56;
									}
								}
								'b63: {
									v355 = any(&v345);
									if v355 {
										v358 = lda_u32(add64(v249, v259), v345);
										v360 = i1873844df6cacb3c(Cx { fp: cx.fp.wrapping_add(81408), ..cx }, v345, v200, add_r(v358, splat(40u32 as u32)), v323, v262);
										v362 = bsl_w(v345, v360, v354);
										v365 = v362;
										break 'b63;
									} else {
										v365 = v354;
										break 'b63;
									}
								}
								v367 = lt64s(v365, v325);
								v368 = and_r(v340, v367);
								v369 = bic_r(v340, v367);
								v371 = bsl_w(v369, v325, bsl_w(v368, v365, v326));
								v372 = bsl_w(v340, v371, v325);
								v374 = lt64s(v327, v365);
								v375 = and_r(v340, v374);
								v376 = bic_r(v340, v374);
								v378 = bsl_w(v376, v327, bsl_w(v375, v365, v328));
								v379 = bsl_w(v340, v378, v327);
								if v341 {
									v382 = bsl_r(v340, add_r(v323, splat(v98 as u32)), v323);
									(v322, v323, v324, v325, v326, v327, v328) = (v340, v382, v365, v372, v371, v379, v378);
									continue 'l47;
								} else {
									(v331, v332) = (v372, v379);
									break 'b52;
								}
							} else {
								(v331, v332) = (v325, v327);
								break 'b52;
							}
						} else {
							(v331, v332) = (v325, v327);
							break 'b52;
						}
					}
					v333 = v331;
					v334 = and_r(v97, splat(7));
					v335 = R(core::array::from_fn(|r| vshlq_u32(v97.0[r], vdupq_n_s32(-3))));
					v336 = v98.checked_div(8u32).unwrap_or(0);
					(v385, v386, v387) = (v333, 1u32, splat64(v59 as u64));
					'l55: loop {
						v388 = lo::<2, 4>(v385);
						v389 = (v386 & 7u32);
						v390 = { let v = words2(v388); let l = words2(splat(v389 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v393 = { let v = words2((lo::<2, 4>(shr64(v385, (32u64 as u32) % 64)))); let l = words2(splat(v389 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v395 = shl64(cat_w(v393, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
						v397 = orr_r(v395, cat_w(v390, R([vdupq_n_u32(0); 2])));
						v398 = v385;
						v401 = lt64s(v398, v397);
						v402 = bic_r(v10, v401);
						v404 = bsl_w(v402, v397, bsl_w(v401, v385, v387));
						v405 = v386.wrapping_shl(1u32 as u32);
						if ((v405 < 8u32)) {
							(v385, v386, v387) = (v404, v405, v404);
							continue 'l55;
						} else {
							'b64: {
								v409 = (v336 <= 1u32);
								if v409 {
									v416 = v404;
									break 'b64;
								} else {
									'b70: {
										v413 = ceq_r(v334, splat(0u32 as u32));
										v414 = any(&v413);
										if v414 {
											v420 = mul_r(splat(2u32 as u32), v335);
											v423 = add64(splat64(v44 as u64), mul64(cat_w(v420, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											{ let i = words2(v420); stj_u32(v413, (lo::<2, 4>(v404)), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v426 = add_r(v420, splat(1u32 as u32));
											v429 = add64(splat64(v44 as u64), mul64(cat_w(v426, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											{ let i = words2(v426); stj_u32(v413, (lo::<2, 4>(shr64(v404, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b70;
										} else {
											break 'b70;
										}
									}
									'b78: {
										v437 = (((v44.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v439 = ((v437 as u64)).wrapping_shl(32u64 as u32);
										v441 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
										v443 = (v439 | ((v441 as u64)));
										if ((1u32 < v336)) {
											(v446, v447) = (v443, 1u32);
											'l77: loop {
												'b87: {
													v448 = 2u32.wrapping_mul(v447);
													v453 = (((v44.wrapping_add((((v448.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v455 = ((v453 as u64)).wrapping_shl(32u64 as u32);
													v459 = (((v44.wrapping_add((((v448 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v461 = (v455 | ((v459 as u64)));
													v462 = (v446 as i64);
													if ((v462 < ((v461 as i64)))) {
														v471 = v446;
														break 'b87;
													} else {
														v471 = v461;
														break 'b87;
													}
												}
												v472 = v447.wrapping_add(1u32);
												if ((v472 < v336)) {
													(v446, v447) = (v471, v472);
													continue 'l77;
												} else {
													v466 = v471;
													break 'b78;
												}
											}
										} else {
											v466 = v443;
											break 'b78;
										}
									}
									v416 = splat64(v466 as u64);
									break 'b64;
								}
							}
							v417 = v416;
							v418 = v332;
							(v479, v480, v481) = (v418, 1u32, splat64(v59 as u64));
							'l69: loop {
								v482 = lo::<2, 4>(v479);
								v483 = (v480 & 7u32);
								v484 = { let v = words2(v482); let l = words2(splat(v483 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								v487 = { let v = words2((lo::<2, 4>(shr64(v479, (32u64 as u32) % 64)))); let l = words2(splat(v483 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								v489 = shl64(cat_w(v487, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
								v491 = orr_r(v489, cat_w(v484, R([vdupq_n_u32(0); 2])));
								v492 = v479;
								v495 = lt64s(v492, v491);
								v496 = bic_r(v10, v495);
								v498 = bsl_w(v496, v479, bsl_w(v495, v491, v481));
								v499 = v480.wrapping_shl(1u32 as u32);
								if ((v499 < 8u32)) {
									(v479, v480, v481) = (v498, v499, v498);
									continue 'l69;
								} else {
									'b79: {
										if v409 {
											v509 = v498;
											break 'b79;
										} else {
											'b86: {
												v506 = ceq_r(v334, splat(0u32 as u32));
												v507 = any(&v506);
												if v507 {
													v516 = mul_r(splat(2u32 as u32), v335);
													v519 = add64(splat64(v44 as u64), mul64(cat_w(v516, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													{ let i = words2(v516); stj_u32(v506, (lo::<2, 4>(v498)), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v522 = add_r(v516, splat(1u32 as u32));
													v525 = add64(splat64(v44 as u64), mul64(cat_w(v522, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													{ let i = words2(v522); stj_u32(v506, (lo::<2, 4>(shr64(v498, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b86;
												} else {
													break 'b86;
												}
											}
											'b93: {
												v533 = (((v44.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v535 = ((v533 as u64)).wrapping_shl(32u64 as u32);
												v537 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v539 = (v535 | ((v537 as u64)));
												if ((1u32 < v336)) {
													(v542, v543) = (v539, 1u32);
													'l92: loop {
														'b96: {
															v544 = 2u32.wrapping_mul(v543);
															v549 = (((v44.wrapping_add((((v544.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v551 = ((v549 as u64)).wrapping_shl(32u64 as u32);
															v555 = (((v44.wrapping_add((((v544 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v557 = (v551 | ((v555 as u64)));
															v558 = (v542 as i64);
															if ((v558 < ((v557 as i64)))) {
																v567 = v557;
																break 'b96;
															} else {
																v567 = v542;
																break 'b96;
															}
														}
														v568 = v543.wrapping_add(1u32);
														if ((v568 < v336)) {
															(v542, v543) = (v567, v568);
															continue 'l92;
														} else {
															v562 = v567;
															break 'b93;
														}
													}
												} else {
													v562 = v539;
													break 'b93;
												}
											}
											v509 = splat64(v562 as u64);
											break 'b79;
										}
									}
									v510 = v509;
									v512 = cne_r(v97, splat(0u32 as u32));
									v513 = bic_r(v10, v512);
									v514 = any(&v513);
									if v514 {
										v575 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v576 = fla(cx.fp as u64 + 63248, 104);
										v577 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										v578 = 16u32.wrapping_mul(v125);
										sta_u64(add64(v575, cat_w(add_r(v577, splat(v578 as u32)), R([vdupq_n_u32(0); 2]))), v513, v417);
										v583 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v584 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										sta_u64(add64(v583, cat_w(add_r(add_r(v584, splat(v578 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v513, v510);
										return;
									} else {
										return;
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

/// `wave_head_write_inner`, called.
pub(super) unsafe fn ib097c9fe278c08fe(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v43: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v132: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v133: R<2>;
	let mut v136: u32;
	let mut v137: R<4>;
	let mut v139: u32;
	let mut v140: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: u32;
	let mut v146: R<4>;
	let mut v148: u32;
	let mut v149: R<4>;
	let mut v151: u32;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v191: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: R<4>;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v213: u64;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: u64;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v226: R<4>;
	let mut v230: u64;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v260: R<2>;
	let mut v264: R<2>;
	let mut v270: R<2>;
	let mut v271: R<4>;
	let mut v277: R<2>;
	let mut v280: R<4>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v289: R<2>;
	let mut v293: R<2>;
	let mut v294: R<4>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v314: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v461: R<2>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<4>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v363: R<2>;
	let mut v364: R<4>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v482: R<4>;
	let mut v483: R<2>;
	let mut v327: u32;
	let mut v328: R<4>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v373: R<2>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v335: R<2>;
	let mut v338: R<4>;
	let mut v381: bool;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v492: u32;
	let mut v493: R<4>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v524: R<4>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: bool;
	let mut v530: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v348: R<4>;
	let mut v353: R<4>;
	let mut v354: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: bool;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v534: R<2>;
	let mut v540: R<2>;
	let mut v546: R<2>;
	let mut v548: R<4>;
	let mut v549: R<2>;
	let mut v552: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v405: u32;
	let mut v406: R<4>;
	let mut v408: R<2>;
	let mut v409: bool;
	let mut v383: R<2>;
	let mut v385: u32;
	let mut v387: R<4>;
	let mut v392: R<4>;
	let mut v393: i32;
	let mut v397: R<2>;
	let mut v422: bool;
	let mut v418: R<2>;
	let mut v559: R<4>;
	let mut v587: R<2>;
	let mut v591: R<2>;
	let mut v592: R<4>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v413: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v575: u32;
	let mut v576: R<4>;
	let mut v577: R<4>;
	let mut v579: R<2>;
	let mut v597: bool;
	let mut v442: u32;
	let mut v443: R<4>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v424: R<2>;
	let mut v427: R<4>;
	let mut v585: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v450: R<2>;
	let mut v609: u32;
	let mut v610: R<4>;
	let mut v612: R<2>;
	let mut v613: bool;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v617: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v633: R<2>;
	let mut v639: R<2>;
	let mut v641: R<4>;
	let mut v646: R<4>;
	let mut v647: R<2>;
	let mut v650: R<2>;
	let mut v651: bool;
	let mut v653: u32;
	let mut v654: R<4>;
	let mut v655: R<4>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: bool;
	let mut v670: u32;
	let mut v671: R<4>;
	let mut v672: u32;
	let mut v673: R<4>;
	let mut v675: R<2>;
	v13 = k;
	v43 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64 + 7936);
	v77 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64 + 49664);
	{ let f = [(v79 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v77 as u64) as *mut u8, 176); }
	{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v76 as u64) as *mut u8, 176); }
	v82 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v104 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v109 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v104, splat(v109 as u32));
			v111 = v110;
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				'b8: {
					v116 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v117 = (v116 != 0u32);
					if v117 {
						v132 = splat(if v117 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v128 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v130 = bsl_r(v112, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
						v132 = v130;
						break 'b8;
					}
				}
				v133 = bsl_r(v112, v132, v110);
				v120 = v133;
				break 'b7;
			} else {
				v120 = v110;
				break 'b7;
			}
		}
		v121 = v120;
		v122 = and_r(v13, v121);
		v123 = bic_r(v13, v122);
		v124 = any(&v123);
		if v124 {
			v136 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v137 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, splat(v136 as u32));
			v139 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, splat(v139 as u32));
			v142 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, splat(v142 as u32));
			v145 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v146 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, splat(v145 as u32));
			v148 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, splat(v148 as u32));
			v151 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v152 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, splat(v151 as u32));
			v153 = add64(v149, splat64(324u64 as u64));
			v154 = lda_u32(v153, v123);
			v161 = lda_u32(add64(v149, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v154, v104), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v123);
			v164 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v165 = and_r(v123, v164);
			v166 = orr_r(v122, v165);
			v167 = bic_r(v123, v166);
			v168 = any(&v167);
			if v168 {
				v171 = (((v93 as u64)) as *const u32).read_unaligned();
				v173 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v174 = i48c8abaeefbf47be(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, v137, v146, v149, v104, v171);
				v175 = i0d79973af54f4a04(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, v137, v146, v149, v104, v171, v173);
				v176 = cne_r(v175, splat(4294967295u32 as u32));
				v178 = and_r(v176, cne_r(v175, splat(4294967294u32 as u32)));
				v180 = and_r(v178, cne_r(v175, splat(4294967293u32 as u32)));
				v184 = ceq_r(and_r(v180, cne_r(v175, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
				v185 = and_r(v167, v184);
				v186 = orr_r(v166, v185);
				v187 = bic_r(v167, v186);
				v188 = any(&v187);
				if v188 {
					'b17: {
						v191 = lda_u32(v153, v187);
						v198 = lda_u32(add64(v149, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v191, v104), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v187);
						v199 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v137, v198, splat(v171 as u32));
						v200 = and_r(v161, splat(268435455u32 as u32));
						v204 = lda_u32(add64(v137, cat_w(add_r(v199, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v187);
						v205 = fla(cx.fp as u64 + 23552, 48);
						v206 = v90.wrapping_add(56u64);
						v207 = (((v206 as u64)) as *const u32).read_unaligned();
						v208 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, splat(v207 as u32));
						v209 = v90.wrapping_add(60u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, splat(v210 as u32));
						v212 = fla(cx.fp as u64 + 25088, 48);
						v213 = (l64(v208)[first(&v187)] as u64);
						v215 = eq64(v208, splat64(v213 as u64));
						v216 = bic_r(v187, v215);
						v217 = (l64(v211)[first(&v187)] as u64);
						v219 = eq64(v211, splat64(v217 as u64));
						v220 = bic_r(v187, v219);
						v221 = orr_r(v216, v220);
						v222 = any(&v221);
						if v222 {
							i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, v208, v211, 5u32, v173, 2u32);
							v226 = fla(cx.fp as u64 + 35840, 48);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), at((cx.fp as u64 + 35840), iota(0), 48), &v187, 48);
							break 'b17;
						} else {
							i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, v213, v217, 5u32, v173, 2u32);
							v230 = (cx.fp as u64 + 35840);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), [(v230 as u64); 8], &v187, 48);
							break 'b17;
						}
					}
					'b22: {
						cpy(at((cx.fp as u64 + 23552), iota(0), 48), at((cx.fp as u64 + 25088), iota(0), 48), &v187, 48);
						v235 = add_r(splat(v173.wrapping_mul(8u32) as u32), v175);
						v237 = lda_u32(add64(v146, splat64(324u64 as u64)), v187);
						v243 = lda_u32(add64(v146, cat_w(add_r(add_r(v237, mul_r(splat(128u32 as u32), v235)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v187);
						v244 = cne_r(v243, splat(0u32 as u32));
						v245 = i31a6af4c42edf975(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v137, v146, v149, v104, v171);
						v247 = cne_r(v245, splat(4294967295u32 as u32));
						v248 = and_r(v187, v247);
						v249 = any(&v248);
						if v249 {
							v251 = i5ef029b0bd35b17e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v248, splat64(v76 as u64), v137, v140, v143, v146, v205, v149, v152, v104, v171, v173);
							v253 = ceq_r(v251, splat(4294967295u32 as u32));
							v254 = and_r(v248, v253);
							v255 = orr_r(v186, v254);
							v256 = bic_r(v248, v255);
							v257 = any(&v256);
							if v257 {
								'b28: {
									v264 = mul_r(splat(4u32 as u32), v251);
									v270 = lda_u32(add64(v152, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v264, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v256);
									v271 = cat_w(v270, R([vdupq_n_u32(0); 2]));
									v277 = lda_u32(add64(v152, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v264, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v256);
									v280 = add64(v271, sx64(v277));
									v281 = cne_r(v200, splat(268435455u32 as u32));
									v284 = and_r(v281, cne_r(v200, splat(268435454u32 as u32)));
									v285 = and_r(v256, v284);
									v286 = any(&v285);
									if v286 {
										v289 = add_r(splat(5u32 as u32), v175);
										v293 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v285, v289), 4);
										v294 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v285, v76, v293);
										(v312, v313) = (v285, splat(0u32 as u32));
										'l27: loop {
											'b39: {
												v314 = any(&v312);
												if v314 {
													v322 = clt_r(v313, v204);
													v323 = and_r(v312, v322);
													v324 = any(&v323);
													if v324 {
														v327 = (words2(v313)[first(&v323)] as u32);
														v328 = if17f520cbbb49b4f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v323, splat64(v76 as u64), v137, v140, v143, v146, v205, v149, v104, v199, v327);
														i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v323, v294, v200, v313, v328);
														v330 = bic_r(v323, v255);
														v331 = any(&v330);
														if v331 {
															v335 = bsl_r(v330, add_r(v313, splat(1u32 as u32)), v313);
															(v312, v313) = (v330, v335);
															continue 'l27;
														} else {
															break 'b39;
														}
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											}
											'b51: {
												v316 = bic_r(v285, v255);
												v317 = v244;
												v318 = and_r(v316, v317);
												v319 = any(&v318);
												if v319 {
													v338 = i5f6ea726782a1f48(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v318, splat64(v76 as u64), v137, v146, v205, v149, v104);
													i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v318, v294, v200, v204, v338);
													break 'b51;
												} else {
													break 'b51;
												}
											}
											v343 = eq64(v271, splat64((0i64 as i64) as u64));
											v344 = bic_r(v316, v343);
											v346 = bsl_r(v344, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v348 = lda_u64(add64(v294, splat64(600u64 as u64)), v316);
											v353 = add64(v294, add64(v348, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 2]))));
											v354 = v346;
											sta_u32(v353, v316, v354);
											i56106cce737ca53d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v316, v294, v200, v354);
											break 'b28;
										}
									} else {
										break 'b28;
									}
								}
								v302 = lda_u32(add64(v152, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v264, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v256);
								v303 = eq64(v271, v280);
								v306 = orr_r(v303, ceq_r(v302, splat(268435455u32 as u32)));
								v307 = and_r(v256, v306);
								v308 = orr_r(v255, v307);
								v309 = bic_r(v256, v308);
								v310 = any(&v309);
								if v310 {
									'b48: {
										v358 = i627cb29a16cd9a14(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v309, v137, v146, v149, v104, v171);
										v359 = add_r(splat(5u32 as u32), v358);
										v363 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v309, v359), 4);
										v364 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v309, v76, v363);
										v366 = lt64s(splat64((0i64 as i64) as u64), v271);
										v367 = and_r(v309, v366);
										v368 = any(&v367);
										if v368 {
											(v379, v380) = (v367, splat(0u32 as u32));
											'l47: loop {
												'b61: {
													v381 = any(&v379);
													if v381 {
														v400 = clt_r(v380, v204);
														v401 = and_r(v379, v400);
														v402 = any(&v401);
														if v402 {
															v405 = (words2(v380)[first(&v401)] as u32);
															v406 = if17f520cbbb49b4f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v401, splat64(v76 as u64), v137, v140, v143, v146, v205, v149, v104, v199, v405);
															i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v401, v364, v302, v380, v406);
															v408 = bic_r(v401, v308);
															v409 = any(&v408);
															if v409 {
																v413 = bsl_r(v408, add_r(v380, splat(1u32 as u32)), v380);
																(v379, v380) = (v408, v413);
																continue 'l47;
															} else {
																break 'b61;
															}
														} else {
															break 'b61;
														}
													} else {
														break 'b61;
													}
												}
												v383 = bic_r(v367, v308);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v383, v364, v302, v204, v271);
												v385 = ((-1i64 as i32) as u32);
												v387 = lda_u64(add64(v364, splat64(600u64 as u64)), v383);
												v392 = add64(v364, add64(v387, cat_w(mul_r(splat(4u32 as u32), v302), R([vdupq_n_u32(0); 2]))));
												v393 = (v385 as i32);
												sta_u32(v392, v383, splat(v393 as u32));
												i56106cce737ca53d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v383, v364, v302, splat(v393 as u32));
												v397 = bsl_r(v383, add_r(v302, splat(1u32 as u32)), v302);
												v373 = v397;
												break 'b48;
											}
										} else {
											v373 = v302;
											break 'b48;
										}
									}
									'b63: {
										v375 = lt64s(splat64((0i64 as i64) as u64), v280);
										v376 = and_r(v309, v375);
										v377 = any(&v376);
										if v377 {
											(v420, v421) = (v376, splat(0u32 as u32));
											'l62: loop {
												'b76: {
													v422 = any(&v420);
													if v422 {
														v437 = clt_r(v421, v204);
														v438 = and_r(v420, v437);
														v439 = any(&v438);
														if v439 {
															v442 = (words2(v421)[first(&v438)] as u32);
															v443 = if17f520cbbb49b4f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v438, splat64(v76 as u64), v137, v140, v143, v146, v205, v149, v104, v199, v442);
															i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v438, v364, v373, v421, v443);
															v445 = bic_r(v438, v308);
															v446 = any(&v445);
															if v446 {
																v450 = bsl_r(v445, add_r(v421, splat(1u32 as u32)), v421);
																(v420, v421) = (v445, v450);
																continue 'l62;
															} else {
																break 'b76;
															}
														} else {
															break 'b76;
														}
													} else {
														break 'b76;
													}
												}
												v424 = bic_r(v376, v308);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v424, v364, v373, v204, v280);
												v427 = lda_u64(add64(v364, splat64(600u64 as u64)), v424);
												sta_u32(add64(v364, add64(v427, cat_w(mul_r(splat(4u32 as u32), v373), R([vdupq_n_u32(0); 2])))), v424, splat((1i64 as i32) as u32));
												i56106cce737ca53d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v424, v364, v373, splat((1i64 as i32) as u32));
												break 'b63;
											}
										} else {
											break 'b63;
										}
									}
									v418 = orr_r(v308, v309);
									v260 = v418;
									break 'b22;
								} else {
									v260 = v308;
									break 'b22;
								}
							} else {
								v260 = v255;
								break 'b22;
							}
						} else {
							v260 = v186;
							break 'b22;
						}
					}
					v261 = bic_r(v187, v260);
					v262 = any(&v261);
					if v262 {
						v454 = ceq_r(v200, splat(268435455u32 as u32));
						v455 = and_r(v261, v454);
						v456 = orr_r(v260, v455);
						v457 = bic_r(v261, v456);
						v458 = any(&v457);
						if v458 {
							'b42: {
								v461 = lda_u32(v153, v457);
								v468 = lda_u32(add64(v149, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v461, v104), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v457);
								v470 = v468;
								v471 = v244;
								v472 = and_r(v457, v471);
								v473 = fla(cx.fp as u64 + 23584, 48);
								v474 = ld_u32(((cx.fp as u64 + 23584)) as *const u8, iota(0), 48);
								v476 = and_r(v244, cne_r(v474, splat(0u32 as u32)));
								v477 = v476;
								v478 = and_r(v457, v477);
								v479 = any(&v478);
								if v479 {
									v482 = fla(cx.fp as u64 + 27392, 128);
									v483 = i5c1831ce47a4c73f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v478, splat64(v76 as u64), v137, v140, v143, v146, v205, v149, v104, v199, v482);
									break 'b42;
								} else {
									break 'b42;
								}
							}
							'b58: {
								v486 = v470;
								v488 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v486.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v489 = and_r(v457, v488);
								v490 = any(&v489);
								if v490 {
									'b64: {
										v492 = (((v206 as u64)) as *const u32).read_unaligned();
										v493 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v489, v76, splat(v492 as u32));
										v494 = i357774e64467366d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v489, splat64(v76 as u64), v137, v140, v143, v146, v205, v149, v104, v199, v174);
										v495 = mul_r(splat(8u32 as u32), v200);
										sta_u32(add64(v493, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v489, v174);
										sta_u32(add64(v493, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v489, v494);
										sta_u32(add64(v493, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v489, splat(0u32 as u32));
										sta_u32(add64(v493, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v489, splat(268435455u32 as u32));
										v524 = add64(v493, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
										v525 = and_r(v489, v477);
										v526 = bic_r(v489, v477);
										v527 = any(&v525);
										if v527 {
											v534 = mul_r(splat(8u32 as u32), v174);
											v540 = lda_u32(add64(v146, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v534, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v525);
											v546 = lda_u32(add64(v146, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v534, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v525);
											v548 = ie5bd4561ee01f0b7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v525, v76, v540, v494, sub_r(v546, splat(1u32 as u32)));
											v549 = lo::<2, 4>(v548);
											v552 = v549;
											break 'b64;
										} else {
											v552 = splat(v43 as u32);
											break 'b64;
										}
									}
									'b77: {
										sta_u32(v524, v489, bsl_r(v526, splat(0u32 as u32), v552));
										v559 = add64(v493, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
										sta_u32(v559, v489, bsl_r(v526, splat(0u32 as u32), splat(1u32 as u32)));
										sta_u32(add64(v493, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v489, splat(0u32 as u32));
										sta_u32(add64(v493, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v489, splat(0u32 as u32));
										if v527 {
											v575 = (((v209 as u64)) as *const u32).read_unaligned();
											v576 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v525, v76, splat(v575 as u32));
											v577 = fla(cx.fp as u64 + 27392, 128);
											v579 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											i631bb29cdffc2776(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v525, splat64(v76 as u64), v146, v205, v576, v175, v577, v204, splat(if false { u32::MAX } else { 0 }), orr_r(v579, add_r(v200, splat(1u32 as u32))));
											break 'b77;
										} else {
											break 'b77;
										}
									}
									v585 = orr_r(v456, v489);
									v530 = v585;
									break 'b58;
								} else {
									v530 = v456;
									break 'b58;
								}
							}
							v531 = bic_r(v457, v530);
							v532 = any(&v531);
							if v532 {
								v587 = add_r(splat(5u32 as u32), v175);
								v591 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v531, v587), 4);
								v592 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v531, v76, v591);
								(v595, v596) = (v531, splat(0u32 as u32));
								'l73: loop {
									'b84: {
										v597 = any(&v595);
										if v597 {
											v604 = clt_r(v596, v204);
											v605 = and_r(v595, v604);
											v606 = any(&v605);
											if v606 {
												v609 = (words2(v596)[first(&v605)] as u32);
												v610 = if17f520cbbb49b4f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v605, splat64(v76 as u64), v137, v140, v143, v146, v205, v149, v104, v199, v609);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v605, v592, v200, v596, v610);
												v612 = bic_r(v605, v530);
												v613 = any(&v612);
												if v613 {
													v617 = bsl_r(v612, add_r(v596, splat(1u32 as u32)), v596);
													(v595, v596) = (v612, v617);
													continue 'l73;
												} else {
													break 'b84;
												}
											} else {
												break 'b84;
											}
										} else {
											break 'b84;
										}
									}
									'b89: {
										v599 = and_r(v531, v471);
										v600 = bic_r(v531, v471);
										v601 = any(&v599);
										if v601 {
											v620 = ide8a717e51fd6be6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v599, v137, v146, v149, v104, v171, v173);
											v621 = i22a11348713c33b9(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v599, splat64(v76 as u64), v137, v140, v143, v146, v205, v149, v152, v104, v199, v620, v171, v173);
											v624 = v621;
											break 'b89;
										} else {
											v624 = splat(v43 as u32);
											break 'b89;
										}
									}
									'b92: {
										v625 = bsl_r(v600, splat(4294967295u32 as u32), v624);
										if v601 {
											v633 = lda_u32(add64(v152, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v625), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v599);
											i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v599, v592, v200, v204, cat_w(sub_r(splat(4294967295u32 as u32), v633), R([vdupq_n_u32(0); 2])));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									'b95: {
										v639 = v486;
										v641 = lda_u64(add64(v592, splat64(600u64 as u64)), v531);
										v646 = add64(v592, add64(v641, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 2]))));
										v647 = v639;
										sta_u32(v646, v531, v647);
										i56106cce737ca53d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v531, v592, v200, v647);
										v650 = and_r(v531, v477);
										v651 = any(&v650);
										if v651 {
											v653 = (((v209 as u64)) as *const u32).read_unaligned();
											v654 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v650, v76, splat(v653 as u32));
											v655 = fla(cx.fp as u64 + 27392, 128);
											v656 = i357774e64467366d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v650, splat64(v76 as u64), v137, v140, v143, v146, v205, v149, v104, v199, v174);
											v657 = cne_r(v656, splat(4294967295u32 as u32));
											v658 = R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i631bb29cdffc2776(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v650, splat64(v76 as u64), v146, v205, v654, v175, v655, v204, v657, orr_r(v658, add_r(v200, splat(1u32 as u32))));
											break 'b95;
										} else {
											break 'b95;
										}
									}
									v666 = and_r(v476, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v486.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v667 = and_r(v531, v666);
									v668 = any(&v667);
									if v668 {
										v670 = (((v209 as u64)) as *const u32).read_unaligned();
										v671 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v667, v76, splat(v670 as u32));
										v672 = (((v206 as u64)) as *const u32).read_unaligned();
										v673 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v667, v76, splat(v672 as u32));
										v675 = lda_u32(add64(v673, splat64(360u64 as u64)), v667);
										ic1110106bbbefd4f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v667, v671, v675, v175, v592, v200);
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

/// `k0_pass_place_inner`, called.
pub(super) unsafe fn ib0b28fea3594aed6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v9: R<2>;
	let mut v39: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v126: u64;
	let mut v128: R<4>;
	let mut v130: u32;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v139: R<4>;
	let mut v142: R<4>;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: i64;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: R<4>;
	let mut v163: R<2>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v173: u64;
	let mut v174: R<4>;
	let mut v179: u32;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v187: u32;
	v9 = k;
	v39 = 0u32;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64 + 7936);
	v58 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64 + 50176);
	{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v58 as u64) as *mut u8, 176); }
	{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v57 as u64) as *mut u8, 176); }
	v63 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v9, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v9, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v9, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v9, v102);
		v104 = bic_r(v9, v103);
		v105 = any(&v104);
		if v105 {
			'b14: {
				v116 = fla(cx.fp as u64 + 26624, 4);
				{ let i = words2(iota(0)); stj_u32(v104, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 26624)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v118 = fla(cx.fp as u64 + 19968, 200);
				v119 = fla(cx.fp as u64 + 26368, 4);
				v120 = i592591ae49ee4279(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, splat64(v57 as u64), v71, v74, v85, v118, v119);
				v122 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, v57, splat(v122 as u32));
				v124 = fla(cx.fp as u64 + 33280, 176);
				cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v57 as u64); 8], &v104, 176);
				v126 = (((v74 as u64)) as *const u64).read_unaligned();
				v128 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v104, v124, splat(((v126 as u32)) as u32));
				v130 = (((v71.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v131 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, v57, splat(v130 as u32));
				v133 = lda_u64(add64(v128, splat64(328u64 as u64)), v104);
				v134 = lo::<2, 4>(v133);
				v135 = fla(cx.fp as u64 + 28160, 136);
				zro(at((cx.fp as u64 + 28160), iota(0), 136), &v104, 136);
				zro(at((cx.fp as u64 + 28160), iota(0), 136), &v104, 32);
				{ let i = words2(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64 + 28160)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v139 = fla(cx.fp as u64 + 28192, 136);
				zro(at((cx.fp as u64 + 28192), iota(0), 136), &v104, 32);
				{ let i = words2(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64 + 28192)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v142 = fla(cx.fp as u64 + 28224, 136);
				zro(at((cx.fp as u64 + 28224), iota(0), 136), &v104, 64);
				{ let i = words2(iota(0)); stj_u64(v104, splat64(0u64 as u64), |j| (((cx.fp as u64 + 28224)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v145 = fla(cx.fp as u64 + 28288, 136);
				{ let i = words2(iota(0)); stj_u8(v104, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 28288)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v147 = fla(cx.fp as u64 + 28292, 136);
				v149 = (((v74.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v104, splat(((v149 as i32)) as u32), |j| (((cx.fp as u64 + 28292)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				if v105 {
					(v154, v155) = (0u32, splat(v39 as u32));
					'l13: loop {
						v156 = add64(v135, splat64(32u64 as u64));
						v157 = (v154 as u64);
						v158 = v157.wrapping_mul(4u64);
						v159 = add64(v156, splat64(v158 as u64));
						v163 = bsl_r(v104, add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(1u32 as u32)))), v155);
						v170 = lda_u32(add64(v123, cat_w(add_r(v163, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v85), splat(v154 as u32)))), R([vdupq_n_u32(0); 2]))), v104);
						{ let i = words2(iota(0)); stj_u32(v104, v170, |j| (((cx.fp as u64 + 28160).wrapping_add(32u64).wrapping_add((v158 as u64))).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
						v172 = add64(v135, splat64(64u64 as u64));
						v173 = v157.wrapping_mul(8u64);
						v174 = add64(v172, splat64(v173 as u64));
						v179 = (((v71.wrapping_add((((4u32.wrapping_add(v154) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v180 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, v57, splat(v179 as u32));
						{ let i = words2(iota(0)); stj_u64(v104, v180, |j| (((cx.fp as u64 + 28160).wrapping_add(64u64).wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
						if v105 {
							v187 = v154.wrapping_add(1u32);
							if v105 {
								if ((v187 < 8u32)) {
									(v154, v155) = (v187, v163);
									continue 'l13;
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
				} else {
					break 'b14;
				}
			}
			v183 = id8a55a95780452f2(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, v118, v135, v120, v116);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_source_count_inner`, called.
pub(super) unsafe fn ib0ea201c6013ae7f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v81: R<4>;
	let mut v83: R<2>;
	let mut v87: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v164: u64;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u32;
	let mut v180: R<4>;
	let mut v183: u64;
	let mut v184: u32;
	let mut v185: u32;
	let mut v187: u64;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v209: R<4>;
	v10 = k;
	v52 = (l64(a3)[first(&v10)] as u64);
	v54 = eq64(a3, splat64(v52 as u64));
	v55 = bic_r(v10, v54);
	v56 = any(&v55);
	if v56 {
		v58 = (cx.fp as u64 + 7936);
		v59 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v61 = (cx.fp as u64 + 41472);
		{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v59 as u64) as *mut u8, 176); }
		{ let f = [(v59 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
		v64 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
		v66 = ceq_r(v64, splat(4294967295u32 as u32));
		v67 = and_r(v10, v66);
		v68 = bic_r(v10, v67);
		v69 = any(&v68);
		if v69 {
			'b7: {
				v73 = (words2(v64)[first(&v68)] as u32);
				v74 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v68, a5, a3, v73);
				v76 = lda_u32(add64(a3, splat64(12u64 as u64)), v68);
				v81 = bsl_w(v68, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v64, v76), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v83 = lda_u32(add64(a3, splat64(16u64 as u64)), v68);
				v87 = bsl_w(v68, add64(splat64(a2 as u64), cat_w(mul_r(v64, v83), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v93 = mul64(cat_w(mul_r(v64, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v95 = bsl_w(v68, add64(splat64(a4 as u64), v93), splat64(a4 as u64));
				v97 = bsl_w(v68, add64(splat64(a5 as u64), v93), splat64(a5 as u64));
				v100 = add_r(mul_r(sub_r(splat(a27 as u32), v74), splat(8u32 as u32)), a28);
				v101 = lda_u32(a3, v68);
				v106 = lda_u32(add64(v95, mul64(cat_w(add_r(splat(0u32 as u32), v101), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v68);
				v107 = cge_r(v100, v106);
				v108 = v107;
				v109 = bic_r(v68, v108);
				v110 = any(&v109);
				if v110 {
					v114 = lda_u32(add64(v97, splat64(360u64 as u64)), v109);
					v115 = cne_r(v114, splat(0u32 as u32));
					v116 = v115;
					v117 = bic_r(v109, v116);
					v119 = lda_u32(add64(v97, splat64(364u64 as u64)), v117);
					v122 = bsl_r(v109, orr_r(v115, cne_r(v119, splat(0u32 as u32))), v107);
					v125 = v122;
					break 'b7;
				} else {
					v125 = v107;
					break 'b7;
				}
			}
			v126 = v125;
			v127 = and_r(v68, v126);
			v128 = orr_r(v67, v127);
			v129 = bic_r(v68, v128);
			v130 = any(&v129);
			if v130 {
				v133 = lda_u32(add64(v81, splat64(0u64 as u64)), v129);
				v134 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v58, v133);
				v136 = lda_u32(add64(v81, splat64(4u64 as u64)), v129);
				v137 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v58, v136);
				v138 = add64(v81, splat64(20u64 as u64));
				v139 = lda_u32(v138, v129);
				v140 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v58, v139);
				v141 = lda_u32(v87, v129);
				v142 = (words2(v141)[first(&v129)] as u32);
				v143 = ib9b03858e4665080(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v129, v134, v140, v137, v100, v142, 1u32);
				v145 = ceq_r(v143, splat(4294967295u32 as u32));
				v146 = and_r(v129, v145);
				v147 = orr_r(v128, v146);
				v148 = bic_r(v129, v147);
				v149 = any(&v148);
				if v149 {
					'b14: {
						v152 = fla(cx.fp as u64 + 20736, 48);
						v153 = add64(v81, splat64(24u64 as u64));
						v154 = lda_u32(v153, v148);
						v155 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v154);
						v157 = lda_u32(add64(v81, splat64(64u64 as u64)), v148);
						v158 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v157);
						v160 = lda_u32(add64(v87, splat64(12u64 as u64)), v148);
						v162 = lda_u32(add64(v87, splat64(8u64 as u64)), v148);
						v163 = fla(cx.fp as u64 + 22272, 48);
						v164 = (l64(v155)[first(&v148)] as u64);
						v166 = eq64(v155, splat64(v164 as u64));
						v167 = bic_r(v148, v166);
						v168 = (l64(v158)[first(&v148)] as u64);
						v170 = eq64(v158, splat64(v168 as u64));
						v171 = bic_r(v148, v170);
						v172 = orr_r(v167, v171);
						v173 = any(&v172);
						if v173 {
							v176 = (l64(v81)[first(&v148)] as u64);
							v177 = (words2(v160)[first(&v148)] as u32);
							v178 = (words2(v162)[first(&v148)] as u32);
							i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v176, v155, v158, 8u32, v177, v178);
							v180 = fla(cx.fp as u64 + 27648, 48);
							cpy(at((cx.fp as u64 + 22272), iota(0), 48), at((cx.fp as u64 + 27648), iota(0), 48), &v148, 48);
							break 'b14;
						} else {
							v183 = (l64(v81)[first(&v148)] as u64);
							v184 = (words2(v160)[first(&v148)] as u32);
							v185 = (words2(v162)[first(&v148)] as u32);
							i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v183, v164, v168, 8u32, v184, v185);
							v187 = (cx.fp as u64 + 27648);
							cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v187 as u64); 8], &v148, 48);
							break 'b14;
						}
					}
					cpy(at((cx.fp as u64 + 20736), iota(0), 48), at((cx.fp as u64 + 22272), iota(0), 48), &v148, 48);
					v192 = lda_u32(add64(v81, splat64(8u64 as u64)), v148);
					v193 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v192);
					v195 = lda_u32(add64(v81, splat64(12u64 as u64)), v148);
					v196 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v195);
					v197 = lda_u32(v138, v148);
					v198 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v197);
					v199 = lda_u32(v153, v148);
					v200 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, v58, v199);
					v201 = id1d37746055df4e4(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v148, splat64(v58 as u64), v134, v193, v196, v198, v200, v152, v137, v100, v143, 1u32, splat64(0u64 as u64), splat(0u32 as u32));
					v203 = lda_u32(add64(v137, splat64(324u64 as u64)), v148);
					v209 = add64(v137, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v203, v100), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
					sta_u32(v209, v148, orr_r(splat(268435456u32 as u32), v201));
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
		i1f0540f768d419f8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v52, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_source_write_inner`, called.
pub(super) unsafe fn ib0f48babf93b2b3b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v50: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v117: R<2>;
	let mut v120: u32;
	let mut v121: R<4>;
	let mut v123: u32;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v133: R<2>;
	let mut v134: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: u64;
	let mut v145: u32;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: R<4>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: R<4>;
	let mut v161: u32;
	let mut v162: R<4>;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v181: R<4>;
	let mut v185: u64;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v196: u32;
	let mut v197: R<4>;
	let mut v200: R<4>;
	let mut v201: bool;
	let mut v204: u32;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v209: R<4>;
	let mut v211: u32;
	let mut v212: R<4>;
	let mut v214: u32;
	let mut v215: R<4>;
	let mut v216: u32;
	let mut v217: R<4>;
	let mut v218: u32;
	let mut v219: R<4>;
	let mut v221: R<2>;
	v10 = k;
	v50 = 0u64;
	v56 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3 as u64)) as *const u32).read_unaligned();
	v60 = (cx.fp as u64 + 7936);
	v61 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (cx.fp as u64 + 41984);
	{ let f = [(v63 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v61 as u64) as *mut u8, 176); }
	{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v60 as u64) as *mut u8, 176); }
	v66 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
	if ((v66 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v70 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, v66);
			v74 = a1.wrapping_add((((v66.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v77 = a2.wrapping_add(((v66.wrapping_mul(v58) as u64)));
			v83 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v84 = a4.wrapping_add(v83);
			v85 = a5.wrapping_add(v83);
			v88 = add_r(splat(a27.wrapping_sub(v70).wrapping_mul(8u32) as u32), a28);
			v93 = (((v84.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v94 = cge_r(v88, splat(v93 as u32));
			v95 = v94;
			v96 = bic_r(v10, v95);
			v97 = any(&v96);
			if v97 {
				'b8: {
					v100 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v101 = (v100 != 0u32);
					if v101 {
						v116 = splat(if v101 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v112 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v114 = bsl_r(v96, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
						v116 = v114;
						break 'b8;
					}
				}
				v117 = bsl_r(v96, v116, v94);
				v104 = v117;
				break 'b7;
			} else {
				v104 = v94;
				break 'b7;
			}
		}
		v105 = v104;
		v106 = and_r(v10, v105);
		v107 = bic_r(v10, v106);
		v108 = any(&v107);
		if v108 {
			v120 = (((v74.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v121 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v107, v60, splat(v120 as u32));
			v123 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v107, v60, splat(v123 as u32));
			v126 = lda_u32(add64(v124, splat64(324u64 as u64)), v107);
			v133 = lda_u32(add64(v124, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v126, v88), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v107);
			v134 = (((v77 as u64)) as *const u32).read_unaligned();
			v137 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
			v138 = and_r(v107, v137);
			v139 = orr_r(v106, v138);
			v140 = bic_r(v107, v139);
			v141 = any(&v140);
			if v141 {
				v144 = v74.wrapping_add(20u64);
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v146 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v140, v60, splat(v145 as u32));
				v147 = ib9b03858e4665080(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v140, v121, v146, v124, v88, v134, 1u32);
				v149 = ceq_r(v147, splat(4294967295u32 as u32));
				v150 = and_r(v140, v149);
				v151 = orr_r(v139, v150);
				v152 = bic_r(v140, v151);
				v153 = any(&v152);
				if v153 {
					'b17: {
						v156 = fla(cx.fp as u64 + 21248, 48);
						v157 = v74.wrapping_add(24u64);
						v158 = (((v157 as u64)) as *const u32).read_unaligned();
						v159 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, splat(v158 as u32));
						v161 = (((v74.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v162 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, splat(v161 as u32));
						v164 = (((v77.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v166 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v167 = fla(cx.fp as u64 + 22784, 48);
						v168 = (l64(v159)[first(&v152)] as u64);
						v170 = eq64(v159, splat64(v168 as u64));
						v171 = bic_r(v152, v170);
						v172 = (l64(v162)[first(&v152)] as u64);
						v174 = eq64(v162, splat64(v172 as u64));
						v175 = bic_r(v152, v174);
						v176 = orr_r(v171, v175);
						v177 = any(&v176);
						if v177 {
							i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v74, v159, v162, 8u32, v164, v166);
							v181 = fla(cx.fp as u64 + 28160, 48);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 28160), iota(0), 48), &v152, 48);
							break 'b17;
						} else {
							i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v74, v168, v172, 8u32, v164, v166);
							v185 = (cx.fp as u64 + 28160);
							cpy(at((cx.fp as u64 + 22784), iota(0), 48), [(v185 as u64); 8], &v152, 48);
							break 'b17;
						}
					}
					'b20: {
						cpy(at((cx.fp as u64 + 21248), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v152, 48);
						v189 = i8a4e6d2ef2dd2575(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v121, v124, v88, v134);
						v190 = v189;
						v191 = and_r(v152, v190);
						v192 = bic_r(v152, v190);
						v193 = any(&v191);
						if v193 {
							v196 = (((v74.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v197 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v191, v60, splat(v196 as u32));
							v200 = v197;
							break 'b20;
						} else {
							v200 = splat64(v50 as u64);
							break 'b20;
						}
					}
					'b23: {
						v201 = any(&v192);
						if v201 {
							v204 = (((v74.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v205 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v192, v60, splat(v204 as u32));
							v206 = bsl_w(v192, v205, v200);
							v209 = v206;
							break 'b23;
						} else {
							v209 = v200;
							break 'b23;
						}
					}
					v211 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v212 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, splat(v211 as u32));
					v214 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v215 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, splat(v214 as u32));
					v216 = (((v144 as u64)) as *const u32).read_unaligned();
					v217 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, splat(v216 as u32));
					v218 = (((v157 as u64)) as *const u32).read_unaligned();
					v219 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, splat(v218 as u32));
					v221 = id1d37746055df4e4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, splat64(v60 as u64), v121, v212, v215, v217, v219, v156, v124, v88, v147, 1u32, v209, and_r(v133, splat(268435455u32 as u32)));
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

