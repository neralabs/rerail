//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_cell`, called.
pub(super) unsafe fn i07bd14f085810f6c(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v40: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: bool;
	let mut v44: u32;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: i64;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: i64;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v196: R<4>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v207: R<4>;
	let mut v212: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v219: R<4>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v230: R<4>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v236: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v248: R<4>;
	let mut v255: R<2>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v244: R<2>;
	let mut v246: R<4>;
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
			v48 = cat_w(v47, R([vdupq_n_u32(0); 2]));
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
						v60 = i2da5e2e57d710262(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v56, a1, a4);
						v63 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v60, splat(65535u32 as u32))));
						v66 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v56, v63), 1);
						v68 = bsl_w(v56, cat_w(v66, R([vdupq_n_u32(0); 2])), v48);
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
							v89 = if310f83d29a7f56d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v81, v86, v87, v88, a4);
							v91 = bsl_w(v81, cat_w(v89, R([vdupq_n_u32(0); 2])), v73);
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
								v111 = ie5b0d1edacba68d5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v103, v108, v109, v110, a4);
								v113 = bsl_w(v103, cat_w(v111, R([vdupq_n_u32(0); 2])), v96);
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
									v131 = i8a9eda39d461de15(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v127, a1, a4);
									v133 = ceq_r(v131, splat(4294967295u32 as u32));
									v134 = bic_r(v127, v133);
									v135 = ((-1i64 as i32) as i64);
									v138 = bsl_w(v127, bsl_w(v134, cat_w(v131, R([vdupq_n_u32(0); 2])), splat64(v135 as u64)), v118);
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
										v153 = i2da5e2e57d710262(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v149, a1, a4);
										v159 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v153, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
										v162 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v149, v159), 1);
										v164 = bsl_w(v149, cat_w(v162, R([vdupq_n_u32(0); 2])), v143);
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
												v179 = i8a9eda39d461de15(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v175, a1, a4);
												v181 = ceq_r(v179, splat(4294967295u32 as u32));
												v182 = bic_r(v175, v181);
												v183 = ((-1i64 as i32) as i64);
												v184 = any(&v182);
												if v184 {
													v192 = i0bd96480cd957b5c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v182, a1, v179, a4);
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
												v212 = lda_u32(add64(v207, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v203);
												v214 = bsl_w(v203, cat_w(v212, R([vdupq_n_u32(0); 2])), v188);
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
													{ let i = words2(iota(0)); stj_u64(v226, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v232 = i881b38c30b8f8a04(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v226, a1, a4, v230);
													v233 = v232;
													v234 = and_r(v226, v233);
													v235 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
													v236 = bsl_w(v234, v235, v219);
													v237 = orr_r(v218, v234);
													v238 = bic_r(v226, v237);
													v239 = any(&v238);
													if v239 {
														v248 = lda_u64(v36, v238);
														v255 = lda_u32(add64(v248, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v238);
														v257 = bsl_w(v238, cat_w(v255, R([vdupq_n_u32(0); 2])), v236);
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
											v246 = bsl_w(v244, cat_w(a4, R([vdupq_n_u32(0); 2])), v243);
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

/// `wave_head_claim_items`'s chunk of every lane.
pub(super) unsafe fn i07f6b860e383f3d0(cx: Cx) {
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
	i963dff4fdf6ab7b6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_same`, called.
pub(super) unsafe fn i07f88c3b46a4c987(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v14: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v44: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v14 = false;
	v15 = fla((cx.fp as u64).wrapping_add(1536), 40);
	v16 = fla((cx.fp as u64).wrapping_add(8448), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v1, 24);
	v19 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
	v20 = fla((cx.fp as u64).wrapping_add(9728), 40);
	v21 = add64(v20, splat64(0u64 as u64));
	v22 = add64(v16, splat64(0u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((cx.fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v1, 24);
	v24 = add64(v20, splat64(24u64 as u64));
	{ let i = words2(iota(0)); stj_u32(v1, v19, |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v26 = add64(v20, splat64(28u64 as u64));
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v28 = add64(v20, splat64(32u64 as u64));
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v30 = add64(v20, splat64(36u64 as u64));
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(2816), 40);
	cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(2816), &v1, 40);
	v35 = fla((cx.fp as u64).wrapping_add(4096), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v38 = lda_u32(add64(a1, splat64(8u64 as u64)), v1);
	cpy(at((cx.fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((cx.fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v1, 24);
	{ let i = words2(iota(0)); stj_u32(v1, v38, |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v44 = fla((cx.fp as u64).wrapping_add(5376), 40);
	cpyb((cx.fp as u64).wrapping_add(5376), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(5376), &v1, 40);
	(v48, v49, v50) = (v1, splat(if v14 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v51 = i646cac4125dc4aeb(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v48, v15);
		v52 = i646cac4125dc4aeb(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v48, v35);
		v54 = cne_r(v51, v52);
		v55 = and_r(v48, v54);
		v56 = bsl_r(v55, splat(if false { u32::MAX } else { 0 }), v49);
		v57 = orr_r(v50, v55);
		v58 = bic_r(v48, v57);
		v60 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v51.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v61 = and_r(v58, v60);
		v63 = bsl_r(v61, ceq_r(v51, splat((-1i64 as i32) as u32)), v56);
		v64 = orr_r(v57, v61);
		v65 = bic_r(v48, v64);
		v66 = any(&v65);
		if v66 {
			(v48, v49, v50) = (v65, v63, v64);
			continue 'l1;
		} else {
			return v63;
		}
	}
}

/// `reach`, called.
pub(super) unsafe fn i083530d138557cc3(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v26: bool;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	let mut v32: R<2>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 <= ((v15 as u64)))) {
			v26 = true;
			break 'b3;
		} else {
			'b6: {
				v23 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
				if ((a2 > 4294967295u64)) {
					v31 = 4294967295u32;
					break 'b6;
				} else {
					v29 = (a2 as u32);
					v31 = v29;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let xs = words2(splat(v31 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v23 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v26 = false;
			break 'b3;
		}
	}
	return v26;
}

/// `enc_raw`, called.
pub(super) unsafe fn i083d77c1c1463ae7(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v8: i64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v101: R<2>;
	let mut v105: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0i64;
		v21 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(292u64) as u64)) as *const u32).read_unaligned();
		v30 = lda_u32(a1, v0);
		v32 = ceq_r(v30, splat(0u32 as u32));
		v33 = and_r(v0, v32);
		v34 = any(&v33);
		if v34 {
			v37 = lda_u32(add64(a1, splat64(16u64 as u64)), v33);
			v38 = add_r(v37, a2);
			v40 = lda_u32(add64(a1, splat64(4u64 as u64)), v33);
			v41 = i8714e483e215cccc(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, a0, v38, v40);
			(v44, v45) = (v33, v41);
			break 'b3;
		} else {
			(v44, v45) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v46 = bic_r(v0, v44);
		v47 = any(&v46);
		if v47 {
			'b9: {
				v49 = lda_u32(a1, v46);
				v51 = ceq_r(v49, splat(1u32 as u32));
				v52 = and_r(v46, v51);
				v53 = any(&v52);
				if v53 {
					v58 = add64(a1, splat64(12u64 as u64));
					v59 = lda_u32(v58, v52);
					v60 = ie8c3e05777a2a518(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, a0, v59, a2);
					v61 = lda_u32(v58, v52);
					v62 = i49cf3ea861372c33(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, v21, v61);
					v63 = i8714e483e215cccc(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, a0, v60, v62);
					v64 = bsl_w(v52, v63, v45);
					v65 = orr_r(v44, v52);
					(v68, v69) = (v65, v64);
					break 'b9;
				} else {
					(v68, v69) = (v44, v45);
					break 'b9;
				}
			}
			v70 = bic_r(v46, v68);
			v71 = any(&v70);
			if v71 {
				'b14: {
					v73 = lda_u32(a1, v70);
					v75 = ceq_r(v73, splat(2u32 as u32));
					v76 = and_r(v70, v75);
					v77 = any(&v76);
					if v77 {
						v81 = lda_u32(add64(a1, splat64(12u64 as u64)), v76);
						v82 = ie8c3e05777a2a518(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v76, a0, v81, a2);
						v84 = bsl_w(v76, cat_w(v82, R([vdupq_n_u32(0); 2])), v69);
						v85 = orr_r(v68, v76);
						(v88, v89) = (v85, v84);
						break 'b14;
					} else {
						(v88, v89) = (v68, v69);
						break 'b14;
					}
				}
				v90 = bic_r(v70, v88);
				v91 = any(&v90);
				if v91 {
					'b19: {
						v93 = lda_u32(a1, v90);
						v95 = ceq_r(v93, splat(3u32 as u32));
						v96 = and_r(v90, v95);
						v97 = any(&v96);
						if v97 {
							v101 = lda_u32(add64(a1, splat64(12u64 as u64)), v96);
							v105 = add_r(splat(v25 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(v101, splat(v27 as u32)), a2)));
							v108 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v96, v105), 1);
							v109 = bsl_w(v96, v108, v89);
							v110 = orr_r(v88, v96);
							(v113, v114) = (v110, v109);
							break 'b19;
						} else {
							(v113, v114) = (v88, v89);
							break 'b19;
						}
					}
					v115 = bic_r(v90, v113);
					v116 = any(&v115);
					if v116 {
						v119 = lda_u32(add64(a1, splat64(12u64 as u64)), v115);
						v124 = add_r(splat(v29 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v119, splat(v27.wrapping_add(1u32) as u32)), a2)));
						v127 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v115, v124), 1);
						v129 = bsl_w(v115, cat_w(v127, R([vdupq_n_u32(0); 2])), v114);
						v56 = v129;
						break 'b8;
					} else {
						v56 = v114;
						break 'b8;
					}
				} else {
					v56 = v89;
					break 'b8;
				}
			} else {
				v56 = v69;
				break 'b8;
			}
		} else {
			v56 = v45;
			break 'b8;
		}
	}
	return v56;
}

/// `named_blocks_named_blocks_items`'s chunk of every lane.
pub(super) unsafe fn i084573bd1ef9cb81(cx: Cx) {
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
	i87571bf9435076e6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_gate_lowest_items`'s chunk of every lane.
pub(super) unsafe fn i084a9b90c66a8f73(cx: Cx) {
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
	i52882af577abffb0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_step`, called.
pub(super) unsafe fn i084d581858ad588a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: bool;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v51: R<2>;
	let mut v54: u32;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, 0u32, v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				'b7: {
					v31 = (v25 < a2);
					if v31 {
						v35 = bsl_r(v24, clt_r(splat(v25 as u32), v21), splat(if v31 { u32::MAX } else { 0 }));
						v38 = v35;
						break 'b7;
					} else {
						v38 = splat(if v31 { u32::MAX } else { 0 });
						break 'b7;
					}
				}
				v39 = v38;
				v40 = and_r(v24, v39);
				v41 = any(&v40);
				if v41 {
					v43 = add_r(v26, splat(8u32 as u32));
					v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v40, v43), 1);
					v51 = bsl_r(v40, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v46)))), v26);
					if v41 {
						v54 = v25.wrapping_add(1u32);
						(v24, v25, v26) = (v40, v54, v51);
						continue 'l1;
					} else {
						v29 = v51;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `square_map_items`'s chunk of every lane.
pub(super) unsafe fn i085d68c2b213ab36(cx: Cx) {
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
	i2fbb3a284dabd2a7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_ranks_inner`, called.
pub(super) unsafe fn i0861642af6fbbc49(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: R<4>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v154: u32;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v165: R<4>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v179: R<4>;
	let mut v186: R<4>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v209: u32;
	let mut v210: u32;
	let mut v212: R<4>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v221: R<4>;
	let mut v223: u64;
	let mut v225: R<4>;
	let mut v227: R<4>;
	let mut v229: R<4>;
	let mut v232: R<2>;
	let mut v233: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v240: R<4>;
	let mut v242: R<2>;
	let mut v244: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(114176);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = (cx.fp as u64).wrapping_add(19968);
				v113 = (cx.fp as u64).wrapping_add(26624);
				i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v53, v67, v70, true);
				v115 = (cx.fp as u64).wrapping_add(116736);
				core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 208);
				core::ptr::copy((v113 as u64) as *const u8, (v112 as u64) as *mut u8, 208);
				v119 = (((v113.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v120 = (cx.fp as u64).wrapping_add(33280);
				v121 = v67.wrapping_add(4u64);
				v122 = (((v121 as u64)) as *const u32).read_unaligned();
				v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v53, v122);
				v124 = (cx.fp as u64).wrapping_add(35328);
				i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v123, v119);
				v126 = (cx.fp as u64).wrapping_add(100352);
				core::ptr::copy((v126 as u64) as *const u8, (v124 as u64) as *mut u8, 64);
				core::ptr::copy((v124 as u64) as *const u8, (v120 as u64) as *mut u8, 64);
				v130 = (((v124.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v132 = (((v124.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v133 = (((v121 as u64)) as *const u32).read_unaligned();
				v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v53, v133);
				v135 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v137 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v53, v137);
				v139 = fla((cx.fp as u64).wrapping_add(97280), 64);
				cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v120 as u64); 8], &v100, 64);
				v141 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v143 = lda_u32(add64(v141, splat64(4u64 as u64)), v100);
				v144 = fla((cx.fp as u64).wrapping_add(40960), 104);
				ieb56562c25f510a5(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v138, splat64(v112 as u64), v143);
				v146 = fla((cx.fp as u64).wrapping_add(122880), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(122880), &v100, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v100, 104);
				v150 = ld_u64(((cx.fp as u64).wrapping_add(40960).wrapping_add(0u64)) as *const u8, iota(0), 104);
				v152 = ld_u32(((cx.fp as u64).wrapping_add(40960).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v154 = (((v130.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				v156 = clt_r(v81, splat(v154 as u32));
				v157 = and_r(v100, v156);
				v158 = any(&v157);
				if v158 {
					iaa6a3058dca2de4f(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v157, splat64(v112 as u64), splat64(v120 as u64), v135, v134, v81);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v120 as u64); 8], &v100, 64);
				v165 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v167 = lda_u32(add64(v165, splat64(0u64 as u64)), v100);
				v169 = clt_r(v81, v167);
				v170 = and_r(v100, v169);
				v171 = any(&v170);
				if v171 {
					cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v120 as u64); 8], &v170, 64);
					v174 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					v175 = fla((cx.fp as u64).wrapping_add(97304), 64);
					v176 = ld_u32(((cx.fp as u64).wrapping_add(97304)) as *const u8, iota(0), 64);
					v177 = fla((cx.fp as u64).wrapping_add(97324), 64);
					v178 = ld_u32(((cx.fp as u64).wrapping_add(97324)) as *const u8, iota(0), 64);
					v179 = fla((cx.fp as u64).wrapping_add(99840), 16);
					{ let i = words2(iota(0)); stj_u64(v170, v174, |j| (((cx.fp as u64).wrapping_add(99840).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u32(v170, v176, |j| (((cx.fp as u64).wrapping_add(99840).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u32(v170, v178, |j| (((cx.fp as u64).wrapping_add(99840).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v186 = fla((cx.fp as u64).wrapping_add(44288), 16);
					cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(99840), &v170, 16);
					cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v120 as u64); 8], &v170, 64);
					v189 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					v191 = lda_u32(add64(v189, splat64(0u64 as u64)), v170);
					v192 = i5268f09ca2b738a4(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v170, v186, v191, v81);
					v194 = add_r(splat(v132 as u32), mul_r(splat(4u32 as u32), v192));
					{ let i = words2(v194); stj_u32(v170, v81, |j| ((0u64.wrapping_add((v130 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v200 = (cx.fp as u64).wrapping_add(44800);
			i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v112);
			v202 = (cx.fp as u64).wrapping_add(112640);
			core::ptr::copy((v202 as u64) as *const u8, (v200 as u64) as *mut u8, 216);
			v204 = (((v200 as u64)) as *const u32).read_unaligned();
			v205 = (cx.fp as u64).wrapping_add(51712);
			i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v112);
			core::ptr::copy((v202 as u64) as *const u8, (v205 as u64) as *mut u8, 216);
			v209 = (((v205.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v210 = v204.wrapping_add(v209);
			cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v120 as u64); 8], &v100, 64);
			v212 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
			v214 = lda_u32(add64(v212, splat64(4u64 as u64)), v100);
			v217 = clt_r(v81, mul_r(splat(v210 as u32), v214));
			v218 = and_r(v100, v217);
			v219 = any(&v218);
			if v219 {
				v221 = fla((cx.fp as u64).wrapping_add(67584), 472);
				i9c558ebff90ee675(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v218, v112, v134);
				v223 = (cx.fp as u64).wrapping_add(134144);
				cpy(at((cx.fp as u64).wrapping_add(67584), iota(0), 472), [(v223 as u64); 8], &v218, 472);
				v225 = fla((cx.fp as u64).wrapping_add(58624), 280);
				i45db29a17947f994(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v218, v135, v221, v134);
				v227 = fla((cx.fp as u64).wrapping_add(124928), 280);
				cpyb((cx.fp as u64).wrapping_add(58624), (cx.fp as u64).wrapping_add(124928), &v218, 280);
				v229 = fla((cx.fp as u64).wrapping_add(82688), 216);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v218, v112);
				cpy(at((cx.fp as u64).wrapping_add(82688), iota(0), 216), [(v202 as u64); 8], &v218, 216);
				v232 = ld_u32(((cx.fp as u64).wrapping_add(82688)) as *const u8, iota(0), 216);
				v233 = fla((cx.fp as u64).wrapping_add(89600), 216);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v218, v112);
				cpy(at((cx.fp as u64).wrapping_add(89600), iota(0), 216), [(v202 as u64); 8], &v218, 216);
				v237 = ld_u32(((cx.fp as u64).wrapping_add(89600).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v238 = add_r(v232, v237);
				cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v120 as u64); 8], &v218, 64);
				v240 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v242 = lda_u32(add64(v240, splat64(4u64 as u64)), v218);
				v244 = ied0f3171dd67def8(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v218, v225, mul_r(v238, v242), v81);
				sta_u32(add64(v150, cat_w(add_r(v152, mul_r(splat(4u32 as u32), v244)), R([vdupq_n_u32(0); 2]))), v218, v81);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `runs_net`, called.
#[inline]
pub(super) unsafe fn i0865a268d200d30d(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v12: u32;
	let mut v13: i32;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(((v6.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = ibf14e6b437a5e36d(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v12);
	return v13;
}

/// `delta_runs_cap`, called.
pub(super) unsafe fn i088a743aecc9868b(cx: Cx, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v23: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v29: u64;
	let mut v33: bool;
	'b4: {
		v5 = k;
		v9 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u64 < a1)) {
			(v12, v13) = (0u64, a1);
			'l3: loop {
				'b7: {
					v17 = v12.wrapping_add(v13.wrapping_sub(v12).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
					v18 = i089addb7a3a5f60e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v5, a0, v9, v17);
					if ((320u64.wrapping_add(v18.wrapping_sub(320u64)) <= a1)) {
						(v31, v32) = (v17, v13);
						break 'b7;
					} else {
						v29 = v17.wrapping_sub(1u64);
						(v31, v32) = (v12, v29);
						break 'b7;
					}
				}
				v33 = any(&v5);
				if v33 {
					if ((v31 < v32)) {
						(v12, v13) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return ((v23 as u32));
}

/// `delta_runs_end`, called.
pub(super) unsafe fn i089addb7a3a5f60e(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v6: R<2>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u32;
	let mut v28: u64;
	let mut v24: u8;
	let mut v29: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v45: u32;
	let mut v62: u64;
	let mut v66: u64;
	let mut v51: u64;
	let mut v52: bool;
	let mut v63: u64;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: u64;
	let mut v54: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v88: u64;
	let mut v86: bool;
	let mut v99: u64;
	let mut v102: u64;
	let mut v103: bool;
	let mut v105: u32;
	'b4: {
		v6 = k;
		v16 = 1095u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v17 = (0u32 < a1);
		if v17 {
			(v19, v20) = (v16, 0u32);
			'l3: loop {
				'b9: {
					v24 = (((a0.wrapping_add(((376u32.wrapping_add(v20) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v24 as u32)) == 1u32)) {
						v45 = 8u32;
						break 'b9;
					} else {
						v45 = 4u32;
						break 'b9;
					}
				}
				v51 = v19.wrapping_add((((v45 as u64)).wrapping_mul(a2))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v52 = any(&v6);
				if v52 {
					v54 = v20.wrapping_add(1u32);
					if v52 {
						if ((v54 < a1)) {
							(v19, v20) = (v51, v54);
							continue 'l3;
						} else {
							v28 = v51;
							break 'b4;
						}
					} else {
						v28 = v51;
						break 'b4;
					}
				} else {
					v28 = v51;
					break 'b4;
				}
			}
		} else {
			v28 = v16;
			break 'b4;
		}
	}
	'b11: {
		v29 = 4u64.wrapping_mul(a2);
		v37 = v28.wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v38 = 2u64.wrapping_mul(a2);
		if ((16u64 < v38)) {
			v62 = 16u64;
			'l10: loop {
				v63 = v62.wrapping_mul(2u64);
				v64 = any(&v6);
				if v64 {
					if ((v63 < v38)) {
						v62 = v63;
						continue 'l10;
					} else {
						v66 = v63;
						break 'b11;
					}
				} else {
					v66 = v63;
					break 'b11;
				}
			}
		} else {
			v66 = 16u64;
			break 'b11;
		}
	}
	'b23: {
		v67 = 4u64.wrapping_mul(v66);
		v75 = v37.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		if v17 {
			(v84, v85) = (0u32, v75);
			'l22: loop {
				'b28: {
					v86 = i7264ee5ec439bb26(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v6, a0, v84);
					if v86 {
						v99 = v85.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
						v102 = v99;
						break 'b28;
					} else {
						v102 = v85;
						break 'b28;
					}
				}
				v103 = any(&v6);
				if v103 {
					v105 = v84.wrapping_add(1u32);
					if v103 {
						if ((v105 < a1)) {
							(v84, v85) = (v105, v102);
							continue 'l22;
						} else {
							v88 = v102;
							break 'b23;
						}
					} else {
						v88 = v102;
						break 'b23;
					}
				} else {
					v88 = v102;
					break 'b23;
				}
			}
		} else {
			v88 = v75;
			break 'b23;
		}
	}
	return v88;
}

/// `ix_place_pass`, called.
pub(super) unsafe fn i08ac14f8762aabbe(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, a4, a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, a4);
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i63af606f2d4c0492(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

/// `enc_b`, called.
pub(super) unsafe fn i08b62e79e326b39f(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v8: i64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v25: R<4>;
	'b3: {
		v1 = k;
		v8 = 0i64;
		v9 = a3;
		v10 = and_r(v1, v9);
		v11 = lda_u32(a1, v10);
		v14 = and_r(a3, ceq_r(v11, splat(0u32 as u32)));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v14);
		v17 = any(&v15);
		if v17 {
			v20 = lda_u32(add64(a1, splat64(16u64 as u64)), v15);
			v22 = i10cfe179cd9912e1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v15, a0, add_r(v20, a2), 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat64(v8 as u64);
			break 'b3;
		}
	}
	return bsl_w(v16, splat64((0i64 as i64) as u64), v25);
}

/// `wave_filter_scan_items`'s chunk of every lane.
pub(super) unsafe fn i08bf5d6f681327b7(cx: Cx) {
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
	i21ffd58245f5d4e9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_xpasses_again_inner`, called.
pub(super) unsafe fn i094fc128cfa028dc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v5: R<2>;
	let mut v35: u32;
	let mut v43: bool;
	let mut v45: u32;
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
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v99: R<2>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v156: u32;
	let mut v118: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v132: R<2>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v150: R<2>;
	let mut v153: u32;
	v5 = k;
	v35 = 0u32;
	v43 = false;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v45)) {
					(v65, v66, v67, v68, v69) = (v60, 0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v35 as u32), splat(v35 as u32));
					'l8: loop {
						'b16: {
							'b13: {
								v75 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
								v76 = a4.wrapping_add(v75);
								v77 = a5.wrapping_add(v75);
								v81 = v76.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v82 = (((base_on(&v65, (v81 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v82 == 0u32)) {
									v99 = v67;
									break 'b13;
								} else {
									'b17: {
										v104 = (((base_on(&v65, (v77.wrapping_add(360u64) as u64)) as u64)) as *const u32).read_unaligned();
										v105 = (v104 != 0u32);
										if v105 {
											v113 = splat(if v105 { u32::MAX } else { 0 });
											break 'b17;
										} else {
											v109 = (((base_on(&v65, (v77.wrapping_add(364u64) as u64)) as u64)) as *const u32).read_unaligned();
											v111 = bsl_r(v65, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
											v113 = v111;
											break 'b17;
										}
									}
									v114 = bsl_r(v65, v113, v67);
									v115 = (words2(v114)[first(&v65) & 7] != 0);
									if v115 {
										v99 = v114;
										break 'b13;
									} else {
										v118 = any(&v65);
										if v118 {
											'b30: {
												v123 = a1.wrapping_add((((v66.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
												v126 = a2.wrapping_add(((v66.wrapping_mul(v50) as u64)));
												v127 = i6125e73e80663cd1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v51, v123, v126, a3, v76, v77);
												if v127 {
													v130 = bsl_r(v65, splat(1u32 as u32), v68);
													v134 = v130;
													break 'b30;
												} else {
													v132 = bsl_r(v65, splat(0u32 as u32), v68);
													v134 = v132;
													break 'b30;
												}
											}
											'b33: {
												(((v81 as u64)) as *mut u32).write_unaligned((words2(v134)[last(&v65)] as u32));
												if v127 {
													v140 = v76.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
													v141 = (((v140 as u64)) as *const u32).read_unaligned();
													(((v140 as u64)) as *mut u32).write_unaligned(v141.wrapping_add(1u32));
													break 'b33;
												} else {
													break 'b33;
												}
											}
											'b36: {
												if v127 {
													v147 = i33f1de7a7e8c3888(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v51, v123, v126, a3, v76, v77);
													v148 = bsl_r(v65, splat(v147 as u32), v69);
													v152 = v148;
													break 'b36;
												} else {
													v150 = bsl_r(v65, splat(0u32 as u32), v69);
													v152 = v150;
													break 'b36;
												}
											}
											v153 = (words2(v152)[first(&v65) & 7] as u32);
											i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v76, a3, v153);
											(v93, v94, v95) = (v114, v134, v152);
											break 'b16;
										} else {
											(v93, v94, v95) = (v114, v68, v69);
											break 'b16;
										}
									}
								}
							}
							i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v76, a3, 0u32);
							(v93, v94, v95) = (v99, v68, v69);
							break 'b16;
						}
						v96 = bic_r(v65, v59);
						v97 = any(&v96);
						if v97 {
							v156 = v66.wrapping_add(1u32);
							if v97 {
								if ((v156 < v45)) {
									(v65, v66, v67, v68, v69) = (v96, v156, v93, v94, v95);
									continue 'l8;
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
			} else {
				break 'b7;
			}
		}
		v85 = bic_r(v60, v59);
		v86 = any(&v85);
		if v86 {
			i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a5, a3);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wv_seeds`, called.
pub(super) unsafe fn i09604e20e3a09635(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32) -> u32 {
	let mut v10: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v51: bool;
	let mut v57: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u32;
	let mut v78: u32;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v99: u32;
	'b10: {
		'b5: {
			v10 = k;
			v21 = a2.wrapping_add(352u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			if ((a4 != 3u32)) {
				if ((v22 != 0u32)) {
					v29 = (((a2.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
					if ((v29 != 0u32)) {
						v37 = 0u32;
						break 'b10;
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if ((a4 == 0u32)) {
			v40 = (((a0.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
			v42 = (((a1.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v44 = v40.wrapping_mul(((v42 as u32)));
			v37 = v44;
			break 'b10;
		} else {
			if ((a4 == 1u32)) {
				v49 = (((a0.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
				v37 = v49;
				break 'b10;
			} else {
				'b17: {
					v51 = (a4 == 2u32);
					if v51 {
						if ((v22 >= 2u32)) {
							v57 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v57 != 2u32)) {
								v62 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
								v37 = v62;
								break 'b10;
							} else {
								break 'b17;
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				if v51 {
					'b26: {
						v67 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
						v68 = (((v21 as u64)) as *const u32).read_unaligned();
						if ((v68 == 1u32)) {
							v74 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
							v77 = v74;
							break 'b26;
						} else {
							v77 = 0u32;
							break 'b26;
						}
					}
					v78 = v67.wrapping_sub(v77);
					v37 = v78;
					break 'b10;
				} else {
					'b29: {
						if ((a4 == 4u32)) {
							v81 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v81 == 0u32)) {
								v37 = 0u32;
								break 'b10;
							} else {
								break 'b29;
							}
						} else {
							break 'b29;
						}
					}
					if ((v22 != 0u32)) {
						v90 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v92 = (((a3.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v93 = v90.wrapping_mul(v92);
						v37 = v93;
						break 'b10;
					} else {
						v96 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v98 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v99 = v96.wrapping_mul(v98);
						v37 = v99;
						break 'b10;
					}
				}
			}
		}
	}
	return v37;
}

/// `wave_retract_write_items`'s chunk of every lane.
pub(super) unsafe fn i0988c6c5204a93e0(cx: Cx) {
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
	i3e9d54b44728f5d2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_val`, called.
pub(super) unsafe fn i099718a45bd3b0ba(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v10: i64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v40: R<2>;
	let mut v45: R<4>;
	let mut v48: R<4>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = lda_u32(add64(a0, cat_w(a5, R([vdupq_n_u32(0); 2]))), v1);
		v17 = ceq_r(v15, splat(2u32 as u32));
		v18 = and_r(v1, v17);
		v19 = bic_r(v1, v17);
		v20 = any(&v18);
		if v20 {
			v25 = lda_u32(add64(a0, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v18);
			v26 = i3cb540529c5a5e71(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1, a2, a3, a4, v25);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v19);
		if v30 {
			v35 = lda_u32(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v19);
			v36 = cat_w(v35, R([vdupq_n_u32(0); 2]));
			v40 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v19);
			v45 = bsl_w(v19, orr_r(v36, shl64(cat_w(v40, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v29);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v29;
			break 'b6;
		}
	}
	return v48;
}

/// `sk_group_remove`, called.
pub(super) unsafe fn i09a33d718eb3cdd3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: R<2>, a7: u32, a8: u64) {
	let mut v8: R<2>;
	let mut v19: u32;
	let mut v21: u64;
	let mut v30: i64;
	let mut v31: i32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v60: u32;
	let mut v63: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: u64;
	let mut v109: R<4>;
	let mut v113: R<2>;
	let mut v116: R<4>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v131: R<2>;
	let mut v133: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v139: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v171: R<2>;
	let mut v187: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v195: u64;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v206: R<2>;
	let mut v211: R<2>;
	v8 = k;
	v19 = 0u32;
	v21 = 0u64;
	v30 = 0i64;
	v31 = 0i32;
	v34 = a4.wrapping_add(40u32);
	v38 = (((a3.wrapping_add(((v34.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((v38 == 0u32)) {
		return ;
	} else {
		v43 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		if ((v43 != 3u64)) {
			'b9: {
				v47 = ceq_r(a6, splat(0u32 as u32));
				v48 = and_r(v8, v47);
				v49 = any(&v48);
				if v49 {
					ifd938e66064df2fa(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v48, a0, a1, a2, a3, a4, a5, 0u32, v38);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			return ;
		} else {
			'b10: {
				v51 = (((a0 as u64)) as *const u64).read_unaligned();
				if ((v51 < ((v38 as u64)))) {
					v60 = (v51 as u32);
					v63 = v60;
					break 'b10;
				} else {
					v63 = v38;
					break 'b10;
				}
			}
			(v65, v66, v67, v68, v69, v70, v71, v72, v73, v74, v75, v76) = (v8, a6, splat64(v30 as u64), splat64(v30 as u64), splat64(v21 as u64), splat(v19 as u32), splat(v31 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
			'l11: loop {
				'b16: {
					v77 = any(&v65);
					if v77 {
						v86 = clt_r(v66, splat(v63 as u32));
						v87 = and_r(v65, v86);
						v88 = any(&v87);
						if v88 {
							v91 = i2c5c4aede00ce252(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v87, a3, splat(v34 as u32), v66, splat(1u32 as u32));
							v93 = bsl_w(v87, v91, v67);
							v94 = lo::<2, 4>(v93);
							v95 = i5ae6047e3b9e4f1a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v87, a1, a2, v94);
							v96 = fla((cx.fp as u64).wrapping_add(16128), 80);
							i2be3223efecb339d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v87, a1, v95);
							v98 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v87, 80);
							v100 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v87, v96, v94, splat(a5 as u32));
							v101 = bsl_w(v87, v100, v68);
							v105 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v87, 0u64, 0u32, v101);
							v106 = bsl_w(v87, v105, v69);
							v107 = a0.wrapping_add(336u64);
							v109 = v106;
							v113 = bsl_r(v87, (lo::<2, 4>(and_r(shr64(v109, (8u64 as u32) % 64), splat64(255u64 as u64)))), v70);
							v116 = add64(splat64(v107 as u64), mul64(cat_w(v113, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v119 = eq64(and_r(v109, splat64(1u64 as u64)), splat64(0u64 as u64));
							v120 = and_r(v87, v119);
							v121 = bic_r(v87, v119);
							v123 = bsl_r(v121, splat((-1i64 as i32) as u32), bsl_r(v120, splat((1i64 as i32) as u32), v71));
							v124 = bsl_r(v87, v123, v72);
							{ let a = at(0u64.wrapping_add((v107 as u64)), v113, 4); let xs = words2(sub_r(R([vdupq_n_u32(0); 2]), v124)); let ys = [0; 8]; let b = bits(&v87); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v128 = a0.wrapping_add(51536u64);
							v131 = bsl_r(v87, (lo::<2, 4>(shr64(v109, (56u64 as u32) % 64))), v73);
							v133 = orr_r(shl64(v109, (8u64 as u32) % 64), splat64(128u64 as u64));
							(v136, v137, v138) = (v87, v133, splat(0u32 as u32));
							'l17: loop {
								'b25: {
									v139 = any(&v136);
									if v139 {
										v160 = eq64(and_r(v137, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
										v161 = and_r(v136, v160);
										v162 = any(&v161);
										if v162 {
											v166 = bsl_w(v161, shl64(v137, (1u64 as u32) % 64), v137);
											v168 = bsl_r(v161, add_r(v138, splat(1u32 as u32)), v138);
											(v136, v137, v138) = (v161, v166, v168);
											continue 'l17;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v142 = bsl_r(v87, add_r(v138, splat(1u32 as u32)), v74);
								v143 = mul_r(v131, splat(32u32 as u32));
								v145 = clt_r(v142, splat(32u32 as u32));
								v146 = and_r(v87, v145);
								v147 = bic_r(v87, v145);
								v149 = bsl_r(v147, splat(32u32 as u32), bsl_r(v146, v142, v75));
								v152 = bsl_r(v87, sub_r(add_r(v143, v149), splat(1u32 as u32)), v76);
								i58e4ef9f800a0463(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v87, add64(splat64(v128 as u64), mul64(cat_w(v152, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))));
								if v88 {
									v171 = add_r(v66, splat(a7 as u32));
									(v65, v66, v67, v68, v69, v70, v71, v72, v73, v74, v75, v76) = (v87, v171, v93, v101, v106, v113, v123, v124, v131, v142, v149, v152);
									continue 'l11;
								} else {
									break 'b16;
								}
							}
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				'b22: {
					v81 = ceq_r(a6, splat(0u32 as u32));
					v82 = and_r(v8, v81);
					v83 = any(&v82);
					if v83 {
						(((a0 as u64)) as *mut u64).write_unaligned(v51.wrapping_sub(((v63 as u64))));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				'b31: {
					if ((v63 != 0u32)) {
						(v185, v186) = (v8, a6);
						'l30: loop {
							v187 = any(&v185);
							if v187 {
								v190 = clt_r(v186, splat(256u32 as u32));
								v191 = and_r(v185, v190);
								v192 = any(&v191);
								if v192 {
									'b38: {
										v195 = a0.wrapping_add(80u64);
										v197 = add64(splat64(v195 as u64), cat_w(v186, R([vdupq_n_u32(0); 2])));
										v198 = ld_u8((0u64.wrapping_add((v195 as u64))) as *const u8, ix_on(v191, v186), 1);
										v201 = cle_r(v198, splat(32u32 as u32));
										v202 = and_r(v191, v201);
										v203 = any(&v202);
										if v203 {
											v206 = i4da410534612b8c7(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v202, a0, v186);
											{ let i = words2(v186); stj_u8(v202, v206, |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b38;
										} else {
											break 'b38;
										}
									}
									if v192 {
										v211 = add_r(v186, splat(a7 as u32));
										(v185, v186) = (v191, v211);
										continue 'l30;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							} else {
								break 'b31;
							}
						}
					} else {
						break 'b31;
					}
				}
				return ;
			}
		}
	}
}

/// `room_of_room_of`'s chunk of every lane.
pub(super) unsafe fn i09beb8e12dfc0499(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i2049f3d02785938b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `room_of_room_of_items`'s chunk of every lane.
pub(super) unsafe fn i09c8b1f27f0f971a(cx: Cx) {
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
	ida0011e2763fcecc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ukl_tg_min`, called.
pub(super) unsafe fn i09e28a0238e744e1(cx: Cx, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v24: u32;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v40: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v41: u32;
	let mut v64: R<2>;
	'b3: {
		v0 = k;
		v6 = 0u32;
		v11 = and_r(a1, splat(7));
		v12 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
		v13 = a2.checked_div(8u32).unwrap_or(0);
		if ((v13 <= 1u32)) {
			v16 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v24 = v16;
			break 'b3;
		} else {
			'b6: {
				v18 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v20 = ceq_r(v11, splat(0u32 as u32));
				v21 = and_r(v0, v20);
				v22 = any(&v21);
				if v22 {
					{ let i = words2(v12); stj_u32(v21, splat(v18 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v34, v35, v36, v37) = (v0, v11, splat(4294967295u32 as u32), splat(v6 as u32));
			'l7: loop {
				'b12: {
					v38 = any(&v34);
					if v38 {
						v45 = clt_r(v35, splat(v13 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							v52 = add64(splat64(a3 as u64), mul64(cat_w(v35, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v53 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v46, v35), 4);
							v55 = clt_r(v53, v36);
							v56 = and_r(v46, v55);
							v57 = bic_r(v46, v55);
							v58 = ld_u32(base_on(&v56, 0u64.wrapping_add((a3 as u64))), ix_on(v56, v35), 4);
							v60 = bsl_r(v57, v36, bsl_r(v56, v58, v37));
							v61 = bsl_r(v46, v60, v36);
							if v47 {
								v64 = add_r(v35, splat(8u32 as u32));
								(v34, v35, v36, v37) = (v46, v64, v61, v60);
								continue 'l7;
							} else {
								v40 = v61;
								break 'b12;
							}
						} else {
							v40 = v36;
							break 'b12;
						}
					} else {
						v40 = v36;
						break 'b12;
					}
				}
				v41 = { let v = words2(v40); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v24 = v41;
				break 'b3;
			}
		}
	}
	return v24;
}

/// `clif_f16_columns`, called.
pub(super) unsafe fn i0affef1396504908(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v32: u32;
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
			v30 = lda_u32(add64(a1, splat64((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v34 = v30;
			break 'b3;
		} else {
			v32 = i62aec9a94da93022(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v34 = splat(v32 as u32);
			break 'b3;
		}
	}
	return v34;
}

/// `runs_index`, called.
pub(super) unsafe fn i0b0335eb2a09dad7(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v18: R<2>;
	let mut v22: u64;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v40: R<4>;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v106: u64;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v121: bool;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v131: u64;
	let mut v192: u32;
	let mut v228: R<2>;
	let mut v229: u32;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v236: bool;
	let mut v196: u64;
	let mut v198: u64;
	let mut v201: R<4>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v145: u64;
	let mut v146: u64;
	let mut v147: R<4>;
	let mut v155: R<2>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v170: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v325: u64;
	let mut v327: R<2>;
	let mut v177: u32;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v249: u8;
	let mut v251: bool;
	let mut v252: R<4>;
	let mut v254: R<4>;
	let mut v331: R<4>;
	let mut v332: u64;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: u64;
	let mut v344: R<2>;
	let mut v258: R<2>;
	let mut v265: R<2>;
	let mut v263: R<2>;
	let mut v269: R<2>;
	let mut v273: R<2>;
	let mut v271: R<2>;
	let mut v274: u64;
	let mut v277: u64;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v285: R<2>;
	let mut v288: u64;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v296: R<2>;
	let mut v299: u64;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v307: R<2>;
	let mut v310: u64;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v318: R<2>;
	let mut v322: u32;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 2]);
	v24 = 0u32;
	v40 = i948aacc1f5080aba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v42 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v44 = a0.wrapping_add(((v42 as u64)));
	v46 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v48 = and_r((lo::<2, 4>(v40)), splat(v46 as u32));
	(v50, v51, v52, v53, v54) = (v18, v48, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v23);
	'l1: loop {
		'b4: {
			v57 = add64(splat64(v44 as u64), mul64(cat_w(v51, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v58 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v50); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v59 = bsl_r(v50, v58, v52);
			v61 = ceq_r(v59, splat(0u32 as u32));
			v62 = and_r(v50, v61);
			v63 = any(&v62);
			if v63 {
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); let b = bits(&v62); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v67 = bsl_r(v62, v66, v59);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v62, v69);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v53);
				v72 = orr_r(v54, v70);
				v73 = bic_r(v62, v72);
				v75 = ceq_r(v67, splat(4294967295u32 as u32));
				v76 = and_r(v73, v75);
				(v79, v80, v81, v82) = (v72, v76, v67, v71);
				break 'b4;
			} else {
				(v79, v80, v81, v82) = (v54, v23, v59, v53);
				break 'b4;
			}
		}
		'b7: {
			v83 = bic_r(v50, v79);
			v84 = bic_r(v83, v80);
			v85 = any(&v84);
			if v85 {
				v88 = iebd1136bc6127476(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v84, a0, sub_r(v81, splat(1u32 as u32)), a1);
				v89 = v88;
				v90 = and_r(v84, v89);
				v91 = orr_r(v79, v90);
				v92 = bic_r(v84, v91);
				v93 = bic_r(v92, v80);
				v96 = bsl_r(v93, and_r(add_r(v51, splat(1u32 as u32)), splat(v46 as u32)), v51);
				(v99, v100) = (v91, v96);
				break 'b7;
			} else {
				(v99, v100) = (v79, v51);
				break 'b7;
			}
		}
		v101 = bic_r(v50, v99);
		v102 = any(&v101);
		if v102 {
			(v50, v51, v52, v53, v54) = (v101, v100, v59, v82, v99);
			continue 'l1;
		} else {
			'b14: {
				v106 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v107 = mul_r(splat(4u32 as u32), a1);
				v108 = cat_w(v107, R([vdupq_n_u32(0); 2]));
				{ let i = words2(v107); stj_u32(v18, v100, |j| ((0u64.wrapping_add((v106 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v113 = v82;
				v114 = and_r(v18, v113);
				v115 = any(&v114);
				if v115 {
					v118 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v115 {
						if ((0u32 < v118)) {
							(v123, v124, v125, v126) = (0u32, splat(v24 as u32), splat(v24 as u32), splat64(v22 as u64));
							'l19: loop {
								'b26: {
									v131 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v123)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v131 == 0u64)) {
										(v139, v140, v141) = (v124, v125, v126);
										break 'b26;
									} else {
										if v115 {
											v145 = (v131 as u64);
											v146 = a0.wrapping_add(v145);
											v147 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v114, a0, a1, v123);
											v155 = bsl_r(v114, and_r((lo::<2, 4>(shr64(mul64(v147, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v46 as u32)), v124);
											v158 = add64(splat64(v146 as u64), mul64(cat_w(v155, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v160 = { let a = at(0u64.wrapping_add((v146 as u64)), v155, 4); let xs = words2(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v114); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											v161 = bsl_r(v114, v160, v125);
											v162 = (v145 as u64);
											v170 = bsl_w(v114, splat64(v162.wrapping_add(4u64.wrapping_mul((((v46 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64) as u64), v126);
											sta_u32(add64(splat64(a0 as u64), add64(v170, v108)), v114, v161);
											(v139, v140, v141) = (v155, v161, v170);
											break 'b26;
										} else {
											(v139, v140, v141) = (v124, v125, v126);
											break 'b26;
										}
									}
								}
								if v115 {
									v177 = v123.wrapping_add(1u32);
									if v115 {
										if ((v177 < v118)) {
											(v123, v124, v125, v126) = (v177, v139, v140, v141);
											continue 'l19;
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
					} else {
						break 'b14;
					}
				} else {
					break 'b14;
				}
			}
			v121 = any(&v18);
			if v121 {
				'b25: {
					v186 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v187 = and_r(v18, v186);
					v188 = any(&v187);
					if v188 {
						v192 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						(v228, v229, v230, v231, v232, v233, v234, v235) = (v187, 0u32, splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32));
						'l24: loop {
							v236 = any(&v228);
							if v236 {
								v239 = splat(if ((v229 < v192)) { u32::MAX } else { 0 });
								v240 = and_r(v228, v239);
								v241 = any(&v240);
								if v241 {
									'b44: {
										v244 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v240, a0, a1, v229);
										v245 = v244;
										v249 = (((a0.wrapping_add(((376u32.wrapping_add(v229) as u64))) as u64)) as *const u8).read_unaligned();
										v251 = (((v249 as u32)) == 1u32);
										v252 = v245;
										v254 = eor_r(v252, splat64(9223372036854775808u64 as u64));
										if v251 {
											v258 = bsl_r(v240, (lo::<2, 4>(v254)), v230);
											v265 = v258;
											break 'b44;
										} else {
											v263 = bsl_r(v240, eor_r(((lo::<2, 4>(v252))), splat(2147483648u32 as u32)), v230);
											v265 = v263;
											break 'b44;
										}
									}
									'b47: {
										if v251 {
											v269 = bsl_r(v240, (lo::<2, 4>(shr64(v254, (32u64 as u32) % 64))), v231);
											v273 = v269;
											break 'b47;
										} else {
											v271 = bsl_r(v240, splat(0u32 as u32), v231);
											v273 = v271;
											break 'b47;
										}
									}
									'b50: {
										v274 = a0.wrapping_add(776u64);
										v277 = v274.wrapping_add(((16u32.wrapping_mul(v229) as u64)));
										v278 = { let a = [(v277 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v240); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v279 = bsl_r(v240, v278, v232);
										v281 = clt_r(v265, v279);
										v282 = and_r(v240, v281);
										v283 = any(&v282);
										if v283 {
											{ let b = bits(&v282); let xs = words2(v265); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v277 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v288 = v277.wrapping_add(4u64);
										v289 = { let a = [(v288 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v240); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v290 = bsl_r(v240, v289, v233);
										v292 = cgt_r(v265, v290);
										v293 = and_r(v240, v292);
										v294 = any(&v293);
										if v294 {
											{ let b = bits(&v293); let xs = words2(v265); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v288 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v299 = v277.wrapping_add(8u64);
										v300 = { let a = [(v299 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v240); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v301 = bsl_r(v240, v300, v234);
										v303 = clt_r(v273, v301);
										v304 = and_r(v240, v303);
										v305 = any(&v304);
										if v305 {
											{ let b = bits(&v304); let xs = words2(v273); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v299 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v310 = v277.wrapping_add(12u64);
										v311 = { let a = [(v310 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v240); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v312 = bsl_r(v240, v311, v235);
										v314 = cgt_r(v273, v312);
										v315 = and_r(v240, v314);
										v316 = any(&v315);
										if v316 {
											{ let b = bits(&v315); let xs = words2(v273); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v310 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v241 {
										v322 = v229.wrapping_add(1u32);
										(v228, v229, v230, v231, v232, v233, v234, v235) = (v240, v322, v265, v273, v279, v290, v301, v312);
										continue 'l24;
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							} else {
								break 'b25;
							}
						}
					} else {
						break 'b25;
					}
				}
				'b37: {
					v196 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v198 = a0.wrapping_add(((v196 as u64)));
					v201 = add64(splat64(v198 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v203 = { let a = at(0u64.wrapping_add((v198 as u64)), v100, 4); let xs = words2(a2); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v206 = v203;
					v207 = ceq_r(v206, splat((0i64 as i32) as u32));
					v210 = and_r(v207, cne_r(a2, splat((0i64 as i32) as u32)));
					v211 = bic_r(v18, v210);
					v212 = bsl_r(v211, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v213 = cne_r(v206, splat((0i64 as i32) as u32));
					v217 = and_r(v213, ceq_r(add_r(v206, a2), splat((0i64 as i32) as u32)));
					v218 = bic_r(v18, v217);
					v222 = sub_r(v212, bsl_r(v218, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v224 = cne_r(v222, splat((0i64 as i32) as u32));
					v225 = and_r(v18, v224);
					v226 = any(&v225);
					if v226 {
						v325 = a0.wrapping_add(644u64);
						{ let a = [(v325 as u64); 8]; let xs = words2(v222); let ys = [0; 8]; let b = bits(&v225); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v331 = mul64(v40, sx64(a2));
				v332 = a0.wrapping_add(636u64);
				v333 = lo::<2, 4>(v331);
				v334 = { let a = [(v332 as u64); 8]; let xs = words2(v333); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v337 = clt_r(add_r(v334, v333), v334);
				v338 = bic_r(v18, v337);
				v339 = bsl_r(v338, splat(0u32 as u32), splat(1u32 as u32));
				v340 = a0.wrapping_add(640u64);
				{ let a = [(v340 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v331, (32u64 as u32) % 64))), v339)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f16_checkpoint`, called.
pub(super) unsafe fn i0b12af8cc09235ac(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v20: R<4>;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = ibf19862febecc379(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
		v15 = ib8e5b1b4eced0d51(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
		v20 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v15, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), splat(v13 as u32)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return and_r(v20, splat64(v30 as u64));
}

