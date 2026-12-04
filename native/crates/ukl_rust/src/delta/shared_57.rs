//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `layer_serves`, called.
pub(super) unsafe fn i9a8a5542b47409ac(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v7: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v47: R<2>;
	let mut v63: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: R<4>;
	let mut v104: R<4>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v144: u32;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v168: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v170: R<2>;
	let mut v186: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v204: R<2>;
	let mut v208: R<2>;
	'b5: {
		v7 = k;
		v21 = (l64(a0)[first(&v7)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v7, v23);
		v25 = any(&v24);
		if v25 {
			v28 = ceq_r(a2, splat(0u32 as u32));
			v29 = and_r(v7, v28);
			v30 = bic_r(v7, v29);
			v31 = any(&v30);
			if v31 {
				v38 = lda_u32(add64(a0, splat64(56u64 as u64)), v30);
				v39 = cle_r(a2, v38);
				(v42, v43, v44) = (v30, splat(0u32 as u32), v39);
				'l6: loop {
					'b11: {
						v45 = any(&v42);
						if v45 {
							v57 = and_r(clt_r(v43, a2), v44);
							v58 = and_r(v42, v57);
							v59 = any(&v58);
							if v59 {
								v63 = lda_u64(add64(a0, splat64(24u64 as u64)), v58);
								v66 = lda_u8(add64(v63, cat_w(v43, R([vdupq_n_u32(0); 2]))), v58);
								v67 = v66;
								v74 = bsl_r(v58, ceq_r(v67, and_r((lo::<2, 4>(shrv64(a1, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v43), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v44);
								v75 = bic_r(v58, v29);
								v76 = any(&v75);
								if v76 {
									v80 = bsl_r(v75, add_r(v43, splat(1u32 as u32)), v43);
									(v42, v43, v44) = (v75, v80, v74);
									continue 'l6;
								} else {
									v47 = v74;
									break 'b11;
								}
							} else {
								v47 = v44;
								break 'b11;
							}
						} else {
							v47 = v44;
							break 'b11;
						}
					}
					v48 = v47;
					v49 = and_r(v30, v48);
					v50 = bsl_r(v49, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v51 = orr_r(v29, v49);
					v52 = bic_r(v30, v51);
					v53 = any(&v52);
					if v53 {
						'b18: {
							v83 = ceq_r(a2, splat(1u32 as u32));
							v84 = v83;
							v85 = and_r(v52, v84);
							v86 = add64(a0, splat64(32u64 as u64));
							v87 = lda_u64(v86, v85);
							v89 = and_r(v83, ne64(v87, splat64(0u64 as u64)));
							v90 = v89;
							v91 = and_r(v52, v90);
							v93 = lda_u32(add64(a0, splat64(40u64 as u64)), v91);
							v95 = and_r(v89, cne_r(v93, splat(2u32 as u32)));
							v96 = v95;
							v97 = and_r(v52, v96);
							v98 = any(&v97);
							if v98 {
								v101 = lda_u64(v86, v97);
								v104 = ie48652b40c73f82e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v97, v101, and_r((lo::<2, 4>(a1)), splat(15u32 as u32)));
								v106 = bsl_r(v97, ne64(v104, splat64(0u64 as u64)), v95);
								v109 = v106;
								break 'b18;
							} else {
								v109 = v95;
								break 'b18;
							}
						}
						v110 = v109;
						v111 = and_r(v52, v110);
						v112 = bsl_r(v111, splat(if true { u32::MAX } else { 0 }), v50);
						v113 = orr_r(v51, v111);
						v114 = bic_r(v52, v113);
						v115 = any(&v114);
						if v115 {
							v118 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v114), R([vdupq_n_u32(0); 2]));
							v119 = v118;
							v120 = bic_r(v114, v119);
							v121 = lda_u64(a0, v120);
							v123 = lda_u32(add64(v121, splat64(36u64 as u64)), v120);
							v124 = bsl_r(v120, v123, splat(0u32 as u32));
							(v127, v128, v129, v130) = (v114, splat(0u32 as u32), v113, v112);
							'l21: loop {
								'b26: {
									v131 = any(&v127);
									if v131 {
										v139 = clt_r(v128, v124);
										v140 = and_r(v127, v139);
										v141 = any(&v140);
										if v141 {
											v144 = (words2(v128)[first(&v140)] as u32);
											v145 = ib8659f7e7c6c2fee(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v140, a0, v144);
											v147 = lda_u32(add64(v145, splat64(0u64 as u64)), v140);
											v149 = lda_u32(add64(v145, splat64(4u64 as u64)), v140);
											v150 = ceq_r(v149, splat(2u32 as u32));
											v153 = orr_r(v150, ceq_r(v149, splat(3u32 as u32)));
											v154 = bic_r(v140, v153);
											v156 = and_r(cge_r(v147, a2), splat(1));
											v157 = ceq_r(v149, splat(0u32 as u32));
											v162 = cne_r(bsl_r(v154, and_r(and_r(v157, ceq_r(v147, a2)), splat(1)), v156), R([vdupq_n_u32(0); 2]));
											(v165, v166, v167) = (v140, splat(0u32 as u32), v162);
											'l27: loop {
												'b32: {
													v168 = any(&v165);
													if v168 {
														v181 = and_r(clt_r(v166, a2), v167);
														v182 = and_r(v165, v181);
														v183 = any(&v182);
														if v183 {
															v186 = add64(v145, splat64(8u64 as u64));
															v190 = lda_u16(add64(v186, cat_w(mul_r(splat(2u32 as u32), v166), R([vdupq_n_u32(0); 2]))), v182);
															v191 = v190;
															v198 = bsl_r(v182, ceq_r(v191, and_r((lo::<2, 4>(shrv64(a1, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v166), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v167);
															v199 = bic_r(v182, v129);
															v200 = any(&v199);
															if v200 {
																v204 = bsl_r(v199, add_r(v166, splat(1u32 as u32)), v166);
																(v165, v166, v167) = (v199, v204, v198);
																continue 'l27;
															} else {
																v170 = v198;
																break 'b32;
															}
														} else {
															v170 = v167;
															break 'b32;
														}
													} else {
														v170 = v167;
														break 'b32;
													}
												}
												v171 = bic_r(v140, v129);
												v172 = v170;
												v173 = and_r(v171, v172);
												v174 = bsl_r(v173, splat(if true { u32::MAX } else { 0 }), v130);
												v175 = orr_r(v129, v173);
												v176 = bic_r(v140, v175);
												v177 = any(&v176);
												if v177 {
													v208 = bsl_r(v176, add_r(v128, splat(1u32 as u32)), v128);
													(v127, v128, v129, v130) = (v176, v208, v175, v174);
													continue 'l21;
												} else {
													(v133, v134) = (v175, v174);
													break 'b26;
												}
											}
										} else {
											(v133, v134) = (v129, v130);
											break 'b26;
										}
									} else {
										(v133, v134) = (v129, v130);
										break 'b26;
									}
								}
								v135 = bic_r(v114, v133);
								v136 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v134);
								v35 = v136;
								break 'b5;
							}
						} else {
							v35 = v112;
							break 'b5;
						}
					} else {
						v35 = v50;
						break 'b5;
					}
				}
			} else {
				v35 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v33 = i950c814c1a852251(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v21, a1, a2);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `src_place_pass`, called.
pub(super) unsafe fn i9ab9495eef2f2f59(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<4>;
	let mut v52: R<2>;
	v0 = k;
	v11 = (l64(a0)[first(&v0)] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = (l64(a1)[first(&v0)] as u64);
	v17 = eq64(a1, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = orr_r(v14, v18);
	v20 = (l64(a3)[first(&v0)] as u64);
	v22 = eq64(a3, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		v29 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
		v30 = lda_u32(v29, v0);
		v32 = cne_r(v30, splat(0u32 as u32));
		v33 = bic_r(v0, v32);
		v34 = bsl_r(v33, splat(a4 as u32), a5);
		v35 = lda_u32(v29, v0);
		v37 = cne_r(v35, splat(0u32 as u32));
		v38 = bic_r(v0, v37);
		v39 = bsl_r(v38, a5, splat(a4 as u32));
		v42 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
		v43 = ia38e127c9b8b20d5(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a3, v34, a6, v42, a7);
		v47 = add64(a3, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 2])));
		v52 = lda_u32(add64(a3, cat_w(add_r(v34, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
		sta_u32(v47, v0, v52);
		return ;
	} else {
		i2a807c50adf8b106(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, v20, a4, a5, a6, a7);
		return ;
	}
}

/// `rr_counted`, called.
pub(super) unsafe fn i9b0116bb0d215c2e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = i42da7c075bb7d1e8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
			v16 = ceq_r(cne_r(and_r(v13, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
			v17 = v16;
			v18 = and_r(v0, v17);
			v19 = any(&v18);
			if v19 {
				v25 = i42da7c075bb7d1e8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1);
				v28 = bsl_r(v18, clt_r(and_r(v25, splat(65535u32 as u32)), splat(51u32 as u32)), v16);
				v23 = v28;
				break 'b5;
			} else {
				v23 = v16;
				break 'b5;
			}
		} else {
			v21 = i5d7be537d9dcbc46(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `phase_ixopen`, called.
pub(super) unsafe fn i9b158693edd86de6(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v17: u32;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v81: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v99: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<4>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v201: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v262: R<2>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v239: R<2>;
	let mut v241: R<4>;
	let mut v242: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	v2 = k;
	v6 = R([vdupq_n_u32(0); 2]);
	v17 = 0u32;
	v26 = (l64(a1)[first(&v2)] as u64);
	v28 = eq64(a1, splat64(v26 as u64));
	v29 = bic_r(v2, v28);
	v30 = any(&v29);
	if v30 {
		v32 = fla(cx.fp as u64 + 256, 480);
		cpy(at((cx.fp as u64 + 256), iota(0), 480), l64(a1), &v2, 480);
		(v37, v38, v39) = (v2, splat(0u32 as u32), v6);
		'l3: loop {
			v40 = any(&v37);
			if v40 {
				v42 = ld_u32(((cx.fp as u64 + 256)) as *const u8, iota(0), 480);
				v44 = clt_r(v38, v42);
				v45 = and_r(v37, v44);
				v46 = any(&v45);
				if v46 {
					v49 = i984d3f8cf8df5747(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v45, splat64(a0 as u64), v32, v38);
					v50 = add64(v32, splat64(16u64 as u64));
					v51 = cat_w(v38, R([vdupq_n_u32(0); 2]));
					v52 = mul64(v51, splat64(4u64 as u64));
					v54 = lda_u32(add64(v50, v52), v45);
					v55 = add_r(v49, splat(0u32 as u32));
					{ let i = words2(v55); stj_u32(v45, v54, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					(v61, v62) = (v45, splat(0u32 as u32));
					'l8: loop {
						'b13: {
							v63 = any(&v61);
							if v63 {
								v74 = clt_r(v62, v54);
								v75 = and_r(v61, v74);
								v76 = any(&v75);
								if v76 {
									v81 = add64(add64(splat64(a0 as u64), cat_w(v49, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
									v84 = add64(v81, cat_w(mul_r(splat(2u32 as u32), v62), R([vdupq_n_u32(0); 2])));
									v85 = add64(v32, splat64(56u64 as u64));
									v87 = add64(v85, mul64(v51, splat64(32u64 as u64)));
									v91 = lda_u32(add64(v87, mul64(cat_w(v62, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v75);
									sta_u16(v84, v75, and_r(v91, splat(0xffff)));
									v94 = bic_r(v75, v39);
									v95 = any(&v94);
									if v95 {
										v99 = bsl_r(v94, add_r(v62, splat(1u32 as u32)), v62);
										(v61, v62) = (v94, v99);
										continue 'l8;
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
						'b20: {
							v65 = bic_r(v45, v39);
							v66 = fla(cx.fp as u64 + 260, 480);
							v67 = ld_u32(((cx.fp as u64 + 260)) as *const u8, iota(0), 480);
							v69 = cge_r(v38, v67);
							v70 = and_r(v65, v69);
							v71 = any(&v70);
							if v71 {
								'b21: {
									v104 = lda_u32(add64(add64(v32, splat64(36u64 as u64)), v52), v70);
									v107 = cne_r(and_r(v104, splat(2u32 as u32)), splat(0u32 as u32));
									v108 = and_r(v70, v107);
									v109 = bic_r(v70, v107);
									v110 = any(&v108);
									if v110 {
										v119 = fla(cx.fp as u64 + 476, 480);
										v120 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 480);
										v123 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v120, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
										v126 = v123;
										break 'b21;
									} else {
										v126 = splat(v17 as u32);
										break 'b21;
									}
								}
								v127 = bsl_r(v109, splat(0u32 as u32), v126);
								v130 = cne_r(and_r(v104, splat(4u32 as u32)), splat(0u32 as u32));
								v131 = and_r(v70, v130);
								v132 = bic_r(v70, v130);
								v133 = fla(cx.fp as u64 + 476, 480);
								v134 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 480);
								v135 = bsl_r(v132, splat(0u32 as u32), v134);
								v136 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 480);
								v138 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v70, a2, 1u32, mul_r(splat(4u32 as u32), v136), 8u32);
								v140 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v70, a2, 1u32, mul_r(splat(8u32 as u32), v127), 8u32);
								v141 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v70, a2, 1u32, v135, 8u32);
								v142 = ceq_r(v138, splat(4294967295u32 as u32));
								v144 = orr_r(v142, ceq_r(v140, splat(4294967295u32 as u32)));
								v147 = orr_r(v144, ceq_r(v141, splat(4294967295u32 as u32)));
								v148 = and_r(v70, v147);
								v149 = orr_r(v39, v148);
								v150 = bic_r(v70, v149);
								v151 = any(&v150);
								if v151 {
									v153 = add_r(v49, splat(4u32 as u32));
									{ let i = words2(v153); stj_u32(v150, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v157 = add_r(v49, splat(40u32 as u32));
									v158 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 480);
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v150, a0, v157, v138, v158, 4u32);
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v150, a0, add_r(v49, splat(56u32 as u32)), v140, v127, 8u32);
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v150, a0, add_r(v49, splat(72u32 as u32)), v141, v135, 1u32);
									(v113, v114) = (v150, v149);
									break 'b20;
								} else {
									(v113, v114) = (v6, v149);
									break 'b20;
								}
							} else {
								(v113, v114) = (v6, v39);
								break 'b20;
							}
						}
						'b28: {
							v115 = bic_r(v65, v113);
							v116 = bic_r(v115, v114);
							v117 = any(&v116);
							if v117 {
								'b29: {
									v166 = ceq_r(v54, splat(1u32 as u32));
									v167 = v166;
									v168 = and_r(v116, v167);
									v169 = fla(cx.fp as u64 + 472, 480);
									v170 = ld_u32(((cx.fp as u64 + 472)) as *const u8, iota(0), 480);
									v171 = add_r(v170, splat(32u32 as u32));
									v174 = ld_u32(base_on(&v168, 0u64.wrapping_add((a0 as u64))), ix_on(v168, v171), 1);
									v176 = and_r(v166, ceq_r(v174, splat(1u32 as u32)));
									v177 = v176;
									v178 = and_r(v116, v177);
									v179 = ld_u32(((cx.fp as u64 + 472)) as *const u8, iota(0), 480);
									v183 = ld_u16(base_on(&v178, 0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)), ix_on(v178, v179), 1);
									v184 = v183;
									v185 = add64(v32, splat64(56u64 as u64));
									v189 = lda_u32(add64(add64(v185, mul64(v51, splat64(32u64 as u64))), splat64(0u64 as u64)), v178);
									v192 = and_r(v176, ceq_r(v184, v189));
									v193 = and_r(v116, v192);
									v194 = any(&v193);
									if v194 {
										v201 = add_r(v49, splat(4u32 as u32));
										{ let i = words2(v201); stj_u32(v193, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v205 = orr_r(v113, v193);
										v208 = v205;
										break 'b29;
									} else {
										v208 = v113;
										break 'b29;
									}
								}
								v209 = bic_r(v116, v208);
								v210 = bic_r(v209, v114);
								v211 = any(&v210);
								if v211 {
									v213 = fla(cx.fp as u64 + 484, 480);
									v214 = ld_u32(((cx.fp as u64 + 484)) as *const u8, iota(0), 480);
									v217 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v210, a2, 1u32, mul_r(splat(4u32 as u32), add_r(v214, splat(1u32 as u32))), 8u32);
									v218 = fla(cx.fp as u64 + 476, 480);
									v219 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 480);
									v221 = cgt_r(v219, splat(1u32 as u32));
									v222 = and_r(v210, v221);
									v223 = bic_r(v210, v221);
									v224 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 480);
									v227 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v210, a2, 1u32, mul_r(splat(8u32 as u32), bsl_r(v223, splat(1u32 as u32), v224)), 8u32);
									v228 = ceq_r(v217, splat(4294967295u32 as u32));
									v231 = orr_r(v228, ceq_r(v227, splat(4294967295u32 as u32)));
									v232 = and_r(v210, v231);
									v233 = orr_r(v114, v232);
									v234 = bic_r(v210, v208);
									v235 = bic_r(v234, v233);
									v236 = any(&v235);
									if v236 {
										v239 = add_r(v49, splat(24u32 as u32));
										v241 = add64(splat64(a0 as u64), cat_w(v239, R([vdupq_n_u32(0); 2])));
										v242 = ld_u32(((cx.fp as u64 + 484)) as *const u8, iota(0), 480);
										{ let i = words2(v239); stj_u64(v235, cat_w(sub_r(v242, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v246 = add_r(v49, splat(32u32 as u32));
										v247 = ld_u32(((cx.fp as u64 + 484)) as *const u8, iota(0), 480);
										i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v235, a0, v246, v217, add_r(v247, splat(1u32 as u32)), 4u32);
										v250 = add_r(v49, splat(40u32 as u32));
										v251 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 480);
										i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v235, a0, v250, v227, v251, 4u32);
										v253 = add_r(v49, splat(48u32 as u32));
										v254 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 480);
										v256 = add_r(v227, mul_r(splat(4u32 as u32), v254));
										v257 = ld_u32(((cx.fp as u64 + 476)) as *const u8, iota(0), 480);
										i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v235, a0, v253, v256, v257, 4u32);
										v197 = v233;
										break 'b28;
									} else {
										v197 = v233;
										break 'b28;
									}
								} else {
									v197 = v114;
									break 'b28;
								}
							} else {
								v197 = v114;
								break 'b28;
							}
						}
						v198 = bic_r(v45, v197);
						v199 = any(&v198);
						if v199 {
							v262 = bsl_r(v198, add_r(v38, splat(1u32 as u32)), v38);
							(v37, v38, v39) = (v198, v262, v197);
							continue 'l3;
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
	} else {
		i0c5937c806ef81f3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, a0, v26, a2);
		return ;
	}
}

/// `order_passes`'s chunk of every lane.
pub(super) unsafe fn i9b180b7cb5c5552b(cx: Cx) {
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
	i830591468cb3631e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_live`, called.
pub(super) unsafe fn i9b7ed98edae0d3d5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v97: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			v25 = cle_r(a1, splat(1u32 as u32));
			v26 = and_r(v2, v25);
			v27 = bic_r(v2, v26);
			v28 = any(&v27);
			if v28 {
				'b10: {
					v35 = ceq_r(a1, splat(2u32 as u32));
					v36 = and_r(v27, v35);
					v37 = any(&v36);
					if v37 {
						'b11: {
							v40 = i42da7c075bb7d1e8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v36, a0, a2);
							v44 = cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v40, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32));
							v45 = v44;
							v46 = and_r(v36, v45);
							v47 = any(&v46);
							if v47 {
								v55 = i44edcf31705a37d3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v46, a0, a2);
								v57 = bsl_r(v46, cne_r(v55, splat(4294967295u32 as u32)), v44);
								v60 = v57;
								break 'b11;
							} else {
								v60 = v44;
								break 'b11;
							}
						}
						v61 = bsl_r(v36, v60, splat(if true { u32::MAX } else { 0 }));
						v62 = orr_r(v26, v36);
						(v50, v51) = (v62, v61);
						break 'b10;
					} else {
						(v50, v51) = (v26, splat(if true { u32::MAX } else { 0 }));
						break 'b10;
					}
				}
				v52 = bic_r(v27, v50);
				v53 = any(&v52);
				if v53 {
					'b18: {
						v65 = ceq_r(a1, splat(3u32 as u32));
						v66 = and_r(v52, v65);
						v67 = any(&v66);
						if v67 {
							'b19: {
								v70 = i9b0116bb0d215c2e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v66, a0, a2);
								v71 = v70;
								v72 = and_r(v66, v71);
								v73 = any(&v72);
								if v73 {
									v81 = i44edcf31705a37d3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v72, a0, a2);
									v83 = bsl_r(v72, cne_r(v81, splat(4294967295u32 as u32)), v70);
									v86 = v83;
									break 'b19;
								} else {
									v86 = v70;
									break 'b19;
								}
							}
							v87 = bsl_r(v66, v86, v51);
							v88 = orr_r(v50, v66);
							(v76, v77) = (v88, v87);
							break 'b18;
						} else {
							(v76, v77) = (v50, v51);
							break 'b18;
						}
					}
					v78 = bic_r(v52, v76);
					v79 = any(&v78);
					if v79 {
						'b24: {
							v91 = ceq_r(a1, splat(4u32 as u32));
							v92 = and_r(v78, v91);
							v93 = any(&v92);
							if v93 {
								v97 = lda_u64(add64(a0, splat64(16u64 as u64)), v92);
								v102 = lda_u32(add64(v97, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v92);
								v104 = bsl_r(v92, cne_r(v102, splat(0u32 as u32)), v77);
								v105 = orr_r(v76, v92);
								(v108, v109) = (v105, v104);
								break 'b24;
							} else {
								(v108, v109) = (v76, v77);
								break 'b24;
							}
						}
						v110 = bic_r(v78, v108);
						v111 = any(&v110);
						if v111 {
							'b31: {
								v114 = ceq_r(a1, splat(5u32 as u32));
								v115 = and_r(v110, v114);
								v116 = any(&v115);
								if v116 {
									'b32: {
										v119 = fla(cx.fp as u64 + 768, 8);
										{ let i = words2(iota(0)); stj_u64(v115, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v121 = i71cbb8ae04c6b8d9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, a0, a2, v119);
										v122 = v121;
										v123 = bic_r(v115, v122);
										v124 = any(&v123);
										if v124 {
											v133 = fla(cx.fp as u64 + 1024, 24);
											v134 = i48eb65d51ba07c96(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v123, a0, a2, v133);
											v135 = bsl_r(v123, v134, v121);
											v138 = v135;
											break 'b32;
										} else {
											v138 = v121;
											break 'b32;
										}
									}
									v139 = bsl_r(v115, v138, v109);
									v140 = orr_r(v108, v115);
									(v127, v128) = (v140, v139);
									break 'b31;
								} else {
									(v127, v128) = (v108, v109);
									break 'b31;
								}
							}
							v129 = bic_r(v110, v127);
							v131 = bsl_r(v129, ceq_r(a2, splat(0u32 as u32)), v128);
							v32 = v131;
							break 'b5;
						} else {
							v32 = v109;
							break 'b5;
						}
					} else {
						v32 = v77;
						break 'b5;
					}
				} else {
					v32 = v51;
					break 'b5;
				}
			} else {
				v32 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v30 = iae37590ad09fbfae(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `wave_semi_scan`'s chunk of every lane.
pub(super) unsafe fn i9b840225462adfc2(cx: Cx) {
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
	id2123313786ef9c7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `fx_own`, called.
pub(super) unsafe fn i9b8910276b3dc34b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v11 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32))));
		v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v19 = cne_r(v18, splat(4294967295u32 as u32));
		v20 = v19;
		v21 = and_r(v0, v20);
		v25 = and_r(v19, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-3)))), splat(v11 as u32)));
		v26 = and_r(v0, v25);
		v27 = bic_r(v0, v25);
		v28 = any(&v26);
		if v28 {
			v30 = and_r(v18, splat(7));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(v9 as u32);
			break 'b3;
		}
	}
	return bsl_r(v27, splat(4294967295u32 as u32), v33);
}

/// `ch_free`, called.
pub(super) unsafe fn i9ba070ce1cd0be18(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v11: bool;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v21: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v28: u32;
	let mut v33: R<2>;
	let mut v38: bool;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: u32;
	let mut v51: u32;
	'b4: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = false;
		v14 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v15)) {
			(v18, v19, v20, v21) = (v2, 0u32, v11, v6);
			'l3: loop {
				'b7: {
					v28 = (((base_on(&v18, (a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v19)))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					if ((v28 == 6u32)) {
						v38 = if any(&v18) { true } else { v20 };
						v39 = orr_r(v21, v18);
						(v42, v43) = (v39, v38);
						break 'b7;
					} else {
						(v42, v43) = (v21, v20);
						break 'b7;
					}
				}
				v44 = bic_r(v18, v42);
				v45 = any(&v44);
				if v45 {
					v48 = if any(&v44) { v19.wrapping_add(1u32) } else { v19 };
					if v45 {
						v51 = (((v14 as u64)) as *const u32).read_unaligned();
						if ((v48 < v51)) {
							(v18, v19, v20, v21) = (v44, v48, v43, v42);
							continue 'l3;
						} else {
							(v31, v32) = (v42, v43);
							break 'b4;
						}
					} else {
						(v31, v32) = (v42, v43);
						break 'b4;
					}
				} else {
					(v31, v32) = (v42, v43);
					break 'b4;
				}
			}
		} else {
			(v31, v32) = (v6, v11);
			break 'b4;
		}
	}
	v33 = bic_r(v2, v31);
	return (if any(&v33) { false } else { v32 });
}

/// `consolidate_sort_items_inner`, called.
pub(super) unsafe fn i9bb6d57418d72849(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i9c052ffc23246cac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_rfits`, called.
pub(super) unsafe fn i9beb5854b8bce912(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v39: bool;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	'b4: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v19 = (l64(a0)[first(&v2)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = (l64(a2)[first(&v2)] as u64);
		v25 = eq64(a2, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			(v35, v36, v37, v38) = (v2, splat(0u32 as u32), splat(if v17 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				'b9: {
					v39 = any(&v35);
					if v39 {
						v46 = add64(a0, splat64(176u64 as u64));
						v47 = lda_u64(v46, v35);
						v51 = lda_u32(add64(v47, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v35);
						v53 = clt_r(v36, v51);
						v54 = and_r(v35, v53);
						v55 = any(&v54);
						if v55 {
							'b12: {
								v61 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v36))));
								v62 = lda_u64(v46, v54);
								v63 = cat_w(v61, R([vdupq_n_u32(0); 2]));
								v65 = lda_u32(add64(v62, v63), v54);
								v67 = ceq_r(v65, splat(3u32 as u32));
								v68 = and_r(v54, v67);
								v69 = bic_r(v54, v67);
								v70 = any(&v68);
								if v70 {
									v73 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v68, a2, a3, v36);
									v74 = lda_u64(v46, v68);
									v78 = lda_u32(add64(v74, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v68);
									v81 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v68, a2, a3, and_r(R(core::array::from_fn(|r| vshlq_u32(v78.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v83 = ne64(v73, v81);
									v84 = and_r(v68, v83);
									v85 = bsl_r(v84, splat(if false { u32::MAX } else { 0 }), v37);
									v86 = orr_r(v38, v84);
									(v89, v90) = (v85, v86);
									break 'b12;
								} else {
									(v89, v90) = (v37, v38);
									break 'b12;
								}
							}
							'b17: {
								v91 = any(&v69);
								if v91 {
									'b18: {
										v93 = lda_u64(v46, v69);
										v95 = lda_u32(add64(v93, v63), v69);
										v96 = ceq_r(v95, splat(2u32 as u32));
										v98 = orr_r(v96, ceq_r(v95, splat(4u32 as u32)));
										v100 = orr_r(v98, ceq_r(v95, splat(5u32 as u32)));
										v101 = v100;
										v102 = and_r(v69, v101);
										v103 = any(&v102);
										if v103 {
											v111 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v102, a2, a3, v36);
											v112 = ib5d4c1073601cc1b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v102, a0, v61);
											v114 = bsl_r(v102, ne64(v111, v112), v100);
											v117 = v114;
											break 'b18;
										} else {
											v117 = v100;
											break 'b18;
										}
									}
									v118 = v117;
									v119 = and_r(v69, v118);
									v120 = bsl_r(v119, splat(if false { u32::MAX } else { 0 }), v89);
									v121 = orr_r(v90, v119);
									(v106, v107) = (v121, v120);
									break 'b17;
								} else {
									(v106, v107) = (v90, v89);
									break 'b17;
								}
							}
							v108 = bic_r(v54, v106);
							v109 = any(&v108);
							if v109 {
								v124 = bsl_r(v108, add_r(v36, splat(1u32 as u32)), v36);
								(v35, v36, v37, v38) = (v108, v124, v107, v106);
								continue 'l3;
							} else {
								(v41, v42) = (v106, v107);
								break 'b9;
							}
						} else {
							(v41, v42) = (v38, v37);
							break 'b9;
						}
					} else {
						(v41, v42) = (v38, v37);
						break 'b9;
					}
				}
				v43 = bic_r(v2, v41);
				v44 = bsl_r(v43, splat(if true { u32::MAX } else { 0 }), v42);
				v33 = v44;
				break 'b4;
			}
		} else {
			v31 = i6b3bfbf8c96d08e5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v19, a1, v23, a3);
			v33 = v31;
			break 'b4;
		}
	}
	return v33;
}

