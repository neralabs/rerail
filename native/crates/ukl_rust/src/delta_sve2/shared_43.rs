//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `po_bound`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i94403b234a018ad9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v9: R<2>;
	let mut v21: bool;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v78: R<2>;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v82: bool;
	let mut v76: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v90: R<4>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v106: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: i64;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: u32;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v117: u32;
	let mut v144: bool;
	let mut v189: R<2>;
	let mut v190: u32;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v193: bool;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v208: u64;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v219: R<2>;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v184: u32;
	let mut v231: bool;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v258: u32;
	let mut v239: R<4>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v255: u32;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v21 = false;
		v27 = (l64(a0)[first(&v4) & 7] as u64);
		v29 = eq64(a0, splat64(v27 as u64));
		v30 = bic_r(v4, v29);
		v31 = (l64(a1)[first(&v4) & 7] as u64);
		v33 = eq64(a1, splat64(v31 as u64));
		v34 = bic_r(v4, v33);
		v35 = orr_r(v30, v34);
		v36 = any(&v35);
		if v36 {
			'b7: {
				v38 = add64(a1, splat64(48u64 as u64));
				v39 = lda_u32(v38, v4);
				v40 = cne_r(v39, splat(0u32 as u32));
				v41 = v40;
				v42 = and_r(v4, v41);
				v43 = add64(a1, splat64(16u64 as u64));
				v44 = lda_u64(v43, v42);
				v45 = add64(a1, splat64(56u64 as u64));
				v46 = lda_u32(v45, v42);
				v51 = lda_u8_o(add64(v44, cat_w(add_r(add_r(v46, splat(1704u32 as u32)), splat(1536u32 as u32)), R([vdupq_n_u32(0); 2]))), v42);
				v55 = and_r(v40, cne_r(v51, splat(255u32 as u32)));
				v56 = and_r(v4, v55);
				v57 = bic_r(v4, v55);
				v58 = any(&v56);
				if v58 {
					v64 = lda_u32(v45, v56);
					v65 = add_r(v64, splat(1704u32 as u32));
					v66 = lda_u64(v43, v56);
					v70 = lda_u8_o(add64(v66, cat_w(add_r(v65, splat(1536u32 as u32)), R([vdupq_n_u32(0); 2]))), v56);
					v71 = v70;
					(v78, v79, v80, v81) = (v56, 0u32, splat(if v21 { u32::MAX } else { 0 }), v9);
					'l6: loop {
						v82 = any(&v78);
						if v82 {
							v85 = clt_r(splat(v79 as u32), v71);
							v86 = and_r(v78, v85);
							v87 = any(&v86);
							if v87 {
								v90 = lda_u64(v43, v86);
								v95 = lda_u8(add64(v90, cat_w(add_r(add_r(v65, splat(1544u32 as u32)), splat(v79 as u32)), R([vdupq_n_u32(0); 2]))), v86);
								v97 = ceq_r(v95, splat(1u32 as u32));
								v98 = v97;
								v99 = and_r(v86, v98);
								v100 = lda_u64(v43, v99);
								v101 = add_r(v65, splat(1560u32 as u32));
								v106 = lda_u64(add64(v100, cat_w(add_r(v101, splat(8u32.wrapping_mul(v79) as u32)), R([vdupq_n_u32(0); 2]))), v99);
								v109 = and_r(v97, eq64(v106, a2));
								v110 = and_r(v86, v109);
								v111 = bsl_r(v110, splat(if true { u32::MAX } else { 0 }), v80);
								v112 = orr_r(v81, v110);
								v113 = bic_r(v86, v112);
								v114 = any(&v113);
								if v114 {
									v117 = v79.wrapping_add(1u32);
									(v78, v79, v80, v81) = (v113, v117, v111, v112);
									continue 'l6;
								} else {
									(v74, v75) = (v111, v112);
									break 'b7;
								}
							} else {
								(v74, v75) = (v80, v81);
								break 'b7;
							}
						} else {
							(v74, v75) = (v80, v81);
							break 'b7;
						}
					}
				} else {
					(v74, v75) = (splat(if v21 { u32::MAX } else { 0 }), v9);
					break 'b7;
				}
			}
			'b16: {
				v76 = any(&v57);
				if v76 {
					v120 = lda_u32(v38, v57);
					v122 = cne_r(v120, splat(0u32 as u32));
					v123 = and_r(v57, v122);
					v124 = any(&v123);
					if v124 {
						v132 = add64(a1, splat64(24u64 as u64));
						v133 = lda_u64(v132, v123);
						v134 = add64(a1, splat64(32u64 as u64));
						v135 = lda_u64(v134, v123);
						v136 = ((-1i64 as i32) as i64);
						v137 = i4255e0027e80fe25(cx, fp.wrapping_add(13312), v123, a0, v133, v135, splat64(v136 as u64), splat64(v136 as u64));
						(v140, v141, v142, v143) = (v123, 0u32, v74, v75);
						'l19: loop {
							v144 = any(&v140);
							if v144 {
								v147 = clt_r(splat(v141 as u32), v137);
								v148 = and_r(v140, v147);
								v149 = any(&v148);
								if v149 {
									'b34: {
										v152 = lda_u64(v132, v148);
										v153 = lda_u64(v134, v148);
										v155 = ib2f098119afef5fc(cx, fp.wrapping_add(13312), v148, a0, v152, v153, splat64(v136 as u64), splat64(v136 as u64), splat64(((v141 as i64)) as u64));
										v156 = cne_r(v155, splat(4294967295u32 as u32));
										v157 = v156;
										v158 = and_r(v148, v157);
										v159 = any(&v158);
										if v159 {
											v162 = lda_u64(v132, v158);
											v163 = cat_w(v155, R([vdupq_n_u32(0); 2]));
											v164 = fla((fp as u64).wrapping_add(12288), 8);
											v165 = i39c9e147f5a02d33(cx, fp.wrapping_add(13312), v158, a0, v162, v163, v164);
											v167 = bsl_r(v158, ceq_r(v165, splat(1u32 as u32)), v156);
											v170 = v167;
											break 'b34;
										} else {
											v170 = v156;
											break 'b34;
										}
									}
									v171 = v170;
									v172 = and_r(v148, v171);
									v173 = fla((fp as u64).wrapping_add(12288), 8);
									v174 = ld64n((fp as u64).wrapping_add(12288) as u64);
									v177 = and_r(v170, eq64(v174, a2));
									v178 = and_r(v148, v177);
									v179 = bsl_r(v178, splat(if true { u32::MAX } else { 0 }), v142);
									v180 = orr_r(v143, v178);
									v181 = bic_r(v148, v180);
									v182 = any(&v181);
									if v182 {
										v184 = v141.wrapping_add(1u32);
										(v140, v141, v142, v143) = (v181, v184, v179, v180);
										continue 'l19;
									} else {
										(v127, v128) = (v180, v179);
										break 'b16;
									}
								} else {
									(v127, v128) = (v143, v142);
									break 'b16;
								}
							} else {
								(v127, v128) = (v143, v142);
								break 'b16;
							}
						}
					} else {
						(v127, v128) = (v75, v74);
						break 'b16;
					}
				} else {
					(v127, v128) = (v75, v74);
					break 'b16;
				}
			}
			v129 = bic_r(v4, v127);
			v130 = any(&v129);
			if v130 {
				(v189, v190, v191, v192) = (v129, 0u32, v127, v128);
				'l24: loop {
					'b33: {
						v193 = any(&v189);
						if v193 {
							v201 = lda_u32(add64(a1, splat64(52u64 as u64)), v189);
							v203 = clt_r(splat(v190 as u32), v201);
							v204 = and_r(v189, v203);
							v205 = any(&v204);
							if v205 {
								'b40: {
									v208 = (v190 as u64);
									v212 = eq64(and_r(shr64(a3, (v208 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v213 = and_r(v204, v212);
									v214 = bic_r(v204, v213);
									v215 = bic_r(v214, v191);
									v216 = any(&v215);
									if v216 {
										v219 = ia354a190c10af3a3(cx, fp.wrapping_add(13312), v215, a0, a1, splat(v190 as u32));
										(v227, v228, v229, v230) = (v215, 0u32, v192, v191);
										'l39: loop {
											v231 = any(&v227);
											if v231 {
												v234 = clt_r(splat(v228 as u32), v219);
												v235 = and_r(v227, v234);
												v236 = any(&v235);
												if v236 {
													v239 = fla((fp as u64).wrapping_add(12288), 8);
													v240 = i9fed42a69947a66d(cx, fp.wrapping_add(13312), v235, a0, a1, splat(v190 as u32), v228, v239);
													v241 = ceq_r(v240, splat(1u32 as u32));
													v242 = v241;
													v243 = and_r(v235, v242);
													v244 = ld64n((fp as u64).wrapping_add(12288) as u64);
													v247 = and_r(v241, eq64(v244, a2));
													v248 = and_r(v235, v247);
													v249 = bsl_r(v248, splat(if true { u32::MAX } else { 0 }), v229);
													v250 = orr_r(v230, v248);
													v251 = bic_r(v235, v250);
													v252 = any(&v251);
													if v252 {
														v255 = v228.wrapping_add(1u32);
														(v227, v228, v229, v230) = (v251, v255, v249, v250);
														continue 'l39;
													} else {
														(v222, v223) = (v250, v249);
														break 'b40;
													}
												} else {
													(v222, v223) = (v230, v229);
													break 'b40;
												}
											} else {
												(v222, v223) = (v230, v229);
												break 'b40;
											}
										}
									} else {
										(v222, v223) = (v191, v192);
										break 'b40;
									}
								}
								v224 = bic_r(v204, v222);
								v225 = any(&v224);
								if v225 {
									v258 = v190.wrapping_add(1u32);
									(v189, v190, v191, v192) = (v224, v258, v222, v223);
									continue 'l24;
								} else {
									(v195, v196) = (v222, v223);
									break 'b33;
								}
							} else {
								(v195, v196) = (v191, v192);
								break 'b33;
							}
						} else {
							(v195, v196) = (v191, v192);
							break 'b33;
						}
					}
					v197 = bic_r(v129, v195);
					v198 = bsl_r(v197, splat(if false { u32::MAX } else { 0 }), v196);
					v62 = v198;
					break 'b5;
				}
			} else {
				v62 = v128;
				break 'b5;
			}
		} else {
			v60 = ie366ab411e68c5ea(cx, fp.wrapping_add(0), v4, v27, v31, a2, a3);
			v62 = v60;
			break 'b5;
		}
	}
	return v62;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i947e78e4c0e957b6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v49: R<2>;
	let mut v61: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	'b4: {
		v2 = k;
		v14 = 0u32;
		v17 = i491e8428a7f92113(cx, fp.wrapping_add(3584), v2, a0, a1, a2, a3);
		v19 = lo::<2, 4>(shr64(v17, (32u64 as u32) % 64));
		v20 = lo::<2, 4>(v17);
		v25 = lda_u32_o(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
		v28 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v25)), v20);
		v29 = icb81523e1dbb6364(cx, fp.wrapping_add(5632), v2, a0, v19, v28, 1u32);
		v30 = lo::<2, 4>(v29);
		v31 = cge_r(v30, splat(240u32 as u32));
		v34 = and_r(v31, cne_r(v30, splat(255u32 as u32)));
		v35 = bic_r(v2, v34);
		v37 = bsl_r(v35, splat(0u32 as u32), sub_r(v30, splat(239u32 as u32)));
		v38 = sub_r(a3, v37);
		v40 = icb81523e1dbb6364(cx, fp.wrapping_add(5632), v2, a0, v19, sub_r(v28, v37), 1u32);
		v41 = lo::<2, 4>(v40);
		v43 = ceq_r(v41, splat(255u32 as u32));
		v44 = and_r(v2, v43);
		v45 = any(&v44);
		if v45 {
			(v58, v59, v60) = (v44, v44, splat(v14 as u32));
			'l3: loop {
				v61 = any(&v58);
				if v61 {
					v63 = iota(cx.lid0 % 32);
					v64 = (words2(v63)[first(&v58) & 7] as u32);
					v66 = ceq_r(v63, splat(v64 as u32));
					v67 = and_r(v58, v66);
					v68 = (l64(a0)[first(&v67) & 7] as u64);
					v69 = (l64(a1)[first(&v67) & 7] as u64);
					v70 = (l64(a2)[first(&v67) & 7] as u64);
					v71 = (words2(v38)[first(&v67) & 7] as u32);
					v72 = iba2b1c8c39c051e5(cx, fp.wrapping_add(3584), v67, v68, v69, v70, 4u32, v71);
					v73 = bsl_r(v67, splat(v72 as u32), v60);
					v74 = bic_r(v58, v67);
					(v58, v59, v60) = (v74, v67, v73);
					continue 'l3;
				} else {
					v76 = bsl_r(v44, v60, v41);
					v49 = v76;
					break 'b4;
				}
			}
		} else {
			v49 = v41;
			break 'b4;
		}
	}
	v50 = ceq_r(v49, splat(0u32 as u32));
	v53 = orr_r(v50, cgt_r(v49, v38));
	v54 = bic_r(v2, v53);
	return bsl_r(v54, sub_r(v38, v49), splat(4294967295u32 as u32));
}

