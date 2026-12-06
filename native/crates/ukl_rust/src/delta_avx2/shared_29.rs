//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `house_adds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i834865255e6e9491(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v18: bool;
	let mut v19: i64;
	let mut v20: i32;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v107: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v67: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v74: R<2>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v102: u32;
	let mut v109: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v116: u64;
	let mut v122: i32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v94: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v196: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v157: i64;
	let mut v159: R<1>;
	let mut v160: u32;
	let mut v161: R<1>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v185: u32;
	let mut v221: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v177: u32;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: u32;
	let mut v266: R<1>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v291: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v283: u32;
	v3 = k;
	v11 = R([vdupq_n_u32(0); 1]);
	v18 = false;
	v19 = 0i64;
	v20 = 0i32;
	(v23, v24, v25, v26, v27, v28) = (v3, 0u32, splat64(v19 as u64), splat64(v19 as u64), v11, splat(if v18 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v29 = any(&v23);
			if v29 {
				v37 = clt_r(splat(v24 as u32), a5);
				v38 = and_r(v23, v37);
				v39 = any(&v38);
				if v39 {
					'b12: {
						if v39 {
							(v44, v45, v46, v47, v48) = (v38, splat(if true { u32::MAX } else { 0 }), 0u32, v25, v26);
							'l11: loop {
								'b23: {
									v49 = v45;
									v50 = and_r(v44, v49);
									v51 = any(&v50);
									if v51 {
										v67 = 320u32.wrapping_add(40u32.wrapping_mul(v24));
										v68 = 8u32.wrapping_mul(v46);
										v72 = (((a1.wrapping_add(((v67.wrapping_add(v68) as u64))) as u64)) as *const u64).read_unaligned();
										v74 = bsl_w(v50, splat64(((v72 as i64)) as u64), v47);
										v77 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v68 as u32));
										v80 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v50, v77), 1);
										v82 = bsl_w(v50, v80, v48);
										v84 = bsl_r(v50, eq64(v74, v82), v45);
										(v87, v88, v89) = (v84, v74, v82);
										break 'b23;
									} else {
										(v87, v88, v89) = (v45, v47, v48);
										break 'b23;
									}
								}
								v90 = bsl_r(v44, v87, v45);
								v91 = bic_r(v44, v27);
								v92 = any(&v91);
								if v92 {
									v94 = v46.wrapping_add(1u32);
									if v92 {
										if ((v94 < 4u32)) {
											(v44, v45, v46, v47, v48) = (v91, v90, v94, v88, v89);
											continue 'l11;
										} else {
											(v53, v54, v55) = (v90, v88, v89);
											break 'b12;
										}
									} else {
										(v53, v54, v55) = (v90, v88, v89);
										break 'b12;
									}
								} else {
									(v53, v54, v55) = (v90, v88, v89);
									break 'b12;
								}
							}
						} else {
							(v53, v54, v55) = (splat(if true { u32::MAX } else { 0 }), v25, v26);
							break 'b12;
						}
					}
					v56 = bic_r(v38, v27);
					v57 = v53;
					v58 = and_r(v56, v57);
					v59 = bsl_r(v58, splat(if false { u32::MAX } else { 0 }), v28);
					v60 = orr_r(v27, v58);
					v61 = bic_r(v38, v60);
					v62 = any(&v61);
					if v62 {
						v102 = v24.wrapping_add(1u32);
						(v23, v24, v25, v26, v27, v28) = (v61, v102, v54, v55, v60, v59);
						continue 'l1;
					} else {
						(v31, v32) = (v60, v59);
						break 'b6;
					}
				} else {
					(v31, v32) = (v27, v28);
					break 'b6;
				}
			} else {
				(v31, v32) = (v27, v28);
				break 'b6;
			}
		}
		'b15: {
			v33 = bic_r(v3, v31);
			v34 = any(&v33);
			if v34 {
				'b22: {
					if v34 {
						if ((0u32 < a3)) {
							(v109, v110, v111, v112, v113, v114) = (v33, 0u32, splat(v20 as u32), splat64(v19 as u64), v31, v32);
							'l24: loop {
								'b36: {
									v116 = (((base_on(&v109, (a2.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
									v122 = (((base_on(&v109, (a2.wrapping_add(((v116.wrapping_add(((4u32.wrapping_mul(v110) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
									v123 = bsl_r(v109, splat(v122 as u32), v111);
									v124 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v123.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v125 = any(&v109);
									if v125 {
										(v137, v138, v139, v140) = (v109, v124, 0u32, v112);
										'l35: loop {
											'b46: {
												v141 = v138;
												v142 = and_r(v137, v141);
												v143 = any(&v142);
												if v143 {
													v157 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v142, a2, v110, v139);
													v159 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v160 = 8u32.wrapping_mul(v139);
													v161 = add_r(v159, splat(v160 as u32));
													v164 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v142, v161), 1);
													v166 = bsl_w(v142, v164, v140);
													v168 = bsl_r(v142, eq64(splat64(v157 as u64), v166), v138);
													(v171, v172) = (v168, v166);
													break 'b46;
												} else {
													(v171, v172) = (v138, v140);
													break 'b46;
												}
											}
											v173 = bsl_r(v137, v171, v138);
											v174 = bic_r(v137, v113);
											v175 = any(&v174);
											if v175 {
												v177 = v139.wrapping_add(1u32);
												if v175 {
													if ((v177 < 4u32)) {
														(v137, v138, v139, v140) = (v174, v173, v177, v172);
														continue 'l35;
													} else {
														(v145, v146) = (v173, v172);
														break 'b36;
													}
												} else {
													(v145, v146) = (v173, v172);
													break 'b36;
												}
											} else {
												(v145, v146) = (v173, v172);
												break 'b36;
											}
										}
									} else {
										(v145, v146) = (v124, v112);
										break 'b36;
									}
								}
								v147 = bic_r(v109, v113);
								v148 = v145;
								v149 = and_r(v147, v148);
								v150 = bsl_r(v149, splat(if false { u32::MAX } else { 0 }), v114);
								v151 = orr_r(v113, v149);
								v152 = bic_r(v109, v151);
								v153 = any(&v152);
								if v153 {
									v185 = v110.wrapping_add(1u32);
									if v153 {
										if ((v185 < a3)) {
											(v109, v110, v111, v112, v113, v114) = (v152, v185, v123, v146, v151, v150);
											continue 'l24;
										} else {
											(v127, v128) = (v151, v150);
											break 'b22;
										}
									} else {
										(v127, v128) = (v151, v150);
										break 'b22;
									}
								} else {
									(v127, v128) = (v151, v150);
									break 'b22;
								}
							}
						} else {
							(v127, v128) = (v31, v32);
							break 'b22;
						}
					} else {
						(v127, v128) = (v31, v32);
						break 'b22;
					}
				}
				v129 = bic_r(v33, v127);
				v130 = any(&v129);
				if v130 {
					if ((a4 == 4294967295u32)) {
						v196 = bsl_r(v129, splat(if true { u32::MAX } else { 0 }), v128);
						v107 = v196;
						break 'b15;
					} else {
						if v130 {
							v199 = fla((cx.fp as u64).wrapping_add(6912), 352);
							v201 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
							v202 = add_r(v201, splat(0u32 as u32));
							v205 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v129, v202), 1);
							v206 = v205;
							v207 = fla((cx.fp as u64).wrapping_add(18176), 352);
							i228687f3f4c0082d(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v129, a0, a4, 0u32, v206);
							v209 = fla((cx.fp as u64).wrapping_add(59904), 352);
							cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(59904), &v129, 352);
							cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18176), &v129, 352);
							v212 = i35e076f9a5b203fc(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v129, v199);
							(v215, v216, v217, v218, v219, v220) = (v129, v212, splat64(v19 as u64), splat64(v19 as u64), v127, v128);
							'l45: loop {
								'b57: {
									v221 = any(&v215);
									if v221 {
										v229 = cne_r(v216, splat(4294967295u32 as u32));
										v230 = and_r(v215, v229);
										v231 = any(&v230);
										if v231 {
											'b65: {
												if v231 {
													(v236, v237, v238, v239, v240) = (v230, splat(if true { u32::MAX } else { 0 }), 1u32, v217, v218);
													'l64: loop {
														'b70: {
															v241 = v237;
															v242 = and_r(v236, v241);
															v243 = any(&v242);
															if v243 {
																v258 = i0bbec1e119e6e28b(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v242, a0, a4, v216);
																v259 = fla((cx.fp as u64).wrapping_add(37120), 80);
																i07b57a1111454d26(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v242, a0, v258);
																v261 = fla((cx.fp as u64).wrapping_add(49152), 80);
																cpyb((cx.fp as u64).wrapping_add(37120), (cx.fp as u64).wrapping_add(49152), &v242, 80);
																v263 = i27d9a72bd9215d68(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v242, v259, v216, splat(v238 as u32));
																v264 = bsl_w(v242, v263, v239);
																v265 = 8u32.wrapping_mul(v238);
																v266 = add_r(v201, splat(v265 as u32));
																v269 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v242, v266), 1);
																v271 = bsl_w(v242, v269, v240);
																v273 = bsl_r(v242, eq64(v264, v271), v237);
																(v276, v277, v278) = (v273, v264, v271);
																break 'b70;
															} else {
																(v276, v277, v278) = (v237, v239, v240);
																break 'b70;
															}
														}
														v279 = bsl_r(v236, v276, v237);
														v280 = bic_r(v236, v219);
														v281 = any(&v280);
														if v281 {
															v283 = v238.wrapping_add(1u32);
															if v281 {
																if ((v283 < 4u32)) {
																	(v236, v237, v238, v239, v240) = (v280, v279, v283, v277, v278);
																	continue 'l64;
																} else {
																	(v245, v246, v247) = (v279, v277, v278);
																	break 'b65;
																}
															} else {
																(v245, v246, v247) = (v279, v277, v278);
																break 'b65;
															}
														} else {
															(v245, v246, v247) = (v279, v277, v278);
															break 'b65;
														}
													}
												} else {
													(v245, v246, v247) = (splat(if true { u32::MAX } else { 0 }), v217, v218);
													break 'b65;
												}
											}
											v248 = bic_r(v230, v219);
											v249 = v245;
											v250 = and_r(v248, v249);
											v251 = bsl_r(v250, splat(if false { u32::MAX } else { 0 }), v220);
											v252 = orr_r(v219, v250);
											v253 = bic_r(v230, v252);
											v254 = any(&v253);
											if v254 {
												v291 = i35e076f9a5b203fc(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v253, v199);
												(v215, v216, v217, v218, v219, v220) = (v253, v291, v246, v247, v252, v251);
												continue 'l45;
											} else {
												(v223, v224) = (v252, v251);
												break 'b57;
											}
										} else {
											(v223, v224) = (v219, v220);
											break 'b57;
										}
									} else {
										(v223, v224) = (v219, v220);
										break 'b57;
									}
								}
								v225 = bic_r(v129, v223);
								v226 = bsl_r(v225, splat(if true { u32::MAX } else { 0 }), v224);
								v107 = v226;
								break 'b15;
							}
						} else {
							v107 = v128;
							break 'b15;
						}
					}
				} else {
					v107 = v128;
					break 'b15;
				}
			} else {
				v107 = v32;
				break 'b15;
			}
		}
		return v107;
	}
}