/// `consolidate_sort_items_n`, called.
pub(super) unsafe fn i9c052ffc23246cac(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: bool;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 46592, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46592), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 29696, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29696), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 29696, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29696), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v38 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v37);
	v39 = i2536f954aa1b828e(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v10, v16, a5);
	v40 = fla(cx.fp as u64 + 7616, 216);
	v41 = ld_u64(((cx.fp as u64 + 7616)) as *const u8, iota(0), 216);
	v43 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v44 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v43);
	v46 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = v38.wrapping_add(432u64);
	v48 = (((cx.fp as u64 + 7616).wrapping_add(first(&v3) as u64 * 216)) as *const u64).read_unaligned();
	v49 = i7cd0d5145186c426(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v48, v44, v46, v47);
	return v39;
}

/// `consolidate_segments_items_inner`, called.
pub(super) unsafe fn i9c53adcfd729ce0a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v44: u32;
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
	let mut v85: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v126: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<2>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: u64;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v163: R<4>;
	let mut v167: R<4>;
	let mut v159: u32;
	let mut v171: R<4>;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v178: u64;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v197: u32;
	let mut v185: R<4>;
	let mut v189: R<4>;
	let mut v193: u32;
	let mut v194: R<4>;
	let mut v195: R<2>;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
					v85 = 0u32;
					'l13: loop {
						'b18: {
							v91 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v61, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v61, ceq_r(v124, R([vdupq_n_u32(0); 2])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v61, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v137 = bic_r(v61, v114);
							if v116 {
								'b28: {
									v142 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
									v145 = a2.wrapping_add(((v85.wrapping_mul(v51) as u64)));
									v146 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v115, 176);
									v148 = fla(cx.fp as u64 + 27904, 216);
									v149 = fla(cx.fp as u64 + 34816, 216);
									v150 = (l64(v146)[first(&v115)] as u64);
									v152 = eq64(v146, splat64(v150 as u64));
									v153 = bic_r(v115, v152);
									v154 = any(&v153);
									if v154 {
										i80d631c273def7ab(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, v142, v145, true);
										v163 = fla(cx.fp as u64 + 66560, 216);
										cpy(at((cx.fp as u64 + 34816), iota(0), 216), at((cx.fp as u64 + 66560), iota(0), 216), &v115, 216);
										break 'b28;
									} else {
										i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v150, v142, v145, true);
										v167 = fla(cx.fp as u64 + 66560, 216);
										cpy(at((cx.fp as u64 + 34816), iota(0), 216), at((cx.fp as u64 + 66560), iota(0), 216), &v115, 216);
										break 'b28;
									}
								}
								'b35: {
									cpy(at((cx.fp as u64 + 27904), iota(0), 216), at((cx.fp as u64 + 34816), iota(0), 216), &v115, 216);
									v171 = fla(cx.fp as u64 + 41728, 64);
									v172 = v142.wrapping_add(4u64);
									v173 = (((v172 as u64)) as *const u32).read_unaligned();
									v174 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v173 as u32));
									v175 = fla(cx.fp as u64 + 28116, 216);
									v176 = ld_u32(((cx.fp as u64 + 28116)) as *const u8, iota(0), 216);
									v177 = fla(cx.fp as u64 + 43776, 64);
									v178 = (l64(v174)[first(&v115)] as u64);
									v180 = eq64(v174, splat64(v178 as u64));
									v181 = bic_r(v115, v180);
									v182 = any(&v181);
									if v182 {
										ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v174, v176);
										v185 = fla(cx.fp as u64 + 49664, 64);
										cpy(at((cx.fp as u64 + 43776), iota(0), 64), at((cx.fp as u64 + 49664), iota(0), 64), &v115, 64);
										break 'b35;
									} else {
										i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v178, v176);
										v189 = fla(cx.fp as u64 + 49664, 64);
										cpy(at((cx.fp as u64 + 43776), iota(0), 64), at((cx.fp as u64 + 49664), iota(0), 64), &v115, 64);
										break 'b35;
									}
								}
								cpy(at((cx.fp as u64 + 41728), iota(0), 64), at((cx.fp as u64 + 43776), iota(0), 64), &v115, 64);
								v193 = (((v172 as u64)) as *const u32).read_unaligned();
								v194 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v193 as u32));
								v195 = ld_u32(((cx.fp as u64 + 28116)) as *const u8, iota(0), 216);
								v157 = v195;
								break 'b27;
							} else {
								v157 = splat(v44 as u32);
								break 'b27;
							}
						}
						v159 = (words2(bsl_r(v137, splat(0u32 as u32), v157))[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v92, a3, v159);
						if v62 {
							v197 = v85.wrapping_add(1u32);
							if v62 {
								if ((v197 < v47)) {
									v85 = v197;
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

/// `wv_xfits`, called.
pub(super) unsafe fn i9c77b0ce3e836f2a(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v18: bool;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v34: bool;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: u32;
	let mut v107: R<4>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	'b4: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v18 = false;
		v19 = (l64(a0)[first(&v2)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = any(&v22);
		if v23 {
			(v30, v31, v32, v33) = (v2, splat(0u32 as u32), splat(if v18 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v34 = any(&v30);
					if v34 {
						v41 = add64(a0, splat64(176u64 as u64));
						v42 = lda_u64(v41, v30);
						v46 = lda_u32(add64(v42, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v30);
						v48 = clt_r(v31, v46);
						v49 = and_r(v30, v48);
						v50 = any(&v49);
						if v50 {
							'b12: {
								v56 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v31))));
								v57 = lda_u64(v41, v49);
								v60 = lda_u32(add64(v57, cat_w(v56, R([vdupq_n_u32(0); 2]))), v49);
								v62 = ceq_r(v60, splat(3u32 as u32));
								v63 = and_r(v49, v62);
								v64 = bic_r(v49, v62);
								v65 = any(&v63);
								if v65 {
									v68 = add64(a0, splat64(184u64 as u64));
									v69 = lda_u64(v68, v63);
									v70 = i27b38611dbea3e94(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v63, a0, v69, a2, a3, a4, v31);
									v71 = lda_u64(v68, v63);
									v72 = lda_u64(v41, v63);
									v76 = lda_u32(add64(v72, cat_w(add_r(v56, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v63);
									v79 = i27b38611dbea3e94(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v63, a0, v71, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v81 = ne64(v70, v79);
									v82 = and_r(v63, v81);
									v83 = bsl_r(v82, splat(if false { u32::MAX } else { 0 }), v32);
									v84 = orr_r(v33, v82);
									(v87, v88) = (v83, v84);
									break 'b12;
								} else {
									(v87, v88) = (v32, v33);
									break 'b12;
								}
							}
							'b17: {
								v89 = any(&v64);
								if v89 {
									'b18: {
										v91 = (words2(v31)[first(&v64)] as u32);
										v92 = iedfe07ce980ff43d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v64, a0, a1, v91);
										v93 = v92;
										v94 = and_r(v64, v93);
										v95 = any(&v94);
										if v95 {
											v104 = lda_u64(add64(a0, splat64(184u64 as u64)), v94);
											v105 = i27b38611dbea3e94(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v94, a0, v104, a2, a3, a4, v31);
											v106 = (words2(v31)[first(&v94)] as u32);
											v107 = i3249fc4a37e26c04(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v94, a0, a1, v106);
											v109 = bsl_r(v94, ne64(v105, v107), v92);
											v112 = v109;
											break 'b18;
										} else {
											v112 = v92;
											break 'b18;
										}
									}
									v113 = v112;
									v114 = and_r(v64, v113);
									v115 = bsl_r(v114, splat(if false { u32::MAX } else { 0 }), v87);
									v116 = orr_r(v88, v114);
									(v98, v99) = (v116, v115);
									break 'b17;
								} else {
									(v98, v99) = (v88, v87);
									break 'b17;
								}
							}
							v100 = bic_r(v49, v98);
							v101 = any(&v100);
							if v101 {
								v119 = bsl_r(v100, add_r(v31, splat(1u32 as u32)), v31);
								(v30, v31, v32, v33) = (v100, v119, v99, v98);
								continue 'l3;
							} else {
								(v36, v37) = (v98, v99);
								break 'b9;
							}
						} else {
							(v36, v37) = (v33, v32);
							break 'b9;
						}
					} else {
						(v36, v37) = (v33, v32);
						break 'b9;
					}
				}
				v38 = bic_r(v2, v36);
				v39 = bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v37);
				v28 = v39;
				break 'b4;
			}
		} else {
			v26 = i0c393d679caef12c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v19, a1, a2, a3, a4);
			v28 = v26;
			break 'b4;
		}
	}
	return v28;
}

