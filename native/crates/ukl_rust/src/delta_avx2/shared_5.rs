//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1009fe4913e45fbe(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v40: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v44: u32;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: i64;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: i64;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v207: R<2>;
	let mut v212: R<1>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v230: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v248: R<2>;
	let mut v255: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v244: R<1>;
	let mut v246: R<2>;
	'b3: {
		v2 = k;
		if ((a5 == 0u32)) {
			v40 = a2;
			break 'b3;
		} else {
			'b6: {
				v34 = ceq_r(a3, splat(6u32 as u32));
				v35 = and_r(v2, v34);
				v36 = add64(a1, splat64(16u64 as u64));
				v37 = lda_u64(v36, v35);
				v38 = (a5 == 1u32);
				if v38 {
					v44 = 320u32;
					break 'b6;
				} else {
					v44 = 324u32;
					break 'b6;
				}
			}
			v47 = lda_u32(add64(v37, splat64(((v44 as u64)) as u64)), v35);
			v48 = cat_w(v47, R([vdupq_n_u32(0); 1]));
			v49 = bic_r(v2, v35);
			v50 = any(&v49);
			if v50 {
				'b11: {
					v52 = cle_r(a3, splat(1u32 as u32));
					v53 = (a5 == 2u32);
					v55 = and_r(v52, splat(if v53 { u32::MAX } else { 0 }));
					v56 = and_r(v49, v55);
					v57 = any(&v56);
					if v57 {
						v60 = i49a9dc92c136dc0b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v56, a1, a4);
						v63 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v60, splat(65535u32 as u32))));
						v66 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v56, v63), 1);
						v68 = bsl_w(v56, cat_w(v66, R([vdupq_n_u32(0); 1])), v48);
						v69 = orr_r(v35, v56);
						(v72, v73) = (v69, v68);
						break 'b11;
					} else {
						(v72, v73) = (v35, v48);
						break 'b11;
					}
				}
				v74 = bic_r(v49, v72);
				v75 = any(&v74);
				if v75 {
					'b16: {
						v77 = ceq_r(a3, splat(0u32 as u32));
						v78 = (a5 == 3u32);
						v80 = and_r(v77, splat(if v78 { u32::MAX } else { 0 }));
						v81 = and_r(v74, v80);
						v82 = any(&v81);
						if v82 {
							v85 = add64(a1, splat64(8u64 as u64));
							v86 = lda_u64(v85, v81);
							v87 = add64(a1, splat64(32u64 as u64));
							v88 = lda_u64(v85, v81);
							v89 = ie8b58f086f7d6f11(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v81, v86, v87, v88, a4);
							v91 = bsl_w(v81, cat_w(v89, R([vdupq_n_u32(0); 1])), v73);
							v92 = orr_r(v72, v81);
							(v95, v96) = (v92, v91);
							break 'b16;
						} else {
							(v95, v96) = (v72, v73);
							break 'b16;
						}
					}
					v97 = bic_r(v74, v95);
					v98 = any(&v97);
					if v98 {
						'b21: {
							v102 = and_r(v77, splat(if ((a5 == 4u32)) { u32::MAX } else { 0 }));
							v103 = and_r(v97, v102);
							v104 = any(&v103);
							if v104 {
								v107 = add64(a1, splat64(8u64 as u64));
								v108 = lda_u64(v107, v103);
								v109 = add64(a1, splat64(32u64 as u64));
								v110 = lda_u64(v107, v103);
								v111 = if990ebe7a5f5ab56(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v103, v108, v109, v110, a4);
								v113 = bsl_w(v103, cat_w(v111, R([vdupq_n_u32(0); 1])), v96);
								v114 = orr_r(v95, v103);
								(v117, v118) = (v114, v113);
								break 'b21;
							} else {
								(v117, v118) = (v95, v96);
								break 'b21;
							}
						}
						v119 = bic_r(v97, v117);
						v120 = any(&v119);
						if v120 {
							'b26: {
								v122 = ceq_r(a3, splat(2u32 as u32));
								v123 = ceq_r(a3, splat(3u32 as u32));
								v126 = and_r(orr_r(v122, v123), splat(if v38 { u32::MAX } else { 0 }));
								v127 = and_r(v119, v126);
								v128 = any(&v127);
								if v128 {
									v131 = i8a69e5043aead3f8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v127, a1, a4);
									v133 = ceq_r(v131, splat(4294967295u32 as u32));
									v134 = bic_r(v127, v133);
									v135 = ((-1i64 as i32) as i64);
									v138 = bsl_w(v127, bsl_w(v134, cat_w(v131, R([vdupq_n_u32(0); 1])), splat64(v135 as u64)), v118);
									v139 = orr_r(v117, v127);
									(v142, v143) = (v139, v138);
									break 'b26;
								} else {
									(v142, v143) = (v117, v118);
									break 'b26;
								}
							}
							v144 = bic_r(v119, v142);
							v145 = any(&v144);
							if v145 {
								'b31: {
									v148 = and_r(v122, splat(if v53 { u32::MAX } else { 0 }));
									v149 = and_r(v144, v148);
									v150 = any(&v149);
									if v150 {
										v153 = i49a9dc92c136dc0b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v149, a1, a4);
										v159 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v153, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
										v162 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v149, v159), 1);
										v164 = bsl_w(v149, cat_w(v162, R([vdupq_n_u32(0); 1])), v143);
										v165 = orr_r(v142, v149);
										(v168, v169) = (v165, v164);
										break 'b31;
									} else {
										(v168, v169) = (v142, v143);
										break 'b31;
									}
								}
								v170 = bic_r(v144, v168);
								v171 = any(&v170);
								if v171 {
									'b38: {
										v174 = and_r(v123, splat(if v78 { u32::MAX } else { 0 }));
										v175 = and_r(v170, v174);
										v176 = any(&v175);
										if v176 {
											'b39: {
												v179 = i8a69e5043aead3f8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v175, a1, a4);
												v181 = ceq_r(v179, splat(4294967295u32 as u32));
												v182 = bic_r(v175, v181);
												v183 = ((-1i64 as i32) as i64);
												v184 = any(&v182);
												if v184 {
													v192 = ia24191554d0d3c1b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v182, a1, v179, a4);
													v193 = bsl_w(v182, v192, splat64(v183 as u64));
													v196 = v193;
													break 'b39;
												} else {
													v196 = splat64(v183 as u64);
													break 'b39;
												}
											}
											v197 = bsl_w(v175, v196, v169);
											v198 = orr_r(v168, v175);
											(v187, v188) = (v198, v197);
											break 'b38;
										} else {
											(v187, v188) = (v168, v169);
											break 'b38;
										}
									}
									v189 = bic_r(v170, v187);
									v190 = any(&v189);
									if v190 {
										'b44: {
											v202 = and_r(ceq_r(a3, splat(4u32 as u32)), splat(if v53 { u32::MAX } else { 0 }));
											v203 = and_r(v189, v202);
											v204 = any(&v203);
											if v204 {
												v207 = lda_u64(v36, v203);
												v212 = lda_u32(add64(v207, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v203);
												v214 = bsl_w(v203, cat_w(v212, R([vdupq_n_u32(0); 1])), v188);
												v215 = orr_r(v187, v203);
												(v218, v219) = (v215, v214);
												break 'b44;
											} else {
												(v218, v219) = (v187, v188);
												break 'b44;
											}
										}
										v220 = bic_r(v189, v218);
										v221 = any(&v220);
										if v221 {
											'b51: {
												v225 = and_r(ceq_r(a3, splat(5u32 as u32)), splat(if v53 { u32::MAX } else { 0 }));
												v226 = and_r(v220, v225);
												v227 = any(&v226);
												if v227 {
													v230 = fla((cx.fp as u64).wrapping_add(1536), 8);
													{ let i = words1(iota(0)); stj_u64(v226, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v232 = i6b34ac66fb0db1e6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v226, a1, a4, v230);
													v233 = v232;
													v234 = and_r(v226, v233);
													v235 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
													v236 = bsl_w(v234, v235, v219);
													v237 = orr_r(v218, v234);
													v238 = bic_r(v226, v237);
													v239 = any(&v238);
													if v239 {
														v248 = lda_u64(v36, v238);
														v255 = lda_u32(add64(v248, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v238);
														v257 = bsl_w(v238, cat_w(v255, R([vdupq_n_u32(0); 1])), v236);
														v258 = orr_r(v237, v238);
														(v242, v243) = (v258, v257);
														break 'b51;
													} else {
														(v242, v243) = (v237, v236);
														break 'b51;
													}
												} else {
													(v242, v243) = (v218, v219);
													break 'b51;
												}
											}
											v244 = bic_r(v220, v242);
											v246 = bsl_w(v244, cat_w(a4, R([vdupq_n_u32(0); 1])), v243);
											v40 = v246;
											break 'b3;
										} else {
											v40 = v219;
											break 'b3;
										}
									} else {
										v40 = v188;
										break 'b3;
									}
								} else {
									v40 = v169;
									break 'b3;
								}
							} else {
								v40 = v143;
								break 'b3;
							}
						} else {
							v40 = v118;
							break 'b3;
						}
					} else {
						v40 = v96;
						break 'b3;
					}
				} else {
					v40 = v73;
					break 'b3;
				}
			} else {
				v40 = v48;
				break 'b3;
			}
		}
	}
	return v40;
}