/// `layer_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i835e3ff116965c60(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v12: i64;
	let mut v14: R<1>;
	let mut v20: R<2>;
	v3 = k;
	v8 = lda_u64(a0, v3);
	v9 = lda_u64(a0, v3);
	v12 = (((112u32 & ((!7u32)))) as i64);
	v14 = lda_u32_o(add64(v9, splat64(112u64 as u64)), v3);
	v20 = add64(v8, cat_w((lo::<1, 2>(add64(splat64(v12 as u64), mul64(sx64(v14), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
	return add64(v20, splat64(((a1.wrapping_mul(120u32) as u64)) as u64));
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i836867977d54780e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v143 = ib50105b7c0541076(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `phase_digests`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i839132371b8f2855(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>, a5: u32, a6: u64) {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v95: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	v1 = k;
	v10 = 0u64;
	v20 = (((a1 as u64)) as *const u64).read_unaligned();
	v22 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a2 as u64)) as *const u64).read_unaligned();
	v27 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v29 = (((a2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v31 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	(v33, v34, v35) = (0u32, splat64(v10 as u64), splat64(0u64 as u64));
	'l1: loop {
		'b4: {
			v38 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v33) as u32), a4);
			v40 = clt_r(add_r(splat(v33 as u32), a4), splat(64u32 as u32));
			v43 = and_r(v40, clt_r(v38, splat(v31 as u32)));
			v44 = and_r(v1, v43);
			v45 = any(&v44);
			if v45 {
				v52 = mul_r(splat(4u32 as u32), v38);
				v53 = add_r(splat(v22 as u32), v52);
				v56 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v44, v53), 1);
				v57 = i3c02706da8584e53(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v44, a0, v56);
				v58 = bsl_w(v44, v57, splat64(0u64 as u64));
				v59 = add_r(splat(v24 as u32), v52);
				v62 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v44, v59), 1);
				v64 = ceq_r(v62, splat(1u32 as u32));
				v65 = and_r(v44, v64);
				v66 = bic_r(v44, v64);
				v67 = bsl_w(v65, v58, v34);
				v69 = bsl_w(v66, sub64(splat64(0u64 as u64), v58), v67);
				v70 = bsl_w(v44, v69, splat64(0u64 as u64));
				(v73, v74) = (v70, v69);
				break 'b4;
			} else {
				(v73, v74) = (splat64(0u64 as u64), v34);
				break 'b4;
			}
		}
		'b7: {
			v75 = fla((cx.fp as u64).wrapping_add(15104), 16);
			ib9cb891c7724f098(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, v73, a4, a5, a6);
			v77 = fla((cx.fp as u64).wrapping_add(19456), 16);
			cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(19456), &v1, 16);
			v80 = ld_u64(((cx.fp as u64).wrapping_add(15104).wrapping_add(0u64)) as *const u8, iota(0), 16);
			v82 = ld_u64(((cx.fp as u64).wrapping_add(15104).wrapping_add(8u64)) as *const u8, iota(0), 16);
			if v45 {
				v85 = add_r(splat(v27 as u32), mul_r(splat(8u32 as u32), v38));
				v87 = add64(splat64(v25 as u64), cat_w(v85, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v85); stj_u64(v44, add64(v35, v80), |j| ((0u64.wrapping_add((v25 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				break 'b7;
			} else {
				break 'b7;
			}
		}
		'b12: {
			v92 = add64(v35, v82);
			v93 = any(&v1);
			if v93 {
				v95 = v33.wrapping_add(a5);
				if v93 {
					if ((v95 < 64u32)) {
						(v33, v34, v35) = (v95, v74, v92);
						continue 'l1;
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
		v48 = ceq_r(a4, splat(0u32 as u32));
		v49 = and_r(v1, v48);
		v50 = any(&v49);
		if v50 {
			(((v25.wrapping_add(((v29.wrapping_add(8u32.wrapping_mul(a3)) as u64))) as u64)) as *mut u64).write_unaligned((l64(v92)[last(&v49)] as u64));
			return ;
		} else {
			return ;
		}
	}
}

/// `phase_encwords`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83a526960372d080(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v2: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v34: u32;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v106: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<2>;
	let mut v122: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	v2 = k;
	v21 = a0.wrapping_add(240u64);
	v22 = (((v21 as u64)) as *const u64).read_unaligned();
	v24 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
	v27 = (((v22.wrapping_add(((v24 as u64))) as u64)) as *const u32).read_unaligned();
	(v29, v30, v31) = (v2, splat(v27 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v84 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v85 = and_r(v29, v84);
				v86 = any(&v85);
				if v86 {
					v90 = R(core::array::from_fn(|r| vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1))));
					v91 = v24.wrapping_add(64u32);
					v94 = add_r(add_r(splat(v91 as u32), mul_r(v90, splat(32u32 as u32))), splat(8u32 as u32));
					v97 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v85, v94), 1);
					v99 = cle_r(v97, a2);
					v100 = and_r(v85, v99);
					v101 = bic_r(v85, v99);
					v102 = bsl_r(v100, v90, v31);
					v103 = bsl_r(v101, v90, v30);
					(v29, v30, v31) = (v85, v103, v102);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = v24.wrapping_add(64u32);
			v36 = add_r(splat(v34 as u32), mul_r(v31, splat(32u32 as u32)));
			v39 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v2, v36), 1);
			v40 = add_r(v36, splat(12u32 as u32));
			v43 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v2, v40), 1);
			v44 = add_r(v36, splat(16u32 as u32));
			v47 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v2, v44), 1);
			v48 = add_r(v36, splat(20u32 as u32));
			v51 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v2, v48), 1);
			v52 = add_r(v36, splat(24u32 as u32));
			v55 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v2, v52), 1);
			v56 = add_r(v36, splat(28u32 as u32));
			v59 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v2, v56), 1);
			v60 = add_r(v36, splat(8u32 as u32));
			v63 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v2, v60), 1);
			v64 = sub_r(a2, v63);
			v65 = fla((cx.fp as u64).wrapping_add(14336), 32);
			v67 = ceq_r(v47, splat(1u32 as u32));
			v68 = bic_r(v2, v67);
			v69 = bsl_r(v68, v51, splat(0u32 as u32));
			v71 = ceq_r(v47, splat(2u32 as u32));
			v72 = bic_r(v2, v71);
			v73 = bsl_r(v72, v55, splat(0u32 as u32));
			v74 = fla((cx.fp as u64).wrapping_add(15360), 32);
			i78e4f6036b4d684c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, splat64(v21 as u64), v69, v73, v59);
			v76 = fla((cx.fp as u64).wrapping_add(23552), 32);
			cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(23552), &v2, 32);
			cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(15360), &v2, 32);
			v79 = and_r(v2, v67);
			v80 = any(&v79);
			if v80 {
				v106 = fla((cx.fp as u64).wrapping_add(16384), 32);
				i322c7a3b22565599(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v79, splat64(v21 as u64), v51, v55);
				cpyb((cx.fp as u64).wrapping_add(16384), (cx.fp as u64).wrapping_add(23552), &v79, 32);
				cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(16384), &v79, 32);
				break 'b9;
			} else {
				break 'b9;
			}
		}
		v113 = ceq_r(v43, splat(0u32 as u32));
		v114 = bic_r(v2, v113);
		v116 = add_r(v39, bsl_r(v114, splat(56u32 as u32), splat(48u32 as u32)));
		v119 = cat_w(and_r(v116, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
		v122 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v116), 1);
		v126 = lo::<1, 2>(add64(v119, mul64(sx64(v122), splat64((8i64 as i64) as u64))));
		v128 = add_r(v126, mul_r(splat(8u32 as u32), v64));
		v130 = add64(splat64(a1 as u64), cat_w(v128, R([vdupq_n_u32(0); 1])));
		v132 = ifd85027baf80cfb8(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, a1, v39, v65, v43, bsl_r(v72, splat(0u32 as u32), v55), v64);
		stg_u64_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v128, 1, v2, v132);
		return ;
	}
}