/// `k0_nodes`, called.
pub(super) unsafe fn i9cb1736a1eabcfef(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `sk_sat_mul`, called.
pub(super) unsafe fn i9cd165166c577d67(cx: Cx, k: R<2>, a0: u64, a1: u64) -> u64 {
	let mut v2: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v23: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v26: u64;
	let mut v28: u64;
	'b6: {
		'b5: {
			v2 = k;
			v7 = a0.wrapping_shr(32u64 as u32);
			v8 = (a0 & 4294967295u64);
			v9 = a1.wrapping_shr(32u64 as u32);
			v10 = (a1 & 4294967295u64);
			if ((v7 != 0u64)) {
				if ((v9 != 0u64)) {
					v23 = 18446744073709551615u64;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		v18 = v7.wrapping_mul(v10);
		v20 = v18.wrapping_add(v8.wrapping_mul(v9));
		if ((v20 > 4294967295u64)) {
			v23 = 18446744073709551615u64;
			break 'b6;
		} else {
			v26 = v8.wrapping_mul(v10);
			v28 = v26.wrapping_add(v20.wrapping_shl(32u64 as u32));
			if ((v28 < v26)) {
				v23 = 18446744073709551615u64;
				break 'b6;
			} else {
				v23 = v28;
				break 'b6;
			}
		}
	}
	return v23;
}

/// `clif_t_ld`, called.
pub(super) unsafe fn i9cd85b8358879aa5(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 2]));
		v12 = i91d0881b6bd0657c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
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