/// `sk_clear_form`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i100ab5ef4cb30618(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<1>, a5: u32) {
	let mut v1: R<1>;
	let mut v23: u8;
	let mut v24: u32;
	let mut v27: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v44: u64;
	let mut v58: bool;
	let mut v51: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: u64;
	let mut v73: R<1>;
	'b3: {
		v1 = k;
		if ((a3.wrapping_sub(a2) >= 2u32)) {
			v23 = (((a1.wrapping_add(((a2.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
			v24 = (v23 as u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = 4294967295u32;
			break 'b3;
		}
	}
	'b7: {
		if ((v27 == 1u32)) {
			(v34, v35) = (v1, a4);
			'l6: loop {
				v36 = any(&v34);
				if v36 {
					v39 = clt_r(v35, splat(4096u32 as u32));
					v40 = and_r(v34, v39);
					v41 = any(&v40);
					if v41 {
						v44 = a0.wrapping_add(2384u64);
						{ let i = words1(v35); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						if v41 {
							v51 = add_r(v35, splat(a5 as u32));
							(v34, v35) = (v40, v51);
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
	if ((v27 == 3u32)) {
		(v56, v57) = (v1, a4);
		'l14: loop {
			v58 = any(&v56);
			if v58 {
				v61 = clt_r(v57, splat(8192u32 as u32));
				v62 = and_r(v56, v61);
				v63 = any(&v62);
				if v63 {
					v66 = a0.wrapping_add(51536u64);
					{ let i = words1(v57); stj_u32(v62, splat(0u32 as u32), |j| ((0u64.wrapping_add((v66 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v63 {
						v73 = add_r(v57, splat(a5 as u32));
						(v56, v57) = (v62, v73);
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
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i100d67d1fa0827ac(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v33: u64;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		(((a0.wrapping_add(((v14.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *mut i64).write_unaligned((l64(a3)[last(&v0)] as i64));
		return ;
	} else {
		v33 = a0.wrapping_add(((v14.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64)));
		(((v33 as u64)) as *mut i32).write_unaligned((words1((lo::<1, 2>(a3)))[last(&v0)] as i32));
		return ;
	}
}

/// `merge_sort_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i101caf3a07a6c605(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v143 = ia97218822e3d48a8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `wv_own_set_chain`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1039ab845952f02a(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	'b3: {
		v3 = k;
		v21 = add64(a0, splat64(192u64 as u64));
		v22 = lda_u64(v21, v3);
		v23 = lda_u64(v21, v3);
		v25 = lda_u32(add64(a0, splat64(200u64 as u64)), v3);
		v27 = lda_u32(add64(v23, splat64(324u64 as u64)), v3);
		v34 = lda_u32(add64(v22, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v27, v25), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v3);
		v35 = add64(a0, splat64(176u64 as u64));
		v36 = lda_u64(v35, v3);
		v37 = lda_u64(v35, v3);
		v38 = lda_u64(v35, v3);
		v40 = lda_u32(add64(v38, splat64(488u64 as u64)), v3);
		v45 = lda_u32(add64(v38, cat_w(add_r(v40, mul_r(splat(4u32 as u32), v34)), R([vdupq_n_u32(0); 1]))), v3);
		v49 = lda_u32(add64(v37, cat_w(add_r(v45, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		v50 = i0f7e21ef9d62801b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v3, v36, v34, v49);
		v51 = lda_u64(v35, v3);
		v54 = lda_u32(add64(v51, cat_w(v50, R([vdupq_n_u32(0); 1]))), v3);
		v55 = cne_r(v54, splat(6u32 as u32));
		v56 = v55;
		v57 = bic_r(v3, v56);
		v58 = any(&v57);
		if v58 {
			v60 = lda_u64(v35, v57);
			v64 = lda_u32(add64(v60, cat_w(add_r(v50, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v57);
			v67 = bsl_r(v57, cne_r(and_r(v64, splat(16777216u32 as u32)), splat(0u32 as u32)), v55);
			v70 = v67;
			break 'b3;
		} else {
			v70 = v55;
			break 'b3;
		}
	}
	'b8: {
		v71 = v70;
		v72 = and_r(v3, v71);
		v73 = bic_r(v3, v72);
		v74 = any(&v73);
		if v74 {
			'b9: {
				v76 = add64(a0, splat64(184u64 as u64));
				v77 = lda_u64(v76, v73);
				v78 = lda_u64(v35, v73);
				v82 = lda_u32(add64(v78, cat_w(add_r(v50, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v73);
				v83 = i92c052fe3f2ba9fb(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v73, v77, v82);
				v85 = ceq_r(v83, splat(4294967295u32 as u32));
				v86 = bic_r(v73, v85);
				v87 = any(&v86);
				if v87 {
					v92 = lda_u64(v76, v86);
					v94 = if33de97233b9c8d7(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v86, v92, add64(a0, splat64(208u64 as u64)), v83);
					v95 = bsl_r(v86, v94, splat(4294967295u32 as u32));
					v98 = v95;
					break 'b9;
				} else {
					v98 = splat(4294967295u32 as u32);
					break 'b9;
				}
			}
			'b12: {
				v99 = cne_r(v98, splat(4294967295u32 as u32));
				v100 = v99;
				v101 = and_r(v73, v100);
				v102 = any(&v101);
				if v102 {
					v104 = lda_u64(v76, v101);
					v106 = lda_u32(add64(a0, splat64(236u64 as u64)), v101);
					v108 = add_r(mul_r(v106, splat(8u32 as u32)), v98);
					v110 = lda_u32(add64(v104, splat64(324u64 as u64)), v101);
					v116 = lda_u32(add64(v104, cat_w(add_r(add_r(v110, mul_r(splat(128u32 as u32), v108)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v101);
					v118 = bsl_r(v101, cne_r(v116, splat(0u32 as u32)), v99);
					v121 = v118;
					break 'b12;
				} else {
					v121 = v99;
					break 'b12;
				}
			}
			v122 = bsl_r(v73, v121, splat(if false { u32::MAX } else { 0 }));
			v90 = v122;
			break 'b8;
		} else {
			v90 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v90;
}

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1050c4788d84c818(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v17: R<1>;
	let mut v50: u32;
	let mut v52: R<1>;
	let mut v66: i64;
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
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v113: u32;
	let mut v114: bool;
	let mut v128: R<1>;
	let mut v125: u32;
	let mut v126: bool;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: u32;
	let mut v141: R<1>;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v142: R<1>;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v191: u64;
	let mut v192: u64;
	let mut v162: bool;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v172: i64;
	let mut v173: R<2>;
	let mut v175: u32;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v231: R<1>;
	let mut v232: u32;
	let mut v233: R<1>;
	let mut v241: R<1>;
	let mut v238: u32;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v207: u64;
	let mut v208: u64;
	let mut v209: u64;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v262: u64;
	let mut v264: u64;
	let mut v266: u64;
	let mut v268: u64;
	let mut v269: u32;
	let mut v274: u32;
	let mut v216: u32;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v288: u32;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: R<1>;
	let mut v222: u32;
	let mut v254: u32;
	let mut v277: R<1>;
	let mut v278: u32;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v281: u32;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v301: R<1>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v338: u32;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v320: u32;
	let mut v322: u32;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v341: u32;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v326: u32;
	let mut v351: u32;
	let mut v353: u32;
	let mut v355: u64;
	let mut v356: u32;
	let mut v365: u32;
	let mut v363: u32;
	let mut v369: u32;
	let mut v372: u32;
	let mut v373: u64;
	let mut v374: u64;
	let mut v375: u64;
	let mut v377: u64;
	let mut v378: u32;
	let mut v382: bool;
	let mut v386: u32;
	let mut v387: u32;
	let mut v393: u32;
	let mut v398: bool;
	let mut v406: u64;
	let mut v408: u32;
	let mut v410: R<1>;
	let mut v411: u32;
	let mut v412: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v652: u64;
	let mut v653: u64;
	let mut v438: R<1>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<2>;
	let mut v461: R<1>;
	let mut v462: R<2>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<2>;
	let mut v484: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v501: R<1>;
	let mut v502: u32;
	let mut v503: bool;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v511: u64;
	let mut v512: u64;
	let mut v513: u32;
	let mut v522: u32;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v576: R<1>;
	let mut v577: u32;
	let mut v565: R<1>;
	let mut v567: R<1>;
	let mut v568: R<2>;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v529: u32;
	let mut v580: R<2>;
	let mut v582: u64;
	let mut v585: R<1>;
	let mut v586: bool;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v593: R<1>;
	let mut v597: bool;
	let mut v644: u32;
	let mut v601: u32;
	let mut v609: R<1>;
	let mut v610: u32;
	let mut v611: R<1>;
	let mut v612: u32;
	let mut v613: R<1>;
	let mut v615: R<2>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v621: R<1>;
	let mut v622: bool;
	let mut v624: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v633: u32;
	v17 = k;
	v50 = 0u32;
	v52 = R([vdupq_n_u32(0); 1]);
	v66 = 0i64;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(8704);
	v77 = (cx.fp as u64).wrapping_add(14336);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, a29);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v102 = a29.wrapping_sub(v86);
			v104 = ceq_r(a30, splat(0u32 as u32));
			v105 = and_r(v17, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v108 = a27.wrapping_add(0u64);
					v113 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v114 = (v102 >= v113);
					if v114 {
						v128 = splat(if v114 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v125 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v126 = (v125 != 0u32);
							if v126 {
								v141 = splat(if v126 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v137 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v139 = bsl_r(v105, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
								v141 = v139;
								break 'b13;
							}
						}
						v142 = bsl_r(v105, v141, splat(if v114 { u32::MAX } else { 0 }));
						v128 = v142;
						break 'b8;
					}
				}
				v129 = v128;
				v130 = bic_r(v105, v129);
				v132 = (words1(bsl_r(v130, splat(0u32 as u32), splat(1u32 as u32)))[first(&v105) & 7] as u32);
				(((v108 as u64)) as *mut u32).write_unaligned(v132);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v118 = a27.wrapping_add(0u64);
		v119 = (((v118 as u64)) as *const u32).read_unaligned();
		v120 = (v119 != 0u32);
		if v120 {
			return ;
		} else {
			v146 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v147 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v146);
			v149 = (((v147.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v149 != 18446744073709551615u64)) {
				return ;
			} else {
				'b20: {
					v154 = (((v90.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v155 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v154);
					v157 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v158 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v157);
					if v106 {
						if v106 {
							v191 = v158.wrapping_add(328u64);
							v192 = (((v191 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v192 as u32)))) {
								(v164, v165, v166, v167) = (0u32, splat64(v66 as u64), splat(v50 as u32), splat(v50 as u32));
								'l25: loop {
									'b32: {
										v172 = (((v158.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v164)) as u64))) as u64)) as *const i64).read_unaligned();
										v173 = bsl_w(v105, splat64(v172 as u64), v165);
										v175 = (words1((lo::<1, 2>(v173)))[first(&v105) & 7] as u32);
										v176 = fla((cx.fp as u64).wrapping_add(30208), 16);
										zrob((cx.fp as u64).wrapping_add(30208), &v105, 16);
										{ let i = words1(iota(0)); stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v179 = fla((cx.fp as u64).wrapping_add(30212), 16);
										{ let i = words1(iota(0)); stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30212)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v181 = fla((cx.fp as u64).wrapping_add(30216), 16);
										{ let i = words1(iota(0)); stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v183 = fla((cx.fp as u64).wrapping_add(30220), 16);
										{ let i = words1(iota(0)); stj_u32(v105, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30220)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v185 = (l64(v176)[first(&v105) & 7] as u64);
										v186 = i1c7243f7690ec0d3(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v105, v155, v175, 0u32, v185);
										v187 = bsl_r(v105, splat(v186 as u32), v166);
										v188 = v186;
										if ((v188 == 4294967295u32)) {
											break 'b32;
										} else {
											if v106 {
												(((v155.wrapping_add(((v188 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
												v207 = v155.wrapping_add(((v188.wrapping_add(8u32) as u64)));
												v208 = v155.wrapping_add(376u64);
												v209 = (((v208 as u64)) as *const u64).read_unaligned();
												(((v207 as u64)) as *mut u32).write_unaligned(((v209 as u32)));
												(((v208 as u64)) as *mut u64).write_unaligned(((v188 as u64)));
												break 'b32;
											} else {
												break 'b32;
											}
										}
									}
									if v106 {
										v216 = v164.wrapping_add(1u32);
										if v106 {
											v219 = (((v191 as u64)) as *const u64).read_unaligned();
											v220 = (v219 as u32);
											v221 = bsl_r(v105, splat(v220 as u32), v167);
											v222 = v220;
											if ((v216 < v222)) {
												(v164, v165, v166, v167) = (v216, v173, v187, v221);
												continue 'l25;
											} else {
												break 'b20;
											}
										} else {
											break 'b20;
										}
									} else {
										break 'b20;
									}
								}
							} else {
								break 'b20;
							}
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				}
				v162 = any(&v17);
				if v162 {
					'b31: {
						if v162 {
							(v231, v232, v233) = (v17, 0u32, v52);
							'l30: loop {
								'b41: {
									v238 = (((base_on(&v231, (v147.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v232)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v238 == 4294967295u32)) {
										v247 = orr_r(v233, v231);
										v250 = v247;
										break 'b41;
									} else {
										v250 = v233;
										break 'b41;
									}
								}
								v251 = bic_r(v231, v250);
								v252 = any(&v251);
								if v252 {
									v254 = v232.wrapping_add(1u32);
									if v252 {
										if ((v254 < 8u32)) {
											(v231, v232, v233) = (v251, v254, v250);
											continue 'l30;
										} else {
											v241 = v250;
											break 'b31;
										}
									} else {
										v241 = v250;
										break 'b31;
									}
								} else {
									v241 = v250;
									break 'b31;
								}
							}
						} else {
							v241 = v52;
							break 'b31;
						}
					}
					v242 = bic_r(v17, v241);
					v243 = any(&v242);
					if v243 {
						'b50: {
							v262 = (cx.fp as u64).wrapping_add(29696);
							core::ptr::copy((v76 as u64) as *const u8, (v262 as u64) as *mut u8, 176);
							v264 = (((v93 as u64)) as *const u64).read_unaligned();
							v266 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v242, v262, ((v264 as u32)));
							v268 = (((v266.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v269 = (v268 as u32);
							v274 = (((v147.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v269)) as u64))) as u64)) as *const u32).read_unaligned();
							if v243 {
								if ((0u32 < v269)) {
									(v277, v278, v279, v280, v281) = (v242, 0u32, splat64(v66 as u64), splat(v50 as u32), 0u32);
									'l55: loop {
										'b63: {
											v282 = add_r(splat(v278 as u32), a30);
											v283 = clt_r(v282, splat(v269 as u32));
											v284 = v283;
											v285 = and_r(v277, v284);
											v286 = any(&v285);
											if v286 {
												v301 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v282), splat(0u32 as u32))));
												v304 = ld_u64((0u64.wrapping_add((v266 as u64))) as *const u8, ix_on(v285, v301), 1);
												v306 = bsl_w(v285, v304, v279);
												v308 = i3d41df3ed348ff30(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v285, v155, (lo::<1, 2>(v306)));
												v310 = bsl_r(v285, ceq_r(v308, splat(4294967295u32 as u32)), v283);
												(v313, v314) = (v310, v306);
												break 'b63;
											} else {
												(v313, v314) = (v283, v279);
												break 'b63;
											}
										}
										v315 = v313;
										v316 = and_r(v277, v315);
										v317 = bic_r(v277, v315);
										v319 = bsl_r(v317, splat(0u32 as u32), bsl_r(v316, splat(1u32 as u32), v280));
										v320 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v277, v319, a30, a31, a27);
										v322 = if any(&v277) { v281.wrapping_add(v320) } else { v281 };
										v323 = bic_r(v277, v241);
										v324 = any(&v323);
										if v324 {
											v326 = v278.wrapping_add(a31);
											if v324 {
												if ((v326 < v269)) {
													(v277, v278, v279, v280, v281) = (v323, v326, v314, v319, v322);
													continue 'l55;
												} else {
													v288 = v322;
													break 'b50;
												}
											} else {
												v288 = v322;
												break 'b50;
											}
										} else {
											v288 = v322;
											break 'b50;
										}
									}
								} else {
									v288 = 0u32;
									break 'b50;
								}
							} else {
								v288 = 0u32;
								break 'b50;
							}
						}
						'b62: {
							v289 = bic_r(v242, v241);
							v290 = and_r(v289, v104);
							v291 = any(&v290);
							if v291 {
								(((v118 as u64)) as *mut u32).write_unaligned(v288);
								break 'b62;
							} else {
								break 'b62;
							}
						}
						'b68: {
							v338 = (((base_on(&v289, (v118 as u64)) as u64)) as *const u32).read_unaligned();
							if v291 {
								v341 = ifec69eacf7d8a035(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v290, v155, v338);
								v342 = bsl_r(v290, splat(v341 as u32), splat(0u32 as u32));
								v345 = v342;
								break 'b68;
							} else {
								v345 = splat(0u32 as u32);
								break 'b68;
							}
						}
						'b75: {
							if v291 {
								(((v118 as u64)) as *mut u32).write_unaligned((words1(v345)[last(&v290)] as u32));
								break 'b75;
							} else {
								break 'b75;
							}
						}
						'b78: {
							v351 = (((base_on(&v289, (v118 as u64)) as u64)) as *const u32).read_unaligned();
							v353 = i34998fc7a8e75290(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v289, v155, v338);
							v355 = (((base_on(&v289, (v155.wrapping_add(360u64) as u64)) as u64)) as *const u64).read_unaligned();
							v356 = (v355 as u32);
							if ((v356 == 0u32)) {
								v365 = 0u32;
								break 'b78;
							} else {
								v363 = (((base_on(&v289, (v155.wrapping_add(((v356.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v365 = v363;
								break 'b78;
							}
						}
						'b81: {
							if ((v353 != v365)) {
								v369 = 32u32.wrapping_add(4u32.wrapping_mul(v353));
								v372 = v369;
								break 'b81;
							} else {
								v372 = 0u32;
								break 'b81;
							}
						}
						'b84: {
							v373 = v155.wrapping_add(352u64);
							v374 = (((base_on(&v289, (v373 as u64)) as u64)) as *const u64).read_unaligned();
							v375 = 384u64.wrapping_add(v374);
							v377 = v375.wrapping_add(((v372 as u64)));
							v378 = v338.wrapping_sub(v351);
							v382 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v289, v101, 12u32, v377.wrapping_add((((v378 as u64)).wrapping_mul(64u64))));
							if v382 {
								v386 = 1u32;
								break 'b84;
							} else {
								v386 = 0u32;
								break 'b84;
							}
						}
						'b87: {
							v387 = ie50a4205d2621137(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v289, v386, a30, a31, a27);
							if v291 {
								(((v118 as u64)) as *mut u32).write_unaligned(v387);
								break 'b87;
							} else {
								break 'b87;
							}
						}
						v393 = (((base_on(&v289, (v118 as u64)) as u64)) as *const u32).read_unaligned();
						if ((v393 == 0u32)) {
							return ;
						} else {
							v398 = any(&v289);
							if v398 {
								'b94: {
									if ((v372 != 0u32)) {
										ibcb25e30945c8ec0(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v289, v155, v353, a30, a31);
										break 'b94;
									} else {
										break 'b94;
									}
								}
								'b99: {
									v406 = (((v373 as u64)) as *const u64).read_unaligned();
									v408 = 384u32.wrapping_add(((v406 as u32)));
									if v398 {
										if ((0u32 < v269)) {
											(v410, v411, v412, v413, v414, v415, v416, v417, v418, v419) = (v289, 0u32, splat64(v66 as u64), splat(v50 as u32), splat(0u32 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(0u32 as u32));
											'l100: loop {
												'b107: {
													v420 = add_r(splat(v411 as u32), a30);
													v421 = clt_r(v420, splat(v269 as u32));
													v422 = v421;
													v423 = and_r(v410, v422);
													v424 = any(&v423);
													if v424 {
														v438 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v420), splat(0u32 as u32))));
														v441 = ld_u64((0u64.wrapping_add((v266 as u64))) as *const u8, ix_on(v423, v438), 1);
														v443 = bsl_w(v423, v441, v412);
														v445 = bsl_r(v423, (lo::<1, 2>(v443)), splat(0u32 as u32));
														v446 = i3d41df3ed348ff30(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v423, v155, v445);
														v447 = bsl_r(v423, v446, splat(4294967295u32 as u32));
														v449 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v420));
														v452 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v423, v449), 1);
														v453 = bsl_r(v423, v452, splat(0u32 as u32));
														(v456, v457, v458, v459) = (v447, v453, v445, v443);
														break 'b107;
													} else {
														(v456, v457, v458, v459) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v412);
														break 'b107;
													}
												}
												'b111: {
													v461 = and_r(v421, ceq_r(v456, splat(4294967295u32 as u32)));
													v462 = fla((cx.fp as u64).wrapping_add(26624), 8);
													v463 = v461;
													v464 = and_r(v410, v463);
													v465 = bic_r(v410, v463);
													v467 = bsl_r(v465, splat(0u32 as u32), bsl_r(v464, splat(1u32 as u32), v413));
													v468 = fla((cx.fp as u64).wrapping_add(26880), 8);
													ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v410, v467, a30, a31, a27);
													v470 = fla((cx.fp as u64).wrapping_add(32768), 8);
													cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(32768), &v410, 8);
													cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(26880), &v410, 8);
													v473 = fla((cx.fp as u64).wrapping_add(27136), 8);
													v474 = fla((cx.fp as u64).wrapping_add(27392), 8);
													ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v410, v457, a30, a31, a27);
													cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(32768), &v410, 8);
													cpyb((cx.fp as u64).wrapping_add(27136), (cx.fp as u64).wrapping_add(27392), &v410, 8);
													v479 = clt_r(v414, splat(v351 as u32));
													v480 = and_r(v410, v479);
													v481 = bic_r(v410, v479);
													v482 = sub_r(splat(v351 as u32), v414);
													v483 = fla((cx.fp as u64).wrapping_add(26628), 8);
													v484 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v486 = clt_r(v482, v484);
													v487 = and_r(v480, v486);
													v488 = bic_r(v480, v486);
													v489 = bsl_r(v487, v482, v415);
													v490 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v491 = bsl_r(v488, v490, v489);
													v493 = bsl_r(v481, splat(0u32 as u32), bsl_r(v480, v491, v416));
													v494 = and_r(v410, v104);
													v495 = any(&v494);
													if v495 {
														(v501, v502) = (v494, 0u32);
														'l110: loop {
															v503 = any(&v501);
															if v503 {
																v506 = clt_r(splat(v502 as u32), v493);
																v507 = and_r(v501, v506);
																v508 = any(&v507);
																if v508 {
																	v511 = v155.wrapping_add(376u64);
																	v512 = (((v511 as u64)) as *const u64).read_unaligned();
																	v513 = (v512 as u32);
																	(((a28.wrapping_add((((1u32.wrapping_add(v502) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v513);
																	v522 = (((v155.wrapping_add(((v513.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(((v511 as u64)) as *mut u64).write_unaligned(((v522 as u64)));
																	v525 = bic_r(v507, v241);
																	v526 = any(&v525);
																	if v526 {
																		v529 = v502.wrapping_add(1u32);
																		(v501, v502) = (v525, v529);
																		continue 'l110;
																	} else {
																		break 'b111;
																	}
																} else {
																	break 'b111;
																}
															} else {
																break 'b111;
															}
														}
													} else {
														break 'b111;
													}
												}
												'b120: {
													if v424 {
														'b124: {
															v532 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v533 = add_r(v414, v532);
															v535 = cne_r(v456, splat(4294967295u32 as u32));
															v536 = and_r(v423, v535);
															v537 = bic_r(v423, v535);
															v538 = bsl_r(v536, v456, v417);
															v540 = clt_r(v533, splat(v351 as u32));
															v541 = and_r(v537, v540);
															v542 = bic_r(v537, v540);
															v543 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v544 = add_r(splat(1u32 as u32), v543);
															v548 = ld_u32(base_on(&v541, 0u64.wrapping_add((a28 as u64))), ix_on(v541, v544), 4);
															v549 = bsl_r(v541, v548, v418);
															v553 = bsl_r(v542, add_r(splat(v408 as u32), mul_r(sub_r(v533, splat(v351 as u32)), splat(64u32 as u32))), v549);
															v554 = bsl_r(v537, v553, v538);
															v555 = ld_u32(((cx.fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v556 = add_r(v419, v555);
															v557 = add_r(v554, splat(4u32 as u32));
															{ let i = words1(v557); stj_u32(v423, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v424 {
																(v576, v577) = (v423, 0u32);
																'l123: loop {
																	v580 = add64(add64(splat64(v155 as u64), cat_w(v554, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	v582 = (2u32.wrapping_mul(v577) as u64);
																	{ let i = words1(v554); stj_u16(v576, splat(0u16 as u32), |j| ((0u64.wrapping_add((v155 as u64)).wrapping_add(8u64).wrapping_add((v582 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v585 = bic_r(v576, v241);
																	v586 = any(&v585);
																	if v586 {
																		v601 = v577.wrapping_add(1u32);
																		if v586 {
																			if ((v601 < 4u32)) {
																				(v576, v577) = (v585, v601);
																				continue 'l123;
																			} else {
																				break 'b124;
																			}
																		} else {
																			break 'b124;
																		}
																	} else {
																		break 'b124;
																	}
																}
															} else {
																break 'b124;
															}
														}
														'b136: {
															v588 = bic_r(v423, v241);
															v589 = add_r(v554, splat(24u32 as u32));
															{ let i = words1(v589); stj_u32(v588, splat(8u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v593 = add_r(v554, splat(28u32 as u32));
															{ let i = words1(v593); stj_u32(v588, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v597 = any(&v588);
															if v597 {
																(v609, v610) = (v588, 0u32);
																'l135: loop {
																	v611 = add_r(v554, splat(32u32 as u32));
																	v612 = 4u32.wrapping_mul(v610);
																	v613 = add_r(v611, splat(v612 as u32));
																	v615 = add64(splat64(v155 as u64), cat_w(v613, R([vdupq_n_u32(0); 1])));
																	v617 = id7411fc8424e9b80(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v609, v147, v269, v274, add_r(v556, v457), v610);
																	v618 = id7411fc8424e9b80(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v609, v147, v269, v274, v556, v610);
																	{ let i = words1(v613); stj_u32(v609, sub_r(v617, v618), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v621 = bic_r(v609, v241);
																	v622 = any(&v621);
																	if v622 {
																		v633 = v610.wrapping_add(1u32);
																		if v622 {
																			if ((v633 < 8u32)) {
																				(v609, v610) = (v621, v633);
																				continue 'l135;
																			} else {
																				break 'b136;
																			}
																		} else {
																			break 'b136;
																		}
																	} else {
																		break 'b136;
																	}
																}
															} else {
																break 'b136;
															}
														}
														v624 = bic_r(v588, v241);
														{ let i = words1(v554); stj_u32(v624, v458, |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v628 = and_r(v624, v463);
														v629 = any(&v628);
														if v629 {
															ib87656e119cfe087(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v628, v155, v554);
															(v563, v564) = (v554, v553);
															break 'b120;
														} else {
															(v563, v564) = (v554, v553);
															break 'b120;
														}
													} else {
														(v563, v564) = (v417, v418);
														break 'b120;
													}
												}
												v565 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
												v567 = bsl_r(v410, add_r(v414, v565), v414);
												v568 = fla((cx.fp as u64).wrapping_add(27140), 8);
												v569 = ld_u32(((cx.fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
												v571 = bsl_r(v410, add_r(v419, v569), v419);
												v573 = bic_r(v410, v241);
												v574 = any(&v573);
												if v574 {
													v644 = v411.wrapping_add(a31);
													if v574 {
														if ((v644 < v269)) {
															(v410, v411, v412, v413, v414, v415, v416, v417, v418, v419) = (v573, v644, v459, v467, v567, v491, v493, v563, v564, v571);
															continue 'l100;
														} else {
															break 'b99;
														}
													} else {
														break 'b99;
													}
												} else {
													break 'b99;
												}
											}
										} else {
											break 'b99;
										}
									} else {
										break 'b99;
									}
								}
								v426 = bic_r(v289, v241);
								v427 = and_r(v426, v104);
								v428 = any(&v427);
								if v428 {
									v652 = v155.wrapping_add(368u64);
									v653 = (((v652 as u64)) as *const u64).read_unaligned();
									(((v652 as u64)) as *mut u64).write_unaligned(v653.wrapping_add(((v338 as u64))));
									if ((v338 > v351)) {
										(((v373 as u64)) as *mut u64).write_unaligned(((v408.wrapping_add(v378.wrapping_mul(64u32)).wrapping_sub(384u32) as u64)));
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
					} else {
						return ;
					}
				} else {
					return ;
				}
			}
		}
	}
}

/// `wave_gate_pick_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1099ff110ba00678(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v143 = i0d91deb64c5526a3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `named_blocks_named_blocks_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10feaabc6e80c3d3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
	let mut v38: u32;
	let mut v50: i64;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v108: R<1>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: u32;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u32;
	let mut v122: R<1>;
	let mut v138: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v159: u32;
	let mut v160: R<1>;
	let mut v161: u32;
	let mut v162: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v206: bool;
	let mut v208: u32;
	let mut v209: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v217: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: u64;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v232: R<1>;
	let mut v238: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: u64;
	let mut v251: u32;
	let mut v252: R<2>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v262: R<1>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v240: u32;
	let mut v276: u32;
	v6 = k;
	v38 = 0u32;
	v50 = 0i64;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(8704);
	v57 = (cx.fp as u64).wrapping_add(14336);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, a5, a3, a29);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = a29.wrapping_sub(v66);
			v84 = ceq_r(a30, splat(0u32 as u32));
			v85 = and_r(v6, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v88 = a27.wrapping_add(0u64);
					v93 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v94 = (v82 >= v93);
					if v94 {
						v108 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v105 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v106 = (v105 != 0u32);
							if v106 {
								v121 = splat(if v106 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v117 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v119 = bsl_r(v85, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
								v121 = v119;
								break 'b13;
							}
						}
						v122 = bsl_r(v85, v121, splat(if v94 { u32::MAX } else { 0 }));
						v108 = v122;
						break 'b8;
					}
				}
				v109 = v108;
				v110 = bic_r(v85, v109);
				v112 = (words1(bsl_r(v110, splat(0u32 as u32), splat(1u32 as u32)))[first(&v85) & 7] as u32);
				(((v88 as u64)) as *mut u32).write_unaligned(v112);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v99 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v100 = (v99 != 0u32);
		if v100 {
			return ;
		} else {
			'b17: {
				v125 = (cx.fp as u64).wrapping_add(20992);
				core::ptr::copy((v73 as u64) as *const u8, (v125 as u64) as *mut u8, 40);
				v128 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v56, v128);
				v131 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v56, v131);
				v133 = (((v125 as u64)) as *const u64).read_unaligned();
				v134 = (v133 as u32);
				v135 = id110e1a5906b0abf(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v56, v134);
				if ((0u32 < v135)) {
					(v138, v139, v140, v141, v142) = (0u32, splat(v38 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(v50 as u64));
					'l16: loop {
						'b20: {
							v143 = add_r(splat(v138 as u32), a30);
							v144 = fla((cx.fp as u64).wrapping_add(24320), 12);
							zrob((cx.fp as u64).wrapping_add(24320), &v6, 12);
							{ let i = words1(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(24320)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v147 = fla((cx.fp as u64).wrapping_add(24324), 12);
							{ let i = words1(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(24324)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v149 = fla((cx.fp as u64).wrapping_add(24328), 12);
							{ let i = words1(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(24328)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
							v151 = clt_r(v143, splat(v135 as u32));
							v152 = v151;
							v153 = and_r(v6, v152);
							v154 = any(&v153);
							if v154 {
								v166 = iec7209e79656b63b(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v153, v56, v134, v143);
								v167 = bsl_r(v153, v166, v151);
								v170 = v167;
								break 'b20;
							} else {
								v170 = v151;
								break 'b20;
							}
						}
						'b23: {
							v171 = v170;
							v172 = and_r(v6, v171);
							v173 = any(&v172);
							if v173 {
								v175 = i5fd7d0642151ed41(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v172, v56, v125, v143, v144);
								v176 = bsl_r(v172, v175, splat(0u32 as u32));
								v179 = v176;
								break 'b23;
							} else {
								v179 = splat(0u32 as u32);
								break 'b23;
							}
						}
						'b27: {
							v180 = and_r(v179, splat(1u32 as u32));
							v183 = add_r(v180, and_r(R(core::array::from_fn(|r| vshlq_u32(v179.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v186 = add_r(v183, and_r(R(core::array::from_fn(|r| vshlq_u32(v179.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v189 = and_r(v170, cne_r(and_r(v179, splat(3u32 as u32)), splat(3u32 as u32)));
							v190 = fla((cx.fp as u64).wrapping_add(25856), 8);
							v191 = fla((cx.fp as u64).wrapping_add(26112), 8);
							ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v186, a30, a31, a27);
							v193 = fla((cx.fp as u64).wrapping_add(31232), 8);
							cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(31232), &v6, 8);
							cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(26112), &v6, 8);
							v196 = fla((cx.fp as u64).wrapping_add(26368), 8);
							v197 = v189;
							v198 = and_r(v6, v197);
							v199 = bic_r(v6, v197);
							v201 = bsl_r(v199, splat(0u32 as u32), bsl_r(v198, splat(1u32 as u32), v139));
							v202 = fla((cx.fp as u64).wrapping_add(26624), 8);
							ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v201, a30, a31, a27);
							cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(31232), &v6, 8);
							cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(26624), &v6, 8);
							v206 = any(&v6);
							if v206 {
								(v208, v209) = (0u32, splat(0u32 as u32));
								'l26: loop {
									'b32: {
										v213 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v179.0[r], vdupq_n_s32(-(((v208 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
										v214 = and_r(v6, v213);
										v215 = any(&v214);
										if v215 {
											v221 = ld_u32(((cx.fp as u64).wrapping_add(25856)) as *const u8, iota(0), 8);
											v222 = add_r(v140, v221);
											v224 = bsl_r(v214, add_r(v209, splat(1u32 as u32)), v209);
											v225 = add_r(v222, v209);
											v227 = ((v208 as u64)).wrapping_mul(4u64);
											v229 = ld_u32(((cx.fp as u64).wrapping_add(24320).wrapping_add((v227 as u64))) as *const u8, iota(0), 12);
											v230 = cat_w(v229, R([vdupq_n_u32(0); 1]));
											v232 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v225));
											{ let i = words1(v232); stj_u64(v214, v230, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v238 = v224;
											break 'b32;
										} else {
											v238 = v209;
											break 'b32;
										}
									}
									if v206 {
										v240 = v208.wrapping_add(1u32);
										if v206 {
											if ((v240 < 3u32)) {
												(v208, v209) = (v240, v238);
												continue 'l26;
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
						}
						'b33: {
							v217 = any(&v198);
							if v217 {
								v248 = ld_u32(((cx.fp as u64).wrapping_add(26368)) as *const u8, iota(0), 8);
								v249 = add_r(v141, v248);
								v250 = (cx.fp as u64).wrapping_add(21012);
								v251 = (((v250 as u64)) as *const u32).read_unaligned();
								v252 = fla((cx.fp as u64).wrapping_add(28160), 176);
								cpy(at((cx.fp as u64).wrapping_add(28160), iota(0), 176), [(v56 as u64); 8], &v198, 176);
								v254 = ifd74ffb30fe17fb6(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v198, v252, splat(v134 as u32), v143);
								v255 = fla((cx.fp as u64).wrapping_add(34560), 80);
								i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v198, v252, v254);
								v257 = fla((cx.fp as u64).wrapping_add(46592), 80);
								cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(46592), &v198, 80);
								v259 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v198, v255, v143, splat(v251 as u32));
								v260 = bsl_w(v198, v259, v142);
								v262 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v249));
								{ let i = words1(v262); stj_u64(v198, v260, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v268 = v260;
								break 'b33;
							} else {
								v268 = v142;
								break 'b33;
							}
						}
						v269 = fla((cx.fp as u64).wrapping_add(25860), 8);
						v270 = ld_u32(((cx.fp as u64).wrapping_add(25860)) as *const u8, iota(0), 8);
						v271 = add_r(v140, v270);
						v272 = fla((cx.fp as u64).wrapping_add(26372), 8);
						v273 = ld_u32(((cx.fp as u64).wrapping_add(26372)) as *const u8, iota(0), 8);
						v274 = add_r(v141, v273);
						if v206 {
							v276 = v138.wrapping_add(a31);
							if v206 {
								if ((v276 < v135)) {
									(v138, v139, v140, v141, v142) = (v276, v201, v271, v274, v268);
									continue 'l16;
								} else {
									(v156, v157) = (v271, v274);
									break 'b17;
								}
							} else {
								(v156, v157) = (v271, v274);
								break 'b17;
							}
						} else {
							(v156, v157) = (v271, v274);
							break 'b17;
						}
					}
				} else {
					(v156, v157) = (splat(0u32 as u32), splat(0u32 as u32));
					break 'b17;
				}
			}
			v159 = (words1(v156)[first(&v6) & 7] as u32);
			v160 = iaff70cff03e0b2ba(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v129, v159, a30, a31, a27);
			v161 = (words1(v157)[first(&v6) & 7] as u32);
			v162 = iaff70cff03e0b2ba(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v132, v161, a30, a31, a27);
			return ;
		}
	}
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i112918f6558d89c2(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(a2)[first(&v36) & 7] as u32);
			v38 = i12a9f70c9feeb5cb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v25, v13, v37);
			v39 = bsl_w(v36, splat64(v38 as u64), v29);
			v40 = bic_r(v27, v36);
			(v27, v28, v29) = (v40, v36, v39);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `src_written`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i116016eac934e015(cx: Cx, k: R<1>, a0: u64) -> bool {
	let mut v6: R<1>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v31: bool;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v39: bool;
	let mut v42: bool;
	let mut v69: bool;
	let mut v70: u32;
	let mut v72: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v43: bool;
	let mut v60: u32;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v96: bool;
	let mut v99: bool;
	let mut v53: bool;
	let mut v51: bool;
	let mut v63: u32;
	let mut v85: bool;
	let mut v87: u32;
	let mut v101: bool;
	let mut v104: bool;
	let mut v58: bool;
	let mut v90: u32;
	let mut v108: bool;
	let mut v109: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: bool;
	'b4: {
		v6 = k;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = v18.wrapping_add(24u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v20)) {
			(v23, v24) = (0u32, true);
			'l3: loop {
				'b11: {
					v29 = (((v18.wrapping_add(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v39 = (v29 == 8u32);
							if v39 {
								v48 = v39;
								break 'b14;
							} else {
								v46 = (v29 == 16u32);
								v48 = v46;
								break 'b14;
							}
						}
						'b27: {
							if v48 {
								v53 = v48;
								break 'b27;
							} else {
								v51 = (v29 == 32u32);
								v53 = v51;
								break 'b27;
							}
						}
						if v53 {
							v42 = v53;
							break 'b11;
						} else {
							v58 = (((v29 & ((!6u32)))) == 1u32);
							v42 = v58;
							break 'b11;
						}
					} else {
						v42 = v24;
						break 'b11;
					}
				}
				v43 = any(&v6);
				if v43 {
					v60 = v23.wrapping_add(1u32);
					if v43 {
						v63 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v60 < v63)) {
							(v23, v24) = (v60, v42);
							continue 'l3;
						} else {
							v31 = v42;
							break 'b4;
						}
					} else {
						v31 = v42;
						break 'b4;
					}
				} else {
					v31 = v42;
					break 'b4;
				}
			}
		} else {
			v31 = true;
			break 'b4;
		}
	}
	'b13: {
		v33 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v34)) {
			(v69, v70) = (false, 0u32);
			'l12: loop {
				'b25: {
					if v69 {
						v84 = v69;
						break 'b25;
					} else {
						v81 = (((v18.wrapping_add(((64u32.wrapping_add(v70.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
						v82 = (v81 == 32u32);
						v84 = v82;
						break 'b25;
					}
				}
				v85 = any(&v6);
				if v85 {
					v87 = v70.wrapping_add(1u32);
					if v85 {
						v90 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v87 < v90)) {
							(v69, v70) = (v84, v87);
							continue 'l12;
						} else {
							v72 = v84;
							break 'b13;
						}
					} else {
						v72 = v84;
						break 'b13;
					}
				} else {
					v72 = v84;
					break 'b13;
				}
			}
		} else {
			v72 = false;
			break 'b13;
		}
	}
	'b26: {
		if v31 {
			v96 = (v33 <= 3u32);
			v99 = v96;
			break 'b26;
		} else {
			v99 = v31;
			break 'b26;
		}
	}
	'b40: {
		if v99 {
			'b43: {
				v101 = (v33 == 2u32);
				if v101 {
					v108 = v72;
					break 'b43;
				} else {
					v108 = v101;
					break 'b43;
				}
			}
			v109 = (!v108);
			v104 = v109;
			break 'b40;
		} else {
			v104 = v99;
			break 'b40;
		}
	}
	'b46: {
		if v104 {
			v112 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v113 = (v112 <= 16u32);
			v116 = v113;
			break 'b46;
		} else {
			v116 = v104;
			break 'b46;
		}
	}
	return v116;
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1162c8ffbd128ed2(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v78: R<1>;
	'b5: {
		v7 = k;
		v10 = 0u32;
		v15 = (l64(a0)[first(&v7) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v7, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = lda_u32(add64(a0, splat64(12u64 as u64)), v7);
				v24 = lda_u32(add64(a0, splat64(16u64 as u64)), v7);
				v26 = cge_r(a1, v24);
				v27 = and_r(v7, v26);
				v28 = bic_r(v7, v26);
				v29 = any(&v27);
				if v29 {
					v36 = lda_u32(add64(a0, splat64(8u64 as u64)), v27);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat(v10 as u32);
					break 'b6;
				}
			}
			v40 = any(&v28);
			if v40 {
				v42 = i644b584957be9d9f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v28, a0);
				v43 = cat_w(a1, R([vdupq_n_u32(0); 1]));
				v44 = cat_w(v22, R([vdupq_n_u32(0); 1]));
				v45 = mul64(v43, v44);
				v47 = ceq_r(v22, splat(0u32 as u32));
				v48 = bic_r(v28, v47);
				v50 = cge_r(v22, splat(64u32 as u32));
				v51 = bic_r(v48, v50);
				v52 = (!0u64);
				v56 = bsl_w(v48, bsl_w(v51, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v44), splat(63))), splat64(1u64 as u64)), splat64(v52 as u64)), splat64(0u64 as u64));
				v58 = lo::<1, 2>(shr64(v45, (6u64 as u32) % 64));
				v60 = lo::<1, 2>(and_r(v45, splat64(63u64 as u64)));
				v61 = mul_r(splat(8u32 as u32), v58);
				v64 = lda_u64(add64(v42, cat_w(v61, R([vdupq_n_u32(0); 1]))), v28);
				v68 = lda_u64(add64(v42, cat_w(add_r(v61, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v28);
				v70 = shrv64(v64, and_r(lo::<1, 2>(cat_w(v60, R([vdupq_n_u32(0); 1]))), splat(63)));
				v71 = shl64(v68, (1u64 as u32) % 64);
				v78 = bsl_r(v28, (lo::<1, 2>(and_r(orr_r(v70, shlv64(v71, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v60), R([vdupq_n_u32(0); 1]))), splat(63)))), v56))), v39);
				v33 = v78;
				break 'b5;
			} else {
				v33 = v39;
				break 'b5;
			}
		} else {
			v31 = i8238a1fbb0f6a8ce(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v15, a1);
			v33 = v31;
			break 'b5;
		}
	}
	return v33;
}

/// `semi_change_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i118649a11566bb84(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v77: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: u32;
	let mut v97: u64;
	let mut v100: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v108: u64;
	let mut v111: R<1>;
	let mut v116: u32;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v139: R<1>;
	let mut v135: u32;
	let mut v137: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v140: R<1>;
	let mut v142: u64;
	let mut v143: u32;
	let mut v149: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u64;
	let mut v166: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v192: u32;
	let mut v193: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v228: u32;
	let mut v229: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v272: u32;
	let mut v273: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v280: u32;
	let mut v281: u64;
	let mut v284: u32;
	let mut v285: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v292: u32;
	let mut v293: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v300: u32;
	let mut v301: u64;
	let mut v302: u32;
	let mut v303: u64;
	let mut v305: u64;
	v36 = k;
	v77 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v80 = (((a3 as u64)) as *const u32).read_unaligned();
	v81 = (cx.fp as u64).wrapping_add(7936);
	v82 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v84 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v84 as u64) as *const u8, (v82 as u64) as *mut u8, 176);
	core::ptr::copy((v82 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	v88 = (((v82.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v89 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v89 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v93 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v89);
			v97 = a1.wrapping_add((((v89.wrapping_mul(v77) as u64)).wrapping_mul(4u64)));
			v100 = a2.wrapping_add(((v89.wrapping_mul(v79) as u64)));
			v106 = ((v89.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v107 = a4.wrapping_add(v106);
			v108 = a5.wrapping_add(v106);
			v111 = add_r(splat(a27.wrapping_sub(v93).wrapping_mul(8u32) as u32), a28);
			v116 = (((v107.wrapping_add((((0u32.wrapping_add(v80) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v117 = cge_r(v111, splat(v116 as u32));
			v118 = v117;
			v119 = bic_r(v36, v118);
			v120 = any(&v119);
			if v120 {
				'b8: {
					v123 = (((v108.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v124 = (v123 != 0u32);
					if v124 {
						v139 = splat(if v124 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v135 = (((v108.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v137 = bsl_r(v119, splat(if ((v135 != 0u32)) { u32::MAX } else { 0 }), splat(if v124 { u32::MAX } else { 0 }));
						v139 = v137;
						break 'b8;
					}
				}
				v140 = bsl_r(v119, v139, v117);
				v127 = v140;
				break 'b7;
			} else {
				v127 = v117;
				break 'b7;
			}
		}
		v128 = v127;
		v129 = and_r(v36, v128);
		v130 = bic_r(v36, v129);
		v131 = any(&v130);
		if v131 {
			'b13: {
				v142 = v100.wrapping_add(56u64);
				v143 = (((v142 as u64)) as *const u32).read_unaligned();
				if ((((v143.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v149 = v97.wrapping_add(8u64);
					v150 = (((v149 as u64)) as *const u32).read_unaligned();
					v151 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v150);
					v153 = (((v100.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v155 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, ((v153 as u32)));
					ice7e62389eb2b8cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v151, v155);
					v157 = (((v149 as u64)) as *const u32).read_unaligned();
					v158 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v157);
					v159 = (((v149 as u64)) as *const u32).read_unaligned();
					v160 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v88, v159);
					v162 = (((v160.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v158, v162);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v166 = (((v142 as u64)) as *const u32).read_unaligned();
			if ((((v166.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
				v171 = v97.wrapping_add(16u64);
				v172 = (((v171 as u64)) as *const u32).read_unaligned();
				v173 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v172);
				(((v173.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(1u32);
				v176 = (((v171 as u64)) as *const u32).read_unaligned();
				v177 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v176);
				(((v177.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v180 = (((v171 as u64)) as *const u32).read_unaligned();
				v181 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v180);
				(((v181.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v184 = (((v171 as u64)) as *const u32).read_unaligned();
				v185 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v184);
				(((v185.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v188 = (((v171 as u64)) as *const u32).read_unaligned();
				v189 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v188);
				(((v189.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v192 = (((v171 as u64)) as *const u32).read_unaligned();
				v193 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v192);
				(((v193.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v196 = (((v171 as u64)) as *const u32).read_unaligned();
				v197 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v196);
				(((v197.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v200 = (((v171 as u64)) as *const u32).read_unaligned();
				v201 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v200);
				(((v201.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v204 = (((v171 as u64)) as *const u32).read_unaligned();
				v205 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v204);
				(((v205.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v208 = (((v171 as u64)) as *const u32).read_unaligned();
				v209 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v208);
				(((v209.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v212 = (((v171 as u64)) as *const u32).read_unaligned();
				v213 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v212);
				(((v213.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v216 = (((v171 as u64)) as *const u32).read_unaligned();
				v217 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v216);
				(((v217.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v220 = (((v171 as u64)) as *const u32).read_unaligned();
				v221 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v220);
				(((v221.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(0u32);
				v224 = (((v171 as u64)) as *const u32).read_unaligned();
				v225 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v224);
				(((v225.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
				v228 = (((v171 as u64)) as *const u32).read_unaligned();
				v229 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v228);
				(((v229.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v232 = (((v171 as u64)) as *const u32).read_unaligned();
				v233 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v232);
				(((v233.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v236 = (((v171 as u64)) as *const u32).read_unaligned();
				v237 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v236);
				(((v237.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v240 = (((v171 as u64)) as *const u32).read_unaligned();
				v241 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v240);
				(((v241.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v244 = (((v171 as u64)) as *const u32).read_unaligned();
				v245 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v244);
				(((v245.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v248 = (((v171 as u64)) as *const u32).read_unaligned();
				v249 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v248);
				(((v249.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v252 = (((v171 as u64)) as *const u32).read_unaligned();
				v253 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v252);
				(((v253.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v256 = (((v171 as u64)) as *const u32).read_unaligned();
				v257 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v256);
				(((v257.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v260 = (((v171 as u64)) as *const u32).read_unaligned();
				v261 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v260);
				(((v261.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v264 = (((v171 as u64)) as *const u32).read_unaligned();
				v265 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v264);
				(((v265.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v268 = (((v171 as u64)) as *const u32).read_unaligned();
				v269 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v268);
				(((v269.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v272 = (((v171 as u64)) as *const u32).read_unaligned();
				v273 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v272);
				(((v273.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v276 = (((v171 as u64)) as *const u32).read_unaligned();
				v277 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v276);
				(((v277.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v280 = (((v171 as u64)) as *const u32).read_unaligned();
				v281 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v280);
				(((v281.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v284 = (((v171 as u64)) as *const u32).read_unaligned();
				v285 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v284);
				(((v285.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v288 = (((v171 as u64)) as *const u32).read_unaligned();
				v289 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v288);
				(((v289.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v292 = (((v171 as u64)) as *const u32).read_unaligned();
				v293 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v292);
				(((v293.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v296 = (((v171 as u64)) as *const u32).read_unaligned();
				v297 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v296);
				(((v297.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v300 = (((v171 as u64)) as *const u32).read_unaligned();
				v301 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v81, v300);
				v302 = (((v171 as u64)) as *const u32).read_unaligned();
				v303 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v88, v302);
				v305 = (((v303.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v130, v301, v305);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11e485b88ea6b3f4(cx: Cx) {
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
	ie7e4ccca585308e3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12444a9b98ea36f8(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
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
			v27 = i1c4053e424cba964(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i04f4c652a37aa67a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `phase_ixoffs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i129da8812bfe9427(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v2: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v45: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	v2 = k;
	v17 = add64(a2, splat64(228u64 as u64));
	v18 = lda_u32(v17, v2);
	v19 = add_r(v18, splat(1u32 as u32));
	v20 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v19); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v21 = lda_u32(v17, v2);
	v22 = add_r(v21, splat(1u32 as u32));
	v23 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v22); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v24 = ibc895dbd370fc0ce(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v2, a0, a2, v20);
	v25 = ibc895dbd370fc0ce(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v2, a0, a2, v20);
	v26 = add_r(v25, splat(4u32 as u32));
	v29 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v26), 1);
	v31 = cne_r(v29, splat(0u32 as u32));
	v32 = and_r(v2, v31);
	v33 = bic_r(v2, v32);
	v34 = any(&v33);
	if v34 {
		v36 = add64(a2, splat64(220u64 as u64));
		v37 = lda_u32(v36, v33);
		(v40, v41, v42) = (v33, splat(0u32 as u32), v37);
		'l3: loop {
			'b8: {
				v43 = any(&v40);
				if v43 {
					v63 = clt_r(v41, v42);
					v64 = and_r(v40, v63);
					v65 = any(&v64);
					if v65 {
						v69 = R(core::array::from_fn(|r| vshlq_u32(add_r(v41, v42).0[r], vdupq_n_s32(-1))));
						v70 = lda_u64(a1, v64);
						v71 = lda_u32(v36, v64);
						v78 = lda_u32(add64(v70, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(mul_r(v20, v71), v69))), R([vdupq_n_u32(0); 1]))), v64);
						v79 = lda_u64(a1, v64);
						v81 = lda_u32(add64(a1, splat64(20u64 as u64)), v64);
						v86 = lda_u64(add64(v79, cat_w(add_r(v81, mul_r(splat(8u32 as u32), v78)), R([vdupq_n_u32(0); 1]))), v64);
						v87 = lo::<1, 2>(v86);
						v88 = lda_u32(v17, v64);
						v92 = clt_r(and_r(v87, sub_r(v88, splat(1u32 as u32))), v23);
						v93 = and_r(v64, v92);
						v94 = bic_r(v64, v92);
						v96 = bsl_r(v93, add_r(v69, splat(1u32 as u32)), v41);
						v97 = bsl_r(v94, v69, v42);
						v98 = bic_r(v64, v32);
						(v40, v41, v42) = (v98, v96, v97);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v45 = add_r(v24, splat(32u32 as u32));
			v48 = cat_w(and_r(v45, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v51 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v33, v45), 1);
			v55 = lo::<1, 2>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))));
			v57 = add_r(v55, mul_r(splat(4u32 as u32), v23));
			{ let i = words1(v57); stj_u32(v33, v41, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12a9f70c9feeb5cb(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v4: R<1>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v60: u64;
	let mut v69: u64;
	let mut v79: u64;
	let mut v73: u32;
	let mut v74: u32;
	let mut v83: u32;
	let mut v84: u64;
	let mut v88: u32;
	let mut v95: u64;
	let mut v97: u64;
	let mut v106: u64;
	let mut v98: u64;
	let mut v107: u64;
	let mut v110: u64;
	let mut v120: u64;
	let mut v115: u32;
	let mut v118: u32;
	let mut v123: u32;
	let mut v124: u32;
	let mut v121: u64;
	let mut v134: u32;
	let mut v140: u32;
	let mut v142: i32;
	let mut v143: u32;
	let mut v144: bool;
	let mut v129: u32;
	let mut v149: u32;
	let mut v130: bool;
	let mut v163: u32;
	let mut v166: u64;
	let mut v153: u32;
	let mut v154: bool;
	'b3: {
		v4 = k;
		v21 = (a3 as u64);
		v23 = (((a2 & 63u32)) as u64);
		v26 = (v21.wrapping_shr(v23 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v28 = 63u32.wrapping_sub(((v26 as u32)));
		v34 = v21.wrapping_sub(1u64.wrapping_shl(((((v28 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v23 as u32));
		v35 = a2.wrapping_add(v28);
		v36 = (18446744073709551614u64 as u32);
		v37 = v35.wrapping_add(v36);
		v38 = (v37 & 63u32);
		v41 = (v34.wrapping_shr(((v38 as u64)) as u32) as u32);
		v43 = v28.wrapping_shl(2u32 as u32).wrapping_add(v41);
		if ((v38 < 32u32)) {
			v47 = 1u32.wrapping_shl(((v37 & 31u32)) as u32);
			v50 = v47;
			break 'b3;
		} else {
			v50 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		v52 = v50.wrapping_add(((18446744073709551615u64 as u32)));
		v54 = (((v34 as u32)) & v52);
		v60 = (((a0.wrapping_add(((a1.wrapping_add(v43.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((((v60 & 1u64)) != 0u64)) as i32)) != (0i64 as i32))) {
			v69 = i590585965cc70a8a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, a1.wrapping_add(((((v60 as u32)) & v36))), v54);
			v79 = v69;
			break 'b6;
		} else {
			'b11: {
				v73 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v74 = i9d17a6a717293598(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, a1, a2, a3);
				if ((((((v73 == 4u32)) as i32)) != (0i64 as i32))) {
					'b12: {
						v83 = (((a0.wrapping_add(((v74 as u64))) as u64)) as *const u32).read_unaligned();
						v84 = (v83 as u64);
						v88 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((((v88 == 0u32)) as i32)) != (0i64 as i32))) {
							v106 = v84;
							break 'b12;
						} else {
							'b15: {
								if ((((((v88 == ((18446744071562067968u64 as u32)))) as i32)) != (0i64 as i32))) {
									v110 = (((v83 as i32)) as u64);
									v120 = v110;
									break 'b15;
								} else {
									v115 = a1.wrapping_add((((((v88 as i32)) as u32)).wrapping_shl(3u32 as u32)));
									v118 = (((a0.wrapping_add(((v115 as u64))) as u64)) as *const u32).read_unaligned();
									(v123, v124) = (0u32, v118);
									'l16: loop {
										'b21: {
											if ((((((v123 < v124)) as i32)) != (0i64 as i32))) {
												'b22: {
													v134 = v123.wrapping_add(v124.wrapping_sub(v123).wrapping_shr(1u32 as u32));
													v140 = (((a0.wrapping_add(((v115.wrapping_add(v134.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v142 = (((v140 <= a3)) as i32);
													v143 = v134.wrapping_add(1u32);
													v144 = (v142 != (0i64 as i32));
													if v144 {
														v149 = v143;
														break 'b22;
													} else {
														v149 = v123;
														break 'b22;
													}
												}
												'b27: {
													if v144 {
														v153 = v124;
														break 'b27;
													} else {
														v153 = v134;
														break 'b27;
													}
												}
												v154 = any(&v4);
												if v154 {
													(v123, v124) = (v149, v153);
													continue 'l16;
												} else {
													v129 = 0u32;
													break 'b21;
												}
											} else {
												v129 = v123;
												break 'b21;
											}
										}
										v130 = any(&v4);
										if v130 {
											v163 = (((a0.wrapping_add(((v115.wrapping_add(v129.wrapping_shl(3u32 as u32)).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											v166 = ((((v163 as u64)).wrapping_shl(32u64 as u32)) | v84);
											v120 = v166;
											break 'b15;
										} else {
											v120 = 0u64;
											break 'b15;
										}
									}
								}
							}
							v121 = if any(&v4) { v120 } else { 0u64 };
							v106 = v121;
							break 'b12;
						}
					}
					v107 = if any(&v4) { v106 } else { 0u64 };
					v97 = v107;
					break 'b11;
				} else {
					v95 = (((a0.wrapping_add(((v74 as u64))) as u64)) as *const u64).read_unaligned();
					v97 = v95;
					break 'b11;
				}
			}
			v98 = if any(&v4) { v97 } else { 0u64 };
			v79 = v98;
			break 'b6;
		}
	}
	return v79;
}

/// `wave_retract_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12d550a0bf41e7d7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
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
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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

/// `enc_sampled`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12eebd1f670b9aec(cx: Cx, k: R<1>, a0: u32) -> u32 {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a0)) {
			(v7, v8) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v9 = v7.wrapping_add(256u32);
					if ((v9 < a0)) {
						v18 = v9;
						break 'b7;
					} else {
						v18 = a0;
						break 'b7;
					}
				}
				v20 = v8.wrapping_add(v18.wrapping_sub(v7));
				v21 = any(&v0);
				if v21 {
					v23 = v7.wrapping_add(2048u32);
					if v21 {
						if ((v23 < a0)) {
							(v7, v8) = (v23, v20);
							continue 'l3;
						} else {
							v12 = v20;
							break 'b4;
						}
					} else {
						v12 = v20;
						break 'b4;
					}
				} else {
					v12 = v20;
					break 'b4;
				}
			}
		} else {
			v12 = 0u32;
			break 'b4;
		}
	}
	return v12;
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i130b638679a4fe1d(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v12: u32;
	let mut v13: i32;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(((v6.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = i00af975da1904932(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v12);
	return v13;
}

