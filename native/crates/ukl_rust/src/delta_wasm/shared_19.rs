//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `probe_may`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i32dacdd164abb740(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v56: u32;
	let mut v60: R<2>;
	let mut v65: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v84: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v86: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v111: u64;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v121: u32;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v152: R<4>;
	let mut v139: R<4>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v153: bool;
	let mut v140: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v179: u32;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v155: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v176: u32;
	'b4: {
		v8 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v22 = false;
		v23 = (l64(a0)[first(&v8) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v8, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i3156f28262064e8b(cx, fp.wrapping_add(4096), v8, a0, a1);
			v30 = add64(v29, splat64(432u64 as u64));
			v32 = lda_u32(add64(v30, splat64(24u64 as u64)), v8);
			(v38, v39, v40, v41) = (v8, 0u32, v11, splat(if v22 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v56 = 64u32.wrapping_add(v39.wrapping_mul(16u32));
							v60 = lda_u32(add64(v30, splat64(((v56.wrapping_add(4u32) as u64)) as u64)), v51);
							v65 = lda_u64(add64(v29, splat64(((400u32.wrapping_add(8u32.wrapping_mul(v39)) as u64)) as u64)), v51);
							v68 = lda_u32(add64(v30, splat64(((v56 as u64)) as u64)), v51);
							v70 = cne_r(and_r(v68, splat(16u32 as u32)), splat(0u32 as u32));
							v71 = v70;
							v72 = and_r(v51, v71);
							v73 = add64(a0, splat64(304u64 as u64));
							v74 = lda_u32(v73, v72);
							v76 = and_r(v70, ceq_r(v60, v74));
							v78 = and_r(v76, ne64(v65, splat64(0u64 as u64)));
							(v81, v82, v83) = (v51, 0u32, v78);
							'l10: loop {
								'b15: {
									v84 = any(&v81);
									if v84 {
										v97 = and_r(clt_r(splat(v82 as u32), v60), v83);
										v98 = and_r(v81, v97);
										v99 = any(&v98);
										if v99 {
											v106 = lda_u8(add64(v30, splat64(((v56.wrapping_add(8u32).wrapping_add(v82) as u64)) as u64)), v98);
											v107 = v106;
											v109 = lda_u64(add64(a0, splat64(280u64 as u64)), v98);
											v111 = (4u32.wrapping_mul(v82) as u64);
											v116 = bsl_r(v98, ceq_r(v107, and_r((lo::<2, 4>(shr64(v109, (v111 as u32) % 64))), splat(15u32 as u32))), v83);
											v117 = bic_r(v98, v40);
											v118 = any(&v117);
											if v118 {
												v121 = v82.wrapping_add(1u32);
												(v81, v82, v83) = (v117, v121, v116);
												continue 'l10;
											} else {
												v86 = v116;
												break 'b15;
											}
										} else {
											v86 = v83;
											break 'b15;
										}
									} else {
										v86 = v83;
										break 'b15;
									}
								}
								'b22: {
									v87 = bic_r(v51, v40);
									v89 = ceq_r(v86, R([vdupq_n_u32(0); 2]));
									v90 = and_r(v87, v89);
									v91 = bic_r(v87, v90);
									v92 = bic_r(v91, v40);
									v93 = any(&v92);
									if v93 {
										'b24: {
											v124 = ie8f48420da6e021b(cx, fp.wrapping_add(4096), v92, a0, 0u32);
											v125 = lda_u32(v73, v92);
											v127 = cgt_r(v125, splat(1u32 as u32));
											v128 = and_r(v92, v127);
											v129 = any(&v128);
											if v129 {
												(v150, v151, v152) = (v128, 0u32, splat64(2611923443488327891u64 as u64));
												'l23: loop {
													'b31: {
														v153 = any(&v150);
														if v153 {
															v161 = lda_u32(v73, v150);
															v163 = clt_r(splat(v151 as u32), v161);
															v164 = and_r(v150, v163);
															v165 = any(&v164);
															if v165 {
																v168 = ie8f48420da6e021b(cx, fp.wrapping_add(4096), v164, a0, v151);
																v170 = i2cbefc6f0da446a4(cx, fp.wrapping_add(4096), v164, 0u64, 0u32, v152, v168);
																v171 = bsl_w(v164, v170, v152);
																v172 = bic_r(v164, v40);
																v173 = any(&v172);
																if v173 {
																	v176 = v151.wrapping_add(1u32);
																	(v150, v151, v152) = (v172, v176, v171);
																	continue 'l23;
																} else {
																	v155 = v171;
																	break 'b31;
																}
															} else {
																v155 = v152;
																break 'b31;
															}
														} else {
															v155 = v152;
															break 'b31;
														}
													}
													v156 = bic_r(v128, v40);
													v157 = i5f71c87a360e750d(cx, fp.wrapping_add(4096), v156, 0u64, 0u32, v155, 24301u64);
													v159 = bsl_w(v156, v157, v124);
													v139 = v159;
													break 'b24;
												}
											} else {
												v139 = v124;
												break 'b24;
											}
										}
										v140 = lo::<2, 4>(v65);
										v142 = i54b83b1546fc88d9(cx, fp.wrapping_add(4096), v92, 0u64, 0u32, v139);
										v143 = if3690a9f65274c17(cx, fp.wrapping_add(4096), v92, v29, v140, v142);
										v145 = ceq_r(v143, splat(0u32 as u32));
										v146 = and_r(v92, v145);
										v147 = bsl_r(v146, splat(if false { u32::MAX } else { 0 }), v41);
										v148 = orr_r(v40, v146);
										(v132, v133) = (v148, v147);
										break 'b22;
									} else {
										(v132, v133) = (v40, v41);
										break 'b22;
									}
								}
								v134 = bic_r(v51, v132);
								v135 = any(&v134);
								if v135 {
									v179 = v39.wrapping_add(1u32);
									(v38, v39, v40, v41) = (v134, v179, v132, v133);
									continue 'l3;
								} else {
									(v44, v45) = (v132, v133);
									break 'b9;
								}
							}
						} else {
							(v44, v45) = (v40, v41);
							break 'b9;
						}
					} else {
						(v44, v45) = (v40, v41);
						break 'b9;
					}
				}
				v46 = bic_r(v8, v44);
				v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = ia9c9c4bed3ade4b6(cx, fp.wrapping_add(0), v8, v23, a1);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `runs_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i32db7a720fc10e7f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v28: R<4>;
	let mut v34: R<2>;
	v0 = k;
	v10 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v13 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	v14 = add_r(splat(376u32 as u32), a2);
	v17 = ldg_u8_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v20 = cne_r(v17, splat(0u32 as u32));
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v20);
	v28 = lda_u64_o(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v21);
	v34 = lda_u32_o(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v22);
	return bsl_w(v22, sx64(v34), v28);
}

/// `ch_lower_fn`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i32fcd12360c82872(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<2>, a7: u64, a8: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v387: R<4>;
	let mut v388: u64;
	let mut v389: u64;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v392: u64;
	let mut v393: u64;
	let mut v394: R<4>;
	let mut v13: R<2>;
	let mut v19: u32;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v397: u64;
	let mut v46: R<4>;
	let mut v395: u64;
	let mut v47: R<4>;
	let mut v396: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v143: R<4>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v163: R<4>;
	let mut v170: R<4>;
	let mut v177: R<4>;
	let mut v183: R<4>;
	let mut v186: R<2>;
	let mut v187: u32;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v207: R<2>;
	let mut v208: u32;
	let mut v209: R<2>;
	let mut v213: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<4>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: R<2>;
	let mut v380: R<2>;
	let mut v384: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v246: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v275: R<4>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v357: R<4>;
	let mut v358: R<4>;
	let mut v365: R<4>;
	let mut v366: R<4>;
	let mut v373: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v375: u32;
	'b3: {
		v3 = k;
		v387 = fla((fp as u64).wrapping_add(0), 4);
		v388 = (fp as u64).wrapping_add(0);
		v389 = a7.wrapping_sub(v388);
		v390 = add64(v387, splat64(v389 as u64));
		v391 = fla((fp as u64).wrapping_add(0), 4);
		v392 = (fp as u64).wrapping_add(0);
		v393 = a8.wrapping_sub(v392);
		v394 = add64(v391, splat64(v393 as u64));
		v13 = R([vdupq_n_u32(0); 2]);
		v19 = 0u32;
		v36 = add64(a0, splat64(180u64 as u64));
		v37 = lda_u32(v36, v3);
		v38 = i22882db191c11df5(cx, fp.wrapping_add(23552), v3, a0, v37, a6, splat(2u32 as u32));
		v39 = lda_u32(v36, v3);
		v40 = i22882db191c11df5(cx, fp.wrapping_add(23552), v3, a0, v39, a6, splat(3u32 as u32));
		v41 = lda_u32(v36, v3);
		v42 = i22882db191c11df5(cx, fp.wrapping_add(15872), v3, a0, v41, a6, splat(5u32 as u32));
		v43 = ic073b3d04e635d90(cx, fp.wrapping_add(15872), v3, a0, a4, a5, v38, v40);
		v44 = fla((fp as u64).wrapping_add(10496), 4);
		v397 = (fp as u64).wrapping_add(10496);
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v46 = fla((fp as u64).wrapping_add(9984), 4);
		v395 = (fp as u64).wrapping_add(9984);
		v47 = fla((fp as u64).wrapping_add(10240), 4);
		v396 = (fp as u64).wrapping_add(10240);
		v48 = i51f7398a9adc6f90(cx, fp.wrapping_add(15872), v3, a0, a1, a2, a3, a4, a5, a6, v43, v395, v396);
		v49 = v48;
		v50 = and_r(v3, v49);
		v51 = bic_r(v3, v49);
		v52 = any(&v50);
		if v52 {
			v54 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v55 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v56 = i048a3ebcdac70fcf(cx, fp.wrapping_add(15872), v50, a1, v42, v43, v54, v55, v397);
			v59 = v56;
			break 'b3;
		} else {
			v59 = splat(v19 as u32);
			break 'b3;
		}
	}
	'b6: {
		v60 = bsl_r(v51, splat(4294967295u32 as u32), v59);
		v62 = ceq_r(v60, splat(4294967295u32 as u32));
		v63 = and_r(v3, v62);
		v64 = any(&v63);
		if v64 {
			v67 = ceq_r(v43, splat(0u32 as u32));
			v68 = bic_r(v63, v67);
			v71 = ie281d81ecfafce6f(cx, fp.wrapping_add(15872), v63, a1, v42, bsl_r(v68, sub_r(v43, splat(1u32 as u32)), splat(0u32 as u32)));
			v73 = ceq_r(v71, splat(4294967295u32 as u32));
			v74 = bic_r(v63, v73);
			v75 = bsl_r(v74, splat(11u32 as u32), splat(10u32 as u32));
			(v78, v79) = (v63, v75);
			break 'b6;
		} else {
			(v78, v79) = (v13, splat(v19 as u32));
			break 'b6;
		}
	}
	'b11: {
		v80 = bic_r(v3, v78);
		v81 = any(&v80);
		if v81 {
			'b12: {
				v83 = sub_r(v43, splat(1u32 as u32));
				v84 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v85 = ic57d25e84994e6e1(cx, fp.wrapping_add(15872), v80, a1, v84);
				v86 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v92 = lda_u32_o(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v86)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v80);
				v93 = and_r(v92, splat(255u32 as u32));
				v95 = cne_r(v60, splat(0u32 as u32));
				v96 = and_r(v80, v95);
				v97 = any(&v96);
				if v97 {
					v102 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v103 = add_r(splat(1u32 as u32), v60);
					v105 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v102));
					v110 = lda_u32_o(add64(a1, cat_w(add_r(v105, mul_r(splat(4u32 as u32), v103)), R([vdupq_n_u32(0); 2]))), v96);
					v113 = bsl_r(v96, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v110.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), v93);
					v116 = bsl_r(v96, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v110.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32)), v83);
					v118 = bsl_r(v96, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v110.0[r], vdupq_n_s32(-(((20u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(528u32 as u32));
					v120 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v110.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32));
					v123 = and_r(v85, clt_r(v120, splat(2u32 as u32)));
					v124 = bic_r(v96, v123);
					v127 = bsl_r(v96, bsl_r(v124, v120, sub_r(splat(1u32 as u32), v120)), v83);
					(v130, v131, v132, v133) = (v116, v113, v118, v127);
					break 'b12;
				} else {
					(v130, v131, v132, v133) = (v83, v93, splat(528u32 as u32), v83);
					break 'b12;
				}
			}
			sta_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 2]))), v80, splat(9u32 as u32));
			v143 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32_o(v143, v80, (lo::<2, 4>(v42)));
			v150 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
			v151 = add_r(v130, splat(1u32 as u32));
			sta_u32_o(v150, v80, v151);
			sta_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v80, v131);
			v163 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32_o(v163, v80, (lo::<2, 4>(v38)));
			v170 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32_o(v170, v80, (lo::<2, 4>(v40)));
			v177 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v177, v80, splat(4294967295u32 as u32));
			v183 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v183, v80, splat(0u32 as u32));
			(v186, v187, v188, v189, v190, v191) = (v80, 0u32, splat(4294967295u32 as u32), v79, v78, splat(0u32 as u32));
			'l13: loop {
				'b18: {
					v192 = any(&v186);
					if v192 {
						v202 = cle_r(splat(v187 as u32), v130);
						v203 = and_r(v186, v202);
						v204 = any(&v203);
						if v204 {
							'b25: {
								v207 = add_r(a3, splat(8u32 as u32));
								v208 = 4u32.wrapping_mul(v187);
								v209 = add_r(v207, splat(v208 as u32));
								v213 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v209)), R([vdupq_n_u32(0); 2])));
								sta_u32(v213, v203, splat(0u32 as u32));
								v216 = ceq_r(splat(v187 as u32), v130);
								v217 = bic_r(v203, v216);
								v220 = bsl_r(v217, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v132.0[r], vdupq_n_s32(-(((v208 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32)), splat(4294967295u32 as u32));
								v221 = fla((fp as u64).wrapping_add(14336), 8);
								{ let o = ld64n((fp as u64).wrapping_add(14336) as u64); st64n((fp as u64).wrapping_add(14336) as u64, bsl_w(v203, splat64((0i64 as i64) as u64), o)); }
								v224 = cne_r(v220, splat(15u32 as u32));
								v225 = and_r(v203, v224);
								v226 = any(&v225);
								if v226 {
									'b28: {
										v229 = bic_r(v225, v216);
										v230 = any(&v229);
										if v230 {
											'b31: {
												v241 = ceq_r(v220, splat(14u32 as u32));
												v242 = bic_r(v229, v241);
												v243 = any(&v242);
												if v243 {
													v255 = and_r(v85, clt_r(v220, splat(2u32 as u32)));
													v256 = bic_r(v242, v255);
													v259 = bsl_r(v242, bsl_r(v256, v220, sub_r(splat(1u32 as u32), v220)), v83);
													v262 = v259;
													break 'b31;
												} else {
													v262 = v83;
													break 'b31;
												}
											}
											v263 = bsl_r(v229, v262, v133);
											v246 = v263;
											break 'b28;
										} else {
											v246 = v133;
											break 'b28;
										}
									}
									'b37: {
										v247 = ib4912d90134cdccf(cx, fp.wrapping_add(15872), v225, a0, a1, a4, a5, a6, v246);
										v249 = ceq_r(v247, splat(4294967295u32 as u32));
										v250 = bic_r(v225, v249);
										v251 = any(&v250);
										if v251 {
											v266 = if2b9f1804250d6fe(cx, fp.wrapping_add(15872), v250, a0, a4, cat_w(v247, R([vdupq_n_u32(0); 2])), v221);
											v267 = bsl_r(v250, v266, splat(0u32 as u32));
											v270 = v267;
											break 'b37;
										} else {
											v270 = splat(0u32 as u32);
											break 'b37;
										}
									}
									v271 = bsl_r(v225, v270, splat(7u32 as u32));
									v272 = and_r(v225, v249);
									{ let o = ld64n((fp as u64).wrapping_add(14336) as u64); st64n((fp as u64).wrapping_add(14336) as u64, bsl_w(v272, splat64((0i64 as i64) as u64), o)); }
									v233 = v271;
									break 'b25;
								} else {
									v233 = splat(7u32 as u32);
									break 'b25;
								}
							}
							'b36: {
								v235 = ceq_r(v233, splat(1u32 as u32));
								v236 = and_r(v203, v235);
								v237 = bic_r(v203, v235);
								v238 = any(&v236);
								if v238 {
									v275 = ld64n((fp as u64).wrapping_add(14336) as u64);
									v276 = ic17a712a4daf8197(cx, fp.wrapping_add(15872), v236, a1, a2, v209, v275);
									v278 = cne_r(v276, splat(4294967295u32 as u32));
									v279 = and_r(v236, v278);
									v280 = bic_r(v236, v278);
									v281 = bsl_r(v279, splat(2u32 as u32), v233);
									v287 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v276, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v279);
									v288 = bsl_r(v279, v287, splat(0u32 as u32));
									v289 = any(&v280);
									if v289 {
										'b42: {
											v314 = and_r(v280, v216);
											v315 = bic_r(v280, v216);
											v316 = any(&v314);
											if v316 {
												v319 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v389 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v320 = bsl_r(v314, v319, v188);
												v321 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v389 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												{ let v = add_r(v321, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v389 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v314, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v389 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v326 = bsl_r(v314, orr_r(orr_r(v320, splat(64768u32 as u32)), splat(0u32 as u32)), v288);
												(v329, v330) = (v326, v320);
												break 'b42;
											} else {
												(v329, v330) = (v288, v188);
												break 'b42;
											}
										}
										v331 = bsl_r(v315, splat(11u32 as u32), v189);
										v332 = orr_r(v190, v315);
										(v292, v293, v294, v295, v296) = (v281, v331, v332, v329, v330);
										break 'b36;
									} else {
										(v292, v293, v294, v295, v296) = (v281, v189, v190, v288, v188);
										break 'b36;
									}
								} else {
									(v292, v293, v294, v295, v296) = (v233, v189, v190, splat(0u32 as u32), v188);
									break 'b36;
								}
							}
							'b43: {
								v298 = ceq_r(v292, splat(6u32 as u32));
								v299 = and_r(v237, v298);
								v300 = bic_r(v237, v298);
								v302 = cne_r(splat(v187 as u32), v130);
								v303 = and_r(v299, v302);
								v304 = bsl_r(v303, splat(11u32 as u32), v293);
								v305 = orr_r(v294, v303);
								v307 = ceq_r(v292, splat(0u32 as u32));
								v308 = and_r(v300, v307);
								v309 = bsl_r(v308, splat(8u32 as u32), v304);
								v310 = orr_r(v305, v308);
								v311 = bic_r(v203, v310);
								v312 = any(&v311);
								if v312 {
									v334 = ceq_r(v292, splat(2u32 as u32));
									v336 = orr_r(v334, ceq_r(v292, splat(4u32 as u32)));
									v338 = orr_r(v336, ceq_r(v292, splat(5u32 as u32)));
									v341 = orr_r(v338, ceq_r(v292, splat(7u32 as u32)));
									v342 = and_r(v311, v341);
									v345 = bsl_r(v342, orr_r(v191, splat(1u32.wrapping_shl(v187 as u32) as u32)), v191);
									sta_u32(v213, v311, v292);
									sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v209, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v311, v295);
									v357 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v209, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
									v358 = ld64n((fp as u64).wrapping_add(14336) as u64);
									sta_u32(v357, v311, (lo::<2, 4>(v358)));
									v365 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v209, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
									v366 = ld64n((fp as u64).wrapping_add(14336) as u64);
									sta_u32(v365, v311, (lo::<2, 4>(shr64(v366, (32u64 as u32) % 64))));
									v373 = v345;
									break 'b43;
								} else {
									v373 = v191;
									break 'b43;
								}
							}
							if v312 {
								v375 = v187.wrapping_add(1u32);
								(v186, v187, v188, v189, v190, v191) = (v311, v375, v296, v309, v310, v373);
								continue 'l13;
							} else {
								(v194, v195, v196, v197) = (v310, v296, v373, v309);
								break 'b18;
							}
						} else {
							(v194, v195, v196, v197) = (v190, v188, v191, v189);
							break 'b18;
						}
					} else {
						(v194, v195, v196, v197) = (v190, v188, v191, v189);
						break 'b18;
					}
				}
				v198 = bic_r(v80, v194);
				v199 = any(&v198);
				if v199 {
					sta_u32(v177, v198, v195);
					sta_u32(v183, v198, v196);
					v380 = add_r(a3, splat(8u32 as u32));
					{ let v = add_r(v380, mul_r(splat(4u32 as u32), v151)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v393 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v198, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v393 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v384 = bsl_r(v198, splat(0u32 as u32), v197);
					v100 = v384;
					break 'b11;
				} else {
					v100 = v197;
					break 'b11;
				}
			}
		} else {
			v100 = v79;
			break 'b11;
		}
	}
	return v100;
}

/// `phase_freeze`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i330d8511e4759fa8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: u8;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v40: u64;
	v4 = k;
	v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v12 = a1.wrapping_add(336u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = (v13 as u32);
	v16 = (((v11.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v17 = (v16 as u32);
	v18 = (fp as u64).wrapping_add(7168);
	v19 = (fp as u64).wrapping_add(38400);
	i6d1bee4a5cbe8398(cx, fp.wrapping_add(22528), v4, a0, v18.wrapping_sub(v19));
	v22 = (((v18 as u64)) as *const u32).read_unaligned();
	i6d7428a808732ede(cx, fp.wrapping_add(22528), v4, a1, v14, v17, v22);
	v24 = (((v12 as u64)) as *const u64).read_unaligned();
	v28 = a1.wrapping_add((((((v24 as u32)).wrapping_add(12u32)) as u64)));
	v29 = (fp as u64).wrapping_add(14080);
	v30 = (fp as u64).wrapping_add(39936);
	i2d3a0b70b1673911(cx, fp.wrapping_add(22528), v4, a0, a1, v29.wrapping_sub(v30));
	v33 = idd8a580b2fa58429(cx, fp.wrapping_add(22528), v4, v29);
	(((v28 as u64)) as *mut u32).write_unaligned(v33);
	v36 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	i6d7428a808732ede(cx, fp.wrapping_add(22528), v4, a1, ((v36 as u32)), 0u32, 0u32);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	i6d7428a808732ede(cx, fp.wrapping_add(22528), v4, a1, ((v40 as u32)), 0u32, 0u32);
	return ;
}

/// `ch_reads_from`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i332924cd6a50a470(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v33: u32;
	let mut v23: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v51: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v53: u32;
	'b4: {
		v0 = k;
		v15 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v15)) {
			(v18, v19) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v23 = a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v18))));
					v27 = (((a0.wrapping_add(((v23.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v30 = (((a0.wrapping_add(((v23 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 == 2u32)) {
						if ((((v27 & 255u32)) == a2)) {
							'b14: {
								if ((a3 != 0u32)) {
									v51 = v18;
									break 'b14;
								} else {
									v49 = (v27.wrapping_shr(16u32 as u32) & 255u32);
									v51 = v49;
									break 'b14;
								}
							}
							v53 = (v19 | 1u32.wrapping_shl(v51 as u32));
							v44 = v53;
							break 'b9;
						} else {
							v44 = v19;
							break 'b9;
						}
					} else {
						v44 = v19;
						break 'b9;
					}
				}
				v45 = any(&v0);
				if v45 {
					v55 = v18.wrapping_add(1u32);
					if v45 {
						if ((v55 < v15)) {
							(v18, v19) = (v55, v44);
							continue 'l3;
						} else {
							v33 = v44;
							break 'b4;
						}
					} else {
						v33 = v44;
						break 'b4;
					}
				} else {
					v33 = v44;
					break 'b4;
				}
			}
		} else {
			v33 = 0u32;
			break 'b4;
		}
	}
	return v33;
}

/// `merge_encsum_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i33385f3fa921e5f8(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i8faecfb541a3037e(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i33451706582c2659(cx: Cx) {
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i922ea6b71161a8fd(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `po_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i33c515f9065ba7a8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v11: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: i64;
	let mut v31: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v43: bool;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v88: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v94: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v109: u64;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v83: u32;
	let mut v120: R<2>;
	let mut v128: R<2>;
	let mut v129: u32;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v132: bool;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v159: u32;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: u32;
	'b4: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v20 = lda_u32(add64(a1, splat64(48u64 as u64)), v4);
		v22 = cne_r(v20, splat(0u32 as u32));
		v23 = and_r(v4, v22);
		v24 = any(&v23);
		if v24 {
			v26 = add64(a1, splat64(24u64 as u64));
			v27 = lda_u64(v26, v23);
			v28 = add64(a1, splat64(32u64 as u64));
			v29 = lda_u64(v28, v23);
			v30 = ((-1i64 as i32) as i64);
			v31 = ic073b3d04e635d90(cx, fp.wrapping_add(11264), v23, a0, v27, v29, splat64(v30 as u64), splat64(v30 as u64));
			(v39, v40, v41, v42) = (v23, 0u32, splat(if v17 { u32::MAX } else { 0 }), v11);
			'l3: loop {
				v43 = any(&v39);
				if v43 {
					v46 = clt_r(splat(v40 as u32), v31);
					v47 = and_r(v39, v46);
					v48 = any(&v47);
					if v48 {
						'b17: {
							v51 = lda_u64(v26, v47);
							v52 = lda_u64(v28, v47);
							v54 = iefe93d1409d71272(cx, fp.wrapping_add(11264), v47, a0, v51, v52, splat64(v30 as u64), splat64(v30 as u64), splat64(((v40 as i64)) as u64));
							v55 = cne_r(v54, splat(4294967295u32 as u32));
							v56 = v55;
							v57 = and_r(v47, v56);
							v58 = any(&v57);
							if v58 {
								v61 = lda_u64(v26, v57);
								v62 = cat_w(v54, R([vdupq_n_u32(0); 2]));
								v63 = fla((fp as u64).wrapping_add(10240), 8);
								v64 = if2b9f1804250d6fe(cx, fp.wrapping_add(11264), v57, a0, v61, v62, v63);
								v66 = bsl_r(v57, ceq_r(v64, splat(1u32 as u32)), v55);
								v69 = v66;
								break 'b17;
							} else {
								v69 = v55;
								break 'b17;
							}
						}
						v70 = v69;
						v71 = and_r(v47, v70);
						v72 = fla((fp as u64).wrapping_add(10240), 8);
						v73 = ld64n((fp as u64).wrapping_add(10240) as u64);
						v76 = and_r(v69, eq64(v73, a2));
						v77 = and_r(v47, v76);
						v78 = bsl_r(v77, splat(if true { u32::MAX } else { 0 }), v41);
						v79 = orr_r(v42, v77);
						v80 = bic_r(v47, v79);
						v81 = any(&v80);
						if v81 {
							v83 = v40.wrapping_add(1u32);
							(v39, v40, v41, v42) = (v80, v83, v78, v79);
							continue 'l3;
						} else {
							(v34, v35) = (v79, v78);
							break 'b4;
						}
					} else {
						(v34, v35) = (v42, v41);
						break 'b4;
					}
				} else {
					(v34, v35) = (v42, v41);
					break 'b4;
				}
			}
		} else {
			(v34, v35) = (v11, splat(if v17 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v36 = bic_r(v4, v34);
		v37 = any(&v36);
		if v37 {
			(v90, v91, v92, v93) = (v36, 0u32, v34, v35);
			'l11: loop {
				'b20: {
					v94 = any(&v90);
					if v94 {
						v102 = lda_u32(add64(a1, splat64(52u64 as u64)), v90);
						v104 = clt_r(splat(v91 as u32), v102);
						v105 = and_r(v90, v104);
						v106 = any(&v105);
						if v106 {
							'b26: {
								v109 = (v91 as u64);
								v113 = eq64(and_r(shr64(a3, (v109 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
								v114 = and_r(v105, v113);
								v115 = bic_r(v105, v114);
								v116 = bic_r(v115, v92);
								v117 = any(&v116);
								if v117 {
									v120 = iaf39666cc1d63068(cx, fp.wrapping_add(11264), v116, a0, a1, splat(v91 as u32));
									(v128, v129, v130, v131) = (v116, 0u32, v93, v92);
									'l25: loop {
										v132 = any(&v128);
										if v132 {
											v135 = clt_r(splat(v129 as u32), v120);
											v136 = and_r(v128, v135);
											v137 = any(&v136);
											if v137 {
												v140 = fla((fp as u64).wrapping_add(10240), 8);
												v141 = ib2c89241ddb68df0(cx, fp.wrapping_add(11264), v136, a0, a1, splat(v91 as u32), v129, v140);
												v142 = ceq_r(v141, splat(1u32 as u32));
												v143 = v142;
												v144 = and_r(v136, v143);
												v145 = ld64n((fp as u64).wrapping_add(10240) as u64);
												v148 = and_r(v142, eq64(v145, a2));
												v149 = and_r(v136, v148);
												v150 = bsl_r(v149, splat(if true { u32::MAX } else { 0 }), v130);
												v151 = orr_r(v131, v149);
												v152 = bic_r(v136, v151);
												v153 = any(&v152);
												if v153 {
													v156 = v129.wrapping_add(1u32);
													(v128, v129, v130, v131) = (v152, v156, v150, v151);
													continue 'l25;
												} else {
													(v123, v124) = (v151, v150);
													break 'b26;
												}
											} else {
												(v123, v124) = (v131, v130);
												break 'b26;
											}
										} else {
											(v123, v124) = (v131, v130);
											break 'b26;
										}
									}
								} else {
									(v123, v124) = (v92, v93);
									break 'b26;
								}
							}
							v125 = bic_r(v105, v123);
							v126 = any(&v125);
							if v126 {
								v159 = v91.wrapping_add(1u32);
								(v90, v91, v92, v93) = (v125, v159, v123, v124);
								continue 'l11;
							} else {
								(v96, v97) = (v123, v124);
								break 'b20;
							}
						} else {
							(v96, v97) = (v92, v93);
							break 'b20;
						}
					} else {
						(v96, v97) = (v92, v93);
						break 'b20;
					}
				}
				v98 = bic_r(v36, v96);
				v99 = bsl_r(v98, splat(if false { u32::MAX } else { 0 }), v97);
				v88 = v99;
				break 'b12;
			}
		} else {
			v88 = v35;
			break 'b12;
		}
	}
	return v88;
}

/// `wv_xval`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i341efba82a6d5255(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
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
					v37 = i29888dcc5faebf37(cx, fp.wrapping_add(10240), v24, a0, a1, v36);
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
			v28 = i0110876769bd0d02(cx, fp.wrapping_add(0), v1, v11, a1, a2);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3453afe4e46fe144(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: u32;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = (if true { AtomicU32::from_ptr((v8.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v12 as i32));
}

/// `wv_value`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3464f705a0e662e5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: u64, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v73: u32;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	'b5: {
		v1 = k;
		v17 = and_r(a5, splat(255u32 as u32));
		v19 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v21 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v23 = ceq_r(v19, splat(255u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = ceq_r(v19, splat(253u32 as u32));
				v30 = and_r(v25, v29);
				v31 = any(&v30);
				if v31 {
					v37 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
					v38 = add_r(splat(4u32 as u32), v17);
					v40 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v40 as u32), a4), v38)));
					v47 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v30, v44), 1);
					v49 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v47));
					v52 = ldg_u64_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v30, v49), 1);
					v54 = bsl_w(v30, v52, a2);
					v55 = orr_r(v24, v30);
					(v58, v59) = (v55, v54);
					break 'b6;
				} else {
					(v58, v59) = (v24, a2);
					break 'b6;
				}
			}
			v60 = bic_r(v25, v58);
			v61 = any(&v60);
			if v61 {
				'b11: {
					v63 = ceq_r(v19, splat(6u32 as u32));
					v66 = orr_r(v63, ceq_r(v17, splat(255u32 as u32)));
					v67 = bic_r(v60, v66);
					v68 = any(&v67);
					if v68 {
						v71 = add_r(splat(4u32 as u32), v17);
						v73 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v77 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v73 as u32), a4), v71)));
						v80 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v67, v77), 1);
						v81 = bsl_r(v67, v80, splat(0u32 as u32));
						v84 = v81;
						break 'b11;
					} else {
						v84 = splat(0u32 as u32);
						break 'b11;
					}
				}
				v85 = i28b2bf5bcbb0f7ce(cx, fp.wrapping_add(3072), v60, a0, a1, a2, v19, v84, v21);
				v86 = bsl_w(v60, v85, v59);
				v34 = v86;
				break 'b5;
			} else {
				v34 = v59;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `sk_count_in`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i34805818f3a16ace(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v44: u32;
	let mut v52: u32;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v86: R<2>;
	let mut v87: u64;
	let mut v88: R<4>;
	let mut v83: R<4>;
	let mut v89: bool;
	let mut v84: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v139: R<4>;
	let mut v145: R<2>;
	let mut v146: u64;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v142: R<4>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v117: u64;
	let mut v149: bool;
	let mut v143: bool;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v236: R<2>;
	let mut v161: R<4>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v168: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v195: R<2>;
	let mut v196: u64;
	let mut v197: R<4>;
	let mut v192: R<4>;
	let mut v180: u64;
	let mut v198: bool;
	let mut v193: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<4>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v223: u64;
	'b5: {
		v4 = k;
		v15 = fla((fp as u64).wrapping_add(1280), 24);
		stj_u64(v4, a0, |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 24)) as *mut u8);
		v17 = fla((fp as u64).wrapping_add(1288), 24);
		stj_u32(v4, a1, |j| (((fp as u64).wrapping_add(1288)).wrapping_add(j as u64 * 24)) as *mut u8);
		v19 = fla((fp as u64).wrapping_add(1292), 24);
		stj_u32(v4, a2, |j| (((fp as u64).wrapping_add(1292)).wrapping_add(j as u64 * 24)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(1296), 24);
		stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1296)).wrapping_add(j as u64 * 24)) as *mut u8);
		v23 = i026cdd93d259765b(cx, fp.wrapping_add(4608), v4, v15);
		v26 = cne_r(v23, splat(1u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = i026cdd93d259765b(cx, fp.wrapping_add(4608), v28, v15);
				v32 = v31;
				v33 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v28, v15);
				if v29 {
					v38 = 0u32;
					'l6: loop {
						v39 = i026cdd93d259765b(cx, fp.wrapping_add(4608), v28, v15);
						if v29 {
							v44 = v38.wrapping_add(1u32);
							if v29 {
								if ((v44 < 256u32)) {
									v38 = v44;
									continue 'l6;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				if v29 {
					v52 = 0u32;
					'l14: loop {
						v53 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v28, v15);
						if v29 {
							v66 = v52.wrapping_add(1u32);
							if v29 {
								if ((v66 < 256u32)) {
									v52 = v66;
									continue 'l14;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
				} else {
					break 'b15;
				}
			}
			v55 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v28, v15);
			v56 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
			v59 = and_r(v28, v58);
			v60 = orr_r(v27, v59);
			v61 = bic_r(v28, v60);
			v62 = any(&v61);
			if v62 {
				'b29: {
					v75 = ceq_r(v32, splat(0u32 as u32));
					v76 = and_r(v61, v75);
					v77 = bic_r(v61, v75);
					v78 = any(&v76);
					if v78 {
						(v86, v87, v88) = (v76, 0u64, splat64(0u64 as u64));
						'l28: loop {
							v89 = any(&v86);
							if v89 {
								v91 = lt64(splat64(v87 as u64), v55);
								v92 = v91;
								v93 = and_r(v86, v92);
								v94 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
								v96 = and_r(v91, v94);
								v97 = and_r(v86, v96);
								v98 = any(&v97);
								if v98 {
									v101 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v97, v15);
									v103 = shr64(v101, (1u64 as u32) % 64);
									v107 = eor_r(v103, sub64(R([vdupq_n_u32(0); 4]), and_r(v101, splat64(1u64 as u64))));
									v108 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v97, v15);
									v110 = eq64(v107, a3);
									v111 = and_r(v97, v110);
									v112 = bsl_w(v111, v108, v88);
									v113 = bic_r(v97, v60);
									v114 = any(&v113);
									if v114 {
										v117 = v87.wrapping_add(1u64);
										(v86, v87, v88) = (v113, v117, v112);
										continue 'l28;
									} else {
										v83 = v112;
										break 'b29;
									}
								} else {
									v83 = v88;
									break 'b29;
								}
							} else {
								v83 = v88;
								break 'b29;
							}
						}
					} else {
						v83 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b38: {
					v84 = any(&v77);
					if v84 {
						'b42: {
							v121 = ceq_r(v32, splat(1u32 as u32));
							v122 = and_r(v77, v121);
							v123 = bic_r(v77, v121);
							v124 = any(&v122);
							if v124 {
								v132 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v122, v15);
								v134 = shr64(v132, (1u64 as u32) % 64);
								v139 = eor_r(v134, sub64(R([vdupq_n_u32(0); 4]), and_r(v132, splat64(1u64 as u64))));
								(v145, v146, v147, v148) = (v122, 0u64, splat64((0i64 as i64) as u64), v83);
								'l41: loop {
									v149 = any(&v145);
									if v149 {
										v151 = lt64(splat64(v146 as u64), v55);
										v152 = v151;
										v153 = and_r(v145, v152);
										v154 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
										v156 = and_r(v151, v154);
										v157 = and_r(v145, v156);
										v158 = any(&v157);
										if v158 {
											v161 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v157, v15);
											v165 = bsl_w(v157, add64(v147, v161), v147);
											v166 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v157, v15);
											v168 = v139;
											v173 = eq64(add64(v168, v165), a3);
											v174 = and_r(v157, v173);
											v175 = bsl_w(v174, v166, v148);
											v176 = bic_r(v157, v60);
											v177 = any(&v176);
											if v177 {
												v180 = v146.wrapping_add(1u64);
												(v145, v146, v147, v148) = (v176, v180, v165, v175);
												continue 'l41;
											} else {
												v142 = v175;
												break 'b42;
											}
										} else {
											v142 = v148;
											break 'b42;
										}
									} else {
										v142 = v148;
										break 'b42;
									}
								}
							} else {
								v142 = v83;
								break 'b42;
							}
						}
						v143 = any(&v123);
						if v143 {
							'b58: {
								v184 = ceq_r(v32, splat(2u32 as u32));
								v185 = and_r(v123, v184);
								v186 = bic_r(v123, v184);
								v187 = any(&v185);
								if v187 {
									(v195, v196, v197) = (v185, 0u64, v142);
									'l57: loop {
										v198 = any(&v195);
										if v198 {
											v200 = lt64(splat64(v196 as u64), v55);
											v201 = v200;
											v202 = and_r(v195, v201);
											v203 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
											v205 = and_r(v200, v203);
											v206 = and_r(v195, v205);
											v207 = any(&v206);
											if v207 {
												v210 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v206, v15);
												v211 = v210;
												v212 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v206, v15);
												v216 = eq64(v211, a3);
												v217 = and_r(v206, v216);
												v218 = bsl_w(v217, v212, v197);
												v219 = bic_r(v206, v60);
												v220 = any(&v219);
												if v220 {
													v223 = v196.wrapping_add(1u64);
													(v195, v196, v197) = (v219, v223, v218);
													continue 'l57;
												} else {
													v192 = v218;
													break 'b58;
												}
											} else {
												v192 = v197;
												break 'b58;
											}
										} else {
											v192 = v197;
											break 'b58;
										}
									}
								} else {
									v192 = v142;
									break 'b58;
								}
							}
							v193 = orr_r(v60, v186);
							(v127, v128) = (v193, v192);
							break 'b38;
						} else {
							(v127, v128) = (v60, v142);
							break 'b38;
						}
					} else {
						(v127, v128) = (v60, v83);
						break 'b38;
					}
				}
				v129 = bic_r(v61, v127);
				v130 = any(&v129);
				if v130 {
					v226 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
					v228 = ceq_r(v226, R([vdupq_n_u32(0); 2]));
					v229 = and_r(v129, v228);
					v230 = orr_r(v127, v229);
					v231 = bic_r(v129, v230);
					v232 = any(&v231);
					if v232 {
						sta_u64_o(a4, v231, v128);
						v236 = bsl_r(v231, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v36 = v236;
						break 'b5;
					} else {
						v36 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v36 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v36 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v36;
}

/// `seq_val`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3482f88465846ab1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v14: i64;
	let mut v15: bool;
	let mut v17: bool;
	let mut v20: i64;
	let mut v24: bool;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: i64;
	'b5: {
		v1 = k;
		v9 = (((a1 as u64)) as *const u32).read_unaligned();
		v11 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v14 = i9e83cbb3f2b881cd(cx, fp.wrapping_add(13824), v1, a0, a1, a2);
		v15 = (v9 == 0u32);
		if v15 {
			'b6: {
				v17 = (v11 >= 3u32);
				if v17 {
					v24 = v15;
					break 'b6;
				} else {
					v24 = v17;
					break 'b6;
				}
			}
			'b9: {
				if v24 {
					v27 = iae4150f6f192c833(cx, fp.wrapping_add(27648), v1, a0, v13.wrapping_add(a2), 0u32);
					v30 = v27;
					break 'b9;
				} else {
					v30 = (0i64 as i64);
					break 'b9;
				}
			}
			v31 = i447a3799fbe9f5e6(cx, fp.wrapping_add(13824), v1, v11, v14, v30);
			v20 = v31;
			break 'b5;
		} else {
			v20 = v14;
			break 'b5;
		}
	}
	return v20;
}

/// `wave_retract_write_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i348dc5a2e491a1ff(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `square_map_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i349adec79e9a3d9a(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v10: R<2>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<4>;
	let mut v54: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v74: u32;
	let mut v75: bool;
	let mut v82: bool;
	let mut v79: u32;
	let mut v80: bool;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v92: u32;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: u32;
	let mut v101: u64;
	let mut v103: u32;
	let mut v104: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v113: u64;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v118: u64;
	let mut v119: R<4>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(38400);
	ifda0216f638d56dc(cx, fp.wrapping_add(21504), v10, v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7936), 176);
	v54 = (l64(v53)[first(&v10) & 7] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = ic2c17aa8155b9af3(cx, fp.wrapping_add(21504), v10, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = ib9bd12cf59c960a7(cx, fp.wrapping_add(21504), v10, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v74 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v75 = (v74 != 0u32);
			if v75 {
				v82 = v75;
				break 'b5;
			} else {
				v79 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v80 = (v79 != 0u32);
				v82 = v80;
				break 'b5;
			}
		}
		if v82 {
			return ;
		} else {
			v86 = a27.wrapping_sub(v60).wrapping_mul(8u32);
			v87 = add_r(splat(v86 as u32), a28);
			v92 = (((v71.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v94 = cge_r(v87, splat(v92 as u32));
			v95 = and_r(v10, v94);
			v96 = bic_r(v10, v95);
			v97 = any(&v96);
			if v97 {
				v100 = (((v64.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v101 = if4efe24dd03617c6(cx, fp.wrapping_add(21504), v96, v49, v100);
				v103 = (((v64.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v104 = if4efe24dd03617c6(cx, fp.wrapping_add(21504), v96, v49, v103);
				v106 = (((v101.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v107 = v104.wrapping_add(320u64);
				(((v107 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v106)));
				(((v104.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v106);
				v113 = v101.wrapping_add(336u64);
				v115 = mul64(cat_w(v87, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
				v117 = ld_u64((0u64.wrapping_add((v113 as u64))) as *const u8, ix_on(v96, v87), 8);
				v118 = v104.wrapping_add(336u64);
				v119 = add64(splat64(v118 as u64), v115);
				{ let i = words2(v87); stj_u64(v96, mul64(mul64(v117, v117), v117), |j| ((0u64.wrapping_add((v118 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i34beb6249e201dd1(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v14: R<2>;
	let mut v57: u32;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v85: u32;
	let mut v89: u32;
	let mut v93: u64;
	let mut v96: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v106: u32;
	let mut v107: bool;
	let mut v114: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v119: R<2>;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v150: u32;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: u32;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u64;
	let mut v211: u64;
	let mut v214: R<4>;
	let mut v215: u64;
	let mut v218: u32;
	let mut v220: R<2>;
	let mut v222: u32;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v246: R<2>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v257: R<4>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v266: R<4>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v275: R<2>;
	let mut v279: R<2>;
	let mut v280: R<4>;
	let mut v298: R<2>;
	let mut v299: u32;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v300: bool;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v445: u32;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: bool;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v340: R<2>;
	let mut v344: R<2>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v353: R<2>;
	let mut v354: R<4>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v464: R<4>;
	let mut v465: R<2>;
	let mut v313: R<4>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v369: R<2>;
	let mut v370: u32;
	let mut v363: R<2>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v319: u32;
	let mut v322: R<4>;
	let mut v371: bool;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v474: u32;
	let mut v475: u64;
	let mut v476: u64;
	let mut v478: R<2>;
	let mut v481: R<2>;
	let mut v483: R<4>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v489: R<2>;
	let mut v495: R<2>;
	let mut v501: R<2>;
	let mut v507: R<2>;
	let mut v513: R<2>;
	let mut v515: R<4>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: bool;
	let mut v521: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v331: R<4>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v406: R<2>;
	let mut v407: u32;
	let mut v525: R<2>;
	let mut v528: R<2>;
	let mut v531: R<2>;
	let mut v533: R<4>;
	let mut v534: R<2>;
	let mut v537: R<2>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v393: R<4>;
	let mut v395: R<2>;
	let mut v396: bool;
	let mut v373: R<2>;
	let mut v376: R<4>;
	let mut v385: R<2>;
	let mut v408: bool;
	let mut v404: R<2>;
	let mut v542: R<2>;
	let mut v544: R<4>;
	let mut v549: R<2>;
	let mut v555: R<2>;
	let mut v572: R<2>;
	let mut v576: R<2>;
	let mut v577: R<4>;
	let mut v580: R<2>;
	let mut v581: u32;
	let mut v399: u32;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v560: u32;
	let mut v561: u64;
	let mut v562: R<4>;
	let mut v564: R<2>;
	let mut v582: bool;
	let mut v428: R<4>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v410: R<2>;
	let mut v413: R<4>;
	let mut v570: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: bool;
	let mut v434: u32;
	let mut v594: R<4>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: bool;
	let mut v600: u32;
	let mut v606: R<2>;
	let mut v609: R<2>;
	let mut v616: R<4>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v627: u32;
	let mut v628: u64;
	let mut v629: R<4>;
	let mut v630: u64;
	let mut v635: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: bool;
	let mut v653: u32;
	let mut v654: u64;
	let mut v655: u32;
	let mut v656: u64;
	let mut v658: u32;
	v14 = k;
	v57 = 0u32;
	v74 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3 as u64)) as *const u32).read_unaligned();
	v78 = (fp as u64).wrapping_add(7936);
	v79 = (fp as u64).wrapping_add(50176);
	ifda0216f638d56dc(cx, fp.wrapping_add(33280), v14, v78.wrapping_sub(v79));
	v82 = fla((fp as u64).wrapping_add(7936), 176);
	v83 = (l64(v82)[first(&v14) & 7] as u64);
	core::ptr::copy((v83 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	v85 = ic2c17aa8155b9af3(cx, fp.wrapping_add(33280), v14, a27);
	if ((v85 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v89 = ib9bd12cf59c960a7(cx, fp.wrapping_add(33280), v14, v85);
			v93 = a1.wrapping_add((((v85.wrapping_mul(v74) as u64)).wrapping_mul(4u64)));
			v96 = a2.wrapping_add(((v85.wrapping_mul(v76) as u64)));
			v102 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v103 = a4.wrapping_add(v102);
			v104 = a5.wrapping_add(v102);
			v106 = (((v104.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v107 = (v106 != 0u32);
			if v107 {
				v114 = v107;
				break 'b5;
			} else {
				v111 = (((v104.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v112 = (v111 != 0u32);
				v114 = v112;
				break 'b5;
			}
		}
		if v114 {
			return ;
		} else {
			v119 = add_r(splat(a27.wrapping_sub(v89).wrapping_mul(8u32) as u32), a28);
			v124 = (((v103.wrapping_add((((0u32.wrapping_add(v77) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v126 = cge_r(v119, splat(v124 as u32));
			v127 = and_r(v14, v126);
			v128 = bic_r(v14, v127);
			v129 = any(&v128);
			if v129 {
				v132 = (((v93.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v133 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v128, v78, v132);
				v135 = (((v93.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v136 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v128, v78, v135);
				v138 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v139 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v128, v78, v138);
				v141 = (((v93.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v142 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v128, v78, v141);
				v144 = (((v93.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v145 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v128, v78, v144);
				v147 = (((v93.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v148 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v128, v78, v147);
				v149 = v145.wrapping_add(324u64);
				v150 = (((v149 as u64)) as *const u32).read_unaligned();
				v154 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v150 as u32), v119), splat(3u32 as u32))));
				v157 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v128, v154), 1);
				v160 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v157.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(6u32 as u32));
				v161 = and_r(v128, v160);
				v162 = orr_r(v127, v161);
				v163 = bic_r(v128, v162);
				v164 = any(&v163);
				if v164 {
					v167 = (((v96 as u64)) as *const u32).read_unaligned();
					v169 = (((v96.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v170 = ic7d7ed50b1f76e78(cx, fp.wrapping_add(33280), v163, v133, v142, v145, v119, v167);
					v171 = icb2deb2c43198994(cx, fp.wrapping_add(33280), v163, v133, v142, v145, v119, v167, v169);
					v172 = cne_r(v171, splat(4294967295u32 as u32));
					v174 = and_r(v172, cne_r(v171, splat(4294967294u32 as u32)));
					v176 = and_r(v174, cne_r(v171, splat(4294967293u32 as u32)));
					v180 = ceq_r(and_r(v176, cne_r(v171, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
					v181 = and_r(v163, v180);
					v182 = orr_r(v162, v181);
					v183 = bic_r(v163, v182);
					v184 = any(&v183);
					if v184 {
						'b18: {
							v187 = (((v149 as u64)) as *const u32).read_unaligned();
							v191 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v187 as u32), v119), splat(0u32 as u32))));
							v194 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v183, v191), 1);
							v195 = ie50afa1099bab5a1(cx, fp.wrapping_add(33280), v183, v133, v194, v167);
							v196 = and_r(v157, splat(268435455u32 as u32));
							v197 = add_r(v195, splat(8u32 as u32));
							v200 = ldg_u32_o((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v183, v197), 1);
							v201 = v93.wrapping_add(56u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v183, v78, v202);
							v204 = v93.wrapping_add(60u64);
							v205 = (((v204 as u64)) as *const u32).read_unaligned();
							v206 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v183, v78, v205);
							v208 = (((v93.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v209 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v183, v78, v208);
							v210 = (fp as u64).wrapping_add(23552);
							v211 = (fp as u64).wrapping_add(36864);
							id5cf771a2a6cc491(cx, fp.wrapping_add(33280), v183, v93, v203, v206, 5u32, v169, 2u32, v209, v210.wrapping_sub(v211));
							v214 = fla((fp as u64).wrapping_add(23552), 56);
							v215 = (l64(v214)[first(&v183) & 7] as u64);
							core::ptr::copy((v215 as u64) as *const u8, (v210 as u64) as *mut u8, 56);
							v218 = (((v210.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v220 = add_r(splat(v169.wrapping_mul(8u32) as u32), v171);
							v222 = (((v142.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v225 = add_r(add_r(splat(v222 as u32), mul_r(splat(128u32 as u32), v220)), splat(8u32 as u32));
							v228 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v183, v225), 1);
							v229 = cne_r(v228, splat(0u32 as u32));
							v230 = id2c270e16102143f(cx, fp.wrapping_add(33280), v183, splat64(v133 as u64), v142, v145, v119, v167);
							v232 = cne_r(v230, splat(4294967295u32 as u32));
							v233 = and_r(v183, v232);
							v234 = any(&v233);
							if v234 {
								v237 = i216f20682f3e6f04(cx, fp.wrapping_add(33280), v233, v78, v133, v136, v139, v142, v210, v145, v148, v119, v167, v169);
								v239 = ceq_r(v237, splat(4294967295u32 as u32));
								v240 = and_r(v233, v239);
								v241 = orr_r(v182, v240);
								v242 = bic_r(v233, v241);
								v243 = any(&v242);
								if v243 {
									'b24: {
										v250 = mul_r(splat(4u32 as u32), v237);
										v253 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v250, splat(2u32 as u32))));
										v256 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v242, v253), 1);
										v257 = cat_w(v256, R([vdupq_n_u32(0); 2]));
										v260 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v250, splat(1u32 as u32))));
										v263 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v242, v260), 1);
										v266 = add64(v257, sx64(v263));
										v267 = cne_r(v196, splat(268435455u32 as u32));
										v270 = and_r(v267, cne_r(v196, splat(268435454u32 as u32)));
										v271 = and_r(v242, v270);
										v272 = any(&v271);
										if v272 {
											v275 = add_r(splat(5u32 as u32), v171);
											v279 = ldg_u32_o((0u64.wrapping_add((v93 as u64))) as *const u8, ix_on(v271, v275), 4);
											v280 = i84933b8803f657d7(cx, fp.wrapping_add(33280), v271, v78, v279);
											(v298, v299) = (v271, 0u32);
											'l23: loop {
												'b35: {
													v300 = any(&v298);
													if v300 {
														v308 = clt_r(splat(v299 as u32), v200);
														v309 = and_r(v298, v308);
														v310 = any(&v309);
														if v310 {
															v313 = i6f7d266e9032f79c(cx, fp.wrapping_add(33280), v309, v78, v133, v136, v139, v142, v210, v145, v119, v195, v299);
															i113db805c5cf9535(cx, fp.wrapping_add(33280), v309, v280, v196, splat(v299 as u32), v313);
															v315 = bic_r(v309, v241);
															v316 = any(&v315);
															if v316 {
																v319 = v299.wrapping_add(1u32);
																(v298, v299) = (v315, v319);
																continue 'l23;
															} else {
																break 'b35;
															}
														} else {
															break 'b35;
														}
													} else {
														break 'b35;
													}
												}
												'b47: {
													v302 = bic_r(v271, v241);
													v303 = v229;
													v304 = and_r(v302, v303);
													v305 = any(&v304);
													if v305 {
														v322 = i1c66cf31630fef89(cx, fp.wrapping_add(33280), v304, v78, v133, v142, v210, v145, v119);
														i113db805c5cf9535(cx, fp.wrapping_add(33280), v304, v280, v196, v200, v322);
														break 'b47;
													} else {
														break 'b47;
													}
												}
												v327 = eq64(v257, splat64((0i64 as i64) as u64));
												v328 = bic_r(v302, v327);
												v329 = bsl_r(v328, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v331 = lda_u64_o(add64(v280, splat64(600u64 as u64)), v302);
												sta_u32_o(add64(v280, add64(v331, cat_w(mul_r(splat(4u32 as u32), v196), R([vdupq_n_u32(0); 2])))), v302, v329);
												icbfc02aa0522c1b3(cx, fp.wrapping_add(34816), v302, v280, v196, v329);
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
									v285 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v250, splat(3u32 as u32))));
									v288 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v242, v285), 1);
									v289 = eq64(v257, v266);
									v292 = orr_r(v289, ceq_r(v288, splat(268435455u32 as u32)));
									v293 = and_r(v242, v292);
									v294 = orr_r(v241, v293);
									v295 = bic_r(v242, v294);
									v296 = any(&v295);
									if v296 {
										'b44: {
											v340 = id2c270e16102143f(cx, fp.wrapping_add(35328), v295, splat64(v133 as u64), v142, v145, v119, v167);
											v344 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v340), splat(4u32 as u32))));
											v347 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v295, v344), 1);
											v349 = add_r(splat(5u32 as u32), and_r(v347, splat(7)));
											v353 = ldg_u32_o((0u64.wrapping_add((v93 as u64))) as *const u8, ix_on(v295, v349), 4);
											v354 = i84933b8803f657d7(cx, fp.wrapping_add(33280), v295, v78, v353);
											v356 = lt64s(splat64((0i64 as i64) as u64), v257);
											v357 = and_r(v295, v356);
											v358 = any(&v357);
											if v358 {
												(v369, v370) = (v357, 0u32);
												'l43: loop {
													'b57: {
														v371 = any(&v369);
														if v371 {
															v388 = clt_r(splat(v370 as u32), v200);
															v389 = and_r(v369, v388);
															v390 = any(&v389);
															if v390 {
																v393 = i6f7d266e9032f79c(cx, fp.wrapping_add(33280), v389, v78, v133, v136, v139, v142, v210, v145, v119, v195, v370);
																i113db805c5cf9535(cx, fp.wrapping_add(33280), v389, v354, v288, splat(v370 as u32), v393);
																v395 = bic_r(v389, v294);
																v396 = any(&v395);
																if v396 {
																	v399 = v370.wrapping_add(1u32);
																	(v369, v370) = (v395, v399);
																	continue 'l43;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														} else {
															break 'b57;
														}
													}
													v373 = bic_r(v357, v294);
													i113db805c5cf9535(cx, fp.wrapping_add(33280), v373, v354, v288, v200, v257);
													v376 = lda_u64(add64(v354, splat64(600u64 as u64)), v373);
													sta_u32_o(add64(v354, add64(v376, cat_w(mul_r(splat(4u32 as u32), v288), R([vdupq_n_u32(0); 2])))), v373, splat((-1i64 as i32) as u32));
													icbfc02aa0522c1b3(cx, fp.wrapping_add(34816), v373, v354, v288, splat((-1i64 as i32) as u32));
													v385 = bsl_r(v373, add_r(v288, splat(1u32 as u32)), v288);
													v363 = v385;
													break 'b44;
												}
											} else {
												v363 = v288;
												break 'b44;
											}
										}
										'b59: {
											v365 = lt64s(splat64((0i64 as i64) as u64), v266);
											v366 = and_r(v295, v365);
											v367 = any(&v366);
											if v367 {
												(v406, v407) = (v366, 0u32);
												'l58: loop {
													'b72: {
														v408 = any(&v406);
														if v408 {
															v423 = clt_r(splat(v407 as u32), v200);
															v424 = and_r(v406, v423);
															v425 = any(&v424);
															if v425 {
																v428 = i6f7d266e9032f79c(cx, fp.wrapping_add(33280), v424, v78, v133, v136, v139, v142, v210, v145, v119, v195, v407);
																i113db805c5cf9535(cx, fp.wrapping_add(33280), v424, v354, v363, splat(v407 as u32), v428);
																v430 = bic_r(v424, v294);
																v431 = any(&v430);
																if v431 {
																	v434 = v407.wrapping_add(1u32);
																	(v406, v407) = (v430, v434);
																	continue 'l58;
																} else {
																	break 'b72;
																}
															} else {
																break 'b72;
															}
														} else {
															break 'b72;
														}
													}
													v410 = bic_r(v366, v294);
													i113db805c5cf9535(cx, fp.wrapping_add(33280), v410, v354, v363, v200, v266);
													v413 = lda_u64(add64(v354, splat64(600u64 as u64)), v410);
													sta_u32_o(add64(v354, add64(v413, cat_w(mul_r(splat(4u32 as u32), v363), R([vdupq_n_u32(0); 2])))), v410, splat((1i64 as i32) as u32));
													icbfc02aa0522c1b3(cx, fp.wrapping_add(34816), v410, v354, v363, splat((1i64 as i32) as u32));
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
										v404 = orr_r(v294, v295);
										v246 = v404;
										break 'b18;
									} else {
										v246 = v294;
										break 'b18;
									}
								} else {
									v246 = v241;
									break 'b18;
								}
							} else {
								v246 = v182;
								break 'b18;
							}
						}
						v247 = bic_r(v183, v246);
						v248 = any(&v247);
						if v248 {
							v438 = ceq_r(v196, splat(268435455u32 as u32));
							v439 = and_r(v247, v438);
							v440 = orr_r(v246, v439);
							v441 = bic_r(v247, v440);
							v442 = any(&v441);
							if v442 {
								'b38: {
									v445 = (((v149 as u64)) as *const u32).read_unaligned();
									v449 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v445 as u32), v119), splat(2u32 as u32))));
									v452 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v441, v449), 1);
									v454 = v452;
									v455 = ic4242ac48d57752e(cx, fp.wrapping_add(33280), v441, v133, v142, v145, v119, v167, v169);
									v456 = i7a6739cd02a177fc(cx, fp.wrapping_add(33280), v441, v78, v133, v136, v139, v142, v210, v145, v148, v119, v195, v455, v167, v169);
									v458 = and_r(v229, splat(if ((v218 != 0u32)) { u32::MAX } else { 0 }));
									v459 = v458;
									v460 = and_r(v441, v459);
									v461 = any(&v460);
									if v461 {
										v464 = fla((fp as u64).wrapping_add(28160), 128);
										v465 = ib9b2c05f24875cd4(cx, fp.wrapping_add(33280), v460, splat64(v78 as u64), splat64(v133 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v210 as u64), splat64(v145 as u64), v119, v195, v464);
										break 'b38;
									} else {
										break 'b38;
									}
								}
								'b54: {
									v468 = v454;
									v470 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v468.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v471 = and_r(v441, v470);
									v472 = any(&v471);
									if v472 {
										'b60: {
											v474 = (((v201 as u64)) as *const u32).read_unaligned();
											v475 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v471, v78, v474);
											v476 = (fp as u64).wrapping_add(33280);
											core::ptr::copy((v78 as u64) as *const u8, (v476 as u64) as *mut u8, 176);
											v478 = mul_r(splat(8u32 as u32), v170);
											v481 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v478, splat(2u32 as u32))));
											v483 = add64(splat64(v142 as u64), cat_w(v481, R([vdupq_n_u32(0); 2])));
											v484 = ld_u32((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v471, v481), 1);
											v485 = icdf422d19e6b4277(cx, fp.wrapping_add(40960), v471, v476, v148, v456, v200, v484);
											v486 = mul_r(splat(8u32 as u32), v196);
											v489 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v486, splat(0u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v475 as u64))) as *mut u8, v489, 1, v471, v170);
											v495 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v486, splat(1u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v475 as u64))) as *mut u8, v495, 1, v471, v485);
											v501 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v486, splat(2u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v475 as u64))) as *mut u8, v501, 1, v471, splat(0u32 as u32));
											v507 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v486, splat(3u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v475 as u64))) as *mut u8, v507, 1, v471, splat(268435455u32 as u32));
											v513 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v486, splat(4u32 as u32))));
											v515 = add64(splat64(v475 as u64), cat_w(v513, R([vdupq_n_u32(0); 2])));
											v516 = and_r(v471, v459);
											v517 = bic_r(v471, v459);
											v518 = any(&v516);
											if v518 {
												v525 = ld_u32((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v516, v481), 1);
												v528 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v478, splat(1u32 as u32))));
												v531 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v516, v528), 1);
												v533 = i0aabe32a6f3f66e6(cx, fp.wrapping_add(33280), v516, v78, v525, v485, sub_r(v531, splat(1u32 as u32)));
												v534 = lo::<2, 4>(v533);
												v537 = v534;
												break 'b60;
											} else {
												v537 = splat(v57 as u32);
												break 'b60;
											}
										}
										'b73: {
											stg_u32_o((0u64.wrapping_add((v475 as u64))) as *mut u8, v513, 1, v471, bsl_r(v517, splat(0u32 as u32), v537));
											v542 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v486, splat(5u32 as u32))));
											v544 = add64(splat64(v475 as u64), cat_w(v542, R([vdupq_n_u32(0); 2])));
											stg_u32_o((0u64.wrapping_add((v475 as u64))) as *mut u8, v542, 1, v471, bsl_r(v517, splat(0u32 as u32), splat(1u32 as u32)));
											v549 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v486, splat(6u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v475 as u64))) as *mut u8, v549, 1, v471, splat(0u32 as u32));
											v555 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v486, splat(7u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v475 as u64))) as *mut u8, v555, 1, v471, splat(0u32 as u32));
											if v518 {
												v560 = (((v204 as u64)) as *const u32).read_unaligned();
												v561 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v516, v78, v560);
												v562 = fla((fp as u64).wrapping_add(28160), 128);
												v564 = orr_r(splat(2147483648u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v171.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
												ie17569fe570f34b6(cx, fp.wrapping_add(33280), v516, splat64(v78 as u64), splat64(v142 as u64), splat64(v210 as u64), splat64(v561 as u64), v171, v562, v200, splat(if false { u32::MAX } else { 0 }), orr_r(v564, add_r(v196, splat(1u32 as u32))));
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v570 = orr_r(v440, v471);
										v521 = v570;
										break 'b54;
									} else {
										v521 = v440;
										break 'b54;
									}
								}
								v522 = bic_r(v441, v521);
								v523 = any(&v522);
								if v523 {
									v572 = add_r(splat(5u32 as u32), v171);
									v576 = ldg_u32_o((0u64.wrapping_add((v93 as u64))) as *const u8, ix_on(v522, v572), 4);
									v577 = i84933b8803f657d7(cx, fp.wrapping_add(33280), v522, v78, v576);
									(v580, v581) = (v522, 0u32);
									'l69: loop {
										'b80: {
											v582 = any(&v580);
											if v582 {
												v589 = clt_r(splat(v581 as u32), v200);
												v590 = and_r(v580, v589);
												v591 = any(&v590);
												if v591 {
													v594 = i6f7d266e9032f79c(cx, fp.wrapping_add(33280), v590, v78, v133, v136, v139, v142, v210, v145, v119, v195, v581);
													i113db805c5cf9535(cx, fp.wrapping_add(33280), v590, v577, v196, splat(v581 as u32), v594);
													v596 = bic_r(v590, v521);
													v597 = any(&v596);
													if v597 {
														v600 = v581.wrapping_add(1u32);
														(v580, v581) = (v596, v600);
														continue 'l69;
													} else {
														break 'b80;
													}
												} else {
													break 'b80;
												}
											} else {
												break 'b80;
											}
										}
										'b85: {
											v584 = v229;
											v585 = and_r(v522, v584);
											v586 = any(&v585);
											if v586 {
												v606 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v456), splat(2u32 as u32))));
												v609 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v585, v606), 1);
												i113db805c5cf9535(cx, fp.wrapping_add(33280), v585, v577, v196, v200, cat_w(sub_r(splat(4294967295u32 as u32), v609), R([vdupq_n_u32(0); 2])));
												break 'b85;
											} else {
												break 'b85;
											}
										}
										'b88: {
											v616 = lda_u64_o(add64(v577, splat64(600u64 as u64)), v522);
											sta_u32_o(add64(v577, add64(v616, cat_w(mul_r(splat(4u32 as u32), v196), R([vdupq_n_u32(0); 2])))), v522, v468);
											icbfc02aa0522c1b3(cx, fp.wrapping_add(34816), v522, v577, v196, v468);
											v624 = and_r(v522, v459);
											v625 = any(&v624);
											if v625 {
												v627 = (((v204 as u64)) as *const u32).read_unaligned();
												v628 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v624, v78, v627);
												v629 = fla((fp as u64).wrapping_add(28160), 128);
												v630 = (fp as u64).wrapping_add(33280);
												core::ptr::copy((v78 as u64) as *const u8, (v630 as u64) as *mut u8, 176);
												v635 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v170), splat(2u32 as u32))));
												v638 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v624, v635), 1);
												v639 = icdf422d19e6b4277(cx, fp.wrapping_add(40960), v624, v630, v148, v456, v200, v638);
												v640 = cne_r(v639, splat(4294967295u32 as u32));
												v641 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v171.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												ie17569fe570f34b6(cx, fp.wrapping_add(33280), v624, splat64(v78 as u64), splat64(v142 as u64), splat64(v210 as u64), splat64(v628 as u64), v171, v629, v200, v640, orr_r(v641, add_r(v196, splat(1u32 as u32))));
												break 'b88;
											} else {
												break 'b88;
											}
										}
										v649 = and_r(v458, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v468.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
										v650 = and_r(v522, v649);
										v651 = any(&v650);
										if v651 {
											v653 = (((v204 as u64)) as *const u32).read_unaligned();
											v654 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v650, v78, v653);
											v655 = (((v201 as u64)) as *const u32).read_unaligned();
											v656 = if4efe24dd03617c6(cx, fp.wrapping_add(33280), v650, v78, v655);
											v658 = (((v656.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
											iefd843aadabf15bd(cx, fp.wrapping_add(33280), v650, splat64(v654 as u64), splat(v658 as u32), v171, v577, v196);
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
}

/// `ch_key_step`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i34ed972b56e37f25(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v25: bool;
	let mut v23: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: u32;
	v3 = k;
	v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v16 = i875cd704ee210453(cx, fp.wrapping_add(8704), v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v18, v19, v20) = (v3, 0u32, v16);
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				'b7: {
					v25 = (v19 < a3);
					if v25 {
						v29 = bsl_r(v18, cne_r(v20, splat(4294967295u32 as u32)), splat(if v25 { u32::MAX } else { 0 }));
						v32 = v29;
						break 'b7;
					} else {
						v32 = splat(if v25 { u32::MAX } else { 0 });
						break 'b7;
					}
				}
				v33 = v32;
				v34 = and_r(v18, v33);
				v35 = any(&v34);
				if v35 {
					v37 = i0aabe32a6f3f66e6(cx, fp.wrapping_add(16384), v34, a0, splat(v15 as u32), v20, splat(2u32 as u32));
					v38 = i0aabe32a6f3f66e6(cx, fp.wrapping_add(16384), v34, a0, splat(v15 as u32), v20, splat(3u32 as u32));
					v39 = ie2fb6b4538cf18ab(cx, fp.wrapping_add(8704), v34, a0, a1, a2, false, v37, v38);
					v40 = bsl_r(v34, v39, v20);
					if v35 {
						v43 = v19.wrapping_add(1u32);
						(v18, v19, v20) = (v34, v43, v40);
						continue 'l1;
					} else {
						v23 = v40;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