/// `phase_encruns`, called.
pub(super) unsafe fn i9cd9846b431047b3(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v19: i64;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v97: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: R<4>;
	let mut v179: R<4>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v195: R<2>;
	v1 = k;
	v19 = 0i64;
	v20 = (l64(a0)[first(&v1)] as u64);
	v22 = eq64(a0, splat64(v20 as u64));
	v23 = bic_r(v1, v22);
	v24 = any(&v23);
	if v24 {
		'b5: {
			v26 = add64(a0, splat64(336u64 as u64));
			v27 = lda_u32(v26, v1);
			v29 = cgt_r(v27, splat(1u32 as u32));
			v30 = and_r(v1, v29);
			v31 = bic_r(v1, v29);
			v32 = lda_u32(v26, v30);
			v33 = bsl_r(v31, splat(1u32 as u32), v32);
			v34 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(v33); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v35 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(v33); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v36 = fla(cx.fp as u64 + 12544, 32);
			v37 = add64(a0, splat64(248u64 as u64));
			v38 = add64(a0, splat64(316u64 as u64));
			v39 = lda_u32(v38, v1);
			v40 = add_r(v39, v34);
			v41 = fla(cx.fp as u64 + 13568, 32);
			v42 = (l64(v37)[first(&v1)] as u64);
			v44 = eq64(v37, splat64(v42 as u64));
			v45 = bic_r(v1, v44);
			v46 = any(&v45);
			if v46 {
				idfd494c3d0492fde(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v37, v40, splat(0u32 as u32), splat(0u32 as u32));
				v51 = fla(cx.fp as u64 + 22528, 32);
				cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 22528), iota(0), 32), &v1, 32);
				break 'b5;
			} else {
				ifea37ccd88070bce(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v42, v40, 0u32, 0u32);
				v55 = fla(cx.fp as u64 + 22528, 32);
				cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 22528), iota(0), 32), &v1, 32);
				break 'b5;
			}
		}
		'b8: {
			cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 13568), iota(0), 32), &v1, 32);
			v60 = lda_u32(add64(a0, splat64(300u64 as u64)), v1);
			v61 = mul_r(splat(4u32 as u32), v34);
			v62 = add64(a0, splat64(312u64 as u64));
			v63 = lda_u32(v62, v1);
			v66 = add_r(v60, mul_r(v61, add_r(v63, splat(1u32 as u32))));
			v68 = lda_u32(add64(a0, splat64(304u64 as u64)), v1);
			v69 = mul_r(splat(8u32 as u32), v34);
			v70 = lda_u32(v62, v1);
			v72 = add_r(v68, mul_r(v69, v70));
			v74 = ceq_r(v35, splat(0u32 as u32));
			v75 = and_r(v1, v74);
			v76 = any(&v75);
			if v76 {
				v78 = lda_u64(v37, v75);
				v79 = lda_u64(v37, v75);
				v80 = lda_u32(v38, v75);
				v81 = add_r(v80, v34);
				v82 = fla(cx.fp as u64 + 17408, 104);
				cpy(at((cx.fp as u64 + 17408), iota(0), 104), l64(v37), &v75, 104);
				v84 = fla(cx.fp as u64 + 17448, 104);
				v85 = ld_u32(((cx.fp as u64 + 17448)) as *const u8, iota(0), 104);
				v86 = fla(cx.fp as u64 + 17504, 104);
				v87 = ld_u32(((cx.fp as u64 + 17504)) as *const u8, iota(0), 104);
				v97 = lda_u32(add64(v79, cat_w(add_r(add_r(v85, mul_r(add_r(mul_r(add_r(mul_r(v81, v87), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v75);
				v101 = add64(v78, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 2])));
				v102 = lda_u32(v62, v75);
				sta_u32(v101, v75, v102);
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v106 = mul_r(v35, splat(128u32 as u32));
		v107 = lda_u32(v62, v1);
		v108 = add_r(v106, splat(128u32 as u32));
		v110 = clt_r(v107, v108);
		v111 = bic_r(v1, v110);
		v112 = bsl_r(v111, v108, v107);
		v114 = cge_r(v106, v112);
		v115 = and_r(v1, v114);
		v116 = bic_r(v1, v115);
		v117 = any(&v116);
		if v117 {
			'b13: {
				v119 = lda_u64(v37, v116);
				v120 = lda_u32(v38, v116);
				v121 = add_r(v120, v34);
				v122 = fla(cx.fp as u64 + 17408, 104);
				cpy(at((cx.fp as u64 + 17408), iota(0), 104), l64(v37), &v116, 104);
				v124 = fla(cx.fp as u64 + 17444, 104);
				v125 = ld_u32(((cx.fp as u64 + 17444)) as *const u8, iota(0), 104);
				v126 = fla(cx.fp as u64 + 17496, 104);
				v127 = ld_u32(((cx.fp as u64 + 17496)) as *const u8, iota(0), 104);
				v137 = lda_u32(add64(v119, cat_w(add_r(add_r(v125, mul_r(add_r(mul_r(add_r(mul_r(v121, v127), v35), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v116);
				v139 = cgt_r(v106, splat(0u32 as u32));
				v140 = and_r(v116, v139);
				v141 = bic_r(v116, v139);
				v142 = any(&v140);
				if v142 {
					v146 = ib10e0671644cee17(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v140, a0, v36, sub_r(v106, splat(1u32 as u32)));
					v149 = v146;
					break 'b13;
				} else {
					v149 = splat64(v19 as u64);
					break 'b13;
				}
			}
			v150 = bsl_w(v141, splat64((0i64 as i64) as u64), v149);
			(v152, v153, v154, v155) = (v116, v106, v150, v137);
			'l14: loop {
				v156 = any(&v152);
				if v156 {
					v159 = clt_r(v153, v112);
					v160 = and_r(v152, v159);
					v161 = any(&v160);
					if v161 {
						'b21: {
							v164 = ib10e0671644cee17(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v160, a0, v36, v153);
							v165 = ceq_r(v153, splat(0u32 as u32));
							v168 = orr_r(v165, ne64(v164, v154));
							v169 = and_r(v160, v168);
							v170 = any(&v169);
							if v170 {
								v173 = lda_u64(v37, v169);
								sta_u32(add64(v173, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v155)), R([vdupq_n_u32(0); 2]))), v169, v153);
								v179 = lda_u64(v37, v169);
								sta_u64(add64(v179, cat_w(add_r(v72, mul_r(splat(8u32 as u32), v155)), R([vdupq_n_u32(0); 2]))), v169, v164);
								v186 = bsl_r(v169, add_r(v155, splat(1u32 as u32)), v155);
								v189 = v186;
								break 'b21;
							} else {
								v189 = v155;
								break 'b21;
							}
						}
						v190 = bsl_w(v160, v164, v154);
						v191 = bic_r(v160, v115);
						v192 = any(&v191);
						if v192 {
							v195 = bsl_r(v191, add_r(v153, splat(1u32 as u32)), v153);
							(v152, v153, v154, v155) = (v191, v195, v190, v189);
							continue 'l14;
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
		i56659e65a6782403(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, a1);
		return ;
	}
}

/// `own_get`, called.
pub(super) unsafe fn i9cf465f1a6206d2f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v33: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = i07bdc0df80342e1c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i50b6a7ce65031cda(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `merge_ranges_inner`, called.
pub(super) unsafe fn i9d233660f8cb46b7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v115: R<4>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v129: R<4>;
	let mut v133: R<4>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<4>;
	let mut v164: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v180: R<4>;
	let mut v181: u64;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v196: R<4>;
	let mut v200: R<4>;
	let mut v192: R<4>;
	let mut v193: bool;
	let mut v206: R<4>;
	let mut v210: R<4>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v217: R<4>;
	let mut v221: R<4>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<4>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v237: R<4>;
	let mut v238: u64;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v250: R<4>;
	let mut v254: R<4>;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v259: R<2>;
	let mut v260: R<4>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	v7 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 100864);
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v7, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v7, v95);
		v97 = bic_r(v7, v96);
		v98 = any(&v97);
		if v98 {
			'b13: {
				v109 = fla(cx.fp as u64 + 19968, 216);
				v110 = fla(cx.fp as u64 + 26880, 216);
				i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v64, v67, false);
				v112 = fla(cx.fp as u64 + 103936, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 103936), iota(0), 216), &v97, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v97, 216);
				v115 = fla(cx.fp as u64 + 33792, 64);
				v116 = v64.wrapping_add(4u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v117);
				v119 = fla(cx.fp as u64 + 20180, 216);
				v120 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v121 = fla(cx.fp as u64 + 35840, 64);
				v123 = splat(if ((v118 == v118)) { u32::MAX } else { 0 });
				v124 = bic_r(v97, v123);
				v125 = any(&v124);
				if v125 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, splat64(v118 as u64), v120);
					v129 = fla(cx.fp as u64 + 87040, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 87040), iota(0), 64), &v97, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v118, v120);
					v133 = fla(cx.fp as u64 + 87040, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 87040), iota(0), 64), &v97, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v97, 64);
				v137 = (((v116 as u64)) as *const u32).read_unaligned();
				v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v137);
				v139 = fla(cx.fp as u64 + 38144, 104);
				v141 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v141);
				v143 = fla(cx.fp as u64 + 83968, 64);
				cpy(at((cx.fp as u64 + 83968), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v97, 64);
				v145 = ld_u64(((cx.fp as u64 + 83968)) as *const u8, iota(0), 64);
				v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v97);
				v148 = fla(cx.fp as u64 + 41472, 104);
				v150 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
				v151 = bic_r(v97, v150);
				v152 = (l64(v109)[first(&v97)] as u64);
				v154 = eq64(v109, splat64(v152 as u64));
				v155 = bic_r(v97, v154);
				v156 = orr_r(v151, v155);
				v157 = any(&v156);
				if v157 {
					ife8fc054dac84810(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, splat64(v142 as u64), v109, v147);
					v160 = fla(cx.fp as u64 + 110080, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v97, 104);
					break 'b16;
				} else {
					i897e1a8cd2db1416(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v142, v152, v147);
					v164 = fla(cx.fp as u64 + 110080, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v97, 104);
					break 'b16;
				}
			}
			'b21: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v97, 104);
				v168 = fla(cx.fp as u64 + 83968, 216);
				cpy(at((cx.fp as u64 + 83968), iota(0), 216), at((cx.fp as u64 + 19968), iota(0), 216), &v97, 216);
				v170 = fla(cx.fp as u64 + 84152, 216);
				v171 = ld_u64(((cx.fp as u64 + 84152)) as *const u8, iota(0), 216);
				v173 = lda_u32(add64(v171, splat64(0u64 as u64)), v97);
				v176 = clt_r(v78, add_r(v173, splat(8u32 as u32)));
				v177 = and_r(v97, v176);
				v178 = any(&v177);
				if v178 {
					'b22: {
						v180 = fla(cx.fp as u64 + 44800, 288);
						v181 = (l64(v109)[first(&v177)] as u64);
						v183 = eq64(v109, splat64(v181 as u64));
						v184 = bic_r(v177, v183);
						v186 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
						v187 = bic_r(v177, v186);
						v188 = orr_r(v184, v187);
						v189 = any(&v188);
						if v189 {
							i73f047181c8b16e8(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v177, v109, splat64(v138 as u64));
							v196 = fla(cx.fp as u64 + 109056, 288);
							cpy(at((cx.fp as u64 + 44800), iota(0), 288), at((cx.fp as u64 + 109056), iota(0), 288), &v177, 288);
							break 'b22;
						} else {
							i24d625fa75795bec(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v177, v181, v138);
							v200 = fla(cx.fp as u64 + 109056, 288);
							cpy(at((cx.fp as u64 + 44800), iota(0), 288), at((cx.fp as u64 + 109056), iota(0), 288), &v177, 288);
							break 'b22;
						}
					}
					i2ea165c41b789e71(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v177, splat64(v138 as u64), v139, v180, v78);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				v192 = fla(cx.fp as u64 + 54016, 216);
				v193 = any(&v155);
				if v193 {
					ide87f680501247a0(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v109);
					v206 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 54016), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v97, 216);
					break 'b25;
				} else {
					i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v152);
					v210 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 54016), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v97, 216);
					break 'b25;
				}
			}
			'b28: {
				v213 = ld_u32(((cx.fp as u64 + 54016)) as *const u8, iota(0), 216);
				v214 = fla(cx.fp as u64 + 60928, 216);
				if v193 {
					ide87f680501247a0(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v109);
					v217 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 60928), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v97, 216);
					break 'b28;
				} else {
					i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v152);
					v221 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 60928), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v97, 216);
					break 'b28;
				}
			}
			v225 = ld_u32(((cx.fp as u64 + 60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v226 = add_r(v213, v225);
			cpy(at((cx.fp as u64 + 83968), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v97, 64);
			v228 = ld_u64(((cx.fp as u64 + 83968)) as *const u8, iota(0), 64);
			v230 = lda_u32(add64(v228, splat64(4u64 as u64)), v97);
			v233 = clt_r(v78, mul_r(v226, v230));
			v234 = and_r(v97, v233);
			v235 = any(&v234);
			if v235 {
				'b33: {
					v237 = fla(cx.fp as u64 + 67840, 480);
					v238 = (l64(v109)[first(&v234)] as u64);
					v240 = eq64(v109, splat64(v238 as u64));
					v241 = bic_r(v234, v240);
					v243 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
					v244 = bic_r(v234, v243);
					v245 = orr_r(v241, v244);
					v246 = any(&v245);
					if v246 {
						id224198eafefe7b2(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v234, v109, splat64(v138 as u64));
						v250 = fla(cx.fp as u64 + 121344, 480);
						cpy(at((cx.fp as u64 + 67840), iota(0), 480), at((cx.fp as u64 + 121344), iota(0), 480), &v234, 480);
						break 'b33;
					} else {
						ic1a03c0c5938e735(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v234, v238, v138);
						v254 = fla(cx.fp as u64 + 121344, 480);
						cpy(at((cx.fp as u64 + 67840), iota(0), 480), at((cx.fp as u64 + 121344), iota(0), 480), &v234, 480);
						break 'b33;
					}
				}
				v257 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v258 = fla(cx.fp as u64 + 38168, 104);
				v259 = ld_u32(((cx.fp as u64 + 38168)) as *const u8, iota(0), 104);
				v260 = fla(cx.fp as u64 + 38172, 104);
				v261 = ld_u32(((cx.fp as u64 + 38172)) as *const u8, iota(0), 104);
				v263 = lda_u32(add64(v257, splat64(36u64 as u64)), v234);
				v265 = cne_r(v263, splat(0u32 as u32));
				v266 = bic_r(v234, v265);
				i962266a206873611(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v234, splat64(v138 as u64), v139, v237, bsl_r(v266, v259, v261), v78);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_level`, called.
pub(super) unsafe fn i9d25e8e5cfb9b1c3(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v30: i64;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v88: R<4>;
	let mut v92: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v104: R<4>;
	let mut v113: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v105: R<4>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v346: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v229: R<2>;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<4>;
	let mut v271: R<2>;
	let mut v276: R<2>;
	let mut v277: R<4>;
	let mut v279: R<2>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v285: R<4>;
	let mut v286: bool;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v295: R<4>;
	let mut v301: R<4>;
	let mut v303: R<2>;
	let mut v308: R<2>;
	let mut v309: R<4>;
	let mut v311: R<2>;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v317: R<4>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<4>;
	let mut v318: bool;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v339: R<2>;
	let mut v341: R<4>;
	let mut v342: R<4>;
	'b5: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v30 = 0i64;
		v31 = (l64(a0)[first(&v5)] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v5, v33);
		v35 = (l64(a1)[first(&v5)] as u64);
		v37 = eq64(a1, splat64(v35 as u64));
		v38 = bic_r(v5, v37);
		v39 = orr_r(v34, v38);
		v40 = (l64(a2)[first(&v5)] as u64);
		v42 = eq64(a2, splat64(v40 as u64));
		v43 = bic_r(v5, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a3)[first(&v5)] as u64);
		v47 = eq64(a3, splat64(v45 as u64));
		v48 = bic_r(v5, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a4)[first(&v5)] as u64);
		v52 = eq64(a4, splat64(v50 as u64));
		v53 = bic_r(v5, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			'b6: {
				v57 = add64(a4, splat64(324u64 as u64));
				v58 = lda_u32(v57, v5);
				v65 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v58, a5), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v5);
				v67 = lda_u32(add64(a1, splat64(488u64 as u64)), v5);
				v72 = lda_u32(add64(a1, cat_w(add_r(v67, mul_r(splat(4u32 as u32), v65)), R([vdupq_n_u32(0); 2]))), v5);
				v76 = lda_u32(add64(a1, cat_w(add_r(v72, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v5);
				v77 = fla(cx.fp as u64 + 8704, 280);
				v78 = fla(cx.fp as u64 + 17664, 280);
				v79 = orr_r(v44, v53);
				v80 = orr_r(v79, v48);
				v81 = any(&v80);
				if v81 {
					i0d005b3f023a81e0(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v5, a0, a1, a2, a4, a5, a3);
					v88 = fla(cx.fp as u64 + 46592, 280);
					cpy(at((cx.fp as u64 + 17664), iota(0), 280), at((cx.fp as u64 + 46592), iota(0), 280), &v5, 280);
					break 'b6;
				} else {
					iab9f8d0ce39185aa(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v5, v31, v35, v40, v50, a5, v45);
					v92 = fla(cx.fp as u64 + 46592, 280);
					cpy(at((cx.fp as u64 + 17664), iota(0), 280), at((cx.fp as u64 + 46592), iota(0), 280), &v5, 280);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 8704), iota(0), 280), at((cx.fp as u64 + 17664), iota(0), 280), &v5, 280);
			(v97, v98, v99, v100, v101) = (v5, splat(0u32 as u32), v12, splat64(v30 as u64), splat64((0i64 as i64) as u64));
			'l7: loop {
				'b12: {
					v102 = any(&v97);
					if v102 {
						v108 = clt_r(v98, v76);
						v109 = and_r(v97, v108);
						v110 = any(&v109);
						if v110 {
							'b17: {
								v113 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v109, a1, v65, v98);
								v115 = add64(a1, cat_w(v113, R([vdupq_n_u32(0); 2])));
								v116 = lda_u32(v115, v109);
								v117 = ceq_r(v116, splat(6u32 as u32));
								v120 = orr_r(v117, ceq_r(v116, splat(8u32 as u32)));
								v121 = and_r(v109, v120);
								v122 = orr_r(v99, v121);
								v123 = bic_r(v109, v122);
								v124 = any(&v123);
								if v124 {
									'b18: {
										v129 = add64(a1, cat_w(add_r(v113, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
										v130 = lda_u32(v129, v123);
										v131 = ceq_r(v130, splat(4294967295u32 as u32));
										v132 = v131;
										v133 = bic_r(v123, v132);
										v134 = any(&v133);
										if v134 {
											v143 = lda_u32(add64(a1, cat_w(add_r(v113, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v133);
											v146 = bsl_r(v133, cne_r(and_r(v143, splat(255u32 as u32)), splat(255u32 as u32)), v131);
											v149 = v146;
											break 'b18;
										} else {
											v149 = v131;
											break 'b18;
										}
									}
									'b23: {
										v150 = v149;
										v151 = bic_r(v123, v150);
										v152 = any(&v151);
										if v152 {
											v154 = lda_u32(v115, v151);
											v156 = bsl_r(v151, ceq_r(v154, splat(7u32 as u32)), v149);
											v159 = v156;
											break 'b23;
										} else {
											v159 = v149;
											break 'b23;
										}
									}
									v160 = v159;
									v161 = and_r(v123, v160);
									v162 = bic_r(v123, v161);
									v163 = any(&v162);
									if v163 {
										'b28: {
											v168 = lda_u32(add64(a1, cat_w(add_r(v113, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v162);
											v169 = ife10b38941e68c64(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v162, a2, v168);
											v170 = ceq_r(v169, splat(4294967295u32 as u32));
											v171 = v170;
											v172 = bic_r(v162, v171);
											v173 = any(&v172);
											if v173 {
												v182 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v172);
												v184 = bsl_r(v172, ceq_r(v182, splat(4294967295u32 as u32)), v170);
												v187 = v184;
												break 'b28;
											} else {
												v187 = v170;
												break 'b28;
											}
										}
										'b31: {
											v188 = v187;
											v189 = bic_r(v162, v188);
											v190 = any(&v189);
											if v190 {
												v198 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v189);
												v200 = lda_u32(add64(a2, splat64(324u64 as u64)), v189);
												v206 = lda_u32(add64(a2, cat_w(add_r(add_r(v200, mul_r(splat(128u32 as u32), v198)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v189);
												v209 = bsl_r(v189, ceq_r(cne_r(v206, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v187);
												v212 = v209;
												break 'b31;
											} else {
												v212 = v187;
												break 'b31;
											}
										}
										v213 = v212;
										v214 = and_r(v162, v213);
										v215 = orr_r(v161, v214);
										v216 = bic_r(v162, v122);
										v217 = bic_r(v216, v215);
										v218 = any(&v217);
										if v218 {
											'b36: {
												v220 = lda_u32(v129, v217);
												v221 = add_r(splat(4u32 as u32), v220);
												v222 = lda_u32(v57, v217);
												v229 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v222, a5), v221))), R([vdupq_n_u32(0); 2]))), v217);
												v232 = add64(a1, cat_w(add_r(v113, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
												v233 = lda_u32(v232, v217);
												v237 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v233.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
												v238 = and_r(v217, v237);
												v239 = bic_r(v217, v237);
												v240 = any(&v238);
												if v240 {
													v243 = ia1fba282ddb0c832(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v238, a2, a3, v169);
													v246 = v243;
													break 'b36;
												} else {
													v246 = splat(v17 as u32);
													break 'b36;
												}
											}
											'b39: {
												v247 = bsl_r(v239, splat(4294967295u32 as u32), v246);
												v248 = ceq_r(v247, splat(4294967295u32 as u32));
												v251 = and_r(v248, cne_r(and_r(v229, splat(2147483648u32 as u32)), splat(0u32 as u32)));
												v252 = v251;
												v253 = and_r(v217, v252);
												v254 = any(&v253);
												if v254 {
													v256 = ide3fa496e19242bc(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v253, a2, a3, v169);
													v258 = bsl_r(v253, cne_r(v256, splat(4294967295u32 as u32)), v251);
													v261 = v258;
													break 'b39;
												} else {
													v261 = v251;
													break 'b39;
												}
											}
											'b42: {
												v262 = v261;
												v263 = and_r(v217, v262);
												v264 = bic_r(v217, v262);
												v265 = any(&v263);
												if v265 {
													v267 = ide3fa496e19242bc(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v263, a2, a3, v169);
													v268 = ide3fa496e19242bc(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v263, a2, a3, v169);
													v269 = lda_u64(a3, v263);
													v271 = lda_u32(add64(a3, splat64(24u64 as u64)), v263);
													v276 = lda_u32(add64(v269, mul64(cat_w(add_r(v271, v268), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v263);
													v277 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v263, a0, v276);
													v279 = lda_u32(add64(v277, splat64(344u64 as u64)), v263);
													v281 = i6eb1a00775c1b1a0(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v263, a0, a3, v267, v229, sub_r(v279, splat(1u32 as u32)));
													v282 = bsl_w(v263, v281, v100);
													v285 = v282;
													break 'b42;
												} else {
													v285 = v100;
													break 'b42;
												}
											}
											'b47: {
												v286 = any(&v264);
												if v286 {
													'b48: {
														v289 = cne_r(v247, splat(4294967295u32 as u32));
														v290 = and_r(v264, v289);
														v291 = bic_r(v264, v289);
														v292 = any(&v290);
														if v292 {
															v301 = lda_u64(a3, v290);
															v303 = lda_u32(add64(a3, splat64(24u64 as u64)), v290);
															v308 = lda_u32(add64(v301, mul64(cat_w(add_r(v303, v247), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v290);
															v309 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v290, a0, v308);
															v311 = lda_u32(add64(v309, splat64(344u64 as u64)), v290);
															v313 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v290, v309, v229, sub_r(v311, splat(1u32 as u32)));
															v314 = bsl_w(v290, v313, v285);
															v317 = v314;
															break 'b48;
														} else {
															v317 = v285;
															break 'b48;
														}
													}
													v318 = any(&v291);
													if v318 {
														v320 = lda_u32(v232, v291);
														v322 = and_r(R(core::array::from_fn(|r| vshlq_u32(v320.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
														v323 = lda_u32(v57, v291);
														v330 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v323, a5), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v291);
														v332 = ib78626ddcbee4117(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v291, v77, v169, v322, v330);
														v339 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v291);
														v341 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v291, a0, v332, v229, sub_r(v339, splat(1u32 as u32)));
														v342 = bsl_w(v291, v341, v317);
														v295 = v342;
														break 'b47;
													} else {
														v295 = v317;
														break 'b47;
													}
												} else {
													v295 = v285;
													break 'b47;
												}
											}
											v297 = lt64s(v101, v295);
											v298 = and_r(v217, v297);
											v299 = bsl_w(v298, v295, v101);
											(v137, v138) = (v295, v299);
											break 'b17;
										} else {
											(v137, v138) = (v100, v101);
											break 'b17;
										}
									} else {
										(v137, v138) = (v100, v101);
										break 'b17;
									}
								} else {
									(v137, v138) = (v100, v101);
									break 'b17;
								}
							}
							if v124 {
								v346 = bsl_r(v123, add_r(v98, splat(1u32 as u32)), v98);
								(v97, v98, v99, v100, v101) = (v123, v346, v122, v137, v138);
								continue 'l7;
							} else {
								v104 = v138;
								break 'b12;
							}
						} else {
							v104 = v101;
							break 'b12;
						}
					} else {
						v104 = v101;
						break 'b12;
					}
				}
				v105 = add64(v104, splat64((1i64 as i64) as u64));
				v85 = v105;
				break 'b5;
			}
		} else {
			v83 = iaae023bbd2712acb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v31, v35, v40, v45, v50, a5);
			v85 = v83;
			break 'b5;
		}
	}
	return v85;
}

/// `semi_change_clear`'s chunk of every lane.
pub(super) unsafe fn i9d2d4d90314d701b(cx: Cx) {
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
	i4c35cd4d204df620(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `fx_of`, called.
pub(super) unsafe fn i9d5e398d9abab200(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: u32, a4: u32, a5: u32) {
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	v3 = k;
	v10 = fla(cx.fp as u64 + 1536, 48);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(a0 as u64), |j| (((cx.fp as u64 + 1536)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v12 = fla(cx.fp as u64 + 1544, 48);
	{ let i = words2(iota(0)); stj_u64(v3, a1, |j| (((cx.fp as u64 + 1544)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 1552, 48);
	{ let i = words2(iota(0)); stj_u64(v3, a2, |j| (((cx.fp as u64 + 1552)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v16 = fla(cx.fp as u64 + 1560, 48);
	{ let i = words2(iota(0)); stj_u32(v3, splat(a3 as u32), |j| (((cx.fp as u64 + 1560)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 1564, 48);
	{ let i = words2(iota(0)); stj_u32(v3, splat(a4 as u32), |j| (((cx.fp as u64 + 1564)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v20 = fla(cx.fp as u64 + 1568, 48);
	v22 = lda_u32(add64(a1, splat64(352u64 as u64)), v3);
	{ let i = words2(iota(0)); stj_u32(v3, v22, |j| (((cx.fp as u64 + 1568)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v24 = fla(cx.fp as u64 + 1572, 48);
	v26 = lda_u32(add64(a1, splat64(364u64 as u64)), v3);
	{ let i = words2(iota(0)); stj_u32(v3, v26, |j| (((cx.fp as u64 + 1572)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 1576, 48);
	v30 = lda_u32(add64(a1, splat64(368u64 as u64)), v3);
	{ let i = words2(iota(0)); stj_u32(v3, v30, |j| (((cx.fp as u64 + 1576)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 1580, 48);
	{ let i = words2(iota(0)); stj_u32(v3, splat(a5 as u32), |j| (((cx.fp as u64 + 1580)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 3072, 48);
	cpy(at((cx.fp as u64 + 3072), iota(0), 48), at((cx.fp as u64 + 1536), iota(0), 48), &v3, 48);
	return ;
}