/// `wv_xany`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83d321d0408e60de(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v88: R<1>;
	'b5: {
		v3 = k;
		v16 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v21 = add_r(a2, splat(4u32 as u32));
		v24 = ldg_u32_o((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v3, v21), 1);
		v25 = ibeb73b3ae1b882a8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v16, v24);
		v27 = ceq_r(v25, splat(4294967295u32 as u32));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			v33 = (((v20.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v33 as u32), a1), splat(2u32 as u32))));
			v40 = ldg_u32_o((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v29, v37), 1);
			v42 = i6048ab210135ea5f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v29, a0, a1, v25, a3, v40);
			v44 = ceq_r(v42, splat(4294967295u32 as u32));
			v45 = and_r(v29, v44);
			v46 = orr_r(v28, v45);
			v47 = bic_r(v29, v46);
			v48 = any(&v47);
			if v48 {
				v53 = fla((cx.fp as u64).wrapping_add(9216), 352);
				v54 = fla((cx.fp as u64).wrapping_add(20480), 352);
				ia8484abce06f993b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v47, a0, a1, a2, v25, v42);
				v56 = fla((cx.fp as u64).wrapping_add(65536), 352);
				cpyb((cx.fp as u64).wrapping_add(20480), (cx.fp as u64).wrapping_add(65536), &v47, 352);
				cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20480), &v47, 352);
				v59 = i35e076f9a5b203fc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v47, v53);
				(v62, v63, v64, v65) = (v47, v59, splat(if false { u32::MAX } else { 0 }), v46);
				'l6: loop {
					'b11: {
						v66 = any(&v62);
						if v66 {
							v74 = cne_r(v63, splat(4294967295u32 as u32));
							v75 = and_r(v62, v74);
							v76 = any(&v75);
							if v76 {
								v79 = i1ceeae1f7b1ff3d7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v75, a0, a1, a2, v25, v42, v63);
								v80 = v79;
								v81 = and_r(v75, v80);
								v82 = bsl_r(v81, splat(if true { u32::MAX } else { 0 }), v64);
								v83 = orr_r(v65, v81);
								v84 = bic_r(v75, v83);
								v85 = any(&v84);
								if v85 {
									v88 = i35e076f9a5b203fc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v84, v53);
									(v62, v63, v64, v65) = (v84, v88, v82, v83);
									continue 'l6;
								} else {
									(v68, v69) = (v83, v82);
									break 'b11;
								}
							} else {
								(v68, v69) = (v65, v64);
								break 'b11;
							}
						} else {
							(v68, v69) = (v65, v64);
							break 'b11;
						}
					}
					v70 = bic_r(v47, v68);
					v71 = bsl_r(v70, splat(if false { u32::MAX } else { 0 }), v69);
					v51 = v71;
					break 'b5;
				}
			} else {
				v51 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v51 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v51;
}