/// `wave_join_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i94863b03a8d88ece(cx: Cx) {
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
	i2cb74cc5cfdff447(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i94901dd9582692c1(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v41: R<2>;
	let mut v93: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v104: u64;
	let mut v105: u32;
	let mut v109: u32;
	let mut v113: u64;
	let mut v116: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: bool;
	let mut v134: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v139: R<2>;
	let mut v144: u32;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v151: u64;
	let mut v152: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v231: u32;
	let mut v232: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v263: u32;
	let mut v264: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v275: u32;
	let mut v276: u64;
	let mut v279: u32;
	let mut v280: u64;
	let mut v283: u32;
	let mut v284: u64;
	let mut v287: u32;
	let mut v288: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v292: u64;
	let mut v296: u32;
	let mut v301: u64;
	let mut v302: u32;
	let mut v303: u64;
	let mut v306: u32;
	let mut v307: u64;
	let mut v310: u32;
	let mut v311: u64;
	let mut v314: u32;
	let mut v315: u64;
	let mut v318: u32;
	let mut v319: u64;
	let mut v322: u32;
	let mut v323: u64;
	let mut v326: u32;
	let mut v327: u64;
	let mut v330: u32;
	let mut v331: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v338: u32;
	let mut v339: u64;
	let mut v342: u32;
	let mut v343: u64;
	let mut v346: u32;
	let mut v347: u64;
	let mut v350: u32;
	let mut v351: u64;
	let mut v354: u32;
	let mut v355: u64;
	let mut v358: u32;
	let mut v359: u64;
	let mut v362: u32;
	let mut v363: u64;
	let mut v366: u32;
	let mut v367: u64;
	let mut v370: u32;
	let mut v371: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v378: u32;
	let mut v379: u64;
	let mut v382: u32;
	let mut v383: u64;
	let mut v386: u32;
	let mut v387: u64;
	let mut v390: u32;
	let mut v391: u64;
	let mut v394: u32;
	let mut v395: u64;
	let mut v398: u32;
	let mut v399: u64;
	let mut v402: u32;
	let mut v403: u64;
	let mut v406: u32;
	let mut v407: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v414: u32;
	let mut v415: u64;
	let mut v418: u32;
	let mut v419: u64;
	let mut v422: u32;
	let mut v423: u64;
	let mut v426: u32;
	let mut v427: u64;
	let mut v430: u32;
	let mut v431: u64;
	let mut v432: u32;
	let mut v433: u64;
	let mut v435: u64;
	let mut v439: u32;
	let mut v444: u64;
	let mut v445: u32;
	let mut v446: u64;
	let mut v449: u32;
	let mut v450: u64;
	let mut v453: u32;
	let mut v454: u64;
	let mut v457: u32;
	let mut v458: u64;
	let mut v461: u32;
	let mut v462: u64;
	let mut v465: u32;
	let mut v466: u64;
	let mut v469: u32;
	let mut v470: u64;
	let mut v473: u32;
	let mut v474: u64;
	let mut v477: u32;
	let mut v478: u64;
	let mut v481: u32;
	let mut v482: u64;
	let mut v485: u32;
	let mut v486: u64;
	let mut v489: u32;
	let mut v490: u64;
	let mut v493: u32;
	let mut v494: u64;
	let mut v497: u32;
	let mut v498: u64;
	let mut v501: u32;
	let mut v502: u64;
	let mut v505: u32;
	let mut v506: u64;
	let mut v509: u32;
	let mut v510: u64;
	let mut v513: u32;
	let mut v514: u64;
	let mut v517: u32;
	let mut v518: u64;
	let mut v521: u32;
	let mut v522: u64;
	let mut v525: u32;
	let mut v526: u64;
	let mut v529: u32;
	let mut v530: u64;
	let mut v533: u32;
	let mut v534: u64;
	let mut v537: u32;
	let mut v538: u64;
	let mut v541: u32;
	let mut v542: u64;
	let mut v545: u32;
	let mut v546: u64;
	let mut v549: u32;
	let mut v550: u64;
	let mut v553: u32;
	let mut v554: u64;
	let mut v557: u32;
	let mut v558: u64;
	let mut v561: u32;
	let mut v562: u64;
	let mut v565: u32;
	let mut v566: u64;
	let mut v569: u32;
	let mut v570: u64;
	let mut v573: u32;
	let mut v574: u64;
	let mut v575: u32;
	let mut v576: u64;
	let mut v578: u64;
	let mut v582: u32;
	let mut v587: u64;
	let mut v588: u32;
	let mut v589: u64;
	let mut v592: u32;
	let mut v593: u64;
	let mut v596: u32;
	let mut v597: u64;
	let mut v600: u32;
	let mut v601: u64;
	let mut v604: u32;
	let mut v605: u64;
	let mut v608: u32;
	let mut v609: u64;
	let mut v612: u32;
	let mut v613: u64;
	let mut v616: u32;
	let mut v617: u64;
	let mut v620: u32;
	let mut v621: u64;
	let mut v624: u32;
	let mut v625: u64;
	let mut v628: u32;
	let mut v629: u64;
	let mut v632: u32;
	let mut v633: u64;
	let mut v636: u32;
	let mut v637: u64;
	let mut v640: u32;
	let mut v641: u64;
	let mut v644: u32;
	let mut v645: u64;
	let mut v648: u32;
	let mut v649: u64;
	let mut v652: u32;
	let mut v653: u64;
	let mut v656: u32;
	let mut v657: u64;
	let mut v660: u32;
	let mut v661: u64;
	let mut v664: u32;
	let mut v665: u64;
	let mut v668: u32;
	let mut v669: u64;
	let mut v672: u32;
	let mut v673: u64;
	let mut v676: u32;
	let mut v677: u64;
	let mut v680: u32;
	let mut v681: u64;
	let mut v684: u32;
	let mut v685: u64;
	let mut v688: u32;
	let mut v689: u64;
	let mut v692: u32;
	let mut v693: u64;
	let mut v696: u32;
	let mut v697: u64;
	let mut v700: u32;
	let mut v701: u64;
	let mut v704: u32;
	let mut v705: u64;
	let mut v708: u32;
	let mut v709: u64;
	let mut v712: u32;
	let mut v713: u64;
	let mut v716: u32;
	let mut v717: u64;
	let mut v718: u32;
	let mut v719: u64;
	let mut v721: u64;
	let mut v725: u32;
	let mut v730: u64;
	let mut v731: u32;
	let mut v732: u64;
	let mut v735: u32;
	let mut v736: u64;
	let mut v739: u32;
	let mut v740: u64;
	let mut v743: u32;
	let mut v744: u64;
	let mut v747: u32;
	let mut v748: u64;
	let mut v751: u32;
	let mut v752: u64;
	let mut v755: u32;
	let mut v756: u64;
	let mut v759: u32;
	let mut v760: u64;
	let mut v763: u32;
	let mut v764: u64;
	let mut v767: u32;
	let mut v768: u64;
	let mut v771: u32;
	let mut v772: u64;
	let mut v775: u32;
	let mut v776: u64;
	let mut v779: u32;
	let mut v780: u64;
	let mut v783: u32;
	let mut v784: u64;
	let mut v787: u32;
	let mut v788: u64;
	let mut v791: u32;
	let mut v792: u64;
	let mut v795: u32;
	let mut v796: u64;
	let mut v799: u32;
	let mut v800: u64;
	let mut v803: u32;
	let mut v804: u64;
	let mut v807: u32;
	let mut v808: u64;
	let mut v811: u32;
	let mut v812: u64;
	let mut v815: u32;
	let mut v816: u64;
	let mut v819: u32;
	let mut v820: u64;
	let mut v823: u32;
	let mut v824: u64;
	let mut v827: u32;
	let mut v828: u64;
	let mut v831: u32;
	let mut v832: u64;
	let mut v835: u32;
	let mut v836: u64;
	let mut v839: u32;
	let mut v840: u64;
	let mut v843: u32;
	let mut v844: u64;
	let mut v847: u32;
	let mut v848: u64;
	let mut v851: u32;
	let mut v852: u64;
	let mut v855: u32;
	let mut v856: u64;
	let mut v859: u32;
	let mut v860: u64;
	let mut v861: u32;
	let mut v862: u64;
	let mut v864: u64;
	let mut v868: u32;
	let mut v873: u64;
	let mut v874: u32;
	let mut v875: u64;
	let mut v878: u32;
	let mut v879: u64;
	let mut v882: u32;
	let mut v883: u64;
	let mut v886: u32;
	let mut v887: u64;
	let mut v890: u32;
	let mut v891: u64;
	let mut v894: u32;
	let mut v895: u64;
	let mut v898: u32;
	let mut v899: u64;
	let mut v902: u32;
	let mut v903: u64;
	let mut v906: u32;
	let mut v907: u64;
	let mut v910: u32;
	let mut v911: u64;
	let mut v914: u32;
	let mut v915: u64;
	let mut v918: u32;
	let mut v919: u64;
	let mut v922: u32;
	let mut v923: u64;
	let mut v926: u32;
	let mut v927: u64;
	let mut v930: u32;
	let mut v931: u64;
	let mut v934: u32;
	let mut v935: u64;
	let mut v938: u32;
	let mut v939: u64;
	let mut v942: u32;
	let mut v943: u64;
	let mut v946: u32;
	let mut v947: u64;
	let mut v950: u32;
	let mut v951: u64;
	let mut v954: u32;
	let mut v955: u64;
	let mut v958: u32;
	let mut v959: u64;
	let mut v962: u32;
	let mut v963: u64;
	let mut v966: u32;
	let mut v967: u64;
	let mut v970: u32;
	let mut v971: u64;
	let mut v974: u32;
	let mut v975: u64;
	let mut v978: u32;
	let mut v979: u64;
	let mut v982: u32;
	let mut v983: u64;
	let mut v986: u32;
	let mut v987: u64;
	let mut v990: u32;
	let mut v991: u64;
	let mut v994: u32;
	let mut v995: u64;
	let mut v998: u32;
	let mut v999: u64;
	let mut v1002: u32;
	let mut v1003: u64;
	let mut v1004: u32;
	let mut v1005: u64;
	let mut v1007: u64;
	let mut v1011: u32;
	let mut v1016: u64;
	let mut v1017: u32;
	let mut v1018: u64;
	let mut v1021: u32;
	let mut v1022: u64;
	let mut v1025: u32;
	let mut v1026: u64;
	let mut v1029: u32;
	let mut v1030: u64;
	let mut v1033: u32;
	let mut v1034: u64;
	let mut v1037: u32;
	let mut v1038: u64;
	let mut v1041: u32;
	let mut v1042: u64;
	let mut v1045: u32;
	let mut v1046: u64;
	let mut v1049: u32;
	let mut v1050: u64;
	let mut v1053: u32;
	let mut v1054: u64;
	let mut v1057: u32;
	let mut v1058: u64;
	let mut v1061: u32;
	let mut v1062: u64;
	let mut v1065: u32;
	let mut v1066: u64;
	let mut v1069: u32;
	let mut v1070: u64;
	let mut v1073: u32;
	let mut v1074: u64;
	let mut v1077: u32;
	let mut v1078: u64;
	let mut v1081: u32;
	let mut v1082: u64;
	let mut v1085: u32;
	let mut v1086: u64;
	let mut v1089: u32;
	let mut v1090: u64;
	let mut v1093: u32;
	let mut v1094: u64;
	let mut v1097: u32;
	let mut v1098: u64;
	let mut v1101: u32;
	let mut v1102: u64;
	let mut v1105: u32;
	let mut v1106: u64;
	let mut v1109: u32;
	let mut v1110: u64;
	let mut v1113: u32;
	let mut v1114: u64;
	let mut v1117: u32;
	let mut v1118: u64;
	let mut v1121: u32;
	let mut v1122: u64;
	let mut v1125: u32;
	let mut v1126: u64;
	let mut v1129: u32;
	let mut v1130: u64;
	let mut v1133: u32;
	let mut v1134: u64;
	let mut v1137: u32;
	let mut v1138: u64;
	let mut v1141: u32;
	let mut v1142: u64;
	let mut v1145: u32;
	let mut v1146: u64;
	let mut v1147: u32;
	let mut v1148: u64;
	let mut v1150: u64;
	let mut v1154: u32;
	let mut v1159: u64;
	let mut v1160: u32;
	let mut v1161: u64;
	let mut v1164: u32;
	let mut v1165: u64;
	let mut v1168: u32;
	let mut v1169: u64;
	let mut v1172: u32;
	let mut v1173: u64;
	let mut v1176: u32;
	let mut v1177: u64;
	let mut v1180: u32;
	let mut v1181: u64;
	let mut v1184: u32;
	let mut v1185: u64;
	let mut v1188: u32;
	let mut v1189: u64;
	let mut v1192: u32;
	let mut v1193: u64;
	let mut v1196: u32;
	let mut v1197: u64;
	let mut v1200: u32;
	let mut v1201: u64;
	let mut v1204: u32;
	let mut v1205: u64;
	let mut v1208: u32;
	let mut v1209: u64;
	let mut v1212: u32;
	let mut v1213: u64;
	let mut v1216: u32;
	let mut v1217: u64;
	let mut v1220: u32;
	let mut v1221: u64;
	let mut v1224: u32;
	let mut v1225: u64;
	let mut v1228: u32;
	let mut v1229: u64;
	let mut v1232: u32;
	let mut v1233: u64;
	let mut v1236: u32;
	let mut v1237: u64;
	let mut v1240: u32;
	let mut v1241: u64;
	let mut v1244: u32;
	let mut v1245: u64;
	let mut v1248: u32;
	let mut v1249: u64;
	let mut v1252: u32;
	let mut v1253: u64;
	let mut v1256: u32;
	let mut v1257: u64;
	let mut v1260: u32;
	let mut v1261: u64;
	let mut v1264: u32;
	let mut v1265: u64;
	let mut v1268: u32;
	let mut v1269: u64;
	let mut v1272: u32;
	let mut v1273: u64;
	let mut v1276: u32;
	let mut v1277: u64;
	let mut v1280: u32;
	let mut v1281: u64;
	let mut v1284: u32;
	let mut v1285: u64;
	let mut v1288: u32;
	let mut v1289: u64;
	let mut v1290: u32;
	let mut v1291: u64;
	let mut v1293: u64;
	let mut v1297: u32;
	let mut v1302: u64;
	let mut v1303: u32;
	let mut v1304: u64;
	let mut v1307: u32;
	let mut v1308: u64;
	let mut v1311: u32;
	let mut v1312: u64;
	let mut v1315: u32;
	let mut v1316: u64;
	let mut v1319: u32;
	let mut v1320: u64;
	let mut v1323: u32;
	let mut v1324: u64;
	let mut v1327: u32;
	let mut v1328: u64;
	let mut v1331: u32;
	let mut v1332: u64;
	let mut v1335: u32;
	let mut v1336: u64;
	let mut v1339: u32;
	let mut v1340: u64;
	let mut v1343: u32;
	let mut v1344: u64;
	let mut v1347: u32;
	let mut v1348: u64;
	let mut v1351: u32;
	let mut v1352: u64;
	let mut v1355: u32;
	let mut v1356: u64;
	let mut v1359: u32;
	let mut v1360: u64;
	let mut v1363: u32;
	let mut v1364: u64;
	let mut v1367: u32;
	let mut v1368: u64;
	let mut v1371: u32;
	let mut v1372: u64;
	let mut v1375: u32;
	let mut v1376: u64;
	let mut v1379: u32;
	let mut v1380: u64;
	let mut v1383: u32;
	let mut v1384: u64;
	let mut v1387: u32;
	let mut v1388: u64;
	let mut v1391: u32;
	let mut v1392: u64;
	let mut v1395: u32;
	let mut v1396: u64;
	let mut v1399: u32;
	let mut v1400: u64;
	let mut v1403: u32;
	let mut v1404: u64;
	let mut v1407: u32;
	let mut v1408: u64;
	let mut v1411: u32;
	let mut v1412: u64;
	let mut v1415: u32;
	let mut v1416: u64;
	let mut v1419: u32;
	let mut v1420: u64;
	let mut v1423: u32;
	let mut v1424: u64;
	let mut v1427: u32;
	let mut v1428: u64;
	let mut v1431: u32;
	let mut v1432: u64;
	let mut v1433: u32;
	let mut v1434: u64;
	let mut v1436: u64;
	v41 = k;
	v93 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v95 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v96 = (((a3 as u64)) as *const u32).read_unaligned();
	v97 = (fp as u64).wrapping_add(7936);
	v98 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v41);
	v100 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v100 as u64) as *const u8, (v98 as u64) as *mut u8, 176);
	core::ptr::copy((v98 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	v104 = (((v98.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v105 = ia215259217eebe44(cx, fp.wrapping_add(20480), v41, a27);
	if ((v105 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v109 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v41, v105);
			v113 = a1.wrapping_add((((v105.wrapping_mul(v93) as u64)).wrapping_mul(4u64)));
			v116 = a2.wrapping_add(((v105.wrapping_mul(v95) as u64)));
			v122 = ((v105.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v123 = a4.wrapping_add(v122);
			v124 = a5.wrapping_add(v122);
			v126 = (((v124.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v127 = (v126 != 0u32);
			if v127 {
				v134 = v127;
				break 'b5;
			} else {
				v131 = (((v124.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v132 = (v131 != 0u32);
				v134 = v132;
				break 'b5;
			}
		}
		if v134 {
			return ;
		} else {
			v139 = add_r(splat(a27.wrapping_sub(v109).wrapping_mul(8u32) as u32), a28);
			v144 = (((v123.wrapping_add((((0u32.wrapping_add(v96) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v146 = cge_r(v139, splat(v144 as u32));
			v147 = and_r(v41, v146);
			v148 = bic_r(v41, v147);
			v149 = any(&v148);
			if v149 {
				'b12: {
					v151 = v116.wrapping_add(16u64);
					v152 = (((v151 as u64)) as *const u32).read_unaligned();
					if ((((v152.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						v158 = v113.wrapping_add(16u64);
						v159 = (((v158 as u64)) as *const u32).read_unaligned();
						v160 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v159);
						(((v160.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v163 = (((v158 as u64)) as *const u32).read_unaligned();
						v164 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v163);
						(((v164.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v167 = (((v158 as u64)) as *const u32).read_unaligned();
						v168 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v167);
						(((v168.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v171 = (((v158 as u64)) as *const u32).read_unaligned();
						v172 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v171);
						(((v172.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v175 = (((v158 as u64)) as *const u32).read_unaligned();
						v176 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v175);
						(((v176.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v179 = (((v158 as u64)) as *const u32).read_unaligned();
						v180 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v179);
						(((v180.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v183 = (((v158 as u64)) as *const u32).read_unaligned();
						v184 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v183);
						(((v184.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v187 = (((v158 as u64)) as *const u32).read_unaligned();
						v188 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v187);
						(((v188.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v191 = (((v158 as u64)) as *const u32).read_unaligned();
						v192 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v191);
						(((v192.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v195 = (((v158 as u64)) as *const u32).read_unaligned();
						v196 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v195);
						(((v196.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v199 = (((v158 as u64)) as *const u32).read_unaligned();
						v200 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v199);
						(((v200.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v203 = (((v158 as u64)) as *const u32).read_unaligned();
						v204 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v203);
						(((v204.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v207 = (((v158 as u64)) as *const u32).read_unaligned();
						v208 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v207);
						(((v208.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v211 = (((v158 as u64)) as *const u32).read_unaligned();
						v212 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v211);
						(((v212.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v215 = (((v158 as u64)) as *const u32).read_unaligned();
						v216 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v215);
						(((v216.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v219 = (((v158 as u64)) as *const u32).read_unaligned();
						v220 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v219);
						(((v220.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v223 = (((v158 as u64)) as *const u32).read_unaligned();
						v224 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v223);
						(((v224.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v227 = (((v158 as u64)) as *const u32).read_unaligned();
						v228 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v227);
						(((v228.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v231 = (((v158 as u64)) as *const u32).read_unaligned();
						v232 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v231);
						(((v232.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v235 = (((v158 as u64)) as *const u32).read_unaligned();
						v236 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v235);
						(((v236.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v239 = (((v158 as u64)) as *const u32).read_unaligned();
						v240 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v239);
						(((v240.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v243 = (((v158 as u64)) as *const u32).read_unaligned();
						v244 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v243);
						(((v244.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v247 = (((v158 as u64)) as *const u32).read_unaligned();
						v248 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v247);
						(((v248.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v251 = (((v158 as u64)) as *const u32).read_unaligned();
						v252 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v251);
						(((v252.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v255 = (((v158 as u64)) as *const u32).read_unaligned();
						v256 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v255);
						(((v256.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v259 = (((v158 as u64)) as *const u32).read_unaligned();
						v260 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v259);
						(((v260.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v263 = (((v158 as u64)) as *const u32).read_unaligned();
						v264 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v263);
						(((v264.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v267 = (((v158 as u64)) as *const u32).read_unaligned();
						v268 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v267);
						(((v268.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v271 = (((v158 as u64)) as *const u32).read_unaligned();
						v272 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v271);
						(((v272.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v275 = (((v158 as u64)) as *const u32).read_unaligned();
						v276 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v275);
						(((v276.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v279 = (((v158 as u64)) as *const u32).read_unaligned();
						v280 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v279);
						(((v280.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v283 = (((v158 as u64)) as *const u32).read_unaligned();
						v284 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v283);
						(((v284.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v287 = (((v158 as u64)) as *const u32).read_unaligned();
						v288 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v287);
						v289 = (((v158 as u64)) as *const u32).read_unaligned();
						v290 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v148, v104, v289);
						v292 = (((v290.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v148, v288, v292);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v296 = (((v151 as u64)) as *const u32).read_unaligned();
					if ((((v296.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						v301 = v113.wrapping_add(20u64);
						v302 = (((v301 as u64)) as *const u32).read_unaligned();
						v303 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v302);
						(((v303.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v306 = (((v301 as u64)) as *const u32).read_unaligned();
						v307 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v306);
						(((v307.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v310 = (((v301 as u64)) as *const u32).read_unaligned();
						v311 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v310);
						(((v311.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v314 = (((v301 as u64)) as *const u32).read_unaligned();
						v315 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v314);
						(((v315.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v318 = (((v301 as u64)) as *const u32).read_unaligned();
						v319 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v318);
						(((v319.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v322 = (((v301 as u64)) as *const u32).read_unaligned();
						v323 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v322);
						(((v323.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v326 = (((v301 as u64)) as *const u32).read_unaligned();
						v327 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v326);
						(((v327.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v330 = (((v301 as u64)) as *const u32).read_unaligned();
						v331 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v330);
						(((v331.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v334 = (((v301 as u64)) as *const u32).read_unaligned();
						v335 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v334);
						(((v335.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v338 = (((v301 as u64)) as *const u32).read_unaligned();
						v339 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v338);
						(((v339.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v342 = (((v301 as u64)) as *const u32).read_unaligned();
						v343 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v342);
						(((v343.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v346 = (((v301 as u64)) as *const u32).read_unaligned();
						v347 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v346);
						(((v347.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v350 = (((v301 as u64)) as *const u32).read_unaligned();
						v351 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v350);
						(((v351.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v354 = (((v301 as u64)) as *const u32).read_unaligned();
						v355 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v354);
						(((v355.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v358 = (((v301 as u64)) as *const u32).read_unaligned();
						v359 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v358);
						(((v359.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v362 = (((v301 as u64)) as *const u32).read_unaligned();
						v363 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v362);
						(((v363.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v366 = (((v301 as u64)) as *const u32).read_unaligned();
						v367 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v366);
						(((v367.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v370 = (((v301 as u64)) as *const u32).read_unaligned();
						v371 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v370);
						(((v371.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v374 = (((v301 as u64)) as *const u32).read_unaligned();
						v375 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v374);
						(((v375.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v378 = (((v301 as u64)) as *const u32).read_unaligned();
						v379 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v378);
						(((v379.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v382 = (((v301 as u64)) as *const u32).read_unaligned();
						v383 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v382);
						(((v383.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v386 = (((v301 as u64)) as *const u32).read_unaligned();
						v387 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v386);
						(((v387.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v390 = (((v301 as u64)) as *const u32).read_unaligned();
						v391 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v390);
						(((v391.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v394 = (((v301 as u64)) as *const u32).read_unaligned();
						v395 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v394);
						(((v395.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v398 = (((v301 as u64)) as *const u32).read_unaligned();
						v399 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v398);
						(((v399.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v402 = (((v301 as u64)) as *const u32).read_unaligned();
						v403 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v402);
						(((v403.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v406 = (((v301 as u64)) as *const u32).read_unaligned();
						v407 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v406);
						(((v407.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v410 = (((v301 as u64)) as *const u32).read_unaligned();
						v411 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v410);
						(((v411.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v414 = (((v301 as u64)) as *const u32).read_unaligned();
						v415 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v414);
						(((v415.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v418 = (((v301 as u64)) as *const u32).read_unaligned();
						v419 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v418);
						(((v419.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v422 = (((v301 as u64)) as *const u32).read_unaligned();
						v423 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v422);
						(((v423.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v426 = (((v301 as u64)) as *const u32).read_unaligned();
						v427 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v426);
						(((v427.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v430 = (((v301 as u64)) as *const u32).read_unaligned();
						v431 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v430);
						v432 = (((v301 as u64)) as *const u32).read_unaligned();
						v433 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v148, v104, v432);
						v435 = (((v433.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v148, v431, v435);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v439 = (((v151 as u64)) as *const u32).read_unaligned();
					if ((((v439.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						v444 = v113.wrapping_add(24u64);
						v445 = (((v444 as u64)) as *const u32).read_unaligned();
						v446 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v445);
						(((v446.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v449 = (((v444 as u64)) as *const u32).read_unaligned();
						v450 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v449);
						(((v450.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v453 = (((v444 as u64)) as *const u32).read_unaligned();
						v454 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v453);
						(((v454.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v457 = (((v444 as u64)) as *const u32).read_unaligned();
						v458 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v457);
						(((v458.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v461 = (((v444 as u64)) as *const u32).read_unaligned();
						v462 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v461);
						(((v462.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v465 = (((v444 as u64)) as *const u32).read_unaligned();
						v466 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v465);
						(((v466.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v469 = (((v444 as u64)) as *const u32).read_unaligned();
						v470 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v469);
						(((v470.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v473 = (((v444 as u64)) as *const u32).read_unaligned();
						v474 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v473);
						(((v474.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v477 = (((v444 as u64)) as *const u32).read_unaligned();
						v478 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v477);
						(((v478.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v481 = (((v444 as u64)) as *const u32).read_unaligned();
						v482 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v481);
						(((v482.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v485 = (((v444 as u64)) as *const u32).read_unaligned();
						v486 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v485);
						(((v486.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v489 = (((v444 as u64)) as *const u32).read_unaligned();
						v490 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v489);
						(((v490.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v493 = (((v444 as u64)) as *const u32).read_unaligned();
						v494 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v493);
						(((v494.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v497 = (((v444 as u64)) as *const u32).read_unaligned();
						v498 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v497);
						(((v498.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v501 = (((v444 as u64)) as *const u32).read_unaligned();
						v502 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v501);
						(((v502.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v505 = (((v444 as u64)) as *const u32).read_unaligned();
						v506 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v505);
						(((v506.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v509 = (((v444 as u64)) as *const u32).read_unaligned();
						v510 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v509);
						(((v510.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v513 = (((v444 as u64)) as *const u32).read_unaligned();
						v514 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v513);
						(((v514.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v517 = (((v444 as u64)) as *const u32).read_unaligned();
						v518 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v517);
						(((v518.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v521 = (((v444 as u64)) as *const u32).read_unaligned();
						v522 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v521);
						(((v522.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v525 = (((v444 as u64)) as *const u32).read_unaligned();
						v526 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v525);
						(((v526.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v529 = (((v444 as u64)) as *const u32).read_unaligned();
						v530 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v529);
						(((v530.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v533 = (((v444 as u64)) as *const u32).read_unaligned();
						v534 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v533);
						(((v534.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v537 = (((v444 as u64)) as *const u32).read_unaligned();
						v538 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v537);
						(((v538.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v541 = (((v444 as u64)) as *const u32).read_unaligned();
						v542 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v541);
						(((v542.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v545 = (((v444 as u64)) as *const u32).read_unaligned();
						v546 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v545);
						(((v546.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v549 = (((v444 as u64)) as *const u32).read_unaligned();
						v550 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v549);
						(((v550.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v553 = (((v444 as u64)) as *const u32).read_unaligned();
						v554 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v553);
						(((v554.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v557 = (((v444 as u64)) as *const u32).read_unaligned();
						v558 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v557);
						(((v558.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v561 = (((v444 as u64)) as *const u32).read_unaligned();
						v562 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v561);
						(((v562.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v565 = (((v444 as u64)) as *const u32).read_unaligned();
						v566 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v565);
						(((v566.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v569 = (((v444 as u64)) as *const u32).read_unaligned();
						v570 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v569);
						(((v570.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v573 = (((v444 as u64)) as *const u32).read_unaligned();
						v574 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v573);
						v575 = (((v444 as u64)) as *const u32).read_unaligned();
						v576 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v148, v104, v575);
						v578 = (((v576.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v148, v574, v578);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v582 = (((v151 as u64)) as *const u32).read_unaligned();
					if ((((v582.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						v587 = v113.wrapping_add(28u64);
						v588 = (((v587 as u64)) as *const u32).read_unaligned();
						v589 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v588);
						(((v589.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v592 = (((v587 as u64)) as *const u32).read_unaligned();
						v593 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v592);
						(((v593.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v596 = (((v587 as u64)) as *const u32).read_unaligned();
						v597 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v596);
						(((v597.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v600 = (((v587 as u64)) as *const u32).read_unaligned();
						v601 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v600);
						(((v601.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v604 = (((v587 as u64)) as *const u32).read_unaligned();
						v605 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v604);
						(((v605.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v608 = (((v587 as u64)) as *const u32).read_unaligned();
						v609 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v608);
						(((v609.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v612 = (((v587 as u64)) as *const u32).read_unaligned();
						v613 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v612);
						(((v613.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v616 = (((v587 as u64)) as *const u32).read_unaligned();
						v617 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v616);
						(((v617.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v620 = (((v587 as u64)) as *const u32).read_unaligned();
						v621 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v620);
						(((v621.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v624 = (((v587 as u64)) as *const u32).read_unaligned();
						v625 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v624);
						(((v625.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v628 = (((v587 as u64)) as *const u32).read_unaligned();
						v629 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v628);
						(((v629.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v632 = (((v587 as u64)) as *const u32).read_unaligned();
						v633 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v632);
						(((v633.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v636 = (((v587 as u64)) as *const u32).read_unaligned();
						v637 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v636);
						(((v637.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v640 = (((v587 as u64)) as *const u32).read_unaligned();
						v641 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v640);
						(((v641.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v644 = (((v587 as u64)) as *const u32).read_unaligned();
						v645 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v644);
						(((v645.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v648 = (((v587 as u64)) as *const u32).read_unaligned();
						v649 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v648);
						(((v649.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v652 = (((v587 as u64)) as *const u32).read_unaligned();
						v653 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v652);
						(((v653.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v656 = (((v587 as u64)) as *const u32).read_unaligned();
						v657 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v656);
						(((v657.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v660 = (((v587 as u64)) as *const u32).read_unaligned();
						v661 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v660);
						(((v661.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v664 = (((v587 as u64)) as *const u32).read_unaligned();
						v665 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v664);
						(((v665.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v668 = (((v587 as u64)) as *const u32).read_unaligned();
						v669 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v668);
						(((v669.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v672 = (((v587 as u64)) as *const u32).read_unaligned();
						v673 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v672);
						(((v673.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v676 = (((v587 as u64)) as *const u32).read_unaligned();
						v677 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v676);
						(((v677.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v680 = (((v587 as u64)) as *const u32).read_unaligned();
						v681 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v680);
						(((v681.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v684 = (((v587 as u64)) as *const u32).read_unaligned();
						v685 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v684);
						(((v685.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v688 = (((v587 as u64)) as *const u32).read_unaligned();
						v689 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v688);
						(((v689.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v692 = (((v587 as u64)) as *const u32).read_unaligned();
						v693 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v692);
						(((v693.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v696 = (((v587 as u64)) as *const u32).read_unaligned();
						v697 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v696);
						(((v697.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v700 = (((v587 as u64)) as *const u32).read_unaligned();
						v701 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v700);
						(((v701.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v704 = (((v587 as u64)) as *const u32).read_unaligned();
						v705 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v704);
						(((v705.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v708 = (((v587 as u64)) as *const u32).read_unaligned();
						v709 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v708);
						(((v709.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v712 = (((v587 as u64)) as *const u32).read_unaligned();
						v713 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v712);
						(((v713.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v716 = (((v587 as u64)) as *const u32).read_unaligned();
						v717 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v716);
						v718 = (((v587 as u64)) as *const u32).read_unaligned();
						v719 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v148, v104, v718);
						v721 = (((v719.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v148, v717, v721);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v725 = (((v151 as u64)) as *const u32).read_unaligned();
					if ((((v725.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						v730 = v113.wrapping_add(32u64);
						v731 = (((v730 as u64)) as *const u32).read_unaligned();
						v732 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v731);
						(((v732.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v735 = (((v730 as u64)) as *const u32).read_unaligned();
						v736 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v735);
						(((v736.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v739 = (((v730 as u64)) as *const u32).read_unaligned();
						v740 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v739);
						(((v740.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v743 = (((v730 as u64)) as *const u32).read_unaligned();
						v744 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v743);
						(((v744.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v747 = (((v730 as u64)) as *const u32).read_unaligned();
						v748 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v747);
						(((v748.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v751 = (((v730 as u64)) as *const u32).read_unaligned();
						v752 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v751);
						(((v752.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v755 = (((v730 as u64)) as *const u32).read_unaligned();
						v756 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v755);
						(((v756.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v759 = (((v730 as u64)) as *const u32).read_unaligned();
						v760 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v759);
						(((v760.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v763 = (((v730 as u64)) as *const u32).read_unaligned();
						v764 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v763);
						(((v764.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v767 = (((v730 as u64)) as *const u32).read_unaligned();
						v768 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v767);
						(((v768.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v771 = (((v730 as u64)) as *const u32).read_unaligned();
						v772 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v771);
						(((v772.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v775 = (((v730 as u64)) as *const u32).read_unaligned();
						v776 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v775);
						(((v776.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v779 = (((v730 as u64)) as *const u32).read_unaligned();
						v780 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v779);
						(((v780.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v783 = (((v730 as u64)) as *const u32).read_unaligned();
						v784 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v783);
						(((v784.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v787 = (((v730 as u64)) as *const u32).read_unaligned();
						v788 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v787);
						(((v788.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v791 = (((v730 as u64)) as *const u32).read_unaligned();
						v792 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v791);
						(((v792.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v795 = (((v730 as u64)) as *const u32).read_unaligned();
						v796 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v795);
						(((v796.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v799 = (((v730 as u64)) as *const u32).read_unaligned();
						v800 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v799);
						(((v800.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v803 = (((v730 as u64)) as *const u32).read_unaligned();
						v804 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v803);
						(((v804.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v807 = (((v730 as u64)) as *const u32).read_unaligned();
						v808 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v807);
						(((v808.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v811 = (((v730 as u64)) as *const u32).read_unaligned();
						v812 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v811);
						(((v812.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v815 = (((v730 as u64)) as *const u32).read_unaligned();
						v816 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v815);
						(((v816.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v819 = (((v730 as u64)) as *const u32).read_unaligned();
						v820 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v819);
						(((v820.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v823 = (((v730 as u64)) as *const u32).read_unaligned();
						v824 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v823);
						(((v824.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v827 = (((v730 as u64)) as *const u32).read_unaligned();
						v828 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v827);
						(((v828.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v831 = (((v730 as u64)) as *const u32).read_unaligned();
						v832 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v831);
						(((v832.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v835 = (((v730 as u64)) as *const u32).read_unaligned();
						v836 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v835);
						(((v836.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v839 = (((v730 as u64)) as *const u32).read_unaligned();
						v840 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v839);
						(((v840.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v843 = (((v730 as u64)) as *const u32).read_unaligned();
						v844 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v843);
						(((v844.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v847 = (((v730 as u64)) as *const u32).read_unaligned();
						v848 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v847);
						(((v848.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v851 = (((v730 as u64)) as *const u32).read_unaligned();
						v852 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v851);
						(((v852.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v855 = (((v730 as u64)) as *const u32).read_unaligned();
						v856 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v855);
						(((v856.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v859 = (((v730 as u64)) as *const u32).read_unaligned();
						v860 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v859);
						v861 = (((v730 as u64)) as *const u32).read_unaligned();
						v862 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v148, v104, v861);
						v864 = (((v862.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v148, v860, v864);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v868 = (((v151 as u64)) as *const u32).read_unaligned();
					if ((((v868.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						v873 = v113.wrapping_add(36u64);
						v874 = (((v873 as u64)) as *const u32).read_unaligned();
						v875 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v874);
						(((v875.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v878 = (((v873 as u64)) as *const u32).read_unaligned();
						v879 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v878);
						(((v879.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v882 = (((v873 as u64)) as *const u32).read_unaligned();
						v883 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v882);
						(((v883.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v886 = (((v873 as u64)) as *const u32).read_unaligned();
						v887 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v886);
						(((v887.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v890 = (((v873 as u64)) as *const u32).read_unaligned();
						v891 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v890);
						(((v891.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v894 = (((v873 as u64)) as *const u32).read_unaligned();
						v895 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v894);
						(((v895.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v898 = (((v873 as u64)) as *const u32).read_unaligned();
						v899 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v898);
						(((v899.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v902 = (((v873 as u64)) as *const u32).read_unaligned();
						v903 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v902);
						(((v903.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v906 = (((v873 as u64)) as *const u32).read_unaligned();
						v907 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v906);
						(((v907.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
						v910 = (((v873 as u64)) as *const u32).read_unaligned();
						v911 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v910);
						(((v911.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v914 = (((v873 as u64)) as *const u32).read_unaligned();
						v915 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v914);
						(((v915.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v918 = (((v873 as u64)) as *const u32).read_unaligned();
						v919 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v918);
						(((v919.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v922 = (((v873 as u64)) as *const u32).read_unaligned();
						v923 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v922);
						(((v923.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v926 = (((v873 as u64)) as *const u32).read_unaligned();
						v927 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v926);
						(((v927.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v930 = (((v873 as u64)) as *const u32).read_unaligned();
						v931 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v930);
						(((v931.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v934 = (((v873 as u64)) as *const u32).read_unaligned();
						v935 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v934);
						(((v935.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v938 = (((v873 as u64)) as *const u32).read_unaligned();
						v939 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v938);
						(((v939.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v942 = (((v873 as u64)) as *const u32).read_unaligned();
						v943 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v942);
						(((v943.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v946 = (((v873 as u64)) as *const u32).read_unaligned();
						v947 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v946);
						(((v947.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v950 = (((v873 as u64)) as *const u32).read_unaligned();
						v951 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v950);
						(((v951.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v954 = (((v873 as u64)) as *const u32).read_unaligned();
						v955 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v954);
						(((v955.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v958 = (((v873 as u64)) as *const u32).read_unaligned();
						v959 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v958);
						(((v959.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v962 = (((v873 as u64)) as *const u32).read_unaligned();
						v963 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v962);
						(((v963.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v966 = (((v873 as u64)) as *const u32).read_unaligned();
						v967 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v966);
						(((v967.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v970 = (((v873 as u64)) as *const u32).read_unaligned();
						v971 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v970);
						(((v971.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v974 = (((v873 as u64)) as *const u32).read_unaligned();
						v975 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v974);
						(((v975.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v978 = (((v873 as u64)) as *const u32).read_unaligned();
						v979 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v978);
						(((v979.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v982 = (((v873 as u64)) as *const u32).read_unaligned();
						v983 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v982);
						(((v983.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v986 = (((v873 as u64)) as *const u32).read_unaligned();
						v987 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v986);
						(((v987.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v990 = (((v873 as u64)) as *const u32).read_unaligned();
						v991 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v990);
						(((v991.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v994 = (((v873 as u64)) as *const u32).read_unaligned();
						v995 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v994);
						(((v995.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v998 = (((v873 as u64)) as *const u32).read_unaligned();
						v999 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v998);
						(((v999.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1002 = (((v873 as u64)) as *const u32).read_unaligned();
						v1003 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1002);
						v1004 = (((v873 as u64)) as *const u32).read_unaligned();
						v1005 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v148, v104, v1004);
						v1007 = (((v1005.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v148, v1003, v1007);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v1011 = (((v151 as u64)) as *const u32).read_unaligned();
					if ((((v1011.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						v1016 = v113.wrapping_add(40u64);
						v1017 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1018 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1017);
						(((v1018.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1021 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1022 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1021);
						(((v1022.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1025 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1026 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1025);
						(((v1026.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1029 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1030 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1029);
						(((v1030.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1033 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1034 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1033);
						(((v1034.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1037 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1038 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1037);
						(((v1038.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1041 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1042 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1041);
						(((v1042.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1045 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1046 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1045);
						(((v1046.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1049 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1050 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1049);
						(((v1050.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1053 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1054 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1053);
						(((v1054.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1057 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1058 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1057);
						(((v1058.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1061 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1062 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1061);
						(((v1062.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1065 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1066 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1065);
						(((v1066.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1069 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1070 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1069);
						(((v1070.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1073 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1074 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1073);
						(((v1074.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1077 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1078 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1077);
						(((v1078.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1081 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1082 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1081);
						(((v1082.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1085 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1086 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1085);
						(((v1086.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1089 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1090 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1089);
						(((v1090.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1093 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1094 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1093);
						(((v1094.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1097 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1098 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1097);
						(((v1098.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1101 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1102 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1101);
						(((v1102.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1105 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1106 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1105);
						(((v1106.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1109 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1110 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1109);
						(((v1110.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1113 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1114 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1113);
						(((v1114.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1117 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1118 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1117);
						(((v1118.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1121 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1122 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1121);
						(((v1122.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1125 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1126 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1125);
						(((v1126.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1129 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1130 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1129);
						(((v1130.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1133 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1134 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1133);
						(((v1134.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1137 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1138 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1137);
						(((v1138.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1141 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1142 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1141);
						(((v1142.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1145 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1146 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1145);
						v1147 = (((v1016 as u64)) as *const u32).read_unaligned();
						v1148 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v148, v104, v1147);
						v1150 = (((v1148.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v148, v1146, v1150);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				'b33: {
					v1154 = (((v151 as u64)) as *const u32).read_unaligned();
					if ((((v1154.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
						v1159 = v113.wrapping_add(44u64);
						v1160 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1161 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1160);
						(((v1161.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1164 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1165 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1164);
						(((v1165.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1168 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1169 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1168);
						(((v1169.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1172 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1173 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1172);
						(((v1173.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1176 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1177 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1176);
						(((v1177.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1180 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1181 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1180);
						(((v1181.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1184 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1185 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1184);
						(((v1185.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1188 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1189 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1188);
						(((v1189.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1192 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1193 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1192);
						(((v1193.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1196 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1197 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1196);
						(((v1197.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1200 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1201 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1200);
						(((v1201.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1204 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1205 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1204);
						(((v1205.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1208 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1209 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1208);
						(((v1209.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1212 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1213 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1212);
						(((v1213.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1216 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1217 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1216);
						(((v1217.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1220 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1221 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1220);
						(((v1221.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1224 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1225 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1224);
						(((v1225.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1228 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1229 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1228);
						(((v1229.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1232 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1233 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1232);
						(((v1233.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1236 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1237 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1236);
						(((v1237.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1240 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1241 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1240);
						(((v1241.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1244 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1245 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1244);
						(((v1245.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1248 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1249 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1248);
						(((v1249.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1252 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1253 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1252);
						(((v1253.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1256 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1257 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1256);
						(((v1257.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1260 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1261 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1260);
						(((v1261.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1264 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1265 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1264);
						(((v1265.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1268 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1269 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1268);
						(((v1269.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1272 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1273 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1272);
						(((v1273.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1276 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1277 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1276);
						(((v1277.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1280 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1281 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1280);
						(((v1281.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1284 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1285 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1284);
						(((v1285.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1288 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1289 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1288);
						v1290 = (((v1159 as u64)) as *const u32).read_unaligned();
						v1291 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v148, v104, v1290);
						v1293 = (((v1291.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v148, v1289, v1293);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v1297 = (((v151 as u64)) as *const u32).read_unaligned();
				if ((((v1297.wrapping_shr(8u32 as u32) & 1u32)) != 0)) {
					v1302 = v113.wrapping_add(48u64);
					v1303 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1304 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1303);
					(((v1304.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v1307 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1308 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1307);
					(((v1308.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1311 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1312 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1311);
					(((v1312.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1315 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1316 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1315);
					(((v1316.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1319 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1320 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1319);
					(((v1320.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1323 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1324 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1323);
					(((v1324.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1327 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1328 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1327);
					(((v1328.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1331 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1332 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1331);
					(((v1332.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1335 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1336 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1335);
					(((v1336.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1339 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1340 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1339);
					(((v1340.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1343 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1344 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1343);
					(((v1344.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1347 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1348 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1347);
					(((v1348.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1351 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1352 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1351);
					(((v1352.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v1355 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1356 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1355);
					(((v1356.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v1359 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1360 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1359);
					(((v1360.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1363 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1364 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1363);
					(((v1364.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1367 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1368 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1367);
					(((v1368.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1371 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1372 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1371);
					(((v1372.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1375 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1376 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1375);
					(((v1376.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1379 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1380 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1379);
					(((v1380.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1383 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1384 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1383);
					(((v1384.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1387 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1388 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1387);
					(((v1388.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1391 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1392 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1391);
					(((v1392.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1395 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1396 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1395);
					(((v1396.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1399 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1400 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1399);
					(((v1400.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1403 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1404 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1403);
					(((v1404.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1407 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1408 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1407);
					(((v1408.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1411 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1412 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1411);
					(((v1412.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1415 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1416 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1415);
					(((v1416.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1419 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1420 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1419);
					(((v1420.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1423 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1424 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1423);
					(((v1424.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1427 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1428 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1427);
					(((v1428.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1431 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1432 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v148, v97, v1431);
					v1433 = (((v1302 as u64)) as *const u32).read_unaligned();
					v1434 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v148, v104, v1433);
					v1436 = (((v1434.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v148, v1432, v1436);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `sk_label_slot`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i94e424f3d4c2ef54(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v42: R<2>;
	v1 = k;
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
	v13 = ((v11 as u32)).wrapping_sub(1u32);
	v15 = i1c1e2874fff9787d(cx, fp.wrapping_add(2560), v1, 0u64, 0u32, a1);
	v17 = and_r((lo::<2, 4>(v15)), splat(v13 as u32));
	(v19, v20) = (v1, v17);
	'l1: loop {
		v21 = any(&v19);
		if v21 {
			v23 = a0.wrapping_add(18768u64);
			v27 = add64(add64(splat64(v23 as u64), mul64(cat_w(v20, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64))), splat64(0u64 as u64));
			v28 = ld_u64((0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v19, v20), 16);
			v29 = ne64(v28, splat64((-1i64 as i64) as u64));
			v30 = v29;
			v31 = and_r(v19, v30);
			v32 = ld_u64(base_on(&v31, 0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)), ix_on(v31, v20), 16);
			v35 = and_r(v29, ne64(v32, a1));
			v36 = and_r(v19, v35);
			v37 = any(&v36);
			if v37 {
				v42 = bsl_r(v36, and_r(add_r(v20, splat(1u32 as u32)), splat(v13 as u32)), v20);
				(v19, v20) = (v36, v42);
				continue 'l1;
			} else {
				return v20;
			}
		} else {
			return v20;
		}
	}
}

/// `clif_rows_at`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9512400531227b0a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v12 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = lda_u32_o(add64(a0, cat_w(v13, R([vdupq_n_u32(0); 2]))), v1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = ib85f309079b910a9(cx, fp.wrapping_add(3072), v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

/// `semi_change_clear_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i951d8f18d422e07c(cx: Cx) {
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
	ic299d18a3df6389b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_run_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i95366a68faae9261(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v11 as u32), a2);
	v16 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v9 as u64))) as *const u32, v12.0[r], v0.0[r])));
	v17 = i936ffcc34030fcc5(cx, fp.wrapping_add(16896), v0, a0, v16);
	v19 = i76a67fe81132699f(cx, fp.wrapping_add(8704), v0, v17, and_r(a3, splat(268435455u32 as u32)), a4);
	return v19;
}

/// `consolidate_rowsout_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9548a39eab941b05(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i08c7587601b421b8(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

