//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `order_fences_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd8a5db2fe64e63e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v143 = i937c94e1190ec9d3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `enc_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd9bb1177d2eb8d4(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v46: u32;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v57: u32;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v194: R<2>;
	let mut v195: u64;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v202: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v205: R<2>;
	let mut v209: u64;
	let mut v73: bool;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v81: R<1>;
	let mut v93: bool;
	let mut v239: bool;
	let mut v88: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v110: R<1>;
	let mut v95: R<1>;
	let mut v99: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v247: R<1>;
	let mut v259: bool;
	let mut v117: R<1>;
	let mut v124: bool;
	let mut v254: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v267: R<1>;
	let mut v279: bool;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v274: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v304: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v289: R<1>;
	let mut v293: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v155: bool;
	let mut v311: R<1>;
	let mut v316: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v185: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v174: R<1>;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v347: bool;
	let mut v181: R<1>;
	let mut v342: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v367: R<1>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v349: R<1>;
	let mut v357: R<1>;
	let mut v378: R<1>;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v28 = add64(a0, splat64(184u64 as u64));
		v29 = lda_u64(v28, v3);
		v31 = lda_u32(add64(v29, splat64(0u64 as u64)), v3);
		v33 = cgt_r(v31, splat(1u32 as u32));
		v34 = bic_r(v3, v33);
		v35 = bsl_r(v34, splat(1u32 as u32), v31);
		v36 = lda_u64(v28, v3);
		v38 = lda_u32(add64(v36, splat64(12u64 as u64)), v3);
		v40 = ceq_r(v38, splat(2u32 as u32));
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v46 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
				if ((v46 > 1u32)) {
					v57 = v46;
					break 'b6;
				} else {
					v57 = 1u32;
					break 'b6;
				}
			}
			v58 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v41, a3, 1u32, 16u32, 4u32);
			v59 = mul_r(splat(24u32 as u32), v35);
			v60 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v41, a3, 1u32, v59, 4u32);
			v61 = ceq_r(v58, splat(4294967295u32 as u32));
			v64 = orr_r(v61, ceq_r(v60, splat(4294967295u32 as u32)));
			v65 = and_r(v41, v64);
			v66 = bic_r(v41, v65);
			v67 = any(&v66);
			if v67 {
				(v71, v72) = (v66, splat(0u32 as u32));
				'l14: loop {
					'b22: {
						v73 = any(&v71);
						if v73 {
							v76 = clt_r(v72, splat(16u32 as u32));
							v77 = and_r(v71, v76);
							v78 = any(&v77);
							if v78 {
								v81 = add_r(v58, v72);
								{ let i = words1(v81); stj_u32(v77, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v78 {
									v88 = bsl_r(v77, add_r(v72, splat(4u32 as u32)), v72);
									(v71, v72) = (v77, v88);
									continue 'l14;
								} else {
									(v91, v92) = (v66, splat(0u32 as u32));
									break 'b22;
								}
							} else {
								(v91, v92) = (v66, splat(0u32 as u32));
								break 'b22;
							}
						} else {
							(v91, v92) = (v66, splat(0u32 as u32));
							break 'b22;
						}
					}
					'l22: loop {
						'b32: {
							v93 = any(&v91);
							if v93 {
								v105 = clt_r(v92, v59);
								v106 = and_r(v91, v105);
								v107 = any(&v106);
								if v107 {
									v110 = add_r(v60, v92);
									{ let i = words1(v110); stj_u32(v106, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v107 {
										v117 = bsl_r(v106, add_r(v92, splat(4u32 as u32)), v92);
										(v91, v92) = (v106, v117);
										continue 'l22;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							} else {
								break 'b32;
							}
						}
						v95 = add_r(v58, splat(0u32 as u32));
						{ let i = words1(v95); stj_u32(v66, v31, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v99 = add_r(v58, splat(4u32 as u32));
						{ let i = words1(v99); stj_u32(v66, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v120, v121, v122, v123) = (v66, splat(0u32 as u32), splat(4294967295u32 as u32), v65);
						'l38: loop {
							'b50: {
								v124 = any(&v120);
								if v124 {
									v132 = clt_r(v121, v31);
									v133 = and_r(v120, v132);
									v134 = any(&v133);
									if v134 {
										'b63: {
											v138 = add_r(v60, mul_r(v121, splat(24u32 as u32)));
											v139 = 64u32.wrapping_mul(v57);
											v140 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v133, a3, 1u32, v139, 8u32);
											v142 = ceq_r(v140, splat(4294967295u32 as u32));
											v143 = and_r(v133, v142);
											v144 = bsl_r(v143, splat(4294967295u32 as u32), v122);
											v145 = orr_r(v123, v143);
											v146 = bic_r(v133, v145);
											v147 = any(&v146);
											if v147 {
												(v153, v154) = (v146, splat(0u32 as u32));
												'l62: loop {
													'b75: {
														v155 = any(&v153);
														if v155 {
															v169 = clt_r(v154, splat(v139 as u32));
															v170 = and_r(v153, v169);
															v171 = any(&v170);
															if v171 {
																v174 = add_r(v140, v154);
																{ let i = words1(v174); stj_u32(v170, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v171 {
																	v181 = bsl_r(v170, add_r(v154, splat(4u32 as u32)), v154);
																	(v153, v154) = (v170, v181);
																	continue 'l62;
																} else {
																	break 'b75;
																}
															} else {
																break 'b75;
															}
														} else {
															break 'b75;
														}
													}
													v157 = add_r(v138, splat(0u32 as u32));
													{ let i = words1(v157); stj_u32(v146, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v161 = add_r(v138, splat(8u32 as u32));
													{ let i = words1(v161); stj_u32(v146, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													ia73195ae9b9a53b5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v146, a1, add_r(v138, splat(16u32 as u32)), v140, v46, 8u32);
													break 'b63;
												}
											} else {
												break 'b63;
											}
										}
										if v147 {
											v185 = bsl_r(v146, add_r(v121, splat(1u32 as u32)), v121);
											(v120, v121, v122, v123) = (v146, v185, v144, v145);
											continue 'l38;
										} else {
											(v126, v127) = (v145, v144);
											break 'b50;
										}
									} else {
										(v126, v127) = (v123, v122);
										break 'b50;
									}
								} else {
									(v126, v127) = (v123, v122);
									break 'b50;
								}
							}
							v128 = bic_r(v66, v126);
							v129 = any(&v128);
							if v129 {
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v128, a1, add_r(v58, splat(8u32 as u32)), v60, v31, 4u32);
								v190 = bsl_r(v128, v58, v127);
								v191 = orr_r(v126, v128);
								(v50, v51) = (v191, v190);
								break 'b5;
							} else {
								(v50, v51) = (v126, v127);
								break 'b5;
							}
						}
					}
				}
			} else {
				(v50, v51) = (v65, splat(4294967295u32 as u32));
				break 'b5;
			}
		} else {
			(v50, v51) = (v8, splat(v11 as u32));
			break 'b5;
		}
	}
	'b13: {
		v52 = bic_r(v3, v50);
		v53 = any(&v52);
		if v53 {
			'b15: {
				v194 = fla((cx.fp as u64).wrapping_add(8192), 216);
				v195 = (l64(a0)[first(&v52) & 7] as u64);
				v197 = eq64(a0, splat64(v195 as u64));
				v198 = bic_r(v52, v197);
				v199 = any(&v198);
				if v199 {
					ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a0);
					v205 = fla((cx.fp as u64).wrapping_add(32768), 216);
					cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(32768), &v52, 216);
					break 'b15;
				} else {
					i6b4cc2ee0567ed87(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, v195);
					v209 = (cx.fp as u64).wrapping_add(32768);
					cpy(at((cx.fp as u64).wrapping_add(8192), iota(0), 216), [(v209 as u64); 8], &v52, 216);
					break 'b15;
				}
			}
			v213 = ld_u32(((cx.fp as u64).wrapping_add(8192).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v215 = cgt_r(v213, splat(1u32 as u32));
			v216 = bic_r(v52, v215);
			v217 = bsl_r(v216, splat(1u32 as u32), v213);
			v218 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, 112u32, 8u32);
			v219 = mul_r(splat(136u32 as u32), v35);
			v220 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, v219, 8u32);
			v221 = mul_r(splat(200u32 as u32), v217);
			v222 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, v221, 8u32);
			v223 = ceq_r(v218, splat(4294967295u32 as u32));
			v225 = orr_r(v223, ceq_r(v220, splat(4294967295u32 as u32)));
			v228 = orr_r(v225, ceq_r(v222, splat(4294967295u32 as u32)));
			v229 = and_r(v52, v228);
			v230 = bsl_r(v229, splat(4294967295u32 as u32), v51);
			v231 = orr_r(v50, v229);
			v232 = bic_r(v52, v231);
			v233 = any(&v232);
			if v233 {
				(v237, v238) = (v232, splat(0u32 as u32));
				'l23: loop {
					'b35: {
						v239 = any(&v237);
						if v239 {
							v242 = clt_r(v238, splat(112u32 as u32));
							v243 = and_r(v237, v242);
							v244 = any(&v243);
							if v244 {
								v247 = add_r(v218, v238);
								{ let i = words1(v247); stj_u32(v243, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v244 {
									v254 = bsl_r(v243, add_r(v238, splat(4u32 as u32)), v238);
									(v237, v238) = (v243, v254);
									continue 'l23;
								} else {
									(v257, v258) = (v232, splat(0u32 as u32));
									break 'b35;
								}
							} else {
								(v257, v258) = (v232, splat(0u32 as u32));
								break 'b35;
							}
						} else {
							(v257, v258) = (v232, splat(0u32 as u32));
							break 'b35;
						}
					}
					'l35: loop {
						'b47: {
							v259 = any(&v257);
							if v259 {
								v262 = clt_r(v258, v219);
								v263 = and_r(v257, v262);
								v264 = any(&v263);
								if v264 {
									v267 = add_r(v220, v258);
									{ let i = words1(v267); stj_u32(v263, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v264 {
										v274 = bsl_r(v263, add_r(v258, splat(4u32 as u32)), v258);
										(v257, v258) = (v263, v274);
										continue 'l35;
									} else {
										(v277, v278) = (v232, splat(0u32 as u32));
										break 'b47;
									}
								} else {
									(v277, v278) = (v232, splat(0u32 as u32));
									break 'b47;
								}
							} else {
								(v277, v278) = (v232, splat(0u32 as u32));
								break 'b47;
							}
						}
						'l47: loop {
							'b61: {
								v279 = any(&v277);
								if v279 {
									v299 = clt_r(v278, v221);
									v300 = and_r(v277, v299);
									v301 = any(&v300);
									if v301 {
										v304 = add_r(v222, v278);
										{ let i = words1(v304); stj_u32(v300, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v301 {
											v311 = bsl_r(v300, add_r(v278, splat(4u32 as u32)), v278);
											(v277, v278) = (v300, v311);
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
							v282 = clt_r(v31, splat(8u32 as u32));
							v283 = bic_r(v232, v282);
							v284 = bsl_r(v283, splat(8u32 as u32), v31);
							v285 = add_r(v218, splat(0u32 as u32));
							{ let i = words1(v285); stj_u32(v232, v31, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v289 = add_r(v218, splat(4u32 as u32));
							{ let i = words1(v289); stj_u32(v232, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v293 = add_r(v218, splat(8u32 as u32));
							{ let i = words1(v293); stj_u32(v232, v284, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							(v314, v315) = (v232, splat(0u32 as u32));
							'l66: loop {
								'b78: {
									v316 = any(&v314);
									if v316 {
										v319 = clt_r(v315, v284);
										v320 = and_r(v314, v319);
										v321 = any(&v320);
										if v321 {
											v326 = add64(add64(splat64(a1 as u64), cat_w(v218, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
											v329 = add64(v326, cat_w(mul_r(splat(2u32 as u32), v315), R([vdupq_n_u32(0); 1])));
											v330 = lda_u64(v28, v320);
											v334 = lda_u8(add64(v330, cat_w(add_r(splat(48u32 as u32), v315), R([vdupq_n_u32(0); 1]))), v320);
											sta_u16(v329, v320, v334);
											v337 = bic_r(v320, v231);
											v338 = any(&v337);
											if v338 {
												v342 = bsl_r(v337, add_r(v315, splat(1u32 as u32)), v315);
												(v314, v315) = (v337, v342);
												continue 'l66;
											} else {
												(v345, v346) = (v232, splat(0u32 as u32));
												break 'b78;
											}
										} else {
											(v345, v346) = (v232, splat(0u32 as u32));
											break 'b78;
										}
									} else {
										(v345, v346) = (v232, splat(0u32 as u32));
										break 'b78;
									}
								}
								'l78: loop {
									'b87: {
										v347 = any(&v345);
										if v347 {
											v360 = clt_r(v346, v213);
											v361 = and_r(v345, v360);
											v362 = any(&v361);
											if v362 {
												v367 = add_r(add_r(v222, mul_r(v346, splat(200u32 as u32))), splat(0u32 as u32));
												v369 = add64(splat64(a1 as u64), cat_w(v367, R([vdupq_n_u32(0); 1])));
												v370 = lda_u64(v28, v361);
												v371 = i49b01dce98aaedee(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v361, v370, v346);
												{ let i = words1(v367); stj_u32(v361, v371, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v373 = bic_r(v361, v231);
												v374 = any(&v373);
												if v374 {
													v378 = bsl_r(v373, add_r(v346, splat(1u32 as u32)), v346);
													(v345, v346) = (v373, v378);
													continue 'l78;
												} else {
													break 'b87;
												}
											} else {
												break 'b87;
											}
										} else {
											break 'b87;
										}
									}
									v349 = add_r(v218, splat(12u32 as u32));
									{ let i = words1(v349); stj_u32(v232, v213, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v232, a1, add_r(v218, splat(32u32 as u32)), v220, v31, 8u32);
									i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v232, a1, add_r(v218, splat(40u32 as u32)), v222, v213, 8u32);
									v357 = bsl_r(v232, v218, v230);
									v202 = v357;
									break 'b13;
								}
							}
						}
					}
				}
			} else {
				v202 = v230;
				break 'b13;
			}
		} else {
			v202 = v51;
			break 'b13;
		}
	}
	return v202;
}

/// `k0_nodes`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idda1526ffeb8d6a0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `clif_f16_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddce285ce9622ae0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v35: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i353c555942297016(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v29 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v31 = clt_r(v24, v29);
			v32 = bic_r(v0, v31);
			v33 = bsl_r(v32, v29, v24);
			v37 = v33;
			break 'b3;
		} else {
			v35 = ie03fcd1283a9223d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `wv_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddd5ff39f21d0894(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: i64;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: i64;
	let mut v189: bool;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v212: u64;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v253: u64;
	let mut v255: R<1>;
	let mut v260: R<1>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v249: R<1>;
	let mut v251: R<2>;
	'b5: {
		v2 = k;
		v31 = ceq_r(a5, splat(0u32 as u32));
		v32 = and_r(v2, v31);
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v37 = ceq_r(a3, splat(6u32 as u32));
			v38 = and_r(v33, v37);
			v39 = a1.wrapping_add(16u64);
			v40 = (((base_on(&v38, (v39 as u64)) as u64)) as *const u64).read_unaligned();
			v41 = ceq_r(a5, splat(1u32 as u32));
			v42 = v41;
			v43 = bic_r(v38, v42);
			v44 = bsl_r(v43, splat(324u32 as u32), splat(320u32 as u32));
			v47 = ld_u32(base_on(&v38, 0u64.wrapping_add((v40 as u64))), ix_on(v38, v44), 1);
			v49 = bsl_w(v38, cat_w(v47, R([vdupq_n_u32(0); 1])), a2);
			v50 = orr_r(v32, v38);
			v51 = bic_r(v33, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = cle_r(a3, splat(1u32 as u32));
					v58 = ceq_r(a5, splat(2u32 as u32));
					v60 = and_r(v57, v58);
					v61 = and_r(v51, v60);
					v62 = any(&v61);
					if v62 {
						v65 = i22f128f065fb41e6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v61, a1, a4);
						v68 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v65, splat(65535u32 as u32))));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v68), 1);
						v73 = bsl_w(v61, cat_w(v71, R([vdupq_n_u32(0); 1])), v49);
						v74 = orr_r(v50, v61);
						(v77, v78) = (v74, v73);
						break 'b8;
					} else {
						(v77, v78) = (v50, v49);
						break 'b8;
					}
				}
				v79 = bic_r(v51, v77);
				v80 = any(&v79);
				if v80 {
					'b13: {
						v82 = ceq_r(a3, splat(0u32 as u32));
						v83 = ceq_r(a5, splat(3u32 as u32));
						v85 = and_r(v82, v83);
						v86 = and_r(v79, v85);
						v87 = any(&v86);
						if v87 {
							v90 = a1.wrapping_add(8u64);
							v91 = (((v90 as u64)) as *const u64).read_unaligned();
							v92 = a1.wrapping_add(32u64);
							v93 = (((v90 as u64)) as *const u64).read_unaligned();
							v94 = i499c748ee57c5b19(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v86, v91, v92, v93, a4);
							v96 = bsl_w(v86, cat_w(v94, R([vdupq_n_u32(0); 1])), v78);
							v97 = orr_r(v77, v86);
							(v100, v101) = (v97, v96);
							break 'b13;
						} else {
							(v100, v101) = (v77, v78);
							break 'b13;
						}
					}
					v102 = bic_r(v79, v100);
					v103 = any(&v102);
					if v103 {
						'b18: {
							v107 = and_r(v82, ceq_r(a5, splat(4u32 as u32)));
							v108 = and_r(v102, v107);
							v109 = any(&v108);
							if v109 {
								v112 = a1.wrapping_add(8u64);
								v113 = (((v112 as u64)) as *const u64).read_unaligned();
								v114 = a1.wrapping_add(32u64);
								v115 = (((v112 as u64)) as *const u64).read_unaligned();
								v116 = i217b537e5a6fa2b2(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v108, v113, v114, v115, a4);
								v118 = bsl_w(v108, cat_w(v116, R([vdupq_n_u32(0); 1])), v101);
								v119 = orr_r(v100, v108);
								(v122, v123) = (v119, v118);
								break 'b18;
							} else {
								(v122, v123) = (v100, v101);
								break 'b18;
							}
						}
						v124 = bic_r(v102, v122);
						v125 = any(&v124);
						if v125 {
							'b23: {
								v127 = ceq_r(a3, splat(2u32 as u32));
								v128 = ceq_r(a3, splat(3u32 as u32));
								v131 = and_r(orr_r(v127, v128), v41);
								v132 = and_r(v124, v131);
								v133 = any(&v132);
								if v133 {
									v136 = if5ad8b06e3aadf24(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v132, a1, a4);
									v138 = ceq_r(v136, splat(4294967295u32 as u32));
									v139 = bic_r(v132, v138);
									v140 = ((-1i64 as i32) as i64);
									v143 = bsl_w(v132, bsl_w(v139, cat_w(v136, R([vdupq_n_u32(0); 1])), splat64(v140 as u64)), v123);
									v144 = orr_r(v122, v132);
									(v147, v148) = (v144, v143);
									break 'b23;
								} else {
									(v147, v148) = (v122, v123);
									break 'b23;
								}
							}
							v149 = bic_r(v124, v147);
							v150 = any(&v149);
							if v150 {
								'b28: {
									v153 = and_r(v127, v58);
									v154 = and_r(v149, v153);
									v155 = any(&v154);
									if v155 {
										v158 = i22f128f065fb41e6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v154, a1, a4);
										v164 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v158, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
										v167 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v164), 1);
										v169 = bsl_w(v154, cat_w(v167, R([vdupq_n_u32(0); 1])), v148);
										v170 = orr_r(v147, v154);
										(v173, v174) = (v170, v169);
										break 'b28;
									} else {
										(v173, v174) = (v147, v148);
										break 'b28;
									}
								}
								v175 = bic_r(v149, v173);
								v176 = any(&v175);
								if v176 {
									'b35: {
										v179 = and_r(v128, v83);
										v180 = and_r(v175, v179);
										v181 = any(&v180);
										if v181 {
											'b36: {
												v184 = if5ad8b06e3aadf24(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a1, a4);
												v186 = ceq_r(v184, splat(4294967295u32 as u32));
												v187 = bic_r(v180, v186);
												v188 = ((-1i64 as i32) as i64);
												v189 = any(&v187);
												if v189 {
													v197 = i8b32cf4481e03b26(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v187, a1, v184, a4);
													v198 = bsl_w(v187, v197, splat64(v188 as u64));
													v201 = v198;
													break 'b36;
												} else {
													v201 = splat64(v188 as u64);
													break 'b36;
												}
											}
											v202 = bsl_w(v180, v201, v174);
											v203 = orr_r(v173, v180);
											(v192, v193) = (v203, v202);
											break 'b35;
										} else {
											(v192, v193) = (v173, v174);
											break 'b35;
										}
									}
									v194 = bic_r(v175, v192);
									v195 = any(&v194);
									if v195 {
										'b41: {
											v207 = and_r(ceq_r(a3, splat(4u32 as u32)), v58);
											v208 = and_r(v194, v207);
											v209 = any(&v208);
											if v209 {
												v212 = (((v39 as u64)) as *const u64).read_unaligned();
												v214 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
												v217 = ld_u32((0u64.wrapping_add((v212 as u64))) as *const u8, ix_on(v208, v214), 1);
												v219 = bsl_w(v208, cat_w(v217, R([vdupq_n_u32(0); 1])), v193);
												v220 = orr_r(v192, v208);
												(v223, v224) = (v220, v219);
												break 'b41;
											} else {
												(v223, v224) = (v192, v193);
												break 'b41;
											}
										}
										v225 = bic_r(v194, v223);
										v226 = any(&v225);
										if v226 {
											'b48: {
												v230 = and_r(ceq_r(a3, splat(5u32 as u32)), v58);
												v231 = and_r(v225, v230);
												v232 = any(&v231);
												if v232 {
													v235 = fla((cx.fp as u64).wrapping_add(1536), 8);
													{ let i = words1(iota(0)); stj_u64(v231, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v237 = ibc75fdc1a89491e6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v231, splat64(a1 as u64), a4, v235);
													v238 = v237;
													v239 = and_r(v231, v238);
													v240 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
													v241 = bsl_w(v239, v240, v224);
													v242 = orr_r(v223, v239);
													v243 = bic_r(v231, v242);
													v244 = any(&v243);
													if v244 {
														v253 = (((v39 as u64)) as *const u64).read_unaligned();
														v255 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
														v260 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v253 as u64))) as *const u8, ix_on(v243, v255), 1);
														v262 = bsl_w(v243, cat_w(v260, R([vdupq_n_u32(0); 1])), v241);
														v263 = orr_r(v242, v243);
														(v247, v248) = (v263, v262);
														break 'b48;
													} else {
														(v247, v248) = (v242, v241);
														break 'b48;
													}
												} else {
													(v247, v248) = (v223, v224);
													break 'b48;
												}
											}
											v249 = bic_r(v225, v247);
											v251 = bsl_w(v249, cat_w(a4, R([vdupq_n_u32(0); 1])), v248);
											v55 = v251;
											break 'b5;
										} else {
											v55 = v224;
											break 'b5;
										}
									} else {
										v55 = v193;
										break 'b5;
									}
								} else {
									v55 = v174;
									break 'b5;
								}
							} else {
								v55 = v148;
								break 'b5;
							}
						} else {
							v55 = v123;
							break 'b5;
						}
					} else {
						v55 = v101;
						break 'b5;
					}
				} else {
					v55 = v78;
					break 'b5;
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = a2;
			break 'b5;
		}
	}
	return v55;
}

/// `wave_gate_pick_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idde93b968d5c9f71(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v110: R<1>;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v113: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u64;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v141: R<1>;
	v7 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(40960);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v7, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v7, v99);
		v101 = bic_r(v7, v100);
		v102 = any(&v101);
		if v102 {
			v113 = (cx.fp as u64).wrapping_add(19968);
			v115 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v101, v54, v115);
			v118 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v120 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v121 = (cx.fp as u64).wrapping_add(21504);
			ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v101, v68, v116, 0u64, 2u32, v118, v120);
			v123 = (cx.fp as u64).wrapping_add(27136);
			core::ptr::copy((v123 as u64) as *const u8, (v121 as u64) as *mut u8, 48);
			core::ptr::copy((v121 as u64) as *const u8, (v113 as u64) as *mut u8, 48);
			v126 = icd57392b283eeafe(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v101, v113, v82);
			v128 = ceq_r(v126, R([vdupq_n_u32(0); 1]));
			v129 = and_r(v101, v128);
			v130 = orr_r(v100, v129);
			v131 = bic_r(v101, v130);
			v132 = any(&v131);
			if v132 {
				v136 = (((v68.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v131, v54, v136);
				v139 = { let b = bits(&v131); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v137.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v141 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v139));
				{ let i = words1(v141); stj_u32(v131, v82, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_rowsout_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide79d86242e477c5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v143 = i7c24e42ae04bc513(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `probe_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idea8b6312b514be2(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v13: R<1>;
	let mut v29: u32;
	let mut v41: i32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: u64;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: u64;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: u64;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: u64;
	let mut v73: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u64;
	let mut v89: u64;
	let mut v96: R<1>;
	let mut v100: R<2>;
	let mut v101: u64;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v124: u64;
	let mut v126: R<2>;
	let mut v135: R<2>;
	let mut v136: i64;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v162: u32;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: u64;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v229: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v231: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<2>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v269: R<2>;
	let mut v271: u64;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v288: R<2>;
	let mut v289: i64;
	let mut v290: R<2>;
	let mut v291: u64;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v299: R<2>;
	let mut v303: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<2>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v523: bool;
	let mut v308: u64;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v317: R<1>;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v354: bool;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v505: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v362: u32;
	let mut v363: R<2>;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: u32;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: u32;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v409: u32;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v417: R<2>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v425: u64;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v401: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v446: R<1>;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v501: R<1>;
	let mut v485: u32;
	let mut v469: R<2>;
	let mut v462: R<2>;
	let mut v463: u32;
	let mut v470: R<2>;
	let mut v471: u32;
	let mut v472: R<2>;
	let mut v479: u32;
	let mut v483: R<1>;
	let mut v464: R<2>;
	let mut v465: i64;
	let mut v467: R<2>;
	let mut v491: u32;
	let mut v494: u32;
	v13 = k;
	v29 = 0u32;
	v41 = 0i32;
	v43 = fla((cx.fp as u64).wrapping_add(512), 80);
	v44 = fla((cx.fp as u64).wrapping_add(3072), 80);
	i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
	v46 = fla((cx.fp as u64).wrapping_add(17408), 80);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v13, 80);
	cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v13, 80);
	v49 = a0.wrapping_add(184u64);
	{ let f = at((cx.fp as u64).wrapping_add(512), iota(0), 80); core::ptr::copy(f[first(&v13) & 7] as *const u8, (v49 as u64) as *mut u8, 80); }
	(((a0.wrapping_add(308u64) as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v13)] as u32));
	v53 = a0.wrapping_add(312u64);
	v54 = fla((cx.fp as u64).wrapping_add(564), 80);
	v55 = ld_u32(((cx.fp as u64).wrapping_add(564)) as *const u8, iota(0), 80);
	(((v53 as u64)) as *mut u32).write_unaligned((words1(v55)[last(&v13)] as u32));
	v57 = a0.wrapping_add(324u64);
	v58 = fla((cx.fp as u64).wrapping_add(556), 80);
	v59 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
	(((v57 as u64)) as *mut u32).write_unaligned((words1(v59)[last(&v13)] as u32));
	v61 = a0.wrapping_add(328u64);
	v62 = fla((cx.fp as u64).wrapping_add(560), 80);
	v63 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
	(((v61 as u64)) as *mut u32).write_unaligned((words1(v63)[last(&v13)] as u32));
	v65 = a0.wrapping_add(316u64);
	(((v65 as u64)) as *mut u32).write_unaligned(2u32);
	v67 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
	v68 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
	v69 = ceq_r(v67, v68);
	v70 = v69;
	v71 = bic_r(v13, v70);
	v72 = a0.wrapping_add(300u64);
	v73 = (((base_on(&v71, (v72 as u64)) as u64)) as *const u32).read_unaligned();
	v76 = orr_r(v69, splat(if ((v73 == 0u32)) { u32::MAX } else { 0 }));
	v77 = and_r(v13, v76);
	v78 = bic_r(v13, v77);
	v79 = any(&v78);
	if v79 {
		'b7: {
			v81 = fla((cx.fp as u64).wrapping_add(576), 80);
			v82 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
			v83 = v82;
			v84 = and_r(v78, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = a0.wrapping_add(280u64);
					v89 = (((v88 as u64)) as *const u64).read_unaligned();
					if ((((((v89.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
						v100 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
						v101 = (((v88 as u64)) as *const u64).read_unaligned();
						v109 = lda_u64(add64(v100, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v101.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v84);
						v112 = v109;
						break 'b8;
					} else {
						v112 = splat64(0u64 as u64);
						break 'b8;
					}
				}
				v114 = eq64(v112, splat64(0u64 as u64));
				v115 = and_r(v84, v114);
				v116 = orr_r(v77, v115);
				v117 = bic_r(v84, v116);
				v118 = any(&v117);
				if v118 {
					v120 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
					v122 = lda_u32(add64(v120, splat64(632u64 as u64)), v117);
					(((v65 as u64)) as *mut u32).write_unaligned(3u32);
					v124 = a0.wrapping_add(344u64);
					v126 = v112;
					(((v124 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v126, mul64(splat64(4u64 as u64), add64(cat_w(v122, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v117)] as u64));
					v135 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
					v136 = i1067d79296d519e9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v117, a0, 0u32);
					v149 = lda_u32(add64(v135, add64(v112, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v136 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v122)), R([vdupq_n_u32(0); 1])))), v117);
					(((v57 as u64)) as *mut u32).write_unaligned((words1(v149)[last(&v117)] as u32));
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
					v152 = orr_r(v116, v117);
					v96 = v152;
					break 'b7;
				} else {
					v96 = v116;
					break 'b7;
				}
			} else {
				v96 = v77;
				break 'b7;
			}
		}
		v97 = bic_r(v78, v96);
		v98 = any(&v97);
		if v98 {
			'b15: {
				v155 = i88bc9c8f299f0660(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v97, a0, a1);
				v157 = ceq_r(v155, R([vdupq_n_u32(0); 1]));
				v158 = and_r(v97, v157);
				v159 = any(&v158);
				if v159 {
					v162 = (((v57 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v162);
					v164 = orr_r(v96, v158);
					v167 = v164;
					break 'b15;
				} else {
					v167 = v96;
					break 'b15;
				}
			}
			v168 = bic_r(v97, v167);
			v169 = any(&v168);
			if v169 {
				(v173, v174, v175) = (v168, splat(0u32 as u32), splat(v29 as u32));
				'l18: loop {
					'b23: {
						v176 = any(&v173);
						if v176 {
							'b24: {
								v178 = (((v72 as u64)) as *const u32).read_unaligned();
								v179 = clt_r(v174, splat(v178 as u32));
								v180 = v179;
								v181 = and_r(v173, v180);
								v182 = fla((cx.fp as u64).wrapping_add(568), 80);
								v183 = ld_u32(((cx.fp as u64).wrapping_add(568)) as *const u8, iota(0), 80);
								v185 = and_r(v179, clt_r(v174, v183));
								v186 = v185;
								v187 = and_r(v173, v186);
								v188 = any(&v187);
								if v188 {
									v191 = fla((cx.fp as u64).wrapping_add(536), 80);
									v192 = ld_u64(((cx.fp as u64).wrapping_add(536)) as *const u8, iota(0), 80);
									v195 = lda_u8(add64(v192, cat_w(v174, R([vdupq_n_u32(0); 1]))), v187);
									v196 = v195;
									v198 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v204 = bsl_r(v187, and_r((lo::<1, 2>(shrv64(splat64(v198 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v174), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v175);
									v206 = bsl_r(v187, ceq_r(v196, v204), v185);
									(v209, v210) = (v206, v204);
									break 'b24;
								} else {
									(v209, v210) = (v185, v175);
									break 'b24;
								}
							}
							v211 = v209;
							v212 = and_r(v173, v211);
							v213 = any(&v212);
							if v213 {
								v216 = bsl_r(v212, add_r(v174, splat(1u32 as u32)), v174);
								v217 = bic_r(v212, v167);
								(v173, v174, v175) = (v217, v216, v210);
								continue 'l18;
							} else {
								(v220, v221, v222, v223, v224, v225, v226, v227, v228) = (v168, splat(0u32 as u32), splat(v29 as u32), v167, splat(v29 as u32), splat(v29 as u32), splat(v41 as u32), splat(v29 as u32), splat(v29 as u32));
								break 'b23;
							}
						} else {
							(v220, v221, v222, v223, v224, v225, v226, v227, v228) = (v168, splat(0u32 as u32), splat(v29 as u32), v167, splat(v29 as u32), splat(v29 as u32), splat(v41 as u32), splat(v29 as u32), splat(v29 as u32));
							break 'b23;
						}
					}
					'l23: loop {
						'b31: {
							v229 = any(&v220);
							if v229 {
								v235 = clt_r(v221, splat(2u32 as u32));
								v236 = v235;
								v237 = and_r(v220, v236);
								v238 = (((base_on(&v237, (v72 as u64)) as u64)) as *const u32).read_unaligned();
								v241 = and_r(v235, clt_r(v174, splat(v238 as u32)));
								v242 = and_r(v220, v241);
								v243 = any(&v242);
								if v243 {
									'b38: {
										v246 = ceq_r(v221, splat(1u32 as u32));
										v247 = v246;
										v248 = and_r(v242, v247);
										v249 = (((base_on(&v248, (v72 as u64)) as u64)) as *const u32).read_unaligned();
										v251 = and_r(v246, splat(if ((v249 == 1u32)) { u32::MAX } else { 0 }));
										v252 = v251;
										v253 = and_r(v242, v252);
										v254 = fla((cx.fp as u64).wrapping_add(544), 80);
										v255 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
										v257 = and_r(v251, ne64(v255, splat64(0u64 as u64)));
										v258 = v257;
										v259 = and_r(v242, v258);
										v260 = fla((cx.fp as u64).wrapping_add(552), 80);
										v261 = ld_u32(((cx.fp as u64).wrapping_add(552)) as *const u8, iota(0), 80);
										v264 = and_r(v257, cne_r(v261, splat(2u32 as u32)));
										v265 = and_r(v242, v264);
										v266 = any(&v265);
										if v266 {
											v269 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
											v271 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v275 = bsl_r(v265, splat(((((v271.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32), v222);
											v276 = i305a11956aef805d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v265, v269, v275);
											v278 = ne64(v276, splat64(0u64 as u64));
											v279 = and_r(v265, v278);
											v280 = any(&v279);
											if v280 {
												'b46: {
													v288 = fla((cx.fp as u64).wrapping_add(6400), 8);
													v289 = i1067d79296d519e9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v279, a0, 0u32);
													v290 = fla((cx.fp as u64).wrapping_add(6656), 8);
													v291 = (l64(v276)[first(&v279) & 7] as u64);
													v293 = eq64(v276, splat64(v291 as u64));
													v294 = bic_r(v279, v293);
													v295 = any(&v294);
													if v295 {
														i4332ecc36af9dcad(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v279, v276, splat64(v289 as u64));
														v299 = fla((cx.fp as u64).wrapping_add(10240), 8);
														cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v279, 8);
														break 'b46;
													} else {
														if47ba04b7ee0e4c5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v279, v291, v289);
														v303 = fla((cx.fp as u64).wrapping_add(10240), 8);
														cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v279, 8);
														break 'b46;
													}
												}
												cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v279, 8);
												(((v65 as u64)) as *mut u32).write_unaligned(5u32);
												v308 = a0.wrapping_add(336u64);
												v310 = add64(v276, splat64(136u64 as u64));
												v311 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
												v313 = sub64(v310, v311);
												(((v308 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(({ let w0 = l64(v313); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v279)] as u32));
												v317 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
												(((v57 as u64)) as *mut u32).write_unaligned((words1(v317)[last(&v279)] as u32));
												v319 = fla((cx.fp as u64).wrapping_add(6404), 8);
												v320 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
												(((v61 as u64)) as *mut u32).write_unaligned((words1(v320)[last(&v279)] as u32));
												v322 = orr_r(v223, v279);
												(v283, v284) = (v322, v275);
												break 'b38;
											} else {
												(v283, v284) = (v223, v275);
												break 'b38;
											}
										} else {
											(v283, v284) = (v223, v222);
											break 'b38;
										}
									}
									'b48: {
										v285 = bic_r(v242, v283);
										v286 = any(&v285);
										if v286 {
											v324 = fla((cx.fp as u64).wrapping_add(8704), 80);
											cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v285, 80);
											v326 = fla((cx.fp as u64).wrapping_add(8768), 80);
											v327 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
											v328 = v327;
											v329 = and_r(v285, v328);
											v330 = bic_r(v285, v328);
											v331 = bsl_r(v329, splat(0u32 as u32), v224);
											v332 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
											v334 = lda_u32(add64(v332, splat64(36u64 as u64)), v330);
											v335 = bsl_r(v330, v334, v331);
											v336 = bsl_r(v285, v335, v225);
											(v348, v349, v350, v351, v352, v353) = (v285, splat(0u32 as u32), v226, v227, v228, v283);
											'l47: loop {
												v354 = any(&v348);
												if v354 {
													v357 = clt_r(v349, v336);
													v358 = and_r(v348, v357);
													v359 = any(&v358);
													if v359 {
														v362 = (words1(v349)[first(&v358) & 7] as u32);
														v363 = if20871e5a93d6e5a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v358, v43, v362);
														v365 = lda_u32(add64(v363, splat64(0u64 as u64)), v358);
														v367 = lda_u32(add64(v363, splat64(4u64 as u64)), v358);
														v369 = ceq_r(v221, splat(0u32 as u32));
														v370 = and_r(v358, v369);
														v371 = bic_r(v358, v369);
														v372 = ceq_r(v367, splat(2u32 as u32));
														v373 = v372;
														v374 = and_r(v370, v373);
														v375 = (((base_on(&v374, (v72 as u64)) as u64)) as *const u32).read_unaligned();
														v379 = bsl_r(v370, and_r(and_r(v372, cge_r(v365, splat(v375 as u32))), splat(1)), v350);
														v380 = ceq_r(v367, splat(0u32 as u32));
														v381 = v380;
														v382 = and_r(v371, v381);
														v383 = (((base_on(&v382, (v72 as u64)) as u64)) as *const u32).read_unaligned();
														v387 = bsl_r(v371, and_r(and_r(v380, ceq_r(v365, splat(v383 as u32))), splat(1)), v379);
														v388 = cne_r(v387, R([vdupq_n_u32(0); 1]));
														(v391, v392, v393, v394, v395) = (v358, splat(0u32 as u32), v388, v351, v352);
														'l60: loop {
															'b65: {
																v396 = any(&v391);
																if v396 {
																	v409 = (((v72 as u64)) as *const u32).read_unaligned();
																	v412 = and_r(clt_r(v392, splat(v409 as u32)), v393);
																	v413 = and_r(v391, v412);
																	v414 = any(&v413);
																	if v414 {
																		v417 = add64(v363, splat64(8u64 as u64));
																		v421 = lda_u16(add64(v417, cat_w(mul_r(splat(2u32 as u32), v392), R([vdupq_n_u32(0); 1]))), v413);
																		v423 = bsl_r(v413, v421, v394);
																		v425 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																		v431 = bsl_r(v413, and_r((lo::<1, 2>(shrv64(splat64(v425 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v392), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v395);
																		v433 = bsl_r(v413, ceq_r(v423, v431), v393);
																		v434 = bic_r(v413, v353);
																		v435 = any(&v434);
																		if v435 {
																			v439 = bsl_r(v434, add_r(v392, splat(1u32 as u32)), v392);
																			(v391, v392, v393, v394, v395) = (v434, v439, v433, v423, v431);
																			continue 'l60;
																		} else {
																			(v398, v399, v400) = (v433, v423, v431);
																			break 'b65;
																		}
																	} else {
																		(v398, v399, v400) = (v393, v394, v395);
																		break 'b65;
																	}
																} else {
																	(v398, v399, v400) = (v393, v394, v395);
																	break 'b65;
																}
															}
															'b72: {
																v401 = bic_r(v358, v353);
																v403 = ceq_r(v398, R([vdupq_n_u32(0); 1]));
																v404 = and_r(v401, v403);
																v405 = bic_r(v401, v404);
																v406 = bic_r(v405, v353);
																v407 = any(&v406);
																if v407 {
																	'b73: {
																		v442 = and_r(v406, v369);
																		v443 = any(&v442);
																		if v443 {
																			(((v65 as u64)) as *mut u32).write_unaligned(4u32);
																			i3b412dd329d785c7(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v442, splat64(a0 as u64), v363);
																			v452 = orr_r(v353, v442);
																			v455 = v452;
																			break 'b73;
																		} else {
																			v455 = v353;
																			break 'b73;
																		}
																	}
																	v456 = bic_r(v406, v404);
																	v457 = bic_r(v456, v455);
																	v458 = any(&v457);
																	if v458 {
																		'b82: {
																			if v458 {
																				v485 = (((v72 as u64)) as *const u32).read_unaligned();
																				if ((0u32 < v485)) {
																					(v462, v463) = (splat64(2611923443488327891u64 as u64), 0u32);
																					'l83: loop {
																						v464 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																						v465 = i1067d79296d519e9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v457, a0, v463);
																						v467 = i7f9d3c2471731659(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v457, v464, 0u32, v462, splat64(((v465 as u64)) as u64));
																						if v458 {
																							v491 = v463.wrapping_add(1u32);
																							if v458 {
																								v494 = (((v72 as u64)) as *const u32).read_unaligned();
																								if ((v491 < v494)) {
																									(v462, v463) = (v467, v491);
																									continue 'l83;
																								} else {
																									v469 = v467;
																									break 'b82;
																								}
																							} else {
																								v469 = v467;
																								break 'b82;
																							}
																						} else {
																							v469 = v467;
																							break 'b82;
																						}
																					}
																				} else {
																					v469 = splat64(2611923443488327891u64 as u64);
																					break 'b82;
																				}
																			} else {
																				v469 = splat64(2611923443488327891u64 as u64);
																				break 'b82;
																			}
																		}
																		v470 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																		v471 = (words1(v349)[first(&v457) & 7] as u32);
																		v472 = ia89810df6425ae11(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v457, v470, 0u32, v471, v469);
																		(((v65 as u64)) as *mut u32).write_unaligned(1u32);
																		(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v349)[last(&v457)] as u32));
																		(((v57 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v472, (32u64 as u32) % 64))))[last(&v457)] as u32));
																		v479 = (((v57 as u64)) as *const u32).read_unaligned();
																		(((v61 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v479 as u32), (lo::<1, 2>(v472))))[last(&v457)] as u32));
																		v483 = orr_r(v455, v457);
																		v446 = v483;
																		break 'b72;
																	} else {
																		v446 = v455;
																		break 'b72;
																	}
																} else {
																	v446 = v353;
																	break 'b72;
																}
															}
															v447 = bic_r(v358, v446);
															v448 = any(&v447);
															if v448 {
																v501 = bsl_r(v447, add_r(v349, splat(1u32 as u32)), v349);
																(v348, v349, v350, v351, v352, v353) = (v447, v501, v387, v399, v400, v446);
																continue 'l47;
															} else {
																(v339, v340, v341, v342, v343, v344) = (v446, v335, v336, v387, v399, v400);
																break 'b48;
															}
														}
													} else {
														(v339, v340, v341, v342, v343, v344) = (v353, v335, v336, v350, v351, v352);
														break 'b48;
													}
												} else {
													(v339, v340, v341, v342, v343, v344) = (v353, v335, v336, v350, v351, v352);
													break 'b48;
												}
											}
										} else {
											(v339, v340, v341, v342, v343, v344) = (v283, v224, v225, v226, v227, v228);
											break 'b48;
										}
									}
									v345 = bic_r(v242, v339);
									v346 = any(&v345);
									if v346 {
										v505 = bsl_r(v345, add_r(v221, splat(1u32 as u32)), v221);
										(v220, v221, v222, v223, v224, v225, v226, v227, v228) = (v345, v505, v284, v339, v340, v341, v342, v343, v344);
										continue 'l23;
									} else {
										v231 = v339;
										break 'b31;
									}
								} else {
									v231 = v223;
									break 'b31;
								}
							} else {
								v231 = v223;
								break 'b31;
							}
						}
						v232 = bic_r(v168, v231);
						v233 = any(&v232);
						if v233 {
							v509 = ceq_r(v174, splat(0u32 as u32));
							v510 = and_r(v232, v509);
							v511 = orr_r(v231, v510);
							v512 = bic_r(v232, v511);
							v513 = any(&v512);
							if v513 {
								v516 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
								v517 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
								(v520, v521, v522) = (v512, v516, v517);
								'l45: loop {
									'b57: {
										v523 = any(&v520);
										if v523 {
											v531 = clt_r(v521, v522);
											v532 = and_r(v520, v531);
											v533 = any(&v532);
											if v533 {
												v537 = R(core::array::from_fn(|r| vshlq_u32(add_r(v521, v522).0[r], vdupq_n_s32(-1))));
												v538 = id1e80fbd06410d83(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v532, splat64(a0 as u64), v43, v537, v174);
												v540 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v538.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v541 = and_r(v532, v540);
												v542 = bic_r(v532, v540);
												v544 = bsl_r(v541, add_r(v537, splat(1u32 as u32)), v521);
												v545 = bsl_r(v542, v537, v522);
												v546 = bic_r(v532, v511);
												(v520, v521, v522) = (v546, v544, v545);
												continue 'l45;
											} else {
												break 'b57;
											}
										} else {
											break 'b57;
										}
									}
									(((v65 as u64)) as *mut u32).write_unaligned(0u32);
									(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v174)[last(&v512)] as u32));
									(((v57 as u64)) as *mut u32).write_unaligned((words1(v521)[last(&v512)] as u32));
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

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idecdaffe9393c28e(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i3903333463a6ff94(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `runs_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf0392501011c1ba(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<1>;
	let mut v26: R<2>;
	let mut v36: R<2>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ld_u64((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `drop_parts_drop_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf19ef7655ef6db8(cx: Cx) {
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
	i6aac857f8342c1d5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_row_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf58eba540a9ef0e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v28: R<1>;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	v1 = k;
	v13 = 0u32;
	v20 = eor_r(splat(2654435769u32 as u32), a9);
	(v22, v23, v24, v25) = (v1, splat(0u32 as u32), splat(v13 as u32), v20);
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v35 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v22);
				v36 = bsl_r(v22, v35, v24);
				v38 = clt_r(v23, v36);
				v39 = and_r(v22, v38);
				v40 = any(&v39);
				if v40 {
					v43 = (words1(v23)[first(&v39) & 7] as u32);
					v44 = id9d610849b924b8d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v39, a0, a1, a2, a3, a4, a5, a6, a7, a8, v43);
					v45 = v44;
					v49 = bsl_r(v39, mul_r(eor_r(v25, (lo::<1, 2>(v45))), splat(2246822519u32 as u32)), v25);
					v54 = bsl_r(v39, mul_r(eor_r(v49, (lo::<1, 2>(shr64(v45, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v25);
					if v40 {
						v58 = bsl_r(v39, add_r(v23, splat(1u32 as u32)), v23);
						(v22, v23, v24, v25) = (v39, v58, v36, v54);
						continue 'l1;
					} else {
						v28 = v54;
						break 'b6;
					}
				} else {
					v28 = v25;
					break 'b6;
				}
			} else {
				v28 = v25;
				break 'b6;
			}
		}
		return eor_r(v28, R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `src_cmp`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf7218b63499518b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v12: i32;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v34: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v71: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v12 = 0i32;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(184u64 as u64));
			v21 = lda_u64(v20, v1);
			v23 = lda_u32(add64(v21, splat64(0u64 as u64)), v1);
			(v29, v30, v31, v32, v33) = (v1, splat(0u32 as u32), splat(v12 as u32), splat(v12 as u32), v5);
			'l3: loop {
				'b9: {
					v34 = any(&v29);
					if v34 {
						v42 = clt_r(v30, v23);
						v43 = and_r(v29, v42);
						v44 = any(&v43);
						if v44 {
							v47 = lda_u64(v20, v43);
							v51 = lda_u8(add64(v47, cat_w(add_r(splat(48u32 as u32), v30), R([vdupq_n_u32(0); 1]))), v43);
							v52 = v51;
							v53 = ifb8c4991d0c6d268(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v43, a0, a1, v52);
							v54 = ifb8c4991d0c6d268(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v43, a0, a2, v52);
							v56 = ne64(v53, v54);
							v57 = and_r(v43, v56);
							v59 = lt64s(v53, v54);
							v60 = and_r(v57, v59);
							v61 = bic_r(v57, v59);
							v63 = bsl_r(v61, splat((1i64 as i32) as u32), bsl_r(v60, splat((-1i64 as i32) as u32), v31));
							v64 = bsl_r(v57, v63, v32);
							v65 = orr_r(v33, v57);
							v66 = bic_r(v43, v65);
							v67 = any(&v66);
							if v67 {
								v71 = bsl_r(v66, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32, v33) = (v66, v71, v63, v64, v65);
								continue 'l3;
							} else {
								(v36, v37) = (v65, v64);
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
				v38 = bic_r(v1, v36);
				v39 = bsl_r(v38, splat((0i64 as i32) as u32), v37);
				v27 = v39;
				break 'b4;
			}
		} else {
			v25 = i425d81b7bbb6cb79(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2);
			v27 = v25;
			break 'b4;
		}
	}
	return v27;
}

/// `blob_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf7b670a5fed0c5e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: i64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v52: R<1>;
	let mut v67: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: u64;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v96: R<2>;
	let mut v100: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v136: R<2>;
	let mut v140: R<2>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v115: R<1>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v151: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = 0i64;
		v19 = fla((cx.fp as u64).wrapping_add(6400), 352);
		v21 = lda_u64(add64(a2, splat64(0u64 as u64)), v3);
		v22 = fla((cx.fp as u64).wrapping_add(17664), 352);
		v23 = (l64(a0)[first(&v3) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			iccb4c8f8f4110ac9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, a0, a1, 0u32, v21);
			v30 = fla((cx.fp as u64).wrapping_add(59392), 352);
			cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(59392), &v3, 352);
			break 'b3;
		} else {
			i6da78139717ac019(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v23, a1, 0u32, v21);
			v34 = fla((cx.fp as u64).wrapping_add(59392), 352);
			cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(59392), &v3, 352);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v3, 352);
	v38 = i689dccab788118f6(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v19);
	(v40, v41, v42, v43, v44, v45, v46, v47) = (v3, v38, splat64(v18 as u64), v10, splat64(v18 as u64), splat64(v18 as u64), splat64(v18 as u64), splat(if v17 { u32::MAX } else { 0 }));
	'l4: loop {
		'b9: {
			v48 = any(&v40);
			if v48 {
				v56 = cne_r(v41, splat(4294967295u32 as u32));
				v57 = and_r(v40, v56);
				v58 = any(&v57);
				if v58 {
					(v63, v64, v65, v66) = (v57, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }), v42);
					'l10: loop {
						'b15: {
							v67 = any(&v63);
							if v67 {
								v81 = and_r(clt_r(v64, splat(4u32 as u32)), v65);
								v82 = and_r(v63, v81);
								v83 = any(&v82);
								if v83 {
									'b20: {
										v86 = ib769e8aaef3388b2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v82, a0, a1, v41);
										v87 = fla((cx.fp as u64).wrapping_add(36608), 80);
										v88 = (l64(a0)[first(&v82) & 7] as u64);
										v90 = eq64(a0, splat64(v88 as u64));
										v91 = bic_r(v82, v90);
										v92 = any(&v91);
										if v92 {
											i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v82, a0, v86);
											v96 = fla((cx.fp as u64).wrapping_add(48640), 80);
											cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v82, 80);
											break 'b20;
										} else {
											i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v82, v88, v86);
											v100 = fla((cx.fp as u64).wrapping_add(48640), 80);
											cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v82, 80);
											break 'b20;
										}
									}
									v103 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v82, v87, v41, v64);
									v104 = bsl_w(v82, v103, v66);
									v108 = lda_u64(add64(a2, mul64(cat_w(v64, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v82);
									v110 = bsl_r(v82, eq64(v104, v108), v65);
									v111 = bic_r(v82, v43);
									v112 = any(&v111);
									if v112 {
										v115 = bsl_r(v111, add_r(v64, splat(1u32 as u32)), v64);
										(v63, v64, v65, v66) = (v111, v115, v110, v104);
										continue 'l10;
									} else {
										(v69, v70) = (v110, v104);
										break 'b15;
									}
								} else {
									(v69, v70) = (v65, v66);
									break 'b15;
								}
							} else {
								(v69, v70) = (v65, v66);
								break 'b15;
							}
						}
						'b23: {
							v71 = bic_r(v57, v43);
							v73 = ceq_r(v69, R([vdupq_n_u32(0); 1]));
							v74 = and_r(v71, v73);
							v75 = bic_r(v71, v74);
							v76 = bic_r(v75, v43);
							v77 = any(&v76);
							if v77 {
								'b26: {
									v118 = ib769e8aaef3388b2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, a1, v41);
									v119 = fla((cx.fp as u64).wrapping_add(36608), 80);
									v120 = (l64(a0)[first(&v76) & 7] as u64);
									v122 = eq64(a0, splat64(v120 as u64));
									v123 = bic_r(v76, v122);
									v124 = any(&v123);
									if v124 {
										i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, v118);
										v136 = fla((cx.fp as u64).wrapping_add(48640), 80);
										cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v76, 80);
										break 'b26;
									} else {
										i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v120, v118);
										v140 = fla((cx.fp as u64).wrapping_add(48640), 80);
										cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v76, 80);
										break 'b26;
									}
								}
								'b31: {
									v143 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v119, v41, splat(4u32 as u32));
									v144 = bsl_w(v76, v143, v44);
									sta_u32(a3, v76, (lo::<1, 2>(v144)));
									v147 = add64(a3, splat64(4u64 as u64));
									v148 = ib769e8aaef3388b2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, a1, v41);
									if v124 {
										i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, v148);
										v151 = fla((cx.fp as u64).wrapping_add(48640), 80);
										cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v76, 80);
										break 'b31;
									} else {
										i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v120, v148);
										v155 = fla((cx.fp as u64).wrapping_add(48640), 80);
										cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v76, 80);
										break 'b31;
									}
								}
								'b34: {
									v158 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v119, v41, splat(5u32 as u32));
									v159 = bsl_w(v76, v158, v45);
									sta_u32(v147, v76, (lo::<1, 2>(v159)));
									v162 = add64(a3, splat64(8u64 as u64));
									v163 = ib769e8aaef3388b2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, a1, v41);
									if v124 {
										i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, v163);
										v166 = fla((cx.fp as u64).wrapping_add(48640), 80);
										cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v76, 80);
										break 'b34;
									} else {
										i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v120, v163);
										v170 = fla((cx.fp as u64).wrapping_add(48640), 80);
										cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v76, 80);
										break 'b34;
									}
								}
								v173 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v119, v41, splat(6u32 as u32));
								v174 = bsl_w(v76, v173, v46);
								sta_u32(v162, v76, (lo::<1, 2>(v174)));
								v177 = bsl_r(v76, splat(if true { u32::MAX } else { 0 }), v47);
								v178 = orr_r(v43, v76);
								(v127, v128, v129, v130, v131) = (v178, v144, v159, v174, v177);
								break 'b23;
							} else {
								(v127, v128, v129, v130, v131) = (v43, v44, v45, v46, v47);
								break 'b23;
							}
						}
						v132 = bic_r(v57, v127);
						v133 = any(&v132);
						if v133 {
							v180 = i689dccab788118f6(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v132, v19);
							v181 = bsl_r(v132, v180, v41);
							(v40, v41, v42, v43, v44, v45, v46, v47) = (v132, v181, v70, v127, v128, v129, v130, v131);
							continue 'l4;
						} else {
							(v50, v51) = (v127, v131);
							break 'b9;
						}
					}
				} else {
					(v50, v51) = (v43, v47);
					break 'b9;
				}
			} else {
				(v50, v51) = (v43, v47);
				break 'b9;
			}
		}
		v52 = bic_r(v3, v50);
		return bsl_r(v52, splat(if false { u32::MAX } else { 0 }), v51);
	}
}