/// `wv_map_holds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83e85e4d2ade13fa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v21: bool;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v68: bool;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v99: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v109: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v107: R<1>;
	let mut v82: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v113: bool;
	let mut v96: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v140: u32;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v21 = false;
		v25 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a2 as u64)) as *const u64).read_unaligned();
		v28 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v30 = sub_r(and_r(a4, splat(268435455u32 as u32)), splat(1u32 as u32));
		v33 = cne_r(and_r(a4, splat(2147483648u32 as u32)), splat(0u32 as u32));
		v34 = and_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v37 = mul_r(splat(8u32 as u32), v30);
			v40 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v37, splat(0u32 as u32))));
			v43 = ldg_u32_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v34, v40), 1);
			v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v43), splat(2u32 as u32))));
			v50 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v34, v47), 1);
			v53 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v37, splat(1u32 as u32))));
			v56 = ldg_u32_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v34, v53), 1);
			(v64, v65, v66, v67) = (v34, 0u32, splat(if v21 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v68 = any(&v64);
					if v68 {
						v77 = clt_r(splat(v65 as u32), a6);
						v78 = and_r(v64, v77);
						v79 = any(&v78);
						if v79 {
							v82 = i7ede7ab328bba621(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v78, a0, a1, v43, v50, v56, v65);
							v86 = lda_u64(add64(a5, splat64((((v65 as u64)).wrapping_mul(8u64)) as u64)), v78);
							v88 = ne64(v82, v86);
							v89 = and_r(v78, v88);
							v90 = bsl_r(v89, splat(if false { u32::MAX } else { 0 }), v66);
							v91 = orr_r(v67, v89);
							v92 = bic_r(v78, v91);
							v93 = any(&v92);
							if v93 {
								v96 = v65.wrapping_add(1u32);
								(v64, v65, v66, v67) = (v92, v96, v90, v91);
								continue 'l3;
							} else {
								(v70, v71) = (v91, v90);
								break 'b11;
							}
						} else {
							(v70, v71) = (v67, v66);
							break 'b11;
						}
					} else {
						(v70, v71) = (v67, v66);
						break 'b11;
					}
				}
				v72 = bic_r(v34, v70);
				v73 = bsl_r(v72, splat(if true { u32::MAX } else { 0 }), v71);
				v74 = orr_r(v70, v72);
				(v59, v60) = (v74, v73);
				break 'b4;
			}
		} else {
			(v59, v60) = (v14, splat(if v21 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b13: {
		v61 = bic_r(v2, v59);
		v62 = any(&v61);
		if v62 {
			v99 = add_r(splat(v28 as u32), a3);
			v103 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v61, v99), 4);
			v104 = i61b3e0ebb1dab45a(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v61, a0, v103);
			(v109, v110, v111, v112) = (v61, 0u32, v60, v59);
			'l12: loop {
				'b20: {
					v113 = any(&v109);
					if v113 {
						v121 = clt_r(splat(v110 as u32), a6);
						v122 = and_r(v109, v121);
						v123 = any(&v122);
						if v123 {
							v126 = i027a12e4883fa0a5(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v122, v104, v30, splat(v110 as u32));
							v130 = lda_u64(add64(a5, splat64((((v110 as u64)).wrapping_mul(8u64)) as u64)), v122);
							v132 = ne64(v126, v130);
							v133 = and_r(v122, v132);
							v134 = bsl_r(v133, splat(if false { u32::MAX } else { 0 }), v111);
							v135 = orr_r(v112, v133);
							v136 = bic_r(v122, v135);
							v137 = any(&v136);
							if v137 {
								v140 = v110.wrapping_add(1u32);
								(v109, v110, v111, v112) = (v136, v140, v134, v135);
								continue 'l12;
							} else {
								(v115, v116) = (v135, v134);
								break 'b20;
							}
						} else {
							(v115, v116) = (v112, v111);
							break 'b20;
						}
					} else {
						(v115, v116) = (v112, v111);
						break 'b20;
					}
				}
				v117 = bic_r(v61, v115);
				v118 = bsl_r(v117, splat(if true { u32::MAX } else { 0 }), v116);
				v107 = v118;
				break 'b13;
			}
		} else {
			v107 = v60;
			break 'b13;
		}
	}
	return v107;
}

/// `named_blocks_named_blocks_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i840c12aa7e7723a3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v59 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 7] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (cx.fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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

/// `ukl_stc_u32`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i840d8b161afc96e0(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v25: bool;
	'b3: {
		v2 = k;
		v14 = ceq_r(and_r((lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v14);
		v17 = any(&v15);
		if v17 {
			v20 = add64(splat64(a0 as u64), a1);
			sta_u32_o(v20, v15, (lo::<1, 2>(a2)));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v25 = any(&v16);
	if v25 {
		i6adc3ba4ddb672a6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v16, a0, a1, a2, 32u32);
		return ;
	} else {
		return ;
	}
}

/// `replace_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8421eb065e011d19(cx: Cx) {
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
	iec0b7a2679c4e41a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