/// `wv_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idfa923f27bfe9909(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v24: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	'b5: {
		v2 = k;
		v12 = 0u32;
		v24 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v28 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v24 as u32), a3), splat(0u32 as u32))));
		v31 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v28), 1);
		v32 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v31, a4);
		v34 = add64(splat64(a0 as u64), cat_w(v32, R([vdupq_n_u32(0); 1])));
		v35 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v32), 1);
		v36 = ceq_r(v35, splat(6u32 as u32));
		v40 = ceq_r(orr_r(v36, ceq_r(v35, splat(8u32 as u32))), R([vdupq_n_u32(0); 1]));
		v41 = and_r(v2, v40);
		v42 = bic_r(v2, v41);
		v43 = any(&v42);
		if v43 {
			v45 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v32), 1);
			v47 = ceq_r(v45, splat(8u32 as u32));
			v48 = and_r(v42, v47);
			v49 = bsl_r(v48, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
			v50 = orr_r(v41, v48);
			v51 = bic_r(v42, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = i4ce748229fe43cc9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v51, a0, v31);
					v59 = ceq_r(v57, splat(0u32 as u32));
					v60 = and_r(v51, v59);
					v61 = bic_r(v51, v59);
					v62 = any(&v60);
					if v62 {
						v66 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
						v68 = add_r(splat(v66 as u32), mul_r(splat(4u32 as u32), v31));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v60, v68), 1);
						v72 = add_r(v71, splat(44u32 as u32));
						v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v60, v72), 1);
						v78 = v75;
						break 'b8;
					} else {
						v78 = splat(v12 as u32);
						break 'b8;
					}
				}
				'b13: {
					v79 = any(&v61);
					if v79 {
						'b14: {
							v81 = add_r(v32, splat(4u32 as u32));
							v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v81), 1);
							v85 = i64cda75132e2cb7e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v61, a1, v84);
							v86 = bsl_r(v61, v85, splat(4294967295u32 as u32));
							v87 = ceq_r(v86, splat(4294967295u32 as u32));
							v88 = v87;
							v89 = bic_r(v61, v88);
							v90 = any(&v89);
							if v90 {
								v103 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v86), splat(4u32 as u32))));
								v106 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v89, v103), 1);
								v108 = bsl_r(v89, ceq_r(v106, splat(4294967295u32 as u32)), v87);
								v111 = v108;
								break 'b14;
							} else {
								v111 = v87;
								break 'b14;
							}
						}
						v112 = v111;
						v113 = and_r(v61, v112);
						v114 = bsl_r(v113, splat(4294967293u32 as u32), v49);
						v115 = orr_r(v50, v113);
						v116 = bic_r(v61, v115);
						v117 = any(&v116);
						if v117 {
							v122 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v86), splat(4u32 as u32))));
							v125 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v116, v122), 1);
							v126 = bsl_r(v116, v125, v78);
							(v93, v94, v95, v96) = (v115, v126, v114, v86);
							break 'b13;
						} else {
							(v93, v94, v95, v96) = (v115, v78, v114, v86);
							break 'b13;
						}
					} else {
						(v93, v94, v95, v96) = (v50, v78, v49, splat(4294967295u32 as u32));
						break 'b13;
					}
				}
				v97 = bic_r(v51, v93);
				v98 = any(&v97);
				if v98 {
					v129 = ceq_r(v94, splat(4294967295u32 as u32));
					v130 = v129;
					v131 = bic_r(v97, v130);
					v135 = orr_r(v129, cne_r(R(core::array::from_fn(|r| vshlq_u32(v94.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
					v136 = and_r(v97, v135);
					v137 = bsl_r(v136, splat(4294967295u32 as u32), v95);
					v138 = orr_r(v93, v136);
					v139 = bic_r(v97, v138);
					v140 = any(&v139);
					if v140 {
						'b23: {
							v143 = cne_r(v96, splat(4294967295u32 as u32));
							v144 = v143;
							v145 = and_r(v139, v144);
							v146 = any(&v145);
							if v146 {
								v149 = add_r(v32, splat(12u32 as u32));
								v152 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v145, v149), 1);
								v155 = bsl_r(v145, cne_r(and_r(v152, splat(16777216u32 as u32)), splat(0u32 as u32)), v143);
								v158 = v155;
								break 'b23;
							} else {
								v158 = v143;
								break 'b23;
							}
						}
						'b28: {
							v159 = v158;
							v160 = and_r(v139, v159);
							v161 = any(&v160);
							if v161 {
								'b29: {
									v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v96), splat(7u32 as u32))));
									v169 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v160, v166), 1);
									v171 = ceq_r(v169, splat(4294967295u32 as u32));
									v172 = bic_r(v160, v171);
									v173 = any(&v172);
									if v173 {
										v184 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(4u32 as u32))));
										v187 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v172, v184), 1);
										v188 = bsl_r(v172, v187, splat(4294967295u32 as u32));
										v191 = v188;
										break 'b29;
									} else {
										v191 = splat(4294967295u32 as u32);
										break 'b29;
									}
								}
								v192 = ceq_r(v191, splat(4294967295u32 as u32));
								v193 = v192;
								v194 = bic_r(v160, v193);
								v198 = orr_r(v192, cne_r(R(core::array::from_fn(|r| vshlq_u32(v191.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
								v199 = and_r(v160, v198);
								v200 = bsl_r(v199, splat(4294967292u32 as u32), v137);
								v201 = orr_r(v138, v199);
								(v176, v177) = (v201, v200);
								break 'b28;
							} else {
								(v176, v177) = (v138, v137);
								break 'b28;
							}
						}
						v178 = bic_r(v139, v176);
						v179 = any(&v178);
						if v179 {
							v204 = bsl_r(v178, and_r(v94, splat(7)), v177);
							v55 = v204;
							break 'b5;
						} else {
							v55 = v177;
							break 'b5;
						}
					} else {
						v55 = v137;
						break 'b5;
					}
				} else {
					v55 = v95;
					break 'b5;
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v55;
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idfba53acc2e276da(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	v3 = k;
	v9 = (cx.fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v9 as u64) as *mut u8, 176);
	v11 = (cx.fp as u64).wrapping_add(6192);
	(((v11 as u64)) as *mut u32).write_unaligned(a1);
	v13 = (cx.fp as u64).wrapping_add(6196);
	(((v13 as u64)) as *mut u32).write_unaligned(4294967295u32);
	v15 = (cx.fp as u64).wrapping_add(6200);
	(((v15 as u64)) as *mut u32).write_unaligned(a1);
	v17 = (cx.fp as u64).wrapping_add(6188);
	(((v17 as u64)) as *mut u32).write_unaligned(0u32);
	v19 = (cx.fp as u64).wrapping_add(6204);
	(((v19 as u64)) as *mut u32).write_unaligned(2u32);
	v21 = (cx.fp as u64).wrapping_add(6208);
	(((v21 as u64)) as *mut u32).write_unaligned(4294967295u32);
	v23 = (cx.fp as u64).wrapping_add(6212);
	(((v23 as u64)) as *mut u32).write_unaligned(0u32);
	v25 = (cx.fp as u64).wrapping_add(6216);
	(((v25 as u64)) as *mut u32).write_unaligned(0u32);
	v27 = (cx.fp as u64).wrapping_add(6220);
	(((v27 as u64)) as *mut u32).write_unaligned(0u32);
	v29 = (cx.fp as u64).wrapping_add(6224);
	(((v29 as u64)) as *mut u32).write_unaligned(0u32);
	v31 = (cx.fp as u64).wrapping_add(6232);
	(((v31 as u64)) as *mut u64).write_unaligned(0u64);
	v33 = (cx.fp as u64).wrapping_add(6064);
	(((v33 as u64)) as *mut u64).write_unaligned(0u64);
	v35 = (cx.fp as u64).wrapping_add(6184);
	(((v35 as u64)) as *mut u32).write_unaligned(0u32);
	v37 = (cx.fp as u64).wrapping_add(6152);
	(((v37 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v39 = (cx.fp as u64).wrapping_add(6160);
	(((v39 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v41 = (cx.fp as u64).wrapping_add(6168);
	(((v41 as u64)) as *mut u64).write_unaligned(0u64);
	v43 = (cx.fp as u64).wrapping_add(6176);
	(((v43 as u64)) as *mut u64).write_unaligned(0u64);
	v45 = (cx.fp as u64).wrapping_add(17408);
	core::ptr::copy((v9 as u64) as *const u8, (v45 as u64) as *mut u8, 352);
	return ;
}

/// `change_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idff9bc92fca632e2(cx: Cx) {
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
	i418f90ffeb14776d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie003b7ab7d8ab15c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v40: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = ia46d67de8216cac5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v25 = iea9f8c1190a0b266(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v27 = clt_r(v25, v24);
			v28 = bic_r(v0, v27);
			v29 = bsl_r(v28, v25, v24);
			v34 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v36 = clt_r(v29, v34);
			v37 = bic_r(v0, v36);
			v38 = bsl_r(v37, v34, v29);
			v42 = v38;
			break 'b3;
		} else {
			v40 = ie2213edd701bba47(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie02b4facf359568c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v1) & 7] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v32 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v33 = mul_r(a4, v32);
			v34 = ic2f2ba72931e128d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
			v35 = add_r(v33, v34);
			if ((a3 == 0u32)) {
				v40 = v35;
				break 'b5;
			} else {
				v47 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
				v49 = sub_r(v47, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v51 = clt_r(v49, splat(1024u32 as u32));
				v52 = bic_r(v1, v51);
				v53 = bsl_r(v52, splat(1024u32 as u32), v49);
				v54 = ic2f2ba72931e128d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
				v56 = add_r(v35, mul_r(v53, v54));
				v40 = v56;
				break 'b5;
			}
		} else {
			v38 = i9db702c17d04c86a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, v21, a3, a4);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

